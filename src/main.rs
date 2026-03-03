mod cli;
mod config;
mod error;
mod generate;
mod optimize;
mod providers;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands, ConfigAction};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match (&cli.command, &cli.prompt) {
        (Some(Commands::Config(args)), _) => handle_config(&args.action)?,
        (Some(Commands::Models(args)), _) => {
            providers::list_models(args.provider.as_deref())?
        }
        (Some(Commands::Optimize(args)), _) => {
            handle_optimize_and_generate(&args.prompt, args.llm_model.as_deref(), &cli.globals)
                .await?
        }
        (None, Some(prompt)) => {
            if cli.globals.optimize {
                handle_optimize_and_generate(prompt, None, &cli.globals).await?;
            } else {
                handle_generate(prompt, &cli.globals).await?;
            }
        }
        (None, None) => {
            Cli::parse_from(["imgentra", "--help"]);
        }
    }

    Ok(())
}

fn handle_config(action: &ConfigAction) -> Result<()> {
    let mut config = config::AppConfig::load()?;

    match action {
        ConfigAction::Set(args) => config::commands::handle_set(&mut config, args)?,
        ConfigAction::Show => config::commands::handle_show(&config)?,
        ConfigAction::Reset => config::commands::handle_reset()?,
    }

    Ok(())
}

async fn handle_generate(prompt: &str, globals: &cli::GlobalArgs) -> Result<()> {
    let config = config::AppConfig::load()?;
    let provider = providers::create_image_provider(&config, globals.image_provider.as_deref())?;

    let options = generate::GenerateOptions {
        prompt: prompt.to_string(),
        model: globals.model.clone(),
        output: globals.output.clone(),
        default_output_dir: config.defaults.output_dir.clone(),
        no_open: globals.no_open,
    };

    generate::generate_image(provider.as_ref(), &options).await?;
    Ok(())
}

async fn handle_optimize_and_generate(
    prompt: &str,
    llm_model: Option<&str>,
    globals: &cli::GlobalArgs,
) -> Result<()> {
    let config = config::AppConfig::load()?;

    // Determine target image model for context
    let image_provider =
        providers::create_image_provider(&config, globals.image_provider.as_deref())?;
    let target_model = globals
        .model
        .as_deref()
        .unwrap_or(image_provider.default_model());

    // Create LLM provider
    let llm = providers::create_llm_provider(&config, globals.llm_provider.as_deref())?;

    // Run optimization wizard
    let optimized_prompt =
        optimize::optimize_prompt(prompt, target_model, llm.as_ref(), llm_model).await?;

    // Generate with optimized prompt
    let options = generate::GenerateOptions {
        prompt: optimized_prompt,
        model: globals.model.clone(),
        output: globals.output.clone(),
        default_output_dir: config.defaults.output_dir.clone(),
        no_open: globals.no_open,
    };

    generate::generate_image(image_provider.as_ref(), &options).await?;
    Ok(())
}
