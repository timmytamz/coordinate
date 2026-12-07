use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiProvider {
    Openrouter,
    Anthropic,
    Openai,
    Xai,
    Google,
    Ollama,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiLinkDraft {
    pub provider: AiProvider,
    pub key: Option<String>,
    pub model: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LinkedAi {
    pub provider: AiProvider,
    pub name: String,
    pub model: String,
    pub can_speak: bool,
    pub linked_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct AiLinkStatus {
    pub linked: Option<LinkedAi>,
    pub home_ai_allowed: bool,
}

#[derive(Debug, Clone)]
pub struct AiConnection {
    pub provider: AiProvider,
    pub model: String,
    pub key: String,
    pub address: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaidDraft {
    pub chat_id: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeechDraft {
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenRouterFinish {
    pub code: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpenRouterStart {
    pub address: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Speaker {
    Person,
    Ai,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeLine {
    pub activity_id: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaitingChange {
    pub id: String,
    pub question: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatLine {
    pub speaker: Speaker,
    pub text: String,
    pub said_at: NaiveDateTime,
    pub changes: Vec<ChangeLine>,
    pub waiting_change: Option<WaitingChange>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TalkReply {
    pub chat_id: String,
    pub reply: ChatLine,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatSummary {
    pub id: String,
    pub title: String,
    pub last_said_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct Chat {
    pub id: String,
    pub title: String,
    pub lines: Vec<ChatLine>,
}

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Clone)]
pub struct ToolResult {
    pub call_id: String,
    pub name: String,
    pub text: String,
    pub is_problem: bool,
}

#[derive(Debug, Clone)]
pub struct AiTurn {
    pub text: String,
    pub tool_calls: Vec<ToolCall>,
    pub said_as_sent: Value,
    pub usage: TokenUsage,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokenUsage {
    pub read: u64,
    pub written: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhoCanTap {
    ThePersonTalking,
    NobodyHere,
}

#[derive(Debug, Clone)]
pub struct TurnOutcome {
    pub text: String,
    pub waiting_call: Option<WaitingCall>,
    pub usage: TokenUsage,
    pub has_acted: bool,
}

#[derive(Debug, Clone)]
pub struct WaitingCall {
    pub call: ToolCall,
    pub question: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wire {
    AnthropicMessages,
    ChatCompletions,
}

#[derive(Debug, Default)]
pub struct TurnTally {
    pub things_added: usize,
    pub has_acted: bool,
    pub waiting_call: Option<WaitingCall>,
    pub usage: TokenUsage,
}

impl TurnTally {
    pub fn outcome(self, text: &str) -> TurnOutcome {
        TurnOutcome {
            text: text.to_string(),
            waiting_call: self.waiting_call,
            usage: self.usage,
            has_acted: self.has_acted,
        }
    }
}
