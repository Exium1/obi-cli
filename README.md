# obi

An upgraded Obsidian CLI that gives you better read/write precision on your notes.

`obi` builds on Obsidian's native CLI. It lets you outline a note, read exactly the part you need (a heading's section or a line range), and change just one piece of it (a matched string or a section) without rewriting the whole file. Writes can be guarded with a content hash and previewed as a diff first, which makes `obi` a good fit for scripts and LLM agents that edit notes.

Anything `obi` doesn't handle itself is passed straight through to the Obsidian CLI, so you can use it as a drop-in replacement.

## Requirements

- The Obsidian CLI (`obsidian` on your `PATH`, or `obsidian.com` on Windows)
- Obsidian running with a vault open. `obi` asks it for the vault location and the active file.
- A recent [Rust toolchain](https://rustup.rs) (the crate uses Rust edition 2024) to build it

## Installation

```sh
cargo install --git https://github.com/Exium1/obi-cli
```

This installs the `obi` binary to `~/.cargo/bin`, so make sure that directory is on your `PATH`. To build from a local checkout instead:

```sh
git clone https://github.com/Exium1/obi-cli.git
cd obi-cli
cargo install --path .
```

Check that it works:

```sh
obi --version
```

## Quick start

```sh
# See the structure of a note, with line ranges
obi outline -n "Meeting notes"

# Read one section
obi read -n "Meeting notes" -H "## Action items"

# Add to the end of a section (preview first)
obi section append -n "Meeting notes" -H "## Action items" --content="- [ ] send recap" --dry-run
obi section append -n "Meeting notes" -H "## Action items" --content="- [ ] send recap"

# Change one string
obi replace -n "Meeting notes" --old="TBD" --new="Friday"
```

## Targeting a note

Every note command takes the same options. With neither, `obi` uses the file currently active in Obsidian.

| Option | Description |
| ------ | ----------- |
| `-n, --name <NAME>` | Name of the note, resolved by Obsidian |
| `-p, --path <PATH>` | Path of the note, relative to the vault root. Takes priority over `--name`. |

## Commands

### `obi outline`

List every heading in a note with its level, line range and occurrence number.

```text
obi outline [OPTIONS]
```

| Option | Description |
| ------ | ----------- |
| `--peek <N>` | Also show the `N` lines after each heading (default: 0) |
| `-f, --format <F>` | Structured output: `json`, `yaml` or `toml`. Includes the note's hash. |

```text
$ obi outline -n "Meeting notes"
# Meeting notes	(1) [L1-4]
## Action items	(1) [L5-9]
### Follow-ups	(1) [L10-13]
## Notes	(1) [L14-16]
## Notes	(2) [L17-20]
```

Each line is tab-separated: the heading, its occurrence (`(2)` is the second heading with that exact text) and its line range, which runs from the heading to just before the next heading of any level, so subsections are not included. Headings inside fenced code blocks are ignored.

### `obi read`

Read a note in full, or only part of it.

```text
obi read [OPTIONS]
```

| Option | Description |
| ------ | ----------- |
| `-H, --heading <H>` | Only this section, heading included (`# ` prefix required) |
| `-l, --line <N\|N-M>` | Only this line or inclusive range, 1-based (e.g. `14` or `2-7`) |
| `-N, --occurrence <N>` | Nth section when the heading appears more than once |
| `--no-subsections` | Stop the section at the next heading of any level |
| `-f, --format <F>` | Print hash, lines, range and content as `json`, `yaml` or `toml` |
| `--numbered` | Prefix each line with its line number |

`--heading` and `--line` are mutually exclusive, as are `--format` and `--numbered`.

By default a section runs from its heading to the next heading of the same or a higher level, so it includes its subsections. If a heading appears more than once, you must pick one with `--occurrence`.

```sh
# Whole note
obi read -n "Meeting notes"

# One section, including subsections
obi read -n "Meeting notes" -H "## Action items"

# Just the section's own lines, not its subsections
obi read -n "Meeting notes" -H "## Action items" --no-subsections

# Second "## Notes" section
obi read -n "Meeting notes" -H "## Notes" -N 2

# Lines 2 to 7, numbered
obi read -p Projects/plan.md -l 2-7 --numbered

# Structured output, including the note's hash
obi read -n "Meeting notes" -f json
```

### `obi section`

Change one section of a note, identified by its heading, leaving the rest untouched.

```text
obi section <append|prepend|replace> [OPTIONS] --heading <H> --content <TEXT|->
```

| Subcommand | Description |
| ---------- | ----------- |
| `append` | Add content to the end of the section |
| `prepend` | Add content to the beginning of the section |
| `replace` | Overwrite the section's content (the heading line is kept) |

| Option | Description |
| ------ | ----------- |
| `-H, --heading <H>` | Section's heading (`# ` prefix required) |
| `--content <TEXT\|->` | Content to write (`-` reads from stdin) |
| `--occurrence <N>` | Nth section when the heading appears more than once (1-indexed) |
| `--no-subsections` | Treat the section as ending at its first subheading |
| `--expected-hash <H>` | Abort unless the note's current hash is `H` |
| `--allow-empty` | Allow the new content to be empty (deleting) |
| `--dry-run` | Show a diff without writing to the note |
| `--context <N>` | Context lines in the diff (default: 3) |
| `--open [<T>]` | Open the note in Obsidian afterwards: `new` (new tab) or `current` (default) |
| `-f, --format <F>` | Print the result as `json`, `yaml` or `toml` |

Content is inserted as you give it, so include any blank lines you want around it.

```sh
# Add an item to the end of a section
obi section append -n "Todo" -H "## Today" --content="- [ ] review PR"

# Preview overwriting a section
obi section replace -n "Todo" -H "## Done" --content="Nothing yet" --dry-run

# Content from stdin, into the second "## Notes" section
cat notes.txt | obi section prepend -n "Log" -H "## Notes" --occurrence 2 --content -
```

### `obi replace`

Replace matched text in a note. The match is an exact string, not a pattern, and it must be unique unless you say otherwise.

```text
obi replace (--old <OLD|-> --new <NEW|-> | --json-input) [OPTIONS]
```

| Option | Description |
| ------ | ----------- |
| `--old <OLD\|->` | Text to be replaced (`-` reads from stdin) |
| `--new <NEW\|->` | Replacement text (`-` reads from stdin) |
| `--json-input` | Read `{"old": "...", "new": "..."}` from stdin |
| `--occurrence <N>` | Replace only the Nth occurrence of the old text |
| `--all` | Replace every occurrence of the old text |
| `--expected-hash <H>` | Abort unless the note's current hash is `H` |
| `--allow-empty` | Allow the new text to be empty (deleting) |
| `--dry-run` | Show a diff without writing to the note |
| `--context <N>` | Context lines in the diff (default: 3) |
| `--open [<T>]` | Open the note in Obsidian afterwards: `new` (new tab) or `current` (default) |
| `-f, --format <F>` | Print the result as `json`, `yaml` or `toml` |

If the old text matches more than once, `obi` stops with an error instead of guessing. Pass `--occurrence N` or `--all`.

```sh
# Simple replacement
obi replace -n "Todo" --old="- [ ] write docs" --new="- [x] write docs"

# Replace every match, previewing the diff first
obi replace -n "Todo" --old="draft" --new="final" --all --dry-run

# Pipe the new text in
echo "Updated text" | obi replace -n "Todo" --old="Old text" --new -

# Pass both strings as JSON (handy for multi-line text)
echo '{"old": "foo", "new": "bar"}' | obi replace -n "Todo" --json-input
```

### `obi hash`

Print the note's content hash (xxh3, 128-bit, as 32 hex characters).

```sh
obi hash -n "Meeting notes"
```

## Other Obsidian commands

Any command `obi` doesn't recognise is handed to the Obsidian CLI. GNU-style options are converted to Obsidian's `key=value` form on the way:

```sh
obi vault                        # runs: obsidian vault
obi file --path Projects/plan.md # runs: obsidian file path=Projects/plan.md
```

## Safe edits

Writes are designed to be safe to automate:

1. Get the note's hash with `obi hash`, or from `-f json` output of `read` or `outline`.
2. Pass it back with `--expected-hash` when you write. If the note changed in the meantime, `obi` aborts and tells you the current hash instead of overwriting.
3. Use `--dry-run` to see the diff before anything is written.
4. After each write, `obi` re-reads the file and checks it matches what it meant to write.
5. Empty content is refused unless you pass `--allow-empty`.

Write commands with `-f` print the new hash, so you can chain edits without re-reading.

## Structured output

With `-f json|yaml|toml`, commands print:

- **`read`**: `status`, `path`, `hash`, `content`, `lines` (`start` and `end`), `selected_lines`
- **`outline`**: `path`, `hash`, and `headings`, each with `heading`, `level`, `line_range`, `occurrence` and `peeked`
- **`replace` and `section`**: `status`, `path`, `hash`, `command`, `dry_run`, `diff`. On a dry run the hash is the note's current one, otherwise it is the hash after the write.

## Exit codes

Distinct codes let scripts and agents tell failures apart. Error messages go to stderr.

| Code | Meaning |
| ---- | ------- |
| 0 | Success |
| 1 | Could not format the output |
| 2 | Usage error (bad JSON input, bad or out-of-range `--line`, unreadable stdin) |
| 3 | No active file; use `--name` or `--path` |
| 4 | Heading or text not found |
| 5 | Ambiguous match, or `--occurrence` out of range |
| 6 | Hash mismatch |
| 8 | Content is empty |
| 10 | Obsidian CLI problem (not installed, not running, no vault open) |
| 11 | File read or write failure |

## Logging

| Flag | Effect |
| ---- | ------ |
| `-v`, `-vv`, ... | Increase logging verbosity |
| `-q`, `-qq`, ... | Decrease logging verbosity |

At `-vvv` and above you can see the exact commands `obi` sends to Obsidian.

## Tips

- Option values that start with `-` (like a Markdown list item, `- [ ] task`) must be written with `=`, e.g. `--content="- [ ] task"`, or piped in with `-`. With a space (`--content "- [ ] task"`) the argument parser mistakes the value for a flag and exits with code 2.
- Heading arguments must include the `#` characters and match the line exactly, e.g. `"## Action items"`.

## License

MIT. See [LICENSE](LICENSE).
