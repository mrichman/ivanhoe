use std::time::SystemTime;

#[derive(Clone)]
pub struct ChatSession {
    pub name: String,
    pub messages: Vec<(String, bool, SystemTime)>, // (content, is_user, timestamp)
    pub files: Vec<(String, String)>,  // (filename, content)
    pub loading: bool,
}

impl ChatSession {
    pub fn new() -> Self {
        Self {
            name: "New Chat".to_string(),
            messages: Vec::new(),
            files: Vec::new(),
            loading: false,
        }
    }

    pub fn new_with_name(name: String) -> Self {
        Self {
            name,
            messages: Vec::new(),
            files: Vec::new(),
            loading: false,
        }
    }

    pub fn add_message(&mut self, content: String, is_user: bool) {
        self.messages.push((content, is_user, SystemTime::now()));
    }

    pub fn clear_messages(&mut self) {
        self.messages.clear();
    }
}

impl Default for ChatSession {
    fn default() -> Self {
        Self::new()
    }
}
