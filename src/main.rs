mod platform;
mod remote;
use eframe::egui::{self, Color32, RichText, Stroke};
const APPS: [(&str,[u8;3]);8] = [("Apps",[49,52,61]),("DELTA TV",[0,112,215]),("Twitch",[100,35,210]),("YouTube",[238,238,238]),("Netflix",[25,25,25]),("Disney+",[12,50,91]),("Prime Video",[0,88,150]),("Spotify",[20,150,76])];
struct Tv { page: usize, focus: usize, message: String, started: std::time::Instant, installed: [bool;8] }
impl Default for Tv {fn default()->Self {Self{page:0,focus:0,message:String::new(),started:std::time::Instant::now(),installed:[true,true,true,true,true,false,false,false]}}}
impl eframe::App for Tv {
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
 ctx.set_visuals(egui::Visuals::dark());
 let elapsed=self.started.elapsed().as_secs_f32();
 if elapsed<1.6 {ctx.request_repaint();egui::CentralPanel::default().show(ctx,|ui|{let rect=ui.max_rect();ui.painter().text(rect.center(),egui::Align2::CENTER_CENTER,"NovaTV",egui::FontId::proportional(64.),Color32::WHITE.gamma_multiply((elapsed*2.).min(1.)));});return;}
 ctx.input(|i|{
 if i.key_pressed(egui::Key::ArrowRight){self.focus=(self.focus+1)%APPS.len();}
 if i.key_pressed(egui::Key::ArrowLeft){self.focus=(self.focus+APPS.len()-1)%APPS.len();}
 if i.key_pressed(egui::Key::Escape){self.page=0;}
 if i.key_pressed(egui::Key::Enter){if self.focus==0{self.page=1;}else{self.message=format!("{}: playback not yet integrated",APPS[self.focus].0);}}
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
 if self.page==2{ui.heading("Settings");ui.label("Windows media controls — device testing pending.");
 ui.horizontal(|ui|{for (label,cmd) in [("Volume -",remote::Command::VolumeDown),("Volume +",remote::Command::VolumeUp),("Mute",remote::Command::Mute),("Screen off",remote::Command::Screen)]{if ui.button(label).clicked(){if !platform::apply(&cmd){self.message="Control unavailable on this platform".into();}}}});if ui.button("Return home").clicked(){self.page=0;}}
 else {
 ui.heading(if self.page==1{"App catalog — compatibility pending"}else{"My apps"});
 ui.horizontal_wrapped(|ui|{for (n,(name,c)) in APPS.iter().enumerate(){
 if self.page==0 && !self.installed[n]{continue;}
 let selected=self.focus==n;
 let response=ui.add_sized([((w-65.)/8.).max(85.),85.],egui::Button::new(RichText::new(*name).size(17.).color(if n==3{Color32::BLACK}else{Color32::WHITE})).fill(Color32::from_rgb(c[0],c[1],c[2])).stroke(if selected{Stroke::new(2.,Color32::WHITE)}else{Stroke::NONE}));
 if response.hovered(){self.focus=n;}
 if response.clicked(){if n==0{self.page=1;}else if self.page==1{self.installed[n]=!self.installed[n];self.message=format!("{name}: {} home shortcut (not a streaming installation)",if self.installed[n]{"added"}else{"removed"});}else{self.message=format!("{name}: playback not yet integrated");}}
 }});
 ui.add_space(20.);ui.heading("Recently used");ui.label("Your viewing history will appear here once supported apps are connected.");
 }
 ui.add_space(12.);ui.label(&self.message);
 });
 }
}
fn main()->eframe::Result {eframe::run_native("NovaTV OS",eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_fullscreen(true),..Default::default()},Box::new(|_|Ok(Box::new(Tv::default()))))}
