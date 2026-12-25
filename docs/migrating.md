# Migrating to quizmd 2.0

quizmd 2.0 reads a different syntax from the one before it. The older one,
called 1.x here, is text2qti's syntax with extensions, and is what the Go
tool `canvas-sync` reads. Both are plain text; `quizmd migrate` rewrites
one as the other.

## Rewrite the files

See what a file would become:

```bash
quizmd migrate old.quiz.md
```

Rewrite files in place, quizzes and the question files they include:

```bash
quizmd migrate --write quizzes/*.quiz.md bank/*.question.md
```

Then check them:

```bash
quizmd check quizzes/*.quiz.md bank/*.question.md
```

A 1.x quiz such as

```text
Quiz title: Old
Shuffle answers: true

Title: First
Points: 2
1.  Which?
... General.
*a) x
... For a.
b)  y

2.  Short?
*   yes
```

becomes

```text
---
title: Old
shuffle_answers: true
---

1.  Which?
Title: First
Points: 2
General feedback: General.
*a) x
Feedback: For a.
b)  y

2.  Short?
Answer: yes
```

Comments, blank lines and the layout of text are kept. YAML comments in
front matter are not. A file that is already 2.0 is left as it is, and
`migrate` says so, so running it twice does no harm.

[Section 17 of the specification](spec/quizmd-2.0.md#17-migration-from-1x)
lists every spelling that changes.

## What changes without a change of spelling

- An HTML comment inside question text no longer reaches students.
- Formula questions generate their variants from a different seed, so the
  numbers students see differ from those 1.x generated.
- Paths in `Include:` lines and in links are relative to the file they are
  written in. `migrate` rewrites a 1.x path, which was from the root, with
  a leading `/`.

## Keep using the old syntax

Nothing forces the move. `--syntax 1` reads a 1.x file as before, for the
`check` command and for the QTI and `canvas-yaml` exports:

```bash
quizmd export old.quiz.md --syntax 1 --to qti-1.2 -o old.zip
```

For a 1.x quiz, those exports are what `canvas-sync` writes, byte for
byte. The `json`, `html`, `typst` and `latex` exports need a 2.0 file.

- [syntax-1.md](syntax-1.md) describes the 1.x syntax.
- [differences.md](differences.md) says how quizmd was compared with
  `canvas-sync`, where the two differ on purpose, and which defects of its
  QTI 2.1 output a 2.0 quiz does not have.

## Coming from text2qti

A text2qti quiz is a 1.x file, so the steps above apply, with two
exceptions. Question groups (`GROUP`) and executable code blocks are not
read by `--syntax 1`, so `migrate` stops at them with an error. Rewrite a
group by hand as a pool once the rest is migrated (`Pool:` ... `End pool:`,
[specification, section 8.2](spec/quizmd-2.0.md#82-pools)); quizmd never
runs code from a quiz, so an executable block has no equivalent.
