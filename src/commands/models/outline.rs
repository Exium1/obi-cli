use clap::{ArgAction, Parser};

use crate::{commands::models::args::NoteArgs, core::output::FormatType};

#[derive(Parser, Debug)]
#[command(
  about = "List every outline with its level, line range, occurrence, and note hash.",
  disable_help_flag = true,
  disable_version_flag = true,
  disable_help_subcommand = true
)]
pub struct OutlineCommand {
  /// Peek `N` lines after each heading in the outline.
  #[arg(long, value_name = "N", default_value_t = 0)]
  pub peek: u8,

  /// Print headings, levels, range, and peek as format
  #[arg(short, long, value_enum, value_name = "F", help_heading = "Output")]
  pub format: Option<FormatType>,

  #[command(flatten)]
  pub note: NoteArgs,

  #[arg(
    short,
    long,
    action = ArgAction::Help,
    help = "Print help",
    help_heading = "Other",
  )]
  help: Option<bool>,
}
