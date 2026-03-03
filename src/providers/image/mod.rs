pub mod openai;
pub mod openrouter;
pub mod replicate;
pub mod stability;

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct ImageRequest {
    pub prompt: String,
    pub model: String,
    pub size: Option<String>,
    #[allow(dead_code)]
    pub count: u32,
}

impl ImageRequest {
    pub fn new(prompt: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            model: model.into(),
            size: None,
            count: 1,
        }
    }
}

#[derive(Debug)]
pub struct ImageResponse {
    pub data: Vec<u8>,
    pub format: String,
    pub revised_prompt: Option<String>,
}

#[async_trait]
pub trait ImageProvider: Send + Sync {
    fn name(&self) -> &str;
    fn default_model(&self) -> &str;
    async fn generate(&self, request: &ImageRequest) -> Result<ImageResponse>;
}
