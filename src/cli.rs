use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "imgentra", version, about = "AI-powered image generation CLI")]
#[command(propagate_version = true)]
pub struct Cli {
    /// Image prompt (shorthand for generate)
    pub prompt: Option<String>,

    #[command(subcommand)]
    pub command: Option<Commands>,

    #[command(flatten)]
    pub globals: GlobalArgs,
}

#[derive(Args)]
pub struct GlobalArgs {
    /// Image generation provider
    #[arg(long, global = true)]
    pub image_provider: Option<String>,

    /// LLM provider for prompt optimization
    #[arg(long, global = true)]
    pub llm_provider: Option<String>,

    /// Image generation model
    #[arg(short, long, global = true)]
    pub model: Option<String>,

    /// Output file path
    #[arg(short, long, global = true)]
    pub output: Option<PathBuf>,

    /// Don't open the image after generation
    #[arg(long, global = true)]
    pub no_open: bool,

    /// Optimize prompt before generating
    #[arg(long, global = true)]
    pub optimize: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Optimize a prompt interactively, then generate
    Optimize(OptimizeArgs),

    /// Manage configuration
    Config(ConfigArgs),

    /// List available models for each provider
    Models(ModelsArgs),
}

#[derive(Args)]
pub struct OptimizeArgs {
    /// The image prompt to optimize
    pub prompt: String,

    /// LLM model to use for optimization
    #[arg(long)]
    pub llm_model: Option<String>,
}

#[derive(Args)]
pub struct ModelsArgs {
    /// Filter by provider name (e.g., openrouter, openai)
    pub provider: Option<String>,
}

#[derive(Args)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub action: ConfigAction,
}

#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// Set a configuration value
    Set(ConfigSetArgs),

    /// Show current configuration
    Show,

    /// Reset configuration to defaults
    Reset,
}

#[derive(Debug, Args)]
pub struct ConfigSetArgs {
    /// Provider name (e.g., openai, openrouter, anthropic)
    pub provider: String,

    /// Key to set (e.g., api-key, default-model)
    pub key: String,

    /// Value to set
    pub value: String,
}
