use anyhow::{bail, Result};
use async_trait::async_trait;
use base64::Engine;
use reqwest::Client;
use reqwest::multipart::Form;
use serde_json::Value;
use std::time::Duration;

use super::{ImageProvider, ImageRequest, ImageResponse};

const DEFAULT_MODEL: &str = "stable-image-ultra";
const BASE_URL: &str = "https://api.stability.ai/v2beta/stable-image/generate";

pub struct StabilityImage {
    client: Client,
    api_key: String,
}

impl StabilityImage {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("failed to build HTTP client");
        Self { client, api_key }
    }
}

/// Map model name to the Stability AI endpoint suffix.
fn model_endpoint(model: &str) -> &str {
    match model {
        "stable-image-ultra" => "ultra",
        "stable-image-core" => "core",
        _ => "sd3",
    }
}

#[async_trait]
impl ImageProvider for StabilityImage {
    fn name(&self) -> &str {
        "stability"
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

        let endpoint = model_endpoint(model);
        let url = format!("{}/{}", BASE_URL, endpoint);

        let form = Form::new()
            .text("prompt", request.prompt.clone())
            .text("output_format", "png");

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Accept", "application/json")
            .multipart(form)
            .send()
            .await?;

        let status = resp.status();
        let resp_body: Value = resp.json().await?;

        if !status.is_success() {
            let err_msg = resp_body["message"]
                .as_str()
                .or_else(|| resp_body["name"].as_str())
                .unwrap_or("unknown error");
            bail!("Stability AI API error ({}): {}", status, err_msg);
        }

        let finish_reason = resp_body["finish_reason"].as_str().unwrap_or("");
        if finish_reason != "SUCCESS" && !finish_reason.is_empty() {
            bail!(
                "Stability AI: generation did not succeed (finish_reason: {})",
                finish_reason
            );
        }

        let b64_image = resp_body["image"].as_str().ok_or_else(|| {
            anyhow::anyhow!("Stability AI: missing image in response: {}", resp_body)
        })?;

        let data = base64::engine::general_purpose::STANDARD.decode(b64_image)?;

        Ok(ImageResponse {
            data,
            format: "png".to_string(),
            revised_prompt: None,
        })
    }
}
