# quizmd

Write a quiz as plain text; get a QTI package, a web page or a paper exam.

```text
---
title: Caches
---

1.  Which level is closest to the core?
*a) L1
Feedback: Right, L1 is per core.
b)  L2
c)  DRAM

2.  Lines are [[64 | sixty-four]] bytes and the policy is [[select: *LRU | FIFO]].
Points: 2

3.  AMAT in ns, for a 1 ns hit, 5% misses and a 100 ns penalty?
=   6 +- 0.5
Solution: 1 + 0.05 × 100 = 6.

4.  Explain write-back caching.
Essay:
Max words: 300
Grader notes: Look for the dirty bit and deferred writes.
```

A quiz is a file named `name.quiz.md`: optional front matter, then
numbered questions. What follows a question says what kind it is: lettered
choices, `[x]` boxes, an `=` number, `[[blanks]]` in the text, or a keyword
line such as `Essay:` or `Match:`. There are twelve question types, pools
that give each student some of a set of questions, question files to share
between quizzes, and variables.

- **[docs/spec/quizmd-2.0.md](docs/spec/quizmd-2.0.md)** is the format, in
  full. The files of [tests/conformance/](tests/conformance/) are its
  examples: `valid/types.quiz.md` has one question of every type.
- [examples/caches/](examples/caches/) is a small course: a quiz, a
  question file it draws a pool from, and a `quizmd.toml`.
- [docs/syntax-1.md](docs/syntax-1.md) is the syntax before 2.0, which
  `--syntax 1` still reads; `quizmd migrate` rewrites it.
- [docs/design/](docs/design/) is why 2.0 is as it is.

## The command

```sh
cargo build --release          # target/release/quizmd

quizmd check quizzes/*.quiz.md bank/*.question.md       # validate
quizmd export caches.quiz.md --to qti-1.2 -o caches.zip # for Canvas New Quizzes
quizmd export caches.quiz.md --to qti-2.1 -o caches.zip # IMS QTI 2.1
quizmd export caches.quiz.md --to html -o caches.html   # preview, print
quizmd export caches.quiz.md --to typst --solutions     # a paper exam, with its key
quizmd fmt --write caches.quiz.md                       # canonical layout
quizmd migrate --write old.quiz.md                      # 1.x to 2.0
```

| `--to` | What is written |
|---|---|
| `qti-1.2` | QTI 1.2 in the form Canvas exports New Quizzes in, a zip |
| `qti-2.1` | IMS QTI 2.1, a zip |
| `canvas-yaml` | the quiz as the Canvas New Quizzes API describes it |
| `json` | the quiz as parsed; `quizmd schema` prints its JSON Schema (unstable in 2.0) |
| `html` | one page, for preview and print |
| `typst`, `latex` | a paper exam; `--solutions` adds answers, feedback and solutions |

Options every command takes:

| Option | Meaning |
|---|---|
| `-C`, `--root DIR` | the root directory, which a path that starts with `/` is relative to |
| `--var NAME=VALUE` | a value for `{{ NAME }}` in front matter; repeatable |
| `--course-id ID`, `--file NAME=URL` | the Canvas course of `page:` links and the addresses of `file:` links |
| `--syntax 1` | read the 1.x syntax |
| `--message-format json` | print diagnostics as one JSON object per line |

A `quizmd.toml` marks the root of a set of quizzes and can hold the
variables and the Canvas values, so that no option is needed
([spec, section 13](docs/spec/quizmd-2.0.md#13-the-project-file)). Without
one, the root is the quiz's own directory.

### Diagnostics

Every mistake in a file is reported in one run, each with its line and a
stable code, and nothing is written while there is one:

```text
caches.quiz.md:5: error[choice-count]: a multiple choice question needs two or more choices
caches.quiz.md:10: error[unknown-keyword]: unknown keyword Feedbak: (did you mean Feedback:?)
```

The command exits with 0 when all is well, 1 when a quiz has errors and 2
when it could not run as asked.

### What a format cannot hold

Not every construct fits every format. That is **not an error**: the rest
is written, and each thing left out or approximated is a warning.

```text
caches.quiz.md: warning[pool-unsupported]: pool "Cache arithmetic": left out the pool and its 4 question(s): pools are not yet verified for Canvas QTI 1.2
```

`--strict` makes an omission a failure, with nothing written. The codes:

| Code | Meaning | What is written |
|---|---|---|
| `unsupported-question-type` | the type has no form in the format (a `canvas-item` hot spot, anywhere but Canvas) | lacks the question |
| `pool-unsupported` | a pool, in `qti-1.2` and `canvas-yaml` | lacks the pool and its questions |
| `bank-entry-omitted` | an item bank entry of a structured quiz | lacks the entry |
| `upload-limit-dropped` | a file upload's type or count limit | has the question, without the limit |
| `answer-approximated` | (2.1) a blank matched within an edit distance | matches it exactly, ignoring case |
| `regex-unsupported` | (2.1) a regular expression XML Schema patterns cannot express | leaves the blank for a grader |
| `html-dropped` | an HTML element QTI cannot hold, such as an `<iframe>` | lacks the element |

`--strict` refuses the first three, the ones that leave a question out.

## The library

`crates/quizmd` is the library and `crates/quizmd-cli` the command.

```rust
use quizmd::v2::{self, Options};
use quizmd::{export, qti, MarkdownRenderer};

let renderer = MarkdownRenderer::new(".");
let src = std::fs::read_to_string("caches.quiz.md")?;
let loaded = v2::load("caches.quiz.md", "caches.quiz.md", &src, &renderer, &Options::default());
for d in &loaded.diagnostics {
    eprintln!("{d}");                     // file:line: error[code]: message
}
if !loaded.ok() {
    return Ok(());
}
let page = export::html(&loaded.quiz, &renderer, false)?;        // from the quiz as written
let file = quizmd::build(loaded.quiz, &renderer)?;               // the quiz as Canvas has it
let package = qti::export(&file, qti::Version::V2_1, &qti::Options::default())?;
package.zip(std::fs::File::create("caches.zip")?)?;
```

The stages are separate. `v2::load` reads a file and what it includes into
a `Quiz`, the quiz as written, and never stops at the first mistake.
`export::{json, html, paper}` work from that. `build` turns it into a
`model::File`, the quiz as Canvas's New Quizzes API describes it, which
`qti::export` and `qti::canvas_yaml` write. `quizmd::parse` is the frozen
1.x parser, which gives the same `Quiz`; `migrate::migrate` and
`v2::fmt::format` rewrite source text.

Two traits keep the file system and Canvas out of the library: `Renderer`
turns Markdown into HTML and reads included files (`MarkdownRenderer` is
the stock one), and `LinkResolver` answers what only a course can, the
`file:` and `page:` links (`StaticLinks` answers from a course ID and a
table).

## Tests

```sh
cargo test
scripts/compare-with-go.sh /path/to/canvas-sync    # the 1.x syntax, byte for byte against the Go reference
nix develop -c scripts/compile-papers.sh            # compile every Typst and LaTeX export
```

The flake provides Typst (with the `mitex` package, which reads a quiz's
LaTeX math) and a LaTeX with what the exports use; `compile-papers.sh`
exports every example to both, with and without `--solutions`, compiles
them and leaves the PDFs in `target/papers/`. The LaTeX needs only
`amsmath`, `amssymb`, `graphicx`, `ulem`, `hyperref` and `geometry`.

`tests/conformance/valid/` and `invalid/` hold the examples of the
specification, each beside a `.expect` file with what it must parse to or
the diagnostics it must give; `QUIZMD_BLESS=1 cargo test --test
conformance` rewrites those after a deliberate change. `tests/fixtures/`
holds the 1.x quizzes: they are compared with the Go reference
([docs/differences.md](docs/differences.md)), and each is also migrated to
2.0 and must then compile to the same quiz.

## Continuous integration and releases

`.github/workflows/ci.yml` runs on every push to `main` and `develop` and
on every pull request: the tests on Linux and macOS, Clippy and the
library's documentation with warnings as errors, a check and an export to
every format of [examples/](examples/), a comparison of
`docs/spec/quiz.schema.json` with what `quizmd schema` prints, and the
compilation of every Typst and LaTeX export (the PDFs are kept as an
artifact of the run).

`.github/workflows/release.yml` runs when a tag named `quizmd-X.Y` is
pushed. It refuses a tag that is not the version in `Cargo.toml`
(`quizmd-2.0` is `2.0.0`), runs the tests, builds the command for Linux
(x86-64 and ARM, static), macOS (both) and Windows, and publishes a GitHub
release with the archives, `SHA256SUMS` and the schema. To release:

```sh
# set version in Cargo.toml, commit, then
git tag quizmd-2.0 && git push origin quizmd-2.0
```

Dependabot proposes updates of the crates and of the actions weekly.

## Not yet

- **Pools in Canvas.** A pool is written to QTI 2.1 as a section that
  selects among its questions. Whether Canvas New Quizzes imports that, or
  any QTI 1.2 form of it, has not been tested, so `qti-1.2` leaves pools
  out and says so.
- **Images and links on paper.** A paper exam includes an image that is
  a file beside the quiz. A `file:` or `page:` link, which only a course
  can follow, is shown as its text, and such an image as `[image: alt]`.
- The JSON model and its schema may change before they are called stable.
