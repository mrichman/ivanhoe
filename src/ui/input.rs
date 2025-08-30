use crate::chat::ChatSession;
use crate::utils::{get_file_icon, read_file_content};
use eframe::egui;

pub fn render_input_panel(
    ui: &mut egui::Ui,
    session: &mut ChatSession,
    input: &mut String,
) -> (bool, bool) {
    // (send_clicked, file_attached)
    let mut send_clicked = false;
    let mut file_attached = false;

    // File area
    let has_files = !session.files.is_empty();
    if has_files {
        let files = session.files.clone();
        ui.horizontal_wrapped(|ui| {
            for (filename, _) in &files {
                ui.label(format!("{} {}", get_file_icon(filename), filename));
            }
            if ui
                .button("Clear files")
                .on_hover_text("Remove all attached files from this chat")
                .clicked()
            {
                session.files.clear();
            }
        });
        ui.separator();
    }

    // Input area
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            if ui
                .button("📎")
                .on_hover_text("Attach a file to your message")
                .clicked()
                && let Some(path) = rfd::FileDialog::new().pick_file()
            {
                let filename = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown")
                    .to_string();

                let content = read_file_content(&path);
                session.files.push((filename, content));
                file_attached = true;
            }

            ui.label("Message:");
            ui.label(format!("Characters: {}", input.len()));
        });

        // Multi-line text input - full width
        let response = ui
            .add_sized(
                [ui.available_width(), 80.0],
                egui::TextEdit::multiline(input)
                    .hint_text("Type your message here (Shift+Enter for new line, Enter to send)")
            );

        ui.horizontal(|ui| {
            let button_clicked = ui
                .button("Send")
                .on_hover_text("Send message to Claude")
                .clicked();

            // Handle Enter vs Shift+Enter
            if response.has_focus() {
                ui.input(|i| {
                    if i.key_pressed(egui::Key::Enter) {
                        if i.modifiers.shift {
                            // Shift+Enter: add new line (handled automatically by multiline)
                        } else if !input.trim().is_empty() && !session.loading {
                            // Enter: send message
                            send_clicked = true;
                        }
                    }
                });
            }

            if (button_clicked) && !input.trim().is_empty() && !session.loading {
                send_clicked = true;
            }
        });
    });

    (send_clicked, file_attached)
}
