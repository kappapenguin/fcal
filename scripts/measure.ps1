param(
    [int]$Runs = 3,
    [int]$SettleMs = 1200
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root 'target\release\fcal.exe'
if (-not (Test-Path $exe)) {
    throw "Release binary not found: $exe (run 'cargo build --release' first)"
}

Add-Type @'
using System;
using System.IO;
using System.Runtime.InteropServices;

public static class FcalTime
{
    [StructLayout(LayoutKind.Sequential)]
    public struct FILETIME { public uint Low; public uint High; }

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern IntPtr OpenProcess(uint access, bool inherit, int pid);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetProcessTimes(IntPtr handle, out FILETIME creation, out FILETIME exit, out FILETIME kernel, out FILETIME user);

    [DllImport("kernel32.dll")]
    static extern bool CloseHandle(IntPtr handle);

    public static ulong Creation(int pid)
    {
        IntPtr h = OpenProcess(0x1000, false, pid);
        if (h == IntPtr.Zero) return 0;
        FILETIME c, e, k, u;
        bool ok = GetProcessTimes(h, out c, out e, out k, out u);
        CloseHandle(h);
        return ok ? (((ulong)c.High << 32) | c.Low) : 0;
    }

    public static ulong Written(string path)
    {
        return (ulong)File.GetLastWriteTimeUtc(path).ToFileTimeUtc();
    }
}
'@

$rows = @()
for ($i = 1; $i -le $Runs; $i++) {
    $log = Join-Path $env:TEMP ("fcal-startup-{0}.txt" -f ([guid]::NewGuid().ToString('N')))
    Remove-Item -Path $log -ErrorAction SilentlyContinue
    $env:FCAL_STARTUP_LOG = $log

    $proc = Start-Process -FilePath $exe -PassThru
    $creation = [FcalTime]::Creation($proc.Id)
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    while (-not (Test-Path $log) -and $sw.ElapsedMilliseconds -lt 5000) {
        Start-Sleep -Milliseconds 2
    }
    $first = if (Test-Path $log) { [FcalTime]::Written($log) } else { 0 }
    Start-Sleep -Milliseconds $SettleMs
    $p = Get-Process -Id $proc.Id

    $internal = 'n/a'
    if (Test-Path $log) { $internal = (Get-Content -Path $log -Raw).Trim() }
    $processMs = if ($creation -gt 0 -and $first -ge $creation) {
        [math]::Round(($first - $creation) / 10000.0, 2)
    } else {
        'n/a'
    }

    $rows += [pscustomobject]@{
        Run                   = $i
        ProcessToFirstFrameMs = $processMs
        InternalFirstFrameMs  = $internal
        WorkingSetMB          = [math]::Round($p.WorkingSet64 / 1MB, 2)
        PrivateMemoryMB       = [math]::Round($p.PrivateMemorySize64 / 1MB, 2)
        ExeKB                 = [math]::Round((Get-Item $exe).Length / 1KB)
    }

    Stop-Process -Id $proc.Id -Force
    Remove-Item -Path $log -ErrorAction SilentlyContinue
}

$rows | Format-Table -AutoSize

$procVals = $rows | Where-Object { $_.ProcessToFirstFrameMs -ne 'n/a' } | ForEach-Object { [double]$_.ProcessToFirstFrameMs }
$intVals = $rows | Where-Object { $_.InternalFirstFrameMs -ne 'n/a' } | ForEach-Object { [double]$_.InternalFirstFrameMs }
if ($procVals.Count -ge 2) {
    $sorted = $procVals | Sort-Object
    $median = $sorted[[int][math]::Floor($sorted.Count / 2)]
    $warm = ($procVals | Select-Object -Skip 1)
    $warmMedian = ($warm | Sort-Object)[[int][math]::Floor($warm.Count / 2)]
    $min = ($procVals | Measure-Object -Minimum).Minimum
    ""
    "ProcessToFirstFrame: first={0}ms warm_median={1}ms min={2}ms" -f $procVals[0], $warmMedian, $min
    "InternalFirstFrame:  cold={0}ms warm_median={1}ms" -f $intVals[0], (($intVals | Select-Object -Skip 1 | Sort-Object)[[int][math]::Floor(($intVals.Count - 1) / 2)])
}
