use super::model::{AiProvider, Wire};

const OPENROUTER_CHAT: &str = "https://openrouter.ai/api/v1/chat/completions";
const ANTHROPIC_MESSAGES: &str = "https://api.anthropic.com/v1/messages";
const OPENAI_CHAT: &str = "https://api.openai.com/v1/chat/completions";
const XAI_CHAT: &str = "https://api.x.ai/v1/chat/completions";
const GOOGLE_CHAT: &str =
    "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions";
const OLLAMA_CHAT_PATH: &str = "/v1/chat/completions";
const ANTHROPIC_VERSION: &str = "2023-06-01";

pub fn chat_address(provider: AiProvider, home_address: Option<&str>) -> String {
    match provider {
        AiProvider::Openrouter => OPENROUTER_CHAT.into(),
        AiProvider::Anthropic => ANTHROPIC_MESSAGES.into(),
        AiProvider::Openai => OPENAI_CHAT.into(),
        AiProvider::Xai => XAI_CHAT.into(),
        AiProvider::Google => GOOGLE_CHAT.into(),
        AiProvider::Ollama => format!(
            "{}{OLLAMA_CHAT_PATH}",
            home_address.unwrap_or_default().trim_end_matches('/')
        ),
    }
}

pub fn default_model(provider: AiProvider) -> &'static str {
    match provider {
        AiProvider::Openrouter => "anthropic/claude-opus-5.5",
        AiProvider::Anthropic => "claude-opus-5-5",
        AiProvider::Openai => "gpt-5.4-mini",
        AiProvider::Xai => "grok-4.3",
        AiProvider::Google => "gemini-3.8-flash",
        AiProvider::Ollama => "qwen3:8b",
    }
}

pub fn wire_for(provider: AiProvider) -> Wire {
    match provider {
        AiProvider::Anthropic => Wire::AnthropicMessages,
        _ => Wire::ChatCompletions,
    }
}

pub fn key_headers(provider: AiProvider, key: &str) -> Vec<(String, String)> {
    let mut headers = vec![("content-type".to_string(), "application/json".to_string())];
    match provider {
        AiProvider::Anthropic => {
            headers.push(("x-api-key".into(), key.into()));
            headers.push(("anthropic-version".into(), ANTHROPIC_VERSION.into()));
        }
        AiProvider::Ollama if key.is_empty() => {}
        _ => headers.push(("authorization".into(), format!("Bearer {key}"))),
    }
    headers
}

pub fn needs_a_key(provider: AiProvider) -> bool {
    provider != AiProvider::Ollama
}

pub fn can_speak(provider: AiProvider) -> bool {
    provider == AiProvider::Openrouter
}

pub fn company_name(provider: AiProvider) -> &'static str {
    match provider {
        AiProvider::Openrouter => "OpenRouter",
        AiProvider::Anthropic => "Claude",
        AiProvider::Openai => "ChatGPT",
        AiProvider::Xai => "Grok",
        AiProvider::Google => "Gemini",
        AiProvider::Ollama => "Your home AI",
    }
}

const FAMILY_NAMES: [(&str, &str); 7] = [
    ("anthropic/", "Claude"),
    ("openai/", "ChatGPT"),
    ("x-ai/", "Grok"),
    ("google/", "Gemini"),
    ("meta-llama/", "Llama"),
    ("mistralai/", "Mistral"),
    ("deepseek/", "DeepSeek"),
];

pub fn ai_name(provider: AiProvider, model: &str) -> String {
    if provider != AiProvider::Openrouter {
        return company_name(provider).to_string();
    }
    FAMILY_NAMES
        .iter()
        .find(|(prefix, _)| model.starts_with(prefix))
        .map(|(_, name)| name.to_string())
        .unwrap_or_else(|| "Your AI".to_string())
}
