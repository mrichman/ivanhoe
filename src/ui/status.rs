use eframe::egui;

pub fn render_status_bar(ui: &mut egui::Ui, total_input_tokens: u32, total_output_tokens: u32) {
    ui.horizontal(|ui| {
        ui.label("AWS Profile:");
        ui.label(std::env::var("AWS_PROFILE").unwrap_or_else(|_| "default".to_string()));
        ui.separator();
        ui.label("Model:");
        ui.label("us.anthropic.claude-3-5-sonnet-20241022-v2:0");
        ui.separator();
        ui.label("Tokens:");
        ui.label(format!(
            "In: {} | Out: {} | Total: {}",
            total_input_tokens,
            total_output_tokens,
            total_input_tokens + total_output_tokens
        ));
    });
}
