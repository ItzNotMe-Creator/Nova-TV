use eframe::egui::{self,Align2,Color32,FontId,FontFamily,Pos2,Rect,Response,Sense,Stroke,StrokeKind,Ui,Vec2};
pub const INK:Color32=Color32::from_rgb(12,16,24);
pub const WHITE:Color32=Color32::from_rgb(247,248,251);
pub const MUTED:Color32=Color32::from_rgb(172,184,199);
fn font(s:f32,heavy:bool)->FontId{if heavy{FontId::new(s,FontFamily::Name("display".into()))}else{FontId::proportional(s)}}
pub fn text(ui:&Ui,p:Pos2,a:Align2,t:&str,size:f32,heavy:bool,c:Color32){ui.painter().text(p,a,t,font(size,heavy),c);}
fn c(r:u8,g:u8,b:u8,a:u8)->Color32{Color32::from_rgba_unmultiplied(r,g,b,a)}
pub fn gradient(ui:&Ui,r:Rect,tl:Color32,tr:Color32,bl:Color32,br:Color32){
 let mut m=egui::Mesh::default();
 m.colored_vertex(r.left_top(),tl);m.colored_vertex(r.right_top(),tr);m.colored_vertex(r.left_bottom(),bl);m.colored_vertex(r.right_bottom(),br);
 m.add_triangle(0,1,2);m.add_triangle(2,1,3);ui.painter().add(egui::Shape::mesh(m));
}
pub fn background(ui:&Ui,r:Rect){
 // Dark, cool ambient colors instead of a giant branded billboard.
 gradient(ui,r,Color32::from_rgb(24,43,60),Color32::from_rgb(19,31,45),Color32::from_rgb(8,12,19),Color32::from_rgb(8,15,20));
 let top=Rect::from_min_max(r.min,Pos2::new(r.right(),r.top()+r.height()*0.66));
 gradient(ui,top,c(28,66,79,70),c(37,61,83,70),Color32::TRANSPARENT,Color32::TRANSPARENT);
}
fn response(ui:&mut Ui,r:Rect,id:egui::Id)->Response{ui.interact(r,id,Sense::click())}
fn focus_shape(ui:&Ui,r:Rect,selected:bool,id:egui::Id,amount:f32)->Rect{
 let v=ui.ctx().animate_bool(id,selected);
 if v>0.001&&v<0.999{ui.ctx().request_repaint();}
 let rr=r.expand(v*amount);
 if v>0.01{ui.painter().rect_filled(rr.translate(Vec2::new(0.,5.)).expand(5.),18.,c(0,0,0,(85.*v) as u8));}
 rr
}
fn ring(ui:&Ui,r:Rect,selected:bool,radius:f32){
 if selected{
  ui.painter().rect_stroke(r.expand(3.),radius+3.,Stroke::new(3_f32,c(224,241,255,16)),StrokeKind::Outside);
  ui.painter().rect_stroke(r.expand(1.),radius+1.,Stroke::new(1.7_f32,c(248,252,255,238)),StrokeKind::Outside);
 }
}
fn svg(ui:&Ui,uri:&'static str,data:&'static [u8],r:Rect){egui::Image::from_bytes(uri,data).fit_to_exact_size(r.size()).paint_at(ui,r);}
macro_rules! art{($ui:expr,$name:literal,$r:expr)=>{svg($ui,concat!("bytes://novatv/",$name,".svg"),include_bytes!(concat!("../assets/",$name,".svg")),$r)}}
pub fn nav(ui:&mut Ui,r:Rect,id:egui::Id,label:&str,active:bool,selected:bool,s:f32)->Response{
 let resp=response(ui,r,id);
 let p=ui.painter();
 if active||selected||resp.hovered(){p.rect_filled(r,22.,if active{c(235,243,250,230)}else{c(255,255,255,22)});}
 text(ui,r.center(),Align2::CENTER_CENTER,label,16.*s,true,if active{Color32::from_rgb(18,26,34)}else{WHITE});
 if selected&&!active{ring(ui,r,true,22.);}
 resp
}
pub fn button(ui:&mut Ui,r:Rect,id:egui::Id,label:&str,selected:bool,primary:bool,s:f32)->Response{
 let resp=response(ui,r,id);
 let rr=focus_shape(ui,r,selected,id.with("anim"),1.8*s);
 let fill=if primary{Color32::from_rgb(226,240,246)}else{c(228,241,255,19)};
 ui.painter().rect_filled(rr,12.,fill);
 if !primary{ui.painter().rect_stroke(rr,12.,Stroke::new(1_f32,c(238,247,255,27)),StrokeKind::Inside);}
 text(ui,rr.center(),Align2::CENTER_CENTER,label,17.*s,true,if primary{INK}else{WHITE});
 ring(ui,rr,selected,12.);resp
}
pub fn panel(ui:&Ui,r:Rect){
 ui.painter().rect_filled(r.translate(Vec2::new(0.,5.)),23.,c(0,0,0,55));
 ui.painter().rect_filled(r,23.,c(15,24,36,212));
 ui.painter().rect_stroke(r,23.,Stroke::new(1_f32,c(209,232,248,38)),StrokeKind::Inside);
}
pub struct Art{images:[Option<egui::TextureHandle>;4]}
impl Art{
 pub fn new(ctx:&egui::Context)->Self{
  let sources:[&[u8];4]=[
   include_bytes!(concat!(env!("OUT_DIR"),"/photo-cinema.jpg")),
   include_bytes!(concat!(env!("OUT_DIR"),"/photo-live.jpg")),
   include_bytes!(concat!(env!("OUT_DIR"),"/photo-gaming.jpg")),
   include_bytes!(concat!(env!("OUT_DIR"),"/photo-music.jpg"))];
  Self{images:std::array::from_fn(|i|{
   if sources[i].is_empty(){return None;}
   let img=image::load_from_memory(sources[i]).ok()?.thumbnail(1200,900).to_rgba8();
   let data=egui::ColorImage::from_rgba_unmultiplied([img.width() as usize,img.height() as usize],img.as_raw());
   Some(ctx.load_texture(format!("NovaTV.cover.{i}"),data,egui::TextureOptions::LINEAR))
  })}
 }
 fn paint(&self,ui:&Ui,r:Rect,index:usize){
  if let Some(tex)=self.images[index.min(3)].as_ref(){
   let a=tex.size_vec2();let src=a.x/a.y;let dst=r.width()/r.height();
   let uv=if src>dst{let x=(1.-dst/src)*0.5;Rect::from_min_max(Pos2::new(x,0.),Pos2::new(1.-x,1.))}else{let y=(1.-src/dst)*0.5;Rect::from_min_max(Pos2::new(0.,y),Pos2::new(1.,1.-y))};
   egui::Image::new((tex.id(),r.size())).fit_to_exact_size(r.size()).uv(uv).corner_radius(egui::CornerRadius::same(15)).paint_at(ui,r);
  }else{
   match index{0=>art!(ui,"cover-cinema",r),1=>art!(ui,"cover-live",r),2=>art!(ui,"cover-gaming",r),_=>art!(ui,"cover-listen",r)}
  }
 }
}
pub fn feature(ui:&mut Ui,r:Rect,id:egui::Id,artwork:&Art,index:usize,title:&str,sub:&str,selected:bool,s:f32)->Response{
 let resp=response(ui,r,id);
 let rr=focus_shape(ui,r,selected,id.with("anim"),5.*s);
 let p=ui.painter();
 p.rect_filled(rr,15.,Color32::from_rgb(22,33,45));
 let img=Rect::from_min_max(rr.min,Pos2::new(rr.right(),rr.top()+rr.height()*0.78));
 artwork.paint(ui,img,index);
 let fade=Rect::from_min_max(Pos2::new(img.left(),img.top()+img.height()*0.52),Pos2::new(img.right(),img.bottom()));
 gradient(ui,fade,Color32::TRANSPARENT,Color32::TRANSPARENT,c(9,15,24,170),c(9,15,24,170));
 let label=rr.left_bottom()+Vec2::new(15.*s,-27.*s);
 let clip=p.with_clip_rect(rr.shrink(8.));
 clip.text(label,Align2::LEFT_BOTTOM,title,font(21.*s,true),WHITE);
 clip.text(rr.left_bottom()+Vec2::new(15.*s,-9.*s),Align2::LEFT_BOTTOM,sub,font(13.*s,false),MUTED);
 p.rect_stroke(rr,15.,Stroke::new(1_f32,c(231,244,255,26)),StrokeKind::Inside);
 ring(ui,rr,selected,15.);resp
}
pub fn mark(ui:&Ui,r:Rect,n:usize,label:&str,s:f32){
 match n{
 0=>art!(ui,"apps",Rect::from_center_size(r.center(),Vec2::splat(r.height()*0.62))),
 2=>art!(ui,"twitch",Rect::from_center_size(r.center(),Vec2::splat(r.height()*0.66))),
 3=>art!(ui,"youtube-dark",r),4=>art!(ui,"netflix",r),
 7=>{
  let d=r.height()*0.63;
  art!(ui,"spotify",Rect::from_center_size(r.center()-Vec2::new(r.width()*0.23,0.),Vec2::splat(d)));
  text(ui,r.center()+Vec2::new(r.width()*0.08,0.),Align2::CENTER_CENTER,"Spotify",(16.*s).min(r.width()*0.16),true,Color32::from_rgb(68,221,128));
 },
 10=>art!(ui,"appletv",Rect::from_center_size(r.center(),Vec2::new(r.width()*0.78,r.height()))),
 1=>{text(ui,r.center(),Align2::CENTER_CENTER,"DELTA",(21.*s).min(r.width()*0.22),true,WHITE);},
 5=>text(ui,r.center(),Align2::CENTER_CENTER,"Disney+",(21.*s).min(r.width()*0.19),true,WHITE),
 6=>text(ui,r.center(),Align2::CENTER_CENTER,"prime video",(19.*s).min(r.width()*0.13),true,WHITE),
 _=>text(ui,r.center(),Align2::CENTER_CENTER,label,(19.*s).min(r.width()/(label.chars().count().max(5) as f32*0.56)),true,WHITE),
 }
}
pub fn app(ui:&mut Ui,r:Rect,id:egui::Id,n:usize,label:&str,selected:bool,caption:Option<&str>,s:f32)->Response{
 let resp=response(ui,r,id);
 let rr=focus_shape(ui,r,selected,id.with("anim"),3.5*s);
 let p=ui.painter();
 let color=match n{1=>Color32::from_rgb(15,92,130),2=>Color32::from_rgb(57,36,86),5=>Color32::from_rgb(20,41,70),6=>Color32::from_rgb(17,66,94),_=>Color32::from_rgb(14,20,29)};
 p.rect_filled(rr,12.,color);
 if selected{p.rect_filled(rr,12.,c(183,225,249,22));}
 let logo=Rect::from_center_size(rr.center()+Vec2::new(0.,if caption.is_some(){-7.*s}else{0.}),Vec2::new(rr.width()*0.72,rr.height()*if caption.is_some(){0.43}else{0.57}));
 mark(ui,logo,n,label,s);
 if let Some(cap)=caption{text(ui,rr.center_bottom()-Vec2::new(0.,8.*s),Align2::CENTER_BOTTOM,cap,12.*s,false,MUTED);}
 p.rect_stroke(rr,12.,Stroke::new(1_f32,c(240,249,255,25)),StrokeKind::Inside);
 ring(ui,rr,selected,12.);resp
}
pub fn truncate(title:&str,n:usize)->String{
 if title.chars().count()<=n{title.to_owned()}else{format!("{}…",title.chars().take(n.saturating_sub(1)).collect::<String>())}
}
