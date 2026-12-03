//! Подбор установленных программ для пунктов дока. Пункты задаются «ролями» (`@terminal`,
//! `@files`, …): для каждой берётся первая программа из списка, найденная в PATH.
//! TUI-программы (btop, nvim) запускаются внутри найденного терминала.

use std::os::unix::fs::PermissionsExt;

fn in_path(bin: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|dir| {
            dir.join(bin)
                .metadata()
                .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
        })
    })
}

/// Первая команда из списка, чей исполняемый файл (первое слово) есть в PATH.
fn first(cmds: &[&'static str]) -> Option<&'static str> {
    cmds.iter()
        .copied()
        .find(|c| c.split_whitespace().next().is_some_and(in_path))
}

/// (программа, ключ «выполнить команду»)
const TERMINALS: [(&str, &str); 8] = [
    ("foot", ""),
    ("alacritty", "-e"),
    ("kitty", ""),
    ("wezterm", "start --"),
    ("konsole", "-e"),
    ("xfce4-terminal", "-x"),
    ("gnome-terminal", "--"),
    ("xterm", "-e"),
];

/// Терминал, при необходимости сразу с командой внутри.
fn terminal(inner: &str) -> Option<String> {
    let (bin, flag) = TERMINALS.iter().find(|(b, _)| in_path(b))?;
    Some(format!("{bin} {flag} {inner}").trim().replace("  ", " "))
}

const GUI_EDITORS: [&str; 5] = [
    "mousepad",
    "gnome-text-editor",
    "kate",
    "gedit",
    "featherpad",
];
const TUI_EDITORS: [&str; 4] = ["nvim", "vim", "nano", "vi"];

fn config_path() -> String {
    std::env::var("HOME")
        .map(|h| format!("{h}/.config/caustic/caustic.toml"))
        .unwrap_or_else(|_| "caustic.toml".to_string())
}

/// Превращает роль из дока в готовую команду либо объясняет, чего не хватает.
pub fn resolve(spec: &str) -> Result<String, String> {
    let missing = |what: &str, pkgs: &str| {
        Err(format!(
            "не найдено: {what}. Установите, например: sudo pacman -S {pkgs}"
        ))
    };
    match spec {
        "@terminal" => {
            terminal("").ok_or_else(|| "не найден терминал (sudo pacman -S foot)".into())
        }
        "@files" => match first(&["thunar", "nautilus", "dolphin", "pcmanfm", "nemo"]) {
            Some(c) => Ok(c.to_string()),
            None => missing("файловый менеджер", "thunar"),
        },
        "@editor" => match first(&GUI_EDITORS) {
            Some(c) => Ok(c.to_string()),
            None => match first(&TUI_EDITORS).and_then(terminal) {
                Some(c) => Ok(c),
                None => missing("текстовый редактор", "mousepad"),
            },
        },
        "@monitor" => first(&["btop", "htop", "top"])
            .and_then(terminal)
            .ok_or_else(|| "нужны монитор (btop/htop) и терминал: sudo pacman -S btop foot".into()),
        "@settings" => {
            // Графические настройки: рядом с текущим бинарником или в PATH.
            if let Some(exe) = std::env::current_exe()
                .ok()
                .and_then(|e| e.parent().map(|d| d.join("caustic-settings")))
                .filter(|p| p.is_file())
            {
                return Ok(format!(
                    "'{}'",
                    exe.to_string_lossy().replace('\'', "'\\''")
                ));
            }
            if first(&["caustic-settings"]).is_some() {
                return Ok("caustic-settings".to_string());
            }
            let path = config_path();
            if let Some(c) = first(&TUI_EDITORS).and_then(|ed| terminal(&format!("{ed} {path}"))) {
                Ok(c)
            } else if let Some(c) = first(&GUI_EDITORS) {
                Ok(format!("{c} {path}"))
            } else {
                missing("редактор для конфига", "mousepad")
            }
        }
        "@launcher" => first(&[
            "fuzzel",
            "wofi --show drun",
            "rofi -show drun",
            "tofi-drun",
            "bemenu-run",
        ])
        .map(str::to_string)
        .ok_or_else(|| "не найден лаунчер: sudo pacman -S fuzzel".into()),
        other => Ok(other.to_string()),
    }
}
