param([Parameter(Mandatory)] [string] $Executable, [string] $GuiReport)
$ErrorActionPreference = 'Stop'
$binary = Get-Item -LiteralPath $Executable
if ($binary.Length -gt 3000000) { throw 'GUI exceeds 3 MB' }
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Native {
  [DllImport("user32.dll", CharSet=CharSet.Unicode, ExactSpelling=true)] public static extern IntPtr GetPropW(IntPtr hwnd, string name);
  [DllImport("user32.dll")] public static extern IntPtr GetLastActivePopup(IntPtr parent);
  [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr hwnd, int message, int w, int l);
  [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr hwnd, int message, int w, int l);
}
'@
function Measure-Desktop([string]$Mode) {
    $process = Start-Process -FilePath $binary.FullName -ArgumentList $Mode -PassThru
    try {
        $start = $process.StartTime.ToUniversalTime().ToFileTimeUtc()
        for ($i = 0; $i -lt 200; $i++) {
            Start-Sleep -Milliseconds 50
            $process.Refresh()
            if ($process.HasExited) { throw 'Benchmark exited early' }
            $window = $process.MainWindowHandle
            $first = [Native]::GetPropW($window, 'VEIL.FirstPaint').ToInt64()
            if ($first -gt 0) { break }
        }
        if ($first -le $start) { throw 'Missing or invalid first paint timestamp' }
        $renderer = [Native]::GetPropW($window, 'VEIL.Renderer').ToInt32()
        if ($renderer -notin 1,2) { throw 'Direct2D presentation failed' }
        if ($Mode -eq '--benchmark-warp' -and $renderer -ne 2) { throw 'Expected WARP' }
        Start-Sleep -Seconds 2
        $process.Refresh()
        $cpu = $process.TotalProcessorTime
        Start-Sleep -Seconds 3
        $process.Refresh()
        [pscustomobject]@{
            renderer = @('Unknown', 'Hardware', 'WARP')[$renderer]
            first_paint_ms = ($first - $start) / 10000.0
            idle_working_set_bytes = $process.WorkingSet64
            idle_cpu_ms_over_3s = ($process.TotalProcessorTime - $cpu).TotalMilliseconds
        }
    } finally {
        if (!$process.HasExited) {
            $null = $process.CloseMainWindow()
            if (!$process.WaitForExit(5000)) { $process.Kill(); throw 'Benchmark failed to close' }
        }
        $process.Dispose()
    }
}
# Keep the candidate stable without reading its contents before cold launch
$stream = [IO.File]::OpenRead($binary.FullName)
try {
    $defaultRun = Measure-Desktop '--benchmark-gui'
    $warp = Measure-Desktop '--benchmark-warp'
    if ($GuiReport) {
        $digest = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash.ToLowerInvariant()
    }
} finally {
    $stream.Dispose()
}
$defaultRun, $warp | Format-Table
if ($GuiReport) {
    $report = [ordered]@{
        sha256 = $digest
        windows_build = [int](Get-ItemPropertyValue -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -Name CurrentBuildNumber)
        default = $defaultRun
        forced_warp = $warp
    }
    $report | ConvertTo-Json -Depth 3 | Out-File -LiteralPath $GuiReport -Encoding utf8 -NoClobber
}
function Wait-ForControl([int]$Id) {
    for ($i = 0; $i -lt 300; $i++) {
        $p.Refresh()
        if ($p.HasExited) { throw 'Unexpected exit' }
        $h = [Native]::GetDlgItem($p.MainWindowHandle, $Id)
        if ([Native]::IsWindowVisible($h) -and [Native]::IsWindowEnabled($h)) { return $h }
        Start-Sleep -Milliseconds 100
    }
    throw "Missing control $Id"
}
function Invoke-Button([int]$Id) {
    $button = Wait-ForControl $Id
    if (![Native]::PostMessageW($button, 0xf5, 0, 0)) { throw "Click failed $Id" }
}
$p = Start-Process $binary.FullName -PassThru
try {
    $null = Wait-ForControl 17
    Invoke-Button 17
    for ($i = 0; $i -lt 100; $i++) {
        Start-Sleep -Milliseconds 50
        $dialog = [Native]::GetLastActivePopup($p.MainWindowHandle)
        if ($dialog -ne $p.MainWindowHandle -and [Native]::IsWindowVisible($dialog)) { break }
    }
    if ($dialog -eq $p.MainWindowHandle -or ![Native]::IsWindowVisible($dialog)) { throw 'Missing confirmation' }
    if (![Native]::PostMessageW($dialog, 0x10, 0, 0)) { throw 'Cancel failed' }
    for ($i = 0; $i -lt 100 -and [Native]::IsWindowVisible($dialog); $i++) { Start-Sleep -Milliseconds 50 }
    if ([Native]::IsWindowVisible($dialog)) { throw 'Confirmation remained open' }
    $table = Wait-ForControl 10
    $keys = [Native]::SendMessageW($table, 0x1004, 0, 0).ToInt32()
    Invoke-Button 15
    $null = Wait-ForControl 11
    $all = [Native]::SendMessageW($table, 0x1004, 0, 0).ToInt32()
    if ($keys -lt 1 -or $keys -ge $all) { throw 'Missing observations' }
    foreach ($expected in @(($all + 2), $all)) {
        if (![Native]::PostMessageW($table, 0x100, 13, 0)) { throw 'Enter failed' }
        for ($i = 0; $i -lt 50; $i++) {
            Start-Sleep -Milliseconds 50
            $count = [Native]::SendMessageW($table, 0x1004, 0, 0).ToInt32()
            if ($count -eq $expected) { break }
        }
        if ($count -ne $expected) { throw 'Build source expansion failed' }
    }
    Invoke-Button 29
    $panel = Wait-ForControl 12
    if (![Native]::PostMessageW($panel, 0x100, 27, 0)) { throw 'Escape failed' }
    for ($i = 0; $i -lt 50 -and [Native]::IsWindowVisible($panel); $i++) { Start-Sleep -Milliseconds 50 }
    if ([Native]::IsWindowVisible($panel)) { throw 'Details panel remained open' }
    Invoke-Button 3
    $null = Wait-ForControl 14
    Invoke-Button 4
    $null = Wait-ForControl 24
    Invoke-Button 1
    $null = Wait-ForControl 17
    Start-Sleep -Seconds 2
    $p.Refresh()
    $cpu = $p.TotalProcessorTime
    Start-Sleep -Seconds 3
    $p.Refresh()
    [pscustomobject]@{ Bytes=$binary.Length; ProcessWorkingSet=$p.WorkingSet64; IdleCpuMs=($p.TotalProcessorTime - $cpu).TotalMilliseconds; Fields=$all }
} finally {
    if (!$p.HasExited) {
        $null = $p.CloseMainWindow()
        if (!$p.WaitForExit(5000)) { $p.Kill(); throw 'Window failed to close' }
    }
}
