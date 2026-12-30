//! Delete, copy and Discord compression for the clip cards.

use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows_future::{AsyncActionProgressHandler, AsyncOperationProgressHandler, AsyncStatus};
use windows::core::{Error, HSTRING, PCWSTR, Result};
use windows::Media::{MediaProperties::*, Transcoding::MediaTranscoder};
use windows::Storage::{CreationCollisionOption, StorageFile, StorageFolder};
use windows::Win32::Foundation::{E_FAIL, HANDLE, HWND};
use windows::Win32::System::{DataExchange::*, Memory::*};
use windows::Win32::UI::Shell::*;


fn double_nul(p: &Path) -> Vec<u16> { p.as_os_str().encode_wide().chain([0, 0]).collect() }

/// Wait for a Windows job, reporting its percentage (stored by the job's
/// progress handler) each time it moves.
fn watch(percent: &AtomicU32, status: impl Fn() -> Result<AsyncStatus>, report: &dyn Fn(u32)) -> Result<()> {
    let mut last = u32::MAX;
    while status()? == AsyncStatus::Started {
        let now = percent.load(Relaxed).min(100);
        if now != last {
            report(now);
            last = now;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Ok(())
}

/// To the Recycle Bin, so a mistake can be undone.
pub fn recycle(path: &Path) -> bool {
    let from = double_nul(path);
    let flags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI;
    let mut op = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(from.as_ptr()), fFlags: flags.0 as u16, ..Default::default() };
    unsafe { SHFileOperationW(&mut op) == 0 }
}

/// Put the file itself on the clipboard, ready to paste into a chat.
pub fn copy_file(owner: HWND, path: &Path) -> Result<()> {
    let name = double_nul(path);
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, 20 + name.len() * 2)?;
        let p = GlobalLock(memory) as *mut u8;
        *(p as *mut u32) = 20; // DROPFILES.pFiles
        *(p.add(16) as *mut u32) = 1; // DROPFILES.fWide
        std::ptr::copy_nonoverlapping(name.as_ptr() as *const u8, p.add(20), name.len() * 2);
        let _ = GlobalUnlock(memory);
        OpenClipboard(Some(owner))?;
        let _ = EmptyClipboard();
        let set = SetClipboardData(15 /* CF_HDROP */, Some(HANDLE(memory.0)));
        let _ = CloseClipboard();
        set.map(|_| ())
    }
}

fn transcode(src: &Path, dir: &Path, name: &str, (width, height): (u32, u32), bitrate: u32, report: &dyn Fn(u32)) -> Result<()> {
    let text = |p: &Path| HSTRING::from(p.to_string_lossy().as_ref());
    let input = StorageFile::GetFileFromPathAsync(&text(src))?.join()?;
    let output = StorageFolder::GetFolderFromPathAsync(&text(dir))?.join()?
        .CreateFileAsync(&HSTRING::from(name), CreationCollisionOption::ReplaceExisting)?.join()?;
    let profile = MediaEncodingProfile::CreateMp4(VideoEncodingQuality::HD720p)?;
    let video = profile.Video()?;
    video.SetWidth(width)?;
    video.SetHeight(height)?;
    video.SetBitrate(bitrate)?;
    video.FrameRate()?.SetNumerator(30)?;
    video.FrameRate()?.SetDenominator(1)?;
    profile.Audio()?.SetBitrate(96_000)?;
    let job = MediaTranscoder::new()?.PrepareFileTranscodeAsync(&input, &output, &profile)?.join()?;
    if !job.CanTranscode()? { return Err(Error::new(E_FAIL, "Windows can't convert this clip")); }
    let run = job.TranscodeAsync()?;
    let percent = Arc::new(AtomicU32::new(0));
    let seen = percent.clone();
    run.SetProgress(&AsyncActionProgressHandler::new(move |_, done: windows::core::Ref<f64>| {
        seen.store(*done as u32, Relaxed);
        Ok(())
    }))?;
    watch(&percent, || run.Status(), report)?;
    run.join()
}

/// A copy under `mb` MB, in a "Discord" folder beside the clips.
/// `report` gets the pass (0 is the first) and its percentage.
pub fn compress(src: &Path, seconds: u64, mb: u64, report: &dyn Fn(u32, u32)) -> std::result::Result<PathBuf, String> {
    let limit = mb * 975_000; // a little under, for safety
    let size = |p: &Path| std::fs::metadata(p).map(|m| m.len()).map_err(|e| e.to_string());
    if size(src)? <= limit { return Ok(src.into()); }
    let dir = src.parent().ok_or("No folder")?.join("Discord");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = src.file_name().ok_or("No file")?.to_string_lossy().into_owned();
    let out = dir.join(&name);
    let mut bitrate = (limit * 8 / seconds.max(1)).saturating_sub(96_000).min(8_000_000);
    for pass in 0..3 {
        if bitrate < 150_000 { break; }
        let frame = if bitrate >= 3_500_000 { (1920, 1080) } else if bitrate >= 1_000_000 { (1280, 720) } else { (854, 480) };
        report(pass, 0);
        transcode(src, &dir, &name, frame, bitrate as u32, &|p| report(pass, p)).map_err(|e| e.message())?;
        let made = size(&out)?;
        if made <= limit { return Ok(out); }
        // Hardware encoders overshoot; aim lower and try again.
        bitrate = bitrate * limit / made * 9 / 10;
    }
    let _ = std::fs::remove_file(&out);
    Err(format!("Clip is too long to fit in {mb} MB"))
}

/// Keep [start, end] seconds of a clip without re-encoding, in place of it.
pub fn cut(src: &Path, start: f64, end: f64, report: &dyn Fn(u32)) -> std::result::Result<String, String> {
    let dir = src.parent().ok_or("No folder")?.join("_cut");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = src.file_name().ok_or("No file")?.to_string_lossy().into_owned();
    let new = dir.join(&name);
    let made = render(src, &dir, &name, start, end, report).map_err(|e| e.message())?;
    if made <= 0.0 { return Err("The new clip is empty, nothing was changed".into()); }
    let modified = std::fs::metadata(src).and_then(|m| m.modified()).ok();
    if !recycle(src) { return Err("Couldn't remove the old clip; the cut is in the _cut folder".into()); }
    std::fs::rename(&new, src).map_err(|e| format!("The cut is in the _cut folder: {e}"))?;
    // Keeps its place in the Library.
    if let Some(t) = modified { let _ = std::fs::File::options().write(true).open(src).and_then(|f| f.set_modified(t)); }
    let extra = made - (end - start);
    Ok(if extra.abs() > 0.3 { format!("Cut saved. The start snapped to a keyframe ({extra:+.1} s)") } else { "Cut saved".into() })
}

/// Windows' own editor in "fast" mode; returns the new clip's length in seconds.
fn render(src: &Path, dir: &Path, name: &str, start: f64, end: f64, report: &dyn Fn(u32)) -> Result<f64> {
    use windows::Media::{Editing::*, Transcoding::TranscodeFailureReason};
    let text = |p: &Path| HSTRING::from(p.to_string_lossy().as_ref());
    let ticks = |s: f64| windows::Foundation::TimeSpan { Duration: (s * 1e7) as i64 };
    let file = StorageFile::GetFileFromPathAsync(&text(src))?.join()?;
    let clip = MediaClip::CreateFromFileAsync(&file)?.join()?;
    let total = clip.OriginalDuration()?.Duration as f64 / 1e7;
    clip.SetTrimTimeFromStart(ticks(start))?;
    clip.SetTrimTimeFromEnd(ticks((total - end).max(0.0)))?;
    let film = MediaComposition::new()?;
    film.Clips()?.Append(&clip)?;
    let profile = MediaEncodingProfile::CreateFromFileAsync(&file)?.join()?;
    let out = StorageFolder::GetFolderFromPathAsync(&text(dir))?.join()?
        .CreateFileAsync(&HSTRING::from(name), CreationCollisionOption::ReplaceExisting)?.join()?;
    let run = film.RenderToFileWithProfileAsync(&out, MediaTrimmingPreference::Fast, &profile)?;
    let percent = Arc::new(AtomicU32::new(0));
    let seen = percent.clone();
    run.SetProgress(&AsyncOperationProgressHandler::new(move |_, done: windows::core::Ref<f64>| {
        seen.store(*done as u32, Relaxed);
        Ok(())
    }))?;
    watch(&percent, || run.Status(), report)?;
    let failed = run.join()?;
    report(100);
    if failed != TranscodeFailureReason::None { return Err(Error::new(E_FAIL, "Windows couldn't cut this clip")); }
    Ok(MediaClip::CreateFromFileAsync(&out)?.join()?.OriginalDuration()?.Duration as f64 / 1e7)
}
