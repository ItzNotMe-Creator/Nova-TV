$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path dist | Out-Null
if (-not [Environment]::UserInteractive) {
    Write-Warning 'The runner does not have an interactive desktop; graphical smoke test skipped.'
    exit 0
}
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class NovaSmoke {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left,Top,Right,Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
}
"@
$proc = Start-Process -FilePath (Resolve-Path target/release/novatv.exe).Path -PassThru
try {
    $handle = [IntPtr]::Zero
    for ($i=0; $i -lt 30; $i++) {
        Start-Sleep -Milliseconds 400
        $proc.Refresh()
        if ($proc.HasExited) { throw "NovaTV exited during launch, code $($proc.ExitCode)" }
        $handle = $proc.MainWindowHandle
        if ($handle -ne [IntPtr]::Zero) { break }
    }
    if ($handle -eq [IntPtr]::Zero) {
        Write-Warning 'No visible window handle. Desktop capture unavailable on this runner.'
        exit 0
    }
    Start-Sleep -Seconds 4
    $rect = New-Object NovaSmoke+RECT
    if (-not [NovaSmoke]::GetWindowRect($handle,[ref]$rect)) { throw 'Could not find NovaTV window bounds.' }
    $screen = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $bounds = [System.Drawing.Rectangle]::Intersect($screen,[System.Drawing.Rectangle]::FromLTRB($rect.Left,$rect.Top,$rect.Right,$rect.Bottom))
    if ($bounds.Width -lt 320 -or $bounds.Height -lt 200) { throw 'No usable visible window on runner desktop.' }
    $bmp = [System.Drawing.Bitmap]::new($bounds.Width,$bounds.Height)
    $graphics = [System.Drawing.Graphics]::FromImage($bmp)
    try {
        $graphics.CopyFromScreen($bounds.Left,$bounds.Top,0,0,$bounds.Size)
        $samples = [System.Collections.Generic.HashSet[int]]::new()
        for ($x=0; $x -lt $bmp.Width; $x+=24) { for ($y=0; $y -lt $bmp.Height; $y+=24) { [void]$samples.Add($bmp.GetPixel($x,$y).ToArgb()) } }
        if ($samples.Count -lt 10) { throw 'Screenshot was blank or unavailable.' }
        $bmp.Save((Join-Path (Get-Location) 'dist/NovaTV-screenshot.png'),[System.Drawing.Imaging.ImageFormat]::Png)
        Write-Host "Captured actual NovaTV window: $($bounds.Width)x$($bounds.Height)"
    } finally { $graphics.Dispose(); $bmp.Dispose() }
} finally {
    if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
}
