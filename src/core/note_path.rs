use log::{debug, info};
use std::path::PathBuf;

use crate::{
  commands::models::args::NoteArgs,
  core::{errors::ObiError, obsidian},
};

/// Parsed and sanitized note path
#[derive(Debug)]
pub struct NotePath {
  /// Vault relative path to note
  pub relative: String,

  /// System absolute path to note
  pub absolute: PathBuf,
}

impl NotePath {
  /// Create a sanitized and safe note path
  pub fn new(
    note_name: Option<&String>,
    note_path: Option<&String>,
    vault_path: Option<&PathBuf>,
  ) -> Result<NotePath, ObiError> {
    let vault = match vault_path {
      Some(v) => PathBuf::from(v),
      None => obsidian::vault()?.path,
    };

    // Confirm vault path is an actual obsidian vault
    if vault.join(".obsidian/app.json").canonicalize().is_err() {
      return Err(ObiError::ObsidianNoteNotFound(format!(
        "vault path {:?} is not an obsidian vault",
        vault
      )));
      // TODO: update error for non vault path
    }

    let relative = match note_path {
      Some(p) => p,
      None => &obsidian::file(None, note_name)?.path, // Default to active file if needed
    };

    let absolute = match vault.join(&relative).canonicalize() {
      Ok(p) => p,
      Err(_) => {
        return Err(ObiError::ObsidianNoteNotFound(format!(
          "note doesn't exist at path {:?}",
          relative
        )));
      } // TODO: update error for note doesn't exist,
    };

    // Make sure given path is inside the vault (`.join` can overwrite PathBuf, `.canonicalize` can resolve symlinks)
    if !absolute.starts_with(&vault) {
      return Err(ObiError::ObsidianNoteNotFound(format!(
        "path {:?} is outside of the vault",
        absolute
      ))); // TODO: update error for path is absolute and outside of vault
    }

    // Confirm path isn't in .obsidian
    if let Ok(diff) = absolute.strip_prefix(&vault) {
      if diff.starts_with(".obsidian/") {
        return Err(ObiError::ObsidianNoteNotFound(format!(
          "path is inside \".obsidian\""
        ))); // TODO: update error for path is inside .obsidian
      }
    }

    // Make sure file is .md
    if absolute.extension().and_then(|e| e.to_str()) != Some("md") {
      return Err(ObiError::ObsidianNoteNotFound(format!("note is not .md"))); // TODO: update error for file is not .md
    }

    let note_name = match absolute.file_stem() {
      Some(s) => s.to_string_lossy().into_owned(),
      None => {
        return Err(ObiError::ObsidianNoteNotFound(format!(
          "file name of note could not be parsed"
        )));
      } // TODO: update error for no file name for note
    };

    debug!("vault_path: {:?}", vault);
    debug!("relative_path: {}", relative);
    debug!("absolute_path: {:?}", absolute);
    debug!("note_name: {:?}", note_name);

    Ok(Self {
      relative: relative.clone(),
      absolute,
    })
  }

  /// GETTERS
  pub fn relative(&self) -> &String {
    &self.relative
  }

  pub fn absolute(&self) -> &PathBuf {
    &self.absolute
  }
}

impl TryFrom<NoteArgs> for NotePath {
  type Error = ObiError;

  fn try_from(args: NoteArgs) -> Result<Self, Self::Error> {
    NotePath::new(args.name.as_ref(), args.path.as_ref(), args.vault.as_ref())
  }
}
