//! Данные и действия Control Center: Wi-Fi (nmcli), Bluetooth (bluetoothctl),
//! яркость (brightnessctl), звук (wpctl). Каждая программа необязательна: нет — раздел пуст.
use tokio::process::Command;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Net {
    pub ssid: String,
    pub signal: u8,
    pub secure: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BtDev {
    pub mac: String,
    pub name: String,
    pub connected: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sink {
    pub id: u32,
    pub name: String,
    pub default: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CcData {
    pub wifi_on: bool,
    pub nets: Vec<Net>,
    pub bt_available: bool,
    pub bt_on: bool,
    pub bt_devs: Vec<BtDev>,
    pub brightness: Option<u8>,
    pub sinks: Vec<Sink>,
}

async fn out(prog: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(prog).args(args).output().await.ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

pub async fn read() -> CcData {
    let (wifi, bt, bright, sinks) =
        tokio::join!(read_wifi(), read_bt(), read_brightness(), read_sinks());
    CcData {
        wifi_on: wifi.0,
        nets: wifi.1,
        bt_available: bt.0,
        bt_on: bt.1,
        bt_devs: bt.2,
        brightness: bright,
        sinks,
    }
}

/// Выполняет команду и затем перечитывает состояние.
pub async fn run_then_read(prog: &'static str, args: Vec<String>) -> CcData {
    let _ = Command::new(prog).args(&args).output().await;
    read().await
}

/// Делит строку `nmcli -t` по неэкранированным `:`.
fn split_terse(line: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut esc = false;
    for c in line.chars() {
        if esc {
            parts.last_mut().unwrap().push(c);
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == ':' {
            parts.push(String::new());
        } else {
            parts.last_mut().unwrap().push(c);
        }
    }
    parts
}

async fn read_wifi() -> (bool, Vec<Net>) {
    let on = out("nmcli", &["radio", "wifi"])
        .await
        .map(|s| s.trim() == "enabled")
        .unwrap_or(false);
    if !on {
        return (false, vec![]);
    }
    let mut nets: Vec<Net> = Vec::new();
    if let Some(list) = out(
        "nmcli",
        &[
            "-t",
            "-f",
            "IN-USE,SSID,SIGNAL,SECURITY",
            "dev",
            "wifi",
            "list",
        ],
    )
    .await
    {
        for line in list.lines() {
            let f = split_terse(line);
            if f.len() < 4 || f[1].is_empty() {
                continue;
            }
            if nets.iter().any(|n| n.ssid == f[1]) {
                continue;
            }
            nets.push(Net {
                active: f[0].trim() == "*",
                ssid: f[1].clone(),
                signal: f[2].trim().parse().unwrap_or(0),
                secure: !f[3].trim().is_empty() && f[3].trim() != "--",
            });
        }
    }
    nets.sort_by(|a, b| b.active.cmp(&a.active).then(b.signal.cmp(&a.signal)));
    nets.truncate(8);
    (true, nets)
}

async fn read_bt() -> (bool, bool, Vec<BtDev>) {
    let Some(show) = out("bluetoothctl", &["show"]).await else {
        return (false, false, vec![]);
    };
    if !show.contains("Controller") {
        return (false, false, vec![]);
    }
    let on = show.contains("Powered: yes");
    let mut devs = Vec::new();
    if on {
        if let Some(list) = out("bluetoothctl", &["devices"]).await {
            for line in list.lines().take(8) {
                let mut it = line.splitn(3, ' ');
                if it.next() != Some("Device") {
                    continue;
                }
                let (Some(mac), Some(name)) = (it.next(), it.next()) else {
                    continue;
                };
                let connected = out("bluetoothctl", &["info", mac])
                    .await
                    .is_some_and(|i| i.contains("Connected: yes"));
                devs.push(BtDev {
                    mac: mac.into(),
                    name: name.into(),
                    connected,
                });
            }
        }
    }
    devs.sort_by(|a, b| b.connected.cmp(&a.connected));
    (true, on, devs)
}

async fn read_brightness() -> Option<u8> {
    // «устройство,класс,текущая,процент%,максимум»
    let s = out("brightnessctl", &["-m"]).await?;
    s.split(',')
        .nth(3)?
        .trim()
        .trim_end_matches('%')
        .parse()
        .ok()
}

async fn read_sinks() -> Vec<Sink> {
    let Some(s) = out("wpctl", &["status"]).await else {
        return vec![];
    };
    let mut sinks = Vec::new();
    let mut inside = false;
    for raw in s.lines() {
        let line: String = raw
            .chars()
            .map(|c| if "│├└─".contains(c) { ' ' } else { c })
            .collect();
        let t = line.trim();
        if t.starts_with("Sinks:") {
            inside = true;
            continue;
        }
        if inside {
            if t.is_empty() {
                break;
            }
            let default = t.starts_with('*');
            let t = t.trim_start_matches('*').trim();
            if let Some((id, rest)) = t.split_once('.') {
                if let Ok(id) = id.trim().parse::<u32>() {
                    let name = rest
                        .split(" [vol")
                        .next()
                        .unwrap_or(rest)
                        .trim()
                        .to_string();
                    sinks.push(Sink { id, name, default });
                }
            }
        }
    }
    sinks
}
