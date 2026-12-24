import { listen } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';


if (window.location.search.includes('view=settings')) {
  document.documentElement.style.setProperty('background', '#1c1c1e', 'important');
  document.body.style.setProperty('background', '#1c1c1e', 'important');
  const st = document.createElement('style');
  st.textContent = '\n* { box-sizing: border-box; margin: 0; padding: 0; user-select: none; font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", sans-serif; -webkit-font-smoothing: antialiased; }\nhtml, body { background: #1c1c1e;  width: 100%; height: 100%; background: #1e1e20; color: #f5f5f7; display: flex; overflow: hidden; }\n.sidebar { width: 195px; background: #18181a; border-right: 1px solid rgba(255,255,255,0.08); padding: 16px 10px; display: flex; flex-direction: column; gap: 3px; }\n.nav-item { display: flex; align-items: center; gap: 9px; padding: 7px 10px; border-radius: 7px; font-size: 12.5px; font-weight: 500; color: #d1d1d6; cursor: pointer; }\n.nav-item:hover { background: rgba(255,255,255,0.06); }\n.nav-item.active { background: #0a84ff; color: #fff; }\n.nav-ico { width: 18px; height: 18px; border-radius: 5px; display: flex; align-items: center; justify-content: center; font-size: 11px; background: rgba(255,255,255,0.12); }\n.main { flex: 1; padding: 20px 26px; overflow-y: auto; display: flex; flex-direction: column; gap: 18px; }\n.header { display: flex; justify-content: space-between; align-items: center; }\n.header h2 { font-size: 17px; font-weight: 600; letter-spacing: -0.02em; }\n.btn-quit { background: rgba(255,255,255,0.08); border: 1px solid rgba(255,255,255,0.1); color: #f5f5f7; padding: 5px 12px; border-radius: 7px; font-size: 12px; cursor: pointer; }\n.btn-quit:hover { background: #ef4444; border-color: #ef4444; }\n.sec-title { font-size: 12px; font-weight: 600; color: #8e8e93; margin-bottom: 8px; }\n.card { background: rgba(255,255,255,0.045); border: 1px solid rgba(255,255,255,0.07); border-radius: 11px; overflow: hidden; }\n.row { display: flex; justify-content: space-between; align-items: center; padding: 11px 14px; border-bottom: 1px solid rgba(255,255,255,0.06); font-size: 12.5px; }\n.row:last-child { border-bottom: none; }\n.toggle { position: relative; width: 36px; height: 20px; }\n.toggle input { opacity: 0; width: 0; height: 0; }\n.slider { position: absolute; inset: 0; background: #3a3a3c; border-radius: 99px; transition: 0.2s; cursor: pointer; }\n.slider::before { content: ""; position: absolute; width: 16px; height: 16px; left: 2px; top: 2px; background: #fff; border-radius: 50%; transition: 0.2s; }\ninput:checked + .slider { background: #0a84ff; }\ninput:checked + .slider::before { transform: translateX(16px); }\n.color-dots { display: flex; gap: 8px; }\n.c-dot { width: 18px; height: 18px; border-radius: 50%; cursor: pointer; border: 2px solid transparent; }\n.c-dot.active { border-color: #fff; transform: scale(1.12); }\ninput[type=range] { accent-color: #0a84ff; width: 150px; }\n.tab-sec { display: none; flex-direction: column; gap: 16px; }\n.tab-sec.active { display: flex; }\n';
  st.textContent = 'html, body, .main { background: #1c1c1e !important; color: #f5f5f7 !important; } .card { background: #2c2c2e !important; } .btn-quit { background: #2c2c2e !important; color: #f5f5f7 !important; } ' + st.textContent;
  document.head.appendChild(st);
  document.body.innerHTML = '\n<div class="sidebar">\n<div class="nav-item active" data-tab="general"><span class="nav-ico">⚙</span>General</div>\n<div class="nav-item" data-tab="appearance"><span class="nav-ico">◉</span>Appearance</div>\n<div class="nav-item" data-tab="huds"><span class="nav-ico">◒</span>HUDs &amp; Alerts</div>\n<div class="nav-item" data-tab="about"><span class="nav-ico">i</span>About</div>\n</div>\n<div class="main">\n<div class="header"><h2 id="page-title">General</h2><button class="btn-quit" id="quit-btn">Quit app</button></div>\n<div class="tab-sec active" id="sec-general">\n<div><div class="sec-title">System features</div><div class="card">\n<div class="row"><span>Open notch on hover</span><label class="toggle"><input type="checkbox" id="opt-hover" checked><span class="slider"></span></label></div>\n<div class="row"><span>Auto-push top windows below notch</span><label class="toggle"><input type="checkbox" id="opt-margin" checked><span class="slider"></span></label></div>\n<div class="row"><span>Show CPU &amp; RAM monitor</span><label class="toggle"><input type="checkbox" id="opt-sys" checked><span class="slider"></span></label></div>\n<div class="row" style="flex-direction:column;align-items:stretch;gap:8px">\n  <div style="display:flex;justify-content:space-between;align-items:center">\n    <span>Auto-grab downloads folder</span>\n    <span id="folder-status" style="font-size:10.5px;color:#34d399"></span>\n  </div>\n  <div style="display:flex;gap:6px">\n    <input type="text" id="inp-folder" placeholder="/Volumes/BANGOR 1TB/Downloads" style="flex:1;background:rgba(0,0,0,0.35);border:1px solid rgba(255,255,255,0.12);border-radius:7px;padding:6px 9px;color:#f5f5f7;font-size:11.5px;outline:none;user-select:text">\n    <button class="btn-quit" id="save-folder-btn" style="padding:5px 11px;font-size:11.5px;background:#0a84ff;border-color:#0a84ff">Apply</button>\n  </div>\n  <div id="vol-chips" style="display:flex;flex-wrap:wrap;gap:5px"></div>\n</div>\n</div></div>\n<div><div class="sec-title">Notch sizing</div><div class="card">\n<div class="row"><span>Idle pill width — <b id="lbl-w">112</b>px</span><input type="range" id="opt-w" min="96" max="180" value="112"></div>\n<div class="row"><span>Idle pill height — <b id="lbl-h">38</b>px</span><input type="range" id="opt-h" min="30" max="48" value="38"></div>\n<div class="row"><span style="color:#8e8e93">Default size (112 × 38 px)</span><button class="btn-quit" id="reset-size-btn" style="padding:4px 10px;font-size:11.5px">Reset to default</button></div>\n</div></div></div>\n<div class="tab-sec" id="sec-appearance">\n<div><div class="sec-title">Robot eyes &amp; animations</div><div class="card">\n<div class="row"><span>Default eye accent color</span><div class="color-dots">\n<div class="c-dot active" data-color="#38bdf8" style="background:#38bdf8"></div>\n<div class="c-dot" data-color="#34d399" style="background:#34d399"></div>\n<div class="c-dot" data-color="#fbbf24" style="background:#fbbf24"></div>\n<div class="c-dot" data-color="#f43f5e" style="background:#f43f5e"></div>\n<div class="c-dot" data-color="#a78bfa" style="background:#a78bfa"></div>\n</div></div>\n<div class="row"><span>Typing mini-keyboard hands</span><label class="toggle"><input type="checkbox" id="opt-typing" checked><span class="slider"></span></label></div>\n<div class="row"><span>Dance to music beat</span><label class="toggle"><input type="checkbox" id="opt-dance" checked><span class="slider"></span></label></div>\n</div></div></div>\n<div class="tab-sec" id="sec-huds">\n<div><div class="sec-title">Smart notifications &amp; HUDs</div><div class="card">\n<div class="row"><span>WhatsApp live notification banner</span><label class="toggle"><input type="checkbox" id="opt-wa" checked><span class="slider"></span></label></div>\n<div class="row"><span>Charging &amp; Low battery expressions</span><label class="toggle"><input type="checkbox" id="opt-bat" checked><span class="slider"></span></label></div>\n</div></div></div>\n<div class="tab-sec" id="sec-about">\n<div class="card"><div class="row"><span>Notchy for Desktop</span><span style="color:#8e8e93">v0.1.0 · Tauri + Rust</span></div>\n<div class="row"><span>Local Webhook Endpoint</span><span style="color:#38bdf8">http://127.0.0.1:9876</span></div></div>\n</div></div>\n';

  const cfg = JSON.parse(localStorage.getItem('di_cfg') || '{}');
  const wInp = document.getElementById('opt-w') as HTMLInputElement;
  const hInp = document.getElementById('opt-h') as HTMLInputElement;
  const inpFolder = document.getElementById('inp-folder') as HTMLInputElement;
  const fStatus = document.getElementById('folder-status');

  const save = () => {
    const payload = {
      hover: (document.getElementById('opt-hover') as HTMLInputElement)?.checked ?? true,
      margin: (document.getElementById('opt-margin') as HTMLInputElement)?.checked ?? true,
      sys: (document.getElementById('opt-sys') as HTMLInputElement)?.checked ?? true,
      typing: (document.getElementById('opt-typing') as HTMLInputElement)?.checked ?? true,
      dance: (document.getElementById('opt-dance') as HTMLInputElement)?.checked ?? true,
      wa: (document.getElementById('opt-wa') as HTMLInputElement)?.checked ?? true,
      bat: (document.getElementById('opt-bat') as HTMLInputElement)?.checked ?? true,
      w: Number(wInp?.value || 112),
      h: Number(hInp?.value || 38),
      eyeColor: cfg.eyeColor || '#38bdf8',
      watchFolder: cfg.watchFolder || ''
    };
    localStorage.setItem('di_cfg', JSON.stringify(payload));
    invoke('sync_all_settings', { json: JSON.stringify(payload) }).catch(() => {});
  };

  document.querySelectorAll('.nav-item').forEach(el => {
    el.addEventListener('click', () => {
      document.querySelectorAll('.nav-item').forEach(n => n.classList.remove('active'));
      document.querySelectorAll('.tab-sec').forEach(s => s.classList.remove('active'));
      el.classList.add('active');
      const tab = el.getAttribute('data-tab');
      document.getElementById('sec-' + tab)?.classList.add('active');
      const pt = document.getElementById('page-title');
      if (pt) pt.textContent = el.lastChild?.textContent?.trim() || 'Settings';
    });
  });

  if (cfg.w && wInp) { wInp.value = String(cfg.w); document.getElementById('lbl-w')!.textContent = String(cfg.w); }
  if (cfg.h && hInp) { hInp.value = String(cfg.h); document.getElementById('lbl-h')!.textContent = String(cfg.h); }
  if (cfg.watchFolder && inpFolder) inpFolder.value = cfg.watchFolder;

  wInp?.addEventListener('input', () => { cfg.w = Number(wInp.value); document.getElementById('lbl-w')!.textContent = wInp.value; save(); });
  hInp?.addEventListener('input', () => { cfg.h = Number(hInp.value); document.getElementById('lbl-h')!.textContent = hInp.value; save(); });

  document.getElementById('reset-size-btn')?.addEventListener('click', () => {
    if (wInp) wInp.value = '112';
    if (hInp) hInp.value = '38';
    document.getElementById('lbl-w')!.textContent = '112';
    document.getElementById('lbl-h')!.textContent = '38';
    save();
  });

  document.getElementById('save-folder-btn')?.addEventListener('click', () => {
    cfg.watchFolder = inpFolder?.value.trim() || '';
    invoke('set_watch_folder', { path: cfg.watchFolder }).catch(() => {});
    save();
    if (fStatus) { fStatus.textContent = 'Saved!'; setTimeout(() => { fStatus.textContent = ''; }, 1500); }
  });

  document.querySelectorAll('.c-dot').forEach(d => {
    d.addEventListener('click', () => {
      document.querySelectorAll('.c-dot').forEach(x => x.classList.remove('active'));
      d.classList.add('active');
      cfg.eyeColor = d.getAttribute('data-color');
      save();
    });
  });

  ['hover', 'margin', 'sys', 'typing', 'dance', 'wa', 'bat'].forEach(k => {
    const el = document.getElementById('opt-' + k) as HTMLInputElement | null;
    if (el && cfg[k] !== undefined) el.checked = cfg[k];
    el?.addEventListener('change', () => { cfg[k] = el.checked; save(); });
  });

  document.getElementById('quit-btn')?.addEventListener('click', () => invoke('quit_app'));
  throw new Error('SETTINGS_VIEW_ACTIVE');
}

const island = document.getElementById('island')!;
const clockEl = document.getElementById('clock')!;
const idleBars = document.getElementById('idle-bars')!;
const faceIdle = document.getElementById('face-idle')!;
const faceExpanded = document.getElementById('face-expanded')!;
const trackTitle = document.getElementById('track-title')!;
const trackArtist = document.getElementById('track-artist')!;
const albumArt = document.getElementById('album-art') as HTMLImageElement;
const artCard = document.getElementById('art-card')!;
const songProgress = document.getElementById('song-progress') as HTMLElement;
const timeCur = document.getElementById('time-cur')!;
const timeDur = document.getElementById('time-dur')!;

let notifyTimeout: number | undefined;
(window as any).__onAssetDownloaded = (filePath: string) => {
  heldPaths = Array.from(new Set([...heldPaths, filePath]));
  if (typeof renderHeldFiles === 'function') renderHeldFiles();
  invoke('copy_multiple_files', { paths: heldPaths }).catch(() => {});

  const fName = filePath.split('/').pop() || 'Asset';
  const tEl = document.getElementById('notif-title');
  const mEl = document.getElementById('notif-msg');
  if (tEl) tEl.textContent = 'Asset Ready · Cmd+V';
  if (mEl) mEl.textContent = fName;

  const nIco = document.querySelector('.notify-icon') as HTMLElement | null;
  if (nIco) {
    nIco.style.background = 'linear-gradient(135deg,#0a84ff,#38bdf8)';
    nIco.innerHTML = '<svg viewBox="0 0 24 24" style="width:17px;height:17px;fill:#fff"><path d="M14 2H6c-1.1 0-2 .9-2 2v16c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm1 7V3.5L18.5 9H15z"/></svg>';
  }

  island.classList.remove('expanded');
  island.classList.add('notify');
  setTimeout(() => island.classList.remove('notify'), 3800);
};

let parkedFiles: string[] = [];
let handToggle = false;
let copyLockUntil = 0;
let wSide = false;
let cfgState: any = { hover: true, margin: true, sys: true, typing: true, dance: true, wa: true, bat: true, w: 112, h: 38 };

function fmtTime(sec: number) {
  const m = Math.floor(sec / 60);
  const s = Math.floor(sec % 60);
  return m + ':' + (s < 10 ? '0' : '') + s;
}

function updateClockAndCal() {
  const now = new Date();
  const tStr = now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  clockEl.textContent = tStr;
  const ec = document.getElementById('exp-clock');
  if (ec) ec.textContent = tStr;
  const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
  const dows = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
  document.getElementById('cal-month')!.textContent = months[now.getMonth()];
  document.getElementById('cal-year')!.textContent = String(now.getFullYear());
  const daysBox = document.getElementById('cal-days')!;
  daysBox.innerHTML = '';
  for (let offset = -2; offset <= 2; offset++) {
    const d = new Date(now);
    d.setDate(now.getDate() + offset);
    const col = document.createElement('div');
    const dow = document.createElement('div');
    dow.className = 'cal-dow';
    dow.textContent = dows[d.getDay()];
    const num = document.createElement('div');
    num.className = offset === 0 ? 'cal-num today' : 'cal-num';
    num.textContent = String(d.getDate());
    col.append(dow, num);
    daysBox.appendChild(col);
  }
}
setInterval(updateClockAndCal, 5000);
updateClockAndCal();

function scheduleBlink() {
  setTimeout(() => {
    [faceIdle, faceExpanded].forEach((f) => f?.classList.add('blink'));
    setTimeout(() => [faceIdle, faceExpanded].forEach((f) => f?.classList.remove('blink')), 120);
    scheduleBlink();
  }, 2600 + Math.random() * 3200);
}
scheduleBlink();

function triggerWink() {
  wSide = !wSide;
  const idx = wSide ? 1 : 0;
  document.querySelectorAll('.robot-face').forEach((face) => {
    const f = face as HTMLElement;
    const eye = f.querySelectorAll('.eye')[idx] as HTMLElement | undefined;
    if (eye) {
      f.style.transition = 'transform 0.14s ease';
      f.style.transform = f.id === 'face-expanded' ? 'scale(1.62)' : 'scale(1.12)';
      eye.style.setProperty('height', '2px', 'important');
      eye.style.setProperty('width', '15px', 'important');
      eye.style.setProperty('border-radius', '2px', 'important');
      setTimeout(() => {
        eye.style.removeProperty('height');
        eye.style.removeProperty('width');
        eye.style.removeProperty('border-radius');
        f.style.transform = f.id === 'face-expanded' ? 'scale(1.45)' : '';
      }, 420);
    }
  });
}
(window as any).__winkRobot = triggerWink;
(window as any).__moveEyes = (dx: number, dy: number) => {
  document.querySelectorAll('.eye').forEach((el) => {
    (el as HTMLElement).style.transform = 'translate(' + dx + 'px, ' + dy + 'px)';
  });
};

let mirrorStream: MediaStream | null = null;
const tabHome = document.getElementById('tab-home-btn')!;
const tabTray = document.getElementById('tab-tray-btn')!;
const tabMirror = document.getElementById('tab-mirror-btn');
const tabNotif = document.getElementById('tab-notif-btn');
const mirrorLens = document.getElementById('mirror-lens');
const mirrorVideo = document.getElementById('mirror-video') as HTMLVideoElement | null;

function stopMirror() {
  if (mirrorStream) { mirrorStream.getTracks().forEach((t) => t.stop()); mirrorStream = null; }
  if (mirrorVideo) mirrorVideo.srcObject = null;
  mirrorLens?.classList.remove('ready');
}

async function startMirror() {
  stopMirror();
  try {
    mirrorStream = await navigator.mediaDevices.getUserMedia({ video: { width: 480, height: 480 }, audio: false });
    if (mirrorVideo) {
      mirrorVideo.srcObject = mirrorStream;
      mirrorVideo.onloadedmetadata = () => { mirrorVideo.play().catch(() => {}); mirrorLens?.classList.add('ready'); };
    }
  } catch (e) {}
}

function switchTab(mode: string) {
  [tabHome, tabTray, tabMirror, tabNotif].forEach((b) => b?.classList.remove('active'));
  island.classList.remove('tab-tray', 'tab-mirror', 'tab-notif', 'step-circle', 'step-open');
  if (mode !== 'mirror') stopMirror();
  if (mode === 'home') tabHome?.classList.add('active');
  if (mode === 'tray') { tabTray?.classList.add('active'); island.classList.add('tab-tray'); }
  if (mode === 'notif') { tabNotif?.classList.add('active'); island.classList.add('tab-notif'); }
  if (mode === 'mirror') { tabMirror?.classList.add('active'); island.classList.add('tab-mirror'); startMirror(); }
}

tabHome?.addEventListener('click', (e) => { e.stopPropagation(); switchTab('home'); });
tabTray?.addEventListener('click', (e) => { e.stopPropagation(); switchTab('tray'); });
tabMirror?.addEventListener('click', (e) => { e.stopPropagation(); switchTab('mirror'); });
tabNotif?.addEventListener('click', (e) => { e.stopPropagation(); switchTab('notif'); });

document.addEventListener('click', (e) => {
  const t = e.target as HTMLElement | null;
  if (!t) return;
  if (t.closest('#art-card, #robot-unit, .robot-face, .eye')) { e.stopPropagation(); triggerWink(); }
  else if (t.closest('#btn-settings')) { e.stopPropagation(); invoke('open_settings').catch(() => {}); }
});

document.getElementById('btn-prev')?.addEventListener('click', () => invoke('media_action', { action: 'prev' }));
document.getElementById('btn-play')?.addEventListener('click', () => invoke('media_action', { action: 'play' }));
document.getElementById('btn-next')?.addEventListener('click', () => invoke('media_action', { action: 'next' }));

listen('island-media', (event: any) => {
  const { playing, title, artist } = event.payload;
  const parts = String(artist || '').split('|||');
  if (title) {
    trackTitle.textContent = title;
    trackArtist.textContent = parts[0] || 'YouTube Music';
    if (parts[1]) { albumArt.src = parts[1]; artCard.classList.add('has-art'); }
    else artCard.classList.remove('has-art');
    timeCur.textContent = fmtTime(Number(parts[2] || 0));
    timeDur.textContent = fmtTime(Number(parts[3] || 0));
    const dur = Number(parts[3] || 0);
    songProgress.style.width = dur > 0 ? Math.min(100, (Number(parts[2] || 0) / dur) * 100) + '%' : '0%';
  } else {
    trackTitle.textContent = 'No media playing';
    trackArtist.textContent = 'YouTube Music';
    artCard.classList.remove('has-art');
    songProgress.style.width = '0%';
    timeCur.textContent = '0:00';
    timeDur.textContent = '0:00';
  }
  if (playing && title && cfgState.dance !== false) {
    idleBars.classList.add('active');
    document.getElementById('robot-unit')?.classList.add('is-dancing');
  } else {
    idleBars.classList.remove('active');
    document.getElementById('robot-unit')?.classList.remove('is-dancing');
  }
});

let notifHistory: any[] = [];
const notifTitle = document.getElementById('notif-title')!;
const notifMsg = document.getElementById('notif-msg')!;
const dropShelf = document.getElementById('drop-shelf')!;
const shelfText = document.getElementById('shelf-text')!;
const shelfClear = document.getElementById('shelf-clear')!;

listen('island-notify', (event: any) => {
  const { app, title, message } = event.payload;
  const cleanMsg = String(message || '').split('|||AVATAR|||')[0];
  const tNow = new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  notifTitle.textContent = title === app ? app : title;
  notifMsg.textContent = cleanMsg || 'New notification';

  const nIco = document.querySelector('.notify-icon') as HTMLElement | null;
  if (nIco && app.toLowerCase().includes('whatsapp')) {
    nIco.style.background = 'linear-gradient(135deg,#25D366,#128C7E)';
    nIco.textContent = 'W';
    nIco.style.fontWeight = '700';
  }

  notifHistory.unshift({ app, title, message: cleanMsg, time: tNow });
  if (notifHistory.length > 6) notifHistory.pop();

  const nLbl = document.getElementById('notif-panel-title');
  if (nLbl) nLbl.textContent = 'Notifications (' + notifHistory.length + ')';
  document.getElementById('cal-status-title')!.textContent = notifHistory.length + ' notification' + (notifHistory.length > 1 ? 's' : '');
  document.getElementById('cal-status-sub')!.textContent = title + ': ' + cleanMsg;

  const drawer = document.getElementById('notif-drawer');
  if (drawer) {
    drawer.innerHTML = '';
    notifHistory.forEach((n) => {
      const item = document.createElement('div');
      item.className = 'notif-item';
      item.onclick = () => invoke('media_action', { action: 'open_wa' });
      const sq = document.createElement('div');
      sq.className = 'app-squircle';
      sq.style.background = 'linear-gradient(135deg,#25D366,#128C7E)';
      sq.textContent = 'W';
      const wrap = document.createElement('div');
      wrap.style.cssText = 'flex:1;min-width:0';
      const tEl = document.createElement('div');
      tEl.className = 'song-title';
      tEl.style.fontSize = '11.5px';
      tEl.textContent = n.title;
      const mEl = document.createElement('div');
      mEl.className = 'song-artist';
      mEl.style.cssText = 'font-size:10.5px;margin-top:0';
      mEl.textContent = n.message;
      wrap.append(tEl, mEl);
      const tm = document.createElement('span');
      tm.style.cssText = 'font-size:9.5px;color:#71717a';
      tm.textContent = n.time;
      item.append(sq, wrap, tm);
      drawer.appendChild(item);
    });
  }

  island.classList.remove('expanded');
  island.classList.add('notify');
  clearTimeout(notifyTimeout);
  notifyTimeout = window.setTimeout(() => island.classList.remove('notify'), 4200);
});

document.getElementById('clear-notifs-btn')?.addEventListener('click', (e) => {
  e.stopPropagation();
  notifHistory = [];
  const drawer = document.getElementById('notif-drawer');
  if (drawer) drawer.textContent = 'No recent notifications';
  const lbl = document.getElementById('notif-panel-title');
  if (lbl) lbl.textContent = 'Notifications (0)';
  document.getElementById('cal-status-title')!.textContent = 'No events today';
  document.getElementById('cal-status-sub')!.textContent = 'Enjoy your free time!';
});

document.getElementById('notify-box')?.addEventListener('click', () => invoke('media_action', { action: 'open_wa' }));
dropShelf.addEventListener('dragover', (e) => { e.preventDefault(); dropShelf.classList.add('dragover'); });
dropShelf.addEventListener('dragleave', () => dropShelf.classList.remove('dragover'));
dropShelf.addEventListener('drop', (e) => {
  e.preventDefault();
  dropShelf.classList.remove('dragover');
  if (e.dataTransfer?.files.length) {
    for (const file of Array.from(e.dataTransfer.files)) parkedFiles.push(file.name);
    shelfText.textContent = parkedFiles.length + ' file(s) held · ' + parkedFiles[parkedFiles.length - 1];
    shelfClear.style.display = 'inline';
  }
});
shelfClear.addEventListener('click', (e) => {
  e.stopPropagation();
  parkedFiles = [];
  shelfText.textContent = 'Drop files here to hold';
  shelfClear.style.display = 'none';
});

(window as any).__setTyping = (active: boolean) => {
  if (Date.now() < copyLockUntil) return;
  const unit = document.getElementById('robot-unit');
  if (!unit) return;
  if (active && cfgState.typing !== false) unit.classList.add('is-typing');
  else unit.classList.remove('is-typing');
};

(window as any).__stepHand = () => {
  if (Date.now() < copyLockUntil) return;
  const unit = document.getElementById('robot-unit');
  if (!unit) return;
  handToggle = !handToggle;
  const l = unit.querySelector('.hand.left') as HTMLElement | null;
  const r = unit.querySelector('.hand.right') as HTMLElement | null;
  if (l && r) {
    l.style.transform = handToggle ? 'translate(2px, 3px) rotate(14deg)' : 'translate(0px, -3px) rotate(10deg)';
    r.style.transform = handToggle ? 'translate(0px, -3px) rotate(-10deg)' : 'translate(-2px, 3px) rotate(-12deg)';
  }
};

(window as any).__setBattery = (mode: string, pct: number) => {
  const batEl = document.getElementById('bat-pct');
  const expBat = document.getElementById('exp-bat-pct');
  const bar = document.getElementById('bat-level-bar') as HTMLElement | null;
  if (batEl) batEl.textContent = pct + '%';
  if (expBat) expBat.textContent = pct + '%';
  if (bar) bar.style.width = Math.min(100, Math.max(5, pct)) + '%';
  island.classList.remove('state-charging', 'state-lowbat');
  if (cfgState.bat !== false) {
    if (mode === 'charging') island.classList.add('state-charging');
    else if (mode === 'lowbat') island.classList.add('state-lowbat');
  }
};

(window as any).__setSysStats = (cpu: number, ram: number) => {
  const el = document.getElementById('sys-mini');
  if (el) {
    el.textContent = 'CPU ' + cpu + '% · RAM ' + ram + '%';
    el.style.setProperty('display', cfgState.sys !== false ? 'inline' : 'none', 'important');
  }
};

(window as any).__applySettings = (cfg: any) => {
  cfgState = { ...cfgState, ...cfg };
  localStorage.setItem('di_cfg', JSON.stringify(cfgState));
  if (!island.classList.contains('expanded') && !island.classList.contains('notify')) {
    if (cfgState.w) island.style.setProperty('width', cfgState.w + 'px', 'important');
    if (cfgState.h) island.style.setProperty('height', cfgState.h + 'px', 'important');
  }
  if (cfgState.eyeColor) document.documentElement.style.setProperty('--eye-color', cfgState.eyeColor);
  if (cfgState.watchFolder) invoke('set_watch_folder', { path: cfgState.watchFolder }).catch(()=>{});
  const sysEl = document.getElementById('sys-mini');
  if (sysEl) sysEl.style.setProperty('display', cfgState.sys !== false ? 'inline' : 'none', 'important');
  if (cfgState.dance === false) document.getElementById('robot-unit')?.classList.remove('is-dancing');
  if (cfgState.typing === false) document.getElementById('robot-unit')?.classList.remove('is-typing');
  if (cfgState.bat === false) island.classList.remove('state-charging', 'state-lowbat');
};

const stateObs = new MutationObserver(() => {
  if (island.classList.contains('expanded') || island.classList.contains('notify')) {
    island.style.removeProperty('width');
    island.style.removeProperty('height');
  } else {
    if (mirrorStream) switchTab('home');
    if (cfgState.w) island.style.setProperty('width', cfgState.w + 'px', 'important');
    if (cfgState.h) island.style.setProperty('height', cfgState.h + 'px', 'important');
  }
});
stateObs.observe(island, { attributes: true, attributeFilter: ['class'] });

try { (window as any).__applySettings(JSON.parse(localStorage.getItem('di_cfg') || '{}')); } catch {}
listen('settings-changed', (ev: any) => (window as any).__applySettings(ev.payload));

const fireWink = (e?: Event) => {
  if (e) e.stopPropagation();
  (window as any).__wFlip = !(window as any).__wFlip;
  const idx = (window as any).__wFlip ? 1 : 0;
  document.querySelectorAll('.robot-face').forEach((face) => {
    const f = face as HTMLElement;
    const eye = f.querySelectorAll('.eye')[idx] as HTMLElement | undefined;
    if (eye) {
      eye.style.setProperty('height', '2px', 'important');
      eye.style.setProperty('width', '15px', 'important');
      eye.style.setProperty('opacity', '0.35', 'important');
      setTimeout(() => {
        eye.style.removeProperty('height');
        eye.style.removeProperty('width');
        eye.style.removeProperty('opacity');
      }, 450);
    }
  });
};

['mousedown', 'pointerdown', 'click'].forEach((evt) => {
  document.getElementById('art-card')?.addEventListener(evt, fireWink, true);
  document.getElementById('robot-unit')?.addEventListener(evt, fireWink, true);
});

window.addEventListener('mousedown', (e) => {
  if (island.classList.contains('tab-mirror') && !island.contains(e.target as Node)) {
    invoke('set_mirror_lock', { locked: false }).catch(() => {});
    switchTab('home');
    island.classList.remove('expanded');
  }
});
(window as any).__closeMirrorOutside = () => { switchTab("home"); island.classList.remove("expanded"); };

const runWink = () => {
  (window as any).__wk = !(window as any).__wk;
  const idx = (window as any).__wk ? 1 : 0;
  document.querySelectorAll('.robot-face').forEach((face) => {
    const f = face as HTMLElement;
    const eye = f.querySelectorAll('.eye')[idx] as HTMLElement | undefined;
    if (eye) {
      f.style.transform = f.id === 'face-expanded' ? 'scale(1.65)' : 'scale(1.15)';
      eye.style.setProperty('height', '2px', 'important');
      eye.style.setProperty('width', '15px', 'important');
      eye.style.setProperty('border-radius', '2px', 'important');
      setTimeout(() => {
        eye.style.removeProperty('height');
        eye.style.removeProperty('width');
        eye.style.removeProperty('border-radius');
        f.style.transform = f.id === 'face-expanded' ? 'scale(1.45)' : '';
      }, 450);
    }
  });
};

document.getElementById('art-card')?.addEventListener('click', (e) => { e.stopPropagation(); runWink(); });
document.getElementById('robot-unit')?.addEventListener('click', (e) => { e.stopPropagation(); runWink(); });
document.getElementById('tab-mirror-btn')?.addEventListener('click', () => {
  invoke('set_mirror_lock', { locked: true }).catch(() => {});
});

const originalRunWink = runWink;
const winkWithAlbumPeek = () => {
  const card = document.getElementById('art-card');
  const hadArt = card?.classList.contains('has-art');
  if (hadArt && card) {
    card.classList.remove('has-art');
    setTimeout(() => card.classList.add('has-art'), 550);
  }
  originalRunWink();
};

document.getElementById('art-card')?.addEventListener('click', (e) => {
  e.stopPropagation();
  winkWithAlbumPeek();
}, true);

let clipHistory: string[] = [];


function ensureClipContainer() {
  let list = document.getElementById('clip-list');
  if (!list) {
    const tray = document.querySelector('.tray-panel');
    if (!tray) return null;
    const card = document.createElement('div');
    card.className = 'clip-card';

    const header = document.createElement('div');
    header.style.cssText = 'display:flex;justify-content:space-between;align-items:center;font-size:10px;font-weight:600;color:#8e8e93;padding:0 2px';
    const title = document.createElement('span');
    title.textContent = 'Clipboard';
    const clr = document.createElement('span');
    clr.id = 'clip-clear';
    clr.style.cssText = 'color:#8e8e93;cursor:pointer;display:none;font-weight:500';
    clr.textContent = 'Clear';
    clr.onclick = (e) => { e.stopPropagation(); clipHistory = []; renderClips(); };
    header.append(title, clr);

    list = document.createElement('div');
    list.id = 'clip-list';
    list.style.cssText = 'display:flex;flex-direction:column;gap:4px;overflow:hidden';
    card.append(header, list);
    tray.appendChild(card);
  }
  return list;
}

function renderClips() {
  const list = ensureClipContainer();
  const clr = document.getElementById('clip-clear');
  if (!list) return;
  if (clr) clr.style.display = clipHistory.length ? 'inline' : 'none';
  list.innerHTML = '';

  if (!clipHistory.length) {
    const empty = document.createElement('div');
    empty.style.cssText = 'font-size:10.5px;color:#52525b;margin:auto;text-align:center';
    empty.textContent = 'Empty';
    list.appendChild(empty);
    return;
  }

  clipHistory.slice(0, 3).forEach((txt) => {
    const pill = document.createElement('div');
    pill.className = 'clip-pill';
    pill.textContent = txt;
    pill.onclick = (e) => {
      e.stopPropagation();
      invoke('copy_text', { text: txt }).catch(() => {});
      const prev = pill.textContent;
      pill.textContent = 'Copied to clipboard';
      pill.style.color = '#34d399';
      setTimeout(() => { pill.textContent = prev; pill.style.color = '#e4e4e7'; }, 1000);
    };
    list.appendChild(pill);
  });
}

(window as any).__onClipboardCopy = (text: string) => {
  copyLockUntil = Date.now() + 1200;
  clipHistory = [text, ...clipHistory.filter((t) => t !== text)].slice(0, 3);
  renderClips();

  document.getElementById('robot-unit')?.classList.remove('is-typing');
  let toast = document.getElementById('clip-toast');
  if (!toast) {
    toast = document.createElement('span');
    toast.id = 'clip-toast';
    toast.style.cssText = 'font-size:11px;font-weight:600;color:#fbbf24;margin-left:8px;white-space:nowrap';
    toast.textContent = 'Copied';
    document.querySelector('.compact-view')?.appendChild(toast);
  }

  const isIdle = !island.classList.contains('expanded') && !island.classList.contains('notify');
  if (isIdle && toast) {
    island.style.setProperty('width', '162px', 'important');
    toast.style.display = 'inline';
  }

  document.querySelectorAll('.robot-face').forEach((face) => {
    const f = face as HTMLElement;
    const baseScale = f.id === 'face-expanded' ? 'scale(1.45)' : 'scale(1)';
    f.style.transform = baseScale + ' translateY(-3px)';
    f.querySelectorAll('.eye').forEach((el) => {
      const eye = el as HTMLElement;
      eye.style.setProperty('background', '#fbbf24', 'important');
      eye.style.setProperty('border-radius', '50%', 'important');
      eye.style.setProperty('height', '14px', 'important');
      eye.style.setProperty('width', '14px', 'important');
    });
    setTimeout(() => { f.style.transform = baseScale; }, 200);
  });

  setTimeout(() => {
    if (toast) toast.style.display = 'none';
    if (!island.classList.contains('expanded') && !island.classList.contains('notify')) {
      island.style.setProperty('width', (cfgState.w || 112) + 'px', 'important');
    }
    document.querySelectorAll('.eye').forEach((el) => {
      const eye = el as HTMLElement;
      eye.style.removeProperty('background');
      eye.style.removeProperty('border-radius');
      eye.style.removeProperty('height');
      eye.style.removeProperty('width');
    });
  }, 1100);
};

ensureClipContainer();
renderClips();

let heldPaths: string[] = [];

function renderHeldFiles() {
  const shelf = document.getElementById('drop-shelf');
  if (!shelf) return;
  shelf.style.position = 'relative';
  shelf.style.cursor = 'default';
  shelf.onclick = null;

  if (!heldPaths.length) {
    shelf.style.justifyContent = 'center';
    shelf.style.padding = '10px 12px';
    shelf.innerHTML = '';
    const hint = document.createElement('span');
    hint.id = 'shelf-text';
    hint.style.cssText = 'font-size:11px;color:#71717a';
    hint.textContent = 'Drop files here';
    shelf.appendChild(hint);
    return;
  }

  shelf.style.justifyContent = 'space-between';
  shelf.style.padding = '7px 8px';
  shelf.innerHTML = '';

  // Daftar file individual yang bisa dihapus satu per satu
  const listBox = document.createElement('div');
  listBox.style.cssText = 'width:100%;display:flex;flex-direction:column;gap:3px;max-height:68px;overflow-y:auto';

  heldPaths.forEach((fullPath, idx) => {
    const fName = fullPath.split('/').pop() || fullPath;
    const item = document.createElement('div');
    item.style.cssText = 'display:flex;align-items:center;justify-content:space-between;gap:6px;background:rgba(255,255,255,0.05);padding:3px 7px;border-radius:6px;font-size:10.5px;color:#e4e4e7';

    const left = document.createElement('div');
    left.style.cssText = 'display:flex;align-items:center;gap:5px;min-width:0;flex:1;text-align:left';
    left.innerHTML = '<svg viewBox="0 0 24 24" style="width:11px;height:11px;fill:#38bdf8;flex-shrink:0"><path d="M14 2H6c-1.1 0-2 .9-2 2v16c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6z"/></svg>';

    const txt = document.createElement('span');
    txt.style.cssText = 'white-space:nowrap;overflow:hidden;text-overflow:ellipsis';
    txt.textContent = fName;
    left.appendChild(txt);

    const delBtn = document.createElement('button');
    delBtn.style.cssText = 'border:none;background:none;color:#71717a;font-size:12px;line-height:1;cursor:pointer;padding:0 2px;flex-shrink:0';
    delBtn.textContent = '×';
    delBtn.title = 'Remove file';
    delBtn.onmouseenter = () => { delBtn.style.color = '#f87171'; };
    delBtn.onmouseleave = () => { delBtn.style.color = '#71717a'; };
    delBtn.onclick = (e) => {
      e.stopPropagation();
      heldPaths.splice(idx, 1);
      renderHeldFiles();
    };

    item.append(left, delBtn);
    listBox.appendChild(item);
  });

  // Bar tombol aksi bawah (Copy & AirDrop)
  const btnRow = document.createElement('div');
  btnRow.style.cssText = 'width:100%;display:flex;align-items:center;justify-content:center;gap:6px;padding-top:2px';

  const copyBtn = document.createElement('button');
  copyBtn.style.cssText = 'flex:1;border:none;background:rgba(255,255,255,0.09);color:#e4e4e7;font-size:10px;font-weight:600;padding:4px 8px;border-radius:7px;cursor:pointer';
  copyBtn.textContent = 'Copy (' + heldPaths.length + ')';
  copyBtn.onclick = (e) => {
    e.stopPropagation();
    invoke('copy_multiple_files', { paths: heldPaths }).catch(() => {});
    copyBtn.textContent = 'Copied!';
    copyBtn.style.color = '#34d399';
    setTimeout(() => { copyBtn.textContent = 'Copy (' + heldPaths.length + ')'; copyBtn.style.color = '#e4e4e7'; }, 1200);
  };

  const airBtn = document.createElement('button');
  airBtn.style.cssText = 'flex:1;border:none;background:rgba(10,132,255,0.22);color:#38bdf8;font-size:10px;font-weight:600;padding:4px 8px;border-radius:7px;cursor:pointer;display:flex;align-items:center;justify-content:center;gap:4px';
  airBtn.innerHTML = '<svg viewBox="0 0 24 24" style="width:11px;height:11px;fill:currentColor"><path d="M12 3C6.48 3 2 7.48 2 13c0 3.07 1.39 5.81 3.57 7.64l1.42-1.42C5.16 17.75 4 15.51 4 13c0-4.41 3.59-8 8-8s8 3.59 8 8c0 2.51-1.16 4.75-2.99 6.22l1.42 1.42C20.61 18.81 22 16.07 22 13c0-5.52-4.48-10-10-10zm0 4c-3.31 0-6 2.69-6 6 0 1.98.96 3.73 2.44 4.82l1.42-1.42C8.73 15.68 8 14.43 8 13c0-2.21 1.79-4 4-4s4 1.79 4 4c0 1.43-.73 2.68-1.86 3.4l1.42 1.42C17.04 16.73 18 14.98 18 13c0-3.31-2.69-6-6-6zm0 4c-1.1 0-2 .9-2 2s.9 2 2 2 2-.9 2-2-.9-2-2-2z"/></svg><span>AirDrop</span>';
  airBtn.onclick = (e) => {
    e.stopPropagation();
    invoke('airdrop_files', { paths: heldPaths }).catch(() => {});
  };

  const placeBtn = document.createElement('button');
  placeBtn.style.cssText = 'flex:1;border:none;background:rgba(52,211,153,0.18);color:#34d399;font-size:10px;font-weight:600;padding:4px 8px;border-radius:7px;cursor:pointer';
  placeBtn.textContent = activeDesignApp ? 'Place' : 'Open';
  placeBtn.title = activeDesignApp ? 'Open in ' + activeDesignApp : 'Open file';
  placeBtn.onclick = (e) => {
    e.stopPropagation();
    const latest = heldPaths[heldPaths.length - 1];
    invoke('place_in_design_app', { path: latest, appName: activeDesignApp || '' }).catch(() => {});
  };

  btnRow.append(copyBtn, placeBtn, airBtn);
  shelf.append(listBox, btnRow);
}

listen('tauri://drag-enter', () => {
  island.classList.remove('notify');
  island.classList.add('expanded');
  switchTab('tray');
  dropShelf.classList.add('dragover');
});

listen('tauri://drag-leave', () => {
  dropShelf.classList.remove('dragover');
});

listen('tauri://drag-drop', (event: any) => {
  dropShelf.classList.remove('dragover');
  const paths: string[] = event.payload?.paths || [];
  if (paths.length) {
    heldPaths = Array.from(new Set([...heldPaths, ...paths]));
    renderHeldFiles();
    // Otomatis salin file pertama ke clipboard Finder agar langsung siap Cmd+V
    invoke('copy_multiple_files', { paths: heldPaths }).catch(() => {});
  }
});

let pickedSwatches: string[] = [];
let activeDesignApp = '';

function ensurePickerBtn() {
  if (document.getElementById('tab-picker-btn')) return;
  const pills = document.querySelector('.tab-pills');
  if (!pills) return;

  const btn = document.createElement('button');
  btn.className = 'tab-btn';
  btn.id = 'tab-picker-btn';
  btn.title = 'Eyedropper Color Picker';
  btn.innerHTML = '<svg viewBox="0 0 24 24"><path d="M20.71 5.63l-2.34-2.34a.996.996 0 00-1.41 0l-3.12 3.12-1.93-1.91-1.41 1.41 1.42 1.42L3 16.25V21h4.75l8.92-8.92 1.42 1.42 1.41-1.41-1.92-1.92 3.12-3.12c.4-.4.4-1.03.01-1.42zM6.92 19L5 17.08l8.06-8.06 1.92 1.92L6.92 19z"/></svg>';
  btn.onclick = (e) => {
    e.stopPropagation();
    invoke('pick_screen_color').catch(() => {});
  };
  pills.appendChild(btn);
}

function renderSwatches() {
  const card = document.querySelector('.clip-card');
  if (!card) return;
  let bar = document.getElementById('swatch-bar');
  if (!bar) {
    bar = document.createElement('div');
    bar.id = 'swatch-bar';
    bar.style.cssText = 'display:flex;align-items:center;gap:6px;padding-top:4px;margin-top:auto;border-top:1px solid rgba(255,255,255,0.06)';
    card.appendChild(bar);
  }
  bar.innerHTML = '';
  if (!pickedSwatches.length) {
    bar.style.display = 'none';
    return;
  }
  bar.style.display = 'flex';
  const lbl = document.createElement('span');
  lbl.style.cssText = 'font-size:9.5px;color:#8e8e93;margin-right:2px';
  lbl.textContent = 'Colors';
  bar.appendChild(lbl);

  pickedSwatches.slice(0, 6).forEach((hex) => {
    const dot = document.createElement('button');
    dot.title = hex + ' (Click to copy)';
    dot.style.cssText = 'width:15px;height:15px;border-radius:50%;border:1.5px solid rgba(255,255,255,0.28);background:' + hex + ';cursor:pointer;padding:0;transition:transform 0.12s ease';
    dot.onmouseenter = () => { dot.style.transform = 'scale(1.22)'; };
    dot.onmouseleave = () => { dot.style.transform = 'scale(1)'; };
    dot.onclick = (e) => {
      e.stopPropagation();
      invoke('copy_text', { text: hex }).catch(() => {});
      lbl.textContent = hex;
      lbl.style.color = '#34d399';
      setTimeout(() => { lbl.textContent = 'Colors'; lbl.style.color = '#8e8e93'; }, 1000);
    };
    bar!.appendChild(dot);
  });
}

(window as any).__setDesignMode = (active: boolean, appName: string) => {
  activeDesignApp = active ? appName : '';
  const btn = document.getElementById('tab-picker-btn');
  if (btn) {
    btn.style.color = active ? '#38bdf8' : '';
    btn.title = active ? 'Eyedropper (' + appName + ')' : 'Eyedropper Color Picker';
  }
};

(window as any).__onColorPicked = (hex: string) => {
  copyLockUntil = Date.now() + 2600;
  pickedSwatches = [hex, ...pickedSwatches.filter((c) => c !== hex)].slice(0, 6);
  renderSwatches();

  let toast = document.getElementById('clip-toast');
  if (!toast) {
    toast = document.createElement('span');
    toast.id = 'clip-toast';
    document.querySelector('.compact-view')?.appendChild(toast);
  }

  toast.innerHTML = '';
  toast.style.cssText = 'display:inline-flex;align-items:center;gap:6px;margin-left:9px;white-space:nowrap';

  const swatch = document.createElement('span');
  swatch.style.cssText = 'width:13px;height:13px;border-radius:50%;background:' + hex + ';border:1.5px solid rgba(255,255,255,0.65);box-shadow:0 0 8px ' + hex + ';flex-shrink:0';

  const label = document.createElement('span');
  label.style.cssText = 'font-size:11.5px;font-weight:600;color:#f5f5f7;letter-spacing:0.01em;font-variant-numeric:tabular-nums';
  label.textContent = hex;

  toast.append(swatch, label);

  const isIdle = !island.classList.contains('expanded') && !island.classList.contains('notify');
  if (isIdle) {
    island.style.setProperty('width', '192px', 'important');
  }

  document.querySelectorAll('.eye').forEach((el) => {
    (el as HTMLElement).style.setProperty('background', hex, 'important');
    (el as HTMLElement).style.setProperty('box-shadow', '0 0 10px rgba(255,255,255,0.25), 0 0 10px ' + hex, 'important');
  });

  setTimeout(() => {
    if (toast) toast.style.display = 'none';
    if (!island.classList.contains('expanded') && !island.classList.contains('notify')) {
      island.style.setProperty('width', (cfgState.w || 112) + 'px', 'important');
    }
    document.querySelectorAll('.eye').forEach((el) => {
      const eye = el as HTMLElement;
      eye.style.removeProperty('background');
      eye.style.removeProperty('box-shadow');
    });
  }, 2600);
};

ensurePickerBtn();

(window as any).__onAssetDownloaded = (filePath: string) => {
  heldPaths = Array.from(new Set([...heldPaths, filePath]));
  renderHeldFiles();
  invoke('copy_multiple_files', { paths: heldPaths }).catch(() => {});

  const fName = filePath.split('/').pop() || 'Asset';
  notifTitle.textContent = 'Asset Ready · Cmd+V';
  notifMsg.textContent = fName;

  const nIco = document.querySelector('.notify-icon') as HTMLElement | null;
  if (nIco) {
    nIco.style.background = 'linear-gradient(135deg,#0a84ff,#38bdf8)';
    nIco.innerHTML = '<svg viewBox="0 0 24 24" style="width:17px;height:17px;fill:#fff"><path d="M14 2H6c-1.1 0-2 .9-2 2v16c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm1 7V3.5L18.5 9H15z"/></svg>';
  }

  island.classList.remove('expanded');
  island.classList.add('notify');
  clearTimeout(notifyTimeout);
  notifyTimeout = window.setTimeout(() => island.classList.remove('notify'), 3800);
};

document.addEventListener('pointerdown', () => {
  invoke('focus_island').catch(() => {});
}, true);

let voiceEnabled = false;
let directListenUntil = 0;
let lastExecutedCmd = '';
let lastExecutedAt = 0;

function setVoiceVisual(active: boolean, label?: string) {
  clearTimeout((window as any).__eyeResetTimer);
  document.querySelectorAll('.eye').forEach((el) => {
    const eye = el as HTMLElement;
    if (active) {
      eye.style.setProperty('background', '#a855f7', 'important');
      eye.style.setProperty('box-shadow', '0 0 12px #a855f7', 'important');
    } else {
      eye.style.removeProperty('background');
      eye.style.removeProperty('box-shadow');
    }
  });
  if (active) {
    (window as any).__eyeResetTimer = setTimeout(() => setVoiceVisual(false), 4000);
  }
  if (label) showVoiceToast(label, '#a855f7');
}

function ensureVoiceBtn() {
  if (document.getElementById('tab-voice-btn')) return;
  const pills = document.querySelector('.tab-pills');
  if (!pills) return;

  const btn = document.createElement('button');
  btn.className = 'tab-btn';
  btn.id = 'tab-voice-btn';
  btn.title = 'Toggle Voice Assistant (Off)';
  btn.innerHTML = '<svg viewBox="0 0 24 24"><path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3zm5.91-3c-.49 0-.9.36-.98.85C16.52 14.2 14.47 16 12 16s-4.52-1.8-4.93-4.15c-.08-.49-.49-.85-.98-.85-.61 0-1.09.54-1 1.14.49 3 2.89 5.35 5.91 5.78V20c0 .55.45 1 1 1s1-.45 1-1v-2.08c3.02-.43 5.42-2.78 5.91-5.78.1-.6-.39-1.14-1-1.14z"/></svg>';

  btn.addEventListener('pointerdown', async (e) => {
    e.stopPropagation();
    voiceEnabled = !voiceEnabled;
    if (voiceEnabled) {
      try {
        const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
        stream.getTracks().forEach(t => t.stop());
      } catch (_) {}
      const SpeechRec = (window as any).SpeechRecognition || (window as any).webkitSpeechRecognition;
      if (SpeechRec && !(window as any).__webSpeechRec) {
        const rec = new SpeechRec();
        rec.lang = 'id-ID';
        rec.continuous = true;
        rec.interimResults = true;
        rec.onresult = (ev: any) => {
          const res = ev.results[ev.results.length - 1];
          const txt = res[0]?.transcript || '';
          if (txt && (window as any).__onVoiceStream) {
            (window as any).__onVoiceStream(txt, res.isFinal);
          }
        };
        rec.onend = () => { if (voiceEnabled) try { rec.start(); } catch (_) {} };
        (window as any).__webSpeechRec = rec;
      }
      if ((window as any).__webSpeechRec) {
        try { (window as any).__webSpeechRec.start(); } catch (_) {}
      }
    } else if ((window as any).__webSpeechRec) {
      try { (window as any).__webSpeechRec.stop(); } catch (_) {}
    }
    invoke('set_voice_listening', { active: voiceEnabled }).catch(() => {});
    if (voiceEnabled) {
      btn.style.color = '#a855f7';
      btn.title = 'Voice Assistant ON (Say "Notchy Notch" or command)';
      directListenUntil = Date.now() + 8000;
      setVoiceVisual(true, 'Mic ON · Say "Notchy Notch"');
    } else {
      btn.style.color = '';
      btn.title = 'Toggle Voice Assistant (Off)';
      directListenUntil = 0;
      setVoiceVisual(false, 'Mic OFF');
    }
  });

  pills.appendChild(btn);
}

function showVoiceToast(msg: string, color = '#a855f7') {
  let toast = document.getElementById('clip-toast');
  if (!toast) {
    toast = document.createElement('span');
    toast.id = 'clip-toast';
    document.querySelector('.compact-view')?.appendChild(toast);
  }
  toast.innerHTML = '';
  toast.style.cssText = 'display:inline;font-size:11px;font-weight:600;color:' + color + ';margin-left:8px;max-width:165px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis';
  toast.textContent = msg;

  const isIdle = !island.classList.contains('expanded') && !island.classList.contains('notify');
  if (isIdle) island.style.setProperty('width', '232px', 'important');

  clearTimeout((window as any).__vToastTimer);
  (window as any).__vToastTimer = setTimeout(() => {
    if (toast) toast.style.display = 'none';
    if (!island.classList.contains('expanded') && !island.classList.contains('notify')) {
      island.style.setProperty('width', (cfgState.w || 112) + 'px', 'important');
    }
  }, 2400);
}

function executeVoiceCommand(cmd: string): boolean {
  const clean = cmd.replace(/[.,!?]/g, '').trim();
  if (!clean) return false;
  if (clean === lastExecutedCmd && Date.now() - lastExecutedAt < 2500) return true;

  let matched = false;
  if (clean.startsWith('open ') || clean.startsWith('buka ') || clean.startsWith('bukain ') || clean.startsWith('jalankan ')) {
    const appName = clean.replace(/^(open|buka|bukain|jalankan)\s+/, '').trim();
    if (appName.length >= 2) {
      showVoiceToast('Opening ' + appName + '...', '#34d399');
      invoke('launch_app_by_name', { appName }).catch(() => {});
      matched = true;
    }
  } else if (clean.includes('color') || clean.includes('picker') || clean.includes('warna')) {
    showVoiceToast('Eyedropper', '#38bdf8');
    invoke('pick_screen_color').catch(() => {});
    matched = true;
  } else if (clean.includes('airdrop') || clean.includes('air drop')) {
    showVoiceToast('AirDrop...', '#38bdf8');
    if (heldPaths.length) invoke('airdrop_files', { paths: heldPaths }).catch(() => {});
    matched = true;
  } else if (clean.includes('next') || clean.includes('selanjutnya') || clean.includes('ganti lagu')) {
    showVoiceToast('Next Track', '#34d399');
    invoke('control_media', { action: 'next' }).catch(() => {});
    matched = true;
  } else if (clean.includes('prev') || clean.includes('back') || clean.includes('sebelumnya')) {
    showVoiceToast('Previous Track', '#34d399');
    invoke('control_media', { action: 'prev' }).catch(() => {});
    matched = true;
  } else if (clean.includes('pause') || clean.includes('play') || clean.includes('stop') || clean.includes('jeda') || clean.includes('lanjut') || clean.includes('berhenti')) {
    showVoiceToast('Play / Pause', '#34d399');
    invoke('control_media', { action: 'playpause' }).catch(() => {});
    matched = true;
  } else if (clean.includes('setting') || clean.includes('pengaturan')) {
    showVoiceToast('Settings', '#a855f7');
    invoke('open_settings').catch(() => {});
    matched = true;
  }

  if (matched) {
    lastExecutedCmd = clean;
    lastExecutedAt = Date.now();
    directListenUntil = 0;
    setVoiceVisual(false);
  }
  return matched;
}

(window as any).__onVoiceStream = (raw: string, isFinal: boolean) => {
  const text = raw.toLowerCase().trim();
  if (!text) return;

  const wakeWords = [
    'notchy notch', 'nachi notch', 'noci notch', 'not see notch',
    'nochi notch', 'notch notch', 'notchy not', 'noci not',
    'moshi mosh', 'hey notchy', 'hai notchy', 'hei notchy', 'notchy', 'noci'
  ];
  const matchedWake = wakeWords.find(w => text.includes(w));
  const isDirect = Date.now() < directListenUntil;

  if (!matchedWake && !isDirect) return;

  let cmd = text;
  if (matchedWake) {
    cmd = text.slice(text.lastIndexOf(matchedWake) + matchedWake.length).trim();
  }

  if (!cmd) {
    setVoiceVisual(true, 'Notchy Notch! 👂');
    return;
  }

  setVoiceVisual(true, cmd);
  const ran = executeVoiceCommand(cmd);
  if (!ran && isFinal) {
    showVoiceToast('"' + cmd + '"', '#e4e4e7');
    setVoiceVisual(false);
  }
};

ensureVoiceBtn();


interface LyricLine { time: number; text: string; }
let parsedLyrics: LyricLine[] = [];
let lyricsStartEpoch = 0;
let lyricsPausedAccum = 0;
let lyricsPausedAt = 0;
let lyricsVisible = true;
let lastLyricIdx = -1;

function parseLrc(raw: string): LyricLine[] {
  if (!raw) return [];
  const lines: LyricLine[] = [];
  const regex = /\[(\d{1,2}):(\d{2})(?:\.(\d{1,3}))?\](.*)/;
  for (const row of raw.split(/\r?\n/)) {
    const m = row.match(regex);
    if (m) {
      const min = parseInt(m[1], 10);
      const sec = parseInt(m[2], 10);
      const msStr = (m[3] || '0').padEnd(3, '0').slice(0, 3);
      const ms = parseInt(msStr, 10);
      const text = m[4].trim();
      if (text) lines.push({ time: min * 60 + sec + ms / 1000, text });
    }
  }
  return lines.sort((a, b) => a.time - b.time);
}

function ensureLyricsUI() {
  // 1. Pill lirik berjalan di mode compact/idle
  if (!document.getElementById('compact-lyric')) {
    const compact = document.querySelector('.compact-view');
    if (compact) {
      const sp = document.createElement('span');
      sp.id = 'compact-lyric';
      sp.style.cssText = 'display:none;font-size:11px;font-weight:500;color:#e4e4e7;margin-left:8px;max-width:165px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;transition:opacity 0.25s ease';
      compact.appendChild(sp);
    }
  }

  // 2. Kartu 3-baris lirik & tombol toggle di panel musik (expanded)
  const musicPanel = document.getElementById('panel-music') || document.querySelector('.music-controls')?.parentElement;
  if (musicPanel && !document.getElementById('expanded-lyrics-box')) {
    const box = document.createElement('div');
    box.id = 'expanded-lyrics-box';
    box.style.cssText = 'display:none;margin-top:8px;padding:6px 10px;border-radius:10px;background:rgba(255,255,255,0.05);text-align:center;font-size:11px;line-height:1.45;cursor:pointer';
    box.title = 'Click to toggle lyrics';
    box.innerHTML = '<div id="lrc-prev" style="color:#71717a;font-size:10px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis"></div><div id="lrc-curr" style="color:#ffffff;font-weight:600;font-size:11.5px;margin:2px 0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis"></div><div id="lrc-next" style="color:#71717a;font-size:10px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis"></div>';
    box.onclick = (e) => {
      e.stopPropagation();
      lyricsVisible = !lyricsVisible;
      box.style.opacity = lyricsVisible ? '1' : '0.35';
    };
    musicPanel.appendChild(box);
  }
}

(window as any).__setLyrics = (rawLrc: string) => {
  ensureLyricsUI();
  parsedLyrics = parseLrc(rawLrc);
  lyricsStartEpoch = Date.now();
  lyricsPausedAccum = 0;
  lyricsPausedAt = 0;
  lastLyricIdx = -1;

  const box = document.getElementById('expanded-lyrics-box');
  const compactLrc = document.getElementById('compact-lyric');
  if (!parsedLyrics.length) {
    if (box) box.style.display = 'none';
    if (compactLrc) compactLrc.style.display = 'none';
  } else if (box && lyricsVisible) {
    box.style.display = 'block';
  }
};

setInterval(() => {
  const isPlaying = island.classList.contains('playing');
  const compactLrc = document.getElementById('compact-lyric');
  const box = document.getElementById('expanded-lyrics-box');

  if (!isPlaying) {
    if (lyricsPausedAt === 0 && lyricsStartEpoch > 0) lyricsPausedAt = Date.now();
    if (compactLrc) compactLrc.style.display = 'none';
    return;
  } else if (lyricsPausedAt > 0) {
    lyricsPausedAccum += Date.now() - lyricsPausedAt;
    lyricsPausedAt = 0;
  }

  if (!parsedLyrics.length || !lyricsVisible) {
    if (compactLrc) compactLrc.style.display = 'none';
    return;
  }

  const elapsed = (Date.now() - lyricsStartEpoch - lyricsPausedAccum) / 1000;
  let idx = 0;
  for (let i = 0; i < parsedLyrics.length; i++) {
    if (parsedLyrics[i].time <= elapsed) idx = i;
    else break;
  }

  if (idx !== lastLyricIdx) {
    lastLyricIdx = idx;
    const prevTxt = idx > 0 ? parsedLyrics[idx - 1].text : '';
    const currTxt = parsedLyrics[idx]?.text || '';
    const nextTxt = idx + 1 < parsedLyrics.length ? parsedLyrics[idx + 1].text : '';

    if (compactLrc) {
      compactLrc.style.opacity = '0';
      setTimeout(() => {
        if (compactLrc) {
          compactLrc.textContent = '♪ ' + currTxt;
          compactLrc.style.display = 'inline';
          compactLrc.style.opacity = '1';
        }
      }, 120);
    }

    const pEl = document.getElementById('lrc-prev');
    const cEl = document.getElementById('lrc-curr');
    const nEl = document.getElementById('lrc-next');
    if (pEl) pEl.textContent = prevTxt;
    if (cEl) cEl.textContent = currTxt;
    if (nEl) nEl.textContent = nextTxt;
    if (box) box.style.display = 'block';
  }

  // Lebarkan kapsul idle secara halus saat menampilkan baris lirik berjalan
  const isIdle = !island.classList.contains('expanded') && !island.classList.contains('notify');
  const toastVis = document.getElementById('clip-toast')?.style.display === 'inline';
  if (isIdle && !toastVis && compactLrc && compactLrc.style.display === 'inline') {
    island.style.setProperty('width', '246px', 'important');
  }
}, 250);

ensureLyricsUI();
