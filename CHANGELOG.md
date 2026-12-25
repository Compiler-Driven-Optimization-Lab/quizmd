# Changelog

What each version of quizmd changed. A version that writes different bytes
for the same quiz than the one before it says so under "Output".

## 2.2.0

The first version published; 2.0.0 and 2.1.0 were not released.

- The licence is the WTFPL, version 2.

- The language server highlights (semantic tokens), folds questions and
  pools, goes from an `Include:` line to its file and question, renames a
  `Key:` across the project, and completes question files after
  `Include:`.
- `quizmd skill` prints a skill that teaches an AI agent the format and
  the check-and-fix loop. [docs/agents.md](docs/agents.md).

## 2.1.0

- `quizmd lsp`, a language server: diagnostics as you type, formatting,
  completion of keywords, front matter keys and blank modes, hover, an
  outline of questions, and a quick fix for a misspelt keyword.
- `editors/`: a VS Code extension with highlighting, and setups for Neovim
  and Helix. [docs/editors.md](docs/editors.md) has the rest.

## 2.0.0

The first release of the quizmd 2.0 format and of this tool.

### The format

- A new syntax, specified in [docs/spec/quizmd-2.0.md](docs/spec/quizmd-2.0.md):
  structure only at the left margin and in `[[blanks]]`, keyword lines in
  place of sigils, settings below the question they belong to, YAML or
  TOML front matter, and one error code for every mistake.
- Twelve question types, text regions, pools (`Pool:` ... `End pool:`),
  question files (`name.question.md`) included by path or by pattern,
  `Key:` to name a question for good, and `{{ variables }}` in front
  matter.
- A project file, `quizmd.toml`, that marks the root directory and holds
  what its quizzes share.
- The syntax before 2.0 is still read, with `--syntax 1`, and
  `quizmd migrate` rewrites it.

### The command

- `check` reports every mistake of a file in one run, in the text and in
  what the text compiles to, each with a file, a line and a stable code.
  `--message-format json` prints them for other programs.
- `export --to` writes `qti-1.2`, `qti-2.1`, `canvas-yaml`, `json`, `html`,
  `typst` and `latex`. What a format cannot hold is a warning; `--strict`
  makes it a failure.
- `html`, `typst` and `latex` come in three styles (`plain`, `exam`,
  `compact`), take heading fields, shuffle by `--seed`, and accept a
  template of your own; `quizmd template` prints the built-in ones.
- `fmt` rewrites a file in the canonical layout; `schema` prints the JSON
  Schema of the `json` export.

### Output

- For a quiz in the 1.x syntax, the QTI 1.2 and QTI 2.1 packages and the
  structured quiz are the same, byte for byte, as `canvas-sync` writes.
- For a quiz in the 2.0 syntax, QTI 2.1 differs from what `canvas-sync`
  would write in four places where that was wrong: a percent margin on a
  numerical answer, the score of a question whose blanks are all right,
  the width of a blank, and the identifiers of dropdown choices.
  [docs/differences.md](docs/differences.md) has the details.
- Formula questions generate their variants from a different seed than
  1.x did.

### Not yet

- No package has been imported into Canvas or another system as part of
  this project's tests.
- Pools are written to QTI 2.1 only.
- The JSON model and the Rust library may change within 2.x.
