use std::io::{self, IsTerminal};

use crate::{
  cli::Runnable,
  commands::models::hash::HashCommand,
  core::{errors::ObiError, note_path::NotePath},
  utils::file::read_and_hash,
};

impl Runnable for HashCommand {
  fn run(self) -> Result<(), ObiError> {
    // Get file paths
    let NotePath {
      name: _,
      relative: _,
      absolute: path_absolute,
    } = self.note.try_into()?;

    let (_, hash) = read_and_hash(&path_absolute)?;

    print!("{0}", hash);

    if io::stdout().is_terminal() {
      println!(); // Adds a newline only in an interactive terminal
    }

    Ok(())
  }
}
