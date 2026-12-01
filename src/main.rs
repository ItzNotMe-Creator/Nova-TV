#![cfg_attr(all(windows,not(debug_assertions)),windows_subsystem="windows")]
mod apps;
mod design;
mod overlay;
mod pairing;
mod platform;
mod remote;
use eframe::egui::{self,Color32,RichText,Vec2};
use std::{path::PathBuf,sync::mpsc,time::{Duration,Instant}};
use remote::Command;
const APPS:[(&str,[u8;3]);11]=[
 ("Apps",[45,46,57]),("DELTA TV",[0,112,215]),("Twitch",[100,35,210]),("YouTube",[238,238,238]),("Netflix",[240,240,240]),("Disney+",[12,50,91]),("Prime Video",[0,88,150]),("Spotify",[20,150,76]),("Pathé Thuis",[242,193,35]),("Videoland",[220,12,53]),("Apple TV",[30,30,35])];
const CATS:[(&str,[u8;3]);5]=[("Sport",[70,135,12]),("Games",[66,66,190]),("Gallery+",[204,35,65]),("Music",[140,45,185]),("Home office",[0,125,155])];
const NAV:[&str;4]=["Home","Apps","Setup","Exit"];
const SETTINGS:[&str;8]=["Magic Pointer","Pair remote","Volume −","Volume +","Mute","Screen power","Home","Exit"];
fn prefs()->PathBuf{std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("NovaTV").join("apps.txt")}
fn load()->[bool;11]{
 let mut a=[true;11];if let Ok(s)=std::fs::read_to_string(prefs()){if (s.len()==8||s.len()==11)&&s.bytes().all(|b|b==b'0'||b==b'1'){for(i,b)in s.bytes().enumerate(){a[i]=b==b'1';}}}a[0]=true;a
}
fn save(a:&[bool;11])->std::io::Result<()>{
 let path=prefs();if let Some(p)=path.parent(){std::fs::create_dir_all(p)?;}
 std::fs::write(path,a.iter().map(|b|if *b{'1'}else{'0'}).collect::<String>())
}
struct Tv{
 page:usize,row:usize,col:usize,cat:usize,store_action:bool,screen_dark:bool,message:String,started:Instant,
 installed:[bool;11],recent:Vec<usize>,pairing:Option<pairing::Pairing>,overlay:Option<overlay::Overlay>,
 launch_tx:mpsc::Sender<(usize,Result<(),String>)>,launch_rx:mpsc::Receiver<(usize,Result<(),String>)>
}
impl Default for Tv{
 fn default()->Self{let(tx,rx)=mpsc::channel();Self{page:0,row:2,col:0,cat:0,store_action:false,screen_dark:false,message:String::new(),started:Instant::now(),installed:load(),recent:Vec::new(),pairing:None,overlay:None,launch_tx:tx,launch_rx:rx}}
}
impl Tv{
 fn home_ids(&self)->Vec<usize>{self.installed.iter().enumerate().filter_map(|(i,b)|b.then_some(i)).collect()}
 fn category_ids(&self)->&'static [usize]{match self.cat{0=>&[1,3],1=>&[2,3],2=>&[3],3=>&[7,3],_=>&[]}}
 fn recent_ids(&self)->Vec<usize>{if self.recent.is_empty(){vec![1,4,2,7,3]}else{self.recent.clone()}}
 fn open_page(&mut self,p:usize){self.page=p;self.row=2;self.col=0;self.store_action=false;self.message.clear();}
 fn go_home(&mut self){self.open_page(0)}
 fn count(&self)->usize{match self.page{0=>match self.row{0=>1,1=>5,2=>self.home_ids().len(),3=>self.recent_ids().len(),_=>4},1=>10,2=>8,3=>self.category_ids().len(),_=>1}.max(1)}
 fn move_focus(&mut self,dx:isize,dy:isize){
  if self.page==0{
   if self.row==4{
    if dx>0{self.row=2;self.col=0;}else{self.col=(self.col as isize+dy).rem_euclid(4) as usize;}return;
   }
   if dx<0&&self.col==0{self.row=4;self.col=0;return;}
   if dy!=0{self.row=(self.row as isize+dy).clamp(0,3) as usize;self.col=self.col.min(self.count()-1);}
   self.col=(self.col as isize+dx).clamp(0,self.count() as isize-1) as usize;
  }else if self.page==1{
   if dy>0{if self.col<5&&!self.store_action{self.col+=5;}else{self.store_action=true;}}
   if dy<0{if self.store_action{self.store_action=false;}else if self.col>=5{self.col-=5;}}
   if !self.store_action{self.col=(self.col as isize+dx).clamp(0,9) as usize;}
  }else{
   self.col=(self.col as isize+dx+dy*4).clamp(0,self.count() as isize-1) as usize;
  }
 }
 fn launch(&mut self,n:usize){
  if n==0{self.open_page(1);return;}
  self.message=format!("Opening {}…",APPS[n].0);
  let tx=self.launch_tx.clone();std::thread::spawn(move||{let _=tx.send((n,apps::launch(APPS[n].0)));});
 }
 fn toggle_app(&mut self,n:usize){
  if n==0{return;}self.installed[n]=!self.installed[n];
  self.message=match save(&self.installed){Ok(())=>format!("{} {}",APPS[n].0,if self.installed[n]{"added to home"}else{"removed from home"}),Err(e)=>format!("Could not save: {e}")};
 }
 fn nav(&mut self,n:usize,ctx:&egui::Context){match n{0=>self.go_home(),1=>self.open_page(1),2=>self.open_page(2),_=>ctx.send_viewport_cmd(egui::ViewportCommand::Close)}}
 fn setting(&mut self,n:usize,ctx:&egui::Context){
  match n{
   0=>if self.overlay.is_some(){self.overlay=None}else{match overlay::Overlay::start(){Ok(o)=>self.overlay=Some(o),Err(e)=>self.message=e}},
   1=>if self.pairing.is_some(){self.pairing=None}else{match pairing::start(){Ok(p)=>self.pairing=Some(p),Err(e)=>self.message=format!("Pairing unavailable: {e}")}},
   2=>{platform::apply(&Command::VolumeDown);},3=>{platform::apply(&Command::VolumeUp);},4=>{platform::apply(&Command::Mute);},5=>self.toggle_screen(),
   6=>self.go_home(),7=>ctx.send_viewport_cmd(egui::ViewportCommand::Close),_=>{}
  }
 }
 fn activate(&mut self,ctx:&egui::Context){
  match self.page{
   0=>match self.row{0=>self.open_page(2),1=>{self.cat=self.col;self.open_page(3);},2=>{if let Some(n)=self.home_ids().get(self.col).copied(){self.launch(n)}},3=>{if let Some(n)=self.recent_ids().get(self.col).copied(){self.launch(n)}},_=>self.nav(self.col,ctx)},
   1=>{let n=self.col+1;if self.store_action{self.message=match apps::store(APPS[n].0){Ok(())=>"Microsoft Store opened. Choose the supported official app.".into(),Err(e)=>e}}else{self.toggle_app(n)}},
   2=>self.setting(self.col,ctx),
   3=>{if let Some(n)=self.category_ids().get(self.col).copied(){self.launch(n)}},_=>{}
  }
 }
 fn toggle_screen(&mut self){if self.screen_dark{platform::wake_screen();self.screen_dark=false;}else if platform::apply(&Command::Screen){self.screen_dark=true;}}
 fn command(&mut self,c:Command,ctx:&egui::Context){
  if matches!(c,Command::Screen){self.toggle_screen();return;}
  if self.screen_dark{platform::wake_screen();self.screen_dark=false;}
  if matches!(c,Command::Home){self.go_home();ctx.send_viewport_cmd(egui::ViewportCommand::Focus);return;}
  if !ctx.input(|i|i.focused){platform::apply(&c);return;}
  match c{Command::Back=>self.go_home(),Command::Up=>self.move_focus(0,-1),Command::Down=>self.move_focus(0,1),Command::Left=>self.move_focus(-1,0),Command::Right=>self.move_focus(1,0),Command::Select=>self.activate(ctx),other=>{platform::apply(&other);}}
 }
 fn hover(&mut self,ui:&egui::Ui,response:&egui::Response,row:usize,col:usize){
  if response.hovered()&&ui.input(|i|i.pointer.delta().length_sq()>0.){self.row=row;self.col=col;}
 }
 fn app_tiles(&mut self,ui:&mut egui::Ui,ids:&[usize],row:usize,w:f32,h:f32,ctx:&egui::Context){
  let cell=((w-(ids.len().saturating_sub(1) as f32)*12.)/(ids.len().max(1) as f32)).max(35.);
  ui.horizontal(|ui|{
   for (col,n) in ids.iter().copied().enumerate(){
    let (name,c)=APPS[n];let text=if n==4{Color32::from_rgb(225,9,20)}else if n==3||n==8{Color32::BLACK}else{Color32::WHITE};
    let response=design::tile(ui,Vec2::new(cell,h),name,"",design::color(c),text,self.row==row&&self.col==col);
    self.hover(ui,&response,row,col);if response.clicked(){self.row=row;self.col=col;self.activate(ctx);}
   }
  });
 }
 fn home_ui(&mut self,ui:&mut egui::Ui,w:f32,h:f32,ctx:&egui::Context){
  let hero_h=(h*0.43).max(145.);let rail_w=(w*0.043).clamp(48.,70.);
  ui.horizontal(|ui|{
   ui.vertical(|ui|{
    ui.add_space((hero_h*0.07).max(5.));
    for (n,name) in NAV.iter().enumerate(){
     let response=design::nav(ui,Vec2::new(rail_w,(hero_h*0.18).clamp(33.,62.)),name,n==0,self.row==4&&self.col==n);
     self.hover(ui,&response,4,n);if response.clicked(){self.nav(n,ctx);}
    }
   });
   let response=design::hero(ui,w-rail_w-12.,hero_h,self.row==0,self.pairing.is_some());
   self.hover(ui,&response,0,0);if response.clicked(){self.open_page(2);}
  });
  ui.add_space((h*0.018).clamp(6.,18.));
  let cat_h=(h*0.074).max(38.);
  ui.horizontal(|ui|{
   for (n,(name,c)) in CATS.iter().enumerate(){
    let response=design::category(ui,Vec2::new((w-48.)/5.,cat_h),name,design::color(*c),self.row==1&&self.col==n);
    self.hover(ui,&response,1,n);if response.clicked(){self.cat=n;self.open_page(3);}
   }
  });
  ui.add_space((h*0.022).clamp(8.,20.));
  let ids=self.home_ids();self.app_tiles(ui,&ids,2,w,(h*0.118).max(55.),ctx);
  ui.add_space((h*0.023).clamp(8.,23.));
  design::row_title(ui,if self.recent.is_empty(){"Explore"}else{"Recently opened"});
  ui.add_space(2.);
  let ids=self.recent_ids();
  let cell=(w-12.*(ids.len().saturating_sub(1) as f32))/ids.len().max(1) as f32;
  ui.horizontal(|ui|{for (col,n) in ids.iter().copied().enumerate(){
   let response=design::cover(ui,Vec2::new(cell,(h*0.163).max(64.)),n,self.row==3&&self.col==col);
   self.hover(ui,&response,3,col);if response.clicked(){self.row=3;self.col=col;self.activate(ctx);}
  }});
 }
 fn catalog_ui(&mut self,ui:&mut egui::Ui,w:f32,ctx:&egui::Context){
  design::row_title(ui,"App Store");
  ui.label("Manage home shortcuts or find compatible installed apps through Microsoft Store.");
  for base in [0,5]{
   ui.horizontal(|ui|{for i in base..base+5{
    let n=i+1;let (name,c)=APPS[n];let text=if n==3||n==4||n==8{Color32::BLACK}else{Color32::WHITE};
    let response=design::tile(ui,Vec2::new((w-32.)/5.,92.),name,if self.installed[n]{"On home"}else{"Add to home"},design::color(c),text,self.col==i&&!self.store_action);
    if response.hovered()&&ui.input(|i|i.pointer.delta().length_sq()>0.){self.col=i;self.store_action=false;}
    if response.clicked(){self.col=i;self.store_action=false;self.activate(ctx);}
   }});
  }
  ui.add_space(14.);
  let label=format!("Find {} in Microsoft Store",APPS[self.col+1].0);
  let response=design::tile(ui,Vec2::new(w,68.),&label,"",Color32::from_rgb(40,28,69),Color32::WHITE,self.store_action);
  if response.clicked(){self.store_action=true;self.activate(ctx);}
  ui.label("Catalog entries are shortcuts, not promises of TV-compatible playback. No website fallback.");
  if ui.button("Return home").clicked(){self.go_home();}
 }
 fn settings_ui(&mut self,ui:&mut egui::Ui,w:f32,ctx:&egui::Context){
  design::row_title(ui,"Settings");
  for base in [0,4]{
   ui.horizontal(|ui|{for i in base..base+4{
    let sub=match i{0=>if self.overlay.is_some(){"On"}else{"Off"},1=>if self.pairing.is_some(){"Revoke key"}else{"Enable"},_=>""};
    let response=design::tile(ui,Vec2::new((w-24.)/4.,78.),SETTINGS[i],sub,Color32::from_rgb(30,28,43),Color32::WHITE,self.col==i);
    if response.clicked(){self.col=i;self.setting(i,ctx);}
   }});
  }
  ui.add_space(12.);
  ui.label("Magic Pointer halo is optional; some protected or exclusive fullscreen windows may hide it.");
  if let Some(pair)=&self.pairing{
   ui.separator();design::row_title(ui,"Connect your iPhone");
   ui.label(format!("Private network address: {}  •  TCP 47821",pair.host));
   ui.label("Scan or enter the session key in NovaTV Remote. Keep this key private. Revoke it before leaving a trusted network.");
   let payload=format!("novatv://pair?host={}&key={}",pair.host,pair.key);
   if let Ok(code)=qrcode::QrCode::new(payload.as_bytes()){
    let width=code.width();let side=150.;let (rect,_)=ui.allocate_exact_size(Vec2::splat(side),egui::Sense::hover());let p=ui.painter();p.rect_filled(rect,0.,Color32::WHITE);let unit=side/(width+8) as f32;
    for (i,c) in code.to_colors().iter().enumerate(){if *c==qrcode::Color::Dark{
     let start=rect.min+Vec2::new(((i%width)+4) as f32*unit,((i/width)+4) as f32*unit);p.rect_filled(egui::Rect::from_min_size(start,Vec2::splat(unit+0.1)),0.,Color32::BLACK);
    }}
   }
   ui.label(RichText::new(&pair.key).monospace().size(14.));
  }else{ui.label("Remote server is disabled. Pair only on a trusted private network; never forward port 47821.");}
  ui.label("Screen off sends a monitor power command; NovaTV requests that Windows remain awake while running.");
 }
}
impl eframe::App for Tv{
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
  let mut style=(*ctx.style()).clone();style.visuals=egui::Visuals::dark();style.spacing.item_spacing=Vec2::splat(12.);ctx.set_style(style);
  ctx.request_repaint_after(Duration::from_secs(1));
  if self.pairing.is_some(){ctx.request_repaint_after(Duration::from_millis(16));let commands:Vec<_>=self.pairing.as_ref().unwrap().rx.try_iter().take(32).collect();for c in commands{self.command(c,ctx);}}
  let launches:Vec<_>=self.launch_rx.try_iter().collect();for (n,result) in launches{match result{Ok(())=>{self.recent.retain(|i|*i!=n);self.recent.insert(0,n);self.recent.truncate(5);self.message=format!("Launch requested for {}",APPS[n].0);},Err(e)=>self.message=e}}
  let elapsed=self.started.elapsed().as_secs_f32();
  if elapsed<1.6{ctx.request_repaint();egui::CentralPanel::default().frame(egui::Frame::new().fill(design::BG)).show(ctx,|ui|{design::logo(ui.painter(),ui.max_rect().center(),1.,(elapsed*2.).min(1.));});return;}
  let keys=ctx.input(|i|[
   i.key_pressed(egui::Key::ArrowRight),i.key_pressed(egui::Key::ArrowLeft),
   i.key_pressed(egui::Key::ArrowUp),i.key_pressed(egui::Key::ArrowDown),
   i.key_pressed(egui::Key::Escape),i.key_pressed(egui::Key::Enter)
  ]);
  if keys[0]{self.move_focus(1,0);}if keys[1]{self.move_focus(-1,0);}
  if keys[2]{self.move_focus(0,-1);}if keys[3]{self.move_focus(0,1);}
  if keys[4]{self.go_home();}if keys[5]{self.activate(ctx);}
  egui::CentralPanel::default().frame(egui::Frame::new().fill(design::BG).inner_margin(28)).show(ctx,|ui|{
   let w=ui.available_width();let h=ui.available_height();
   egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui|{
    match self.page{0=>self.home_ui(ui,w,h,ctx),1=>self.catalog_ui(ui,w,ctx),2=>self.settings_ui(ui,w,ctx),3=>{design::row_title(ui,CATS[self.cat].0);let ids=self.category_ids();if ids.is_empty(){ui.label("No compatible apps have been configured for this category.");}else{self.app_tiles(ui,ids,self.row,w,100.,ctx);}if ui.button("Return home").clicked(){self.go_home();}},_=>{}}
    if !self.message.is_empty(){ui.add_space(6.);ui.label(RichText::new(&self.message).color(Color32::from_gray(210)));}
   });
  });
 }
}
fn main()->eframe::Result{
 platform::keep_awake();
 eframe::run_native("NovaTV OS",eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_fullscreen(true),..Default::default()},Box::new(|cc|{egui_extras::install_image_loaders(&cc.egui_ctx);design::install_fonts(&cc.egui_ctx);Ok(Box::new(Tv::default()))}))
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn navigation_skips_removed_shortcuts(){let mut tv=Tv::default();tv.installed=[false;11];tv.installed[0]=true;tv.installed[4]=true;tv.move_focus(1,0);assert_eq!(tv.home_ids()[tv.col],4);}
 #[test]fn catalog_grid(){let mut tv=Tv::default();tv.open_page(1);tv.move_focus(0,1);assert_eq!(tv.col,5);tv.move_focus(0,1);assert!(tv.store_action);tv.move_focus(0,-1);assert!(!tv.store_action);}
}
