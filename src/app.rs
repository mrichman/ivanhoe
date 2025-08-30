use eframe::egui;
use std::sync::mpsc;
use tokio::runtime::Runtime;

use crate::bedrock::BedrockClient;
use crate::chat::ChatSession;
use crate::ui::{render_chat_panel, render_input_panel, render_status_bar, render_tabs};
use crate::utils::read_file_content;

pub struct ChatApp {
    sessions: Vec<ChatSession>,
    active_session: usize,
    input: String,
    rt: Runtime,
    tx: mpsc::Sender<(usize, String, u32, u32)>, // (session_id, response, input_tokens, output_tokens)
    rx: mpsc::Receiver<(usize, String, u32, u32)>,
    font_size: f32,
    total_input_tokens: u32,
    total_output_tokens: u32,
    dark_mode: bool,
    editing_tab: Option<usize>,
    tab_edit_text: String,
    input_history: Vec<String>,
    history_index: Option<usize>,
}

impl ChatApp {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let sessions = vec![ChatSession::new_with_name("Chat 1".to_string())];
        Self {
            sessions,
            active_session: 0,
            input: String::new(),
            rt: Runtime::new().unwrap(),
            tx,
            rx,
            font_size: 14.0,
            total_input_tokens: 0,
            total_output_tokens: 0,
            dark_mode: Self::detect_os_theme(),
            editing_tab: None,
            tab_edit_text: String::new(),
            input_history: Vec::new(),
            history_index: None,
        }
    }

    fn detect_os_theme() -> bool {
        // Try to detect OS theme preference
        #[cfg(target_os = "macos")]
        {
            use std::process::Command;
            if let Ok(output) = Command::new("defaults")
                .args(["read", "-g", "AppleInterfaceStyle"])
                .output()
            {
                return String::from_utf8_lossy(&output.stdout).trim() == "Dark";
            }
        }
        
        #[cfg(target_os = "windows")]
        {
            // Default to dark theme on Windows
            return true;
        }
        
        #[cfg(target_os = "linux")]
        {
            // Default to dark theme on Linux
            return true;
        }
        
        // Default to light theme if detection fails
        false
    }

    fn current_session_mut(&mut self) -> &mut ChatSession {
        &mut self.sessions[self.active_session]
    }

    fn handle_file_drops(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            if !i.raw.dropped_files.is_empty() {
                for file in &i.raw.dropped_files {
                    if let Some(path) = &file.path {
                        let filename = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("unknown")
                            .to_string();

                        let content = read_file_content(path);
                        self.current_session_mut().files.push((filename, content));
                    }
                }
            }
        });
    }
}

impl Default for ChatApp {
    fn default() -> Self {
        Self::new()
    }
}

impl eframe::App for ChatApp {
    #[allow(clippy::too_many_lines)]
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Apply theme
        if self.dark_mode {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }

        // Check for responses
        if let Ok((session_id, response, input_tokens, output_tokens)) = self.rx.try_recv()
            && session_id < self.sessions.len()
        {
            self.sessions[session_id].add_message(response, false);
            self.sessions[session_id].loading = false;
            self.total_input_tokens += input_tokens;
            self.total_output_tokens += output_tokens;
        }

        // Top panel for tabs and controls
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            let (_tab_closed, clear_chat_clicked) = render_tabs(
                ui,
                &mut self.sessions,
                &mut self.active_session,
                &mut self.font_size,
                &mut self.dark_mode,
                &mut self.editing_tab,
                &mut self.tab_edit_text,
            );
            
            // Handle clear chat
            if clear_chat_clicked {
                self.sessions[self.active_session].clear_messages();
            }
        });

        // Status bar at the very bottom
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            render_status_bar(ui, self.total_input_tokens, self.total_output_tokens);
        });

        // Bottom panel for input
        egui::TopBottomPanel::bottom("input_panel").show(ctx, |ui| {
            let session = &mut self.sessions[self.active_session];
            let (send_clicked, _) = render_input_panel(ui, session, &mut self.input);

            if send_clicked {
                let user_msg = self.input.trim().to_string();
                let files = self.sessions[self.active_session].files.clone();
                let session_id = self.active_session;

                // Add to input history
                if !user_msg.is_empty() {
                    self.input_history.push(user_msg.clone());
                    if self.input_history.len() > 50 { // Keep last 50 entries
                        self.input_history.remove(0);
                    }
                    self.history_index = None;
                }

                self.sessions[self.active_session].add_message(user_msg.clone(), true);
                self.input.clear();
                self.sessions[self.active_session].loading = true;

                let tx = self.tx.clone();
                self.rt.spawn(async move {
                    match BedrockClient::call_bedrock(user_msg, files).await {
                        Ok((response, input_tokens, output_tokens)) => {
                            let _ = tx.send((session_id, response, input_tokens, output_tokens));
                        }
                        Err(e) => {
                            let _ = tx.send((session_id, format!("Error: {e:#}"), 0, 0));
                        }
                    }
                });
            }
        });

        // Central panel for messages
        egui::CentralPanel::default().show(ctx, |ui| {
            let session = &mut self.sessions[self.active_session];
            render_chat_panel(ui, session, self.font_size);
        });

        // Handle file drops
        self.handle_file_drops(ctx);

        ctx.request_repaint();
    }
}
