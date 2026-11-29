use crate::Message;
use caustic_common::SnapshotState;
use iced::widget::{button, container, row, text};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Vector};

struct DockItem {
    label: &'static str,
    cmd: &'static str,
    bg: Color,
    fg: Color,
}

const ITEMS: [DockItem; 6] = [
    DockItem {
        label: "FLD",
        cmd: "thunar",
        bg: Color::from_rgb(0.38, 0.72, 0.96),
        fg: Color::from_rgb(0.04, 0.07, 0.12),
    },
    DockItem {
        label: "NOT",
        cmd: "mousepad",
        bg: Color::from_rgb(0.98, 0.80, 0.24),
        fg: Color::from_rgb(0.08, 0.06, 0.02),
    },
    DockItem {
        label: ">_",
        cmd: "alacritty",
        bg: Color::from_rgb(0.22, 0.80, 0.98),
        fg: Color::from_rgb(0.03, 0.08, 0.12),
    },
    DockItem {
        label: "SYS",
        cmd: "btop",
        bg: Color::from_rgb(0.24, 0.84, 0.56),
        fg: Color::from_rgb(0.03, 0.10, 0.07),
    },
    DockItem {
        label: "CFG",
        cmd: "alacritty -e nvim ~/.config/caustic/caustic.toml",
        bg: Color::from_rgb(0.62, 0.68, 0.78),
        fg: Color::from_rgb(0.05, 0.07, 0.10),
    },
    DockItem {
        label: "BIN",
        cmd: "fuzzel",
        bg: Color::from_rgb(0.18, 0.22, 0.30),
        fg: Color::from_rgb(0.82, 0.88, 0.95),
    },
];

pub fn view<'a>(_snapshot: Option<&'a SnapshotState>) -> Element<'a, Message> {
    let mut icons = row![].spacing(10).align_y(Alignment::Center);

    for item in ITEMS {
        let bg = item.bg;
        let fg = item.fg;
        let cmd = item.cmd.to_string();
        icons = icons.push(
            button(
                container(text(item.label).size(13))
                    .width(Length::Fixed(42.0))
                    .height(Length::Fixed(42.0))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .padding(0)
            .on_press(Message::SpawnApp(cmd))
            .style(move |_, status| {
                let hovered = matches!(status, button::Status::Hovered);
                button::Style {
                    background: Some(bg.into()),
                    text_color: fg,
                    border: Border {
                        radius: 12.0.into(),
                        width: if hovered { 1.5 } else { 1.0 },
                        color: Color::from_rgba(1.0, 1.0, 1.0, if hovered { 0.45 } else { 0.18 }),
                    },
                    shadow: Shadow {
                        color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
                        offset: Vector::new(0.0, 4.0),
                        blur_radius: 10.0,
                    },
                }
            }),
        );
    }

    let dock_capsule = container(icons)
        .padding([8, 12])
        .style(|_| container::Style {
            background: Some(Color::from_rgba8(13, 18, 28, 0.78).into()),
            text_color: Some(Color::from_rgb8(230, 237, 243)),
            border: Border {
                radius: 18.0.into(),
                width: 1.0,
                color: Color::from_rgba(0.68, 0.86, 1.0, 0.20),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
                offset: Vector::new(0.0, 8.0),
                blur_radius: 22.0,
            },
        });

    container(dock_capsule)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|_| container::Style {
            background: Some(Color::TRANSPARENT.into()),
            ..Default::default()
        })
        .into()
}
