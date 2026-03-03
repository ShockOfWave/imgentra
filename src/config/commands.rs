use anyhow::{Result, bail};

use super::AppConfig;
use crate::cli::ConfigSetArgs;

pub fn handle_set(config: &mut AppConfig, args: &ConfigSetArgs) -> Result<()> {
    match args.key.as_str() {
        "api-key" => {
            config
                .providers
                .entry(args.provider.clone())
                .or_default()
                .api_key = Some(args.value.clone());
        }
        "default-model" => {
            config
                .providers
                .entry(args.provider.clone())
                .or_default()
                .default_model = Some(args.value.clone());
        }
        "default-image-model" => {
            config
                .providers
                .entry(args.provider.clone())
                .or_default()
                .default_image_model = Some(args.value.clone());
        }
        "default-llm-model" => {
            config
                .providers
                .entry(args.provider.clone())
                .or_default()
                .default_llm_model = Some(args.value.clone());
        }
        _ if args.provider == "defaults" => match args.key.as_str() {
            "image-provider" => config.defaults.image_provider = Some(args.value.clone()),
            "llm-provider" => config.defaults.llm_provider = Some(args.value.clone()),
            "output-dir" => config.defaults.output_dir = Some(args.value.clone()),
            _ => bail!("Unknown defaults key: {}", args.key),
        },
        _ => bail!("Unknown key: {}", args.key),
    }
    config.save()?;
    println!("Set {}.{} = {}", args.provider, args.key, args.value);
    Ok(())
}

pub fn handle_show(config: &AppConfig) -> Result<()> {
    println!("\n  imgentra configuration\n");
    println!("  [defaults]");
    println!(
        "    image_provider = {:?}",
        config
            .defaults
            .image_provider
            .as_deref()
            .unwrap_or("(not set)")
    );
    println!(
        "    llm_provider   = {:?}",
        config
            .defaults
            .llm_provider
            .as_deref()
            .unwrap_or("(not set)")
    );
    println!(
        "    output_dir     = {:?}",
        config.defaults.output_dir.as_deref().unwrap_or(".")
    );

    for (name, provider) in &config.providers {
        println!("\n  [providers.{}]", name);
        if let Some(key) = &provider.api_key {
            println!("    api_key        = \"{}\"", AppConfig::mask_key(key));
        }
        if let Some(model) = &provider.default_model {
            println!("    default_model  = \"{}\"", model);
        }
        if let Some(model) = &provider.default_image_model {
            println!("    default_image_model = \"{}\"", model);
        }
        if let Some(model) = &provider.default_llm_model {
            println!("    default_llm_model  = \"{}\"", model);
        }
    }
    println!();

    let path = AppConfig::config_path()?;
    println!("  Config file: {}\n", path.display());
    Ok(())
}

pub fn handle_reset() -> Result<()> {
    let config = AppConfig::default();
    config.save()?;
    println!("Configuration reset to defaults.");
    Ok(())
}
