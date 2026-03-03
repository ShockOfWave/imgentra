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

const IMAGE_PROVIDERS: &[&str] = &["openrouter", "openai", "stability", "replicate"];
const LLM_PROVIDERS: &[&str] = &["openai", "anthropic", "google", "openrouter"];

struct ProviderMeta {
    name: &'static str,
    capabilities: &'static str,
    default_model: &'static str,
}

const ALL_PROVIDERS: &[ProviderMeta] = &[
    ProviderMeta {
        name: "openrouter",
        capabilities: "image, llm",
        default_model: "black-forest-labs/flux-1.1-pro",
    },
    ProviderMeta {
        name: "openai",
        capabilities: "image, llm",
        default_model: "dall-e-3 / gpt-4o-mini",
    },
    ProviderMeta {
        name: "anthropic",
        capabilities: "llm",
        default_model: "claude-sonnet-4-20250514",
    },
    ProviderMeta {
        name: "google",
        capabilities: "llm",
        default_model: "gemini-2.0-flash",
    },
    ProviderMeta {
        name: "stability",
        capabilities: "image",
        default_model: "stable-image-ultra",
    },
    ProviderMeta {
        name: "replicate",
        capabilities: "image",
        default_model: "black-forest-labs/flux-schnell",
    },
];

fn key_status(config: &AppConfig, provider: &str) -> String {
    if let Some(key) = config.get_api_key(provider) {
        format!("\x1b[32m{}\x1b[0m", AppConfig::mask_key(&key)) // green
    } else {
        "\x1b[31mnot set\x1b[0m".to_string() // red
    }
}

pub fn handle_show(config: &AppConfig) -> Result<()> {
    let img = config
        .defaults
        .image_provider
        .as_deref()
        .unwrap_or("(not set)");
    let llm = config
        .defaults
        .llm_provider
        .as_deref()
        .unwrap_or("(not set)");
    let out = config.defaults.output_dir.as_deref().unwrap_or(".");

    println!();
    println!("  \x1b[1mDefaults\x1b[0m");
    println!("    Image provider:  {img}");
    println!("    LLM provider:    {llm}");
    println!("    Output dir:      {out}");

    println!();
    println!("  \x1b[1mProviders\x1b[0m");
    println!();
    println!("    {:<14} {:<14} {:<16} DEFAULT MODEL", "NAME", "API KEY", "CAPABILITIES");
    println!("    {}", "─".repeat(64));

    for meta in ALL_PROVIDERS {
        let status = key_status(config, meta.name);

        // Show user-configured model if set, otherwise the built-in default
        let provider_cfg = config.providers.get(meta.name);
        let model = provider_cfg
            .and_then(|p| {
                p.default_model
                    .as_deref()
                    .or(p.default_image_model.as_deref())
                    .or(p.default_llm_model.as_deref())
            })
            .unwrap_or(meta.default_model);

        let active_marker = if img == meta.name || llm == meta.name {
            " \x1b[36m*\x1b[0m"
        } else {
            "  "
        };

        println!(
            "  {active_marker}{:<14} {:<25} {:<16} {}",
            meta.name, status, meta.capabilities, model
        );
    }

    println!();
    println!("  \x1b[36m*\x1b[0m = active default");
    println!();

    println!("  \x1b[1mQuick setup\x1b[0m");
    println!("    imgentra config set <provider> api-key <YOUR_KEY>");
    println!("    imgentra config set defaults image-provider <NAME>");
    println!("    imgentra config set defaults llm-provider <NAME>");
    println!();
    println!(
        "  Image providers: {}",
        IMAGE_PROVIDERS.join(", ")
    );
    println!(
        "  LLM providers:   {}",
        LLM_PROVIDERS.join(", ")
    );

    let path = AppConfig::config_path()?;
    println!();
    println!("  Config file: {}", path.display());
    println!();
    Ok(())
}

pub fn handle_reset() -> Result<()> {
    AppConfig::save_template()?;
    println!("Configuration reset to defaults.");
    Ok(())
}
