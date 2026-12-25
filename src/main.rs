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
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
                    if ui.add_sized(
                        [280.0, 60.0],
                        egui::Button::new("PLAY"),
                    ).clicked() {
                        self.launching = true;
                        self.progress = 0.0;
                    }

                    egui::ComboBox::from_label("Version")
                     
