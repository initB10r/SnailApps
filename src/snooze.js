// "Erneut erinnern …": Aufgaben auswählen und Zeit wählen; die ausgewählten erscheinen
// dann erneut (auch nach Neustart). Nicht ausgewählte bleiben unter "Offene Hinweise".
const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);
const scope = decodeURIComponent(location.hash.slice(1));
const $ = (x) => document.getElementById(x);
const COLORS = { hoch: '#e11d48', mittel: '#f59e0b', niedrig: '#16a34a', keine: '#94a3b8' };

// Minuten bis zu einer Uhrzeit (heute oder morgen, lokale Zeit).
function until(h, m, tomorrow) {
  const now = new Date();
  const t = new Date(now);
  if (tomorrow) t.setDate(t.getDate() + 1);
  t.setHours(h, m, 0, 0);
  return Math.max(1, Math.round((t - now) / 60000));
}

const OPTIONS = [
  ['5 Min.', 5], ['10 Min.', 10], ['15 Min.', 15],
  ['30 Min.', 30], ['45 Min.', 45], ['1 Std.', 60],
  ['1,5 Std.', 90], ['2 Std.', 120], ['3 Std.', 180],
  ['4 Std.', 240],
];
const now = new Date();
if (now.getHours() < 17) OPTIONS.push(['Heute 18:00', until(18, 0, false)]);
OPTIONS.push(['Morgen 8:00', until(8, 0, true)]);

let items = [];
const boxes = [];

function selected() {
  return items.filter((_, i) => boxes[i]?.checked).map((it) => ({ hintId: it.hintId, taskKey: it.taskKey ?? null }));
}
function updateCount() {
  const n = selected().length;
  $('count').textContent = items.length > 1 ? `${n} von ${items.length} ausgewählt` : '';
  $('all').hidden = items.length < 2;
  $('all').textContent = n === items.length ? 'Keine' : 'Alle';
  document.querySelectorAll('#opts button').forEach((b) => { b.disabled = n === 0; });
}

function renderItems() {
  const box = $('items');
  box.replaceChildren();
  items.forEach((it, i) => {
    const row = document.createElement('label'); row.className = 'item';
    const cb = document.createElement('input'); cb.type = 'checkbox'; cb.checked = it.checked;
    cb.addEventListener('change', updateCount);
    boxes[i] = cb;
    const dot = document.createElement('span'); dot.className = 'dot'; dot.style.background = COLORS[it.taskPriority] || COLORS.keine;
    const body = document.createElement('span'); body.className = 'body';
    const t = document.createElement('span'); t.className = 't'; t.textContent = it.title;
    body.appendChild(t);
    if (it.line && it.line !== it.title) {
      const l = document.createElement('span'); l.className = 'l'; l.textContent = it.line;
      body.appendChild(l);
    }
    row.append(cb, dot, body);
    box.appendChild(row);
  });
  // Nur eine Sache? Dann keine Auswahl nötig.
  if (items.length === 1) boxes[0].parentElement.classList.add('single');
}

function renderOptions() {
  const box = $('opts');
  OPTIONS.forEach(([label, min], i) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'ghost';
    b.textContent = label;
    // letzte Zeile füllen, damit das Raster sauber aufgeht
    if (i >= 10 && OPTIONS.length - 10 === 1) b.classList.add('wide');
    b.addEventListener('click', async () => {
      const sel = selected();
      if (!sel.length) return;
      try { await invoke('snooze_selected', { items: sel, minutes: min }); }
      catch (e) { $('msg').textContent = String(e); }
    });
    box.appendChild(b);
  });
}

$('all').addEventListener('click', () => {
  const on = selected().length !== items.length;
  boxes.forEach((b) => { b.checked = on; });
  updateCount();
});

(async () => {
  try { items = await invoke('snooze_items', { scope }); } catch (e) { $('msg').textContent = String(e); }
  if (!items.length) $('msg').textContent = 'Hinweis nicht mehr bekannt.';
  renderItems();
  renderOptions();
  updateCount();
})();
$('cancel').addEventListener('click', () => invoke('close_snooze'));
document.addEventListener('keydown', (e) => { if (e.key === 'Escape') invoke('close_snooze'); });
