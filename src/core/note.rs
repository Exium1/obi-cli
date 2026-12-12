use std::{
  fs::{File, OpenOptions},
  io::Read,
  path::Path,
};

use atomic_write_file::AtomicWriteFile;
use log::debug;

use crate::{
  commands::models::args::NoteArgs,
  core::{errors::ObiError, note_path::NotePath},
  utils::formatting::{hash_content, new_line_type},
};

pub struct Note {
  path: NotePath,
  file: AtomicWriteFile,
  hash: String,
  content: String,
  new_line_type: String,
}

impl Note {
  pub fn new(note_args: NoteArgs, read_only: bool) -> Result<Self, ObiError> {
    let note_path: NotePath = note_args.try_into()?; // Sanitize args into valid note path
    // let mut file = OpenOptions::new()
    //   .read(true)
    //   .write(!read_only)
    //   .open(&note_path.absolute)
    //   .map_err(|e| {
    //     ObiError::FileReadFailure(note_path.absolute.display().to_string(), e.to_string()) // TODO: update
    //   })?;

    let mut file = AtomicWriteFile::options()
      .read(read_only)
      .open(&note_path.absolute)
      .map_err(|e| {
        ObiError::FileReadFailure(note_path.absolute.display().to_string(), e.to_string()) // TODO: update
      })?;

    match read_only {
      true => lock_shared(&file)?,
      false => lock(&file)?,
    }

    let (content, hash) = read_and_hash(&mut file)?;
    let new_line_type = new_line_type(&content);

    Ok(Note {
      path: note_path,
      file: file,
      content: content,
      hash: hash,
      new_line_type: new_line_type,
    })
  }

  pub fn read(mut self) -> Result<String, ObiError> {
    read(&mut self.file)
  }

  pub fn write(self) {}

  fn lock(self) -> Result<(), ObiError> {
    lock(&self.file)
  }

  fn lock_shared(self) -> Result<(), ObiError> {
    lock_shared(&self.file)
  }

  fn unlock() {}

  /// Getters
  pub fn path(&self) -> &NotePath {
    &self.path
  }

  pub fn file(&self) -> &File {
    &self.file
  }

  pub fn hash(&self) -> &String {
    &self.hash
  }

  pub fn content(&self) -> &String {
    &self.content
  }

  pub fn new_line_type(&self) -> &String {
    &self.new_line_type
  }
}

fn read(file: &mut File) -> Result<String, ObiError> {
  let mut content = String::new();

  if let Err(e) = file.read_to_string(&mut content) {
    return Err(ObiError::FileReadFailure(
      "update".to_string(), // TODO: update
      e.to_string(),
    ));
  }

  Ok(content)
}

// fn write(file: &mut File, content: &String) -> Result<(), ObiError> {
//   let mut file = AtomicWriteFile::options().open("config.json")?;

//   if fs::write(path, content).is_err() {
//     return Err(ObiError::FileWriteFailure(
//       path.to_string_lossy().into_owned(),
//     ));
//   }

//   Ok(())
// }

fn read_and_hash(file: &mut File) -> Result<(String, String), ObiError> {
  let file_content = read(file)?;
  let hash = hash_content(&file_content);

  Ok((file_content, hash))
}

fn lock(file: &File) -> Result<(), ObiError> {
  if file.lock().is_err() {
    return Err(ObiError::NoteLocked()); // TODO: update
  }

  debug!("Locked file: {:?}", file);

  Ok(())
}

fn lock_shared(file: &File) -> Result<(), ObiError> {
  if file.lock_shared().is_err() {
    return Err(ObiError::NoteLocked()); // TODO: update
  }

  debug!("Locked (shared) file: {:?}", file);

  Ok(())
}
