use std::{io, process::ExitStatus};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ObiError {
  // INTERNAL ERROR (1)
  #[error("unable to format output to {0:?}: {1:?}")]
  OutputFormatFailure(String, String),

  #[error("{0}")]
  InternalError(String),

  // USAGE ERROR (2)
  #[error("json input from stdin could not parse. use `{{\"old\": \"...\", \"new\": \"...\"}}`")]
  JSONInputInvalid(),

  #[error("invalid --line {input:?}: {reason}")]
  InvalidLine { input: String, reason: String },

  #[error("line range {start}-{end} is out of bounds: note has {total} lines")]
  LineOutOfRange {
    start: usize,
    end: usize,
    total: usize,
  },

  #[error("failed to read content from stdin: {0}")]
  ReadStdin(#[source] io::Error),

  // NOTE NOT FOUND (3)
  #[error("no active file was found; use path or name")]
  ObsidianNoActiveFile(),

  #[error("{0}")]
  ObsidianNoteNotFound(String),

  // TARGET NOT FOUND (4)
  #[error("anchor not found in note")]
  AnchorNotFound(),

  #[error("heading not found in note: {0:?}")]
  HeadingNotFound(String),

  // AMBIGUOUS TARGET (5)
  #[error("anchor {anchor:?} matches {count} times; use --all or a more specific anchor")]
  AnchorAmbiguous { anchor: String, count: usize },

  #[error("anchor {anchor:?} matches {count} times; use a more specific anchor")]
  AnchorAmbiguousNoAllFlag { anchor: String, count: usize },

  #[error("occurrence {n:?} out of range ({matches:?} matches)")]
  MatchOutOfRange { n: usize, matches: usize },

  // CONFLICT (6)
  #[error("content hash was different from expected; current note has hash: {0:?}")]
  ContentHashUnexpected(String),

  #[error("read/write failed due to file lock")]
  NoteLocked(),

  // WRITE CHECK FAILED (7)

  // INVALID CONTENT (8)
  #[error("content is empty; use `--allow-empty` if this intentional")]
  ContentIsEmpty(),

  // NOTE STRUCTURE ERROR (9)

  // OBSIDIAN CLI ERROR (10)
  /// Obsidian CLI problems (environment or the other tool)
  #[error("could not launch the obsidian CLI (is Obsidian installed and running?): {0}")]
  ObsidianLaunch(#[source] io::Error),

  #[error("Obsidian CLI output wasn't expected: {0:?}")]
  ObsidianOutputUnexpected(String),

  #[error("Obsidian CLI failed ({status}): {message}")]
  ObsidianFailed { status: ExitStatus, message: String },

  #[error("no obsidian vault is open")]
  ObsidianMissingVault(),

  // FILE I/O ERROR (11)
  #[error("could not read file at path: {0:?}:\nError: {1}")]
  FileReadFailure(String, String),

  #[error("could not write file at path: {0:?}")]
  FileWriteFailure(String),
}

impl ObiError {
  /// Distinct exit codes let scripts and agents tell the categories apart.
  pub fn exit_code(&self) -> u8 {
    match self {
      Self::OutputFormatFailure(_, _) | Self::InternalError(_) => 1,
      Self::JSONInputInvalid { .. }
      | Self::InvalidLine { .. }
      | Self::LineOutOfRange { .. }
      | Self::ReadStdin(_) => 2,
      Self::ObsidianNoActiveFile() | Self::ObsidianNoteNotFound(_) => 3,
      Self::AnchorNotFound() | Self::HeadingNotFound(_) => 4,
      Self::AnchorAmbiguous { .. }
      | Self::AnchorAmbiguousNoAllFlag { .. }
      | Self::MatchOutOfRange { .. } => 5,
      Self::ContentHashUnexpected(_) | Self::NoteLocked() => 6,
      Self::ContentIsEmpty() => 8,
      Self::ObsidianLaunch(_)
      | Self::ObsidianFailed { .. }
      | Self::ObsidianOutputUnexpected(_)
      | Self::ObsidianMissingVault() => 10,
      Self::FileReadFailure(_, _) | Self::FileWriteFailure(_) => 11,
    }
  }
}

impl From<std::io::Error> for ObiError {
  fn from(e: std::io::Error) -> ObiError {
    ObiError::InternalError(e.to_string())
  }
}
