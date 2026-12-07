use serde_json::{Value, json};

use super::model::{AiTurn, TokenUsage, ToolCall, ToolResult, Wire};

const LONGEST_REPLY_TOKENS: u32 = 4096;

pub fn request_body(
    wire: Wire,
    model: &str,
    system: &str,
    tools: &[Value],
    messages: &[Value],
) -> Value {
    match wire {
        Wire::AnthropicMessages => json!({
            "model": model,
            "max_tokens": LONGEST_REPLY_TOKENS,
            "system": system,
            "tools": tools.iter().map(anthropic_tool).collect::<Vec<_>>(),
            "messages": messages,
        }),
        Wire::ChatCompletions => {
            let mut all_messages = vec![json!({"role": "system", "content": system})];
            all_messages.extend(messages.iter().cloned());
            json!({
                "model": model,
                "max_tokens": LONGEST_REPLY_TOKENS,
                "tools": tools.iter().map(chat_completions_tool).collect::<Vec<_>>(),
                "messages": all_messages,
            })
        }
    }
}

fn anthropic_tool(tool: &Value) -> Value {
    json!({
        "name": tool["name"],
        "description": tool["description"],
        "input_schema": tool["inputSchema"],
    })
}

fn chat_completions_tool(tool: &Value) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": tool["name"],
            "description": tool["description"],
            "parameters": tool["inputSchema"],
        }
    })
}

pub fn person_message(text: &str) -> Value {
    json!({"role": "user", "content": text})
}

pub fn read_reply(wire: Wire, body: &Value) -> Option<AiTurn> {
    match wire {
        Wire::AnthropicMessages => read_anthropic_reply(body),
        Wire::ChatCompletions => read_chat_completions_reply(body),
    }
}

fn read_anthropic_reply(body: &Value) -> Option<AiTurn> {
    let content = body["content"].as_array()?;
    let text = content
        .iter()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let tool_calls = content
        .iter()
        .filter(|block| block["type"] == "tool_use")
        .map(|block| ToolCall {
            id: block["id"].as_str().unwrap_or_default().to_string(),
            name: block["name"].as_str().unwrap_or_default().to_string(),
            arguments: block["input"].clone(),
        })
        .collect();
    Some(AiTurn {
        text,
        tool_calls,
        said_as_sent: json!({"role": "assistant", "content": content}),
        usage: usage_from(&body["usage"], "input_tokens", "output_tokens"),
    })
}

fn read_chat_completions_reply(body: &Value) -> Option<AiTurn> {
    let message = body["choices"].get(0)?.get("message")?;
    let tool_calls = message["tool_calls"]
        .as_array()
        .map(|calls| calls.iter().map(chat_completions_call).collect())
        .unwrap_or_default();
    Some(AiTurn {
        text: message["content"].as_str().unwrap_or_default().to_string(),
        tool_calls,
        said_as_sent: message.clone(),
        usage: usage_from(&body["usage"], "prompt_tokens", "completion_tokens"),
    })
}

fn usage_from(usage: &Value, read_field: &str, written_field: &str) -> TokenUsage {
    TokenUsage {
        read: usage[read_field].as_u64().unwrap_or_default(),
        written: usage[written_field].as_u64().unwrap_or_default(),
    }
}

fn chat_completions_call(call: &Value) -> ToolCall {
    let arguments_text = call["function"]["arguments"].as_str().unwrap_or("{}");
    ToolCall {
        id: call["id"].as_str().unwrap_or_default().to_string(),
        name: call["function"]["name"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        arguments: serde_json::from_str(arguments_text).unwrap_or(Value::Null),
    }
}

pub fn tool_results_messages(wire: Wire, results: &[ToolResult]) -> Vec<Value> {
    match wire {
        Wire::AnthropicMessages => vec![json!({
            "role": "user",
            "content": results.iter().map(|result| json!({
                "type": "tool_result",
                "tool_use_id": result.call_id,
                "content": result.text,
                "is_error": result.is_problem,
            })).collect::<Vec<_>>(),
        })],
        Wire::ChatCompletions => results
            .iter()
            .map(|result| {
                json!({
                    "role": "tool",
                    "tool_call_id": result.call_id,
                    "name": result.name,
                    "content": result.text,
                })
            })
            .collect(),
    }
}
