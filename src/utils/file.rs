use std::{
  fs::OpenOptions,
  io::{Read, Write, stdin},
  path::Path,
};

use atomic_write_file::AtomicWriteFile;
use log::debug;

use crate::core::errors::ObiError;

pub fn read_stdin_content() -> Result<String, ObiError> {
  let mut buf = String::new();

  match stdin().read_to_string(&mut buf) {
    Ok(_) => (),
    Err(e) => return Err(ObiError::ReadStdin(e)),
  }

  // Drop a UTF-8 BOM if present (PowerShell and some Windows tools add one)
  if let Some(rest) = buf.strip_prefix('\u{feff}') {
    buf = rest.to_owned();
  }

  // Drop exactly one trailing line ending
  if buf.ends_with('\n') {
    buf.pop();
    if buf.ends_with('\r') {
      buf.pop();
    }
  }

  Ok(buf)
}

pub fn fs_read(path: &Path) -> Result<String, ObiError> {
  let mut file = OpenOptions::new().read(true).open(path).map_err(|e| {
    ObiError::FileReadFailure(path.display().to_string(), e.to_string()) // TODO: update
  })?;
  let mut content = String::new();

  debug!("file: {:?}", file);

  if let Err(e) = file.read_to_string(&mut content) {
    return Err(ObiError::FileReadFailure(
      "update".to_string(), // TODO: update
      e.to_string(),
    ));
  }

  Ok(content)
}

pub fn fs_write(path: &Path, content: &String) -> Result<(), ObiError> {
  let mut file = AtomicWriteFile::options().open(path)?;

  if let Err(_) = file.write(content.as_bytes()) {
    return Err(ObiError::FileWriteFailure(
      "update".to_string(), // TODO: update
    ));
  }

  file.commit()?;

  Ok(())
}
