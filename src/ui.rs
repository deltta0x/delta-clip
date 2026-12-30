use crate::{app, audio, config::{Config, Theme}, rt, util};
use serde_json::{json, Value};
use std::{borrow::Cow, io::{Read, Seek, SeekFrom}, path::PathBuf, process::Command, sync::Mutex, time::{Duration, Instant}};
use tao::{dpi::{PhysicalPosition, PhysicalSize}, event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoopBuilder}, window::{Icon, WindowBuilder}};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_COMMAND};
use wry::{WebContext, WebViewBuilder, http::{Request, Response}};

pub(crate) fn engine(msg: u32, w: usize) {
    unsafe { if let Ok(h) = FindWindowW(app::WINDOW_CLASS, None) { let _ = PostMessageW(Some(h), msg, WPARAM(w), LPARAM(0)); } }
}
pub(crate) fn start_engine() { if let Ok(e) = std::env::current_exe() { let _ = Command::new(e).arg("--engine").spawn(); } }
pub(crate) fn running() -> bool {
    unsafe { FindWindowW(app::WINDOW_CLASS, None).is_ok_and(|h| windows::Win32::UI::WindowsAndMessaging::GetPropW(h, app::PAUSED).is_invalid()) }
}
fn cap_file() -> PathBuf { PathBuf::from(Config::dir()).join("cap.txt") }

fn clips(dir: &str) -> Vec<(PathBuf, u64, u64)> {
    let mut v: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let m = e.metadata().ok()?;
        let age = m.modified().ok()?.elapsed().unwrap_or_default().as_secs();
        (e.path().extension()? == "mp4").then(|| (e.path(), m.len(), age))
    }).collect();
    v.sort_by_key(|c| c.2);
    v
}
fn game(stem: &str) -> String {
    let cut = stem.match_indices(" 20").find(|(i, _)| stem.as_bytes().get(i + 5) == Some(&b'-')).map_or(stem.len(), |m| m.0);
    let raw = &stem[..cut];
    let low = raw.to_lowercase();
    for (k, v) in [("valorant", "Valorant"), ("r5apex", "Apex Legends"), ("rocketleague", "Rocket League"), ("cs2", "CS2"), ("fortnite", "Fortnite"),
        ("forzahorizon5", "Forza Horizon 5"), ("cod", "Call of Duty"), ("gta5", "GTA V"), ("javaw", "Minecraft"), ("robloxplayerbeta", "Roblox"), ("minecraft", "Minecraft"), ("eldenring", "Elden Ring"),
        ("cyberpunk", "Cyberpunk 2077"), ("genshin", "Genshin Impact"), ("overwatch", "Overwatch"), ("league of legends", "League of Legends"), ("DELTA clip", "Desktop")] {
        if low.starts_with(k) { return v.into(); }
    }
    raw.replace("-Win64-Shipping", "").replace(['_', '-'], " ")
}
fn length(p: &std::path::Path, len: u64) -> u64 {
    static CACHE: Mutex<Vec<(PathBuf, u64, u64)>> = Mutex::new(Vec::new());
    if let Some(c) = CACHE.lock().unwrap().iter().find(|c| c.0 == p && c.1 == len) { return c.2; }
    let read = || -> Option<u64> {
        let mut f = std::fs::File::open(p).ok()?;
        for at in [0, len.saturating_sub(1 << 18)] {
            let mut b = Vec::new();
            f.seek(SeekFrom::Start(at)).ok()?;
            (&mut f).take(1 << 18).read_to_end(&mut b).ok()?;
            if let Some(i) = b.windows(4).position(|w| w == b"mvhd") {
                let d = b.get(i + 4..i + 36)?;
                let n = |o: usize| u32::from_be_bytes(d[o..o + 4].try_into().unwrap()) as u64;
                let (scale, dur) = if d[0] == 1 { (n(20), n(24) << 32 | n(28)) } else { (n(12), n(16)) };
                return dur.checked_div(scale);
            }
        }
        None
    };
    let s = read().unwrap_or(0);
    if s > 0 { CACHE.lock().unwrap().push((p.into(), len, s)); }
    s
}
/// Explorer's own cached video thumbnail, returned as a BMP.
fn thumb(path: &std::path::Path) -> windows::core::Result<Vec<u8>> {
    use windows::Win32::{Graphics::Gdi::*, UI::Shell::*, Foundation::SIZE};
    unsafe {
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(&windows::core::HSTRING::from(path.to_string_lossy().as_ref()), None)?;
        let image = item.GetImage(SIZE { cx: 320, cy: 180 }, SIIGBF_THUMBNAILONLY)?;
        let mut bm = BITMAP::default();
        GetObjectW(image.into(), size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as _));
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut px = vec![0u8; (w * h * 4) as usize];
        let dc = GetDC(None);
        GetDIBits(dc, image, 0, h as u32, Some(px.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(image.into());
        let mut out = b"BM".to_vec();
        for v in [54 + px.len() as u32, 0, 54, 40, w as u32, h as u32, 0x0020_0001, 0, 0, 0, 0, 0, 0] { out.extend(v.to_le_bytes()); }
        out.extend(px);
        Ok(out)
    }
}
/// Match the window frame Windows draws to the page.
pub(crate) fn paint_frame(window: windows::Win32::Foundation::HWND, dark: bool) {
    use windows::Win32::Graphics::Dwm::{DWMWINDOWATTRIBUTE, DwmSetWindowAttribute};
    // 20: immersive dark mode. Colours are 0x00BBGGRR.
    // 33: rounded corners (Windows 11); 34: border in the accent colour.
    for (attribute, value) in [(20, dark as u32), (33, 2), (34, u32::from_le_bytes({ let [_, r, g, b] = accent().to_be_bytes(); [r, g, b, 0] }))] {
        unsafe { let _ = DwmSetWindowAttribute(window, DWMWINDOWATTRIBUTE(attribute), &value as *const u32 as _, 4); }
    }
}
fn accent_file() -> PathBuf { PathBuf::from(Config::dir()).join("accent.txt") }
fn hex(s: &str) -> Option<u32> {
    let digits = s.trim().strip_prefix('#').filter(|d| d.len() == 6)?;
    u32::from_str_radix(digits, 16).ok()
}
pub(crate) fn accent() -> u32 { crate::addon::accent().unwrap_or_else(|| std::fs::read_to_string(accent_file()).ok().and_then(|s| hex(&s)).unwrap_or(0xceeb62)) }
/// Swap the lime (and the light theme's darker ink) for the chosen colour.
fn recolor(html: &str, c: u32) -> String {
    if c == 0xceeb62 { return html.into(); }
    let [_, r, g, b] = c.to_be_bytes().map(u32::from);
    let luma = (r * 299 + g * 587 + b * 114) / 1000;
    let k = (8200 / luma.max(1)).min(100);
    let mut out = html
        .replace("rgb(206 235 98", &format!("rgb({r} {g} {b}"))
        .replace("rgb(74 102 0", &format!("rgb({} {} {}", r * k / 100, g * k / 100, b * k / 100))
        .replace("#ceeb62", &format!("#{c:06x}"))
        .replace("#CEEB62", &format!("#{c:06x}"));
    // Dark text is unreadable on a dark accent.
    if luma < 130 {
        out = out.replace("</head>", "<style>.text-on-primary{color:#fff!important}.bg-on-primary.text-primary{background:#fff!important}</style></head>");
    }
    out
}
/// An .ico of the app icon in the chosen colour, for the shortcuts.
fn write_ico(path: &std::path::Path) -> std::io::Result<()> {
    let sizes = [16u32, 24, 32, 48, 64, 256];
    let images = sizes.map(|n| {
        let rgba = crate::icon::tile(n);
        let mut d = Vec::new();
        for v in [40, n, n * 2, 0x0020_0001, 0, 0, 0, 0, 0, 0] { d.extend(v.to_le_bytes()); }
        for row in rgba.chunks((n * 4) as usize).rev() {
            for p in row.chunks(4) { d.extend([p[2], p[1], p[0], p[3]]); }
        }
        d.resize(d.len() + (n.div_ceil(32) * 4 * n) as usize, 0);
        d
    });
    let mut out = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut at = 6 + 16 * sizes.len() as u32;
    for (n, d) in sizes.iter().zip(&images) {
        out.extend([*n as u8, *n as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((d.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        at += d.len() as u32;
    }
    images.iter().for_each(|d| out.extend(d));
    std::fs::write(path, out)
}
/// Point the Desktop, Start menu and pinned taskbar shortcuts at that icon
/// (Windows draws the taskbar button from the shortcut too).
fn shortcut_icons() {
    if crate::addon::ENABLED { return; }
    use windows::Win32::{System::Com::*, UI::Shell::*};
    use windows::core::{HSTRING, Interface};
    std::thread::spawn(|| unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // A new name per colour, so Explorer's icon cache can't serve the old one.
        let ico = PathBuf::from(Config::dir()).join(format!("icon-{:06x}.ico", accent()));
        if write_ico(&ico).is_err() { return; }
        let ico = ico.to_string_lossy().into_owned();
        let mut changed = false;
        for (folder, sub) in [(FOLDERID_Desktop, ""), (FOLDERID_Programs, ""), (FOLDERID_RoamingAppData, "Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar")] {
            let Ok(found) = SHGetKnownFolderPath(&folder, KF_FLAG_DEFAULT, None) else { continue };
            let base = found.to_string().unwrap_or_default();
            CoTaskMemFree(Some(found.0 as _));
            let lnk = PathBuf::from(base).join(sub).join("DELTA CLIP.lnk");
            if !lnk.exists() { continue; }
            let _ = (|| -> windows::core::Result<()> {
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                let file: IPersistFile = link.cast()?;
                let path = HSTRING::from(lnk.to_string_lossy().as_ref());
                file.Load(&path, STGM_READWRITE)?;
                let (mut now, mut index) = ([0u16; 520], 0);
                link.GetIconLocation(&mut now, &mut index)?;
                if String::from_utf16_lossy(&now).trim_end_matches('\0') != ico {
                    link.SetIconLocation(&HSTRING::from(ico.as_str()), 0)?;
                    file.Save(&path, true)?;
                    changed = true;
                }
                Ok(())
            })();
        }
        if changed { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None); }
    });
}
fn app_icon() -> Option<Icon> {
    crate::icon::ACCENT.store(accent(), std::sync::atomic::Ordering::Relaxed);
    Icon::from_rgba(crate::icon::tile(64), 64, 64).ok()
}
fn meta_file() -> PathBuf { PathBuf::from(Config::dir()).join("clips.json") }
/// Custom names and favourites, by file name.
fn meta() -> Value { std::fs::read_to_string(meta_file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| json!({})) }
fn set_meta(id: &str, key: &str, value: impl Fn(&Value) -> Value) {
    let Some(name) = find(id).and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())) else { return };
    let mut all = meta();
    let new = value(&all[&name][key]);
    all[&name][key] = new;
    let _ = std::fs::write(meta_file(), all.to_string());
}
fn video(id: &str, range: Option<&str>) -> Option<Response<Cow<'static, [u8]>>> {
    let file = find(id)?;
    let len = std::fs::metadata(&file).ok()?.len();
    let mut ends = range.and_then(|r| r.strip_prefix("bytes=")).unwrap_or("0-").split('-');
    let from: u64 = ends.next()?.parse().ok()?;
    let to = ends.next().and_then(|s| s.parse().ok()).unwrap_or(u64::MAX).min(from + (1 << 20) - 1).min(len.checked_sub(1)?);
    let mut f = std::fs::File::open(file).ok()?;
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut body = Vec::new();
    f.take((to + 1).checked_sub(from)?).read_to_end(&mut body).ok()?;
    Response::builder().status(206).header("Content-Type", "video/mp4").header("Accept-Ranges", "bytes")
        .header("Cache-Control", "no-store")
        .header("Content-Range", format!("bytes {from}-{to}/{len}")).body(Cow::Owned(body)).ok()
}
pub(crate) fn engine_exists() -> bool { unsafe { FindWindowW(app::WINDOW_CLASS, None).is_ok() } }
fn state() -> Value {
    let meta = meta();
    let c = Config::load();
    let list: Vec<Value> = clips(&c.save_folder).iter().map(|(p, len, s)| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        let id: String = name.bytes().map(|b| format!("{b:02x}")).collect();
        let age = if *s < 3600 { format!("{}m", s / 60) } else if *s < 86400 { format!("{}h", s / 3600) } else { format!("{}d", s / 86400) };
        json!({"title": meta[name.as_ref()]["title"], "fav": meta[name.as_ref()]["fav"] == true, "id": id, "game": game(name.trim_end_matches(".mp4")), "mb": *len as f64 / 1048576.0, "v": len, "age": age, "s": length(p, *len)})
    }).collect();
    let cap = std::fs::read_to_string(cap_file()).ok().and_then(|s| s.parse::<u32>().ok()).unwrap_or(50);
    let dark = crate::theme::is_dark(c.theme);
    json!({"addon": crate::addon::ENABLED, "dark": dark, "running": running(), "clips": list, "cap": cap, "version": crate::VERSION, "accent": format!("#{:06x}", accent()),
        "cfg": {"hotkey_key": c.hotkey_key, "hotkey_modifiers": c.hotkey_modifiers, "record_hotkey_key": c.record_hotkey_key, "record_hotkey_modifiers": c.record_hotkey_modifiers,
            "hk": util::hotkey_name(c.hotkey_modifiers, c.hotkey_key), "rhk": util::hotkey_name(c.record_hotkey_modifiers, c.record_hotkey_key),
            "replay_seconds": c.replay_seconds, "monitor": c.monitor, "resolution": c.resolution, "fps": c.fps, "bitrate_mbps": c.bitrate_mbps,
            "capture_cursor": c.capture_cursor, "keep_stretched": c.keep_stretched, "system_audio": c.system_audio, "system_audio_device": c.system_audio_device,
            "microphone": c.microphone, "microphone_device": c.microphone_device, "microphone_volume": c.microphone_volume, "separate_audio_tracks": c.separate_audio_tracks,
            "app_tracks": c.app_tracks.join("\n"), "encoder": c.encoder, "save_folder": c.save_folder, "save_sound": c.save_sound, "save_sound_file": c.save_sound_file,
            "notifications": c.notifications, "theme": c.theme.name(), "start_with_windows": c.start_with_windows, "auto_delete": crate::auto::settings()["auto_delete"] == true, "games_only": crate::auto::settings()["games_only"] == true, "games": crate::auto::settings()["games"].as_str().unwrap_or("")}})
}
fn set(v: &Value) {
    crate::auto::save(v);
    let mut c = Config::load();
    macro_rules! num { ($($f:ident)*) => { $(if let Some(x) = v[stringify!($f)].as_u64() { c.$f = x as u32; })* } }
    macro_rules! flag { ($($f:ident)*) => { $(if let Some(x) = v[stringify!($f)].as_bool() { c.$f = x; })* } }
    macro_rules! text { ($($f:ident)*) => { $(if let Some(x) = v[stringify!($f)].as_str() { c.$f = x.into(); })* } }
    num!(hotkey_key hotkey_modifiers record_hotkey_key record_hotkey_modifiers replay_seconds monitor resolution fps bitrate_mbps microphone_volume);
    flag!(capture_cursor keep_stretched system_audio microphone separate_audio_tracks save_sound notifications);
    text!(system_audio_device microphone_device save_folder save_sound_file encoder);
    if let Some(x) = v["app_tracks"].as_str() { c.app_tracks = x.lines().map(str::trim).filter(|l| !l.is_empty()).map(Into::into).collect(); }
    if let Some(t) = Theme::ALL.into_iter().find(|t| v["theme"] == t.name()) { c.theme = t; }
    let _ = c.save();
    if !crate::addon::ENABLED { if let Some(x) = v["start_with_windows"].as_bool() { c.start_with_windows = x; let _ = c.save(); } util::set_autostart(c.start_with_windows); }
    engine(app::WM_RELOAD, 0);
}
fn find(id: &str) -> Option<PathBuf> {
    let bytes = (0..id.len()).step_by(2).map(|i| u8::from_str_radix(id.get(i..i + 2)?, 16).ok()).collect::<Option<Vec<_>>>()?;
    let name = String::from_utf8(bytes).ok()?;
    clips(&Config::load().save_folder).into_iter().map(|c| c.0).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy() == name.as_str()))
}
pub(crate) fn serve(req: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let path = req.uri().path();
    let reply = |kind: &str, body: Cow<'static, [u8]>| Response::builder().header("Content-Type", kind).header("Cache-Control", if kind == "image/bmp" { "max-age=86400" } else { "no-store" }).body(body).unwrap();
    macro_rules! font { ($n:literal) => { reply("font/ttf", Cow::Borrowed(include_bytes!(concat!("../ui/", $n)))) } }
    if let Some(id) = path.strip_prefix("/v/") {
        let range = req.headers().get("Range").and_then(|r| r.to_str().ok());
        return video(id, range).unwrap_or_else(|| Response::builder().status(404).body(Cow::Borrowed(&b""[..])).unwrap());
    }
    match path {
        "/addon-look" => reply("application/json", Cow::Owned(crate::addon::look().unwrap_or(Value::Null).to_string().into_bytes())),
        "/tray" => reply("text/html; charset=utf-8", Cow::Owned(crate::tray::page(req.uri().query() == Some("menu")).into_bytes())),
        "/goto" => {
            let file = PathBuf::from(Config::dir()).join("goto.txt");
            let target = std::fs::read(&file).unwrap_or_default();
            let _ = std::fs::remove_file(file);
            reply("text/plain", Cow::Owned(target))
        }
        "/f/ChakraPetch-Bold.ttf" => font!("ChakraPetch-Bold.ttf"),
        "/f/SpaceGrotesk.ttf" => font!("SpaceGrotesk.ttf"),
        "/f/IBMPlexMono-SemiBold.ttf" => font!("IBMPlexMono-SemiBold.ttf"),
        "/state" => reply("application/json", Cow::Owned(state().to_string().into_bytes())),
        "/devices" => {
            let pair = |v: Vec<audio::DeviceInfo>| v.into_iter().map(|d| [d.id, d.name]).collect::<Vec<_>>();
            let screens: Vec<String> = crate::capture::list_monitors().into_iter().map(|m| format!("{} - {}x{}", m.name, m.width, m.height)).collect();
            reply("application/json", Cow::Owned(json!({"mics": pair(audio::list_microphones()), "outs": pair(audio::list_outputs()), "screens": screens, "encoders": crate::capture::list_encoders(Config::load().monitor as usize)}).to_string().into_bytes()))
        }
        "/" => {
            let s = state();
            let html = if s["dark"] == true { include_str!("../ui/app-dark.html") } else { include_str!("../ui/app-light.html") };
            let html = recolor(html, accent());
            let script = format!("<script>window.S={};\n{}</script></body>", s.to_string().replace('<', "\\u003c"), format!("{}\n{}", include_str!("../bridge.js"), if crate::addon::ENABLED { include_str!("../ui/rustyfiles-look.js") } else { "" }));
            reply("text/html; charset=utf-8", Cow::Owned(html.replace("</body>", &script).into_bytes()))
        }
        _ => match path.strip_prefix("/t/").and_then(find).and_then(|p| thumb(&p).ok()) {
            Some(b) => reply("image/bmp", Cow::Owned(b)),
            None => Response::builder().status(404).body(Cow::Borrowed(&b""[..])).unwrap(),
        },
    }
}

/// Cuts and compressions still running; an update waits for none.
static JOBS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// The newer release found, and whether it is being installed.
static FOUND: Mutex<Option<crate::update_core::Release>> = Mutex::new(None);
static UPDATING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

type Events = tao::event_loop::EventLoopProxy<String>;
fn tell(events: &Events, v: Value) { let _ = events.send_event(json!({"k": "update", "v": v}).to_string()); }

/// Ask GitHub in the background. `asked` is the Settings button, as opposed to
/// the check when the window opens.
fn check_update(events: Events, asked: bool) {
    if crate::addon::ENABLED { return; }
    std::thread::spawn(move || match crate::update::check() {
        Ok(Some(r)) => {
            tell(&events, json!({"state": "available", "current": crate::VERSION, "version": r.version, "notes": r.notes}));
            *FOUND.lock().unwrap() = Some(r);
        }
        Ok(None) => if asked { tell(&events, json!({"state": "none", "current": crate::VERSION})) },
        Err(e) => tell(&events, json!({"state": "failed", "message": e, "asked": asked})),
    });
}

/// Download, let the recorder finish, then hand over to the installer.
fn start_update(events: Events) {
    use std::sync::atomic::Ordering::SeqCst;
    let Some(release) = FOUND.lock().unwrap().clone() else { return };
    if UPDATING.swap(true, SeqCst) { return; }
    std::thread::spawn(move || {
        let fail = |message: String| {
            UPDATING.store(false, SeqCst);
            tell(&events, json!({"state": "error", "message": message}));
        };
        let setup = match crate::update::download(&release, &|p| tell(&events, json!({"state": "progress", "percent": p}))) {
            Ok(path) => path,
            Err(e) => return fail(e),
        };
        if JOBS.load(SeqCst) != 0 {
            return fail("Wait for the cut or compression to finish, then try again.".into());
        }
        tell(&events, json!({"state": "finishing"}));
        engine(app::WM_PREPARE_UPDATE, 0);
        // The recorder's window lives as long as its process.
        let start = Instant::now();
        while engine_exists() {
            if start.elapsed() > Duration::from_secs(120) {
                return fail("The recording is still being saved. Try again in a moment.".into());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let _ = events.send_event(json!({"k": "install", "v": setup.to_string_lossy()}).to_string());
    });
}

pub fn run() {
    let _one = unsafe { windows::Win32::System::Threading::CreateMutexW(None, true, if crate::addon::ENABLED { windows::core::w!("Local\\DeltaClip.RustyFiles.Ui") } else { windows::core::w!("Local\\DeltaClip.Ui") }) };
    if unsafe { windows::Win32::Foundation::GetLastError() } == windows::Win32::Foundation::ERROR_ALREADY_EXISTS {
        use windows::Win32::UI::WindowsAndMessaging::*;
        unsafe { if let Ok(h) = FindWindowW(windows::core::w!("Window Class"), crate::APP_TITLE_W) { let _ = ShowWindow(h, SW_RESTORE); let _ = SetForegroundWindow(h); } }
        return;
    }
    let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED) };
    let _ = rt::fs::create_dir_all(&Config::dir());
    if !engine_exists() { start_engine(); }
    use tao::platform::windows::WindowBuilderExtWindows;
    let events = EventLoopBuilder::<String>::with_user_event().build();
    let window = WindowBuilder::new().with_title(crate::APP_TITLE).with_decorations(false).with_resizable(false)
        .with_undecorated_shadow(false)
        .with_visible(false)
        .with_window_icon(app_icon())
        .with_taskbar_icon(app_icon())
        .build(&events).unwrap();
    // Size for this screen and centre it in the work area before it is shown.
    let mut work = windows::Win32::Foundation::RECT::default();
    unsafe { use windows::Win32::UI::WindowsAndMessaging::*; let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut work as *mut _ as _), Default::default()); }
    let (ww, wh) = ((work.right - work.left) as f64, (work.bottom - work.top) as f64);
    let sf = window.scale_factor();
    // 10 % larger than the design; smaller only if the screen is too short. The
    // page scrolls, so the window can stop at the height of the work area.
    let zoom = (wh / (760.0 * sf)).min(1.1);
    let (w, h) = (460.0 * sf * zoom, (820.0 * sf * zoom).min(wh));
    window.set_inner_size(PhysicalSize::new(w, h));
    window.set_outer_position(PhysicalPosition::new(work.left as f64 + (ww - w) / 2.0, work.top as f64 + (wh - h) / 2.0));
    let proxy = events.create_proxy();
    let mut data = WebContext::new(Some(PathBuf::from(Config::dir()).join("webview")));
    let view = WebViewBuilder::new_with_web_context(&mut data)
        .with_asynchronous_custom_protocol("cb".into(), |_, req, responder| {
            std::thread::spawn(move || {
                let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED) };
                responder.respond(serve(req));
            });
        })
        .with_ipc_handler(move |r: Request<String>| { let _ = proxy.send_event(r.into_body()); })
        .with_url("cb://localhost/")
        .build(&window);
    let Ok(view) = view else {
        unsafe { windows::Win32::UI::WindowsAndMessaging::MessageBoxW(None, windows::core::w!("Install Microsoft Edge WebView2 Runtime, then open DELTA CLIP again."), windows::core::w!("DELTA CLIP"), Default::default()); }
        return;
    };
    let _ = view.zoom(zoom);
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut shown = false;
    let owner = windows::Win32::Foundation::HWND(tao::platform::windows::WindowExtWindows::hwnd(&window) as _);
    paint_frame(owner, state()["dark"] == true);
    shortcut_icons();
    crate::tray::jump_list();
    let again = events.create_proxy();
    events.run(move |event, _, flow| {
        if *flow != ControlFlow::Exit { *flow = if shown { ControlFlow::Wait } else { ControlFlow::WaitUntil(deadline) }; }
        if !shown && Instant::now() >= deadline { window.set_visible(true); shown = true; }
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *flow = ControlFlow::Exit,
            Event::UserEvent(msg) => {
                let m: Value = serde_json::from_str(&msg).unwrap_or_default();
                let v = &m["v"];
                match m["k"].as_str().unwrap_or("") {
                    "addon-look-changed" => { paint_frame(owner, state()["dark"] == true); window.set_window_icon(app_icon()); },
                    "ready" => { window.set_visible(true); shown = true; check_update(again.clone(), false); }
                    "update-check" => check_update(again.clone(), true),
                    "update-now" => start_update(again.clone()),
                    "update" => { let _ = view.evaluate_script(&format!("updater({})", v)); }
                    "install" => match crate::update::install(std::path::Path::new(v.as_str().unwrap_or(""))) {
                        Ok(()) => *flow = ControlFlow::Exit,
                        Err(e) => {
                            UPDATING.store(false, std::sync::atomic::Ordering::SeqCst);
                            start_engine();
                            let _ = view.evaluate_script(&format!("updater({})", json!({"state": "error", "message": e})));
                        }
                    },
                    "browse" => if let Some(p) = crate::settings::browse(owner, "", v == "save_folder") {
                        let _ = view.evaluate_script(&format!("picked({},{})", v, Value::from(p)));
                    },
                    "min" => window.set_minimized(true),
                    "close" => *flow = ControlFlow::Exit,
                    "drag" => { let _ = window.drag_window(); }
                    "save" => engine(WM_COMMAND, 100),
                    "running" => if v != true { engine(app::WM_REPLAY, 0) } else if engine_exists() { engine(app::WM_REPLAY, 1) } else { start_engine() },
                    "set" => { set(v); paint_frame(owner, state()["dark"] == true); }
                    "accent" => if let Some(c) = v.as_str().and_then(hex) {
                        let _ = std::fs::write(accent_file(), format!("#{c:06x}"));
                        window.set_window_icon(app_icon());
                        shortcut_icons();
                        tao::platform::windows::WindowExtWindows::set_taskbar_icon(&window, app_icon());
                        paint_frame(owner, state()["dark"] == true);
                    },
                    "delete" => {
                        let ids: Vec<&str> = v.as_array().map_or_else(|| v.as_str().into_iter().collect(), |a| a.iter().filter_map(Value::as_str).collect());
                        let failed = ids.iter().filter(|id| !find(id).is_some_and(|p| crate::share::recycle(&p))).count();
                        let text = if failed == 0 { "Moved to Recycle Bin".to_string() } else { format!("Couldn't delete {failed} clip(s)") };
                        let _ = view.evaluate_script(&format!("toast({});refresh()", Value::from(text)));
                    }
                    "copy" | "done" => {
                        let path = if m["k"] == "copy" { v.as_str().and_then(find) } else { v.as_str().map(PathBuf::from) };
                        if let Some(p) = path {
                            let text = if crate::share::copy_file(owner, &p).is_ok() { "Copied. Paste in Discord with Ctrl+V" } else { "Couldn't copy the clip" };
                            let _ = view.evaluate_script(&format!("toast({})", Value::from(text)));
                        }
                    }
                    "discord" => if let Some(p) = v["id"].as_str().and_then(find) {
                        let mb = v["mb"].as_u64().unwrap_or(20).clamp(10, 50);
                        let back = again.clone();
                        let progress = again.clone();
                        JOBS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        std::thread::spawn(move || {
                            let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
                            let report = |pass: u32, percent: u32| {
                                let label = if pass == 0 { "Compressing for Discord" } else { "Compressing again, a bit smaller" };
                                let _ = progress.send_event(json!({"k": "progress", "v": {"label": label, "percent": percent}}).to_string());
                            };
                            let seconds = length(&p, std::fs::metadata(&p).map_or(0, |m| m.len()));
                            let reply = match crate::share::compress(&p, seconds, mb, &report) {
                                Ok(out) => json!({"k": "done", "v": out.to_string_lossy()}),
                                Err(e) => json!({"k": "failed", "v": e}),
                            };
                            JOBS.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                            let _ = back.send_event(reply.to_string());
                        });
                    },
                    "fav" => if let Some(id) = v.as_str() { set_meta(id, "fav", |old| json!(old != true)) },
                    "rename" => if let Some(id) = v["id"].as_str() { set_meta(id, "title", |_| match v["title"].as_str() { Some("") | None => Value::Null, Some(t) => json!(t) }) },
                    "wide" => {
                        // The player takes most of the screen.
                        let tall = (wh * 0.94).min(880.0 * sf * zoom);
                        let (pw, ph) = if v == true { ((ww * 0.9).min(tall * 1.65).min(1400.0 * sf * zoom), tall) } else { (w, h) };
                        window.set_inner_size(PhysicalSize::new(pw, ph));
                        window.set_outer_position(PhysicalPosition::new(work.left as f64 + (ww - pw) / 2.0, work.top as f64 + (wh - ph) / 2.0));
                    }
                    "full" => window.set_fullscreen((v == true).then(|| tao::window::Fullscreen::Borderless(None))),
                    "cut" => if let (Some(p), Some(start), Some(end)) = (v["id"].as_str().and_then(find), v["start"].as_f64(), v["end"].as_f64()) {
                        let back = again.clone();
                        JOBS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        std::thread::spawn(move || {
                            let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
                            let own = crate::auto::made_by_us(&p);
                            let id: String = p.file_name().unwrap_or_default().to_string_lossy().bytes().map(|b| format!("{b:02x}")).collect();
                            let report = |percent: u32| {
                                let _ = back.send_event(json!({"k": "progress", "v": {"label": "Cutting", "percent": percent}}).to_string());
                            };
                            let text = match crate::share::cut(&p, start, end, &report) {
                                Ok(text) => { if own { set_meta(&id, "own", |_| json!(true)); } text }
                                Err(e) => e,
                            };
                            JOBS.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                            let _ = back.send_event(json!({"k": "failed", "v": text}).to_string());
                        });
                    },
                    "progress" => { let _ = view.evaluate_script(&format!("progress({},{})", v["label"], v["percent"])); }
                    "failed" => { let _ = view.evaluate_script(&format!("toast({});refresh()", v)); }
                    "cap" => { let _ = std::fs::write(cap_file(), v.to_string()); }
                    "open" => { let _ = Command::new("explorer").arg(Config::load().save_folder).spawn(); }
                    "play" => if let Some(p) = v.as_str().and_then(find) { let _ = Command::new("explorer").arg(p).spawn(); },
                    _ => {}
                }
            }
            _ => {}
        }
    });
}
