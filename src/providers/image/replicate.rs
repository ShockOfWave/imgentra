use anyhow::{bail, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

use super::{ImageProvider, ImageRequest, ImageResponse};

const DEFAULT_MODEL: &str = "black-forest-labs/flux-schnell";
const BASE_URL: &str = "https://api.replicate.com/v1/models";

pub struct ReplicateImage {
    client: Client,
    api_key: String,
}

impl ReplicateImage {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(180))
            .build()
            .expect("failed to build HTTP client");
        Self { client, api_key }
    }
}

#[async_trait]
impl ImageProvider for ReplicateImage {
    fn name(&self) -> &str {
        "replicate"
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

        let url = format!("{}/{}/predictions", BASE_URL, model);

        let body = json!({
            "input": {
                "prompt": request.prompt,
                "output_format": "png"
            }
        });

        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Prefer", "wait")
            .json(&body)
            .send()
            .await?;

        let status = resp.status();
        let resp_body: Value = resp.json().await?;

        if !status.is_success() {
            let err_msg = resp_body["detail"]
                .as_str()
                .or_else(|| resp_body["title"].as_str())
                .unwrap_or("unknown error");
            bail!("Replicate API error ({}): {}", status, err_msg);
        }

        let pred_status = resp_body["status"].as_str().unwrap_or("");
        if pred_status == "failed" {
            let error = resp_body["error"]
                .as_str()
                .unwrap_or("unknown prediction error");
            bail!("Replicate prediction failed: {}", error);
        }

        // output is an array of URLs; take the first one
        let image_url = resp_body["output"][0]
            .as_str()
            .ok_or_else(|| {
                anyhow::anyhow!("Replicate: missing output URL in response: {}", resp_body)
            })?;

        // Download the image from the URL
        let image_resp = self.client.get(image_url).send().await?;

        if !image_resp.status().is_success() {
            bail!(
                "Replicate: failed to download image ({}): {}",
                image_resp.status(),
                image_url
            );
        }

        let data = image_resp.bytes().await?.to_vec();

        Ok(ImageResponse {
            data,
            format: "png".to_string(),
            revised_prompt: None,
        })
    }
}
