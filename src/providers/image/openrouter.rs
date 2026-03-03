use anyhow::{bail, Result};
use async_trait::async_trait;
use base64::Engine;
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

use super::{ImageProvider, ImageRequest, ImageResponse};

const DEFAULT_MODEL: &str = "black-forest-labs/flux-1.1-pro";
const API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";

pub struct OpenRouterImage {
    client: Client,
    api_key: String,
}

impl OpenRouterImage {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("failed to build HTTP client");
        Self { client, api_key }
    }
}

/// Parse a data URL of the form `data:<media_type>;base64,<data>` and return
/// the decoded bytes along with the inferred image format (e.g. "png", "jpeg").
fn parse_data_url(data_url: &str) -> Result<(Vec<u8>, String)> {
    let rest = data_url
        .strip_prefix("data:")
        .ok_or_else(|| anyhow::anyhow!("invalid data URL: missing 'data:' prefix"))?;

    let (media_and_encoding, b64_data) = rest
        .split_once(',')
        .ok_or_else(|| anyhow::anyhow!("invalid data URL: missing comma separator"))?;

    // media_and_encoding looks like "image/png;base64"
    let format = media_and_encoding
        .split(';')
        .next()
        .unwrap_or("image/png")
        .strip_prefix("image/")
        .unwrap_or("png")
        .to_string();

    let bytes = base64::engine::general_purpose::STANDARD.decode(b64_data)?;
    Ok((bytes, format))
}

#[async_trait]
impl ImageProvider for OpenRouterImage {
    fn name(&self) -> &str {
        "openrouter"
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

        let body = json!({
            "model": model,
            "modalities": ["image"],
            "messages": [
                {
                    "role": "user",
                    "content": request.prompt
                }
            ]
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
                .or_else(|| resp_body["error"].as_str())
                .unwrap_or("unknown error");
            bail!("OpenRouter API error ({}): {}", status, err_msg);
        }

        let data_url = resp_body["choices"][0]["message"]["images"][0]["image_url"]["url"]
            .as_str()
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "OpenRouter: missing image data in response: {}",
                    resp_body
                )
            })?;

        let (data, format) = parse_data_url(data_url)?;

        Ok(ImageResponse {
            data,
            format,
            revised_prompt: None,
        })
    }
}
