use crate::backend::udev::apply_vrr_property;
use crate::state::CausticState;
use anyhow::Result;
use calloop::{generic::Generic, Interest, LoopHandle, Mode, PostAction};
use caustic_common::ipc::{IpcCodec, IpcFrame, IpcRequest, IpcResponse};
use smithay::output::Scale;
use std::os::unix::net::UnixListener;
use std::path::Path;
use tracing::info;

pub fn register_ipc_source(
    loop_handle: &LoopHandle<'static, CausticState>,
    socket_path: &Path,
) -> Result<()> {
    if socket_path.exists() {
        let _ = std::fs::remove_file(socket_path);
    }

    let listener = UnixListener::bind(socket_path)?;
    listener.set_nonblocking(true)?;
    info!("IPC сервер слушает {}", socket_path.display());

    loop_handle
        .insert_source(
            Generic::new(listener, Interest::READ, Mode::Level),
            |_, listener, state| {
                while let Ok((mut stream, _)) = listener.accept() {
                    if let Ok(req) = IpcFrame::read_message::<IpcRequest>(&mut stream) {
                        let resp = handle_request(state, req);
                        let _ = IpcFrame::write_message(&mut stream, &resp, IpcCodec::Bincode);
                    }
                }
                Ok(PostAction::Continue)
            },
        )
        .map_err(|e| anyhow::anyhow!("IPC insert_source: {}", e.error))?;

    Ok(())
}

/// Запуск команды через `sh -c`: раскрываются `~` и кавычки, PATH ищется как в терминале.
/// Потомок наследует WAYLAND_DISPLAY композитора (выставлен в main).
pub fn spawn_command(cmd: &str) {
    match std::process::Command::new("sh")
        .arg("-c")
        .arg(format!("exec {cmd}"))
        .stdin(std::process::Stdio::null())
        .spawn()
    {
        Ok(mut child) => {
            info!("Запуск приложения: {cmd} (pid {})", child.id());
            let cmd = cmd.to_string();
            // Ждём завершения в отдельном потоке: нет зомби и видна причина падения.
            std::thread::spawn(move || match child.wait() {
                Ok(st) if !st.success() => tracing::warn!(
                    "`{cmd}` завершилась со статусом {st} (127 — программа не найдена в PATH)"
                ),
                Err(e) => tracing::warn!("`{cmd}`: ошибка ожидания: {e}"),
                _ => {}
            });
        }
        Err(e) => tracing::warn!("Не удалось запустить `{cmd}`: {e}"),
    }
}

fn handle_request(state: &mut CausticState, req: IpcRequest) -> IpcResponse {
    match req {
        IpcRequest::GetState => IpcResponse::State(state.snapshot()),
        IpcRequest::SwitchWorkspace(id) => {
            state.switch_workspace(id);
            IpcResponse::State(state.snapshot())
        }
        IpcRequest::SetLayout(mode) => {
            state.layout_mode = mode;
            IpcResponse::State(state.snapshot())
        }
        IpcRequest::ToggleFloating => {
            state.layout_mode = match state.layout_mode {
                caustic_common::LayoutMode::Tiling => caustic_common::LayoutMode::Floating,
                caustic_common::LayoutMode::Floating => caustic_common::LayoutMode::Tiling,
            };
            IpcResponse::State(state.snapshot())
        }
        IpcRequest::SetXkbLayout(layout) => {
            state.active_xkb_layout = layout;
            IpcResponse::State(state.snapshot())
        }
        IpcRequest::SetOutputConfig { name, scale, vrr } => {
            if let Some(rt) = state.outputs.iter_mut().find(|o| o.output.name() == name) {
                if let Some(s) = scale {
                    rt.scale = s;
                    rt.output
                        .change_current_state(None, None, Some(Scale::Fractional(s)), None);
                }
                if let Some(v) = vrr {
                    rt.vrr = v;
                    apply_vrr_property(&name, v);
                }
            }
            IpcResponse::State(state.snapshot())
        }
        IpcRequest::CaptureScreenshot {
            region,
            pipewire_stream,
        } => {
            if pipewire_stream {
                let next = !state.screencopy.is_recording();
                state.screencopy.toggle_pipewire_stream(next);
                return IpcResponse::State(state.snapshot());
            }
            match state.screencopy.capture_region(region) {
                Ok((path, width, height)) => IpcResponse::ScreenshotSaved {
                    path,
                    width,
                    height,
                },
                Err(e) => IpcResponse::Error(e.to_string()),
            }
        }
        IpcRequest::LockSession => {
            state.lock_controller.lock();
            IpcResponse::State(state.snapshot())
        }
        IpcRequest::UnlockWithPassword(password) => {
            let user = std::env::var("USER").unwrap_or_else(|_| "arch".to_string());
            let unlocked = state
                .lock_controller
                .verify_pam_and_unlock(&user, &password);
            IpcResponse::UnlockResult { unlocked }
        }
        IpcRequest::UpdateShader(uniforms) => {
            state.config.appearance.corner_radius = uniforms.corner_radius;
            state.config.shaders.blur_radius = uniforms.blur_radius;
            state.config.shaders.blur_passes = uniforms.blur_passes;
            state.config.shaders.specular_strength = uniforms.specular_strength;
            state.config.shaders.shadow_elevation = uniforms.shadow_elevation;
            IpcResponse::State(state.snapshot())
        }
        IpcRequest::Spawn(cmd) => {
            // Роли дока (`@terminal`, `@files`, …) разворачиваются в установленные программы.
            match caustic_common::launcher::resolve(&cmd) {
                Ok(resolved) => spawn_command(&resolved),
                Err(why) => tracing::warn!("Запуск `{cmd}`: {why}"),
            }
            IpcResponse::Ok
        }
        IpcRequest::FocusApp(app_id) => {
            state.focus_app(&app_id);
            IpcResponse::Ok
        }
        IpcRequest::ReloadConfig => {
            if let Ok(fresh) = caustic_common::CausticConfig::load_from_file(
                &caustic_common::CausticConfig::default_path(),
            ) {
                state.config = fresh;
            }
            IpcResponse::State(state.snapshot())
        }
        _ => IpcResponse::Ok,
    }
}
