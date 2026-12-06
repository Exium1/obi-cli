# obi

An upgraded Obsidian CLI that gives you better read/write precision on your notes.

`obi` lets you read a note in full or just the part you need (by heading or line range), replace matched text, and append, prepend or overwrite a single section by heading, without rewriting the whole file. Writes can be guarded with a content hash and previewed with a dry run, which makes it a good fit for scripts and LLM agents.

## Installation

Requires a recent [Rust toolchain](https://rustup.rs).

```sh
cargo install --git https://github.com/Exium1/obi-cli
```

This installs the `obi` binary to `~/.cargo/bin`, so make sure that directory is on your `PATH`.

Or build from a local checkout:

```sh
git clone https://github.com/Exium1/obi-cli.git
cd obi-cli
cargo install --path .
```

Verify the install:

```sh
obi --version
```

## Usage

```text
Usage: obi [OPTIONS] <COMMAND>

Commands:
  read     Read a note in full, or by heading / line-range
  replace  Replace matched text in a note
  section  Update a section in a note by heading
  help     Print this message or the help of the given subcommand(s)

Other:
  -v, --verbose...  Increase logging verbosity
  -q, --quiet...    Decrease logging verbosity
  -h, --help        Print help
  -V, --version     Print version
```

### Targeting a note

Every command accepts the same pair of options to choose the note. If neither is given, `obi` uses the active file.

| Option | Description |
| ------ | ----------- |
| `-n, --name <NAME>` | Name of the note (default: active file) |
| `-p, --path <PATH>` | Path of the note (default: active file) |

### Output format

Commands can print the note's hash, lines, range and content in a structured format with `-f, --format <F>`, where `<F>` is `json`, `yaml` or `toml`.

### Verbosity

| Flag | Effect |
| ---- | ------ |
| `-v`, `-vv`, ... | Increase logging verbosity |
| `-q`, `-qq`, ... | Decrease logging verbosity |

## Commands

### `obi read`

Read a note in full, or only part of it.

```text
obi read [OPTIONS]
```

| Option | Description |
| ------ | ----------- |
| `-H, --heading <H>` | Only this section, heading included (`# ` prefix required) |
| `-l, --line <N\|N-M>` | Only this line or inclusive range, 1-based (e.g. `14` or `2-7`) |
| `--occurrence <N>` | Nth section when there is more than one matching heading |
| `-f, --format <F>` | Print hash, lines, range, content as `json`, `yaml` or `toml` |
| `--numbered` | Prefix each line with its line number |

`--heading` and `--line` are mutually exclusive.

```sh
# Whole note
obi read -n "Meeting notes"

# Just one section
obi read -n "Meeting notes" -H "## Action items"

# Lines 2 to 7, numbered
obi read -p Projects/plan.md -l 2-7 --numbered

# Structured output, including the note's hash
obi read -n "Meeting notes" -f json
```

### `obi replace`

Replace matched text in a note.

```text
obi replace [OPTIONS] --old <OLD|-> --new <NEW|->
```

| Option | Description |
| ------ | ----------- |
| `--old <OLD\|->` | Text to be replaced (`-` reads from stdin) |
| `--new <NEW\|->` | Replacement text (`-` reads from stdin) |
| `--json-input` | Read `{"old": "...", "new": "..."}` from stdin |
| `--occurrence <N>` | Replace only the Nth occurrence of the old text |
| `--all` | Replace all occurrences of the old text |
| `--expected-hash <H>` | Abort unless the note's current hash is `H` |
| `--allow-empty` | Allow the new content to be empty (deleting) |
| `--dry-run` | Show a diff without writing to the note |
| `--context <N>` | Context lines in the diff (default: 3) |
| `--open [<T>]` | Open the note after replacing: `new` or `current` (default: `current`) |
| `-f, --format <F>` | Print hash, lines, range, content as `json`, `yaml` or `toml` |

```sh
# Simple replacement
obi replace -n "Todo" --old "- [ ] write docs" --new "- [x] write docs"

# Preview the change first
obi replace -n "Todo" --old "draft" --new "final" --all --dry-run

# Pipe the new text in
echo "Updated text" | obi replace -n "Todo" --old "Old text" --new -

# Pass both strings as JSON
echo '{"old": "foo", "new": "bar"}' | obi replace -n "Todo" --json-input
```

### `obi section`

Update a section of a note, identified by its heading, leaving the rest of the note untouched.

```text
obi section <append|prepend|replace> [OPTIONS]
```

| Subcommand | Description |
| ---------- | ----------- |
| `append` | Add content to the end of the section |
| `prepend` | Add content to the beginning of the section |
| `replace` | Overwrite the existing section content |

Options (shown for `append`):

| Option | Description |
| ------ | ----------- |
| `--heading <H>` | Section's heading (`# ` prefix required) |
| `--content <TEXT\|->` | Content to write (`-` reads from stdin) |
| `--occurrence <N>` | Nth section when there is more than one matching heading (1-indexed) |
| `--expected-hash <H>` | Abort unless the note's current hash is `H` |
| `--allow-empty` | Allow the new content to be empty (deleting) |
| `--dry-run` | Show a diff without writing to the note |
| `--context <N>` | Context lines in the diff (default: 3) |
| `--open [<T>]` | Open the note after writing: `new` or `current` (default: `current`) |
| `-f, --format <F>` | Print hash, lines, range, content as `json`, `yaml` or `toml` |

```sh
# Add an item to the end of a section
obi section append -n "Todo" --heading "## Today" --content "- [ ] review PR"

# Preview overwriting a section
obi section replace -n "Todo" --heading "## Done" --content "Nothing yet" --dry-run

# Add content from stdin to the second "## Notes" section
cat notes.txt | obi section prepend -n "Log" --heading "## Notes" --occurrence 2 --content -
```

## Safe edits

Writes are designed to be safe to automate:

1. Read the note with `-f json` to get its hash.
2. Pass that hash back with `--expected-hash` when you write. If the note changed in the meantime, `obi` aborts instead of overwriting it.
3. Use `--dry-run` to see the diff before anything is written.
4. Empty replacement content is refused unless you pass `--allow-empty`.

## Contributing

Issues and pull requests are welcome. Please open an issue first to discuss larger changes.