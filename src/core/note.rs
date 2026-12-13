use std::{
  fs::{File, OpenOptions},
  io::{Read, Write},
  path::Path,
};

use atomic_write_file::AtomicWriteFile;
use log::debug;

use crate::{
  commands::models::args::NoteArgs,
  core::{content_pair::ContentPair, errors::ObiError, note_lock::NoteLock, note_path::NotePath},
  utils::formatting::new_line_type,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Access {
  Read,
  Write,
}

pub struct Note {
  path: NotePath,
  lock: NoteLock,
  access: Access,
  content: ContentPair,
  new_line_type: String,
}

impl Note {
  pub fn new(note_args: NoteArgs, access: Access) -> Result<Self, ObiError> {
    let note_path: NotePath = note_args.try_into()?; // Sanitize args into valid note path
    let path_absolute = note_path.absolute();
    let note_lock = NoteLock::acquire(path_absolute, access)?;
    let content_pair = read_and_hash(path_absolute)?;
    let new_line_type = new_line_type(content_pair.text());

    Ok(Note {
      path: note_path,
      lock: note_lock,
      access: access,
      content: content_pair,
      new_line_type: new_line_type,
    })
  }

  pub fn read(&self) -> Result<String, ObiError> {
    fs_read(self.path.absolute())
  }

  pub fn write(&mut self, content: &String) -> Result<(), ObiError> {
    if self.access != Access::Write {
      return Err(ObiError::ObsidianNoActiveFile()); // TODO: update error
    }

    fs_write(self.path.absolute(), content)?;

    let new_text = self.read()?;
    self.content = ContentPair::new(new_text);

    Ok(())
  }

  fn unlock() {}

  /// Getters
  pub fn path(&self) -> &NotePath {
    &self.path
  }

  pub fn lock(&self) -> &NoteLock {
    &self.lock
  }

  pub fn content(&self) -> &ContentPair {
    &self.content
  }

  pub fn new_line_type(&self) -> &String {
    &self.new_line_type
  }
}

fn lock_note(path: &Path, access: Access) -> Result<File, ObiError> {
  let mut lock_path = path.as_os_str().to_owned();
  lock_path.push(".lock");

  let lock_file = OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .truncate(false)
    .open(lock_path)
    .map_err(|e| {
      ObiError::FileReadFailure(path.display().to_string(), e.to_string()) // TODO: update
    })?;

  match access {
    Access::Read => lock_file.lock_shared()?,
    Access::Write => lock_file.lock()?,
  }

  Ok(lock_file)
}

fn fs_read(path: &Path) -> Result<String, ObiError> {
  let mut file = OpenOptions::new().read(true).open(path).map_err(|e| {
    ObiError::FileReadFailure(path.display().to_string(), e.to_string()) // TODO: update
  })?;
  let mut content = String::new();

  if let Err(e) = file.read_to_string(&mut content) {
    return Err(ObiError::FileReadFailure(
      "update".to_string(), // TODO: update
      e.to_string(),
    ));
  }

  Ok(content)
}

fn fs_write(path: &Path, content: &String) -> Result<(), ObiError> {
  let mut file = AtomicWriteFile::options().open(path)?;

  if let Err(_) = file.write(content.as_bytes()) {
    return Err(ObiError::FileWriteFailure(
      "update".to_string(), // TODO: update
    ));
  }

  file.commit()?;

  Ok(())
}

fn read_and_hash(file: &Path) -> Result<ContentPair, ObiError> {
  let file_text = fs_read(file)?;
  let content = ContentPair::new(file_text);

  Ok(content)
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
