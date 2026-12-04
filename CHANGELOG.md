# Changelog

## 0.3.2 – 2026-12-04
- **„Öffnen“ zeigt die Aufgabe:** Bei Hinweisen zu genau einer Aufgabe (Erinnerung, Nachhaken, Rückmeldung, einzelne überfällige Aufgabe) – im Windows-Hinweis wie unter „Offene Hinweise“ – öffnet SnailTasks direkt den Raum und die Aufgabe statt der Raumübersicht. Braucht SnailTasks ab 3.18.1.
- Technisch: App-Start mit `--task <id>`; das Fenster hängt `?snailtask=<id>` an die URL und legt die ID zusätzlich in `sessionStorage` ab (übersteht die HA-Anmeldung).

## 0.3.1 – 2026-10-09
- Jede überfällige Aufgabe bekommt ein eigenes Hinweisfenster („🟠 Titel“ / „Überfällig seit 01.06. · Raum › Bereich“) statt einer Sammelmeldung – höchstens 2 gleichzeitig, die nächste erscheint nach dem Schließen. Öffnen, Erneut erinnern und Schließen gelten damit je Aufgabe.

## 0.3.0 – 2026-10-07
- Hinweise, die Windows sofort still ins Benachrichtigungscenter legt (automatisches „Bitte nicht stören“ bei Vollbild-App, Bildschirm duplizieren, Spiel), werden erneut gezeigt, sobald Windows wieder Banner annimmt (max. 3 Versuche je Hinweis).
- Protokoll vermerkt den Windows-Zustand beim Anzeigen.

## 0.2.9 – 2026-10-07
- Fix: SnailApps leerte das Windows-Benachrichtigungscenter – nicht gesehene Hinweise verschwanden aus Win+N.
- Neu: Hinweis-Protokoll `%APPDATA%\SnailApps\notify.log` (Verbindung, Empfang, Anzeige, Warteschlange, Schließen mit Grund).

## 0.2.8 – 2026-10-06
- Setup fragt, ob SnailApps mit Windows starten soll (Standard: Ja). Bisher ging der Autostart bei jeder Neuinstallation verloren.

## 0.2.7 – 2026-10-06
- Höchstens 2 Hinweisfenster gleichzeitig; weitere warten und erscheinen, sobald eines geschlossen wird (ersetzt den Sammelhinweis).
- „Erneut erinnern …“ mit Auswahl je Aufgabe (Überfällig-Sammelmeldungen); nicht ausgewählte bleiben offen.
- „Offene Hinweise“: je Aufgabe ⏰ erneut erinnern / ✓ abhaken, oben „Erneut erinnern …“ für alle.

## 0.2.6 – 2026-10-06
- Fix: Nach Standby kamen keine Windows-Hinweise mehr (Verbindung hing). Heartbeat, Neuverbinden nach dem Aufwachen und Nachholen verpasster Hinweise (bis 12 h).

## 0.2.5 – 2026-10-05
- Sammelhinweis statt Windows-Warteschlange (in 0.2.7 ersetzt).
- Logos für SnailTravel, SnailScan, SnailMoney.

## 0.2.4 – 2026-09-30
- SVG und WebP als App-Logo; Home-Assistant-Übersicht als App.

## 0.2.3 – 2026-09-29
- Liste „Offene Hinweise“ im Infobereich – nichts geht verloren.

## 0.2.2 – 2026-09-28
- „Erneut erinnern …“ mit Zeitauswahl in allen Hinweisen.

## 0.2.1 – 2026-09-28
- Hinweise bleiben stehen, bis man sie schließt.

## 0.2.0 – 2026-09-27
- Anmeldung ohne Token (HA-Login wird übernommen), automatische PC-Registrierung, Hinweise je Priorität farbig, Autostart.

## 0.1.0 – 2026-09-25
- Tauri-Hülle für HA-Apps (SnailTasks, SnailCart, SnailCam …), Windows-Hinweise für SnailTasks-Erinnerungen, Konfiguration in der App.
