#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Availability{Checking,Available,Missing,BrowserShortcut,Ambiguous,Unknown}
impl Availability{pub fn label(&self)->&'static str{match self{Self::Checking=>"Checking…",Self::Available=>"Ready to open",Self::Missing=>"Not installed",Self::BrowserShortcut=>"Web shortcut only",Self::Ambiguous=>"Multiple matches",Self::Unknown=>"Could not check"}}}
const NAMES:[&str;10]=["DELTA TV","Twitch","YouTube","Netflix","Disney+","Prime Video","Spotify","Pathé Thuis","Videoland","Apple TV"];
fn browser_id(id:&str)->bool{let s=id.to_ascii_lowercase();s.contains("chrome")||s.contains("msedge")||s.contains("microsoftedge")||s.contains("webapp")||s.contains("firefox")||s.contains("brave")}
fn match_name(n:&str,registered:&str)->bool{
 let name=registered.trim();
 name.eq_ignore_ascii_case(n)||(n=="DELTA TV"&&name.eq_ignore_ascii_case("DELTA Interactieve TV"))||(n=="Spotify"&&["Spotify Music","Spotify - Music and Podcasts","Spotify – Music and Podcasts","Spotify - Muziek en podcasts"].iter().any(|a|name.eq_ignore_ascii_case(a)))||(n=="Prime Video"&&["Amazon Prime Video","Prime Video for Windows","Prime Video voor Windows"].iter().any(|a|name.eq_ignore_ascii_case(a)))
}
#[cfg(windows)]
fn registered()->Result<Vec<(String,String)>,String>{
 use std::{os::windows::process::CommandExt,process::Command};
 let script="[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); Get-StartApps | ForEach-Object { if ($_.Name -and $_.AppID) { [Console]::WriteLine(($_.Name + [char]9 + $_.AppID)) } }";
 let out=Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",script]).creation_flags(0x08000000).output().map_err(|e|e.to_string())?;
 if !out.status.success(){return Err("Windows application lookup failed".into());}
 Ok(String::from_utf8_lossy(&out.stdout).lines().filter_map(|line|line.split_once('\t').map(|(name,id)|(name.trim().to_owned(),id.trim().to_owned()))).collect())
}
#[cfg(not(windows))]
fn registered()->Result<Vec<(String,String)>,String>{Err("Windows only".into())}
fn classify<'a>(name:&str,entries:&'a [(String,String)])->(Availability,Option<&'a str>){
 let mut matches=entries.iter().filter(|(n,_)|match_name(name,n)).map(|(_,id)|id.as_str()).collect::<Vec<_>>();
 matches.sort_unstable();matches.dedup();
 let native=matches.iter().copied().filter(|id|!browser_id(id)).collect::<Vec<_>>();
 match native.as_slice(){[id]=>(Availability::Available,Some(*id)),[] if !matches.is_empty()=>(Availability::BrowserShortcut,None),[]=>(Availability::Missing,None),_=>(Availability::Ambiguous,None)}
}
pub fn scan()->[Availability;11]{
 let mut status=std::array::from_fn(|_|Availability::Unknown);status[0]=Availability::Available;
 if let Ok(entries)=registered(){for (i,n) in NAMES.iter().enumerate(){status[i+1]=classify(n,&entries).0;}}
 status
}
#[cfg(windows)]
pub fn launch(name:&str)->Result<(),String>{
 use std::process::Command;
 if !NAMES.contains(&name){return Err("Unknown app".into());}
 let entries=registered()?;
 let (status,id)=classify(name,&entries);
 let id=id.ok_or_else(||format!("{name}: {}. No browser fallback.",status.label()))?;
 if id.contains('\0')||id.contains('\n')||id.contains('\r'){return Err("Invalid application registration".into());}
 Command::new("explorer.exe").arg(format!("shell:AppsFolder\\{id}")).spawn().map(|_|()).map_err(|e|e.to_string())
}
#[cfg(not(windows))]
pub fn launch(_: &str)->Result<(),String>{Err("Windows app launch is unavailable on this platform".into())}
pub fn install_id(name:&str)->Option<&'static str>{
 match name{"Spotify"=>Some("9NCBCSZSJRSB"),"Apple TV"=>Some("9NM4T8B9JQZ1"),_=>None}
}
#[cfg(windows)]
pub fn install(name:&str)->Result<(),String>{
 use std::{os::windows::process::CommandExt,process::{Command,Stdio},time::{Duration,Instant}};
 let id=install_id(name).ok_or_else(||format!("{name}: no verified direct installer configured."))?;
 let dir=std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).ok_or("Local application data unavailable")?.join("NovaTV");
 std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
 let log=dir.join(format!("install-{id}.log"));
 let stdout=std::fs::File::create(&log).map_err(|e|e.to_string())?;
 let stderr=stdout.try_clone().map_err(|e|e.to_string())?;
 let mut child=Command::new("winget.exe").args(["install","--id",id,"--exact","--source","msstore","--silent","--disable-interactivity","--accept-source-agreements","--accept-package-agreements"]).stdin(Stdio::null()).stdout(Stdio::from(stdout)).stderr(Stdio::from(stderr)).creation_flags(0x08000000).spawn().map_err(|e|format!("Cannot start Windows App Installer: {e}"))?;
 let started=Instant::now();
 loop{
  match child.try_wait().map_err(|e|e.to_string())?{
   Some(status) if status.success()=>return Ok(()),
   Some(status)=>return Err(format!("Installation failed ({status}). Details: {}",log.display())),
   None if started.elapsed()>Duration::from_secs(900)=>{let _=child.kill();let _=child.wait();return Err(format!("Installation timed out. Check {}",log.display()));},
   None=>std::thread::sleep(Duration::from_millis(300)),
  }
 }
}
#[cfg(not(windows))]
pub fn install(_: &str)->Result<(),String>{Err("Direct installation is available only on Windows".into())}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn approved_install_ids(){assert_eq!(install_id("Spotify"),Some("9NCBCSZSJRSB"));assert_eq!(install_id("YouTube"),None);assert_eq!(install_id("arbitrary"),None);}
 #[test]fn no_web_fallback(){let data=vec![("YouTube".into(),"Chrome._crx_123".into())];assert_eq!(classify("YouTube",&data).0,Availability::BrowserShortcut);}
 #[test]fn registration(){let data=vec![("Spotify Music".into(),"SpotifyAB.SpotifyMusic!App".into())];assert_eq!(classify("Spotify",&data).0,Availability::Available);assert_eq!(classify("Netflix",&data).0,Availability::Missing);}
}
