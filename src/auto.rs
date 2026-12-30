//! Automatic clean-up of old clips, and "replay only while a game runs".

use crate::config::Config;
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::*;

const GAMES: &[&str] = &[
    "cs2", "valorant-win64-shipping", "r5apex", "r5apex_dx12", "rocketleague", "fortniteclient-win64-shipping",
    "forzahorizon4", "forzahorizon5", "gta5", "gta5_enhanced", "rdr2", "eldenring", "cyberpunk2077",
    "genshinimpact", "dota2", "rainbowsix", "tslgame", "rustclient", "fc25", "fc26", "bf6", "marvel-win64-shipping",
    // Battle.net
    "cod", "modernwarfare", "blackopscoldwar", "overwatch", "wow", "wowclassic", "diablo iv", "diablo iii64",
    "hearthstone", "sc2_x64", "heroesofthestorm_x64",
    // Roblox and Minecraft (Java is matched by its path below)
    "robloxplayerbeta", "minecraft.windows",
];

fn file(name: &str) -> PathBuf { PathBuf::from(Config::dir()).join(name) }
fn load(name: &str) -> Value { std::fs::read_to_string(file(name)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| json!({})) }
pub fn settings() -> Value { load("auto.json") }

/// Keeps the keys that `change` carries, leaves the rest as they were.
pub fn save(change: &Value) {
    let mut all = settings();
    let mut changed = false;
    for key in ["auto_delete", "games_only", "games"] {
        if !change[key].is_null() { all[key] = change[key].clone(); changed = true; }
    }
    if changed { let _ = std::fs::write(file("auto.json"), all.to_string()); }
}

/// Is this exe inside a game folder of Steam, Epic, Riot, Xbox, EA, Ubisoft,
/// Rockstar, GOG or HoYoPlay (and not a launcher or a tool that lives there too)?
fn in_game_folder(path: &str) -> bool {
    let p = path.to_lowercase();
    // Minecraft Java: only the javaw.exe that Minecraft's own launcher ships.
    if p.ends_with("\\javaw.exe") {
        return p.contains("\\.minecraft\\") || p.contains("\\minecraft launcher\\")
            || p.contains("\\microsoft.4297127d64ec6_");
    }
    const FOLDERS: [&str; 11] = ["\\steamapps\\common\\", "\\epic games\\", "\\riot games\\", "\\xboxgames\\",
        "\\ea games\\", "\\ubisoft game launcher\\games\\", "\\rockstar games\\", "\\gog galaxy\\games\\",
        "\\gog games\\", "\\hoyoplay\\games\\", "\\roblox\\versions\\"];
    const NOT_GAMES: [&str; 17] = ["\\wallpaper_engine\\", "\\steamvr\\", "\\steamworks shared\\", "\\lossless scaling\\", "\\soundpad\\",
        "\\vtube studio\\", "\\obs studio\\", "\\blender\\", "\\epic games\\launcher\\", "\\epic games\\epic online services\\",
        "\\epic games\\ue_", "\\riot games\\riot client\\", "\\leagueclient", "\\rockstar games\\launcher\\",
        "\\rockstar games\\social club\\", "\\robloxstudio", "crashhandler"];
    FOLDERS.iter().any(|f| p.contains(f)) && !NOT_GAMES.iter().any(|n| p.contains(n))
}

fn process_path(id: u32) -> Option<String> {
    use windows::Win32::System::Threading::*;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut text = [0u16; 1024];
        let mut len = text.len() as u32;
        let read = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, windows::core::PWSTR(text.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        read.ok()?;
        Some(String::from_utf16_lossy(&text[..len as usize]))
    }
}

/// Is a game running: a known one, one the user listed, or one in a game folder?
pub fn game_running() -> bool {
    let mine = settings()["games"].as_str().unwrap_or("").to_lowercase();
    let mine: Vec<&str> = mine.lines().map(|l| l.trim().trim_end_matches(".exe")).filter(|l| !l.is_empty()).collect();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return false };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut found = false;
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more && !found {
            let end = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
            let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase();
            let name = name.trim_end_matches(".exe");
            found = GAMES.contains(&name) || mine.contains(&name)
                || process_path(entry.th32ProcessID).is_some_and(|p| in_game_folder(&p));
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
        found
    }
}

/// Did this app write the file? Its MP4s carry "DELTA CLIP" in the video header.
pub fn made_by_us(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if load("clips.json")[name.as_ref()]["own"] == true { return true; }
    let check = || -> Option<bool> {
        let mut f = std::fs::File::open(path).ok()?;
        let mut at = 0u64;
        loop {
            let mut head = [0u8; 16];
            f.seek(SeekFrom::Start(at)).ok()?;
            f.read_exact(&mut head).ok()?;
            let mut size = u32::from_be_bytes(head[..4].try_into().ok()?) as u64;
            if size == 1 { size = u64::from_be_bytes(head[8..].try_into().ok()?); }
            if &head[4..8] == b"moov" {
                let mut body = Vec::new();
                (&mut f).take(1 << 16).read_to_end(&mut body).ok()?;
                return Some(body.windows(11).any(|w| w == b"\x0aDELTA CLIP"));
            }
            if size < 8 { return None; }
            at = at.checked_add(size)?;
        }
    };
    check() == Some(true)
}

/// Recycle the oldest clips until the folder is under the limit. Favourites,
/// the newest clip, `keep` and other people's videos are never touched.
pub fn prune(folder: &str, keep: Option<&str>) {
    let cap = std::fs::read_to_string(file("cap.txt")).ok().and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(50);
    if settings()["auto_delete"] != true || cap == 0 { return; }
    let mut clips: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| {
        let meta = e.metadata().ok()?;
        (e.path().extension()? == "mp4").then(|| (meta.modified().ok(), e.path(), meta.len()))
    }).collect();
    clips.sort_by(|a, b| b.0.cmp(&a.0));
    let mut total: u64 = clips.iter().map(|c| c.2).sum();
    let names = load("clips.json");
    let kept = keep.map(Path::new).and_then(|p| p.file_name());
    for (_, path, len) in clips.iter().skip(1).rev() {
        if total <= cap << 30 { break; }
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if names[name.as_ref()]["fav"] == true || path.file_name() == kept || !made_by_us(path) { continue; }
        if crate::share::recycle(path) { total -= len; }
    }
}
