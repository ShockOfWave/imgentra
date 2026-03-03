pub mod questions;

use anyhow::{Context, Result};
use dialoguer::{theme::ColorfulTheme, Input, Select};

use crate::providers::llm::{ChatOptions, LlmProvider, Message};
use questions::{ask_wizard_questions, WizardAnswers};

fn build_system_prompt(target_model: &str) -> String {
    format!(
        "You are an expert prompt engineer for AI image generation. \
         Your task is to take the user's simple image prompt and enhance it \
         into a detailed, optimized prompt for the {} model. \
         The optimized prompt should include specific details about style, \
         lighting, composition, colors, and technical quality terms that \
         produce the best results. \
         Return ONLY the optimized prompt text, nothing else.",
        target_model
    )
}

fn build_user_prompt(original: &str, answers: &WizardAnswers) -> String {
    let mut parts = vec![format!("Original prompt: \"{}\"", original)];
    parts.push(format!("Style: {}", answers.style));
    parts.push(format!("Mood: {}", answers.mood));
    parts.push(format!("Composition: {}", answers.composition));
    if answers.palette != "Let AI decide" {
        parts.push(format!("Color palette: {}", answers.palette));
    }
    if let Some(extra) = &answers.extra {
        parts.push(format!("Additional details: {}", extra));
    }
    parts.push(
        "Please create an optimized, detailed prompt for image generation \
         based on the above parameters."
            .to_string(),
    );
    parts.join("\n")
}

pub async fn optimize_prompt(
    original: &str,
    target_model: &str,
    llm: &dyn LlmProvider,
    llm_model: Option<&str>,
) -> Result<String> {
    let answers = ask_wizard_questions()?;

    let system = build_system_prompt(target_model);
    let user_msg = build_user_prompt(original, &answers);

    let messages = vec![Message::system(system), Message::user(user_msg)];

    let options = ChatOptions {
        model: llm_model.map(String::from),
        temperature: Some(0.7),
        max_tokens: Some(1024),
    };

    println!("\n  Optimizing prompt...\n");

    let optimized = llm
        .chat(&messages, &options)
        .await
        .context("Failed to optimize prompt")?;

    // Let user review the result
    loop {
        println!("  Optimized prompt:\n");
        println!("  {}\n", optimized.trim());

        let actions = &["Use this prompt", "Edit manually", "Cancel"];
        let idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("What would you like to do?")
            .items(actions)
            .default(0)
            .interact()?;

        match idx {
            0 => return Ok(optimized.trim().to_string()),
            1 => {
                let edited: String = Input::with_theme(&ColorfulTheme::default())
                    .with_prompt("Edit the prompt")
                    .with_initial_text(optimized.trim())
                    .interact_text()?;
                return Ok(edited);
            }
            2 => anyhow::bail!("Optimization cancelled"),
            _ => unreachable!(),
        }
    }
}
