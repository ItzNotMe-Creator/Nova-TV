//! Test-only software rasterizer for visual review on Windows CI without a GPU.
use crate::{Tv,Page,design};
use eframe::egui::{self,Color32,Pos2,Rect,Vec2,TextureId};
use egui::epaint::{ImageData,Primitive,Vertex};
use std::collections::HashMap;
struct Tex{size:[usize;2],pixels:Vec<Color32>}
fn apply(textures:&mut HashMap<TextureId,Tex>,delta:egui::TexturesDelta){
 for(id,d)in delta.set{
  let size=d.image.size();
  let pixels=match d.image{ImageData::Color(img)=>img.pixels.clone(),ImageData::Font(img)=>img.srgba_pixels(None).collect()};
  if let Some([x,y])=d.pos{if let Some(t)=textures.get_mut(&id){if x+size[0]<=t.size[0]&&y+size[1]<=t.size[1]{for row in 0..size[1]{let start=(y+row)*t.size[0]+x;t.pixels[start..start+size[0]].copy_from_slice(&pixels[row*size[0]..(row+1)*size[0]]);}}}}
  else{textures.insert(id,Tex{size,pixels});}
 }
 // Snapshots only: retain textures until the test completes, including last-frame free entries.
}
fn cross(a:Pos2,b:Pos2,p:Pos2)->f32{(b.x-a.x)*(p.y-a.y)-(b.y-a.y)*(p.x-a.x)}
fn triangle(out:&mut image::RgbaImage,clip:Rect,tex:&Tex,verts:[Vertex;3]){
 let [a,b,c]=verts;let area=cross(a.pos,b.pos,c.pos);if area.abs()<0.00001{return;}
 let min_x=a.pos.x.min(b.pos.x).min(c.pos.x).floor().max(clip.min.x.floor()).max(0.) as u32;
 let max_x=a.pos.x.max(b.pos.x).max(c.pos.x).ceil().min(clip.max.x.ceil()).min(out.width() as f32).max(0.) as u32;
 let min_y=a.pos.y.min(b.pos.y).min(c.pos.y).floor().max(clip.min.y.floor()).max(0.) as u32;
 let max_y=a.pos.y.max(b.pos.y).max(c.pos.y).ceil().min(clip.max.y.ceil()).min(out.height() as f32).max(0.) as u32;
 let colors=[a.color.to_array(),b.color.to_array(),c.color.to_array()];
 for y in min_y..max_y{for x in min_x..max_x{
  let p=Pos2::new(x as f32+0.5,y as f32+0.5);if !clip.contains(p){continue;}
  let wa=cross(b.pos,c.pos,p)/area;let wb=cross(c.pos,a.pos,p)/area;let wc=1.-wa-wb;
  if wa<0.||wb<0.||wc<0.{continue;}
  let u=(wa*a.uv.x+wb*b.uv.x+wc*c.uv.x).clamp(0.,1.);let v=(wa*a.uv.y+wb*b.uv.y+wc*c.uv.y).clamp(0.,1.);
  let tx=(u*tex.size[0] as f32)as usize;let ty=(v*tex.size[1] as f32)as usize;
  let tp=tex.pixels[ty.min(tex.size[1]-1)*tex.size[0]+tx.min(tex.size[0]-1)].to_array();
  let src:[f32;4]=std::array::from_fn(|i|(wa*colors[0][i] as f32+wb*colors[1][i] as f32+wc*colors[2][i] as f32)*tp[i] as f32/255.);
  let dst=out.get_pixel_mut(x,y);let inv=1.-src[3]/255.;
  for i in 0..3{dst[i]=(src[i]+dst[i] as f32*inv).clamp(0.,255.)as u8;}dst[3]=255;
 }}
}
#[test]
#[ignore="Produces visual QA PNGs for review, not a graphics adapter test"]
fn render_preview_artifacts(){
 let ctx=egui::Context::default();egui_extras::install_image_loaders(&ctx);design::install_fonts(&ctx);
 let mut tv=Tv::new(&ctx,false);tv.modules=[true;11];let mut textures=HashMap::new();
 std::fs::create_dir_all("dist/ui-review").unwrap();
 for (page,name) in [(Page::Home,"home"),(Page::Apps,"apps"),(Page::Settings,"settings"),(Page::Detail,"detail"),(Page::Quick,"quick-settings")]{
  tv.page=page;tv.row=1;tv.col=0;tv.clamp_focus();
  for pass in 0..8{
   let out=ctx.run(egui::RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,Vec2::new(1280.,720.))),..Default::default()},|ctx|{
    egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(0)).show(ctx,|ui|tv.draw(ui,ctx));
   });
   apply(&mut textures,out.textures_delta);
   if pass==7{
    let mut image=image::RgbaImage::from_pixel(1280,720,image::Rgba([12,12,15,255]));
    for primitive in ctx.tessellate(out.shapes,out.pixels_per_point){
     if let Primitive::Mesh(mesh)=primitive.primitive{if let Some(tex)=textures.get(&mesh.texture_id){
      for indices in mesh.indices.chunks_exact(3){triangle(&mut image,primitive.clip_rect,tex,[mesh.vertices[indices[0] as usize],mesh.vertices[indices[1] as usize],mesh.vertices[indices[2] as usize]]);}
     }}
    }
    image.save(format!("dist/ui-review/{name}.png")).unwrap();
   }else{std::thread::sleep(std::time::Duration::from_millis(100));}
  }
 }
}
