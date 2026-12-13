use std::{
  fs::OpenOptions,
  io::{Read, Write},
  path::Path,
};

use atomic_write_file::AtomicWriteFile;
use log::debug;

use crate::{
  commands::models::args::NoteArgs,
  core::{
    content_pair::ContentPair, errors::ObiError, note_lock::NoteLock, note_path::NotePath,
    note_section::NoteSection,
  },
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
  new_line: String,
}

impl Note {
  pub fn new(note_args: NoteArgs, access: Access) -> Result<Self, ObiError> {
    let note_path: NotePath = note_args.try_into()?; // Sanitize args into valid note path
    let path_absolute = note_path.absolute();
    let note_lock = NoteLock::acquire(path_absolute, access)?;
    let content_pair = read_and_hash(path_absolute)?;
    let new_line = new_line_type(content_pair.text());

    Ok(Note {
      path: note_path,
      lock: note_lock,
      access: access,
      content: content_pair,
      new_line: new_line,
    })
  }

  pub fn read(&self) -> Result<String, ObiError> {
    fs_read(self.path.absolute())
  }

  pub fn write(&mut self, content: &String) -> Result<&ContentPair, ObiError> {
    debug!("note.write()");

    if self.access != Access::Write {
      return Err(ObiError::ObsidianNoActiveFile()); // TODO: update error to say no write access
    }

    fs_write(self.path.absolute(), content)?;

    let new_text = self.read()?;
    self.content = ContentPair::new(new_text);

    Ok(&self.content)
  }

  pub fn try_write() {}

  /// Throws error if actual and expected hashes are different
  pub fn expect_hash(&self, hash_expected: Option<&String>) -> Result<(), ObiError> {
    if let Some(expected) = hash_expected {
      let actual = self.content().hash();
      if !expected.eq(actual) {
        return Err(ObiError::ContentHashUnexpected(actual.to_string()));
      }
    }

    Ok(())
  }

  // Returns sections from note
  pub fn sections(&self) -> Vec<NoteSection> {
    NoteSection::from(self.content().text())
  }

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

  pub fn new_line(&self) -> &String {
    &self.new_line
  }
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
