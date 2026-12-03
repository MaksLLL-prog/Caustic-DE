//! Пункт управления: плитки Wi-Fi / Bluetooth / Дисплей / Звук со своими страницами.
use crate::services::sysinfo::SysInfo;
use crate::services::system::CcData;
use crate::ui::icons::{self, IconKind};
use crate::ui::Theme;
use crate::Message;
use iced::widget::{button, column, container, row, scrollable, slider, text, toggler, Space};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Vector};

pub const WIDTH: u32 = 360;
pub const HEIGHT: u32 = 440;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Main,
    Wifi,
    Bluetooth,
    Display,
    Sound,
}

fn btn_style(t: &Theme, on: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style + '_ {
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(
                if on {
                    t.accent
                } else if hover {
                    t.tint(0.14)
                } else {
                    t.tint(0.07)
                }
                .into(),
            ),
            text_color: if on { ink() } else { t.text },
            border: Border {
                radius: t.r_small().into(),
                width: 1.0,
                color: t.tint(0.1),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Тёмный текст на акцентной заливке.
fn ink() -> Color {
    Color::from_rgb(0.03, 0.06, 0.11)
}

fn chip<'a>(
    t: &'a Theme,
    icon: IconKind,
    label: &'a str,
    msg: Message,
    on: bool,
) -> Element<'a, Message> {
    let fg = if on { ink() } else { t.text };
    button(
        row![icons::view(icon, 16.0, fg), text(label).size(13).color(fg)]
            .spacing(8)
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 12])
    .on_press(msg)
    .style(btn_style(t, on))
    .into()
}

fn tile<'a>(
    t: &'a Theme,
    icon: IconKind,
    title: &'a str,
    sub: String,
    on: bool,
    page: Page,
) -> Element<'a, Message> {
    let fg = if on { ink() } else { t.text };
    let fg2 = if on {
        Color { a: 0.7, ..ink() }
    } else {
        t.text_muted
    };
    button(
        row![
            icons::view(icon, 18.0, fg),
            column![
                text(title).size(13).color(fg),
                text(sub).size(11).color(fg2)
            ]
            .spacing(2),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 12])
    .on_press(Message::CcPage(page))
    .style(btn_style(t, on))
    .into()
}

fn item<'a>(
    t: &'a Theme,
    label: String,
    right: String,
    active: bool,
    msg: Message,
) -> Element<'a, Message> {
    let fg = if active { ink() } else { t.text };
    button(
        row![
            text(label).size(13).color(fg).width(Length::Fill),
            text(right)
                .size(11)
                .color(if active { fg } else { t.text_muted }),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([8, 12])
    .on_press(msg)
    .style(btn_style(t, active))
    .into()
}

fn header<'a>(
    t: &'a Theme,
    title: &'a str,
    switch: Option<(bool, fn(bool) -> Message)>,
) -> Element<'a, Message> {
    let mut r = row![
        button(icons::view(IconKind::Back, 16.0, t.text))
            .padding(6)
            .on_press(Message::CcPage(Page::Main))
            .style(|_, _| button::Style::default()),
        text(title).size(15).color(t.text).width(Length::Fill),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    if let Some((on, f)) = switch {
        r = r.push(toggler(on).on_toggle(f));
    }
    r.into()
}

fn volume_row<'a>(t: &'a Theme, vol: u8, muted: bool) -> Element<'a, Message> {
    row![
        button(icons::view(
            if muted {
                IconKind::Mute
            } else {
                IconKind::Volume
            },
            18.0,
            t.text
        ))
        .padding(6)
        .on_press(Message::ToggleMute)
        .style(|_, _| button::Style::default()),
        slider(0..=100u8, vol, Message::SetVolume).step(1u8),
        text(format!("{vol}%"))
            .size(12)
            .color(t.text_muted)
            .width(36),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}

fn list<'a>(
    items: Vec<Element<'a, Message>>,
    empty: &'a str,
    t: &'a Theme,
) -> Element<'a, Message> {
    if items.is_empty() {
        return text(empty).size(12).color(t.text_dim).into();
    }
    scrollable(column(items).spacing(6).padding([0, 6]))
        .height(Length::Fixed(250.0))
        .into()
}

pub fn view<'a>(t: &'a Theme, sys: &'a SysInfo, page: Page, d: &'a CcData) -> Element<'a, Message> {
    let (vol, muted) = sys
        .volume
        .as_ref()
        .map(|v| (v.pct, v.muted))
        .unwrap_or((0, false));

    let body: Element<'a, Message> = match page {
        Page::Main => {
            let wifi_sub = if !d.wifi_on {
                "Выкл".to_string()
            } else {
                d.nets
                    .iter()
                    .find(|n| n.active)
                    .map(|n| n.ssid.clone())
                    .or_else(|| sys.wifi_ssid.clone())
                    .unwrap_or_else(|| "Не подключён".into())
            };
            let bt_sub = if !d.bt_available {
                "Нет адаптера".to_string()
            } else if !d.bt_on {
                "Выкл".to_string()
            } else {
                d.bt_devs
                    .iter()
                    .find(|b| b.connected)
                    .map(|b| b.name.clone())
                    .unwrap_or_else(|| "Вкл".into())
            };
            let disp_sub = d
                .brightness
                .map(|b| format!("Яркость {b}%"))
                .unwrap_or_else(|| {
                    if t.dark {
                        "Тёмная тема".into()
                    } else {
                        "Светлая тема".into()
                    }
                });
            let snd_sub = if muted {
                "Без звука".to_string()
            } else {
                format!("{vol}%")
            };
            column![
                text("Пункт управления").size(13).color(t.text_dim),
                row![
                    tile(t, IconKind::Wifi, "Wi-Fi", wifi_sub, d.wifi_on, Page::Wifi),
                    tile(
                        t,
                        IconKind::Bluetooth,
                        "Bluetooth",
                        bt_sub,
                        d.bt_on,
                        Page::Bluetooth
                    ),
                ]
                .spacing(10),
                row![
                    tile(
                        t,
                        IconKind::Monitor,
                        "Дисплей",
                        disp_sub,
                        false,
                        Page::Display
                    ),
                    tile(t, IconKind::Volume, "Звук", snd_sub, false, Page::Sound),
                ]
                .spacing(10),
                volume_row(t, vol, muted),
                row![
                    chip(
                        t,
                        if t.dark {
                            IconKind::Moon
                        } else {
                            IconKind::Sun
                        },
                        if t.dark {
                            "Тёмная тема"
                        } else {
                            "Светлая тема"
                        },
                        Message::ToggleTheme,
                        false
                    ),
                    chip(
                        t,
                        IconKind::Lock,
                        "Блокировка",
                        Message::LockFromCenter,
                        false
                    ),
                ]
                .spacing(10),
                chip(
                    t,
                    IconKind::Image,
                    "Настройки и обои",
                    Message::OpenSettings,
                    true
                ),
            ]
            .spacing(14)
            .into()
        }
        Page::Wifi => {
            let items = d
                .nets
                .iter()
                .map(|n| {
                    let right =
                        format!("{}{}%", if n.secure { "защищена · " } else { "" }, n.signal);
                    item(
                        t,
                        n.ssid.clone(),
                        right,
                        n.active,
                        Message::WifiConnect(n.ssid.clone()),
                    )
                })
                .collect();
            column![
                header(
                    t,
                    "Wi-Fi",
                    Some((d.wifi_on, Message::WifiToggle as fn(bool) -> Message))
                ),
                list(
                    items,
                    if d.wifi_on {
                        "Сети не найдены (нужен NetworkManager)"
                    } else {
                        "Wi-Fi выключен"
                    },
                    t
                ),
                text("Сети с паролем подключаются, если пароль уже сохранён в NetworkManager.")
                    .size(11)
                    .color(t.text_dim),
            ]
            .spacing(12)
            .into()
        }
        Page::Bluetooth => {
            let items = d
                .bt_devs
                .iter()
                .map(|b| {
                    item(
                        t,
                        b.name.clone(),
                        if b.connected {
                            "Подключено".into()
                        } else {
                            String::new()
                        },
                        b.connected,
                        Message::BtConnect(b.mac.clone(), b.connected),
                    )
                })
                .collect();
            let col = column![header(
                t,
                "Bluetooth",
                d.bt_available
                    .then_some((d.bt_on, Message::BtToggle as fn(bool) -> Message))
            )];
            col.push(list(
                items,
                if !d.bt_available {
                    "Адаптер или bluetoothctl не найдены (пакет bluez-utils)"
                } else if d.bt_on {
                    "Сопряжённых устройств нет"
                } else {
                    "Bluetooth выключен"
                },
                t,
            ))
            .spacing(12)
            .into()
        }
        Page::Display => {
            let bright: Element<'a, Message> = match d.brightness {
                Some(b) => row![
                    icons::view(IconKind::Sun, 18.0, t.text),
                    slider(1..=100u8, b.max(1), Message::SetBrightness).step(1u8),
                    text(format!("{b}%")).size(12).color(t.text_muted).width(36),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .into(),
                None => text("Яркость недоступна: установите brightnessctl")
                    .size(12)
                    .color(t.text_dim)
                    .into(),
            };
            column![
                header(t, "Дисплей", None),
                bright,
                chip(
                    t,
                    if t.dark {
                        IconKind::Moon
                    } else {
                        IconKind::Sun
                    },
                    if t.dark {
                        "Тёмная тема"
                    } else {
                        "Светлая тема"
                    },
                    Message::ToggleTheme,
                    false
                ),
                chip(
                    t,
                    IconKind::Monitor,
                    "Масштаб, обои, скругления…",
                    Message::OpenSettings,
                    false
                ),
            ]
            .spacing(14)
            .into()
        }
        Page::Sound => {
            let items = d
                .sinks
                .iter()
                .map(|s| {
                    item(
                        t,
                        s.name.clone(),
                        String::new(),
                        s.default,
                        Message::SetSink(s.id),
                    )
                })
                .collect();
            column![
                header(t, "Звук", None),
                volume_row(t, vol, muted),
                text("Вывод").size(12).color(t.text_dim),
                list(items, "Устройства вывода не найдены (нужен wpctl)", t),
            ]
            .spacing(12)
            .into()
        }
    };

    let r = t.r_bar();
    container(
        container(column![body, Space::new(Length::Fill, Length::Fill)])
            .padding(18)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(t.glass_bg.into()),
                text_color: Some(t.text),
                border: Border {
                    radius: r.into(),
                    width: 1.0,
                    color: t.glass_border,
                },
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

/// Невидимая подложка: любой клик по ней закрывает Control Center.
pub fn backdrop<'a>() -> Element<'a, Message> {
    iced::widget::mouse_area(
        container(Space::new(Length::Fill, Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.004).into()),
                ..Default::default()
            }),
    )
    .on_press(Message::ToggleControlCenter)
    .into()
}
