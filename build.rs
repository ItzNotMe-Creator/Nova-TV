use std::{env,fs,path::PathBuf};
fn main(){
 let out=PathBuf::from(env::var_os("OUT_DIR").unwrap());
 for name in ["cinema","live","gaming","music"]{
  let asset=PathBuf::from(format!("assets/photo-{name}.jpg"));
  println!("cargo:rerun-if-changed={}",asset.display());
  let data=fs::read(asset).unwrap_or_default();
  let safe=if data.len()<=8_000_000&&data.starts_with(&[0xff,0xd8]){data}else{Vec::new()};
  fs::write(out.join(format!("photo-{name}.jpg")),safe).unwrap();
 }
}
