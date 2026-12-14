use log::debug;
use std::{cell::OnceCell, iter::Once};

use crate::{
  commands::models::args::NoteArgs,
  core::{
    content::Content, errors::ObiError, note_lock::NoteLock, note_outline::NoteOutline,
    note_path::NotePath, note_section::NoteSection,
  },
  utils::{
    file::{fs_read, fs_write},
    formatting::new_line_type,
  },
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
  content: Content,
  new_line: String,
  outline: OnceCell<NoteOutline>, // Lazy loaded since it is some more compute
}

impl Note {
  pub fn new(note_args: NoteArgs, access: Access) -> Result<Self, ObiError> {
    let path: NotePath = note_args.try_into()?; // Sanitize args into valid note path
    let lock = NoteLock::acquire(path.absolute(), access)?;
    let content = Content::read(path.absolute())?;
    let new_line = new_line_type(content.text());

    debug!("content: {:?}", content);

    Ok(Note {
      path,
      lock,
      access,
      content,
      new_line,
      outline: OnceCell::new(),
    })
  }

  pub fn read(&self) -> Result<String, ObiError> {
    fs_read(self.path.absolute())
  }

  pub fn write(&mut self, content: &String) -> Result<&Content, ObiError> {
    debug!("note.write()");

    if self.access != Access::Write {
      return Err(ObiError::ObsidianNoActiveFile()); // TODO: update error to say no write access
    }

    fs_write(self.path.absolute(), content)?;
    self.content = Content::read(self.path.absolute())?; // Fetch written content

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

  /// Getters
  pub fn path(&self) -> &NotePath {
    &self.path
  }

  pub fn lock(&self) -> &NoteLock {
    &self.lock
  }

  pub fn content(&self) -> &Content {
    &self.content
  }

  pub fn new_line(&self) -> &String {
    &self.new_line
  }

  // Returns sections from note
  pub fn outline(&self) -> &NoteOutline {
    let out = self.outline.get_or_init(|| self.content().into());

    // for sec in out.sections() {
    //   debug!("{:?}", sec);
    // }

    out
  }

  pub fn update_section(section: &NoteSection, text: String) {
    // Build new section
    // Call swap section
    // Return new section after write
  }

  // Update old section in file with new section
  fn swap_section(old: &NoteSection, new: &NoteSection) {
    // heading and occurrence must match
  }
}
