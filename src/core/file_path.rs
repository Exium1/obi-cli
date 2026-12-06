use std::path::PathBuf;

use crate::core::{errors::ObiError, obsidian};

pub struct FilePath {
  pub relative: String,
  pub absolute: PathBuf,
}

impl FilePath {
  pub fn new(path: Option<&String>, name: Option<&String>) -> Result<Self, ObiError> {
    let vault_meta = obsidian::vault()?;
    let relative = match path {
      Some(p) => p,
      None => &obsidian::file(None, name)?.path, // Default to active file if needed
    };
    let absolute = vault_meta.path.join(&relative);

    Ok(Self {
      relative: relative.clone(),
      absolute,
    })
  }
}
