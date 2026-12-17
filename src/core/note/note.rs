use log::debug;
use similar::TextDiff;

use crate::{
  commands::models::args::NoteArgs,
  core::{
    errors::ObiError,
    note::{
      note_content::{NoteContent, NoteContentEditor},
      note_lock::NoteLock,
      note_path::NotePath,
      note_section::NoteSectionEditor,
    },
  },
  utils::file::{fs_read, fs_write},
};

#[cfg(windows)]
pub const NEWLINE: &str = "\r\n";
#[cfg(not(windows))]
pub const NEWLINE: &str = "\n";

#[derive(Clone, Copy, PartialEq)]
pub enum Access {
  Read,
  Write,
}

pub struct Note {
  path: NotePath,
  lock: NoteLock,
  access: Access,
  content: NoteContent,
  hash: String,
}

impl Note {
  pub fn new(note_args: NoteArgs, access: Access) -> Result<Self, ObiError> {
    let path: NotePath = note_args.try_into()?; // Sanitize args into valid note path
    let lock = NoteLock::acquire(path.absolute(), access)?;
    let text = fs_read(path.absolute())?;
    let content = NoteContent::new(text);
    let hash = content.hash().clone();

    debug!("content: {:?}", content);

    Ok(Note {
      path,
      lock,
      access,
      content,
      hash,
    })
  }

  pub fn read(&self) -> Result<String, ObiError> {
    fs_read(self.path.absolute())
  }

  pub fn write(&mut self) -> Result<(), ObiError> {
    if self.access != Access::Write {
      return Err(ObiError::ObsidianNoActiveFile()); // TODO: update error to say no write access
    }

    fs_write(self.path.absolute(), self.content().text())?;

    let text = fs_read(self.path.absolute())?;
    self.content = NoteContent::new(text);
    self.hash = self.content.hash().clone();

    Ok(())
  }

  /// Throws error if actual and expected hashes are different
  pub fn expect_hash(&self, hash_expected: Option<&String>) -> Result<(), ObiError> {
    if let Some(hash) = hash_expected {
      if self.content().matches_hash(hash) {
        return Err(ObiError::ContentHashUnexpected(
          self.content().hash().to_string(),
        ));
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

  pub fn content(&self) -> &NoteContent {
    &self.content
  }

  pub fn hash(&self) -> &String {
    &self.hash
  }

  pub fn content_mut(&mut self) -> &mut NoteContent {
    &mut self.content
  }

  pub fn section_editor(
    &mut self,
    heading: &str,
    occurrence: u16,
  ) -> Option<NoteSectionEditor<'_>> {
    let section = self.content().outline().get(heading, occurrence)?;
    let index = self.content().outline().index(section)? as usize;
    let lines = *section.line_range();

    Some(NoteSectionEditor {
      note: self,
      lines: lines,
      index: index,
    })
  }

  pub fn content_editor(&mut self) -> NoteContentEditor<'_> {
    NoteContentEditor { note: self }
  }

  pub fn diff_string(&self) -> Result<String, ObiError> {
    let live = self.read()?;

    Ok(
      TextDiff::from_lines(live, self.content().text())
        .unified_diff()
        .context_radius(2) // Hides all unchanged lines
        .to_string(),
    )
  }
}
