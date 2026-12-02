use crate::protocol::{BackendKind, LayoutMode, VrrMode};
use anyhow::{Context, Result};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use tracing::{info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CausticConfig {
    pub general: GeneralConfig,
    pub layout: LayoutConfig,
    pub appearance: AppearanceConfig,
    pub shaders: ShaderConfig,
    pub lockscreen: LockscreenConfig,
    pub screencopy: ScreencopyConfig,
    #[serde(default)]
    pub outputs: Vec<OutputConfig>,
    pub input: InputConfig,
    pub shell: ShellConfig,
    pub keybinds: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub pure_wayland: bool,
    #[serde(default)]
    pub backend: BackendKind,
    pub default_layout: LayoutMode,
    pub animations: bool,
    pub ipc_socket: String,
    pub ipc_codec: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    pub gaps_inner: u32,
    pub gaps_outer: u32,
    pub master_ratio: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceConfig {
    #[serde(default = "default_theme_mode")]
    pub theme_mode: String,
    pub corner_radius: f32,
    pub border_width: f32,
    pub accent_color: String,
    pub active_border: String,
    pub inactive_border: String,
    #[serde(default = "default_caustic_speed")]
    pub caustic_speed: f32,
    /// Яркость линий каустики на фоне (1.0 — по умолчанию, 0.0 — без каустики).
    #[serde(default = "default_caustic_speed")]
    pub caustic_intensity: f32,
    /// Путь к картинке обоев; пустая строка — живая каустика.
    #[serde(default)]
    pub wallpaper: String,
    /// Радиус скругления углов экрана (0 — выключено).
    #[serde(default = "default_screen_corner_radius")]
    pub screen_corner_radius: f32,
}

fn default_screen_corner_radius() -> f32 {
    14.0
}

fn default_theme_mode() -> String {
    "dark".to_string()
}

fn default_caustic_speed() -> f32 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShaderConfig {
    pub blur_enabled: bool,
    pub blur_radius: f32,
    pub blur_passes: u32,
    pub specular_strength: f32,
    pub shadow_elevation: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockscreenConfig {
    pub pam_service: String,
    pub blur_passes: u32,
    pub grace_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreencopyConfig {
    pub pipewire_node_name: String,
    pub include_cursor: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    pub name: String,
    pub mode: String,
    pub position: [i32; 2],
    pub scale: f64,
    pub vrr: VrrMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    pub xkb_rules: String,
    pub xkb_model: String,
    pub xkb_layout: String,
    pub xkb_options: String,
    pub tap_to_click: bool,
    pub natural_scroll: bool,
    pub accel_profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShellConfig {
    pub bar_height: u32,
    pub dock_height: u32,
    pub dock_auto_hide: bool,
    pub pipewire_step: u8,
}

impl CausticConfig {
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("caustic")
            .join("caustic.toml")
    }

    pub fn load_from_file(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("Не удалось прочитать конфиг {}", path.display()))?;
        let parsed: Self = toml::from_str(&raw)
            .with_context(|| format!("Ошибка синтаксиса TOML в {}", path.display()))?;
        Ok(parsed)
    }
}

pub struct ConfigWatcher {
    _watcher: RecommendedWatcher,
    pub shared: Arc<RwLock<CausticConfig>>,
}

impl ConfigWatcher {
    pub fn start(
        path: PathBuf,
        on_reload: impl Fn(&CausticConfig) + Send + Sync + 'static,
    ) -> Result<Self> {
        let initial = CausticConfig::load_from_file(&path)?;
        let shared = Arc::new(RwLock::new(initial));
        let shared_ref = Arc::clone(&shared);
        let watched_path = path.clone();

        let mut watcher =
            notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
                if let Ok(event) = res {
                    if matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_)) {
                        match CausticConfig::load_from_file(&watched_path) {
                            Ok(next_cfg) => {
                                if let Ok(mut guard) = shared_ref.write() {
                                    *guard = next_cfg.clone();
                                }
                                info!("Конфиг горячо перезагружен");
                                on_reload(&next_cfg);
                            }
                            Err(err) => warn!("Ошибка при hot-reload конфига: {err:#}"),
                        }
                    }
                }
            })?;

        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        watcher.watch(parent, RecursiveMode::NonRecursive)?;

        Ok(Self {
            _watcher: watcher,
            shared,
        })
    }
}
