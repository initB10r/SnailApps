// SnailApps — Tauri v2 Wrapper.
//
// Zwei Modi:
//   * ohne Argument  -> Launcher-Fenster (Liste + Konfiguration)
//   * --app <id>     -> eigener Prozess mit eigener AppUserModelID
//                       (SnailApps.<id>) und einem Fenster auf die URL der App.
// Getrennte AppUserModelIDs => Windows gruppiert die Apps getrennt in der
// Taskleiste, jede mit eigenem Icon.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::Engine;
use std::path::PathBuf;

// Benutzerschreibbare Config: %APPDATA%\SnailApps\apps.json
fn user_config_path() -> Option<PathBuf> {
    let base = std::env::var("APPDATA")
        .ok()
        .or_else(|| std::env::var("HOME").ok())?;
    Some(PathBuf::from(base).join("SnailApps").join("apps.json"))
}

// Mitgelieferte Default-Config (neben der Exe oder im Dev-Repo).
fn default_config_path() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("SNAILAPPS_CONFIG") {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let pb = dir.join("apps.json");
            if pb.exists() {
                return Some(pb);
            }
        }
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../apps.json");
    if dev.exists() {
        return Some(dev);
    }
    None
}

// Wirksame Config: die Benutzer-Config (beim ersten Mal aus der Default geseedet).
fn active_config_path() -> Option<PathBuf> {
    if let Some(user) = user_config_path() {
        if user.exists() {
            return Some(user);
        }
        if let Some(def) = default_config_path() {
            if let Ok(raw) = std::fs::read(&def) {
                if let Some(parent) = user.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if std::fs::write(&user, raw).is_ok() {
                    return Some(user);
                }
            }
        }
    }
    default_config_path()
}

// Verzeichnis für relative Icon-Pfade (mitgelieferte Icons).
fn assets_dir() -> Option<PathBuf> {
    default_config_path().and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

fn load_config() -> Result<serde_json::Value, String> {
    let path = active_config_path().ok_or_else(|| "apps.json nicht gefunden".to_string())?;
    let raw = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

// Icon als data-URL (für die Launcher-Kacheln). Data-URL bleibt, Pfad wird gelesen.
fn icon_data_url(icon: &str) -> Option<String> {
    if icon.is_empty() {
        return None;
    }
    if icon.starts_with("data:") {
        return Some(icon.to_string());
    }
    let dir = assets_dir()?;
    let bytes = std::fs::read(dir.join(icon)).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(&bytes)
    ))
}

#[tauri::command]
fn list_apps() -> Result<serde_json::Value, String> {
    let mut cfg = load_config()?;
    if let Some(apps) = cfg.get_mut("apps").and_then(|v| v.as_array_mut()) {
        for app in apps.iter_mut() {
            let icon = app
                .get("icon")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            if let Some(icon) = icon {
                if let Some(data) = icon_data_url(&icon) {
                    if let Some(obj) = app.as_object_mut() {
                        obj.insert("iconData".into(), serde_json::Value::String(data));
                    }
                }
            }
        }
    }
    Ok(cfg)
}

#[tauri::command]
fn save_config(config: serde_json::Value) -> Result<(), String> {
    let path = user_config_path().ok_or_else(|| "kein Config-Pfad".to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let pretty = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    std::fs::write(&path, pretty).map_err(|e| e.to_string())
}

#[tauri::command]
fn launch_app(id: String) -> Result<(), String> {
    launch_app_task(id, None)
}

// App starten und (optional) direkt eine Aufgabe öffnen: "--task <id>".
fn launch_app_task(id: String, task: Option<String>) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("--app").arg(&id);
    if let Some(t) = task.filter(|t| valid_task_id(t)) {
        cmd.arg("--task").arg(t);
    }
    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

// Aufgaben-IDs von SnailTasks: nur Buchstaben, Ziffern, _ und - (landen in URL und Skript).
fn valid_task_id(t: &str) -> bool {
    !t.is_empty() && t.len() <= 40 && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

// --- PC-Kennung ---------------------------------------------------------------
// Einmal erzeugt und in %APPDATA%\SnailApps\device.json gemerkt. SnailTasks
// erkennt SnailApps am User-Agent und registriert den PC beim angemeldeten Benutzer.
fn snailapps_dir() -> Option<PathBuf> {
    user_config_path().and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

fn device_info() -> (String, String) {
    let path = snailapps_dir().map(|d| d.join("device.json"));
    let mut id = path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|v| v.get("id").and_then(|x| x.as_str()).map(|s| s.to_string()))
        .unwrap_or_default();
    if id.is_empty() {
        id = uuid::Uuid::new_v4().to_string();
        if let Some(p) = &path {
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(p, serde_json::json!({ "id": id }).to_string());
        }
    }
    let name: String = std::env::var("COMPUTERNAME")
        .unwrap_or_else(|_| "PC".into())
        .chars()
        .filter(|c| !matches!(c, ';' | '(' | ')'))
        .collect();
    (id, name)
}

fn user_agent() -> String {
    let (id, name) = device_info();
    format!(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) \
         Chrome/130.0.0.0 Safari/537.36 Edg/130.0.0.0 SnailApps/{} ({}; {})",
        env!("CARGO_PKG_VERSION"),
        id,
        name
    )
}

#[tauri::command]
fn get_device() -> serde_json::Value {
    let (id, name) = device_info();
    serde_json::json!({ "id": id, "name": name, "version": env!("CARGO_PKG_VERSION") })
}

// --- HA-Anmeldung ohne Token -----------------------------------------------------
// Die HA-Oberfläche speichert ihre Anmeldung ("Angemeldet bleiben") als
// localStorage.hassTokens. Ein Init-Skript in den App-Fenstern reicht den
// Refresh-Token per Navigation zu "https://snailapps.invalid/auth?..." an uns
// weiter (die Navigation wird abgefangen und verworfen). Gespeichert wird er in
// der Windows-Anmeldeinformationsverwaltung; der Launcher holt sich damit
// kurzlebige Zugriffstokens für die HA-WebSocket-Verbindung.
const AUTH_CAPTURE_JS: &str = r#"
(function () {
  if (window.top !== window) return;
  function send() {
    try {
      var raw = localStorage.getItem('hassTokens');
      if (!raw) return;
      var t = JSON.parse(raw);
      if (!t || !t.refresh_token) return;
      var sig = String(t.refresh_token).slice(-16);
      if (sessionStorage.getItem('snailapps-auth') === sig) return;
      sessionStorage.setItem('snailapps-auth', sig);
      var q = new URLSearchParams({ r: t.refresh_token, c: t.clientId || '', u: t.hassUrl || location.origin });
      location.href = 'https://snailapps.invalid/auth?' + q.toString();
    } catch (e) { /* ignorieren */ }
  }
  setTimeout(send, 3000);
  setInterval(send, 60000);
})();
"#;

#[cfg(windows)]
fn auth_entry() -> Option<keyring::Entry> {
    keyring::Entry::new("SnailApps", "home-assistant").ok()
}

#[cfg(windows)]
fn store_ha_auth(url: &tauri::Url) {
    let q: std::collections::HashMap<String, String> = url.query_pairs().into_owned().collect();
    let (Some(r), Some(u)) = (q.get("r"), q.get("u")) else { return };
    let v = serde_json::json!({
        "refresh": r,
        "clientId": q.get("c").cloned().unwrap_or_default(),
        "hassUrl": u.trim_end_matches('/'),
    });
    if let Some(e) = auth_entry() {
        let _ = e.set_password(&v.to_string());
    }
}

#[cfg(windows)]
fn read_ha_auth() -> Option<serde_json::Value> {
    let raw = auth_entry()?.get_password().ok()?;
    serde_json::from_str(&raw).ok()
}

#[tauri::command]
fn ha_auth_status() -> serde_json::Value {
    #[cfg(windows)]
    if let Some(v) = read_ha_auth() {
        return serde_json::json!({ "loggedIn": true, "hassUrl": v["hassUrl"] });
    }
    serde_json::json!({ "loggedIn": false })
}

#[tauri::command]
fn ha_logout() {
    #[cfg(windows)]
    if let Some(e) = auth_entry() {
        let _ = e.delete_credential();
    }
}

// Kurzlebiges Zugriffstoken per Refresh-Token holen.
#[tauri::command]
async fn ha_access_token() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        #[cfg(windows)]
        {
            let v = read_ha_auth().ok_or("nicht angemeldet")?;
            let hass = v["hassUrl"].as_str().unwrap_or("").to_string();
            let url = format!("{}/auth/token", hass);
            let resp = ureq::post(&url).send_form(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", v["refresh"].as_str().unwrap_or("")),
                ("client_id", v["clientId"].as_str().unwrap_or("")),
            ]);
            match resp {
                Ok(r) => {
                    let j: serde_json::Value = r.into_json().map_err(|e| e.to_string())?;
                    Ok(serde_json::json!({ "token": j["access_token"], "hassUrl": hass }))
                }
                Err(ureq::Error::Status(400, _)) | Err(ureq::Error::Status(401, _)) | Err(ureq::Error::Status(403, _)) => {
                    ha_logout();
                    Err("Anmeldung abgelaufen – bitte eine App öffnen und bei HA neu anmelden".to_string())
                }
                Err(e) => Err(e.to_string()),
            }
        }
        #[cfg(not(windows))]
        Err("nur unter Windows".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

// --- Windows-Hinweise je Priorität ------------------------------------------------
#[derive(Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ToastReq {
    title: String,
    message: String,
    task_priority: Option<String>,
    level: Option<i64>,
    open_app: Option<String>,
    // true (Standard): Hinweis bleibt stehen, bis er geschlossen wird (wie Chrome).
    persistent: Option<bool>,
    // Einzelne Aufgaben (z. B. im Überfällig-Sammelhinweis) – je Aufgabe "Erneut erinnern …".
    tasks: Option<Vec<TaskRef>>,
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TaskRef {
    id: serde_json::Value,
    title: String,
    line: Option<String>,
}
fn task_key(t: &TaskRef) -> String {
    match &t.id { serde_json::Value::String(s) => s.clone(), v => v.to_string() }
}
// Genau eine Aufgabe im Hinweis? Dann öffnet "Öffnen" direkt diese.
fn single_task_id(req: &ToastReq) -> Option<String> {
    match req.tasks.as_deref() {
        Some([t]) => Some(task_key(t)),
        _ => None,
    }
}
// Ein Fenster für eine Aufgabe aus einer Sammelmeldung.
// Zeile vom Server: "01.06. — Titel (Raum › Bereich) · ohne Zuständigen"
// → Titel "🟠 Titel", Text "Überfällig seit 01.06. · Raum › Bereich · ohne Zuständigen".
fn single_task(req: &ToastReq, t: TaskRef) -> ToastReq {
    let prio = req.task_priority.clone().unwrap_or_else(|| "keine".into());
    let emoji = match prio.as_str() { "hoch" => "🔴", "mittel" => "🟠", "niedrig" => "🟢", _ => "⚪" };
    let line = t.line.clone().unwrap_or_default();
    let message = match line.split_once(" — ") {
        Some((date, rest)) => {
            let rest = rest.strip_prefix(t.title.as_str()).unwrap_or(rest).trim();
            let rest = match rest.strip_prefix('(').and_then(|r| r.split_once(')')) {
                Some((room, tail)) => format!("{}{}", room, tail),
                None => rest.to_string(),
            };
            if rest.is_empty() { format!("Überfällig seit {}", date) } else { format!("Überfällig seit {} · {}", date, rest) }
        }
        None => line.clone(),
    };
    let mut r = req.clone();
    r.title = format!("{} {}", emoji, t.title);
    r.message = message;
    r.tasks = Some(vec![t]);
    r
}

// Titel/Text für eine Teilmenge der Aufgaben eines Hinweises neu bilden.
fn with_tasks(req: &ToastReq, tasks: Vec<TaskRef>, prefix: &str) -> ToastReq {
    let mut r = req.clone();
    let prio = req.task_priority.clone().unwrap_or_else(|| "keine".into());
    if tasks.len() == 1 {
        r.title = format!("{}{}", prefix, tasks[0].title);
        r.message = tasks[0].line.clone().unwrap_or_default();
    } else {
        r.title = format!("{}{} Aufgaben – Priorität {}", prefix, tasks.len(), prio);
        r.message = tasks.iter().map(|t| format!("• {}", t.line.clone().unwrap_or_else(|| t.title.clone()))).collect::<Vec<_>>().join("\n");
    }
    r.tasks = Some(tasks);
    r
}

// Für "Erneut erinnern …": Launcher-Handle (Auswahlfenster) und die zuletzt
// gezeigten Hinweise, damit das Auswahlfenster weiß, welcher gemeint ist.
static APP: std::sync::OnceLock<tauri::AppHandle> = std::sync::OnceLock::new();
static SHOWN: std::sync::Mutex<Vec<(String, ToastReq)>> = std::sync::Mutex::new(Vec::new());

// "Offene Hinweise": alles, was du noch nicht geschlossen/erledigt hast – auch wenn
// Windows den Hinweis vom Bildschirm ins Benachrichtigungscenter geschoben hat.
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenHint {
    id: String,
    title: String,
    message: String,
    task_priority: String,
    level: i64,
    shown_at: u64,
    tasks: Vec<TaskRef>,
}
static OPEN: std::sync::Mutex<Vec<OpenHint>> = std::sync::Mutex::new(Vec::new());

fn hints_changed() {
    let n = OPEN.lock().map(|l| l.len()).unwrap_or(0);
    if let Some(app) = APP.get() {
        use tauri::Emitter;
        update_tray(app, n);
        let _ = app.emit("hints-changed", n);
    }
}
fn hint_open(id: &str, req: &ToastReq) {
    if let Ok(mut list) = OPEN.lock() {
        list.push(OpenHint {
            id: id.to_string(),
            title: req.title.clone(),
            message: req.message.clone(),
            task_priority: req.task_priority.clone().unwrap_or_else(|| "keine".into()),
            level: req.level.unwrap_or(0),
            shown_at: now_ms(),
            tasks: req.tasks.clone().unwrap_or_default(),
        });
        let n = list.len();
        if n > 100 { list.drain(0..n - 100); }
    }
    hints_changed();
}
fn hint_close(id: &str) {
    if let Ok(mut list) = OPEN.lock() {
        list.retain(|h| h.id != id);
    }
    hints_changed();
}

// Gezeigte Hinweise festhalten, damit Klicks/Knöpfe später noch ankommen.
// WinRT-ToastNotification-Objekte sind "agile" (threadübergreifend nutzbar).
#[cfg(windows)]
struct KeptToast(#[allow(dead_code)] tauri_winrt_notification::Toast);
#[cfg(windows)]
unsafe impl Send for KeptToast {}
#[cfg(windows)]
static TOASTS: std::sync::Mutex<Vec<KeptToast>> = std::sync::Mutex::new(Vec::new());

// Symbol je Priorität (hoch rot, mittel orange, niedrig grün, keine grau).
// Standard: jeder Hinweis bleibt stehen, bis man ihn schließt. Knöpfe überall:
// "Öffnen" · "Erneut erinnern …" (Auswahlfenster mit Zeiten) · "Schließen".
// Leise (Stufe -1 oder ohne Priorität): ohne Ton. Notfall (Stufe 2): Signalton in Schleife.
// Höchstens zwei Hinweisfenster gleichzeitig auf dem Bildschirm (mehr hält Windows
// sowieso zurück). Weitere warten hier und erscheinen, sobald eines geschlossen wird.
const MAX_VISIBLE: usize = 2;
#[cfg(windows)]
static VISIBLE: std::sync::Mutex<Vec<(String, u64)>> = std::sync::Mutex::new(Vec::new());
#[cfg(windows)]
static QUEUE: std::sync::Mutex<std::collections::VecDeque<String>> = std::sync::Mutex::new(std::collections::VecDeque::new());

#[cfg(windows)]
fn app_id() -> &'static str {
    if cfg!(debug_assertions) { tauri_winrt_notification::Toast::POWERSHELL_APP_ID } else { "de.bauschlicher.snailapps" }
}

#[cfg(windows)]
fn show_toast_impl(req: ToastReq) -> Result<(), String> {
    // Sammelmeldung (z. B. "4 überfällige Aufgaben")? Jede Aufgabe bekommt ein eigenes
    // Fenster – die Warteschlange zeigt höchstens zwei gleichzeitig.
    if let Some(tasks) = req.tasks.clone().filter(|t| t.len() > 1) {
        for t in tasks {
            show_toast_impl(single_task(&req, t))?;
        }
        return Ok(());
    }
    let id = uuid::Uuid::new_v4().to_string();
    hint_open(&id, &req);
    if let Ok(mut list) = SHOWN.lock() {
        list.push((id.clone(), req.clone()));
        let n = list.len();
        if n > 200 { list.drain(0..n - 200); }
    }
    let full = {
        let mut v = VISIBLE.lock().map_err(|e| e.to_string())?;
        // Absicherung: Meldet Windows ein Fenster nie als geschlossen, blockiert es nicht ewig.
        let now = now_ms();
        v.retain(|(_, t)| now.saturating_sub(*t) < 4 * 3600_000);
        v.len() >= MAX_VISIBLE
    };
    let short: String = req.title.chars().take(60).collect();
    if full {
        let n = QUEUE.lock().map(|mut q| { q.push_back(id.clone()); q.len() }).unwrap_or(0);
        nlog(&format!("eingereiht {} \"{}\" (2 Fenster offen, Warteschlange {})", &id[..8], short, n));
        return Ok(());
    }
    let quiet = windows_quiet().map(|q| format!(" – Windows: {}", q)).unwrap_or_default();
    nlog(&format!("zeige {} \"{}\"{}", &id[..8], short, quiet));
    let r = display_toast(id, req);
    if let Err(e) = &r { nlog(&format!("FEHLER beim Zeigen: {}", e)); }
    r
}

// Ein Hinweisfenster ist zu (Knopf, X, abgelaufen oder weggeräumt) → nächsten aus der Warteschlange zeigen.
#[cfg(windows)]
fn toast_gone(id: &str) {
    let removed = VISIBLE.lock().map(|mut v| {
        let n = v.len();
        v.retain(|(i, _)| i != id);
        n != v.len()
    }).unwrap_or(false);
    if !removed { return; }
    std::thread::spawn(|| {
        loop {
            let Some(next) = QUEUE.lock().ok().and_then(|mut q| q.pop_front()) else { return };
            // Inzwischen erledigt oder auf später verschoben? Dann überspringen.
            let still_open = OPEN.lock().map(|l| l.iter().any(|h| h.id == next)).unwrap_or(false);
            let Some(req) = shown_req(&next) else { continue };
            if !still_open { continue; }
            nlog(&format!("aus Warteschlange: zeige {}", &next[..8]));
            if let Err(e) = display_toast(next, req) { nlog(&format!("FEHLER beim Zeigen: {}", e)); }
            return;
        }
    });
}

// Nimmt Windows gerade Banner an? Bei "Bitte nicht stören" – auch automatisch durch
// Vollbild-App, Bildschirm duplizieren oder Spiel – landen Hinweise sofort still im Center.
#[cfg(windows)]
#[link(name = "ntdll")]
extern "system" {
    fn NtQueryWnfStateData(name: *const u64, type_id: *const std::ffi::c_void, scope: *const std::ffi::c_void,
        stamp: *mut u32, buf: *mut std::ffi::c_void, size: *mut u32) -> i32;
}
#[cfg(windows)]
fn windows_quiet() -> Option<String> {
    use windows::Win32::UI::Shell::SHQueryUserNotificationState;
    // aktives Ruheprofil (0 = aus, 1 = nur Priorität, 2 = nur Wecker) – nicht offiziell dokumentiert
    let name: u64 = 0x0d83063ea3bf1c75;
    let (mut buf, mut size, mut stamp) = ([0u8; 16], 16u32, 0u32);
    let profile = unsafe {
        let st = NtQueryWnfStateData(&name, std::ptr::null(), std::ptr::null(), &mut stamp, buf.as_mut_ptr() as _, &mut size);
        if st == 0 && size >= 4 { u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) } else { 0 }
    };
    let state = unsafe { SHQueryUserNotificationState() }.map(|s| s.0).unwrap_or(5);
    let why = match state {
        1 => Some("gesperrt/Bildschirmschoner"),
        2 => Some("Vollbild-App"),
        3 => Some("Spiel/Vollbild (D3D)"),
        4 => Some("Präsentationsmodus"),
        6 => Some("Ruhezeit"),
        7 => Some("App im Vollbild"),
        _ => None,
    };
    match (why, profile) {
        (Some(w), p) => Some(format!("{} (Profil {})", w, p)),
        (None, 0) => None,
        (None, p) => Some(format!("Bitte nicht stören (Profil {})", p)),
    }
}

// Von Windows sofort unterdrückte Hinweise: erneut zeigen, sobald Banner wieder ankommen.
#[cfg(windows)]
static SUPPRESSED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
#[cfg(windows)]
static SUPPRESS_TRIES: std::sync::Mutex<Vec<(String, u32)>> = std::sync::Mutex::new(Vec::new());
#[cfg(windows)]
fn watch_suppressed() {
    std::thread::spawn(|| loop {
        std::thread::sleep(std::time::Duration::from_secs(20));
        let pending = SUPPRESSED.lock().map(|l| !l.is_empty()).unwrap_or(false);
        if !pending || windows_quiet().is_some() { continue; }
        let ids: Vec<String> = SUPPRESSED.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
        for id in ids {
            let open = OPEN.lock().map(|l| l.iter().any(|h| h.id == id)).unwrap_or(false);
            let Some(req) = shown_req(&id) else { continue };
            if !open { continue; }                          // inzwischen erledigt/verschoben
            nlog(&format!("Banner wieder möglich – zeige erneut {}", &id[..8]));
            let full = VISIBLE.lock().map(|v| v.len() >= MAX_VISIBLE).unwrap_or(false);
            if full {
                if let Ok(mut q) = QUEUE.lock() { q.push_back(id); }
            } else if let Err(e) = display_toast(id, req) {
                nlog(&format!("FEHLER beim Zeigen: {}", e));
            }
        }
    });
}

#[cfg(windows)]
fn display_toast(id: String, req: ToastReq) -> Result<(), String> {
    use tauri_winrt_notification::{IconCrop, LoopableSound, Scenario, Sound, Toast};
    let app_id = app_id();
    // Das Windows-Center wird NICHT geleert: nicht gesehene Hinweise (Standby, gesperrt,
    // "Nicht stören") sollen unter Win+N bleiben. Die eigene Warteschlange (max. 2 Fenster)
    // verhindert, dass Windows neue zurückhält.
    let others = OPEN.lock().map(|l| l.len()).unwrap_or(1).saturating_sub(1);
    let prio = req.task_priority.clone().unwrap_or_else(|| "keine".into());
    let level = req.level.unwrap_or(0);

    let mut t = Toast::new(app_id).title(&req.title).text1(&req.message);
    if others > 0 {
        t = t.text2(&format!("+{} weitere offen", others));
    }
    if let Some(dir) = assets_dir() {
        let p = dir.join("icons").join(format!("prio-{}.png", prio));
        if p.exists() {
            t = t.icon(&p, IconCrop::Square, &prio);
        }
    }
    if level >= 2 {
        t = t.scenario(Scenario::Alarm).sound(Some(Sound::Loop(LoopableSound::Alarm)));
    } else if req.persistent.unwrap_or(true) || level == 1 || prio == "hoch" {
        // "Reminder" bleibt stehen – Windows verlangt dafür mindestens einen Knopf.
        t = t.scenario(Scenario::Reminder);
    }
    if level < 0 || (prio == "keine" && level < 2) {
        t = t.sound(None);
    }
    t = t.add_button("Öffnen", "open").add_button("Erneut erinnern …", "snooze");
    if others > 0 {
        t = t.add_button(&format!("Alle offenen ({})", others + 1), "list");
    }
    t = t.add_button("Schließen", "dismiss");
    let again = req.clone();
    let tid = id.clone();
    t = t.on_activated(move |action| {
        nlog(&format!("geklickt {} ({})", &tid[..8], action.as_deref().unwrap_or("Hinweis")));
        toast_gone(&tid);
        match action.as_deref() {
            Some("snooze") => open_snooze_window(&tid),     // bleibt offen, bis eine Zeit gewählt ist
            Some("list") => open_hints_window(),
            Some("dismiss") => hint_close(&tid),
            _ => {
                hint_close(&tid);
                if let Some(app) = &again.open_app {
                    let _ = launch_app_task(app.clone(), single_task_id(&again));
                }
            }
        }
        Ok(())
    });
    // Nur ein bewusstes Wegklicken (X) zählt als erledigt – nicht, wenn Windows ihn
    // verschiebt oder SnailApps ihn für einen neueren Hinweis wegräumt.
    let did = id.clone();
    let shown_at = now_ms();
    t = t.on_dismissed(move |reason| {
        nlog(&format!("zu {} ({:?})", &did[..8], reason));
        // Gleich nach dem Zeigen "abgelaufen" = Windows hat das Banner unterdrückt.
        if matches!(reason, Some(tauri_winrt_notification::ToastDismissalReason::TimedOut))
            && now_ms().saturating_sub(shown_at) < 4000
        {
            nlog(&format!("unterdrückt {} – {}; zeige erneut, sobald Banner wieder ankommen",
                &did[..8], windows_quiet().unwrap_or_else(|| "Grund unbekannt".into())));
            let tries = SUPPRESS_TRIES.lock().map(|mut t| {
                let e = match t.iter_mut().find(|(i, _)| *i == did) {
                    Some(e) => e,
                    None => { t.push((did.clone(), 0)); t.last_mut().unwrap() }
                };
                e.1 += 1;
                e.1
            }).unwrap_or(99);
            if tries <= 3 {
                if let Ok(mut l) = SUPPRESSED.lock() { if !l.contains(&did) { l.push(did.clone()); } }
            } else {
                nlog(&format!("{} bleibt im Center / unter Offene Hinweise (3× unterdrückt)", &did[..8]));
            }
        }
        toast_gone(&did);
        if matches!(reason, Some(tauri_winrt_notification::ToastDismissalReason::UserCanceled)) {
            hint_close(&did);
        }
        Ok(())
    });
    t.show().map_err(|e| e.to_string())?;
    if let Ok(mut v) = VISIBLE.lock() { v.push((id, now_ms())); }
    if let Ok(mut list) = TOASTS.lock() {
        list.push(KeptToast(t));
        let n = list.len();
        if n > 30 { list.drain(0..n - 30); }
    }
    Ok(())
}

// Kleines Fenster mit den Wiedervorlage-Zeiten (snooze.html#<id>).
fn open_snooze_window(id: &str) {
    use tauri::Manager;
    let Some(app) = APP.get() else { return };
    if let Some(w) = app.get_webview_window("snooze") {
        let _ = w.close();
    }
    let url = tauri::WebviewUrl::App(format!("snooze.html#{}", id).into());
    if let Ok(w) = tauri::WebviewWindowBuilder::new(app, "snooze", url)
        .title("Erneut erinnern")
        .inner_size(420.0, 600.0)
        .resizable(false)
        .always_on_top(true)
        .center()
        .build()
    {
        let _ = w.set_focus();
    }
}

// --- Wiedervorlagen: gemerkt in %APPDATA%\SnailApps\snoozes.json (überstehen Neustarts)
#[derive(Clone, serde::Deserialize, serde::Serialize)]
struct Snooze {
    id: String,
    due: u64,          // Unix-Millisekunden
    req: ToastReq,
}
static SNOOZE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

// Hinweis-Protokoll (%APPDATA%\SnailApps\notify.log, UTC) – zur Fehlersuche, wenn Hinweise fehlen.
fn nlog(msg: &str) {
    use std::io::Write;
    let Some(path) = snailapps_dir().map(|d| d.join("notify.log")) else { return };
    if std::fs::metadata(&path).map(|m| m.len() > 512 * 1024).unwrap_or(false) {
        let _ = std::fs::rename(&path, path.with_extension("log.old"));
    }
    let secs = now_ms() / 1000;
    let (days, rem) = (secs / 86400, secs % 86400);
    // Kalenderdatum aus Tagen seit 1970 (Howard Hinnant)
    let z = days as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    let line = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}Z  {}\n", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60, msg);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = f.write_all(line.as_bytes());
    }
}

#[tauri::command]
fn notify_log(msg: String) { nlog(&msg); }
fn snooze_file() -> Option<PathBuf> {
    snailapps_dir().map(|d| d.join("snoozes.json"))
}
fn read_snoozes() -> Vec<Snooze> {
    snooze_file()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}
fn write_snoozes(list: &[Snooze]) {
    if let Some(p) = snooze_file() {
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(p, serde_json::to_string(list).unwrap_or_else(|_| "[]".into()));
    }
}
// Wartet bis zur Fälligkeit, zeigt den Hinweis erneut und trägt ihn aus der Datei aus.
fn schedule_snooze(s: Snooze) {
    std::thread::spawn(move || {
        let wait = s.due.saturating_sub(now_ms());
        std::thread::sleep(std::time::Duration::from_millis(wait));
        {
            let _g = SNOOZE_LOCK.lock();
            let rest: Vec<Snooze> = read_snoozes().into_iter().filter(|x| x.id != s.id).collect();
            write_snoozes(&rest);
        }
        #[cfg(windows)]
        let _ = show_toast_impl(s.req);
    });
}
fn restore_snoozes() {
    for s in read_snoozes() {
        schedule_snooze(s);
    }
}

// Was "Erneut erinnern …" anbietet: "<hint>" (alle Aufgaben des Hinweises),
// "<hint>|<aufgabe>" (nur diese) oder "*" (alle offenen Hinweise).
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SnoozeItem {
    hint_id: String,
    task_key: Option<String>,
    title: String,
    line: String,
    task_priority: String,
    checked: bool,
}

fn shown_req(id: &str) -> Option<ToastReq> {
    SHOWN.lock().ok()?.iter().find(|(i, _)| i == id).map(|(_, r)| r.clone())
}

#[tauri::command]
fn snooze_items(scope: String) -> Vec<SnoozeItem> {
    let (hint, only) = match scope.split_once('|') {
        Some((h, t)) => (h.to_string(), Some(t.to_string())),
        None => (scope.clone(), None),
    };
    let ids: Vec<String> = if hint == "*" {
        OPEN.lock().map(|l| l.iter().rev().map(|h| h.id.clone()).collect()).unwrap_or_default()
    } else {
        vec![hint]
    };
    let mut out = Vec::new();
    for id in ids {
        let Some(req) = shown_req(&id) else { continue };
        let prio = req.task_priority.clone().unwrap_or_else(|| "keine".into());
        let tasks = req.tasks.clone().unwrap_or_default();
        if tasks.len() > 1 {
            for t in &tasks {
                let k = task_key(t);
                out.push(SnoozeItem {
                    hint_id: id.clone(), checked: only.as_deref().map_or(true, |o| o == k), task_key: Some(k),
                    title: t.title.clone(), line: t.line.clone().unwrap_or_default(), task_priority: prio.clone(),
                });
            }
        } else {
            out.push(SnoozeItem {
                hint_id: id.clone(), task_key: None, title: req.title.clone(),
                line: req.message.clone(), task_priority: prio, checked: true,
            });
        }
    }
    out
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SnoozeSel {
    hint_id: String,
    task_key: Option<String>,
}

// Ausgewählte Aufgaben aus einem Hinweis nehmen: Rest bleibt offen, leerer Hinweis ist erledigt.
// Liefert den Hinweis-Inhalt nur mit den ausgewählten Aufgaben.
fn take_tasks(hint_id: &str, keys: Option<&[String]>) -> Option<ToastReq> {
    let req = shown_req(hint_id)?;
    let all = req.tasks.clone().unwrap_or_default();
    let Some(keys) = keys.filter(|_| all.len() > 1) else {
        hint_close(hint_id);
        return Some(req);
    };
    let (chosen, rest): (Vec<TaskRef>, Vec<TaskRef>) = all.into_iter().partition(|t| keys.contains(&task_key(t)));
    if chosen.is_empty() { return None; }
    if rest.is_empty() {
        hint_close(hint_id);
        return Some(req);
    }
    let left = with_tasks(&req, rest, "");
    if let Ok(mut l) = SHOWN.lock() {
        if let Some(e) = l.iter_mut().find(|(i, _)| i == hint_id) { e.1 = left.clone(); }
    }
    if let Ok(mut l) = OPEN.lock() {
        if let Some(h) = l.iter_mut().find(|h| h.id == hint_id) {
            h.title = left.title.clone();
            h.message = left.message.clone();
            h.tasks = left.tasks.clone().unwrap_or_default();
        }
    }
    hints_changed();
    Some(with_tasks(&req, chosen, "🔁 "))
}

#[tauri::command]
fn snooze_selected(app: tauri::AppHandle, items: Vec<SnoozeSel>, minutes: u64) -> Result<usize, String> {
    use tauri::Manager;
    let mut groups: Vec<(String, Option<Vec<String>>)> = Vec::new();
    for it in items {
        match groups.iter_mut().find(|(h, _)| *h == it.hint_id) {
            Some((_, keys)) => {
                if let (Some(ks), Some(k)) = (keys.as_mut(), it.task_key) { ks.push(k); } else { *keys = None; }
            }
            None => groups.push((it.hint_id, it.task_key.map(|k| vec![k]))),
        }
    }
    let due = now_ms() + minutes.clamp(1, 7 * 24 * 60) * 60_000;
    let mut n = 0;
    for (hint, keys) in groups {
        let Some(req) = take_tasks(&hint, keys.as_deref()) else { continue };
        let s = Snooze { id: uuid::Uuid::new_v4().to_string(), due, req };
        {
            let _g = SNOOZE_LOCK.lock();
            let mut list = read_snoozes();
            list.push(s.clone());
            write_snoozes(&list);
        }
        schedule_snooze(s);
        n += 1;
    }
    if n == 0 { return Err("Hinweis nicht mehr bekannt".into()); }
    if let Some(w) = app.get_webview_window("snooze") {
        let _ = w.close();
    }
    Ok(n)
}

// Einzelne Aufgabe in "Offene Hinweise" als erledigt ausblenden (nur hier, nicht in SnailTasks).
#[tauri::command]
fn hint_task_done(hint_id: String, task_key: String) {
    let _ = take_tasks(&hint_id, Some(&[task_key]));
}

#[tauri::command]
fn list_hints() -> Vec<OpenHint> {
    let mut l = OPEN.lock().map(|l| l.clone()).unwrap_or_default();
    l.reverse();                                   // neueste zuerst
    l
}

#[tauri::command]
fn hint_action(id: String, action: String) {
    match action.as_str() {
        "snooze" => open_snooze_window(&id),
        "open" if id.contains('|') => {
            let (hint, task) = id.split_once('|').unwrap_or_default();
            if let Some(a) = shown_req(hint).and_then(|r| r.open_app) { let _ = launch_app_task(a, Some(task.to_string())); }
        }
        "open" => {
            let req = shown_req(&id);
            hint_close(&id);
            if let Some(r) = req {
                if let Some(a) = r.open_app.clone() { let _ = launch_app_task(a, single_task_id(&r)); }
            }
        }
        _ => hint_close(&id),
    }
}

#[tauri::command]
fn close_all_hints() {
    if let Ok(mut l) = OPEN.lock() { l.clear(); }
    hints_changed();
}

fn open_hints_window() {
    use tauri::Manager;
    let Some(app) = APP.get() else { return };
    if let Some(w) = app.get_webview_window("hints") {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    if let Ok(w) = tauri::WebviewWindowBuilder::new(app, "hints", tauri::WebviewUrl::App("hints.html".into()))
        .title("Offene Hinweise")
        .inner_size(460.0, 560.0)
        .build()
    {
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn show_hints() { open_hints_window(); }

#[tauri::command]
fn close_snooze(app: tauri::AppHandle) {
    use tauri::Manager;
    if let Some(w) = app.get_webview_window("snooze") {
        let _ = w.close();
    }
}

#[tauri::command]
fn show_toast(req: ToastReq) -> Result<(), String> {
    #[cfg(windows)]
    return show_toast_impl(req);
    #[cfg(not(windows))]
    { let _ = req; Err("nur unter Windows".into()) }
}

// --- Autostart ----------------------------------------------------------------------
#[tauri::command]
fn get_autostart(app: tauri::AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(app: tauri::AppHandle, on: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let a = app.autolaunch();
    if on { a.enable() } else { a.disable() }.map_err(|e| e.to_string())
}

// Standard: beim allerersten Start (Release) "mit Windows starten" einschalten.
fn init_autostart_default(app: &tauri::AppHandle) {
    if cfg!(debug_assertions) {
        return;
    }
    let Some(flag) = snailapps_dir().map(|d| d.join("autostart-initialized")) else { return };
    if flag.exists() {
        return;
    }
    use tauri_plugin_autostart::ManagerExt;
    let _ = app.autolaunch().enable();
    if let Some(parent) = flag.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(flag, "1");
}

#[cfg(windows)]
fn set_app_user_model_id(id: &str) {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    let h = HSTRING::from(id);
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(PCWSTR(h.as_ptr()));
    }
}

fn open_app_window(app: &tauri::AppHandle, id: &str, task: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = load_config()?;
    let base = cfg
        .get("haBaseUrl")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim_end_matches('/')
        .to_string();
    let apps = cfg
        .get("apps")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let app_cfg = apps
        .iter()
        .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(id))
        .ok_or_else(|| format!("app '{}' nicht in apps.json", id))?;
    let name = app_cfg.get("name").and_then(|v| v.as_str()).unwrap_or(id);

    // Ziel-URL: volle URL bevorzugt, sonst Legacy haBaseUrl + path.
    let url = app_cfg
        .get("url")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            app_cfg
                .get("path")
                .and_then(|v| v.as_str())
                .map(|p| format!("{}{}", base, p))
        })
        .ok_or("keine URL konfiguriert")?;
    let mut parsed: tauri::Url = url.parse()?;
    // Aufgabe direkt öffnen: SnailTasks liest ?snailtask=<id> (auch von der HA-Seite
    // um das Ingress-iframe) bzw. sessionStorage – Letzteres übersteht die HA-Anmeldung.
    let task = task.filter(|t| valid_task_id(t));
    if let Some(t) = task {
        parsed.query_pairs_mut().append_pair("snailtask", t);
    }

    let mut builder = tauri::WebviewWindowBuilder::new(
        app,
        format!("app-{}", id),
        tauri::WebviewUrl::External(parsed),
    )
    .title(name)
    .inner_size(1200.0, 820.0)
    // SnailTasks erkennt SnailApps (und diesen PC) am User-Agent.
    .user_agent(&user_agent())
    // HA-Anmeldung übernehmen (siehe AUTH_CAPTURE_JS) – kein Token nötig.
    .initialization_script(AUTH_CAPTURE_JS)
    .on_navigation(|url| {
        if url.host_str() == Some("snailapps.invalid") {
            #[cfg(windows)]
            store_ha_auth(url);
            return false;
        }
        true
    });

    if let Some(t) = task {
        // Nur einmal je Fenster setzen (window.name bleibt über Seitenwechsel erhalten).
        builder = builder.initialization_script(&format!(
            "(function(){{try{{if((window.name||'').indexOf('snailtask-set')>=0)return;\
             sessionStorage.setItem('snailtask','{}');window.name=(window.name||'')+' snailtask-set';}}catch(e){{}}}})();",
            t
        ));
    }

    // Eigenes Fenster-/Taskleisten-Icon je App (Data-URL oder Datei).
    let icon_str = app_cfg
        .get("icon")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let decoded: Option<Vec<u8>> = icon_str.strip_prefix("data:").and_then(|rest| {
        rest.find("base64,")
            .and_then(|idx| base64::engine::general_purpose::STANDARD.decode(&rest[idx + 7..]).ok())
    });
    if let Some(bytes) = &decoded {
        if let Ok(img) = tauri::image::Image::from_bytes(bytes) {
            builder = builder.icon(img)?;
        }
    } else if !icon_str.is_empty() && !icon_str.starts_with("data:") {
        if let Some(dir) = assets_dir() {
            if let Ok(img) = tauri::image::Image::from_path(dir.join(&icon_str)) {
                builder = builder.icon(img)?;
            }
        }
    }

    builder.build()?;
    Ok(())
}

fn show_launcher(app: &tauri::AppHandle) {
    use tauri::Manager;
    if let Some(w) = app.get_webview_window("launcher") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

// Tray-Tooltip und Menü zeigen die Zahl offener Hinweise.
fn update_tray(app: &tauri::AppHandle, n: usize) {
    use tauri::menu::{Menu, MenuItem};
    let Some(tray) = app.tray_by_id("snailapps") else { return };
    let tip = if n == 0 { "SnailApps".to_string() } else { format!("SnailApps – {} offene{} Hinweis{}", n, if n == 1 { "r" } else { "" }, if n == 1 { "" } else { "e" }) };
    let _ = tray.set_tooltip(Some(tip));
    let label = if n == 0 { "Offene Hinweise".to_string() } else { format!("Offene Hinweise ({})", n) };
    if let (Ok(o), Ok(h), Ok(q)) = (
        MenuItem::with_id(app, "open", "SnailApps öffnen", true, None::<&str>),
        MenuItem::with_id(app, "hints", label, true, None::<&str>),
        MenuItem::with_id(app, "quit", "Beenden", true, None::<&str>),
    ) {
        if let Ok(menu) = Menu::with_items(app, &[&o, &h, &q]) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

// Tray: Launcher läuft im Hintergrund weiter (für Windows-Benachrichtigungen).
fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    let open_i = MenuItem::with_id(app, "open", "SnailApps öffnen", true, None::<&str>)?;
    let hints_i = MenuItem::with_id(app, "hints", "Offene Hinweise", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Beenden", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_i, &hints_i, &quit_i])?;
    let mut tray = TrayIconBuilder::with_id("snailapps")
        .tooltip("SnailApps")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_launcher(app),
            "hints" => open_hints_window(),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_launcher(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let app_id: Option<String> = args
        .iter()
        .position(|a| a == "--app")
        .and_then(|i| args.get(i + 1))
        .cloned();
    // "Öffnen" in einer Benachrichtigung: diese Aufgabe direkt zeigen.
    let task_arg: Option<String> = args
        .iter()
        .position(|a| a == "--task")
        .and_then(|i| args.get(i + 1))
        .cloned();

    #[cfg(windows)]
    {
        // Launcher = Bundle-ID (passt zur Startmenü-Verknüpfung des Installers, u. a. für Toasts);
        // jede App eigene ID -> eigene Taskleisten-Gruppe.
        let amid = match &app_id {
            Some(id) => format!("SnailApps.{}", id),
            None => "de.bauschlicher.snailapps".to_string(),
        };
        set_app_user_model_id(&amid);
    }

    let is_launcher = app_id.is_none();
    // Autostart startet mit --minimized: nur Infobereich, kein Fenster.
    let minimized = args.iter().any(|a| a == "--minimized");
    let mut builder = tauri::Builder::default();
    if is_launcher {
        // Nur ein Launcher gleichzeitig (sonst doppelte Toasts); zweiter Start zeigt den ersten.
        builder = builder
            .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| show_launcher(app)))
            .plugin(tauri_plugin_autostart::init(
                tauri_plugin_autostart::MacosLauncher::LaunchAgent,
                Some(vec!["--minimized"]),
            ));
    }
    builder
        .invoke_handler(tauri::generate_handler![
            list_apps, launch_app, save_config, get_device, ha_auth_status, ha_logout,
            ha_access_token, show_toast, notify_log, get_autostart, set_autostart, snooze_items, snooze_selected, hint_task_done, close_snooze, list_hints, hint_action, close_all_hints, show_hints
        ])
        .on_window_event(|window, event| {
            // Launcher schließen = in den Tray verstecken, damit Benachrichtigungen weiterlaufen.
            if window.label() == "launcher" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(move |app| {
            match &app_id {
                Some(id) => {
                    if let Err(e) = open_app_window(app.handle(), id, task_arg.as_deref()) {
                        eprintln!("open_app_window failed: {e}");
                    }
                }
                None => {
                    tauri::WebviewWindowBuilder::new(
                        app,
                        "launcher",
                        tauri::WebviewUrl::App("index.html".into()),
                    )
                    .title("SnailApps")
                    .inner_size(660.0, 680.0)
                    .visible(!minimized)
                    .build()?;
                    build_tray(app)?;
                    init_autostart_default(app.handle());
                    let _ = APP.set(app.handle().clone());
                    restore_snoozes();
                    #[cfg(windows)]
                    watch_suppressed();
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
