use crate::protocol::{LayoutMode, VrrMode, WindowSnapshot, WorkspaceId, WorkspaceSnapshot};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IpcCodec {
    Json,
    Bincode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShaderUniforms {
    pub corner_radius: f32,
    pub blur_radius: f32,
    pub blur_passes: u32,
    pub specular_strength: f32,
    pub shadow_elevation: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputSnapshot {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
    pub scale: f64,
    pub vrr: VrrMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IpcRequest {
    GetState,
    SwitchWorkspace(WorkspaceId),
    SetLayout(LayoutMode),
    ToggleFloating,
    FocusWindow(u64),
    /// Вывести окна приложения (по app_id) на передний план, переключив стол при необходимости.
    FocusApp(String),
    CloseFocused,
    SetXkbLayout(String),
    UpdateShader(ShaderUniforms),
    SetOutputConfig {
        name: String,
        scale: Option<f64>,
        vrr: Option<VrrMode>,
    },
    CaptureScreenshot {
        region: Option<[i32; 4]>,
        pipewire_stream: bool,
    },
    LockSession,
    UnlockWithPassword(String),
    Spawn(String),
    ReloadConfig,
    SubscribeEvents,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotState {
    pub active_workspace: WorkspaceId,
    pub layout: LayoutMode,
    pub xkb_layout: String,
    pub locked: bool,
    pub screencasting: bool,
    pub focused_title: Option<String>,
    pub outputs: Vec<OutputSnapshot>,
    pub workspaces: Vec<WorkspaceSnapshot>,
    pub windows: Vec<WindowSnapshot>,
    /// Реестр приложений: процессы, запущенные с графическим окном, в том числе уже без окон.
    pub apps: Vec<AppSnapshot>,
    pub shaders: ShaderUniforms,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSnapshot {
    pub app_id: String,
    pub pid: u32,
    pub windows: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IpcResponse {
    Ok,
    State(SnapshotState),
    Event(SnapshotState),
    ScreenshotSaved {
        path: String,
        width: u32,
        height: u32,
    },
    UnlockResult {
        unlocked: bool,
    },
    Error(String),
}

pub fn default_socket_path() -> PathBuf {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    runtime.join("caustic-ipc.sock")
}

pub struct IpcFrame;

impl IpcFrame {
    pub fn write_message<T: Serialize>(
        stream: &mut impl Write,
        msg: &T,
        codec: IpcCodec,
    ) -> Result<()> {
        let payload = match codec {
            IpcCodec::Json => serde_json::to_vec(msg)?,
            IpcCodec::Bincode => bincode::serialize(msg)?,
        };
        let header = [codec as u8];
        let len = (payload.len() as u32).to_le_bytes();
        stream.write_all(&header)?;
        stream.write_all(&len)?;
        stream.write_all(&payload)?;
        stream.flush()?;
        Ok(())
    }

    pub fn read_message<T: for<'de> Deserialize<'de>>(stream: &mut impl Read) -> Result<T> {
        let mut header = [0u8; 1];
        stream.read_exact(&mut header)?;
        let mut len_buf = [0u8; 4];
        stream.read_exact(&mut len_buf)?;
        let len = u32::from_le_bytes(len_buf) as usize;
        let mut payload = vec![0u8; len];
        stream.read_exact(&mut payload)?;

        let msg = if header[0] == IpcCodec::Json as u8 {
            serde_json::from_slice(&payload)?
        } else {
            bincode::deserialize(&payload)?
        };
        Ok(msg)
    }
}
