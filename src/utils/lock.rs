use std::{
  fs::{File, OpenOptions},
  path::Path,
};

use crate::core::errors::ObiError;

pub fn read_lock(path: &Path) -> Result<File, ObiError> {
  let file = OpenOptions::new()
    .read(true)
    .open(path)
    .map_err(|e| ObiError::FileReadFailure(path.display().to_string(), e.to_string()))?;

  if file.lock_shared().is_err() {
    return Err(ObiError::NoteLocked());
  }

  Ok(file)
}
