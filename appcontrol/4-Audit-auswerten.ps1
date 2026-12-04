# Zeigt, welche Dateien die eigene Richtlinie blockieren WUERDE (Audit, Ereignis 3076)
# bzw. blockiert HAT (Enforce, Ereignis 3077). Kein Admin noetig.
param([int]$Tage = 14)
. "$PSScriptRoot\_gemeinsam.ps1"

$id = if (Test-Path $PolicyIdFile) { (Get-Content $PolicyIdFile -Raw).Trim() } else { $null }

$events = Get-WinEvent -FilterHashtable @{
    LogName = 'Microsoft-Windows-CodeIntegrity/Operational'; Id = 3076, 3077; StartTime = (Get-Date).AddDays(-$Tage)
} -ErrorAction SilentlyContinue

$rows = foreach ($e in $events) {
    $d = @{}; ([xml]$e.ToXml()).Event.EventData.Data | ForEach-Object { $d[$_.Name] = $_.InnerText }
    # Nur Ereignisse der eigenen Richtlinie (die von Smart App Control selbst ausblenden).
    if ($id -and $d['PolicyGUID'] -and ($d['PolicyGUID'] -notmatch [regex]::Escape($id.Trim('{}')))) { continue }
    [pscustomobject]@{
        Art   = if ($e.Id -eq 3076) { 'wuerde blockieren' } else { 'BLOCKIERT' }
        Datei = $d['File Name']
        Prozess = $d['Process Name']
    }
}

if (-not $rows) { Write-Host "Keine Treffer der eigenen Richtlinie in den letzten $Tage Tagen."; return }
$rows | Group-Object Art, Datei | Sort-Object Count -Descending |
    Select-Object Count, @{n='Art';e={$_.Group[0].Art}}, @{n='Datei';e={$_.Group[0].Datei}}, @{n='Gestartet von';e={$_.Group[0].Prozess}} |
    Format-Table -AutoSize -Wrap
Write-Host "Eigene Programme in dieser Liste mit Signieren.ps1 signieren. Bei fremden Programmen: melden, dann entscheiden wir."
