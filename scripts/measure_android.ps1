param(
    [string]$Apk = "",
    [int]$Runs = 3
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
if (-not $Apk) { $Apk = Join-Path $root 'target\debug\apk\fcal.apk' }
if (-not (Test-Path $Apk)) { throw "APK not found: $Apk" }

$sdk = $env:ANDROID_HOME
if (-not $sdk) { $sdk = $env:ANDROID_SDK_ROOT }
$adb = if ($sdk) { Join-Path $sdk 'platform-tools\adb.exe' } else { 'adb' }
if (-not (Test-Path $adb)) { $adb = 'adb' }

$devices = & $adb devices | Select-String -Pattern "emulator-\d+\s+device|^\S+\s+device"
if (-not $devices) { throw "No Android device/emulator connected (adb devices is empty)" }

$package = 'com.kappapenguin.fcal'
$component = "$package/android.app.NativeActivity"

& $adb install -r -t $Apk | Select-Object -Last 1

$rows = @()
for ($i = 1; $i -le $Runs; $i++) {
    & $adb shell am force-stop $package
    Start-Sleep -Milliseconds 600
    $out = & $adb shell am start -W -n $component 2>&1
    $total = ($out | Select-String -Pattern 'TotalTime:\s*(\d+)').Matches.Groups[1].Value
    $state = ($out | Select-String -Pattern 'LaunchState:\s*(\S+)').Matches.Groups[1].Value
    Start-Sleep -Seconds 1
    $mem = & $adb shell dumpsys meminfo $package 2>&1
    $pss = ($mem | Select-String -Pattern 'TOTAL PSS:\s*(\d+)').Matches.Groups[1].Value
    $rows += [pscustomobject]@{
        Run          = $i
        LaunchState  = $state
        TotalTimeMs  = [int]$total
        TotalPssMB   = if ($pss) { [math]::Round([int]$pss / 1024.0, 1) } else { 'n/a' }
    }
}

$rows | Format-Table -AutoSize
$times = $rows | ForEach-Object { $_.TotalTimeMs }
"am start -W TotalTime: min={0}ms max={1}ms avg={2}ms" -f (($times | Measure-Object -Minimum).Minimum), (($times | Measure-Object -Maximum).Maximum), [math]::Round(($times | Measure-Object -Average).Average, 1)
