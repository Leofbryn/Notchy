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
    let data_url = format!("data:text/html;base64,PCFkb2N0eXBlIGh0bWw+CjxodG1sIGxhbmc9ImVuIj48aGVhZD48bWV0YSBjaGFyc2V0PSJVVEYtOCIgLz48dGl0bGU+U2V0dGluZ3M8L3RpdGxlPjxzdHlsZT4KKiB7IGJveC1zaXppbmc6IGJvcmRlci1ib3g7IG1hcmdpbjogMDsgcGFkZGluZzogMDsgdXNlci1zZWxlY3Q6IG5vbmU7IGZvbnQtZmFtaWx5OiAtYXBwbGUtc3lzdGVtLCBCbGlua01hY1N5c3RlbUZvbnQsICJTRiBQcm8gVGV4dCIsIHNhbnMtc2VyaWY7IC13ZWJraXQtZm9udC1zbW9vdGhpbmc6IGFudGlhbGlhc2VkOyB9Cmh0bWwsIGJvZHkgeyBiYWNrZ3JvdW5kOiAjMWMxYzFlOyAgd2lkdGg6IDEwMCU7IGhlaWdodDogMTAwJTsgYmFja2dyb3VuZDogIzFlMWUyMDsgY29sb3I6ICNmNWY1Zjc7IGRpc3BsYXk6IGZsZXg7IG92ZXJmbG93OiBoaWRkZW47IH0KLnNpZGViYXIgeyB3aWR0aDogMTk1cHg7IGJhY2tncm91bmQ6ICMxODE4MWE7IGJvcmRlci1yaWdodDogMXB4IHNvbGlkIHJnYmEoMjU1LDI1NSwyNTUsMC4wOCk7IHBhZGRpbmc6IDE2cHggMTBweDsgZGlzcGxheTogZmxleDsgZmxleC1kaXJlY3Rpb246IGNvbHVtbjsgZ2FwOiAzcHg7IH0KLm5hdi1pdGVtIHsgZGlzcGxheTogZmxleDsgYWxpZ24taXRlbXM6IGNlbnRlcjsgZ2FwOiA5cHg7IHBhZGRpbmc6IDdweCAxMHB4OyBib3JkZXItcmFkaXVzOiA3cHg7IGZvbnQtc2l6ZTogMTIuNXB4OyBmb250LXdlaWdodDogNTAwOyBjb2xvcjogI2QxZDFkNjsgY3Vyc29yOiBwb2ludGVyOyB9Ci5uYXYtaXRlbTpob3ZlciB7IGJhY2tncm91bmQ6IHJnYmEoMjU1LDI1NSwyNTUsMC4wNik7IH0KLm5hdi1pdGVtLmFjdGl2ZSB7IGJhY2tncm91bmQ6ICMwYTg0ZmY7IGNvbG9yOiAjZmZmOyB9Ci5uYXYtaWNvIHsgd2lkdGg6IDE4cHg7IGhlaWdodDogMThweDsgYm9yZGVyLXJhZGl1czogNXB4OyBkaXNwbGF5OiBmbGV4OyBhbGlnbi1pdGVtczogY2VudGVyOyBqdXN0aWZ5LWNvbnRlbnQ6IGNlbnRlcjsgZm9udC1zaXplOiAxMXB4OyBiYWNrZ3JvdW5kOiByZ2JhKDI1NSwyNTUsMjU1LDAuMTIpOyB9Ci5tYWluIHsgZmxleDogMTsgcGFkZGluZzogMjBweCAyNnB4OyBvdmVyZmxvdy15OiBhdXRvOyBkaXNwbGF5OiBmbGV4OyBmbGV4LWRpcmVjdGlvbjogY29sdW1uOyBnYXA6IDE4cHg7IH0KLmhlYWRlciB7IGRpc3BsYXk6IGZsZXg7IGp1c3RpZnktY29udGVudDogc3BhY2UtYmV0d2VlbjsgYWxpZ24taXRlbXM6IGNlbnRlcjsgfQouaGVhZGVyIGgyIHsgZm9udC1zaXplOiAxN3B4OyBmb250LXdlaWdodDogNjAwOyBsZXR0ZXItc3BhY2luZzogLTAuMDJlbTsgfQouYnRuLXF1aXQgeyBiYWNrZ3JvdW5kOiByZ2JhKDI1NSwyNTUsMjU1LDAuMDgpOyBib3JkZXI6IDFweCBzb2xpZCByZ2JhKDI1NSwyNTUsMjU1LDAuMSk7IGNvbG9yOiAjZjVmNWY3OyBwYWRkaW5nOiA1cHggMTJweDsgYm9yZGVyLXJhZGl1czogN3B4OyBmb250LXNpemU6IDEycHg7IGN1cnNvcjogcG9pbnRlcjsgfQouYnRuLXF1aXQ6aG92ZXIgeyBiYWNrZ3JvdW5kOiAjZWY0NDQ0OyBib3JkZXItY29sb3I6ICNlZjQ0NDQ7IH0KLnNlYy10aXRsZSB7IGZvbnQtc2l6ZTogMTJweDsgZm9udC13ZWlnaHQ6IDYwMDsgY29sb3I6ICM4ZThlOTM7IG1hcmdpbi1ib3R0b206IDhweDsgfQouY2FyZCB7IGJhY2tncm91bmQ6IHJnYmEoMjU1LDI1NSwyNTUsMC4wNDUpOyBib3JkZXI6IDFweCBzb2xpZCByZ2JhKDI1NSwyNTUsMjU1LDAuMDcpOyBib3JkZXItcmFkaXVzOiAxMXB4OyBvdmVyZmxvdzogaGlkZGVuOyB9Ci5yb3cgeyBkaXNwbGF5OiBmbGV4OyBqdXN0aWZ5LWNvbnRlbnQ6IHNwYWNlLWJldHdlZW47IGFsaWduLWl0ZW1zOiBjZW50ZXI7IHBhZGRpbmc6IDExcHggMTRweDsgYm9yZGVyLWJvdHRvbTogMXB4IHNvbGlkIHJnYmEoMjU1LDI1NSwyNTUsMC4wNik7IGZvbnQtc2l6ZTogMTIuNXB4OyB9Ci5yb3c6bGFzdC1jaGlsZCB7IGJvcmRlci1ib3R0b206IG5vbmU7IH0KLnRvZ2dsZSB7IHBvc2l0aW9uOiByZWxhdGl2ZTsgd2lkdGg6IDM2cHg7IGhlaWdodDogMjBweDsgfQoudG9nZ2xlIGlucHV0IHsgb3BhY2l0eTogMDsgd2lkdGg6IDA7IGhlaWdodDogMDsgfQouc2xpZGVyIHsgcG9zaXRpb246IGFic29sdXRlOyBpbnNldDogMDsgYmFja2dyb3VuZDogIzNhM2EzYzsgYm9yZGVyLXJhZGl1czogOTlweDsgdHJhbnNpdGlvbjogMC4yczsgY3Vyc29yOiBwb2ludGVyOyB9Ci5zbGlkZXI6OmJlZm9yZSB7IGNvbnRlbnQ6ICIiOyBwb3NpdGlvbjogYWJzb2x1dGU7IHdpZHRoOiAxNnB4OyBoZWlnaHQ6IDE2cHg7IGxlZnQ6IDJweDsgdG9wOiAycHg7IGJhY2tncm91bmQ6ICNmZmY7IGJvcmRlci1yYWRpdXM6IDUwJTsgdHJhbnNpdGlvbjogMC4yczsgfQppbnB1dDpjaGVja2VkICsgLnNsaWRlciB7IGJhY2tncm91bmQ6ICMwYTg0ZmY7IH0KaW5wdXQ6Y2hlY2tlZCArIC5zbGlkZXI6OmJlZm9yZSB7IHRyYW5zZm9ybTogdHJhbnNsYXRlWCgxNnB4KTsgfQouY29sb3ItZG90cyB7IGRpc3BsYXk6IGZsZXg7IGdhcDogOHB4OyB9Ci5jLWRvdCB7IHdpZHRoOiAxOHB4OyBoZWlnaHQ6IDE4cHg7IGJvcmRlci1yYWRpdXM6IDUwJTsgY3Vyc29yOiBwb2ludGVyOyBib3JkZXI6IDJweCBzb2xpZCB0cmFuc3BhcmVudDsgfQouYy1kb3QuYWN0aXZlIHsgYm9yZGVyLWNvbG9yOiAjZmZmOyB0cmFuc2Zvcm06IHNjYWxlKDEuMTIpOyB9CmlucHV0W3R5cGU9cmFuZ2VdIHsgYWNjZW50LWNvbG9yOiAjMGE4NGZmOyB3aWR0aDogMTUwcHg7IH0KLnRhYi1zZWMgeyBkaXNwbGF5OiBub25lOyBmbGV4LWRpcmVjdGlvbjogY29sdW1uOyBnYXA6IDE2cHg7IH0KLnRhYi1zZWMuYWN0aXZlIHsgZGlzcGxheTogZmxleDsgfQo8L3N0eWxlPjwvaGVhZD48Ym9keT4KPGRpdiBjbGFzcz0ic2lkZWJhciI+CjxkaXYgY2xhc3M9Im5hdi1pdGVtIGFjdGl2ZSIgZGF0YS10YWI9ImdlbmVyYWwiPjxzcGFuIGNsYXNzPSJuYXYtaWNvIj7impk8L3NwYW4+R2VuZXJhbDwvZGl2Pgo8ZGl2IGNsYXNzPSJuYXYtaXRlbSIgZGF0YS10YWI9ImFwcGVhcmFuY2UiPjxzcGFuIGNsYXNzPSJuYXYtaWNvIj7il4k8L3NwYW4+QXBwZWFyYW5jZTwvZGl2Pgo8ZGl2IGNsYXNzPSJuYXYtaXRlbSIgZGF0YS10YWI9Imh1ZHMiPjxzcGFuIGNsYXNzPSJuYXYtaWNvIj7il5I8L3NwYW4+SFVEcyAmYW1wOyBBbGVydHM8L2Rpdj4KPGRpdiBjbGFzcz0ibmF2LWl0ZW0iIGRhdGEtdGFiPSJhYm91dCI+PHNwYW4gY2xhc3M9Im5hdi1pY28iPmk8L3NwYW4+QWJvdXQ8L2Rpdj4KPC9kaXY+CjxkaXYgY2xhc3M9Im1haW4iPgo8ZGl2IGNsYXNzPSJoZWFkZXIiPjxoMiBpZD0icGFnZS10aXRsZSI+R2VuZXJhbDwvaDI+PGJ1dHRvbiBjbGFzcz0iYnRuLXF1aXQiIGlkPSJxdWl0LWJ0biI+UXVpdCBhcHA8L2J1dHRvbj48L2Rpdj4KPGRpdiBjbGFzcz0idGFiLXNlYyBhY3RpdmUiIGlkPSJzZWMtZ2VuZXJhbCI+CjxkaXY+PGRpdiBjbGFzcz0ic2VjLXRpdGxlIj5TeXN0ZW0gZmVhdHVyZXM8L2Rpdj48ZGl2IGNsYXNzPSJjYXJkIj4KPGRpdiBjbGFzcz0icm93Ij48c3Bhbj5PcGVuIG5vdGNoIG9uIGhvdmVyPC9zcGFuPjxsYWJlbCBjbGFzcz0idG9nZ2xlIj48aW5wdXQgdHlwZT0iY2hlY2tib3giIGlkPSJvcHQtaG92ZXIiIGNoZWNrZWQ+PHNwYW4gY2xhc3M9InNsaWRlciI+PC9zcGFuPjwvbGFiZWw+PC9kaXY+CjxkaXYgY2xhc3M9InJvdyI+PHNwYW4+QXV0by1wdXNoIHRvcCB3aW5kb3dzIGJlbG93IG5vdGNoPC9zcGFuPjxsYWJlbCBjbGFzcz0idG9nZ2xlIj48aW5wdXQgdHlwZT0iY2hlY2tib3giIGlkPSJvcHQtbWFyZ2luIiBjaGVja2VkPjxzcGFuIGNsYXNzPSJzbGlkZXIiPjwvc3Bhbj48L2xhYmVsPjwvZGl2Pgo8ZGl2IGNsYXNzPSJyb3ciPjxzcGFuPlNob3cgQ1BVICZhbXA7IFJBTSBtb25pdG9yPC9zcGFuPjxsYWJlbCBjbGFzcz0idG9nZ2xlIj48aW5wdXQgdHlwZT0iY2hlY2tib3giIGlkPSJvcHQtc3lzIiBjaGVja2VkPjxzcGFuIGNsYXNzPSJzbGlkZXIiPjwvc3Bhbj48L2xhYmVsPjwvZGl2Pgo8ZGl2IGNsYXNzPSJyb3ciIHN0eWxlPSJmbGV4LWRpcmVjdGlvbjpjb2x1bW47YWxpZ24taXRlbXM6c3RyZXRjaDtnYXA6OHB4Ij4KICA8ZGl2IHN0eWxlPSJkaXNwbGF5OmZsZXg7anVzdGlmeS1jb250ZW50OnNwYWNlLWJldHdlZW47YWxpZ24taXRlbXM6Y2VudGVyIj4KICAgIDxzcGFuPkF1dG8tZ3JhYiBkb3dubG9hZHMgZm9sZGVyPC9zcGFuPgogICAgPHNwYW4gaWQ9ImZvbGRlci1zdGF0dXMiIHN0eWxlPSJmb250LXNpemU6MTAuNXB4O2NvbG9yOiMzNGQzOTkiPjwvc3Bhbj4KICA8L2Rpdj4KICA8ZGl2IHN0eWxlPSJkaXNwbGF5OmZsZXg7Z2FwOjZweCI+CiAgICA8aW5wdXQgdHlwZT0idGV4dCIgaWQ9ImlucC1mb2xkZXIiIHBsYWNlaG9sZGVyPSIvVm9sdW1lcy9CQU5HT1IgMVRCL0Rvd25sb2FkcyIgc3R5bGU9ImZsZXg6MTtiYWNrZ3JvdW5kOnJnYmEoMCwwLDAsMC4zNSk7Ym9yZGVyOjFweCBzb2xpZCByZ2JhKDI1NSwyNTUsMjU1LDAuMTIpO2JvcmRlci1yYWRpdXM6N3B4O3BhZGRpbmc6NnB4IDlweDtjb2xvcjojZjVmNWY3O2ZvbnQtc2l6ZToxMS41cHg7b3V0bGluZTpub25lO3VzZXItc2VsZWN0OnRleHQiPgogICAgPGJ1dHRvbiBjbGFzcz0iYnRuLXF1aXQiIGlkPSJzYXZlLWZvbGRlci1idG4iIHN0eWxlPSJwYWRkaW5nOjVweCAxMXB4O2ZvbnQtc2l6ZToxMS41cHg7YmFja2dyb3VuZDojMGE4NGZmO2JvcmRlci1jb2xvcjojMGE4NGZmIj5BcHBseTwvYnV0dG9uPgogIDwvZGl2PgogIDxkaXYgaWQ9InZvbC1jaGlwcyIgc3R5bGU9ImRpc3BsYXk6ZmxleDtmbGV4LXdyYXA6d3JhcDtnYXA6NXB4Ij48L2Rpdj4KPC9kaXY+CjwvZGl2PjwvZGl2Pgo8ZGl2PjxkaXYgY2xhc3M9InNlYy10aXRsZSI+Tm90Y2ggc2l6aW5nPC9kaXY+PGRpdiBjbGFzcz0iY2FyZCI+CjxkaXYgY2xhc3M9InJvdyI+PHNwYW4+SWRsZSBwaWxsIHdpZHRoIOKAlCA8YiBpZD0ibGJsLXciPjExMjwvYj5weDwvc3Bhbj48aW5wdXQgdHlwZT0icmFuZ2UiIGlkPSJvcHQtdyIgbWluPSI5NiIgbWF4PSIxODAiIHZhbHVlPSIxMTIiPjwvZGl2Pgo8ZGl2IGNsYXNzPSJyb3ciPjxzcGFuPklkbGUgcGlsbCBoZWlnaHQg4oCUIDxiIGlkPSJsYmwtaCI+Mzg8L2I+cHg8L3NwYW4+PGlucHV0IHR5cGU9InJhbmdlIiBpZD0ib3B0LWgiIG1pbj0iMzAiIG1heD0iNDgiIHZhbHVlPSIzOCI+PC9kaXY+CjxkaXYgY2xhc3M9InJvdyI+PHNwYW4gc3R5bGU9ImNvbG9yOiM4ZThlOTMiPkRlZmF1bHQgc2l6ZSAoMTEyIMOXIDM4IHB4KTwvc3Bhbj48YnV0dG9uIGNsYXNzPSJidG4tcXVpdCIgaWQ9InJlc2V0LXNpemUtYnRuIiBzdHlsZT0icGFkZGluZzo0cHggMTBweDtmb250LXNpemU6MTEuNXB4Ij5SZXNldCB0byBkZWZhdWx0PC9idXR0b24+PC9kaXY+CjwvZGl2PjwvZGl2PjwvZGl2Pgo8ZGl2IGNsYXNzPSJ0YWItc2VjIiBpZD0ic2VjLWFwcGVhcmFuY2UiPgo8ZGl2PjxkaXYgY2xhc3M9InNlYy10aXRsZSI+Um9ib3QgZXllcyAmYW1wOyBhbmltYXRpb25zPC9kaXY+PGRpdiBjbGFzcz0iY2FyZCI+CjxkaXYgY2xhc3M9InJvdyI+PHNwYW4+RGVmYXVsdCBleWUgYWNjZW50IGNvbG9yPC9zcGFuPjxkaXYgY2xhc3M9ImNvbG9yLWRvdHMiPgo8ZGl2IGNsYXNzPSJjLWRvdCBhY3RpdmUiIGRhdGEtY29sb3I9IiMzOGJkZjgiIHN0eWxlPSJiYWNrZ3JvdW5kOiMzOGJkZjgiPjwvZGl2Pgo8ZGl2IGNsYXNzPSJjLWRvdCIgZGF0YS1jb2xvcj0iIzM0ZDM5OSIgc3R5bGU9ImJhY2tncm91bmQ6IzM0ZDM5OSI+PC9kaXY+CjxkaXYgY2xhc3M9ImMtZG90IiBkYXRhLWNvbG9yPSIjZmJiZjI0IiBzdHlsZT0iYmFja2dyb3VuZDojZmJiZjI0Ij48L2Rpdj4KPGRpdiBjbGFzcz0iYy1kb3QiIGRhdGEtY29sb3I9IiNmNDNmNWUiIHN0eWxlPSJiYWNrZ3JvdW5kOiNmNDNmNWUiPjwvZGl2Pgo8ZGl2IGNsYXNzPSJjLWRvdCIgZGF0YS1jb2xvcj0iI2E3OGJmYSIgc3R5bGU9ImJhY2tncm91bmQ6I2E3OGJmYSI+PC9kaXY+CjwvZGl2PjwvZGl2Pgo8ZGl2IGNsYXNzPSJyb3ciPjxzcGFuPlR5cGluZyBtaW5pLWtleWJvYXJkIGhhbmRzPC9zcGFuPjxsYWJlbCBjbGFzcz0idG9nZ2xlIj48aW5wdXQgdHlwZT0iY2hlY2tib3giIGlkPSJvcHQtdHlwaW5nIiBjaGVja2VkPjxzcGFuIGNsYXNzPSJzbGlkZXIiPjwvc3Bhbj48L2xhYmVsPjwvZGl2Pgo8ZGl2IGNsYXNzPSJyb3ciPjxzcGFuPkRhbmNlIHRvIG11c2ljIGJlYXQ8L3NwYW4+PGxhYmVsIGNsYXNzPSJ0b2dnbGUiPjxpbnB1dCB0eXBlPSJjaGVja2JveCIgaWQ9Im9wdC1kYW5jZSIgY2hlY2tlZD48c3BhbiBjbGFzcz0ic2xpZGVyIj48L3NwYW4+PC9sYWJlbD48L2Rpdj4KPC9kaXY+PC9kaXY+PC9kaXY+CjxkaXYgY2xhc3M9InRhYi1zZWMiIGlkPSJzZWMtaHVkcyI+CjxkaXY+PGRpdiBjbGFzcz0ic2VjLXRpdGxlIj5TbWFydCBub3RpZmljYXRpb25zICZhbXA7IEhVRHM8L2Rpdj48ZGl2IGNsYXNzPSJjYXJkIj4KPGRpdiBjbGFzcz0icm93Ij48c3Bhbj5XaGF0c0FwcCBsaXZlIG5vdGlmaWNhdGlvbiBiYW5uZXI8L3NwYW4+PGxhYmVsIGNsYXNzPSJ0b2dnbGUiPjxpbnB1dCB0eXBlPSJjaGVja2JveCIgaWQ9Im9wdC13YSIgY2hlY2tlZD48c3BhbiBjbGFzcz0ic2xpZGVyIj48L3NwYW4+PC9sYWJlbD48L2Rpdj4KPGRpdiBjbGFzcz0icm93Ij48c3Bhbj5DaGFyZ2luZyAmYW1wOyBMb3cgYmF0dGVyeSBleHByZXNzaW9uczwvc3Bhbj48bGFiZWwgY2xhc3M9InRvZ2dsZSI+PGlucHV0IHR5cGU9ImNoZWNrYm94IiBpZD0ib3B0LWJhdCIgY2hlY2tlZD48c3BhbiBjbGFzcz0ic2xpZGVyIj48L3NwYW4+PC9sYWJlbD48L2Rpdj4KPC9kaXY+PC9kaXY+PC9kaXY+CjxkaXYgY2xhc3M9InRhYi1zZWMiIGlkPSJzZWMtYWJvdXQiPgo8ZGl2IGNsYXNzPSJjYXJkIj48ZGl2IGNsYXNzPSJyb3ciPjxzcGFuPk5vdGNoeSBmb3IgRGVza3RvcDwvc3Bhbj48c3BhbiBzdHlsZT0iY29sb3I6IzhlOGU5MyI+djAuMS4wIMK3IFRhdXJpICsgUnVzdDwvc3Bhbj48L2Rpdj4KPGRpdiBjbGFzcz0icm93Ij48c3Bhbj5Mb2NhbCBXZWJob29rIEVuZHBvaW50PC9zcGFuPjxzcGFuIHN0eWxlPSJjb2xvcjojMzhiZGY4Ij5odHRwOi8vMTI3LjAuMC4xOjk4NzY8L3NwYW4+PC9kaXY+PC9kaXY+CjwvZGl2PjwvZGl2Pgo8c2NyaXB0Pgpjb25zdCBpbnZva2UgPSAoY21kLCBhcmdzKSA9PiB3aW5kb3cuX19UQVVSSV9fLmNvcmUuaW52b2tlKGNtZCwgYXJncyB8fCB7fSk7CmNvbnN0IGNmZyA9IEpTT04ucGFyc2UobG9jYWxTdG9yYWdlLmdldEl0ZW0oImRpX2NmZyIpIHx8ICJ7fSIpOwoKY29uc3Qgd0lucCA9IGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCJvcHQtdyIpOwpjb25zdCBoSW5wID0gZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoIm9wdC1oIik7Cgpjb25zdCBzYXZlID0gKCkgPT4gewogIGNvbnN0IHBheWxvYWQgPSB7CiAgICBob3ZlcjogZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoIm9wdC1ob3ZlciIpLmNoZWNrZWQsCiAgICBtYXJnaW46IGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCJvcHQtbWFyZ2luIikuY2hlY2tlZCwKICAgIHN5czogZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoIm9wdC1zeXMiKS5jaGVja2VkLAogICAgdHlwaW5nOiBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgib3B0LXR5cGluZyIpLmNoZWNrZWQsCiAgICBkYW5jZTogZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoIm9wdC1kYW5jZSIpLmNoZWNrZWQsCiAgICB3YTogZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoIm9wdC13YSIpLmNoZWNrZWQsCiAgICBiYXQ6IGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCJvcHQtYmF0IikuY2hlY2tlZCwKICAgIHc6IE51bWJlcih3SW5wLnZhbHVlKSwKICAgIGg6IE51bWJlcihoSW5wLnZhbHVlKSwKICAgIGV5ZUNvbG9yOiBjZmcuZXllQ29sb3IgfHwgIiMzOGJkZjgiLAogICAgd2F0Y2hGb2xkZXI6IGNmZy53YXRjaEZvbGRlciB8fCAiIgogIH07CiAgbG9jYWxTdG9yYWdlLnNldEl0ZW0oImRpX2NmZyIsIEpTT04uc3RyaW5naWZ5KHBheWxvYWQpKTsKICBpbnZva2UoInN5bmNfYWxsX3NldHRpbmdzIiwgeyBqc29uOiBKU09OLnN0cmluZ2lmeShwYXlsb2FkKSB9KS5jYXRjaCgoKSA9PiB7fSk7Cn07Cgpkb2N1bWVudC5xdWVyeVNlbGVjdG9yQWxsKCIubmF2LWl0ZW0iKS5mb3JFYWNoKGVsID0+IHsKICBlbC5hZGRFdmVudExpc3RlbmVyKCJjbGljayIsICgpID0+IHsKICAgIGRvY3VtZW50LnF1ZXJ5U2VsZWN0b3JBbGwoIi5uYXYtaXRlbSIpLmZvckVhY2gobiA9PiBuLmNsYXNzTGlzdC5yZW1vdmUoImFjdGl2ZSIpKTsKICAgIGRvY3VtZW50LnF1ZXJ5U2VsZWN0b3JBbGwoIi50YWItc2VjIikuZm9yRWFjaChzID0+IHMuY2xhc3NMaXN0LnJlbW92ZSgiYWN0aXZlIikpOwogICAgZWwuY2xhc3NMaXN0LmFkZCgiYWN0aXZlIik7CiAgICBjb25zdCB0YWIgPSBlbC5nZXRBdHRyaWJ1dGUoImRhdGEtdGFiIik7CiAgICBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgic2VjLSIgKyB0YWIpLmNsYXNzTGlzdC5hZGQoImFjdGl2ZSIpOwogICAgZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoInBhZ2UtdGl0bGUiKS50ZXh0Q29udGVudCA9IGVsLmxhc3RDaGlsZC50ZXh0Q29udGVudC50cmltKCk7CiAgfSk7Cn0pOwoKaWYgKGNmZy53KSB7IHdJbnAudmFsdWUgPSBjZmcudzsgZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoImxibC13IikudGV4dENvbnRlbnQgPSBjZmcudzsgfQppZiAoY2ZnLmgpIHsgaElucC52YWx1ZSA9IGNmZy5oOyBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgibGJsLWgiKS50ZXh0Q29udGVudCA9IGNmZy5oOyB9CmNvbnN0IGlucEZvbGRlciA9IGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCJpbnAtZm9sZGVyIik7CmNvbnN0IGZTdGF0dXMgPSBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgiZm9sZGVyLXN0YXR1cyIpOwppZiAoY2ZnLndhdGNoRm9sZGVyICYmIGlucEZvbGRlcikgaW5wRm9sZGVyLnZhbHVlID0gY2ZnLndhdGNoRm9sZGVyOwpkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgic2F2ZS1mb2xkZXItYnRuIik/LmFkZEV2ZW50TGlzdGVuZXIoImNsaWNrIiwgKCkgPT4gewogIGNmZy53YXRjaEZvbGRlciA9IGlucEZvbGRlci52YWx1ZS50cmltKCk7CiAgaW52b2tlKCJzZXRfd2F0Y2hfZm9sZGVyIiwgeyBwYXRoOiBjZmcud2F0Y2hGb2xkZXIgfSkuY2F0Y2goKCkgPT4ge30pOwogIHNhdmUoKTsKICBpZiAoZlN0YXR1cykgeyBmU3RhdHVzLnRleHRDb250ZW50ID0gIlNhdmVkISI7IHNldFRpbWVvdXQoKCkgPT4geyBmU3RhdHVzLnRleHRDb250ZW50ID0gIiI7IH0sIDE1MDApOyB9Cn0pOwppbnZva2UoImxpc3Rfdm9sdW1lcyIpLnRoZW4oKHZvbHMpID0+IHsKICBjb25zdCBib3ggPSBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgidm9sLWNoaXBzIik7CiAgaWYgKCFib3ggfHwgIUFycmF5LmlzQXJyYXkodm9scykpIHJldHVybjsKICB2b2xzLmZvckVhY2goKHYpID0+IHsKICAgIGNvbnN0IGNoaXAgPSBkb2N1bWVudC5jcmVhdGVFbGVtZW50KCJidXR0b24iKTsKICAgIGNoaXAuY2xhc3NOYW1lID0gImJ0bi1xdWl0IjsKICAgIGNoaXAuc3R5bGUuY3NzVGV4dCA9ICJwYWRkaW5nOjNweCA4cHg7Zm9udC1zaXplOjEwLjVweDtjb2xvcjojMzhiZGY4IjsKICAgIGNoaXAudGV4dENvbnRlbnQgPSAiVXNlICIgKyB2OwogICAgY2hpcC5vbmNsaWNrID0gKCkgPT4gewogICAgICBpbnBGb2xkZXIudmFsdWUgPSB2OwogICAgICBjZmcud2F0Y2hGb2xkZXIgPSB2OwogICAgICBpbnZva2UoInNldF93YXRjaF9mb2xkZXIiLCB7IHBhdGg6IHYgfSkuY2F0Y2goKCkgPT4ge30pOwogICAgICBzYXZlKCk7CiAgICAgIGlmIChmU3RhdHVzKSB7IGZTdGF0dXMudGV4dENvbnRlbnQgPSAiV2F0Y2hpbmcgIiArIHY7IHNldFRpbWVvdXQoKCkgPT4geyBmU3RhdHVzLnRleHRDb250ZW50ID0gIiI7IH0sIDIwMDApOyB9CiAgICB9OwogICAgYm94LmFwcGVuZENoaWxkKGNoaXApOwogIH0pOwp9KS5jYXRjaCgoKSA9PiB7fSk7Cgp3SW5wLmFkZEV2ZW50TGlzdGVuZXIoImlucHV0IiwgKCkgPT4geyBjZmcudyA9IE51bWJlcih3SW5wLnZhbHVlKTsgZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoImxibC13IikudGV4dENvbnRlbnQgPSB3SW5wLnZhbHVlOyBzYXZlKCk7IH0pOwpoSW5wLmFkZEV2ZW50TGlzdGVuZXIoImlucHV0IiwgKCkgPT4geyBjZmcuaCA9IE51bWJlcihoSW5wLnZhbHVlKTsgZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoImxibC1oIikudGV4dENvbnRlbnQgPSBoSW5wLnZhbHVlOyBzYXZlKCk7IH0pOwoKZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoInJlc2V0LXNpemUtYnRuIik/LmFkZEV2ZW50TGlzdGVuZXIoImNsaWNrIiwgKCkgPT4gewogIHdJbnAudmFsdWUgPSAxMTI7IGhJbnAudmFsdWUgPSAzODsKICBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgibGJsLXciKS50ZXh0Q29udGVudCA9ICIxMTIiOwogIGRvY3VtZW50LmdldEVsZW1lbnRCeUlkKCJsYmwtaCIpLnRleHRDb250ZW50ID0gIjM4IjsKICBzYXZlKCk7Cn0pOwoKZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoInBpY2stZm9sZGVyLWJ0biIpPy5hZGRFdmVudExpc3RlbmVyKCJjbGljayIsIGFzeW5jICgpID0+IHsKICBjb25zdCBidG4gPSBkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgicGljay1mb2xkZXItYnRuIik7CiAgYnRuLnRleHRDb250ZW50ID0gIk9wZW5pbmcuLi4iOwogIHRyeSB7CiAgICBjb25zdCBjaG9zZW4gPSBhd2FpdCBpbnZva2UoInBpY2tfd2F0Y2hfZm9sZGVyIik7CiAgICBpZiAoY2hvc2VuKSB7CiAgICAgIGNmZy53YXRjaEZvbGRlciA9IGNob3NlbjsKICAgICAgZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoImxibC1mb2xkZXIiKS50ZXh0Q29udGVudCA9IGNob3NlbjsKICAgICAgc2F2ZSgpOwogICAgfQogIH0gY2F0Y2ggKGUpIHsKICAgIGFsZXJ0KCJFcnJvcjogIiArIGUpOwogIH0KICBidG4udGV4dENvbnRlbnQgPSAiQ2hvb3NlIEZvbGRlci4uLiI7Cn0pOwoKZG9jdW1lbnQucXVlcnlTZWxlY3RvckFsbCgiLmMtZG90IikuZm9yRWFjaChkID0+IHsKICBkLmFkZEV2ZW50TGlzdGVuZXIoImNsaWNrIiwgKCkgPT4gewogICAgZG9jdW1lbnQucXVlcnlTZWxlY3RvckFsbCgiLmMtZG90IikuZm9yRWFjaCh4ID0+IHguY2xhc3NMaXN0LnJlbW92ZSgiYWN0aXZlIikpOwogICAgZC5jbGFzc0xpc3QuYWRkKCJhY3RpdmUiKTsKICAgIGNmZy5leWVDb2xvciA9IGQuZ2V0QXR0cmlidXRlKCJkYXRhLWNvbG9yIik7CiAgICBzYXZlKCk7CiAgfSk7Cn0pOwoKWyJob3ZlciIsICJtYXJnaW4iLCAic3lzIiwgInR5cGluZyIsICJkYW5jZSIsICJ3YSIsICJiYXQiXS5mb3JFYWNoKGsgPT4gewogIGNvbnN0IGVsID0gZG9jdW1lbnQuZ2V0RWxlbWVudEJ5SWQoIm9wdC0iICsgayk7CiAgaWYgKGNmZ1trXSAhPT0gdW5kZWZpbmVkKSBlbC5jaGVja2VkID0gY2ZnW2tdOwogIGVsLmFkZEV2ZW50TGlzdGVuZXIoImNoYW5nZSIsICgpID0+IHsgY2ZnW2tdID0gZWwuY2hlY2tlZDsgc2F2ZSgpOyB9KTsKfSk7Cgpkb2N1bWVudC5nZXRFbGVtZW50QnlJZCgicXVpdC1idG4iKS5hZGRFdmVudExpc3RlbmVyKCJjbGljayIsICgpID0+IGludm9rZSgicXVpdF9hcHAiKSk7CnNldFRpbWVvdXQoc2F2ZSwgMTUwKTsKPC9zY3JpcHQ+PC9ib2R5PjwvaHRtbD4=");
    if let Ok(url) = data_url.parse() {
        let _ = tauri::WebviewWindowBuilder::new(&app, "settings", tauri::WebviewUrl::External(url))
            .title("Notchy Settings")
            .inner_size(580.0, 460.0)
            .resizable(false)
            .center()
            .build();
    }
}

#[tauri::command]
fn quit_app(app_handle: tauri::AppHandle) { app_handle.exit(0); }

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
                if false { let tap_src = "/tmp/di_click_tap.swift";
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
        .invoke_handler(tauri::generate_handler![trigger_island, copy_text, copy_file_path, airdrop_files, pick_screen_color, copy_multiple_files, media_action, open_settings, focus_island, quit_app, sync_all_settings, set_mirror_lock])
        .run(tauri::generate_context!())
        .expect("error running Tauri app");
}
