# Styles and templates

Three export targets are meant to be looked at: `html`, a page for preview
and print, and `typst` and `latex`, paper exams. This page says how to
choose and change how they look. The first half is for anyone exporting a
quiz. The second half, from [Template reference](#template-reference), is
for people writing their own templates.

What the three targets show, and how to turn Typst and LaTeX source into a
PDF, is in [exporting.md](exporting.md). Every option here is listed in
[cli.md](cli.md), and the rules are in section 15 of
[the specification](spec/quizmd-2.0.md#15-export).

All of these options are refused, with exit status 2, for the other four
targets.

## The three styles

`--style` picks a built-in look. `plain` is the default.

```bash
quizmd export caches.quiz.md --to typst --style exam -o caches.typ
```

| Style | What it is for |
|---|---|
| `plain` | a page to read |
| `exam` | a paper to sit: a line for a name, each question's points at the right |
| `compact` | as much on a page as reads well |

Every style shows the same things in the same order: the heading, the
description, a rule, then the questions, text regions and pools. A
question is headed by its number and its points.

### In Typst

| | `plain` | `exam` | `compact` |
|---|---|---|---|
| Text size | 11pt | 11pt | 9.5pt |
| Page margin | 2cm | 2.2cm | 1.3cm |
| Question head | **1.** *(1 point)* on one line | **1.** at the left, *1 point* at the right | as `plain` |
| Name and ID line | no | yes, under the heading | no |
| Height of a ruled answer line | 0.7cm | 0.8cm | 0.5cm |

All three use A4 paper and number pages as "1 / 2". The heading is
centred: the course and term in small capitals, joined by " · "; the
title in bold; the instructor, date and version on one line; the total in
italics. Choices are lettered (a), (b), (c) after a circle for a
single-answer question or a square for a multiple-answer one. In an
answer key the mark of a correct choice is filled black, and each answer,
feedback or solution is in a grey box with a bold label.

### In LaTeX

| | `plain` | `exam` | `compact` |
|---|---|---|---|
| Class option | `11pt` | `11pt` | `10pt` |
| Page margin | 2cm | 2.2cm | 1.3cm |
| Question head | **1.** *(1 point)* on one line | **1.** at the left, *1 point* at the right | as `plain` |
| Name and ID line | no | yes, under the heading | no |
| Space after a question | `\medskip` | `\bigskip` | `\smallskip` |
| Height of a ruled answer line | 0.7cm | 0.8cm | 0.5cm |

All three use the `article` class with its own page numbers and no
paragraph indent. The heading is centred, with each field on a line of
its own. Choices are items marked with an open circle or square; in an
answer key a correct one is a filled circle or square, and each note is an
indented block with a bold label.

### In HTML

There is no browser in this project's tests. What follows is what the
stylesheets say, not a description of a rendered page.

| | `plain` | `exam` | `compact` |
|---|---|---|---|
| Font | 16px system sans-serif | 12pt Georgia or another serif | 13px system sans-serif |
| Column width | at most 46rem | at most 48rem | at most 60rem |
| Heading | title, then the total in grey italics | centred, with a 2px rule under it; fields in small capitals | title, total and fields on one line |
| Name and ID line | hidden | shown, except in an answer key | hidden |
| Question head | number, then the points in grey italics | number at the left, points at the right, a rule under them | on the same line as the question's first paragraph |
| Description | as text | in a 1px box | as text |
| Choices | one per line | one per line | a grid of columns at least 16rem wide |
| Notes in an answer key | grey background, a bar at the left | a black bar at the left | grey background, less padding |
| Print margins | the browser's | `@page { margin: 2cm }` | `@page { margin: 1.2cm }` |

Shared by all three: a question is not broken across printed pages; a
pool has a dashed border; a text region has a bar at its left; a blank is
an underlined gap at least 6rem wide; a ruled line to write on is 2rem
high (1.4rem in `compact`). When printing, the column takes the full
width of the page.

## Heading fields

The heading can show five fields besides the title and the total:
`course`, `term`, `date`, `instructor` and `version`. Give each with
`--field`, which may be repeated:

```bash
quizmd export caches.quiz.md --to typst --style exam --field course="CS 101" --field term="Winter 2027" --field date=2027-02-12 --field instructor="A. Teacher" -o caches.typ
```

`course` and `term` go above the title. `instructor`, `date` and `version`
go below it, the version as "Version 7". A field you do not give takes no
space. Every style shows them, not only `exam`.

A field's name is lower-case letters and hyphens. You may give fields
other than these five (`--field room=B12`); the built-in styles ignore
them, and a template of your own can show them. A field given an empty
value (`--field version=`) is treated as not given.

## Seeds and versions

Without `--seed`, everything is shown in the order you wrote it. With it,
quizmd shuffles what the quiz says is shuffled:

```bash
quizmd export caches.quiz.md --to typst --style exam --seed 7 -o caches-v7.typ
```

- **What moves.** The choices of a multiple-choice or multiple-answers
  question, and the options of a dropdown blank, in every question whose
  `Shuffle:` is on. That is the question's own `Shuffle:` line, or else
  the quiz's `shuffle_answers`. Nothing else moves: not the questions, not
  True and False, and not the lists of a matching, categorization or
  ordering question, which are sorted whatever the seed.
- **It is deterministic.** The same quiz with the same seed gives the same
  order on every machine and in all three targets. Each question is
  shuffled on its own, from the seed and its place in the quiz, so adding
  a choice to one question does not reorder another. Inserting or removing
  a question does change the shuffle of every question after it.
- **The seed is the version.** `--seed 7` also sets the `version` field to
  `7`, so the heading reads "Version 7". A `--field version=B` of your own
  wins.
- **The answer key matches.** Export again with the same seed and
  `--solutions`, and the key has the choices in the same order as the
  paper:

```bash
quizmd export caches.quiz.md --to typst --style exam --seed 7 --solutions -o caches-v7-key.typ
```

The seed is a whole number from 0 up. It is not the `seed:` of the quiz's
front matter, which chooses the numbers of formula questions; `--seed`
does not change those.

## A stylesheet of your own: `--css`

For `html`, `--css FILE` adds your stylesheet after the built-in one, in
the same `<style>` element, so your rules win where they are as specific.
The page stays one file.

A worked example: a dark page on screen, with print left alone. Save this
as `dark.css`:

```css
/* Light text on a dark page; print stays black on white. */
@media screen {
  body { background: #16181d; color: #e6e6e6; }
  .total, .points, .fields, .choice-note { color: #a0a6b0; }
  .note { background: #23272f; border-left-color: #6ea8fe; }
  pre { background: #23272f; }
  .line, .head { border-bottom-color: #555; }
  .quiz-header { border-bottom-color: #e6e6e6; }
  .student .rule { border-bottom-color: #e6e6e6; }
  .description, .pool { border-color: #777; }
  .text { border-left-color: #555; }
  td, th { border-color: #555; }
  a { color: #6ea8fe; }
}
```

```bash
quizmd export caches.quiz.md --to html --style exam --css dark.css -o caches.html
```

To see the rules you are overriding, print the built-in stylesheet of a
style:

```bash
quizmd template --to css --style exam
```

The classes are listed [below](#html-classes).

## A template of your own: `--template`

A template is the whole of how a target looks. To change more than a
stylesheet can, print the built-in template, save it, change it, and name
it:

```bash
quizmd template --to typst --style exam > exam.typ
```

```bash
quizmd export caches.quiz.md --to typst --template exam.typ -o caches.typ
```

`quizmd template --to` takes `html`, `css`, `typst` or `latex`, and
`--style` chooses which style to print it in (default `plain`). The
comments at the top of each say what the exported quiz gives the template
and what the template must define.

Things to know:

- For `typst` and `latex`, the style is part of the template: its first
  lines are the style's settings. Once you name a template, `--style`
  changes nothing in those two targets.
- For `html`, the page template is the same in every style; the style is
  the stylesheet. `--style` still chooses the stylesheet when you name a
  template.
- quizmd does not check that a template is for the target you export to.
- A template is your own file and is trusted as the command line is. Quiz
  text is not; see [exporting.md](exporting.md#untrusted-quiz-text).

## Setting it once: `quizmd.toml`

Everything above except `--seed` and `--solutions` can be set for a whole
project in `quizmd.toml`, under `[export]`:

```toml
quizmd = "2.0"

[export]
style = "exam"

[export.fields]
course = "CS 101"
term = "Winter 2027"
department = "Department of Computing"

[export.html]
css = "style/dark.css"

[export.typst]
template = "style/exam.typ"

[export.latex]
template = "style/exam.tex"
```

| Key | Same as |
|---|---|
| `export.style` | `--style` |
| `[export.fields]` | one `--field` per entry; a value is text, a number or true/false |
| `export.html.template`, `export.html.css` | `--template` and `--css` with `--to html` |
| `export.typst.template` | `--template` with `--to typst` |
| `export.latex.template` | `--template` with `--to latex` |

Paths in the file are from the root, the directory that holds
`quizmd.toml`. Paths on the command line are as you type them.

The command line wins over the file, one setting at a time: `--style`
replaces `export.style`; a `--field` replaces the field of the same name
and leaves the others; `--template` and `--css` replace the file's for
that target. There is no option to turn a project's template or
stylesheet off for one run.

An unknown key under `[export]`, or a style that is not one of the three,
is an error with exit status 2. The rest of the project file is described
in [cli.md](cli.md) and in section 13 of
[the specification](spec/quizmd-2.0.md#13-the-project-file).

With that file in place, this is all it takes:

```bash
quizmd export caches.quiz.md --to latex --seed 7 -o caches.tex
```

## Template reference

A template has two sides: what quizmd hands it, and what the exported quiz
expects it to provide. If you keep the names and arguments below, you may
change everything they draw.

### HTML

The HTML template is a page with places written `{{name}}`. Spaces inside
the braces are allowed. Print it with:

```bash
quizmd template --to html
```

| Place | Filled with |
|---|---|
| `{{title}}` | the quiz's title, escaped |
| `{{style}}` | the style's stylesheet, then your `--css`; meant for inside a `<style>` element |
| `{{head}}` | when the quiz has math, two `<script>` elements that configure and load MathJax; otherwise nothing |
| `{{class}}` | the classes for `<body>`: `quiz`, `style-plain` or `style-exam` or `style-compact`, and `solutions` in an answer key |
| `{{header}}` | the heading: one `<header class="quiz-header">` element |
| `{{body}}` | the description, questions, text regions and pools, as HTML |
| `{{field.NAME}}` | the value of the field `NAME`, escaped; nothing if it was not given |

Any other name is an error: the export fails with exit status 1 and a
message that lists the places. What is put into a place is not read
again, so quiz text that happens to hold `{{...}}` stays text.

A small example: show a custom field under the heading. In the printed
template, change

```html
{{header}}
```

to

```html
{{header}}
<p class="room">Room {{field.room}}</p>
```

```bash
quizmd export caches.quiz.md --to html --template page.html --field room=B12 -o caches.html
```

#### HTML classes

`{{header}}` is:

| Element | Holds |
|---|---|
| `header.quiz-header` | the whole heading |
| `p.fields` | a row of fields: one above the title (`course`, `term`), one below (`instructor`, `date`, `version`); a row with no field is absent |
| `span.field` | one field; it also has its name as a class, as in `span.field.course` |
| `h1` | the title |
| `p.total` | "16 points", or "16 points — answer key" |
| `p.student` | the name and ID line: two labels in `span`, each followed by `span.rule`; the second rule is also `.short`. Absent in an answer key, and hidden by every built-in style but `exam` |

`{{body}}` uses:

| Class | On | Is |
|---|---|---|
| `description` | `div` | the quiz's description |
| `question` | `section` | one question |
| `head` | `p`, first in a question | the question's number and points |
| `number` | `span` in `.head` | "1." |
| `points` | `span` in `.head` | "(1 point)" |
| `choices` | `ul` | the choices of a multiple-choice, multiple-answers or true/false question |
| `mark` | `span`, first in each choice | ○ or ☐; ● or ☑ on a correct choice in an answer key |
| `correct` | `li` in `.choices` | a correct choice; answer key only |
| `choice-note` | `div` in a choice | the choice's feedback; answer key only |
| `blank` | `span` | a blank: empty, or holding a dropdown's options or, in an answer key, the answers |
| `line` | `div` | one ruled line to write on |
| `list` | `ol` or `ul` | the prompts and answers of a matching question, the categories and items of a categorization question, the items of an ordering question |
| `note` | `div` | an answer, feedback, solution or grader's note, begun by its label in `strong`; answer key only |
| `math` | `span` | LaTeX math between `\(` and `\)`, for MathJax |
| `text` | `section` | a text region; its title, if any, is an `h2` |
| `pool` | `section` | a pool, around its questions |
| `pool-note` | `p`, first in a pool | the sentence that says how many questions a student gets |

Inside these, the quiz's own text is ordinary HTML from Markdown: `p`,
`strong`, `em`, `a`, `img`, `table`, `pre` and `code` (a fenced block with
a language has the class `language-NAME` on its `code`), and so on.

### Typst

Print the template with:

```bash
quizmd template --to typst --style exam
```

The exported file has three parts, in this order.

**1. What quizmd defines for the template.**

```typst
#let quiz-fields = ("course": "CS 101", "version": "7",)
#let quiz-solutions = false
```

| Value | Type | Is |
|---|---|---|
| `quiz-fields` | dictionary of strings | every field given, by name; `(:)` when there are none. A field that was not given is not in it |
| `quiz-solutions` | boolean | `true` in an answer key |

When the quiz has math, a third line imports `mi` from the `mitex`
package. Do not define `mi` yourself.

**2. Your template.** It sets up the page and defines the functions
below. The built-in one begins with `quiz-look`, a dictionary of the
style's settings (`size`, `margin`, `gap`, `line`, `name-line`,
`points-right`), and `quiz-field(name)`, which reads `quiz-fields` and
gives `""` for a field that was not given. Both are the template's own;
the quiz does not use them.

**3. The quiz**, which calls:

| Function | Arguments | Called for |
|---|---|---|
| `quiz-header(title: content, total: content)` | the title; the total as words, such as `[16 points]` | the top of the first page, once |
| `quiz-rule()` | none | the rule after the description |
| `quiz-question(number, points, body)` | an integer; the points as words, such as `[1 point]`; the question as a trailing content block | each question |
| `quiz-choices(multiple: bool, ..choices)` | `multiple` is true for a multiple-answers question; each choice is an array `(correct, letter, body)`: a boolean that is true only in an answer key, a string such as `"a"`, and content | the choices of a question |
| `quiz-lines(n)` | an integer | `n` ruled lines to write on |
| `quiz-blank(body)` | content: `[]` for an empty blank | a blank in the text |
| `quiz-note(label, body)` | a string such as `"Answer"`; content | an answer, feedback or solution; answer key only |
| `quiz-text-title(body)` | content | the title of a text region |
| `quiz-pool(note)` | content: the sentence about the pool | the start of a pool |
| `quiz-pool-end()` | none | the end of a pool |

The quiz's own text uses only Typst's standard functions: `strong`,
`emph`, `strike`, `raw`, `link`, `image`, `list`, `enum`, `table`,
`quote` and `line`.

**Worked example: another font and a boxed heading.** Start from the
`exam` template:

```bash
quizmd template --to typst --style exam > exam.typ
```

Change the text setting, to a font your Typst has (this one is built into
Typst):

```typst
#set text(size: quiz-look.size, font: "New Computer Modern")
```

Replace the definition of `quiz-header` with one that draws the heading
in a box and leaves the name line under it:

```typst
#let quiz-header(title: [], total: []) = {
  let version = if quiz-field("version") != "" { "Version " + quiz-field("version") } else { "" }
  let above = (quiz-field("course"), quiz-field("term")).filter(x => x != "")
  let below = (quiz-field("instructor"), quiz-field("date"), version).filter(x => x != "")
  block(width: 100%, stroke: 1pt, inset: 10pt, radius: 2pt, align(center, {
    if above.len() > 0 { block(below: 0.6em, smallcaps(above.join(" · "))) }
    block(below: 0.6em, text(size: 1.55em, weight: "bold", title))
    if below.len() > 0 { block(below: 0.6em, below.join(" · ")) }
    emph(total)
  }))
  if quiz-look.name-line and not quiz-solutions {
    v(0.8em)
    grid(
      columns: (auto, 3fr, auto, 1fr), column-gutter: 0.5em, align: bottom,
      [Name:], line(length: 100%, stroke: 0.5pt), [ID:], line(length: 100%, stroke: 0.5pt),
    )
    v(0.4em)
  }
}
```

Then export and compile:

```bash
quizmd export caches.quiz.md --to typst --template exam.typ --seed 7 --field course="CS 101" --field term="Winter 2027" -o caches.typ
```

```bash
typst compile caches.typ
```

### LaTeX

Print the template with:

```bash
quizmd template --to latex --style exam
```

**The template is a preamble only.** It starts with `\documentclass` and
ends before `\begin{document}`. quizmd writes `\begin{document}`, the
quiz, and `\end{document}` itself. A template that opens the document
will not compile.

The exported file has three parts, in this order.

**1. What quizmd defines for the template**, before `\documentclass`:

```latex
\newif\ifquizsolutions \quizsolutionsfalse
\makeatletter
\@namedef{quizfield@course}{CS 101}
\@namedef{quizfield@version}{7}
\makeatother
```

| Defined | Is |
|---|---|
| `\ifquizsolutions` | true in an answer key |
| a macro named `quizfield@NAME` | the text of the field `NAME`, escaped, for each field given. A field that was not given has no macro |

**2. Your template.** The built-in one turns those macros into two
commands, and you should keep the lines that define them:

| Command | Does |
|---|---|
| `\quizfield{name}` | the text of the field |
| `\quizwith{name}{A}{B}` | `A` if the field was given, otherwise `B` |

`\quizfield` comes from the template, not from quizmd: a template without
its `\providecommand{\quizfield}` line has no `\quizfield`. The built-in
template also begins with the style's settings: the class option, the
margin, `\ifquiznameline`, `\ifquizpointsright`, `\quizgap` and
`\quizlineheight`. Those are the template's own.

**3. The quiz**, which uses:

| Command or environment | Arguments | Used for |
|---|---|---|
| `\quizheader{title}{total}` | the title; the total as words | the top of the first page, once |
| `\quizrule` | none | the rule after the description |
| `\begin{quizquestion}{number}{points}` | the number; the points as words, such as `1 point` | each question |
| `\begin{quizchoices}` | none | the choices of a question; each begins with one of the next four |
| `\quizradio{letter}` | `a`, `b`, ... | a choice of a single-answer question |
| `\quizradiocorrect{letter}` | | the same, correct; answer key only |
| `\quizbox{letter}` | | a choice of a multiple-answers question |
| `\quizboxcorrect{letter}` | | the same, correct; answer key only |
| `\quizline` | none | one ruled line to write on |
| `\quizblank` | none | an empty blank |
| `\quizfilled{text}` | the text | a blank that holds a dropdown's options or, in an answer key, the answers |
| `\begin{quiznote}{label}` | such as `Answer` | an answer, feedback or solution; answer key only |
| `\quiztexttitle{title}` | the title | the title of a text region |
| `\quizpool{note}` | the sentence about the pool | the start of a pool |
| `\quizpoolend` | none | the end of a pool |

The quiz's own text also needs these from your preamble, all loaded by
the built-in template:

| Needs | For |
|---|---|
| `amsmath`, `amssymb` | math, and the built-in choice marks |
| `graphicx` | `\includegraphics`, for images |
| `ulem` | `\sout`, for struck-out text |
| `hyperref` | `\href` and `\url`, for links |
| `fontenc` with `T1`, `inputenc` with `utf8` | characters such as `<`, `>` and `\|` in text, and UTF-8 source |

Beyond that it uses standard LaTeX: `\textbf`, `\emph`, `\texttt`,
`itemize`, `enumerate`, `quote`, `tabular`, `verbatim` and `flushleft`.

**Worked example: a department line above the heading.** Start from the
`exam` template:

```bash
quizmd template --to latex --style exam > exam.tex
```

In `\quizheader`, add one line after `\begin{center}`. It shows a field
of your own, `department`, over a rule, and nothing when the field is not
given:

```latex
\newcommand{\quizheader}[2]{%
  \begin{center}
  \quizwith{department}{{\large\quizfield{department}}\par\smallskip\hrule\medskip}{}%
  \quizwith{course}{\textsc{\quizfield{course}}\par}{}%
```

The rest of the command stays as it is. Then export and compile:

```bash
quizmd export caches.quiz.md --to latex --template exam.tex --field department="Department of Computing" --field course="CS 101" -o caches.tex
```

```bash
pdflatex -interaction=nonstopmode -halt-on-error caches.tex
```

For an image instead of text, put the file beside `caches.tex` and use
`\includegraphics[height=1.2cm]{logo.png}` in the same place; `graphicx`
is already loaded.
