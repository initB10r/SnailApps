# Erstellt (einmalig) ein eigenes Code-Signing-Zertifikat im Benutzerspeicher.
# Der private Schluessel ist nicht exportierbar und verlaesst diesen PC nicht.
# Kein Admin noetig.
. "$PSScriptRoot\_gemeinsam.ps1"

$cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Where-Object Subject -eq $CertSubject | Select-Object -First 1
if ($cert) {
    Write-Host "Zertifikat existiert bereits: $($cert.Thumbprint) (gueltig bis $($cert.NotAfter.ToShortDateString()))"
} else {
    $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $CertSubject `
        -CertStoreLocation Cert:\CurrentUser\My -KeyAlgorithm RSA -KeyLength 3072 `
        -HashAlgorithm SHA256 -KeyExportPolicy NonExportable -NotAfter (Get-Date).AddYears(10)
    Write-Host "Zertifikat erstellt: $($cert.Thumbprint)"
}

# Nur den oeffentlichen Teil exportieren - den braucht die Richtlinie.
Export-Certificate -Cert $cert -FilePath $CertFile -Force | Out-Null
Write-Host "Oeffentliches Zertifikat: $CertFile"
