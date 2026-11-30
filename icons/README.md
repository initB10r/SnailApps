# Icons

Pro App ein quadratisches PNG (empfohlen 256×256), benannt nach der `id` aus
`apps.json`:

- `snailtasks.png`
- `frigate.png`
- `snailcart.png`

Diese Icons erscheinen im Fenster und (über die eigene AppUserModelID je App)
in der Windows-Taskleiste.

Zusätzlich braucht der Tauri-Build ein App-Icon `icon.png` (für den Launcher/
Installer). Aus einer 512×512-PNG-Vorlage erzeugt die Tauri-CLI alle Formate:

```powershell
npm run tauri icon path\zur\vorlage.png
```

> Die PNGs sind Binärdateien und liegen (noch) nicht im Repo — bitte hier ablegen.
> Für SnailTasks/SnailCart kannst du die vorhandenen `logo.png`/`icon.png` aus den
> jeweiligen Add-on-Repos verwenden.
