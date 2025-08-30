use crate::chat::ChatSession;
use crate::utils::{save_conversations, load_conversations};
use eframe::egui;

pub fn render_tabs(
    ui: &mut egui::Ui,
    sessions: &mut Vec<ChatSession>,
    active_session: &mut usize,
    font_size: &mut f32,
    dark_mode: &mut bool,
    editing_tab: &mut Option<usize>,
    tab_edit_text: &mut String,
) -> (bool, bool) { // Returns (tab_closed, clear_chat_clicked)
    let mut tab_closed = false;
    let mut clear_chat_clicked = false;
    
    ui.horizontal(|ui| {
        // Handle keyboard shortcuts
        handle_keyboard_shortcuts(ui, sessions, active_session, &mut tab_closed);

        // Render tab buttons
        let to_close = render_tab_buttons(ui, sessions, active_session, editing_tab, tab_edit_text);
        
        // Handle tab closure
        if let Some(close_idx) = to_close {
            sessions.remove(close_idx);
            if *active_session >= sessions.len() {
                *active_session = sessions.len() - 1;
            }
            tab_closed = true;
        }

        // New tab button
        if ui
            .button("+")
            .on_hover_text("Create a new chat session (Ctrl+T)")
            .clicked()
        {
            let new_name = format!("Chat {}", sessions.len() + 1);
            sessions.push(ChatSession::new_with_name(new_name));
            *active_session = sessions.len() - 1;
        }

        ui.separator();

        // Theme toggle
        let theme_text = if *dark_mode { "🌙" } else { "☀️" };
        if ui
            .button(theme_text)
            .on_hover_text("Toggle dark/light theme")
            .clicked()
        {
            *dark_mode = !*dark_mode;
        }

        ui.separator();

        // Font size control
        ui.label("Font:");
        ui.add(egui::Slider::new(font_size, 10.0..=24.0).suffix("px"))
            .on_hover_text("Adjust text size for better readability");

        // Right side: Save/Load/Clear buttons
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            render_action_buttons(ui, sessions, active_session, &mut clear_chat_clicked);
        });
    });
    
    (tab_closed, clear_chat_clicked)
}

fn handle_keyboard_shortcuts(
    ui: &mut egui::Ui,
    sessions: &mut Vec<ChatSession>,
    active_session: &mut usize,
    tab_closed: &mut bool,
) {
    ui.input(|i| {
        if i.modifiers.ctrl {
            if i.key_pressed(egui::Key::T) {
                let new_name = format!("Chat {}", sessions.len() + 1);
                sessions.push(ChatSession::new_with_name(new_name));
                *active_session = sessions.len() - 1;
            }
            if i.key_pressed(egui::Key::W) && sessions.len() > 1 {
                sessions.remove(*active_session);
                if *active_session >= sessions.len() {
                    *active_session = sessions.len() - 1;
                }
                *tab_closed = true;
            }
            // Ctrl+1-9 to switch tabs
            for (key_num, key) in [
                egui::Key::Num1, egui::Key::Num2, egui::Key::Num3,
                egui::Key::Num4, egui::Key::Num5, egui::Key::Num6,
                egui::Key::Num7, egui::Key::Num8, egui::Key::Num9,
            ].iter().enumerate() {
                if i.key_pressed(*key) && key_num < sessions.len() {
                    *active_session = key_num;
                }
            }
        }
    });
}

fn render_tab_buttons(
    ui: &mut egui::Ui,
    sessions: &mut [ChatSession],
    active_session: &mut usize,
    editing_tab: &mut Option<usize>,
    tab_edit_text: &mut String,
) -> Option<usize> {
    let mut to_close = None;
    let sessions_len = sessions.len();
    
    for (i, session) in sessions.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            if Some(i) == *editing_tab {
                // Show text input for editing
                let response = ui.text_edit_singleline(tab_edit_text);
                if response.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if !tab_edit_text.trim().is_empty() {
                        session.name.clone_from(tab_edit_text);
                    }
                    *editing_tab = None;
                    tab_edit_text.clear();
                }
            } else {
                // Show tab button
                let response = ui.selectable_label(*active_session == i, &session.name);
                if response.clicked() {
                    *active_session = i;
                }
                if response.double_clicked() {
                    *editing_tab = Some(i);
                    tab_edit_text.clone_from(&session.name);
                }
                response.on_hover_text("Double-click to rename, single-click to switch");
                
                // Close button (only show if more than one tab)
                if sessions_len > 1 && ui.small_button("×").on_hover_text("Close tab (Ctrl+W)").clicked() {
                    to_close = Some(i);
                }
            }
        });
    }
    
    to_close
}

fn render_action_buttons(
    ui: &mut egui::Ui,
    sessions: &mut Vec<ChatSession>,
    active_session: &mut usize,
    clear_chat_clicked: &mut bool,
) {
    if ui.button("Clear Chat").on_hover_text("Clear all messages in current chat").clicked() {
        *clear_chat_clicked = true;
    }
    
    if ui.button("Load").on_hover_text("Load conversations from file").clicked() {
        match load_conversations() {
            Ok((new_sessions, new_active_session)) => {
                *sessions = new_sessions;
                *active_session = new_active_session.min(sessions.len().saturating_sub(1));
            }
            Err(e) => {
                eprintln!("Failed to load: {e}");
            }
        }
    }
    
    if ui.button("Save").on_hover_text("Save all conversations to file").clicked()
        && let Err(e) = save_conversations(sessions, *active_session) {
            eprintln!("Failed to save: {e}");
        }
}
