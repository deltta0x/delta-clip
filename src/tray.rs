//! The tray flyout and menu, the taskbar jump list, and their actions.

use crate::{app, config::{Config, Theme}, ui, util};
use serde_json::{json, Value};
use std::{path::PathBuf, process::Command, time::{Duration, Instant}};
use tao::{dpi::{PhysicalPosition, PhysicalSize}, event::Event, event_loop::{ControlFlow, EventLoopBuilder}, platform::windows::{WindowBuilderExtWindows, WindowExtWindows}, window::WindowBuilder};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::*;
use wry::{WebContext, WebViewBuilder, http::Request};

fn recording() -> bool {
    unsafe { FindWindowW(app::WINDOW_CLASS, None).is_ok_and(|h| !GetPropW(h, app::RECORDING).is_invalid()) }
}
fn open_app() { if let Ok(e) = std::env::current_exe() { let _ = Command::new(e).spawn(); } }

/// One action, from the flyout or from a jump list task (`--do <name>`).
pub fn act(name: &str) {
    if !ui::engine_exists() && matches!(name, "save" | "record") { ui::start_engine(); return; }
    match name {
        "save" => ui::engine(WM_COMMAND, 100),
        "record" => if !recording() { ui::engine(WM_COMMAND, 104) },
        "stop" => if recording() { ui::engine(WM_COMMAND, 104) },
        "folder" => { let _ = Command::new("explorer").arg(Config::load().save_folder).spawn(); }
        "dashboard" => open_app(),
        "settings" => { let _ = std::fs::write(PathBuf::from(Config::dir()).join("goto.txt"), "settings"); open_app(); }
        "quit" => ui::engine(WM_COMMAND, 103),
        _ => {}
    }
}

fn is_dark(c: &Config) -> bool {
    if let Some(dark) = crate::addon::dark() { return dark; }
    match c.theme { Theme::Dark => true, Theme::Light => false, Theme::System => !util::apps_use_light_theme() }
}

/// The page with its state; `menu` is the right-click layout.
pub fn page(menu: bool) -> String {
    let c = Config::load();
    let dark = is_dark(&c);
    let state = json!({"menu": menu, "dark": dark, "accent": format!("#{:06x}", ui::accent()), "running": ui::running(), "recording": recording(),
        "seconds": c.replay_seconds, "resolution": c.resolution, "fps": c.fps,
        "hk": util::hotkey_name(c.hotkey_modifiers, c.hotkey_key), "rhk": util::hotkey_name(c.record_hotkey_modifiers, c.record_hotkey_key)});
    include_str!("../ui/tray.html").replace("<script>", &format!("<script>const S={state};"))
}

/// A small window by the pointer that closes when something else is clicked.
pub fn flyout(menu: bool) {
    let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED) };
    let events = EventLoopBuilder::<String>::with_user_event().build();
    let window = WindowBuilder::new().with_title("Delta Clip menu").with_decorations(false).with_resizable(false)
        .with_always_on_top(true).with_skip_taskbar(true).with_visible(false)
        .with_undecorated_shadow(false) // the shadow frame shows as white edges
        .build(&events).unwrap();
    let (mut at, mut work) = (POINT::default(), RECT::default());
    unsafe {
        let _ = GetCursorPos(&mut at);
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut work as *mut _ as _), Default::default());
    }
    let scale = window.scale_factor();
    let (w, h) = if menu { (264.0 * scale, 322.0 * scale) } else { (280.0 * scale, 239.0 * scale) };
    let gap = 12.0 * scale;
    let x = (at.x as f64 - w / 2.0).min(work.right as f64 - w - gap).max(work.left as f64 + gap);
    let y = (at.y as f64 - h - gap).min(work.bottom as f64 - h - gap).max(work.top as f64 + gap);
    window.set_inner_size(PhysicalSize::new(w, h));
    window.set_outer_position(PhysicalPosition::new(x, y));
    let hwnd = HWND(window.hwnd() as _);
    // Rounded corners and the design's thin grey border (colours are 0x00BBGGRR).
    let dark = is_dark(&Config::load());
    for (attribute, value) in [(20, dark as u32), (33, 2), (34, if dark { 0x0042_3936 } else { 0x00db_d5d1 })] {
        use windows::Win32::Graphics::Dwm::{DWMWINDOWATTRIBUTE, DwmSetWindowAttribute};
        unsafe { let _ = DwmSetWindowAttribute(hwnd, DWMWINDOWATTRIBUTE(attribute), &value as *const u32 as _, 4); }
    }
    let proxy = events.create_proxy();
    let mut data = WebContext::new(Some(PathBuf::from(Config::dir()).join("webview")));
    let url = if menu { "cb://localhost/tray?menu" } else { "cb://localhost/tray" };
    let Ok(view) = WebViewBuilder::new_with_web_context(&mut data)
        .with_custom_protocol("cb".into(), |_, req| ui::serve(req))
        .with_ipc_handler(move |r: Request<String>| { let _ = proxy.send_event(r.into_body()); })
        .with_background_color(if dark { (0x22, 0x24, 0x29, 255) } else { (0xf9, 0xfa, 0xfb, 255) })
        .with_url(url).build(&window) else { return };
    let start = Instant::now();
    let mut focused = false;
    events.run(move |event, _, flow| {
        let _ = &view;
        *flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(150));
        // The webview takes keyboard focus, so ask Windows which window is in front.
        let front = unsafe { GetForegroundWindow() } == hwnd;
        focused |= front;
        if (focused && !front) || (!focused && start.elapsed() > Duration::from_secs(8)) { *flow = ControlFlow::Exit; }
        if let Event::UserEvent(msg) = event {
            let m: Value = serde_json::from_str(&msg).unwrap_or_default();
            match m["k"].as_str() {
                Some("ready") => { window.set_visible(true); window.set_focus(); }
                Some("act") => { act(m["v"].as_str().unwrap_or("")); *flow = ControlFlow::Exit; }
                Some("close") => *flow = ControlFlow::Exit,
                _ => {}
            }
        }
    });
}

/// A one-colour 32px .ico for a task, made from its alpha mask.
fn task_icon(name: &str, mask: &[u8], rgb: u32) -> Option<PathBuf> {
    let path = PathBuf::from(Config::dir()).join(format!("task-{name}-{rgb:06x}.ico"));
    if !path.exists() {
        let mut image = Vec::new();
        for v in [40u32, 32, 64, 0x0020_0001, 0, 0, 0, 0, 0, 0] { image.extend(v.to_le_bytes()); }
        for row in mask.chunks(32).rev() {
            for &alpha in row { image.extend([rgb as u8, (rgb >> 8) as u8, (rgb >> 16) as u8, alpha]); }
        }
        image.resize(image.len() + 128, 0); // the unused 1-bit mask
        let mut ico = vec![0, 0, 1, 0, 1, 0, 32, 32, 0, 0, 1, 0, 32, 0];
        ico.extend((image.len() as u32).to_le_bytes());
        ico.extend(22u32.to_le_bytes());
        ico.extend(image);
        std::fs::write(&path, ico).ok()?;
    }
    Some(path)
}

/// Right-click tasks on the taskbar button (and on a pinned icon). Windows draws
/// this list itself; we choose the entries, their icons and the separator.
pub fn jump_list() {
    if crate::addon::ENABLED { return; }
    use windows::Win32::{Storage::EnhancedStorage::{PKEY_AppUserModel_IsDestListSeparator, PKEY_Title}, System::Com::*, System::Com::StructuredStorage::PROPVARIANT};
    use windows::Win32::UI::Shell::{*, Common::*, PropertiesSystem::IPropertyStore};
    use windows::core::{HSTRING, Interface, Result};
    std::thread::spawn(|| unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = (|| -> Result<()> {
            let exe = HSTRING::from(std::env::current_exe().unwrap_or_default().to_string_lossy().as_ref());
            let c = Config::load();
            let light = util::taskbar_is_light();
            let a = ui::accent();
            let accent = if light { ((a >> 16) * 45 / 100) << 16 | ((a >> 8 & 0xff) * 45 / 100) << 8 | (a & 0xff) * 45 / 100 } else { a };
            let grey = if light { 0x5b6170 } else { 0xa1a8b8 };
            let with_key = |title: &str, modifiers, key| if key == 0 { title.to_string() } else { format!("{title}  ({})", util::hotkey_name(modifiers, key)) };
            macro_rules! mask { ($n:literal) => { include_bytes!(concat!("../assets/jump/", $n, ".a8")).as_slice() } }
            let save = with_key("Save Replay", c.hotkey_modifiers, c.hotkey_key);
            let record = if recording() {
                (with_key("Stop Recording", c.record_hotkey_modifiers, c.record_hotkey_key), "stop", "stop", mask!("stop"), 0xef4444)
            } else {
                (with_key("Start Recording", c.record_hotkey_modifiers, c.record_hotkey_key), "record", "record", mask!("record"), accent)
            };
            // (title, --do action, icon name, icon mask, colour); None is a separator.
            let entries = [
                Some((save, "save", "save", mask!("save"), accent)),
                Some(record),
                None,
                Some(("Open Clips Folder".to_string(), "folder", "folder", mask!("folder"), grey)),
                Some(("Open Dashboard".to_string(), "dashboard", "dashboard", mask!("dashboard"), grey)),
                Some(("Settings".to_string(), "settings", "settings", mask!("settings"), grey)),
            ];
            let list: ICustomDestinationList = CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
            let mut slots = 0;
            let _removed: IObjectArray = list.BeginList(&mut slots)?;
            let tasks: IObjectCollection = CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;
            for entry in entries {
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                let properties: IPropertyStore = link.cast()?;
                match entry {
                    Some((title, action, name, mask, colour)) => {
                        link.SetPath(&exe)?;
                        link.SetArguments(&HSTRING::from(format!("--do {action}")))?;
                        match task_icon(name, mask, colour) {
                            Some(icon) => link.SetIconLocation(&HSTRING::from(icon.to_string_lossy().as_ref()), 0)?,
                            None => link.SetIconLocation(&exe, 0)?,
                        }
                        properties.SetValue(&PKEY_Title, &PROPVARIANT::from(title.as_str()))?;
                    }
                    None => properties.SetValue(&PKEY_AppUserModel_IsDestListSeparator, &PROPVARIANT::from(true))?,
                }
                properties.Commit()?;
                tasks.AddObject(&link)?;
            }
            list.AddUserTasks(&tasks.cast::<IObjectArray>()?)?;
            list.CommitList()
        })();
    });
}
