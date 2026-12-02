use std::process::Command;

/// Громкость выходного устройства по умолчанию (0–100 %) через WirePlumber.
pub fn set_default_sink_volume(volume_pct: u8) {
    let v = format!("{:.2}", f32::from(volume_pct.min(100)) / 100.0);
    let _ = Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &v])
        .spawn();
}

pub fn toggle_mute() {
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
        .spawn();
}
