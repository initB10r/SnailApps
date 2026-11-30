; SnailApps – Installer-Hooks (Tauri NSIS)
;
; Beim (Neu-)Installieren entfernt das Tauri-Setup den Autostart-Eintrag der alten
; Version. Darum hier nachfragen und den Eintrag passend setzen – Standard: Ja.
; Stille Installation (/S): Ja.

!define SNAIL_RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define SNAIL_APPROVED_KEY "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"

!macro NSIS_HOOK_POSTINSTALL
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON1 \
    "SnailApps beim Windows-Start automatisch starten?$\r$\n$\r$\nEmpfohlen – nur dann kommen SnailTasks-Erinnerungen als Windows-Hinweis. SnailApps startet dabei unsichtbar im Infobereich.$\r$\n$\r$\n(Später änderbar im SnailApps-Fenster unter „Autostart“.)" \
    /SD IDYES IDNO snail_autostart_off
    WriteRegStr HKCU "${SNAIL_RUN_KEY}" "${PRODUCTNAME}" '"$INSTDIR\${MAINBINARYNAME}.exe" --minimized'
    ; im Task-Manager als "aktiviert" markieren (wie die App selbst es tut)
    WriteRegBin HKCU "${SNAIL_APPROVED_KEY}" "${PRODUCTNAME}" 020000000000000000000000
    Goto snail_autostart_done
  snail_autostart_off:
    DeleteRegValue HKCU "${SNAIL_RUN_KEY}" "${PRODUCTNAME}"
  snail_autostart_done:
  ; Die App soll diese Entscheidung beim ersten Start nicht überschreiben.
  CreateDirectory "$APPDATA\SnailApps"
  FileOpen $0 "$APPDATA\SnailApps\autostart-initialized" w
  FileWrite $0 "1"
  FileClose $0
!macroend
