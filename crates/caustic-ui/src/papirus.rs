//! Поиск иконок приложений в теме Papirus (если установлена); иначе остаются встроенные.
use iced::widget::svg;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

static CACHE: Mutex<Option<HashMap<String, Option<svg::Handle>>>> = Mutex::new(None);

fn roots() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(h) = dirs::home_dir() {
        v.push(h.join(".local/share/icons"));
        v.push(h.join(".icons"));
    }
    v.push(PathBuf::from("/usr/share/icons"));
    v
}

fn find(name: &str) -> Option<PathBuf> {
    for root in roots() {
        for theme in ["Papirus-Dark", "Papirus", "Papirus-Light"] {
            for size in ["64x64", "48x48", "32x32", "symbolic"] {
                let p = root
                    .join(theme)
                    .join(size)
                    .join("apps")
                    .join(format!("{name}.svg"));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

/// Первая найденная иконка из списка имён (freedesktop-имена: `system-file-manager`, …).
pub fn handle(names: &[&str]) -> Option<svg::Handle> {
    let key = names.join("|");
    let mut guard = CACHE.lock().ok()?;
    let cache = guard.get_or_insert_with(HashMap::new);
    cache
        .entry(key)
        .or_insert_with(|| {
            names
                .iter()
                .find_map(|n| find(n))
                .map(svg::Handle::from_path)
        })
        .clone()
}
