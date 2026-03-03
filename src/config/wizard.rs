use anyhow::Result;
use dialoguer::{theme::ColorfulTheme, Input, Select};

use super::{AppConfig, ProviderConfig};

const IMAGE_PROVIDERS: &[&str] = &["openrouter", "openai", "stability", "replicate"];
const LLM_PROVIDERS: &[&str] = &["openai", "anthropic", "google", "openrouter"];

pub fn run_setup_wizard(config: &mut AppConfig) -> Result<()> {
    println!("\n  Welcome to imgentra setup!\n");

    // Select default image provider
    let idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Default image generation provider")
        .items(IMAGE_PROVIDERS)
        .default(0)
        .interact()?;
    let image_provider = IMAGE_PROVIDERS[idx].to_string();
    config.defaults.image_provider = Some(image_provider.clone());

    // Set API key for selected image provider
    let api_key: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt(format!("API key for {}", image_provider))
        .interact_text()?;
    config
        .providers
        .entry(image_provider)
        .or_insert_with(ProviderConfig::default)
        .api_key = Some(api_key);

    // Select default LLM provider
    let idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Default LLM provider (for prompt optimization)")
        .items(LLM_PROVIDERS)
        .default(0)
        .interact()?;
    let llm_provider = LLM_PROVIDERS[idx].to_string();
    config.defaults.llm_provider = Some(llm_provider.clone());

    // Set API key for LLM provider (if different from image provider)
    if !config
        .providers
        .get(&llm_provider)
        .and_then(|p| p.api_key.as_ref())
        .is_some_and(|k| !k.is_empty())
    {
        let api_key: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("API key for {}", llm_provider))
            .interact_text()?;
        config
            .providers
            .entry(llm_provider)
            .or_insert_with(ProviderConfig::default)
            .api_key = Some(api_key);
    }

    config.save()?;
    println!("\n  Configuration saved!\n");
    Ok(())
}
