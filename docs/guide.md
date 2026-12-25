# Writing quizzes

A quiz is a plain text file named `name.quiz.md`. You write questions in it
with a few markers and keywords, check it with `quizmd check`, and export
it with `quizmd export`. This guide teaches the format by example. The exact
rules are in the [specification](spec/quizmd-2.0.md); where this guide is
brief, the specification decides.

Related documents: [cli.md](cli.md) for the commands,
[exporting.md](exporting.md) for the output formats,
[styling.md](styling.md) for how exports look, and
[diagnostics.md](diagnostics.md) for every error and warning.

## A first quiz

Save this as `caches.quiz.md`:

```text
---
title: Cache basics
---

1.  Which level of the hierarchy is closest to the core?
*a) L1
b)  L2
c)  DRAM

2.  DRAM keeps its contents without power.
True or false: false

3.  How many bits address a 4 KiB page?
=   12
```

Check it:

```console
$ quizmd check caches.quiz.md
caches.quiz.md: ok (3 items, 3 points)
```

Look at it:

```console
$ quizmd export caches.quiz.md --to html -o caches.html
```

Open `caches.html` in a browser. Add `--solutions` to see the answers
marked. `check` exits with status 0 when the quiz is valid and 1 when it has
errors, and it reports every error in the file in one run.

## The shape of a file

A quiz file has, in order: optional front matter, an optional description,
then questions. Text regions, pools and includes (all covered below) go
among the questions.

### Front matter

Front matter is a block of settings at the very top. It starts with `---`
on line 1 and ends at the next line that is exactly `---`. It is YAML:

```text
---
title: "Quiz 3: Caches"
description: Answer **every** question. You have one attempt.
shuffle_answers: true
default_points: 2
tags: [week-3, caches]
---

1.  DRAM keeps its contents without power.
True or false: false
```

If you prefer TOML, open the block with `---toml`. It still closes with
`---`:

```text
---toml
title = "Quiz 3: Caches"
shuffle_answers = true
default_points = 2
tags = ["week-3", "caches"]
---

1.  DRAM keeps its contents without power.
True or false: false
```

`+++` is not read. It is an error (`front-matter-fence`) whose message tells
you to write `---toml`.

The keys you are most likely to use:

| Key | Meaning |
|---|---|
| `title` | the quiz title |
| `description` | the instructions shown with the quiz, as Markdown |
| `default_points` | points for a question with no `Points:` line; 1 if you leave it out |
| `shuffle_answers` | `true` or `false`; the default for each question's `Shuffle:` |
| `tags` | a list of tags added to every question |
| `seed` | a string; changing it changes the numbers generated for formula questions |
| `vars` | values for `{{ name }}` (see [Variables](#variables)) |

The specification lists the rest. A key that is not in its list is an error
(`unknown-key`), so a typo does not pass unnoticed.

### The title

Every quiz needs a title. Give it as `title` in the front matter, or leave
the front matter out and make the first line of the file a level-1 heading:

```text
# Quiz 3: Caches

Description: Answer **every** question.

    Calculators are allowed.

1.  DRAM keeps its contents without power.
True or false: false
```

Other headings (`## Part one`) are allowed at the left margin, but they are
in no export and each one draws a `heading-ignored` warning. To show
something to students between questions, use a `Text:` region.

### The description

The description is the quiz's instructions. Write it as `description` in
the front matter or as a `Description:` line before the first question, as
above. Use one or the other; both together is an error.

## The line rules

Three rules cover almost everything.

1. **Structure starts at the left margin.** A question (`1.`), a choice
   (`a)`), a checkbox (`[x]`), a numerical answer (`=`) and a keyword line
   (`Points: 2`) all begin in the first column.
2. **Continuation text is indented by two or more spaces.** A line indented
   that far continues the text above it: more of the question, of a choice,
   of feedback.
3. **A keyword line is `Keyword: value`.** Keywords come from a fixed list.
   Case does not matter; the colon follows the last word directly.

A line at the margin that is none of those is an error, never text. That is
deliberate: a slip is reported instead of quietly becoming part of a
question.

Question numbers are not used, and neither are choice letters. Write `1.`
everywhere if you like; `quizmd fmt` renumbers and re-letters.

### What these rules catch

This file has one mistake per question:

```text
---
title: Line mistakes
---

1.  Which level is closest to the core?
    Points: 2
*a) L1
b)  L2

2.  Which are caches?
- [x] L1D
[ ] TLB

3.  Which level is largest?
a. L1
*b) DRAM

4.  A question whose text
runs on without an indent.
*a) yes
b)  no

5.  Which kinds of locality are there?
- spatial
*a) two
b)  three

6.  Is L1 smaller than L2?
Point: 2
*a) yes
b)  no
```

`quizmd check` prints:

```console
mistakes.quiz.md:6: error[keyword-indented]: Points: is indented, so it would be text that students read and not a setting; start the line at the margin, or write Points\: if it is text
mistakes.quiz.md:11: error[list-marker]: a checkbox starts the line: write [x] or [ ] without the list marker before it
mistakes.quiz.md:15: error[choice-marker]: a choice is written a) and the correct one *a)
mistakes.quiz.md:19: error[unindented-text]: this line is not a question, an answer or a keyword; indent it by two spaces or more if it continues the text above
mistakes.quiz.md:24: error[list-marker]: a list item at the start of a line is not part of the text above; indent it by two spaces or more, or write a choice as a) or [ ]
mistakes.quiz.md:29: error[unknown-keyword]: unknown keyword Point: (did you mean Points:?)
```

Each message says what to change. Two more that new authors meet: a line
indented by exactly one space is an error (`indent-one-column`), and a
setting written above its question instead of below it is an error
(`keyword-before-question`).

## Question types

The type of a question follows from its answer lines. You never name the
type. A question has one kind of answer; mixing two kinds is an error
(`mixed-answers`), and having none is an error (`no-response`).

### Multiple choice

Choices are `a)`, `b)`, and so on. Mark the one correct choice with `*`
before its letter.

```text
1.  Which level is closest to the core?
Points: 2
*a) L1
Feedback: Right, each core has its own L1.
b)  L2
Credit: 50%
Feedback: Close. L2 is the next level out.
c)  DRAM
General feedback: Think about latency.
```

A `Feedback:` line directly under a choice belongs to that choice.

A `Credit:` line directly under a choice gives partial credit for it.
`Credit: 50%` is half of the question's points. You can write points
instead (`Credit: 1 point`), but a quiz uses one unit throughout, and the
unit is always written. The correct choice is worth everything and the
others nothing unless a `Credit:` line says otherwise.

A question needs two or more choices and exactly one `*`. For several
correct choices, use checkboxes.

### True/false

```text
1.  DRAM keeps its contents without power.
True or false: false
If correct: Yes, it is volatile.
If incorrect: DRAM must be refreshed.
```

### Multiple answers

Checkboxes: `[x]` for a correct choice, `[ ]` for an incorrect one. At
least two boxes and at least one `[x]`.

```text
1.  Which of these are caches?
[x] L1D
[ ] The scheduler
[x] The TLB
Scoring: all-or-nothing
```

`Scoring:` is `partial` (the default) or `all-or-nothing`.

### Short answer

One accepted answer per `Answer:` line. Answers are plain text, matched
without regard to case.

```text
1.  What does the T in TLB stand for?
Answer: translation
Answer: translate
```

If every answer is a number, `check` warns (`numeric-looking-answer`) and
asks whether you meant a numerical question.

### Numerical

An `=` line gives a number to accept. Several `=` lines are alternatives.

```text
1.  How many bits address a 4 KiB page?
=   12

2.  What is the average memory access time, in ns?
=   6 +- 0.5

3.  How many ways does the cache have? Either design is accepted.
=   4
=   8
```

| Form | Accepts |
|---|---|
| `= 12` | exactly 12 |
| `= 6 +- 0.5` | 5.5 to 6.5 |
| `= 4 +- 10%` | within 10% of 4 |
| `= [16, 128]` | 16 to 128 |
| `= 1.345 sig 4` | 1.345 to 4 significant digits |
| `= 1.35 dp 2` | 1.35 to 2 decimal places |

`+/-` and `±` are read as `+-`. A unit is an error (`numeric-syntax`): write
`= 6` and put "in ns" in the question.

### Fill in the blanks

A blank is `[[answer]]` inside the question text. A question with blanks
has no answer lines.

```text
1.  A cache line is [[64 | sixty-four]] bytes and the usual replacement
    policy is [[select: *LRU | FIFO | random]].
Shuffle: true

2.  The bit that marks a modified line is the [[dirty]] bit.

3.  A miss on first use is a [[contains: cold]] miss.

4.  The simulator reads its settings from [[close 2: config.py]].

5.  Write 64 in hexadecimal: [[regex: ^0x40$]].
```

The forms:

- `[[dirty]]` accepts that text, without regard to case.
- `[[64 | sixty-four]]` accepts either. Alternatives are separated by `|`.
- `[[contains: cold]]` accepts any answer that contains the text.
- `[[close 2: config.py]]` accepts an answer within 2 edits of the text.
- `[[regex: ^0x40$]]` accepts an answer matching the regular expression.
- `[[select: *LRU | FIFO | random]]` is a dropdown: two or more options,
  exactly one marked `*`.
- `[[exact: ...]]` accepts the text exactly as written, with no splitting
  at `|` and no mode word.

`contains`, `close`, `regex`, `select` and `exact` are the only mode words.
Any other single word followed by a colon and a space is an error
(`blank-mode`), so an invented mode such as `[[numeric: 5]]` is caught.

The escapes, for when your text collides with the syntax:

```text
1.  The C operator for bitwise or is [[\|]] and for logical or is [[exact: ||]].

2.  The ratio of hits to misses is [[exact: Ratio: 3]].

3.  In R, \[[ indexes a list. The function that returns its length is [[length]].
```

- `\|` inside a blank is a literal bar.
- `[[exact: ...]]` is for an answer that contains bars or that begins with
  a word and a colon.
- `\[[` in the text is a literal `[[`, not a blank.

A colon with no space after it is part of the answer, so `[[std::move]]`
needs no escape. Blanks are not looked for in code spans, code blocks or
math. A `[[` directly after a letter or digit, as in `m[[1]]`, is an error
(`blank-in-word`): put a space before a blank, or write `m\[[1]]` for the
brackets themselves.

### Essay

```text
1.  Explain write-back caching.
Points: 4
Essay:
Min words: 50
Max words: 300
Grader notes: Look for the dirty bit and deferred writes.
Solution: A write-back cache marks the line dirty and writes it to
    memory only when the line is evicted.

2.  Describe one cause of a conflict miss.
____
```

`Essay:` stands alone. A line of three or more underscores means the same.

### File upload

```text
1.  Upload your trace and your report.
Upload: pdf, zip
Max files: 2

2.  Upload anything else you want graded.
Upload:
```

`Upload:` lists the accepted file extensions; alone, it accepts any file.

### Formula

A formula question gives each student different numbers. Declare each
variable with `Var:` and write the answer as a `Formula:`. In the question
text, a variable is a code span holding exactly its name.

```text
1.  What is the speedup when a fraction `F` of the work runs on `n` cores?
Formula: 1 / (1 - F + F / n)
Var: F from 0.1 to 0.9, 2 decimals
Var: n from 2 to 16
Variants: 5
Tolerance: 1%
```

- `Var: NAME from MIN to MAX` takes whole numbers; add `, D decimals` for
  fractions.
- `Variants:` is how many sets of values are generated (10 if left out).
- `Tolerance:` is the accepted margin, as `1%` or `0.01` (exact if left
  out).

The formula language has `+ - * / ^`, parentheses, `pi`, `e` and the usual
functions (`sqrt`, `ln`, `log`, `sin`, `min`, `max`, `round` and others;
the specification has the list). There is no implied multiplication: write
`2 * x`, not `2x`. Every name in the formula needs a `Var:` line
(`formula-undeclared`), and every `Var:` must be used in the formula
(`formula-unused`).

### Matching

One pair per `Match:` line, as `prompt -> answer`. The arrow needs a space
on each side. `Distractor:` adds a wrong answer.

```text
1.  Match each level to its typical latency.
Match: L1 -> 1 ns
Match: L3 -> 40 ns
Match: DRAM -> 100 ns
Distractor: 1 s
Shuffle: true
```

### Categorization

Each `Item:` belongs to the `Category:` above it. `Distractor:` adds an
item that belongs to no category.

```text
1.  Classify each component.
Category: Hardware
Item: TLB
Item: L1 cache
Category: Software
Item: Scheduler
Distractor: Coffee
```

### Ordering

Two or more `Order:` lines, written in the correct order.

```text
1.  Order from fastest to slowest.
Order: L1 cache
Order: L2 cache
Order: DRAM
Top label: Fastest
Bottom label: Slowest
```

## Settings and feedback

Settings are keyword lines below the question line. Each may appear once
per question.

```text
1.  Which level is closest to the core?
Title: Closest level
Points: 2
Key: closest-level
Tags: caches, recall
Shuffle: false
*a) L1
b)  L2
c)  DRAM
```

| Keyword | Meaning |
|---|---|
| `Title:` | a name for the question |
| `Points:` | what the question is worth; without it, `default_points` |
| `Key:` | a name for the question that stays the same when you move or reword it: lower-case letters, digits and hyphens, unique in the quiz |
| `Tags:` | comma-separated tags |
| `Shuffle:` | `true` or `false` (or `yes`, `no`); overrides `shuffle_answers` for this question |

`Shuffle:` applies to multiple choice, multiple answers, fill in the blanks
(its dropdowns), matching and categorization. A setting on a question type
it does not apply to is an error (`setting-not-applicable`). So is
`Max words:` on anything but an essay, for example.

### Feedback

| Keyword | Shown |
|---|---|
| `Feedback:` | under a choice: for that choice. See the position rule below |
| `General feedback:` | for the question as a whole, wherever you write it |
| `If correct:` | on a correct answer |
| `If incorrect:` | on an incorrect answer |
| `Solution:` | a worked solution for answer keys and previews; not sent to students |
| `Grader notes:` | notes for the grader, on essay and file upload questions |

All of these take Markdown and continue on indented lines.

**The position rule for `Feedback:`.** In a question with choices,
`Feedback:` means one of two things depending on where it is:

- directly after a choice (or after that choice's `Credit:` line), it is
  that choice's feedback;
- directly after the question's own text, it is general feedback.

```text
1.  Which memory is volatile?
Feedback: Volatile memory loses its contents without power.
*a) DRAM
Feedback: Right.
b)  Flash
Feedback: Flash keeps its contents.
c)  Disk
If correct: Well done.
If incorrect: Review the memory hierarchy.
Solution: DRAM stores each bit as charge on a capacitor,
    which leaks away without power.
```

Anywhere else it is an error (`feedback-position`), because it could be
read either way. This fails, since a `Points:` line separates the feedback
from the question text:

```text
1.  Which memory is volatile?
Points: 2
Feedback: Volatile memory loses its contents without power.
*a) DRAM
b)  Flash
```

Write `General feedback:` when you mean the whole question and the rule
never comes up. In a question with no choices, `Feedback:` is always
general feedback.

## Text regions

`Text:` is a passage shown between questions. It can take a `Title:` and a
`Key:`.

````text
Text: Questions 1 and 2 use this loop:

    ```c
    for (int i = 0; i < n; i++)
        sum += a[i];
    ```
Title: The loop

1.  With 4-byte integers and 64-byte lines, one miss is followed by how many hits?
=   15

2.  The loop has good [[spatial]] locality.
````

## Question files, includes and pools

A question file is named `name.question.md` and holds questions only: no
front matter, no pools, no includes. A directory of question files is a
question bank. You can run `quizmd check` on a question file directly.

`bank/amat.question.md`:

```text
1.  The hit time is 1 ns, the miss rate 5% and the miss penalty 100 ns.
    What is the average memory access time, in ns?
Key: amat-basic
=   6

2.  A cache has a 2% miss rate. How many misses in 1000 accesses?
Key: miss-count
=   20
```

`bank/tlb.question.md`:

```text
1.  A TLB with 64 entries and 4 KiB pages reaches how many KiB?
Key: tlb-reach
=   256
```

An `Include:` line in a quiz stands for the questions of a question file:

```text
---
title: Includes
---

Include: bank/amat.question.md#miss-count
Include: /bank/tlb.question.md
```

- A plain path includes every question in the file.
- `#key` includes the one question with that `Key:`.
- `*` in the file name (`Include: bank/*.question.md`) includes every
  matching file in sorted order. `quizmd` prints the files the pattern
  resolved to.

Paths are relative to the file they are written in. A leading `/` means the
root directory: the nearest directory, from the quiz upward, that holds a
`quizmd.toml`, or the quiz's own directory if there is none. A path that
leaves the root is an error (`path-outside-root`).

Keys must be unique in the compiled quiz, so including the same keyed
question twice is an error (`duplicate-key`).

### Pools

A pool is a group of questions from which each student gets a few.

```text
---
title: Pools and includes
---

Include: bank/tlb.question.md

Pool: Cache arithmetic
Pick: 2
Points each: 3
Include: bank/amat.question.md

1.  How many bits address a 4 KiB page?
=   12
End pool:
```

`Pick:` is how many questions each student gets (1 if left out), and
`Points each:` is what each is worth. Both go directly under `Pool:`.
A pool ends at `End pool:`. Its members are questions and includes; a
member may not have its own `Points:` line (`pool-points`), and a pool
cannot pick more than it holds (`pool-pick`). `check` reports this quiz as
7 points: 1 for the included question and 2 × 3 for the pool.

## Comments

A line starting with `<!--` begins a comment that runs to the first `-->`.
The `-->` must end its line. Everything inside is ignored, so a comment can
switch a question off:

```text
<!-- Draft. Check question 1 against the lecture notes. -->

1.  Which level is closest to the core? <!-- reworded after week 3 -->
*a) L1
b)  L2

<!--
2.  A question that is switched off for now.
True or false: true
-->
```

A comment inside text, like the one on the question line above, is removed
before export, so your notes do not reach students. Set
`keep_html_comments: true` in the front matter to keep them.

## Code, math, images and links

Question text, choices and feedback are GitHub-flavoured Markdown.

````text
1.  What does this print?

    ```c
    int x = 1;
    printf("%d\n", x);
    ```

    Choose one:

    - an indented list is text
    - not a choice
*a) 1
b)  0

2.  How many times does the body run?
```c
for (int i = 0; i < 8; i += 2)
    count++;
```
=   4

3.  The access time is $t = t_{hit} + m \times t_{miss}$. With a 1 ns hit, a 5%
    miss rate and a 100 ns penalty, a year of this costs \$0 and takes how many ns?
=   6

4.  The call `p->next` follows a pointer. See the
    [course notes](https://example.com/notes) and this diagram:

    ![A two-level cache hierarchy](https://example.com/hierarchy.png)
Essay:
````

- **Code blocks.** Indent a fenced block with the text it belongs to, as in
  question 1. A fence may also start at the left margin when it directly
  follows its text, as in question 2, so that you can paste code without
  indenting it. Nothing inside a fence is read as structure. A fence at
  the margin with no text above it is an error (`fence-outside-text`).
- **Math.** `$...$` is inline LaTeX. Write `\$` for a dollar sign.
- **Images and links** are Markdown. Relative paths are relative to the
  file they are written in. An image with nothing between the `[ ]` draws
  an `image-alt` warning: describe the image there.
- **Lists.** A Markdown list inside a question must be indented, like any
  continuation text.

## Variables

`{{ name }}` in a front matter string is replaced by a value. Values come
from three places, each overriding the one before:

1. `[vars]` in the project file `quizmd.toml`;
2. `vars` in the quiz's front matter;
3. `--var name=value` on the command line.

```text
---
title: "Quiz {{ number }}: Caches ({{ term }})"
description: Due {{ due }}.
vars:
  number: 3
  term: Winter
  due: Friday
---

1.  DRAM keeps its contents without power.
True or false: false
```

This quiz is titled "Quiz 3: Caches (Winter)". With `--var term=Fall` it is
"Quiz 3: Caches (Fall)". A name with no value is an error
(`unknown-variable`) that lists the names that are known.

Variables work in front matter only. Question text is never substituted:
`{{ number }}` in a question stays as written. In YAML, quote a value that
contains `{{`, as the title above is.

## When something goes wrong

| You wrote | You get | Fix |
|---|---|---|
| `    Points: 2` indented under a question | `error[keyword-indented]: Points: is indented, so it would be text that students read and not a setting; ...` | Start the line at the left margin. |
| `- [x] L1D` or a `- item` bullet at the margin | `error[list-marker]: a checkbox starts the line: write [x] or [ ] without the list marker before it` | Drop the `-` from a checkbox; indent a real list by two or more spaces. |
| `a. L1` or `(a) L1` | `error[choice-marker]: a choice is written a) and the correct one *a)` | Write `a)`. |
| A second line of question text at the margin | `error[unindented-text]: this line is not a question, an answer or a keyword; indent it by two spaces or more if it continues the text above` | Indent the line. |
| Choices with no `*` | `error[correct-count]: a multiple choice question has exactly one choice marked *; this one has 0 (use [x] and [ ] for several)` | Mark the correct choice `*a)`. |
| `=   6 ns` | `error[numeric-syntax]: expected "<integer>", "<number> +- <margin>", "[<min>, <max>]" or "<number> sig\|dp <digits>"; a numerical answer has no unit` | Remove the unit. |
| `+++` on line 1 | `error[front-matter-fence]: front matter opens with --- (YAML) or ---toml; +++ is not read` | Open with `---toml`. |
| No `title` and no `# Title` first line | `error[missing-title]: the quiz has no title; give one as title: in the front matter or as a # heading on the first line` | Add either. |

Every diagnostic names the file and line. The full list is in
[diagnostics.md](diagnostics.md).
