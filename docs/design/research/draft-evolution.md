<!-- Written by a drafting agent on 2026-12-23 from the audited research. A draft, not the specification. -->

# quizmd 2.0 text format: specification draft (EVOLUTION track)

Status: draft for owner review. Read-only research; nothing in the repository was changed. I read `docs/format.md`, the fixtures and the marker table in `crates/quiztext/src/parse.rs`. I did not re-check any external tool on the web in this pass: every statement about text2qti, Canvas, Moodle, gray-matter etc. rests on the audited research supplied with the task and should be treated as "per the audit", not as verified by me.

## 0. Design rules

1. The text2qti line grammar stays recognisable: `1.` questions, `a)` / `*a)` choices, `[ ]` checkboxes, `=` numeric answers, `____` essay, `[[blank]]`.
2. One superset parser, no dialect modes. Every 1.x / text2qti spelling that 2.0 retires is a **legacy spelling**: it still parses with its 1.x meaning and emits a coded warning (`legacy-*`). `--deny legacy` turns them into errors (CI); they are removed in 3.0. `quizmd migrate` rewrites them.
3. No line that was valid in 1.x silently changes meaning. The two unavoidable exceptions are listed in section 16 and are both detectable by `migrate`.
4. Structure is recognised only at column 0 (markers and keyword lines) and inside `[[...]]`. Anything indented is content, always. There are no indented keywords and no trailing attribute syntax.
5. One canonical spelling per construct; `quizmd fmt` emits it. Words replace punctuation where the punctuation is not self-explanatory.
6. Nothing is position-dependent beyond "header lines come before the thing they describe; answer lines come after the question line".
7. Duplicate or conflicting definitions are errors naming both lines. No silent precedence, no silent overwrite.
8. No embedded code execution. Files are safe to compile from untrusted sources; all paths are confined to the root directory.

## 1. Files

| Kind | Name | Holds |
|---|---|---|
| quiz | `name.quiz.md` | optional front matter, optional description, questions, text regions, pools, includes |
| questions | `name.question.md` | optional (restricted) front matter, questions only |
| Canvas-shaped quiz | `name.quiz.yml` | unchanged 1.x build output; still accepted by the exporters; not an authoring format |

Both text kinds are parsed by the same rules. The kind comes from the extension. Front matter may state it (`kind: quiz` or `kind: questions`); if stated it must agree with the extension, and it is required when reading standard input (`--stdin-filename` also supplies it).

Encoding is UTF-8. A leading BOM is ignored. CRLF is read as LF. A tab advances to the next multiple of 4 columns (text2qti's rule). Trailing whitespace is ignored on marker, keyword and fence lines.

## 2. Front matter and metadata languages

### 2.1 Fence

- Front matter exists only if **physical line 1** is `---`, `---yaml` or `---toml` (one optional space before the word is tolerated; trailing spaces ignored). Bare `---` means YAML.
- It ends at the first later line that is exactly `---`. Consequence, to be documented: a column-0 `---` cannot appear inside a YAML block scalar or TOML multi-line string.
- Any other word after `---` is an error listing the two accepted words. `+++` on line 1 is an error: "use ---toml". `----` is not a fence.
- A `---` block preceded only by blank lines or comments is an error: "front matter must start on line 1; move the comment below it".
- An unterminated fence reports its opening line.

### 2.2 One data model

YAML and TOML both deserialize to the same JSON tree, validated by the same typed schema. Rules: the document must be a mapping; duplicate keys are errors; non-string keys are errors; YAML `null` is an error ("remove the key"); no type coercion except number-to-string for `title`; unknown keys are errors with a did-you-mean. A TOML offset date-time becomes an RFC 3339 string; TOML local date/time values are errors. Date values must be RFC 3339 with an offset.

The verbatim Canvas item block (section 11) is always YAML regardless of the front matter language. There is no other embedded data block in canonical 2.0 (the 1.x per-question `---` block is legacy, section 16).

### 2.3 Quiz front matter keys

Core (meaningful to every exporter):

| Key | Type | Meaning |
|---|---|---|
| `quizmd` | integer | optional minimum format version assertion (`2`). A higher number than the tool supports is an error. Never selects a grammar; never required; `fmt` does not add it |
| `kind` | `quiz` | optional, see section 1 |
| `title` | string | quiz title (required from some source) |
| `id` | slug | stable quiz identity; feeds exported identifiers; falls back to the title |
| `description` | string (Markdown) | quiz instructions. Recommended only for one-liners; long Markdown belongs on the `Quiz description:` line (section 4). Setting both is an error |
| `shuffle_answers` | bool | default for per-question `Shuffle:` |
| `show_correct_answers` | bool | |
| `one_question_at_a_time` | bool | |
| `allow_backtracking` | bool | default true (text2qti `Can't go back: true` = `false`) |
| `default_points` | number >= 0 | points for questions with no `Points:` (default 1) |
| `tags` | list of strings | merged with each question's `Tags:` |
| `vars` | map name -> scalar | defaults for `{{ name }}` (section 12) |
| `keep_html_comments` | bool | default false (section 10) |
| `canvas` | table | Canvas-only data, Canvas's own names: `published`, `points_possible`, `grading_type`, `group`, `outcomes` (list of strings only), `due_at`, `unlock_at`, `lock_at`, `settings` (was `quiz_settings`; open map) |
| `extra` | table | free-form user data carried to the model; never interpreted |

Known vendor namespaces are a closed list: `canvas` now; `moodle`, `qti`, `print` reserved. Every known namespace is validated on every command. Setting the same fact in two places (a core key and its `canvas.settings` equivalent, or a core key and a legacy option line) is an error naming both lines. `canvas.points_possible` is a declared total: a warning (`points-mismatch`) shows both numbers when it differs from the sum of question points.

### 2.4 Question-file front matter

Optional. Allowed keys: `quizmd`, `kind: questions`, `tags`, `defaults`, `extra`. `defaults` is a table whose keys are the snake_case forms of the question settings in section 5.2 (`points`, `shuffle`, `scoring`, `min_words`, ...). Resolution order, later wins: built-in default, quiz `default_points`/`shuffle_answers`, question-file `defaults`, the question's own header lines. A type-specific default applies only to questions of that type (no error); the same key written on a question it does not apply to is still an error.

## 3. Line model

Every physical line is exactly one of:

1. **Blank.**
2. **Indented** (starts with 2 or more columns of whitespace): content of the element opened by the nearest preceding marker.
3. **Column-0 line**: must be a marker, a keyword line, a heading, a comment opener, or a `canvas-item` fence. Anything else is an error (never text).

Classification of a column-0 line depends on that line alone. There are three verbatim regions in which lines are not classified: front matter, a column-0 comment, a `canvas-item` block.

### 3.1 Markers

A marker is followed by at least one space or tab, then its text (except the no-content markers).

| Marker | Element | Text mode |
|---|---|---|
| `N.` (digits, period) | question; the number is not used | block |
| `a)` (one letter, either case) | choice, incorrect | block |
| `*a)` | choice, correct | block |
| `[x]` / `[X]` | checkbox, correct | block |
| `[ ]` / `[]` | checkbox, incorrect | block |
| `N)` | ordering item | block |
| `=` | numeric answer | single line |
| `____` (3+ underscores, alone) | essay response (short form of `Essay:`) | none |

Legacy markers (section 16): `[*]`, `*` (short answer), `...`, `+`, `-`, `!`, `^^^^`, `%`.

### 3.2 Keyword lines

`Keyword:` at column 0, then optional value. Keywords come from one closed table (sections 4 to 9). Matching is case-insensitive, words separated by one or more spaces, colon directly after the last word, longest keyword wins. The whole table is reserved at column 0. An unknown `Word word:` line is an error with a did-you-mean against the table (edit distance), never text.

Text modes: **single line** (value is the rest of the line; indented lines after it are an error with a hint), **paragraph** (`Title:`, `Text title:`; indented lines are joined into one paragraph), **block** (multi-paragraph Markdown, below), **item list** (`Category:` only: each following indented line is one plain-text item; the single exception, documented as such).

### 3.3 Block text and continuation

A block is the marker line's text plus every following line that is blank or indented by 2 or more columns, up to the next column-0 line. Trailing blank lines are dropped. The indent removed from continuation lines is `min(text column of the marker line, smallest indent among the block's non-blank continuation lines)`. Relative indentation beyond that is kept, so nested lists and indented or fenced code survive.

Consequences: every 1.x file that indents to the text column is byte-identical; a file that indents consistently by 2 or 3 is now valid instead of an error; meaning never depends on marker width. Column-0 text is never accepted as continuation (no lazy continuation). Fenced code inside a question must be indented like any other content; a blank line inside it is fine.

Block text is GitHub-flavoured Markdown; raw HTML passes through; `$...$` is inline LaTeX (text2qti's no-space rule; `$$` runs are not math in 2.0).

### 3.4 Headings

A column-0 ATX heading (`# ` to `###### `) is legal in both file kinds. It ends the current question, is purely organisational and is not exported. Headings carry no title, section or pool semantics in 2.0; that role is reserved for a later version. Setext headings are not recognised. An indented `#` line inside a question is ordinary Markdown.

### 3.5 Whitespace errors

Each gets its own message instead of "unrecognized line": `a)L1` / `1.Text` / `=5` / `Points:2` ("put a space after ..."); `*a )` or `* a)` followed by choices ("write *a) with no space after the asterisk"); `A.` / `a.` / `(a)` ("choices are written a)"); `- [x]` / `* [x]` ("remove the leading dash: [x] ..."); column-0 `![` ("indent images under the question"); a column-0 code fence other than `canvas-item` ("indent code under the question"); a 1-column indent ("indent continuation lines by at least 2 spaces"); a non-indented prose line after a block ("line N is not indented, so it is not part of question M (line L); indent it; quizmd fmt can do this").

## 4. Quiz-level body lines

| Line | Mode | Meaning |
|---|---|---|
| `Quiz description:` | block | the quiz description as Markdown; first-class home for long text. Error if front matter `description` is also set |
| `Include: path` | single | section 13 |
| `Text title:` / `Text:` | paragraph / block | a text region (section 9) |
| `Pool:` ... `End pool:` | | section 8 |

`Quiz description:` must come before the first question, header run, text region, pool or include. It is not allowed in a question file.

## 5. Questions

```
header lines        (optional, any order)
N.  question text   (block)
answer lines and question-body keyword lines
```

### 5.1 Binding rules

- A **header run** is a sequence of header keyword lines, possibly separated by blank lines and comments. It binds to the next `N.` question, `Text:` region or `canvas-item` block.
- A header line ends the question before it. A header line that appears while the open question has no answer or response line yet is an error: "Points: goes above the question line".
- A dangling run (end of file, or followed by `Include:`, `Pool:`, `End pool:` or a heading) is an error. A duplicate key in a run is an error.

### 5.2 Header keywords

| Keyword | Value | Applies to |
|---|---|---|
| `Title:` | text (paragraph) | all |
| `Points:` | number >= 0 (zero allowed; bare number, no unit) | all except pool members |
| `Key:` | slug `[a-z0-9][a-z0-9-]*`, unique in the quiz after includes (duplicate = error naming both) | all |
| `Tags:` | comma-separated; each tag letters, digits, `-`, `_` | all |
| `Canvas id:` | the existing Canvas item this is | questions, text regions, quiz files only |
| `Shuffle:` | bool | multiple choice, multiple answers, dropdown blanks, matching, categorization |
| `Scoring:` | `partial` or `all-or-nothing` | multiple answers, matching |
| `Min words:` / `Max words:` | integer | essay |
| `Word count:` | bool | essay |
| `Spell check:` | bool | essay |
| `Rich text:` | bool | essay |
| `Max files:` | integer | file upload |

Booleans on keyword lines are `true`/`false`/`yes`/`no`, case-insensitive. A setting on a question type it does not apply to is an error that names the question's inferred type in human words. When `Key:` is present, exported identifiers and formula seeds derive from quiz id + key; otherwise the 1.x derivation is kept (positional), so 1.x output bytes do not change.

### 5.3 Question type

Inferred from the answer lines; exactly one family per question, mixing is an error phrased with human type names.

| Lines present | Type |
|---|---|
| `a)` / `*a)` | multiple choice (exactly one `*`, two or more choices) |
| two choices whose text is exactly `True` and `False` (case-insensitive) | true/false |
| `[x]` / `[ ]` | multiple answers (at least one `[x]`) |
| `Answer:` | short answer |
| `=` (no `Var:`) | numerical |
| `[[...]]` in the question text | fill in the blanks |
| `Essay:` or `____` | essay |
| `Upload:` | file upload |
| `Formula:` + `Var:` | formula |
| `Match:` | matching |
| `Category:` | categorization |
| `N)` | ordering |

`quizmd check` prints one line per question with its inferred type and points, so a wrong inference is visible without new syntax.

### 5.4 Feedback and notes (all types)

Column-0 keyword lines, block text, each at most once per target (a second one is an error naming both lines):

| Keyword | Meaning |
|---|---|
| `Feedback:` | general feedback, shown to everyone; anywhere after the question line |
| `Choice feedback:` | feedback for the choice or checkbox line directly before it (only blank lines/comments between); anywhere else is an error |
| `If correct:` | shown on a correct answer |
| `If incorrect:` | shown on an incorrect answer |
| `Grader notes:` | essay and file upload: notes for the grader (exported where the target has a slot) |
| `Solution:` | any type: worked solution; kept in the model for answer keys and previews, never sent to students or the LMS |

`Correct: b` / `Answer: b` on a choice question is an error with the hint "mark the right choice with *b)".

## 6. Question types

### 6.1 Multiple choice

```
Title: Levels
Points: 2
1.  Which level is closest to the core?
*a) L1
Choice feedback: Right, L1 is per core.
b)  L2
Credit: 50%
c)  DRAM
Feedback: Think about latency.
If correct: Well done.
If incorrect: Look again.
```

Letters are decorative; `check` warns (`choice-letters`) when they are not a, b, c in order. **Partial credit** is a `Credit:` line directly after a choice: `Credit: 50%` (of the question's points, 0 to 100, decimals allowed) or `Credit: 0.5 points` (absolute, at most the question's points). A `*` choice defaults to 100%, others to 0%; either may be overridden. The value is stored as written and points are computed exactly. `Credit:` is valid only on multiple choice in 2.0; negative credit and credit on checkboxes are errors until an exporter can hold them. This replaces the letter-keyed `answer_points`.

### 6.2 True/false

```
2.  DRAM keeps its contents without power.
a)  True
*b) False
```

Detected from the choice text as in 1.x; documented. When `Shuffle:` or `Credit:` is rejected for this reason the message says so ("this question is true/false because its two choices are True and False"). Lint `near-true-false`: two choices within edit distance 1 of True/False.

### 6.3 Multiple answers

```
Scoring: all-or-nothing
3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2
```

### 6.4 Short answer

```
4.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community
```

One accepted answer per `Answer:` line; plain text, not Markdown; matched as case-insensitive exact text. For other match modes write a one-blank question (`[[contains: gem5]]`). Lint `numeric-looking-answer`: every `Answer:` parses as a number ("did you mean = 42?").

### 6.5 Numerical

```
5.  AMAT in ns?
=   6 +- 0.5
6.  Miss rate?
=   0.028695 sig 4
7.  How many cores?
=   [2, 8]
```

Forms: `= N`, `= N +- M`, `= N +- M%`, `= [min, max]`, `= N sig D`, `= N dp D`. `±` is accepted for `+-` (fmt writes `+-`). Several `=` lines are alternatives. Number lexical form: optional sign, digits with optional `_` separators, optional fraction, optional exponent; no decimal comma, no units. Values are kept as written (strings) in the model. Deliberate differences from text2qti (to be tabulated in `docs/text2qti.md`): exact decimals, zero, values below 1e-4 and exponents are accepted. Errors: range with min >= max, `+- x%` of zero, trailing word ("numeric answers cannot carry a unit; put the unit in the question"), `2-8` ("write a range as [2, 8]"). Warning `exact-decimal`: an exact non-integer with no tolerance, `sig` or `dp` (write `+- 0` to confirm).

### 6.6 Fill in the blanks

```
8.  Lines are [[64 | sixty-four]] bytes, the policy is [[select: *LRU | FIFO]],
    the file is [[close 2: config.py]] and the output [[contains: hits]].
```

See section 7.

### 6.7 Essay

```
Max words: 300
Word count: true
9.  Explain write-back caching.
Essay:
Grader notes: Look for the dirty bit.
```

`Essay:` takes no value. `____` (alone on a line) is the permanent short form; `fmt` leaves whichever was written.

### 6.8 File upload

```
Max files: 2
10. Upload your patch.
Upload: pdf, zip
```

`Upload:` with no value accepts any file type; otherwise a comma-separated list of extensions.

### 6.9 Formula

```
Title: Amdahl
11. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100
Variants: 5
Tolerance: 1%
Display: scientific
```

- `Var: NAME from MIN to MAX[, D decimals]`. Without `decimals` the variable takes whole numbers. Names are `[A-Za-z][A-Za-z_]*` (no digits until Canvas's rule is verified) and may not be a constant or function name (`pi`, `e`, `sqrt`, ...): error at the `Var:` line.
- `Variants: N` (1 to 200, default 10): how many solutions are generated. `Tolerance: 1%` or `Tolerance: 0.01` (default exact). `Display: scientific` or `Display: decimal` (default). Exactly one `Formula:`.
- A variable is shown in the text as a single-backtick code span whose whole content is the declared name (this is Canvas New Quizzes' own convention). A double-backtick span (``` ``n`` ```) is always literal code. Both render to the same HTML, so the distinction is made on the source by the inline scanner.
- Errors: a formula identifier with no `Var:`; a `Var:` the formula does not use. Warnings: a `Var:` never shown in the text; a range and precision giving fewer distinct values than needed; decimals omitted on a range narrower than 10 ("F will only take the values 0 and 1; add ', 2 decimals'").
- Expression language (normative): numbers; `+ - * /`; `^` right-associative, binding tighter than unary minus; parentheses; no implicit multiplication; constants `pi`, `e`; functions `sqrt abs ln log exp sin cos tan asin acos atan pow min max round floor ceil`; `log` is base 10, `ln` natural; trigonometry in radians. A conformance table of expressions and values is part of the suite.

### 6.10 Matching

```
12. Match each level to its latency.
Match: L1 -> 1 ns
Match: p->next -> the following node
Distractor: 1 s
```

One pair per `Match:` line. The separator is the first ` -> ` with whitespace on both sides (the character `→` is accepted in the same position); `p->next` is literal; `\->` writes a literal spaced arrow. A `Match:` line containing `->` but no spaced arrow is an error: "put spaces around ->". Both sides are plain text. Identical right-hand sides are one option. `Distractor:` adds a wrong answer.

### 6.11 Categorization

```
13. Classify each component.
Category: Hardware
    TLB
    L1 cache
Category: Software
    Scheduler
Distractor: Coffee
```

Items are the indented lines under `Category:`, one per line, plain text. A `Category:` with no items is an error ("put each item on its own indented line below").

### 6.12 Ordering

```
14. Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
1)  L1 **cache**
2)  L2 cache
3)  DRAM
```

Items are Markdown blocks listed in the correct order and numbered 1), 2), ... consecutively (the check stays; the message becomes "ordering items are listed in the correct order and numbered 1), 2), ...; found 3) where 2) was expected"). A `N)` line where a question is expected gets "questions are written N. with a period".

## 7. Blanks

`[[ ... ]]` in question text makes a blank. Not recognised inside code spans, fenced or indented code, or `$math$`. `\[[` writes a literal `[[`. A blank ends at the first `]]`; an answer containing `]]` is not expressible.

```
blank    = "[[" , [ mode , ":" , sp ] , body , "]]"
mode     = "exact" | "contains" | "close" sp digits | "regex" | "select"     (case-insensitive)
body     = alt , { sp "|" sp , alt }
```

| Form | Meaning |
|---|---|
| `[[64]]` | text blank, exact match (case-insensitive) |
| `[[64 \| sixty-four]]` | either answer accepted (alternatives split on `\|`, trimmed) |
| `[[exact: a \| b]]` | exact match, body taken literally: no alternative splitting, no mode detection. The escape hatch for answers containing `\|` or starting with a mode word |
| `[[contains: hits]]` | answer contains the text; alternatives allowed |
| `[[close 2: config.py]]` | within edit distance 2 (distance required); alternatives allowed |
| `[[regex: p]]` | regular expression; body is raw to `]]`, no escapes, no splitting |
| `[[select: *LRU \| FIFO]]` | dropdown; two or more options, exactly one starting with `*` |

A mode is recognised only as one of the reserved words followed by a colon and a space. Any other `word:` prefix is part of the answer (`std::vector`, `10:30` are fine); if it is within edit distance 2 of a mode word, warning `blank-mode-typo`. In non-regex blanks `\|` is a literal pipe and a leading `\*` a literal asterisk. An alternative starting with an unescaped `*` outside `select:` is an error ("did you mean [[select: ...]]?"). Targeted errors: commas in `select:` ("separate choices with |"), no star, several stars, empty blank. If a target cannot hold several exact answers per blank, the exporter compiles them to an anchored, escaped pattern or reports `AnswerApproximated`. Blanks inside table cells need `\|`. Note for docs: `[[ ]]` shows as a wiki link in Obsidian and GitHub wikis.

A question with blanks may not also have choices; the error says "this text contains [[...]], which makes a blank; write \[[ for literal brackets".

## 8. Pools (pick N of M)

```
Pool: Cache arithmetic
Pick: 2
Points per question: 1
Include: bank/caches/amat.question.md

1.  Which level is largest?
a)  L1
*b) DRAM
End pool:
```

`Pool:` takes an optional title. `Pick:` (default 1) and `Points per question:` (default 1) come directly after it. Members are questions and `Include:` lines. Members may not carry `Points:` (error). Pools do not nest and may not contain text regions. Quiz files only.

Export is never silent: QTI 2.1 writes an `assessmentSection` with selection. The Canvas New Quizzes target has no verified file form, so it is an **error by default** with a message stating the choice: `--pools flatten` (all members exported; message states the resulting question count and total points; diagnostic `PoolFlattened`, refused by `--strict`) or `--pools omit`. A Canvas Classic target would write a question group. The default may change only after an import experiment on a real Canvas course is recorded in the docs.

## 9. Text regions

```
Text title: Trace
Text: Read the following trace before answering.
```

A standalone region, as in text2qti. `Canvas id:` is optional: file exporters need none (QTI 1.2 `text_only_question`, QTI 2.1 a no-interaction item). Only output for the Canvas API (`canvas-yaml`) reports a missing id, as a diagnostic refused by `--strict`. Explicit passage-with-questions grouping is reserved (not in 2.0).

## 10. Comments

- Canonical: an HTML comment that starts at column 0. It runs to the first `-->`, which must end its line. Everything inside is ignored, including questions.
- An HTML comment inside question, choice or feedback text is **removed at the Markdown tree level** before export (never inside code spans or code blocks), with a note giving the line. `keep_html_comments: true` restores 1.x passthrough. This changes output bytes relative to 1.x and is listed in section 16.

## 11. Verbatim Canvas items

````
```canvas-item
entry_type: Item
...
```
````

A column-0 fenced block holding one New Quizzes item as YAML. Canvas targets carry it; other targets omit it with a warning (refused by `--strict`). A header run may precede it (`Title:`, `Points:`, `Canvas id:`, `Key:`, `Tags:`).

## 12. Variables

`{{ name }}` inside any front matter string value (including `canvas:`) is replaced by, in increasing precedence: front matter `vars.name`, `--var name=value`. Names are `[A-Za-z_][A-Za-z0-9_]*`. Nothing else is a template: no pipes, no logic. An undefined name is an error listing the defined names and where to define one. `\{{` is a literal. Substitution never applies to question text. An unquoted YAML value such as `due_at: {{ due }}` (which YAML reads as a nested mapping) gets the targeted error "quote the value".

## 13. Includes and paths

`Include: path` inserts the questions of a question file. The path is from the root directory (`-C`), with an optional leading `/` (unchanged from 1.x). A question file may not include. A header run before `Include:` is an error. Links and images inside a question file are relative to that file. All paths (includes, images) must resolve inside the root: `..` escapes, absolute paths outside it and symlinks leaving it are errors. Link schemes `file:alias` and `page:slug` are Canvas-only and resolved by the Canvas exporters.

## 14. Literal characters

1. Structure exists only at column 0 and in `[[...]]`.
2. In text: `\[[` and `\$` are literals; a code span protects both.
3. In non-regex blanks: `\|` and a leading `\*`. Regex blanks are raw.
4. `Match:` splits on the first spaced ` -> `; `\->` is literal.
5. Formula questions: a double-backtick span is never a variable.
6. Front matter: `\{{`.
7. Nothing else ever needs escaping. Conformance test: a paragraph containing `= ~ # { } : -> | * + - !` at non-structural positions compiles unchanged.

## 15. Diagnostics

One record type for parse, compile and export: `{code, severity, message, file, line, column?, help?, fix?}`. Codes are stable kebab-case names, documented one per entry. The parser collects errors and recovers at the next column-0 line that starts a question, header run, `Include:`, `Text:`, pool line or heading; an unterminated verbatim region ends the run. `--message-format human|json` (JSON Lines). Human output shows the source line and a caret, with instructor-facing wording and no "the API" phrasing. Exit codes: 0 ok, 1 errors, 2 usage/IO. `--deny CODE`, `--allow CODE`, `--strict`.

Errors that replace 1.x silence: second feedback/notes line on one target; duplicate header key; same quiz fact set twice; non-mapping front matter; empty legacy settings block; `Credit:`/`Choice feedback:` not after a choice.

First lints (warnings): two or more consecutive column-0 legacy `-`/`+`/`*` lines (a Markdown bullet list); legacy `...` after the last choice when no other choice has feedback; `choice-letters`; `near-true-false`; duplicate choices or answers; every checkbox correct; `exact-decimal`; `points-mismatch`; removed HTML comment (note); image without alt text; non-ASCII look-alikes at marker position (`…`, NBSP, smart quotes, `•`) with a hint.

## 16. Legacy spellings and migration from 1.x

All of the following still parse in 2.x with a `legacy-*` warning and are rewritten by `quizmd migrate` (a lossless line-level rewriter that keeps every comment, blank line and `Include:` line; `--check` reports, `--write` rewrites; handles question files; test: `build` output of the migrated file equals that of the original).

| 1.x / text2qti | 2.0 canonical | Converter notes |
|---|---|---|
| `[*] text` | `[x] text` | |
| `*   answer` | `Answer: answer` | |
| `...` after a choice | `Choice feedback:` | positional rewrite |
| `...` before any choice / no choices | `Feedback:` | |
| `+`, `-` | `If correct:`, `If incorrect:` | |
| `!` on essay/upload | `Grader notes:` | on other types becomes `Solution:` (1.x dropped it) |
| `^^^^`, `^^^^ pdf, zip` | `Upload:`, `Upload: pdf, zip` | |
| `%`, `COMMENT`/`END_COMMENT` | `<!-- -->` | refuses with a message if the body contains `-->` |
| `Quiz title:` | front matter `title` | creates front matter if absent |
| `Shuffle answers:`, `Show correct answers:`, `One question at a time:`, `Can't go back:` | `shuffle_answers`, `show_correct_answers`, `one_question_at_a_time`, `allow_backtracking` (inverted) | |
| text2qti `feedback is solution:`, `solutions ...:` option lines | removed | accepted with warning "has no effect in quizmd" instead of an error |
| `Id: 1502689` | `Canvas id: 1502689` | `Id:` keeps its 1.x meaning while legacy; it is never given a new meaning |
| mid-file `---` settings block | header lines (`Shuffle:`, `Scoring:`, `Max words:`, ...) | `answer_points: {b: 1}` becomes `Credit: 1 points` after the second choice; error if a letter has no matching choice |
| `Var: F [0, 1] 2` | `Var: F from 0 to 1, 2 decimals` | |
| `Answers: 10 +- 1% sci` | `Variants: 10`, `Tolerance: 1%`, `Display: scientific` | |
| `[[~2: x]]` | `[[close 2: x]]` | |
| `{{ .Vars.name }}` | `{{ name }}` | |
| ` ```item ` | ` ```canvas-item ` | |
| `GROUP`/`END_GROUP`, `points per question:` | `Pool:`/`End pool:` | 1.x rejected these, so nothing existing breaks |
| front matter `instructions` | `description` | |
| top-level `published`, `points_possible`, `grading_type`, `group`, `outcomes`, `due_at`, `unlock_at`, `lock_at`, `quiz_settings` | under `canvas:` (`quiz_settings` -> `canvas.settings`) | comment-preserving text edit; refuses with a message where it cannot keep a comment |
| `outcomes: "a, b"` string | list | |

Legacy lines keep their 1.x binding rules (a legacy `...` is still positional; a legacy settings block still precedes its question). Legacy and canonical spellings may be mixed in a file.

**Question files, line 1.** In 1.x a `---` block on line 1 of a question file is the first question's settings; in 2.0 it is front matter. The two key sets are disjoint by construction (front matter: `quizmd`, `kind`, `tags`, `defaults`, `extra`; settings: `scoring`, `answer_points`, `shuffle`, `min_words`, `max_words`, `word_count`, `spell_check`, `rich_text`, `max_files`), so the parser decides from the keys: only setting keys means a legacy settings block (warning); mixed is an error.

**Behaviour that changes in 2.0** (the complete list):

1. A plain blank containing ` | ` now lists alternatives; in 1.x it was one literal answer. `migrate` rewrites every such 1.x blank to `[[exact: ...]]`.
2. `Match:` splits on the first *spaced* arrow. A 1.x pair written `a->b` is now an error with a fix-it (loud); a line with an unspaced arrow before a spaced one splits differently (`migrate` inserts spaces at the 1.x split point and escapes the rest).
3. HTML comments inside question text are no longer sent to students (opt out with `keep_html_comments: true`).
4. Silent overwrites and precedences become errors (duplicate feedback lines, title or description set twice, option line versus `quiz_settings`), and `points_possible` mismatch becomes a warning.
5. A front matter block that is not a mapping, a null value, or a coerced non-string value is an error.
6. Boolean spellings on option lines narrow from Go's ParseBool set to true/false/yes/no (`1`, `t`, `T` etc. are legacy with a warning).

Everything else that was valid still compiles to the same model. The Go byte-comparison remains a regression test for the `canvas-yaml` output of files that use no 2.0-only feature.

## 17. Machine-readable side

- `quizmd export FILE --to qti-1.2|qti-2.1|canvas-yaml|json|html` (`qti` and `build` stay as visible deprecated aliases), `check`, `fmt [--check]`, `migrate [--check|--write]`.
- `--to json` writes the neutral model: typed per question kind, Markdown source as written, numbers as strings, includes expanded, no Canvas API names, no spans (an optional source map carries positions). It carries `model_version` and is marked **unstable** until a third exporter has exercised it. `canvas-item` is its one non-portable question type.
- Typed structs are the single source for the key tables, unknown-key errors, the docs tables and a generated JSON Schema for front matter (`quizmd schema front-matter`).
- `fmt` works on a lossless classified-line list; one canonical style; does not renumber by default; does not touch bytes inside front matter or `canvas-item` blocks. Tested properties: `fmt(fmt(x)) == fmt(x)` and `model(fmt(x)) == model(x)`.

## 18. Grammar summary

```
file        = [ front-matter ] , { element } ;
element     = blank | comment | heading | quiz-desc | include | pool
            | text-region | question | canvas-item ;
question    = [ header-run ] , q-line , { body-line } ;
header-run  = header-kw-line , { blank | comment | header-kw-line } ;
q-line      = digits "." ws block ;
body-line   = choice | checkbox | order-item | numeric | essay-short
            | body-kw-line | blank | comment ;
choice      = [ "*" ] letter ")" ws block ;
checkbox    = ( "[x]" | "[X]" | "[ ]" | "[]" ) ws block ;
order-item  = digits ")" ws block ;
numeric     = "=" ws number-form ;
essay-short = "___" { "_" } ;
block       = text NL { blank | indented } ;        (* indented: >= 2 columns *)
text-region = [ header-run ] , [ "Text title:" paragraph ] , "Text:" block ;
pool        = "Pool:" [ text ] , [ "Pick:" int ] , [ "Points per question:" number ] ,
              { question | include | blank | comment } , "End pool:" ;
```

Header keywords: Title, Points, Key, Tags, Canvas id, Shuffle, Scoring, Min words, Max words, Word count, Spell check, Rich text, Max files. Body keywords: Feedback, Choice feedback, Credit, If correct, If incorrect, Grader notes, Solution, Answer, Essay, Upload, Formula, Var, Variants, Tolerance, Display, Match, Distractor, Category, Top label, Bottom label. Structural keywords: Quiz description, Include, Text title, Text, Pool, Pick, Points per question, End pool. Legacy keywords: Quiz title, Shuffle answers, Show correct answers, One question at a time, Can't go back, Id, Answers.

## 19. Conformance

`docs/spec.md` is normative and self-contained (no "as text2qti does"). Its numbered examples are extracted to `tests/spec/NNN-name/` as input plus either the expected model snapshot or the expected diagnostic codes, including must-fail cases and the front matter fence cases (BOM, trailing spaces, `--- toml`, `----`, `+++`, empty block, block not on line 1, column-0 `---` inside a TOML string). Each migration rule has a fixture pair. QTI 2.1 output is validated against the published XSDs in CI; Canvas import behaviour is recorded in a dated manual smoke-test table.

## 20. Deliberately out of scope for 2.0

Sections with semantics, passages with attached questions, question-level `Type:`, units, per-answer credit on numeric and checkbox answers, case-sensitive matching, derived variables and compile-time variant expansion, tag queries in `Include:`, a project file, Moodle/GIFT/print exporters, importers, asset packaging, LSP. The syntax above leaves room for each (headings and the keyword table are reserved).

## Full example

````text
---
quizmd: 2
title: Caches
id: caches-a1
shuffle_answers: true
default_points: 1
tags: [caches]
vars:
  due: "2026-12-10T23:59:00-07:00"
canvas:
  published: false
  due_at: "{{ due }}"
---
Quiz description: Answer **every** question.

    Calculators are allowed.

<!-- Part 1 is auto-marked; part 2 needs a grader. -->

# Part 1

Title: Levels
Points: 2
Key: closest-level
Tags: hierarchy
Shuffle: false
1.  Which level is closest to the core?
*a) L1
Choice feedback: Right, L1 is per core.
b)  L2
Credit: 50%
c)  DRAM
Feedback: Think about latency.
If correct: Well done.
If incorrect: Look again.
Solution: L1 sits inside each core.

2.  DRAM keeps its contents without power.
a)  True
*b) False

Scoring: all-or-nothing
3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2

4.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community

5.  AMAT in ns?
=   6 +- 0.5

6.  Miss rate?
=   0.028695 sig 4

7.  How many cores? Consider:

    ```c
    for (int i = 0; i < n; i++) a[i] = b[i];   // [[not a blank]]
    ```
=   [2, 8]

8.  Lines are [[64 | sixty-four]] bytes, the policy is [[select: *LRU | FIFO]],
    the file is [[close 2: config.py]], the output [[contains: hits]],
    the operator is [[exact: ||]] and the tag matches [[regex: 0x[0-9a-f]+]].

Title: Amdahl
9.  What is the speedup when F=`F` and n=`n`? (The loop variable ``n`` is unrelated.)
Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100
Variants: 5
Tolerance: 1%

10. Match each item to its meaning.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Match: p->next -> the following node
Distractor: 1 s

11. Classify each component.
Category: Hardware
    TLB
    L1 cache
Category: Software
    Scheduler
Distractor: Coffee

12. Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
1)  L1 **cache**
2)  L2 cache
3)  DRAM

# Part 2

Text title: Trace
Text: Read the trace in the handout before answering the next two questions.

Points: 3
Min words: 50
Max words: 300
Word count: true
13. Explain write-back caching.
Essay:
Grader notes: Look for the dirty bit and deferred writes.

Max files: 2
14. Upload your patch.
Upload: pdf, zip

Points: 0
15. I have read the honour code.
*a) Yes
b)  No

Pool: Cache arithmetic
Pick: 1
Points per question: 2
Include: bank/caches/amat.question.md

16. Which level is largest?
a)  L1
*b) DRAM
End pool:

Include: bank/order.question.md
````

## Open questions

- Canonical name for the quiz description key: this draft renames front matter `instructions` to `description` (matching `Quiz description:`), with `instructions` as a legacy alias. Auditors split on this; keeping `instructions` avoids a rename.
- Legacy policy: this draft keeps every retired 1.x/text2qti spelling parsing with a warning until 3.0 (one superset parser). The alternative several auditors preferred is hard errors plus `quizmd migrate` (and a frozen `--syntax 1` reader). Which do you want, and should raw text2qti heritage markers (`...`, `+`, `-`, `!`, `*  answer`) warn at all?
- Feedback keywords: `Feedback:` (general, anywhere) plus `Choice feedback:` (after a choice) versus the other audited option, `General feedback:` plus `Feedback:` after a choice. I chose the first because it has no position-dependent meaning.
- Partial credit spelling: a `Credit: 50%` / `Credit: 0.5 points` line after the choice (chosen: column-0 keyword, no collision with choice text) versus a trailing `{50%}` on the choice or a marker prefix `*50% b)`. Also whether both percent and points units should be allowed.
- Essay: is `Essay:` wanted at all, or should `____` stay the only spelling (it is text2qti's and reads as a line to write on)? The draft allows both and has `fmt` leave whichever was written, which bends the one-canonical-spelling rule.
- Ordering: keep `1)` items with the strict 1..n numbering check (chosen), ignore the numbers like question numbers, or move to an `Order:` header with indented items (loses multi-paragraph Markdown items)?
- Pools: is `Pool:` / `End pool:` acceptable as the canonical spelling with text2qti `GROUP`/`END_GROUP` as legacy, and is 'error on the New Quizzes target unless --pools flatten|omit' the right default? Someone needs to run the Canvas 'import as New Quizzes' experiment with a QTI selection section before this is finalised.
- True/false stays inferred from English `True`/`False` choice text. Do you want an explicit opt-out (to keep a two-choice multiple choice) or a language-independent spelling for non-English courses?
- Blank alternatives make `[[a | b]]` change meaning relative to 1.x (was one literal answer). Acceptable with `migrate` rewriting to `[[exact: ...]]`, or should 2.0 warn on every piped plain blank for one release? Also needs a check that a New Quizzes blank can hold several exact answers through QTI 1.2 import.
- `allow_backtracking` (positive sense, chosen) versus `cant_go_back` (matches text2qti's wording).
- Include paths stay root-relative (as 1.x) in this draft, while links inside a question file are relative to that file. Do you want to unify on file-relative paths in 2.0 (a silent change for bank files in subdirectories unless migrated)?
- Relationship to the Go reference (canvas-sync): the draft keeps byte parity only for `canvas-yaml` output of files using no 2.0-only syntax. Is canvas-sync still expected to read the same .quiz.md files (in which case `{{ name }}`, `canvas:` namespacing and keyword lines fork the source format), or does `quizmd build` output become the interchange point?
- Stripping HTML comments from question text by default changes exported bytes versus 1.x. Confirm the default (strip) and the opt-out key name `keep_html_comments`.
- Naming: per the audit, `quizmd` already exists on PyPI (a different tool, already past 2.x) and npm; crates.io appeared free. Keep the name, the binary name, and the `.quiz.md` / `.question.md` extensions? Should `.txt` text2qti files be accepted as input?
- Is the optional version key `quizmd: 2` (tool name in the data) acceptable, or do you prefer `format: 2`?
- Should formula variable names with digits (`x1`) be rejected? The audit reports, unverified, that New Quizzes disallows them; the draft rejects them conservatively.
- Stable identity: is `Key:` (author slug) the right word, and should exported identifiers for unkeyed questions stay positional (keeps 1.x bytes) or move to a content hash?
- A project/course file (shared vars, file aliases, course id) was left out of 2.0. Do you want one now, and if so `quizmd.toml` or the existing canvas-sync `course.yml` shape via `--course FILE`?
- Is 'renders harmlessly in a Markdown preview / survives Prettier' a hard requirement? This evolution draft only improves it (no mid-file `---`, no bullet-like markers in canonical files, headings allowed); answer lines still collapse into a paragraph in a previewer.
- Which exporter comes next after the two QTI writers (print/HTML answer key, Moodle XML, Canvas Classic)? It decides when the neutral JSON model can be declared stable and which reserved features (sections, passages, per-answer credit, units) get syntax first.

## Rejected ideas

- Inline attribute braces on question or choice lines (`{points=2 max_words=300}`, `{50%}`, `{.essay}`): end-of-line is ill-defined for multi-paragraph text and braces collide with LaTeX, code and set notation.
- Indented keywords or blockquotes under a choice for per-choice feedback (`    Feedback:`, `> text`): breaks the invariant that indented lines are content.
- Lazy (unindented) continuation lines: every near-miss marker would become question text and leak the answer key; replaced by precise errors and `fmt`.
- Replacing backtick formula variables with `{F}`, `{{F}}` or `[F]`: backticks are Canvas New Quizzes' own convention and braces/brackets collide with LaTeX, links and `[x]`.
- Folding `Formula:` into the `=` line with a trailing `+- 1%`: ambiguous with the expression grammar and reintroduces type inference.
- A unified `Answer:` / `=` line that infers numeric versus text versus true/false from the value: turns today's hard errors into silently wrong answer keys.
- An optional `Type:` assertion line: a second source of truth; `check` prints the inferred type instead.
- Rewriting the body as Markdown-native nested lists (`- (x)`, `- [x]`, blockquote feedback) or heading-per-question: outside the evolution philosophy; `- [x]` gets a targeted error instead.
- Accepting `A.`, `a.`, `(a)`, `1)` as question/choice aliases: alias sprawl and `1)` already means an ordering item; left to importers.
- Dialect switching by a version key or by sniffing ('no front matter means text2qti rules'): question files and many quizzes have no front matter; one superset parser instead.
- Giving `Id:` a new meaning (author slug) in the same release: silent reinterpretation; new word `Key:`, `Id:` stays a legacy alias of `Canvas id:`.
- Headings that set the quiz title, question titles or infer text regions: position-dependent meanings and a third home for titles; headings are organisational only.
- Type inference from list shape for matching/categorization/ordering, `- -> x` distractors, `Order: A ... B` or `Order: A to B` label micro-syntaxes.
- A second range spelling for numeric answers (`2..8`, `2 to 8`, `between`) and long forms for `sig`/`dp`: `..` clashes with number lexing; one spelling kept, only `±` added as an input alias.
- Inline points forms (`1. (2 pts) ...`, `[2 pts]`): ordinary text collides and it is a third spelling of `Points:`.
- Blank-line-sensitive binding of `Points:` (before or after the question): makes blank lines semantic; it is an error with a fix-it instead.
- A ```settings fenced block and `---toml` per-question blocks: unnecessary once every setting is a keyword line and credit sits on the choice.
- Star-implies-dropdown (`[[*LRU | FIFO]]`), named blanks (`[[policy = ...]]`), quoted literal blanks (`[["a | b"]]`), `within N:` for edit distance.
- `x-` prefixed keys everywhere and an alias table in the schema: one `extra:` table and `migrate` do the job.
- Free-form duration syntax (`time_limit: 30min`) and renaming Canvas date keys into a 'portable core' no exporter honours.
- Allowing blank lines or comments before the front matter fence: breaks gray-matter and previewer detection; targeted error instead.
- `${name}` variables, variables in question text, and any template logic.
- Embedded scripting or text2qti executable code blocks; `Let:`/`Where:` derived variables and compile-time variant expansion are deferred, not rejected.
- Stripping HTML comments by regex on source lines (would eat comments inside code); done on the Markdown tree instead.
- A model-to-text printer as the migration mechanism: it would delete comments and inline includes; migration is a lossless line-level rewrite.
- Silently flattening pools for the New Quizzes target, or deriving categories/tags from include paths.
- `fmt --style short|long`, renumbering questions by default, an LLM eval in CI, separate `lint`/`inspect`/`explain` subcommands, directory-walk config discovery.
