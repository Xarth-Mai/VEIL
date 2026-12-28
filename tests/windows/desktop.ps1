param([Parameter(Mandatory)] [string] $Executable)
$ErrorActionPreference = 'Stop'
$binary = Get-Item $Executable
if ($binary.Length -gt 3000000) { throw 'GUI exceeds 3 MB' }
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Native {
  [DllImport("user32.dll")] public static extern IntPtr GetLastActivePopup(IntPtr parent);
  [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr hwnd, int message, int w, int l);
  [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr hwnd, int message, int w, int l);
}
'@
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
