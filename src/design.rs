use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};

pub const BG: Color32=Color32::from_rgb(7,7,11);
pub const PURPLE: Color32=Color32::from_rgb(157,62,255);
pub fn color(rgb:[u8;3])->Color32{Color32::from_rgb(rgb[0],rgb[1],rgb[2])}
pub fn focus(p:&egui::Painter,r:Rect,selected:bool){
 if selected {
  for (spread,alpha) in [(6.,16),(4.,30),(2.,65)]{
   p.rect_stroke(r.expand(spread),12.,Stroke::new(1.8_f32,Color32::from_white_alpha(alpha)),StrokeKind::Outside);
  }
  p.rect_stroke(r.expand(1.),10.,Stroke::new(2_f32,Color32::WHITE),StrokeKind::Outside);
 }
}
pub fn logo(p:&egui::Painter,center:Pos2,s:f32,alpha:f32){
 let c=Color32::from_rgb(171,80,255).gamma_multiply(alpha);
 let x=center.x-145.*s;let y=center.y;
 let points=vec![Pos2::new(x-30.*s,y-41.*s),Pos2::new(x+45.*s,y),Pos2::new(x-30.*s,y+41.*s)];
 p.add(Shape::convex_polygon(points.clone(),Color32::from_rgb(48,15,86).gamma_multiply(alpha),Stroke::new(5.*s,c)));
 p.add(Shape::closed_line(points,Stroke::new(1.5*s,Color32::WHITE.gamma_multiply(alpha))));
 p.text(Pos2::new(center.x-84.*s,y),Align2::LEFT_CENTER,"Nova",FontId::proportional(69.*s),Color32::WHITE.gamma_multiply(alpha));
 p.text(Pos2::new(center.x+84.*s,y),Align2::LEFT_CENTER,"TV",FontId::proportional(69.*s),c);
}
pub fn hero(ui:&mut Ui,w:f32,h:f32,selected:bool,remote:bool)->Response{
 let (r,response)=ui.allocate_exact_size(Vec2::new(w,h),Sense::click());
 let p=ui.painter().with_clip_rect(r);
 p.rect_filled(r,13.,Color32::from_rgb(14,9,28));
 let inner=r.shrink(2.);
 for i in 0..64{
  let t=i as f32/63.;let a=t*std::f32::consts::PI;
  let c=Color32::from_rgb((12.+14.*a.sin()) as u8,(7.+4.*a.sin()) as u8,(25.+35.*a.sin()) as u8);
  let y=inner.top()+inner.height()*i as f32/64.;
  p.rect_filled(Rect::from_min_max(Pos2::new(inner.left(),y),Pos2::new(inner.right(),(y+inner.height()/64.+0.5).min(inner.bottom()))),0.,c);
 }
 for k in 0..4{
  let wave=(0..=96).map(|i|{
   let t=i as f32/96.;
   Pos2::new(r.left()+t*r.width(),r.top()+h*(0.29+0.33*(t*5.7+0.6).sin())+k as f32*2.7)
  }).collect::<Vec<_>>();
  p.add(Shape::line(wave,Stroke::new(if k==0{2.0_f32}else{0.7_f32},Color32::from_rgba_unmultiplied(150,45,255,if k==0{180}else{35}))));
 }
 let scale=(r.width()/1150.).min(h/280.).clamp(0.35,1.35);
 logo(&p,r.center(),scale,1.);
 let s=(h/290.).clamp(0.65,1.2);
 p.text(r.right_top()+Vec2::new(-18.,15.),Align2::RIGHT_TOP,chrono::Local::now().format("%H:%M").to_string(),FontId::proportional(30.*s),Color32::WHITE);
 p.text(r.right_top()+Vec2::new(-18.,50.*s),Align2::RIGHT_TOP,chrono::Local::now().format("%a %d %b").to_string(),FontId::proportional(14.*s),Color32::from_gray(190));
 p.text(r.left_bottom()+Vec2::new(20.,-16.),Align2::LEFT_BOTTOM,if remote{"REMOTE ENABLED"}else{"YOUR TV. YOUR WAY."},FontId::proportional(12.*s),Color32::from_gray(180));
 p.text(r.right_bottom()+Vec2::new(-20.,-16.),Align2::RIGHT_BOTTOM,"Settings  > ",FontId::proportional(16.*s),Color32::WHITE);
 p.rect_stroke(r,13.,Stroke::new(1_f32,Color32::from_rgb(79,52,111)),StrokeKind::Inside);
 focus(ui.painter(),r,selected);response
}
pub fn tile(ui:&mut Ui,size:Vec2,label:&str,subtitle:&str,fill:Color32,text:Color32,selected:bool)->Response{
 let (r,response)=ui.allocate_exact_size(size,Sense::click());
 let p=ui.painter();
 p.rect_filled(r,11.,fill);
 p.rect_stroke(r,11.,Stroke::new(1_f32,Color32::from_white_alpha(34)),StrokeKind::Inside);
 let center=r.center();let max_font=(size.x/((label.chars().count().max(4) as f32)*0.55)).clamp(12.,29.);
 let font=FontId::proportional(max_font.min(size.y*0.36));
 if label=="YouTube"{
  let box_rect=Rect::from_center_size(Pos2::new(center.x,center.y-size.y*0.20),Vec2::new(size.x*0.32,size.y*0.24));
  p.rect_filled(box_rect,5.,Color32::from_rgb(255,0,0));
  let c=box_rect.center();let a=size.y*0.075;
  p.add(Shape::convex_polygon(vec![Pos2::new(c.x-a,c.y-a),Pos2::new(c.x+a,c.y),Pos2::new(c.x-a,c.y+a)],Color32::WHITE,Stroke::NONE));
  p.text(center+Vec2::new(0.,size.y*0.16),Align2::CENTER_CENTER,label,font,text);
 }else if label=="Apps"{
  for i in 0..9{let x=(i%3) as f32-1.;let y=(i/3) as f32-1.;p.rect_filled(Rect::from_center_size(center+Vec2::new(x*11.,y*11.-size.y*0.18),Vec2::splat(8.)),2.,Color32::WHITE);}
  p.text(center+Vec2::new(0.,size.y*0.23),Align2::CENTER_CENTER,label,font,text);
 }else{
  p.text(center+Vec2::new(0.,if subtitle.is_empty(){0.}else{-size.y*0.12}),Align2::CENTER_CENTER,label,font,text);
 }
 if !subtitle.is_empty(){p.text(center+Vec2::new(0.,size.y*0.27),Align2::CENTER_CENTER,subtitle,FontId::proportional((size.y*0.15).clamp(10.,15.)),text.gamma_multiply(0.8));}
 focus(p,r,selected);response
}
pub fn row_title(ui:&mut Ui,label:&str){
 ui.horizontal(|ui|{
  let (r,_)=ui.allocate_exact_size(Vec2::new(5.,22.),Sense::hover());ui.painter().rect_filled(r,3.,PURPLE);
  ui.label(egui::RichText::new(label).size(22.).color(Color32::WHITE));
 });
}
