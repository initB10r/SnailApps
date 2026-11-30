// Offene Hinweise: alles, was noch nicht geschlossen/erledigt wurde.
const T = window.__TAURI__;
const invoke = (cmd, args) => T.core.invoke(cmd, args);
const $ = (id) => document.getElementById(id);
const COLORS = { hoch: '#e11d48', mittel: '#f59e0b', niedrig: '#16a34a', keine: '#94a3b8' };

function when(ms) {
  const d = new Date(ms);
  const today = new Date().toDateString() === d.toDateString();
  const t = d.toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' });
  return today ? `heute ${t}` : `${d.toLocaleDateString('de-DE')} ${t}`;
}
function button(label, cls, onClick) {
  const b = document.createElement('button');
  b.type = 'button'; b.className = cls; b.textContent = label;
  b.addEventListener('click', onClick);
  return b;
}

async function render() {
  const list = await invoke('list_hints');
  $('head').textContent = list.length ? `Offene Hinweise (${list.length})` : 'Offene Hinweise';
  $('closeAll').hidden = list.length < 2;
  $('snoozeAll').hidden = list.length < 2;
  const box = $('list');
  box.replaceChildren();
  if (!list.length) {
    const p = document.createElement('p'); p.className = 'empty'; p.textContent = 'Keine offenen Hinweise.';
    box.appendChild(p);
    return;
  }
  for (const h of list) {
    const row = document.createElement('div'); row.className = 'hint';
    const dot = document.createElement('span'); dot.className = 'dot'; dot.style.background = COLORS[h.taskPriority] || COLORS.keine;
    const body = document.createElement('div'); body.className = 'body';
    const t = document.createElement('div'); t.className = 't'; t.textContent = h.title;
    const m = document.createElement('div'); m.className = 'm'; m.textContent = h.message;
    const w = document.createElement('div'); w.className = 'when'; w.textContent = when(h.shownAt);
    const acts = document.createElement('div'); acts.className = 'acts';
    const multi = (h.tasks || []).length > 1;
    acts.append(
      button('Öffnen', 'primary small', () => invoke('hint_action', { id: h.id, action: 'open' })),
      button(multi ? 'Erneut erinnern (Auswahl) …' : 'Erneut erinnern …', 'ghost small', () => invoke('hint_action', { id: h.id, action: 'snooze' })),
      button(multi ? 'Alle erledigt' : 'Erledigt', 'ghost small', () => invoke('hint_action', { id: h.id, action: 'close' })),
    );
    if (multi) {
      // Sammelhinweis: jede Aufgabe einzeln erneut erinnern oder abhaken.
      const tl = document.createElement('div'); tl.className = 'tasks';
      for (const k of h.tasks) {
        const key = typeof k.id === 'string' ? k.id : JSON.stringify(k.id);
        const tr = document.createElement('div'); tr.className = 'task';
        const tt = document.createElement('div'); tt.className = 'tt'; tt.textContent = k.line || k.title;
        const snooze = button('⏰', 'ghost small', () => invoke('hint_action', { id: `${h.id}|${key}`, action: 'snooze' }));
        snooze.title = 'Erneut erinnern …';
        const done = button('✓', 'ghost small', () => invoke('hint_task_done', { hintId: h.id, taskKey: key }));
        done.title = 'Erledigt – aus der Liste nehmen';
        tr.append(tt, snooze, done);
        tl.appendChild(tr);
      }
      body.append(t, tl, w, acts);
    } else {
      body.append(t, m, w, acts);
    }
    row.append(dot, body);
    box.appendChild(row);
  }
}

$('closeAll').addEventListener('click', () => invoke('close_all_hints'));
$('snoozeAll').addEventListener('click', () => invoke('hint_action', { id: '*', action: 'snooze' }));
T.event.listen('hints-changed', render);
render();
