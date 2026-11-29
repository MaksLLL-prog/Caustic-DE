use anyhow::Result;
use zbus::{proxy, Connection};

#[proxy(
    interface = "org.freedesktop.UPower.Device",
    default_service = "org.freedesktop.UPower",
    default_path = "/org/freedesktop/UPower/devices/DisplayDevice"
)]
trait UPowerDevice {
    #[zbus(property)]
    fn percentage(&self) -> zbus::Result<f64>;

    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait NetworkManager {
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
}

#[allow(dead_code)]
pub struct SystemStatus {
    pub battery_percent: f64,
    pub network_online: bool,
}

#[allow(dead_code)]
pub async fn query_system_status() -> Result<SystemStatus> {
    let conn = Connection::system().await?;
    let upower = UPowerDeviceProxy::new(&conn).await?;
    let nm = NetworkManagerProxy::new(&conn).await?;

    let battery_percent = upower.percentage().await.unwrap_or(100.0);
    let nm_state = nm.state().await.unwrap_or(70);

    Ok(SystemStatus {
        battery_percent,
        network_online: nm_state >= 70,
    })
}
