use anyhow::{Result, bail};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::{Value, json};
use std::time::Duration;

use super::{ChatOptions, LlmProvider, Message};

const DEFAULT_MODEL: &str = "openai/gpt-4o-mini";
const API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";

pub struct OpenRouterLlm {
    client: Client,
    api_key: String,
}

impl OpenRouterLlm {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("failed to build HTTP client");
        Self { client, api_key }
    }
}

#[async_trait]
impl LlmProvider for OpenRouterLlm {
    fn name(&self) -> &str {
        "openrouter"
    }

    fn default_model(&self) -> &str {
        DEFAULT_MODEL
    }

    async fn chat(&self, messages: &[Message], options: &ChatOptions) -> Result<String> {
        let model = options
            .model
            .as_deref()
            .unwrap_or_else(|| self.default_model());

        let msgs: Vec<Value> = messages
            .iter()
            .map(|m| {
                json!({
                    "role": m.role,
                    "content": m.content,
                })
            })
            .collect();

        let mut body = json!({
            "model": model,
            "messages": msgs,
        });

        if let Some(temp) = options.temperature {
            body["temperature"] = json!(temp);
        }
        if let Some(max_tok) = options.max_tokens {
            body["max_tokens"] = json!(max_tok);
        }

        let resp = self
            .client
            .post(API_URL)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await?;

        let status = resp.status();
        let resp_body: Value = resp.json().await?;

        if !status.is_success() {
            let err_msg = resp_body["error"]["message"]
                .as_str()
                .unwrap_or("unknown error");
            bail!("OpenRouter API error ({}): {}", status, err_msg);
        }

        let content = resp_body["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| {
                anyhow::anyhow!("OpenRouter: missing content in response: {}", resp_body)
            })?;

        Ok(content.to_string())
    }
}
