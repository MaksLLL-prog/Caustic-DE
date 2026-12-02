use crate::ui::icons::{self, IconKind};
use crate::ui::{
    Theme, DOCK_INDICATOR_GAP, DOCK_INDICATOR_H, DOCK_INNER_PAD_BOTTOM, DOCK_INNER_PAD_TOP,
    DOCK_INNER_PAD_X, DOCK_SHADOW_PAD_BOTTOM, DOCK_SHADOW_PAD_TOP, DOCK_SHADOW_PAD_X, TILE_GAP,
};
use crate::Message;
use caustic_common::SnapshotState;
use iced::widget::{button, column, container, row, text, tooltip, Space};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Vector};

struct DockItem {
    icon: IconKind,
    cmd: &'static str,
    papirus: &'static [&'static str],
    label: &'static str,
    /// app_id окон, относящихся к этому пункту (без учёта регистра)
    app_ids: &'static [&'static str],
    /// подстрока заголовка окна (для TUI-программ, запущенных внутри терминала)
    title_hint: Option<&'static str>,
    separator_before: bool,
}

const ITEMS: [DockItem; 6] = [
    DockItem {
        icon: IconKind::Folder,
        cmd: "@files",
        papirus: &["system-file-manager", "org.xfce.thunar", "thunar", "folder"],
        label: "Файлы",
        app_ids: &["thunar", "org.gnome.nautilus", "dolphin", "pcmanfm", "nemo"],
        title_hint: None,
        separator_before: false,
    },
    DockItem {
        icon: IconKind::Notes,
        cmd: "@editor",
        papirus: &["accessories-text-editor", "org.xfce.mousepad", "mousepad"],
        label: "Заметки",
        app_ids: &[
            "mousepad",
            "org.gnome.texteditor",
            "kate",
            "gedit",
            "featherpad",
        ],
        title_hint: None,
        separator_before: false,
    },
    DockItem {
        icon: IconKind::Terminal,
        cmd: "@terminal",
        papirus: &["utilities-terminal", "org.xfce.terminal", "foot"],
        label: "Терминал",
        app_ids: &[
            "alacritty",
            "foot",
            "kitty",
            "org.wezfurlong.wezterm",
            "konsole",
            "xfce4-terminal",
            "org.gnome.terminal",
            "xterm",
        ],
        title_hint: None,
        separator_before: false,
    },
    DockItem {
        icon: IconKind::Monitor,
        cmd: "@monitor",
        papirus: &["utilities-system-monitor", "gnome-system-monitor"],
        label: "Системный монитор",
        app_ids: &[],
        title_hint: Some("btop"),
        separator_before: false,
    },
    DockItem {
        icon: IconKind::Settings,
        cmd: "@settings",
        papirus: &["preferences-system", "org.gnome.Settings", "systemsettings"],
        label: "Настройки",
        app_ids: &[],
        title_hint: Some("caustic.toml"),
        separator_before: false,
    },
    DockItem {
        icon: IconKind::Launcher,
        cmd: "@launcher",
        papirus: &["view-app-grid", "applications-all", "start-here"],
        label: "Приложения",
        app_ids: &["fuzzel", "wofi", "rofi"],
        title_hint: None,
        separator_before: true,
    },
];

#[derive(Clone, Copy, PartialEq)]
enum RunState {
    Stopped,
    Running,
    Focused,
}

fn run_state(item: &DockItem, snapshot: Option<&SnapshotState>) -> RunState {
    let Some(snap) = snapshot else {
        return RunState::Stopped;
    };
    let mut state = RunState::Stopped;
    for w in &snap.windows {
        let by_id = item
            .app_ids
            .iter()
            .any(|id| w.app_id.eq_ignore_ascii_case(id));
        let by_title = item.title_hint.is_some_and(|h| w.title.contains(h));
        if by_id || by_title {
            if w.focused {
                return RunState::Focused;
            }
            state = RunState::Running;
        }
    }
    state
}

pub fn view<'a>(t: &'a Theme, snapshot: Option<&'a SnapshotState>) -> Element<'a, Message> {
    let mut icons_row = row![].spacing(TILE_GAP).align_y(Alignment::Center);
    let tile_r = t.r_tile();

    for item in ITEMS {
        if item.separator_before {
            icons_row = icons_row.push(
                container(Space::new(Length::Fixed(1.0), Length::Fixed(t.tile * 0.66))).style(
                    move |_| container::Style {
                        background: Some(t.tint(0.12).into()),
                        ..Default::default()
                    },
                ),
            );
        }

        let state = run_state(&item, snapshot);
        let active = state == RunState::Focused;
        let cmd = item.cmd.to_string();

        // Нейтральное стекло; акцент — только у приложения в фокусе.
        let tile = button(
            container(match crate::ui::papirus::handle(item.papirus) {
                Some(h) => {
                    let side = (t.tile * 0.68).round();
                    Element::from(
                        iced::widget::svg(h)
                            .width(Length::Fixed(side))
                            .height(Length::Fixed(side)),
                    )
                }
                None => icons::view(
                    item.icon,
                    (t.tile * 0.5).round(),
                    if active { t.accent } else { t.text },
                ),
            })
            .width(Length::Fixed(t.tile))
            .height(Length::Fixed(t.tile))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
        )
        .padding(0)
        .on_press(Message::SpawnApp(cmd))
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(
                    if hovered {
                        t.tint(0.11)
                    } else if active {
                        t.accent_a(0.16)
                    } else {
                        t.tint(0.035)
                    }
                    .into(),
                ),
                text_color: t.text,
                border: Border {
                    radius: tile_r.into(),
                    width: 1.0,
                    color: if hovered {
                        t.tint(0.28)
                    } else if active {
                        t.accent_a(0.40)
                    } else {
                        Color::TRANSPARENT
                    },
                },
                shadow: Shadow::default(),
            }
        });

        let tile = tooltip(
            tile,
            text(item.label).size(12).color(t.text),
            tooltip::Position::Top,
        )
        .gap(6)
        .padding(6)
        .style(move |_| container::Style {
            background: Some(t.tooltip_bg.into()),
            text_color: Some(t.text),
            border: Border {
                radius: t.r_small().into(),
                width: 1.0,
                color: t.glass_border,
            },
            ..Default::default()
        });

        // Индикатор: запущено — короткий штрих, в фокусе — длинная акцентная полоска.
        let indicator: Element<'a, Message> = if state != RunState::Stopped {
            let (w, color) = if active {
                (14.0, t.accent)
            } else {
                (5.0, t.text_muted)
            };
            container(Space::new(
                Length::Fixed(w),
                Length::Fixed(DOCK_INDICATOR_H),
            ))
            .style(move |_| container::Style {
                background: Some(color.into()),
                border: Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
            .into()
        } else {
            Space::new(Length::Fixed(14.0), Length::Fixed(DOCK_INDICATOR_H)).into()
        };

        icons_row = icons_row.push(
            column![tile, indicator]
                .spacing(DOCK_INDICATOR_GAP)
                .align_x(Alignment::Center),
        );
    }

    let capsule_r = t.r_dock();
    let dock_capsule = container(icons_row)
        .padding(iced::Padding {
            top: DOCK_INNER_PAD_TOP,
            right: DOCK_INNER_PAD_X,
            bottom: DOCK_INNER_PAD_BOTTOM,
            left: DOCK_INNER_PAD_X,
        })
        .style(move |_| container::Style {
            background: Some(t.glass_bg.into()),
            text_color: Some(t.text),
            border: Border {
                radius: capsule_r.into(),
                width: 1.0,
                color: t.glass_border,
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, if t.dark { 0.40 } else { 0.20 }),
                offset: Vector::new(0.0, 4.0),
                blur_radius: 12.0,
            },
        });

    container(dock_capsule)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(iced::Padding {
            top: DOCK_SHADOW_PAD_TOP,
            right: DOCK_SHADOW_PAD_X,
            bottom: DOCK_SHADOW_PAD_BOTTOM,
            left: DOCK_SHADOW_PAD_X,
        })
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|_| container::Style {
            background: Some(Color::TRANSPARENT.into()),
            ..Default::default()
        })
        .into()
}
