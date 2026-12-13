mod render;
mod slug;
mod template;

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use clap::Parser;

/// Convert a Markdown file to a standalone, GitHub-styled HTML page.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Markdown file to convert
    input: PathBuf,

    /// Output HTML file [default: INPUT with .html extension]
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let input = &cli.input;

    let is_markdown = input
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"));
    if !is_markdown {
        bail!("input must be a .md or .markdown file: {}", input.display());
    }

    let markdown =
        fs::read_to_string(input).with_context(|| format!("failed to read {}", input.display()))?;

    let rendered = render::render(&markdown);
    let title = rendered.title.unwrap_or_else(|| {
        input
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    let html = template::page(&title, &rendered.body);

    let output = cli.output.unwrap_or_else(|| input.with_extension("html"));
    fs::write(&output, html).with_context(|| format!("failed to write {}", output.display()))?;
    Ok(())
}
