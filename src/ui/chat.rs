use crate::chat::ChatSession;
use crate::utils::copy_to_clipboard;
use eframe::egui;
use std::time::UNIX_EPOCH;

pub fn render_chat_panel(ui: &mut egui::Ui, session: &mut ChatSession, font_size: f32) {
    // Message counter
    ui.horizontal(|ui| {
        ui.label(format!("Messages: {}", session.messages.len()));
    });
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("messages_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            for (msg, is_user, timestamp) in &session.messages {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let role = if *is_user { "You:" } else { "Claude:" };
                        ui.label(egui::RichText::new(role).size(font_size).strong());

                        // Show timestamp
                        if let Ok(duration) = timestamp.duration_since(UNIX_EPOCH) {
                            let secs = duration.as_secs();
                            let time_str =
                                format!("{:02}:{:02}", (secs / 3600) % 24, (secs / 60) % 60);
                            ui.label(
                                egui::RichText::new(&time_str)
                                    .size(font_size * 0.8)
                                    .weak(),
                            );
                        }

                        if !is_user
                            && ui
                                .button("📋")
                                .on_hover_text("Copy Claude's response to clipboard")
                                .clicked()
                        {
                            copy_to_clipboard(msg);
                        }
                    });

                    if *is_user {
                        ui.label(egui::RichText::new(msg).size(font_size));
                    } else {
                        render_markdown(ui, msg, font_size);
                    }
                    ui.separator();
                });
            }

            // Show loading indicator
            if session.loading {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Claude:").size(font_size).strong());
                    ui.spinner();
                    ui.label(egui::RichText::new("Thinking...").size(font_size));
                });
            }

            // Auto-scroll to bottom
            ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
        });
}

fn render_markdown(ui: &mut egui::Ui, text: &str, font_size: f32) {
    let parser = pulldown_cmark::Parser::new(text);
    let mut in_code_block = false;
    let mut code_content = String::new();

    for event in parser {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(_)) => {
                in_code_block = true;
            }
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::CodeBlock) => {
                if in_code_block {
                    render_code_block(ui, &code_content, font_size);
                    code_content.clear();
                    in_code_block = false;
                }
            }
            pulldown_cmark::Event::Text(text) => {
                if in_code_block {
                    code_content.push_str(&text);
                } else {
                    ui.label(egui::RichText::new(text.as_ref()).size(font_size));
                }
            }
            _ => {}
        }
    }
}

fn render_code_block(ui: &mut egui::Ui, code: &str, font_size: f32) {
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.label("Code:");
            if ui
                .button("📋")
                .on_hover_text("Copy code to clipboard")
                .clicked()
            {
                copy_to_clipboard(code);
            }
        });
        egui::ScrollArea::horizontal()
            .id_salt("code_scroll")
            .show(ui, |ui| {
                ui.label(egui::RichText::new(code).monospace().size(font_size));
            });
    });
}
