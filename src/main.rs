use std::fs;
use std::io::{self, Read};

use anyhow::{Context, Result};
use clap::Parser;

use rich_rs::Console;
use rich_rst_rs::RestructuredText;

#[derive(Parser, Debug)]
#[command(name = "rich-rst")]
#[command(about = "Render reStructuredText using rich-rs", long_about = None)]
struct Args {
    /// Path to file, or - for stdin
    path: String,

    /// Force color output for non-terminals
    #[arg(short = 'c', long = "force-color", default_value_t = false)]
    force_color: bool,

    /// Encoding for file input (default: utf-8)
    #[arg(short = 'e', long = "encoding", default_value = "utf-8")]
    encoding: String,

    /// Width of output (default will auto-detect)
    #[arg(short = 'w', long = "width")]
    width: Option<usize>,

    /// Pygments code theme
    #[arg(short = 't', long = "code-theme", default_value = "monokai")]
    code_theme: String,

    /// Guess lexer for code blocks without a language
    #[arg(short = 'g', long = "guess-lexer", default_value_t = false)]
    guess_lexer: bool,

    /// Default lexer for code blocks without a language
    #[arg(short = 'd', long = "default-lexer", default_value = "python")]
    default_lexer: String,

    /// Hide parse errors
    #[arg(long = "hide-errors", default_value_t = false)]
    hide_errors: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let input = read_input(&args)?;

    let mut console = Console::new();
    if args.force_color {
        console.set_force_terminal(Some(true));
    }
    if let Some(width) = args.width {
        let options = console.options_mut();
        options.size.0 = width;
        options.max_width = width;
        options.min_width = 1;
    }

    let rst = RestructuredText::new(input)
        .with_code_theme(args.code_theme)
        .with_guess_lexer(args.guess_lexer)
        .with_default_lexer(args.default_lexer)
        .with_show_errors(!args.hide_errors);

    console
        .print(&rst, None, None, None, false, "\n")
        .context("Failed to render reStructuredText")?;

    Ok(())
}

fn read_input(args: &Args) -> Result<String> {
    if args.encoding.to_lowercase() != "utf-8" {
        anyhow::bail!("Only utf-8 encoding is supported in this port");
    }

    if args.path == "-" {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .context("Failed to read stdin")?;
        Ok(buf)
    } else {
        fs::read_to_string(&args.path)
            .with_context(|| format!("Failed to read file {}", args.path))
    }
}
