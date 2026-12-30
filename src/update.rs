//! Updates from GitHub Releases, over WinHTTP. This runs only in the window's
//! process: the recorder itself never touches the network. The repository is the
//! `repository` line in Cargo.toml.

use crate::update_core::{self, Release, Sha256};
use std::io::Write;
use std::path::PathBuf;
use windows::core::{HSTRING, PCWSTR, w};
use windows::Win32::Networking::WinHttp::*;

const OFFLINE: &str = "No connection to GitHub. Check your internet and try again.";

struct Handle(*mut core::ffi::c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { let _ = WinHttpCloseHandle(self.0); }
    }
}

fn handle(h: *mut core::ffi::c_void) -> Result<Handle, String> {
    if h.is_null() { Err(OFFLINE.into()) } else { Ok(Handle(h)) }
}

/// GET an https address (redirects are followed), handing the body to `sink` in
/// pieces.
fn get(url: &str, sink: &mut dyn FnMut(&[u8]) -> Result<(), String>) -> Result<(), String> {
    let (host, path) = url.strip_prefix("https://").and_then(|u| u.split_once('/')).ok_or("Bad address")?;
    let offline = |_| OFFLINE.to_string();
    unsafe {
        let agent = HSTRING::from(format!("DELTA-CLIP/{}", crate::VERSION));
        let session = handle(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        let _ = WinHttpSetTimeouts(session.0, 10_000, 10_000, 30_000, 30_000);
        let connection = handle(WinHttpConnect(session.0, &HSTRING::from(host), 443, 0))?;
        let request = handle(WinHttpOpenRequest(connection.0, w!("GET"), &HSTRING::from(format!("/{path}")), PCWSTR::null(),
            PCWSTR::null(), core::ptr::null(), WINHTTP_FLAG_SECURE))?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(offline)?;
        WinHttpReceiveResponse(request.0, core::ptr::null_mut()).map_err(offline)?;
        let (mut status, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(),
            Some(&mut status as *mut u32 as _), &mut size, core::ptr::null_mut()).map_err(offline)?;
        match status {
            200 => {}
            404 => return Err("No release has been published yet".into()),
            403 | 429 => return Err("GitHub is busy. Try again in an hour.".into()),
            other => return Err(format!("GitHub answered with error {other}")),
        }
        let mut buffer = vec![0u8; 1 << 16];
        loop {
            let mut read = 0u32;
            WinHttpReadData(request.0, buffer.as_mut_ptr() as _, buffer.len() as u32, &mut read).map_err(offline)?;
            if read == 0 {
                return Ok(());
            }
            sink(&buffer[..read as usize])?;
        }
    }
}

/// The latest release, if it is newer than this program.
pub fn check() -> Result<Option<Release>, String> {
    let repo = update_core::repository(env!("CARGO_PKG_REPOSITORY"))
        .ok_or("Updates aren't set up: add the GitHub repository to Cargo.toml")?;
    let mut body = Vec::new();
    get(&format!("https://api.github.com/repos/{repo}/releases/latest"), &mut |piece| {
        body.extend_from_slice(piece);
        if body.len() > 4 << 20 { Err("GitHub's answer is too large".into()) } else { Ok(()) }
    })?;
    update_core::release(&String::from_utf8_lossy(&body), &repo, crate::VERSION)
}

/// Fetch the installer into the temp folder and check it is exactly the file
/// GitHub lists. `report` gets the percentage.
pub fn download(release: &Release, report: &dyn Fn(u64)) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("DELTA-CLIP-update");
    let disk = |_| "Couldn't write the download. Is the disk full?".to_string();
    std::fs::create_dir_all(&dir).map_err(disk)?;
    let version: String = release.version.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    let done = dir.join(format!("DELTA-CLIP-Setup-{version}.exe"));
    let part = done.with_extension("part");
    let mut file = std::fs::File::create(&part).map_err(disk)?;
    let (mut hash, mut got, mut shown) = (Sha256::new(), 0u64, u64::MAX);
    let fetched = get(&release.url, &mut |piece| {
        got += piece.len() as u64;
        if got > release.size {
            return Err("The download is larger than expected".into());
        }
        hash.add(piece);
        file.write_all(piece).map_err(disk)?;
        let percent = got * 100 / release.size.max(1);
        if percent != shown {
            shown = percent;
            report(percent);
        }
        Ok(())
    });
    drop(file);
    let checked = fetched.and_then(|_| {
        if got != release.size || hash.hex() != release.sha256 {
            return Err("The download is damaged. Nothing was installed.".into());
        }
        let _ = std::fs::remove_file(&done);
        std::fs::rename(&part, &done).map_err(disk)
    });
    if checked.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    checked.map(|_| done)
}

/// Run the installer silently over this install. It closes DELTA CLIP, replaces
/// the program and opens it again; settings and clips are not touched.
pub fn install(setup: &std::path::Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("Can't find the install folder")?;
    std::process::Command::new(setup)
        .arg("/S")
        // NSIS wants /D last and without quotes, even with spaces.
        .raw_arg(format!("/D={}", dir.display()))
        .spawn()
        .map(drop)
        .map_err(|e| format!("Windows didn't start the installer ({e}). It may be blocked by antivirus."))
}
