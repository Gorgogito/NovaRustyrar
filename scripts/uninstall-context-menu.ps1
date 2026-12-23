$ErrorActionPreference = "Stop"

$hkcu = [Microsoft.Win32.Registry]::CurrentUser
$subKeys = @(
    "Software\Classes\*\shell\NovaRustyrar.Compress",
    "Software\Classes\Directory\shell\NovaRustyrar.Compress",
    "Software\Classes\Applications\novarustyrar-desktop.exe"
)

foreach ($ext in @(".zip", ".rar", ".7z", ".tar", ".gz", ".tgz", ".zst")) {
    $subKeys += "Software\Classes\SystemFileAssociations\$ext\shell\NovaRustyrar.Open"
    $subKeys += "Software\Classes\SystemFileAssociations\$ext\shell\NovaRustyrar.ExtractHere"
    $subKeys += "Software\Classes\SystemFileAssociations\$ext\shell\NovaRustyrar.ExtractFolder"
}

foreach ($k in $subKeys) {
    $hkcu.DeleteSubKeyTree($k, $false)
}

Write-Host "Se quitó el menú contextual de NovaRustyrar de tu usuario."
