use anyhow::{bail, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

use super::{ChatOptions, LlmProvider, Message};

const DEFAULT_MODEL: &str = "claude-sonnet-4-20250514";
const API_URL: &str = "https://api.anthropic.com/v1/messages";
const DEFAULT_MAX_TOKENS: u32 = 4096;

pub struct AnthropicLlm {
    client: Client,
    api_key: String,
}

impl AnthropicLlm {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("failed to build HTTP client");
        Self { client, api_key }
    }
}

#[async_trait]
impl LlmProvider for AnthropicLlm {
    fn name(&self) -> &str {
        "anthropic"
    }

    fn default_model(&self) -> &str {
        DEFAULT_MODEL
    }

    async fn chat(&self, messages: &[Message], options: &ChatOptions) -> Result<String> {
        let model = options
            .model
            .as_deref()
            .unwrap_or_else(|| self.default_model());

        // Extract system messages and non-system messages separately.
        // Anthropic requires the system prompt as a top-level field, not in messages.
        let system_text: String = messages
            .iter()
            .filter(|m| m.role == "system")
            .map(|m| m.content.as_str())
            .collect::<Vec<&str>>()
            .join("\n\n");

        let msgs: Vec<Value> = messages
            .iter()
            .filter(|m| m.role != "system")
            .map(|m| {
                json!({
                    "role": m.role,
                    "content": m.content,
                })
            })
            .collect();

        let max_tokens = options.max_tokens.unwrap_or(DEFAULT_MAX_TOKENS);

        let mut body = json!({
            "model": model,
            "max_tokens": max_tokens,
            "messages": msgs,
        });

        if !system_text.is_empty() {
            body["system"] = json!(system_text);
        }

        if let Some(temp) = options.temperature {
            body["temperature"] = json!(temp);
        }

        let resp = self
            .client
            .post(API_URL)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await?;

        let status = resp.status();
        let resp_body: Value = resp.json().await?;

        if !status.is_success() {
            let err_msg = resp_body["error"]["message"]
                .as_str()
                .unwrap_or("unknown error");
            bail!("Anthropic API error ({}): {}", status, err_msg);
        }

        let content = resp_body["content"][0]["text"]
            .as_str()
            .ok_or_else(|| {
                anyhow::anyhow!("Anthropic: missing text in response: {}", resp_body)
            })?;

        Ok(content.to_string())
    }
}
