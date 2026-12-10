param(
    [switch]$SkipBuild,
    [switch]$SkipAndroid
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$dist = Join-Path $root 'dist'
$exe = Join-Path $root 'target\release\fcal.exe'
$apk = Join-Path $root 'target\debug\apk\fcal.apk'

function Invoke-Cargo {
    param([string[]]$Arguments)

    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    & cargo @Arguments
    $code = $LASTEXITCODE
    $ErrorActionPreference = $previous
    if ($code -ne 0) {
        throw "cargo $($Arguments -join ' ') failed with exit code $code"
    }
}

$cargoToml = Get-Content (Join-Path $root 'Cargo.toml') -Raw
$match = [regex]::Match($cargoToml, '(?m)^version = "([^"]+)"$')
if (-not $match.Success) {
    throw 'Could not read version from Cargo.toml'
}
$version = $match.Groups[1].Value

Push-Location $root
try {
    if (-not $SkipBuild) {
        Invoke-Cargo @('build', '--release')
    }
    if (-not (Test-Path $exe)) {
        throw "Release binary not found: $exe (run 'cargo build --release' first)"
    }

    if (-not $SkipAndroid) {
        Invoke-Cargo @('apk', 'build', '--lib')
    }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $dist | Out-Null

$exeOut = Join-Path $dist "fcal-$version-windows-x64.exe"
Copy-Item $exe $exeOut -Force

if (-not $SkipAndroid) {
    if (-not (Test-Path $apk)) {
        throw "APK not found: $apk (run 'cargo apk build --lib' first)"
    }
    $apkOut = Join-Path $dist "fcal-$version-android-debug.apk"
    Copy-Item $apk $apkOut -Force
}

$artifacts = @(
    Get-ChildItem -Path $dist -File |
        Where-Object { $_.Name -like "fcal-$version-*" } |
        Sort-Object Name
)
if ($artifacts.Count -eq 0) {
    throw "No artifacts staged in $dist"
}

$lines = foreach ($file in $artifacts) {
    $hash = (Get-FileHash $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $($file.Name)"
}
$sums = Join-Path $dist 'SHA256SUMS.txt'
$utf8 = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText($sums, (($lines -join "`n") + "`n"), $utf8)

foreach ($file in @($artifacts) + (Get-Item $sums)) {
    '{0,-44} {1,12:N0} bytes' -f $file.Name, $file.Length
}
