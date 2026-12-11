use std::io::{self, IsTerminal};

use crate::{
  cli::Runnable,
  commands::models::hash::HashCommand,
  core::{errors::ObiError, file_path::FilePath},
  utils::file::read_and_hash,
};

impl Runnable for HashCommand {
  fn run(self) -> Result<(), ObiError> {
    // Get file paths
    let FilePath {
      relative: _,
      absolute: path_absolute,
    } = FilePath::new(self.note.path.as_ref(), self.note.name.as_ref())?;

    let (_, hash) = read_and_hash(&path_absolute)?;

    print!("{0}", hash);

    if io::stdout().is_terminal() {
      println!(); // Adds a newline only in an interactive terminal
    }

    Ok(())
  }
}
