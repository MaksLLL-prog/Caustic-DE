//! Caustic Settings — графическая замена ручной правке caustic.toml.
use caustic_common::config::CausticConfig;
use caustic_ui::Theme;
use iced::widget::{
    button, column, container, horizontal_space, image as img, row, scrollable, slider, text,
    text_input, toggler, Column, Row,
};
use iced::{Alignment, Border, Color, Element, Length, Size, Task};
use std::path::{Path, PathBuf};

fn main() -> iced::Result {
    iced::application("Настройки Caustic", App::update, App::view)
        .theme(|app| app.theme.iced_theme())
        .default_font(caustic_ui::FONT)
        .window_size(Size::new(780.0, 580.0))
        .run_with(App::new)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Look,
    Wallpaper,
    Shell,
}

#[derive(Debug, Clone)]
enum Msg {
    Tab(Tab),
    Dark(bool),
    Accent(String),
    AccentInput(String),
    Corner(f32),
    ScreenCorner(f32),
    Border(f32),
    Intensity(f32),
    Speed(f32),
    Shadow(f32),
    BarH(f32),
    DockH(f32),
    AutoHide(bool),
    Commit,
    Wallpaper(String),
    WallpaperInput(String),
    Thumb(PathBuf, Option<(u32, u32, Vec<u8>)>),
}

struct App {
    cfg: CausticConfig,
    theme: Theme,
    tab: Tab,
    accent_input: String,
    wall_input: String,
    gallery: Vec<(PathBuf, Option<img::Handle>)>,
    status: String,
}

const ACCENTS: [&str; 7] = [
    "#38BDF8", "#818CF8", "#C084FC", "#F472B6", "#FB7185", "#34D399", "#FBBF24",
];

impl App {
    fn new() -> (Self, Task<Msg>) {
        let cfg =
            CausticConfig::load_from_file(&CausticConfig::default_path()).unwrap_or_else(|_| {
                toml::from_str(include_str!("../../../config/caustic.toml"))
                    .expect("builtin config")
            });
        let files = find_wallpapers();
        let tasks: Vec<Task<Msg>> = files
            .iter()
            .map(|p| {
                let p = p.clone();
                Task::perform(
                    async move {
                        let t = thumb(&p);
                        (p, t)
                    },
                    |(p, t)| Msg::Thumb(p, t),
                )
            })
            .collect();
        let app = App {
            theme: Theme::from_config(&cfg),
            accent_input: cfg.appearance.accent_color.clone(),
            wall_input: cfg.appearance.wallpaper.clone(),
            gallery: files.into_iter().map(|p| (p, None)).collect(),
            cfg,
            tab: Tab::Look,
            status: String::new(),
        };
        (app, Task::batch(tasks))
    }

    fn save(&mut self) {
        self.theme = Theme::from_config(&self.cfg);
        self.status = match write_config(&self.cfg) {
            Ok(()) => "Сохранено — применяется сразу".into(),
            Err(e) => format!("Ошибка сохранения: {e}"),
        };
    }

    fn update(&mut self, msg: Msg) -> Task<Msg> {
        let a = &mut self.cfg.appearance;
        match msg {
            Msg::Tab(t) => self.tab = t,
            Msg::Dark(d) => {
                a.theme_mode = if d { "dark" } else { "light" }.into();
                self.save();
            }
            Msg::Accent(c) => {
                a.accent_color = c.clone();
                self.accent_input = c;
                self.save();
            }
            Msg::AccentInput(s) => {
                let ok = s.len() == 7
                    && s.starts_with('#')
                    && s[1..].chars().all(|c| c.is_ascii_hexdigit());
                self.accent_input = s.clone();
                if ok {
                    a.accent_color = s.to_uppercase();
                    self.save();
                }
            }
            // Ползунки меняют значение сразу, а на диск пишут на отпускание (Commit).
            Msg::Corner(v) => a.corner_radius = v.round(),
            Msg::ScreenCorner(v) => a.screen_corner_radius = v.round(),
            Msg::Border(v) => a.border_width = v.round(),
            Msg::Intensity(v) => a.caustic_intensity = (v * 100.0).round() / 100.0,
            Msg::Speed(v) => a.caustic_speed = (v * 100.0).round() / 100.0,
            Msg::Shadow(v) => self.cfg.shaders.shadow_elevation = v.round(),
            Msg::BarH(v) => self.cfg.shell.bar_height = v.round() as u32,
            Msg::DockH(v) => self.cfg.shell.dock_height = v.round() as u32,
            Msg::AutoHide(b) => {
                self.cfg.shell.dock_auto_hide = b;
                self.save();
            }
            Msg::Commit => self.save(),
            Msg::Wallpaper(p) => {
                a.wallpaper = p.clone();
                self.wall_input = p;
                self.save();
            }
            Msg::WallpaperInput(s) => {
                self.wall_input = s.clone();
                if s.is_empty() || Path::new(&s).is_file() {
                    a.wallpaper = s;
                    self.save();
                }
            }
            Msg::Thumb(p, t) => {
                if let Some(slot) = self.gallery.iter_mut().find(|(q, _)| *q == p) {
                    slot.1 = t.map(|(w, h, px)| img::Handle::from_rgba(w, h, px));
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Msg> {
        let t = &self.theme;
        let tabs = [
            (Tab::Look, "Оформление"),
            (Tab::Wallpaper, "Обои"),
            (Tab::Shell, "Оболочка"),
        ]
        .into_iter()
        .fold(
            column![text("Настройки").size(20).color(t.text)].spacing(6),
            |col, (tab, name)| {
                let on = self.tab == tab;
                col.push(
                    button(text(name).size(14))
                        .width(Length::Fill)
                        .padding([8, 14])
                        .on_press(Msg::Tab(tab))
                        .style(move |_, _| button::Style {
                            background: on.then(|| t.accent_a(0.18).into()),
                            text_color: if on { t.accent } else { t.text_muted },
                            border: Border {
                                radius: t.r_small().into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        }),
                )
            },
        );
        let sidebar = container(tabs.padding(16))
            .width(190)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(
                    if t.dark {
                        Color::from_rgba(0.0, 0.0, 0.0, 0.28)
                    } else {
                        t.tint(0.06)
                    }
                    .into(),
                ),
                ..Default::default()
            });

        let body: Element<_> = match self.tab {
            Tab::Look => self.look(),
            Tab::Wallpaper => self.wallpapers(),
            Tab::Shell => self.shell(),
        };
        let footer = text(&self.status).size(12).color(t.text_dim);
        row![
            sidebar,
            column![
                scrollable(container(body).padding(24)).height(Length::Fill),
                container(footer).padding([6, 24])
            ]
        ]
        .into()
    }

    fn card<'a>(&'a self, title: &'a str, content: Column<'a, Msg>) -> Element<'a, Msg> {
        let t = &self.theme;
        container(column![text(title).size(13).color(t.text_dim), content.spacing(14)].spacing(12))
            .padding(18)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(t.tint(0.045).into()),
                border: Border {
                    radius: t.r_tile().into(),
                    width: 1.0,
                    color: t.glass_border,
                },
                ..Default::default()
            })
            .into()
    }

    fn look(&self) -> Element<'_, Msg> {
        let a = &self.cfg.appearance;
        let t = &self.theme;
        let swatches = ACCENTS.iter().fold(Row::new().spacing(10), |r, hex| {
            let c = parse(hex);
            let on = a.accent_color.eq_ignore_ascii_case(hex);
            r.push(
                button(horizontal_space())
                    .width(28)
                    .height(28)
                    .on_press(Msg::Accent((*hex).into()))
                    .style(move |_, _| button::Style {
                        background: Some(c.into()),
                        border: Border {
                            radius: 14.0.into(),
                            width: if on { 3.0 } else { 0.0 },
                            color: Color::WHITE,
                        },
                        ..Default::default()
                    }),
            )
        });
        column![
            self.card(
                "Тема",
                column![
                    toggler(a.theme_mode != "light")
                        .label("Тёмная тема")
                        .on_toggle(Msg::Dark),
                    swatches,
                    row![
                        text("Свой цвет").size(13).color(t.text_muted),
                        text_input("#38BDF8", &self.accent_input)
                            .on_input(Msg::AccentInput)
                            .width(120)
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                ]
            ),
            self.card(
                "Скругления и рамки",
                column![
                    self.slider(
                        "Углы окон",
                        a.corner_radius,
                        0.0..=28.0,
                        1.0,
                        Msg::Corner,
                        "px"
                    ),
                    self.slider(
                        "Углы экрана",
                        a.screen_corner_radius,
                        0.0..=40.0,
                        1.0,
                        Msg::ScreenCorner,
                        "px"
                    ),
                    self.slider(
                        "Толщина рамки",
                        a.border_width,
                        0.0..=4.0,
                        1.0,
                        Msg::Border,
                        "px"
                    ),
                    self.slider(
                        "Тень окон",
                        self.cfg.shaders.shadow_elevation,
                        0.0..=60.0,
                        1.0,
                        Msg::Shadow,
                        "px"
                    ),
                ]
            ),
            self.card(
                "Каустика",
                column![
                    self.slider(
                        "Яркость",
                        a.caustic_intensity,
                        0.0..=2.0,
                        0.05,
                        Msg::Intensity,
                        ""
                    ),
                    self.slider(
                        "Скорость",
                        a.caustic_speed,
                        0.0..=3.0,
                        0.05,
                        Msg::Speed,
                        "×"
                    ),
                ]
            ),
        ]
        .spacing(16)
        .into()
    }

    fn shell(&self) -> Element<'_, Msg> {
        let s = &self.cfg.shell;
        column![self.card(
            "Панель и док",
            column![
                self.slider(
                    "Высота панели",
                    s.bar_height as f32,
                    28.0..=56.0,
                    1.0,
                    Msg::BarH,
                    "px"
                ),
                self.slider(
                    "Высота дока",
                    s.dock_height as f32,
                    44.0..=96.0,
                    1.0,
                    Msg::DockH,
                    "px"
                ),
                toggler(s.dock_auto_hide)
                    .label("Автоскрытие дока")
                    .on_toggle(Msg::AutoHide),
                text("Высота панели и дока применяется после перезапуска caustic-shell.")
                    .size(12)
                    .color(self.theme.text_dim),
            ]
        ),]
        .into()
    }

    fn wallpapers(&self) -> Element<'_, Msg> {
        let t = &self.theme;
        let cur = &self.cfg.appearance.wallpaper;
        let tile = |label: &str, handle: Option<&img::Handle>, value: String| {
            let on = *cur == value;
            let inner: Element<Msg> = match handle {
                Some(h) => img(h.clone())
                    .width(Length::Fill)
                    .height(84)
                    .content_fit(iced::ContentFit::Cover)
                    .into(),
                None => container(text(label.to_string()).size(12).color(t.text_muted))
                    .center(Length::Fill)
                    .height(84)
                    .style(move |_| container::Style {
                        background: Some(t.tint(0.06).into()),
                        ..Default::default()
                    })
                    .into(),
            };
            button(inner)
                .padding(3)
                .width(Length::Fill)
                .on_press(Msg::Wallpaper(value))
                .style(move |_, _| button::Style {
                    background: None,
                    border: Border {
                        radius: t.r_small().into(),
                        width: if on { 2.0 } else { 1.0 },
                        color: if on { t.accent } else { t.glass_border },
                    },
                    ..Default::default()
                })
        };
        let mut cells: Vec<Element<Msg>> = vec![tile("Каустика", None, String::new()).into()];
        for (p, h) in &self.gallery {
            cells.push(tile("…", h.as_ref(), p.to_string_lossy().into_owned()).into());
        }
        let mut grid = Column::new().spacing(10);
        while !cells.is_empty() {
            let take = cells.len().min(3);
            let mut r = Row::new().spacing(10);
            for c in cells.drain(..take) {
                r = r.push(container(c).width(Length::FillPortion(1)));
            }
            grid = grid.push(r);
        }
        let hint = if self.gallery.is_empty() {
            "Картинки не найдены. Положите файлы в ~/Pictures/Wallpapers или укажите путь ниже."
        } else {
            "Картинки из ~/Pictures, ~/Pictures/Wallpapers и /usr/share/backgrounds."
        };
        column![
            self.card("Обои", column![text(hint).size(12).color(t.text_dim), grid]),
            self.card(
                "Свой файл",
                column![text_input("/путь/к/картинке.jpg", &self.wall_input)
                    .on_input(Msg::WallpaperInput)]
            ),
        ]
        .spacing(16)
        .into()
    }

    fn slider<'a>(
        &self,
        label: &'a str,
        value: f32,
        range: std::ops::RangeInclusive<f32>,
        step: f32,
        on: fn(f32) -> Msg,
        unit: &'a str,
    ) -> Element<'a, Msg> {
        let t = &self.theme;
        row![
            text(label).size(13).color(t.text_muted).width(130),
            slider(range, value, on).step(step).on_release(Msg::Commit),
            text(format!(
                "{}{}",
                if step < 1.0 {
                    format!("{value:.2}")
                } else {
                    format!("{value:.0}")
                },
                unit
            ))
            .size(13)
            .color(t.text)
            .width(56)
            .align_x(iced::alignment::Horizontal::Right),
        ]
        .spacing(14)
        .align_y(Alignment::Center)
        .into()
    }
}

fn parse(hex: &str) -> Color {
    let h = hex.trim_start_matches('#');
    let v = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(255) as f32 / 255.0;
    if h.len() == 6 {
        Color::from_rgb(v(0), v(2), v(4))
    } else {
        Color::WHITE
    }
}

/// Атомарная запись с резервной копией: правка не должна оставлять битый конфиг.
fn write_config(cfg: &CausticConfig) -> anyhow::Result<()> {
    let path = CausticConfig::default_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if path.exists() {
        let _ = std::fs::copy(&path, path.with_extension("toml.bak"));
    }
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, toml::to_string_pretty(cfg)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

fn find_wallpapers() -> Vec<PathBuf> {
    let home = dirs::home_dir().unwrap_or_default();
    let dirs = [
        home.join("Pictures/Wallpapers"),
        home.join("Pictures"),
        home.join(".local/share/caustic/wallpapers"),
        PathBuf::from("/usr/share/backgrounds"),
    ];
    let mut out = Vec::new();
    for d in dirs {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                let ext = p
                    .extension()
                    .and_then(|x| x.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") && !out.contains(&p) {
                    out.push(p);
                }
            }
        }
    }
    out.sort();
    out.truncate(60);
    out
}

fn thumb(p: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let im = image::open(p).ok()?.thumbnail(320, 180).to_rgba8();
    Some((im.width(), im.height(), im.into_raw()))
}
