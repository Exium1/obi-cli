use same_file::Handle;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use crate::core::note::note::Access;

pub struct NoteLock {
  file: File,
  path: PathBuf,
}

impl NoteLock {
  pub fn acquire(note: &Path, access: Access) -> io::Result<Self> {
    let mut path = note.as_os_str().to_owned();
    path.push(".lock");
    let path = PathBuf::from(path);

    loop {
      let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)?;

      match access {
        Access::Read => file.lock_shared()?,
        Access::Write => file.lock()?,
      }

      if is_current(&file, &path)? {
        return Ok(Self { file, path });
      }
      // Deleted or replaced while we were waiting, so try again.
    }
  }
}

fn is_current(file: &File, path: &Path) -> io::Result<bool> {
  let ours = Handle::from_file(file.try_clone()?)?;
  match Handle::from_path(path) {
    Ok(on_disk) => Ok(on_disk == ours),
    Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
    Err(e) => Err(e),
  }
}

impl Drop for NoteLock {
  fn drop(&mut self) {
    // Succeeds only if no other reader or writer holds the lock.
    if self.file.unlock().is_ok()
      && self.file.try_lock().is_ok()
      && matches!(is_current(&self.file, &self.path), Ok(true))
    {
      let _ = fs::remove_file(&self.path);
    }
    // Closing the file releases the lock.
  }
}
