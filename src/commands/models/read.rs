use clap::{ArgAction, Args, Parser};

use crate::{commands::models::args::NoteArgs, core::output::FormatType};

#[derive(Parser, Debug)]
#[command(
  about = "Read a note in full, or by heading / line-range",
  disable_help_flag = true,
  disable_version_flag = true
)]
pub struct ReadCommand {
  #[command(flatten)]
  pub note: NoteArgs,

  #[command(flatten)]
  pub part: PartArgs,

  #[command(flatten)]
  pub matching: MatchingArgs,

  #[command(flatten)]
  pub output: OutputArgs,

  #[arg(
    short,
    long,
    action = ArgAction::Help,
    help = "Print help",
    help_heading = "Other",
  )]
  help: Option<bool>,
}

#[derive(Args, Debug)]
#[group(multiple = false)]
#[command(next_help_heading = "Section (only one)")]
pub struct PartArgs {
  /// Only this section, heading included ('# ' prefix required)
  #[arg(short = 'H', long, value_name = "H")]
  pub heading: Option<String>,

  /// Only this line or inclusive range (1-based) (Ex: "14" or "2-7")
  #[arg(short, long, value_name = "N|N-M")]
  pub line: Option<String>,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Matching")]
pub struct MatchingArgs {
  /// Nth section when >1 headings
  #[arg(short = 'N', long, value_name = "N", value_parser = clap::value_parser!(u16).range(1..))]
  pub occurrence: Option<u16>,

  /// Include subsections when matching
  #[arg(long = "subsections")]
  pub subsections: bool,
}

#[derive(Args, Debug)]
#[group(multiple = false)]
#[command(next_help_heading = "Output")]
pub struct OutputArgs {
  /// Print hash, lines, range, content as format
  #[arg(short, long, value_enum, value_name = "F")]
  pub format: Option<FormatType>,

  /// Prefix each line with its line number
  #[arg(long)]
  pub numbered: bool,
}
