# imgentra

A lightweight CLI tool for AI image generation. No complex UIs, no node graphs, no browser tabs — just a single command in your terminal.

## Why?

I wanted to generate images with AI models without spinning up heavy tools like ComfyUI, Automatic1111, or navigating through web interfaces. Sometimes you just need a quick image from a text prompt, and a simple terminal command is all it takes.

**imgentra** connects directly to image generation APIs and lets you:

- Generate images from a text prompt in one command
- Optionally enhance your prompt with an interactive wizard powered by an LLM
- Use different providers and models depending on what you need
- Keep separate API keys for image generation and prompt optimization

## Installation

### From source

```bash
git clone https://github.com/ShockOfWave/imgentra.git
cd imgentra
cargo install --path .
```

### Prerequisites

- Rust 1.85+ (2024 edition)
- An API key from at least one supported provider

## Quick start

### 1. Set up your API key

```bash
imgentra config set openrouter api-key YOUR_API_KEY
```

### 2. Generate an image

```bash
imgentra "a cat astronaut floating in space"
```

That's it. The image is saved to the current directory and opens automatically.

### 3. Want a better prompt? Use the optimizer

```bash
imgentra "a cat in space" --optimize
```

The interactive wizard will ask you about style, mood, composition, and colors, then an LLM will craft an optimized prompt tailored to your target model.

## Usage

### Generate an image (default command)

```bash
imgentra "your prompt here"
imgentra "your prompt" --model dall-e-3 --image-provider openai
imgentra "your prompt" -o output.png --no-open
```

### Optimize a prompt, then generate

```bash
# Using the --optimize flag
imgentra "a sunset over mountains" --optimize

# Using the optimize subcommand
imgentra optimize "a sunset over mountains"
imgentra optimize "a sunset" --llm-model gpt-4o
```

### Manage configuration

```bash
imgentra config show                                    # show current config
imgentra config set openrouter api-key sk-or-xxx        # set provider API key
imgentra config set defaults image-provider openai      # change default provider
imgentra config set defaults output-dir ~/Pictures      # set default output directory
imgentra config reset                                   # reset to defaults
```

### Global options

| Flag | Description |
|------|-------------|
| `--image-provider <NAME>` | Override image generation provider |
| `--llm-provider <NAME>` | Override LLM provider for optimization |
| `-m, --model <MODEL>` | Specify the image generation model |
| `-o, --output <PATH>` | Output file path |
| `--no-open` | Don't open the image after generation |
| `--optimize` | Run prompt optimization before generating |

## Supported providers

### Image generation

| Provider | Models | Config name |
|----------|--------|-------------|
| [OpenRouter](https://openrouter.ai) | Flux Pro, Flux Dev, Stable Diffusion, etc. | `openrouter` |
| [OpenAI](https://platform.openai.com) | DALL-E 3, GPT Image | `openai` |
| [Stability AI](https://stability.ai) | Stable Image Ultra, Core, SD3 | `stability` |
| [Replicate](https://replicate.com) | Flux Schnell, SDXL, and more | `replicate` |

### LLM (for prompt optimization)

| Provider | Models | Config name |
|----------|--------|-------------|
| [OpenAI](https://platform.openai.com) | GPT-4o, GPT-4o-mini | `openai` |
| [Anthropic](https://anthropic.com) | Claude Sonnet, Opus, Haiku | `anthropic` |
| [Google](https://ai.google.dev) | Gemini 2.0 Flash, Pro | `google` |
| [OpenRouter](https://openrouter.ai) | Any model available on OpenRouter | `openrouter` |

## Configuration

Config file location: `~/.config/imgentra/config.toml` (Linux/macOS)

```toml
[defaults]
image_provider = "openrouter"
llm_provider = "openai"
output_dir = "."

[providers.openrouter]
api_key = "sk-or-..."
default_model = "black-forest-labs/flux-1.1-pro"

[providers.openai]
api_key = "sk-..."
```

### Priority order

Configuration values are resolved in this order (first match wins):

1. CLI flags (`--image-provider`, `--model`, `-o`)
2. Environment variables (`IMGENTRA_OPENAI_API_KEY`, `IMGENTRA_OPENROUTER_API_KEY`, etc.)
3. Config file (`~/.config/imgentra/config.toml`)
4. Built-in defaults

## Prompt optimization wizard

When you use `--optimize` or `imgentra optimize`, an interactive wizard guides you through:

1. **Visual style** — Realistic, Cartoon, Anime, Digital Art, Oil Painting, Watercolor, Pixel Art, 3D Render
2. **Mood / atmosphere** — Bright, Dark, Dreamy, Dramatic, Cozy, Cyberpunk, Ethereal, Cinematic
3. **Composition** — Close-up, Wide angle, Bird's eye view, Portrait, Landscape, Isometric
4. **Color palette** — Warm, Cool, Monochrome, Vibrant, Pastel, or let the AI decide
5. **Additional details** — Free text for anything else

The LLM then generates an optimized prompt tailored to the target image generation model. You can use it as-is, edit it, or cancel.

## License

[MIT](LICENSE)
