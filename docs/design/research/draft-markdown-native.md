<!-- Written by a drafting agent on 2026-12-23 from the audited research. A draft, not the specification. -->

# quizmd 2.0 format specification (draft, Markdown-native)

Status: draft for owner review. Sources: `/home/stormblessed/Code/Compilers/quiztext/docs/format.md`, the fixtures in `/home/stormblessed/Code/Compilers/quiztext/tests/fixtures/`, and the audited research supplied with the task. I made no web requests while drafting, so every statement about another tool rests on that research or on memory. Nothing here has been run through a Markdown renderer or formatter; rendering claims are reasoned from CommonMark rules.

## 1. Design rules

1. A quiz is an ordinary Markdown document: a heading per question, the prompt as plain column-0 Markdown, choices as list items, feedback as blockquotes.
2. Structure is recognised only at column 0 and only outside fenced code and HTML comments. An indented line is never structure; it belongs to the list item above it, or to the prompt.
3. Classifying a column-0 line needs that line plus the current region (front matter, fence, comment, header run, prompt, answer area, list block). There is no backtracking.
4. Each fact has one spelling. Input tolerances (`[X]`, `*` bullets, `±`) exist only so pasted text and Markdown formatters do not break a file; `quizmd fmt` rewrites them.
5. Nothing is silently reinterpreted. Duplicates, conflicts, near-miss markers and every retired 1.x construct are errors that name the line and the fix.
6. Every question except a passage must end with a response (answers, a response keyword, or blanks). This is what makes a mistyped marker fail loudly instead of becoming prompt text.
7. No embedded code execution. A quiz file is safe to compile from an untrusted source.

## 2. Files

| File | Kind | Contents |
|---|---|---|
| `name.quiz.md` | `quiz` | front matter, title, description, questions, sections, pools, passages, includes |
| `name.question.md` | `questions` | optional front matter (defaults, tags), questions only |

Both kinds parse by the same rules. The kind comes from the extension; an optional front matter key `kind: quiz` or `kind: questions` asserts it, and a mismatch is an error. Encoding is UTF-8; a BOM is stripped, CRLF is normalised to LF, and a tab counts as 4 columns. NBSP at a marker position is an error with a hint.

## 3. Front matter

- Physical line 1 is `---`, `---yaml` or `---toml`. Trailing spaces are allowed and one space before the word is tolerated. Any other word is an error listing the two accepted.
- The first later line that is exactly `---` closes the block. A column-0 `---` therefore cannot appear inside a TOML multi-line string or YAML block scalar.
- `+++` on line 1 is the error "use `---toml`". A `---` block preceded only by blank lines or comments is the error "front matter must start on line 1".
- Front matter is optional in both file kinds.
- YAML and TOML produce one data tree. It must be a mapping. Duplicate keys, non-string keys and YAML null are errors. A TOML offset date-time becomes an RFC 3339 string; TOML local dates and times are errors.
- Unknown keys are errors with a did-you-mean. Errors carry the file line.

### 3.1 Quiz keys

| Key | Type | Meaning |
|---|---|---|
| `quizmd` | integer | format version the file needs. Optional and never required; a higher number than the tool supports is an error. It does not select a grammar. |
| `kind` | `quiz` or `questions` | assertion of the file kind |
| `title` | string | quiz title, if there is no `# Title` heading. Having both is an error naming both lines. |
| `id` | slug | stable quiz identity; exported identifiers derive from it, falling back to the title |
| `shuffle_answers` | bool | default for `Shuffle:` |
| `show_correct_answers` | bool | |
| `one_question_at_a_time` | bool | |
| `allow_backtracking` | bool | positive-sense replacement for text2qti's "can't go back" |
| `default_points` | number, 0 or more | points of a question with no `Points:` (default 1) |
| `defaults` | table | question settings (section 6.2) applied to every question of a matching type |
| `tags` | list of strings | merged into every question's tags |
| `seed` | integer | seed for formula variants and pool draws |
| `language` | BCP 47 tag | carried to exporters |
| `targets` | list | targets `check` validates against |
| `keep_html_comments` | bool | default false (section 11) |
| `vars` | table of scalars | variable defaults (section 3.3) |
| `canvas` | table | Canvas-only data, using Canvas's names: `published`, `grading_type`, `assignment_group`, `outcomes` (a list), `points_possible`, `due_at`, `unlock_at`, `lock_at`, `settings` (the open New Quizzes settings map, formerly `quiz_settings`) |
| `extra` | table | user data, carried to the model untouched |

`canvas` is the only vendor namespace in 2.0; `qti`, `moodle` and `print` are reserved. Every known namespace is validated on every command. Dates are RFC 3339 with an offset. `canvas.points_possible` is a declared total: when it differs from the sum of question points, that is a warning showing both numbers. Setting an option both as a neutral key and inside `canvas.settings` is an error.

### 3.2 Question-file keys

`quizmd`, `kind`, `defaults`, `tags`, `extra`. Any other key is an error. A question-setting key written at top level gets the hint "question settings go under the question's heading".

### 3.3 Variables

`{{ name }}` in a front matter string value is replaced by a variable; names are `[A-Za-z_][A-Za-z0-9_]*`. Sources, lowest precedence first: `vars:`, then `--var name=value`. An undefined name is an error listing the names that exist. `\{{` is a literal. Substitution never applies to the document body. An unquoted YAML `key: {{ x }}` is detected and reported as "quote the value".

## 4. Document structure

```
front matter?
# Quiz title?                 (quiz files only; at most one; first content of the body)
description?                  (column-0 Markdown up to the first ## heading)
( question | section | pool | passage | include | canvas-item )*
```

| Heading | Meaning |
|---|---|
| `# Text` | the quiz title. Error in a question file, a second one, or after the first `##`. |
| `## Section: Text` | a section, a label for the `###` questions that follow |
| `## Pool: Text` | a pool: draw N of its `###` members |
| `## Passage: Text` | a passage (text region or stimulus) and its `###` questions |
| `## Text` (anything else) | a question |
| `### Text` | a question inside the open section, pool or passage; an error when none is open |
| `####` to `######` | ordinary Markdown inside the text they appear in |

- The container words `Section:`, `Pool:` and `Passage:` are case-insensitive. A question title that really begins with one is written `## \Pool: ...`.
- A container runs until the next `##` heading or end of file. Containers do not nest. A section or pool with no `###` member is an error with the hint "questions inside a section are written `###`".
- Setext headings are not used. A column-0 line made only of `=` or `-` characters is an error (section 13).
- Trailing `#` characters on a heading are stripped as in CommonMark.

### 4.1 Title and description

The quiz title is the `# Heading` or front matter `title`, exactly one of them. The description is every column-0 line between the title (or front matter) and the first `##` heading, as Markdown. There is no front matter key for it, which avoids the YAML quoting trap for Markdown text. A question file may have only blank lines and comments before its first heading.

If a file has no `##` heading and its body contains lines shaped like 1.x markers (`1.`, `*a)`, `[*]`, `Quiz title:`), the error is "this looks like a quizmd 1.x or text2qti file; run `quizmd migrate`".

## 5. Lines, indentation and regions

- A fenced code block (three or more backticks or tildes, at column 0 or indented) is verbatim to its closing fence. Nothing inside is structure. An unterminated fence is an error at its opening line.
- A column-0 line starting with `<!--` opens a comment that runs to the first `-->`; nothing may follow `-->` on that line. It is dropped.
- A list item (choice, match pair, category item, order item) continues over following lines that are blank or indented by 2 or more columns. The indent removed is the smallest indent among the item's non-blank continuation lines, so nested lists and code keep their relative indentation. An indent of exactly 1 column is an error. Meaning never depends on reaching a particular content column; `fmt` normalises to the CommonMark content column.
- In the description and in a prompt, indented lines are ordinary Markdown.
- Keywords are matched case-insensitively against a closed table, longest match first, with runs of spaces treated as one. The colon follows the keyword directly. `fmt` writes the capitalisation shown in this document.
- Booleans on keyword lines are `true`, `false`, `yes`, `no`.

## 6. Questions

```
## 1. Optional title
Setting: value                 (header run, optional)

Prompt as column-0 Markdown, with any [[blanks]].

answer area

> Feedback: ...
```

### 6.1 Heading

A leading ordinal (`\d+\.` and a space, or the ordinal alone) is ignored; the remaining text is the question's title, plain text. `## 1.` is an untitled question, `## 1. Levels` and `## Levels` are titled "Levels". A title that begins with a number and a period is written `## 3\. things`.

### 6.2 Header run (settings)

Skip blank lines after the heading. If the next line is `Key: value` with a key from the table below, it starts the header run, which continues to the first blank line. Every line in the run must be a known key (otherwise: did-you-mean, or "if this is question text, put a blank line before it"). A duplicate key is an error. A settings key anywhere else in the question is the error "`Points:` goes directly under the heading". A prompt whose first line really begins with a setting key is written `\Points: ...`.

| Key | Applies to | Value |
|---|---|---|
| `Id` | any | author slug `[a-z][a-z0-9-]*`, unique in the quiz after includes. An all-digit value is the error "Canvas item ids are written `Canvas id:`". |
| `Canvas id` | any question, passage | the existing Canvas item. Needed only by the Canvas API (`canvas-yaml`) target; ignored elsewhere. |
| `Points` | any question | number, 0 or more (default `default_points`) |
| `Tags` | any | comma-separated; letters, digits, `-`, `_` |
| `Shuffle` | choices, dropdown blanks, matching, categorization | bool; unset, `shuffle_answers` decides |
| `Scoring` | multiple answers, matching | `partial` (default) or `all-or-nothing` |
| `Min words`, `Max words` | essay | integer |
| `Word count`, `Spell check`, `Rich text` | essay | bool |
| `Max files` | file upload | integer |
| `Top label`, `Bottom label` | ordering | text |
| `Pick`, `Points each` | pool heading only | integer; number |

A setting on a question type it does not apply to is an error when written on the question, and is skipped silently when it came from `defaults`. Resolution order: built-in, quiz `defaults`, question-file `defaults`, the question's own header run.

### 6.3 Prompt

Everything from the header run to the first answer-area line is the prompt: GitHub-flavoured Markdown, raw HTML passed through, `$x^2$` inline LaTeX. Once the answer area has begun, a column-0 line of plain text is the error "question text must come before the answers". A question with no response is the error "question has no answer".

In a prompt, one family of near-miss lines is an error instead of text: a bullet followed by a malformed choice mark (`-[x] L1`, `- [x]L1`, `- [ x ] L1`), and `=` followed directly by a non-space.

### 6.4 Answer area

Line shapes, all at column 0:

| Shape | Meaning |
|---|---|
| `- (x) text`, `- ( ) text` | single-choice item, correct or wrong |
| `- (50%) text`, `- (0.5 pt) text`, `- (x 75%) text` | single-choice item with partial credit |
| `- [x] text`, `- [ ] text` | multiple-answers item |
| `= value` | an accepted typed answer |
| `Essay:`, `Upload:`, `Match:`, `Distractors:`, `Category:`, `Order:`, `Formula:`, `Var:`, `Tolerance:`, `Variants:`, `Display:` | response keywords (section 7) |
| `> Label: text` | feedback (section 8) |

The bullet may be `-`, `*` or `+` (Markdown formatters change it); `fmt` writes `-`. Inside the mark, `x`, `X` and `*` mean correct, and a space or nothing means wrong; `fmt` writes `x` or one space. One or more spaces must follow the mark.

A real task list or a bullet that begins with `(x)` in a prompt is written `- \[ ] step` or indented; both keep it as content.

A response keyword that is really prose at the start of a prompt line is written `\Formula: ...`. An unescaped one usually fails loudly (a bad expression, or two response kinds in one question), and the message says how to escape it.

## 7. Question types

The type follows from the lexical shape of the response, never from the wording of the text. Two response kinds in one question is an error naming both lines.

### 7.1 Multiple choice

```markdown
## 1. Levels
Points: 2

Which level is closest to the core?

- (x) L1
- (50%) L2
- ( ) DRAM
```

At least two items and exactly one `x`. A weight is a percentage of the question's points (0 to 100, decimals allowed) or absolute points (`pt` or `pts`); it is stored as written and computed exactly. `(x)` is worth 100% unless a weight follows it. Negative weights are an error in 2.0. Choices have no letters.

### 7.2 True/false

```markdown
## 2.

DRAM keeps its contents without power.

= false
```

`= true` or `= false`, case-insensitive. A two-item `(x)` list of True and False is an ordinary multiple choice; nothing is inferred from choice text.

### 7.3 Multiple answers

```markdown
## 3.
Scoring: all-or-nothing

Which are caches?

- [x] L1D
- [ ] TLB
- [x] L2
```

At least one `[x]`. Weights are not allowed on `[ ]` items. Mixing `( )` and `[ ]` items in one question is an error. A question with exactly one `[x]` gets a note: "checkboxes; for one right answer use `(x)`".

### 7.4 Numeric

```markdown
## 4. AMAT

AMAT in ns?

= 6 +- 0.5
```

Forms: `= 5`, `= 5 +- 0.1`, `= 5 +- 10%`, `= [2, 8]`, `= 1.345 sig 4`, `= 1.35 dp 2`. Numbers allow a sign, decimals, exponents and `_` separators, with no decimal comma. Several `=` lines are alternatives. `±` is accepted for `+-` and rewritten by `fmt`. Authored numbers are stored as strings.

Errors: a range with min above or equal to max; `+- x%` of zero; a trailing word such as `5 ns` ("put the unit in the question").

Warning: an exact non-integer with no tolerance, `sig` or `dp` ("write `+- 0` to confirm").

### 7.5 Short answer

```markdown
## 5.

Who maintains gem5?

= "The gem5 community"
= "gem5 community"
```

A text answer is always in straight double quotes, with `\"` and `\\` as escapes. An unquoted value that is not a number or `true`/`false` is the error "put text answers in quotes". Curly quotes get their own hint. Matching is case-insensitive exact text; the answer is not Markdown. For other match modes, write the question with one blank (7.6).

### 7.6 Fill in the blanks

```markdown
## 6.

Lines are [[64 | sixty-four]] bytes, the policy is [[select: *LRU | FIFO]],
the file is [[close 2: config.py]] and the output [[contains: hits]].
```

| Blank | Meaning |
|---|---|
| `[[a]]`, `[[a \| b]]` | exact text, any of the alternatives (alternatives are separated by a bare `|`) |
| `[[contains: a \| b]]` | answer contains the text |
| `[[close 2: a]]` | within edit distance 2; the distance is required |
| `[[regex: p]]` | regular expression, raw up to `]]`, no escapes, no splitting |
| `[[select: *a \| b]]` | dropdown; exactly one option starts with `*` |

- A mode is recognised only as one of those words followed by a colon and a space, case-insensitively. A near-miss word before `: ` (for example `selct:`) is an error with a did-you-mean; any other text with a colon (`std::vector`, `10:30`) is a literal answer.
- Escapes inside non-regex blanks: `\|`, a leading `\*`, and a leading backslash before a mode word (`[[\contains: x]]`). A `*` at the start of an option outside `select:` is the error "did you mean `[[select: ...]]`?". Commas in a `select:` with one option get "separate choices with |".
- Blanks are not recognised in code spans, code blocks or `$math$`. `\[[` is a literal. An answer containing `]]` cannot be written.
- A question with blanks takes no answer area. If it has one, the error adds "write `\[[` for literal brackets". Inside a table cell the separator must be written `\|` for Markdown's sake; the parser treats that as a separator only in a table row.

### 7.7 Essay

```markdown
## 7.
Max words: 300

Why are larger lines slower to fill?

Essay:

> Solution: They take more bus cycles.
```

`Essay:` takes no value.

### 7.8 File upload

```markdown
## 8.
Max files: 2

Upload your patch.

Upload: pdf, zip
```

The value is an optional comma-separated list of extensions; `Upload:` alone accepts any type.

### 7.9 Formula

```markdown
## 9. Amdahl

What is the speedup when F=`F` and n=`n`?

Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100
Tolerance: 1%
Variants: 5
```

- `Formula:` is one expression: `+ - * / ^`, parentheses, constants `pi` and `e`, functions `sqrt abs ln log exp sin cos tan asin acos atan pow min max round floor ceil`. `^` is right-associative and binds tighter than unary minus. There is no implicit multiplication. Trigonometry is in radians. `log` is base 10 and `ln` is natural. A variable may not be named after a constant or function.
- `Var: NAME from LOW to HIGH[, N decimals]`. The default is 0 decimals, with a warning when that leaves fewer distinct values than `Variants`.
- `Tolerance:` is `1%` or an absolute number (default exact). `Variants:` is 1 to 200 (default 10). `Display: scientific` is optional.
- A code span whose whole content is a declared variable name is that variable, which is Canvas New Quizzes' own convention. A literal is written with double backticks.
- Errors: a formula variable with no `Var:`, an unused `Var:`. Warning: a `Var:` never shown in the prompt.
- Variants are generated deterministically from `seed`, the question's `Id` and the variable name. Without an `Id` the derivation is positional and changes when questions are reordered.

### 7.10 Matching

```markdown
## 10.

Match each level to its latency.

Match:
- L1 -> 1 ns
- DRAM -> 100 ns

Distractors:
- 1 s
```

`Match:` and `Distractors:` have no value and are followed by a bullet list; blank lines may come before and between items. Each pair splits at the first ` -> ` with whitespace on both sides, so `p->next` is literal. `\->` is a literal arrow, and `→` is accepted and rewritten. Equal right-hand sides are one option. Both sides are inline Markdown in the model; the Canvas exporter flattens them and warns only when formatting was present.

### 7.11 Categorization

```markdown
## 11.

Classify each component.

Category: Hardware
- TLB
- L1 cache

Category: Software
- Scheduler

Distractors:
- Coffee
```

A `Category:` with no items is an error.

### 7.12 Ordering

```markdown
## 12.
Top label: Fastest
Bottom label: Slowest

Order from fastest to slowest.

Order:
1. L1
2. L2
3. DRAM
```

File order is the correct order. Numbers must be all `1.` or exactly 1, 2, 3 and so on; anything else is an error saying so, which catches a list written scrambled. Items are Markdown and may continue on indented lines.

### 7.13 Passage (text region, stimulus)

```markdown
## Passage: Trace

Read the trace before answering.

### 13.

How many misses occur?

= 3
```

The passage body is column-0 Markdown up to the next heading. A passage with no `###` question is a standalone text region. `Canvas id:` is optional. Only the Canvas API target reports its absence, as a diagnostic that `--strict` refuses.

### 7.14 Pool (pick N of M)

```markdown
## Pool: Cache arithmetic
Pick: 1
Points each: 2

Include: [AMAT bank](bank/caches/amat.question.md)

### Variant A

AMAT with a 1 ns hit, 5% misses and a 100 ns penalty?

= 6 +- 0.1
```

`Pick` defaults to 1 and `Points each` to `default_points`. A member that sets `Points:` is an error.

Export mapping:

| Target | Result |
|---|---|
| QTI 2.1 | a section with selection |
| Canvas Classic QTI 1.2 | a question group |
| Canvas New Quizzes | an error, unless `--pools flatten` or `--pools omit` is given. Flattening reports `pool-flattened` with the resulting question count and points; `--strict` refuses it. |

Nothing with unknown import behaviour is emitted silently.

### 7.15 Verbatim Canvas item

A column-0 fenced block with the info string `canvas-item` holds one New Quizzes item as YAML (always YAML). It is an item of its own and ends the question before it. Other exporters omit it with a diagnostic. Any other fenced block is prompt content.

## 8. Feedback and solutions

A feedback block is a blockquote whose first line starts with a label:

| Label | Meaning |
|---|---|
| `> Feedback:` | general feedback at column 0; that choice's feedback when indented under a choice |
| `> Correct:`, `> Incorrect:` | shown on a correct or an incorrect answer (column 0 only) |
| `> Solution:` | never shown to students; kept in the model for answer keys; exported as grader notes on essay and upload questions |

- The block continues over following `>` lines; the label is read only on its first line. There is no lazy continuation.
- A continuation line that starts with a label is the error "put a blank line between feedback blocks".
- A second block of the same kind on the same target is an error.
- Column-0 feedback may appear anywhere in the question after the header run. Attachment is by indentation, never by position.
- Any blockquote not starting with a label is ordinary content. A quote that must start with a label word is written `> \Feedback: ...`.

## 9. Includes and paths

`Include: path` or `Include: [label](path)` at column 0 inserts the questions of a question file. It ends the question before it and may sit under a pool, section or passage heading, where its questions become members. Question files include nothing themselves.

Every path (includes, links, images) is relative to the file that contains it; a leading `/` means the root directory (`-C`). Paths that leave the root (`..`, absolute paths, symlinks) are errors. `file:alias` and `page:slug` links are resolved by the Canvas exporter only and reported as unresolvable by others. Settings may not precede an `Include:`.

## 10. Escapes

Backslash is the only escape, and it is needed only in these places:

| Write | To get |
|---|---|
| `\[[` | literal `[[` |
| `\$` | literal dollar sign |
| `- \[ ] x`, `- \(x) y` | a bullet that is not a choice |
| `\Points:`, `\Formula:`, `> \Feedback:`, `## \Pool:` | a keyword as text |
| `\|`, leading `\*`, `[[\contains: x]]` | literals inside a blank |
| `\->` | an arrow inside a match side |
| `\"` | a quote inside a text answer |
| `\{{` | literal braces in front matter |

Code spans and code blocks protect everything. A paragraph containing `= ~ # { } : -> |` at non-structural positions compiles unchanged; this is a conformance test.

## 11. Comments

`<!-- ... -->` is the only comment form. A column-0 comment is dropped. A comment inside prompt, choice or feedback text is removed from the rendered output at the Markdown AST level (never inside code) and a note reports the line. `keep_html_comments: true` restores passthrough. `<!-- quizmd: ... -->` is reserved for tool-written data.

## 12. Grammar

Regions: `front-matter` (line 1 only), `fence`, `comment`, `canvas-item`. Outside them, a column-0 line is classified in this order:

```
blank        = *WSP
fence-open   = 3*"`" [info] / 3*"~" [info]
comment-open = "<!--" ...
heading      = 1*3"#" SP text
bad-rule     = 3*("-" / "_" / "=") *WSP        ; error (section 13)
choice       = bullet 1*SP mark 1*SP text
bullet       = "-" / "*" / "+"
mark         = "(" [ "x" / "X" / "*" / SP ] [ *SP weight ] ")"
             / "[" [ "x" / "X" / "*" / SP ] "]"
weight       = number "%" / number SP ("pt" / "pts")
answer       = "=" 1*SP ( number-form / DQUOTE text DQUOTE / "true" / "false" )
number-form  = number [ *SP ("+-" / "±") *SP number ["%"] ]
             / number 1*SP ("sig" / "dp") 1*SP digits
             / "[" number "," number "]"
feedback     = ">" [SP] label ":" [SP text]     ; then *( ">" text )
label        = "Feedback" / "Correct" / "Incorrect" / "Solution"
keyword      = known-key ":" [ 1*SP value ]
list-item    = bullet 1*SP text / digits ("." / ")") 1*SP text   ; only inside a list block
text         = anything else                    ; description or prompt, else an error
```

An indented non-blank line is a continuation of the open list item or feedback target, or text in a prompt. The payload grammars (blank, pair, `Var:`, formula expression) are those given in section 7. The grammar file and numbered spec examples (input plus expected model or diagnostic code) form the conformance suite; expected output holds Markdown source, never rendered HTML.

## 13. Errors

All diagnostics are `{code, severity, message, file, line, column?, help, fix?}`. The parser recovers at the next heading and reports every broken question in one run. Codes are stable.

| Code | Trigger |
|---|---|
| `legacy-file` | body has 1.x markers and no `##` heading |
| `legacy-fence` | column-0 `---` after front matter: "question settings are `Key: value` lines under the heading; for a rule write `***`" |
| `legacy-essay` | column-0 `___`: "write `Essay:`" |
| `setext-line` | a line of only `=` or `-` |
| `unknown-key` | front matter or header run key, with did-you-mean |
| `duplicate` | a datum set twice (title, setting, feedback, option), naming both lines |
| `misplaced-setting` | a settings key outside the header run |
| `text-after-answers` | column-0 prose in the answer area |
| `no-response` | a question with no answer, response keyword or blanks |
| `mixed-response` | two response kinds |
| `malformed-choice` | near-miss choice bullet |
| `choice-count` | single choice without exactly one `x`; multiple answers without any |
| `unquoted-text-answer` | `= word` |
| `blank-mode` | near-miss blank mode |
| `indent-one` | a continuation indented by one column |
| `orphan-level-3` | `###` with no open container |
| `empty-container` | a section or pool with no members |
| `path-escape` | a path outside the root |
| `pool-flattened` | a pool exported flattened (warning; refused under `--strict`) |
| `html-comment-removed` | note |

Lint warnings in `check`: non-integer exact numeric answer, a variable with too few distinct values, duplicate choices, every choice correct, image without alt text, a single `[x]`.

## 14. Versioning

- The format version is an integer major. `quizmd: 2` in front matter is an optional assertion. A later version may never give a valid line a different meaning; removed constructs become errors that name `quizmd migrate`.
- The 2.0 parser reads 2.0 only, with no sniffing and no mixed dialects.
- The frozen 1.x reader stays for one major behind `--syntax 1` (the input for the Go byte-parity comparison) and inside `migrate`.
- The serialised model has its own `model_version`.

## 15. Migration from 1.x and text2qti

`quizmd migrate [--check|--write] FILES` reads with the frozen 1.x line classifier and rewrites line by line. It keeps comments and blank lines and leaves `Include:` lines as includes. The test for every rule: the model of the 1.x file equals the model of the migrated file, and `fmt` is idempotent on the output.

| 1.x | 2.0 | Converter |
|---|---|---|
| `Quiz title:` / front matter `title` | `# Title` or `title` | writes `# Title` when there is no front matter title |
| `Quiz description:`, `instructions:` | prose under the title | dedents the hanging indent |
| `Shuffle answers:` and the other option lines | front matter keys | creates front matter; `Can't go back: true` becomes `allow_backtracking: false` |
| `published`, `due_at`, `group`, `quiz_settings`, ... | under `canvas:` | moves the keys (`group` to `assignment_group`, `quiz_settings` to `settings`); refuses with a message where it cannot preserve a YAML comment |
| `{{ .Vars.x }}` | `{{ x }}` | rewrites |
| `Title: T` + `1.  text` | `## 1. T`, then the prompt at column 0 | dedents the continuation lines; column-0 text that would now be structure is escaped |
| `Points:` and `---` settings blocks | header-run lines | `max_words: 300` becomes `Max words: 300` |
| `answer_points: {b: 1}` | weight in the mark, `- (1 pt) ...` | by position; uses a percentage when exact |
| `Id: 1502689` | `Canvas id: 1502689` | rewrites |
| `*a)` / `a)` | `- (x)` / `- ( )` | drops the letters |
| True/False pair | `= true` / `= false` | keeps the exported type |
| `[*]` / `[ ]` | `- [x]` / `- [ ]` | |
| `*   answer` | `= "answer"` | escapes quotes |
| `=   5 ...` | `= 5 ...` | spacing only |
| `____` | `Essay:` | |
| `^^^^ pdf, zip` | `Upload: pdf, zip` | |
| `...` after the question / after a choice | `> Feedback:` at column 0 / indented under the choice | positional rewrite |
| `+`, `-`, `!` | `> Correct:`, `> Incorrect:`, `> Solution:` | |
| `[[~2: x]]` | `[[close 2: x]]` | also escapes `|` and a leading `*` in existing plain blanks |
| `Match: a -> b` lines | `Match:` and bullets | inserts spaces around an unspaced arrow |
| `Distractor: x` | `Distractors:` and bullets | groups consecutive lines |
| `Category:` with indented items | `Category:` with bullets | |
| `1)`, `2)` plus label lines | `Order:` list; labels in the header run | |
| `Var: F [0, 1] 2` | `Var: F from 0 to 1, 2 decimals` | |
| `Answers: 5 +- 1% sci` | `Variants: 5`, `Tolerance: 1%`, `Display: scientific` | |
| `Text title:` / `Text:` | `## Passage: title` and body | following questions stay outside it (text2qti meaning) |
| `GROUP` / `pick:` / `points per question:` / `END_GROUP` | `## Pool:` with `###` members | 1.x rejected these, so this path is for text2qti input |
| ```` ```item ```` | ```` ```canvas-item ```` | |
| `%`, `COMMENT` ... `END_COMMENT` | `<!-- -->` | |
| root-relative `Include: bank/x` | `Include: /bank/x` | |
| first-line `---` block in a question file | header run of the first question | |
| text2qti `feedback is solution:` and similar | no equivalent | reported, not guessed |
| executable code blocks | not supported | reported |

Behaviour changes that are not spellings: HTML comments in text are stripped by default; `Points: 0` is legal; true/false is no longer inferred; identifiers derive from `id` and `Id` when present; text regions need no Canvas id.

## 16. Tooling the format assumes (non-normative)

- `quizmd check` with `--message-format json` and `--target`.
- `quizmd fmt`, built on a lossless line list; it does not renumber.
- `quizmd migrate`.
- `quizmd export --to canvas|canvas-classic|qti21|json|canvas-yaml|html`, with `qti` and `build` kept as deprecated aliases.
- A typed neutral model with Canvas as one exporter, and a JSON Schema generated from the Rust types.
- Later: HTML preview and answer key, importers (the Canvas-shaped `quiz.yml` first, then Canvas QTI, GIFT/Aiken/Respondus), Moodle XML, asset packaging, editor grammar and LSP.

## Full example

````text
---
quizmd: 2
id: caches-a1
shuffle_answers: true
show_correct_answers: false
default_points: 1
tags: [caches]
seed: 2026
vars:
  a1_due: "2026-12-10T23:59:00-07:00"
canvas:
  published: false
  assignment_group: Assignments
  due_at: "{{ a1_due }}"
---

# Caches

Answer **every** question. Calculators are allowed.

<!-- Instructor note: column-0 comments are never exported. -->

## Section: Part 1. Hierarchy

### 1. Levels
Id: closest-level
Points: 2
Shuffle: false
Tags: hierarchy

Which level is closest to the core?

- (x) L1
  > Feedback: Right, L1 is per core.
- (50%) L2
- ( ) DRAM

> Feedback: Think about latency.

> Correct: Well done.

> Incorrect: Look again.

### 2.

DRAM keeps its contents without power.

= false

### 3.
Scoring: all-or-nothing

Which are caches?

- [x] L1D
- [ ] TLB
- [x] L2

## 4. AMAT

AMAT in ns, for this loop?

```c
for (int i = 0; i < n; i++) {
    a[i] = b[i] & 0xff;   // [[not a blank]] inside code
}
```

= 6 +- 0.5
= [5.5, 6.5]

## 5.

Miss rate?

= 0.028695 sig 4

## 6.

Who maintains gem5?

= "The gem5 community"
= "gem5 community"

## 7.

Lines are [[64 | sixty-four]] bytes, the policy is [[select: *LRU | FIFO]],
the file is [[close 2: config.py]], the output [[contains: hits]] and the
flag matches [[regex: ^-O[0-3]$]]. A literal: \[[not a blank]].

## 8. Line size
Min words: 50
Max words: 300
Word count: true

Why are larger lines slower to fill?

Essay:

> Solution: They take more bus cycles.

## 9.
Max files: 2

Upload your patch.

Upload: pdf, zip

## 10. Amdahl

What is the speedup when F=`F` and n=`n`?

Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100
Tolerance: 1%
Variants: 5

## 11.

Match each level to its latency.

Match:
- L1 -> 1 ns
- DRAM -> 100 ns

Distractors:
- 1 s

## 12.

Classify each component.

Category: Hardware
- TLB
- L1 cache

Category: Software
- Scheduler

Distractors:
- Coffee

## 13.
Top label: Fastest
Bottom label: Slowest

Order from fastest to slowest.

Order:
1. L1
2. L2
3. DRAM

## Passage: Trace

Read the following trace before answering.

| Access | Line |
|-------:|-----:|
| 1      | 2    |
| 2      | 7    |

### 14.

How many misses occur?

= 3

## Pool: Cache arithmetic
Pick: 1
Points each: 2

Include: [AMAT bank](bank/caches/amat.question.md)

### Variant A

AMAT with a 1 ns hit, 5% misses and a 100 ns penalty?

= 6 +- 0.1

### Variant B

AMAT with a 2 ns hit, 10% misses and a 50 ns penalty?

= 7 +- 0.1

## 15. Honor code
Points: 0

I have read the honor code.

- (x) Yes
- ( ) No

Include: [Ordering bank](/bank/order.question.md)

```canvas-item
# One Canvas New Quizzes item as YAML, exactly as a 1.x ```item block held it
# (for example a hot spot question). Other exporters omit it with a diagnostic.
entry_type: Item
```
````

## Open questions

- Layout: this draft picks one heading per question with the prompt at column 0 (no hanging indents, clean error recovery at headings, GitHub outline). The alternative is a numbered list item with nested answers, which is closer to text2qti but keeps content-column indentation. The auditor asked for both to be prototyped on gem5.quiz.md and markdown.quiz.md before choosing; do you want that prototype before committing?
- Heading levels: `##` is a question, `## Section:/Pool:/Passage:` are containers, and `###` is a question inside one. Adding a part heading therefore means demoting its questions to `###`. Is that acceptable, or should containers end explicitly instead?
- Title home: the draft allows exactly one of `# Title` or front matter `title` and recommends the heading. Should one of them be the only form? Front matter is easier for gray-matter tooling; the heading renders and has no YAML quoting trap.
- Description home: the draft makes body prose under the title the only description and removes front matter `instructions`. Confirm, or keep a front matter key as well?
- Typed answers: `= 6 +- 0.5`, `= "text"`, `= true` with no inference, versus keyword lines (`Answer:`) that other auditors preferred for short answers. Are quoted text answers acceptable for instructors?
- Settings as `Key: value` lines under the heading (the form four auditors converged on) versus Pandoc heading attributes `## Title {points=2}`, which are more Markdown-native but read as programmer syntax. Confirm key lines.
- Partial credit in the choice mark: `- (50%)`, `- (0.5 pt)`, `- (x 75%)`. Allow both percent and points, or one unit only? Percent is scale-invariant; points are exact and match Canvas.
- True/false is no longer inferred from choices reading True and False; it is `= true` / `= false`, and migrate rewrites old pairs. Confirm dropping the inference.
- Is `Essay:` (a keyword with no value) acceptable in place of `____`? `____` was dropped because it is a Markdown thematic break that formatters rewrite to `---`.
- `Id:` now means an author slug and `Canvas id:` the Canvas item. An all-digit `Id:` is an error, so nothing changes meaning silently. Two auditors preferred a fresh word (`Key:` or `Name:`) and reserving `Id:`. Which?
- Path base: every path becomes relative to the containing file, with a leading `/` for the root. This breaks 1.x root-relative `Include:` lines (migrate rewrites them). Confirm.
- HTML comments inside question text are stripped by default, which changes output bytes relative to the Go reference. Confirm the default.
- Go reference parity: is byte equality with canvas-sync kept only for `--syntax 1` input, does canvas-sync adopt the quizmd model output as its interchange, or is parity retired? Almost every 2.0 construct has no Go counterpart.
- Pools: the draft errors on the Canvas New Quizzes target unless `--pools flatten|omit` is given. Someone needs to test on a real Canvas instance what 'import as New Quizzes' does with a QTI selection section and with a text-only item before the defaults are final. Will you run that test?
- Canvas vendor key names: `assignment_group` (clearer) or keep `group` (the current key)? And do `time_limit_minutes` and `attempts` become neutral keys now, or stay under `canvas.settings` until an exporter writes them (the draft's choice)?
- Naming: the research found an existing PyPI package `quizmd` already at 2.x and an npm `quizmd`; crates.io appeared free. Keep the name and binary `quizmd`, and keep the `.quiz.md` / `.question.md` extensions? Is the Canvas-shaped `.quiz.yml` still accepted as input?
- Markdown formatter survival: is it a requirement that Prettier, mdformat and markdownlint leave a quiz unchanged? The syntax was chosen to survive them by reasoning only (any bullet character, no `____`, list numbering all-1 or ascending); it needs a test before it is promised.
- Deferred features to confirm as out of 2.0: case-sensitive blanks (Canvas support unverified), a unit setting for numeric answers, `step` / `one of` / `except` for `Var:`, derived variables (`Let:` / `Where:`), tag-query includes, choice subsampling, weighted multiple-answers, named blanks.
- Should `fmt` leave question ordinals alone (the draft), strip them, or renumber on request?
- Is the one-major deprecation window for the frozen 1.x reader (`--syntax 1`) the right length?

## Rejected ideas

- Inline brace attributes on question or choice text (`{points=2}`, `{50%}`, `{.essay}`): they collide with LaTeX, code and set notation, and read as programmer syntax.
- Brace or bracket placeholders for formula variables (`{F}`, `{{F}}`, `[F]`): backticks are Canvas New Quizzes' own convention and braces collide with LaTeX. Kept backticks, with double backticks for a literal.
- Lazy (unindented) continuation of list items: it turns mistyped markers into silent text.
- Type inferred from list shape (ordered list means ordering, arrow means matching, tick count means single or multiple choice): a keyword always introduces the list, and `( )` versus `[ ]` is explicit.
- Heading role inferred from what follows (question title versus text region): roles are lexical (`Section:`, `Pool:`, `Passage:` prefixes and heading level).
- A general optional `Type:` line: a second source of truth. The response shape states the type.
- `=` with numeric-versus-text inference, and `Answer:` with inference: text answers are always quoted, so a typo is an error, not a wrong answer key.
- A per-question fenced or `---` settings block (YAML or TOML): only `answer_points` needed structure, and that moved into the choice mark. `---` now means front matter only.
- Two parser dialects selected by a front matter key or by sniffing: 2.0 reads 2.0, old constructs are errors with a migrate hint, and the 1.x reader sits behind `--syntax 1` and `migrate`.
- A permanent alias table for 1.x spellings with deprecation warnings: under the heading layout 1.x lines cannot be mixed in, so migrate is the single path.
- `..` and `a to b` numeric ranges, `(4 sig figs)` and other extra spellings: `[min, max]`, `sig` and `dp` stay the only forms; only `±` is tolerated on input.
- A second quoting mechanism for blanks (`[[exact: ...]]` or `[["a | b"]]`): backslash is the only escape.
- Star-implies-dropdown in blanks and named blanks (`[[policy = ...]]`): silent mis-grading and collisions with `=` in answers.
- Sticky state across questions (Respondus-style `Points:` carrying forward, GIFT `$CATEGORY`): `default_points` and `defaults:` replace it; container settings are scoped, not sticky.
- Categories or tags derived from include directory paths, and `/` as a path separator in section titles: hidden behaviour.
- `x-` prefixed keys everywhere: replaced by a single `extra:` table so the strict key check still catches typos.
- Durations as strings (`30min`, `PT30M`): no exporter writes a time limit yet; if added it will be a number of minutes.
- A project file discovered by walking up directories, and a three-level cascade: left out of the format spec; if added, one explicit file in the root.
- Embedded scripting or executable code blocks: an explicit non-goal.
- GIFT-style global escaping of common punctuation and one-letter type codes: explicit non-goals.
- A `quizmd spec --brief` subcommand, an LLM eval in CI, separate `lint` / `inspect` / `explain` subcommands, a lock-file sidecar for Canvas ids: tooling scope creep or no writer exists for them.
- Unaudited programmatic ideas not adopted in 2.0 (formula on the `=` line, compile-time variant expansion for all types, `show: N` subsampling, pool-by-query, `{{ }}` in question text): the syntax leaves room for them but none is specified.
