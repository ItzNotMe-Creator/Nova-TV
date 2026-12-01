#[cfg(windows)]
mod native {
 #[link(name="user32")]
 extern "system" {
 fn keybd_event(vk:u8,scan:u8,flags:u32,extra:usize);
 fn mouse_event(flags:u32,dx:i32,dy:i32,data:u32,extra:usize);
 fn PostMessageW(hwnd:isize,msg:u32,wparam:usize,lparam:isize)->i32;
 }
 pub fn key(vk:u8){unsafe{keybd_event(vk,0,0,0);keybd_event(vk,0,2,0);}}
 pub fn pointer(x:i16,y:i16){unsafe{mouse_event(1,x as i32,y as i32,0,0);}}
 pub fn click(){unsafe{mouse_event(2,0,0,0,0);mouse_event(4,0,0,0,0);}}
 pub fn screen_off(){unsafe{PostMessageW(0xffff,0x0112,0xf170,2);}}
}
#[cfg(windows)]
pub fn apply(c:&crate::remote::Command)->bool {
 use crate::remote::Command::*;
 match c {VolumeUp=>native::key(0xaf),VolumeDown=>native::key(0xae),Mute=>native::key(0xad),Pointer(x,y)=>native::pointer(*x,*y),Select=>native::click(),Screen=>native::screen_off(),_=>return false};true
}
#[cfg(not(windows))]
pub fn apply(_: &crate::remote::Command)->bool {false}
