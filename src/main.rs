mod app;

use std::process::Command;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use crate::app::{ChatMessage, ChatRequest, ContentItem, Edit, EditsContainer};
use std::ops::Sub;

#[derive(Debug, Serialize, Deserialize)]
pub struct Report {
    pub totals: Totals,
    pub files: HashMap<String, FileReport>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Totals {
    pub errors: u32,
    pub warnings: u32,
    pub fixable: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileReport {
    pub errors: u32,
    pub warnings: u32,
    pub messages: Vec<Message>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    pub message: String,
    pub source: String,
    pub severity: u32,
    pub fixable: bool,
    #[serde(rename = "type")]
    pub message_type: String,
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GroupedMessage {
    pub messages: HashMap<String, Vec<Message>>
}
fn main() {
    const COMMAND_STRING: &str = "vendor/bin/phpcs";
    const FORCE_OUTPUT_FORMAT: &str = "--report=json";
    let mut grouped_messages = GroupedMessage{
        messages: HashMap::new()
    };
    let mut params = std::env::args().skip(1).collect::<Vec<String>>();
    let mut command = Command::new(COMMAND_STRING);
    let file_path = params[params.len() -1].clone();
    params.push(FORCE_OUTPUT_FORMAT.into());
    command.args(&params);
    let json_report = command.output().expect("failed to execute process");
    let json_report = std::str::from_utf8(&json_report.stdout).unwrap();
    let report: Report = serde_json::from_str::<Report>(json_report).expect("failed to parse json");
    let mut prompt = String::new();
    // group messages by source
    // group messages by source
    for (file_name, file_report) in &report.files {
        for message in file_report.messages.iter().filter(|m| !m.fixable) {
            if grouped_messages.messages.contains_key(&message.source) {
                grouped_messages.messages.get_mut(&message.source).unwrap_or(&mut Vec::new()).push(message.clone());
            } else {
                grouped_messages.messages.insert(message.source.clone(), Vec::from([message.clone()]));
            }
        }
        //get prompt file content
        prompt = fs::read_to_string("./src/prompts/prompt.md").expect("no prompt found");
        let file = fs::read_to_string(file_path.as_str()).expect("no file found");
        let json_grouped_messages = serde_json::to_string(&grouped_messages).expect("failed to serialize grouped messages");
        prompt = prompt.replace("{{PHPCS_BATCH}}", json_grouped_messages.as_str());
        prompt = prompt.replace("{{FILE_PATH}}", file_name);
        prompt = prompt.replace("{{FILE_CONTENT}}", file.as_str());
    }
    // batch grouped messages
    // @todo

    //println!("{}",&prompt);

    /*let chat_response = reqwest::blocking::Client::new().post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", "")
        .header("Content-Type", "application/json")
        .header("anthropic-version", "2023-06-01")
        .json(&ChatRequest::new("claude-haiku-4-5".to_string(), prompt))
        .send();*/
    //let chat_text_response = chat_response.unwrap().text().unwrap();
    let chat_text_response = fs::read_to_string("./src/responses/response.json").expect("no prompt found");
    let chat_message: ChatMessage = serde_json::from_str(chat_text_response.as_str()).expect("failed to execute process");
    let json_text  = chat_message.content.first().unwrap().text.clone();
    let json_text = json_text.replace("```json", "").replace("```", "");
    let edits : EditsContainer = serde_json::from_str(json_text.as_str()).expect("failed to execute process");

    dbg!(edits);
    // prende le fix, prende il file
    // usa un prompt allegando queste info
    // l'ai risponde con tutto il file fixato
    // modifica il file
}
