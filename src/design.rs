use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
pub const BG: Color32=Color32::from_rgb(10,11,16);
pub const PURPLE: Color32=Color32::from_rgb(154,137,255);
pub fn color(rgb:[u8;3])->Color32{Color32::from_rgb(rgb[0],rgb[1],rgb[2])}
pub fn install_fonts(ctx:&egui::Context){
 let mut fonts=egui::FontDefinitions::default();
 let mut display=fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
 if let Some(win)=std::env::var_os("WINDIR"){
  let dir=std::path::PathBuf::from(win).join("Fonts");
  for (name,file) in [("Nova UI","segoeui.ttf"),("Nova Display","segoeuib.ttf")]{
   if let Ok(bytes)=std::fs::read(dir.join(file)){
    fonts.font_data.insert(name.into(),std::sync::Arc::new(egui::FontData::from_owned(bytes)));
    if name=="Nova UI"{fonts.families.entry(FontFamily::Proportional).or_default().insert(0,name.into());}
    else{display.insert(0,name.into());}
   }
  }
 }
 fonts.families.insert(FontFamily::Name("display".into()),display);
 ctx.set_fonts(fonts);
}
fn bold(size:f32)->FontId{FontId::new(size,FontFamily::Name("display".into()))}
fn svg(ui:&Ui,uri:&'static str,data:&'static [u8],rect:Rect){
 egui::Image::from_bytes(uri,data).fit_to_exact_size(rect.size()).paint_at(ui,rect);
}
macro_rules! art {($ui:expr,$name:literal,$rect:expr)=>{svg($ui,concat!("bytes://novatv/",$name,".svg"),include_bytes!(concat!("../assets/",$name,".svg")),$rect)}}
fn icon(ui:&Ui,name:&str,r:Rect){
 match name {
 "Home"=>art!(ui,"home",r),"Apps"=>art!(ui,"apps",r),"Setup"=>art!(ui,"setup",r),"Exit"=>art!(ui,"exit",r),
 "Sport"=>art!(ui,"sport",r),"Games"=>art!(ui,"games",r),"Gallery+"=>art!(ui,"gallery",r),"Music"=>art!(ui,"music",r),"Home office"=>art!(ui,"office",r),
 _=>{}
 }
}
pub fn focus(p:&egui::Painter,r:Rect,selected:bool){
 if selected{
  p.rect_stroke(r.expand(4.),16.,Stroke::new(2.5_f32,Color32::from_white_alpha(17)),StrokeKind::Outside);
  p.rect_stroke(r.expand(1.),13.,Stroke::new(1.7_f32,Color32::from_white_alpha(235)),StrokeKind::Outside);
 }
}
fn focus_rect(ui:&Ui,r:Rect,selected:bool,id:egui::Id)->Rect{
 let v=ui.ctx().animate_bool(id,selected);
 if v>0.001{ui.ctx().request_repaint();}
 let r=r.expand(v*2.);
 if selected{ui.painter().rect_filled(r.expand(3.),15.,Color32::from_white_alpha(8));}
 r
}
pub fn logo(p:&egui::Painter,center:Pos2,s:f32,alpha:f32){
 let c=Color32::from_rgb(159,144,255).gamma_multiply(alpha);
 let x=center.x-112.*s;let y=center.y;
 let points=vec![Pos2::new(x-22.*s,y-27.*s),Pos2::new(x+27.*s,y),Pos2::new(x-22.*s,y+27.*s)];
 p.add(Shape::convex_polygon(points,c,Stroke::NONE));
 p.text(Pos2::new(center.x-63.*s,y),Align2::LEFT_CENTER,"NovaTV",bold(52.*s),Color32::WHITE.gamma_multiply(alpha));
}
pub fn hero(ui:&mut Ui,w:f32,h:f32,selected:bool,remote:bool)->Response{
 let (r,response)=ui.allocate_exact_size(Vec2::new(w,h),Sense::click());
 let p=ui.painter();
 p.rect_filled(r,22.,Color32::from_rgb(24,27,42));
 art!(ui,"hero",r);
 let scale=(r.width()/1250.).min(h/280.).clamp(0.52,1.3);
 let x=r.left()+42.*scale;let y=r.center().y;
 p.text(Pos2::new(x,y-74.*scale),Align2::LEFT_CENTER,"NOVA  /  HOME",bold(13.*scale),Color32::from_rgb(177,168,228));
 p.text(Pos2::new(x,y-24.*scale),Align2::LEFT_CENTER,"Your TV. Your world.",bold(48.*scale),Color32::WHITE);
 p.text(Pos2::new(x,y+30.*scale),Align2::LEFT_CENTER,"Everything you love, in one place.",FontId::proportional(19.*scale),Color32::from_rgb(201,202,214));
 let chip=Rect::from_min_size(Pos2::new(x,y+66.*scale),Vec2::new(138.*scale,39.*scale));
 p.rect_filled(chip,12.,Color32::from_white_alpha(32));
 p.text(chip.center(),Align2::CENTER_CENTER,"Settings  ›",bold(14.*scale),Color32::WHITE);
 p.text(r.right_top()+Vec2::new(-24.,18.),Align2::RIGHT_TOP,chrono::Local::now().format("%H:%M").to_string(),bold(26.*scale),Color32::WHITE);
 p.text(r.right_top()+Vec2::new(-24.,49.*scale),Align2::RIGHT_TOP,chrono::Local::now().format("%a %d %b").to_string(),FontId::proportional(12.*scale),Color32::from_gray(200));
 if remote{p.circle_filled(r.right_bottom()+Vec2::new(-23.,-22.),4.,Color32::from_rgb(94,213,147));p.text(r.right_bottom()+Vec2::new(-36.,-22.),Align2::RIGHT_CENTER,"Remote enabled",FontId::proportional(11.),Color32::from_gray(213));}
 focus(p,r,selected);response
}
pub fn nav(ui:&mut Ui,size:Vec2,label:&str,active:bool,selected:bool)->Response{
 let (r,response)=ui.allocate_exact_size(size,Sense::click());
 let p=ui.painter();
 if active||selected||response.hovered(){p.rect_filled(r.shrink(2.),12.,Color32::from_white_alpha(if active{25}else{16}));}
 icon(ui,label,Rect::from_center_size(Pos2::new(r.center().x,r.center().y-7.),Vec2::splat((size.y*0.40).clamp(16.,30.))));
 p.text(Pos2::new(r.center().x,r.bottom()-11.),Align2::CENTER_CENTER,if label=="Setup"{"Settings"}else{label},FontId::proportional(10.),Color32::from_gray(210));
 focus(p,r,selected);response
}
pub fn category(ui:&mut Ui,size:Vec2,label:&str,fill:Color32,selected:bool)->Response{
 let (rect,response)=ui.allocate_exact_size(size,Sense::click());
 let r=focus_rect(ui,rect,selected,response.id);
 let p=ui.painter();
 p.rect_filled(r,13.,fill.gamma_multiply(0.55));
 p.rect_stroke(r,13.,Stroke::new(1_f32,Color32::from_white_alpha(22)),StrokeKind::Inside);
 let s=(size.y*0.42).clamp(20.,32.);
 icon(ui,label,Rect::from_center_size(Pos2::new(r.left()+s*0.9+10.,r.center().y),Vec2::splat(s)));
 p.text(Pos2::new(r.left()+s*1.6+17.,r.center().y),Align2::LEFT_CENTER,label,bold((size.y*0.27).clamp(11.,19.)),Color32::WHITE);
 focus(p,r,selected);response
}
fn has_brand(label:&str)->bool{matches!(label,"Apps"|"DELTA TV"|"YouTube"|"Netflix"|"Twitch"|"Spotify"|"Apple TV"|"Disney+"|"Prime Video"|"Pathé Thuis"|"Videoland")}
pub fn tile(ui:&mut Ui,size:Vec2,label:&str,subtitle:&str,fill:Color32,text:Color32,selected:bool)->Response{
 let (rect,response)=ui.allocate_exact_size(size,Sense::click());
 let r=focus_rect(ui,rect,selected,response.id);
 let p=ui.painter();
 let brand=has_brand(label);
 let fill=match label{"YouTube"|"Netflix"=>Color32::from_rgb(246,246,249),"Twitch"=>Color32::from_rgb(103,45,210),"Spotify"=>Color32::from_rgb(20,165,83),"Apple TV"=>Color32::from_rgb(29,30,35),"Apps"=>Color32::from_rgb(42,45,55),_=>fill};
 p.rect_filled(r,13.,fill);
 p.rect_stroke(r,13.,Stroke::new(1_f32,Color32::from_white_alpha(22)),StrokeKind::Inside);
 let center=r.center()+Vec2::new(0.,if subtitle.is_empty(){0.}else{-size.y*0.11});
 let h=size.y*if subtitle.is_empty(){0.66}else{0.48};
 let img=Rect::from_center_size(center,Vec2::new(size.x*0.76,h));
 match label{
 "YouTube"=>art!(ui,"youtube",img),"Netflix"=>art!(ui,"netflix",img),"Twitch"=>art!(ui,"twitch",Rect::from_center_size(center,Vec2::splat(h*0.78))),
 "Spotify"=>art!(ui,"spotify",Rect::from_center_size(center,Vec2::splat(h*0.84))),"Apple TV"=>art!(ui,"appletv",img),
 "Apps"=>{
  icon(ui,"Apps",Rect::from_center_size(center+Vec2::new(0.,-h*0.14),Vec2::splat(h*0.56)));
  p.text(center+Vec2::new(0.,h*0.42),Align2::CENTER_CENTER,"Apps",bold((size.y*0.15).clamp(11.,16.)),Color32::WHITE);
 },
 "DELTA TV"=>{
  let d=center+Vec2::new(0.,-h*0.15);
  for n in 0..3{let radius=h*(0.16+n as f32*0.09);let points=(0..=18).map(|i|{let a=3.35+i as f32/18.*1.36;d+Vec2::new(radius*a.cos(),radius*a.sin())}).collect();p.add(Shape::line(points,Stroke::new(2.5_f32,Color32::WHITE)));}
  p.circle_filled(d,3.,Color32::WHITE);
  p.text(center+Vec2::new(0.,h*0.35),Align2::CENTER_CENTER,"DELTA TV",bold((size.x*0.16).clamp(10.,22.)),Color32::WHITE);
 },
 "Disney+"=>{
  let fs=(size.x*0.21).clamp(13.,30.);
  p.text(center,Align2::CENTER_CENTER,"Disney+",bold(fs),Color32::WHITE);
  let pts=(0..=30).map(|i|{let t=i as f32/30.;center+Vec2::new((t-0.5)*size.x*0.72,-fs*0.55-12.*(t*std::f32::consts::PI).sin())}).collect();
  p.add(Shape::line(pts,Stroke::new(1.7_f32,Color32::from_rgb(90,203,255))));
 },
 "Prime Video"=>{
  p.text(center-Vec2::new(0.,h*0.12),Align2::CENTER_CENTER,"prime",bold((size.x*0.22).clamp(12.,27.)),Color32::WHITE);
  p.text(center+Vec2::new(0.,h*0.24),Align2::CENTER_CENTER,"video",bold((size.x*0.19).clamp(12.,24.)),Color32::WHITE);
 },
 "Pathé Thuis"=>{
  p.text(center-Vec2::new(0.,h*0.13),Align2::CENTER_CENTER,"PATHÉ",bold((size.x*0.21).clamp(11.,26.)),Color32::BLACK);
  p.text(center+Vec2::new(0.,h*0.32),Align2::CENTER_CENTER,"THUIS",bold((size.x*0.13).clamp(10.,18.)),Color32::BLACK);
 },
 "Videoland"=>{
  p.text(center-Vec2::new(0.,h*0.12),Align2::CENTER_CENTER,"V",bold(h*0.68),Color32::WHITE);
  p.text(center+Vec2::new(0.,h*0.48),Align2::CENTER_CENTER,"Videoland",FontId::proportional((size.x*0.12).clamp(10.,16.)),Color32::WHITE);
 },
 _=>{
  let fs=(size.x/(label.chars().count().max(5) as f32*0.57)).clamp(11.,24.).min(size.y*0.29);
  p.text(center,Align2::CENTER_CENTER,label,bold(fs),text);
 }
 }
 if !subtitle.is_empty(){p.text(Pos2::new(r.center().x,r.bottom()-size.y*0.17),Align2::CENTER_CENTER,subtitle,FontId::proportional((size.y*0.15).clamp(11.,15.)),if brand&&(label=="YouTube"||label=="Netflix"||label=="Pathé Thuis"){Color32::from_gray(75)}else{Color32::from_gray(220)});}
 focus(p,r,selected);response
}
pub fn cover(ui:&mut Ui,size:Vec2,n:usize,selected:bool)->Response{
 let (rect,response)=ui.allocate_exact_size(size,Sense::click());
 let r=focus_rect(ui,rect,selected,response.id);
 let p=ui.painter();
 p.rect_filled(r,13.,Color32::from_rgb(28,30,42));
 let (title,sub)=match n{
 1=>{art!(ui,"cover-live",r);("Live television","DELTA TV")},
 4=>{art!(ui,"cover-cinema",r);("Movie night","Netflix")},
 2=>{art!(ui,"cover-gaming",r);("Live gaming","Twitch")},
 7=>{art!(ui,"cover-listen",r);("Your soundtrack","Spotify")},
 3=>{art!(ui,"cover-discover",r);("Discover more","YouTube")},
 _=>{art!(ui,"cover-cinema",r);("Entertainment",match n{5=>"Disney+",6=>"Prime Video",8=>"Pathé Thuis",9=>"Videoland",10=>"Apple TV",_=>"Apps"})}
 };
 let s=(size.x/275.).clamp(0.5,1.2);
 p.text(r.left_bottom()+Vec2::new(15.*s,-36.*s),Align2::LEFT_BOTTOM,title,bold(20.*s),Color32::WHITE);
 p.text(r.left_bottom()+Vec2::new(15.*s,-15.*s),Align2::LEFT_BOTTOM,sub,FontId::proportional(12.*s),Color32::from_gray(213));
 focus(p,r,selected);response
}
pub fn row_title(ui:&mut Ui,label:&str){
 ui.label(egui::RichText::new(label).font(bold(21.)).color(Color32::WHITE));
}
