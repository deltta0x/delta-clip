//! RustyFiles appearance and lifecycle support for the optional add-on build.
use serde_json::Value;
use std::path::PathBuf;

pub const ENABLED: bool = cfg!(feature = "rustyfiles-addon");

fn look_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("RUSTYFILES_LOOK") {
        return Some(PathBuf::from(path));
    }
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.parent()?.parent()?.join("look.json"))
}

pub fn look() -> Option<Value> {
    if !ENABLED { return None; }
    let bytes = std::fs::read(look_path()?).ok()?;
    if bytes.len() > 65536 { return None; }
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    (value["version"] == 1).then_some(value)
}

pub fn dark() -> Option<bool> {
    if !ENABLED { return None; }
    if let Some(look) = look() {
        return match look["theme"].as_str()? {
            "dark" | "black" => Some(true),
            "light" => Some(false),
            _ => None,
        };
    }
    let args: Vec<_> = std::env::args().collect();
    match args.windows(2).find(|a| a[0] == "--theme")?.get(1)?.as_str() {
        "dark" | "black" => Some(true),
        "light" => Some(false),
        _ => None,
    }
}

pub fn accent() -> Option<u32> {
    let look = look()?;
    let value = look["accent"].as_str()?.strip_prefix('#')?;
    if value.len() != 6 && value.len() != 8 { return None; }
    u32::from_str_radix(value.get(..6)?, 16).ok()
}

/// Finish the replay engine before the host removes the add-on directory.
pub fn before_remove() {
    if !ENABLED || !std::env::args().any(|a| a == "--uninstall") { return; }
    crate::ui::engine(crate::app::WM_PREPARE_UPDATE, 0);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(115);
    while crate::ui::engine_exists() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}
