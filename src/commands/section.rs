use crate::{
  cli::Runnable,
  commands::models::section::{SectionCommand, SectionMode, SectionSubCommands},
  errors::ObiError,
};

impl SectionCommand {
  fn mode(self) -> SectionMode {
    match self.mode {
      SectionSubCommands::Append(_) => SectionMode::Append,
      SectionSubCommands::Prepend(_) => SectionMode::Prepend,
      SectionSubCommands::Replace(_) => SectionMode::Replace,
    }
  }
}

impl Runnable for SectionCommand {
  fn run(self) -> Result<(), ObiError> {
    let mode = self.mode();

    println!("Running section command in mode: {:?}", mode);
    Ok(())
  }
}
