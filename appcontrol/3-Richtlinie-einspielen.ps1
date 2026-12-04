# Spielt die Richtlinie ein oder entfernt sie wieder. ALS ADMINISTRATOR ausfuehren.
#   -Mode Audit    nur protokollieren (Smart App Control darf dabei noch an sein)
#   -Mode Enforce  scharf schalten (Smart App Control muss vorher AUS sein)
#   -Remove        Richtlinie entfernen
param([ValidateSet('Audit','Enforce')][string]$Mode = 'Audit', [switch]$Remove)
. "$PSScriptRoot\_gemeinsam.ps1"
Assert-Admin

if ($Remove) {
    if (-not (Test-Path $PolicyIdFile)) { throw 'Keine Richtlinien-ID gefunden (out\policy-id.txt).' }
    $id = (Get-Content $PolicyIdFile -Raw).Trim()
    CiTool.exe --remove-policy $id
    Write-Host "Richtlinie $id entfernt. Smart App Control bei Bedarf in Windows-Sicherheit wieder einschalten."
    return
}

$sac = Get-SacState
if ($Mode -eq 'Enforce' -and $sac -ne 'Off') {
    throw "Smart App Control ist '$sac'. Zuerst in Windows-Sicherheit ausschalten - sonst muss jede Datei beide Richtlinien bestehen."
}

& "$PSScriptRoot\2-Richtlinie-bauen.ps1" -Mode $Mode
$id = (Get-Content $PolicyIdFile -Raw).Trim()
CiTool.exe --update-policy (Join-Path $Out "$id.cip")
Write-Host ""
Write-Host "Eingespielt ($Mode). Pruefen mit:  CiTool.exe --list-policies"
if ($Mode -eq 'Audit') { Write-Host "Jetzt ein paar Tage normal arbeiten, dann 4-Audit-auswerten.ps1 ausfuehren." }
