//! Управление окнами: серверные заголовки (закрытие, перемещение), перетаскивание,
//! изменение размера, рабочие столы и горячие клавиши.

use crate::state::CausticState;
use caustic_common::WorkspaceId;
use smithay::{
    desktop::{layer_map_for_output, Window},
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    utils::{Logical, Point, Rectangle, Size, SERIAL_COUNTER},
};

/// Высота серверного заголовка окна (логические пиксели).
pub const TITLE_H: i32 = 30;
pub const CLOSE_R: f64 = 9.0;
pub const BTN_LEFT: u32 = 0x110;
pub const BTN_RIGHT: u32 = 0x111;
const MIN_W: i32 = 240;
const MIN_H: i32 = 140;

#[derive(Clone)]
pub enum Drag {
    Move {
        window: Window,
        offset: Point<f64, Logical>,
    },
    Resize {
        window: Window,
        /// биты: 1 — левый, 2 — правый, 4 — верхний, 8 — нижний край
        edges: u8,
        start_loc: Point<i32, Logical>,
        start_size: Size<i32, Logical>,
        start_ptr: Point<f64, Logical>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TitleHit {
    Close,
    Drag,
}

#[derive(Clone, Copy, Debug)]
pub enum KeyAction {
    CloseFocused,
    Workspace(WorkspaceId),
    WorkspaceNext,
    WorkspacePrev,
    NextWindow,
    Terminal,
}

/// Геометрия оформления одного окна (логические координаты).
/// Длительность плавного проявления окна.
pub const APPEAR_SECS: f32 = 0.24;

pub struct DecoInfo {
    /// заголовок + тело окна
    pub card: Rectangle<i32, Logical>,
    pub bar: Rectangle<i32, Logical>,
    pub focused: bool,
    /// выше нет окон, перекрывающих карточку: можно рисовать скруглённо, по всем правилам
    pub clean: bool,
    pub bar_visible: bool,
    /// углы tl, tr, br, bl, под которыми нет чужих окон
    pub corner_free: [bool; 4],
    pub close_hover: bool,
    /// 1 → окно только появилось (закрыто фоном), 0 → проявилось полностью
    pub fade: f32,
    pub title: String,
}

fn overlaps(a: &Rectangle<i32, Logical>, b: &Rectangle<i32, Logical>) -> bool {
    a.loc.x < b.loc.x + b.size.w
        && b.loc.x < a.loc.x + a.size.w
        && a.loc.y < b.loc.y + b.size.h
        && b.loc.y < a.loc.y + a.size.h
}

fn contains(r: &Rectangle<i32, Logical>, p: Point<f64, Logical>) -> bool {
    p.x >= r.loc.x as f64
        && p.x < (r.loc.x + r.size.w) as f64
        && p.y >= r.loc.y as f64
        && p.y < (r.loc.y + r.size.h) as f64
}

pub fn close_center(bar: &Rectangle<i32, Logical>) -> (f64, f64) {
    (
        (bar.loc.x + bar.size.w - TITLE_H / 2 - 4) as f64,
        (bar.loc.y + TITLE_H / 2) as f64,
    )
}

impl CausticState {
    /// Рабочая область (за вычетом панели и дока).
    pub fn work_area(&self) -> Rectangle<i32, Logical> {
        if let Some(rt) = self.outputs.first() {
            let zone = layer_map_for_output(&rt.output).non_exclusive_zone();
            if zone.size.w > 0 && zone.size.h > 0 {
                return zone;
            }
            let logical: Size<i32, Logical> = rt
                .output
                .current_mode()
                .map(|m| m.size.to_f64().to_logical(rt.scale).to_i32_round())
                .unwrap_or_else(|| (1024, 640).into());
            return Rectangle::from_size(logical);
        }
        Rectangle::from_size((1024, 640).into())
    }

    /// Окна снизу вверх.
    fn windows_z(&self) -> Vec<Window> {
        self.space.elements().cloned().collect()
    }

    fn card_of(&self, w: &Window) -> Option<(Rectangle<i32, Logical>, Rectangle<i32, Logical>)> {
        let g = self.space.element_geometry(w)?;
        // Клиенты с собственным заголовком (GTK3 и др., без xdg-decoration) — свои рисуют сами:
        // серверную полосу им не добавляем, иначе заголовок получается двойной.
        let th = if client_draws_title(w) { 0 } else { TITLE_H };
        let mut card = g;
        card.loc.y -= th;
        card.size.h += th;
        let mut bar = g;
        bar.loc.y -= th;
        bar.size.h = th;
        Some((card, bar))
    }

    /// Раскладка оформления всех окон, снизу вверх.
    pub fn deco_layout(&self) -> Vec<DecoInfo> {
        let wins = self.windows_z();
        let cards: Vec<Option<(Rectangle<i32, Logical>, Rectangle<i32, Logical>)>> =
            wins.iter().map(|w| self.card_of(w)).collect();
        let r = (self.config.appearance.corner_radius.ceil() as i32 + 2).max(4);
        let pointer = self.pointer_location;
        let mut out = Vec::new();

        for (i, w) in wins.iter().enumerate() {
            let Some((card, bar)) = cards[i] else {
                continue;
            };
            let above: Vec<&Rectangle<i32, Logical>> =
                cards[i + 1..].iter().flatten().map(|(c, _)| c).collect();
            let mut padded = card;
            padded.loc.x -= 6;
            padded.loc.y -= 6;
            padded.size.w += 12;
            padded.size.h += 12;
            let clean = !above.iter().any(|c| overlaps(&padded, c));
            let bar_visible = bar.size.h > 0 && !above.iter().any(|c| overlaps(&bar, c));

            let others: Vec<&Rectangle<i32, Logical>> = cards
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .filter_map(|(_, c)| c.as_ref().map(|(c, _)| c))
                .collect();
            let sq = |x: i32, y: i32| {
                let mut s = card;
                s.loc.x = x;
                s.loc.y = y;
                s.size.w = r;
                s.size.h = r;
                s
            };
            let (x0, y0) = (card.loc.x, card.loc.y);
            let (x1, y1) = (card.loc.x + card.size.w - r, card.loc.y + card.size.h - r);
            let squares = [sq(x0, y0), sq(x1, y0), sq(x1, y1), sq(x0, y1)];
            let corner_free = [
                !others.iter().any(|c| overlaps(&squares[0], c)),
                !others.iter().any(|c| overlaps(&squares[1], c)),
                !others.iter().any(|c| overlaps(&squares[2], c)),
                !others.iter().any(|c| overlaps(&squares[3], c)),
            ];

            let (cx, cy) = close_center(&bar);
            let close_hover = bar_visible
                && (pointer.x - cx).powi(2) + (pointer.y - cy).powi(2) <= (CLOSE_R + 3.0).powi(2);

            let fade = self
                .appear
                .iter()
                .find(|(aw, _)| aw == w)
                .map(|(_, t)| {
                    let k = (t.elapsed().as_secs_f32() / APPEAR_SECS).clamp(0.0, 1.0);
                    (1.0 - k).powi(3)
                })
                .unwrap_or(0.0);
            let title = Self::window_identity(w).1;
            out.push(DecoInfo {
                fade,
                title,
                card,
                bar,
                focused: self.is_focused(w),
                clean,
                bar_visible,
                corner_free,
                close_hover,
            });
        }
        out
    }

    /// Попадание указателя в заголовок (сверху вниз по z-порядку).
    pub fn title_hit(&self, pos: Point<f64, Logical>) -> Option<(Window, TitleHit)> {
        let wins = self.windows_z();
        let deco = self.deco_layout();
        // deco пропускает окна без геометрии, поэтому сопоставляем по карточке заново
        let mut di = deco.len();
        for w in wins.iter().rev() {
            if self.card_of(w).is_none() {
                continue;
            }
            di -= 1;
            let d = &deco[di];
            if d.bar_visible && contains(&d.bar, pos) {
                let (cx, cy) = close_center(&d.bar);
                let hit = if (pos.x - cx).powi(2) + (pos.y - cy).powi(2) <= (CLOSE_R + 3.0).powi(2)
                {
                    TitleHit::Close
                } else {
                    TitleHit::Drag
                };
                return Some((w.clone(), hit));
            }
        }
        None
    }

    /// Поднять окно и передать ему фокус; остальным снимается состояние Activated.
    pub fn focus_window(&mut self, win: &Window) {
        self.space.raise_element(win, true);
        for w in self.space.elements() {
            if let Some(t) = w.toplevel() {
                let is_target = w == win;
                t.with_pending_state(|st| {
                    if is_target {
                        st.states.set(xdg_toplevel::State::Activated);
                    } else {
                        st.states.unset(xdg_toplevel::State::Activated);
                    }
                });
                t.send_pending_configure();
            }
        }
        if let Some(t) = win.toplevel() {
            let surface = t.wl_surface().clone();
            if let Some(kb) = self.seat.get_keyboard() {
                kb.set_focus(self, Some(surface), SERIAL_COUNTER.next_serial());
            }
        }
    }

    /// Фокус на самое верхнее окно (или снять фокус, если окон нет).
    pub fn focus_topmost(&mut self) {
        let top = self.space.elements().last().cloned();
        if let Some(top) = top {
            self.focus_window(&top);
        } else if let Some(kb) = self.seat.get_keyboard() {
            kb.set_focus(self, None, SERIAL_COUNTER.next_serial());
        }
    }

    /// Вежливый запрос закрытия; повторный клик по ✕ — завершение зависшего клиента.
    pub fn close_window(&mut self, win: &Window) {
        if self.closing.iter().any(|(w, _)| w == win) {
            self.kill_window_client(win);
            return;
        }
        if let Some(t) = win.toplevel() {
            t.send_close();
            self.closing.push((win.clone(), std::time::Instant::now()));
        }
    }

    fn kill_window_client(&mut self, win: &Window) {
        use smithay::reexports::wayland_server::{backend::DisconnectReason, Resource};
        let client = win.toplevel().and_then(|t| t.wl_surface().client());
        if let Some(client) = client {
            self.display_handle
                .backend_handle()
                .kill_client(client.id(), DisconnectReason::ConnectionClosed);
        }
        self.closing.retain(|(w, _)| w != win);
    }

    /// Вызывается из цикла событий. Приложение не убивается само: закрытие окна — запрос клиенту,
    /// принудительное завершение — только повторный клик по ✕.
    pub fn reap_closing(&mut self) {
        self.update_app_registry();
        self.clamp_windows();
        let alive_now: Vec<Window> = self.space.elements().cloned().collect();
        self.restore.retain(|(w, _, _)| alive_now.contains(w));
        self.appear
            .retain(|(_, t)| t.elapsed().as_secs_f32() < APPEAR_SECS);
        let alive: Vec<Window> = self
            .space
            .elements()
            .cloned()
            .chain(self.parked.iter().map(|(_, w, _)| w.clone()))
            .collect();
        self.closing.retain(|(w, _)| alive.contains(w));
    }

    pub fn close_focused(&mut self) {
        let focused = self.space.elements().find(|w| self.is_focused(w)).cloned();
        if let Some(w) = focused {
            self.close_window(&w);
        }
    }

    /// Alt+Tab-подобное переключение: нижнее окно выходит наверх.
    pub fn cycle_focus(&mut self) {
        let bottom = self.space.elements().next().cloned();
        if let Some(bottom) = bottom {
            self.focus_window(&bottom);
        }
    }

    /// Нажатие кнопки мыши. true — событие поглощено композитором (клиенту не передаётся).
    pub fn on_button_press(&mut self, button: u32) -> bool {
        let pos = self.pointer_location;

        if button == BTN_LEFT {
            if let Some((win, edges)) = self.edge_hit(pos) {
                self.start_resize(win, edges, pos);
                return true;
            }
            if let Some((win, hit)) = self.title_hit(pos) {
                match hit {
                    TitleHit::Close => self.close_window(&win),
                    TitleHit::Drag => {
                        self.focus_window(&win);
                        let loc = self.space.element_location(&win).unwrap_or_default();
                        self.drag = Some(Drag::Move {
                            window: win,
                            offset: (pos.x - loc.x as f64, pos.y - loc.y as f64).into(),
                        });
                    }
                }
                return true;
            }
        }

        // Super (или Alt) + левая кнопка — переместить, + правая — изменить размер.
        let logo = self
            .seat
            .get_keyboard()
            .map(|k| {
                let m = k.modifier_state();
                m.logo || m.alt
            })
            .unwrap_or(false);
        if logo && (button == BTN_LEFT || button == BTN_RIGHT) {
            let under = self.space.element_under(pos).map(|(w, _)| w.clone());
            if let Some(win) = under {
                self.focus_window(&win);
                let loc = self.space.element_location(&win).unwrap_or_default();
                self.drag = Some(if button == BTN_LEFT {
                    Drag::Move {
                        window: win,
                        offset: (pos.x - loc.x as f64, pos.y - loc.y as f64).into(),
                    }
                } else {
                    let start_size = self
                        .space
                        .element_geometry(&win)
                        .map(|g| g.size)
                        .unwrap_or_else(|| (MIN_W, MIN_H).into());
                    Drag::Resize {
                        window: win,
                        edges: 2 | 8,
                        start_loc: loc,
                        start_size,
                        start_ptr: pos,
                    }
                });
                return true;
            }
        }
        false
    }

    /// Движение указателя во время перетаскивания. true — идёт перетаскивание.
    pub fn on_pointer_motion_drag(&mut self, pos: Point<f64, Logical>) -> bool {
        match self.drag.clone() {
            Some(Drag::Move { window, offset }) => {
                let area = self.work_area();
                let width = self
                    .space
                    .element_geometry(&window)
                    .map(|g| g.size.w)
                    .unwrap_or(MIN_W);
                let nx = ((pos.x - offset.x).round() as i32)
                    .clamp(area.loc.x + 80 - width, area.loc.x + area.size.w - 80);
                let ny = ((pos.y - offset.y).round() as i32)
                    .clamp(area.loc.y + TITLE_H, area.loc.y + area.size.h - 40);
                self.space.map_element(window, (nx, ny), false);
                true
            }
            Some(Drag::Resize {
                window,
                edges,
                start_loc,
                start_size,
                start_ptr,
            }) => {
                let dx = (pos.x - start_ptr.x) as i32;
                let dy = (pos.y - start_ptr.y) as i32;
                let mut w = start_size.w;
                let mut h = start_size.h;
                let mut loc = start_loc;
                if edges & 2 != 0 {
                    w = (start_size.w + dx).max(MIN_W);
                }
                if edges & 1 != 0 {
                    w = (start_size.w - dx).max(MIN_W);
                    loc.x = start_loc.x + start_size.w - w;
                }
                if edges & 8 != 0 {
                    h = (start_size.h + dy).max(MIN_H);
                }
                if edges & 4 != 0 {
                    h = (start_size.h - dy).max(MIN_H);
                    loc.y = start_loc.y + start_size.h - h;
                }
                if let Some(t) = window.toplevel() {
                    t.with_pending_state(|st| {
                        st.size = Some((w, h).into());
                        st.states.set(xdg_toplevel::State::Resizing);
                    });
                    t.send_pending_configure();
                }
                if loc != start_loc {
                    self.space.map_element(window, loc, false);
                }
                true
            }
            None => false,
        }
    }

    /// Конец перетаскивания. true — событие отпускания не передавать клиенту.
    pub fn end_drag(&mut self) -> bool {
        let had = self.drag.take();
        if let Some(Drag::Resize { window, .. }) = &had {
            if let Some(t) = window.toplevel() {
                t.with_pending_state(|st| {
                    st.states.unset(xdg_toplevel::State::Resizing);
                });
                t.send_pending_configure();
            }
        }
        let forward = std::mem::take(&mut self.drag_release_to_client);
        had.is_some() && !forward
    }

    /// Какой край/угол карточки окна под указателем (бит-маска), если указатель в зоне захвата.
    fn edge_hit(&self, pos: Point<f64, Logical>) -> Option<(Window, u8)> {
        const OUT: f64 = 8.0;
        const IN: f64 = 3.0;
        const CORNER: f64 = 18.0;
        for w in self.windows_z().iter().rev() {
            let Some((card, _)) = self.card_of(w) else {
                continue;
            };
            let (x0, y0) = (card.loc.x as f64, card.loc.y as f64);
            let (x1, y1) = (x0 + card.size.w as f64, y0 + card.size.h as f64);
            if pos.x < x0 - OUT || pos.x > x1 + OUT || pos.y < y0 - OUT || pos.y > y1 + OUT {
                continue;
            }
            // внутри «ядра» окна — это уже клиент (или заголовок)
            if pos.x > x0 + IN && pos.x < x1 - IN && pos.y > y0 + IN && pos.y < y1 - IN {
                return None;
            }
            let mut e = 0u8;
            if pos.x <= x0 + IN + CORNER * 0.5 && pos.x < x0 + CORNER {
                e |= 1;
            }
            if pos.x >= x1 - IN - CORNER * 0.5 && pos.x > x1 - CORNER {
                e |= 2;
            }
            if pos.y <= y0 + IN + CORNER * 0.5 && pos.y < y0 + CORNER {
                e |= 4;
            }
            if pos.y >= y1 - IN - CORNER * 0.5 && pos.y > y1 - CORNER {
                e |= 8;
            }
            // боковые полосы вдоль всего края
            if e == 0 {
                if pos.x < x0 + IN {
                    e |= 1;
                } else if pos.x > x1 - IN {
                    e |= 2;
                }
                if pos.y < y0 + IN {
                    e |= 4;
                } else if pos.y > y1 - IN {
                    e |= 8;
                }
            }
            if pos.x < x0 {
                e |= 1;
            } else if pos.x > x1 {
                e |= 2;
            }
            if pos.y < y0 {
                e |= 4;
            } else if pos.y > y1 {
                e |= 8;
            }
            return if e == 0 { None } else { Some((w.clone(), e)) };
        }
        None
    }

    fn start_resize(&mut self, win: Window, edges: u8, pos: Point<f64, Logical>) {
        let loc = self.space.element_location(&win).unwrap_or_default();
        let start_size = self
            .space
            .element_geometry(&win)
            .map(|g| g.size)
            .unwrap_or_else(|| (MIN_W, MIN_H).into());
        self.focus_window(&win);
        self.drag = Some(Drag::Resize {
            window: win,
            edges,
            start_loc: loc,
            start_size,
            start_ptr: pos,
        });
    }

    /// Заносит в реестр процессы всех окон и удаляет записи завершившихся процессов.
    pub fn update_app_registry(&mut self) {
        use smithay::reexports::wayland_server::Resource;
        let wins: Vec<Window> = self
            .space
            .elements()
            .cloned()
            .chain(self.parked.iter().map(|(_, w, _)| w.clone()))
            .collect();
        for w in wins {
            let app_id = Self::window_identity(&w).0;
            if app_id.is_empty() {
                continue;
            }
            let pid = w
                .toplevel()
                .and_then(|t| t.wl_surface().client())
                .and_then(|c| c.get_credentials(&self.display_handle).ok())
                .map(|cr| cr.pid as u32);
            let Some(pid) = pid else { continue };
            if !self.apps.iter().any(|a| a.pid == pid && a.app_id == app_id) {
                let cmd = read_cmdline(pid).unwrap_or_default();
                self.apps.push(crate::state::AppRecord { app_id, pid, cmd });
            }
        }
        self.apps.retain(|a| process_alive(a.pid));
    }

    /// Модель «приложение ≠ окно»: вывести окна приложения на передний план. Если у живого
    /// приложения окон нет — перезапустить его команду: большинство программ с единым
    /// экземпляром просто откроют новое окно в существующем процессе.
    pub fn focus_app(&mut self, app_id: &str) {
        let matches = |w: &Window| Self::window_identity(w).0.eq_ignore_ascii_case(app_id);
        if let Some(win) = self.windows_z().into_iter().rev().find(|w| matches(w)) {
            self.focus_window(&win);
            return;
        }
        let ws = self
            .parked
            .iter()
            .find(|(_, w, _)| matches(w))
            .map(|(ws, _, _)| *ws);
        if let Some(ws) = ws {
            self.switch_workspace(ws);
            if let Some(win) = self.windows_z().into_iter().rev().find(|w| matches(w)) {
                self.focus_window(&win);
            }
            return;
        }
        let cmd = self
            .apps
            .iter()
            .find(|a| a.app_id.eq_ignore_ascii_case(app_id) && !a.cmd.is_empty())
            .map(|a| a.cmd.clone());
        if let Some(cmd) = cmd {
            crate::ipc_server::spawn_command(&cmd);
        }
    }

    /// Развернуть окно на рабочую область (с учётом панели) или вернуть прежний размер.
    pub fn set_maximized(
        &mut self,
        surface: &smithay::wayland::shell::xdg::ToplevelSurface,
        on: bool,
    ) {
        let win = self
            .space
            .elements()
            .find(|w| w.toplevel() == Some(surface))
            .cloned();
        let area = self.work_area();
        let th = match &win {
            Some(w) if client_draws_title(w) => 0,
            _ => TITLE_H,
        };
        if on {
            if let Some(w) = &win {
                if !self.restore.iter().any(|(r, _, _)| r == w) {
                    let loc = self.space.element_location(w).unwrap_or_default();
                    let size = self
                        .space
                        .element_geometry(w)
                        .map(|g| g.size)
                        .unwrap_or_else(|| (MIN_W, MIN_H).into());
                    self.restore.push((w.clone(), loc, size));
                }
                self.space
                    .map_element(w.clone(), (area.loc.x, area.loc.y + th), false);
            }
            surface.with_pending_state(|st| {
                st.states.set(xdg_toplevel::State::Maximized);
                st.size = Some((area.size.w, (area.size.h - th).max(MIN_H)).into());
            });
        } else {
            let saved = win
                .as_ref()
                .and_then(|w| self.restore.iter().find(|(r, _, _)| r == w).cloned());
            self.restore.retain(|(r, _, _)| Some(r) != win.as_ref());
            surface.with_pending_state(|st| {
                st.states.unset(xdg_toplevel::State::Maximized);
                st.size = saved.as_ref().map(|(_, _, s)| *s);
            });
            if let (Some(w), Some((_, loc, _))) = (win, saved) {
                self.space.map_element(w, loc, false);
            }
        }
        surface.send_pending_configure();
    }

    /// Не даёт окну уехать под панель или за верхний край рабочей области.
    pub fn clamp_windows(&mut self) {
        if self.drag.is_some() {
            return;
        }
        let area = self.work_area();
        let moves: Vec<(Window, Point<i32, Logical>)> = self
            .windows_z()
            .into_iter()
            .filter_map(|w| {
                let (card, _) = self.card_of(&w)?;
                if card.loc.y >= area.loc.y {
                    return None;
                }
                let loc = self.space.element_location(&w)?;
                Some((w, (loc.x, loc.y + area.loc.y - card.loc.y).into()))
            })
            .collect();
        for (w, loc) in moves {
            self.space.map_element(w, loc, false);
        }
    }

    /// Запрос клиента xdg_toplevel.move (например, вкладки Chromium, CSD GTK).
    pub fn client_move_request(&mut self, surface: &smithay::wayland::shell::xdg::ToplevelSurface) {
        let win = self
            .space
            .elements()
            .find(|w| w.toplevel() == Some(surface))
            .cloned();
        if let Some(win) = win {
            let pos = self.pointer_location;
            let loc = self.space.element_location(&win).unwrap_or_default();
            self.focus_window(&win);
            self.drag = Some(Drag::Move {
                window: win,
                offset: (pos.x - loc.x as f64, pos.y - loc.y as f64).into(),
            });
            self.drag_release_to_client = true;
        }
    }

    pub fn client_resize_request(
        &mut self,
        surface: &smithay::wayland::shell::xdg::ToplevelSurface,
        edges: u8,
    ) {
        let win = self
            .space
            .elements()
            .find(|w| w.toplevel() == Some(surface))
            .cloned();
        if let Some(win) = win {
            let pos = self.pointer_location;
            self.start_resize(win, edges, pos);
            self.drag_release_to_client = true;
        }
    }

    /// Переключение рабочего стола: окна текущего «паркуются», окна нового возвращаются.
    pub fn switch_workspace(&mut self, id: WorkspaceId) {
        let id = id.clamp(1, 5);
        if id == self.active_workspace {
            return;
        }
        self.drag = None;
        let current = self.active_workspace;
        for w in self.windows_z() {
            let loc = self.space.element_location(&w).unwrap_or_default();
            self.space.unmap_elem(&w);
            self.parked.push((current, w, loc));
        }
        self.active_workspace = id;
        let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.parked)
            .into_iter()
            .partition(|(ws, _, _)| *ws == id);
        self.parked = rest;
        for (_, w, loc) in mine {
            self.appear.push((w.clone(), std::time::Instant::now()));
            self.space.map_element(w, loc, false);
        }
        self.focus_topmost();
    }

    /// Окно закрыто клиентом: убрать его и из активного стола, и из «припаркованных».
    pub fn forget_window(&mut self, surface: &smithay::wayland::shell::xdg::ToplevelSurface) {
        let mapped = self
            .space
            .elements()
            .find(|w| w.toplevel() == Some(surface))
            .cloned();
        if let Some(w) = mapped {
            self.space.unmap_elem(&w);
        }
        self.parked
            .retain(|(_, w, _)| w.toplevel() != Some(surface));
        if self.drag.is_some() {
            self.drag = None;
        }
        self.focus_topmost();
    }

    pub fn run_key_action(&mut self, action: KeyAction) {
        match action {
            KeyAction::CloseFocused => self.close_focused(),
            KeyAction::Workspace(n) => self.switch_workspace(n),
            KeyAction::WorkspaceNext => {
                let next = if self.active_workspace >= 5 {
                    1
                } else {
                    self.active_workspace + 1
                };
                self.switch_workspace(next);
            }
            KeyAction::WorkspacePrev => {
                let prev = if self.active_workspace <= 1 {
                    5
                } else {
                    self.active_workspace - 1
                };
                self.switch_workspace(prev);
            }
            KeyAction::NextWindow => self.cycle_focus(),
            KeyAction::Terminal => match caustic_common::launcher::resolve("@terminal") {
                Ok(cmd) => crate::ipc_server::spawn_command(&cmd),
                Err(why) => tracing::warn!("Super+Enter: {why}"),
            },
        }
    }
}

fn client_draws_title(w: &Window) -> bool {
    use smithay::reexports::wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;
    w.toplevel()
        .map(|t| t.current_state().decoration_mode != Some(Mode::ServerSide))
        .unwrap_or(false)
}

fn process_alive(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|st| st.rsplit(')').next().map(|r| r.trim_start().chars().next()))
        .flatten()
        .is_some_and(|state| state != 'Z' && state != 'X')
}

/// Аргументы процесса из /proc/<pid>/cmdline с экранированием для `sh -c`.
fn read_cmdline(pid: u32) -> Option<String> {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    let parts: Vec<String> = raw
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| format!("'{}'", String::from_utf8_lossy(p).replace('\'', "'\\''")))
        .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}
