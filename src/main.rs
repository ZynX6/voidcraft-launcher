use eframe::egui;

struct Void {
version: String,
ram: i32,
theme: usize,
launching: bool,
progress: f32,
name: String,
}

impl Default for Void {
fn default() -> Self {
Self {
version: "26.3".into(),
ram: 2,
theme: 0,
launching: false,
progress: 0.0,
name: "VoidPlayer".into(),
}
}
}

impl eframe::App for Void {
fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
let colors = [
egui::Color32::from_rgb(5, 13, 38),
egui::Color32::from_rgb(26, 5, 46),
egui::Color32::from_rgb(5, 31, 20),
];
let mut style = (*ctx.style()).clone();
style.visuals.panel_fill = colors[self.theme];
ctx.set_style(style);

egui::CentralPanel::default().show(ctx, |ui| {
ui.vertical_centered(|ui| {
ui.add_space(40.0);
ui.heading("VOID LAUNCHER");
ui.label(format!("{} | {}", self.name, self.version));
ui.add_space(30.0);

if !self.launching {
if ui.add_sized([280.0, 60.0], egui::Button::new("▶ PLAY")).clicked() {
self.launching = true;
self.progress = 0.0;
}
egui::ComboBox::from_label("Version")
.selected_text(&self.version)
.show_ui(ui, |ui| {
for v in ["26.3", "26.2", "26.1", "1.21.11", "1.21.8"] {
ui.selectable_value(&mut self.version, v.into(), v);
}
});
ui.add(egui::Slider::new(&mut self.ram, 1..=6).text("RAM GB"));
if ui.button("Change Theme").clicked() {
self.theme = (self.theme + 1) % colors.len();
}
ui.text_edit_singleline(&mut self.name);
} else {
ui.label(format!("Launching Minecraft {}...", self.version));
ui.add(egui::ProgressBar::new(self.progress).show_percentage());
if self.
