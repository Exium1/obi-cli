use log::{debug, info};
use std::{
  io::{Write, stderr, stdout},
  path::PathBuf,
  process::{Command, Output},
};

use crate::core::errors::ObiError;

#[cfg(windows)]
const OBSIDIAN_BIN: &str = "obsidian.com";
#[cfg(not(windows))]
const OBSIDIAN_BIN: &str = "obsidian";

#[allow(dead_code)]
pub struct NoteMeta {
  pub path: String,
  pub name: String,
  pub extension: String,
  pub size: u64,
  pub created: u64,
  pub modified: u64,
}

#[allow(dead_code)]
pub struct VaultMeta {
  pub name: String,
  pub path: PathBuf,
  pub files: u64,
  pub folders: u64,
  pub size: u64,
}

/*
 * Converts clap's GNU style args into Obsidian CLI's bare args.
 * Ex: `--key=val` / `--key val` / `--flag` into `key=val` / `flag`
 */
fn convert_args(args: Vec<String>) -> Vec<String> {
  debug!("to_obsidian_args: {:?}", args);

  let mut out = Vec::new();
  let mut iter = args.iter().peekable();

  while let Some(arg) = iter.next() {
    if let Some(stripped) = arg.strip_prefix("--") {
      if stripped.contains('=') {
        // --key=value -> key=value
        out.push(stripped.to_string())
      } else if let Some(next) = iter.peek() {
        // --key value -> key=value
        if !next.starts_with('-') {
          out.push(format!("{}={}", stripped, iter.next().unwrap()))
        } else {
          // --flag -> flag
          out.push(stripped.to_string());
        }
      } else {
        // trailing --flag -> flag
        out.push(stripped.to_string());
      }
    } else {
      // subcommand name or positional arg
      out.push(arg.clone());
    }
  }

  debug!("formatted: {:?}", out);

  out
}

/// Runs the Obsidian CLI and always captures its output.
/// When `hide_output` is false, the captured output is also echoed to the terminal.
pub fn run(args: Vec<String>, show_output: bool) -> Result<Output, ObiError> {
  info!("> obsidian (show_output: {})", show_output);

  let output = match Command::new(OBSIDIAN_BIN).args(convert_args(args)).output() {
    Ok(output) => output,
    Err(e) => return Err(ObiError::ObsidianLaunch(e)),
  };

  if !output.status.success() {
    return Err(ObiError::ObsidianFailed {
      status: output.status,
      message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    });
  }

  if show_output {
    let _ = stdout().write_all(&output.stdout);
    let _ = stderr().write_all(&output.stderr);
  }

  Ok(output)
}

pub fn open(newtab: bool, path: &String) -> Result<(), ObiError> {
  let mut args = vec!["open".to_owned(), format!("path={path}")];

  if newtab {
    args.push(format!("newtab"));
  }

  run(args, false)?;

  Ok(())
}

pub fn file(path: Option<&String>, name: Option<&String>) -> Result<NoteMeta, ObiError> {
  let mut args = vec!["file".to_owned()];

  if let Some(path) = path {
    args.push(format!("path={path}"));
  }

  if let Some(name) = name {
    args.push(format!("file={name}"));
  }

  let output_raw = run(args, false)?;
  let output = &String::from_utf8_lossy(&output_raw.stdout);

  let mut path_parse = None;
  let mut name_parse = None;
  let mut extension = None;
  let mut size = None;
  let mut created = None;
  let mut modified = None;

  if output.starts_with("Error: No active file.") {
    return Err(ObiError::ObsidianNoActiveFile());
  }

  if output.starts_with("Error: File") {
    return Err(ObiError::ObsidianNoteNotFound(format!(
      "File wasn't found with name: \"{0}\" and/or path: \"{1}\"",
      name.unwrap_or(&"".to_string()),
      path.unwrap_or(&"".to_string())
    ))); // TODO update to say file with name / path not found
  }

  for line in output.lines() {
    let Some((key, val)) = line.trim().split_once(char::is_whitespace) else {
      continue;
    };
    let val = val.trim_start();

    match key {
      "path" => path_parse = Some(val.to_owned()),
      "name" => name_parse = Some(val.to_owned()),
      "extension" => extension = Some(val.to_owned()),
      "size" => size = val.parse().ok(),
      "created" => created = val.parse().ok(),
      "modified" => modified = val.parse().ok(),
      _ => {}
    }
  }

  let err = || ObiError::ObsidianOutputUnexpected("missing or invalid field".into());

  Ok(NoteMeta {
    path: path_parse.ok_or_else(err)?,
    name: name_parse.ok_or_else(err)?,
    extension: extension.ok_or_else(err)?,
    size: size.ok_or_else(err)?,
    created: created.ok_or_else(err)?,
    modified: modified.ok_or_else(err)?,
  })
}

pub fn vault() -> Result<VaultMeta, ObiError> {
  let args = vec!["vault".to_owned()];
  let output_raw = run(args, false)?;
  let output = &String::from_utf8_lossy(&output_raw.stdout);

  let mut name: Option<String> = None;
  let mut path: Option<PathBuf> = None;
  let mut files: Option<u64> = None;
  let mut folders: Option<u64> = None;
  let mut size: Option<u64> = None;

  if output.starts_with("The CLI is unable to find Obsidian.") {
    return Err(ObiError::ObsidianMissingVault());
  }

  for line in output.lines() {
    let Some((key, val)) = line.trim().split_once(char::is_whitespace) else {
      continue;
    };
    let val = val.trim_start();

    match key {
      "name" => name = Some(val.to_owned()),
      "path" => path = Some(PathBuf::from(val.to_owned())),
      "files" => files = val.parse().ok(),
      "folders" => folders = val.parse().ok(),
      "size" => size = val.parse().ok(),
      _ => {}
    }
  }

  let err = || ObiError::ObsidianOutputUnexpected("missing or invalid field".into());

  Ok(VaultMeta {
    name: name.ok_or_else(err)?,
    path: path.ok_or_else(err)?,
    files: files.ok_or_else(err)?,
    folders: folders.ok_or_else(err)?,
    size: size.ok_or_else(err)?,
  })
}
