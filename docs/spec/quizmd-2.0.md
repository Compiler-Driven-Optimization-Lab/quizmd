# quizmd 2.0: the text quiz format

This document is normative. It describes format version 2. The examples in
`tests/conformance/` are part of it: each valid file lists what it must
compile to, each invalid file the diagnostics it must produce.

The 1.x format (text2qti with extensions) is a different grammar, read
only with `--syntax 1`. [Section 17](#17-migration-from-1x) lists every
difference; `quizmd migrate` rewrites a 1.x file.

## 1. Principles

1. A file is safe to compile from an untrusted source: nothing in it is
   executed, and no path leaves the root directory.
2. Structure exists only at column 0 and in `[[...]]`. An indented line is
   always text, and one that reads as a keyword line is an error
   (`keyword-indented`), since its author meant a setting.
3. A column-0 line that is not structure is an error, never text.
4. Every fact has one spelling and one home. A few spellings people
   already type are read as aliases; `quizmd fmt` writes the canonical one.
5. The same source, options and version of quizmd give the same output
   bytes. A later version may write a target differently, to correct what
   an earlier one wrote; the release notes say when one does.
6. Nothing is specific to one learning management system outside a
   namespace that names it (`canvas:` in front matter, `Canvas id:`, a
   `canvas-item` block).

## 2. Files

| Kind | Name | Holds |
|---|---|---|
| quiz | `name.quiz.md` | front matter, a description, questions, text regions, pools, includes |
| questions | `name.question.md` | questions only |
| project | `quizmd.toml` | marks the root directory; shared settings ([section 13](#13-the-project-file)) |

Files are UTF-8. A leading byte order mark is ignored and CRLF is read as
LF. A tab advances to the next multiple of 4 columns.

**The root directory** is the nearest directory, from the file upward,
that holds a `quizmd.toml`; without one it is the file's own directory.
`-C DIR` overrides both: the root is `DIR`, and the project file is
`DIR/quizmd.toml` or none.

**Paths** in `Include:` lines and in links and images are relative to the
file they are written in. A leading `/` means the root. A path that leaves
the root is an error (`path-outside-root`). So is an included file that
is a link to a file outside the root: what a path names is what counts,
not how it is spelled. An included file that is not UTF-8 is an error
(`include-not-utf8`).

## 3. Front matter

Front matter is optional and belongs to quiz files only.

- It exists only if line 1 is `---`, `---yaml` or `---toml`. A bare `---`
  is YAML. It ends at the next line that is exactly `---`.
- `+++` on line 1 is an error that says to write `---toml`
  (`front-matter-fence`); so is any other word after `---`, and a fence
  that is never closed (`front-matter-unclosed`).
- The block must be a mapping. Unknown keys (`unknown-key`, with the
  nearest known key) and null values are errors.
- A `---` line anywhere else in a file is an error (`stray-fence`).

| Key | Type | Meaning |
|---|---|---|
| `quizmd` | integer | optional format version; must be `2` |
| `title` | string | the quiz title |
| `description` | string, Markdown | the quiz instructions; an error if a `Description:` line is also present |
| `shuffle_answers` | boolean | default for each question's `Shuffle:` |
| `show_correct_answers` | boolean | |
| `one_question_at_a_time` | boolean | |
| `allow_backtracking` | boolean | default true |
| `default_points` | number | points of a question with no `Points:` line; default 1 |
| `credit` | `percent` or `points` | the unit of every `Credit:` line ([6.1](#61-multiple-choice)) |
| `seed` | string | changes every generated value ([6.9](#69-formula)) |
| `tags` | list of strings | added to every question's tags |
| `vars` | mapping of name to scalar | defaults for `{{ name }}` ([section 12](#12-variables)) |
| `keep_html_comments` | boolean | default false ([section 10](#10-comments)) |
| `canvas` | mapping | Canvas-only data: `published`, `points_possible`, `grading_type`, `group`, `outcomes`, `due_at`, `unlock_at`, `lock_at`, `settings` |

A quiz needs a title. Without front matter, or without `title` in it, the
title is the text of a level-1 heading (`# Title`) that is the first line
of the body. A quiz with no title from either is an error
(`missing-title`).

## 4. Lines

Every line is one of:

1. **blank**;
2. **indented**: it starts with two or more columns of white space, and
   continues the text of the element above it. One column of indent is an
   error (`indent-one-column`). So is an indented line that is a keyword
   line but for its indent, such as `    Points: 2` under a question
   (`keyword-indented`): it would be text that students read. Text that
   really begins so is written with the colon escaped, `Points\: 2`; code
   blocks, fenced or indented by four columns more, are not looked at;
3. **a column-0 line**, which must be one of the following, decided by
   that line alone:

| Line starts with | It is |
|---|---|
| `<!--` | a comment ([section 10](#10-comments)) |
| `#` to `######`, then a space | a heading. It ends the question above it and is in no export; headings are reserved for sections, so each is a warning (`heading-ignored`), but for the one that is the title (see the title rule above) |
| three or more backticks or tildes | a code fence ([4.2](#42-text)) |
| digits, `.`, white space | a question |
| `*`, one letter, `)`, white space | the correct choice |
| one letter, `)`, white space | a choice |
| `[x]` or `[ ]`, white space | a checkbox, correct or not. `[X]` and `[*]` are read as `[x]`, `[]` as `[ ]` |
| `=`, white space | a numerical answer |
| three or more `_`, alone | an essay response; an alias of `Essay:` |
| words, `:` | a keyword line ([4.1](#41-keyword-lines)) |

Anything else at column 0 is an error. Common near misses have their own
codes and messages: `a.` or `(a)` for a choice (`choice-marker`), `- [x]`
(`list-marker`), a marker with no space after it (`marker-space`), `a) L1 *`
(`correct-mark-position`), a question numbered `1)` (`question-marker`),
a Markdown bullet (`list-marker`), and text that was meant to continue the
line above (`unindented-text`).

### 4.1 Keyword lines

`Keyword:` at column 0, then a value. Keywords come from the closed table
of [section 16](#16-keywords). Matching ignores case; words are separated
by single spaces; the colon follows the last word directly. An unknown
keyword is an error naming the nearest known one (`unknown-keyword`).

A keyword's value has one of three modes:

- **line**: the rest of the line. An indented line after it is an error
  (`value-continued`).
- **block**: Markdown, continued by indented lines ([4.2](#42-text)).
- **none**: the keyword stands alone (`Essay:`, `End pool:`).

Booleans are `true`, `false`, `yes` or `no`, in any case.

### 4.2 Text

Question text, choices, feedback and other block values are
GitHub-flavoured Markdown. Raw HTML passes through. `$...$` is inline
LaTeX; `\$` is a literal dollar sign.

A block is the text on its marker line plus every following line that is
blank or indented, up to the next column-0 line. The indent removed from
the continuation lines is the smaller of the marker line's text column and
the least indent among them, so nested lists and indented code survive.

**A code fence at column 0** inside an open block continues that block:
every line up to the closing fence is taken as written and nothing in it
is structure. This is the one case of column-0 text, there so that code
can be pasted without indenting it. A column-0 fence with no open block is
an error (`fence-outside-text`), except a `canvas-item` fence
([section 11](#11-canvas-items)).

## 5. Questions

```text
1.  Question text.
keyword lines and answer lines, in any order
```

A question line opens a question. Every answer line and keyword line up to
the next question, text region, pool line, include or heading belongs to
it. The number is not used; `quizmd fmt` renumbers. A question-level
keyword with no question open is an error (`keyword-before-question`: "
Points: goes below the question line").

### 5.1 Settings

| Keyword | Value | Questions |
|---|---|---|
| `Title:` | text | all |
| `Points:` | a number from 0 to 1000000; `2 pts` and `2 points` are read as `2` | all but pool members |
| `Key:` | a slug: lower-case letters, digits, `-`; unique in the compiled quiz | all |
| `Tags:` | comma-separated | all |
| `Canvas id:` | the Canvas item this question is | all |
| `Shuffle:` | boolean | multiple choice, multiple answers, dropdown blanks, matching, categorization |
| `Scoring:` | `partial` (default) or `all-or-nothing` | multiple answers, matching |
| `Min words:`, `Max words:` | integer | essay |
| `Word count:`, `Spell check:`, `Rich text:` | boolean | essay |
| `Max files:` | integer | file upload |

Each may appear once per question (`duplicate-keyword`). One on a question
of a type it does not apply to is an error that names the type
(`setting-not-applicable`).

### 5.2 Type

The type follows from the answer lines. A question has exactly one family
of them (`mixed-answers`) and must have one (`no-response`).

| Lines | Type | `check` name |
|---|---|---|
| `a)` and one `*a)` | multiple choice | `multiple-choice` |
| `True or false:` | true/false | `true-false` |
| `[x]`, `[ ]` | multiple answers | `multiple-answers` |
| `Answer:` | short answer | `short-answer` |
| `=` | numerical | `numerical` |
| `[[...]]` in the text | fill in the blanks | `fill-in-blanks` |
| `Essay:` | essay | `essay` |
| `Upload:` | file upload | `file-upload` |
| `Formula:` and `Var:` | formula | `formula` |
| `Match:` | matching | `matching` |
| `Category:` and `Item:` | categorization | `categorization` |
| `Order:` | ordering | `ordering` |

### 5.3 Feedback and notes

| Keyword | Meaning |
|---|---|
| `Feedback:` | directly after a choice or checkbox (blank lines, comments and that choice's `Credit:` line aside): feedback for that choice. Directly after the question's own text, or in a question that has no choices: general feedback. Anywhere else in a question with choices it is an error (`feedback-position`), since it reads as either |
| `General feedback:` | general feedback, wherever it is written |
| `If correct:` | shown on a correct answer |
| `If incorrect:` | shown on an incorrect answer |
| `Grader notes:` | essay and file upload: notes for the grader |
| `Solution:` | a worked solution, for answer keys and previews; never sent to students |

All are blocks. Each target takes one (`duplicate-keyword`).

## 6. Question types

### 6.1 Multiple choice

```text
1.  Which level is closest to the core?
Points: 2
*a) L1
Feedback: Right, L1 is per core.
b)  L2
Credit: 50%
c)  DRAM
General feedback: Think about latency.
```

Two or more choices and at most 26, one for each letter, in any question
with choices; exactly one marked `*` (`choice-count`, `correct-count`).
The letters are not used.

**Partial credit.** A `Credit:` line directly after a choice gives that
choice's worth: `Credit: 50%` (of the question's points, 0 to 100) or
`Credit: 1 point` (`points` and `pts` are read too; at most the question's
points). The correct choice is worth everything and the others nothing
unless they say otherwise. A quiz uses one unit: `credit:` in front matter
names it, and otherwise the first `Credit:` line in the quiz decides. A
line in the other unit is an error naming both lines (`credit-unit`). The
unit is always written (`credit-syntax`). Negative credit, and credit on
any other question type, are errors.

### 6.2 True/false

```text
2.  DRAM keeps its contents without power.
True or false: false
```

Two choices that happen to read True and False are an ordinary multiple
choice question.

### 6.3 Multiple answers

```text
3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2
Scoring: all-or-nothing
```

Two or more checkboxes, at least one `[x]`.

### 6.4 Short answer

```text
4.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community
```

One accepted answer per line, plain text, matched without regard to case.

### 6.5 Numerical

```text
5.  AMAT in ns?
=   6 +- 0.5
```

| Form | Accepts |
|---|---|
| `= 5` | exactly 5 |
| `= 5 +- 0.1` | 4.9 to 5.1 |
| `= 5 +- 10%` | within 10% |
| `= [2, 8]` | 2 to 8 |
| `= 1.345 sig 4` | 1.345 to 4 significant digits |
| `= 1.35 dp 2` | 1.35 to 2 decimal places |

`+/-` and `±` are read as `+-`. Several `=` lines are alternatives. A
number is an optional sign, digits, an optional fraction and an optional
exponent; anything after it but the forms above is an error
(`numeric-syntax`), a unit included.

### 6.6 Fill in the blanks

```text
6.  Lines are [[64 | sixty-four]] bytes and the policy is [[select: *LRU | FIFO]].
```

See [section 7](#7-blanks).

### 6.7 Essay

```text
7.  Explain write-back caching.
Essay:
Max words: 300
Grader notes: Look for the dirty bit and deferred writes.
```

### 6.8 File upload

```text
8.  Upload your patch.
Upload: pdf, zip
```

`Upload:` alone accepts any file; otherwise it lists the extensions
accepted.

### 6.9 Formula

```text
9.  What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100
Variants: 5
Tolerance: 1%
```

- `Var: NAME from MIN to MAX`, optionally `, D decimals`; without it the
  variable takes whole numbers. A name is ASCII letters and `_`, and may
  not be a constant or function of the expression language.
- `Variants: N` is how many solutions are generated (default 10).
  `Tolerance: 1%` or `Tolerance: 0.01` is the margin (default: exact).
  `Display: scientific` shows solutions in scientific notation.
- In the question text a variable is written as a code span holding
  exactly its name. A span in double backticks is always literal code.
- A formula that uses a name with no `Var:` is an error
  (`formula-undeclared`); so is a `Var:` the formula does not use
  (`formula-unused`).
- The expression language: numbers; `+ - * /`; `^`, right-associative and
  binding tighter than a unary minus; parentheses; no implied
  multiplication; `pi` and `e`; `sqrt abs ln log exp sin cos tan asin acos
  atan pow min max round floor ceil`. `log` is base 10. Angles are in
  radians.
- Generated values depend only on the quiz's `seed`, the `Var:` lines and
  the formula, so rewording or moving a question does not change them.

### 6.10 Matching

```text
10. Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Distractor: 1 s
```

One pair per line. The separator is the first `->` with white space on
both sides (`→` is read too), so `p->next` is ordinary text. A line with no
such arrow is an error (`match-arrow`). Both sides are plain text.
`Distractor:` adds a wrong answer.

### 6.11 Categorization

```text
11. Classify each component.
Category: Hardware
Item: TLB
Item: L1 cache
Category: Software
Item: Scheduler
Distractor: Coffee
```

Each `Item:` belongs to the `Category:` above it. A category with no item
(`empty-category`) and an item with no category (`item-outside-category`)
are errors. Text is plain. `Distractor:` adds an item of no category.

### 6.12 Ordering

```text
12. Order from fastest to slowest.
Order: L1 **cache**
Order: L2 cache
Order: DRAM
Top label: Fastest
Bottom label: Slowest
```

Two or more `Order:` lines, written in the correct order. Each is a block.

## 7. Blanks

`[[...]]` in question text makes a blank. It is not looked for in code
spans, code blocks (fenced, or indented by four columns after a blank
line), math or comments. `\[[` is a literal `[[`. A blank ends at the
first `]]` that is not followed by another `]`. A `[[` that directly
follows a letter or a digit, as the index in `m[[1]]` does, is an error
(`blank-in-word`): put a space before a blank, or write `\[[`.

| Form | Accepts |
|---|---|
| `[[64]]` | the text, without regard to case |
| `[[64 \| sixty-four]]` | either answer; alternatives are split at `\|` and trimmed |
| `[[exact: a \| b]]` | the text as written: no splitting, no mode |
| `[[contains: hits]]` | an answer containing the text |
| `[[close 2: config.py]]` | an answer within 2 edits |
| `[[regex: p]]` | a regular expression, taken as written |
| `[[select: *LRU \| FIFO]]` | a dropdown; two or more options, exactly one marked `*` |

A mode is one of those words and a colon; the space after it may be left
out. Any other single word followed by a colon and a space is an error
(`blank-mode`), so that a mistyped or imagined mode (`[[numeric: 5]]`) is
not taken for an answer that no student would type; an answer that really
begins so is written `[[exact: Note: 3]]`. A colon with no space after it
is part of the answer: `[[std::move]]`, `[[a:b]]`. An alternative that
begins with `*` is an error (`blank-select`), as it is a dropdown without
its `select:`. In a blank `\|` is a literal bar. An empty blank or
alternative is an error (`blank-empty`). A question with blanks takes no
other answer lines.

## 8. Pools and includes

### 8.1 Includes

```text
Include: bank/caches/amat.question.md
Include: bank/caches/amat.question.md#miss-rate
Include: bank/caches/*.question.md
```

An `Include:` line stands for the questions of a question file. With
`#key` it stands for the one question of that file with that `Key:`. With
`*` in the file name it stands for every matching file, in sorted order;
`quizmd` prints the files a pattern resolved to on every build. A question
file may not include. Errors: `include-not-found`, `include-not-question-file`,
`include-key-not-found`, `include-empty-glob`, `include-nested`.

**A bank is a directory of question files.** It has no file of its own.

### 8.2 Pools

```text
Pool: Cache arithmetic
Pick: 2
Points each: 1
Include: bank/caches/*.question.md

1.  Which level is largest?
a)  L1
*b) DRAM
End pool:
```

Each student gets `Pick:` (default 1) of the pool's members, each worth
`Points each:` (default: `default_points`). Members are questions and
includes. A member may not carry `Points:` (`pool-points`). Pools do not
nest, hold no text regions, and exist in quiz files only. A pool that
picks more than it holds (`pool-pick`) or is never closed
(`pool-unclosed`) is an error. `Pick:` and `Points each:` follow `Pool:`
directly.

## 9. Description and text regions

```text
Description: Answer **every** question.

    Calculators are allowed.
```

`Description:` is the quiz's instructions, a block. It comes before the
first question.

```text
Text: Read the trace in the handout before answering the next two questions.
Title: Trace
```

`Text:` is a passage shown between questions. It takes `Title:`, `Key:`
and `Canvas id:`.

## 10. Comments

A line starting with `<!--` begins a comment, which runs to the first
`-->`; that must end its line (`comment-trailing`). Everything inside is
ignored. One that is never closed is an error (`comment-unclosed`).

An HTML comment inside text is removed before export, so that notes do
not reach students: in the text of a question, a choice or feedback, in
the value of a keyword line (`Match:`, `Answer:`, `Title:` and the
others), and in the `description` of the front matter.
`keep_html_comments: true` keeps them.

## 11. Canvas items

````text
```canvas-item
entry_type: Item
...
```
````

A column-0 fenced block holding one Canvas New Quizzes item as YAML, for
what the format cannot say (a hot spot question). Canvas targets carry it;
others leave it out and report that.

## 12. Variables

`{{ name }}` in a front matter string is replaced by the value of `name`
from, in rising precedence: `[vars]` of the project file, `vars` in front
matter, `--var name=value`. A name is letters, digits and `_`. An unknown
name is an error listing the known ones (`unknown-variable`). There is no
other template syntax, and question text is never substituted.

## 13. The project file

`quizmd.toml` marks the root directory. Every key is optional. An unknown
key is an error.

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
course = "CS 229"
term = "Winter 2027"

[export.html]
css = "style/quiz.css"

[export.typst]
template = "style/exam.typ"
```

`quizmd` is the version of the format the project is written for, as
`"major.minor"`. A project written for a later minor version than the
tool at hand, or for another major version, is refused with that reason,
before any of its keys is read: a key that 2.1 adds then says so in 2.0
instead of being called unknown.

`[export]` is how the `html`, `typst` and `latex` targets look
([section 15](#15-export)); its paths are from the root.

`[canvas.files]` gives the addresses of `file:name` links, and
`course_id` the course of `page:slug` links; both link forms are Canvas's.
Command-line options override the file.

## 14. Diagnostics

A diagnostic has a code (the names in this document), a severity
(`error` or `warning`), a file, a line and a message. All the errors of a
file are reported in one run; after an error the parser resumes at the
next question line. A file that parses is then compiled, and that goes on
past a mistake too: every setting of the front matter and every text of
every question that cannot be compiled is reported, at the line of its
question (`link` for a `file:` or `page:` link that has no address, `blank-misplaced`, `distractor-is-answer`,
`formula-no-value`, `template`, `front-matter`). `--message-format json` prints one JSON object per
line with those fields.

Warnings: `choice-letters` (letters not a, b, c in order),
`numeric-looking-answer` (every `Answer:` is a number: "did you mean
`= 42`?"), `formula-variable-unused-in-text`, `heading-ignored`, `image-alt` (an image with no
alternative text), `points-mismatch` (`canvas.points_possible` differs from
the sum).

## 15. Export

`quizmd export FILE --to TARGET -o OUT`

| Target | Output |
|---|---|
| `qti-1.2` | QTI 1.2 as Canvas reads it, a zip |
| `qti-2.1` | IMS QTI 2.1, a zip |
| `canvas-yaml` | the quiz as the Canvas New Quizzes API describes it |
| `json` | the quiz as parsed: the neutral model (unstable in 2.0) |
| `html` | a page for preview and print |
| `typst`, `latex` | a paper exam |

`html`, `typst` and `latex` take `--solutions`, which adds the answers,
feedback and solutions, and these, each of which `[export]` in the
project file can also set:

| Option | Does |
|---|---|
| `--style plain\|exam\|compact` | the built-in look: a page to read; a paper to sit, with the course above the title, a line for a name and each question's points at the right; or as much on a page as reads well |
| `--field name=value` | a field of the heading: `course`, `term`, `date`, `instructor`, `version`. A name is lower-case letters and hyphens; a template of one's own may use any |
| `--seed N` | shuffles what the quiz says is shuffled (the choices and dropdown options of a question whose `Shuffle:` is on, by its own line or by `shuffle_answers`), the same way for the same `N`, in the paper and in its answer key. `N` is also the `version` field, unless one is given. Without it, everything stands in the order written |
| `--template FILE` | a template in place of the style's. `quizmd template --to html\|css\|typst\|latex [--style S]` prints the built-in one, whose opening comments say what an export gives it and what it must define |
| `--css FILE` | `html` only: a stylesheet added after the style's own |

A template is the whole of how a target looks. The HTML one is a page
with places written `{{name}}`: `title`, `style`, `head`, `class`,
`header`, `body` and `field.NAME`; any other is an error (`template`). The
Typst and LaTeX ones define the functions and commands that the exported
quiz calls (`quiz-question`, `quiz-choices`, `\quizheader`, ...). A
template is trusted as the command line is: it is the author's own file,
not part of a quiz.

These three show the quiz as a student would read it on paper. Blanks are
ruled lines; a formula question shows its first generated variant; the
items of an ordering question and the answers of a matching question are
listed in alphabetical order, so that the order written gives nothing
away; the members of a pool are all shown, between two rules and under a
sentence that says how many each student gets. Math stays LaTeX: the HTML
page loads MathJax for it and the Typst source imports the `mitex` package
when a quiz has any. An image that is a file is referred to by its path
from the quiz's own directory, whichever file it is written in.

**Quiz text is text in what quizmd itself shows.** A quiz may come from
someone else, and so may a question file it includes, so the targets that
are read directly, `html`, `typst` and `latex`, do not let its text act.
The QTI targets and `canvas-yaml` carry a quiz's HTML to the system that
imports it, which decides what it shows: they are not sanitised.

- The HTML page keeps the HTML a quiz holds only as far as it shows
  text. Scripts, event handlers and links other than `http`, `https` and
  `mailto` are removed, and MathJax runs with its `safe` extension.
- In Typst and LaTeX, the text of a quiz, the code it quotes and the
  addresses of its links are written so that they are read as text. An
  image whose path holds a character that is markup there is shown as
  `[image: alt]`.
- Math is LaTeX, and LaTeX is a programming language. Math that uses a
  command to read or write files, to define commands or to run programs
  (`\input`, `\write`, `\def`, `\csname` and their like) is shown as its
  source in the paper targets. That stops the plain cases; it does not
  make TeX a sandbox, so compile LaTeX from a quiz you do not trust
  without `-shell-escape`, which is TeX's default.

**What a target cannot hold.** Each exporter writes only constructs it is
known to hold. Anything else is left out and reported as a warning with
the item, the construct and the target; the rest is written. `--strict`
makes any such warning, an omission or an approximation, fail the export
with nothing written. The total a target states is the total of what it
writes: a target that leaves pools out does not count them.

**What every target carries.** A question's `Shuffle:` and the quiz's
`shuffle_answers` are written wherever the target has a place for them:
per question in both QTI targets (in QTI 2.1 a matching question shuffles
its answers and keeps its prompts in order), in `canvas-yaml` and in
`json`; the paper targets apply them with `--seed`. In QTI 2.1,
`allow_backtracking: false` is `navigationMode="linear"` and
`one_question_at_a_time: true` is `submissionMode="individual"`.

**Identifiers.** In the QTI targets a question with a `Key:` is named by
its key, and its choices are named from it: it stays the same item when questions
are added, removed or moved around it, and when its text is reworded. A
question without one is named by its place in the quiz.

| Construct | qti-1.2 | qti-2.1 | html, typst, latex |
|---|---|---|---|
| the twelve question types | yes | yes | yes |
| text region | yes | yes | yes |
| pool | no | yes | all members, marked |
| `canvas-item` | no (hot spot) | no | no |
| upload type and count limits | dropped | dropped | the types are shown |
| blank within an edit distance | yes | as an exact match | shown |
| blank by regular expression | yes | if XML Schema can express it | shown |

## 16. Keywords

| Where | Keywords |
|---|---|
| quiz | `Description`, `Include`, `Pool`, `Pick`, `Points each`, `End pool`, `Text` |
| question: settings | `Title`, `Points`, `Key`, `Tags`, `Canvas id`, `Shuffle`, `Scoring`, `Min words`, `Max words`, `Word count`, `Spell check`, `Rich text`, `Max files` |
| question: answers | `True or false`, `Answer`, `Essay`, `Upload`, `Formula`, `Var`, `Variants`, `Tolerance`, `Display`, `Match`, `Distractor`, `Category`, `Item`, `Order`, `Top label`, `Bottom label`, `Credit` |
| question: feedback | `Feedback`, `General feedback`, `If correct`, `If incorrect`, `Grader notes`, `Solution` |

Line mode: `Title`, `Points`, `Key`, `Tags`, `Canvas id`, `Shuffle`,
`Scoring`, the word and file limits, `True or false`, `Answer`, `Upload`,
`Formula`, `Var`, `Variants`, `Tolerance`, `Display`, `Match`,
`Distractor`, `Category`, `Item`, `Top label`, `Bottom label`, `Credit`,
`Include`, `Pool`, `Pick`, `Points each`. None: `Essay`, `End pool`. Block:
the rest.

## 17. Migration from 1.x

`quizmd migrate FILE` prints the 2.0 form of a 1.x file; `--write`
replaces the file. It keeps comments and blank lines. A file that is
already 2.0 is left as it is, and said to be.

| 1.x | 2.0 |
|---|---|
| `Quiz title:`, `Quiz description:` | front matter `title`; `Description:` |
| `Shuffle answers:`, `Show correct answers:`, `One question at a time:`, `Can't go back:` | front matter `shuffle_answers`, `show_correct_answers`, `one_question_at_a_time`, `allow_backtracking` (inverted) |
| `instructions`, `published`, `points_possible`, `grading_type`, `group`, `outcomes`, `due_at`, `unlock_at`, `lock_at`, `quiz_settings` in front matter | `description`; the rest under `canvas:` (`quiz_settings` becomes `settings`) |
| `Title:`, `Points:` above a question | below the question line |
| `Id:` | `Canvas id:` |
| a `---` settings block above a question | keyword lines: `Shuffle:`, `Scoring:`, `Min words:`, ... |
| `answer_points: {b: 1}` | `Credit: 1 point` under the second choice |
| `...` after a choice; elsewhere | `Feedback:`; `General feedback:` |
| `+`, `-` | `If correct:`, `If incorrect:` |
| `!` | `Grader notes:` on an essay or upload, `Solution:` elsewhere |
| `*   answer` | `Answer: answer` |
| `[*]` | `[x]` |
| `____`, `^^^^ pdf` | `Essay:`, `Upload: pdf` |
| choices `True` and `False` | `True or false: true` |
| `1)`, `2)` | `Order:` lines |
| `Category:` with indented items | `Category:` and `Item:` lines |
| `[[~2: x]]` | `[[close 2: x]]` |
| `[[a \| b]]` (one answer containing a bar) | `[[exact: a \| b]]` |
| `Var: F [0, 1] 2` | `Var: F from 0 to 1, 2 decimals` |
| `Answers: 10 +- 1% sci` | `Variants: 10`, `Tolerance: 1%`, `Display: scientific` |
| `Text title:` and `Text:` | `Text:` then `Title:` |
| `%` and `COMMENT` ... `END_COMMENT` | `<!-- -->` |
| `{{ .Vars.name }}` | `{{ name }}` |
| ```` ```item ```` | ```` ```canvas-item ```` |
| `Include: path` from the root | `Include: /path` |

Two things change without a change of spelling: an HTML comment inside
question text no longer reaches students, and formula solutions are
generated from a different seed, so their values differ from 1.x.

## 18. Not in 2.0

Picking pool members by tag; exporting a bank on its own; sections and
passages that own questions; units; credit on numerical and checkbox
answers; case-sensitive matching; derived variables; variables in
question text; packaging images into the zip; importers.
