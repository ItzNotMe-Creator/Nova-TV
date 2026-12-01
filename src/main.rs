use eframe::egui;
struct Tv { page: usize, focus: usize, volume: u8, message: String }
impl Default for Tv { fn default()->Self { Self {page:0,focus:0,volume:50,message:String::new()} } }
impl eframe::App for Tv {
fn update(&mut self, ctx:&egui::Context, _: &mut eframe::Frame) {
let apps=["Netflix","YouTube","DELTA TV","Twitch"];
ctx.set_visuals(egui::Visuals::dark());
ctx.input(|i| { if i.key_pressed(egui::Key::ArrowRight){self.focus=(self.focus+1)%4;} if i.key_pressed(egui::Key::ArrowLeft){self.focus=(self.focus+3)%4;} if i.key_pressed(egui::Key::Enter){self.message=format!("{}: integratie nog niet beschikbaar",apps[self.focus]);} });
egui::TopBottomPanel::top("nav").show(ctx,|ui| {ui.add_space(18.);ui.horizontal(|ui|{ui.heading("◈ NovaTV OS");ui.add_space(30.);for (n,p) in ["Home","Apps","App Store","Instellingen"].iter().enumerate(){if ui.selectable_label(self.page==n,*p).clicked(){self.page=n;}}});ui.add_space(18.);});
egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::from_rgb(12,17,34)).inner_margin(32)).show(ctx,|ui|{
ui.add_space(30.);
ui.heading(egui::RichText::new(["Welkom bij NovaTV","Mijn apps","App Store","Instellingen"][self.page]).size(42.));
ui.label("Jouw eigen Smart TV-ervaring");
ui.add_space(45.);
if self.page==3 {ui.add(egui::Slider::new(&mut self.volume,0..=100).text("Preview volume"));ui.label("Systeemvolume en schermbediening nog niet gekoppeld.");} else {
ui.horizontal_wrapped(|ui|{for (n,name) in apps.iter().enumerate(){let color=if n==self.focus{egui::Color32::from_rgb(104,75,210)}else{egui::Color32::from_rgb(35,42,65)};if ui.add_sized([180.,100.],egui::Button::new(egui::RichText::new(*name).size(22.)).fill(color)).clicked(){self.focus=n;self.message=format!("{}: integratie nog niet beschikbaar",name);}}});}
ui.add_space(20.);ui.label(&self.message);
});
}}
fn main()->eframe::Result {eframe::run_native("NovaTV OS",eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_fullscreen(true),..Default::default()},Box::new(|_|Ok(Box::new(Tv::default()))))}
