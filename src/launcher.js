// SnailApps Launcher + Konfiguration.
// Nutzt das globale window.__TAURI__ (withGlobalTauri) — kein Bundler nötig.
const invoke = (cmd, args) => {
  const t = window.__TAURI__;
  if (!t || !t.core) return Promise.reject(new Error('Tauri-API nicht verfügbar'));
  return t.core.invoke(cmd, args);
};

const $ = (id) => document.getElementById(id);
const grid = $('grid'), elist = $('elist'), editor = $('editor'), empty = $('empty');
const overlay = $('overlay'), urlHint = $('urlHint'), formErr = $('formErr');
const fTitle = $('fTitle'), fUrl = $('fUrl'), fLogo = $('fLogo'),
  fLogoPrev = $('fLogoPrev'), fLogoFallback = $('fLogoFallback'),
  fDelete = $('fDelete'), formTitle = $('formTitle');

let cfg = { haBaseUrl: '', apps: [] };
let editMode = false;
let form = { index: null, logoData: null, existingIcon: '' };

function initials(name) {
  const p = String(name || '?').trim().split(/\s+/);
  return (p.length >= 2 ? p[0][0] + p[1][0] : name.slice(0, 2)).toUpperCase();
}
function slugify(s) {
  return String(s || '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '') || 'app';
}
function uniqueId(base, ignoreIndex) {
  let id = base, n = 1;
  const taken = () => cfg.apps.some((a, i) => a.id === id && i !== ignoreIndex);
  while (taken()) { id = `${base}-${++n}`; }
  return id;
}
function tileHTML(app) {
  return app.iconData
    ? `<img class="tileimg" src="${app.iconData}" alt="">`
    : `<span class="tile" style="--c:${app.color || '#0f766e'}">${initials(app.name)}</span>`;
}

async function load() {
  try { cfg = await invoke('list_apps'); }
  catch (e) { empty.textContent = 'Konfiguration konnte nicht gelesen werden: ' + e; return; }
  if (!cfg.apps) cfg.apps = [];
  if (await addDefaultApps()) return;   // lädt nach dem Speichern neu
  render();
  $('haBase').value = cfg.haBaseUrl || '';
  $('haToken').value = cfg.haToken || '';
  $('persistent').checked = cfg.toastsPersistent !== false;
  refreshAuthUi();
  if (!device) { try { device = await invoke('get_device'); $('pcName').textContent = `${device.name} · ${device.id.slice(0, 8)}…`; } catch (_) { /* ignore */ } }
  if (!ws) connectNotify();
}

// Neue Standard-Apps einmalig ergänzen (gelöschte kommen nicht wieder).
async function addDefaultApps() {
  const done = new Set(cfg.addedDefaults || []);
  let changed = false;
  if (!done.has('homeassistant')) {
    const base = String(cfg.haBaseUrl || '').replace(/\/+$/, '');
    if (base && !cfg.apps.some((a) => a.id === 'homeassistant')) {
      cfg.apps.unshift({ id: 'homeassistant', name: 'Home Assistant', url: base + '/', icon: 'icons/homeassistant.png', color: '#03a9f4' });
    }
    done.add('homeassistant'); changed = true;
  }
  if (!changed) return false;
  cfg.addedDefaults = [...done];
  return persist();
}

function render() {
  editor.hidden = !editMode;
  grid.hidden = editMode;
  $('editToggle').textContent = editMode ? 'Fertig' : 'Bearbeiten';
  $('sub').textContent = editMode
    ? 'Apps hinzufügen, bearbeiten oder entfernen.'
    : 'Wähle eine App — sie öffnet als eigenes Fenster mit eigenem Taskleisten-Icon.';
  renderGrid();
  renderEditor();
}

function renderGrid() {
  grid.innerHTML = '';
  if (!cfg.apps.length) { grid.innerHTML = '<p class="empty">Noch keine App — klick „Bearbeiten“.</p>'; return; }
  for (const app of cfg.apps) {
    const card = document.createElement('button');
    card.className = 'card'; card.type = 'button';
    card.innerHTML = `${tileHTML(app)}<span class="nm">${app.name}</span>`;
    card.addEventListener('click', async () => {
      card.disabled = true;
      try { await invoke('launch_app', { id: app.id }); }
      catch (e) { alert('Start fehlgeschlagen: ' + e); }
      setTimeout(() => { card.disabled = false; }, 1500);
    });
    grid.appendChild(card);
  }
}

function renderEditor() {
  elist.innerHTML = '';
  cfg.apps.forEach((app, i) => {
    const row = document.createElement('div');
    row.className = 'erow';
    row.innerHTML = `${tileHTML(app)}
      <span class="einfo"><span class="enm">${app.name}</span><span class="eurl">${app.url || ''}</span></span>
      <button class="ghost" type="button">Bearbeiten</button>`;
    row.querySelector('button').addEventListener('click', () => openForm(i));
    elist.appendChild(row);
  });
}

function setLogoPreview(dataUrl) {
  if (dataUrl) { fLogoPrev.src = dataUrl; fLogoPrev.hidden = false; fLogoFallback.hidden = true; }
  else { fLogoPrev.hidden = true; fLogoFallback.hidden = false; }
}

function openForm(index) {
  form = { index, logoData: null, existingIcon: '' };
  formErr.textContent = '';
  urlHint.textContent = `HA-Seite oder beliebige Webseite, z. B. ${cfg.haBaseUrl || 'https://dein-ha:8123'}/mein-dashboard`;
  if (index != null) {
    const a = cfg.apps[index];
    formTitle.textContent = 'App bearbeiten';
    fTitle.value = a.name || '';
    fUrl.value = a.url || '';
    form.existingIcon = a.icon || '';
    setLogoPreview(a.iconData || '');
    fDelete.hidden = false;
  } else {
    formTitle.textContent = 'Neue App';
    fTitle.value = '';
    fUrl.value = cfg.haBaseUrl ? cfg.haBaseUrl + '/' : '';
    setLogoPreview('');
    fDelete.hidden = true;
  }
  fLogo.value = '';
  overlay.hidden = false;
}
function closeForm() { overlay.hidden = true; }

async function saveForm() {
  const name = fTitle.value.trim();
  const url = fUrl.value.trim();
  if (!name) { formErr.textContent = 'Bitte einen Titel angeben.'; return; }
  if (!/^https?:\/\//i.test(url)) { formErr.textContent = 'Bitte eine gültige URL (https://…) angeben.'; return; }

  const idx = form.index;
  const id = idx != null ? cfg.apps[idx].id : uniqueId(slugify(name));
  const app = {
    id,
    name,
    url,
    icon: form.logoData || form.existingIcon || '',
    color: (idx != null && cfg.apps[idx].color) || '#0f766e',
  };
  if (idx != null) cfg.apps[idx] = app; else cfg.apps.push(app);
  await persist();
  closeForm();
}

async function deleteCurrent() {
  if (form.index == null) return;
  cfg.apps.splice(form.index, 1);
  await persist();
  closeForm();
}

async function persist(errEl = formErr) {
  // iconData ist abgeleitet — vor dem Speichern entfernen.
  const clean = { ...cfg, apps: cfg.apps.map(({ iconData, ...rest }) => rest) };
  try { await invoke('save_config', { config: clean }); }
  catch (e) { errEl.textContent = 'Speichern fehlgeschlagen: ' + e; return false; }
  await load();
  return true;
}

// --- Windows-Benachrichtigungen ----------------------------------------------
// SnailTasks setzt für jede Nachricht den HA-Sensor sensor.snailtasks_reminder_<uid>
// (Attribute: title, message, task_priority, level, devices). Wir lauschen per
// HA-WebSocket darauf und zeigen einen Windows-Hinweis je Priorität (Rust).
// Anmeldung: übernommene HA-Anmeldung (kein Token nötig) oder optional ein Token.
let ws = null, wsTimer = null, device = null;
function setStatus(t) { $('nstatus').textContent = t; }
// Offene (noch nicht geschlossene) Hinweise anzeigen.
function showHintCount(n) {
  const b = $('hintsBtn');
  b.hidden = !n;
  b.textContent = n === 1 ? '1 offener Hinweis' : `${n} offene Hinweise`;
}
$('hintsBtn').addEventListener('click', () => invoke('show_hints'));
if (window.__TAURI__?.event) window.__TAURI__.event.listen('hints-changed', (e) => showHintCount(Number(e.payload) || 0));
invoke('list_hints').then((l) => showHintCount(l.length)).catch(() => {});
function sensorFor(uid) { return 'sensor.snailtasks_reminder_' + String(uid).toLowerCase().replace(/[^a-z0-9_]/g, '_'); }
// App, die "Öffnen" im Hinweis startet: SnailTasks aus der Konfiguration.
function snailTasksAppId() {
  const a = cfg.apps.find((x) => x.id === 'snailtasks') || cfg.apps.find((x) => /snailtasks/i.test(x.url || '') || /snailtasks/i.test(x.name || ''));
  return a ? a.id : null;
}
function toast(a) {
  return invoke('show_toast', { req: {
    title: a.title || 'SnailTasks', message: a.message || '',
    taskPriority: a.task_priority || 'keine', level: Number(a.level) || 0, openApp: snailTasksAppId(),
    persistent: cfg.toastsPersistent !== false,   // Standard: stehen lassen (wie Chrome)
    tasks: Array.isArray(a.tasks) && a.tasks.length ? a.tasks : null,
  } }).catch((e) => console.warn('toast failed', e));
}

async function refreshAuthUi() {
  try {
    const st = await invoke('ha_auth_status');
    $('authState').textContent = st.loggedIn ? `✓ angemeldet (${st.hassUrl})` : '✗ noch nicht – App öffnen und bei HA anmelden';
    $('logoutBtn').hidden = !st.loggedIn;
  } catch (_) { $('authState').textContent = '–'; }
  try { $('autostart').checked = await invoke('get_autostart'); } catch (_) { /* ignore */ }
}

async function credentials() {
  const token = String(cfg.haToken || '').trim();
  const base = String(cfg.haBaseUrl || '').trim().replace(/\/+$/, '');
  if (token && base) return { token, base, via: 'Token' };
  const r = await invoke('ha_access_token');          // wirft, wenn nicht angemeldet
  return { token: r.token, base: String(r.hassUrl || base).replace(/\/+$/, ''), via: 'Anmeldung' };
}

const nlog = (m) => invoke('notify_log', { msg: m }).catch(() => {});

function retry(sec = 15) { clearTimeout(wsTimer); wsTimer = setTimeout(() => connectNotify(), sec * 1000); }

async function connectNotify() {
  clearTimeout(wsTimer);
  if (ws) { ws.onclose = null; try { ws.close(); } catch (_) { /* ignore */ } ws = null; }
  if (!device) { try { device = await invoke('get_device'); } catch (_) { device = { id: '' }; } }
  let c;
  try { c = await credentials(); }
  catch (e) {
    setStatus('Windows-Benachrichtigungen: ' + (String(e).includes('nicht angemeldet') ? 'warte auf HA-Anmeldung in einer App' : e));
    refreshAuthUi();
    retry(60);                                          // Anmeldung kann jederzeit in einem App-Fenster passieren
    return;
  }
  let entity = null, cache = {}, user = null, nextId = 10, pingId = 0, pingSent = 0;
  setStatus('Windows-Benachrichtigungen: verbinde …');
  let sock;
  try { sock = new WebSocket(c.base.replace(/^http/i, 'ws') + '/api/websocket'); }
  catch (e) { setStatus('Windows-Benachrichtigungen: ' + e.message); retry(); return; }
  ws = sock;

  // Ein Hinweis (Sensor-Zustand = Zeitstempel) – jeder wird genau einmal gezeigt,
  // auch über Neuverbindungen und Neustarts hinweg.
  const deliver = (s, a) => {
    const t = Date.parse(s);
    if (!t) return;
    const seen = lastSeen(entity);
    if (seen === null) { setLastSeen(entity, t); return; }  // erster Start: nichts Altes nachholen
    if (t <= seen) return;
    setLastSeen(entity, t);
    a = a || {};
    const what = `${s} "${String(a.title || '').slice(0, 60)}"`;
    if (Date.now() - t > CATCHUP_MS) { nlog(`empfangen, zu alt: ${what}`); return; }
    // An bestimmte PCs adressiert? Dann nur zeigen, wenn dieser dabei ist.
    if (Array.isArray(a.devices) && a.devices.length && device.id && !a.devices.includes(device.id)) {
      nlog(`empfangen, nicht für diesen PC (${device.id}): ${what}`); return;
    }
    nlog(`empfangen: ${what}`);
    toast(a);
  };
  const live = (txt) => setStatus(`Windows-Benachrichtigungen: ${txt}`);

  sock.onmessage = (ev) => {
    let m; try { m = JSON.parse(ev.data); } catch (_) { return; }
    if (m.type === 'pong') { if (m.id === pingId) pingSent = 0; return; }
    if (m.type === 'auth_required') {
      sock.send(JSON.stringify({ type: 'auth', access_token: c.token }));
    } else if (m.type === 'auth_invalid') {
      live('Anmeldung ungültig – neuer Versuch');
      sock.onclose = null; sock.close(); retry(30);
    } else if (m.type === 'auth_ok') {
      sock.send(JSON.stringify({ id: 1, type: 'auth/current_user' }));
    } else if (m.type === 'result' && m.id === 1 && m.success) {
      user = m.result;
      entity = sensorFor(user.id);
      // Erst verpasste Hinweise nachholen (z. B. während Standby), dann live abonnieren.
      const seen = lastSeen(entity);
      if (seen !== null && Date.now() - seen > 1000) {
        sock.send(JSON.stringify({
          id: 2, type: 'history/history_during_period',
          start_time: new Date(Math.max(seen, Date.now() - CATCHUP_MS) + 1).toISOString(),
          entity_ids: [entity], include_start_time_state: false,
          significant_changes_only: false, minimal_response: false, no_attributes: false,
        }));
      } else {
        sock.send(JSON.stringify({ id: 3, type: 'subscribe_entities', entity_ids: [entity] }));
      }
    } else if (m.type === 'result' && m.id === 2) {
      const rows = (m.success && m.result && m.result[entity]) || [];
      for (const r of rows) deliver(r.s, r.a);
      sock.send(JSON.stringify({ id: 3, type: 'subscribe_entities', entity_ids: [entity] }));
    } else if (m.type === 'result' && m.id === 3 && m.success) {
      nlog(`verbunden mit ${c.base} (${c.via})`);
      live(`aktiv für ${user?.name || 'dich'} (${c.via})`);
      refreshAuthUi();
    } else if (m.type === 'event' && m.id === 3 && entity) {
      const e = m.event || {};
      if (e.a && e.a[entity]) cache = { ...e.a[entity] };
      if (e.c && e.c[entity] && e.c[entity]['+']) {
        const p = e.c[entity]['+'];
        cache = { ...cache, ...p, a: { ...(cache.a || {}), ...(p.a || {}) } };
      }
      if (cache.s) deliver(cache.s, cache.a);
    }
  };
  sock.onclose = () => {
    if (ws === sock) { nlog('Verbindung getrennt'); stopHeartbeat(); live('getrennt – neuer Versuch in 15 s'); retry(); }
  };

  // Heartbeat: Nach Standby/Netzwechsel bleibt die Verbindung sonst "halb tot" –
  // kein onclose, aber auch keine Nachrichten mehr. Ohne Pong → neu verbinden.
  stopHeartbeat();
  let lastTick = Date.now();
  hbTimer = setInterval(() => {
    if (ws !== sock) { stopHeartbeat(); return; }
    const now = Date.now(), gap = now - lastTick;
    lastTick = now;
    if (gap > WAKE_GAP_MS || (pingSent && now - pingSent > PONG_TIMEOUT_MS)) {
      live(gap > WAKE_GAP_MS ? 'aufgewacht – verbinde neu …' : 'keine Antwort – verbinde neu …');
      nlog(gap > WAKE_GAP_MS ? `aufgewacht (Lücke ${Math.round(gap / 1000)} s) – verbinde neu` : 'kein Pong – verbinde neu');
      connectNotify();
      return;
    }
    if (sock.readyState === WebSocket.OPEN && !pingSent) {
      pingId = nextId++; pingSent = now;
      try { sock.send(JSON.stringify({ id: pingId, type: 'ping' })); } catch (_) { /* onclose folgt */ }
    }
  }, HEARTBEAT_MS);
}

const HEARTBEAT_MS = 30_000;
const PONG_TIMEOUT_MS = 20_000;
const WAKE_GAP_MS = 3 * 60_000;           // Timer lief so lange nicht → PC hat geschlafen
const CATCHUP_MS = 12 * 3600_000;         // verpasste Hinweise bis 12 h zurück nachholen
let hbTimer = null;
function stopHeartbeat() { clearInterval(hbTimer); hbTimer = null; }
const seenMem = {};                       // falls localStorage nicht geht, wenigstens bis zum Neustart
function lastSeen(entity) {
  if (seenMem[entity]) return seenMem[entity];
  try { const v = Number(localStorage.getItem('snail.lastSeen.' + entity)); return v > 0 ? v : null; }
  catch (_) { return null; }
}
function setLastSeen(entity, t) {
  seenMem[entity] = t;
  try { localStorage.setItem('snail.lastSeen.' + entity, String(t)); } catch (_) { /* ignore */ }
}

$('saveNotify').addEventListener('click', async () => {
  const msg = $('tokenMsg');
  msg.textContent = '';
  cfg.haBaseUrl = $('haBase').value.trim().replace(/\/+$/, '');
  cfg.haToken = $('haToken').value.trim();
  if (await persist(msg)) { msg.textContent = 'Gespeichert.'; connectNotify(); }
});
$('persistent').addEventListener('change', async (e) => {
  cfg.toastsPersistent = e.target.checked;
  await persist($('tokenMsg'));
});
$('logoutBtn').addEventListener('click', async () => { await invoke('ha_logout'); refreshAuthUi(); connectNotify(); });
$('autostart').addEventListener('change', async (e) => {
  try { await invoke('set_autostart', { on: e.target.checked }); }
  catch (err) { alert('Autostart: ' + err); }
  refreshAuthUi();
});
document.querySelectorAll('[data-prev]').forEach((b) => b.addEventListener('click', () => {
  const [p, lvl] = b.dataset.prev.split('|');
  toast({ title: `${b.textContent.trim().split(' ')[0]} 2 überfällige Aufgaben – Priorität ${p}`,
    message: '• 02.10. — Dichtigkeitsprüfung EZ (Haus › Technik)\n• 05.10. — Zaun streichen (Haus › Garten)',
    task_priority: p, level: Number(lvl) });
}));

// --- Events ---
$('editToggle').addEventListener('click', () => { editMode = !editMode; render(); });
$('addBtn').addEventListener('click', () => openForm(null));
$('fCancel').addEventListener('click', closeForm);
$('fSave').addEventListener('click', saveForm);
fDelete.addEventListener('click', deleteCurrent);
overlay.addEventListener('click', (e) => { if (e.target === overlay) closeForm(); });
// Logo (PNG, JPG, WebP, SVG) → 256×256-PNG. Taskleisten-/Fenstersymbole kann
// SnailApps nur aus PNG erzeugen; so funktioniert jedes Format überall.
function toPngDataUrl(file) {
  return new Promise((resolve, reject) => {
    const url = URL.createObjectURL(file);
    const img = new Image();
    img.onload = () => {
      const S = 256;
      const w = img.naturalWidth || S, h = img.naturalHeight || S;   // SVG ohne Maße
      const scale = Math.min(S / w, S / h);
      const c = document.createElement('canvas');
      c.width = S; c.height = S;
      c.getContext('2d').drawImage(img, (S - w * scale) / 2, (S - h * scale) / 2, w * scale, h * scale);
      URL.revokeObjectURL(url);
      resolve(c.toDataURL('image/png'));
    };
    img.onerror = () => { URL.revokeObjectURL(url); reject(new Error('Bild konnte nicht gelesen werden')); };
    img.src = url;
  });
}
fLogo.addEventListener('change', async () => {
  const file = fLogo.files && fLogo.files[0];
  if (!file) return;
  formErr.textContent = '';
  try { form.logoData = await toPngDataUrl(file); setLogoPreview(form.logoData); }
  catch (e) { formErr.textContent = `${e.message} (PNG, JPG, WebP oder SVG).`; }
});

load();

// Netz wieder da (z. B. nach Standby oder WLAN-Wechsel) → sofort neu verbinden statt auf den Heartbeat zu warten.
window.addEventListener('online', () => connectNotify());
