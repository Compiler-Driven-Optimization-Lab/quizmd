---
name: quizmd
description: Write, check, fix and export quizzes in the quizmd plain-text format (files named *.quiz.md and *.question.md) with the quizmd command. Use when asked to create or edit a quiz, exam or question bank as text, to convert questions into quizmd, to fix quizmd diagnostics, or to export a quiz to QTI (Canvas and other LMSs), HTML, Typst, LaTeX or JSON.
---

# quizmd

quizmd is a plain-text format for quizzes and a command, `quizmd`, that
checks and exports them. A quiz is a file named `NAME.quiz.md`; a file of
questions to share between quizzes is `NAME.question.md`.

## How to work

1. Write or edit the file.
2. Run `quizmd check --message-format json FILE`. Every problem in the
   file comes back in one run, one JSON object per line on standard
   output: `{"code","severity","file","line","message"}`. `severity` is
   `error` or `warning`; `line` counts from 1, and 0 means the whole file.
   Exit status 0: no errors. 1: the quiz has errors. 2: the command could
   not run as asked (a bad option, a file that cannot be read).
3. Fix every error, and each warning unless it is intended. The message
   says what to do; `docs/diagnostics.md` in the quizmd repository
   explains each code. Check again until the exit status is 0.
4. Run `quizmd fmt --write FILE` to put the file in the canonical layout.
5. Export only when asked: `quizmd export FILE --to FORMAT -o OUT`.

Do not guess at syntax that is not on this page: run `quizmd check`, and
read the message. Never invent keywords; an unknown one is an error.

## The rules that catch people

- **Structure starts at the left margin.** A question line, an answer
  line and a keyword line all start in column one.
- **Continuation text is indented** by two or more spaces (four is usual).
  A second paragraph, a list or a code block inside a question is
  indented under it. A line at the margin that is not structure is an
  error.
- **A keyword line is `Keyword: value`**, spelled exactly, below the
  question line it belongs to. An indented keyword line is an error.
- **`[[` starts a blank** anywhere in question text. Write a literal `[[`
  as `\[[`, and put a space before a blank.
- Comments are `<!-- ... -->`. Math is `$...$` and `$$...$$` in LaTeX.
- Front matter is YAML between `---` lines (TOML if the first line is
  `---toml`). `title` is required.

## Every question type

This file is valid; copy its forms.

```text
---
title: Every question type
shuffle_answers: true
default_points: 2
---

Description: Answer every question. Calculators are allowed.

1.  Which level is closest to the core?
Points: 3
Key: closest-level
Tags: caches, recall
*a) L1
Feedback: Right, L1 is per core.
b)  L2
Credit: 50%
c)  DRAM
General feedback: Think about latency.

    A second paragraph of the question is indented like this.

2.  DRAM keeps its contents without power.
True or false: false
If correct: Yes, it is volatile.
If incorrect: DRAM needs refreshing.

3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2
Scoring: all-or-nothing

4.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community

5.  AMAT in ns, for a 1 ns hit, 5% misses and a 100 ns penalty?
=   6 +- 0.5
Solution: 1 + 0.05 × 100 = 6.

6.  Lines are [[64 | sixty-four]] bytes, the policy is
    [[select: *LRU | FIFO]], and the tool is [[contains: gem5]].

7.  Explain write-back caching.
Essay:
Max words: 300
Grader notes: Look for the dirty bit and deferred writes.

8.  Upload your patch.
Upload: pdf, zip
Max files: 2

Text: Read the trace in the handout before answering the rest.
Title: Trace

9.  What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100
Tolerance: 1%

10. Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Distractor: 1 s

11. Classify each component.
Category: Hardware
Item: TLB
Item: L1 cache
Category: Software
Item: Scheduler

12. Order from fastest to slowest.
Order: L1 cache
Order: L2 cache
Order: DRAM

Pool: Arithmetic
Pick: 1
Points each: 2

13. How many bits address a 4 KiB page?
=   12

14. How many bytes are in 2 KiB?
=   2048

End pool:
```

What decides the type is what follows the question line:

| Follows the question | Type |
|---|---|
| lettered choices, one marked `*` | multiple choice |
| `[x]` and `[ ]` boxes | multiple answers |
| `True or false: true` or `false` | true/false |
| `Answer:` lines | short answer (each line is accepted) |
| `=` lines | numerical: `= 6`, `= 6 +- 0.5`, `= 6 +- 5%`, `= [5, 7]` |
| `[[...]]` in the text | fill in the blanks |
| `Essay:` | essay |
| `Upload:` | file upload |
| `Formula:` with `Var:` lines | formula; show a variable in the text as `` `F` `` |
| `Match: left -> right` lines | matching |
| `Category:` and `Item:` lines | categorization |
| `Order:` lines | ordering |

Blanks: `[[a | b]]` accepts either; `[[exact: Text]]` matches case too
and is how to write an answer that begins with a word and a colon;
`[[contains: x]]`; `[[close 1: x]]` allows one edit; `[[regex: ^a+$]]`;
`[[select: *right | wrong]]` is a dropdown. `\|` is a literal bar.

Feedback: `Feedback:` directly after a choice is for that choice;
`General feedback:`, `If correct:`, `If incorrect:` and `Solution:` are
for the question; `Grader notes:` are for graders of essays and uploads.

## Question files, includes and pools

A `NAME.question.md` file holds questions only, with no front matter. A
quiz brings them in with a line at the margin:

- `Include: bank/amat.question.md` — a path from the quiz's own directory
- `Include: /bank/amat.question.md` — from the project root, the
  directory that holds `quizmd.toml`
- `Include: bank/*.question.md` — every match, in name order
- `Include: bank/amat.question.md#miss-rate` — the one question whose
  `Key:` is `miss-rate`

An `Include:` inside `Pool:` ... `End pool:` puts those questions in the
pool. Members of a pool take the pool's `Points each:`, not their own
`Points:`.

## Exporting

| `--to` | Gives |
|---|---|
| `qti-1.2` | a QTI 1.2 zip, in the form Canvas uses |
| `qti-2.1` | an IMS QTI 2.1 zip |
| `canvas-yaml` | the quiz as the Canvas New Quizzes API describes it |
| `json` | the quiz as parsed; `quizmd schema` prints its JSON Schema |
| `html` | one page, to preview or print |
| `typst`, `latex` | a paper exam, as source to compile |

`html`, `typst` and `latex` take `--solutions` (the answer key),
`--style plain|exam|compact`, `--field course="..."` and `--seed N`.
What a format cannot hold is a warning and the rest is written;
`--strict` makes it a failure. To read a quiz as data, use `--to json`.

## Files in the old syntax

A file with `Quiz title:` lines, `...` feedback or `*` answer bullets is
in the 1.x syntax. Rewrite it with `quizmd migrate --write FILE`, then
check it.
