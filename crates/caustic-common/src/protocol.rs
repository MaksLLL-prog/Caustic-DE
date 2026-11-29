use serde::{Deserialize, Serialize};

pub type WorkspaceId = u8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LayoutMode {
    Tiling,
    Floating,
}

impl Default for LayoutMode {
    fn default() -> Self {
        Self::Tiling
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendKind {
    Auto,
    Udev,
    Winit,
}

impl Default for BackendKind {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VrrMode {
    On,
    OnDemand,
    Off,
}

impl Default for VrrMode {
    fn default() -> Self {
        Self::OnDemand
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSnapshot {
    pub id: u64,
    pub app_id: String,
    pub title: String,
    pub workspace: WorkspaceId,
    pub floating: bool,
    pub focused: bool,
    pub geometry: [i32; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceSnapshot {
    pub id: WorkspaceId,
    pub active: bool,
    pub window_count: usize,
}
