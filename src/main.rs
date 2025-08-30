mod app;
mod bedrock;
mod chat;
mod ui;
mod utils;

use app::ChatApp;

fn main() -> Result<(), eframe::Error> {
    let version = env!("CARGO_PKG_VERSION");
    let title = format!("Ivanhoe v{version}");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(&title)
            .with_app_id("Ivanhoe"),
        ..Default::default()
    };

    eframe::run_native(
        "Ivanhoe",
        options,
        Box::new(|_cc| Ok(Box::new(ChatApp::new()))),
    )
}
