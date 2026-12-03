mod backend;
mod handlers;
mod input;
mod ipc_server;
mod protocols;
mod render;
mod state;
mod window_mgmt;

use anyhow::Result;
use calloop::{generic::Generic, EventLoop, Interest, Mode, PostAction};
use caustic_common::{protocol::BackendKind, CausticConfig, ConfigWatcher};
use clap::Parser;
use smithay::reexports::wayland_server::Display;
use tracing::{info, warn};

#[derive(Parser)]
#[command(name = "caustic-comp", about = "Caustic DE Pure Wayland Compositor")]
struct Args {
    /// Выбор бэкенда: auto, udev (DRM/KMS), winit (окно отладки)
    #[arg(long, default_value = "auto")]
    backend: String,
    /// Отключить автозапуск caustic-shell при старте композитора
    #[arg(long, default_value_t = false)]
    no_shell: bool,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("caustic_comp=info,smithay=warn")
        .init();

    let args = Args::parse();
    info!("Запуск Caustic DE Compositor (чистый Wayland, без XWayland)");

    let config_path = CausticConfig::default_path();
    let config = CausticConfig::load_from_file(&config_path).unwrap_or_else(|_| {
        toml::from_str(include_str!("../../../config/caustic.toml"))
            .expect("Встроенный конфиг корректен")
    });

    let mut event_loop: EventLoop<state::CausticState> = EventLoop::try_new()?;
    let display: Display<state::CausticState> = Display::new()?;
    let mut state = state::CausticState::new(
        &display,
        event_loop.handle(),
        event_loop.get_signal(),
        config.clone(),
    )?;

    let use_winit = match args.backend.as_str() {
        "winit" => true,
        "udev" => false,
        _ => match config.general.backend {
            BackendKind::Winit => true,
            BackendKind::Udev => false,
            BackendKind::Auto => {
                std::env::var_os("WAYLAND_DISPLAY").is_some()
                    || std::env::var_os("DISPLAY").is_some()
            }
        },
    };

    let socket_name = state.bind_wayland_socket(&display)?;

    event_loop
        .handle()
        .insert_source(
            Generic::new(display, Interest::READ, Mode::Level),
            |_, display, comp_state| {
                // SAFETY: display остаётся живым в источнике calloop на протяжении цикла событий
                unsafe {
                    if let Err(err) = display.get_mut().dispatch_clients(comp_state) {
                        warn!("Ошибка dispatch Wayland клиентов: {err}");
                    }
                }
                Ok(PostAction::Continue)
            },
        )
        .map_err(|e| anyhow::anyhow!("Display insert_source: {}", e.error))?;

    let ipc_path = caustic_common::ipc::default_socket_path();
    ipc_server::register_ipc_source(&event_loop.handle(), &ipc_path)?;

    let loop_signal = event_loop.get_signal();
    // Watcher только помечает конфиг «изменённым»; настоящая перезагрузка — в цикле событий ниже,
    // иначе правки из caustic-settings не попадали бы в состояние композитора.
    let config_dirty = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let dirty_flag = std::sync::Arc::clone(&config_dirty);
    let reload_path = config_path.clone();
    let _watcher = ConfigWatcher::start(config_path, move |_updated| {
        dirty_flag.store(true, std::sync::atomic::Ordering::SeqCst);
        loop_signal.wakeup();
    })
    .ok();

    if use_winit {
        info!("Активирован вложенный winit-бэкенд (режим отладки без выхода в TTY)");
        backend::winit::init_winit_backend(&mut event_loop, &mut state)?;
    } else {
        info!("Активирован DRM/KMS + libinput бэкенд (udev)");
        backend::udev::init_udev_backend(&mut event_loop, &mut state)?;
    }

    // Переключаем WAYLAND_DISPLAY на собственный сокет только ПОСЛЕ инициализации winit-хоста
    std::env::set_var("WAYLAND_DISPLAY", &socket_name);
    // Принудительно отключаем X11/XWayland для всех дочерних клиентов
    std::env::remove_var("DISPLAY");

    let mut shell_child = if !args.no_shell && std::env::var_os("CAUSTIC_NO_AUTO_SHELL").is_none() {
        spawn_shell_sibling(&socket_name)
    } else {
        None
    };

    info!("Wayland-сокет готов: {}", socket_name);
    event_loop.run(
        Some(std::time::Duration::from_millis(250)),
        &mut state,
        |comp_state| {
            if config_dirty.swap(false, std::sync::atomic::Ordering::SeqCst) {
                match CausticConfig::load_from_file(&reload_path) {
                    Ok(fresh) => comp_state.config = fresh,
                    Err(err) => warn!("Конфиг не применён: {err:#}"),
                }
            }
            comp_state.space.refresh();
            comp_state.popups.cleanup();
            comp_state.reap_closing();
            comp_state.flush_clients();
        },
    )?;

    if let Some(mut child) = shell_child.take() {
        let _ = child.kill();
    }

    Ok(())
}

fn spawn_shell_sibling(wayland_display: &str) -> Option<std::process::Child> {
    let sibling = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("caustic-shell")));

    let bin = match sibling {
        Some(ref path) if path.exists() => path.as_os_str().to_owned(),
        _ => std::ffi::OsString::from("caustic-shell"),
    };

    match std::process::Command::new(&bin)
        .env("WAYLAND_DISPLAY", wayland_display)
        .env_remove("DISPLAY")
        .spawn()
    {
        Ok(child) => {
            info!("Запущена оболочка caustic-shell (PID {})", child.id());
            Some(child)
        }
        Err(err) => {
            warn!("Не удалось автозапустить caustic-shell: {err}");
            None
        }
    }
}
