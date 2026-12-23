# The 1.x text quiz format

> This is the syntax quizmd read before 2.0: the format of canvas-sync,
> which quizmd still reads with `--syntax 1` and still compiles to the same
> bytes as the Go reference. New quizzes are written in
> [quizmd 2.0](spec/quizmd-2.0.md); `quizmd migrate` rewrites a 1.x file.

A quiz is a file named `name.quiz.md`, in the plain-text format of
[text2qti](https://github.com/gpoore/text2qti) with the extensions below.
Questions are content; quizmd generates the item structure, the
identifiers and the HTML.

```text
---
title: Assignment 1
published: false
due_at: "{{ .Vars.a1_due }}"
---
Quiz description: Answer every question.

Title: Predictors
Points: 0.5
1.  Which predictor had the fewest mispredictions?
a)  `LocalBP()`
*b) `TAGE()`
...  TAGE is the best here.

2.  What was the L1D miss rate?
=   0.028695 +- 10%

3.  Explain execute-in-execute.
____
!   Grader notes: execution happens in the execute stage.
```

## Lines

Line rules are text2qti's. Every marker starts at column 0, and the text
after it may continue on following lines indented to where the text
started:

```text
9.  Explain execute-in-execute.

    Use complete sentences.
```

Text is Markdown (GitHub flavoured: tables, strikethrough, autolinks, task
lists), raw HTML is passed through, and `$x^2$` is inline LaTeX. A line
that matches no marker is an error, with its line number.

## What text2qti reads

| Question | Syntax |
|---|---|
| Multiple choice | `a)`, `b)`, ... with the one correct choice as `*a)` |
| True/false | a multiple choice whose choices are `True` and `False` |
| Multiple answers | `[*]` for a correct choice, `[ ]` for a wrong one |
| Short answer | `*   answer`, one line per accepted answer |
| Numerical | `=   5`, `=   5 +- 0.1`, `=   5 +- 10%`, `=   [min, max]` |
| Essay | `____` |
| File upload | `^^^^` |

| Line | Meaning |
|---|---|
| `Quiz title:`, `Quiz description:` | the quiz's title and instructions (or use front matter) |
| `Shuffle answers: true` and text2qti's other options | quiz options |
| `Title:`, `Points:` | before a question: its title and points (default 1) |
| `1.` | a question; the number itself is not used |
| `...` | general feedback after a question; feedback for a choice after that choice |
| `+`, `-` | feedback on a correct and on an incorrect answer |
| `!` | a solution: an essay's grader notes |
| `%`, `COMMENT` ... `END_COMMENT` | comments |
| `Text title:`, `Text:` | a text region (a New Quizzes stimulus); it needs an `Id:` |

Question groups (`GROUP`) and executable code blocks are not supported and
are errors.

## Comments

All three forms are read:

```text
<!-- Part 1. Flow analysis -->
<!--
1.  A question set aside for next term.
____
-->
% a text2qti comment
COMMENT
2.  Nor is this one in the quiz.
END_COMMENT
```

A line that starts with `<!--` begins an HTML comment, which runs to the
first `-->`, on that line or a later one, with nothing after it. Only a
comment at the start of a line is left out of the quiz: one indented into a
question's text is part of that text and reaches students' browsers,
unseen on the page but there in its source.

## Extensions

| Extension | Syntax |
|---|---|
| Front matter | `---` YAML on the first line: `title`, `published`, `points_possible`, `grading_type`, `group`, `outcomes`, `due_at`, `unlock_at`, `lock_at`, `instructions`, `quiz_settings` |
| Fill in multiple blanks | `[[answer]]` in question text; `[[~2: answer]]` (within an edit distance), `[[contains: x]]`, `[[regex: p]]`, `[[select: *right \| wrong]]` (a dropdown) |
| Formula questions | `Formula: 1 / (1 - F + F/n)`, `Var: F [0, 1] 2` (range, decimal places), `Answers: 10 +- 1% sci` |
| Precise numerical answers | `=   1.345 sig 4`, `=   1.35 dp 2`, exact decimals, several `=` lines |
| Upload file types | `^^^^ pdf, zip` |
| Matching | `Match: L1 -> 1 ns` per pair, `Distractor: 1 s` for a wrong answer |
| Categorization | `Category: Hardware` with its items on indented lines below, `Distractor: Coffee` for an item in no category |
| Ordering | `1)`, `2)`, ... with the choices in their correct order; `Top label:` and `Bottom label:` |
| Question settings | a `---` block of YAML before a question (below) |
| Question files | `Include: bank/caches/amat.question.md` (below) |
| Existing items | `Id: 1502689` before a question or text region: the Canvas item it is |
| Verbatim items | a ` ```item ` block holding a New Quizzes item as YAML |

Metadata is always YAML: the front matter, the settings blocks and the
` ```item ` blocks. An unknown key in the front matter or in a settings
block is an error that lists the keys there are.

```text
1.  Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Distractor: 1 s

2.  Classify each component.
Category: Hardware
    TLB
    L1 cache
Category: Software
    Scheduler
Distractor: Coffee

3.  Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
1)  L1
2)  L2
3)  DRAM
```

Matching prompts and answers and categorization text are plain text, as in
Canvas; ordering choices are Markdown. Matching scores each pair;
categorization and ordering score only a complete answer. Hot spot
questions have no text form: keep them in ` ```item ` blocks (and note that
neither QTI version can hold them).

### Formula questions

`Formula:` is an expression over the variables declared by `Var:` lines,
with `+ - * / ^`, parentheses, the constants `pi` and `e`, and the
functions `sqrt`, `abs`, `ln`, `log` (base 10), `exp`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`,
`pow`, `min`, `max`, `round`, `floor` and `ceil`. `Answers: 10 +- 1% sci`
asks for ten generated solutions, accepted within 1%, shown in scientific
notation. Solutions are generated by evaluating the formula at values
chosen deterministically from the question, so compiling a quiz twice
gives the same quiz. Name a variable in the question text in backticks:
``when F=`F` and n=`n` ``.

### Question settings

A `---` block of YAML just before a question (with its `Title:` and
`Points:` lines) sets the question's options:

```text
---
answer_points: {b: 1, c: 0.5}
---
Points: 2
1.  Which level is closest to the core?
*a) L1
b)  L2
c)  L3

---
max_words: 300
word_count: true
---
2.  Explain write-back caching.
____
```

| Setting | Questions | Values |
|---|---|---|
| `scoring` | multiple answers, matching | `partial` (the default) or `all-or-nothing` |
| `answer_points` | multiple choice | points by choice letter; the correct choice is worth the question's points unless listed, the others nothing |
| `shuffle` | multiple choice, multiple answers, fill-in-the-blank dropdowns, matching, categorization | `true` or `false`; unset, the quiz's `Shuffle answers:` option decides |
| `min_words`, `max_words` | essay | a word limit, either end or both |
| `word_count` | essay | `true` shows students a word count |
| `spell_check` | essay | `true` turns on spell checking |
| `rich_text` | essay | `false` gives a plain text box |
| `max_files` | file upload | the most files students may upload |

A setting on a question it does not apply to is an error. A quiz's front
matter is the `---` block on its first line, so a block for the first
question follows the front matter. A question file has no front matter, so
there a block on the first line belongs to the first question.

### Question files

A question file, `name.question.md`, holds questions in the same syntax and
nothing else: no front matter, quiz options, `Id:` lines or includes of its
own. A quiz includes it with an `Include:` line giving its path from the
root directory (`-C`; a leading `/` is allowed), and its questions take the
line's place:

```text
1.  A question of this quiz's own.
____

Include: bank/caches/amat.question.md
Include: bank/caches/replacement.question.md
```

A mistake in a question file is reported with that file's name and line.
Relative links in a question file are relative to it, not to the quiz.

## Links and templates

Links and images may be `file:alias` (`--file alias=URL`), `page:slug`
(`--course-id`), a URL, or a path. With `--base-url`, the QTI export makes
relative URLs absolute; nothing is packaged into the zip. In front matter,
`{{ .Vars.name }}` is replaced by `--var name=value`; no other template
syntax is understood.

## QTI

`quizmd export --to qti-1.2` writes QTI 1.2, in the form Canvas itself exports
New Quizzes in. Canvas imports it back as a New Quiz (a QTI content
migration with "import as New Quizzes"):

| Question | QTI 1.2 (Canvas) |
|---|---|
| multiple choice, true/false, multiple answers | `response_lid`, scored as Canvas scores it, points per answer included |
| numeric: exact, margin, range, precise | `varequal` with margin or precision, and the range it stands for |
| fill in multiple blanks, short answer | a response per blank, `[blank id]` in the text, Canvas's scoring algorithm per answer |
| formula | Canvas's `calculated` extension: formula, variables, generated solutions |
| matching, categorization, ordering | Canvas's question types and extensions |
| essay | `response_str` with Canvas's options; grader notes in the metadata |
| file upload | `file_upload_question`, without type or count limits (a warning) |
| stimulus | `text_only_question` |
| feedback | general, correct, incorrect and per-choice `itemfeedback` |
| hot spot, item bank entries | left out, with a warning |

`--qti-version 2.1` writes an IMS QTI 2.1 content package
(`imsmanifest.xml`, an `assessmentTest` and an `assessmentItem` per
question):

| Question | QTI 2.1 |
|---|---|
| multiple choice, true/false | `choiceInteraction`, matched against the correct response |
| multiple answers | `choiceInteraction` with a mapping: each correct choice adds, each wrong one takes away, never below zero |
| numeric | `textEntryInteraction` with `equal`, `gte`/`lte` or `equalRounded` |
| fill in multiple blanks | a `textEntryInteraction` or `inlineChoiceInteraction` per blank; `stringMatch` or `patternMatch` |
| formula | template variables drawn from each variable's range, the answer computed with QTI's math operators |
| matching, categorization | `matchInteraction` |
| ordering | shuffled `orderInteraction`; the end labels become its prompt |
| essay, file upload | `extendedTextInteraction` and `uploadInteraction`, left for a grader |
| stimulus | an item with nothing to answer |
| feedback | `modalFeedback` |
| hot spot, item bank entries | left out, with a warning |

HTML is reduced to the XHTML subset QTI 2.1 allows. What a version cannot
express is a warning, never an error; the README lists the kinds. Canvas
imports QTI 2.1 poorly (text entry becomes an essay, for one): use QTI 1.2
to move a quiz into Canvas.
