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
            let Some((card, bar)) = cards[i] else { continue };
            let above: Vec<&Rectangle<i32, Logical>> = cards[i + 1..]
                .iter()
                .flatten()
                .map(|(c, _)| c)
                .collect();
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

            out.push(DecoInfo {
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

    pub fn close_window(&self, win: &Window) {
        if let Some(t) = win.toplevel() {
            t.send_close();
        }
    }

    pub fn close_focused(&mut self) {
        let focused = self
            .space
            .elements()
            .find(|w| self.is_focused(w))
            .cloned();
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
                start_size,
                start_ptr,
            }) => {
                let w = (start_size.w + (pos.x - start_ptr.x) as i32).max(MIN_W);
                let h = (start_size.h + (pos.y - start_ptr.y) as i32).max(MIN_H);
                if let Some(t) = window.toplevel() {
                    t.with_pending_state(|st| st.size = Some((w, h).into()));
                    t.send_pending_configure();
                }
                true
            }
            None => false,
        }
    }

    pub fn end_drag(&mut self) -> bool {
        self.drag.take().is_some()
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
        self.parked.retain(|(_, w, _)| w.toplevel() != Some(surface));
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
                let next = if self.active_workspace >= 5 { 1 } else { self.active_workspace + 1 };
                self.switch_workspace(next);
            }
            KeyAction::WorkspacePrev => {
                let prev = if self.active_workspace <= 1 { 5 } else { self.active_workspace - 1 };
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
