# The quizmd command

`quizmd` reads quizzes written as text (`name.quiz.md`) and the question
files they include (`name.question.md`), checks them, formats them and
writes them in other formats.

This page is the reference for the command: its subcommands, flags, exit
statuses and output, the root directory, the project file `quizmd.toml`
and variables. For the quiz syntax see the [guide](guide.md); for what each
export format holds see [exporting](exporting.md); for styles and templates
see [styling](styling.md); for every code a diagnostic can carry see
[diagnostics](diagnostics.md). The format itself is defined in the
[specification](spec/quizmd-2.0.md).

- [Synopsis](#synopsis)
- [Exit status](#exit-status)
- [Where output goes](#where-output-goes)
- [Diagnostics and `--message-format`](#diagnostics-and---message-format)
- [The root directory](#the-root-directory)
- [Options shared by `check` and `export`](#options-shared-by-check-and-export)
- [`quizmd check`](#quizmd-check)
- [`quizmd export`](#quizmd-export)
- [`quizmd fmt`](#quizmd-fmt)
- [`quizmd migrate`](#quizmd-migrate)
- [`quizmd schema`](#quizmd-schema)
- [`quizmd template`](#quizmd-template)
- [The project file](#the-project-file)
- [Variables](#variables)
- [Files in the 1.x syntax: `--syntax 1`](#files-in-the-1x-syntax---syntax-1)
- [Recipes](#recipes)

## Synopsis

```
quizmd check    [OPTIONS] <FILE>...
quizmd export   [OPTIONS] --to <FORMAT> <QUIZ>
quizmd fmt      [--write | --check] <FILE>...
quizmd migrate  [--write] <FILE>...
quizmd schema
quizmd template --to <FORMAT> [--style <STYLE>]
quizmd help     [COMMAND]
```

| Command | Does |
|---|---|
| `check` | Checks that quizzes and question files are valid. |
| `export` | Writes one quiz in another format. |
| `fmt` | Rewrites files in the canonical layout. |
| `migrate` | Rewrites 1.x files in the 2.0 syntax. |
| `schema` | Prints the JSON Schema of what `export --to json` writes. |
| `template` | Prints a built-in template or stylesheet. |
| `lsp` | Runs the language server, for an editor. |
| `skill` | Prints instructions for an AI agent that writes quizzes. |
| `help` | Prints help for `quizmd` or for one command. |

`quizmd --help`, `quizmd -h`, `quizmd <COMMAND> --help` and
`quizmd --version` (`-V`) print to standard output and exit with 0. `-h`
prints a one-line summary of each flag; `--help` prints the full text.

## Exit status

| Status | Meaning |
|---|---|
| 0 | All is well. Warnings do not change this. |
| 1 | A file has errors: a diagnostic of severity `error` was printed. Also: `fmt --check` found a file that is not formatted. |
| 2 | `quizmd` could not run as asked: a flag or value it does not know, a file it cannot read or write, a project file it cannot use. |

Things to know about status 2:

- The message is one line on standard error that starts with `quizmd: `
  (or, for a mistake in the flags, the usage text). It is never JSON,
  whatever `--message-format` says.
- It ends the run. With several files, those after the failing one are
  not looked at:

  ```
  $ quizmd check course/missing.quiz.md course/week1.quiz.md
  quizmd: course/missing.quiz.md: No such file or directory (os error 2)
  ```

- A file that is not UTF-8, and a directory given in place of a file, are
  status 2 as well.

With several files, `check`, `fmt` and `migrate` go on past a file that has
errors (status 1) and report every file.

## Where output goes

| Command | Standard output | Standard error |
|---|---|---|
| `check` | Diagnostics, but only with `--message-format json`. | Diagnostics (human format), the `ok` line of each valid file, and a note for each `Include:` pattern saying which files it matched. |
| `export` | The exported quiz, when `-o` is absent or is `-`. | Every diagnostic, in either message format. |
| `fmt` | The formatted file, without `--write` and `--check`. | Diagnostics, `FILE: formatted`, `FILE: not formatted`. |
| `migrate` | The migrated file, without `--write`. | Diagnostics, `FILE: migrated`, `FILE: already in the 2.0 syntax, left as it is`. |
| `schema` | The schema. | |
| `template` | The template. | |

A valid file is reported by `check` as:

```
course/week1.quiz.md: ok (12 items, 20 points)
```

`fmt` and `migrate` given several files without `--write` print them one
after another with nothing between them.

## Diagnostics and `--message-format`

A diagnostic is one problem in one file. In the default format,
`--message-format human`, it is one line:

```
FILE:LINE: SEVERITY[CODE]: MESSAGE
```

```
course/week1.quiz.md:3: error[correct-count]: a multiple choice question has exactly one choice marked *; this one has 0 (use [x] and [ ] for several)
course/week1.quiz.md:7: error[no-response]: this question has no answer: add choices, an answer line (Answer:, =, Essay:, Upload:, ...) or [[blanks]]
```

`:LINE` is left out when the problem has no line. A few messages (a
regular expression that does not parse, in a 1.x file) run over several
lines.

With `--message-format json` each diagnostic is one JSON object on its own
line:

```json
{"code":"correct-count","severity":"error","file":"course/week1.quiz.md","line":3,"message":"a multiple choice question has exactly one choice marked *; this one has 0 (use [x] and [ ] for several)"}
```

| Field | Type | Holds |
|---|---|---|
| `code` | string | The diagnostic's code; see [diagnostics](diagnostics.md). |
| `severity` | string | `"error"` or `"warning"`. |
| `file` | string | The file the problem is in. The file named on the command line is spelled as it was typed; an included question file is named by its path from the root directory. |
| `line` | number | The line, counted from 1; `0` when the problem has no line. |
| `message` | string | What is wrong, and usually what to write instead. |

`check` prints these objects on standard output; `export` prints them on
standard error, because its standard output may be the exported quiz. The
`ok` lines, the `Include:` notes and status-2 messages stay plain text on
standard error in both formats.

`fmt` and `migrate` have no `--message-format`; their diagnostics are
always in the human format.

All the errors of a file are reported in one run. A file is first parsed,
and the parser goes on after an error. A file that parses is then compiled
(its text rendered, its links resolved, its formulas evaluated), and every
error found there is reported too. A file with parse errors is not
compiled, so fixing the first batch can reveal a second.

## The root directory

The root directory is what a path that starts with `/` is relative to, in
an `Include:` line, a link or an image. No file outside it is read.

| Case | The root is |
|---|---|
| `-C DIR` (`--root DIR`) is given | `DIR`. |
| otherwise | The nearest directory, from the file's own directory upward, that holds a `quizmd.toml`. |
| no `quizmd.toml` is found | The file's own directory. |

The `quizmd.toml` of the root is the [project file](#the-project-file).
With `-C DIR`, the project file is `DIR/quizmd.toml` if there is one, and
no project file is used otherwise: one in a directory above `DIR` is not
applied.

The file given must be under the root:

```
$ quizmd check -C course/bank course/week1/quiz.quiz.md
quizmd: course/week1/quiz.quiz.md is not under the root directory /srv/course/bank
```

`fmt`, `migrate`, `schema` and `template` do not look for a root and do
not read the project file.

## Options shared by `check` and `export`

| Flag | Value | Does |
|---|---|---|
| `-C`, `--root` | `DIR` | Names the [root directory](#the-root-directory). |
| `--var` | `NAME=VALUE` | Gives a value for `{{ NAME }}` in front matter; may be repeated. See [Variables](#variables). |
| `--course-id` | `ID` | The Canvas course ID, used to write `page:slug` links. Overrides `course_id` in the project file. |
| `--file` | `NAME=URL` | The address of a `file:NAME` link or image; may be repeated. Overrides the same name in `[canvas.files]`. |
| `--syntax` | `1` or `2` | The syntax of the files. Default `2`. See [`--syntax 1`](#files-in-the-1x-syntax---syntax-1). |
| `--message-format` | `human` or `json` | How diagnostics are printed. Default `human`. |

`--var`, `--file` and `--field` split their value at the first `=`. A
value with no `=` is refused with status 2:

```
quizmd: --var takes NAME=VALUE, not "due"
```

## `quizmd check`

```
quizmd check [OPTIONS] <FILE>...
```

Checks each file: a quiz (`name.quiz.md`) or a question file
(`name.question.md`). A file whose name ends in `.question.md` is read as a
question file; any other is read as a quiz.

It takes the [shared options](#options-shared-by-check-and-export) and no
others.

For each file `check` prints its diagnostics, or the `ok` line if it has no
errors. A file with warnings only still gets its `ok` line, and the status
is 0. There is no flag that turns warnings into errors.

A quiz is checked together with the files it includes. Their diagnostics
are printed after the quiz's own, under the included file's path from the
root. Some checks apply only then: a question file checked on its own is
not told that it holds a `Canvas id:` line, for instance, but a quiz that
includes it is.

A link or image written `file:NAME` needs an address, from
`[canvas.files]` or `--file`; without one the check fails with `link`. A
link or image that is a path is not checked against the files on disk.

## `quizmd export`

```
quizmd export [OPTIONS] --to <FORMAT> <QUIZ>
```

Writes one quiz in another format. `--to` is required.

| `--to` | Writes | Output |
|---|---|---|
| `qti-1.2` | QTI 1.2, a zip | `-o` is required |
| `qti-2.1` | IMS QTI 2.1, a zip | `-o` is required |
| `canvas-yaml` | the quiz as the Canvas New Quizzes API describes it | standard output, or `-o` |
| `json` | the quiz as parsed (see [`schema`](#quizmd-schema)); unstable in 2.0 | standard output, or `-o` |
| `html` | a page for preview and print | standard output, or `-o` |
| `typst` | a paper exam, as Typst source | standard output, or `-o` |
| `latex` | a paper exam, as LaTeX source | standard output, or `-o` |

What each format holds is described in [exporting](exporting.md).

| Flag | Value | Does |
|---|---|---|
| `--to` | `FORMAT` | The format to write. Required. |
| `-o`, `--output` | `FILE` | The file to write. `-o -` is standard output, for the zip formats too. |
| `--strict` | | Fails, writing nothing, if anything has to be left out or approximated. |
| `--base-url` | `URL` | With `qti-1.2` and `qti-2.1`: makes relative links absolute under this address. Overrides `base_url` in the project file. With any other format the flag is refused (status 2). |

`export` also takes the [shared options](#options-shared-by-check-and-export).

The quiz is checked first, as `check` does. If it has errors they are
printed, nothing is written and the status is 1.

**What a format cannot hold** is not an error. The rest is written, each
thing left out or approximated is printed as a warning, and the status is
0:

```
$ quizmd export course/week1.quiz.md --to qti-2.1 -o week1.zip
course/week1.quiz.md: warning[upload-limit-dropped]: item 3: file types are not restricted in QTI (Canvas allows pdf)
course/week1.quiz.md: warning[unsupported-question-type]: item 6: left out a hot-spot question, which QTI 2.1 cannot hold
```

With `--strict` the same warnings are printed, followed by one error; no
file is written and the status is 1:

```
course/week1.quiz.md: error[strict]: 2 thing(s) cannot be written as qti-2.1; nothing was written (--strict)
```

The export warnings are listed in
[diagnostics](diagnostics.md#export-warnings).

**A structured quiz** (`name.quiz.yml` or `.yaml`, which is what
`--to canvas-yaml` writes) can be given in place of a text quiz, for
`qti-1.2`, `qti-2.1` and `canvas-yaml`. The other formats need a text quiz
in the 2.0 syntax and refuse anything else with status 2.

### Presentation options

These apply to `html`, `typst` and `latex` only. With any other format
they are refused with status 2. Each of them except `--solutions` and
`--seed` can also be set for a whole project under
[`[export]`](#the-project-file); the command line wins. They are described
in full in [styling](styling.md).

| Flag | Value | Does |
|---|---|---|
| `--solutions` | | Shows the answers, feedback and solutions. |
| `--style` | `plain`, `exam` or `compact` | The built-in style. Default `plain`. `plain` is a page to read; `exam` is a paper to sit, with the course, a line for a name and points at the right; `compact` puts as much on a page as reads well. |
| `--template` | `FILE` | A template of your own in place of the style's. The path is as typed, relative to the current directory. |
| `--css` | `FILE` | `html` only: a stylesheet added after the style's own. It replaces the project file's `css`, if there is one. |
| `--seed` | `N` | Shuffles what the quiz says is shuffled, the same way for the same number. `N` is also the paper's `version` field unless `--field version=...` is given. Without `--seed` everything is in the order written. |
| `--field` | `NAME=VALUE` | A field of the heading: `course`, `term`, `date`, `instructor`, `version`; may be repeated. A name is lower-case letters and hyphens. A template of your own may use any name. |

## `quizmd fmt`

```
quizmd fmt [--write | --check] <FILE>...
```

Rewrites files in the canonical layout: questions numbered and choices
lettered in order, keywords in their canonical spelling, aliases in their
canonical form. Text, comments and front matter are left as written.

| Flag | Does |
|---|---|
| (none) | Prints the formatted file on standard output. |
| `-w`, `--write` | Replaces each file with its formatted form and prints `FILE: formatted` for each file it changed. |
| `--check` | Changes nothing. Prints `FILE: not formatted` for each file that would change, and exits with 1 if there is one. |

`--write` and `--check` cannot be used together.

`fmt` reads a file line by line and does not check that its questions make
sense: only an error in the lines themselves (a marker it cannot read, an
unknown keyword, a comment that is never closed) stops it. Such a file is
reported, is not rewritten, and makes the status 1. Run `quizmd check` to
find everything else.

## `quizmd migrate`

```
quizmd migrate [--write] <FILE>...
```

Rewrites 1.x files (the text2qti syntax with extensions; see
[syntax-1](syntax-1.md)) in the 2.0 syntax. Comments, blank lines and the
layout of text are kept; YAML comments in front matter are not.

| Flag | Does |
|---|---|
| (none) | Prints the migrated file on standard output. |
| `-w`, `--write` | Replaces each file with its migrated form and prints `FILE: migrated`. |

A file that is already in the 2.0 syntax is left as it is, with a note on
standard error; without `--write` it is printed unchanged. A file that is
valid in neither syntax is reported with the code `syntax-1` and makes the
status 1.

The result is not formatted; run `quizmd fmt --write` on it afterwards if
you want the canonical layout.

## `quizmd schema`

```
quizmd schema
```

Prints the JSON Schema (draft-07) of the document that
`export --to json` writes. It takes no arguments.

## `quizmd template`

```
quizmd template --to <FORMAT> [--style <STYLE>]
```

Prints a built-in template or stylesheet, to start your own from. Save it,
change it, and name it with `export --template` (or `--css`), or in the
project file. The comments at the top of each template say what an
exported quiz gives it and what it must define. See [styling](styling.md).

| Flag | Value | Does |
|---|---|---|
| `--to` | `html`, `css`, `typst` or `latex` | What to print: the HTML page, its stylesheet, or the Typst or LaTeX template. Required. |
| `--style` | `plain`, `exam` or `compact` | The built-in style to print it in. Default `plain`. |

## `quizmd lsp`

Runs the language server on standard input and output until the editor
that started it says to stop. It takes no options and is not meant to be
run by hand. It reports what `check` reports, for the text in the editor
rather than the file on disk, and finds the root directory and the project
file as `check` does. [editors.md](editors.md) says what it offers and how
to set up an editor.

## `quizmd skill`

Prints a skill on standard output: a Markdown file that teaches an AI
coding agent the format and how to check, fix and export a quiz with this
command. It takes no options. [agents.md](agents.md) says where to save
it.

## The project file

`quizmd.toml` marks the [root directory](#the-root-directory) and holds
what the quizzes under it share. It is TOML. Every key is optional and an
empty file is valid.

```toml
quizmd = "2.0"

[vars]
due = "2026-12-10T23:59:00-07:00"

[canvas]
course_id = "1"
base_url = "https://canvas.example.edu"

[canvas.files]
diagram = "/courses/1/files/9/preview"

[export]
style = "exam"

[export.fields]
course = "Computing 101"
term = "Winter 2027"

[export.html]
css = "style/quiz.css"

[export.typst]
template = "style/exam.typ"

[export.latex]
template = "style/exam.tex"
```

| Key | Value | Meaning |
|---|---|---|
| `quizmd` | text, `"major.minor"` | The version of quizmd the project is written for. See below. |
| `[vars]` | each name: text, a number, `true`/`false` or a date | Values for `{{ name }}` in front matter. See [Variables](#variables). |
| `[canvas]` `course_id` | text or a number | The Canvas course of `page:slug` links. `--course-id` overrides it. |
| `[canvas]` `base_url` | text | With the QTI formats, the address relative links are made absolute under. `--base-url` overrides it. |
| `[canvas.files]` | each name: text | The address of each `file:NAME` link or image. `--file NAME=URL` overrides one name. |
| `[export]` `style` | `"plain"`, `"exam"` or `"compact"` | The built-in style of `html`, `typst` and `latex`. `--style` overrides it. |
| `[export.fields]` | each name: text, a number or `true`/`false` | Fields of the heading (`course`, `term`, `date`, `instructor`, `version`, or any name your own template uses). `--field NAME=VALUE` overrides one name. A name is lower-case letters and hyphens. |
| `[export.html]` `template` | a path from the root | A template in place of the style's. `--template` overrides it. |
| `[export.html]` `css` | a path from the root | A stylesheet added after the style's own. `--css` overrides it. |
| `[export.typst]` `template` | a path from the root | As for `html`. |
| `[export.latex]` `template` | a path from the root | As for `html`. |

`css` under `[export.typst]` or `[export.latex]` is refused: a stylesheet is for HTML.

A path in the project file is from the root, with or without a leading
`/`. A path on the command line is as typed.

**The version.** `quizmd = "2.0"` says which quizmd the project is written
for. A project written for a later minor version than the tool at hand, or
for another major version, is refused before any other key is read:

```
$ quizmd check course/week1.quiz.md
quizmd: /srv/course/quizmd.toml: the project is written for quizmd 2.1, and this is quizmd 2.0
```

The value is text; `quizmd = 2` is refused. `"2"` is read as `"2.0"`, and a
third number (`"2.0.5"`) is accepted and ignored.

**Errors.** A project file that cannot be used stops the run with status 2
and a `quizmd: PATH/quizmd.toml: ...` message, not a diagnostic. That
covers TOML that does not parse, an unknown key or table, a refused
version, and a value in `[vars]` or `[export.fields]` that is a list or a
table.

`[export]` is used only by `export --to html`, `typst` and `latex`. A
`style` that is not one of the three names and a field name that is not
lower-case letters and hyphens are refused by every command, as any other
wrong key is. A template or stylesheet that cannot be read is reported
when it is needed, by `export`, with status 2.

## Variables

`{{ name }}` in a front matter value is replaced by the value of `name`. A
name is letters, digits and `_`. Question text is never substituted.

A value comes from, in rising precedence:

1. `[vars]` in the project file,
2. `vars:` in the quiz's front matter,
3. `--var name=value` on the command line.

```
$ quizmd export course/week1.quiz.md --to json --var due=2026-12-17T23:59:00-07:00
```

A name with no value is the error `unknown-variable`, which lists the
names that are known. In YAML front matter a value that starts with `{{`
must be in quotes (`yaml-braces`).

## Files in the 1.x syntax: `--syntax 1`

`--syntax 1` makes `check` and `export` read files in the 1.x syntax
without migrating them. It is for projects in the middle of a migration;
`quizmd migrate` is the way out.

What differs under `--syntax 1`:

- Without `-C`, the root directory is the current directory and no project
  file is read. With `-C DIR`, `DIR/quizmd.toml` is read if there is one.
- A parse error is reported with the single code `syntax-1`, and only the
  first one in a file is reported.
- `export` writes `qti-1.2`, `qti-2.1` and `canvas-yaml` only. `json`,
  `html`, `typst` and `latex` need the 2.0 syntax and are refused with
  status 2.
- The `ok` line gives the number of items and no points.

A 1.x file read without the flag fails with errors that point at
`quizmd migrate`:

```
old.quiz.md:1: error[unknown-keyword]: unknown keyword Quiz title: (quiz settings belong in the front matter; quizmd migrate rewrites a 1.x file)
```

## Recipes

Check every quiz and question file in a directory tree, as a CI step.
`check` takes files, not directories, so `find` supplies them. The step
fails if any file has errors (`xargs` turns a status of 1 into 123):

```bash
find course \( -name '*.quiz.md' -o -name '*.question.md' \) -print0 | xargs -0 quizmd check
```

The same, keeping the diagnostics as JSON lines for another tool:

```bash
find course \( -name '*.quiz.md' -o -name '*.question.md' \) -print0 | xargs -0 quizmd check --message-format json > diagnostics.jsonl
```

Fail if any file is not in the canonical layout:

```bash
find course \( -name '*.quiz.md' -o -name '*.question.md' \) -print0 | xargs -0 quizmd fmt --check
```

Format one file in place:

```bash
quizmd fmt --write course/week1.quiz.md
```

Export one quiz to every format. The text formats:

```bash
for to in canvas-yaml json html typst latex; do quizmd export course/week1.quiz.md --to "$to" -o "out/week1.$to" || break; done
```

The zip formats:

```bash
for to in qti-1.2 qti-2.1; do quizmd export course/week1.quiz.md --to "$to" -o "out/week1.$to.zip" || break; done
```

Export for an LMS and fail if anything would be left out:

```bash
quizmd export course/week1.quiz.md --to qti-2.1 -o out/week1.zip --strict
```

Print an answer key in the exam style:

```bash
quizmd export course/week1.quiz.md --to html --style exam --solutions -o out/week1-key.html
```

Migrate a 1.x file in place, then format and check it:

```bash
quizmd migrate --write course/old.quiz.md
```

```bash
quizmd fmt --write course/old.quiz.md
```

```bash
quizmd check course/old.quiz.md
```
