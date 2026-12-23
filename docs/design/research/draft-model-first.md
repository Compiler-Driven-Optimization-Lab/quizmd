<!-- Written by a drafting agent on 2026-12-23 from the audited research. A draft, not the specification. -->

# quizmd 2.0 format specification (draft, model-first)

Status: draft for owner review. Sources read: `/home/stormblessed/Code/Compilers/quiztext/docs/format.md`, the fixtures under `/home/stormblessed/Code/Compilers/quiztext/tests/fixtures/`, and the marker table in `/home/stormblessed/Code/Compilers/quiztext/crates/quiztext/src/parse.rs`. I did not use the web in this pass: every statement about another tool (text2qti, Canvas, Moodle, QTI, gray-matter) rests on the audited research handed to me or on memory, and is marked "unverified" where it matters.

## 0. Design rules (normative)

1. **The model is the format.** A quiz is a value of the quiz model (section 2), versioned and described by a JSON Schema. The text syntax (sections 3-12) is one surface for that model; `name.quiz.json` is the other. Every text construct maps to exactly one model field, and every model field has exactly one canonical text spelling.
2. **Round trip.** `parse(print(m)) == m` for every valid model `m`. `print(parse(t))` is the canonical text of `t` with includes expanded and comments dropped. `fmt` works on lines, not on the model, and keeps comments, includes and blank lines.
3. **Column 0 is structure, indentation is content.** A line that starts at column 0 is a marker, a keyword line, a heading, a comment or a fence. A line that starts with a space or tab is content of the line above. Nothing indented is ever structure, so Markdown inside question text (lists, `1.`, `-`, `---`, `> Feedback:`, task lists, code) can never be misread.
4. **No silent reinterpretation.** A line that was valid in 1.x either means the same in 2.0, or is accepted as a legacy spelling with a warning, or is an error that names the fix. The few unavoidable exceptions are listed in section 14.3.
5. **One canonical spelling.** Each construct has one canonical spelling, which `print` and `fmt` emit. Legacy spellings are accepted with warning `legacy-syntax` and removed in 3.0. A small set of silent aliases exists for characters people paste (`±`, `→`) and for `[*]` and `____`.
6. **No silent overwrite.** Setting the same thing twice (two `Feedback:` lines, `title` in front matter and a `Quiz title:` line, two `Points:` in one header run) is an error that names both lines.
7. **No vendor names in the core.** Canvas data lives under `canvas:` in front matter, in `Canvas id:` lines and in `item canvas` blocks.
8. **No sticky state, no code execution.** A header applies to one question. Files contain no executable code and are safe to compile from untrusted sources; paths cannot leave the root directory.

## 1. File kinds

| File | Kind | Contents |
|---|---|---|
| `name.quiz.md` | `quiz` | front matter, description, items |
| `name.question.md` | `questions` | optional front matter, questions only (a bank) |
| `name.quiz.json` | either | the model as JSON (section 2) |
| `name.quiz.yml` | legacy | Canvas New Quizzes shape; read only by the Canvas backend, never an authoring format |

Both text kinds are parsed by the same grammar. The kind comes from the front matter key `kind: quiz | questions`; when the key is absent it comes from the file extension. A `questions` file may not contain: `Description:`, `Text:` regions, pools, headings, `Include:`, `Canvas id:`, vendor item blocks, or quiz-level front matter keys. Each is an error `not-in-question-file`.

Encoding is UTF-8. A leading BOM is ignored. CRLF is read as LF. A tab advances to the next multiple of 4 columns (text2qti's rule). Mixed tabs and spaces within one block is warning `mixed-indent`.

## 2. The quiz model

### 2.1 Shape

All numbers an author typed (points, numeric answers, tolerances, variable bounds) are **decimal strings** in the model, so `1.350`, `1_000` and exact decimals survive. Text fields are Markdown source strings (CommonMark + GFM + `$inline math$`), never rendered HTML. Each item carries `base`, the directory (relative to the root) that its relative links resolve against; this is what keeps included questions correct after expansion. Source positions are not in the model; they go in an optional parallel `source_map` so that two equal quizzes compare equal.

```json
{
  "quizmd_model": "2.0",
  "kind": "quiz",
  "id": "caches-a1",
  "title": "Caches",
  "description": "Answer **every** question.",
  "language": "en",
  "tags": ["caches"],
  "seed": "2026",
  "delivery": {
    "shuffle_answers": true,
    "show_correct_answers": false,
    "one_question_at_a_time": false,
    "allow_backtracking": true,
    "time_limit_minutes": 30,
    "attempts": 1
  },
  "defaults": {"points": "1"},
  "targets": ["canvas"],
  "vendor": {"canvas": {"published": false}},
  "extra": {},
  "items": [
    {"kind": "heading", "level": 1, "title": "Part 1: Recall"},
    {"kind": "question", "type": "multiple_choice", "key": "closest-level",
     "title": "Levels", "points": "2", "tags": [], "base": "",
     "text": "Which level is closest to the core?",
     "shuffle": false,
     "choices": [
       {"text": "L1", "correct": true, "feedback": "Right, L1 is per core."},
       {"text": "L2", "correct": false, "credit": {"value": "50", "unit": "percent"}},
       {"text": "DRAM", "correct": false}
     ],
     "feedback": {"general": "Think about latency.", "correct": "Well done.", "incorrect": "Look again."}}
  ]
}
```

### 2.2 Item kinds

| `kind` | Fields |
|---|---|
| `question` | common fields + per-type fields (2.3) |
| `text` | `title?`, `text`, `key?`, `base`, `vendor?` (a passage / stimulus with nothing to answer) |
| `heading` | `level` 1-6, `title` (a flat section label) |
| `pool` | `title?`, `pick` (integer >= 1), `points_each` (decimal string), `items` (questions only) |
| `vendor_item` | `target` (e.g. `canvas`), `data` (object, verbatim) |

Common question fields: `type`, `key?`, `title?`, `points`, `tags`, `text`, `base`, `feedback?: {general?, correct?, incorrect?}`, `solution?`, `vendor?: {canvas?: {id}}`.

### 2.3 Question types

| `type` | Type-specific fields |
|---|---|
| `multiple_choice` | `choices: [{text, correct, credit?: {value, unit: percent\|points}, feedback?}]` (exactly one `correct`), `shuffle?` |
| `true_false` | `answer: boolean`, `true_feedback?`, `false_feedback?` |
| `multiple_answers` | `choices: [{text, correct, feedback?}]` (at least one correct), `scoring: partial\|all-or-nothing`, `shuffle?` |
| `short_answer` | `answers: [string]` (plain text, exact match), `case_sensitive?` |
| `numeric` | `answers: [NumericAnswer]`, `unit?` |
| `essay` | `min_words?`, `max_words?`, `word_count?`, `spell_check?`, `rich_text?` |
| `upload` | `file_types: [string]`, `max_files?` |
| `fill_blanks` | `text` holds placeholders `[[1]]`, `[[2]]`...; `blanks: [Blank]`, `case_sensitive?`, `shuffle?` |
| `formula` | `formula` (expression source), `variables: [{name, min, max, decimals}]`, `variants` (1-200, default 10), `tolerance: {value, unit: absolute\|percent}`, `display: decimal\|scientific`, `unit?` |
| `matching` | `pairs: [{left, right}]`, `extras: [string]`, `scoring`, `shuffle?` (plain text) |
| `categorization` | `categories: [{name, items: [string]}]`, `extras: [string]`, `shuffle?` (plain text) |
| `ordering` | `items: [text]` in correct order, `top_label?`, `bottom_label?` |

`NumericAnswer` is one of: `{form:"exact", value}`, `{form:"margin", value, margin, margin_unit: absolute|percent}`, `{form:"range", min, max}`, `{form:"precision", value, digits, precision: significant|decimals}`.

`Blank` is one of: `{match:"exact"|"contains", answers:[string]}`, `{match:"close", distance, answers:[string]}`, `{match:"regex", pattern}`, `{match:"select", options:[{text, correct}]}`.

### 2.4 JSON Schema (draft 2020-12, condensed)

The published schema is generated from the Rust types (serde + schemars) so it cannot drift; this is its normative outline.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://example.invalid/quizmd/model/2.0/quiz.schema.json",
  "type": "object",
  "required": ["quizmd_model", "kind", "items"],
  "additionalProperties": false,
  "properties": {
    "quizmd_model": {"type": "string", "pattern": "^2\\.[0-9]+$"},
    "kind": {"enum": ["quiz", "questions"]},
    "id": {"$ref": "#/$defs/slug"},
    "title": {"type": "string"},
    "description": {"type": "string"},
    "language": {"type": "string"},
    "tags": {"type": "array", "items": {"$ref": "#/$defs/tag"}},
    "seed": {"type": "string"},
    "delivery": {"type": "object", "additionalProperties": false, "properties": {
      "shuffle_answers": {"type": "boolean"}, "shuffle_questions": {"type": "boolean"},
      "show_correct_answers": {"type": "boolean"}, "one_question_at_a_time": {"type": "boolean"},
      "allow_backtracking": {"type": "boolean"},
      "time_limit_minutes": {"type": "integer", "minimum": 1},
      "attempts": {"oneOf": [{"type": "integer", "minimum": 1}, {"const": "unlimited"}]}}},
    "defaults": {"$ref": "#/$defs/settings"},
    "targets": {"type": "array", "items": {"type": "string"}},
    "vendor": {"type": "object", "additionalProperties": false, "properties": {
      "canvas": {"type": "object"}, "moodle": {"type": "object"}, "qti": {"type": "object"}, "print": {"type": "object"}}},
    "extra": {"type": "object"},
    "items": {"type": "array", "items": {"$ref": "#/$defs/item"}}
  },
  "$defs": {
    "slug": {"type": "string", "pattern": "^[a-z0-9][a-z0-9-]*$"},
    "tag": {"type": "string", "pattern": "^[A-Za-z0-9][A-Za-z0-9_-]*$"},
    "decimal": {"type": "string", "pattern": "^[+-]?([0-9][0-9_]*(\\.[0-9_]*)?|\\.[0-9][0-9_]*)([eE][+-]?[0-9]+)?$"},
    "settings": {"type": "object", "additionalProperties": false, "properties": {
      "points": {"$ref": "#/$defs/decimal"}, "shuffle": {"type": "boolean"},
      "scoring": {"enum": ["partial", "all-or-nothing"]}, "case_sensitive": {"type": "boolean"},
      "min_words": {"type": "integer", "minimum": 0}, "max_words": {"type": "integer", "minimum": 0},
      "word_count": {"type": "boolean"}, "spell_check": {"type": "boolean"},
      "rich_text": {"type": "boolean"}, "max_files": {"type": "integer", "minimum": 1}}},
    "item": {"oneOf": [
      {"$ref": "#/$defs/question"}, {"$ref": "#/$defs/text"}, {"$ref": "#/$defs/heading"},
      {"$ref": "#/$defs/pool"}, {"$ref": "#/$defs/vendor_item"}]},
    "heading": {"type": "object", "required": ["kind", "level", "title"], "additionalProperties": false,
      "properties": {"kind": {"const": "heading"}, "level": {"type": "integer", "minimum": 1, "maximum": 6}, "title": {"type": "string"}}},
    "text": {"type": "object", "required": ["kind", "text"], "additionalProperties": false,
      "properties": {"kind": {"const": "text"}, "key": {"$ref": "#/$defs/slug"}, "title": {"type": "string"},
        "text": {"type": "string"}, "base": {"type": "string"}, "vendor": {"type": "object"}}},
    "pool": {"type": "object", "required": ["kind", "pick", "points_each", "items"], "additionalProperties": false,
      "properties": {"kind": {"const": "pool"}, "title": {"type": "string"}, "pick": {"type": "integer", "minimum": 1},
        "points_each": {"$ref": "#/$defs/decimal"}, "items": {"type": "array", "items": {"$ref": "#/$defs/question"}}}},
    "vendor_item": {"type": "object", "required": ["kind", "target", "data"], "additionalProperties": false,
      "properties": {"kind": {"const": "vendor_item"}, "target": {"type": "string"}, "data": {"type": "object"}}},
    "question": {
      "type": "object",
      "required": ["kind", "type", "points", "text"],
      "properties": {
        "kind": {"const": "question"},
        "type": {"enum": ["multiple_choice", "true_false", "multiple_answers", "short_answer", "numeric", "essay",
          "upload", "fill_blanks", "formula", "matching", "categorization", "ordering"]},
        "key": {"$ref": "#/$defs/slug"}, "title": {"type": "string"}, "points": {"$ref": "#/$defs/decimal"},
        "tags": {"type": "array", "items": {"$ref": "#/$defs/tag"}},
        "text": {"type": "string"}, "base": {"type": "string"},
        "feedback": {"type": "object", "additionalProperties": false, "properties": {
          "general": {"type": "string"}, "correct": {"type": "string"}, "incorrect": {"type": "string"}}},
        "solution": {"type": "string"}, "vendor": {"type": "object"}
      },
      "allOf": [
        {"if": {"properties": {"type": {"const": "multiple_choice"}}}, "then": {"required": ["choices"]}},
        {"if": {"properties": {"type": {"const": "true_false"}}}, "then": {"required": ["answer"]}}
      ]
    }
  }
}
```

The generated schema carries one `if/then` branch per type with the fields of 2.3 and `unevaluatedProperties: false`; only two are shown. Rules a schema cannot express (exactly one correct choice, min <= max, every formula identifier declared, keys unique) are checked by the compiler and listed in section 13.

### 2.5 Versions

* **Format version**: an integer, front matter key `quizmd: 2`. Optional. A higher number than the tool knows is error `format-too-new`. It never selects a grammar; it acknowledges the 2.0 meanings of section 14.3 and is stamped by `migrate`.
* **Model version**: `quizmd_model: "2.0"`. Within a major, changes are additive only.
* Every syntax change needs a spec example, a migrate rule and a changelog entry in the same commit.

## 3. Lines, blocks and indentation

### 3.1 Line classes

Outside the three verbatim regions (front matter, column-0 comment, item block), each physical line is classified by itself:

1. **blank**: only spaces and tabs.
2. **indented**: starts with a space or tab. It belongs to the block opened by the nearest marker above. If no block is open: error `unexpected-indent`.
3. **column-0**, tried in this order:
   1. `<!--` : comment (section 11)
   2. `#{1,6}` then a space: heading (section 9.1)
   3. `` ```item `` : vendor item block (section 9.5); any other column-0 `` ``` `` is error `fence-at-column-0` ("indent code under the question")
   4. `\d+\.` : question
   5. `\*?[A-Za-z]\)` : choice
   6. `\[[xX*]\]` or `\[ ?\]` : multiple-answers choice
   7. `=` : numeric answer
   8. a keyword from the closed table (section 3.3), longest match, ASCII case-insensitive
   9. a legacy marker (section 14.1)
   10. otherwise an error from the near-miss table (section 13.3)

A marker with content must be followed by at least one space or tab; a keyword's colon must be followed by a space, a tab or end of line. `1.Question`, `a)L1`, `=5`, `Points:2` are error `missing-space` with the corrected line shown.

### 3.2 Block content and the indent rule

Markers have one of four content modes:

* **none**: nothing after the marker (`End pool`).
* **line**: the rest of the line, trimmed; an indented line after it is error `unexpected-indent`.
* **block**: Markdown. The first line's text starts after the marker's whitespace, at text column `T`. The block continues over every following line that is blank or indented, and ends before the first non-blank column-0 line (trailing blank lines are not part of it). Let `m` be the smallest indent among the non-blank continuation lines. The parser removes `min(T, m)` columns from each continuation line. If every continuation line is indented to `T` or more, this is exactly the 1.x rule; a block indented less than `T` (two spaces under `1.  `) is now legal instead of an error, and relative indentation (nested lists, indented code) is preserved.
* **items**: each following indented non-blank line is one plain-text item, trimmed (`Category:` only).

Consequences: a column-0 line never continues anything, so a mistyped marker is still an error; a fenced code block inside question text must be indented, and a column-0 line inside an open fence is error `unclosed-fence`. Warning `marker-in-text` fires when a continuation line, after stripping, begins with `*a)`, `[x]`, `[*]`, or (in a question with no response yet) `a)`, `[ ]`, `=` or a keyword: "this looks like an answer but is indented, so it is part of the question text".

### 3.3 Keyword table (closed; reserved at column 0)

Keywords are fixed phrases, matched ASCII case-insensitively with runs of spaces treated as one. `fmt` writes them as shown.

| Keyword | Where | Mode | Model field |
|---|---|---|---|
| `Description:` | quiz body, before the first item | block | `description` |
| `Include:` | between items, inside a pool | line | (expanded) |
| `Key:` | header | line | `key` |
| `Title:` | header | line | `title` |
| `Points:` | header | line | `points` |
| `Tags:` | header | line | `tags` |
| `Shuffle:` | header | line | `shuffle` |
| `Scoring:` | header | line | `scoring` |
| `Case sensitive:` | header | line | `case_sensitive` |
| `Unit:` | header | line | `unit` |
| `Min words:` `Max words:` | header | line | `min_words`, `max_words` |
| `Word count:` `Spell check:` `Rich text:` | header | line | same names |
| `Max files:` | header | line | `max_files` |
| `Canvas id:` | header | line | `vendor.canvas.id` |
| `Text title:` | header of `Text:` | line | text item `title` |
| `Text:` | item | block | text item `text` |
| `Feedback:` | question body | block | `feedback.general` |
| `If correct:` `If incorrect:` | question body | block | `feedback.correct`, `.incorrect` |
| `Solution:` | question body | block | `solution` |
| `Choice feedback:` | after a choice | block | `choices[i].feedback` |
| `Credit:` | after a choice | line | `choices[i].credit` |
| `True or false:` | response | line | `answer` |
| `Answer:` | response | line | `answers[]` |
| `Essay:` | response | none | type `essay` |
| `Upload:` | response | line | `file_types` |
| `Formula:` `Var:` `Variants:` `Tolerance:` `Display:` | response | line | formula fields |
| `Match:` | response | line | `pairs[]` |
| `Category:` | response | line + items | `categories[]` |
| `Extra:` | response | line | `extras[]` |
| `Order:` | response | block | `items[]` |
| `Top label:` `Bottom label:` | response | line | labels |
| `Pool:` `Pick:` `Points each:` `End pool` | pool | line / none | pool fields |

Booleans on keyword lines are `true`, `false`, `yes`, `no` (case-insensitive); `fmt` writes `true`/`false`. An unknown `Word word:` line at column 0 is error `unknown-keyword` with a did-you-mean from this table.

Reserved for later, and errors today: `Passage:`, `End passage`, `Type:`, `Let:`, `Where:`, `Hint:`.

## 4. Front matter and metadata blocks

### 4.1 The fence

* Front matter exists only if **physical line 1** (after an optional BOM) is `---`, `---yaml` or `---toml`. Trailing spaces are allowed and one space before the word is tolerated. Any other word is error `unknown-fence-language` listing the two. `+++` on line 1 is an error with the hint "use ---toml".
* The block ends at the first later line that is exactly `---` (trailing spaces allowed). A TOML multi-line string or YAML block scalar therefore cannot contain a column-0 `---` line.
* `---` at column 0 anywhere else is not front matter. If only blank lines or comments precede it: error `front-matter-not-first` ("front matter must start on line 1; move the comment below it"). Otherwise it is the legacy settings block (section 14.1).
* An indented `---` inside a block is Markdown.

**One rule for every metadata block**: bare means YAML, a language word selects TOML. The front matter fence is `---` / `---toml`; the vendor item block is `` ```item canvas `` / `` ```item canvas toml ``. There are no other metadata blocks in 2.0.

### 4.2 One data model for YAML and TOML

Both parse to one JSON tree, validated by typed structs with unknown-key errors (did-you-mean, line number). Rules: the top level must be a mapping; duplicate keys and non-string keys are errors; YAML null is an error ("remove the key"); a TOML offset date-time becomes an RFC 3339 string; TOML local dates and times are errors; date values must be RFC 3339 with an offset; the only coercion is number to string for `title`.

### 4.3 Keys

| Key | Kind | Meaning |
|---|---|---|
| `quizmd` | both | format version (2) |
| `kind` | both | `quiz` or `questions` |
| `title` | quiz | required for a quiz (from here or a legacy `Quiz title:` line) |
| `id` | quiz | slug; exported identifiers derive from it, falling back to the title |
| `description` | quiz | Markdown; alternative to the `Description:` body line (both is an error) |
| `language` | quiz | BCP 47 tag |
| `tags` | both | list; merged into each question's tags |
| `seed` | quiz | string or integer; seeds formula variants and pool draws |
| `shuffle_answers`, `shuffle_questions`, `show_correct_answers`, `one_question_at_a_time`, `allow_backtracking` | quiz | booleans, positive sense |
| `time_limit_minutes`, `attempts` | quiz | integer; integer or `unlimited` |
| `defaults` | both | question settings applied when a question does not set them: `points`, `shuffle`, `scoring`, `case_sensitive`, `min_words`, `max_words`, `word_count`, `spell_check`, `rich_text`, `max_files`. A type-specific default applies only to questions of that type |
| `vars` | quiz | string variables (section 4.4) |
| `targets` | quiz | targets `check` validates against |
| `canvas` | quiz | Canvas's own names: `published`, `grading_type`, `group`, `outcomes` (a list), `points_possible`, `due_at`, `unlock_at`, `lock_at`, `settings` (raw New Quizzes settings map; was `quiz_settings`) |
| `moodle`, `qti`, `print` | quiz | reserved namespaces |
| `extra` | both | open map, carried into the model untouched |

Any other top-level key is an error. All known namespaces are validated on every run. Resolution order for a question setting: built-in default, quiz `defaults`, question file `defaults`, the question's own header lines. `canvas.points_possible` is a declared total: warning `points-mismatch` when it differs from the sum.

### 4.4 Variables

`{{ name }}` (name: letter or `_`, then letters, digits, `_`) is replaced in **string values of front matter only**, never in question text. Sources, lowest to highest: front matter `vars`, `--var name=value`. An undefined name is an error listing the defined names. `\{{` is a literal. An unquoted YAML value `due_at: {{ due }}` parses as a nested mapping; this shape is detected and reported as "quote the value". `{{ .Vars.name }}` is the legacy spelling.

## 5. Questions: header, text, response, feedback

```text
Key: closest-level          <- header run (optional)
Title: Levels
Points: 2
1.  Which level is closest to the core?     <- question line (block)
*a) L1                                       <- response lines
b)  DRAM
Feedback: Think about latency.               <- body lines, any order after the text
```

### 5.1 Header run

A header run is a sequence of header keyword lines (blank lines and comments may be interleaved) that ends at, and binds to, the next question (`N.`) or `Text:`. Rules:

* A duplicate key in a run is error `duplicate-header`.
* A run followed by anything else (`Include:`, a heading, `Pool:`, end of file, an item block) is error `dangling-header`.
* A header line that appears while the open question has no response yet is error `header-after-question`: "Points: goes above the question line". (In 1.x this silently moved the points to the next question.)
* A header that does not apply to the question's type is error `setting-not-applicable`, naming the type in plain words.

| Header | Applies to | Value |
|---|---|---|
| `Key:` | any question, `Text:` | slug `[a-z0-9][a-z0-9-]*`, unique in the quiz after include expansion |
| `Title:` | any question | one line of plain text |
| `Points:` | any question outside a pool | number >= 0 (default: `defaults.points`, else 1) |
| `Tags:` | any question | comma-separated; letters, digits, `-`, `_` |
| `Shuffle:` | choice types, dropdown blanks, matching, categorization | boolean; unset means `shuffle_answers` |
| `Scoring:` | multiple answers, matching | `partial` or `all-or-nothing` |
| `Case sensitive:` | short answer, fill in the blanks | boolean (default false) |
| `Unit:` | numeric, formula | display-only text ("ns"); units are never graded |
| `Min words:` `Max words:` `Word count:` `Spell check:` `Rich text:` | essay | integers; booleans |
| `Max files:` | upload | integer >= 1 |
| `Canvas id:` | any question, `Text:` | the existing Canvas item; used only by the Canvas backend |

### 5.2 Question line

`N.` then whitespace then Markdown (block mode). The number is not used; `print` numbers 1..N and `fmt` leaves numbers alone unless `--renumber`. `N)` at column 0 is the legacy ordering marker, never a question.

### 5.3 Type is decided by the response lines

| Response lines | Type |
|---|---|
| `a)` / `*a)` | multiple choice |
| `True or false:` | true/false |
| `[x]` / `[ ]` | multiple answers |
| `Answer:` | short answer |
| `=` | numeric |
| `Essay:` | essay |
| `Upload:` | file upload |
| `[[...]]` in the question text, no response lines | fill in the blanks |
| `Formula:` | formula |
| `Match:` | matching |
| `Category:` | categorization |
| `Order:` | ordering |

Mixing families is error `mixed-response` naming both lines and both types in plain words. A question with none is error `no-response` (with a hint when the next line is another `N.`: "ordering items are written `Order:`").

### 5.4 Feedback and solution

All are column-0 block lines inside a question; each may appear once.

* `Feedback:` general feedback, shown to everyone. Position within the question does not matter.
* `If correct:` / `If incorrect:` shown after a correct / an incorrect response.
* `Choice feedback:` feedback for the choice directly above it (a `Credit:` line may sit between). Valid after `a)`, `*a)`, `[x]`, `[ ]` choices only; elsewhere error `choice-feedback-without-choice`.
* `Solution:` the worked answer. Never sent to students by any backend. It appears in answer keys; for essays the Canvas backend also writes it as grader notes.

`Correct: b` and `Answer: b` under a choice question are errors with the hint "mark the right choice with `*b)`".

## 6. Question types

### 6.1 Multiple choice

```text
Points: 2
1.  Which level is closest to the core?
*a) L1
Choice feedback: Right, L1 is per core.
b)  L2
Credit: 50%
c)  DRAM
```

Choices are block mode. Exactly one `*`; at least two choices. Letters are decoration: position is identity. Warning `choice-letters` when letters are not `a, b, c...` in order. `Credit:` takes `N%` (of the question's points, 0-100) or `N points` (absolute, at most the question's points); it may follow the correct choice to make it worth less than full marks. Without it the starred choice is worth 100% and the others 0. Negative credit is an error in 2.0. Points are computed exactly; a backend that must round reports `answer-approximated`.

### 6.2 True/false

```text
2.  DRAM keeps its contents without power.
True or false: false
```

The value is `true` or `false`. Compatibility rule (specified, not deprecated): a multiple-choice question with exactly two choices whose texts are `True` and `False`, ignoring case and surrounding whitespace, is also a true/false question, and its choice feedback becomes `true_feedback` / `false_feedback`. `print` emits `True or false:` unless such feedback exists. When a header is rejected because of this rule the message says so. Lint `near-true-false` fires for a two-choice question within edit distance 1 of True/False.

### 6.3 Multiple answers

```text
Scoring: all-or-nothing
3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2
```

`[x]` is correct, `[ ]` is wrong. Silent aliases: `[X]`, `[*]`, `[]`. At least one correct. Lint `all-correct` when every choice is ticked. Column-0 `- [x]` and `* [x]` are error `task-list-choice`: "remove the leading dash".

### 6.4 Short answer

```text
4.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community
```

One accepted answer per line; plain text, not Markdown; matched exactly, ignoring case unless `Case sensitive: true`. For contains, regex or typo-tolerant matching write a one-blank question (6.8). Lint `answer-looks-numeric` when every `Answer:` parses as a number ("did you mean `=   42`?").

### 6.5 Numeric

```text
Unit: ns
5.  What is the AMAT?
=   6 +- 0.5

6.  What was the L1D miss rate?
=   0.028695 +- 10%
=   0.0287 sig 3

7.  How many cores may the host have?
=   [2, 8]
```

Grammar (several `=` lines are alternatives):

```text
numeric   = "=" ws ( range | number [ margin | precision ] )
range     = "[" number "," number "]"
margin    = "+-" number [ "%" ]          (spaces around +- optional; "±" is an alias)
precision = ws ( "sig" | "dp" ) ws digits
number    = [ "+" | "-" ] ( digits [ "." [ digits ] ] | "." digits ) [ ("e"|"E") [ "+" | "-" ] digits ]
digits    = digit { digit | "_" }
```

Exact decimals, zero, tiny values and exponents are accepted (a deliberate difference from text2qti). No decimal comma, no trailing unit (`=   5 ns` is error `unit-on-answer`: "put the unit on a `Unit:` line"). `2-8` is an error with the hint "write a range as `[2, 8]`". Errors: range with min > max or equal ends; `+- x%` of zero. Warning `exact-decimal` for an exact non-integer with no margin or precision ("add a tolerance, or write `+- 0` to confirm").

### 6.6 Essay

```text
Min words: 50
Max words: 300
8.  Why are larger lines slower to fill?
Essay:
Solution: They take more bus cycles.
```

`Essay:` takes nothing. Silent alias: a line of three or more underscores (`____`).

### 6.7 File upload

```text
Max files: 2
9.  Upload your patch.
Upload: pdf, zip
```

The value is an optional list of extensions separated by commas and/or spaces. `Upload:` alone accepts any type.

### 6.8 Fill in the blanks

```text
10. Lines are [[64 | sixty-four]] bytes, the policy is [[select: *LRU | FIFO]],
    the file is [[close 2: config.py]], the output [[contains: hits]],
    the flag matches [[regex: ^-O[23]$]] and the operator is [[exact: ||]].
```

A blank is `[[` body `]]` in the **question text only**, outside code spans, code blocks and `$math$`. Blanks are extracted before Markdown is parsed. The body is trimmed and cannot contain `]]`.

| Body | Meaning |
|---|---|
| `a` or `a \| b` | exact text; alternatives separated by `\|` |
| `contains: a \| b` | the response contains one of these |
| `close N: a \| b` | within edit distance N (N required) |
| `regex: p` | pattern; raw up to `]]`, no escapes, no splitting |
| `exact: text` | exact text; raw up to `]]` (for answers containing `\|`, a leading `*`, or a mode word) |
| `select: *right \| wrong` | dropdown; exactly one option starts with `*` |

Rules: a mode is recognised only when the body starts with one of the reserved words (`exact`, `contains`, `close N`, `regex`, `select`, case-insensitive) immediately followed by `:` and a space. So `[[10:30]]` and `[[std::vector]]` are plain answers. A near miss (`selct:`, `select :`) is warning `blank-prefix`. In the splitting modes `\|` is a literal bar and a leading `\*` a literal star; an alternative that starts with an unescaped `*` outside `select:` is error `star-in-blank` ("did you mean `[[select: ...]]`?"). Empty alternatives, a `select:` with fewer than two options, no star or two stars, and commas where `|` was meant each have their own message. A question with blanks and response lines is error `blanks-with-response` with the hint "write a literal as `\[[` or put it in a code span". A short answer is model-equivalent to nothing here: the two types stay distinct so the round trip is exact.

### 6.9 Formula

```text
Key: amdahl
11. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F in [0, 1], 2 decimals
Var: n in [1, 100]
Variants: 5
Tolerance: 1%
Display: scientific
```

* `Formula:` one expression (section 6.9.1). Exactly one per question.
* `Var: NAME in [MIN, MAX]` optionally `, N decimals` (default 0, integers). Names are `[A-Za-z][A-Za-z0-9_]*` and may not be a constant or function name (`Var: e ...` is error `reserved-name`). Warning `few-values` when the range and precision give fewer distinct values than `Variants` needs, or when decimals are omitted on a range narrower than 10.
* `Variants: N` generated solutions, 1-200, default 10.
* `Tolerance: N` or `N%`, default 0.
* `Display: decimal | scientific`, default decimal.
* In the question text, a single-backtick code span whose whole content is a declared variable name is that variable (this is Canvas New Quizzes' own convention, per the audit; unverified here). A double-backtick span (``` `` n `` ```) is always literal code. Recognition is done on the source, not on rendered HTML. Warning `var-unreferenced` when a declared variable never appears in the text; error `var-undeclared` for a formula identifier with no `Var:`.
* Variants are drawn deterministically from `(seed, question key, variable name, row)`. Without a `Key:` the 1.x derivation (position and text) is used and `check` notes that the question has positional identity.

#### 6.9.1 Expression language

```text
expr    = term { ("+" | "-") term }
term    = unary { ("*" | "/") unary }
unary   = [ "-" ] power
power   = atom [ "^" unary ]                 (right associative; -2^2 = -4)
atom    = number | name | name "(" expr { "," expr } ")" | "(" expr ")"
```

Constants `pi`, `e`. Functions `sqrt abs ln log exp sin cos tan asin acos atan pow min max round floor ceil`. `log` is base 10, `ln` natural, trigonometry in radians. No implicit multiplication. Generated values are rounded to 12 significant digits before formatting so that platform math libraries cannot change a package.

### 6.10 Matching

```text
12. Match each level to its latency.
Match: L1 -> 1 ns
Match: p->next -> the following node
Extra: 1 s
```

One pair per line. The line splits at the first `->` that has whitespace on both sides, so `p->next` is literal; `\->` is a literal arrow elsewhere; `→` is a silent alias. `Extra:` is a wrong right-hand answer. Both sides are plain text. Identical right-hand sides are one option. `Scoring:` and `Shuffle:` apply.

### 6.11 Categorization

```text
13. Classify each component.
Category: Hardware
    TLB
    L1 cache
Category: Software
    Scheduler
Extra: Coffee
```

`Category:` is the one keyword whose indented lines are a list (items mode): one plain-text item per indented line. `Extra:` is an item that belongs to no category. A `Category:` with no items is an error; if its name contains `:` or `,` the hint is "put each item on its own indented line".

### 6.12 Ordering

```text
14. Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
Order: L1 **cache**
Order: L2 cache
Order: DRAM
```

`Order:` lines list the items in their correct order; each is block-mode Markdown. At least two.

## 7. Pools (pick N of M)

```text
Pool: Cache arithmetic
Pick: 1
Points each: 2
15. Variant A: AMAT with a 2% miss rate?
=   6 +- 0.5

16. Variant B: AMAT with a 4% miss rate?
=   11 +- 0.5

Include: bank/caches/variants.question.md
End pool
```

`Pool:` (optional title) opens a pool; `Pick:` (default 1) and `Points each:` (default `defaults.points`) must come directly after it; `End pool` closes it. A pool contains questions and `Include:` lines only: no headings, text regions, item blocks or nested pools. A member with its own `Points:` is error `points-in-pool`. `Pick` greater than the member count is an error.

Backends: QTI 2.1/3.0 write a section with selection; a Canvas Classic profile writes a question group; Moodle writes a category and reports that the draw must be set up in the quiz; print draws deterministically from the seed. Canvas New Quizzes has no known file form for a pool (unverified; the import experiment is an open item), so that backend **fails** with `pool-unsupported` unless the author passes `--pools flatten|omit`, and the message states how many questions and points the flattened quiz would have.

## 8. Includes and paths

`Include: path/to/name.question.md` between items or inside a pool. The path is relative to the root directory (`-C`); a leading `/` means the same. Its questions take the line's place. Question files do not include. Header lines before `Include:` are `dangling-header`. Links and images inside a question are relative to the file that contains them (carried as `base` in the model). No path, include or asset may resolve outside the root (`..`, absolute paths, symlinks): error `path-outside-root`.

## 9. Other items

### 9.1 Headings

A column-0 ATX heading (`# ` to `###### `) is a section label: it closes the open question, becomes a `heading` item, is exported as a section title where the target has one, and is otherwise ignored without loss of anything else. It carries no title, pool or passage semantics in 2.0 (reserved). Headings are not allowed in question files or pools. Setext headings do not exist at column 0.

### 9.2 Description

`Description:` (block mode), once, before the first item of a quiz. Front matter `description` is the alternative home for tools that only read metadata; setting both is an error.

### 9.3 Text regions

```text
Key: trace
Text title: Trace
Text: Read the following trace before answering the next two questions.
```

A free-standing passage. `Canvas id:` is optional; only the Canvas API backend requires it and reports `canvas-id-missing` itself. Attaching questions to a passage (`Passage:` ... `End passage`) is reserved, not part of 2.0.

### 9.4 Comments

See section 11.

### 9.5 Vendor items

````text
```item canvas
entry_type: Item
entry:
  interaction_type_slug: hot-spot
```
````

A column-0 fenced block whose info string is `item <target>` (optionally followed by `toml`). Its content is that target's native item, kept verbatim as a `vendor_item`. Other backends omit it with `vendor-item-omitted` (refused under `--strict`).

## 10. Markdown, math and literal characters

Text is CommonMark with GFM tables, strikethrough, autolinks and task lists; raw HTML passes through to HTML targets (other targets convert `b i em strong code sub sup br` and drop the rest with `html-dropped`). `$x^2$` is inline LaTeX under text2qti's rule (no space inside the dollars). `$$...$$` display math is reserved and not recognised in 2.0.

Literal characters, the complete list:

* In text: `\[[` is a literal `[[`, `\$` a literal dollar. Code spans, code blocks and math protect both.
* In a blank (not `regex:` or `exact:`): `\|` and a leading `\*`.
* In `Match:`: `\->`.
* In front matter strings: `\{{`.
* In a formula question: a double-backtick span is literal code.

Nothing else ever needs escaping. A conformance test compiles a paragraph containing `= ~ # { } : -> | * + - !` in non-structural positions unchanged.

## 11. Comments

* Canonical: a column-0 `<!--` comment, running to the first `-->`, which must end its line. It is not in the model.
* An HTML comment **inside** block content is removed from rendered output at the Markdown AST level (never inside code spans or code blocks), with note `comment-removed`. Front matter `extra: {keep_html_comments: true}` is not offered; the flag `--keep-html-comments` restores passthrough.
* Legacy: `% text`, `COMMENT` ... `END_COMMENT`.

## 12. Canonical text (what `print` and `fmt` write)

Front matter in the file's language with keys in the order of 4.3; `Description:`; one blank line between items; header lines in the order of the table in 5.1; markers padded so text starts at column 4 (`1.  `, `10. `, `a)  `, `*a) `, `[x] `, `=   `), keyword lines with one space after the colon, continuation indented 4; body order: response lines, `Feedback:`, `If correct:`, `If incorrect:`, `Solution:`; trailing whitespace removed except Markdown hard breaks. `fmt` never changes bytes inside front matter or item blocks, never reorders an author's lines, and satisfies `fmt(fmt(x)) == fmt(x)` and `model(fmt(x)) == model(x)`.

## 13. Errors and diagnostics

### 13.1 Shape

```json
{"code": "header-after-question", "severity": "error",
 "file": "caches.quiz.md", "line": 12, "column": 1, "end_line": 12, "end_column": 10,
 "message": "Points: is written above the question it belongs to",
 "help": "move this line above line 9",
 "fix": {"line": 12, "replace": ""}}
```

Lines and columns are 1-based; columns count Unicode scalar values. Severities: `error`, `warning`, `note`. Codes are stable kebab-case strings, one documentation entry each. The parser records an error, resumes at the next column-0 line that starts an item (a header keyword, `N.`, `Text:`, `Include:`, `Pool:`, a heading), and reports every error in one run; an unterminated verbatim region ends the run. YAML/TOML library errors are mapped to file coordinates and reworded. Output is human (source line with a caret) or JSON Lines. Exit codes: 0 ok, 1 errors, 2 usage or I/O. `--strict` fails on warnings that omit content; `--deny CODE` promotes one.

### 13.2 Semantic checks (not expressible in the schema)

Exactly one correct choice; unique `Key:` values (error names both locations); duplicate choices or answers (warning); points >= 0; pool arithmetic; every formula identifier declared; settings applicable to the type; duplicate definitions (rule 6); `canvas.points_possible` mismatch (warning); image without alt text (warning `missing-alt-text`).

### 13.3 Near-miss table (replaces "unrecognized line")

| Line looks like | Message |
|---|---|
| unindented prose after a block | "line N is not indented, so it is not part of question M (line L); indent it 4 spaces" |
| `A.` `a.` `(a)` | "choices are written `a)`" |
| `a) Paris *`, `a) Paris [x]` | "put `*` before the letter: `*a) Paris`" |
| `* a) L1` | "write `*a)` with no space after the asterisk" |
| `- [x]`, `* [x]` | "remove the leading dash" |
| two or more consecutive `-`, `+` or `*` lines | "this looks like a bulleted list; choices are `a)` or `[x]`" |
| `![` at column 0 | "indent images under the question" |
| `__`, `____ text` | "write `Essay:`" |
| `…` (U+2026), smart quotes, NBSP, full-width punctuation at a marker | names the character and the ASCII form |
| `Word:` near a keyword | "unknown keyword `Point:`; did you mean `Points:`?" |
| bare `Title:` before the first question in a quiz with no title | "did you mean front matter `title:`?" |
| `---` used as a separator | "`---` is only the front matter fence on line 1; leave a blank line between questions" |

## 14. Migration from 1.x and text2qti

`quizmd migrate [--write] FILE...` uses the frozen 1.x line reader and line-local rewrite rules, keeps every comment, blank line and `Include:`, handles `.question.md` files, stamps `quizmd: 2`, and prints the rules applied. Tests per rule: `model_1x(input) == model_2(migrated)` and `fmt` idempotence on the output. `--syntax 1` keeps the frozen reader available for one major version; it is what the Go byte-comparison script runs against.

### 14.1 Legacy spellings (accepted in 2.x with warning `legacy-syntax`, rewritten by `migrate`)

| 1.x / text2qti | 2.0 |
|---|---|
| `...  text` before the first choice / after a choice | `Feedback:` / `Choice feedback:` (rewritten by position) |
| `+   text`, `-   text` | `If correct:`, `If incorrect:` |
| `!   text` | `Solution:` |
| `*   answer` | `Answer: answer` |
| `^^^^`, `^^^^ pdf, zip` | `Upload:`, `Upload: pdf, zip` |
| `1)`, `2)` ordering rows (strict numbering kept) | `Order:` rows |
| `Distractor:` | `Extra:` |
| `Var: F [0, 1] 2` | `Var: F in [0, 1], 2 decimals` |
| `Answers: 10 +- 1% sci` | `Variants: 10`, `Tolerance: 1%`, `Display: scientific` |
| `[[~2: x]]` | `[[close 2: x]]` |
| mid-file `---` settings block | header lines; `answer_points: {b: 1}` becomes `Credit: 1 points` under the second choice |
| `Id: 1502689` | `Canvas id: 1502689` |
| `Quiz title:`, `Shuffle answers:`, `Show correct answers:`, `One question at a time:`, `Can't go back:` | front matter keys (`Can't go back: true` becomes `allow_backtracking: false`); front matter is created if absent |
| `Quiz description:` | `Description:` |
| wrapped `Title:` continuation | joined onto one line |
| top-level `published`, `grading_type`, `group`, `outcomes`, `points_possible`, `due_at`, `unlock_at`, `lock_at`, `quiz_settings` | under `canvas:` (`quiz_settings` becomes `canvas.settings`) |
| `instructions` | `description` |
| `{{ .Vars.name }}` | `{{ name }}` |
| `% comment`, `COMMENT` ... `END_COMMENT` | `<!-- -->` |
| `` ```item `` | `` ```item canvas `` |
| `GROUP`, `pick:`, `points per question:`, `END_GROUP` | `Pool:`, `Pick:`, `Points each:`, `End pool` |
| text2qti `feedback is solution:`, `solutions sample groups:`, `solutions randomize groups:`, `solutions pick:` | accepted, no effect, warning `legacy-option` |

A second legacy `...`, `+`, `-` or `!` on the same target is an error (this is what a column-0 bullet list produces). Executable code blocks remain an error.

### 14.2 Loud breaks (errors that name the fix)

* A `.question.md` whose line 1 is `---`: in 2.0 that block is front matter. Question-setting keys there are error `settings-in-front-matter` with the migrate hint. `migrate` rewrites it to header lines.
* `Points:`/`Title:` directly under an answerless question: `header-after-question`.
* A `Match:` line with only an unspaced arrow (`a->b`): error "put spaces around `->`"; `migrate` inserts them.
* Front matter that is not a mapping, has a null, or has an unknown key: errors (previously ignored or coerced).
* `- [x] text` (formerly incorrect-answer feedback with the text `[x] text`): `task-list-choice`.

### 14.3 Silent changes (the complete list)

These cannot be made loud, because the old spelling stays valid with a new meaning. `migrate` rewrites each; a file without `quizmd: 2` in its front matter gets warning `meaning-changed` on each occurrence, and adding the key acknowledges them.

1. `|` inside a plain, `contains:` or close blank now separates alternatives. `migrate` rewrites a 1.x plain blank containing `|` to `[[exact: ...]]`.
2. Blank mode words are case-insensitive: `[[Contains: x]]` was a literal answer and is now a contains blank. `migrate` rewrites to `[[exact: Contains: x]]`.
3. `Match:` splits at the first arrow with spaces around it, not at the first `->`. Only lines with an earlier unspaced arrow change (`p->next -> node`); the old split was almost certainly unintended.
4. HTML comments inside question text are no longer sent to students.
5. Identifiers of questions that gain a `Key:` change once; quiz identifiers change once if `id` is added.
6. Zero points are accepted; nothing existing changes.

### 14.4 The Go reference

Byte equality with canvas-sync holds for `--syntax 1` input through the Canvas backend and is kept as a frozen regression suite. From 2.0 the oracle is the conformance corpus.

## 15. Formal grammar (line level)

```text
file        = [ front ] { entry }
front       = FENCE_OPEN { any-line } FENCE_CLOSE                  (line 1 only)
entry       = blank | comment | heading | description | include | pool | item
item        = { header | blank | comment } ( question | text ) | vendor-item
question    = QUESTION block { response | body | blank | comment }
response    = CHOICE block { CREDIT | CHOICE_FEEDBACK block }
            | CHECK block  { CHOICE_FEEDBACK block }
            | NUMERIC | kw-line | CATEGORY { indented } | ORDER block
body        = FEEDBACK block | IF_CORRECT block | IF_INCORRECT block | SOLUTION block
text        = TEXT block
pool        = POOL [ PICK ] [ POINTS_EACH ] { item | include | blank | comment } END_POOL
block       = rest-of-line { blank | indented }                    (section 3.2)
vendor-item = "```item" ws target [ ws "toml" ] { any-line } "```"
```

Terminals are the line classes of 3.1. Classification of a column-0 line depends only on that line; an indented or blank line belongs to the preceding marker and is read in that marker's mode; there is no backtracking. Payload grammars are in 6.5, 6.8 and 6.9.1.

## 16. Conformance suite

`docs/spec.md` examples are numbered and extracted to `tests/spec/NNN-name/` as `input.quiz.md` plus either `expected.json` (the model, no spans) or `expected.diagnostics.json` (codes and lines). Required properties, run in CI: every example passes; `parse(print(m)) == m`; `fmt` idempotence and model preservation; one migrate pair per row of 14.1-14.3; no panic on arbitrary input (fuzzing); QTI 2.1 output validates against the 1EdTech XSD; packages are byte-reproducible; the frozen 1.x suite still matches the Go reference. A one-page quick reference is generated from the same corpus.

## 17. Tooling surface (informative)

`quizmd check FILES...` (all diagnostics, `--target`, `--message-format human|json`, one line per question with its type and points); `quizmd fmt`; `quizmd migrate`; `quizmd export FILE --to canvas|qti21|json|html|...`; `quizmd schema model|front-matter`. `qti` and `build` remain as visible deprecated aliases. Later: HTML preview and answer key, QTI import, Moodle XML, QTI 3.0, LSP. A per-target capability table (exact / approximated / dropped per model field) is kept in code and generates both the documentation and the export diagnostics.

## Full example

````text
---
quizmd: 2
title: Caches
id: caches-a1
language: en
tags: [caches, week-3]
seed: 2026
shuffle_answers: true
show_correct_answers: false
defaults:
  points: 1
vars:
  due: "2026-12-10T23:59:00-07:00"
canvas:
  published: false
  group: Assignments
  due_at: "{{ due }}"
---
Description: Answer **every** question.

    Calculators are allowed.

<!-- Part 1 is graded automatically. -->
# Part 1: Recall

Key: closest-level
Title: Levels
Points: 2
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

2.  DRAM keeps its contents without power.
True or false: false

Scoring: all-or-nothing
3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2

4.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community

Unit: ns
5.  What is the AMAT?
=   6 +- 0.5

6.  What was the L1D miss rate?
=   0.028695 +- 10%
=   0.0287 sig 3

7.  How many cores may the host have?
=   [2, 8]

Case sensitive: false
8.  Lines are [[64 | sixty-four]] bytes, the policy is [[select: *LRU | FIFO]],
    the file is [[close 2: config.py]], the output [[contains: hits]],
    the flag matches [[regex: ^-O[23]$]] and the operator is [[exact: ||]].

    In bash, `[[ -f x ]]` is not a blank, and neither is \[[this]].

# Part 2: Reasoning

Tags: essay
Min words: 50
Max words: 300
Word count: true
9.  Why are larger lines slower to fill? Consider this loop:

    ```c
    for (int i = 0; i < n; i++) {
        a[i] = b[i] & 0xff;
    }
    ```

    - Use complete sentences.
    - Mention the bus.
Essay:
Solution: They take more bus cycles.

Max files: 2
10. Upload your patch.
Upload: pdf, zip

Key: amdahl
Title: Amdahl
11. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F in [0, 1], 2 decimals
Var: n in [1, 100]
Variants: 5
Tolerance: 1%

12. Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Match: p->next -> the following node
Extra: 1 s

13. Classify each component.
Category: Hardware
    TLB
    L1 cache
Category: Software
    Scheduler
Extra: Coffee

14. Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
Order: L1 **cache**
Order: L2 cache
Order: DRAM

# Part 3: One of these, at random

Pool: Cache arithmetic
Pick: 1
Points each: 2
15. Hit time 1 ns, miss rate 2%, miss penalty 250 ns. AMAT in ns?
=   6 +- 0.5

16. Hit time 1 ns, miss rate 4%, miss penalty 250 ns. AMAT in ns?
=   11 +- 0.5

Include: bank/caches/variants.question.md
End pool

Key: trace
Text title: Trace
Text: Read the trace in [the notes](page:trace) before the next question.

17. How many misses occur in the trace?
=   3

Include: bank/caches/replacement.question.md

```item canvas
entry_type: Item
entry:
  interaction_type_slug: hot-spot
```
````

## Open questions

- Legacy spellings (`...`, `+`, `-`, `!`, `*   answer`, `^^^^`, `1)` ordering, mid-file `---` blocks, `Id:`, option lines, `%` comments): this draft accepts them in 2.x with a `legacy-syntax` warning and removes them in 3.0, so plain text2qti files still compile. The alternative is hard errors in 2.0 with `migrate` as the only reader. Which do you want?
- Format version key: the draft makes `quizmd: 2` optional and uses it only to acknowledge the handful of silently changed meanings (a file without it gets `meaning-changed` warnings, e.g. on `[[a | b]]`). Is that acceptable, or should the key be required, or dropped entirely (accepting that `|` in a 1.x blank silently changes meaning for unmigrated files)?
- True/false: the draft adds `True or false: false` and keeps the 1.x inference (two choices named True and False) as a specified rule. Is that keyword acceptable, and do you need a way to keep a real two-option multiple choice labelled True/False (there is none in this draft)?
- Feedback keywords: `Feedback:` is always general and `Choice feedback:` follows a choice. Two auditors preferred the opposite (`Feedback:` after a choice is that choice's, `General feedback:` for the question). Pick one.
- Ordering: the draft replaces `1)` rows with repeated `Order:` lines (Markdown, multi-line), to end the `1.` versus `1)` collision. Alternatives are keeping `1)` with numbers ignored, or an `Order:` header with indented items. Preference?
- `Distractor:` is renamed `Extra:` for both matching and categorization. Keep `Distractor:`, or prefer other words (`Extra answer:` / `No category:`)?
- Partial credit is a `Credit: 50%` or `Credit: 1 points` line under the choice. Alternatives considered were a trailing `{50%}` on the choice and a `*50% b)` marker prefix. Is a separate line acceptable, and should negative credit ever be allowed?
- Quiz description has two homes (front matter `description` and a `Description:` body line, never both). Should front matter `description` be dropped so there is exactly one, at the cost of losing `{{ var }}` substitution and metadata-only readers?
- Neutral delivery keys (`time_limit_minutes`, `attempts`, `shuffle_questions`, `show_correct_answers`) are in the core model, but it is unverified whether a Canvas New Quizzes QTI import applies any of them. Keep them in core now, or leave them under `canvas.settings` until a second backend honours them?
- Pools on Canvas New Quizzes: nobody has verified what 'import as New Quizzes' does with a QTI selection section. The draft fails by default with `--pools flatten|omit` as explicit choices. Can you run the import experiment in a test course, and do you want a Canvas Classic export profile so pools have a real Canvas target?
- Matching and categorization text stays plain text (as in 1.x and Canvas) while ordering items are Markdown. Should 2.0 make them inline Markdown everywhere and let the Canvas backend flatten with a warning?
- Byte parity with the Go canvas-sync reference: the draft freezes it to `--syntax 1` input. Does canvas-sync keep reading the same `.quiz.md` files (making 2.0 syntax a fork of the source format), or does `quizmd export --to canvas-yaml` become the only interchange point?
- Include paths stay root-relative (as in 1.x) while links are file-relative. One auditor wanted every path relative to the containing file; that would silently re-point existing includes. Keep as drafted?
- Indentation: the draft relaxes continuation to 'any indent, strip min(text column, smallest indent)', which keeps every valid 1.x file byte-identical but lets a 1-space-indented `a)` line vanish into question text (caught only by the `marker-in-text` warning). Keep the relaxation or stay strict with better errors?
- Is a 2.0 quiz file meant to render sensibly in a Markdown preview and survive Prettier/markdownlint? This draft says no (it only promises to be harmless: headings, `<!-- -->` comments, no mid-file `---`), and keeps the `.quiz.md` extension. A yes would force list-based choices and a much larger break.
- Naming: the audit reports that `quizmd` is already a PyPI package (at 2.x) and an npm package. Keep the name, the `quizmd:` front matter key and the binary name, or choose another before schema URLs and keys are published?
- Publishing the model JSON Schema and accepting `name.quiz.json` as input in 2.0 freezes a second public format before a third backend has tested it. Ship it in 2.0 as stable, ship it marked unstable, or hold it back one release?
- `Unit:` (display-only) and `Case sensitive:` are new headers with no confirmed Canvas support. Include them in 2.0 or defer until a backend holds them?
- `Solution:` replaces `!` for every question type and is never shown to students; for essays the Canvas backend also writes it as grader notes (today's behaviour). Do you want a separate `Grader notes:` keyword instead of this mapping?
- Should `fmt` renumber questions (1..N), write every question as `1.`, or leave numbers alone (drafted default, with `--renumber`)?
- Standalone `Text title:` with no `Text:` body, and header lines before a ` ```item ` block: I did not confirm what 1.x does with either. Both are errors in this draft; please confirm no existing quiz relies on them.

## Rejected ideas

- Inline attribute braces (`{points=2 max_words=300}`, `{50%}`, `{.essay}`): collide with LaTeX groups, C/JSON code and set notation, and the end of a multi-paragraph question line is not well defined.
- New formula placeholders (`{F}`, `{{F}}`, `[F]`): braces collide with LaTeX and front matter variables, brackets with links and `[x]`; backticks are Canvas New Quizzes' own convention per the audit. Kept backticks with a double-backtick literal escape.
- Folding `Formula:` into the `=` line with a trailing `+- 1%`: `a +- 1` is a valid expression, and it reintroduces type inference on `=`.
- Unifying short text and numbers under one `=` or `Answer:` marker with inference by value: `42`, `1e3` or `[1, 2]` would change question type by content and turn today's errors into wrong answer keys.
- Lazy (unindented) continuation lines: every near-miss marker under a question would become question text with only a warning.
- Indented `Feedback:` or `> text` under a choice: breaks the invariant that indented lines are content, and hijacks Markdown blockquotes.
- Markdown-native restructuring (nested list items, `- (x)` radio markers, blockquote feedback, list-shaped matching/ordering inferred from list shape): prompts legitimately contain every one of those shapes, and CommonMark's content-column rule de-nests silently.
- A general optional `Type:` line: a second source of truth for the type; the keyword is reserved but unused.
- Dialect modes or version sniffing to choose a grammar: question files and front-matter-less quizzes would be permanently legacy, and a wrong guess changes meaning silently. One grammar, legacy spellings as warnings.
- A model-to-text printer as the migration tool: it would delete comments, parked questions and `Include:` lines. Migration is a line-level rewriter over the frozen 1.x reader.
- Inline points forms (`1. (2 pts) ...`, `[2 pts]`): a third spelling that collides with ordinary leading parentheses and bracket syntax.
- Blank-line-sensitive binding of `Points:` (above binds forward, directly below binds back): makes blank lines semantic; replaced by the `header-after-question` error.
- Star-implies-dropdown (`[[*LRU | FIFO]]`) and named blanks (`[[policy = ...]]`): forgetting the star would silently create a text blank accepting the wrong option; `=` occurs in real answers.
- Quoted blank literals (`[["a | b"]]`): collide with answers that are string literals in a programming course; `exact:` is used instead.
- Extra range spellings (`2..8`, `2 to 8`, `between a and b`) and extra precision spellings (`sig figs`, `decimal places`, parentheticals): `[min, max]`, `sig` and `dp` stay the only ones; only `±` is added as an alias.
- Units on the `=` line (`=   6 +- 0.5 ns`): ambiguous with `%`, `sig`, `dp`; a `Unit:` header is used and units are never graded.
- `# Heading` as the quiz title and `## Heading` as a question title or implicit text region: a third home for titles and a position-dependent meaning. Headings are section labels only.
- Stripping the common indent of continuation lines unconditionally (YAML-style dedent only): would lose indented code blocks under a question; the drafted rule strips min(text column, smallest indent).
- Allowing blank lines or comments before the front matter fence: breaks gray-matter and previewer detection (fence must be at byte 0); a targeted error is given instead.
- `x-` extension keys everywhere, a three-level metadata cascade with directory files, an alias table for renamed keys, and a duration mini-language (`30min`, `PT30M`): one `extra:` map, no cascade in the format, migrate instead of aliases, and `time_limit_minutes`.
- Reusing `Id:` for an author slug: an unmigrated `Id: 1502689` would silently become a slug. The slug is `Key:`, the Canvas reference is `Canvas id:`, and bare `Id:` is legacy only.
- Category inferred from include directory paths, `Include:` by tag query or glob, `difficulty`/`objectives` metadata, derived variables (`Let:`/`Where:`), compile-time variant expansion for non-numeric types, choice subsampling: no backend consumes them yet; keywords are reserved where a later addition would otherwise need a break.
- Embedded scripting or executable code blocks: stated non-goal; files stay safe to compile from untrusted sources.
- Changing `Include:` paths to be relative to the including file: silently re-points existing includes.
- Accepting many choice spellings (`A.`, `a.`, `(a)`, `- [x]`, trailing `[x]`) as grammar: they are targeted errors with fix-its, and belong in importers.
- Spans on every model node, and JSON numbers for authored values: spans break model equality and the fmt invariant; numbers lose `1.350` and `1_000`. Spans live in a parallel source map and values are decimal strings.
