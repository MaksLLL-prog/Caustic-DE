use crate::services::sysinfo::SysInfo;
use crate::ui::icons::{self, IconKind};
use crate::ui::{Theme, BAR_PAD_BOTTOM, BAR_PAD_SIDE, BAR_PAD_TOP};
use crate::Message;
use caustic_common::SnapshotState;
use iced::alignment::Horizontal;
use iced::widget::{button, container, mouse_area, row, text, Space};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Vector};

fn battery_color(t: &Theme, pct: u8, charging: bool) -> Color {
    if charging {
        return t.ok;
    }
    match pct {
        0..=15 => t.danger,
        16..=30 => t.warn,
        _ => t.ok,
    }
}

pub fn view<'a>(
    t: &'a Theme,
    snapshot: Option<&'a SnapshotState>,
    sys: &'a SysInfo,
    clock_label: &'a str,
) -> Element<'a, Message> {
    let active_ws = snapshot.map(|s| s.active_workspace).unwrap_or(1);
    let keymap = snapshot.map(|s| s.xkb_layout.as_str()).unwrap_or("us");
    let focused_title = snapshot
        .and_then(|s| s.focused_title.as_deref())
        .filter(|s| !s.is_empty());

    let ink = t.tint(0.10);
    let divider = move || {
        container(Space::new(Length::Fixed(1.0), Length::Fixed(14.0))).style(move |_| {
            container::Style {
                background: Some(ink.into()),
                ..Default::default()
            }
        })
    };

    let brand = mouse_area(
        row![
            icons::view(IconKind::CausticLogo, 16.0, t.accent),
            text("Caustic").size(13).color(t.text),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .on_press(Message::OpenSettings);

    // Рабочие столы в стиле GNOME: только точки. Показываются активный, занятые и один пустой;
    // активный — вытянутая акцентная «таблетка». Колесо над точками листает столы.
    let count_of = |id: u8| -> usize {
        snapshot
            .and_then(|s| s.workspaces.iter().find(|w| w.id == id))
            .map(|w| w.window_count)
            .unwrap_or(0)
    };
    let first_empty = (1..=5u8).find(|&id| id != active_ws && count_of(id) == 0);
    let visible: Vec<u8> = (1..=5u8)
        .filter(|&id| id == active_ws || count_of(id) > 0 || Some(id) == first_empty)
        .collect();

    let mut workspaces = row![].spacing(2).align_y(Alignment::Center);
    for id in visible {
        let is_active = id == active_ws;
        let occupied = count_of(id) > 0;
        let dot_w = if is_active { 22.0 } else { 8.0 };
        let dot_color = if is_active {
            t.accent
        } else if occupied {
            t.tint(0.60)
        } else {
            t.tint(0.24)
        };
        let dot =
            container(Space::new(Length::Fixed(dot_w), Length::Fixed(8.0))).style(move |_| {
                container::Style {
                    background: Some(dot_color.into()),
                    border: Border {
                        radius: 4.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            });
        workspaces = workspaces.push(
            button(container(dot).center_x(Length::Fill).center_y(Length::Fill))
                .width(Length::Fixed(dot_w + 12.0))
                .height(Length::Fixed(24.0))
                .padding(0)
                .on_press(Message::SwitchWorkspace(id))
                .style(move |_theme, status| {
                    let hovered =
                        matches!(status, button::Status::Hovered | button::Status::Pressed);
                    button::Style {
                        background: hovered.then(|| t.tint(0.08).into()),
                        text_color: t.text,
                        border: Border {
                            radius: 8.0.into(),
                            ..Default::default()
                        },
                        shadow: Shadow::default(),
                    }
                }),
        );
    }
    let workspaces = mouse_area(workspaces).on_scroll(move |delta| {
        let y = match delta {
            iced::mouse::ScrollDelta::Lines { y, .. }
            | iced::mouse::ScrollDelta::Pixels { y, .. } => y,
        };
        let target = if y < 0.0 {
            (active_ws + 1).min(5)
        } else {
            active_ws.saturating_sub(1).max(1)
        };
        Message::SwitchWorkspace(target)
    });

    let mut left_group = row![brand, divider(), workspaces]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    // Заголовок активного окна; фиксированная высота + clip обрезают длинные названия.
    let app_name = snapshot
        .and_then(|s| s.windows.iter().find(|w| w.focused))
        .map(|w| pretty_app_name(&w.app_id))
        .filter(|n| !n.is_empty());
    if focused_title.is_some() || app_name.is_some() {
        let mut label = row![].spacing(8).align_y(Alignment::Center);
        if let Some(name) = app_name {
            label = label.push(text(name).size(12).color(t.text).font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..crate::ui::FONT
            }));
        }
        if let Some(title) = focused_title {
            label = label.push(text(title).size(12).color(t.text_muted));
        }
        left_group = left_group.push(divider()).push(
            container(label)
                .width(Length::Fill)
                .height(Length::Fixed(16.0))
                .clip(true),
        );
    }

    let clock = container(
        row![
            icons::view(IconKind::Clock, 13.0, t.icon),
            text(clock_label).size(12).color(t.text),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([3, 12]);

    // Единая «таблетка»: раскладка, Wi-Fi, громкость, батарея (недоступное скрыто).
    let mut items = row![text(keymap.to_uppercase()).size(11).color(t.accent_fg)]
        .spacing(14)
        .align_y(Alignment::Center);

    if let Some(ssid) = sys.wifi_ssid.as_deref() {
        items = items.push(
            row![
                icons::view(IconKind::Wifi, 14.0, t.icon),
                text(ssid).size(12).color(t.text_muted),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }
    if let Some(vol) = &sys.volume {
        let (tone, icon_tone, label) = if vol.muted {
            (t.text_dim, t.text_dim, "Выкл".to_string())
        } else {
            (t.text_muted, t.icon, format!("{}%", vol.pct))
        };
        items = items.push(
            row![
                icons::view(IconKind::Volume, 14.0, icon_tone),
                text(label).size(12).color(tone),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }
    if let Some(bat) = &sys.battery {
        let color = battery_color(t, bat.pct, bat.charging);
        let kind = if bat.charging {
            IconKind::BatteryCharging
        } else {
            IconKind::Battery
        };
        items = items.push(
            row![
                icons::view(kind, 15.0, color),
                text(format!("{}%", bat.pct)).size(12).color(color),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }

    let pill_r = t.r_small() + 1.0;
    let system_pill =
        mouse_area(
            container(items)
                .padding([3, 12])
                .style(move |_| container::Style {
                    background: Some(t.tint(0.05).into()),
                    border: Border {
                        radius: pill_r.into(),
                        width: 1.0,
                        color: t.tint(0.08),
                    },
                    ..Default::default()
                }),
        )
        .on_press(Message::ToggleControlCenter);

    let lock_r = t.r_small();
    let lock_btn = button(
        container(icons::view(IconKind::Lock, 14.0, t.text))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fixed(30.0))
    .height(Length::Fixed(24.0))
    .padding(0)
    .on_press(Message::LockSession)
    .style(move |_, status| button::Style {
        background: Some(
            if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                t.tint(0.16)
            } else {
                t.tint(0.07)
            }
            .into(),
        ),
        text_color: t.text,
        border: Border {
            radius: lock_r.into(),
            width: 1.0,
            color: t.tint(0.14),
        },
        shadow: Shadow::default(),
    });

    let status = row![system_pill, divider(), lock_btn]
        .spacing(10)
        .align_y(Alignment::Center);

    // Три колонки: боковые делят остаток поровну, поэтому часы строго по центру.
    let bar_r = t.r_bar();
    let bar_card = container(
        row![
            container(left_group)
                .width(Length::FillPortion(1))
                .align_x(Horizontal::Left),
            clock,
            container(status)
                .width(Length::FillPortion(1))
                .align_x(Horizontal::Right),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .padding([0, 12]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(t.bar_h))
    .center_y(Length::Fixed(t.bar_h))
    .style(move |_| container::Style {
        background: Some(t.glass_bg.into()),
        text_color: Some(t.text),
        border: Border {
            radius: bar_r.into(),
            width: 1.0,
            color: t.glass_border,
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.dark { 0.34 } else { 0.18 }),
            offset: Vector::new(0.0, 3.0),
            blur_radius: 10.0,
        },
    });

    container(bar_card)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(iced::Padding {
            top: BAR_PAD_TOP,
            right: BAR_PAD_SIDE,
            bottom: BAR_PAD_BOTTOM,
            left: BAR_PAD_SIDE,
        })
        .style(|_| container::Style {
            background: Some(Color::TRANSPARENT.into()),
            ..Default::default()
        })
        .into()
}

/// `org.xfce.mousepad` → `Mousepad`, `foot` → `Foot`.
fn pretty_app_name(app_id: &str) -> String {
    let last = app_id.rsplit('.').next().unwrap_or(app_id);
    let mut chars = last.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
