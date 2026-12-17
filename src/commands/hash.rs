use std::io::{self, IsTerminal};

use crate::{
  cli::Runnable,
  commands::models::hash::HashCommand,
  core::{
    errors::ObiError,
    note::note::{Access, Note},
  },
};

impl Runnable for HashCommand {
  fn run(self) -> Result<(), ObiError> {
    let note = Note::new(self.note, Access::Read)?;

    print!("{0}", note.content().hash());

    if io::stdout().is_terminal() {
      println!(); // Adds a newline only in an interactive terminal
    }

    Ok(())
  }
}
