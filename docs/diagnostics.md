# Diagnostics

Every problem `quizmd` finds in a quiz is a diagnostic with a code. This
page lists every code, what it means and how to fix it.

For the quiz syntax itself see the [guide](guide.md); for the command and
its flags see [the quizmd command](cli.md); for what each export format
holds see [exporting](exporting.md). The codes are part of the
[specification](spec/quizmd-2.0.md).

## Reading a diagnostic

```
course/week1.quiz.md:7: error[no-response]: this question has no answer: add choices, an answer line (Answer:, =, Essay:, Upload:, ...) or [[blanks]]
```

The parts are the file, the line (left out when the problem has no line),
the severity, the code in brackets, and the message. With
`--message-format json` the same five parts are the fields of one JSON
object per line; see [the quizmd command](cli.md#diagnostics-and---message-format).

- An **error** means the file is not valid. `quizmd check` and
  `quizmd export` exit with status 1 and `export` writes nothing.
- A **warning** does not change the exit status. `export --strict` turns
  the [export warnings](#export-warnings) into a failure; nothing does so
  for the others.

The line is the line where the problem was noticed. For a problem with a
whole question (no answer, too few choices, a blank that cannot be read)
it is the question's first line. A problem in an included question file is
reported under that file's path from the root directory, after the quiz's
own diagnostics.

A code may come with several messages. The message says which case it is
and usually what to write instead; this page describes the code.

A message that starts with `quizmd:` and has no code is not a diagnostic:
`quizmd` itself could not run (exit status 2). See
[exit status](cli.md#exit-status).

## Index

| Code | Severity | Section |
|---|---|---|
| `answer-approximated` | warning | [Export warnings](#export-warnings) |
| `answer-before-question` | error | [Questions and answers](#questions-and-answers) |
| `bank-entry-omitted` | warning | [Export warnings](#export-warnings) |
| `blank-empty` | error | [Blanks](#blanks) |
| `blank-in-word` | error | [Blanks](#blanks) |
| `blank-misplaced` | error | [Blanks](#blanks) |
| `blank-mode` | error | [Blanks](#blanks) |
| `blank-regex` | error | [Blanks](#blanks) |
| `blank-select` | error | [Blanks](#blanks) |
| `boolean` | error | [Questions and answers](#questions-and-answers) |
| `canvas-id-in-question-file` | error | [Pools and includes](#pools-and-includes) |
| `canvas-item` | error | [Questions and answers](#questions-and-answers) |
| `choice-count` | error | [Questions and answers](#questions-and-answers) |
| `choice-letters` | warning | [Questions and answers](#questions-and-answers) |
| `choice-marker` | error | [Lines and markers](#lines-and-markers) |
| `comment-trailing` | error | [Lines and markers](#lines-and-markers) |
| `comment-unclosed` | error | [Lines and markers](#lines-and-markers) |
| `compile` | error | [Compile](#compile) |
| `correct-count` | error | [Questions and answers](#questions-and-answers) |
| `correct-mark-position` | error | [Questions and answers](#questions-and-answers) |
| `credit-position` | error | [Questions and answers](#questions-and-answers) |
| `credit-range` | error | [Questions and answers](#questions-and-answers) |
| `credit-syntax` | error | [Questions and answers](#questions-and-answers) |
| `credit-unit` | error | [Questions and answers](#questions-and-answers) |
| `date-offset` | error | [Front matter](#front-matter) |
| `description-position` | error | [Questions and answers](#questions-and-answers) |
| `display` | error | [Formula questions](#formula-questions) |
| `distractor-is-answer` | error | [Questions and answers](#questions-and-answers) |
| `duplicate-key` | error | [Questions and answers](#questions-and-answers) |
| `duplicate-keyword` | error | [Questions and answers](#questions-and-answers) |
| `empty-category` | error | [Questions and answers](#questions-and-answers) |
| `empty-text` | error | [Questions and answers](#questions-and-answers) |
| `empty-value` | error | [Questions and answers](#questions-and-answers) |
| `export` | error | [Export errors](#export-errors) |
| `feedback-position` | error | [Questions and answers](#questions-and-answers) |
| `fence-outside-text` | error | [Lines and markers](#lines-and-markers) |
| `fence-unclosed` | error | [Lines and markers](#lines-and-markers) |
| `formula-missing` | error | [Formula questions](#formula-questions) |
| `formula-no-value` | error | [Formula questions](#formula-questions) |
| `formula-syntax` | error | [Formula questions](#formula-questions) |
| `formula-undeclared` | error | [Formula questions](#formula-questions) |
| `formula-unused` | error | [Formula questions](#formula-questions) |
| `formula-variable-unused-in-text` | warning | [Formula questions](#formula-questions) |
| `front-matter` | error | [Front matter](#front-matter) |
| `front-matter-fence` | error | [Front matter](#front-matter) |
| `front-matter-syntax` | error | [Front matter](#front-matter) |
| `front-matter-type` | error | [Front matter](#front-matter) |
| `front-matter-unclosed` | error | [Front matter](#front-matter) |
| `heading-ignored` | warning | [Lines and markers](#lines-and-markers) |
| `html-dropped` | warning | [Export warnings](#export-warnings) |
| `image-alt` | warning | [Questions and answers](#questions-and-answers) |
| `include` | error | [Files in other forms](#files-in-other-forms) |
| `include-empty-glob` | error | [Pools and includes](#pools-and-includes) |
| `include-key-not-found` | error | [Pools and includes](#pools-and-includes) |
| `include-nested` | error | [Pools and includes](#pools-and-includes) |
| `include-not-found` | error | [Pools and includes](#pools-and-includes) |
| `include-not-question-file` | error | [Pools and includes](#pools-and-includes) |
| `include-not-utf8` | error | [Pools and includes](#pools-and-includes) |
| `indent-one-column` | error | [Lines and markers](#lines-and-markers) |
| `item-outside-category` | error | [Questions and answers](#questions-and-answers) |
| `key-syntax` | error | [Questions and answers](#questions-and-answers) |
| `keyword-before-question` | error | [Questions and answers](#questions-and-answers) |
| `keyword-indented` | error | [Lines and markers](#lines-and-markers) |
| `link` | error | [Compile](#compile) |
| `list-marker` | error | [Lines and markers](#lines-and-markers) |
| `marker-space` | error | [Lines and markers](#lines-and-markers) |
| `match-arrow` | error | [Questions and answers](#questions-and-answers) |
| `missing-title` | error | [Front matter](#front-matter) |
| `mixed-answers` | error | [Questions and answers](#questions-and-answers) |
| `no-questions` | error | [Questions and answers](#questions-and-answers) |
| `no-response` | error | [Questions and answers](#questions-and-answers) |
| `null-value` | error | [Front matter](#front-matter) |
| `number` | error | [Questions and answers](#questions-and-answers) |
| `numeric-looking-answer` | warning | [Questions and answers](#questions-and-answers) |
| `numeric-syntax` | error | [Questions and answers](#questions-and-answers) |
| `order-count` | error | [Questions and answers](#questions-and-answers) |
| `path-outside-root` | error | [Pools and includes](#pools-and-includes) |
| `points` | error | [Questions and answers](#questions-and-answers) |
| `points-mismatch` | warning | [Questions and answers](#questions-and-answers) |
| `pool-end` | error | [Pools and includes](#pools-and-includes) |
| `pool-header` | error | [Pools and includes](#pools-and-includes) |
| `pool-nested` | error | [Pools and includes](#pools-and-includes) |
| `pool-pick` | error | [Pools and includes](#pools-and-includes) |
| `pool-points` | error | [Pools and includes](#pools-and-includes) |
| `pool-text` | error | [Pools and includes](#pools-and-includes) |
| `pool-unclosed` | error | [Pools and includes](#pools-and-includes) |
| `pool-unsupported` | warning | [Export warnings](#export-warnings) |
| `question-file` | error | [Pools and includes](#pools-and-includes) |
| `question-marker` | error | [Lines and markers](#lines-and-markers) |
| `regex-unsupported` | warning | [Export warnings](#export-warnings) |
| `render` | error | [Compile](#compile) |
| `scoring` | error | [Questions and answers](#questions-and-answers) |
| `setting-not-applicable` | error | [Questions and answers](#questions-and-answers) |
| `stray-fence` | error | [Lines and markers](#lines-and-markers) |
| `strict` | error | [Export errors](#export-errors) |
| `structured-quiz` | error | [Files in other forms](#files-in-other-forms) |
| `syntax-1` | error | [Files in other forms](#files-in-other-forms) |
| `template` | error | [Files in other forms](#files-in-other-forms) |
| `tolerance-syntax` | error | [Formula questions](#formula-questions) |
| `unindented-text` | error | [Lines and markers](#lines-and-markers) |
| `unknown-key` | error | [Front matter](#front-matter) |
| `unknown-keyword` | error | [Lines and markers](#lines-and-markers) |
| `unknown-variable` | error | [Front matter](#front-matter) |
| `unsupported-question-type` | warning | [Export warnings](#export-warnings) |
| `upload-limit-dropped` | warning | [Export warnings](#export-warnings) |
| `value-continued` | error | [Lines and markers](#lines-and-markers) |
| `value-unexpected` | error | [Lines and markers](#lines-and-markers) |
| `var-syntax` | error | [Formula questions](#formula-questions) |
| `variable-syntax` | error | [Front matter](#front-matter) |
| `version` | error | [Front matter](#front-matter) |
| `word-limit` | error | [Questions and answers](#questions-and-answers) |
| `yaml-braces` | error | [Front matter](#front-matter) |

## Front matter

The block between `---` lines at the top of a quiz, and the quiz's title.

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `date-offset` | error | `canvas.due_at`, `canvas.unlock_at` or `canvas.lock_at` is not a date with its time and UTC offset. | Write it as `2026-12-10T23:59:00-07:00`. |
| `front-matter` | error | A front matter setting is wrong in a way that is found only when the quiz is compiled: `canvas.outcomes` that is not a list, for instance. Under `--syntax 1`: an unknown front matter key, a setting of the wrong type, or a quiz with no title. Also reported when a question file is given to `export`, since it has no title. | Correct the setting the message names. Export a quiz, not a question file. |
| `front-matter-fence` | error | Line 1 opens front matter with something other than `---`, `---yaml` or `---toml`: `+++`, or `---` followed by another word. | Open with `---` for YAML or `---toml` for TOML. |
| `front-matter-syntax` | error | The front matter is not valid YAML or TOML, or is not a mapping of keys to values. The message starts with `YAML:` or `TOML:` and carries the parser's own words. | Correct the syntax at the line given. In YAML, a value that contains a colon and a space needs quotes: `title: "Quiz 3: Caches"`. |
| `front-matter-type` | error | A front matter key has a value of the wrong type: `shuffle_answers` that is not `true` or `false`, `tags` that is not a list, `canvas` that is not a mapping, `credit` that is not `percent` or `points`, and so on. | Give the value the type the message asks for. |
| `front-matter-unclosed` | error | The front matter is never closed. | End it with a line that is exactly `---`. |
| `missing-title` | error | The quiz has no title. | Give `title:` in the front matter, or make the first line of the body a `# Title` heading. |
| `null-value` | error | A front matter key has no value. | Remove the key or give it a value. |
| `unknown-key` | error | A front matter key, or a key under `canvas:`, is not one quizmd knows. The message names the nearest known key, or where a 1.x key went (`instructions` is `description`, `due_at` is `canvas.due_at`). | Correct the spelling, or move the key where the message says. |
| `unknown-variable` | error | A front matter value uses `{{ name }}` and no value was given for `name`. The message lists the names that are known. | Define it under `vars:` in the front matter or `[vars]` in `quizmd.toml`, or pass `--var name=value`. |
| `variable-syntax` | error | A front matter value has `{{` that is not a variable: the name has a character other than letters, digits and `_`, or is empty. | Write `{{ name }}`. |
| `version` | error | The front matter's `quizmd:` key asks for a version other than `2`. | Write `quizmd: 2`, or remove the key. |
| `yaml-braces` | error | A YAML front matter value starts with `{{` outside quotes, which YAML reads as a mapping. | Put the value in quotes: `due_at: "{{ due }}"`. |

## Lines and markers

How a line starts decides what it is: a question, a choice, a keyword
line, or text that continues the line above. These codes are about lines
that could not be read as any of them. They are also the only errors
`quizmd fmt` reports.

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `choice-marker` | error | A line looks like a choice but its marker is not one quizmd reads. | Write a choice as `a)` and the correct one as `*a)`. |
| `comment-trailing` | error | There is text after a comment's closing `-->` on the same line. | Put the text on its own line. |
| `comment-unclosed` | error | A `<!--` comment at the start of a line is never closed. | Close it with `-->`. |
| `fence-outside-text` | error | A code block starts at the margin with no text open above it to belong to; or a Canvas item block is opened with ```` ```item ````. | Put the block directly under the text it belongs to, or indent it under that text. Open a Canvas item block with ```` ```canvas-item ````. |
| `fence-unclosed` | error | A code block is never closed. | Close it with the same fence that opened it. |
| `heading-ignored` | warning | A `#` heading other than the title on the first line. Headings are reserved for sections, which 2.0 does not have; this one is in no export. | Remove it, make it a comment, or use a `Text:` block if students should read it. |
| `indent-one-column` | error | A continuation line is indented by one column. | Indent it by two spaces or more. |
| `keyword-indented` | error | A keyword line such as `Points:` is indented, so it would be text that students read and not a setting. | Start the line at the margin. If it really is text, write `Points\:`. |
| `list-marker` | error | A line at the margin starts with a list marker (`-`, `*`, `+`). A list there is not part of the text above, and a checkbox is written without a list marker. | Indent a list by two spaces or more to keep it in the text. Write a checkbox as `[x]` or `[ ]`, and a choice as `a)`. |
| `marker-space` | error | A marker is not followed by a space. | Put a space after the marker. |
| `question-marker` | error | A line starts with a number and `)`. | Number a question `1.`; write an ordering choice as an `Order:` line. |
| `stray-fence` | error | A `---` or `+++` line somewhere other than around the front matter at the top of a quiz. | Remove it. Question settings are keyword lines such as `Shuffle: true`. |
| `unindented-text` | error | A line at the margin is not a question, an answer or a keyword; or an indented line has nothing above it to continue. | Indent the line by two spaces or more if it continues the text above; otherwise give it a marker. |
| `unknown-keyword` | error | A line at the margin has the form `Word:` and the word is not a keyword. The message suggests the nearest keyword, or points at `quizmd migrate` for a 1.x quiz setting. | Correct the spelling. If the line is text, indent it. |
| `value-continued` | error | An indented line follows a line that takes one line only (a numerical answer, a setting). | Put the value on the one line, or remove the indented line. |
| `value-unexpected` | error | There is text after a keyword that stands alone, such as `Essay:` or `End pool:`. | Remove the text. |

## Questions and answers

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `answer-before-question` | error | A choice, checkbox or numerical answer line has no question above it. | Put it under a question line. |
| `boolean` | error | A keyword that takes `true` or `false` was given something else. | Write `true` or `false` (`yes` and `no` are read too). |
| `canvas-item` | error | The YAML inside a ```` ```canvas-item ```` block could not be read as a Canvas item. | Correct the block; the message carries the parser's reason. |
| `choice-count` | error | A multiple choice or multiple answers question has fewer than two choices, or a question has more than 26. | Add or remove choices. |
| `choice-letters` | warning | The choices of a question are not lettered a, b, c in order. | Run `quizmd fmt --write`, which letters them again. |
| `correct-count` | error | A multiple choice question does not have exactly one choice marked `*`, or a multiple answers question has no `[x]`. | Mark one choice. For several correct choices use `[x]` and `[ ]`. |
| `correct-mark-position` | error | A choice ends with `*` and none starts with it. | Put the `*` before the letter: `*a)`. |
| `credit-position` | error | A `Credit:` line does not directly follow a choice. | Move it under the choice it is for. |
| `credit-range` | error | A `Credit:` value is negative, above 100%, or worth more than the question's points. | Give a value within the question's points. |
| `credit-syntax` | error | A `Credit:` value has no unit or cannot be read. | Write `Credit: 50%` or `Credit: 1 point`. |
| `credit-unit` | error | A `Credit:` line uses a different unit (percent or points) from the front matter's `credit:` or from the quiz's first `Credit:` line. | Use one unit throughout a quiz. |
| `description-position` | error | A `Description:` line comes after a question or inside a pool. | Move it before the first question. |
| `distractor-is-answer` | error | A `Distractor:` of a matching or categorization question is also one of its answers. | Remove the distractor or change it. |
| `duplicate-key` | error | Two questions of a quiz, its included files counted, have the same `Key:`. The message says where the first is. | Give each question its own key. Including the same keyed question twice does this too. |
| `duplicate-keyword` | error | A question has two lines of a keyword it takes once, a choice has two `Feedback:` lines, a question has general feedback twice, or a quiz has both a `Description:` line and `description:` in its front matter. | Keep one. |
| `empty-category` | error | A `Category:` of a categorization question has no `Item:` lines. | Add items under it or remove the category. |
| `empty-text` | error | A question line has no text after its number, or a choice has no text. | Write the text. |
| `empty-value` | error | A keyword that needs a value has none: `Title:`, `Answer:`, `Include:` and others. | Give the value or remove the line. |
| `feedback-position` | error | A `Feedback:` line among choices follows neither a choice nor the question line, so it is unclear whose it is. | Write `General feedback:` for the question's, or move the line under its choice. |
| `image-alt` | warning | An image in a question's text has no alternative text. | Describe the image between the `[ ]`: `![a cache diagram](cache.png)`. |
| `item-outside-category` | error | An `Item:` line has no `Category:` line above it. | Put a `Category:` line first. |
| `key-syntax` | error | A `Key:` is not lower-case letters, digits and hyphens. | Write a key like `cache-amat`. |
| `keyword-before-question` | error | A keyword line that belongs to a question has no question above it. | Move it below the question line. |
| `match-arrow` | error | A `Match:` line is not a prompt, an arrow and an answer. | Write `Match: prompt -> answer`, with a space on each side of the arrow. |
| `mixed-answers` | error | A question has answer lines of two kinds (choices and an `Answer:` line, say), or has `[[blanks]]` and answer lines as well. | Keep one kind of answer in a question. |
| `no-questions` | error | The quiz, or the question file, has no questions. | Add a question. |
| `no-response` | error | A question has no answer of any kind. | Add choices, an answer line (`Answer:`, `=`, `Essay:`, `Upload:`, ...) or `[[blanks]]`. |
| `number` | error | A keyword that takes a whole number was given something else: `Pick:`, `Min words:`, `Max words:`, `Max files:`, `Variants:`. | Write a whole number in the range the message gives. |
| `numeric-looking-answer` | warning | Every `Answer:` of a short answer question is a number, and `Answer:` compares text. | Write `= 42` for a numerical answer. Leave it if text comparison is what you want. |
| `numeric-syntax` | error | A numerical answer (`=` line) is not in a form quizmd reads. | Write a number, `number +- margin`, `[min, max]`, or `number sig\|dp digits`, with no unit. |
| `order-count` | error | An ordering question has fewer than two `Order:` lines. | Add `Order:` lines. |
| `points` | error | `Points:` or `Points each:` is not a number, 0 or more. | Write a number such as `2` or `0.5`. |
| `points-mismatch` | warning | `canvas.points_possible` in the front matter differs from what the questions add up to. | Correct the key, or remove it and let the total be computed. |
| `scoring` | error | `Scoring:` is not `partial` or `all-or-nothing`. | Write one of the two. |
| `setting-not-applicable` | error | A keyword does not apply to the question's type (`Shuffle:` on an essay, `Max files:` on anything but a file upload), or to a text region. The message lists the types it applies to. | Remove the line, or check that the question has the answer lines you meant. |
| `word-limit` | error | An essay's `Max words:` is below its `Min words:`. | Make the two a range. |

## Formula questions

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `display` | error | `Display:` is not `decimal` or `scientific`. | Write one of the two. |
| `formula-missing` | error | A formula question reached the compiler with no `Formula:` line. In a 2.0 file a question with `Var:` lines and no `Formula:` has no type, and is reported as `no-response` first. | Add a `Formula:` line. |
| `formula-no-value` | error | The formula has no finite value anywhere in its variables' ranges: it divides by zero, takes the logarithm of a negative number, and so on. | Change the formula or the ranges of its `Var:` lines. |
| `formula-syntax` | error | The `Formula:` expression does not parse, or is too long or too deeply nested. | Correct the expression at the place the message names. |
| `formula-undeclared` | error | The formula uses a name that has no `Var:` line. | Add a `Var:` line for it, or correct the name. |
| `formula-unused` | error | A `Var:` line declares a variable the formula does not use. | Remove the line or use the variable. |
| `formula-variable-unused-in-text` | warning | A variable of the formula is never shown in the question text, so students do not see its value. | Write it between backticks where its value belongs. |
| `tolerance-syntax` | error | `Tolerance:` is not a margin. | Write a number or a percentage: `Tolerance: 0.01` or `Tolerance: 1%`. |
| `var-syntax` | error | A `Var:` line cannot be read, names a constant or function of formulas (`pi`, `e`, `sqrt`, ...), has its minimum above its maximum, or declares a variable a second time. | Write `Var: x from 1 to 10` or `Var: x from 0 to 1, 2 decimals`, once for each variable. |

## Blanks

A blank is `[[...]]` in a question's text.

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `blank-empty` | error | A blank is empty, has an empty alternative (`[[a \|]]`), or names a mode and gives no answer after it. | Write the answer inside. For literal brackets write `\[[`; for a literal bar write `\|`. |
| `blank-in-word` | error | `[[` directly follows a letter or digit, as an array index does (`a[[1]]`). | Write `\[[` for the brackets themselves, or put a space before a blank. |
| `blank-misplaced` | error | A blank is somewhere other than a question's text: in a choice, in feedback, in a text region or in the quiz description. | Move the blank into the question's text, or write `\[[` for literal brackets. |
| `blank-mode` | error | A blank starts with a word and a colon that is not a mode, or `close` has no edit distance. The modes are `exact`, `contains`, `close`, `regex` and `select`. | Correct the mode (`[[close 2: answer]]`). If the answer itself starts with `word:`, write `[[exact: word: ...]]`. |
| `blank-regex` | error | The regular expression of a `[[regex: ...]]` blank does not parse. | Correct the expression; the message carries the reason. |
| `blank-select` | error | A `[[select: ...]]` blank does not have two or more options separated by `\|` with exactly one marked `*`; or a plain blank marks an alternative with `*`. | Write `[[select: *right \| wrong]]`. For an answer that starts with a star write `\*`. |

## Pools and includes

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `canvas-id-in-question-file` | error | A question that a quiz includes from a question file has a `Canvas id:` line. A Canvas id names an item of one quiz. Reported when the quiz is checked, not when the question file is checked on its own. | Remove the line from the question file. |
| `include-empty-glob` | error | An `Include:` pattern with `*` matches no file. | Correct the pattern. A `*` stands for part of a file name. |
| `include-key-not-found` | error | `Include: file#key` names a key that no question of the file has, or `#key` is used with a pattern. | Correct the key. Pick one question from one file, not from a pattern. |
| `include-nested` | error | A question file has an `Include:` line. | Put the `Include:` in the quiz. |
| `include-not-found` | error | An included file does not exist or cannot be read, has no questions, or the directory of a pattern does not exist. | Correct the path. A path is relative to the file the line is in; a leading `/` means the root directory. |
| `include-not-question-file` | error | An `Include:` names a file that is not called `name.question.md`. | Rename the file, or correct the path. |
| `include-not-utf8` | error | An included file is not UTF-8. | Save it as UTF-8. |
| `path-outside-root` | error | An `Include:` path leads out of the root directory, or names a link to a file outside it. | Keep included files under the root. To widen the root, put `quizmd.toml` in a directory further up or pass `-C DIR`. |
| `pool-end` | error | An `End pool:` line with no pool open. | Remove it, or add the `Pool:` line it closes. |
| `pool-header` | error | A `Pick:` or `Points each:` line does not directly follow a `Pool:` line. | Move it directly under the `Pool:` line. |
| `pool-nested` | error | A `Pool:` line inside a pool. | Close the pool above with `End pool:` first. |
| `pool-pick` | error | A pool has no questions, or picks more questions than it holds. | Add questions or lower `Pick:`. |
| `pool-points` | error | A question inside a pool has a `Points:` line. Every member of a pool is worth the pool's `Points each:`. | Remove the `Points:` line. |
| `pool-text` | error | A `Text:` region inside a pool. A pool holds questions and includes only. | Move the text region out of the pool. |
| `pool-unclosed` | error | A pool is never closed. | End it with an `End pool:` line. |
| `question-file` | error | A question file holds something that belongs in a quiz: front matter, a `Description:` line, a `Text:` region or a pool. | Move it into the quizzes that include the file. |

## Compile

A file that parses is compiled: its text is rendered and its links are
resolved. These are found then. Compile errors that belong to one topic
are listed with it above: `front-matter`, `blank-misplaced`,
`distractor-is-answer`, `formula-missing`, `formula-no-value`. A compile
error whose message starts with `instructions:` is about the quiz
description and has no line.

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `compile` | error | A question could not be compiled for a reason that has no code of its own. Seen under `--syntax 1`, where a blank that cannot be read is reported this way. | Read the message; it names the cause. |
| `link` | error | A link or image does not resolve: `file:NAME` with no address given for `NAME`, or an `outcome:` link, which the command has no outcomes for. | Give the address under `[canvas.files]` in `quizmd.toml` or with `--file NAME=URL`. |
| `render` | error | The quiz description could not be rendered, for a reason that has no code of its own. The message starts with `instructions:`. | Read the message; it names the cause. |

## Files in other forms

Codes for input that is not a 2.0 text quiz.

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `include` | error | Under `--syntax 1`: an included file could not be read. | Correct the path; in 1.x it is from the root directory. |
| `structured-quiz` | error | A structured quiz (`name.quiz.yml`) given to `export` is not valid YAML or has a key that a structured quiz does not have. | Correct the file; the message carries the parser's reason. |
| `syntax-1` | error | A file read with `--syntax 1`, or given to `quizmd migrate`, is not valid in the 1.x syntax. Only the first such error of a file is reported. | Correct the line. If the file is already in the 2.0 syntax, drop `--syntax 1`. |
| `template` | error | A template of your own for `--to html` has a `{{place}}` that is not one. Under `--syntax 1`: a front matter value uses a `{{ }}` variable that has no value, or a template form that is not supported. | See [styling](styling.md) for the places a template may use. Under `--syntax 1`, pass `--var name=value`. |

## Export errors

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `export` | error | The quiz is valid but could not be written in the format asked for: nothing in it can be held by the format, or `--base-url` is not an address. An error that has a code of its own (`link`, `template`) is reported under that code. | Read the message. |
| `strict` | error | `--strict` was given and the export printed warnings. The message counts them. Nothing was written. | Change the quiz so the format can hold all of it, choose another format, or export without `--strict`. |

## Export warnings

An export writes what the format can hold and prints one of these for each
thing it left out or approximated. For the QTI formats and `canvas-yaml`
the message starts with where: `item 3:` or `pool "Easy":`. The file is
still written, and the exit status is 0, unless `--strict` is given. Which
format holds what is in [exporting](exporting.md).

| Code | Severity | Meaning | Fix |
|---|---|---|---|
| `answer-approximated` | warning | `qti-2.1`: a blank that accepts answers within an edit distance was written as an exact match, ignoring case. | Accept it, or write the blank as `[[exact: ...]]` or with alternatives so that it means the same everywhere. |
| `bank-entry-omitted` | warning | A `canvas-item` block that is an item bank entry was left out: its questions are in a bank the export cannot read. | Write the questions in the quiz, or accept it. |
| `html-dropped` | warning | `qti-2.1`: an HTML element QTI cannot hold (`<iframe>`, `<video>`, ...) was left out of some text. | Remove the element or replace it with a link. |
| `pool-unsupported` | warning | `qti-1.2` and `canvas-yaml`: a pool and its questions were left out. | Use `qti-2.1`, or take the questions out of the pool. |
| `regex-unsupported` | warning | `qti-2.1`: a blank's regular expression has no XML Schema form, so the blank is left for a grader. | Write the expression without the construct the message names, or use alternatives (`[[a \| b]]`). |
| `unsupported-question-type` | warning | A question was left out because the format has no form for it: a `canvas-item` block in `html`, `typst` and `latex`; in the QTI formats, a Canvas item of a type QTI cannot hold (a hot spot question, say), or a formula or blank scored in a way that version cannot write. | Accept it, or write the question as one of the quizmd question types. |
| `upload-limit-dropped` | warning | A file upload question's limit was not written: on file types in `qti-1.2` and `qti-2.1`, and on the number of files in `qti-1.2`. | Accept it, or state the limit in the question's text. |
