#[cfg(windows)]
pub fn launch(name:&str)->Result<(),String>{
 use std::{os::windows::process::CommandExt,process::Command};
 // Only known catalog labels are used; never interpolate remote or user input into PowerShell.
 let name=match name{
 "Netflix"=>"Netflix","YouTube"=>"YouTube","DELTA TV"=>"DELTA TV","Twitch"=>"Twitch","Disney+"=>"Disney+","Prime Video"=>"Prime Video","Spotify"=>"Spotify","Pathé Thuis"=>"Pathé Thuis","Videoland"=>"Videoland","Apple TV"=>"Apple TV",_=>return Err("Unknown app".into())};
 let script=format!("$a = @(Get-StartApps | Where-Object {{ $_.Name -eq '{}' }}); if ($a.Count -ne 1) {{ exit 2 }}; Start-Process explorer.exe -ArgumentList ('shell:AppsFolder\\' + $a[0].AppID)",name);
 let status=Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",&script]).creation_flags(0x08000000).status().map_err(|e|e.to_string())?;
 if status.success(){Ok(())}else{Err(format!("{name}: no unique installed Windows app found. Install a supported app first. No browser fallback."))}
}
#[cfg(not(windows))]
pub fn launch(_: &str)->Result<(),String>{Err("Windows app launch is unavailable on this platform".into())}

#[cfg(windows)]
pub fn store(name:&str)->Result<(),String>{
 use std::process::Command;
 let query=match name{
 "Netflix"=>"Netflix","YouTube"=>"YouTube","DELTA TV"=>"DELTA%20TV","Twitch"=>"Twitch","Disney+"=>"Disney%2B","Prime Video"=>"Prime%20Video","Spotify"=>"Spotify","Pathé Thuis"=>"Path%C3%A9%20Thuis","Videoland"=>"Videoland","Apple TV"=>"Apple%20TV",_=>return Err("Unknown app".into())};
 Command::new("explorer.exe").arg(format!("ms-windows-store://search/?query={query}")).spawn().map(|_|()).map_err(|e|e.to_string())
}
#[cfg(not(windows))]
pub fn store(_: &str)->Result<(),String>{Err("Microsoft Store is available only on Windows".into())}
