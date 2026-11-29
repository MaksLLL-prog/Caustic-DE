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

    let settings = MainSettings {
        layer_settings: LayerShellSettings {
            size: Some((0, 44)),
            exclusive_zone: 44,
            anchor: Anchor::Top | Anchor::Left | Anchor::Right,
            layer: Layer::Top,
            start_mode: StartMode::Active,
            ..Default::default()
        },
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
    volume_pct: u8,
    wifi_ssid: String,
    battery_pct: u8,
    clock_label: String,
    dock_id: Option<Id>,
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
    Tick,
    SnapshotLoaded(SnapshotState, String),
}

impl CausticShell {
    fn boot() -> (Self, Task<Message>) {
        let dock_id = Id::unique();
        let spawn_dock = Task::done(Message::NewLayerShell {
            settings: NewLayerShellSettings {
                size: Some((380, 64)),
                exclusive_zone: Some(74),
                anchor: Anchor::Bottom,
                layer: Layer::Top,
                margin: Some((0, 0, 10, 0)),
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
                volume_pct: 68,
                wifi_ssid: "Arch-5GHz".to_string(),
                battery_pct: 92,
                clock_label: read_clock_label(),
                dock_id: Some(dock_id),
            },
            Task::batch([spawn_dock, initial_fetch]),
        )
    }

    fn namespace(&self) -> String {
        "caustic-shell".to_string()
    }

    fn style(&self, _theme: &iced::Theme) -> iced_layershell::Appearance {
        iced_layershell::Appearance {
            background_color: Color::TRANSPARENT,
            text_color: Color::from_rgb8(230, 237, 243),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::time::every(std::time::Duration::from_secs(2)).map(|_| Message::Tick)
    }

    fn remove_id(&mut self, id: Id) {
        if self.dock_id == Some(id) {
            self.dock_id = None;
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
                self.volume_pct = vol;
                services::audio::set_default_sink_volume(vol);
                Task::none()
            }
            Message::SpawnApp(cmd) => {
                let _ = ipc_client::spawn_app(&cmd);
                Task::none()
            }
            Message::Tick => Task::perform(fetch_state_and_clock(), |(snap, clock)| {
                Message::SnapshotLoaded(snap, clock)
            }),
            Message::SnapshotLoaded(snap, clock) => {
                self.snapshot = Some(snap);
                self.clock_label = clock;
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn view(&self, id: Id) -> Element<'_, Message> {
        if self.dock_id == Some(id) {
            return ui::dock::view(self.snapshot.as_ref());
        }
        ui::topbar::view(
            self.snapshot.as_ref(),
            self.volume_pct,
            &self.wifi_ssid,
            self.battery_pct,
            &self.clock_label,
        )
    }
}

async fn fetch_state_and_clock() -> (SnapshotState, String) {
    let snap = ipc_client::fetch_snapshot()
        .await
        .unwrap_or_else(|_| default_snapshot());
    (snap, read_clock_label())
}

fn read_clock_label() -> String {
    std::process::Command::new("date")
        .arg("+%a, %d %b %H:%M")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Arch Wayland".to_string())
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
