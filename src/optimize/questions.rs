use anyhow::Result;
use dialoguer::{Input, Select, theme::ColorfulTheme};

pub struct WizardAnswers {
    pub style: String,
    pub mood: String,
    pub composition: String,
    pub palette: String,
    pub extra: Option<String>,
}

const STYLES: &[&str] = &[
    "Realistic",
    "Cartoon",
    "Anime",
    "Digital Art",
    "Oil Painting",
    "Watercolor",
    "Pixel Art",
    "3D Render",
];

const MOODS: &[&str] = &[
    "Bright",
    "Dark",
    "Dreamy",
    "Dramatic",
    "Cozy",
    "Cyberpunk",
    "Ethereal",
    "Cinematic",
];

const COMPOSITIONS: &[&str] = &[
    "Close-up",
    "Wide angle",
    "Bird's eye view",
    "Portrait",
    "Landscape",
    "Isometric",
];

const PALETTES: &[&str] = &[
    "Warm",
    "Cool",
    "Monochrome",
    "Vibrant",
    "Pastel",
    "Let AI decide",
];

pub fn ask_wizard_questions() -> Result<WizardAnswers> {
    println!("\n  Prompt optimization wizard\n");

    let idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Visual style")
        .items(STYLES)
        .default(0)
        .interact()?;
    let style = STYLES[idx].to_string();

    let idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Mood / atmosphere")
        .items(MOODS)
        .default(0)
        .interact()?;
    let mood = MOODS[idx].to_string();

    let idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Composition")
        .items(COMPOSITIONS)
        .default(0)
        .interact()?;
    let composition = COMPOSITIONS[idx].to_string();

    let idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Color palette")
        .items(PALETTES)
        .default(5)
        .interact()?;
    let palette = PALETTES[idx].to_string();

    let extra: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Additional details (press Enter to skip)")
        .allow_empty(true)
        .interact_text()?;

    let extra = if extra.is_empty() { None } else { Some(extra) };

    Ok(WizardAnswers {
        style,
        mood,
        composition,
        palette,
        extra,
    })
}
