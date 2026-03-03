use anyhow::{Context, Result};
use chrono::Local;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;
use std::time::Duration;

use crate::providers::image::{ImageProvider, ImageRequest};

pub struct GenerateOptions {
    pub prompt: String,
    pub model: Option<String>,
    pub output: Option<PathBuf>,
    pub default_output_dir: Option<String>,
    pub no_open: bool,
}

pub async fn generate_image(
    provider: &dyn ImageProvider,
    options: &GenerateOptions,
) -> Result<PathBuf> {
    let model = options
        .model
        .as_deref()
        .unwrap_or(provider.default_model())
        .to_string();

    let request = ImageRequest::new(&options.prompt, &model);

    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.green} {msg}")
            .expect("Invalid spinner template"),
    );
    spinner.set_message(format!(
        "Generating image with {} ({})...",
        provider.name(),
        model
    ));
    spinner.enable_steady_tick(Duration::from_millis(100));

    let response = provider
        .generate(&request)
        .await
        .context("Image generation failed")?;

    spinner.finish_with_message("Image generated!");

    // Determine output path
    let output_path = if let Some(path) = &options.output {
        path.clone()
    } else {
        let dir = options.default_output_dir.as_deref().unwrap_or(".");
        let timestamp = Local::now().format("%Y%m%d_%H%M%S");
        PathBuf::from(dir).join(format!("imgentra_{}.{}", timestamp, response.format))
    };

    // Ensure parent directory exists
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::write(&output_path, &response.data)
        .with_context(|| format!("Failed to save image to {}", output_path.display()))?;

    println!("  Image saved to: {}", output_path.display());

    if let Some(revised) = &response.revised_prompt {
        println!("  Revised prompt: {}", revised);
    }

    // Open in system viewer
    if !options.no_open {
        open::that(&output_path).context("Failed to open image in system viewer")?;
    }

    Ok(output_path)
}
