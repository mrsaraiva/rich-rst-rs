use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;

use rich_rs::Console;
use rich_rst_rs::RestructuredText;

#[derive(Parser, Debug)]
struct Args {
    /// Path to .rst file
    path: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let input = fs::read_to_string(&args.path)
        .with_context(|| format!("read {}", args.path.display()))?;

    let mut console = Console::capture();
    console.options_mut().size.0 = 80;
    console.options_mut().max_width = 80;
    console.options_mut().min_width = 1;
    console.set_color_system(None);
    console.set_force_terminal(Some(false));
    console.set_markup_enabled(false);
    console.set_emoji_enabled(false);
    console.set_highlight_enabled(false);

    let source_name = args.path.display().to_string();
    let rst = RestructuredText::new(input)
        .with_code_theme("monokai")
        .with_guess_lexer(false)
        .with_default_lexer("python")
        .with_show_errors(true)
        .with_source(source_name);

    console
        .print(&rst, None, None, None, false, "")
        .context("render")?;

    print!("{}", console.get_captured());
    Ok(())
}
