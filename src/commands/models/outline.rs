use clap::{ArgAction, Parser};

use crate::commands::models::args::{NoteArgs, OutputArgs};

#[derive(Parser, Debug)]
#[command(
  about = "List every outline with its level, line range, occurrence, and note hash.",
  disable_help_flag = true,
  disable_version_flag = true,
  disable_help_subcommand = true
)]
pub struct OutlineCommand {
  #[command(flatten)]
  pub note: NoteArgs,

  /// Peek `N` lines after each heading in the outline.
  // #[arg(long, value_name = "N", default_value_t = 0)]
  // pub peek: usize,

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
