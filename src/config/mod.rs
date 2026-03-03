pub mod commands;
pub mod wizard;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Default config template with all available options commented out.
/// Written on first run and on `config reset`.
const CONFIG_TEMPLATE: &str = r#"# imgentra configuration
# Docs: https://github.com/ShockOfWave/imgentra

# ── Defaults ────────────────────────────────────────────────────────
[defaults]
# Default image generation provider.
# Available: openrouter, openai, stability, replicate
image_provider = "openrouter"

# Default LLM provider used for prompt optimization.
# Available: openai, anthropic, google, openrouter
llm_provider = "openai"

# Default directory for generated images. "." means current working directory.
# output_dir = "."

# ── OpenRouter ──────────────────────────────────────────────────────
# Supports Flux, Stable Diffusion, and many other models via a unified API.
# Get your key at https://openrouter.ai/keys
[providers.openrouter]
# api_key = "sk-or-..."
# default_model = "black-forest-labs/flux-1.1-pro"

# ── OpenAI ──────────────────────────────────────────────────────────
# DALL-E 3, GPT Image, and GPT models for prompt optimization.
# Get your key at https://platform.openai.com/api-keys
[providers.openai]
# api_key = "sk-..."
# default_image_model = "dall-e-3"
# default_llm_model = "gpt-4o-mini"

# ── Anthropic ───────────────────────────────────────────────────────
# Claude models for prompt optimization.
# Get your key at https://console.anthropic.com/settings/keys
[providers.anthropic]
# api_key = "sk-ant-..."
# default_model = "claude-sonnet-4-20250514"

# ── Google ──────────────────────────────────────────────────────────
# Gemini models for prompt optimization.
# Get your key at https://aistudio.google.com/apikey
[providers.google]
# api_key = "AIza..."
# default_model = "gemini-2.0-flash"

# ── Stability AI ────────────────────────────────────────────────────
# Stable Image Ultra, Core, and SD3.
# Get your key at https://platform.stability.ai/account/keys
[providers.stability]
# api_key = "sk-..."
# default_model = "stable-image-ultra"

# ── Replicate ───────────────────────────────────────────────────────
# Flux Schnell, SDXL, and community models.
# Get your key at https://replicate.com/account/api-tokens
[providers.replicate]
# api_key = "r8_..."
# default_model = "black-forest-labs/flux-schnell"

# ── Environment variables ───────────────────────────────────────────
# API keys can also be set via environment variables (they take priority):
#   IMGENTRA_OPENROUTER_API_KEY
#   IMGENTRA_OPENAI_API_KEY
#   IMGENTRA_ANTHROPIC_API_KEY
#   IMGENTRA_GOOGLE_API_KEY
#   IMGENTRA_STABILITY_API_KEY
#   IMGENTRA_REPLICATE_API_KEY
"#;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    #[serde(default)]
    pub defaults: Defaults,
    #[serde(default)]
    pub providers: HashMap<String, ProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Defaults {
    pub image_provider: Option<String>,
    pub llm_provider: Option<String>,
    pub output_dir: Option<String>,
}

impl Default for Defaults {
    fn default() -> Self {
        Self {
            image_provider: Some("openrouter".to_string()),
            llm_provider: Some("openai".to_string()),
            output_dir: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProviderConfig {
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub default_model: Option<String>,
    pub default_image_model: Option<String>,
    pub default_llm_model: Option<String>,
}

impl AppConfig {
    pub fn config_dir() -> Result<PathBuf> {
        let dir = dirs::config_dir()
            .context("Could not determine config directory")?
            .join("imgentra");
        Ok(dir)
    }

    pub fn config_path() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("config.toml"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        if !path.exists() {
            // Create the template config on first run
            Self::save_template()?;
            return Ok(Self::default());
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config from {}", path.display()))?;
        let config: Self = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }

    /// Write the default config template with all options documented and commented out.
    pub fn save_template() -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, CONFIG_TEMPLATE)?;
        Ok(())
    }

    /// Get API key for a provider, checking env var first, then config file.
    /// Env var format: IMGENTRA_<PROVIDER>_API_KEY (e.g. IMGENTRA_OPENAI_API_KEY)
    pub fn get_api_key(&self, provider: &str) -> Option<String> {
        let env_key = format!(
            "IMGENTRA_{}_API_KEY",
            provider.to_uppercase().replace('-', "_")
        );
        if let Ok(val) = std::env::var(&env_key)
            && !val.is_empty()
        {
            return Some(val);
        }
        self.providers.get(provider).and_then(|p| p.api_key.clone())
    }

    #[allow(dead_code)]
    pub fn get_provider_config(&self, provider: &str) -> ProviderConfig {
        self.providers.get(provider).cloned().unwrap_or_default()
    }

    /// Mask an API key for display: "sk-abc...xyz"
    pub fn mask_key(key: &str) -> String {
        if key.len() <= 8 {
            return "*".repeat(key.len());
        }
        format!("{}...{}", &key[..4], &key[key.len() - 4..])
    }
}
