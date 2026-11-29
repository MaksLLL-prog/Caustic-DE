//! Реальные данные для панели: батарея (sysfs), громкость (wpctl), Wi-Fi (nmcli).
//! Если источника нет (настольный ПК, нет NetworkManager и т.п.) значение `None`,
//! и соответствующий индикатор в панели просто не показывается.

use tokio::process::Command;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Battery {
    pub pct: u8,
    pub charging: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Volume {
    pub pct: u8,
    pub muted: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SysInfo {
    pub battery: Option<Battery>,
    pub volume: Option<Volume>,
    pub wifi_ssid: Option<String>,
}

pub async fn read() -> SysInfo {
    let (volume, wifi_ssid) = tokio::join!(read_volume(), read_wifi_ssid());
    SysInfo {
        battery: read_battery(),
        volume,
        wifi_ssid,
    }
}

fn read_battery() -> Option<Battery> {
    let dir = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in dir.flatten() {
        let path = entry.path();
        let is_battery = std::fs::read_to_string(path.join("type"))
            .map(|t| t.trim() == "Battery")
            .unwrap_or(false);
        if !is_battery {
            continue;
        }
        let pct: u8 = std::fs::read_to_string(path.join("capacity"))
            .ok()?
            .trim()
            .parse::<u8>()
            .ok()?
            .min(100);
        let charging = std::fs::read_to_string(path.join("status"))
            .map(|s| matches!(s.trim(), "Charging" | "Full"))
            .unwrap_or(false);
        return Some(Battery { pct, charging });
    }
    None
}

/// `wpctl get-volume @DEFAULT_AUDIO_SINK@` → "Volume: 0.68" или "Volume: 0.68 [MUTED]"
async fn read_volume() -> Option<Volume> {
    let out = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
        .await
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    let value: f32 = text.split_whitespace().nth(1)?.parse().ok()?;
    Some(Volume {
        pct: (value * 100.0).round().clamp(0.0, 150.0) as u8,
        muted: text.contains("[MUTED]"),
    })
}

/// `nmcli -t -f active,ssid dev wifi` → строки вида "yes:MyNetwork"
async fn read_wifi_ssid() -> Option<String> {
    let out = Command::new("nmcli")
        .args(["-t", "-f", "active,ssid", "dev", "wifi"])
        .output()
        .await
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout)
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("yes:"))
        .map(|s| s.replace("\\:", ":"))
        .filter(|s| !s.is_empty())
}
