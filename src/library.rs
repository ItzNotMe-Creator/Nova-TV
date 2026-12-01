use std::path::{Path,PathBuf};
#[derive(Clone,Debug)]
pub struct Video{pub path:PathBuf,pub title:String,pub bytes:u64}
pub fn folder()->Option<PathBuf>{std::env::var_os("USERPROFILE").or_else(||std::env::var_os("HOME")).map(PathBuf::from).map(|p|p.join("Videos"))}
fn video_ext(path:&Path)->bool{path.extension().and_then(|e|e.to_str()).map(|e|matches!(e.to_ascii_lowercase().as_str(),"mp4"|"m4v"|"mkv"|"avi"|"mov"|"wmv"|"webm"|"mpeg"|"mpg")).unwrap_or(false)}
pub fn scan()->Vec<Video>{
 let Some(dir)=folder()else{return Vec::new()};
 let Ok(entries)=std::fs::read_dir(dir)else{return Vec::new()};
 let mut videos=Vec::new();
 for entry in entries.flatten().take(500){
  let path=entry.path();
  if !video_ext(&path){continue;}
  let Ok(meta)=entry.metadata()else{continue;};
  if !meta.is_file(){continue;}
  let title=path.file_stem().and_then(|s|s.to_str()).unwrap_or("Video").to_owned();
  videos.push(Video{path,title,bytes:meta.len()});
 }
 videos.sort_by(|a,b|a.title.to_lowercase().cmp(&b.title.to_lowercase()));videos.truncate(80);videos
}
#[cfg(windows)]
fn shell_open(path:&Path)->Result<(),String>{
 use std::os::windows::ffi::OsStrExt;
 #[link(name="shell32")]extern "system"{fn ShellExecuteW(hwnd:isize,operation:*const u16,file:*const u16,parameters:*const u16,directory:*const u16,show:i32)->isize;}
 let op:Vec<u16>="open".encode_utf16().chain(Some(0)).collect();
 let p:Vec<u16>=path.as_os_str().encode_wide().chain(Some(0)).collect();
 let code=unsafe{ShellExecuteW(0,op.as_ptr(),p.as_ptr(),std::ptr::null(),std::ptr::null(),1)};
 if code>32{Ok(())}else{Err(format!("Windows could not open this file ({code}). Check your default media player."))}
}
#[cfg(not(windows))]
fn shell_open(_: &Path)->Result<(),String>{Err("Local playback is supported on Windows".into())}
pub fn open(video:&Video)->Result<(),String>{if !video.path.is_file()||!video_ext(&video.path){return Err("This video is no longer available.".into());}shell_open(&video.path)}
pub fn open_folder()->Result<(),String>{let dir=folder().ok_or("Videos folder not available")?;std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;shell_open(&dir)}
pub fn size(bytes:u64)->String{if bytes>=1_000_000_000{format!("{:.1} GB",bytes as f64/1e9)}else{format!("{:.0} MB",bytes as f64/1e6)}}
#[cfg(test)]mod tests{use super::*;#[test]fn safe_extensions(){assert!(video_ext(Path::new("movie.MP4")));assert!(!video_ext(Path::new("movie.exe")));assert!(!video_ext(Path::new("movie.mp4.exe")));}}
