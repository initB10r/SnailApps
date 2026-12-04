# SnailApps

Windows-App (Tauri v2), die Home-Assistant-Seiten und beliebige Webseiten als
eigenständige Apps öffnet: jede in einem eigenen Fenster mit **eigenem Icon in der
Taskleiste**. Dazu kommen Windows-Benachrichtigungen für SnailTasks-Erinnerungen.

## Download

Fertige Installer gibt es unter [Releases](https://github.com/initB10r/SnailApps/releases).
Sie werden von GitHub Actions gebaut (`.github/workflows/build.yml`). Nach dem
Installieren stehen in `apps.json` Platzhalter-Adressen (`homeassistant.local`);
die eigene HA-Adresse trägst du im Launcher unter **Bearbeiten** ein.

### Signierte Builds (Smart App Control)

Ist unter Windows 11 die **intelligente App-Steuerung** aktiv, startet nur eine
signierte `snailapps.exe` („Eine Anwendungssteuerungsrichtlinie hat diese Datei
blockiert“, os error 4551). Der Workflow signiert über
[SignPath](https://signpath.org) (siehe [Code signing policy](#code-signing-policy)), sobald im Repo Folgendes eingetragen ist:

- Variable `SIGNPATH_ORGANIZATION_ID`, Secret `SIGNPATH_API_TOKEN`
- optional: `SIGNPATH_PROJECT_SLUG` (Standard `SnailApps`), `SIGNPATH_POLICY_SLUG`
  (`release-signing`), `SIGNPATH_EXE_CONFIG` (`exe`), `SIGNPATH_SETUP_CONFIG` (`installer`)

Ohne diese Einträge entsteht ein unsignierter Build.

## Bauen (Release + Installer)

### Einmalig: Voraussetzungen installieren

| Werkzeug | Zweck | Installation |
|---|---|---|
| Node.js | Tauri-CLI | https://nodejs.org |
| Rust (rustup) | Rust-Compiler | `winget install Rustlang.Rustup` |
| Visual Studio C++ Build Tools | Linker (`link.exe`) | siehe unten |
| WebView2 Runtime | Browser-Engine | bei Windows 11 vorinstalliert |

```powershell
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools `
  --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Die Build Tools laden mehrere GB herunter. Bestätige die UAC-Abfrage mit „Ja“.
Danach ein neues Terminal öffnen, damit `cargo` im PATH liegt.

### Bauen

```powershell
cd D:\Projekte\snailApps
npm install          # nur beim ersten Mal bzw. nach Änderungen an package.json
npm run tauri build
```

Beim ersten Build übersetzt Rust alle Abhängigkeiten, das dauert einige Minuten.
Danach geht es schneller.

### Hier liegt der Installer

```
D:\Projekte\snailApps\src-tauri\target\release\bundle\nsis\SnailApps_<version>_x64-setup.exe
```

Die fertige Exe (ohne Installer) liegt unter
`src-tauri\target\release\snailapps.exe`.

### Installieren

1. Den laufenden SnailApps beenden: Rechtsklick aufs Tray-Icon → **Beenden**.
2. `SnailApps_<version>_x64-setup.exe` ausführen. Die Installation läuft nur für
   deinen Benutzer, Admin-Rechte sind nicht nötig. Ein Update installiert einfach
   über die alte Version.
3. SnailApps über das **Startmenü** starten und bei Bedarf an die Taskleiste anheften.

Die Einstellungen (Apps, PC-Kennung) liegen außerhalb der Installation und bleiben
bei Updates erhalten, siehe [Konfiguration](#konfiguration).

### Version erhöhen

Vor einem neuen Release die Versionsnummer an drei Stellen gleich setzen:

- `src-tauri/tauri.conf.json` → `"version"` (bestimmt den Namen des Installers)
- `src-tauri/Cargo.toml` → `version`
- `package.json` → `"version"`

## Entwickeln

Schneller Test ohne Installer (Debug-Build):

```powershell
cd D:\Projekte\snailApps\src-tauri
cargo build
.\target\debug\snailapps.exe
```

Die Oberfläche (`src/`) wird beim Kompilieren in die Exe eingebettet. Nach
Änderungen an HTML/JS/CSS deshalb neu bauen.

Im Debug-Build zeigt Windows als Absender der Benachrichtigungen möglicherweise
„Windows PowerShell“. Erst die installierte Version erscheint als „SnailApps“,
denn Windows ordnet die Meldungen über die Startmenü-Verknüpfung zu.

## Wie es funktioniert

Eine einzige Exe mit zwei Modi:

- **Launcher** (`snailapps.exe`): Liste der Apps und Konfiguration. Läuft im Tray
  weiter, wenn das Fenster geschlossen wird, damit Benachrichtigungen ankommen. Es
  läuft immer nur ein Launcher; ein zweiter Start holt den ersten nach vorne.
- **App** (`snailapps.exe --app <id>`): eigener Prozess mit eigener
  `AppUserModelID` (`SnailApps.<id>`). Deshalb gruppiert Windows jede App getrennt
  in der Taskleiste, jede mit ihrem eigenen Icon.

Der Login in Home Assistant passiert einmal im App-Fenster, die Sitzung bleibt
erhalten.

> **Hinweis zu Home Assistant:** Ingress-Pfade wie `/hassio/ingress/<slug>` liefern
> beim direkten Aufruf immer 404. Als URL deshalb eine normale HA-Seite verwenden,
> zum Beispiel ein eigenes Dashboard, das die App anzeigt (`/snailtasks-app`).

## Konfiguration

Apps werden im Launcher unter **Bearbeiten** gepflegt: Titel, URL und Logo. Als Logo gehen
PNG, JPG, WebP und SVG; das Bild wird beim Hochladen in ein 256×256-PNG umgerechnet, damit es
auch als Taskleisten- und Fenstersymbol funktioniert.

Mitgeliefert (und bei bestehenden Installationen einmalig ergänzt): **Home Assistant** – öffnet
die HA-Übersicht (`<haBaseUrl>/`), Symbol `icons/homeassistant.png`. Wer die App löscht, bekommt
sie nicht wieder. Gespeichert wird in:

```
%APPDATA%\SnailApps\apps.json
```

Beim allerersten Start wird diese Datei aus der mitgelieferten `apps.json`
angelegt. Mitgelieferte Icons liegen in `icons/`.

## Windows-Benachrichtigungen

SnailTasks setzt für jede Nachricht in Home Assistant den Sensor
`sensor.snailtasks_reminder_<benutzer-id>`. SnailApps lauscht per HA-WebSocket
darauf und zeigt einen Windows-Hinweis.

**Einrichten – ohne Token:**

1. SnailApps starten, eine App öffnen (z. B. SnailTasks) und bei Home Assistant
   anmelden, dabei **„Angemeldet bleiben“** anhaken.
2. SnailApps übernimmt diese Anmeldung (Refresh-Token aus der HA-Oberfläche) und
   speichert sie in der **Windows-Anmeldeinformationsverwaltung** (Eintrag
   „SnailApps“). Der Launcher holt sich damit kurzlebige Zugriffstokens.
3. Beim Öffnen von SnailTasks in SnailApps trägt sich der PC automatisch beim
   angemeldeten HA-Benutzer ein (Erkennung über den User-Agent
   `SnailApps/<version> (<pc-id>; <pc-name>)`). Mehrere PCs je Benutzer sind möglich;
   die PC-Kennung liegt in `%APPDATA%\SnailApps\device.json`.

Im Launcher unter **Bearbeiten → Windows-Benachrichtigungen** stehen Anmeldestatus,
dieser PC, **Mit Windows starten** und eine **Vorschau** der Hinweise. Ein
langlebiges HA-Token lässt sich unter „Erweitert“ weiterhin eintragen (optional).

**Darstellung:** Standardmäßig bleibt jeder Hinweis stehen, bis du ihn schließt (wie bei
Chrome), mit den Knöpfen „Öffnen“ (öffnet SnailTasks direkt bei der Aufgabe), **„Erneut erinnern …“** und
„Schließen“. „Erneut erinnern …“ öffnet ein kleines Fenster mit 5/10/15/30/45 Min.,
1/1,5/2/3/4 Std., „Heute 18:00“ (bis 17 Uhr) und „Morgen 8:00“; die Wiedervorlage liegt in
`%APPDATA%\SnailApps\snoozes.json` und übersteht Neustarts. (Windows erlaubt in einem Hinweis
nur 5 Auswahlwerte, daher das eigene Fenster.) Abschaltbar im
Launcher: „Hinweise bleiben stehen, bis ich sie schließe“.

**Sammelhinweis:** Windows hält neue „stehende“ Hinweise zurück, solange ältere unerledigt im
Benachrichtigungscenter liegen – auch wenn auf dem Bildschirm keiner zu sehen ist. Ist beim
Eintreffen eines neuen Hinweises schon etwas offen, räumt SnailApps seine älteren Hinweise aus
dem Benachrichtigungscenter und zeigt **einen** Sammelhinweis („🔔 3 offene Hinweise“, der
neueste darin, „+2 weitere“) mit „Alle anzeigen“, „Erneut erinnern …“ und „Alle erledigt“.

**Offene Hinweise:** Windows zeigt nur wenige stehende Hinweise gleichzeitig an und schiebt
ältere ins Benachrichtigungscenter. Damit nichts verloren geht, führt SnailApps eine eigene
Liste: Jeder Hinweis bleibt darin, bis du ihn schließt (X oder „Schließen“), öffnest, erledigst
oder wiedervorlegst. Aufruf über das Symbol im Infobereich → „Offene Hinweise (N)“ (Anzahl
auch im Tooltip) oder unten im Launcher. Je Eintrag: Öffnen · Erneut erinnern … · Erledigt;
dazu „Alle schließen“.

| Priorität | Symbol | Ton |
|---|---|---|
| hoch | rot | ja |
| mittel | orange | ja |
| niedrig | grün | ja |
| keine | grau | leise |

Pushover-Stufe der Nachricht: *Leise* → ohne Ton; *Notfall* → Signalton in Schleife.

**Autostart:** Beim ersten Start der installierten Version wird „Mit Windows
starten“ eingeschaltet. SnailApps startet dann ohne Fenster im Infobereich.

## Logo und Icons

- `icons/snailapps-logo.png`: Logo des Launchers (App-Raster mit Schnecke).
- `icons/<app>.png`: mitgelieferte App-Logos (inkl. `homeassistant.png`, eigenes Haus-Symbol).
- `icons/prio-<priorität>.png`: Symbole der Windows-Hinweise (SnailTasks-Logo mit Farbpunkt).

Nach einer Änderung am Launcher-Logo die Programm-Icons neu erzeugen und dann neu
bauen:

```powershell
npx tauri icon icons/snailapps-logo.png
```

## Fehlerbehebung

| Problem | Lösung |
|---|---|
| `cargo` wird nicht gefunden | Neues Terminal öffnen oder `%USERPROFILE%\.cargo\bin` zum PATH hinzufügen. |
| Build meldet fehlenden Linker (`link.exe`) | VS C++ Build Tools installieren (siehe oben). |
| App zeigt 404 | Keinen Ingress-Pfad verwenden, sondern eine normale HA-Seite. |
| Keine Windows-Meldung | Statuszeile im Launcher prüfen; SnailApps muss im Infobereich laufen. Steht dort „warte auf HA-Anmeldung“: eine App öffnen und bei HA mit „Angemeldet bleiben“ anmelden. |
| PC fehlt in SnailTasks | SnailTasks einmal in SnailApps öffnen (nicht im Browser). |
| Nach Neuinstallation startet der alte Launcher | Alten SnailApps über das Tray-Icon beenden, dann neu starten. |
| „Start fehlgeschlagen … Anwendungssteuerungsrichtlinie“ (os error 4551) | Smart App Control blockiert die unsignierte exe – signierten Build aus den Releases verwenden (siehe oben). Lokale Builds sind dann ebenfalls blockiert. |

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/),
certificate by [SignPath Foundation](https://signpath.org/).

- Committers and reviewers: [initB10r](https://github.com/initB10r)
- Approvers: [initB10r](https://github.com/initB10r)

Signiert werden ausschließlich Builds, die GitHub Actions aus diesem Repository
erzeugt (`.github/workflows/build.yml`); jede Signierung wird manuell freigegeben.

### Privacy policy

This program will not transfer any information to other networked systems
unless specifically requested by the user or the person installing or
operating it. SnailApps verbindet sich nur mit der Home-Assistant-Instanz und
den Seiten, die der Benutzer selbst eingetragen hat.

### Deinstallation

Über Windows-Einstellungen → Apps → Installierte Apps → SnailApps → Deinstallieren.

## Lizenz

[MIT](LICENSE)
