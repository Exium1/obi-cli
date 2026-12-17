use crate::{
  cli::Runnable,
  commands::models::{args::OpenType, replace::ReplaceCommand},
  core::{
    errors::ObiError,
    note::note::{Access, Note},
    obsidian,
    output::{Format, SuccessWriteOutput},
  },
  utils::formatting::{diff_string, hash_content},
};

impl Runnable for ReplaceCommand {
  fn run(self) -> Result<(), ObiError> {
    let (old, new) = self.text.resolve_input(self.safety.allow_empty)?;
    let mut note = Note::new(self.note, Access::Write)?;

    note.expect_hash(self.safety.expected_hash.as_ref())?;

    let text_old = note.content().text();
    let text_new = replace_matches(
      &text_old,
      &old,
      &new,
      self.matching.occurrence,
      self.matching.all,
    )?;

    let text_dry;
    let text_old = if self.safety.dry_run {
      text_old
    } else {
      text_dry = text_old.clone();

      note.content_editor().write(text_new)?;

      &text_dry
    };

    let text_new = note.content().text();

    // Create diff only if it will be displayed.
    if self.output.format.is_some() || self.safety.dry_run {
      let diff_output = diff_string(&text_old, &text_new);

      let hash_output = if self.safety.dry_run {
        &hash_content(&text_new)
      } else {
        note.content().hash()
      };

      if let Some(f) = self.output.format {
        let write_output = SuccessWriteOutput::new(
          "ok".to_string(),
          note.path().relative(),
          hash_output,
          "replace".to_string(),
          self.safety.dry_run,
          diff_output,
        );

        if let Some(output_formatted) = write_output.format_to(&f) {
          println!("{:}", output_formatted);
        } else {
          return Err(ObiError::OutputFormatFailure(
            format!("{:?}", f),
            format!("{:?}", write_output),
          ));
        }
      } else if self.safety.dry_run {
        println!("{}", diff_output);
      }
    }

    // Open in tab or newtab if applicable
    if let Some(open_type) = self.output.open {
      obsidian::open(open_type.eq(&OpenType::New), note.path().relative())?;
    }

    Ok(())
  }
}

fn replace_matches(
  original: &String,
  old: &String,
  new: &String,
  occurrence: Option<u16>,
  all: bool,
) -> Result<String, ObiError> {
  let mut result = original.to_string();
  let count = result.matches(old).count() as u16;
  let anchor_ambiguous_error = ObiError::AnchorAmbiguous {
    anchor: old.into(),
    count: count,
  };
  let anchor_missing_error = ObiError::AnchorNotFound();

  if let Some(n) = occurrence {
    if let Some(nth) = n.checked_sub(1) {
      if let Some((idx, matched)) = result.match_indices(old).nth(nth as usize) {
        result.replace_range(idx..idx + matched.len(), new);
      } else {
        return Err(anchor_missing_error);
      }
    } else {
      return Err(anchor_ambiguous_error);
    }
  } else if all {
    result = result.replace(old, new);
  } else {
    let count = result.matches(old).count();

    if count > 1 {
      return Err(anchor_ambiguous_error);
    } else if count == 0 {
      return Err(anchor_missing_error);
    }

    result = result.replacen(old, new, 1);
  }

  Ok(result)
}
