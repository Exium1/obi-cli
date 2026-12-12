use std::{
  fs,
  io::{Read, stdin},
  path::Path,
};

use crate::{core::errors::ObiError, utils::formatting::hash_content};

pub fn read(path: &Path) -> Result<String, ObiError> {
  match fs::read_to_string(path) {
    Ok(output) => Ok(output),
    Err(e) => Err(ObiError::FileReadFailure(
      path.to_string_lossy().into_owned(),
      e.to_string(),
    )),
  }
}

/// Read from path and confirm the output matches expected_hash
/// throws ContentHashUnexpected if expected hash doesn't match actual hash
pub fn read_and_expect_hash(
  path: &Path,
  expected_hash: Option<&String>,
) -> Result<(String, String), ObiError> {
  let file_content = read(path)?;
  let hash_old = hash_content(&file_content);

  if expected_hash.is_some() && expected_hash != Some(&hash_old) {
    return Err(ObiError::ContentHashUnexpected(hash_old));
  }

  Ok((file_content, hash_old))
}

/// Read from path and return both content & hash
pub fn read_and_hash(path: &Path) -> Result<(String, String), ObiError> {
  let file_content = read(path)?;
  let hash = hash_content(&file_content);

  Ok((file_content, hash))
}

pub fn write(path: &Path, content: &String) -> Result<(), ObiError> {
  if fs::write(path, content).is_err() {
    return Err(ObiError::FileWriteFailure(
      path.to_string_lossy().into_owned(),
    ));
  }

  Ok(())
}

/// Write the `content` to `path` and make sure the resulting file content matches `content_hash`
pub fn write_and_verify_hash(
  path: &Path,
  content: &String,
  content_hash: &String,
) -> Result<(), ObiError> {
  write(path, content)?;

  let verify_write = read(path)?;
  if content_hash != &hash_content(&verify_write) {
    return Err(ObiError::ContentHashUnexpected(content_hash.clone()));
  }

  Ok(())
}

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
