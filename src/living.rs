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
 gradient(ui,r,Color32::from_rgb(25,27,34),Color32::from_rgb(21,22,28),Color32::from_rgb(10,11,15),Color32::from_rgb(10,11,15));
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
  ui.painter().rect_stroke(r.expand(1.),radius+1.,Stroke::new(1.2_f32,c(248,252,255,235)),StrokeKind::Outside);
 }
}
fn svg(ui:&Ui,uri:&'static str,data:&'static [u8],r:Rect){egui::Image::from_bytes(uri,data).fit_to_exact_size(r.size()).paint_at(ui,r);}
macro_rules! art{($ui:expr,$name:literal,$r:expr)=>{svg($ui,concat!("bytes://novatv/",$name,".svg"),include_bytes!(concat!("../assets/",$name,".svg")),$r)}}
pub fn nav(ui:&mut Ui,r:Rect,id:egui::Id,label:&str,active:bool,selected:bool,s:f32)->Response{
 let resp=response(ui,r,id);
 let p=ui.painter();
 if active||selected||resp.hovered(){p.rect_filled(r,22.,if active{c(245,245,248,238)}else{c(255,255,255,20)});}
 text(ui,r.center(),Align2::CENTER_CENTER,label,16.*s,true,if active{Color32::from_rgb(18,26,34)}else{WHITE});
 if selected&&!active{ring(ui,r,true,22.);}
 resp
}
pub fn button(ui:&mut Ui,r:Rect,id:egui::Id,label:&str,selected:bool,primary:bool,s:f32)->Response{
 let resp=response(ui,r,id);
 let rr=focus_shape(ui,r,selected,id.with("anim"),1.8*s);
 let fill=if primary{Color32::from_rgb(240,240,243)}else{c(255,255,255,14)};
 ui.painter().rect_filled(rr,12.,fill);
 if !primary{ui.painter().rect_stroke(rr,12.,Stroke::new(1_f32,c(238,247,255,27)),StrokeKind::Inside);}
 text(ui,rr.center(),Align2::CENTER_CENTER,label,17.*s,true,if primary{INK}else{WHITE});
 ring(ui,rr,selected,12.);resp
}
pub fn panel(ui:&Ui,r:Rect){
 ui.painter().rect_filled(r.translate(Vec2::new(0.,5.)),23.,c(0,0,0,55));
 ui.painter().rect_filled(r,23.,c(29,30,36,230));
 ui.painter().rect_stroke(r,23.,Stroke::new(1_f32,c(255,255,255,21)),StrokeKind::Inside);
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
pub fn hero(ui:&mut Ui,r:Rect,id:egui::Id,artwork:&Art,index:usize,title:&str,sub:&str,s:f32)->Response{
 let resp=response(ui,r,id);
 let p=ui.painter();
 p.rect_filled(r,20.,Color32::from_rgb(20,21,26));
 artwork.paint(ui,r,index);
 let left=Rect::from_min_max(r.min,Pos2::new(r.left()+r.width()*0.72,r.bottom()));
 gradient(ui,left,c(5,6,9,242),c(5,6,9,0),c(5,6,9,248),c(5,6,9,0));
 let bottom=Rect::from_min_max(Pos2::new(r.left(),r.top()+r.height()*0.52),r.max);
 gradient(ui,bottom,Color32::TRANSPARENT,Color32::TRANSPARENT,c(5,6,9,165),c(5,6,9,132));
 let x=r.left()+34.*s;let y=r.bottom()-44.*s;
 let clip=p.with_clip_rect(r.shrink(8.));
 clip.text(Pos2::new(x,y-106.*s),Align2::LEFT_BOTTOM,"NOVA  /  DISCOVER",font(12.*s,true),Color32::from_gray(215));
 clip.text(Pos2::new(x,y-52.*s),Align2::LEFT_BOTTOM,title,font(43.*s,true),WHITE);
 clip.text(Pos2::new(x,y-24.*s),Align2::LEFT_BOTTOM,sub,font(17.*s,false),Color32::from_gray(220));
 let pill=Rect::from_min_size(Pos2::new(x,y-8.*s),Vec2::new(108.*s,34.*s));
 p.rect_filled(pill,17.,Color32::from_rgb(245,245,248));
 p.text(pill.center(),Align2::CENTER_CENTER,"Open  ›",font(14.*s,true),INK);
 p.rect_stroke(r,15.,Stroke::new(1_f32,c(255,255,255,26)),StrokeKind::Inside);
 resp
}
pub fn category(ui:&mut Ui,r:Rect,id:egui::Id,n:usize,label:&str,selected:bool,s:f32)->Response{
 let resp=response(ui,r,id);let rr=focus_shape(ui,r,selected,id.with("category-focus"),2.*s);
 let p=ui.painter();
 p.rect_filled(rr,12.,if selected{Color32::from_rgb(61,62,70)}else{Color32::from_rgb(31,32,39)});
 let ir=Rect::from_center_size(Pos2::new(rr.left()+34.*s,rr.center().y),Vec2::splat(27.*s));
 match n{4=>art!(ui,"gallery",ir),1=>art!(ui,"office",ir),2=>art!(ui,"games",ir),_=>art!(ui,"music",ir)}
 text(ui,Pos2::new(rr.left()+60.*s,rr.center().y),Align2::LEFT_CENTER,label,17.*s,true,WHITE);
 ring(ui,rr,selected,12.);resp
}
fn control_icon(ui:&Ui,r:Rect,glyph:&str){
 let p=ui.painter();let k=r.width()/24.;let c=r.center();let line=Stroke::new(1.7*k,Color32::from_gray(230));
 let pt=|x:f32,y:f32|c+Vec2::new(x,y)*k;
 match glyph{
  "−"=>{p.line_segment([pt(-7.,0.),pt(7.,0.)],line);},
  "+"=>{p.line_segment([pt(-7.,0.),pt(7.,0.)],line);p.line_segment([pt(0.,-7.),pt(0.,7.)],line);},
  "⏻"=>{let points=(0..=32).map(|i|{let a=-0.95+i as f32/32.*5.04;pt(8.*a.cos(),8.*a.sin())}).collect();p.add(egui::Shape::line(points,line));p.line_segment([pt(0.,-11.),pt(0.,-2.)],line);},
  "♪"=>{p.circle_filled(pt(-4.,5.),3.*k,line.color);p.line_segment([pt(-1.,5.),pt(-1.,-9.)],line);p.line_segment([pt(-1.,-9.),pt(7.,-6.)],line);},
  "↗"=>{p.rect_stroke(Rect::from_center_size(c,Vec2::new(10.,19.)*k),3.,line,StrokeKind::Inside);p.circle_filled(pt(0.,6.),0.8*k,line.color);},
  "◎"=>{p.circle_stroke(c,8.*k,line);p.circle_filled(c,2.4*k,line.color);p.line_segment([pt(-11.,0.),pt(-7.,0.)],line);},
  "▸"=>{p.rect_stroke(Rect::from_center_size(c,Vec2::new(20.,15.)*k),3.,line,StrokeKind::Inside);p.add(egui::Shape::convex_polygon(vec![pt(-2.,-4.),pt(5.,0.),pt(-2.,4.)],line.color,Stroke::NONE));},
  "▦"=>{for y in [-5.,5.]{for x in [-5.,5.]{p.rect_stroke(Rect::from_center_size(pt(x,y),Vec2::splat(7.*k)),1.5,line,StrokeKind::Inside);}}()},
  _=>{p.circle_stroke(c,7.*k,line);p.circle_stroke(c,2.5*k,line);for i in 0..8{let a=i as f32*std::f32::consts::TAU/8.;let d=Vec2::new(a.cos(),a.sin())*k;p.line_segment([c+d*7.,c+d*10.],line);}()}
 };
}
pub fn quick_tile(ui:&mut Ui,r:Rect,id:egui::Id,label:&str,value:&str,glyph:&str,selected:bool,s:f32)->Response{
 let resp=response(ui,r,id);let rr=focus_shape(ui,r,selected,id.with("quick-focus"),1.8*s);
 let p=ui.painter();
 p.rect_filled(rr,12.,if selected{Color32::from_rgb(63,68,82)}else{Color32::from_rgb(45,49,60)});
 let icon=Rect::from_center_size(rr.left_top()+Vec2::new(24.,24.)*s,Vec2::splat(22.*s));control_icon(ui,icon,glyph);
 p.text(rr.left_bottom()+Vec2::new(13.,-29.)*s,Align2::LEFT_BOTTOM,label,font(13.*s,false),WHITE);
 p.text(rr.left_bottom()+Vec2::new(13.,-10.)*s,Align2::LEFT_BOTTOM,value,font(13.*s,true),Color32::from_rgb(181,196,219));
 ring(ui,rr,selected,12.);resp
}
pub fn shortcut(ui:&mut Ui,r:Rect,id:egui::Id,label:&str,value:&str,glyph:&str,selected:bool,s:f32)->Response{
 let resp=response(ui,r,id);let rr=focus_shape(ui,r,selected,id.with("shortcut-focus"),2.*s);
 let p=ui.painter();p.rect_filled(rr,14.,Color32::from_rgb(30,33,42));
 let icon=Rect::from_center_size(Pos2::new(rr.left()+34.*s,rr.center().y),Vec2::splat(30.*s));
 p.rect_filled(icon.expand(10.*s),12.,Color32::from_rgb(47,51,63));control_icon(ui,icon,glyph);
 let x=rr.left()+70.*s;
 text(ui,Pos2::new(x,rr.center().y-9.*s),Align2::LEFT_CENTER,label,17.*s,true,WHITE);
 text(ui,Pos2::new(x,rr.center().y+14.*s),Align2::LEFT_CENTER,value,12.*s,false,MUTED);
 text(ui,rr.right_center()-Vec2::new(15.*s,0.),Align2::RIGHT_CENTER,"›",22.*s,false,MUTED);
 ring(ui,rr,selected,14.);resp
}
pub fn editorial(ui:&mut Ui,r:Rect,id:egui::Id,artwork:&Art,index:usize,title:&str,sub:&str,selected:bool,s:f32)->Response{
 let resp=response(ui,r,id);let rr=focus_shape(ui,r,selected,id.with("editorial-focus"),3.*s);
 let img=Rect::from_min_max(rr.min,Pos2::new(rr.right(),rr.bottom()-37.*s));
 ui.painter().rect_filled(img,12.,Color32::from_gray(28));artwork.paint(ui,img,index);
 let bottom=Rect::from_min_max(Pos2::new(img.left(),img.top()+img.height()*0.55),img.max);
 gradient(ui,bottom,Color32::TRANSPARENT,Color32::TRANSPARENT,c(0,0,0,80),c(0,0,0,80));
 text(ui,rr.left_bottom()+Vec2::new(2.,-17.)*s,Align2::LEFT_BOTTOM,title,17.*s,true,WHITE);
 text(ui,rr.left_bottom()+Vec2::new(2.,0.)*s,Align2::LEFT_BOTTOM,sub,12.*s,false,MUTED);
 ring(ui,img,selected,12.);resp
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
fn fit_logo(r:Rect,aspect:f32)->Rect{let w=r.width().min(r.height()*aspect);Rect::from_center_size(r.center(),Vec2::new(w,w/aspect))}
pub fn mark(ui:&Ui,r:Rect,n:usize,label:&str,s:f32){
 match n{
 0=>art!(ui,"apps",Rect::from_center_size(r.center(),Vec2::splat(r.height()*0.62))),
 2=>art!(ui,"twitch",Rect::from_center_size(r.center(),Vec2::splat(r.height()*0.66))),
 3=>art!(ui,"youtube-dark",fit_logo(r,512./116.)),4=>art!(ui,"netflix",fit_logo(r,512./138.)),
 7=>{
  let d=r.height()*0.63;
  art!(ui,"spotify",Rect::from_center_size(r.center()-Vec2::new(r.width()*0.23,0.),Vec2::splat(d)));
  text(ui,r.center()+Vec2::new(r.width()*0.08,0.),Align2::CENTER_CENTER,"Spotify",(16.*s).min(r.width()*0.16),true,Color32::from_rgb(68,221,128));
 },
 10=>art!(ui,"appletv",fit_logo(r,1.)),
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
 let color=match n{1=>Color32::from_rgb(12,86,127),2=>Color32::from_rgb(85,44,163),5=>Color32::from_rgb(13,29,60),6=>Color32::from_rgb(18,55,78),7=>Color32::from_rgb(19,31,24),_=>Color32::from_rgb(25,26,31)};
 p.rect_filled(rr,12.,color);
 if selected{p.rect_filled(rr,12.,c(255,255,255,15));}
 let logo=Rect::from_center_size(rr.center()+Vec2::new(0.,if caption.is_some(){-7.*s}else{0.}),Vec2::new(rr.width()*0.72,rr.height()*if caption.is_some(){0.43}else{0.57}));
 mark(ui,logo,n,label,s);
 if let Some(cap)=caption{text(ui,rr.center_bottom()-Vec2::new(0.,8.*s),Align2::CENTER_BOTTOM,cap,12.*s,false,MUTED);}
 p.rect_stroke(rr,12.,Stroke::new(1_f32,c(255,255,255,12)),StrokeKind::Inside);
 ring(ui,rr,selected,12.);resp
}
pub fn truncate(title:&str,n:usize)->String{
 if title.chars().count()<=n{title.to_owned()}else{format!("{}…",title.chars().take(n.saturating_sub(1)).collect::<String>())}
}
