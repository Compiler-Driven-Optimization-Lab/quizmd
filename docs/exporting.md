# Exporting

`quizmd export` writes one quiz in one of seven formats:

```bash
quizmd export caches.quiz.md --to html -o caches.html
```

This page says what each format is for, what it writes, and what happens
when a format cannot hold something in your quiz. For the options of the
command see [cli.md](cli.md); for how the page and the paper exams look
see [styling.md](styling.md); the rules themselves are in section 15 of
[the specification](spec/quizmd-2.0.md#15-export).

The examples use `examples/caches/caches.quiz.md` from the repository.

## The seven targets

| `--to` | What it is | Output |
|---|---|---|
| `qti-1.2` | QTI 1.2 in the form Canvas exports New Quizzes in | a zip; `-o` is required |
| `qti-2.1` | an IMS QTI 2.1 content package, for other assessment systems | a zip; `-o` is required |
| `canvas-yaml` | the quiz as the Canvas New Quizzes API describes it | YAML text |
| `json` | the quiz as parsed: the neutral model | JSON text |
| `html` | one page, for preview and print | HTML text |
| `typst` | a paper exam | Typst source |
| `latex` | a paper exam | LaTeX source |

The five text targets write to standard output unless you give `-o FILE`.
`-o -` is standard output for every target.

No package written by quizmd has been imported into Canvas or any other
system as part of this project's tests. This page describes what is in the
files, not what a system does with them.

The same quiz gives the same bytes every time, zips included.

### `qti-1.2`

```bash
quizmd export caches.quiz.md --to qti-1.2 -o caches-qti12.zip
```

The zip holds three files. `ID` is `g` and 32 hexadecimal digits derived
from the quiz's title, so a quiz keeps its identifier until it is renamed.

| File | Holds |
|---|---|
| `imsmanifest.xml` | the manifest |
| `ID/ID.xml` | the assessment: every question and text region |
| `ID/assessment_meta.xml` | Canvas's quiz settings: title, description, total, `shuffle_answers`, `one_question_at_a_time`, `cant_go_back`, due and lock dates |

Text is written as the HTML that the quiz's Markdown renders to, held as
text inside the XML.

### `qti-2.1`

```bash
quizmd export caches.quiz.md --to qti-2.1 -o caches-qti21.zip
```

| File | Holds |
|---|---|
| `imsmanifest.xml` | the manifest: the test and one resource per item, with its interaction type |
| `assessment.xml` | the `assessmentTest`: one test part, one section, a `rubricBlock` with the description, a reference to each item with its points as a `weight`, and a nested section for each pool |
| `items/NAME.xml` | one `assessmentItem` per question and per text region |

Text is reduced to the subset of XHTML that QTI 2.1 allows. What that
subset cannot hold is left out; see [below](#what-a-target-cannot-hold).

A formula question is written with template variables: the system that
runs the item draws the values. The other targets differ here: `qti-1.2`
and `canvas-yaml` carry the variants quizmd generated, and the paper
targets show the first of them.

### `canvas-yaml`

```bash
quizmd export caches.quiz.md --to canvas-yaml -o caches.quiz.yml
```

One YAML document: `title`, `published`, `points_possible`, the dates,
`quiz_settings`, `instructions` (HTML) and `items`, each an item as the
Canvas New Quizzes API describes it. A `canvas-item` block of the quiz is
carried as written.

A file of this kind, named `name.quiz.yml`, can be given to `quizmd export`
in place of a text quiz, for the two QTI targets only. It is then written
the way a 1.x quiz is: the navigation settings and the shuffle of a
matching question, which quizmd writes to QTI 2.1 only from a 2.0 text
quiz, are not carried.

### `json`

```bash
quizmd export caches.quiz.md --to json -o caches.json
```

The quiz as quizmd parsed it, with nothing compiled for any one system.
See [The JSON model](#the-json-model).

### `html`, `typst`, `latex`

```bash
quizmd export caches.quiz.md --to html -o caches.html
```

```bash
quizmd export caches.quiz.md --to typst -o caches.typ
```

```bash
quizmd export caches.quiz.md --to latex -o caches.tex
```

These three show the quiz as a student would read it on paper:

- A blank is a ruled gap. A dropdown blank shows its options, separated
  by ` / `.
- Short-answer, numerical and formula questions get one ruled line to
  write on; an essay gets eight, and a sentence stating its word limits.
- A file upload question reads "Submit a file", with the accepted types.
- A formula question shows the first generated variant, with its numbers
  in place of the variable names.
- A matching question lists its prompts, each with a blank, then every
  answer and distractor under "Choose from", sorted.
- A categorization question lists its categories, then its items, sorted.
- An ordering question lists its items sorted, so that the order written
  gives nothing away.
- Every member of a pool is shown, under a sentence such as "Pool “Cache
  arithmetic”: each student gets 1 of these 2 questions, worth 3 points
  each." The total at the top counts a pool as what a student gets from
  it, not as all its members.
- A text region is shown where it stands, with its title.
- Questions are numbered from 1 in the order shown. Text regions are not
  numbered.

They need a quiz in the 2.0 syntax, as `json` does. All four refuse a 1.x
file and a `name.quiz.yml`.

## Answer keys: `--solutions`

`html`, `typst` and `latex` take `--solutions`:

```bash
quizmd export caches.quiz.md --to typst --solutions -o caches-key.typ
```

The output is then the answer key. Against the plain export:

- The total reads "16 points — answer key".
- Correct choices are marked; a choice's `Feedback:` is shown under it.
- Blanks hold their answers; a dropdown blank holds only its correct
  option.
- Short-answer, numerical and formula questions gain an "Answer" note. For
  a formula it is the answer to the variant shown, the tolerance and the
  formula.
- Matching shows each prompt with its answer; categorization shows each
  category with its items; ordering lists its items in the correct order.
- `General feedback:`, `If correct:`, `If incorrect:`, `Solution:` and
  `Grader notes:` are shown as notes labelled "Feedback", "If correct",
  "If incorrect", "Solution" and "Grader notes".
- The line for a student's name is left out.

Without `--solutions` none of this is in the output. The other four
targets always carry the answers; `--solutions` with one of them is an
error.

## What a target cannot hold

A format that cannot hold part of your quiz still gets the rest. Each
thing left out or approximated is printed as a warning, and the export
succeeds:

```text
caches.quiz.md: warning[pool-unsupported]: pool "Cache arithmetic": left out the pool and its 2 question(s): pools are not yet verified for Canvas QTI 1.2
```

The total a target states is the total of what it wrote. The example quiz
is worth 16 points; its `qti-1.2` and `canvas-yaml` exports, without the
pool, state 13.

| Construct | `qti-1.2` | `qti-2.1` | `canvas-yaml` | `json` | `html`, `typst`, `latex` |
|---|---|---|---|---|---|
| the twelve question types | written | written | written | written | shown |
| text region | written | written | written | written | shown |
| pool | left out with its questions: `pool-unsupported` | a section that selects among its items | left out with its questions: `pool-unsupported` | written | every member shown |
| `canvas-item` block | written if QTI 1.2 has a form for its type; a hot spot question is left out: `unsupported-question-type` | as `qti-1.2` | written | written | left out: `unsupported-question-type` |
| upload: accepted file types | dropped: `upload-limit-dropped` | dropped: `upload-limit-dropped` | written | written | shown |
| upload: `Max files:` | dropped: `upload-limit-dropped` | dropped: `upload-limit-dropped` | written | written | not shown |
| blank within an edit distance (`close N:`) | written | exact match, ignoring case: `answer-approximated` | written | written | shown |
| blank by regular expression | written | written if XML Schema can express it; otherwise the blank is left for a grader: `regex-unsupported` | written | written | shown |
| HTML that QTI 2.1 has no element for (`<iframe>`, `<video>`, forms, ...) | written as it is | left out: `html-dropped` | written as it is | written as it is | see [Untrusted quiz text](#untrusted-quiz-text) |

Translating a regular expression for `qti-2.1` fails on what XML Schema
patterns lack: word boundaries (`\b`), look-around, backreferences, lazy
quantifiers, inline flags, and `^` or `$` anywhere but the ends.

In `qti-2.1`, `<script>`, `<style>`, `<link>`, `<meta>`, `<noscript>` and
`<template>` elements are left out without a warning.

A warning from the QTI targets names the item by its position among all
items of the quiz, text regions included (`item 6`), or the pool by its
title. One from the paper targets names the line of the quiz.

[diagnostics.md](diagnostics.md) lists every code.

### `--strict`

With `--strict`, any such warning fails the export. The warnings are
printed, then an error, nothing is written, and the exit status is 1:

```bash
quizmd export caches.quiz.md --to qti-1.2 --strict -o caches-qti12.zip
```

```text
caches.quiz.md: warning[pool-unsupported]: pool "Cache arithmetic": left out the pool and its 2 question(s): pools are not yet verified for Canvas QTI 1.2
caches.quiz.md: error[strict]: 1 thing(s) cannot be written as qti-1.2; nothing was written (--strict)
```

`--strict` counts only what the export itself reports. Warnings about the
quiz, such as `heading-ignored`, do not fail it. Neither does anything in
the table above that is dropped without a warning.

### What fails without `--strict`

An export fails outright, with exit status 1 and nothing written, when the
quiz has errors (see [diagnostics.md](diagnostics.md)), when it has no
questions, or when `--base-url` is not an address. A mistake in the
command line is exit status 2.

## Shuffle and navigation

A question's `Shuffle:` and the quiz's `shuffle_answers`, which is the
default for every question without its own, are written wherever a target
has a place for them.

| Target | Where the shuffle goes |
|---|---|
| `qti-1.2` | `<shuffle_answers>` for the quiz in `assessment_meta.xml`; `shuffle="Yes"` or `"No"` on each question's `render_choice`, dropdown blanks included |
| `qti-2.1` | the `shuffle` attribute of each `choiceInteraction`, `inlineChoiceInteraction` and `matchInteraction` |
| `canvas-yaml` | `quiz_settings.shuffle_answers` for the quiz; `properties.shuffle_rules` on each item |
| `json` | `shuffle_answers` for the quiz; `shuffle` on a question only when it has its own `Shuffle:` line |
| `html`, `typst`, `latex` | applied by `--seed`, and only then; see [styling.md](styling.md#seeds-and-versions) |

In `qti-2.1`:

- A matching question that shuffles moves its answers only. Its prompts
  are marked `fixed="true"` and stay in the order written.
- A categorization question and an ordering question always have
  `shuffle="true"`: written in order, they would show the answer.
- A true/false question never shuffles.
- A pool's section has `<ordering shuffle="true"/>`.

The two navigation settings of the front matter:

| Front matter | `qti-1.2` | `qti-2.1` | `canvas-yaml` | `json` |
|---|---|---|---|---|
| `one_question_at_a_time: true` | `<one_question_at_a_time>true` | `submissionMode="individual"` (otherwise `simultaneous`) | `one_at_a_time_type: question` | `one_question_at_a_time` |
| `allow_backtracking: false` | `<cant_go_back>true` | `navigationMode="linear"` (otherwise `nonlinear`) | `allow_backtracking: false` | `allow_backtracking` |

The paper targets have no use for either.

## Identifiers and `Key:`

A system that already holds a quiz tells a changed question from a new one
by its identifier. In the QTI targets a question with a `Key:` line is
named from its key; one without is named from its place in the quiz.

| | With `Key: amat-basic` | Without a key |
|---|---|---|
| `qti-2.1` | identifier `q-amat-basic`, file `items/q-amat-basic.xml` | `item-N`, where `N` counts the items written before it, plus one |
| `qti-1.2` | an identifier derived from the quiz's title and the key | an identifier derived from the quiz's title and the item's position |

So a keyed question keeps its identifier, and its choices keep theirs,
when questions are added, removed or moved around it and when its text is
reworded. An unkeyed question's identifier changes whenever its position
does. A text region takes a `Key:` too.

In `qti-1.2` every identifier also depends on the quiz's title. In
`qti-2.1` the test is named `test-` and the title as a slug.

Give a `Key:` to any question you expect to export more than once. Keys
are described in [guide.md](guide.md).

## Links, images and `--base-url`

No target puts images in its output. An image is referred to by the path
or address in the quiz.

For the QTI targets, `--base-url` makes every relative link and image
address absolute under the address you give:

```bash
quizmd export caches.quiz.md --to qti-2.1 --base-url https://lms.example.edu -o caches-qti21.zip
```

With it, `/courses/1/pages/notes` is written as
`https://lms.example.edu/courses/1/pages/notes` and `img/x.png` as
`https://lms.example.edu/img/x.png`. Without it both stay as written.
`base_url` under `[canvas]` in `quizmd.toml` is the default. With any other
target `--base-url` is refused.

Math in the QTI targets and in `canvas-yaml` is written the way Canvas
writes it: an image whose address begins `/equation_images/`, with the
LaTeX as its alternative text. That address is relative, so `--base-url`
applies to it.

An image that is a file is named, in `html`, `typst` and `latex`, by its
path from the quiz's own directory. For an image in the quiz itself that
is the path as written. For one in a question file included from another
directory, or one written from the root (`/figures/x.png`), quizmd writes
the way there from the quiz: `img/y.png` in `bank/one.question.md`,
included from `quizzes/m.quiz.md`, becomes `../bank/img/y.png`. So write
the output beside the quiz, or compile it from there, and every image is
found.

In `html` the browser resolves that path from where the page is saved. In
`typst` and `latex`:

- An image that is a file becomes `#image("path", width: 80%)` or
  `\includegraphics[width=0.8\linewidth]{path}`.
- An image with an `http` or `https` address becomes a link.
- An image or link in Canvas's `file:` or `page:` form has nothing to
  point at on paper. The image becomes `[image: alt text]` and the link
  becomes its text.

## The JSON model

`--to json` writes the quiz as parsed: its title, description and settings,
its pools, and its items in order. Text is Markdown, as you wrote it. An
abridged export of the example:

```json
{
  "quizmd": 2,
  "title": "Quiz 3: Caches (Winter 2027)",
  "description": "Answer **every** question. You have one attempt.",
  "shuffle_answers": true,
  "points": 16.0,
  "canvas": { "due_at": "2027-02-12T23:59:00-07:00", "published": false },
  "pools": [{ "title": "Cache arithmetic", "pick": 1, "points_each": 3.0 }],
  "items": [
    {
      "text": "Which level of the hierarchy is closest to the core?",
      "points": 1.0,
      "feedback": "Think about latency.",
      "line": 12,
      "type": "multiple-choice",
      "choices": [
        { "text": "L1", "correct": true, "feedback": "Right, each core has its own L1." },
        { "text": "L2", "correct": false },
        { "text": "DRAM", "correct": false }
      ]
    }
  ]
}
```

Every item has a `type`: one of the twelve question types
(`multiple-choice`, `true-false`, `multiple-answers`, `short-answer`,
`numerical`, `fill-in-blanks`, `essay`, `file-upload`, `formula`,
`matching`, `categorization`, `ordering`), `text` for a text region, or
`canvas-item`. A member of a pool has `pool`, the index of its pool in
`pools`. An item from a question file has `file`; `line` is its line in
the file it was written in. An empty or unset field is left out.

The schema is printed by the command and kept in the repository:

```bash
quizmd schema > quiz.schema.json
```

[spec/quiz.schema.json](spec/quiz.schema.json) is that output. It is JSON
Schema draft 7.

**The model is unstable in 2.0.** Its field names and its shape may change
in any 2.x release. The top-level `quizmd` field is the version of the
format, `2`, not of the model. If you read this JSON in a program, pin
the version of quizmd you run.

## From paper source to PDF

`typst` and `latex` write source. You compile it.

### Typst

```bash
quizmd export caches.quiz.md --to typst -o caches.typ
```

```bash
typst compile caches.typ
```

That writes `caches.pdf`. The built-in template sets A4 paper.

When the quiz has math, the source begins with

```typst
#import "@preview/mitex:0.2.7": mi
```

Math in a quiz is LaTeX, and the `mitex` package is what reads LaTeX in
Typst. Your Typst must be able to find that package. A quiz without math
imports nothing.

### LaTeX

```bash
quizmd export caches.quiz.md --to latex -o caches.tex
```

```bash
pdflatex -interaction=nonstopmode -halt-on-error caches.tex
```

That writes `caches.pdf`; one run is enough. The built-in template uses
the `article` class and the packages `geometry`, `fontenc`, `inputenc`,
`amsmath`, `amssymb`, `graphicx`, `ulem` and `hyperref`. It does not set a
paper size, so you get your TeX installation's default.

Do not add `-shell-escape`; see [below](#untrusted-quiz-text).

### A toolchain

The repository's Nix flake provides a Typst with `mitex` and a TeX with
the packages above:

```bash
nix develop path:. -c typst compile caches.typ
```

`scripts/compile-papers.sh` compiles both paper exports of every example
quiz, with and without `--solutions`, and is what CI runs.
[install.md](install.md) says more about installing the compilers.

## Untrusted quiz text

A quiz may come from someone else, and so may a question file it includes.
The `html`, `typst` and `latex` targets are written so that quiz text is
shown and does nothing else. A template or stylesheet is different: it is
your own file, named on your command line or in your project file, and is
trusted as the command line is.

### `html`

- Raw HTML in a quiz is sanitised. Elements that only show text are kept.
  `<script>` elements and event-handler attributes such as `onclick` are
  removed.
- A link keeps its address only if it is relative or its scheme is `http`,
  `https` or `mailto`. A `javascript:` address is removed. Every link gets
  `rel="noopener noreferrer"`.
- The page has no script of its own unless the quiz has math. Then it
  loads MathJax 3 from `cdn.jsdelivr.net`, configured with MathJax's
  `ui/safe` extension. If MathJax does not load, the page shows the LaTeX
  source.

### `typst` and `latex`

- Text is escaped, so characters that are markup in Typst or TeX print as
  themselves.
- Raw HTML tags are left out. The text between them stays.
- Code is written as a string in Typst and in `verbatim` in LaTeX. Code
  that itself holds `\end{verbatim}` is set line by line instead.
- A link's address is escaped. A link whose scheme is not `http`, `https`
  or `mailto` becomes its text.
- An image whose path holds `\`, `{`, `}`, `%`, `#`, `^`, `~`, `$`, `&` or
  a control character is not included. It becomes `[image: alt text]`.

### Math, and the limits of the blocklist

Math is LaTeX, and LaTeX is a programming language. In the `latex` target
math is passed to TeX as written; in the `typst` target it is passed to
`mitex`. Before that, quizmd looks in each piece of math for a command
that reads or writes files, defines commands or runs programs:

- `\input`, `\include`, `\openin`, `\openout`, `\read`, `\write`,
  `\immediate`, `\closein`, `\closeout`, `\newread`, `\newwrite`,
  `\verbatiminput`, `\lstinputlisting`, `\includegraphics`, `\endinput`
- `\def`, `\edef`, `\gdef`, `\xdef`, `\let`, `\futurelet`, `\newcommand`,
  `\renewcommand`, `\providecommand`, `\csname`, `\catcode`,
  `\expandafter`, `\scantokens`
- `\usepackage`, `\documentclass`, `\special`, `\directlua`, `\jobname`,
  `\loop`, `\href`, `\url`
- any command whose name starts with `pdf` or `lua`, or holds `@`
- `\begin` and `\end` of any environment but `matrix`, `pmatrix`,
  `bmatrix`, `Bmatrix`, `vmatrix`, `Vmatrix`, `smallmatrix`, `cases`,
  `aligned`, `array`, `split` and `gathered` (and their starred forms)

Math that uses one is not passed on. It is shown as its source, in a
monospaced font: `$\input{/etc/passwd}$` prints as those characters.

This is a blocklist, and it has limits you should know:

- It reads command names that follow a backslash, and refuses math that
  has `^^`, TeX's other spelling of a character. It is a list of what is
  known to be dangerous, not a proof that nothing else is.
- It does not stop math that is merely broken, such as unbalanced braces,
  from failing the compile.
- It does not make TeX a sandbox.

So for a quiz you do not trust, use the `typst` or `html` target, where
math never reaches TeX. If you must compile its LaTeX, do it without
`-shell-escape`, which is TeX's default, and on a machine with nothing
private for TeX to read.

### The QTI targets, `canvas-yaml` and `json`

These carry the quiz's text to another system and do not sanitise it.

- `qti-1.2` and `canvas-yaml` write the HTML the quiz renders to as it is,
  raw HTML included.
- `qti-2.1` keeps only the XHTML elements and attributes QTI allows, which
  removes scripts and event handlers. It does not check link addresses.
- `json` holds the Markdown as written.

What a learner's browser finally runs is decided by the system that shows
the quiz.

## See also

[differences.md](differences.md) lists how the QTI output differs from the
Go tool quizmd replaces, including four scoring points that `qti-2.1`
writes differently for a 2.0 quiz.
