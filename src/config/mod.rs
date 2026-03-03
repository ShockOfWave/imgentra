pub mod commands;
pub mod wizard;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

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

    /// Get API key for a provider, checking env var first, then config file.
    /// Env var format: IMGENTRA_<PROVIDER>_API_KEY (e.g. IMGENTRA_OPENAI_API_KEY)
    pub fn get_api_key(&self, provider: &str) -> Option<String> {
        let env_key = format!("IMGENTRA_{}_API_KEY", provider.to_uppercase().replace('-', "_"));
        if let Ok(val) = std::env::var(&env_key) {
            if !val.is_empty() {
                return Some(val);
            }
        }
        self.providers
            .get(provider)
            .and_then(|p| p.api_key.clone())
    }

    pub fn get_provider_config(&self, provider: &str) -> ProviderConfig {
        self.providers
            .get(provider)
            .cloned()
            .unwrap_or_default()
    }

    /// Mask an API key for display: "sk-abc...xyz"
    pub fn mask_key(key: &str) -> String {
        if key.len() <= 8 {
            return "*".repeat(key.len());
        }
        format!("{}...{}", &key[..4], &key[key.len() - 4..])
    }
}
