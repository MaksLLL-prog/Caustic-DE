use anyhow::Result;
use caustic_common::ipc::{
    default_socket_path, IpcCodec, IpcFrame, IpcRequest, IpcResponse, SnapshotState,
};
use std::os::unix::net::UnixStream;

pub async fn fetch_snapshot() -> Result<SnapshotState> {
    let mut stream = UnixStream::connect(default_socket_path())?;
    IpcFrame::write_message(&mut stream, &IpcRequest::GetState, IpcCodec::Bincode)?;
    match IpcFrame::read_message::<IpcResponse>(&mut stream)? {
        IpcResponse::State(snap) => Ok(snap),
        _ => anyhow::bail!("Неожиданный ответ IPC"),
    }
}

pub fn send_workspace(id: u8) -> Result<()> {
    let mut stream = UnixStream::connect(default_socket_path())?;
    IpcFrame::write_message(
        &mut stream,
        &IpcRequest::SwitchWorkspace(id),
        IpcCodec::Bincode,
    )?;
    Ok(())
}

pub fn toggle_floating() -> Result<()> {
    let mut stream = UnixStream::connect(default_socket_path())?;
    IpcFrame::write_message(&mut stream, &IpcRequest::ToggleFloating, IpcCodec::Bincode)?;
    Ok(())
}

pub fn lock_session() -> Result<()> {
    let mut stream = UnixStream::connect(default_socket_path())?;
    IpcFrame::write_message(&mut stream, &IpcRequest::LockSession, IpcCodec::Bincode)?;
    Ok(())
}

pub fn spawn_app(cmd: &str) -> Result<()> {
    let mut stream = UnixStream::connect(default_socket_path())?;
    IpcFrame::write_message(
        &mut stream,
        &IpcRequest::Spawn(cmd.to_string()),
        IpcCodec::Bincode,
    )?;
    Ok(())
}

pub fn focus_app(app_id: &str) -> Result<()> {
    let mut stream = UnixStream::connect(default_socket_path())?;
    IpcFrame::write_message(
        &mut stream,
        &IpcRequest::FocusApp(app_id.to_string()),
        IpcCodec::Bincode,
    )?;
    Ok(())
}
