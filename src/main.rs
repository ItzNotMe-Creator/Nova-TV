#![cfg_attr(all(windows,not(debug_assertions)),windows_subsystem="windows")]
mod apps;
mod design;
mod library;
mod living;
mod overlay;
mod pairing;
mod platform;
mod remote;
mod runtime;
#[cfg(test)]mod preview;
use eframe::egui::{self,Align2,Color32,Pos2,Rect,Vec2};
use std::{path::PathBuf,time::{Duration,Instant}};
use remote::Command;

const APPS:[&str;11]=["Apps","DELTA TV","Twitch","YouTube","Netflix","Disney+","Prime Video","Spotify","Pathé Thuis","Videoland","Apple TV"];
const ORDER:[usize;10]=[4,3,1,2,10,7,5,6,8,9];
const DEFAULT_PINS:[bool;11]=[true,true,true,true,true,false,false,true,false,false,true];
const NAV:[&str;5]=["For You","Apps","Library","Settings","Exit"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Page{Home,Apps,Library,Settings,Detail,Quick}
impl Page{fn tab(self)->usize{match self{Self::Home=>0,Self::Apps|Self::Detail=>1,Self::Library=>2,Self::Settings|Self::Quick=>3}}}
fn prefs()->PathBuf{std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("NovaTV").join("favorites-v2.txt")}
fn load_pins()->[bool;11]{
 let mut a=DEFAULT_PINS;
 if let Ok(s)=std::fs::read_to_string(prefs()){
  if s.len()==11&&s.bytes().all(|b|b==b'0'||b==b'1'){
   for(i,b)in s.bytes().enumerate(){a[i]=b==b'1';}
  }
 }
 a[0]=true;let mut total=0;for n in ORDER{if a[n]{total+=1;if total>6{a[n]=false;}}}a
}
fn save_pins(a:&[bool;11])->std::io::Result<()>{
 let path=prefs();if let Some(p)=path.parent(){std::fs::create_dir_all(p)?;}
 std::fs::write(path,a.iter().map(|b|if *b{'1'}else{'0'}).collect::<String>())
}
struct Tv{
 page:Page,return_page:Page,quick_return:Page,row:usize,col:usize,selected_app:usize,pins:[bool;11],
 art:living::Art,videos:Vec<library::Video>,library_offset:usize,
 message:String,message_at:Instant,started:Instant,screen_dark:bool,
 pairing:Option<pairing::Pairing>,overlay:Option<overlay::Overlay>,
 capture_path:Option<PathBuf>,capture_requested:bool,
 modules:[bool;11],pending_service:Option<usize>,session:Option<runtime::Session>,
}
impl Tv{
 fn new(ctx:&egui::Context,start_scan:bool)->Self{
  let mut tv=Self{
   page:Page::Home,return_page:Page::Apps,quick_return:Page::Home,row:1,col:0,selected_app:4,pins:load_pins(),
   art:living::Art::new(ctx),videos:Vec::new(),library_offset:0,message:String::new(),message_at:Instant::now(),
   started:Instant::now(),screen_dark:false,pairing:None,overlay:None,capture_path:None,capture_requested:false,modules:runtime::load_modules(),pending_service:None,session:None,
  };
  if start_scan{tv.refresh_library();}
  tv
 }
 fn notify(&mut self,s:impl Into<String>){self.message=s.into();self.message_at=Instant::now();}
 fn refresh_library(&mut self){self.videos=library::scan();self.library_offset=0;self.clamp_focus();}
 fn home_ids(&self)->Vec<usize>{let mut a=ORDER.into_iter().filter(|n|self.pins[*n]).collect::<Vec<_>>();a.push(0);a}
 fn page_rows(&self)->[usize;4]{
  match self.page{
   Page::Home=>[5,4,self.home_ids().len(),3],
   Page::Quick=>[2,2,2,2],
   Page::Apps=>[5,5,5,2],
   Page::Library=>{let left=self.videos.len().saturating_sub(self.library_offset);[5,left.min(4),left.saturating_sub(4).min(4),4]},
   Page::Settings=>[5,4,4,0],
   Page::Detail=>[5,4,0,0],
  }
 }
 fn clamp_focus(&mut self){
  let rows=self.page_rows();self.row=self.row.min(3);
  if rows[self.row]==0{self.row=(1..4).find(|r|rows[*r]>0).unwrap_or(0);}
  self.col=self.col.min(rows[self.row].saturating_sub(1));
 }
 fn go(&mut self,p:Page){
  self.page=p;self.row=1;self.col=0;self.clamp_focus();
  if p==Page::Apps{self.selected_app=ORDER[0];}
  if p==Page::Library{self.refresh_library();}
 }
 fn go_home(&mut self){self.go(Page::Home);}
 fn open_quick(&mut self){if self.page!=Page::Quick{self.quick_return=self.page;self.go(Page::Quick);}}
 fn close_quick(&mut self){let page=self.quick_return;self.go(page);}
 fn move_focus(&mut self,dx:isize,dy:isize){
  let rows=self.page_rows();
  if dy!=0{
   let mut row=self.row as isize+dy.signum();
   while (0..4).contains(&row)&&rows[row as usize]==0{row+=dy.signum();}
   if (0..4).contains(&row){
    self.row=row as usize;
    if self.row==0{self.col=if self.page==Page::Quick{0}else{self.page.tab()};}else{self.col=self.col.min(rows[self.row].saturating_sub(1));}
   }
  }
  self.col=(self.col as isize+dx).clamp(0,rows[self.row].saturating_sub(1) as isize) as usize;
  self.track_app();
 }
 fn track_app(&mut self){if self.page==Page::Apps&&(1..=2).contains(&self.row){self.selected_app=ORDER[(self.row-1)*5+self.col.min(4)];}}
 fn focus(&mut self,row:usize,col:usize){self.row=row;self.col=col;self.track_app();}
 fn selected(&self,row:usize,col:usize)->bool{self.row==row&&self.col==col}
 fn hover(&mut self,ui:&egui::Ui,response:&egui::Response,row:usize,col:usize){
  if response.hovered()&&ui.input(|i|i.pointer.delta().length_sq()>0.){self.focus(row,col);}
 }
 fn nav(&mut self,n:usize,ctx:&egui::Context){
  match n{0=>self.go_home(),1=>self.go(Page::Apps),2=>self.go(Page::Library),3=>self.open_quick(),_=>ctx.send_viewport_cmd(egui::ViewportCommand::Close)}
 }
 fn detail(&mut self,n:usize){self.selected_app=n;self.return_page=self.page;self.page=Page::Detail;self.row=1;self.col=0;}
 fn launch(&mut self,n:usize){
  if n==0{self.go(Page::Apps);return;}
  if runtime::service(n).is_none(){self.notify("Unknown service.");return;}
  if !self.modules[n]{if self.page!=Page::Detail{self.detail(n);}else{self.install(n);}return;}
  self.close_session();self.selected_app=n;self.pending_service=Some(n);
 }
 fn install(&mut self,n:usize){
  if runtime::service(n).is_none(){return;}
  let mut modules=self.modules;modules[n]=true;
  match runtime::save_modules(&modules){
   Ok(())=>{self.modules=modules;self.notify(format!("{} added to NovaTV. Select Open to start.",APPS[n]));},
   Err(e)=>self.notify(format!("Could not enable module: {e}")),
  }
 }
 fn install_label(&self,n:usize)->&'static str{if self.modules[n]{"Open"}else{"Install"}}
 fn close_session(&mut self){self.pending_service=None;if let Some(session)=self.session.take(){session.close();}}
 fn session_bounds(r:Rect)->Rect{let header=(r.height()*0.09).clamp(48.,78.);Rect::from_min_max(Pos2::new(r.left(),r.top()+header),r.max)}
 fn session_ui(&mut self,ui:&mut egui::Ui,ctx:&egui::Context){
  let r=ui.max_rect();let bounds=Self::session_bounds(r);
  ui.painter().rect_filled(r,0.,Color32::from_rgb(12,12,15));
  let h=bounds.top()-r.top();let s=(h/65.).clamp(0.7,1.3);
  let Some(session)=self.session.as_mut()else{return;};
  let n=session.service;let origin=session.origin();let status=session.status.clone();
  let issue=session.issue().map(str::to_owned);
  let labels=["Home","Back","Reload","Restart","Sign in"];
  let mut action=None;
  for (i,label) in labels.iter().enumerate(){let rr=Rect::from_min_size(Pos2::new(r.left()+12.+i as f32*87.*s,r.top()+10.),Vec2::new(80.*s,h-20.));
   let id=ui.id().with(("runtime-bar",i));if living::nav(ui,rr,id,label,i==0,false,s).clicked(){action=Some(i);}
  }
  let right=r.right()-18.;
  living::text(ui,Pos2::new(right,r.top()+h*0.28),Align2::RIGHT_CENTER,APPS[n],18.*s,true,living::WHITE);
  let caption=issue.as_deref().map(str::to_owned).unwrap_or_else(||format!("{} · {}",origin,status));
  let available=(r.width()-5.*87.*s-54.).max(60.);
  let text_rect=Rect::from_min_max(Pos2::new(right-available,r.top()+h*0.46),Pos2::new(right,r.top()+h-4.));
  let p=ui.painter().with_clip_rect(text_rect);
  let galley=p.layout(caption,egui::FontId::proportional(12.*s),if issue.is_some(){Color32::from_rgb(245,195,129)}else{living::MUTED},available);
  p.galley(Pos2::new(right-galley.size().x,text_rect.top()),galley,living::MUTED);
  match action{Some(0)=>{self.close_session();self.go_home();ctx.send_viewport_cmd(egui::ViewportCommand::Focus);},Some(1)=>{session.clear_issue();session.back();session.focus();},Some(2)=>{session.reload();session.focus();},Some(3)=>{session.restart();session.focus();},Some(4)=>{session.sign_in();session.focus();},_=>{}}
 }
 fn toggle_pin(&mut self,n:usize){
  if n==0{return;}
  if !self.pins[n]&&self.home_ids().len()>=7{self.notify("The dock holds six favorites. Remove one before adding another.");return;}
  let mut p=self.pins;p[n]=!p[n];match save_pins(&p){
   Ok(())=>{self.pins=p;self.notify(format!("{} {}",APPS[n],if p[n]{"added to dock"}else{"removed from dock"}));},
   Err(e)=>self.notify(format!("Could not save your dock: {e}")),
  }
 }
 fn open_video(&mut self,n:usize){if let Some(v)=self.videos.get(n){let title=v.title.clone();let result=library::open(v);match result{Ok(())=>self.notify(format!("Opening {title}")),Err(e)=>self.notify(e)}}}
 fn library_action(&mut self,n:usize){
  match n{0=>{self.library_offset=self.library_offset.saturating_sub(8);},1=>{if self.library_offset+8<self.videos.len(){self.library_offset+=8;}},2=>{self.refresh_library();self.notify("Video library refreshed.");},_=>{match library::open_folder(){Ok(())=>self.notify("Videos folder opened."),Err(e)=>self.notify(e)}}}
  self.clamp_focus();
 }
 fn toggle_screen(&mut self){if self.screen_dark{platform::wake_screen();self.screen_dark=false;}else if platform::apply(&Command::Screen){self.screen_dark=true;}}
 fn setting(&mut self,n:usize,ctx:&egui::Context){
  match n{
   0=>{if self.pairing.is_some(){self.pairing=None;self.notify("Remote disconnected. Pairing key revoked.");}else{match pairing::start(){Ok(p)=>{self.pairing=Some(p);self.notify("Scan the QR code using NovaTV Remote.");},Err(e)=>self.notify(format!("Could not enable remote: {e}"))}}},
   1=>{if self.overlay.is_some(){self.overlay=None;self.notify("Magic Pointer halo disabled.");}else{match overlay::Overlay::start(){Ok(o)=>{self.overlay=Some(o);self.notify("Magic Pointer halo enabled.");},Err(e)=>self.notify(e)}}},
   2=>self.toggle_screen(),3=>{platform::apply(&Command::Mute);},
   4=>{platform::apply(&Command::VolumeDown);},5=>{platform::apply(&Command::VolumeUp);},
   6=>{self.modules=runtime::load_modules();self.notify("Service modules refreshed.");},_=>ctx.send_viewport_cmd(egui::ViewportCommand::Close),
  }
 }
 fn activate(&mut self,ctx:&egui::Context){
  self.clamp_focus();
  if self.page==Page::Quick{self.quick_action(self.row*2+self.col,ctx);return;}
  if self.row==0{self.nav(self.col,ctx);return;}
  match self.page{
   Page::Home=>if self.row==1{
    if self.col==0&&!self.videos.is_empty(){self.open_video(0);}else{self.launch([4,1,2,7][self.col.min(3)]);}
   }else if self.row==2{if let Some(n)=self.home_ids().get(self.col).copied(){self.launch(n)}}else{match self.col{0=>self.go(Page::Library),1=>self.go(Page::Apps),_=>self.open_quick()}},
   Page::Apps=>if self.row<=2{let n=ORDER[(self.row-1)*5+self.col];self.launch(n);}else if self.col==0{self.detail(self.selected_app);}else{self.modules=runtime::load_modules();self.notify("Service modules refreshed.");},
   Page::Library=>if self.row==3{self.library_action(self.col);}else{self.open_video(self.library_offset+(self.row-1)*4+self.col);},
   Page::Settings=>self.setting((self.row-1)*4+self.col,ctx),
   Page::Quick=>{},
   Page::Detail=>match self.col{0=>if !self.modules[self.selected_app]{self.install(self.selected_app)}else{self.launch(self.selected_app)},1=>{self.notify("Modules use the official service inside NovaTV. Playback compatibility varies.");},2=>self.toggle_pin(self.selected_app),_=>self.go(self.return_page)},
  }
 }
 fn back(&mut self){if self.page==Page::Quick{self.close_quick();return;}if self.session.is_some(){self.close_session();self.go_home();return;}if self.page==Page::Detail{self.go(self.return_page);}else{self.go_home();}}
 fn command(&mut self,c:Command,ctx:&egui::Context){
  if matches!(c,Command::Screen){self.toggle_screen();return;}
  if self.screen_dark{platform::wake_screen();self.screen_dark=false;}
  if matches!(c,Command::Home){self.close_session();self.go_home();ctx.send_viewport_cmd(egui::ViewportCommand::Focus);return;}
  if let Some(session)=self.session.as_ref(){if matches!(c,Command::Back){session.back();}else if platform::nova_foreground(){platform::apply(&c);}return;}
  if !ctx.input(|i|i.focused){return;}
  match c{Command::Back=>self.back(),Command::Up=>self.move_focus(0,-1),Command::Down=>self.move_focus(0,1),Command::Left=>self.move_focus(-1,0),Command::Right=>self.move_focus(1,0),Command::Select=>self.activate(ctx),other=>{platform::apply(&other);}}
 }
 fn click(&mut self,ui:&egui::Ui,response:&egui::Response,row:usize,col:usize,ctx:&egui::Context){
  if self.page==Page::Quick{return;}
  self.hover(ui,response,row,col);if response.clicked(){self.focus(row,col);self.activate(ctx);}
 }
 fn header(&mut self,ui:&mut egui::Ui,r:Rect,s:f32,ctx:&egui::Context){
  let x=r.left()+44.*s;let y=r.top()+42.*s;
  let mark=Pos2::new(x+10.*s,y);
  ui.painter().add(egui::Shape::convex_polygon(vec![mark+Vec2::new(-8.,-10.)*s,mark+Vec2::new(12.,0.)*s,mark+Vec2::new(-8.,10.)*s],Color32::from_rgb(195,215,244),egui::Stroke::NONE));
  living::text(ui,Pos2::new(x+30.*s,y),Align2::LEFT_CENTER,"NovaTV",24.*s,true,living::WHITE);
  let tab_w=101.*s;let gap=8.*s;let start=r.center().x-(tab_w*4.+gap*3.)/2.;
  for(n,label)in NAV.iter().take(4).enumerate(){
   let rr=Rect::from_min_size(Pos2::new(start+n as f32*(tab_w+gap),y-19.*s),Vec2::new(tab_w,38.*s));
   let id=ui.id().with(("nav",n));
   let res=living::nav(ui,rr,id,label,self.page.tab()==n,self.selected(0,n),s);self.click(ui,&res,0,n,ctx);
  }
  let now=chrono::Local::now().format("%H:%M").to_string();
  living::text(ui,Pos2::new(r.right()-100.*s,y),Align2::RIGHT_CENTER,&now,20.*s,false,living::WHITE);
  let rr=Rect::from_center_size(Pos2::new(r.right()-53.*s,y),Vec2::new(64.*s,36.*s));
  let id=ui.id().with(("nav",4));let res=living::nav(ui,rr,id,"Exit",false,self.selected(0,4),s);self.click(ui,&res,0,4,ctx);
 }
 fn heading(&self,ui:&egui::Ui,r:Rect,s:f32,title:&str,subtitle:&str){
  let p=Pos2::new(r.left()+45.*s,r.top()+100.*s);
  living::text(ui,p,Align2::LEFT_TOP,title,43.*s,true,living::WHITE);
  living::text(ui,p+Vec2::new(2.,56.)*s,Align2::LEFT_TOP,subtitle,17.*s,false,living::MUTED);
 }
 fn home_ui(&mut self,ui:&mut egui::Ui,r:Rect,s:f32,ctx:&egui::Context){
  let m=42.*s;let gap=13.*s;let w=r.width()-m*2.;
  let labels=["Movies & series","Live TV","Live streams","Music"];
  let service_ids=[4,1,2,7];
  let hero_index=if self.page==Page::Home&&self.row==1{self.col.min(3)}else{0};
  let top=r.top()+89.*s;
  let hero_h=(r.height()*0.39).max(170.*s);
  let large=w*0.61;
  let hero=Rect::from_min_size(Pos2::new(r.left()+m,top),Vec2::new(large,hero_h));
  let title=if hero_index==0{self.videos.first().map(|v|living::truncate(&v.title,32)).unwrap_or_else(||"Movie night".into())}else{["","Live television","Watch live","Find your sound"][hero_index].into()};
  let sub=if hero_index==0&&!self.videos.is_empty(){"Your library"}else{APPS[service_ids[hero_index]]};
  let hero_id=ui.id().with("cinematic");let res=living::hero(ui,hero,hero_id,&self.art,hero_index,&title,sub,s);
  if self.page!=Page::Quick&&res.clicked(){self.focus(1,hero_index);self.activate(ctx);}
  let sx=hero.right()+gap;let sw=(w-large-gap*2.)/2.;
  for (i,(index,title,sub)) in [(1,"On live TV","DELTA TV"),(2,"Live & gaming","Twitch")].into_iter().enumerate(){
   let rr=Rect::from_min_size(Pos2::new(sx+i as f32*(sw+gap),top),Vec2::new(sw,hero_h));
   let id=ui.id().with(("hero-side",i));
   let res=living::editorial(ui,rr,id,&self.art,index,title,sub,false,s);
   if self.page!=Page::Quick&&res.clicked(){self.focus(1,index);self.activate(ctx);}
  }
  let cy=hero.bottom()+14.*s;let ch=46.*s;let cw=(w-3.*gap)/4.;
  for i in 0..4{
   let rr=Rect::from_min_size(Pos2::new(r.left()+m+i as f32*(cw+gap),cy),Vec2::new(cw,ch));
   let id=ui.id().with(("category",i));let res=living::category(ui,rr,id,service_ids[i],labels[i],self.page==Page::Home&&self.selected(1,i),s);
   self.click(ui,&res,1,i,ctx);
  }
  let ids=self.home_ids();let dy=cy+ch+41.*s;let dh=81.*s;
  living::text(ui,Pos2::new(r.left()+m,dy-9.*s),Align2::LEFT_BOTTOM,"Your apps",19.*s,true,living::WHITE);
  let cell=(w-gap*(ids.len().saturating_sub(1) as f32))/ids.len() as f32;
  for(col,n)in ids.iter().copied().enumerate(){
   let rr=Rect::from_min_size(Pos2::new(r.left()+m+col as f32*(cell+gap),dy),Vec2::new(cell,dh));let id=ui.id().with(("dock",n));
   let res=living::app(ui,rr,id,n,APPS[n],self.page==Page::Home&&self.selected(2,col),None,s);self.click(ui,&res,2,col,ctx);
  }
  let ey=dy+dh+43.*s;let eh=(r.bottom()-34.*s-ey).clamp(52.*s,100.*s);let ew=(w-gap*2.)/3.;
  living::text(ui,Pos2::new(r.left()+m,ey-9.*s),Align2::LEFT_BOTTOM,"Explore NovaTV",19.*s,true,living::WHITE);
  let library_count=format!("{} local videos",self.videos.len());
  let items=[("Your library",library_count.as_str(),"▸"),("App collection","Browse and manage apps","▦"),("Quick settings","Sound, screen and remote","⚙")];
  for (i,(label,value,glyph)) in items.into_iter().enumerate(){
   let rr=Rect::from_min_size(Pos2::new(r.left()+m+i as f32*(ew+gap),ey),Vec2::new(ew,eh));
   let id=ui.id().with(("explore",i));
   let res=living::shortcut(ui,rr,id,label,value,glyph,self.page==Page::Home&&self.selected(3,i),s);
   self.click(ui,&res,3,i,ctx);
  }
 }
 fn quick_action(&mut self,n:usize,ctx:&egui::Context){
  match n{
   0=>self.close_quick(),1=>self.go(Page::Settings),
   2=>self.setting(4,ctx),3=>self.setting(5,ctx),
   4=>self.setting(3,ctx),5=>self.setting(2,ctx),
   6=>{self.go(Page::Settings);self.row=1;self.col=0;if self.pairing.is_none(){self.setting(0,ctx);}},
   _=>self.setting(1,ctx),
  }
 }
 fn quick_ui(&mut self,ui:&mut egui::Ui,r:Rect,s:f32,ctx:&egui::Context){
  let p=ui.painter();
  p.rect_filled(r,0.,Color32::from_black_alpha(95));
  let bw=(330.*s).min(r.width()*0.55);let blade=Rect::from_min_size(r.left_top()+Vec2::new(12.,12.)*s,Vec2::new(bw,r.height()-24.*s));
  p.rect_filled(blade.translate(Vec2::new(8.,4.)*s),22.,Color32::from_black_alpha(95));
  p.rect_filled(blade,22.,Color32::from_rgb(35,40,52));
  p.rect_stroke(blade,22.,egui::Stroke::new(1.0,Color32::from_white_alpha(26)),egui::StrokeKind::Inside);
  let left=blade.left()+18.*s;
  living::text(ui,Pos2::new(left,blade.top()+24.*s),Align2::LEFT_TOP,"Quick settings",25.*s,true,living::WHITE);
  living::text(ui,Pos2::new(left,blade.top()+63.*s),Align2::LEFT_TOP,"NovaTV controls",13.*s,false,living::MUTED);
  let gap=10.*s;let cw=(bw-36.*s-gap)/2.;
  let y=blade.top()+101.*s;let head_h=44.*s;
  for (col,label) in ["Close","All settings"].iter().enumerate(){
   let rr=Rect::from_min_size(Pos2::new(left+col as f32*(cw+gap),y),Vec2::new(cw,head_h));
   let id=ui.id().with(("quick-header",col));
   let res=living::button(ui,rr,id,label,self.selected(0,col),false,s);
   self.hover(ui,&res,0,col);if res.clicked(){self.focus(0,col);self.quick_action(col,ctx);return;}
  }
  let pointer=if self.overlay.is_some(){"On"}else{"Off"};
  let remote=if self.pairing.is_some(){"Enabled"}else{"Not paired"};
  let items=[("Volume","Down","−"),("Volume","Up","+"),("Sound","Toggle mute","♪"),("Screen","Turn off","⏻"),("iPhone remote",remote,"↗"),("Magic Pointer",pointer,"◎")];
  let h=((blade.height()-210.*s-2.*gap)/3.).clamp(64.*s,132.*s);
  for(i,(label,value,glyph))in items.into_iter().enumerate(){
   let row=i/2+1;let col=i%2;let rr=Rect::from_min_size(Pos2::new(left+col as f32*(cw+gap),y+head_h+15.*s+(row-1)as f32*(h+gap)),Vec2::new(cw,h));
   let id=ui.id().with(("quick-tile",i));
   let res=living::quick_tile(ui,rr,id,label,value,glyph,self.selected(row,col),s);
   self.hover(ui,&res,row,col);if res.clicked(){self.focus(row,col);self.quick_action(i+2,ctx);return;}
  }
  living::text(ui,blade.left_bottom()+Vec2::new(18.,-20.)*s,Align2::LEFT_BOTTOM,"Back / Esc to close",12.*s,false,living::MUTED);
 }
 fn apps_ui(&mut self,ui:&mut egui::Ui,r:Rect,s:f32,ctx:&egui::Context){
  self.heading(ui,r,s,"Apps","Your entertainment collection");
  let m=46.*s;let gap=20.*s;let w=(r.width()-2.*m-4.*gap)/5.;let h=144.*s;
  for(i,n)in ORDER.into_iter().enumerate(){
   let row=i/5+1;let col=i%5;let rr=Rect::from_min_size(Pos2::new(r.left()+m+col as f32*(w+gap),r.top()+194.*s+(row-1) as f32*(h+gap+14.*s)),Vec2::new(w,h));
   let id=ui.id().with(("app",n));let res=living::app(ui,rr,id,n,APPS[n],self.selected(row,col),Some(self.install_label(n)),s);self.click(ui,&res,row,col,ctx);
  }
  let y=r.bottom()-108.*s;let x=r.left()+m;
  for (col,label) in [format!("Manage {}",APPS[self.selected_app]),"Refresh modules".into()].iter().enumerate(){
   let rr=Rect::from_min_size(Pos2::new(x+col as f32*250.*s,y),Vec2::new(234.*s,46.*s));let id=ui.id().with(("appaction",col));
   let res=living::button(ui,rr,id,label,self.selected(3,col),col==0,s);self.click(ui,&res,3,col,ctx);
  }
 }
 fn library_ui(&mut self,ui:&mut egui::Ui,r:Rect,s:f32,ctx:&egui::Context){
  let subtitle=if self.videos.is_empty(){"Add videos to your Windows Videos folder to watch them here.".to_owned()}else{format!("{} videos on this computer · Page {}",self.videos.len(),self.library_offset/8+1)};
  self.heading(ui,r,s,"Your library",&subtitle);
  let m=45.*s;let gap=16.*s;let w=(r.width()-2.*m-3.*gap)/4.;let h=155.*s;
  if self.videos.is_empty(){let empty=Rect::from_min_size(Pos2::new(r.left()+m,r.top()+205.*s),Vec2::new(r.width()-2.*m,230.*s));living::panel(ui,empty);
   living::text(ui,empty.center()-Vec2::new(0.,18.*s),Align2::CENTER_CENTER,"No videos yet",27.*s,true,living::WHITE);
   living::text(ui,empty.center()+Vec2::new(0.,20.*s),Align2::CENTER_CENTER,"Open Videos below, then add a movie or recording.",16.*s,false,living::MUTED);
  }else{
   let items=self.videos.iter().skip(self.library_offset).take(8).map(|v|(living::truncate(&v.title,28),library::size(v.bytes))).collect::<Vec<_>>();
   for(i,(title,sub))in items.iter().enumerate(){let row=i/4+1;let col=i%4;let rr=Rect::from_min_size(Pos2::new(r.left()+m+col as f32*(w+gap),r.top()+205.*s+(row-1) as f32*(h+gap)),Vec2::new(w,h));let id=ui.id().with(("video",self.library_offset+i));
    let res=living::feature(ui,rr,id,&self.art,0,title,sub,self.selected(row,col),s);self.click(ui,&res,row,col,ctx);
   }
  }
  let y=r.bottom()-108.*s;for(col,label)in ["Previous","Next","Refresh","Open Videos folder"].iter().enumerate(){
   let rr=Rect::from_min_size(Pos2::new(r.left()+m+col as f32*224.*s,y),Vec2::new(210.*s,46.*s));let id=ui.id().with(("libaction",col));
   let res=living::button(ui,rr,id,label,self.selected(3,col),col==3,s);self.click(ui,&res,3,col,ctx);
  }
 }
 fn settings_ui(&mut self,ui:&mut egui::Ui,r:Rect,s:f32,ctx:&egui::Context){
  self.heading(ui,r,s,"Settings","Control NovaTV, your iPhone remote and this display.");
  let labels=[if self.pairing.is_some(){"Revoke remote key"}else{"Pair iPhone"},if self.overlay.is_some(){"Magic Pointer · On"}else{"Magic Pointer · Off"},"Screen power","Mute","Volume down","Volume up","Refresh modules","Exit NovaTV"];
  let m=45.*s;let gap=15.*s;let w=(r.width()-2.*m-gap*3.)/4.;let h=57.*s;
  for(i,label)in labels.iter().enumerate(){let row=i/4+1;let col=i%4;let rr=Rect::from_min_size(Pos2::new(r.left()+m+col as f32*(w+gap),r.top()+202.*s+(row-1)as f32*(h+gap)),Vec2::new(w,h));let id=ui.id().with(("settings",i));
   let res=living::button(ui,rr,id,label,self.selected(row,col),i==0,s);self.click(ui,&res,row,col,ctx);
  }
  let panel=Rect::from_min_max(Pos2::new(r.left()+m,r.top()+355.*s),Pos2::new(r.right()-m,r.bottom()-65.*s));living::panel(ui,panel);
  let pos=panel.left_top()+Vec2::new(24.,24.)*s;
  if let Some(pair)=&self.pairing{
   let payload=format!("novatv://pair?host={}&key={}",pair.host,pair.key);
   let side=(panel.height()-44.*s).min(205.*s).max(75.*s);
   let qr=Rect::from_min_size(panel.left_top()+Vec2::new(22.,22.)*s,Vec2::splat(side));
   if let Ok(code)=qrcode::QrCode::new(payload.as_bytes()){
    let p=ui.painter();p.rect_filled(qr,6.,Color32::WHITE);let width=code.width();let unit=side/(width+8)as f32;
    for(i,c)in code.to_colors().iter().enumerate(){if *c==qrcode::Color::Dark{let start=qr.min+Vec2::new(((i%width)+4)as f32*unit,((i/width)+4)as f32*unit);p.rect_filled(Rect::from_min_size(start,Vec2::splat(unit+0.07)),0.,Color32::BLACK);}}
   }
   let p=Pos2::new(qr.right()+28.*s,qr.top()+5.*s);
   living::text(ui,p,Align2::LEFT_TOP,"Connect your iPhone",26.*s,true,living::WHITE);
   living::text(ui,p+Vec2::new(0.,43.)*s,Align2::LEFT_TOP,"Open NovaTV Remote and scan this QR code.",17.*s,false,living::MUTED);
   living::text(ui,p+Vec2::new(0.,76.)*s,Align2::LEFT_TOP,&format!("Local address  {}:47821",pair.host),16.*s,true,living::WHITE);
   living::text(ui,p+Vec2::new(0.,105.)*s,Align2::LEFT_TOP,&format!("Manual key  {}",pair.key),12.*s,false,living::MUTED);
   living::text(ui,p+Vec2::new(0.,132.)*s,Align2::LEFT_TOP,"Use your private home network. Never share or forward the pairing port.",13.*s,false,living::MUTED);
  }else{
   living::text(ui,pos,Align2::LEFT_TOP,"Your iPhone is your remote.",27.*s,true,living::WHITE);
   living::text(ui,pos+Vec2::new(0.,48.)*s,Align2::LEFT_TOP,"Select Pair iPhone to create a private pairing key and QR code.",17.*s,false,living::MUTED);
   living::text(ui,pos+Vec2::new(0.,83.)*s,Align2::LEFT_TOP,"Use the directional pad, touchpad or motion pointer in NovaTV Remote.",16.*s,false,living::MUTED);
   living::text(ui,pos+Vec2::new(0.,118.)*s,Align2::LEFT_TOP,"Screen power controls the monitor only. The PC remains running.",15.*s,false,living::MUTED);
  }
 }
 fn detail_ui(&mut self,ui:&mut egui::Ui,r:Rect,s:f32,ctx:&egui::Context){
  let n=self.selected_app;self.heading(ui,r,s,APPS[n],self.install_label(n));
  let m=45.*s;let p=Rect::from_min_size(Pos2::new(r.left()+m,r.top()+205.*s),Vec2::new(r.width()-2.*m,255.*s));living::panel(ui,p);
  let logo=Rect::from_min_size(p.min+Vec2::new(25.,25.)*s,Vec2::new(250.*s,205.*s));ui.painter().rect_filled(logo,18.,Color32::from_rgb(9,15,23));living::mark(ui,logo.shrink(34.*s),n,APPS[n],s);
  let x=logo.right()+35.*s;let y=p.top()+32.*s;
  living::text(ui,Pos2::new(x,y),Align2::LEFT_TOP,APPS[n],31.*s,true,living::WHITE);
  let line=if self.modules[n]{"Ready to open inside NovaTV."}else{"Add this service to your NovaTV collection."};
  living::text(ui,Pos2::new(x,y+53.*s),Align2::LEFT_TOP,line,17.*s,false,living::MUTED);
  living::text(ui,Pos2::new(x,y+90.*s),Align2::LEFT_TOP,runtime::auth_hint(n),15.*s,false,living::MUTED);
  living::text(ui,Pos2::new(x,y+120.*s),Align2::LEFT_TOP,"Some sign-in methods and protected playback are not supported in embedded views.",15.*s,false,living::MUTED);
  let labels=[if self.modules[n]{"Open"}else{"Install"},"About module",if self.pins[n]{"Remove from dock"}else{"Add to dock"},"Back"];
  let w=(r.width()-2.*m-3.*15.*s)/4.;
  for(col,label)in labels.iter().enumerate(){let rr=Rect::from_min_size(Pos2::new(r.left()+m+col as f32*(w+15.*s),r.bottom()-118.*s),Vec2::new(w,49.*s));let id=ui.id().with(("detail",col));
   let res=living::button(ui,rr,id,label,self.selected(1,col),col==0,s);self.click(ui,&res,1,col,ctx);
  }
 }
 fn draw(&mut self,ui:&mut egui::Ui,ctx:&egui::Context){
  let size=ui.available_size().max(Vec2::new(320.,200.));let(r,_)=ui.allocate_exact_size(size,egui::Sense::hover());
  let s=(r.width()/1440.).min(r.height()/810.).clamp(0.35,2.0);
  living::background(ui,r);self.header(ui,r,s,ctx);
  let content=if self.page==Page::Quick{self.quick_return}else{self.page};
  match content{Page::Home=>self.home_ui(ui,r,s,ctx),Page::Apps=>self.apps_ui(ui,r,s,ctx),Page::Library=>self.library_ui(ui,r,s,ctx),Page::Settings=>self.settings_ui(ui,r,s,ctx),Page::Detail=>self.detail_ui(ui,r,s,ctx),Page::Quick=>{}}
  if self.page==Page::Quick{self.quick_ui(ui,r,s,ctx);return;}
  if !self.message.is_empty()&&self.message_at.elapsed()<Duration::from_secs(8){
   let msg=living::truncate(&self.message,115);
   living::text(ui,Pos2::new(r.center().x,r.bottom()-20.*s),Align2::CENTER_CENTER,&msg,14.*s,true,living::WHITE);
  }else{
   living::text(ui,Pos2::new(r.center().x,r.bottom()-18.*s),Align2::CENTER_CENTER,"Arrow keys to browse   ·   OK / Enter to open   ·   Back / Esc to return",12.*s,false,living::MUTED);
  }
 }
}
impl eframe::App for Tv{
 fn update(&mut self,ctx:&egui::Context,frame:&mut eframe::Frame){
  ctx.request_repaint_after(Duration::from_secs(1));
  if let Some(path)=self.capture_path.as_ref(){
   let shot=ctx.input(|i|i.events.iter().find_map(|e|if let egui::Event::Screenshot{image,..}=e{Some(image.clone())}else{None}));
   if let Some(shot)=shot{let pixels=shot.pixels.iter().flat_map(|p|p.to_array()).collect::<Vec<_>>();if let Err(e)=image::save_buffer(path,&pixels,shot.size[0] as u32,shot.size[1] as u32,image::ColorType::Rgba8){write_startup_log(&format!("Screenshot failed: {e}"));}ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;}
  }
  if self.pairing.is_some(){ctx.request_repaint_after(Duration::from_millis(16));let commands:Vec<_>=self.pairing.as_ref().unwrap().rx.try_iter().take(32).collect();for c in commands{self.command(c,ctx);}}
  let elapsed=self.started.elapsed().as_secs_f32();
  if elapsed<1.3{ctx.request_repaint();egui::CentralPanel::default().frame(egui::Frame::new().fill(living::INK)).show(ctx,|ui|{design::logo(ui.painter(),ui.max_rect().center(),1.,(elapsed*2.5).min(1.));});return;}
  let keys=ctx.input(|i|[i.key_pressed(egui::Key::ArrowRight),i.key_pressed(egui::Key::ArrowLeft),i.key_pressed(egui::Key::ArrowUp),i.key_pressed(egui::Key::ArrowDown),i.key_pressed(egui::Key::Escape),i.key_pressed(egui::Key::Enter),i.modifiers.ctrl&&i.key_pressed(egui::Key::Q)]);
  if self.session.is_none(){if keys[0]{self.move_focus(1,0);}if keys[1]{self.move_focus(-1,0);}if keys[2]{self.move_focus(0,-1);}if keys[3]{self.move_focus(0,1);}if keys[4]{self.back();}if keys[5]{self.activate(ctx);}if keys[6]{ctx.send_viewport_cmd(egui::ViewportCommand::Close);}}else if keys[4]{self.close_session();self.go_home();}
  if let Some(n)=self.pending_service.take(){
   let r=Self::session_bounds(ctx.input(|i|i.screen_rect()));
   match runtime::Session::open(frame,n,r,ctx.pixels_per_point()){Ok(session)=>self.session=Some(session),Err(e)=>{self.detail(n);self.notify(e);}}
  }
  if let Some(session)=self.session.as_mut(){
   if let Err(e)=session.update(Self::session_bounds(ctx.input(|i|i.screen_rect())),ctx.pixels_per_point()){self.close_session();self.notify(e);}
  }
  if self.session.is_some(){
   egui::CentralPanel::default().frame(egui::Frame::new().fill(living::INK).inner_margin(0)).show(ctx,|ui|self.session_ui(ui,ctx));
   ctx.request_repaint_after(Duration::from_millis(100));return;
  }
  egui::CentralPanel::default().frame(egui::Frame::new().fill(living::INK).inner_margin(0)).show(ctx,|ui|self.draw(ui,ctx));
  if self.capture_path.is_some()&&!self.capture_requested&&elapsed>3.0{self.capture_requested=true;ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));ctx.request_repaint();}
 }
}
fn write_startup_log(text:&str){
 let base=std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("NovaTV");
 let _=std::fs::create_dir_all(&base);let _=std::fs::write(base.join("startup-error.log"),text);
}
fn main()->eframe::Result{
 std::panic::set_hook(Box::new(|info|write_startup_log(&info.to_string())));
 platform::keep_awake();
 let args=std::env::args_os().skip(1).collect::<Vec<_>>();
 if args.iter().any(|a|a=="--tv-account"){if let Err(e)=runtime::prepare_tv_account(){write_startup_log(&e);}}
 let wgpu=args.iter().any(|a|a=="--wgpu");
 let explicit=wgpu||args.iter().any(|a|a=="--glow");
 let capture=args.windows(2).find(|a|a[0]=="--capture").map(|a|PathBuf::from(&a[1]));
 let capture_apps=args.iter().any(|a|a=="--capture-apps");
 let mut viewport=egui::ViewportBuilder::default().with_fullscreen(capture.is_none());
 if capture.is_some(){viewport=viewport.with_inner_size([1280.,720.]).with_decorations(false);}
 let renderer=if wgpu{eframe::Renderer::Wgpu}else{eframe::Renderer::Glow};
 let result=eframe::run_native("NovaTV",eframe::NativeOptions{viewport,renderer,..Default::default()},Box::new(move|cc|{
  egui_extras::install_image_loaders(&cc.egui_ctx);design::install_fonts(&cc.egui_ctx);
  cc.egui_ctx.set_visuals(egui::Visuals::dark());let mut tv=Tv::new(&cc.egui_ctx,true);
  tv.capture_path=capture;if capture_apps{tv.go(Page::Apps);}Ok(Box::new(tv))
 }));
 if let Err(e)=&result{
  write_startup_log(&format!("Renderer {:?}: {e:?}",renderer));
  if !explicit{
   if let Ok(exe)=std::env::current_exe(){if std::process::Command::new(exe).args(&args).arg("--wgpu").spawn().is_ok(){return Ok(());}}
  }
 }
 result
}
#[cfg(test)]
mod tests{
 use super::*;
 fn tv()->Tv{let ctx=egui::Context::default();design::install_fonts(&ctx);Tv::new(&ctx,false)}
 #[test]fn favorites_and_navigation(){let mut tv=tv();tv.pins=DEFAULT_PINS;assert_eq!(tv.home_ids(),vec![4,3,1,2,10,7,0]);assert_eq!(tv.page,Page::Home);tv.move_focus(0,1);assert_eq!(tv.row,2);for _ in 0..20{tv.move_focus(1,0);}assert_eq!(tv.col,6);tv.move_focus(0,-1);assert_eq!(tv.col,3);}
 #[test]fn app_grid_navigation(){let mut tv=tv();tv.page=Page::Apps;tv.row=1;tv.col=3;tv.move_focus(0,1);assert_eq!(tv.row,2);assert_eq!(tv.selected_app,ORDER[8]);tv.move_focus(0,1);assert_eq!(tv.col,1);}
 #[test]fn empty_library_navigation(){let mut tv=tv();tv.page=Page::Library;tv.row=1;tv.clamp_focus();assert_eq!(tv.row,3);tv.move_focus(0,-1);assert_eq!(tv.row,0);}
 #[test]fn streaming_tile_stays_in_nova(){let mut tv=tv();tv.modules[7]=true;tv.launch(7);assert_eq!(tv.pending_service,Some(7));assert_eq!(tv.selected_app,7);tv.close_session();assert!(tv.pending_service.is_none());}
 #[test]fn quick_settings_preserves_page(){let mut tv=tv();tv.page=Page::Apps;tv.open_quick();assert_eq!(tv.page,Page::Quick);assert_eq!(tv.page_rows(),[2,2,2,2]);tv.back();assert_eq!(tv.page,Page::Apps);}
 #[test]fn detail_back(){let mut tv=tv();tv.page=Page::Apps;tv.detail(3);assert_eq!(tv.page,Page::Detail);tv.back();assert_eq!(tv.page,Page::Apps);}
 #[test]fn render_home_and_apps_at_720p(){
  let ctx=egui::Context::default();egui_extras::install_image_loaders(&ctx);design::install_fonts(&ctx);let mut tv=Tv::new(&ctx,false);
  for page in [Page::Home,Page::Apps,Page::Library,Page::Settings,Page::Detail,Page::Quick]{
   tv.page=page;tv.clamp_focus();
   let out=ctx.run(egui::RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,Vec2::new(1280.,720.))),..Default::default()},|ctx|{egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(0)).show(ctx,|ui|tv.draw(ui,ctx));});
   assert!(!out.shapes.is_empty());
  }
 }
}
