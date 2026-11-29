use crate::services::sysinfo::SysInfo;
use crate::ui::icons::{self, IconKind};
use crate::ui::{Theme, BAR_PAD_BOTTOM, BAR_PAD_SIDE, BAR_PAD_TOP};
use crate::Message;
use caustic_common::SnapshotState;
use iced::alignment::Horizontal;
use iced::widget::{button, container, row, text, Space};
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

    let brand = row![
        icons::view(IconKind::CausticLogo, 16.0, t.accent),
        text("Caustic").size(13).color(t.text),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    // Рабочие столы: активный — акцентом, занятые — ярче, пустые — приглушены.
    let mut workspaces = row![].spacing(4).align_y(Alignment::Center);
    for id in 1..=5u8 {
        let is_active = id == active_ws;
        let occupied = snapshot
            .and_then(|s| s.workspaces.iter().find(|w| w.id == id))
            .is_some_and(|w| w.window_count > 0);
        let r = t.r_small();
        workspaces = workspaces.push(
            button(
                container(text(format!("{id}")).size(12))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .width(Length::Fixed(26.0))
            .height(Length::Fixed(24.0))
            .padding(0)
            .on_press(Message::SwitchWorkspace(id))
            .style(move |_theme, status| {
                let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: Some(
                        if is_active {
                            t.accent
                        } else if hovered {
                            t.tint(0.14)
                        } else if occupied {
                            t.tint(0.09)
                        } else {
                            t.tint(0.04)
                        }
                        .into(),
                    ),
                    text_color: if is_active {
                        t.accent_on
                    } else if occupied {
                        t.text
                    } else {
                        t.text_dim
                    },
                    border: Border {
                        radius: r.into(),
                        width: 1.0,
                        color: if is_active {
                            t.accent_a(0.75)
                        } else {
                            t.tint(if occupied { 0.12 } else { 0.06 })
                        },
                    },
                    shadow: Shadow::default(),
                }
            }),
        );
    }

    let mut left_group = row![brand, divider(), workspaces]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    // Заголовок активного окна; фиксированная высота + clip обрезают длинные названия.
    if let Some(title) = focused_title {
        left_group = left_group.push(divider()).push(
            container(text(title).size(12).color(t.text_muted))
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
    let system_pill = container(items)
        .padding([3, 12])
        .style(move |_| container::Style {
            background: Some(t.tint(0.05).into()),
            border: Border {
                radius: pill_r.into(),
                width: 1.0,
                color: t.tint(0.08),
            },
            ..Default::default()
        });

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
