# Signiert eigene Programme mit dem eigenen Zertifikat. Kein Admin noetig.
#   .\Signieren.ps1 D:\Tools\snailHome.exe
#   .\Signieren.ps1 -SnailAppsInstallation      (signiert die installierte snailapps.exe + uninstall.exe)
# Nach jedem Neubau bzw. Update muss neu signiert werden. Laufende Programme muessen
# nicht beendet werden (das Original bleibt als *.unsigniert.bak daneben liegen).
param([string[]]$Dateien = @(), [switch]$SnailAppsInstallation)
. "$PSScriptRoot\_gemeinsam.ps1"

if ($SnailAppsInstallation) {
    $dir = Join-Path $env:LOCALAPPDATA 'SnailApps'
    $Dateien += @((Join-Path $dir 'snailapps.exe'), (Join-Path $dir 'uninstall.exe'))
}
if (-not $Dateien) { throw 'Keine Datei angegeben.' }

# Ein NSIS-Installer baut sein uninstall.exe aus dem eigenen PE-Kopf. Ist der Installer
# signiert, erbt uninstall.exe einen Signatur-Verweis, der hinter das Dateiende zeigt.
# signtool lehnt solche Dateien ab (0x800700C1). Der veraltete Verweis wird hier geloescht.
function Clear-StaleCertEntry([string]$Path) {
    $b = [IO.File]::ReadAllBytes($Path)
    $pe = [BitConverter]::ToInt32($b, 0x3c)
    $magic = [BitConverter]::ToUInt16($b, $pe + 24)
    $sec = $pe + 24 + $(if ($magic -eq 0x20b) { 112 } else { 96 }) + 4 * 8
    $off = [BitConverter]::ToUInt32($b, $sec); $len = [BitConverter]::ToUInt32($b, $sec + 4)
    if ($off -ne 0 -and ($off + $len) -gt $b.Length) {
        for ($i = 0; $i -lt 8; $i++) { $b[$sec + $i] = 0 }
        [IO.File]::WriteAllBytes($Path, $b)
        Write-Host "Veralteten Signatur-Verweis entfernt: $Path"
    }
}

$cert = Get-SnailCert
$signtool = Get-SignTool

foreach ($f in $Dateien) {
    if (-not (Test-Path $f)) { Write-Warning "Nicht gefunden: $f"; continue }
    $f = (Resolve-Path $f).Path
    $sig = Get-AuthenticodeSignature $f
    if ($sig.SignerCertificate -and $sig.SignerCertificate.Thumbprint -eq $cert.Thumbprint) {
        Write-Host "Bereits signiert: $f"; continue
    }
    # Eine laufende exe ist gesperrt, darf aber umbenannt werden. Deshalb: Kopie signieren,
    # Original nach *.unsigniert.bak umbenennen, signierte Kopie an seine Stelle legen.
    # Das laufende Programm laeuft unveraendert weiter; der naechste Start nutzt die signierte Datei.
    $tmp = [IO.Path]::ChangeExtension($f, '.signiert' + [IO.Path]::GetExtension($f))
    $bak = "$f.unsigniert.bak"
    Copy-Item $f $tmp -Force
    Clear-StaleCertEntry $tmp
    # Kein Zeitstempel-Server: alles bleibt lokal.
    & $signtool sign /sha1 $cert.Thumbprint /s My /fd SHA256 $tmp | Out-Null
    if ($LASTEXITCODE -ne 0) { Remove-Item $tmp -Force; Write-Warning "Signieren fehlgeschlagen: $f"; continue }
    Remove-Item $bak -Force -ErrorAction SilentlyContinue
    Rename-Item $f (Split-Path $bak -Leaf)
    Rename-Item $tmp (Split-Path $f -Leaf)
    $sig = Get-AuthenticodeSignature $f
    # 'UnknownError'/'NotTrusted' ist hier normal: das Zertifikat ist absichtlich nicht im
    # Windows-Stammspeicher. Die App-Control-Richtlinie vertraut ihm trotzdem.
    Write-Host ("OK  {0}  (Signierer: {1})" -f $f, $sig.SignerCertificate.Subject)
}
