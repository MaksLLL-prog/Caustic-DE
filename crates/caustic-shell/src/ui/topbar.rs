use crate::Message;
use caustic_common::SnapshotState;
use iced::widget::{button, container, row, text, Space};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Vector};

pub fn view<'a>(
    snapshot: Option<&'a SnapshotState>,
    volume_pct: u8,
    wifi_ssid: &'a str,
    battery_pct: u8,
    clock_label: &'a str,
) -> Element<'a, Message> {
    let active_ws = snapshot.map(|s| s.active_workspace).unwrap_or(1);
    let keymap = snapshot.map(|s| s.xkb_layout.as_str()).unwrap_or("us");

    let brand = row![
        text("Caustic")
            .size(13)
            .color(Color::from_rgb8(240, 246, 252)),
        text("Рабочий стол")
            .size(12)
            .color(Color::from_rgb8(148, 163, 184)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mut workspaces = row![].spacing(4).align_y(Alignment::Center);
    for id in 1..=5u8 {
        let is_active = id == active_ws;
        workspaces = workspaces.push(
            button(text(format!("{id}")).size(12))
                .on_press(Message::SwitchWorkspace(id))
                .padding([3, 9])
                .style(move |_theme, status| {
                    let hovered = matches!(status, button::Status::Hovered);
                    button::Style {
                        background: Some(
                            if is_active {
                                Color::from_rgb8(56, 189, 248)
                            } else if hovered {
                                Color::from_rgba(1.0, 1.0, 1.0, 0.14)
                            } else {
                                Color::from_rgba(1.0, 1.0, 1.0, 0.06)
                            }
                            .into(),
                        ),
                        text_color: if is_active {
                            Color::from_rgb8(8, 14, 24)
                        } else {
                            Color::from_rgb8(203, 213, 225)
                        },
                        border: Border {
                            radius: 7.0.into(),
                            width: 1.0,
                            color: if is_active {
                                Color::from_rgba(0.56, 0.85, 1.0, 0.65)
                            } else {
                                Color::from_rgba(1.0, 1.0, 1.0, 0.08)
                            },
                        },
                        shadow: Shadow::default(),
                    }
                }),
        );
    }

    let clock = container(text(clock_label).size(12).color(Color::from_rgb8(226, 232, 240)))
        .padding([4, 12])
        .style(|_| container::Style {
            background: Some(Color::from_rgba(1.0, 1.0, 1.0, 0.06).into()),
            border: Border {
                radius: 8.0.into(),
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.09),
            },
            ..Default::default()
        });

    let status = row![
        text(wifi_ssid)
            .size(12)
            .color(Color::from_rgb8(203, 213, 225)),
        text(format!("{volume_pct}%"))
            .size(12)
            .color(Color::from_rgb8(203, 213, 225)),
        container(text(keymap.to_uppercase()).size(11))
            .padding([2, 7])
            .style(|_| container::Style {
                background: Some(Color::from_rgba(0.22, 0.74, 0.97, 0.18).into()),
                text_color: Some(Color::from_rgb8(125, 211, 252)),
                border: Border {
                    radius: 6.0.into(),
                    width: 1.0,
                    color: Color::from_rgba(0.22, 0.74, 0.97, 0.35),
                },
                ..Default::default()
            }),
        text(format!("{battery_pct}%"))
            .size(12)
            .color(Color::from_rgb8(52, 211, 153)),
        button(text("Lock").size(11))
            .on_press(Message::LockSession)
            .padding([3, 10])
            .style(|_, status| button::Style {
                background: Some(
                    if matches!(status, button::Status::Hovered) {
                        Color::from_rgba(1.0, 1.0, 1.0, 0.16)
                    } else {
                        Color::from_rgba(1.0, 1.0, 1.0, 0.08)
                    }
                    .into(),
                ),
                text_color: Color::from_rgb8(226, 232, 240),
                border: Border {
                    radius: 7.0.into(),
                    width: 1.0,
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                },
                shadow: Shadow::default(),
            }),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let bar_card = container(
        row![
            brand,
            workspaces,
            Space::with_width(Length::Fill),
            clock,
            Space::with_width(Length::Fill),
            status,
        ]
        .spacing(14)
        .align_y(Alignment::Center)
        .padding([0, 14]),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Color::from_rgba8(12, 17, 27, 0.80).into()),
        text_color: Some(Color::from_rgb8(230, 237, 243)),
        border: Border {
            radius: 12.0.into(),
            width: 1.0,
            color: Color::from_rgba(0.68, 0.86, 1.0, 0.16),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 14.0,
        },
    });

    container(bar_card)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([4, 8])
        .style(|_| container::Style {
            background: Some(Color::TRANSPARENT.into()),
            ..Default::default()
        })
        .into()
}
