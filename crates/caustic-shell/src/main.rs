mod ipc_client;
mod services;
mod ui;

use anyhow::Result;
use caustic_common::{LayoutMode, SnapshotState};
use iced::window::Id;
use iced::{Color, Element, Subscription, Task};
use iced_layershell::build_pattern::{daemon, MainSettings};
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings};
use iced_layershell::settings::{LayerShellSettings, StartMode};
use iced_layershell::to_layer_message;

fn main() -> Result<()> {
    tracing_subscriber::fmt().init();

    let theme = ui::Theme::load();
    let settings = MainSettings {
        layer_settings: LayerShellSettings {
            size: Some((0, theme.bar_surface_h())),
            exclusive_zone: theme.bar_exclusive(),
            anchor: Anchor::Top | Anchor::Left | Anchor::Right,
            layer: Layer::Top,
            start_mode: StartMode::Active,
            ..Default::default()
        },
        default_font: ui::FONT,
        ..Default::default()
    };

    daemon(
        CausticShell::namespace,
        CausticShell::update,
        CausticShell::view,
        CausticShell::remove_id,
    )
    .style(CausticShell::style)
    .subscription(CausticShell::subscription)
    .settings(settings)
    .run_with(CausticShell::boot)?;

    Ok(())
}

struct CausticShell {
    snapshot: Option<SnapshotState>,
    sys: services::sysinfo::SysInfo,
    theme: ui::Theme,
    config_mtime: Option<std::time::SystemTime>,
    clock_label: String,
    dock_id: Option<Id>,
    cc_id: Option<Id>,
}

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Message {
    SwitchWorkspace(u8),
    ToggleLayout,
    LockSession,
    SetVolume(u8),
    SpawnApp(String),
    ToggleControlCenter,
    ToggleMute,
    ToggleTheme,
    OpenSettings,
    LockFromCenter,
    Tick,
    SnapshotLoaded(SnapshotState, String),
    SysInfoLoaded(services::sysinfo::SysInfo),
}

impl CausticShell {
    fn boot() -> (Self, Task<Message>) {
        let theme = ui::Theme::load();
        let dock_id = Id::unique();
        let spawn_dock = Task::done(Message::NewLayerShell {
            settings: NewLayerShellSettings {
                size: Some((theme.dock_surface_w(), theme.dock_surface_h())),
                exclusive_zone: Some(theme.dock_exclusive()),
                anchor: Anchor::Bottom,
                layer: Layer::Top,
                margin: Some((0, 0, 0, 0)),
                keyboard_interactivity: KeyboardInteractivity::None,
                use_last_output: false,
                ..Default::default()
            },
            id: dock_id,
        });
        let initial_fetch = Task::perform(fetch_state_and_clock(), |(snap, clock)| {
            Message::SnapshotLoaded(snap, clock)
        });

        (
            Self {
                snapshot: None,
                sys: Default::default(),
                theme,
                config_mtime: config_mtime(),
                clock_label: read_clock_label(),
                dock_id: Some(dock_id),
                cc_id: None,
            },
            Task::batch([
                spawn_dock,
                initial_fetch,
                Task::perform(services::sysinfo::read(), Message::SysInfoLoaded),
            ]),
        )
    }

    fn namespace(&self) -> String {
        "caustic-shell".to_string()
    }

    fn style(&self, _theme: &iced::Theme) -> iced_layershell::Appearance {
        iced_layershell::Appearance {
            background_color: Color::TRANSPARENT,
            text_color: self.theme.text,
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::time::every(std::time::Duration::from_secs(2)).map(|_| Message::Tick)
    }

    /// Горячая перезагрузка оформления из caustic.toml. Размеры поверхностей (bar_height,
    /// dock_height) заданы при старте, поэтому их смена применяется после перезапуска оболочки.
    fn reload_theme_if_changed(&mut self) {
        let mtime = config_mtime();
        if mtime == self.config_mtime {
            return;
        }
        self.config_mtime = mtime;
        let mut next = ui::Theme::load();
        next.bar_h = self.theme.bar_h;
        next.tile = self.theme.tile;
        self.theme = next;
    }

    fn remove_id(&mut self, id: Id) {
        if self.dock_id == Some(id) {
            self.dock_id = None;
        }
        if self.cc_id == Some(id) {
            self.cc_id = None;
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SwitchWorkspace(id) => {
                let _ = ipc_client::send_workspace(id);
                Task::perform(fetch_state_and_clock(), |(snap, clock)| {
                    Message::SnapshotLoaded(snap, clock)
                })
            }
            Message::ToggleLayout => {
                let _ = ipc_client::toggle_floating();
                Task::perform(fetch_state_and_clock(), |(snap, clock)| {
                    Message::SnapshotLoaded(snap, clock)
                })
            }
            Message::LockSession => {
                let _ = ipc_client::lock_session();
                Task::none()
            }
            Message::SetVolume(vol) => {
                self.sys.volume = Some(services::sysinfo::Volume {
                    pct: vol,
                    muted: false,
                });
                services::audio::set_default_sink_volume(vol);
                Task::none()
            }
            Message::SpawnApp(spec) => {
                match services::launcher::resolve(&spec) {
                    Ok(cmd) => {
                        if let Err(e) = ipc_client::spawn_app(&cmd) {
                            eprintln!("caustic-shell: не удалось отправить запуск `{cmd}`: {e}");
                        }
                    }
                    Err(why) => eprintln!("caustic-shell: {why}"),
                }
                Task::none()
            }
            Message::ToggleControlCenter => {
                if let Some(id) = self.cc_id.take() {
                    return Task::done(Message::RemoveWindow(id));
                }
                let id = Id::unique();
                self.cc_id = Some(id);
                Task::done(Message::NewLayerShell {
                    settings: NewLayerShellSettings {
                        size: Some((ui::control_center::WIDTH, ui::control_center::HEIGHT)),
                        exclusive_zone: None,
                        anchor: Anchor::Top | Anchor::Right,
                        layer: Layer::Overlay,
                        // зона панели уже вычтена композитором, поэтому отступ сверху небольшой
                        margin: Some((2, 8, 0, 0)),
                        keyboard_interactivity: KeyboardInteractivity::None,
                        use_last_output: false,
                        ..Default::default()
                    },
                    id,
                })
            }
            Message::ToggleMute => {
                services::audio::toggle_mute();
                if let Some(v) = self.sys.volume.as_mut() {
                    v.muted = !v.muted;
                }
                Task::none()
            }
            Message::ToggleTheme => {
                toggle_theme_in_config();
                self.reload_theme_if_changed();
                Task::none()
            }
            Message::OpenSettings => {
                let close = self.cc_id.take().map(|id| Task::done(Message::RemoveWindow(id)));
                let _ = self.update(Message::SpawnApp("@settings".into()));
                close.unwrap_or_else(Task::none)
            }
            Message::LockFromCenter => {
                let _ = ipc_client::lock_session();
                Task::none()
            }
            Message::Tick => {
                self.reload_theme_if_changed();
                Task::batch([
                    Task::perform(fetch_state_and_clock(), |(snap, clock)| {
                        Message::SnapshotLoaded(snap, clock)
                    }),
                    Task::perform(services::sysinfo::read(), Message::SysInfoLoaded),
                ])
            }
            Message::SysInfoLoaded(info) => {
                self.sys = info;
                Task::none()
            }
            Message::SnapshotLoaded(snap, clock) => {
                self.snapshot = Some(snap);
                self.clock_label = clock;
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn view(&self, id: Id) -> Element<'_, Message> {
        if self.cc_id == Some(id) {
            return ui::control_center::view(&self.theme, &self.sys);
        }
        if self.dock_id == Some(id) {
            return ui::dock::view(&self.theme, self.snapshot.as_ref());
        }
        ui::topbar::view(
            &self.theme,
            self.snapshot.as_ref(),
            &self.sys,
            &self.clock_label,
        )
    }
}

/// Переключает dark/light в caustic.toml; композитор и оболочка подхватывают изменение сами.
fn toggle_theme_in_config() {
    let path = caustic_common::CausticConfig::default_path();
    if let Ok(mut cfg) = caustic_common::CausticConfig::load_from_file(&path) {
        cfg.appearance.theme_mode = if cfg.appearance.theme_mode == "light" { "dark" } else { "light" }.into();
        if let Ok(raw) = toml::to_string_pretty(&cfg) {
            let tmp = path.with_extension("toml.tmp");
            if std::fs::write(&tmp, raw).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }
}

fn config_mtime() -> Option<std::time::SystemTime> {
    std::fs::metadata(caustic_common::CausticConfig::default_path())
        .and_then(|m| m.modified())
        .ok()
}

async fn fetch_state_and_clock() -> (SnapshotState, String) {
    let snap = ipc_client::fetch_snapshot()
        .await
        .unwrap_or_else(|_| default_snapshot());
    (snap, read_clock_label())
}

/// Дата на русском без зависимости от системной локали: берём числовые поля из `date`.
fn read_clock_label() -> String {
    const DAYS: [&str; 7] = ["вс", "пн", "вт", "ср", "чт", "пт", "сб"];
    const MONTHS: [&str; 12] = [
        "янв", "фев", "мар", "апр", "мая", "июн", "июл", "авг", "сен", "окт", "ноя", "дек",
    ];

    std::process::Command::new("date")
        .arg("+%w %d %m %H:%M")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|raw| {
            let mut it = raw.split_whitespace();
            let wd: usize = it.next()?.parse().ok()?;
            let day: u32 = it.next()?.parse().ok()?;
            let month: usize = it.next()?.parse().ok()?;
            let time = it.next()?;
            Some(format!(
                "{}, {} {} {}",
                DAYS.get(wd)?,
                day,
                MONTHS.get(month.checked_sub(1)?)?,
                time
            ))
        })
        .unwrap_or_else(|| "Caustic".to_string())
}

fn default_snapshot() -> SnapshotState {
    SnapshotState {
        active_workspace: 1,
        layout: LayoutMode::Tiling,
        xkb_layout: "us".to_string(),
        locked: false,
        screencasting: false,
        focused_title: None,
        outputs: vec![],
        workspaces: vec![],
        windows: vec![],
        shaders: caustic_common::ShaderUniforms {
            corner_radius: 12.0,
            blur_radius: 10.0,
            blur_passes: 3,
            specular_strength: 0.24,
            shadow_elevation: 18.0,
        },
    }
}
