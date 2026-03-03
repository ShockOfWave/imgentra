use anyhow::{bail, Result};
use async_trait::async_trait;
use base64::Engine;
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

use super::{ImageProvider, ImageRequest, ImageResponse};

const DEFAULT_MODEL: &str = "dall-e-3";
const API_URL: &str = "https://api.openai.com/v1/images/generations";

pub struct OpenAiImage {
    client: Client,
    api_key: String,
}

impl OpenAiImage {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("failed to build HTTP client");
        Self { client, api_key }
    }
}

#[async_trait]
impl ImageProvider for OpenAiImage {
    fn name(&self) -> &str {
        "openai"
    }

    fn default_model(&self) -> &str {
        DEFAULT_MODEL
    }

    async fn generate(&self, request: &ImageRequest) -> Result<ImageResponse> {
        let model = if request.model.is_empty() {
            DEFAULT_MODEL
        } else {
            &request.model
        };

        let size = request
            .size
            .as_deref()
            .unwrap_or("1024x1024");

        let body = json!({
            "model": model,
            "prompt": request.prompt,
            "n": 1,
            "response_format": "b64_json",
            "size": size
        });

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
            bail!("OpenAI API error ({}): {}", status, err_msg);
        }

        let b64_json = resp_body["data"][0]["b64_json"]
            .as_str()
            .ok_or_else(|| {
                anyhow::anyhow!("OpenAI: missing b64_json in response: {}", resp_body)
            })?;

        let data = base64::engine::general_purpose::STANDARD.decode(b64_json)?;

        let revised_prompt = resp_body["data"][0]["revised_prompt"]
            .as_str()
            .map(|s| s.to_string());

        Ok(ImageResponse {
            data,
            format: "png".to_string(),
            revised_prompt,
        })
    }
}
