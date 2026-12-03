use crate::protocols::{screencopy::ScreencopyController, session_lock::SessionLockController};
use anyhow::Result;
use calloop::{LoopHandle, LoopSignal};
use caustic_common::{
    ipc::OutputSnapshot, protocol::VrrMode, protocol::WindowSnapshot, CausticConfig, LayoutMode,
    ShaderUniforms, SnapshotState, WorkspaceId,
};
use smithay::{
    desktop::{Space, Window},
    input::{keyboard::XkbConfig, Seat, SeatState},
    output::Output,
    reexports::wayland_server::{Display, DisplayHandle},
    utils::{Logical, Point},
    wayland::{
        compositor::{with_states, CompositorState},
        dmabuf::{DmabufGlobal, DmabufState},
        fractional_scale::FractionalScaleManagerState,
        output::OutputManagerState,
        selection::data_device::DataDeviceState,
        session_lock::SessionLockManagerState,
        shell::{
            wlr_layer::WlrLayerShellState,
            xdg::{decoration::XdgDecorationState, XdgShellState, XdgToplevelSurfaceData},
        },
        shm::ShmState,
        socket::ListeningSocketSource,
        viewporter::ViewporterState,
    },
};
use std::time::Instant;

pub struct OutputRuntime {
    pub output: Output,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
    pub scale: f64,
    pub vrr: VrrMode,
}

#[derive(Debug, Clone)]
pub struct AppRecord {
    pub app_id: String,
    pub pid: u32,
    /// Командная строка процесса (из /proc) — по ней приложение перезапускается.
    pub cmd: String,
}

pub struct CausticState {
    pub display_handle: DisplayHandle,
    pub loop_handle: LoopHandle<'static, Self>,
    pub loop_signal: LoopSignal,
    pub start_time: Instant,
    pub config: CausticConfig,
    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    pub layer_shell_state: WlrLayerShellState,
    #[allow(dead_code)]
    pub xdg_decoration_state: XdgDecorationState,
    #[allow(dead_code)]
    pub output_manager_state: OutputManagerState,
    #[allow(dead_code)]
    pub fractional_scale_state: FractionalScaleManagerState,
    #[allow(dead_code)]
    pub viewporter_state: ViewporterState,
    pub dmabuf_state: DmabufState,
    #[allow(dead_code)]
    pub dmabuf_global: Option<DmabufGlobal>,
    pub session_lock_state: SessionLockManagerState,
    pub data_device_state: DataDeviceState,
    pub shm_state: ShmState,
    pub seat_state: SeatState<Self>,
    pub seat: Seat<Self>,
    pub pointer_location: Point<f64, Logical>,
    pub space: Space<Window>,
    /// окна неактивных рабочих столов: (стол, окно, положение)
    /// Перетаскивание начато по запросу клиента: отпускание кнопки нужно передать ему.
    pub drag_release_to_client: bool,
    /// Super физически нажат (защита от «залипшего» модификатора при потере фокуса окна).
    pub super_down: bool,
    pub primary_selection_state:
        smithay::wayland::selection::primary_selection::PrimarySelectionState,
    pub xdg_activation_state: smithay::wayland::xdg_activation::XdgActivationState,
    /// Размер и позиция окна до разворачивания.
    pub restore: Vec<(
        smithay::desktop::Window,
        smithay::utils::Point<i32, smithay::utils::Logical>,
        smithay::utils::Size<i32, smithay::utils::Logical>,
    )>,
    /// Реестр приложений (App ≠ Window): живёт, пока жив процесс, даже без окон.
    pub apps: Vec<AppRecord>,
    pub popups: smithay::desktop::PopupManager,
    /// Окна, которым отправлен запрос закрытия: если клиент не ответил — завершаем принудительно.
    /// Окна, которые только что появились (открытие, возврат на стол): плавное проявление.
    pub appear: Vec<(smithay::desktop::Window, Instant)>,
    pub closing: Vec<(smithay::desktop::Window, Instant)>,
    pub parked: Vec<(WorkspaceId, Window, Point<i32, Logical>)>,
    pub drag: Option<crate::window_mgmt::Drag>,
    pub outputs: Vec<OutputRuntime>,
    pub active_workspace: WorkspaceId,
    pub layout_mode: LayoutMode,
    pub active_xkb_layout: String,
    pub lock_controller: SessionLockController,
    pub screencopy: ScreencopyController,
}

impl CausticState {
    pub fn new(
        display: &Display<Self>,
        loop_handle: LoopHandle<'static, Self>,
        loop_signal: LoopSignal,
        config: CausticConfig,
    ) -> Result<Self> {
        let display_handle = display.handle();
        let compositor_state = CompositorState::new::<Self>(&display_handle);
        let xdg_shell_state = XdgShellState::new::<Self>(&display_handle);
        let layer_shell_state = WlrLayerShellState::new::<Self>(&display_handle);
        let xdg_decoration_state = XdgDecorationState::new::<Self>(&display_handle);
        let output_manager_state = OutputManagerState::new_with_xdg_output::<Self>(&display_handle);
        let fractional_scale_state = FractionalScaleManagerState::new::<Self>(&display_handle);
        let viewporter_state = ViewporterState::new::<Self>(&display_handle);
        let dmabuf_state = DmabufState::new();
        let session_lock_state = SessionLockManagerState::new::<Self, _>(&display_handle, |_| true);
        let data_device_state = DataDeviceState::new::<Self>(&display_handle);
        let primary_selection_state =
            smithay::wayland::selection::primary_selection::PrimarySelectionState::new::<Self>(
                &display_handle,
            );
        let xdg_activation_state =
            smithay::wayland::xdg_activation::XdgActivationState::new::<Self>(&display_handle);
        let shm_state = ShmState::new::<Self>(&display_handle, vec![]);
        let mut seat_state = SeatState::new();
        let mut seat = seat_state.new_wl_seat(&display_handle, "seat0");
        let xkb = XkbConfig {
            rules: &config.input.xkb_rules,
            model: &config.input.xkb_model,
            layout: &config.input.xkb_layout,
            variant: "",
            options: Some(config.input.xkb_options.clone()),
        };
        seat.add_keyboard(xkb, 200, 25)?;
        seat.add_pointer();

        let layout_mode = config.general.default_layout;
        let pam_service = config.lockscreen.pam_service.clone();
        let pw_node = config.screencopy.pipewire_node_name.clone();

        Ok(Self {
            display_handle,
            loop_handle,
            loop_signal,
            start_time: Instant::now(),
            config,
            compositor_state,
            xdg_shell_state,
            layer_shell_state,
            xdg_decoration_state,
            output_manager_state,
            fractional_scale_state,
            viewporter_state,
            dmabuf_state,
            dmabuf_global: None,
            session_lock_state,
            data_device_state,
            shm_state,
            seat_state,
            seat,
            pointer_location: (0.0, 0.0).into(),
            space: Space::default(),
            drag_release_to_client: false,
            super_down: false,
            primary_selection_state,
            xdg_activation_state,
            restore: Vec::new(),
            apps: Vec::new(),
            popups: smithay::desktop::PopupManager::default(),
            appear: Vec::new(),
            closing: Vec::new(),
            parked: Vec::new(),
            drag: None,
            outputs: vec![],
            active_workspace: 1,
            layout_mode,
            active_xkb_layout: "us".to_string(),
            lock_controller: SessionLockController::new(pam_service),
            screencopy: ScreencopyController::new(pw_node),
        })
    }

    pub fn bind_wayland_socket(&self, _display: &Display<Self>) -> Result<String> {
        let source = ListeningSocketSource::new_auto()?;
        let socket_name = source.socket_name().to_string_lossy().into_owned();
        self.loop_handle
            .insert_source(source, |client_stream, _, state| {
                let _ = state
                    .display_handle
                    .insert_client(client_stream, std::sync::Arc::new(ClientState::default()));
            })
            .map_err(|e| anyhow::anyhow!("Wayland socket insert_source: {}", e.error))?;
        Ok(socket_name)
    }

    /// Окно, которому сейчас отдан фокус клавиатуры.
    pub fn is_focused(&self, window: &Window) -> bool {
        let Some(focus) = self.seat.get_keyboard().and_then(|k| k.current_focus()) else {
            return false;
        };
        window.toplevel().is_some_and(|t| t.wl_surface() == &focus)
    }

    /// (app_id, title) окна из xdg-toplevel.
    pub(crate) fn window_identity(window: &Window) -> (String, String) {
        window
            .toplevel()
            .map(|t| {
                with_states(t.wl_surface(), |states| {
                    states
                        .data_map
                        .get::<XdgToplevelSurfaceData>()
                        .and_then(|d| d.lock().ok())
                        .map(|a| {
                            (
                                a.app_id.clone().unwrap_or_default(),
                                a.title.clone().unwrap_or_default(),
                            )
                        })
                        .unwrap_or_default()
                })
            })
            .unwrap_or_default()
    }

    pub fn snapshot(&self) -> SnapshotState {
        let mut windows: Vec<WindowSnapshot> = self
            .space
            .elements()
            .enumerate()
            .map(|(i, w)| {
                let (app_id, title) = Self::window_identity(w);
                let g = self.space.element_geometry(w).unwrap_or_default();
                WindowSnapshot {
                    id: i as u64,
                    app_id,
                    title,
                    workspace: self.active_workspace,
                    floating: self.layout_mode == LayoutMode::Floating,
                    focused: self.is_focused(w),
                    geometry: [g.loc.x, g.loc.y, g.size.w, g.size.h],
                }
            })
            .collect();
        let visible = windows.len();
        for (k, (ws, w, loc)) in self.parked.iter().enumerate() {
            let (app_id, title) = Self::window_identity(w);
            let size = w.geometry().size;
            windows.push(WindowSnapshot {
                id: (visible + k) as u64,
                app_id,
                title,
                workspace: *ws,
                floating: true,
                focused: false,
                geometry: [loc.x, loc.y, size.w, size.h],
            });
        }
        let focused_title = windows
            .iter()
            .find(|w| w.focused)
            .map(|w| w.title.clone())
            .filter(|t| !t.is_empty());

        let apps = self
            .apps
            .iter()
            .map(|a| caustic_common::ipc::AppSnapshot {
                app_id: a.app_id.clone(),
                pid: a.pid,
                windows: windows
                    .iter()
                    .filter(|w| w.app_id.eq_ignore_ascii_case(&a.app_id))
                    .count() as u32,
            })
            .collect();

        SnapshotState {
            apps,
            active_workspace: self.active_workspace,
            layout: self.layout_mode,
            xkb_layout: self.active_xkb_layout.clone(),
            locked: self.lock_controller.is_locked(),
            screencasting: self.screencopy.is_recording(),
            focused_title,
            outputs: self
                .outputs
                .iter()
                .map(|o| OutputSnapshot {
                    name: o.output.name(),
                    width: o.width,
                    height: o.height,
                    refresh_hz: o.refresh_hz,
                    scale: o.scale,
                    vrr: o.vrr,
                })
                .collect(),
            workspaces: (1..=5)
                .map(|id| caustic_common::protocol::WorkspaceSnapshot {
                    id,
                    active: id == self.active_workspace,
                    window_count: windows.iter().filter(|w| w.workspace == id).count(),
                })
                .collect(),
            windows,
            shaders: ShaderUniforms {
                corner_radius: self.config.appearance.corner_radius,
                blur_radius: self.config.shaders.blur_radius,
                blur_passes: self.config.shaders.blur_passes,
                specular_strength: self.config.shaders.specular_strength,
                shadow_elevation: self.config.shaders.shadow_elevation,
            },
        }
    }

    pub fn flush_clients(&mut self) {
        let _ = self.display_handle.flush_clients();
    }
}

#[derive(Default)]
pub struct ClientState {
    pub compositor_state: smithay::wayland::compositor::CompositorClientState,
}

impl smithay::reexports::wayland_server::backend::ClientData for ClientState {
    fn initialized(&self, _client_id: smithay::reexports::wayland_server::backend::ClientId) {}
    fn disconnected(
        &self,
        _client_id: smithay::reexports::wayland_server::backend::ClientId,
        _reason: smithay::reexports::wayland_server::backend::DisconnectReason,
    ) {
    }
}
