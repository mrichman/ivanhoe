use crate::chat::ChatSession;
use serde::{Deserialize, Serialize};
use std::fs;
use std::time::SystemTime;

#[derive(Serialize, Deserialize)]
struct SerializableMessage {
    content: String,
    is_user: bool,
    timestamp: u64,
}

#[derive(Serialize, Deserialize)]
struct SerializableSession {
    name: String,
    messages: Vec<SerializableMessage>,
    files: Vec<(String, String)>,
}

#[derive(Serialize, Deserialize)]
struct SaveData {
    sessions: Vec<SerializableSession>,
    active_session: usize,
}

pub fn save_conversations(sessions: &[ChatSession], active_session: usize) -> Result<(), Box<dyn std::error::Error>> {
    let serializable_sessions: Vec<SerializableSession> = sessions
        .iter()
        .map(|session| SerializableSession {
            name: session.name.clone(),
            messages: session
                .messages
                .iter()
                .map(|(content, is_user, timestamp)| SerializableMessage {
                    content: content.clone(),
                    is_user: *is_user,
                    timestamp: timestamp
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                })
                .collect(),
            files: session.files.clone(),
        })
        .collect();

    let save_data = SaveData {
        sessions: serializable_sessions,
        active_session,
    };

    if let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .set_file_name("ivanhoe_conversation.json")
        .save_file()
    {
        let json = serde_json::to_string_pretty(&save_data)?;
        fs::write(path, json)?;
    }

    Ok(())
}

pub fn load_conversations() -> Result<(Vec<ChatSession>, usize), Box<dyn std::error::Error>> {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    {
        let json = fs::read_to_string(path)?;
        let save_data: SaveData = serde_json::from_str(&json)?;

        let sessions: Vec<ChatSession> = save_data
            .sessions
            .into_iter()
            .map(|session| {
                let mut chat_session = ChatSession::new_with_name(session.name);
                chat_session.files = session.files;
                chat_session.messages = session
                    .messages
                    .into_iter()
                    .map(|msg| {
                        let timestamp = SystemTime::UNIX_EPOCH
                            + std::time::Duration::from_secs(msg.timestamp);
                        (msg.content, msg.is_user, timestamp)
                    })
                    .collect();
                chat_session
            })
            .collect();

        Ok((sessions, save_data.active_session))
    } else {
        Err("No file selected".into())
    }
}
