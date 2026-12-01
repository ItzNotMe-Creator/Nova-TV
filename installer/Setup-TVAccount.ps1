#Requires -Version 5.1
#Requires -RunAsAdministrator
[CmdletBinding(SupportsShouldProcess=$true)]
param(
    [Parameter(Mandatory=$true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Leaf })]
    [string]$Executable
)
$ErrorActionPreference = 'Stop'
$setupLog = Join-Path $env:LOCALAPPDATA 'NovaTV-account-setup.log'
trap { $message = $_.Exception.Message; Set-Content -LiteralPath $setupLog -Value $message -Encoding UTF8 -ErrorAction SilentlyContinue; Write-Host $message -ForegroundColor Red; Write-Host "Details: $setupLog"; exit 1 }
if (-not [Environment]::Is64BitProcess) { throw 'Use 64-bit Windows PowerShell.' }
$source = (Resolve-Path -LiteralPath $Executable).Path
if ([IO.Path]::GetExtension($source) -ne '.exe') { throw 'Select the bundled NovaTV executable.' }

function Test-WebView2 {
    $key = 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    $pv = (Get-ItemProperty -LiteralPath $key -Name pv -ErrorAction SilentlyContinue).pv
    $v = $null
    return ([version]::TryParse($pv,[ref]$v) -and $v -gt [version]'0.0.0.0')
}
function Confirm-WebView2 {
    if (Test-WebView2) { return }
    Write-Host 'The machine-wide Microsoft WebView2 Runtime is missing. NovaTV needs it to host streaming services.'
    if ((Read-Host 'Type INSTALL to install the official Microsoft runtime, or CANCEL') -cne 'INSTALL') { exit 2 }
    $bootstrap = Join-Path (Split-Path -Parent $source) ('WebView2-' + [guid]::NewGuid().ToString('N') + '.exe')
    try {
        Invoke-WebRequest -UseBasicParsing -Uri 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $bootstrap
        $signature = Get-AuthenticodeSignature -LiteralPath $bootstrap
        if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch '(^|,\s*)O=Microsoft Corporation(,|$)') { throw 'WebView2 installer signature did not verify.' }
        $p = Start-Process -FilePath $bootstrap -ArgumentList '/silent','/install' -Wait -PassThru
        if ($p.ExitCode -ne 0 -or -not (Test-WebView2)) { throw "WebView2 installation could not be verified (exit $($p.ExitCode))." }
    } finally { Remove-Item -LiteralPath $bootstrap -Force -ErrorAction SilentlyContinue }
}

$accountName = 'TV'
$existing = Get-LocalUser -Name $accountName -ErrorAction SilentlyContinue
$upgrade = $false
if ($existing) {
    Write-Host 'A TV account already exists. It will NOT be deleted.'
    Write-Host 'Choose UPDATE to update a previous NovaTV-managed TV account, or NEW to create a fresh TV2 account.'
    $choice = Read-Host 'Type UPDATE, NEW, or CANCEL'
    if ($choice -ceq 'UPDATE') { $upgrade = $true }
    elseif ($choice -ceq 'NEW') { $accountName = 'TV2' }
    else { exit 2 }
}
$taskName = "NovaTV - $accountName"
$installDir = Join-Path $env:ProgramFiles "NovaTV-$accountName"
$destination = Join-Path $installDir 'novatv.exe'
$identity = "$env:COMPUTERNAME\$accountName"
$description = 'NovaTV standard television account'
$task = Get-ScheduledTask -TaskName $taskName -TaskPath '\' -ErrorAction SilentlyContinue
function Get-PrincipalSid($principalId) {
    try { return ([System.Security.Principal.NTAccount]::new($principalId)).Translate([System.Security.Principal.SecurityIdentifier]).Value }
    catch { return $principalId }
}
# A deleted Windows user may leave both the old program directory and task behind.
# Keep old directories intact and choose a new protected installation directory.
$oldTasks = @()
if (-not $upgrade -and -not (Get-LocalUser -Name $accountName -ErrorAction SilentlyContinue)) {
    $oldTasks = @(Get-ScheduledTask -TaskPath '\' -ErrorAction Stop | Where-Object {
        ($_.TaskName -eq $taskName -or $_.TaskName -like "$taskName - *") -and
        @($_.Actions).Count -eq 1 -and
        $_.Actions[0].Execute -match ('^' + [regex]::Escape($installDir) + '(?:-[a-f0-9]{12})?\\novatv\.exe

if ($upgrade) {
    if ($existing.Description -ne $description -or -not $task -or -not (Test-Path -LiteralPath $destination -PathType Leaf)) {
        throw 'Existing account is not a recognized NovaTV installation. No changes were made. Choose NEW instead.'
    }
    $principalId = $task.Principal.UserId
    try { $principalSid = ([System.Security.Principal.NTAccount]::new($principalId)).Translate([System.Security.Principal.SecurityIdentifier]).Value }
    catch { $principalSid = $principalId }
    if ($principalSid -ne $existing.SID.Value -or @($task.Actions).Count -ne 1 -or $task.Actions[0].Execute -ne $destination) {
        throw 'Existing startup task does not match the NovaTV account. No changes made.'
    }
    if ((Get-Item -LiteralPath $installDir).Attributes -band [IO.FileAttributes]::ReparsePoint -or (Get-Item -LiteralPath $destination).Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw 'Unexpected redirected install path. No changes made.'
    }
    if ($task.State -eq 'Running' -or (Get-CimInstance Win32_Process -Filter "Name='novatv.exe'" | Where-Object { $_.ExecutablePath -eq $destination })) {
        throw 'Sign out of the TV account first (not just switch users), then run setup again.'
    }
    if (-not $PSCmdlet.ShouldProcess($destination,'Update existing NovaTV binary')) { exit 2 }
    if ((Read-Host 'Type UPDATE TV to confirm') -cne 'UPDATE TV') { exit 2 }
    Confirm-WebView2
    $staged = Join-Path $installDir ('novatv-' + [guid]::NewGuid().ToString('N') + '.tmp')
    $backup = Join-Path $installDir ('novatv-' + [guid]::NewGuid().ToString('N') + '.bak')
    try {
        Copy-Item -LiteralPath $source -Destination $staged
        [IO.File]::Replace($staged,$destination,$backup)
        try {
            $action = New-ScheduledTaskAction -Execute $destination -Argument '--tv-account' -WorkingDirectory $installDir
            Set-ScheduledTask -TaskName $taskName -TaskPath '\' -Action $action | Out-Null
        } catch {
            [IO.File]::Replace($backup,$destination,$null)
            throw
        }
        Remove-Item -LiteralPath $backup -Force -ErrorAction SilentlyContinue
    } finally { Remove-Item -LiteralPath $staged -Force -ErrorAction SilentlyContinue }
    Write-Host 'TV updated. Your account, password, files and saved service profiles were preserved.'
    exit 0
}

if (Get-LocalUser -Name $accountName -ErrorAction SilentlyContinue) { throw "$accountName already exists. No accounts were changed." }
if ((Get-ScheduledTask -TaskName $taskName -TaskPath '\' -ErrorAction SilentlyContinue) -or (Test-Path -LiteralPath $installDir)) { throw 'A new installation path unexpectedly conflicts. Nothing was changed.' }
Write-Host "This creates a NEW password-protected standard account named $accountName."
Write-Host 'NovaTV starts fullscreen at sign-in. Explorer and other Windows accounts remain unchanged.'
if (-not $PSCmdlet.ShouldProcess($accountName,'Create local TV account and startup task')) { exit 2 }
if ((Read-Host "Type CREATE $accountName to continue") -cne "CREATE $accountName") { exit 2 }
Confirm-WebView2
$password = Read-Host "Choose a password for $accountName" -AsSecureString
if ($password.Length -eq 0) { $password.Dispose(); throw 'A nonempty password is required.' }
$createdUser = $false
$createdDir = $false
$createdTask = $false
$disabledOld = @()
try {
    foreach ($old in $oldTasks) {
        if ($old.State -eq 'Running') { throw 'An old NovaTV task is running. Close it before setup.' }
        Disable-ScheduledTask -TaskName $old.TaskName -TaskPath $old.TaskPath | Out-Null
        $disabledOld += $old
    }
    $user = New-LocalUser -Name $accountName -Password $password -Description $description
    $createdUser = $true
    $usersGroup = Get-LocalGroup -SID 'S-1-5-32-545'
    if (-not (Get-LocalGroupMember -Group $usersGroup | Where-Object { $_.SID -eq $user.SID })) {
        Add-LocalGroupMember -Group $usersGroup -Member $user
    }
    $admins = Get-LocalGroup -SID 'S-1-5-32-544'
    if (Get-LocalGroupMember -Group $admins | Where-Object { $_.SID -eq $user.SID }) { throw 'The new user unexpectedly has administrator rights.' }
    New-Item -ItemType Directory -Path $installDir | Out-Null
    $createdDir = $true
    Copy-Item -LiteralPath $source -Destination $destination
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $user.SID.Value
    $action = New-ScheduledTaskAction -Execute $destination -Argument '--tv-account' -WorkingDirectory $installDir
    $principal = New-ScheduledTaskPrincipal -UserId $user.SID.Value -LogonType Interactive -RunLevel Limited
    $settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew
    Register-ScheduledTask -TaskName $taskName -TaskPath '\' -Action $action -Trigger $trigger -Principal $principal -Settings $settings | Out-Null
    $createdTask = $true
    $check = Get-ScheduledTask -TaskName $taskName -TaskPath '\'
    if ((Get-PrincipalSid $check.Principal.UserId) -ne $user.SID.Value -or $check.Actions[0].Execute -ne $destination) { throw 'Startup task verification failed.' }
    Write-Host "$accountName created. Sign out of Windows and select $accountName."
    Set-Content -LiteralPath $setupLog -Value "Success: $accountName; $destination" -Encoding UTF8 -ErrorAction SilentlyContinue
} catch {
    if ($createdTask) { Unregister-ScheduledTask -TaskName $taskName -TaskPath '\' -Confirm:$false -ErrorAction SilentlyContinue }
    if ($createdUser) { Remove-LocalUser -Name $accountName -ErrorAction SilentlyContinue }
    if ($createdDir) { Remove-Item -LiteralPath $installDir -Recurse -Force -ErrorAction SilentlyContinue }
    foreach ($old in $disabledOld) { Enable-ScheduledTask -TaskName $old.TaskName -TaskPath $old.TaskPath -ErrorAction SilentlyContinue | Out-Null }
    throw
} finally { $password.Dispose() }
) -and
        $_.State -ne 'Disabled' -and
        ($_.Principal.UserId -eq $identity -or $_.Principal.UserId -eq $accountName -or
          ($_.Principal.UserId -match '^S-1-5-21-' -and -not (Get-LocalUser -SID $_.Principal.UserId -ErrorAction SilentlyContinue)))
    })
    if ($task -or (Test-Path -LiteralPath $installDir)) {
        $suffix = [guid]::NewGuid().ToString('N').Substring(0,12)
        $taskName = "$taskName - $suffix"
        $installDir = "$installDir-$suffix"
        $destination = Join-Path $installDir 'novatv.exe'
        $task = $null
        Write-Host 'Old NovaTV files or tasks found. Using a fresh installation folder without deleting old files.'
    }
}
if ($upgrade -and $existing) {
    $expectedRoot = Join-Path $env:ProgramFiles "NovaTV-$accountName"
    $matches = @(Get-ScheduledTask -TaskPath '\' -ErrorAction Stop | Where-Object {
        ($_.TaskName -eq $taskName -or $_.TaskName -like "$taskName - *") -and $_.State -ne 'Disabled' -and
        (Get-PrincipalSid $_.Principal.UserId) -eq $existing.SID.Value -and
        @($_.Actions).Count -eq 1 -and
        $_.Actions[0].Execute -match ('^' + [regex]::Escape($expectedRoot) + '(?:-[a-f0-9]{12})?\\novatv\.exe

if ($upgrade) {
    if ($existing.Description -ne $description -or -not $task -or -not (Test-Path -LiteralPath $destination -PathType Leaf)) {
        throw 'Existing account is not a recognized NovaTV installation. No changes were made. Choose NEW instead.'
    }
    $principalId = $task.Principal.UserId
    try { $principalSid = ([System.Security.Principal.NTAccount]::new($principalId)).Translate([System.Security.Principal.SecurityIdentifier]).Value }
    catch { $principalSid = $principalId }
    if ($principalSid -ne $existing.SID.Value -or @($task.Actions).Count -ne 1 -or $task.Actions[0].Execute -ne $destination) {
        throw 'Existing startup task does not match the NovaTV account. No changes made.'
    }
    if ((Get-Item -LiteralPath $installDir).Attributes -band [IO.FileAttributes]::ReparsePoint -or (Get-Item -LiteralPath $destination).Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw 'Unexpected redirected install path. No changes made.'
    }
    if ($task.State -eq 'Running' -or (Get-CimInstance Win32_Process -Filter "Name='novatv.exe'" | Where-Object { $_.ExecutablePath -eq $destination })) {
        throw 'Sign out of the TV account first (not just switch users), then run setup again.'
    }
    if (-not $PSCmdlet.ShouldProcess($destination,'Update existing NovaTV binary')) { exit 2 }
    if ((Read-Host 'Type UPDATE TV to confirm') -cne 'UPDATE TV') { exit 2 }
    Confirm-WebView2
    $staged = Join-Path $installDir ('novatv-' + [guid]::NewGuid().ToString('N') + '.tmp')
    $backup = Join-Path $installDir ('novatv-' + [guid]::NewGuid().ToString('N') + '.bak')
    try {
        Copy-Item -LiteralPath $source -Destination $staged
        [IO.File]::Replace($staged,$destination,$backup)
        try {
            $action = New-ScheduledTaskAction -Execute $destination -Argument '--tv-account' -WorkingDirectory $installDir
            Set-ScheduledTask -TaskName $taskName -TaskPath '\' -Action $action | Out-Null
        } catch {
            [IO.File]::Replace($backup,$destination,$null)
            throw
        }
        Remove-Item -LiteralPath $backup -Force -ErrorAction SilentlyContinue
    } finally { Remove-Item -LiteralPath $staged -Force -ErrorAction SilentlyContinue }
    Write-Host 'TV updated. Your account, password, files and saved service profiles were preserved.'
    exit 0
}

if (Get-LocalUser -Name $accountName -ErrorAction SilentlyContinue) { throw "$accountName already exists. No accounts were changed." }
if ($task -or (Test-Path -LiteralPath $installDir)) { throw 'An existing startup task or installation folder conflicts. Nothing was changed.' }
Write-Host "This creates a NEW password-protected standard account named $accountName."
Write-Host 'NovaTV starts fullscreen at sign-in. Explorer and other Windows accounts remain unchanged.'
if (-not $PSCmdlet.ShouldProcess($accountName,'Create local TV account and startup task')) { exit 2 }
if ((Read-Host "Type CREATE $accountName to continue") -cne "CREATE $accountName") { exit 2 }
Confirm-WebView2
$password = Read-Host "Choose a password for $accountName" -AsSecureString
if ($password.Length -eq 0) { $password.Dispose(); throw 'A nonempty password is required.' }
$createdUser = $false
$createdDir = $false
$createdTask = $false
try {
    $user = New-LocalUser -Name $accountName -Password $password -Description $description
    $createdUser = $true
    $usersGroup = Get-LocalGroup -SID 'S-1-5-32-545'
    if (-not (Get-LocalGroupMember -Group $usersGroup | Where-Object { $_.SID -eq $user.SID })) {
        Add-LocalGroupMember -Group $usersGroup -Member $user
    }
    $admins = Get-LocalGroup -SID 'S-1-5-32-544'
    if (Get-LocalGroupMember -Group $admins | Where-Object { $_.SID -eq $user.SID }) { throw 'The new user unexpectedly has administrator rights.' }
    New-Item -ItemType Directory -Path $installDir | Out-Null
    $createdDir = $true
    Copy-Item -LiteralPath $source -Destination $destination
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $identity
    $action = New-ScheduledTaskAction -Execute $destination -Argument '--tv-account' -WorkingDirectory $installDir
    $principal = New-ScheduledTaskPrincipal -UserId $identity -LogonType Interactive -RunLevel Limited
    $settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew
    Register-ScheduledTask -TaskName $taskName -TaskPath '\' -Action $action -Trigger $trigger -Principal $principal -Settings $settings | Out-Null
    $createdTask = $true
    Write-Host "$accountName created. Sign out of Windows and select $accountName."
} catch {
    if ($createdTask) { Unregister-ScheduledTask -TaskName $taskName -TaskPath '\' -Confirm:$false -ErrorAction SilentlyContinue }
    if ($createdUser) { Remove-LocalUser -Name $accountName -ErrorAction SilentlyContinue }
    if ($createdDir) { Remove-Item -LiteralPath $installDir -Recurse -Force -ErrorAction SilentlyContinue }
    throw
} finally { $password.Dispose() }
)
    })
    if ($matches.Count -ne 1) { throw 'No unique active NovaTV startup task matches this account. No changes were made.' }
    $task = $matches[0]
    $taskName = $task.TaskName
    $destination = $task.Actions[0].Execute
    $installDir = Split-Path -Parent $destination
}

if ($upgrade) {
    if ($existing.Description -ne $description -or -not $task -or -not (Test-Path -LiteralPath $destination -PathType Leaf)) {
        throw 'Existing account is not a recognized NovaTV installation. No changes were made. Choose NEW instead.'
    }
    $principalId = $task.Principal.UserId
    try { $principalSid = ([System.Security.Principal.NTAccount]::new($principalId)).Translate([System.Security.Principal.SecurityIdentifier]).Value }
    catch { $principalSid = $principalId }
    if ($principalSid -ne $existing.SID.Value -or @($task.Actions).Count -ne 1 -or $task.Actions[0].Execute -ne $destination) {
        throw 'Existing startup task does not match the NovaTV account. No changes made.'
    }
    if ((Get-Item -LiteralPath $installDir).Attributes -band [IO.FileAttributes]::ReparsePoint -or (Get-Item -LiteralPath $destination).Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw 'Unexpected redirected install path. No changes made.'
    }
    if ($task.State -eq 'Running' -or (Get-CimInstance Win32_Process -Filter "Name='novatv.exe'" | Where-Object { $_.ExecutablePath -eq $destination })) {
        throw 'Sign out of the TV account first (not just switch users), then run setup again.'
    }
    if (-not $PSCmdlet.ShouldProcess($destination,'Update existing NovaTV binary')) { exit 2 }
    if ((Read-Host 'Type UPDATE TV to confirm') -cne 'UPDATE TV') { exit 2 }
    Confirm-WebView2
    $staged = Join-Path $installDir ('novatv-' + [guid]::NewGuid().ToString('N') + '.tmp')
    $backup = Join-Path $installDir ('novatv-' + [guid]::NewGuid().ToString('N') + '.bak')
    try {
        Copy-Item -LiteralPath $source -Destination $staged
        [IO.File]::Replace($staged,$destination,$backup)
        try {
            $action = New-ScheduledTaskAction -Execute $destination -Argument '--tv-account' -WorkingDirectory $installDir
            Set-ScheduledTask -TaskName $taskName -TaskPath '\' -Action $action | Out-Null
        } catch {
            [IO.File]::Replace($backup,$destination,$null)
            throw
        }
        Remove-Item -LiteralPath $backup -Force -ErrorAction SilentlyContinue
    } finally { Remove-Item -LiteralPath $staged -Force -ErrorAction SilentlyContinue }
    Write-Host 'TV updated. Your account, password, files and saved service profiles were preserved.'
    exit 0
}

if (Get-LocalUser -Name $accountName -ErrorAction SilentlyContinue) { throw "$accountName already exists. No accounts were changed." }
if ($task -or (Test-Path -LiteralPath $installDir)) { throw 'An existing startup task or installation folder conflicts. Nothing was changed.' }
Write-Host "This creates a NEW password-protected standard account named $accountName."
Write-Host 'NovaTV starts fullscreen at sign-in. Explorer and other Windows accounts remain unchanged.'
if (-not $PSCmdlet.ShouldProcess($accountName,'Create local TV account and startup task')) { exit 2 }
if ((Read-Host "Type CREATE $accountName to continue") -cne "CREATE $accountName") { exit 2 }
Confirm-WebView2
$password = Read-Host "Choose a password for $accountName" -AsSecureString
if ($password.Length -eq 0) { $password.Dispose(); throw 'A nonempty password is required.' }
$createdUser = $false
$createdDir = $false
$createdTask = $false
try {
    $user = New-LocalUser -Name $accountName -Password $password -Description $description
    $createdUser = $true
    $usersGroup = Get-LocalGroup -SID 'S-1-5-32-545'
    if (-not (Get-LocalGroupMember -Group $usersGroup | Where-Object { $_.SID -eq $user.SID })) {
        Add-LocalGroupMember -Group $usersGroup -Member $user
    }
    $admins = Get-LocalGroup -SID 'S-1-5-32-544'
    if (Get-LocalGroupMember -Group $admins | Where-Object { $_.SID -eq $user.SID }) { throw 'The new user unexpectedly has administrator rights.' }
    New-Item -ItemType Directory -Path $installDir | Out-Null
    $createdDir = $true
    Copy-Item -LiteralPath $source -Destination $destination
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $identity
    $action = New-ScheduledTaskAction -Execute $destination -Argument '--tv-account' -WorkingDirectory $installDir
    $principal = New-ScheduledTaskPrincipal -UserId $identity -LogonType Interactive -RunLevel Limited
    $settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew
    Register-ScheduledTask -TaskName $taskName -TaskPath '\' -Action $action -Trigger $trigger -Principal $principal -Settings $settings | Out-Null
    $createdTask = $true
    Write-Host "$accountName created. Sign out of Windows and select $accountName."
} catch {
    if ($createdTask) { Unregister-ScheduledTask -TaskName $taskName -TaskPath '\' -Confirm:$false -ErrorAction SilentlyContinue }
    if ($createdUser) { Remove-LocalUser -Name $accountName -ErrorAction SilentlyContinue }
    if ($createdDir) { Remove-Item -LiteralPath $installDir -Recurse -Force -ErrorAction SilentlyContinue }
    throw
} finally { $password.Dispose() }
