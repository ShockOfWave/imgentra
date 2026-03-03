pub mod image;
pub mod llm;

use anyhow::{Result, bail};

use crate::config::AppConfig;

pub fn create_image_provider(
    config: &AppConfig,
    provider_name: Option<&str>,
) -> Result<Box<dyn image::ImageProvider>> {
    let name = provider_name
        .or(config.defaults.image_provider.as_deref())
        .unwrap_or("openrouter");

    let api_key = config
        .get_api_key(name)
        .ok_or_else(|| anyhow::anyhow!("No API key configured for image provider '{}'. Run: imgentra config set {} api-key <YOUR_KEY>", name, name))?;

    match name {
        "openrouter" => Ok(Box::new(image::openrouter::OpenRouterImage::new(api_key))),
        "openai" => Ok(Box::new(image::openai::OpenAiImage::new(api_key))),
        "stability" => Ok(Box::new(image::stability::StabilityImage::new(api_key))),
        "replicate" => Ok(Box::new(image::replicate::ReplicateImage::new(api_key))),
        _ => bail!(
            "Unknown image provider: '{}'. Available: openrouter, openai, stability, replicate",
            name
        ),
    }
}

pub fn create_llm_provider(
    config: &AppConfig,
    provider_name: Option<&str>,
) -> Result<Box<dyn llm::LlmProvider>> {
    let name = provider_name
        .or(config.defaults.llm_provider.as_deref())
        .unwrap_or("openai");

    let api_key = config
        .get_api_key(name)
        .ok_or_else(|| anyhow::anyhow!("No API key configured for LLM provider '{}'. Run: imgentra config set {} api-key <YOUR_KEY>", name, name))?;

    match name {
        "openai" => Ok(Box::new(llm::openai::OpenAiLlm::new(api_key))),
        "anthropic" => Ok(Box::new(llm::anthropic::AnthropicLlm::new(api_key))),
        "google" => Ok(Box::new(llm::google::GoogleLlm::new(api_key))),
        "openrouter" => Ok(Box::new(llm::openrouter::OpenRouterLlm::new(api_key))),
        _ => bail!(
            "Unknown LLM provider: '{}'. Available: openai, anthropic, google, openrouter",
            name
        ),
    }
}
