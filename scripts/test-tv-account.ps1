#Requires -Version 5.1
#Requires -RunAsAdministrator
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'This destructive test may run only on a disposable GitHub Actions runner.' }
$root = Join-Path $env:ProgramFiles 'NovaTV-TV'
if ((Get-LocalUser -Name TV -ErrorAction SilentlyContinue) -or (Test-Path -LiteralPath $root) -or (Get-ScheduledTask -TaskPath '\' | Where-Object TaskName -like 'NovaTV - TV*')) { throw 'Test runner is not clean.' }
$source = (Resolve-Path target/release/novatv.exe).Path
$script:password = ConvertTo-SecureString ('Qa9!' + [guid]::NewGuid().ToString('N')) -AsPlainText -Force
function Read-Host {
    param([string]$Prompt,[switch]$AsSecureString)
    if ($AsSecureString) { return (ConvertTo-SecureString ('Qa9!' + [guid]::NewGuid().ToString('N')) -AsPlainText -Force) }
    if ($Prompt -like 'Type CREATE TV*') { return 'CREATE TV' }
    if ($Prompt -like 'Type INSTALL*') { return 'INSTALL' }
    throw "Unexpected installer prompt: $Prompt"
}
try {
    New-Item -ItemType Directory -Path $root | Out-Null
    $sentinel = Join-Path $root 'old-files.txt'
    Set-Content -LiteralPath $sentinel -Value 'preserve me'
    $old = New-LocalUser -Name TV -Password $script:password -Description 'Disposable orphan test'
    $oldSid = $old.SID.Value
    $action = New-ScheduledTaskAction -Execute (Join-Path $root 'novatv.exe')
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $oldSid
    $principal = New-ScheduledTaskPrincipal -UserId $oldSid -LogonType Interactive -RunLevel Limited
    Register-ScheduledTask -TaskName 'NovaTV - TV' -TaskPath '\' -Action $action -Trigger $trigger -Principal $principal | Out-Null
    Remove-LocalUser -SID $old.SID
    & "$PSScriptRoot\..\installer\Setup-TVAccount.ps1" -Executable $source
    if ($LASTEXITCODE -ne 0) { throw "Setup returned $LASTEXITCODE" }
    $new = Get-LocalUser -Name TV
    if ($new.SID.Value -eq $oldSid) { throw 'Expected a new account SID' }
    $newTasks = @(Get-ScheduledTask -TaskPath '\' | Where-Object { $_.TaskName -like 'NovaTV - TV - *' -and $_.State -ne 'Disabled' })
    if ($newTasks.Count -ne 1) { throw 'Expected exactly one new startup task' }
    $task = $newTasks[0]
    if ($task.Actions[0].Arguments -ne '--tv-account' -or -not (Test-Path -LiteralPath $task.Actions[0].Execute)) { throw 'Startup action invalid' }
    if ((Get-FileHash -LiteralPath $task.Actions[0].Execute).Hash -ne (Get-FileHash -LiteralPath $source).Hash) { throw 'Installed binary differs' }
    if ((Get-Content -LiteralPath $sentinel) -ne 'preserve me') { throw 'Previous installation data changed' }
    $stale = Get-ScheduledTask -TaskName 'NovaTV - TV' -TaskPath '\' -ErrorAction SilentlyContinue
    if ($stale -and $stale.State -ne 'Disabled') { throw 'Orphan task still enabled' }
    $admins = Get-LocalGroup -SID 'S-1-5-32-544'
    if (Get-LocalGroupMember -Group $admins | Where-Object SID -eq $new.SID) { throw 'Unexpected admin access' }
    Write-Host 'PASS: fresh standard TV account, preserved stale directory, disabled orphan task, verified startup binary.'
} finally {
    $script:password.Dispose()
    Get-ScheduledTask -TaskPath '\' | Where-Object TaskName -like 'NovaTV - TV*' | Unregister-ScheduledTask -Confirm:$false -ErrorAction SilentlyContinue
    Remove-LocalUser -Name TV -ErrorAction SilentlyContinue
    Get-ChildItem -LiteralPath $env:ProgramFiles -Directory | Where-Object { $_.Name -match '^NovaTV-TV(?:-[a-f0-9]{12})?$' } | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
}
