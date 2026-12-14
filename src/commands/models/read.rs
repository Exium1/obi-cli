use clap::{ArgAction, ArgGroup, Args, Parser};

use crate::commands::models::args::{HeadingMatchingArgs, NoteArgs, ReadOutputArgs};

#[derive(Parser, Debug)]
#[command(
  about = "Read a note in full, or by heading / line-range",
  disable_help_flag = true,
  disable_version_flag = true,
  group(
    ArgGroup::new("matching")
      .required(false)
      .args(["occurrence", "subsections"])
      .conflicts_with("line"),
  )
)]
pub struct ReadCommand {
  #[command(flatten)]
  pub part: SegmentArgs,

  #[command(flatten)]
  pub matching: HeadingMatchingArgs,

  #[command(flatten)]
  pub output: ReadOutputArgs,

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

#[derive(Args, Debug)]
#[group(multiple = false)]
#[command(next_help_heading = "Segment Type")]
pub struct SegmentArgs {
  /// Only this section, heading included ('# ' prefix required)
  #[arg(short = 'H', long, value_name = "H")]
  pub heading: Option<String>,

  /// Only this line or inclusive range (1-based) (Ex: "14" or "2-7")
  #[arg(short = 'L', long, value_name = "N|N-M")]
  pub line: Option<String>,
}
