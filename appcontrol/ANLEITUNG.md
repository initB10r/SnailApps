# Eigene App-Control-Richtlinie statt Smart App Control

**Ziel:** Eigene Programme (SnailApps, snailHome) laufen, und der PC ist trotzdem
fast so gut geschützt wie mit Smart App Control.

**Warum:** Smart App Control (SAC) blockiert unsignierte Programme
(„Eine Anwendungssteuerungsrichtlinie hat diese Datei blockiert“, os error 4551)
und kennt keine Ausnahmen. Ein öffentliches Code-Signing-Zertifikat gibt es für
Privatpersonen in Deutschland nicht kostenlos. Azure Artifact Signing ist nur für
Firmen oder Privatpersonen in den USA/Kanada, SignPath hat das Projekt im
Dezember 2026 abgelehnt.

**Lösung:** SAC aus. Stattdessen eine eigene „App Control for Business“-Richtlinie,
gebaut aus Microsofts Vorlage `SmartAppControl.xml` (gleiche Microsoft-Signaturen
und Cloud-Reputation wie SAC). Zusätzlich vertraut sie genau einem eigenen,
lokal erzeugten Zertifikat. Pfadregeln gibt es **keine**, auch nicht für
Entwicklungsordner: Lokale Builds bleiben blockiert, gebaut wird über GitHub Actions.

## Dateien

| Datei | Zweck | Admin? |
|---|---|---|
| `1-Zertifikat-erstellen.ps1` | eigenes Code-Signing-Zertifikat erzeugen (Schlüssel nicht exportierbar) | nein |
| `Signieren.ps1` | eigene exe-Dateien signieren, auch während sie laufen | nein |
| `2-Richtlinie-bauen.ps1` | Richtlinie bauen (wird von Skript 3 aufgerufen) | nein |
| `3-Richtlinie-einspielen.ps1` | `-Mode Audit`, `-Mode Enforce` oder `-Remove` | **ja** |
| `4-Audit-auswerten.ps1` | zeigt, was die Richtlinie blockiert (hat/würde) | nein |
| `out\` | erzeugt: `snail-signing.cer`, `policy-id.txt`, Richtlinie. Von Git ignoriert. | – |

Alle Skripte laufen mit Windows PowerShell 5.1. Aufruf aus diesem Ordner:

```powershell
powershell -ExecutionPolicy Bypass -File .\<Skript>.ps1
```

Für Skripte, die Admin brauchen, aus einer normalen PowerShell heraus (Windows fragt per UAC nach):

```powershell
Start-Process powershell -Verb RunAs -ArgumentList '-NoExit','-ExecutionPolicy','Bypass','-File','D:\Projekte\snailApps\appcontrol\3-Richtlinie-einspielen.ps1','-Mode','Audit'
```

## Stand auf diesem PC

| Schritt | Status |
|---|---|
| Zertifikat `CN=Snail Local Code Signing` erstellt | ✅ 04.12.2026, Fingerabdruck `8C379CDCD29C3763CDA6EB61FDFB2081AF899F07`, gültig 10 Jahre |
| `D:\Tools\snailHome.exe` signiert | ✅ 04.12.2026 |
| `%LOCALAPPDATA%\SnailApps\snailapps.exe` + `uninstall.exe` signiert (SnailApps 0.3.2) | ✅ 04.12.2026 |
| Smart App Control | ⚠️ **aus** (seit 04.12.2026). Im Moment ist **gar keine** App-Kontrolle aktiv. |
| Richtlinie im Audit-Modus | ✅ seit 04.12.2026 13:21, ID `{5A198BC7-B6E5-427B-9091-569100ACAC64}` |
| Audit ausgewertet | ⬜ offen: nach einigen Tagen `4-Audit-auswerten.ps1` |
| Richtlinie scharf | ⬜ offen: `3-Richtlinie-einspielen.ps1 -Mode Enforce` als Admin |

Die Originale liegen als `*.unsigniert.bak` neben den signierten Dateien. Sie
können gelöscht werden, sobald alles im Enforce-Modus läuft.

---

## Neuinstallation des PCs: Checkliste

Das Zertifikat ist absichtlich **nicht exportierbar** und geht bei einer
Neuinstallation verloren. Das ist kein Problem: Es wird einfach ein neues erzeugt,
und alles wird neu signiert. Die Reihenfolge ist wichtig, weil SAC auf einem
frischen Windows meist an ist und signierte eigene Programme trotzdem blockiert.

1. **Voraussetzungen installieren**
   - Windows SDK (enthält `signtool.exe`):
     ```powershell
     winget install --id Microsoft.WindowsSDK.10.0.26100 -e
     ```
   - Dieses Repository wiederherstellen (Ordner `appcontrol\` mit den Skripten),
     z. B. von GitHub oder aus der Datensicherung von `D:\Projekte\snailApps`.
     Ein alter `appcontrol\out\`-Ordner wird nicht gebraucht. Am besten löschen,
     damit eine frische Richtlinien-ID entsteht.

2. **Zertifikat erzeugen**
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\1-Zertifikat-erstellen.ps1
   ```

3. **Smart App Control ausschalten**
   Windows-Sicherheit → App- & Browsersteuerung → Einstellungen für intelligente
   App-Steuerung → **Aus**.

4. **Richtlinie scharf schalten** (PowerShell **als Administrator**, im Ordner `appcontrol`):
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\3-Richtlinie-einspielen.ps1 -Mode Enforce
   ```
   Kontrolle: `CiTool.exe --list-policies` zeigt „SnailLocal …“ als aktiv.
   Wer vorsichtig sein will, nimmt erst `-Mode Audit`, arbeitet ein paar Tage und
   prüft mit `4-Audit-auswerten.ps1`.

5. **SnailApps installieren**
   - Installer laden: <https://github.com/initB10r/SnailApps/releases> und nach
     `D:\Projekte\snailApps\builds\` legen (von Git ignoriert)
   - Installer signieren, dann ausführen:
     ```powershell
     powershell -ExecutionPolicy Bypass -File .\Signieren.ps1 D:\Projekte\snailApps\builds\SnailApps_<Version>_x64-setup.exe
     ```
   - Nach der Installation die installierten Dateien signieren:
     ```powershell
     powershell -ExecutionPolicy Bypass -File .\Signieren.ps1 -SnailAppsInstallation
     ```
   - Eigene Home-Assistant-Adresse im Launcher unter **Bearbeiten** eintragen
     (die Vorlage `apps.local.json` im Repo-Ordner enthält die alten Werte).

6. **snailHome wiederherstellen** (keine Installation, nur die exe):
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\Signieren.ps1 D:\Tools\snailHome.exe
   ```

7. **Ergänzender Windows-Schutz** (Windows-Sicherheit):
   - Zuverlässigkeitsbasierter Schutz → potenziell unerwünschte Apps blockieren → Apps + Downloads
   - Optional: Ransomware-Schutz → Überwachter Ordnerzugriff

## Nach Updates und Neubauten

Jede neue Version einer eigenen exe muss signiert werden, sonst blockiert die
Richtlinie sie.
- **SnailApps-Update**: neuen Installer signieren, installieren, dann `Signieren.ps1 -SnailAppsInstallation`.
- **snailHome neu gebaut**: `Signieren.ps1 <Pfad>\snailHome.exe`.
- Laufende Programme müssen dafür nicht beendet werden. Der nächste Start nutzt
  die signierte Datei.

## Wenn etwas blockiert wird

1. `4-Audit-auswerten.ps1` zeigt die blockierten Dateien.
2. Eigenes Programm → signieren.
3. Fremdes Programm aus vertrauenswürdiger Quelle → am besten beim Hersteller
   eine signierte Version holen. Ausnahmen für fremde Dateien bewusst
   **nicht** in die Richtlinie aufnehmen.
4. Nach großen Windows-Updates werden Microsoft-Programme blockiert →
   `3-Richtlinie-einspielen.ps1 -Mode Enforce` erneut ausführen (baut aus der aktuellen Vorlage neu).

## Woran sehe ich, dass die Richtlinie aktiv ist?

- `CiTool.exe --list-policies` (als Admin) zeigt den Eintrag „SnailLocal …“ mit „Is Currently Enforced: true“.
- Ereignisanzeige → Anwendungs- und Dienstprotokolle → Microsoft → Windows → CodeIntegrity → Operational:
  - 3099 bedeutet, dass die Richtlinie geladen wurde.
  - 3076 bedeutet „würde blockieren“ (Audit).
  - 3077 bedeutet „blockiert“ (Enforce).
- Die App Windows-Sicherheit zeigt die eigene Richtlinie **nicht** an. Dort steht bei Smart App Control weiter „Aus“.

## Rückweg

PowerShell als Administrator:
```powershell
powershell -ExecutionPolicy Bypass -File .\3-Richtlinie-einspielen.ps1 -Remove
```
Danach SAC in Windows-Sicherheit wieder einschalten. Das geht seit dem
April-2026-Update ohne Neuinstallation. Achtung: Mit SAC laufen die eigenen,
selbst signierten Programme dann wieder nicht.

## Gut zu wissen

- `Get-AuthenticodeSignature` meldet für die eigenen Dateien „UnknownError/NotTrusted“.
  Das ist normal: Das Zertifikat liegt absichtlich nicht im Windows-Stammspeicher.
  Nur die Richtlinie vertraut ihm.
- Restrisiko: Schadsoftware, die bereits als dein Benutzer läuft, könnte den
  Schlüssel zum Signieren benutzen. Aus dem Netz geladene Programme werden
  dagegen weiter wie bei SAC geprüft.
- Ein signierter NSIS-Installer erzeugt ein `uninstall.exe` mit einem kaputten
  Signatur-Verweis. `Signieren.ps1` repariert das automatisch vor dem Signieren.
- Die Richtlinie aktualisiert sich nicht selbst (siehe „Wenn etwas blockiert wird“, Punkt 4).
- Beim SnailApps-Installer (NSIS) ist noch offen, ob seine entpackten Hilfs-DLLs
  in `%TEMP%` durchgelassen werden. Der Audit-Modus zeigt es.
