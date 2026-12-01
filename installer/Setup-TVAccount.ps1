#Requires -Version 5.1
#Requires -RunAsAdministrator
[CmdletBinding(SupportsShouldProcess=$true)]
param(
    [Parameter(Mandatory=$true)]
    [ValidateScript({ Test-Path -LiteralPath $_ -PathType Leaf })]
    [string]$Executable,
    [switch]$Gui
)
$ErrorActionPreference = 'Stop'
$setupLog = Join-Path $env:LOCALAPPDATA 'NovaTV-account-setup.log'
trap { $message = $_.Exception.Message; Set-Content -LiteralPath $setupLog -Value $message -Encoding UTF8 -ErrorAction SilentlyContinue; Write-Host $message -ForegroundColor Red; Write-Host "Details: $setupLog"; if ($Gui) { try { [void][System.Windows.Forms.MessageBox]::Show($message,'NovaTV setup error','OK','Error') } catch {} }; exit 1 }
if (-not [Environment]::Is64BitProcess) { throw 'Use 64-bit Windows PowerShell.' }
$source = (Resolve-Path -LiteralPath $Executable).Path
if ([IO.Path]::GetExtension($source) -ne '.exe') { throw 'Select the bundled NovaTV executable.' }


if ($Gui) {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing
    [System.Windows.Forms.Application]::EnableVisualStyles()
}
function Confirm-Step([string]$Title,[string]$Message,[string]$Phrase) {
    if (-not $Gui) { return ((Read-Host "Type $Phrase to continue") -ieq $Phrase) }
    return ([System.Windows.Forms.MessageBox]::Show($Message,$Title,'OKCancel','Information') -eq 'OK')
}
function Get-TVPassword([string]$Name) {
    if (-not $Gui) { return (Read-Host "Choose a password for $Name" -AsSecureString) }
    $form = New-Object System.Windows.Forms.Form
    $form.Text = 'NovaTV | Create your TV account'
    $form.ClientSize = [Drawing.Size]::new(460,305)
    $form.StartPosition = 'CenterScreen'
    $form.FormBorderStyle = 'FixedDialog'
    $form.MaximizeBox = $false
    $form.MinimizeBox = $false
    $form.TopMost = $true
    $form.Font = [Drawing.Font]::new('Segoe UI',10)
    $form.BackColor = [Drawing.Color]::FromArgb(24,27,34)
    $form.ForeColor = [Drawing.Color]::White
    $label = New-Object Windows.Forms.Label
    $label.Text = "Create Windows account: $Name"
    $label.Font = [Drawing.Font]::new('Segoe UI',16,[Drawing.FontStyle]::Bold)
    $label.Location = [Drawing.Point]::new(20,18)
    $label.Size = [Drawing.Size]::new(420,34)
    $form.Controls.Add($label)
    $hint = New-Object Windows.Forms.Label
    $hint.Text = 'Choose a password for signing in to Windows. Your normal account stays unchanged.'
    $hint.Location = [Drawing.Point]::new(20,60)
    $hint.Size = [Drawing.Size]::new(420,44)
    $form.Controls.Add($hint)
    $passwordLabel = New-Object Windows.Forms.Label
    $passwordLabel.Text = 'Password'
    $passwordLabel.Location = [Drawing.Point]::new(20,108)
    $passwordLabel.AutoSize = $true
    $form.Controls.Add($passwordLabel)
    $passwordBox = New-Object Windows.Forms.TextBox
    $passwordBox.Location = [Drawing.Point]::new(20,134)
    $passwordBox.Size = [Drawing.Size]::new(420,27)
    $passwordBox.UseSystemPasswordChar = $true
    $form.Controls.Add($passwordBox)
    $confirmLabel = New-Object Windows.Forms.Label
    $confirmLabel.Text = 'Confirm password'
    $confirmLabel.Location = [Drawing.Point]::new(20,172)
    $confirmLabel.AutoSize = $true
    $form.Controls.Add($confirmLabel)
    $confirmBox = New-Object Windows.Forms.TextBox
    $confirmBox.Location = [Drawing.Point]::new(20,198)
    $confirmBox.Size = [Drawing.Size]::new(420,27)
    $confirmBox.UseSystemPasswordChar = $true
    $form.Controls.Add($confirmBox)
    $ok = New-Object Windows.Forms.Button
    $ok.Text = 'Create account'
    $ok.Location = [Drawing.Point]::new(285,250)
    $ok.Size = [Drawing.Size]::new(155,35)
    $ok.BackColor = [Drawing.Color]::FromArgb(220,230,245)
    $ok.ForeColor = [Drawing.Color]::FromArgb(24,27,34)
    $ok.FlatStyle = 'Flat'
    $ok.Add_Click({
        if ($passwordBox.Text.Length -lt 1 -or $passwordBox.Text -cne $confirmBox.Text) {
            [void][Windows.Forms.MessageBox]::Show($form,'Enter the same nonempty password in both fields.','Check password','OK','Warning')
        } else { $form.DialogResult = 'OK'; $form.Close() }
    })
    $form.Controls.Add($ok)
    $cancel = New-Object Windows.Forms.Button
    $cancel.Text = 'Cancel'
    $cancel.Location = [Drawing.Point]::new(175,250)
    $cancel.Size = [Drawing.Size]::new(100,35)
    $cancel.DialogResult = 'Cancel'
    $form.Controls.Add($cancel)
    $form.AcceptButton = $ok
    $form.CancelButton = $cancel
    try {
        if ($form.ShowDialog() -ne 'OK') { return $null }
        return (ConvertTo-SecureString $passwordBox.Text -AsPlainText -Force)
    } finally { $passwordBox.Clear(); $confirmBox.Clear(); $form.Dispose() }
}
function Choose-ExistingAccount {
    if (-not $Gui) { return (Read-Host 'TV exists. Type UPDATE to update it, NEW to create TV2, or CANCEL') }
    $answer = [Windows.Forms.MessageBox]::Show('TV already exists. Yes: update the existing NovaTV account. No: create a separate TV2 account. Cancel: leave everything unchanged.','NovaTV account setup','YesNoCancel','Question')
    if ($answer -eq 'Yes') { return 'UPDATE' }
    if ($answer -eq 'No') { return 'NEW' }
    return 'CANCEL'
}

function Test-WebView2 {
    $key = 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    $pv = (Get-ItemProperty -LiteralPath $key -Name pv -ErrorAction SilentlyContinue).pv
    $v = $null
    return ([version]::TryParse($pv,[ref]$v) -and $v -gt [version]'0.0.0.0')
}
function Confirm-WebView2 {
    if (Test-WebView2) { return }
    Write-Host 'The machine-wide Microsoft WebView2 Runtime is missing. NovaTV needs it to host streaming services.'
    if (-not (Confirm-Step 'Microsoft WebView2' 'NovaTV requires Microsoft WebView2. Click OK to install the official Microsoft runtime.' 'INSTALL')) { exit 2 }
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
    $choice = Choose-ExistingAccount
    if ($choice -ieq 'UPDATE') { $upgrade = $true }
    elseif ($choice -ieq 'NEW') { $accountName = 'TV2' }
    else { exit 2 }
}
$taskBase = "NovaTV - $accountName"
$root = Join-Path $env:ProgramFiles "NovaTV-$accountName"
$identity = "$env:COMPUTERNAME\$accountName"
$description = 'NovaTV standard television account'
function PrincipalSid($id) {
    try { return ([System.Security.Principal.NTAccount]::new($id)).Translate([System.Security.Principal.SecurityIdentifier]).Value }
    catch { return $id }
}
$managed = @(Get-ScheduledTask -TaskPath '\' | Where-Object {
    ($_.TaskName -eq $taskBase -or $_.TaskName -like "$taskBase - *") -and
    @($_.Actions).Count -eq 1 -and
    $_.Actions[0].Execute -match ('^' + [regex]::Escape($root) + '(?:-[a-f0-9]{12})?\\novatv\.exe$')
})
if ($upgrade) {
    $active = @($managed | Where-Object { $_.State -ne 'Disabled' -and (PrincipalSid $_.Principal.UserId) -eq $existing.SID.Value })
    if ($existing.Description -ne $description -or $active.Count -ne 1) { throw 'No unique managed NovaTV installation found. Choose NEW instead.' }
    $task = $active[0]
    $destination = $task.Actions[0].Execute
    $installDir = Split-Path -Parent $destination
    if (-not (Test-Path -LiteralPath $destination -PathType Leaf)) { throw 'NovaTV executable missing.' }
    if (((Get-Item -LiteralPath $installDir).Attributes -band [IO.FileAttributes]::ReparsePoint) -or ((Get-Item -LiteralPath $destination).Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unexpected redirected install path.' }
    if ($task.State -eq 'Running' -or (Get-CimInstance Win32_Process -Filter "Name='novatv.exe'" | Where-Object { $_.ExecutablePath -eq $destination })) { throw 'Sign out of TV before updating.' }
    if (-not $PSCmdlet.ShouldProcess($destination,'Update NovaTV')) { exit 2 }
    if (-not (Confirm-Step 'Update NovaTV' 'Update the existing TV installation without changing its password or files?' 'UPDATE TV')) { exit 2 }
    Confirm-WebView2
    $stage = Join-Path $installDir ('stage-' + [guid]::NewGuid().ToString('N') + '.tmp')
    $backup = Join-Path $installDir ('backup-' + [guid]::NewGuid().ToString('N') + '.bak')
    try {
        Copy-Item -LiteralPath $source -Destination $stage
        [IO.File]::Replace($stage,$destination,$backup)
        try {
            $action = New-ScheduledTaskAction -Execute $destination -Argument '--tv-account' -WorkingDirectory $installDir
            Set-ScheduledTask -TaskName $task.TaskName -TaskPath '\' -Action $action | Out-Null
        } catch { [IO.File]::Replace($backup,$destination,$null); throw }
        Remove-Item -LiteralPath $backup -Force -ErrorAction SilentlyContinue
    } finally { Remove-Item -LiteralPath $stage -Force -ErrorAction SilentlyContinue }
    Write-Host 'TV updated without deleting your account or files.'
    exit 0
}

if (Get-LocalUser -Name $accountName -ErrorAction SilentlyContinue) { throw "$accountName already exists. Nothing changed." }
# Use unique paths for fresh installs; never delete existing folders or overwrite tasks.
$suffix = [guid]::NewGuid().ToString('N').Substring(0,12)
$installDir = "$root-$suffix"
$taskName = "$taskBase - $suffix"
$destination = Join-Path $installDir 'novatv.exe'
$oldTasks = @($managed | Where-Object {
    $_.State -ne 'Disabled' -and
    ($_.Principal.UserId -eq $identity -or $_.Principal.UserId -eq $accountName -or
      ($_.Principal.UserId -match '^S-1-5-21-' -and -not (Get-LocalUser -SID $_.Principal.UserId -ErrorAction SilentlyContinue)))
})
Write-Host "Creating a new standard account: $accountName"
Write-Host 'Existing files and other Windows accounts will be preserved.'
if ($oldTasks.Count) { Write-Host 'Recognized orphan NovaTV startup tasks will be disabled, not deleted.' }
if (-not $PSCmdlet.ShouldProcess($accountName,'Create local account and startup task')) { exit 2 }
if (-not $Gui -and -not (Confirm-Step 'Create account' "Create a standard Windows account named $accountName?" "CREATE $accountName")) { exit 2 }
$password = Get-TVPassword $accountName
if ($null -eq $password) { exit 2 }
if ($password.Length -eq 0) { $password.Dispose(); throw 'A nonempty password is required.' }
Confirm-WebView2
$createdUser = $false
$createdDir = $false
$createdTask = $false
$disabledOld = @()
try {
    foreach ($old in $oldTasks) {
        if ($old.State -eq 'Running') { throw 'Close the old NovaTV process before setup.' }
        Disable-ScheduledTask -TaskName $old.TaskName -TaskPath '\' | Out-Null
        $disabledOld += $old
    }
    $user = New-LocalUser -Name $accountName -Password $password -Description $description
    $createdUser = $true
    $usersGroup = Get-LocalGroup -SID 'S-1-5-32-545'
    if (-not (Get-LocalGroupMember -Group $usersGroup | Where-Object { $_.SID -eq $user.SID })) {
        Add-LocalGroupMember -Group $usersGroup -Member $user
    }
    $admins = Get-LocalGroup -SID 'S-1-5-32-544'
    if (Get-LocalGroupMember -Group $admins | Where-Object { $_.SID -eq $user.SID }) { throw 'New user unexpectedly has admin rights.' }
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
    if ((PrincipalSid $check.Principal.UserId) -ne $user.SID.Value -or $check.Actions[0].Execute -ne $destination) { throw 'Startup task verification failed.' }
    Write-Host "$accountName created. Sign out and select $accountName."
    Set-Content -LiteralPath $setupLog -Value "Success: $accountName; $destination" -Encoding UTF8 -ErrorAction SilentlyContinue
} catch {
    if ($createdTask) { Unregister-ScheduledTask -TaskName $taskName -TaskPath '\' -Confirm:$false -ErrorAction SilentlyContinue }
    if ($createdUser) { Remove-LocalUser -SID $user.SID -ErrorAction SilentlyContinue }
    if ($createdDir) { Remove-Item -LiteralPath $installDir -Recurse -Force -ErrorAction SilentlyContinue }
    foreach ($old in $disabledOld) { Enable-ScheduledTask -TaskName $old.TaskName -TaskPath '\' -ErrorAction SilentlyContinue | Out-Null }
    throw
} finally { $password.Dispose() }

exit 0
