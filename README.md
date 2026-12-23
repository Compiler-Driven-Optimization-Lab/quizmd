# quiztext

Write a quiz as plain text, get a QTI package.

`quiztext` reads quizzes written as `name.quiz.md` in the plain-text format
of [text2qti](https://github.com/gpoore/text2qti), with extensions (fill in
multiple blanks, formula, matching, categorization and ordering questions,
question files, per-question settings), and writes them as:

- **QTI 1.2** in the form Canvas exports New Quizzes in, which Canvas imports
  back as a New Quiz; or
- **IMS QTI 2.1**, for other assessment systems.

It is a Rust port of the quiz compiler and QTI exporters of `canvas-sync`
(Go), and produces the same bytes for the same quiz. It has two crates:

| Crate | What |
|---|---|
| `crates/quiztext` | the library: parser, quiz model, QTI 1.2 and 2.1 writers |
| `crates/quiztext-cli` | the `quiztext` command |

```text
---
title: Caches
---
Quiz description: Answer every question.

1.  Which level is closest to the core?
*a) L1
b)  DRAM

2.  AMAT in ns?
=   6 +- 0.5

3.  Lines are [[64]] bytes and the policy is [[select: *LRU | FIFO]].
```

[docs/format.md](docs/format.md) describes the format, and
[docs/differences.md](docs/differences.md) how quiztext differs from the Go
reference and what of it was not ported.

## The command

```sh
cargo build --release          # target/release/quiztext

quiztext qti caches.quiz.md -o caches.zip                     # QTI 1.2, for Canvas
quiztext qti --qti-version 2.1 caches.quiz.md -o caches.zip   # IMS QTI 2.1
quiztext build caches.quiz.md                                 # the structured quiz, as YAML
quiztext check quizzes/*.quiz.md bank/*.question.md           # validate
```

`qti` also takes a structured quiz (`name.quiz.yml`, what `build` prints).
Options, given after the subcommand:

| Option | Meaning |
|---|---|
| `-C`, `--root DIR` | the directory `Include:` paths and `/` links are relative to (default `.`) |
| `--base-url URL` | (`qti`) make relative links and images absolute under this address |
| `--course-id ID` | the Canvas course, for `page:slug` links |
| `--file NAME=URL` | a file alias for `file:NAME` links and images; repeatable |
| `--var NAME=VALUE` | a value for `{{ .Vars.NAME }}` in front matter; repeatable |
| `--strict` | (`qti`) fail, writing nothing, if a question has to be left out |

A mistake in a quiz is an error with its file and line, and nothing is
written:

```text
error: caches.quiz.md: line 2: a multiple choice question needs at least two choices and exactly one marked correct with *
```

### What a QTI version cannot hold

Not every question fits every QTI version. That is **not an error**: the
package is written, and each thing left out or approximated is reported as
a warning on standard error, with the item it concerns:

```text
warning: quiz.yml: item 3: left out a hot-spot question, which QTI 2.1 cannot hold
```

The command still exits 0. With `--strict`, a question or bank entry left
out altogether makes the command fail and write nothing. In the library the
warnings are `Package::diagnostics`, each with a `Code`:

| Code | Meaning | The package |
|---|---|---|
| `UnsupportedQuestionType` | the question's type has no form in this version (a hot spot question, in either) | lacks the question |
| `BankEntryOmitted` | an item bank entry, whose questions the export cannot read | lacks the entry |
| `UploadLimitDropped` | a file upload's type or count limit | has the question, without the limit |
| `AnswerApproximated` | (2.1) a blank matched within an edit distance | matches it exactly, ignoring case |
| `RegexUnsupported` | (2.1) a regular expression XML Schema patterns cannot express | leaves the blank for a grader |
| `HtmlDropped` | an HTML element QTI cannot hold, such as an `<iframe>` | lacks the element |

`Package::omitted()` gives the first two kinds, the ones `--strict` refuses.

## The library

```rust
use quiztext::{compile, qti, MarkdownRenderer};

let src = "Quiz title: Caches\n\n1.  Which level is closest to the core?\n*a) L1\nb)  DRAM\n";
let quiz = compile(src, &MarkdownRenderer::new("."))?;          // a quiztext::model::File
let package = qti::export(&quiz, qti::Version::V2_1, &qti::Options::default())?;
for d in &package.diagnostics {
    eprintln!("warning: {d}");
}
package.zip(std::fs::File::create("caches.zip")?)?;
```

The stages are separate: `parse` gives the `Quiz` as written (questions,
answers, settings), `build` turns it into a `model::File` (the quiz as
Canvas's New Quizzes API describes it, which is also the YAML that `build`
prints), and `qti::export` writes that as a package.

Two traits keep Canvas out of the library:

- `Renderer` turns Markdown into HTML, fills templates in front matter and
  reads included files. `MarkdownRenderer` is the stock one.
- `LinkResolver` is what `MarkdownRenderer` asks about links that only a
  course can answer: `file:alias`, `page:slug`, `outcome:guid`, and links
  to files of the repository. Its default methods do what the reference
  does outside a course (`file:` and `outcome:` links are errors that say
  so, `page:` links point into an unnamed course, file links are left
  alone); `StaticLinks` answers from a course ID and a table of aliases.
  Implement it to upload files or look pages up.

A quiz's `outcomes:` are read and kept in `File::outcomes`; aligning them
is left to the caller.

## Tests

```sh
cargo test
scripts/compare-with-go.sh /path/to/canvas-sync    # byte-for-byte against the Go reference
```

The tests are the Go reference's, ported case for case
(`crates/quiztext/tests/` and the unit tests beside the code). The script
compiles every quiz of `tests/fixtures/` with both programs and compares
the structured quiz and every file of both QTI packages.
