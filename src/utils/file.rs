use std::{fs, path::Path};

use xxhash_rust::xxh3::xxh3_128;

use crate::errors::ObiError;

pub fn hash_content(text: &String) -> String {
  let hash = xxh3_128(text.as_bytes());
  format!("{:032x}", hash)
}

pub fn read(path: &Path) -> Result<String, ObiError> {
  match fs::read_to_string(path) {
    Ok(output) => Ok(output),
    Err(_) => Err(ObiError::FileReadFailure(
      path.to_string_lossy().into_owned(),
    )),
  }
}

/// Read from path and confirm the output matches expected_hash
/// throws ContentHashUnexpected if expected hash doesn't match actual hash
pub fn read_and_expect_hash(
  path: &Path,
  expected_hash: Option<&String>,
) -> Result<String, ObiError> {
  let file_content = read(path)?;
  let hash = hash_content(&file_content);

  if expected_hash.is_some() && expected_hash != Some(&hash) {
    return Err(ObiError::ContentHashUnexpected(hash));
  }

  Ok(file_content)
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
