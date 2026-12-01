#[cfg(windows)]
mod native {
 #[link(name="user32")]
 extern "system" {
 fn keybd_event(vk:u8,scan:u8,flags:u32,extra:usize);
 fn mouse_event(flags:u32,dx:i32,dy:i32,data:u32,extra:usize);
 fn PostMessageW(hwnd:isize,msg:u32,wparam:usize,lparam:isize)->i32;
 }
 #[link(name="kernel32")]
 extern "system" {fn SetThreadExecutionState(flags:u32)->u32;}
 pub fn awake(){unsafe{SetThreadExecutionState(0x80000001);}}
 pub fn key(vk:u8){unsafe{keybd_event(vk,0,0,0);keybd_event(vk,0,2,0);}}
 pub fn pointer(x:i16,y:i16){unsafe{mouse_event(1,x as i32,y as i32,0,0);}}
 pub fn click(){unsafe{mouse_event(2,0,0,0,0);mouse_event(4,0,0,0,0);}}
 pub fn screen_off(){unsafe{PostMessageW(0xffff,0x0112,0xf170,2);}}
 pub fn screen_on(){unsafe{PostMessageW(0xffff,0x0112,0xf170,-1);}}
}
#[cfg(windows)]
pub fn apply(c:&crate::remote::Command)->bool {
 use crate::remote::Command::*;
 match c {VolumeUp=>native::key(0xaf),VolumeDown=>native::key(0xae),Mute=>native::key(0xad),Pointer(x,y)=>native::pointer(*x,*y),Click=>native::click(),Select=>native::key(0x0d),Left=>native::key(0x25),Up=>native::key(0x26),Right=>native::key(0x27),Down=>native::key(0x28),Back=>native::key(0x1b),Digit(n)=>native::key(0x30+*n),Screen=>native::screen_off(),_=>return false};true
}
#[cfg(not(windows))]
pub fn apply(_: &crate::remote::Command)->bool {false}

#[cfg(windows)]pub fn keep_awake(){native::awake();}
#[cfg(not(windows))]pub fn keep_awake(){}

#[cfg(windows)]pub fn wake_screen(){native::screen_on();}
#[cfg(not(windows))]pub fn wake_screen(){}

#[cfg(windows)]
pub fn nova_foreground()->bool{
 #[link(name="user32")]extern "system"{fn GetForegroundWindow()->isize;fn GetWindowThreadProcessId(hwnd:isize,pid:*mut u32)->u32;}
 let mut pid=0u32;
 unsafe{let hwnd=GetForegroundWindow();if hwnd==0{return false;}GetWindowThreadProcessId(hwnd,&mut pid);}
 pid==std::process::id()
}
#[cfg(not(windows))]pub fn nova_foreground()->bool{false}
