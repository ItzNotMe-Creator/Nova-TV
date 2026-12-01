mod platform;
mod overlay;
mod apps;
mod pairing;
mod remote;
use eframe::egui::{self, Color32, RichText, Stroke};
const APPS: [(&str,[u8;3]);8] = [("Apps",[49,52,61]),("DELTA TV",[0,112,215]),("Twitch",[100,35,210]),("YouTube",[238,238,238]),("Netflix",[25,25,25]),("Disney+",[12,50,91]),("Prime Video",[0,88,150]),("Spotify",[20,150,76])];
struct Tv { page: usize, focus: usize, message: String, started: std::time::Instant, installed: [bool;8], pairing: Option<pairing::Pairing>, overlay: Option<overlay::Overlay> }
impl Default for Tv {fn default()->Self {Self{page:0,focus:0,message:String::new(),started:std::time::Instant::now(),installed:load_apps(),pairing:None,overlay:None}}}
fn prefs_path()->std::path::PathBuf {std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("NovaTV").join("apps.txt")}
fn load_apps()->[bool;8]{let mut result=[true,true,true,true,true,false,false,false];if let Ok(s)=std::fs::read_to_string(prefs_path()){if s.len()==8 && s.bytes().all(|b|b==b'0'||b==b'1'){for(i,b)in s.bytes().enumerate(){result[i]=b==b'1';}}}result[0]=true;result}
fn save_apps(a:&[bool;8])->std::io::Result<()> {let p=prefs_path();if let Some(parent)=p.parent(){std::fs::create_dir_all(parent)?;}std::fs::write(p,a.iter().map(|b|if *b{'1'}else{'0'}).collect::<String>())}
impl Tv {
fn step(&mut self,delta:isize){for _ in 0..APPS.len(){self.focus=(self.focus as isize+delta).rem_euclid(APPS.len() as isize) as usize;if self.page!=0||self.installed[self.focus]{break;}}}
fn activate(&mut self){let n=self.focus;if n==0{self.page=1;}else if self.page==1{self.installed[n]=!self.installed[n];self.message=match save_apps(&self.installed){Ok(())=>format!("{} shortcut updated",APPS[n].0),Err(e)=>format!("Could not save: {e}")};}else{self.message=match apps::launch(APPS[n].0){Ok(())=>format!("Opening installed {} app",APPS[n].0),Err(e)=>e};}}
fn command(&mut self,c:remote::Command,ctx:&egui::Context){use remote::Command::*;if matches!(c,Home){self.page=0;ctx.send_viewport_cmd(egui::ViewportCommand::Focus);return;}if !ctx.input(|i|i.focused){platform::apply(&c);return;}match c{Back=>{self.page=0;},Left=>self.step(-1),Right=>self.step(1),Up=>{self.page=0;},Down=>{self.page=1;},Select=>self.activate(),other=>{platform::apply(&other);}}}
}
impl eframe::App for Tv {
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
 ctx.set_visuals(egui::Visuals::dark());
 if self.pairing.is_some(){ctx.request_repaint_after(std::time::Duration::from_millis(16));let commands:Vec<_>=self.pairing.as_ref().unwrap().rx.try_iter().take(32).collect();for c in commands{self.command(c,ctx);}}
 let elapsed=self.started.elapsed().as_secs_f32();
 if elapsed<1.6 {ctx.request_repaint();egui::CentralPanel::default().show(ctx,|ui|{let rect=ui.max_rect();ui.painter().text(rect.center(),egui::Align2::CENTER_CENTER,"NovaTV",egui::FontId::proportional(64.),Color32::WHITE.gamma_multiply((elapsed*2.).min(1.)));});return;}
 ctx.input(|i|{
 if i.key_pressed(egui::Key::ArrowRight){self.step(1);}
 if i.key_pressed(egui::Key::ArrowLeft){self.step(-1);}
 if i.key_pressed(egui::Key::Escape){self.page=0;}
 if i.key_pressed(egui::Key::Enter){self.activate();}
 });
 egui::SidePanel::left("rail").exact_width(65.).show(ctx,|ui|{
 ui.add_space(20.);
 for (n,label) in ["N","Home","Apps","Setup"].iter().enumerate(){if ui.add_sized([55.,50.],egui::Button::new(*label)).clicked(){self.page=match n{2=>1,3=>2,_=>0};}}
 if ui.button("Exit").clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
 });
 egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(10,10,14)).inner_margin(20)).show(ctx,|ui|{
 let w=ui.available_width();
 if self.page==0{
 let (rect,_)=ui.allocate_exact_size(egui::vec2(w,(ui.available_height()*0.43).max(100.)),egui::Sense::hover());
 let p=ui.painter();p.rect_filled(rect,12.,Color32::from_rgb(27,17,53));
 p.text(rect.center(),egui::Align2::CENTER_CENTER,"NovaTV",egui::FontId::proportional(58.),Color32::WHITE);
 ui.add_space(14.);
 ui.horizontal(|ui|{for (name,c) in [("Sport",[85,135,20]),("Games",[66,66,190]),("Gallery",[200,42,65]),("Music",[140,45,185]),("Home office",[0,125,155])]{if ui.add_sized([(w-40.)/5.,48.],egui::Button::new(RichText::new(name).size(18.)).fill(Color32::from_rgb(c[0],c[1],c[2]))).clicked(){self.message=format!("{name}: category preview");}}});
 }
 ui.add_space(16.);
 if self.page==2{ui.heading("Settings");
 ui.separator();ui.heading("Magic Pointer");if ui.checkbox(&mut (self.overlay.is_some()),"Pointer halo preview").changed() {if self.overlay.is_some(){self.overlay=None;}else{match overlay::Overlay::start(){Ok(o)=>self.overlay=Some(o),Err(e)=>self.message=e}}}ui.label("Halo disappears when idle. Protected or exclusive fullscreen apps may hide it.");ui.separator();ui.heading("iPhone remote");ui.label("Enable only on a trusted private network. Enter your PC IPv4 address and the session key in the remote.");
 if let Some(pair)=&self.pairing{ui.label("TCP port 47821");ui.label(egui::RichText::new(&pair.key).monospace());if ui.button("Disconnect and revoke key").clicked(){self.pairing=None;}}else if ui.button("Enable remote and generate key").clicked(){match pairing::start(){Ok(p)=>self.pairing=Some(p),Err(e)=>self.message=format!("Remote unavailable: {e}")};}
 ui.separator();ui.label("Windows media controls — device testing pending.");
 ui.horizontal(|ui|{for (label,cmd) in [("Volume -",remote::Command::VolumeDown),("Volume +",remote::Command::VolumeUp),("Mute",remote::Command::Mute),("Screen off",remote::Command::Screen)]{if ui.button(label).clicked(){if !platform::apply(&cmd){self.message="Control unavailable on this platform".into();}}}});if ui.button("Return home").clicked(){self.page=0;}}
 else {
 ui.heading(if self.page==1{"App catalog — compatibility pending"}else{"My apps"});
 ui.horizontal_wrapped(|ui|{for (n,(name,c)) in APPS.iter().enumerate(){
 if self.page==0 && !self.installed[n]{continue;}
 let selected=self.focus==n;
 let response=ui.add_sized([((w-65.)/8.).max(85.),85.],egui::Button::new(RichText::new(*name).size(17.).color(if n==3{Color32::BLACK}else{Color32::WHITE})).fill(Color32::from_rgb(c[0],c[1],c[2])).stroke(if selected{Stroke::new(2.,Color32::WHITE)}else{Stroke::NONE}));
 if response.hovered(){self.focus=n;}
 if response.clicked(){self.focus=n;self.activate();}
 if selected{ui.painter().rect_stroke(response.rect.expand(3.),10.,Stroke::new(1.5,Color32::from_white_alpha(85)),egui::StrokeKind::Outside);}
 }});
 ui.add_space(20.);ui.heading("Recently used");ui.label("Your viewing history will appear here once supported apps are connected.");
 }
 ui.add_space(12.);ui.label(&self.message);
 });
 }
}
fn main()->eframe::Result {platform::keep_awake();eframe::run_native("NovaTV OS",eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_fullscreen(true),..Default::default()},Box::new(|_|Ok(Box::new(Tv::default()))))}
