#[cfg(windows)]
mod native {
 use std::{sync::{Arc,atomic::{AtomicBool,Ordering},mpsc},thread,time::{Instant,Duration}};
 type Handle=isize;
 #[repr(C)] #[derive(Clone,Copy,PartialEq,Eq)] struct Point{x:i32,y:i32}
 #[repr(C)] struct Rect{left:i32,top:i32,right:i32,bottom:i32}
 #[repr(C)] struct Class {style:u32,proc:Option<unsafe extern "system" fn(Handle,u32,usize,isize)->isize>,cls_extra:i32,wnd_extra:i32,instance:Handle,icon:Handle,cursor:Handle,brush:Handle,menu:*const u16,name:*const u16}
 #[repr(C)] struct Msg {hwnd:Handle,msg:u32,wparam:usize,lparam:isize,time:u32,pt:Point,private:u32}
 #[repr(C)] struct Paint {dc:Handle,erase:i32,rect:Rect,restore:i32,update:i32,reserved:[u8;32]}
 #[link(name="kernel32")] extern "system" {fn GetModuleHandleW(name:*const u16)->Handle;}
 #[link(name="user32")] extern "system" {
 fn RegisterClassW(class:*const Class)->u16;
 fn UnregisterClassW(name:*const u16,instance:Handle)->i32;
 fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:Handle,menu:Handle,instance:Handle,param:*mut std::ffi::c_void)->Handle;
 fn DestroyWindow(hwnd:Handle)->i32;
 fn DefWindowProcW(hwnd:Handle,msg:u32,wparam:usize,lparam:isize)->isize;
 fn SetLayeredWindowAttributes(hwnd:Handle,key:u32,alpha:u8,flags:u32)->i32;
 fn GetCursorPos(point:*mut Point)->i32;
 fn SetWindowPos(hwnd:Handle,after:Handle,x:i32,y:i32,w:i32,h:i32,flags:u32)->i32;
 fn ShowWindow(hwnd:Handle,cmd:i32)->i32;
 fn PeekMessageW(msg:*mut Msg,hwnd:Handle,min:u32,max:u32,remove:u32)->i32;
 fn TranslateMessage(msg:*const Msg)->i32;
 fn DispatchMessageW(msg:*const Msg)->isize;
 fn BeginPaint(hwnd:Handle,paint:*mut Paint)->Handle;
 fn EndPaint(hwnd:Handle,paint:*const Paint)->i32;
 fn FillRect(dc:Handle,rect:*const Rect,brush:Handle)->i32;
 fn InvalidateRect(hwnd:Handle,rect:*const Rect,erase:i32)->i32;
 fn SetThreadDpiAwarenessContext(context:Handle)->Handle;
 }
 #[link(name="gdi32")] extern "system" {
 fn GetStockObject(index:i32)->Handle;
 fn SelectObject(dc:Handle,obj:Handle)->Handle;
 fn CreatePen(style:i32,width:i32,color:u32)->Handle;
 fn Ellipse(dc:Handle,left:i32,top:i32,right:i32,bottom:i32)->i32;
 fn DeleteObject(obj:Handle)->i32;
 }
 unsafe extern "system" fn window_proc(hwnd:Handle,msg:u32,w:usize,l:isize)->isize {
 match msg {
  0x84=>-1, // HTTRANSPARENT
  0x21=>3, // MA_NOACTIVATE
  0x0f=>{
   let mut paint:Paint=std::mem::zeroed();let dc=BeginPaint(hwnd,&mut paint);
   if dc!=0{
    FillRect(dc,&Rect{left:0,top:0,right:48,bottom:48},GetStockObject(4));
    let old_brush=SelectObject(dc,GetStockObject(5));
    for (offset,width,color) in [(3,2,0x444444),(7,1,0xaaaaaa),(9,2,0xffffff)]{
     let pen=CreatePen(0,width,color);if pen!=0{let old=SelectObject(dc,pen);Ellipse(dc,offset,offset,48-offset,48-offset);SelectObject(dc,old);DeleteObject(pen);}
    }
    SelectObject(dc,old_brush);
   }
   EndPaint(hwnd,&paint);0
  },
  _=>DefWindowProcW(hwnd,msg,w,l)
 }
 }
 pub struct Overlay{stop:Arc<AtomicBool>}
 impl Drop for Overlay{fn drop(&mut self){self.stop.store(true,Ordering::Relaxed);}}
 impl Overlay{
  pub fn start()->Result<Self,String>{
   let stop=Arc::new(AtomicBool::new(false));let flag=stop.clone();let (tx,rx)=mpsc::sync_channel(1);
   thread::spawn(move||unsafe{
    SetThreadDpiAwarenessContext(-4);
    let name:Vec<u16>="NovaTV.PointerHalo".encode_utf16().chain(Some(0)).collect();
    let instance=GetModuleHandleW(std::ptr::null());
    let class=Class{style:0,proc:Some(window_proc),cls_extra:0,wnd_extra:0,instance,icon:0,cursor:0,brush:GetStockObject(4),menu:std::ptr::null(),name:name.as_ptr()};
    if RegisterClassW(&class)==0{let _=tx.send(Err("Pointer overlay registration failed".into()));return;}
    let hwnd=CreateWindowExW(0x00080000|0x00000020|0x00000008|0x00000080|0x08000000,name.as_ptr(),name.as_ptr(),0x80000000,0,0,48,48,0,0,instance,std::ptr::null_mut());
    if hwnd==0 || SetLayeredWindowAttributes(hwnd,0,255,1)==0{
     if hwnd!=0{DestroyWindow(hwnd);}UnregisterClassW(name.as_ptr(),instance);
     let _=tx.send(Err("Pointer overlay creation failed".into()));return;
    }
    let _=tx.send(Ok(()));let mut previous=Point{x:i32::MIN,y:i32::MIN};let mut last=Instant::now();let mut visible=false;
    while !flag.load(Ordering::Relaxed){
     let mut msg:Msg=std::mem::zeroed();while PeekMessageW(&mut msg,0,0,0,1)!=0{TranslateMessage(&msg);DispatchMessageW(&msg);}
     let mut p=Point{x:0,y:0};
     if GetCursorPos(&mut p)!=0 && p!=previous {previous=p;last=Instant::now();SetWindowPos(hwnd,-1,p.x-24,p.y-24,48,48,0x10|0x40);if !visible{InvalidateRect(hwnd,std::ptr::null(),1);}visible=true;}
     if visible&&last.elapsed()>Duration::from_millis(1500){ShowWindow(hwnd,0);visible=false;}
     thread::sleep(Duration::from_millis(16));
    }
    DestroyWindow(hwnd);UnregisterClassW(name.as_ptr(),instance);
   });
   match rx.recv_timeout(Duration::from_secs(2)){Ok(Ok(()))=>Ok(Self{stop}),Ok(Err(e))=>Err(e),Err(_)=>{stop.store(true,Ordering::Relaxed);Err("Pointer overlay startup timed out".into())}}
  }
 }
}
#[cfg(windows)]pub use native::Overlay;
#[cfg(not(windows))]pub struct Overlay;
#[cfg(not(windows))]impl Overlay{pub fn start()->Result<Self,String>{Err("Windows only".into())}}
