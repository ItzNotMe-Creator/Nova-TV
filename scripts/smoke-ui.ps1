$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path dist | Out-Null
$exe = (Resolve-Path target/release/novatv.exe).Path
$log = Join-Path $env:LOCALAPPDATA 'NovaTV/startup-error.log'
foreach ($view in @('home','apps')) {
    $out = Join-Path (Get-Location) "dist/NovaTV-$view.png"
    Remove-Item -LiteralPath $out,$log -Force -ErrorAction SilentlyContinue
    $args = @('--wgpu','--capture',('"' + $out + '"'))
    if ($view -eq 'apps') { $args += '--capture-apps' }
    $proc = Start-Process -FilePath $exe -ArgumentList $args -PassThru
    try {
        if (-not $proc.WaitForExit(35000)) { throw "NovaTV framebuffer capture timed out ($view)." }
        if ($proc.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $out)) {
            if (Test-Path -LiteralPath $log) { Get-Content -LiteralPath $log | Write-Host }
            throw "NovaTV graphical launch or framebuffer capture failed for $view (exit $($proc.ExitCode))."
        }
        Write-Host "Captured actual NovaTV $view framebuffer."
    } finally {
        if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
    }
}
Copy-Item dist/NovaTV-home.png dist/NovaTV-screenshot.png
