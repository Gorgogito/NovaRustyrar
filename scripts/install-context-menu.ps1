param(
    [Parameter(Mandatory = $false)]
    [string]$ExecutablePath = ""
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($ExecutablePath)) {
    $candidates = @(
        (Join-Path $PSScriptRoot "..\crates\novarustyrar-native\target\release\novarustyrar-desktop.exe"),
        (Join-Path $PSScriptRoot "..\target\release\novarustyrar-desktop.exe"),
        (Join-Path $PSScriptRoot "..\target\debug\novarustyrar-desktop.exe"),
        (Join-Path $PSScriptRoot "..\target\release\novarustyrar.exe"),
        (Join-Path $PSScriptRoot "..\target\debug\novarustyrar.exe")
    )
    foreach ($c in $candidates) {
        if (Test-Path -LiteralPath $c) {
            $ExecutablePath = (Resolve-Path -LiteralPath $c).Path
            break
        }
    }
}

if ([string]::IsNullOrWhiteSpace($ExecutablePath) -or -not (Test-Path -LiteralPath $ExecutablePath)) {
    throw "No se encontró el ejecutable de NovaRustyrar. Compila el proyecto o usa -ExecutablePath."
}

$hkcu = [Microsoft.Win32.Registry]::CurrentUser
$icon = "$ExecutablePath,0"

function Set-ShellCommand([string]$subKey, [string]$label, [string]$cmd) {
    $key = $hkcu.CreateSubKey($subKey, $true)
    $key.SetValue("", $label)
    $key.SetValue("Icon", $icon)
    $key.Dispose()

    $cmdKey = $hkcu.CreateSubKey("$subKey\command", $true)
    $cmdKey.SetValue("", $cmd)
    $cmdKey.Dispose()
}

Set-ShellCommand "Software\Classes\*\shell\NovaRustyrar.Compress" "Comprimir con NovaRustyrar" "`"$ExecutablePath`" create `"%1.zip`" `"%1`""
Set-ShellCommand "Software\Classes\Directory\shell\NovaRustyrar.Compress" "Comprimir con NovaRustyrar" "`"$ExecutablePath`" create `"%1.zip`" `"%1`""

# Register in Windows native "Open with..." dialog for archive extensions
$appKey = $hkcu.CreateSubKey("Software\Classes\Applications\novarustyrar-desktop.exe", $true)
$appKey.SetValue("FriendlyAppName", "NovaRustyrar")
$appKey.Dispose()
$appIcon = $hkcu.CreateSubKey("Software\Classes\Applications\novarustyrar-desktop.exe\DefaultIcon", $true)
$appIcon.SetValue("", $icon)
$appIcon.Dispose()
$appCmd = $hkcu.CreateSubKey("Software\Classes\Applications\novarustyrar-desktop.exe\shell\open\command", $true)
$appCmd.SetValue("", "`"$ExecutablePath`" `"%1`"")
$appCmd.Dispose()
Set-ShellCommand "Software\Classes\Applications\novarustyrar-desktop.exe\shell\NovaRustyrar.ExtractHere" "Extraer aquí (NovaRustyrar)" "`"$ExecutablePath`" extract --here `"%1`""
Set-ShellCommand "Software\Classes\Applications\novarustyrar-desktop.exe\shell\NovaRustyrar.ExtractFolder" "Extraer en una carpeta (NovaRustyrar)" "`"$ExecutablePath`" extract --to-folder `"%1`""
$supKey = $hkcu.CreateSubKey("Software\Classes\Applications\novarustyrar-desktop.exe\SupportedTypes", $true)

foreach ($ext in @(".zip", ".rar", ".7z", ".tar", ".gz", ".tgz", ".zst")) {
    $supKey.SetValue($ext, "")
    Set-ShellCommand "Software\Classes\SystemFileAssociations\$ext\shell\NovaRustyrar.Open" "Abrir con NovaRustyrar" "`"$ExecutablePath`" `"%1`""
    Set-ShellCommand "Software\Classes\SystemFileAssociations\$ext\shell\NovaRustyrar.ExtractHere" "Extraer aquí (NovaRustyrar)" "`"$ExecutablePath`" extract --here `"%1`""
    Set-ShellCommand "Software\Classes\SystemFileAssociations\$ext\shell\NovaRustyrar.ExtractFolder" "Extraer en una carpeta (NovaRustyrar)" "`"$ExecutablePath`" extract --to-folder `"%1`""
}
$supKey.Dispose()

Write-Host "Se registró el menú contextual de NovaRustyrar para tu usuario con $ExecutablePath"
