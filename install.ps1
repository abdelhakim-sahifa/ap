$ErrorActionPreference = "Stop"

$repository = "abdelhakim-sahifa/ap"
$version = if ($env:AP_VERSION) { $env:AP_VERSION } else { "latest" }
$installDirectory = if ($env:AP_INSTALL_DIR) {
    $env:AP_INSTALL_DIR
} else {
    Join-Path $env:LOCALAPPDATA "AssetPrompt\bin"
}

if (-not [Environment]::Is64BitOperatingSystem) {
    throw "AssetPrompt currently requires a 64-bit Windows installation."
}

$assetName = "assetprompt-x86_64-pc-windows-msvc.zip"
$downloadUrl = if ($version -eq "latest") {
    "https://github.com/$repository/releases/latest/download/$assetName"
} else {
    "https://github.com/$repository/releases/download/$version/$assetName"
}

$temporaryDirectory = Join-Path ([IO.Path]::GetTempPath()) ("assetprompt-" + [guid]::NewGuid())
New-Item -ItemType Directory -Force -Path $temporaryDirectory | Out-Null
try {
    $archivePath = Join-Path $temporaryDirectory $assetName
    Invoke-WebRequest -Uri $downloadUrl -OutFile $archivePath
    Expand-Archive -LiteralPath $archivePath -DestinationPath $temporaryDirectory -Force
    New-Item -ItemType Directory -Force -Path $installDirectory | Out-Null
    Copy-Item -LiteralPath (Join-Path $temporaryDirectory "ap.exe") -Destination (Join-Path $installDirectory "ap.exe") -Force

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $pathEntries = @($userPath -split ";" | Where-Object { $_ })
    if ($pathEntries -notcontains $installDirectory) {
        [Environment]::SetEnvironmentVariable("Path", (($pathEntries + $installDirectory) -join ";"), "User")
    }
    $currentPathEntries = @($env:Path -split ";" | Where-Object { $_ })
    if ($currentPathEntries -notcontains $installDirectory) {
        $env:Path = "$installDirectory;$env:Path"
    }
    Write-Output "Installed ap to $installDirectory\ap.exe"
    Write-Output "Run: ap --version"
} finally {
    if (Test-Path -LiteralPath $temporaryDirectory) {
        Remove-Item -LiteralPath $temporaryDirectory -Recurse -Force
    }
}
