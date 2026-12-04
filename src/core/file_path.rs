use std::path::PathBuf;

use crate::{
  core::obsidian::{obsidian_file, obsidian_vault},
  errors::ObiError,
};

pub struct FilePath {
  pub relative: String,
  pub absolute: PathBuf,
}

impl FilePath {
  pub fn new(path: Option<&String>, name: Option<&String>) -> Result<Self, ObiError> {
    let vault_meta = obsidian_vault()?;
    let relative = match path {
      Some(p) => p,
      None => &obsidian_file(None, name)?.path, // Default to active file if needed
    };
    let absolute = vault_meta.path.join(&relative);

    Ok(Self {
      relative: relative.clone(),
      absolute,
    })
  }
}
