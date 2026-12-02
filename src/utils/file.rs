use std::{fs, path::Path};

use crate::errors::ObiError;

pub fn read(path: &Path) -> Result<String, ObiError> {
  match fs::read_to_string(&path) {
    Ok(output) => Ok(output),
    Err(_) => Err(ObiError::ObsidianMissingFile(
      path.to_string_lossy().into_owned(),
    )),
  }
}

pub fn write(path: &Path, content: &String) -> Result<(), ObiError> {
  if fs::write(&path, content).is_err() {
    return Err(ObiError::ObsidianMissingFile(
      path.to_string_lossy().into_owned(),
    ));
  }

  Ok(())
}
