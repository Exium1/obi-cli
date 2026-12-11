use crate::{
  commands::models::{
    hash::HashCommand, outline::OutlineCommand, read::ReadCommand, replace::ReplaceCommand,
    section::SectionCommand,
  },
  core::errors::ObiError,
};
use clap::{
  ArgAction::{self, Version},
  Parser, Subcommand,
};
use clap_verbosity_flag::Verbosity;

/// An upgraded Obsidian CLI to provide better read/write precision on your notes.
#[derive(Parser, Debug)]
#[command(
  version,
  allow_external_subcommands = true,
  disable_help_flag = true,
  disable_version_flag = true
)]
pub struct Cli {
  #[command(subcommand)]
  pub command: Commands,

  #[command(flatten, next_help_heading = "Other")]
  pub verbose: Verbosity,

  #[arg(
    short,
    long,
    action = ArgAction::Help,
    help = "Print help",
    help_heading = "Other",
  )]
  pub help: Option<bool>,

  #[arg(
    short = 'V',
    long,
    action = Version,
    help = "Print version",
    help_heading = "Other",
  )]
  pub version: Option<bool>,
}

pub trait Runnable {
  fn run(self) -> Result<(), ObiError>;
}

#[derive(Subcommand, Debug)]
pub enum Commands {
  Read(ReadCommand),
  Replace(ReplaceCommand),
  Section(SectionCommand),
  Outline(OutlineCommand),
  Hash(HashCommand),

  #[command(external_subcommand)]
  External(Vec<String>),
}
