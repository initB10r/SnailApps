# Gemeinsame Einstellungen fuer die App-Control-Skripte. Wird per Dot-Sourcing geladen.
$ErrorActionPreference = 'Stop'

$Script:Out          = Join-Path $PSScriptRoot 'out'
$Script:CertSubject  = 'CN=Snail Local Code Signing'
$Script:CertFile     = Join-Path $Out 'snail-signing.cer'
$Script:PolicyName   = 'SnailLocal (Smart-App-Control-Vorlage + eigene Signatur)'
$Script:PolicyIdFile = Join-Path $Out 'policy-id.txt'
$Script:PolicyXml    = Join-Path $Out 'SnailLocal.xml'
$Script:SacTemplate  = Join-Path $env:windir 'schemas\CodeIntegrity\ExamplePolicies\SmartAppControl.xml'

New-Item -ItemType Directory -Force $Out | Out-Null

function Get-SnailCert {
    $c = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
         Where-Object Subject -eq $CertSubject |
         Sort-Object NotAfter -Descending | Select-Object -First 1
    if (-not $c) { throw "Kein Signierzertifikat '$CertSubject' gefunden. Zuerst 1-Zertifikat-erstellen.ps1 ausfuehren." }
    $c
}

function Get-SignTool {
    $st = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue |
          Sort-Object FullName -Descending | Select-Object -First 1
    if (-not $st) { throw 'signtool.exe nicht gefunden (Windows SDK installieren).' }
    $st.FullName
}

function Assert-Admin {
    $p = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
    if (-not $p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw 'Bitte PowerShell "Als Administrator ausfuehren".'
    }
}

function Get-SacState {
    try { (Get-MpComputerStatus).SmartAppControlState } catch { 'unbekannt' }
}
