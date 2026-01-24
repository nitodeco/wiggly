$ErrorActionPreference = "Stop"

$repository = "nitodeco/wiggly"
$installDirectory = Join-Path $env:LOCALAPPDATA "Programs\wiggly"
$temporaryDirectory = Join-Path $env:TEMP "wiggly-install"

$architecture = $env:PROCESSOR_ARCHITECTURE
if ($architecture -ne "AMD64") {
    Write-Error "Unsupported architecture: $architecture"
    exit 1
}

$release = Invoke-RestMethod -Uri "https://api.github.com/repos/$repository/releases/latest"
$version = $release.tag_name
if ([string]::IsNullOrWhiteSpace($version)) {
    Write-Error "Failed to fetch latest version"
    exit 1
}

$target = "x86_64-pc-windows-msvc"
$downloadUrl = "https://github.com/$repository/releases/download/$version/wiggly-$target.zip"

if (Test-Path $temporaryDirectory) {
    Remove-Item $temporaryDirectory -Recurse -Force
}
New-Item -ItemType Directory -Path $temporaryDirectory | Out-Null

$zipPath = Join-Path $temporaryDirectory "wiggly.zip"
Invoke-WebRequest -Uri $downloadUrl -OutFile $zipPath
Expand-Archive -Path $zipPath -DestinationPath $temporaryDirectory -Force

New-Item -ItemType Directory -Path $installDirectory -Force | Out-Null
$binaryPath = Join-Path $temporaryDirectory "wiggly.exe"
$destinationPath = Join-Path $installDirectory "wiggly.exe"
if (-not (Test-Path $binaryPath)) {
    Write-Error "Downloaded archive did not contain wiggly.exe"
    exit 1
}
Copy-Item $binaryPath $destinationPath -Force

$currentUserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($currentUserPath -notlike "*$installDirectory*") {
    $updatedUserPath = if ([string]::IsNullOrWhiteSpace($currentUserPath)) {
        $installDirectory
    } else {
        "$currentUserPath;$installDirectory"
    }
    [Environment]::SetEnvironmentVariable("Path", $updatedUserPath, "User")
    $env:Path = "$env:Path;$installDirectory"
}

Remove-Item $temporaryDirectory -Recurse -Force

Write-Output "wiggly $version installed successfully."
