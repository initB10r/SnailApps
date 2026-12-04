# Baut die eigene App-Control-Richtlinie aus der Windows-Vorlage SmartAppControl.xml:
#  - gleiche Microsoft-Signaturregeln und Cloud-Reputation (ISG) wie Smart App Control
#  - plus: alles, was mit dem eigenen Zertifikat signiert ist, darf laufen
#  - KEINE Pfadregeln (auch keine Entwicklungsordner)
# Kein Admin noetig. Ergebnis: out\SnailLocal.xml und out\{PolicyID}.cip
param([ValidateSet('Audit','Enforce')][string]$Mode = 'Audit')
. "$PSScriptRoot\_gemeinsam.ps1"

if (-not (Test-Path $CertFile)) { throw 'out\snail-signing.cer fehlt. Zuerst 1-Zertifikat-erstellen.ps1 ausfuehren.' }
Copy-Item $SacTemplate $PolicyXml -Force

# Feste Richtlinien-ID, damit spaetere Laeufe dieselbe Richtlinie ersetzen statt eine zweite anzulegen.
if (Test-Path $PolicyIdFile) { $id = (Get-Content $PolicyIdFile -Raw).Trim() }
else { $id = '{' + [guid]::NewGuid().ToString().ToUpper() + '}'; Set-Content $PolicyIdFile $id -Encoding ascii }

[xml]$x = Get-Content $PolicyXml
$ns = New-Object Xml.XmlNamespaceManager($x.NameTable); $ns.AddNamespace('s', $x.DocumentElement.NamespaceURI)
$x.SiPolicy.PolicyID = $id
$x.SiPolicy.BasePolicyID = $id
# Microsoft: diese Option ist nur fuer Smart App Control und muss fuer eigene Richtlinien raus.
foreach ($r in @($x.SelectNodes("//s:Rules/s:Rule[s:Option='Enabled:Conditional Windows Lockdown Policy']", $ns))) {
    [void]$r.ParentNode.RemoveChild($r)
}
$x.Save($PolicyXml)

Set-CIPolicyIdInfo -FilePath $PolicyXml -PolicyName $PolicyName | Out-Null
# Version muss bei jedem Ersetzen steigen.
Set-CIPolicyVersion -FilePath $PolicyXml -Version ('1.{0}.{1}.{2}' -f (Get-Date -f yyMM), [int](Get-Date -f ddHH), [int](Get-Date -f mmss))

# Eigenes Zertifikat als erlaubter Signierer (nur Benutzermodus, keine Treiber).
Add-SignerRule -FilePath $PolicyXml -CertificatePath $CertFile -User

if ($Mode -eq 'Audit') { Set-RuleOption -FilePath $PolicyXml -Option 3 }          # Enabled:Audit Mode
else                   { Set-RuleOption -FilePath $PolicyXml -Option 3 -Delete }

$cip = Join-Path $Out "$id.cip"
ConvertFrom-CIPolicy -XmlFilePath $PolicyXml -BinaryFilePath $cip | Out-Null

[xml]$check = Get-Content $PolicyXml
Write-Host "Richtlinie gebaut ($Mode): $cip"
Write-Host "Optionen:"; $check.SiPolicy.Rules.Rule.Option | ForEach-Object { "  $_" }
