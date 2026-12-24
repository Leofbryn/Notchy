use std::process::Command;
use crate::{IslandNotification, MediaInfo};
use tauri::{Emitter, WebviewWindow};

pub fn setup_window_level(_window: &WebviewWindow) {
    #[cfg(target_os = "macos")]
    {
        use cocoa::appkit::{
            NSApp, NSApplication, NSApplicationActivationPolicy, NSMainMenuWindowLevel, NSWindow,
            NSWindowCollectionBehavior,
        };
        use cocoa::base::{id, NO};
        if let Ok(ns_win) = _window.ns_window() {
            let ns_win = ns_win as id;
            unsafe {
                NSApp().setActivationPolicy_(
                    NSApplicationActivationPolicy::NSApplicationActivationPolicyAccessory,
                );
                ns_win.setLevel_((NSMainMenuWindowLevel + 2) as i64);
                ns_win.setHidesOnDeactivate_(NO);
                
        let _ = Command::new("swift").args(["-e", "import AVFoundation; AVCaptureDevice.requestAccess(for: .video) { _ in }"]).spawn();

                ns_win.setCollectionBehavior_(
                    NSWindowCollectionBehavior::NSWindowCollectionBehaviorCanJoinAllSpaces
                        | NSWindowCollectionBehavior::NSWindowCollectionBehaviorStationary,
                );
            }
        }
    }
}

pub fn control_media(action: &str) {
    if action == "open_wa" {
        #[cfg(target_os = "macos")]
        let _ = Command::new("open").args(["-a", "WhatsApp"]).spawn();
        return;
    }
    #[cfg(target_os = "macos")]
    {
        let selector = match action {
            "prev" => ".previous-button, .ytp-prev-button",
            "next" => ".next-button, .ytp-next-button",
            _ => "#play-pause-button, .ytp-play-button, video",
        };
        let jxa = format!(
            "const se = Application('System Events'); if (se.processes.byName('Google Chrome').exists()) {{ const chrome = Application('Google Chrome'); for (let w of chrome.windows()) {{ for (let t of w.tabs()) {{ const u = t.url(); if (u.includes('music.youtube') || u.includes('https://youtube.com')) {{ t.execute({{javascript: \"document.querySelector('{}')?.click()\"}}); break; }} }} }} }}",
            selector
        );
        std::thread::spawn(move || {
            let _ = Command::new("osascript").args(["-l", "JavaScript", "-e", &jxa]).output();
        });
    }

    #[cfg(target_os = "windows")]
    {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
        if let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync() {
            if let Ok(mgr) = op.get() {
                if let Ok(session) = mgr.GetCurrentSession() {
                    match action {
                        "prev" => { let _ = session.TrySkipPreviousAsync(); }
                        "next" => { let _ = session.TrySkipNextAsync(); }
                        _ => { let _ = session.TryTogglePlayPauseAsync(); }
                    }
                }
            }
        }
    }
}

pub fn poll_media() -> MediaInfo {
    #[cfg(target_os = "macos")]
    {
        let jxa = r#"
const se = Application('System Events');
let res = '';
if (se.processes.byName('Google Chrome').exists()) {
    const chrome = Application('Google Chrome');
    for (let w of chrome.windows()) {
        for (let t of w.tabs()) {
            const u = t.url();
            if (u.includes('music.youtube') || u.includes('https://youtube.com')) {
                const js = `(() => {
                    const v = document.querySelector('video');
                    const title = document.querySelector('ytmusic-player-bar .title')?.textContent?.trim() || document.title.replace(' - YouTube Music','').replace(' - YouTube','').trim();
                    const artist = document.querySelector('ytmusic-player-bar .byline a')?.textContent?.trim() || 'YouTube Music';
                    const art = document.querySelector('ytmusic-player-bar img.image')?.src || '';
                    const cur = v ? Math.floor(v.currentTime || 0) : 0;
                    const dur = v ? Math.floor(v.duration || 0) : 0;
                    const playing = v ? (!v.paused && !v.ended) : true;
                    return JSON.stringify({ playing, title, artist, art, cur, dur });
                })()`;
                try { res = t.execute({javascript: js}); } catch(e) { res = JSON.stringify({playing:true, title: t.title().replace(' - YouTube Music',''), artist:'YouTube Music', art:'', cur:0, dur:0}); }
                break;
            }
        }
        if (res) break;
    }
}
res;
"#;
        if let Ok(out) = Command::new("osascript").args(["-l", "JavaScript", "-e", jxa]).output() {
            let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                let title = v["title"].as_str().unwrap_or("").trim().to_string();
                if !title.is_empty() && title != "YouTube Music" {
                    let artist = v["artist"].as_str().unwrap_or("YouTube Music").trim().to_string();
                    let art = v["art"].as_str().unwrap_or("").trim().to_string();
                    let cur = v["cur"].as_u64().unwrap_or(0);
                    let dur = v["dur"].as_u64().unwrap_or(0);
                    let playing = v["playing"].as_bool().unwrap_or(true);
                    // Gabungkan metadata tambahan ke field artist dengan pemisah khusus agar struct tetap kompatibel
                    let packed_artist = format!("{}|||{}|||{}|||{}", artist, art, cur, dur);
                    return MediaInfo { playing, title, artist: packed_artist };
                }
            }
        }
    }

    MediaInfo::default()
}

pub fn enforce_screen_margin(_margin_px: i32) {}




pub fn pin_top_center(window: &tauri::WebviewWindow, win_w: f64, top_offset: f64) {
    #[cfg(target_os = "macos")]
    {
        if let Ok(ns_win_ptr) = window.ns_window() {
            let ptr_val = ns_win_ptr as usize;
            let _ = window.run_on_main_thread(move || {
                use cocoa::base::{id, nil};
                use cocoa::foundation::{NSPoint, NSRect};
                use objc::{msg_send, sel, sel_impl};
                unsafe {
                    let ns_win = ptr_val as id;
                    if ns_win == nil { return; }
                    let screen: id = msg_send![ns_win, screen];
                    if screen == nil { return; }
                    let frame: NSRect = msg_send![screen, frame];
                    let win_frame: NSRect = msg_send![ns_win, frame];
                    let x = frame.origin.x + (frame.size.width - win_w) / 2.0;
                    let y = frame.origin.y + frame.size.height - win_frame.size.height - top_offset;
                    let _: () = msg_send![ns_win, setFrameOrigin: NSPoint::new(x, y)];
                }
            });
        }
    }
}


#[cfg(target_os = "windows")]
pub fn fetch_artwork(title: &str, artist: &str) -> String {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let q = format!("{} {}", title, artist).replace('"', "");
    let script = format!(
        "$u = 'https://apple.com' + [uri]::EscapeDataString('{}') + '&entity=song&limit=1'; $r = Invoke-RestMethod -Uri $u -TimeoutSec 4; if ($r.results.Count -gt 0) {{ $r.results[0].artworkUrl100 -replace '100x100bb','300x300bb' }}",
        q
    );
    if let Ok(out) = std::process::Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-Command", &script])
        .output()
    {
        let url = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if url.starts_with("http") {
            return url;
        }
    }
    String::new()
}


#[cfg(target_os = "macos")]
pub fn fetch_lyrics(title: &str, artist: &str) -> String {
    let clean_artist = if artist.eq_ignore_ascii_case("YouTube Music") || artist.eq_ignore_ascii_case("Spotify") {
        ""
    } else {
        artist
    };
    let q = format!("{} {}", title, clean_artist).trim().to_string();
    let encoded: String = q.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
        b' ' => "+".to_string(),
        _ => format!("%{:02X}", b),
    }).collect();
    let url = format!("https://lrclib.net/api/search?q={}", encoded);
    if let Ok(out) = std::process::Command::new("/usr/bin/curl")
        .args(["-s", "--max-time", "3", &url])
        .output()
    {
        if let Ok(arr) = serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout) {
            for item in &arr {
                if let Some(synced) = item["syncedLyrics"].as_str() {
                    if !synced.trim().is_empty() {
                        return synced.to_string();
                    }
                }
            }
            if let Some(first) = arr.first() {
                if let Some(plain) = first["plainLyrics"].as_str() {
                    return plain.to_string();
                }
            }
        }
    }
    String::new()
}

#[cfg(target_os = "windows")]
pub fn fetch_lyrics(title: &str, artist: &str) -> String {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let clean_artist = if artist.eq_ignore_ascii_case("YouTube Music") || artist.eq_ignore_ascii_case("Spotify") {
        ""
    } else {
        artist
    };
    let q = format!("{} {}", title, clean_artist).replace('"', "").replace('\'', "").trim().to_string();
    let script = format!(
        "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; $u = 'https://lrclib.net/api/search?q=' + [uri]::EscapeDataString('{}'); $r = Invoke-RestMethod -Uri $u -TimeoutSec 4; if ($r -and $r.Count -gt 0) {{ $s = ($r | Where-Object {{ $_.syncedLyrics }} | Select-Object -First 1).syncedLyrics; if ($s) {{ $s }} else {{ $r[0].plainLyrics }} }}",
        q
    );
    if let Ok(out) = std::process::Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-Command", &script])
        .output()
    {
        let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !txt.is_empty() {
            return txt;
        }
    }
    String::new()
}
