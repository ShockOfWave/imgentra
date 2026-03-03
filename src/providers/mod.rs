pub mod image;
pub mod llm;

use anyhow::{Result, bail};

use crate::config::AppConfig;

pub struct ModelEntry {
    pub provider: &'static str,
    pub id: &'static str,
    pub kind: &'static str,
    pub description: &'static str,
}

const MODELS: &[ModelEntry] = &[
    // OpenRouter — image
    ModelEntry { provider: "openrouter", id: "black-forest-labs/flux-1.1-pro", kind: "image", description: "FLUX 1.1 Pro — high-quality, fast (default)" },
    ModelEntry { provider: "openrouter", id: "black-forest-labs/flux-pro", kind: "image", description: "FLUX Pro — premium quality" },
    ModelEntry { provider: "openrouter", id: "black-forest-labs/flux-schnell", kind: "image", description: "FLUX Schnell — fastest, lower cost" },
    ModelEntry { provider: "openrouter", id: "black-forest-labs/flux-dev", kind: "image", description: "FLUX Dev — development/experimental" },
    // OpenRouter — llm
    ModelEntry { provider: "openrouter", id: "openai/gpt-4o-mini", kind: "llm", description: "GPT-4o Mini via OpenRouter (default)" },
    ModelEntry { provider: "openrouter", id: "openai/gpt-4o", kind: "llm", description: "GPT-4o via OpenRouter" },
    ModelEntry { provider: "openrouter", id: "anthropic/claude-sonnet-4", kind: "llm", description: "Claude Sonnet 4 via OpenRouter" },
    ModelEntry { provider: "openrouter", id: "google/gemini-2.0-flash", kind: "llm", description: "Gemini 2.0 Flash via OpenRouter" },
    // OpenAI — image
    ModelEntry { provider: "openai", id: "dall-e-3", kind: "image", description: "DALL-E 3 — high-quality (default)" },
    ModelEntry { provider: "openai", id: "dall-e-2", kind: "image", description: "DALL-E 2 — faster, lower cost" },
    ModelEntry { provider: "openai", id: "gpt-image-1", kind: "image", description: "GPT Image 1 — newest model" },
    // OpenAI — llm
    ModelEntry { provider: "openai", id: "gpt-4o-mini", kind: "llm", description: "GPT-4o Mini — fast, cost-effective (default)" },
    ModelEntry { provider: "openai", id: "gpt-4o", kind: "llm", description: "GPT-4o — most capable" },
    ModelEntry { provider: "openai", id: "gpt-4.1-mini", kind: "llm", description: "GPT-4.1 Mini — latest small model" },
    // Anthropic — llm
    ModelEntry { provider: "anthropic", id: "claude-sonnet-4-20250514", kind: "llm", description: "Claude Sonnet 4 (default)" },
    ModelEntry { provider: "anthropic", id: "claude-haiku-3-5-20241022", kind: "llm", description: "Claude Haiku 3.5 — fastest" },
    ModelEntry { provider: "anthropic", id: "claude-opus-4-20250514", kind: "llm", description: "Claude Opus 4 — most capable" },
    // Google — llm
    ModelEntry { provider: "google", id: "gemini-2.0-flash", kind: "llm", description: "Gemini 2.0 Flash — fast (default)" },
    ModelEntry { provider: "google", id: "gemini-2.5-pro", kind: "llm", description: "Gemini 2.5 Pro — most capable" },
    ModelEntry { provider: "google", id: "gemini-2.5-flash", kind: "llm", description: "Gemini 2.5 Flash — latest fast model" },
    // Stability — image
    ModelEntry { provider: "stability", id: "stable-image-ultra", kind: "image", description: "Stable Image Ultra — highest quality (default)" },
    ModelEntry { provider: "stability", id: "stable-image-core", kind: "image", description: "Stable Image Core — balanced" },
    ModelEntry { provider: "stability", id: "stable-diffusion-3", kind: "image", description: "Stable Diffusion 3 — versatile" },
    // Replicate — image
    ModelEntry { provider: "replicate", id: "black-forest-labs/flux-schnell", kind: "image", description: "FLUX Schnell — fastest (default)" },
    ModelEntry { provider: "replicate", id: "black-forest-labs/flux-dev", kind: "image", description: "FLUX Dev — higher quality" },
    ModelEntry { provider: "replicate", id: "black-forest-labs/flux-pro", kind: "image", description: "FLUX Pro — premium quality" },
    ModelEntry { provider: "replicate", id: "stability-ai/sdxl", kind: "image", description: "SDXL — Stable Diffusion XL" },
];

pub fn list_models(provider_filter: Option<&str>) -> Result<()> {
    let filtered: Vec<&ModelEntry> = match provider_filter {
        Some(name) => {
            let entries: Vec<_> = MODELS.iter().filter(|m| m.provider == name).collect();
            if entries.is_empty() {
                bail!(
                    "Unknown provider: '{}'. Available: openrouter, openai, anthropic, google, stability, replicate",
                    name
                );
            }
            entries
        }
        None => MODELS.iter().collect(),
    };

    println!();
    println!("  \x1b[1mAvailable Models\x1b[0m");
    println!();
    println!(
        "    {:<14} {:<40} {:<6} DESCRIPTION",
        "PROVIDER", "MODEL ID", "KIND"
    );
    println!("    {}", "─".repeat(100));

    let mut current_provider = "";
    for entry in &filtered {
        if entry.provider != current_provider {
            if !current_provider.is_empty() {
                println!();
            }
            current_provider = entry.provider;
        }

        println!(
            "    \x1b[36m{:<14}\x1b[0m {:<40} \x1b[33m{:<6}\x1b[0m {}",
            entry.provider, entry.id, entry.kind, entry.description
        );
    }

    println!();
    println!("  \x1b[1mUsage\x1b[0m");
    println!("    imgentra --model <MODEL_ID> \"your prompt\"");
    println!();

    Ok(())
}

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
