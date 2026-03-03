use anyhow::{Result, bail};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::{Value, json};
use std::time::Duration;

use super::{ChatOptions, LlmProvider, Message};

const DEFAULT_MODEL: &str = "gemini-2.0-flash";
const API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta/models";

pub struct GoogleLlm {
    client: Client,
    api_key: String,
}

impl GoogleLlm {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("failed to build HTTP client");
        Self { client, api_key }
    }
}

#[async_trait]
impl LlmProvider for GoogleLlm {
    fn name(&self) -> &str {
        "google"
    }

    fn default_model(&self) -> &str {
        DEFAULT_MODEL
    }

    async fn chat(&self, messages: &[Message], options: &ChatOptions) -> Result<String> {
        let model = options
            .model
            .as_deref()
            .unwrap_or_else(|| self.default_model());

        let url = format!("{}/{}:generateContent", API_BASE, model);

        // Extract system messages for the systemInstruction field.
        let system_text: String = messages
            .iter()
            .filter(|m| m.role == "system")
            .map(|m| m.content.as_str())
            .collect::<Vec<&str>>()
            .join("\n\n");

        // Build contents array from non-system messages.
        // Google uses "model" instead of "assistant" for the role.
        let contents: Vec<Value> = messages
            .iter()
            .filter(|m| m.role != "system")
            .map(|m| {
                let role = if m.role == "assistant" {
                    "model"
                } else {
                    &m.role
                };
                json!({
                    "role": role,
                    "parts": [{ "text": m.content }],
                })
            })
            .collect();

        let mut body = json!({
            "contents": contents,
        });

        if !system_text.is_empty() {
            body["systemInstruction"] = json!({
                "parts": [{ "text": system_text }],
            });
        }

        // Build generationConfig if we have temperature or max_tokens.
        let mut gen_config = json!({});
        let mut has_gen_config = false;

        if let Some(temp) = options.temperature {
            gen_config["temperature"] = json!(temp);
            has_gen_config = true;
        }
        if let Some(max_tok) = options.max_tokens {
            gen_config["maxOutputTokens"] = json!(max_tok);
            has_gen_config = true;
        }

        if has_gen_config {
            body["generationConfig"] = gen_config;
        }

        let resp = self
            .client
            .post(&url)
            .header("x-goog-api-key", &self.api_key)
            .json(&body)
            .send()
            .await?;

        let status = resp.status();
        let resp_body: Value = resp.json().await?;

        if !status.is_success() {
            let err_msg = resp_body["error"]["message"]
                .as_str()
                .unwrap_or("unknown error");
            bail!("Google Gemini API error ({}): {}", status, err_msg);
        }

        let content = resp_body["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| {
                anyhow::anyhow!("Google Gemini: missing text in response: {}", resp_body)
            })?;

        Ok(content.to_string())
    }
}
