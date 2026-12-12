use std::path::PathBuf;

use clap::{Args, ValueEnum};

use crate::core::{errors::ObiError, note_path::NotePath, output::FormatType};

#[derive(Args, Debug)]
#[command(next_help_heading = "Note")]
pub struct NoteArgs {
  /// Name of note [default: active file]
  #[arg(short, long)]
  pub name: Option<String>,

  /// Path of note [default: active file]
  #[arg(short, long)]
  pub path: Option<String>,

  /// Path of vault
  #[arg(long)]
  pub vault: Option<PathBuf>,
}

impl NoteArgs {
  pub fn parse(self) -> Result<NotePath, ObiError> {
    NotePath::new(self.name.as_ref(), self.path.as_ref(), self.vault.as_ref())
  }
}

// fn validate_markdown(s: &str) -> Result<PathBuf, ObiError> {
//   let path = PathBuf::from(s);
//   if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
//     Ok(path)
//   } else {
//     Err(ObiError::ObsidianMissingVault())
//   }
// }

// fn validate_vault_path(s: &str) -> Result<PathBuf, ObiError> {
//   match PathBuf::from(s).join(".obsidian/app.json").canonicalize() {
//     Ok(p) => Ok(p),
//     Err(_) => {
//       return Err(ObiError::ObsidianNoteNotFound(format!(
//         "vault path {:?} is not an obsidian vault",
//         s
//       )));
//     }
//   }
// }

#[derive(Args, Debug)]
#[command(next_help_heading = "Safety")]
pub struct WriteSafetyArgs {
  /// Abort unless the note's current hash is H
  #[arg(long = "expected-hash", value_name = "H")]
  pub expected_hash: Option<String>,

  /// Allow new content to be empty (deleting)
  #[arg(long = "allow-empty")]
  pub allow_empty: bool,

  /// Show diff without writing to note
  #[arg(long = "dry-run")]
  pub dry_run: bool,

  /// Context lines in diff
  #[arg(long, default_value_t = 3, value_name = "N")]
  pub context: usize,
}

#[derive(ValueEnum, Clone, Debug, PartialEq, Eq)]
pub enum OpenType {
  New,
  Current,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Output")]
pub struct OutputArgs {
  /// Open this note after replacing [default: current]
  #[arg(
    long,
    num_args = 0..=1,
    value_name = "T",
    default_missing_value = "current"
  )]
  pub open: Option<OpenType>,

  /// Print hash, lines, range, content as format
  #[arg(short, long, value_enum, value_name = "F", help_heading = "Output")]
  pub format: Option<FormatType>,
}
