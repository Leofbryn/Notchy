mod notif;
mod platform;

use device_query::{DeviceQuery, DeviceState};
use serde::Serialize;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager, PhysicalPosition};

pub static OPT_HOVER: AtomicBool = AtomicBool::new(true);
pub static OPT_MARGIN: AtomicBool = AtomicBool::new(true);
pub static OPT_WA: AtomicBool = AtomicBool::new(true);
pub static MIRROR_LOCK: AtomicBool = AtomicBool::new(false);
pub static VOICE_ACTIVE: AtomicBool = AtomicBool::new(true);
pub static WATCH_DIR: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());
pub static IDLE_W: AtomicU32 = AtomicU32::new(112);
pub static IDLE_H: AtomicU32 = AtomicU32::new(38);

#[derive(Clone, Serialize)]
pub struct IslandNotification {
    pub app: String,
    pub title: String,
    pub message: String,
}

#[derive(Clone, Serialize, PartialEq, Default)]
pub struct MediaInfo {
    pub playing: bool,
    pub title: String,
    pub artist: String,
}

#[tauri::command]
fn set_mirror_lock(locked: bool) {
    MIRROR_LOCK.store(locked, Ordering::Relaxed);
}

#[tauri::command]
fn sync_all_settings(app_handle: tauri::AppHandle, json: String) {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
        if let Some(b) = v["hover"].as_bool() { OPT_HOVER.store(b, Ordering::Relaxed); }
        if let Some(b) = v["margin"].as_bool() { OPT_MARGIN.store(b, Ordering::Relaxed); }
        if let Some(b) = v["wa"].as_bool() { OPT_WA.store(b, Ordering::Relaxed); }
        if let Some(w) = v["w"].as_u64() { IDLE_W.store(w as u32, Ordering::Relaxed); }
        if let Some(h) = v["h"].as_u64() { IDLE_H.store(h as u32, Ordering::Relaxed); }
        if let Some(wf) = v["watchFolder"].as_str() {
            let clean = wf.trim().trim_end_matches('/').to_string();
            if !clean.is_empty() {
                if let Ok(mut w) = WATCH_DIR.write() { *w = clean.clone(); }
                let _ = std::fs::write("/tmp/di_watch_dir.txt", &clean);
            }
        }
    }
    if let Some(main_win) = app_handle.get_webview_window("main") {
        let js = format!("if(window.__applySettings) window.__applySettings({});", json);
        let _ = main_win.eval(&js);
    }
}

#[tauri::command]
fn focus_island(window: tauri::WebviewWindow) {
    let _ = window.set_focus();
    platform::pin_top_center(&window, 600.0, 4.0);
}

#[tauri::command]
fn open_settings(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let _ = tauri::WebviewWindowBuilder::new(&app, "settings", tauri::WebviewUrl::App("index.html?view=settings".into()))
        .title("Notchy Settings")
        .inner_size(580.0, 460.0)
        .resizable(false)
        .center()
        .build();
}

#[tauri::command]
fn quit_app(app_handle: tauri::AppHandle) { app_handle.exit(0); }

#[tauri::command]
fn set_voice_listening(active: bool) {
    VOICE_ACTIVE.store(active, Ordering::Relaxed);
}

#[tauri::command]
fn launch_app_by_name(app_name: String) {
    let clean = app_name.trim().to_string();
    if clean.is_empty() { return; }
    #[cfg(target_os = "macos")]
    {
        let mapped = match clean.to_lowercase().as_str() {
            "photoshop" => "Adobe Photoshop 2025",
            "illustrator" => "Adobe Illustrator",
            "chrome" => "Google Chrome",
            "whatsapp" => "WhatsApp",
            "spotify" => "Spotify",
            "figma" => "Figma",
            "finder" => "Finder",
            "terminal" => "Terminal",
            _ => clean.as_str(),
        };
        let status = std::process::Command::new("open").args(["-a", mapped]).status();
        if status.is_err() || !status.unwrap().success() {
            let _ = std::process::Command::new("open").args(["-a", &clean]).spawn();
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let cmd = match clean.to_lowercase().as_str() {
            "photoshop" => "Photoshop.exe",
            "illustrator" => "Illustrator.exe",
            "chrome" => "chrome.exe",
            "edge" => "msedge.exe",
            "spotify" => "Spotify.exe",
            "whatsapp" => "explorer.exe shell:AppsFolder\\5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App",
            "figma" => "Figma.exe",
            "explorer" => "explorer.exe",
            _ => clean.as_str(),
        };
        let _ = std::process::Command::new("cmd")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["/C", "start", "", cmd])
            .spawn();
    }
}

#[tauri::command]
fn pick_screen_color(app_handle: tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    {
        let app_clone = app_handle.clone();
        thread::spawn(move || {
            let swift_lines = [
                "import Cocoa",
                "let app = NSApplication.shared",
                "app.setActivationPolicy(.accessory)",
                "let sampler = NSColorSampler()",
                "sampler.show { selectedColor in",
                "    if let color = selectedColor?.usingColorSpace(.sRGB) {",
                "        let r = Int(round(color.redComponent * 255.0))",
                "        let g = Int(round(color.greenComponent * 255.0))",
                "        let b = Int(round(color.blueComponent * 255.0))",
                "        let hex = String(format: \"#%02X%02X%02X\", r, g, b)",
                "        let pb = NSPasteboard.general",
                "        pb.clearContents()",
                "        pb.setString(hex, forType: .string)",
                "        print(hex)",
                "        fflush(stdout)",
                "    }",
                "    NSApp.terminate(nil)",
                "}",
                "app.run()",
            ];
            let _ = std::fs::write("/tmp/di_picker.swift", swift_lines.join("\n"));
            if let Ok(out) = std::process::Command::new("swift").arg("/tmp/di_picker.swift").output() {
                let hex = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if hex.starts_with('#') && hex.len() == 7 {
                    if let Some(w) = app_clone.get_webview_window("main") {
                        let js = format!("if(window.__onColorPicked) window.__onColorPicked(\"{}\");", hex);
                        let _ = w.eval(&js);
                    }
                }
            }
        });
    }
}

#[tauri::command]
fn airdrop_files(paths: Vec<String>) {
    #[cfg(target_os = "macos")]
    {
        if paths.is_empty() { return; }
        let swift_code = r#"
import Cocoa

class AirDropDelegate: NSObject, NSSharingServiceDelegate {
    func sharingService(_ sharingService: NSSharingService, didShareItems items: [Any]) {
        NSApp.terminate(nil)
    }
    func sharingService(_ sharingService: NSSharingService, didFailToShareItems items: [Any], error: Error) {
        NSApp.terminate(nil)
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let args = Array(CommandLine.arguments.dropFirst())
let urls = args.map { URL(fileURLWithPath: $0) }
let delegate = AirDropDelegate()

if let service = NSSharingService(named: .sendViaAirDrop) {
    service.delegate = delegate
    service.perform(withItems: urls)
}
// Tutup otomatis maksimal 90 detik jika dibiarkan tanpa aksi
DispatchQueue.main.asyncAfter(deadline: .now() + 90) {
    NSApp.terminate(nil)
}
app.run()
"#;
        let _ = std::fs::write("/tmp/di_airdrop.swift", swift_code);
        let mut cmd_args = vec!["/tmp/di_airdrop.swift".to_string()];
        cmd_args.extend(paths);
        let _ = std::process::Command::new("swift").args(&cmd_args).spawn();
    }
}

#[tauri::command]
fn copy_multiple_files(paths: Vec<String>) {
    #[cfg(target_os = "macos")]
    {
        if paths.is_empty() { return; }
        let swift_code = r#"
import Cocoa
let args = Array(CommandLine.arguments.dropFirst())
let urls = args.map { URL(fileURLWithPath: $0) as NSURL }
let pb = NSPasteboard.general
pb.clearContents()
pb.writeObjects(urls)
"#;
        let _ = std::fs::write("/tmp/di_copymulti.swift", swift_code);
        let mut cmd_args = vec!["/tmp/di_copymulti.swift".to_string()];
        cmd_args.extend(paths);
        let _ = std::process::Command::new("swift").args(&cmd_args).output();
    }
}

#[tauri::command]
fn copy_file_path(path: String) {
    #[cfg(target_os = "macos")]
    {
        let escaped = path.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!("set the clipboard to (POSIX file \"{}\")", escaped);
        let _ = std::process::Command::new("osascript").args(["-e", &script]).output();
    }
}

#[tauri::command]
fn copy_text(text: String) {
    #[cfg(target_os = "macos")]
    if let Ok(mut child) = std::process::Command::new("/usr/bin/pbcopy").stdin(std::process::Stdio::piped()).spawn() {
        use std::io::Write;
        if let Some(mut stdin) = child.stdin.take() { let _ = stdin.write_all(text.as_bytes()); }
    }
}

#[tauri::command]
fn trigger_island(app_handle: tauri::AppHandle, app: String, title: String, message: String) {
    let _ = app_handle.emit("island-notify", IslandNotification { app, title, message });
}

#[tauri::command]
fn media_action(action: String) { platform::control_media(&action); }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::TrayIconBuilder;

            let toggle_i = MenuItem::with_id(app, "toggle", "Show / Hide Island", true, None::<&str>)?;
            let settings_i = MenuItem::with_id(app, "settings", "Settings...", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit Notchy", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle_i, &settings_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Notchy")
                .on_menu_event(|app_handle, event| match event.id.as_ref() {
                    "toggle" => {
                        if let Some(w) = app_handle.get_webview_window("main") {
                            if w.is_visible().unwrap_or(true) {
                                let _ = w.hide();
                            } else {
                                let _ = w.show();
                            }
                        }
                    }
                    "settings" => {
                        open_settings(app_handle.clone());
                    }
                    "quit" => {
                        app_handle.exit(0);
                    }
                    _ => {}
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app);

            let window = app.get_webview_window("main").unwrap();
            platform::setup_window_level(&window);

            let mut win_x = 0.0;
            let win_y = if cfg!(target_os = "macos") { 4.0 } else { 6.0 };
            let win_w = 600.0;

            let mut scale_factor = 1.0_f64;
            if let Ok(Some(monitor)) = window.primary_monitor() {
                let screen_size = monitor.size();
                scale_factor = monitor.scale_factor();
                let phys_win_w = (win_w * scale_factor) as i32;
                let x = (screen_size.width as i32 - phys_win_w) / 2;
                let y = (win_y * scale_factor) as i32;
                let _ = window.set_position(PhysicalPosition::new(x, y));
                win_x = (screen_size.width as f64 / scale_factor - win_w) / 2.0;
            }

            let _ = window.set_ignore_cursor_events(true);

            let win_hover = window.clone();
            let was_hovered = Arc::new(AtomicBool::new(false));
            thread::spawn(move || {
                let device_state = DeviceState::new();
                let mut tick: u8 = 0;
                let mut was_down = false;

                loop {
                    tick = tick.wrapping_add(1);
                    let mouse = device_state.get_mouse();
                    let div = if cfg!(target_os = "windows") { scale_factor } else { 1.0 };
                    let mx = (mouse.coords.0 as f64) / div;
                    let my = (mouse.coords.1 as f64) / div;
                    let is_down = mouse.button_pressed.iter().any(|&b| b);
                    if is_down && !was_down {
                        let _ = win_hover.eval("if(window.__winkRobot) window.__winkRobot();");
                    }
                    was_down = is_down;
                    let currently_hovered = was_hovered.load(Ordering::Relaxed);
                    let m_lock = MIRROR_LOCK.load(Ordering::Relaxed);
                    let allow_hover = OPT_HOVER.load(Ordering::Relaxed);

                    let (pill_w, pill_h) = if m_lock {
                        (240.0, 240.0)
                    } else if currently_hovered {
                        (560.0, 220.0)
                    } else {
                        (IDLE_W.load(Ordering::Relaxed) as f64, IDLE_H.load(Ordering::Relaxed) as f64)
                    };

                    let pill_left = win_x + (win_w - pill_w) / 2.0;
                    let in_box = mx >= pill_left && mx <= (pill_left + pill_w) && my >= 0.0 && my <= (win_y + pill_h + 24.0);

                    if m_lock && !in_box && is_down {
                        MIRROR_LOCK.store(false, Ordering::Relaxed);
                        let _ = win_hover.eval("if(window.__closeMirrorOutside) window.__closeMirrorOutside();");
                    }

                    let is_inside = if MIRROR_LOCK.load(Ordering::Relaxed) {
                        true
                    } else if allow_hover {
                        in_box
                    } else if !currently_hovered && in_box && is_down {
                        thread::sleep(Duration::from_millis(160));
                        true
                    } else if currently_hovered && !in_box && (is_down || my > 260.0) {
                        false
                    } else {
                        currently_hovered
                    };

                    if is_inside != currently_hovered {
                        was_hovered.store(is_inside, Ordering::Relaxed);
                        let _ = win_hover.set_ignore_cursor_events(!is_inside);
                        platform::pin_top_center(&win_hover, 600.0, 4.0);
                        platform::pin_top_center(&win_hover, 600.0, 4.0);
                        if is_inside {
                            // no focus steal
                            let _ = win_hover.eval("if (!document.getElementById('island').classList.contains('notify')) { document.getElementById('island').classList.add('expanded'); }");
                        } else {
                            let _ = win_hover.eval("document.getElementById('island').classList.remove('expanded');");
                        }
                    }

                    if tick % 3 == 0 {
                        let dx = ((mx - (win_x + win_w / 2.0)) / 140.0).clamp(-3.5, 3.5);
                        let dy = ((my - (win_y + 12.0)) / 180.0).clamp(-2.0, 2.5);
                        let _ = win_hover.eval(&format!("if(window.__moveEyes) window.__moveEyes({:.2},{:.2});", dx, dy));
                    }
                    thread::sleep(Duration::from_millis(25));
                }
            });

            let win_app = window.clone();
            thread::spawn(move || {
                let mut last_design = false;
                let mut last_app_name = String::new();
                loop {
                    #[cfg(target_os = "macos")]
                    if let Ok(out) = std::process::Command::new("osascript")
                        .args(["-e", "tell application \"System Events\" to get name of first application process whose frontmost is true"])
                        .output()
                    {
                        let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
                        let lower = name.to_lowercase();
                        let is_design = lower.contains("photoshop")
                            || lower.contains("illustrator")
                            || lower.contains("figma")
                            || lower.contains("affinity")
                            || lower.contains("canva")
                            || lower.contains("sketch");
                        if is_design != last_design || (is_design && name != last_app_name) {
                            last_design = is_design;
                            last_app_name = name.clone();
                            let escaped = serde_json::to_string(&name).unwrap_or_default();
                            let js = format!("if(window.__setDesignMode) window.__setDesignMode({}, {});", is_design, escaped);
                            let _ = win_app.eval(&js);
                        }
                    }
                    thread::sleep(Duration::from_millis(1200));
                }
            });
            let win_media = window.clone();
            thread::spawn(move || {
                let mut last_media = MediaInfo::default();
                loop {
                    let current = platform::poll_media();
                    if current != last_media {
                        last_media = current.clone();
                        let _ = win_media.emit("island-media", current);
                    }
                    thread::sleep(Duration::from_secs(3));
                }
            });

            let win_bat = window.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(150));
                let mut last_state = String::new();
                let mut last_pct: u32 = 999;
                let mut ticks: u8 = 0;
                loop {
                    #[cfg(target_os = "macos")]
                    if let Ok(out) = std::process::Command::new("/usr/bin/pmset").args(["-g", "batt"]).output() {
                        let text = String::from_utf8_lossy(&out.stdout);
                        let is_ac = text.contains("AC Power");
                        for word in text.split_whitespace() {
                            if let Some(num_str) = word.strip_suffix("%;") {
                                if let Ok(pct) = num_str.parse::<u32>() {
                                    let is_low = !is_ac && pct <= 20;
                                    let mode = if is_ac { "charging" } else if is_low { "lowbat" } else { "normal" };
                                    ticks = ticks.wrapping_add(1);
                                    if true {
                                        last_state = mode.to_string();
                                        last_pct = pct;
                                        let _ = win_bat.eval(&format!("if(window.__setBattery) window.__setBattery(\"{}\", {});", mode, pct));
                                    }
                                    break;
                                }
                            }
                        }
                    }
                    #[cfg(target_os = "windows")]
                    {
                        use std::os::windows::process::CommandExt;
                        const CREATE_NO_WINDOW: u32 = 0x08000000;
                        if let Ok(out) = std::process::Command::new("powershell")
                            .creation_flags(CREATE_NO_WINDOW)
                            .args(["-NoProfile", "-Command", "$b = Get-CimInstance Win32_Battery; if ($b) { \"$($b.BatteryStatus)|$($b.EstimatedChargeRemaining)\" }"])
                            .output()
                        {
                            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                            let parts: Vec<&str> = text.split('|').collect();
                            if parts.len() == 2 {
                                let status: u32 = parts[0].trim().parse().unwrap_or(1);
                                if let Ok(pct) = parts[1].trim().parse::<u32>() {
                                    // BatteryStatus 2 = AC Power / Charging
                                    let is_ac = status == 2;
                                    let is_low = !is_ac && pct <= 20;
                                    let mode = if is_ac { "charging" } else if is_low { "lowbat" } else { "normal" };
                                    let _ = win_bat.eval(&format!("if(window.__setBattery) window.__setBattery(\"{}\", {});", mode, pct));
                                }
                            }
                        }
                    }
                    thread::sleep(Duration::from_secs(2));
                }
            });

            let win_sys = window.clone();
            thread::spawn(move || {
                use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
                thread::sleep(Duration::from_millis(600));
                let mut sys = System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()).with_memory(MemoryRefreshKind::everything()));
                thread::sleep(Duration::from_millis(250));
                loop {
                    sys.refresh_cpu_usage();
                    sys.refresh_memory();
                    let cpu = sys.global_cpu_usage().round() as u32;
                    let ram = if sys.total_memory() > 0 { ((sys.used_memory() as f64 / sys.total_memory() as f64) * 100.0).round() as u32 } else { 0 };
                    let _ = win_sys.eval(&format!("if(window.__setSysStats) window.__setSysStats({}, {});", cpu, ram));
                    thread::sleep(Duration::from_secs(2));
                }
            });

            let win_kb = window.clone();
            thread::spawn(move || {
                let kb_state = DeviceState::new();
                let mut prev_keys = HashSet::new();
                let mut is_typing = false;
                let mut last_key_time = Instant::now();
                loop {
                    let current_keys: HashSet<_> = kb_state.get_keys().into_iter().collect();
                    let is_shortcut = current_keys.iter().any(|k| {
                        let ks = format!("{:?}", k);
                        ks.contains("Meta") || ks.contains("Command") || ks.contains("Control") || ks.contains("Alt")
                    });
                    let has_new_key = !is_shortcut && current_keys.difference(&prev_keys).next().is_some();
                    prev_keys = current_keys;
                    if has_new_key {
                        last_key_time = Instant::now();
                        if !is_typing { is_typing = true; let _ = win_kb.eval("if(window.__setTyping) window.__setTyping(true);"); }
                        let _ = win_kb.eval("if(window.__stepHand) window.__stepHand();");
                    } else if is_typing && last_key_time.elapsed() > Duration::from_millis(600) {
                        is_typing = false;
                        let _ = win_kb.eval("if(window.__setTyping) window.__setTyping(false);");
                    }
                    thread::sleep(Duration::from_millis(16));
                }
            });

            let win_click = window.clone();
            thread::spawn(move || {
                use std::io::{BufRead, BufReader};
                use std::process::{Command, Stdio};
                return; let tap_src = "/tmp/di_click_tap.swift";
                let tap_bin = "/tmp/di_click_tap";
                let swift_code = "import Cocoa\nlet app = NSApplication.shared\nNSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { _ in print(\"CLICK\"); fflush(stdout) }\nNSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { e in print(\"CLICK\"); fflush(stdout); return e }\napp.run()\n";
                let _ = std::fs::write(tap_src, swift_code);
                let _ = Command::new("swiftc").args([tap_src, "-O", "-o", tap_bin]).output();
                if let Ok(mut child) = Command::new(tap_bin).stdout(Stdio::piped()).spawn() {
                    if let Some(out) = child.stdout.take() {
                        for line in BufReader::new(out).lines().flatten() {
                            if line.trim() == "CLICK" {
                                let _ = win_click.eval("if(window.__winkRobot) window.__winkRobot();");
                            }
                        }
                    }
                }
            });
            let win_clip = window.clone();
            thread::spawn(move || {
                let mut last_clip = String::new();
                if let Ok(out) = std::process::Command::new("/usr/bin/pbpaste").output() {
                    last_clip = String::from_utf8_lossy(&out.stdout).to_string();
                }
                loop {
                    thread::sleep(Duration::from_millis(700));
                    if let Ok(out) = std::process::Command::new("/usr/bin/pbpaste").output() {
                        let cur = String::from_utf8_lossy(&out.stdout).to_string();
                        let trimmed = cur.trim();
                        if !trimmed.is_empty() && cur != last_clip && trimmed.len() <= 800 {
                            last_clip = cur.clone();
                            if let Ok(escaped) = serde_json::to_string(trimmed) {
                                let _ = win_clip.eval(&format!("if(window.__onClipboardCopy) window.__onClipboardCopy({});", escaped));
                            }
                        }
                    }
                }
            });
            let win_voice = window.clone();
            thread::spawn(move || {
                loop {
                    if !VOICE_ACTIVE.load(Ordering::Relaxed) {
                        thread::sleep(Duration::from_millis(400));
                        continue;
                    }

                    #[cfg(target_os = "macos")]
                    {
                        use std::io::{BufRead, BufReader};
                        use std::process::{Command, Stdio};

                        let swift_voice = r#"
import Foundation
import Speech
import AVFoundation

let sem = DispatchSemaphore(value: 0)
SFSpeechRecognizer.requestAuthorization { _ in sem.signal() }
sem.wait()

guard let recognizer = SFSpeechRecognizer(locale: Locale(identifier: "en-US")), recognizer.isAvailable else { exit(0) }
let engine = AVAudioEngine()
let req = SFSpeechAudioBufferRecognitionRequest()
req.shouldReportPartialResults = true

let input = engine.inputNode
let fmt = input.outputFormat(forBus: 0)
input.installTap(onBus: 0, bufferSize: 1024, format: fmt) { buf, _ in req.append(buf) }

var finished = false
var lastText = ""
let task = recognizer.recognitionTask(with: req) { res, err in
    if let r = res {
        lastText = r.bestTranscription.formattedString
        print("PARTIAL:" + lastText)
        fflush(stdout)
        if r.isFinal {
            print("FINAL:" + lastText)
            fflush(stdout)
            finished = true
        }
    }
    if err != nil {
        if !lastText.isEmpty {
            print("FINAL:" + lastText)
            fflush(stdout)
        }
        finished = true
    }
}

engine.prepare()
try? engine.start()
let deadline = Date().addingTimeInterval(6.0)
while !finished && Date() < deadline {
    RunLoop.current.run(until: Date().addingTimeInterval(0.1))
}
if !finished && !lastText.isEmpty {
    print("FINAL:" + lastText)
    fflush(stdout)
}
engine.stop()
input.removeTap(onBus: 0)
task.cancel()
"#;
                        let _ = std::fs::write("/tmp/notchy_voice.swift", swift_voice);
                        if let Ok(mut child) = Command::new("swift")
                            .arg("/tmp/notchy_voice.swift")
                            .stdout(Stdio::piped())
                            .spawn()
                        {
                            if let Some(stdout) = child.stdout.take() {
                                let reader = BufReader::new(stdout);
                                for line in reader.lines().flatten() {
                                    if let Some(p_txt) = line.strip_prefix("PARTIAL:") {
                                        if let Ok(esc) = serde_json::to_string(p_txt.trim()) {
                                            let _ = win_voice.eval(&format!("if(window.__onVoicePartial) window.__onVoicePartial({});", esc));
                                        }
                                    } else if let Some(f_txt) = line.strip_prefix("FINAL:") {
                                        if let Ok(esc) = serde_json::to_string(f_txt.trim()) {
                                            let _ = win_voice.eval(&format!("if(window.__onVoiceHeard) window.__onVoiceHeard({});", esc));
                                        }
                                    }
                                }
                            }
                            let _ = child.wait();
                        }
                    }

                    #[cfg(target_os = "windows")]
                    {
                        use std::os::windows::process::CommandExt;
                        const CREATE_NO_WINDOW: u32 = 0x08000000;
                        if let Ok(out) = std::process::Command::new("powershell")
                            .creation_flags(CREATE_NO_WINDOW)
                            .args(["-NoProfile", "-Command", "$b = Get-CimInstance Win32_Battery; if ($b) { \"$($b.BatteryStatus)|$($b.EstimatedChargeRemaining)\" }"])
                            .output()
                        {
                            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                            let parts: Vec<&str> = text.split('|').collect();
                            if parts.len() == 2 {
                                let status: u32 = parts[0].trim().parse().unwrap_or(1);
                                if let Ok(pct) = parts[1].trim().parse::<u32>() {
                                    // BatteryStatus 2 = AC Power / Charging
                                    let is_ac = status == 2;
                                    let is_low = !is_ac && pct <= 20;
                                    let mode = if is_ac { "charging" } else if is_low { "lowbat" } else { "normal" };
                                    let _ = win_bat.eval(&format!("if(window.__setBattery) window.__setBattery(\"{}\", {});", mode, pct));
                                }
                            }
                        }
                    }
                    thread::sleep(Duration::from_secs(2));
                }
            });

            let win_sys = window.clone();
            thread::spawn(move || {
                use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
                thread::sleep(Duration::from_millis(600));
                let mut sys = System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()).with_memory(MemoryRefreshKind::everything()));
                thread::sleep(Duration::from_millis(250));
                loop {
                    sys.refresh_cpu_usage();
                    sys.refresh_memory();
                    let cpu = sys.global_cpu_usage().round() as u32;
                    let ram = if sys.total_memory() > 0 { ((sys.used_memory() as f64 / sys.total_memory() as f64) * 100.0).round() as u32 } else { 0 };
                    let _ = win_sys.eval(&format!("if(window.__setSysStats) window.__setSysStats({}, {});", cpu, ram));
                    thread::sleep(Duration::from_secs(2));
                }
            });

            let win_kb = window.clone();
            thread::spawn(move || {
                let kb_state = DeviceState::new();
                let mut prev_keys = HashSet::new();
                let mut is_typing = false;
                let mut last_key_time = Instant::now();
                loop {
                    let current_keys: HashSet<_> = kb_state.get_keys().into_iter().collect();
                    let is_shortcut = current_keys.iter().any(|k| {
                        let ks = format!("{:?}", k);
                        ks.contains("Meta") || ks.contains("Command") || ks.contains("Control") || ks.contains("Alt")
                    });
                    let has_new_key = !is_shortcut && current_keys.difference(&prev_keys).next().is_some();
                    prev_keys = current_keys;
                    if has_new_key {
                        last_key_time = Instant::now();
                        if !is_typing { is_typing = true; let _ = win_kb.eval("if(window.__setTyping) window.__setTyping(true);"); }
                        let _ = win_kb.eval("if(window.__stepHand) window.__stepHand();");
                    } else if is_typing && last_key_time.elapsed() > Duration::from_millis(600) {
                        is_typing = false;
                        let _ = win_kb.eval("if(window.__setTyping) window.__setTyping(false);");
                    }
                    thread::sleep(Duration::from_millis(16));
                }
            });

            let win_click = window.clone();
            thread::spawn(move || {
                use std::io::{BufRead, BufReader};
                use std::process::{Command, Stdio};
                return; let tap_src = "/tmp/di_click_tap.swift";
                let tap_bin = "/tmp/di_click_tap";
                let swift_code = "import Cocoa\nlet app = NSApplication.shared\nNSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { _ in print(\"CLICK\"); fflush(stdout) }\nNSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { e in print(\"CLICK\"); fflush(stdout); return e }\napp.run()\n";
                let _ = std::fs::write(tap_src, swift_code);
                let _ = Command::new("swiftc").args([tap_src, "-O", "-o", tap_bin]).output();
                if let Ok(mut child) = Command::new(tap_bin).stdout(Stdio::piped()).spawn() {
                    if let Some(out) = child.stdout.take() {
                        for line in BufReader::new(out).lines().flatten() {
                            if line.trim() == "CLICK" {
                                let _ = win_click.eval("if(window.__winkRobot) window.__winkRobot();");
                            }
                        }
                    }
                }
            });
            let win_clip = window.clone();
            thread::spawn(move || {
                let mut last_clip = String::new();
                if let Ok(out) = std::process::Command::new("/usr/bin/pbpaste").output() {
                    last_clip = String::from_utf8_lossy(&out.stdout).to_string();
                }
                loop {
                    thread::sleep(Duration::from_millis(700));
                    if let Ok(out) = std::process::Command::new("/usr/bin/pbpaste").output() {
                        let cur = String::from_utf8_lossy(&out.stdout).to_string();
                        let trimmed = cur.trim();
                        if !trimmed.is_empty() && cur != last_clip && trimmed.len() <= 800 {
                            last_clip = cur.clone();
                            if let Ok(escaped) = serde_json::to_string(trimmed) {
                                let _ = win_clip.eval(&format!("if(window.__onClipboardCopy) window.__onClipboardCopy({});", escaped));
                            }
                        }
                    }
                }
            });
            let win_voice = window.clone();
            thread::spawn(move || {
                loop {
                    if !VOICE_ACTIVE.load(Ordering::Relaxed) {
                        thread::sleep(Duration::from_millis(400));
                        continue;
                    }

                    #[cfg(target_os = "macos")]
                    {
                        let swift_voice = r#"
import Foundation
import Speech
import AVFoundation

let sem = DispatchSemaphore(value: 0)
SFSpeechRecognizer.requestAuthorization { _ in sem.signal() }
sem.wait()

guard let recognizer = SFSpeechRecognizer(locale: Locale(identifier: "en-US")), recognizer.isAvailable else { exit(0) }
let engine = AVAudioEngine()
let req = SFSpeechAudioBufferRecognitionRequest()
req.shouldReportPartialResults = true

let input = engine.inputNode
let fmt = input.outputFormat(forBus: 0)
input.installTap(onBus: 0, bufferSize: 1024, format: fmt) { buf, _ in req.append(buf) }

var finished = false
let task = recognizer.recognitionTask(with: req) { res, err in
    if let r = res {
        let txt = r.bestTranscription.formattedString
        print("VOICE:" + txt)
        fflush(stdout)
        if r.isFinal { finished = true }
    }
    if err != nil { finished = true }
}

engine.prepare()
try? engine.start()
let deadline = Date().addingTimeInterval(6.0)
while !finished && Date() < deadline {
    RunLoop.current.run(until: Date().addingTimeInterval(0.1))
}
engine.stop()
input.removeTap(onBus: 0)
task.cancel()
"#;
                        let _ = std::fs::write("/tmp/notchy_voice.swift", swift_voice);
                        if let Ok(out) = std::process::Command::new("swift").arg("/tmp/notchy_voice.swift").output() {
                            let stdout = String::from_utf8_lossy(&out.stdout);
                            if let Some(last_line) = stdout.lines().filter(|l| l.starts_with("VOICE:")).last() {
                                let spoken = last_line.trim_start_matches("VOICE:").trim();
                                if !spoken.is_empty() {
                                    if let Ok(esc) = serde_json::to_string(spoken) {
                                        let _ = win_voice.eval(&format!("if(window.__onVoiceHeard) window.__onVoiceHeard({});", esc));
                                    }
                                }
                            }
                        }
                    }

                    #[cfg(target_os = "windows")]
                    {
                        use std::os::windows::process::CommandExt;
                        const CREATE_NO_WINDOW: u32 = 0x08000000;
                        let ps_voice = r#"
Add-Type -AssemblyName System.Speech
$rec = New-Object System.Speech.Recognition.SpeechRecognitionEngine
$rec.SetInputToDefaultAudioDevice()
$choices = New-Object System.Speech.Recognition.Choices
$choices.Add(@("hey notchy open photoshop","hey notchy open illustrator","hey notchy open chrome","hey notchy open spotify","hey notchy open whatsapp","hey notchy open figma","hey notchy pick color","hey notchy airdrop","hey notchy next song","hey notchy pause","hey notchy play","hey notchy settings"))
$gb = New-Object System.Speech.Recognition.GrammarBuilder
$gb.Append($choices)
$rec.LoadGrammar((New-Object System.Speech.Recognition.Grammar($gb)))
$res = $rec.Recognize((New-Object System.TimeSpan(0,0,5)))
if ($res) { Write-Output $res.Text }
"#;
                        if let Ok(out) = std::process::Command::new("powershell")
                            .creation_flags(CREATE_NO_WINDOW)
                            .args(["-NoProfile", "-Command", ps_voice])
                            .output()
                        {
                            let spoken = String::from_utf8_lossy(&out.stdout).trim().to_string();
                            if !spoken.is_empty() {
                                if let Ok(esc) = serde_json::to_string(&spoken) {
                                    let _ = win_voice.eval(&format!("if(window.__onVoiceHeard) window.__onVoiceHeard({});", esc));
                                }
                            }
                        }
                    }

                    thread::sleep(Duration::from_millis(150));
                }
            });
                                                if !VOICE_ACTIVE.load(Ordering::Relaxed) {
                                        let _ = child.kill();
                                        break;
                                    }
                                    if let Some(p_txt) = line.strip_prefix("VOICE:") {
                                        if let Ok(esc) = serde_json::to_string(p_txt.trim()) {
                                            let _ = win_voice.eval(&format!("if(window.__onVoiceStream) window.__onVoiceStream({}, false);", esc));
                                        }
                                    } else if let Some(f_txt) = line.strip_prefix("FINAL:") {
                                        if let Ok(esc) = serde_json::to_string(f_txt.trim()) {
                                            let _ = win_voice.eval(&format!("if(window.__onVoiceStream) window.__onVoiceStream({}, true);", esc));
                                        }
                                    }
                                }
                            }
                            let _ = child.wait();
                        }
                        thread::sleep(Duration::from_millis(300));
                    }
                }
            });
            notif::start_listener(window.clone());
            let win_pos = window.clone();
            thread::spawn(move || {
                loop {
                    if let Ok(Some(mon)) = win_pos.primary_monitor() {
                        let sw = mon.size().width as i32;
                        let sf = mon.scale_factor();
                        let px = (sw - (600.0 * sf) as i32) / 2;
                        let py = ((if cfg!(target_os = "macos") { 4.0 } else { 6.0 }) * sf) as i32;
                        platform::pin_top_center(&win_pos, 600.0, 4.0);
                    }
                    if OPT_MARGIN.load(Ordering::Relaxed) { platform::enforce_screen_margin(46); }
                    thread::sleep(Duration::from_secs(2));
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![trigger_island, copy_text, copy_file_path, airdrop_files, pick_screen_color, set_voice_listening, launch_app_by_name, copy_multiple_files, media_action, open_settings, focus_island, quit_app, sync_all_settings, set_mirror_lock])
        .run(tauri::generate_context!())
        .expect("error running Tauri app");
}
