use clap::{ArgAction, Parser};

use crate::commands::models::args::{NoteArgs, OutputArgs};

#[derive(Parser, Debug)]
#[command(
  about = "Return the hash of the note.",
  disable_help_flag = true,
  disable_version_flag = true,
  disable_help_subcommand = true
)]
pub struct HashCommand {
  #[command(flatten)]
  pub note: NoteArgs,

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
