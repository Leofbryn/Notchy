use crate::IslandNotification;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use tauri::{Emitter, WebviewWindow};

#[cfg(target_os = "macos")]
pub fn start_listener(window: WebviewWindow) {
    let win_http = window.clone();
    thread::spawn(move || {
        if let Ok(listener) = TcpListener::bind("127.0.0.1:9876") {
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let mut buffer = [0; 2048];
                if let Ok(size) = stream.read(&mut buffer) {
                    let req = String::from_utf8_lossy(&buffer[..size]);
                    if let Some(body_idx) = req.find("\r\n\r\n") {
                        let body = req[body_idx + 4..].trim();
                        if !body.is_empty() {
                            let parts: Vec<&str> = body.split('|').collect();
                            let app = parts.first().unwrap_or(&"App").to_string();
                            let title = parts.get(1).unwrap_or(&"Notification").to_string();
                            let message = parts.get(2).unwrap_or(&"").to_string();
                            let _ = win_http.emit("island-notify", IslandNotification { app, title, message });
                        }
                    }
                    let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nOK");
                }
            }
        }
    });

    #[cfg(target_os = "macos")]
    {
        let win_mac = window.clone();
        thread::spawn(move || {
            use std::{env, fs, path::PathBuf, time::Instant};
            let home = env::var("HOME").unwrap_or_default();
            let wa_wal = PathBuf::from(&home).join("Library/Group Containers/group.net.whatsapp.WhatsApp.shared/ChatStorage.sqlite-wal");

            // Hanya ambil teks dari window NotificationCenter yang benar-benar milik WhatsApp
            let swift_ax = r#"
import Cocoa
import ApplicationServices

let apps = NSWorkspace.shared.runningApplications.filter {
    $0.bundleIdentifier == "com.apple.notificationcenterui" || $0.localizedName == "NotificationCenter"
}
func collectTexts(_ el: AXUIElement, _ out: inout [String], _ depth: Int) {
    if depth > 12 { return }
    var roleVal: AnyObject?
    AXUIElementCopyAttributeValue(el, kAXRoleAttribute as CFString, &roleVal)
    if (roleVal as? String) == "AXStaticText" {
        var val: AnyObject?
        if AXUIElementCopyAttributeValue(el, kAXValueAttribute as CFString, &val) == .success, let s = val as? String {
            let clean = s.trimmingCharacters(in: .whitespacesAndNewlines)
            if !clean.isEmpty && !out.contains(clean) { out.append(clean) }
        }
    }
    var descVal: AnyObject?
    if AXUIElementCopyAttributeValue(el, kAXDescriptionAttribute as CFString, &descVal) == .success, let d = descVal as? String {
        if d.contains("WhatsApp") && !out.contains("WhatsApp") { out.insert("WhatsApp", at: 0) }
    }
    var children: AnyObject?
    if AXUIElementCopyAttributeValue(el, kAXChildrenAttribute as CFString, &children) == .success, let arr = children as? [AXUIElement] {
        for c in arr { collectTexts(c, &out, depth + 1) }
    }
}
for app in apps {
    let axApp = AXUIElementCreateApplication(app.processIdentifier)
    var wins: AnyObject?
    if AXUIElementCopyAttributeValue(axApp, kAXWindowsAttribute as CFString, &wins) == .success, let wArr = wins as? [AXUIElement] {
        for w in wArr {
            var texts: [String] = []
            collectTexts(w, &texts, 0)
            if texts.contains("WhatsApp") {
                let filtered = texts.filter { $0 != "WhatsApp" && !$0.contains("Close") && !$0.contains("Options") }
                if filtered.count >= 2 {
                    print(filtered[0] + "|||" + filtered[1])
                    exit(0)
                }
            }
        }
    }
}
"#;
            let ax_src = "/tmp/di_ax_read.swift";
            let ax_bin = "/tmp/di_ax_read";
            let _ = fs::write(ax_src, swift_ax);
            let _ = Command::new("swiftc").args([ax_src, "-O", "-o", ax_bin]).output();

            let mut last_size = fs::metadata(&wa_wal).map(|m| m.len()).unwrap_or(0);
            let mut last_hit = Instant::now() - Duration::from_secs(10);
            let mut last_sig = String::new();

            loop {
                if let Ok(meta) = fs::metadata(&wa_wal) {
                    let sz = meta.len();
                    if sz > last_size && last_hit.elapsed() > Duration::from_secs(2) {
                        last_size = sz;
                        if !crate::OPT_WA.load(Ordering::Relaxed) { continue; }

                        let is_wa_front = Command::new("osascript")
                            .args(["-e", "tell application \"System Events\" to get name of first application process whose frontmost is true"])
                            .output()
                            .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "WhatsApp")
                            .unwrap_or(false);
                        if is_wa_front { continue; }

                        let mut sender = String::new();
                        let mut msg = String::new();

                        // Coba baca banner hingga 5x (tiap 140ms) begitu banner macOS muncul di kanan atas
                        for _ in 0..5 {
                            thread::sleep(Duration::from_millis(140));
                            if let Ok(out) = Command::new(ax_bin).output() {
                                let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
                                if let Some((s, m)) = raw.split_once("|||") {
                                    if !s.trim().is_empty() && !m.trim().is_empty() {
                                        sender = s.trim().to_string();
                                        msg = m.trim().to_string();
                                        break;
                                    }
                                }
                            }
                        }

                        let sig = format!("{}|{}", sender, msg);
                        if sender.is_empty() || msg.is_empty() || sig == last_sig {
                            continue;
                        }
                        last_sig = sig;
                        last_hit = Instant::now();

                        let _ = win_mac.emit("island-notify", IslandNotification {
                            app: "WhatsApp".to_string(),
                            title: sender,
                            message: msg,
                        });
                    }
                    last_size = sz;
                }
                thread::sleep(Duration::from_millis(120));
            }
        });
    }
}


#[cfg(target_os = "windows")]
pub fn start_listener(window: tauri::WebviewWindow) {
    use std::collections::HashSet;
    use std::os::windows::process::CommandExt;
    use std::time::Duration;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    std::thread::spawn(move || {
        let mut seen: HashSet<u32> = HashSet::new();
        let mut initialized = false;

        let ps_script = r#"
[Windows.UI.Notifications.Management.UserNotificationListener, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
[Windows.UI.Notifications.NotificationKinds, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
[Windows.UI.Notifications.KnownNotificationBindings, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
$listener = [Windows.UI.Notifications.Management.UserNotificationListener]::Current
$status = $listener.RequestAccessAsync().GetAwaiter().GetResult()
if ($status -eq 'Allowed') {
    $notifs = $listener.GetNotificationsAsync([Windows.UI.Notifications.NotificationKinds]::Toast).GetAwaiter().GetResult()
    foreach ($n in $notifs) {
        $app = $n.AppInfo.DisplayInfo.DisplayName
        $binding = $n.Notification.Visual.GetBinding([Windows.UI.Notifications.KnownNotificationBindings]::ToastGeneric)
        if ($binding) {
            $texts = $binding.GetTextElements() | ForEach-Object { $_.Text }
            $title = if ($texts.Count -gt 0) { $texts[0] } else { '' }
            $body = if ($texts.Count -gt 1) { ($texts[1..($texts.Count-1)] -join ' ') } else { '' }
            Write-Output "$($n.Id)|$app|$title|$body"
        }
    }
}
"#;

        loop {
            if let Ok(out) = std::process::Command::new("powershell")
                .creation_flags(CREATE_NO_WINDOW)
                .args(["-NoProfile", "-Command", ps_script])
                .output()
            {
                let stdout = String::from_utf8_lossy(&out.stdout);
                for line in stdout.lines() {
                    let parts: Vec<&str> = line.splitn(4, '|').collect();
                    if parts.len() == 4 {
                        if let Ok(nid) = parts[0].trim().parse::<u32>() {
                            if !seen.contains(&nid) {
                                seen.insert(nid);
                                if initialized {
                                    let app_lower = parts[1].to_lowercase();
                                    let title = parts[2].trim();
                                    let body = parts[3].trim();
                                    let is_wa = app_lower.contains("whatsapp")
                                        || title.to_lowercase().contains("whatsapp")
                                        || body.to_lowercase().contains("whatsapp");
                                    if is_wa && !title.is_empty() {
                                        let t_esc = serde_json::to_string(title).unwrap_or_default();
                                        let b_esc = serde_json::to_string(body).unwrap_or_default();
                                        let js = format!("if(window.__onNotify) window.__onNotify({}, {});", t_esc, b_esc);
                                        let _ = window.eval(&js);
                                    }
                                }
                            }
                        }
                    }
                }
                initialized = true;
            }
            std::thread::sleep(Duration::from_millis(1200));
        }
    });
}
