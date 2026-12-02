//! Пункт управления: громкость, тема, быстрые действия.
use crate::services::sysinfo::SysInfo;
use crate::ui::icons::{self, IconKind};
use crate::ui::Theme;
use crate::Message;
use iced::widget::{button, column, container, row, slider, text};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Vector};

pub const WIDTH: u32 = 340;
pub const HEIGHT: u32 = 300;

fn chip<'a>(t: &'a Theme, icon: IconKind, label: &'a str, msg: Message, on: bool) -> Element<'a, Message> {
    let fg = if on { Color::from_rgb(0.03, 0.06, 0.11) } else { t.text };
    button(
        row![icons::view(icon, 16.0, fg), text(label).size(13).color(fg)]
            .spacing(8)
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 12])
    .on_press(msg)
    .style(move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(if on { t.accent } else if hover { t.tint(0.14) } else { t.tint(0.07) }.into()),
            text_color: fg,
            border: Border { radius: t.r_small().into(), width: 1.0, color: t.tint(0.1) },
            shadow: Shadow::default(),
        }
    })
    .into()
}

pub fn view<'a>(t: &'a Theme, sys: &'a SysInfo) -> Element<'a, Message> {
    let (vol, muted) = sys.volume.as_ref().map(|v| (v.pct, v.muted)).unwrap_or((0, false));
    let vol_icon = if muted { IconKind::Mute } else { IconKind::Volume };
    let wifi = sys.wifi_ssid.as_deref().unwrap_or("Нет сети");
    let battery = sys
        .battery
        .as_ref()
        .map(|b| format!("Батарея {}%{}", b.pct, if b.charging { " · заряжается" } else { "" }));

    let volume_row = row![
        button(icons::view(vol_icon, 18.0, t.text))
            .padding(6)
            .on_press(Message::ToggleMute)
            .style(move |_, _| button::Style { background: None, text_color: t.text, ..Default::default() }),
        slider(0..=100u8, vol, Message::SetVolume).step(1u8),
        text(format!("{vol}%")).size(12).color(t.text_muted).width(36),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mut info = column![row![icons::view(IconKind::Wifi, 14.0, t.text_muted), text(wifi).size(12).color(t.text_muted)]
        .spacing(8)
        .align_y(Alignment::Center)]
    .spacing(6);
    if let Some(b) = battery {
        info = info.push(text(b).size(12).color(t.text_muted));
    }

    let body = column![
        text("Пункт управления").size(13).color(t.text_dim),
        volume_row,
        info,
        row![
            chip(t, if t.dark { IconKind::Moon } else { IconKind::Sun }, if t.dark { "Тёмная тема" } else { "Светлая тема" }, Message::ToggleTheme, false),
            chip(t, IconKind::Lock, "Блокировка", Message::LockFromCenter, false),
        ]
        .spacing(10),
        chip(t, IconKind::Image, "Настройки и обои", Message::OpenSettings, true),
    ]
    .spacing(14);

    let r = t.r_bar();
    container(
        container(body)
            .padding(18)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(t.glass_bg.into()),
                text_color: Some(t.text),
                border: Border { radius: r.into(), width: 1.0, color: t.glass_border },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, if t.dark { 0.34 } else { 0.18 }),
                    offset: Vector::new(0.0, 3.0),
                    blur_radius: 10.0,
                },
            }),
    )
    .padding(8)
    .into()
}
