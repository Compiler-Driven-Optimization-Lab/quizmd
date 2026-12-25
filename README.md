# quizmd

Write a quiz as plain text. Check it, then export it as a QTI package, a
web page or a paper exam.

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

Save that as `caches.quiz.md`, and:

```bash
quizmd check caches.quiz.md
```

```bash
quizmd export caches.quiz.md --to html -o caches.html
```

```bash
quizmd export caches.quiz.md --to qti-1.2 -o caches.zip
```

```bash
quizmd export caches.quiz.md --to typst --style exam --solutions -o caches-key.typ
```

A quiz is a file named `name.quiz.md`: optional front matter, then numbered
questions. What follows a question says what kind it is: lettered choices,
`[x]` boxes, an `=` number, `[[blanks]]` in the text, or a keyword line
such as `Essay:` or `Match:`. There are twelve question types, pools that
give each student some of a set of questions, question files to share
between quizzes, and variables.

## Install

Download the archive for your system from the
[releases page](https://github.com/Compiler-Driven-Optimization-Lab/quizmd/releases), unpack it, and put `quizmd` on your `PATH`.

Or, from a clone of this repository, with a Rust toolchain:

```bash
cargo install --locked --path crates/quizmd-cli
```

With [cargo-binstall](https://github.com/cargo-bins/cargo-binstall), the
same clone gets you the prebuilt program instead of a compile:

```bash
cargo binstall --manifest-path crates/quizmd-cli quizmd-cli
```

Each installs one program, `quizmd`. [docs/install.md](docs/install.md) has
the details, Nix, and what the paper formats need to become PDFs.

## What it writes

| `--to` | What is written |
|---|---|
| `qti-1.2` | QTI 1.2 in the form Canvas exports New Quizzes in, a zip |
| `qti-2.1` | IMS QTI 2.1, a zip |
| `canvas-yaml` | the quiz as the Canvas New Quizzes API describes it |
| `json` | the quiz as parsed; `quizmd schema` prints its JSON Schema (unstable in 2.0) |
| `html` | one page, for preview and print |
| `typst`, `latex` | a paper exam |

The last three come in three styles (`--style plain`, `exam`, `compact`),
take the course, term and date for their heading, shuffle by `--seed` the
way the quiz says an LMS should, and can be given a template of your own.
`--solutions` makes the answer key.

Every mistake in a file is reported in one run, each with its line and a
stable code, and nothing is written while there is one:

```text
caches.quiz.md:5: error[choice-count]: a multiple choice question needs two or more choices
caches.quiz.md:10: error[unknown-keyword]: unknown keyword Feedbak: (did you mean Feedback:?)
```

What a format cannot hold is a warning, not an error: the rest is written.
`--strict` makes it a failure.

## Documentation

| Read | For |
|---|---|
| [docs/guide.md](docs/guide.md) | writing quizzes: every question type, with examples |
| [docs/cli.md](docs/cli.md) | the command: every subcommand and option, the project file |
| [docs/exporting.md](docs/exporting.md) | the seven formats and what each can hold |
| [docs/styling.md](docs/styling.md) | styles, heading fields, seeds, and templates of your own |
| [docs/editors.md](docs/editors.md) | editor support: the language server, VS Code, Neovim, Helix and others |
| [docs/agents.md](docs/agents.md) | having an AI agent write and fix quizzes: `quizmd skill` and the machine-readable output |
| [docs/diagnostics.md](docs/diagnostics.md) | every error and warning code, and its fix |
| [docs/install.md](docs/install.md) | installing, and compiling the paper formats |
| [docs/spec/quizmd-2.0.md](docs/spec/quizmd-2.0.md) | the format, exactly: the specification |
| [docs/migrating.md](docs/migrating.md) | coming from the 1.x syntax or from text2qti |
| [docs/development.md](docs/development.md) | building, testing and releasing quizmd |

[examples/caches/](examples/caches/) is a small course: a quiz, a question
file it draws a pool from, and a `quizmd.toml`. [CHANGELOG.md](CHANGELOG.md)
says what each version changed.

## What is promised, and what is not

quizmd 2.x keeps three things stable: the format (the specification), the
`quizmd` command, and the diagnostic codes. A file that 2.0 accepts means
the same in every 2.x.

Not yet stable, or not yet there:

- **The JSON model** and its schema may change within 2.x.
- **The Rust library** (`crates/quizmd`) is how the command is built. It is
  usable, and documented with `cargo doc`, but a minor release may change it.
- **Imports are untested.** The QTI 2.1 packages validate against the IMS
  schemas, and the QTI 1.2 packages match, byte for byte, what the tool
  this one replaces wrote for the same quiz. No package has yet been
  imported into Canvas or another system as part of this project's tests.
- **Pools in QTI 1.2.** A pool is written to QTI 2.1 as a section that
  selects among its questions. `qti-1.2` and `canvas-yaml` leave pools
  out, and say so.
- **Text outside Latin scripts in LaTeX.** The built-in LaTeX template is
  for pdfLaTeX; for Greek, Cyrillic or CJK text use the Typst target, or a
  template of your own for XeLaTeX or LuaLaTeX.

## Licence

[WTFPL](LICENSE), version 2.
