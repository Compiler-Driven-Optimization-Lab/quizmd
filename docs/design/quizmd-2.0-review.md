# quizmd 2.0: changes for review

The short version of [quizmd-2.0-proposal.md](quizmd-2.0-proposal.md).
Mark each row yes, no or change. Nothing is implemented.

## 0. Decided on 2026-12-23

From the owner's answers written into the proposal.

| Topic | Decision |
|---|---|
| Legacy policy | a strict 2.0 grammar; `migrate` rewrites 1.x files; the current parser stays behind `--syntax 1` (row 23) |
| Keyword position | below the question line (rows 1 and 2) |
| Markdown preview | not a requirement; staying harmless in a preview is enough |
| Feedback words | `Feedback:` after a choice is that choice's; `General feedback:` is the question's; `Feedback:` directly under the question line is short for general (row 3) |
| Paths | relative to the file they are written in; a leading `/` means the root. Applies to includes, links and images alike |
| Front matter names | as drafted: `description`, `allow_backtracking`, an optional version key |
| Next exporters | HTML, and LaTeX or Typst, each with an option to render solutions alongside |
| Project file | yes: a TOML file at the root, which also marks where the root is |
| Feedback without choices | on a numeric, essay or blank question, `Feedback:` anywhere is general |
| Partial credit | a `Credit:` line under the choice, unit always written. One unit per quiz: front matter `credit: percent` or `credit: points`, else the first `Credit:` line decides and the other unit later is an error. Negative credit is an error in 2.0 (row 10) |
| Unsupported features | configurable on the command line: by default the question is left out with a warning and the rest is written; `--strict` fails the export (section 5) |
| Name | `quizmd` for the format, the binary and the crates; `quizmd-rs` held for a Python or npm wrapper |
| Metadata keys | the drafted set, expected to grow as features are added |
| Item banks | a bank is a directory of question files, with no file of its own. Pools take files, globs (sorted, resolved list printed) and single questions by `file#key`. No picking by tag and no standalone bank export in 2.0 |
| canvas-sync | deferred |
| Pools on Canvas New Quizzes | the owner will test an import |

Nothing in this document is still open.

## 1. Syntax changes

The text2qti core stays: `1.` question, `a)` choice, `*a)` correct, `=` number.

| # | Today | Proposed |
|---|---|---|
| 1 | `---` YAML block before a question for its settings | keyword lines under the question: `Shuffle: false`, `Scoring: all-or-nothing`, `Max words: 300` |
| 2 | `Title:` and `Points:` above the question | below the question line, like every other keyword |
| 3 | `...` feedback (general, or a choice's, by position) | `Feedback:` after a choice, `General feedback:` for the question (decided) |
| 4 | `+` and `-` feedback | `If correct:` and `If incorrect:` |
| 5 | `!` solution or grader notes | `Solution:` and `Grader notes:` |
| 6 | `*   answer` (short answer) | `Answer: answer` |
| 7 | `[*]` checkbox | `[x]` (`[*]` still read) |
| 8 | `____` essay, `^^^^ pdf` upload | `Essay:`, `Upload: pdf` (`____` still read) |
| 9 | true/false inferred from choices named True and False | `True or false: false` |
| 10 | `answer_points: {b: 1}` in YAML | `Credit:` under the choice; unit rule below |
| 11 | `1)`, `2)` ordering items | repeated `Order:` lines |
| 12 | `[[~2: x]]` | `[[close 2: x]]`; `[[a \| b]]` accepts either; `[[exact: ...]]` escapes |
| 13 | `Var: F [0, 1] 2` and `Answers: 10 +- 1% sci` | `Var: F from 0 to 1, 2 decimals`, `Variants: 10`, `Tolerance: 1%` |
| 14 | continuation lines must align with the text | any indent of two or more columns; a fenced code block at column 0 under a question belongs to it |
| 15 | indented `<!-- -->` comments reach students | stripped by default |
| 16 | "unrecognized line" | a specific message for each common near miss (`a.`, `- [x]`, `=5`) |

### Feedback, as decided

```text
1.  Which level is closest to the core?
Feedback: Think about latency.            <- directly under the question: general
*a) L1
Feedback: Right, L1 is per core.          <- after a choice: that choice's
b)  DRAM
General feedback: See lecture 4.          <- anywhere: general
```

On a question with no choices (numeric, essay, blanks), `Feedback:`
anywhere is general, since there is nothing else it could mean.

### Partial credit (row 10): what the auditors said, and a proposal

All four auditors who looked at it agreed that credit belongs on the choice
and not in a map keyed by letter, because reordering choices silently moves
the credit. They disagreed on the spelling: a trailing `{50%}`, a trailing
`{0.5 points}`, a trailing `(0.5 points)`, and a marker prefix `*50% b)`
were each proposed. Every trailing form collides with choice text that
ends in braces or parentheses (sets, code); the `Credit:` line avoids
that, which is why the draft chose it.

On units they raised two facts:

- Percent is not neutral. Canvas stores points per answer, and 0.5 of 3
  points is 16.67%, which does not survive a round trip.
- Moodle accepts only a fixed list of percentages (100, 50, 33.333, 25 ...).

So the model should store the number and unit as written, and let each
exporter convert and report when it has to round.

Decided rule: a quiz uses one unit.
`credit: percent` or `credit: points` in front matter states it; without
that, the first `Credit:` line in the quiz decides, and a later line in
the other unit is an error naming both lines. The unit is always written
(`Credit: 50%`, `Credit: 1 point`), so a line can be read on its own.
Negative credit is an error in 2.0; no current exporter can hold it.

## 2. Metadata

| # | Today | Proposed |
|---|---|---|
| 17 | YAML front matter | YAML by default, `---toml` on the fence (decided). Front matter becomes the only metadata block in a file |
| 18 | `Quiz title:`, `Shuffle answers: true` lines as well as front matter | front matter only; a bare `# Title` heading is enough for a quiz with no other settings |
| 19 | `published`, `due_at`, `group`, `quiz_settings` at the top level; `Id:` lines | under `canvas:`; `Canvas id:` |
| 20 | `{{ .Vars.name }}` | `{{ name }}`, with defaults under `vars:` |
| 21 | ```` ```item ```` holding a raw Canvas item | ```` ```canvas-item ```` |
| 22 | no stable identity | optional `Key: slug` per question, and `Tags:` |

## 3. Structure

| # | Proposed |
|---|---|
| 23 | A strict 2.0 parser. 1.x files are rewritten by `quizmd migrate`; the current parser stays behind `--syntax 1` |
| 24 | A neutral quiz model with a generated JSON Schema. Canvas's item shape becomes one export target, not the internal model |
| 25 | Diagnostics with stable codes, several per run, and JSON output |
| 26 | `quizmd fmt` |

## 4. Item banks

Today a bank is a folder of question files, and a quiz takes every question
of each file it includes. A structured quiz can also point at a bank that
lives in Canvas; that entry is left out of every export with a warning.
There is no way to draw some questions from a bank, and no way to export
a bank on its own.

Proposed, in three separable parts:

| # | Part | Syntax |
|---|---|---|
| 27 | **A bank is a directory of question files**, as now. A file may hold several questions; each can carry a `Key:` so it can be named from outside | `bank/caches/amat.question.md` |
| 28 | **Draw from a bank**: a pool takes N of its members at random per student. Members are questions written in place, included files, or a glob | below |
| 29 | **Export a bank by itself**, so it can be imported as a bank rather than as a quiz | `quizmd export bank/caches/ --to qti-2.1` |

```text
Pool: Cache arithmetic
Pick: 2
Points each: 1
Include: bank/caches/*.question.md
End pool:
```

What each target can hold:

| | QTI 2.1 | QTI 1.2 (Canvas Classic) | QTI 1.2 (Canvas New Quizzes) |
|---|---|---|---|
| pool, pick N | a section with a selection rule | a question group | unverified |
| bank on its own | a package of items with no test | a question bank | unverified |

Answers:

- a. Decided: a bank is just a directory of question files; it has no
  file of its own. Defaults for a whole bank, if ever wanted, would go in
  the project file.
- b. Decided: no picking by tag in 2.0; files and globs only. `Tags:`
  stays on questions, so this can be added later.
- c. Decided: one question can be addressed inside a file by its key,
  `Include: bank/caches/amat.question.md#miss-rate`.
- d. Decided: globs are allowed, expanded in sorted order, with the
  resolved file list printed on every build.
- e. Decided: exporting a bank on its own (row 29) comes after pools, not
  in 2.0.

## 5. Export policy

As I read your instruction: design is not held up by Canvas New Quizzes.
Where a feature has no known form in the chosen export, the export reports
an error for it instead of guessing.

| # | Proposed |
|---|---|
| 30 | Each exporter has a table of the constructs it is known to hold. Anything outside the table is reported with the item, the construct and the target; nothing is written in an untested form |
| 31 | Pools and banks are implemented for QTI 2.1 first. The Canvas QTI 1.2 writer reports them as unsupported until someone has tested an import |

Decided: this is configurable on the command line. The default stays as
it is now (the question is left out, the rest is written, each omission
is reported) and `--strict` makes any omission fail the export.

## 6. The name

Decided: `quizmd`. Checked against the three registries on 2026-12-23:

| Name | crates.io | PyPI | npm |
|---|---|---|---|
| `quizmd` | free | taken: a terminal quiz runner, 2.4.4 | taken: 0.0.7, last published 2022 |
| `mdquiz` | **taken**: Markdown and YAML quizzes to Word, print and Canvas New Quizzes QTI, 0.2.0 | free | taken: a Markdown quiz parser, 0.2.1 |
| `quizmd-rs` | free | free | free |
| `md-quiz` | free | free | free |

`mdquiz` on crates.io is a direct competitor in the same language with the
same Canvas target, so that name is out for a Rust crate. `quizmd` is free
where a Rust tool is published. One workable split: the format and the
binary are `quizmd`, the crates are `quizmd` and `quizmd-cli` on
crates.io, and a Python or npm wrapper, if ever shipped, is `quizmd-rs`.

`mdquiz` as of 2026-12-23: one release (0.2.0, September 2026), 14
downloads, one maintainer, last commit 2026-12-08, self-described alpha.
It takes one Markdown file per question with the answer in YAML front
matter, has six question types, and writes Canvas New Quizzes QTI, a
Markdown sheet and Word exams with per-variant answer keys.
