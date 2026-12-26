# Plays on a real Windows and goes to other windows meanwhile: alt+tab, minimizing, full screen. The game has to survive it.
param([string]$Exe = "ruins-of-dawn.exe")
$ErrorActionPreference = "Stop"
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Win {
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr w, int how);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
    public static void Down(byte k) { keybd_event(k, 0, 0, UIntPtr.Zero); }
    public static void Up(byte k) { keybd_event(k, 0, 2, UIntPtr.Zero); }
    public static void AltTab() { Down(0x12); Down(0x09); System.Threading.Thread.Sleep(80); Up(0x09); Up(0x12); }
}
"@
$log = Join-Path $env:APPDATA "RuinsOfDawn\ruins-of-dawn\log.txt"
$failed = $false
$other = Start-Process notepad -PassThru
Start-Sleep 2
foreach ($mode in "--windowed", "--fullscreen") {
    $game = Start-Process $Exe -ArgumentList $mode, "--quality", "lowest", "--warp", "5" -PassThru
    $null = $game.Handle
    function Check($what) {
        $game.Refresh()
        if ($game.HasExited) { throw "the game ended with code $($game.ExitCode): $what" }
        Write-Host "test_windows: ok: $mode $what (in front: $([Win]::GetForegroundWindow() -eq $game.MainWindowHandle))"
    }
    try {
        for ($i = 0; $i -lt 120; $i++) {
            Start-Sleep 1
            if ($game.HasExited -or ((Test-Path $log) -and (Select-String -Path $log -Pattern "20 frames in" -Quiet))) { break }
        }
        Check "start after $i s"
        for ($i = 0; $i -lt 4; $i++) {
            [Win]::AltTab(); Start-Sleep 2; Check "alt+tab"
        }
        for ($i = 0; $i -lt 3; $i++) {
            $null = [Win]::ShowWindow($game.MainWindowHandle, 6); Start-Sleep 2; Check "minimized"
            $null = [Win]::ShowWindow($game.MainWindowHandle, 9); $null = [Win]::SetForegroundWindow($game.MainWindowHandle); Start-Sleep 2; Check "restored"
        }
        $null = $game.CloseMainWindow()
        if (-not $game.WaitForExit(20000)) { throw "the game does not close" }
        if ($game.ExitCode -ne 0) { throw "closing ended with code $($game.ExitCode)" }
        Write-Host "test_windows: ok: $mode closed"
    } catch {
        Write-Host "test_windows: FAILED: $mode $_"
        $failed = $true
        if (-not $game.HasExited) { $game.Kill() }
    }
    Write-Host "test_windows: log of $mode"
    if (Test-Path $log) { Get-Content $log | ForEach-Object { "test_windows: | $_" } }
}
$other.Kill()
if ($failed) { exit 1 }
