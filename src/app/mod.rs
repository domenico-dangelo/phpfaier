use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatRequest {
    pub messages: Vec<Message>,
    pub model: String,
    pub max_tokens: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl ChatRequest {
    // Create a new chat request with a single user message.
    pub fn new(model: String, user_message: String) -> Self {
        Self {
            messages: vec![Message {
                role: "user".to_string(),
                content: user_message,
            }],
            model,
            max_tokens: 1000,
        }
    }

    // Create a new chat request with multiple messages.
    pub fn new_with_messages(model: String, messages: Vec<Message>) -> Self {
        Self {
            messages,
            model,
            max_tokens: 1000,
        }
    }

    // Add a new message to the chat request.
    pub fn add_message(&mut self, role: String, content: String) {
        self.messages.push(Message { role, content });
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    pub model: String,
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String, // "message"
    pub role: String, // "assistant"
    pub content: Vec<ContentItem>,
    pub stop_reason: Option<String>
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ContentItem {
    #[serde(rename = "type")]
    pub kind: String, // e.g., "text"
    pub text: String, // JSON string containing edits
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EditsContainer {
    pub edits: Vec<Edit>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Edit {
    pub file: String,
    pub start: Position,
    pub end: Position,
    pub find: String,
    pub replace: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Position {
    pub line: u32,
    pub column: u32,
}