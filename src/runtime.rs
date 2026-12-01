use std::path::PathBuf;
use eframe::egui;
pub struct Service{pub url:&'static str,pub key:&'static str,pub domains:&'static [&'static str]}
pub fn service(n:usize)->Option<Service>{
 let (url,key,domains):(&str,&str,&[&str])=match n{
  1=>("https://webtv.delta.nl/","delta",&["delta.nl","deltafiber.nl","deltatv.nl","caiway.nl"]),
  2=>("https://www.twitch.tv/","twitch",&["twitch.tv"]),
  3=>("https://www.youtube.com/","youtube",&["youtube.com","google.com","youtu.be"]),
  4=>("https://www.netflix.com/","netflix",&["netflix.com"]),
  5=>("https://www.disneyplus.com/","disney",&["disneyplus.com","disney.com","mydisney.com","bamgrid.com"]),
  6=>("https://www.primevideo.com/","prime",&["primevideo.com","amazon.com","amazon.nl","amazon.co.uk"]),
  7=>("https://open.spotify.com/","spotify",&["spotify.com","google.com","apple.com","facebook.com"]),
  8=>("https://www.pathe-thuis.nl/","pathe",&["pathe-thuis.nl","pathe.nl"]),
  9=>("https://www.videoland.com/","videoland",&["videoland.com","rtl.nl","rtl.com"]),
  10=>("https://tv.apple.com/","apple",&["apple.com","icloud.com"]),
  _=>return None,
 };Some(Service{url,key,domains})
}
pub fn allowed(n:usize,uri:&str)->bool{
 let Some(s)=service(n)else{return false;};
 let Ok(u)=url::Url::parse(uri)else{return false;};
 if u.scheme()!="https"||!u.username().is_empty()||u.password().is_some()||u.port().is_some_and(|p|p!=443){return false;}
 let Some(host)=u.host_str()else{return false;};
 s.domains.iter().any(|d|host==*d||host.strip_suffix(d).is_some_and(|prefix|prefix.ends_with('.')))
}
// Google explicitly prohibits OAuth inside embedded browsers. Do not impersonate a browser
// or copy cookies from another profile to bypass that restriction.
pub fn google_signin(uri:&str)->bool{
 url::Url::parse(uri).ok().is_some_and(|u|u.scheme()=="https"&&u.host_str()==Some("accounts.google.com"))
}
pub fn direct_signin(n:usize)->Option<&'static str>{match n{7=>Some("https://accounts.spotify.com/en/login"),4=>Some("https://www.netflix.com/login"),_=>None}}
pub fn auth_hint(n:usize)->&'static str{
 match n{
  3=>"Google sign-in is unavailable in this embedded view. YouTube can be browsed signed out.",
  7=>"Use your Spotify email/password or email-code login instead of Continue with Google.",
  _=>"Use the provider's own email/password or device-code sign-in, if offered.",
 }
}
fn data_dir()->PathBuf{std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("NovaTV")}
pub fn prepare_tv_account()->Result<(),String>{
 let path=data_dir().join("modules-v1.txt");
 if !path.exists(){save_modules(&[true;11])?;}
 Ok(())
}
pub fn load_modules()->[bool;11]{
 let mut a=[false;11];a[0]=true;
 if let Ok(s)=std::fs::read_to_string(data_dir().join("modules-v1.txt")){
  if s.len()==11&&s.bytes().all(|b|b==b'0'||b==b'1'){for(i,b)in s.bytes().enumerate(){a[i]=b==b'1';}}
 }
 a[0]=true;a
}
pub fn save_modules(a:&[bool;11])->Result<(),String>{
 let dir=data_dir();std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
 std::fs::write(dir.join("modules-v1.txt"),a.iter().map(|b|if *b{'1'}else{'0'}).collect::<String>()).map_err(|e|e.to_string())
}
#[cfg(windows)]
pub struct Session{
 view:wry::WebView,
 _context:wry::WebContext,
 pub service:usize,
 bounds:(i32,i32,u32,u32),
 events:std::sync::mpsc::Receiver<Event>,
 last_issue:Option<String>,
 pub status:String,
}
#[cfg(windows)]
enum Event{Popup(String),Blocked,GoogleAuth,Loading,Loaded}
#[cfg(windows)]
fn rect(r:egui::Rect,scale:f32)->((i32,i32,u32,u32),wry::Rect){
 let x=(r.min.x*scale).round() as i32;let y=(r.min.y*scale).round() as i32;
 let w=(r.width()*scale).round().max(1.) as u32;let h=(r.height()*scale).round().max(1.) as u32;
 ((x,y,w,h),wry::Rect{position:wry::dpi::PhysicalPosition::new(x,y).into(),size:wry::dpi::PhysicalSize::new(w,h).into()})
}
#[cfg(windows)]
impl Session{
 pub fn open(frame:&eframe::Frame,n:usize,r:egui::Rect,scale:f32)->Result<Self,String>{
  let s=service(n).ok_or("Unknown service")?;
  let folder=data_dir().join("web-profiles").join(s.key);
  std::fs::create_dir_all(&folder).map_err(|e|e.to_string())?;
  let mut context=wry::WebContext::new(Some(folder));
  let (tx,events)=std::sync::mpsc::channel();
  let nav=tx.clone();let popup=tx.clone();let page=tx.clone();
  let (bounds,b)=rect(r,scale);
  let view=wry::WebViewBuilder::with_web_context(&mut context)
   .with_url(s.url).with_bounds(b).with_background_color((12,16,24,255))
   .with_devtools(false).with_autoplay(false)
   .with_navigation_handler(move|uri|{
    if google_signin(&uri){let _=nav.send(Event::GoogleAuth);return false;}
    let ok=allowed(n,&uri)||uri=="about:blank";if !ok{let _=nav.send(Event::Blocked);}ok
   })
   .with_new_window_req_handler(move|uri|{
    let event=if google_signin(&uri){Event::GoogleAuth}else if allowed(n,&uri){Event::Popup(uri)}else{Event::Blocked};
    let _=popup.send(event);false
   })
   .with_download_started_handler(|_,_|false)
   .with_on_page_load_handler(move|event,_|{let _=page.send(match event{wry::PageLoadEvent::Started=>Event::Loading,wry::PageLoadEvent::Finished=>Event::Loaded});})
   .build_as_child(frame).map_err(|e|format!("Could not start embedded WebView2: {e}. Check that Microsoft Edge WebView2 Runtime is installed."))?;
  let _=view.focus();
  Ok(Self{view,_context:context,service:n,bounds,events,last_issue:None,status:"Loading official service…".into()})
 }
 pub fn update(&mut self,r:egui::Rect,scale:f32)->Result<(),String>{
  let (bounds,b)=rect(r,scale);
  if bounds!=self.bounds{self.view.set_bounds(b).map_err(|e|e.to_string())?;self.bounds=bounds;}
  for e in self.events.try_iter(){match e{
   Event::Popup(uri)=>{
    // Do not turn authentication popups into top-level navigation, which discards window.opener.
    // Ordinary same-provider links can still be opened through the current page.
    if direct_signin(self.service).is_some_and(|login|uri.split('?').next()==Some(login)){
     if let Err(e)=self.view.load_url(&uri){self.last_issue=Some(e.to_string());}
    }else{
     self.last_issue=Some("This service requested a separate popup. Use direct sign-in or a device code if offered.".into());
    }
   },
   Event::Blocked=>self.last_issue=Some("A redirect outside the approved service was blocked.".into()),
   Event::GoogleAuth=>self.last_issue=Some(auth_hint(self.service).into()),
   Event::Loading=>self.status="Loading…".into(),
   Event::Loaded=>self.status="Page loaded".into(),
  }}
  Ok(())
 }
 pub fn origin(&self)->String{self.view.url().ok().and_then(|u|url::Url::parse(&u).ok()).and_then(|u|u.host_str().map(str::to_owned)).unwrap_or_default()}
 pub fn back(&self){let _=self.view.evaluate_script("history.back()");}
 pub fn reload(&mut self){self.last_issue=None;let _=self.view.reload();}
 pub fn restart(&mut self){self.last_issue=None;if let Some(s)=service(self.service){let _=self.view.load_url(s.url);}}
 pub fn sign_in(&mut self){if let Some(uri)=direct_signin(self.service){self.last_issue=None;if let Err(e)=self.view.load_url(uri){self.last_issue=Some(e.to_string());}}else{self.last_issue=Some(auth_hint(self.service).into());}}
 pub fn issue(&self)->Option<&str>{self.last_issue.as_deref()}
 pub fn clear_issue(&mut self){self.last_issue=None;}
 pub fn focus(&self){let _=self.view.focus();}
 pub fn close(&self){let _=self.view.set_visible(false);let _=self.view.focus_parent();}
}
#[cfg(not(windows))]
pub struct Session{pub service:usize,pub status:String}
#[cfg(not(windows))]
impl Session{
 pub fn open(_: &eframe::Frame,_:usize,_:egui::Rect,_:f32)->Result<Self,String>{Err("The embedded runtime is Windows-only.".into())}
 pub fn update(&mut self,_:egui::Rect,_:f32)->Result<(),String>{Ok(())}
 pub fn origin(&self)->String{String::new()}
 pub fn back(&self){} pub fn reload(&mut self){} pub fn restart(&mut self){} pub fn sign_in(&mut self){} pub fn issue(&self)->Option<&str>{None} pub fn clear_issue(&mut self){} pub fn focus(&self){} pub fn close(&self){}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn all_catalog_modules(){for n in 1..=10{let s=service(n).unwrap();assert!(allowed(n,s.url));}assert!(service(0).is_none());}
 #[test]fn google_login_is_distinguished(){assert!(google_signin("https://accounts.google.com/o/oauth2/v2/auth"));assert!(!google_signin("https://accounts.google.com.example.org/"));assert!(!google_signin("https://www.youtube.com/"));assert!(auth_hint(7).contains("Spotify"));assert!(allowed(7,direct_signin(7).unwrap()));assert!(allowed(4,direct_signin(4).unwrap()));}
 #[test]fn navigation_boundary(){assert!(allowed(3,"https://accounts.google.com/"));assert!(!allowed(3,"https://youtube.com.evil.example"));assert!(!allowed(3,"https://evilyoutube.com"));assert!(!allowed(3,"http://youtube.com"));assert!(!allowed(3,"file:///C:/Windows/"));assert!(!allowed(3,"https://evil.example@youtube.com/"));assert!(!allowed(3,"https://youtube.com:8080/"));}
}

#[cfg(all(test,windows))]
mod windows_smoke{
 use raw_window_handle::{HasWindowHandle,WindowHandle,HandleError,RawWindowHandle,Win32WindowHandle};
 use std::{num::NonZeroIsize,time::{Duration,Instant},sync::mpsc};
 #[repr(C)]struct Point{x:i32,y:i32}
 #[repr(C)]struct Msg{hwnd:isize,msg:u32,wparam:usize,lparam:isize,time:u32,pt:Point,private:u32}
 #[link(name="user32")]extern "system"{
  fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:isize,menu:isize,instance:isize,param:*mut std::ffi::c_void)->isize;
  fn DestroyWindow(hwnd:isize)->i32;
  fn PeekMessageW(msg:*mut Msg,hwnd:isize,min:u32,max:u32,remove:u32)->i32;
  fn TranslateMessage(msg:*const Msg)->i32;
  fn DispatchMessageW(msg:*const Msg)->isize;
 }
 #[link(name="kernel32")]extern "system"{fn GetModuleHandleW(name:*const u16)->isize;}
 struct Parent(NonZeroIsize);
 impl HasWindowHandle for Parent{
  fn window_handle(&self)->Result<WindowHandle<'_>,HandleError>{
   let h=Win32WindowHandle::new(self.0);
   Ok(unsafe{WindowHandle::borrow_raw(RawWindowHandle::Win32(h))})
  }
 }
 impl Drop for Parent{fn drop(&mut self){unsafe{DestroyWindow(self.0.get());}}}
 fn pump(){unsafe{let mut msg:Msg=std::mem::zeroed();while PeekMessageW(&mut msg,0,0,0,1)!=0{TranslateMessage(&msg);DispatchMessageW(&msg);}}}
 #[test]#[ignore="Requires installed WebView2 Runtime and a Windows desktop session"]
 fn webview_child_smoke(){
  let class:Vec<u16>="STATIC".encode_utf16().chain(Some(0)).collect();
  let title:Vec<u16>="NovaTV runtime smoke".encode_utf16().chain(Some(0)).collect();
  let hwnd=unsafe{CreateWindowExW(0,class.as_ptr(),title.as_ptr(),0x10cf0000,40,40,800,600,0,0,GetModuleHandleW(std::ptr::null()),std::ptr::null_mut())};
  let parent=Parent(NonZeroIsize::new(hwnd).expect("Could not create native parent HWND"));
  let profile=std::env::temp_dir().join(format!("NovaTV-Smoke-{}",std::process::id()));
  let mut context=wry::WebContext::new(Some(profile.clone()));
  let (loaded,rx)=mpsc::channel();
  let view=wry::WebViewBuilder::with_web_context(&mut context)
   .with_bounds(wry::Rect{position:wry::dpi::PhysicalPosition::new(0,40).into(),size:wry::dpi::PhysicalSize::new(640,480).into()})
   .with_html("<!doctype html><html><head><title>NovaTV runtime ready</title></head><body><h1>NovaTV embedded test</h1></body></html>")
   .with_on_page_load_handler(move|event,_|{if matches!(event,wry::PageLoadEvent::Finished){let _=loaded.send(());}})
   .with_new_window_req_handler(|_|false)
   .build_as_child(&parent).expect("WebView2 child creation failed");
  let start=Instant::now();
  loop{pump();if rx.try_recv().is_ok(){break;}assert!(start.elapsed()<Duration::from_secs(25),"Embedded page did not load");std::thread::sleep(Duration::from_millis(10));}
  let (tx,rx)=mpsc::channel();view.evaluate_script_with_callback("document.title",move|value|{let _=tx.send(value);}).unwrap();
  let start=Instant::now();let value=loop{pump();if let Ok(v)=rx.try_recv(){break v;}assert!(start.elapsed()<Duration::from_secs(15),"Embedded DOM did not respond");std::thread::sleep(Duration::from_millis(10));};
  assert_eq!(value,"\"NovaTV runtime ready\"");
  view.set_visible(false).unwrap();drop(view);drop(context);drop(parent);
  let _=std::fs::remove_dir_all(profile);
  println!("Verified real WebView2 child creation, HTML loading, DOM response and close.");
 }
}
