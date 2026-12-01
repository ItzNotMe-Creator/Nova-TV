#Requires -Version 5.1
#Requires -RunAsAdministrator
[CmdletBinding(SupportsShouldProcess=$true)]
param(
    [Parameter(Mandatory=$true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Leaf })]
    [string]$Executable
)
$ErrorActionPreference = 'Stop'
if (-not [Environment]::Is64BitProcess) { throw 'Use 64-bit Windows PowerShell.' }
$accountName = 'TV'
$taskName = 'NovaTV - TV'
$installDir = Join-Path $env:ProgramFiles 'NovaTV-TV'
if (Get-LocalUser -Name $accountName -ErrorAction SilentlyContinue) { throw 'A TV account already exists. Nothing was changed.' }
if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) { throw 'A NovaTV task already exists. Nothing was changed.' }
if (Test-Path -LiteralPath $installDir) { throw 'The target installation directory already exists. Nothing was changed.' }
$source = (Resolve-Path -LiteralPath $Executable).Path
if ([IO.Path]::GetExtension($source) -ne '.exe') { throw 'Select the tested NovaTV executable.' }
Write-Host 'This creates a NEW standard local account named TV, and starts NovaTV only after that account signs in.'
Write-Host 'It does not replace Explorer, enable automatic login, change existing users, or alter Windows security settings.'
Write-Host "Selected executable: $source"
if (-not $PSCmdlet.ShouldProcess('New local TV account and its startup task', 'Install NovaTV')) { exit 2 }
if ((Read-Host 'Type CREATE TV to continue') -cne 'CREATE TV') { exit 2 }
$password = Read-Host 'Choose a password for the new TV account' -AsSecureString
if ($password.Length -eq 0) { throw 'A nonempty password is required.' }
$createdUser = $false
$createdDir = $false
$createdTask = $false
try {
    $user = New-LocalUser -Name $accountName -Password $password -Description 'NovaTV standard television account'
    $createdUser = $true
    $usersGroup = Get-LocalGroup -SID 'S-1-5-32-545'
    $alreadyMember = Get-LocalGroupMember -Group $usersGroup | Where-Object { $_.SID -eq $user.SID }
    if (-not $alreadyMember) { Add-LocalGroupMember -Group $usersGroup -Member $user }
    New-Item -ItemType Directory -Path $installDir | Out-Null
    $createdDir = $true
    $destination = Join-Path $installDir 'novatv.exe'
    Copy-Item -LiteralPath $source -Destination $destination
    $identity = "$env:COMPUTERNAME\$accountName"
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $identity
    $action = New-ScheduledTaskAction -Execute $destination -WorkingDirectory $installDir
    $principal = New-ScheduledTaskPrincipal -UserId $identity -LogonType Interactive -RunLevel Limited
    $settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew
    Register-ScheduledTask -TaskName $taskName -Action $action -Trigger $trigger -Principal $principal -Settings $settings | Out-Null
    $createdTask = $true
    Write-Host 'TV account created. Sign out and choose TV to test. Exit NovaTV normally to return to the Windows desktop.'
    Write-Host 'Your original Windows account and desktop are unchanged.'
} catch {
    if ($createdTask) { Unregister-ScheduledTask -TaskName $taskName -Confirm:$false -ErrorAction SilentlyContinue }
    if ($createdUser) { Remove-LocalUser -Name $accountName -ErrorAction SilentlyContinue }
    if ($createdDir) { Remove-Item -LiteralPath $installDir -Recurse -Force -ErrorAction SilentlyContinue }
    throw
} finally {
    $password.Dispose()
}
