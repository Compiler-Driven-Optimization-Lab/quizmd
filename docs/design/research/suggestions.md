# Audited suggestions

Eight research agents each proposed changes from one angle; a second agent audited each list
(checking claims about other tools, collisions with Markdown, and the current parser).
Verdicts: accept, revise (the auditor's correction follows) or reject. Generated on 2026-12-23;
agent output, kept as the record behind `../quizmd-2.0-proposal.md`.


## text2qti and its descendants


### t2q-01: One metadata home: move quiz options and per-question Title/Points/Id into front matter and the settings block; keep the text2qti lines as legacy aliases

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** Quiz-level data can be written two ways and question-level data three ways. Quiz: front matter `title:` vs line `Quiz title:`; `Shuffle answers: true`, `Show correct answers:`, `One question at a time:`, `Can't go back:` exist only as text2qti lines, while `published`, `due_at`, `quiz_settings` exist only in YAML. Question: `Title:` / `Points:` / `Id:` lines AND a `---` YAML block (`answer_points`, `shuffle`, ...), both of which must precede the `1.` line. tests/fixtures/every-type.quiz.md has a YAML front matter immediately followed by `Shuffle answers: true` and `Quiz description:`. text2qti users have asked for a single template-able header (issue #78: wants all global options in a quiz header, and is bitten by `can't go back: false` being rejected unless `one question at a time` is true). md2qti was created specifically because text2qti's metadata is 'in a format modern editors can't preview'.
- **Proposal:** Make YAML/TOML front matter the canonical place for everything quiz-level (`title`, `description`/`instructions`, `shuffle_answers`, `show_correct_answers`, `one_question_at_a_time`, `cant_go_back`), and let the per-question settings block carry `title`, `points`, `id` alongside the existing keys. Keep `Quiz title:`, `Quiz description:`, `Shuffle answers:`, `Title:`, `Points:` parsing unchanged as documented text2qti-compatibility aliases (so a plain text2qti file still compiles), but make it an error to set the same thing in both places, and have `quizmd fmt`/`migrate` rewrite to the canonical form. Also accept `cant_go_back: false` regardless of the other option (false is a no-op). Trade-off: two spellings persist forever in the parser; the win is that docs teach exactly one.
- **Inspired by:** text2qti issue #78 https://github.com/gpoore/text2qti/issues/78 ; md2qti https://github.com/tpavlic/md2qti ; examark front matter https://github.com/data-wise/examark

Before:

````text
---
title: Caches
---
Shuffle answers: true
Quiz description: Answer every question.

Title: Levels
Points: 2
---
shuffle: false
---
1.  Which level is closest to the core?
````

After:

````text
---
title: Caches
description: Answer every question.
shuffle_answers: true
---

---
title: Levels
points: 2
shuffle: false
---
1.  Which level is closest to the core?
````

- **Auditor:** The quiz-level half is sound; the question-level half makes the common case worse. Moving Title/Points into a YAML block turns two readable keyword lines into a 4-5 line fenced data block for every question that has points (the researcher's own 'after' is longer and less instructor-readable than the 'before'). `Title:` and `Points:` are already exactly the 'Key: value' style the researcher praises in t2q-04/05. Also the proposal overlooks that a third home already exists (`quiz_settings`) and that `instructions` is already the front matter key, so adding `description` creates a new duplicate. Today conflicts are resolved silently (front matter title beats `Quiz title:`, front matter instructions beat `Quiz description:`, option lines overwrite `quiz_settings` keys, front matter `points_possible` overrides the computed sum), which is the real defect to fix.
- **Revised:** Quiz level: front matter is canonical. Add friendly top-level keys `shuffle_answers`, `show_correct_answers`, `one_question_at_a_time`, `cant_go_back` (compiled into the same settings map), keep the existing `title` and `instructions` (accept `description` only as an alias if at all; do not introduce a second canonical name), and demote raw `quiz_settings:` to a documented Canvas escape hatch (ideally under a `canvas:` namespace). `Quiz title:`, `Quiz description:` and the four option lines remain as text2qti aliases. Setting the same thing in two places (line vs front matter, friendly key vs quiz_settings) becomes an error naming both lines, replacing today's silent precedence. Question level: keep `Title:` and `Points:` lines as the canonical, documented spelling (not legacy); the settings block carries only the rare options. Do not move `Id:` into prose settings; see t2q-14.

Example:
---
title: Caches
instructions: Answer every question.
shuffle_answers: true
---

Title: Levels
Points: 2
1.  Which level is closest to the core?
- **Factual errors found:** (1) 'Shuffle answers / Show correct answers / One question at a time / Can't go back exist only as text2qti lines' is wrong: compile.rs apply_options writes them into the same map that front matter `quiz_settings:` supplies (as shuffle_answers, one_at_a_time_type, allow_backtracking, result_view_settings.display_item_correct_answer), so they can already be set in YAML, only in raw Canvas API spelling. (2) The `can't go back: false` rejection from text2qti #78 (verified: https://github.com/gpoore/text2qti/issues/78) does not exist in quiztext: parse.rs/compile.rs do no such cross-check, so 'also accept cant_go_back: false' is already true. (3) examark is cited for front matter, but its README shows YAML front matter only for the Quarto path; plain Markdown uses .examarkrc.json (https://github.com/data-wise/examark). md2qti has no front matter either: it uses heading attributes and blockquote options (https://github.com/tpavlic/md2qti); its motivation quote is roughly right.

### t2q-02: Replace the bare `---` per-question settings block with something that cannot be mistaken for front matter or a Markdown rule

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** `---` means three things: the front matter fence on line 1, a per-question settings block anywhere else (`---\nmax_words: 300\n---`), and, to every Markdown user and previewer, a horizontal rule / setext heading underline. docs/format.md has to explain the position rule in prose: 'A quiz's front matter is the `---` block on its first line, so a block for the first question follows the front matter. A question file has no front matter, so there a block on the first line belongs to the first question.' That means moving a question from a quiz into a `.question.md` file (or deleting the front matter) silently changes what the first block means. In any Markdown preview, a settings block renders as an `<hr>` plus a giant setext `<h2>` of the YAML.
- **Proposal:** Give question settings their own visibly different carrier. Two candidates, pick one: (a) a fenced block with an info string, consistent with the existing ```` ```item ```` block and with the decided `---toml` naming: ```` ```settings ```` (YAML) / ```` ```settings toml ````; or (b) a one-line attribute suffix on the question line for the common cases, Pandoc/md2qti style: `1.  Explain write-back caching. {points=2 max_words=300}`. I recommend (a) as canonical because values like `answer_points: {b: 1, c: 0.5}` need real YAML, with (b) considered only for `points`. Keep bare `---` blocks accepted in 2.0 with a deprecation warning and auto-rewrite in the migrator. Trade-off: a fenced block is two characters longer and previews as a code block (which is honest: it is data), versus `---` which previews as garbage.
- **Inspired by:** md2qti `## 1. Title (points: 1) {type=mc}` https://github.com/tpavlic/md2qti ; Pandoc attribute syntax (from memory); quiztext's own ```item block

Before:

````text
---
max_words: 300
word_count: true
---
2.  Explain write-back caching.
____
````

After:

````text
```settings
max_words: 300
word_count: true
```
2.  Explain write-back caching.
____
````

- **Auditor:** The diagnosis is correct and verified in parse.rs: is_fence treats any column-0 `---` after the first line as a settings block, the first-line meaning flips between .quiz.md and .question.md (parse_with front=false), and a Markdown previewer shows hr + setext heading. A column-0 fenced block is implementable because column-0 ``` is already reserved (only ```item is legal). But the details need fixing: option (b) should be rejected outright, and the proposal ignores that most settings could be plain keyword lines, which is what a non-programmer wants; a YAML code block before the question is still 'programmer syntax'.
- **Revised:** 1. Reject the inline `{points=2 max_words=300}` suffix: question text is multi-paragraph Markdown, so 'end of the question line' is not well defined, and braces collide with LaTeX (`$\frac{a}{b}$`), C/JSON code and set notation that instructors write at line ends.
2. Make the common settings keyword lines in the existing `Key: value` family, placed with `Title:`/`Points:` before the question: `Shuffle: false`, `Scoring: all-or-nothing`, `Words: 100-300` (or `Min words:`/`Max words:`), `Max files: 2`. Case-insensitive, unknown key is an error listing the keys (as today).
3. Keep a fenced data block only for structured values (`answer_points`) and as the general escape hatch: ```` ```settings ```` (YAML) and ```` ```settings toml ```` mirroring the decided `---toml` rule. Better still, remove the need for it by allowing per-choice credit inline (see missed list), since answer_points keyed by letter is fragile.
4. Bare mid-file `---` blocks: accepted with a deprecation warning in 2.0 and rewritten by `migrate`; in a .question.md a first-line `---` keeps its 1.x meaning under the same warning. After the deprecation window a mid-file `---` is an error with a hint.

Example:
Points: 2
Words: 100-300
2.  Explain write-back caching.
____
- **Factual errors found:** md2qti's `{type=mc}` is a heading attribute carrying the question type, not a general settings mechanism, so it is weak precedent for `{points=2 max_words=300}`. Otherwise claims about the current tool are accurate.

### t2q-03: Keep the text2qti core (`1.`, `a)`, `*a)`, `[*]`, `[ ]`, `=`) exactly, but also accept `[x]` as a correct mark

- **Verdict:** accept · **priority:** medium · **breaking:** no
- **Problem:** The core choice syntax is the single most familiar thing in this family: `*a)` is shared by text2qti and by Respondus' 'standard format' (asterisk directly before the correct choice), which is what most Canvas instructors have been taught by their IT help desks. It should not be changed. The one friction: multiple-answers uses `[*]` / `[ ]`, whereas every Markdown editor, GitHub task list, md2qti (`- [x] 5`) and examark (`b) Four [x]`) use `[x]`. Authors and LLMs routinely write `[x]`, which today is 'unrecognized line'.
- **Proposal:** Do not touch `1.`, `a)`, `*a)`, `[*]`, `[ ]`, `[]`. Add `[x]`/`[X]` as an accepted synonym of `[*]` (formatter normalises to one). Keep true/false as the existing 'a choice question whose choices are True and False' rule, since it is text2qti's and costs nothing. Explicitly reject the alternative of converting to Markdown list items (`- [x]`), because that reintroduces the `-` feedback collision (see t2q-04).
- **Inspired by:** text2qti README https://github.com/gpoore/text2qti ; md2qti https://github.com/tpavlic/md2qti ; examark https://github.com/data-wise/examark ; Respondus standard format (from memory, corroborated by search snippets e.g. https://teaching.charlotte.edu/academic-technologies/respondus/how-to/standard-format-0)

Before:

````text
3.  Which are caches?
[*] L1D
[ ] TLB
[*] L2
````

After:

````text
3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2
````

- **Auditor:** Verified: `[x] foo` at column 0 matches no pattern today (multans patterns are `\[\*\]` and `\[ ?\]`) and is 'unrecognized line'. Adding `\[[xX]\]` is a one-line, unambiguous change: nothing else starts with `[x]` at column 0, and question continuation text is indented so a GFM task list inside a question is unaffected. md2qti's `- [x]` verified (https://github.com/tpavlic/md2qti). Keeping `*a)` is right; Respondus' asterisk-before-correct-choice convention is confirmed by search snippets of university Respondus guides (the PDF itself was not read). Two additions worth making: (a) a targeted error for column-0 `- [x]` / `* [x]` ('remove the leading dash') because that is what Markdown users and LLMs will actually type, and today `- [x] L1` silently becomes incorrect-answer feedback with text '[x] L1'; (b) keep `[x]` out of t2q-09's variable placeholder candidates so the two never look alike.
- **Factual errors found:** Minor: examark places `[x]` at the END of the choice line (`b) Four [x]`), so it supports the '[x] means correct' convention but not the leading-checkbox form.

### t2q-04: Named feedback lines instead of `...`, `+`, `-`, `!` (keep the symbols as legacy)

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** Four one-character markers carry feedback, and each collides with something an instructor already knows: `...  text` (general feedback after the question, but per-choice feedback when it follows a choice: same marker, meaning depends on position); `+   Well done.` and `-   Look again.` (to anyone who writes Markdown these are bullet lists; an author who starts a column-0 bulleted list under a question silently creates incorrect-answer feedback); `!   Grader notes` (text2qti issue #61: a user put `![graph](sine_curve1.png)` at column 0 and got `Missing whitespace after "!"` because `!` is the solution marker). Also a semantic trap: in text2qti `!` is 'solution-only text, never included in the QTI', but in quiztext it is exported as an essay's grader notes, so the same character has different privacy implications in the two tools.
- **Proposal:** Introduce keyword lines in the same `Key:` style the extensions already use (`Match:`, `Category:`, `Formula:`): `Feedback:` (general, or for the choice it follows), `If correct:`, `If incorrect:`, `Grader notes:` (essay/upload) and, if wanted later, `Solution:` (never exported). Keep `...`, `+`, `-`, `!` parsing as text2qti-compatible aliases in 2.0 but document only the words, and have the formatter rewrite. Consider making per-choice feedback require indentation under its choice so position is visible. Trade-off: more typing and English-only keywords; the maintainer of text2qti also noted colons are 'already used for settings' so the keyword set must be reserved and case-insensitive like the rest.
- **Inspired by:** text2qti issue #61 https://github.com/gpoore/text2qti/issues/61 ; md2qti `> Correct:` / `> Incorrect:` / `> General:` https://github.com/tpavlic/md2qti ; Respondus `~` and `@` feedback markers (search snippets; details from memory)

Before:

````text
1.  Which level is closest to the core?
...  Think about latency.
*a) L1
...  Right, L1 is per core.
b)  DRAM
+   Well done.
-   Look again.

8.  Why are larger lines slower to fill?
____
!   They take more bus cycles.
````

After:

````text
1.  Which level is closest to the core?
Feedback: Think about latency.
*a) L1
    Feedback: Right, L1 is per core.
b)  DRAM
If correct: Well done.
If incorrect: Look again.

8.  Why are larger lines slower to fill?
____
Grader notes: They take more bus cycles.
````

- **Auditor:** The problem is real and verified: issue #61 (https://github.com/gpoore/text2qti/issues/61) is exactly as described, `...` is position-dependent (parse.rs uses `self.last`), and column-0 `-`/`+` collide with Markdown bullets. It is worse than stated: apply() assigns `q.incorrect = text` with no duplicate check, so a three-item column-0 bullet list silently becomes one piece of incorrect feedback holding only the last item. But three details are wrong. (1) Indented per-choice feedback cannot work: a line indented under a choice is by definition continuation text of that choice (gather()), so `    Feedback: ...` would be swallowed into the choice's text; special-casing it breaks the one invariant 'indented = content' and collides with a choice whose second paragraph starts 'Feedback:'. (2) Keeping the symbols as silent aliases leaves every footgun in place; the proposal then fixes nothing for people who do not read the new docs. (3) Keeping a single `Feedback:` keyword preserves the position-dependence that was the first complaint.
- **Revised:** Column-0 keyword lines, never indented:
- `Feedback:` directly after a choice = that choice's feedback (error if a second one follows the same choice).
- `General feedback:` = shown to everyone; allowed anywhere in the question. A `Feedback:` line that follows no choice is accepted as general feedback only in questions without choices (essay, numeric, blanks); in a choice question before the first choice it is an error with the hint 'write General feedback:'.
- `If correct:` / `If incorrect:` = `+` / `-`.
- `Grader notes:` = `!` on essay/upload. Reserve `Solution:` for never-exported text; until it exists, `!` on a non-essay question should warn that it is ignored.
In 2.0 the symbols `...`, `+`, `-`, `!` still parse but emit a deprecation warning, and `migrate`/`fmt` rewrites them; a second `+`, `-`, `...` or `!` on the same target is an error (catches column-0 bullet lists); column-0 `![` gets the hint 'indent images under the question'.

Example:
1.  Which level is closest to the core?
*a) L1
Feedback: Right, L1 is per core.
b)  DRAM
General feedback: Think about latency.
If correct: Well done.
If incorrect: Look again.
- **Factual errors found:** 'case-insensitive like the rest' is wrong: existing keywords are only first-letter case-tolerant (`[Tt]itle:`, `[Ss]huffle answers:`); `TITLE:` or `Shuffle Answers:` is an unrecognized line, and GROUP/COMMENT must be upper case. The statement that `!` is exported as grader notes is right for essays only (compile.rs writes q.solution into the essay's scoring_data); for other types it appears to be parsed and dropped, which should be documented or warned. Respondus `~`/`@` feedback markers are consistent with search snippets only. md2qti `> Correct:`/`> Incorrect:`/`> General:` verified.

### t2q-05: Spell out essay and upload: `Essay` / `Upload: pdf, zip` beside `____` / `^^^^`

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** `____` (essay) and `^^^^` (file upload) are pure punctuation that a reader cannot guess, and the extension `^^^^ pdf, zip` bolts a value onto punctuation. The parser needs two patterns for it (`upload` NoContent and `upload_types` Single). Meanwhile every other extension is a readable keyword (`Match:`, `Category:`, `Formula:`), and essay/upload limits live in a separate YAML block (`max_words`, `max_files`), so one question can need three syntaxes.
- **Proposal:** Add keyword response lines `Essay` (optionally `Essay: 100-300 words`) and `Upload: pdf, zip` (optionally `Upload: pdf, zip (max 2)`), keeping `____` and `^^^^` as text2qti aliases for the bare forms. Deprecate `^^^^ pdf, zip` (a quiztext-only invention with no text2qti heritage) with a migration. Trade-off: `____` does have mnemonic value (a blank to write on), which is why it stays as an alias rather than being removed.
- **Inspired by:** text2qti README https://github.com/gpoore/text2qti ; examark type tags `[Essay, 10pts]` https://github.com/data-wise/examark ; Respondus `Type: E` / `Type: F` (search snippet + memory)

Before:

````text
9.  Upload your patch.
^^^^ pdf, zip

---
max_words: 300
---
2.  Explain write-back caching.
____
````

After:

````text
9.  Upload your patch.
Upload: pdf, zip

2.  Explain write-back caching.
Essay: up to 300 words
````

- **Auditor:** Readable response keywords are a good idea and trivially line-parsable (`Essay` NoContent, `Upload:` Single). But the proposal invents two free-form English mini-grammars inside values, and is inconsistent with itself: the proposal text says `Essay: 100-300 words` and `Upload: pdf, zip (max 2)` while the 'after' example says `Essay: up to 300 words`. Phrases like 'up to N words' are exactly the kind of guess-the-wording syntax that produces unhelpful errors and cannot be localised. Also a bare word `Essay`/`Upload` with no colon is a different shape from every other keyword. Note `____` is not that bad in a previewer (it is a CommonMark thematic break, drawing a line where the answer goes), so it deserves to stay a first-class spelling, not a deprecated one.
- **Revised:** Add `Essay:` and `Upload:` as keyword response lines with a deliberately tiny value grammar: `Essay:` takes nothing; `Upload:` takes an optional comma-separated extension list (`Upload: pdf, zip`). Limits are separate keyword lines shared with t2q-02: `Words: 100-300` (also `Words: -300`, `Words: 100-`, or `Min words:`/`Max words:`), `Max files: 2`. `____` and `^^^^` stay documented as equivalent short forms (text2qti heritage); only `^^^^ pdf, zip` is deprecated with a warning and rewritten by `migrate` to `Upload: pdf, zip`.

Example:
Words: 100-300
2.  Explain write-back caching.
Essay:

Max files: 2
9.  Upload your patch.
Upload: pdf, zip
- **Factual errors found:** The Respondus citation is misleading: in Respondus standard format `Type: E` is essay but `Type: F` is fill-in-the-blank, not file upload (search snippets of university Respondus guides; not read in full). Claims about parse.rs (two upload patterns; `^^^^ pdf, zip` being a quiztext-only extension; text2qti has only bare `^^^^`) are correct.

### t2q-06: Short answer: stop overloading a bare `*`; use `Answer:` (or `=` with text)

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** `*   The gem5 community` is short answer, but `*a) L1` is a correct choice and `[*]` a correct checkbox, and to Markdown users `* item` is a bullet. Pattern order in parse.rs is what disambiguates (`mctf_correct` before `shortans`). `*a ) L1` or `* a) L1` (a very common typo, and what many Respondus files contain) silently becomes a one-answer short-answer question with the accepted answer 'a) L1' instead of an error. Short-answer answers are also Single-line plain text while almost everything else is Markdown, which is undocumented in format.md.
- **Proposal:** Add `Answer: The gem5 community` (repeatable) as the canonical short-answer line and keep `*   text` as the legacy alias. Add a lint: a `*` answer whose text looks like a choice label (`a)`, `b)`) is an error with a hint ('write *a) with no space'). Longer term, consider unifying with the blank grammar so a short answer is literally a one-blank question (`Answer: contains: gem5`, `Answer: ~2: gem5 community`), since Canvas New Quizzes models short answer as fill-in-the-blank anyway and quiztext already exports it that way.
- **Inspired by:** text2qti README; md2qti `### Answers` list https://github.com/tpavlic/md2qti ; text2qti issue #36 'Fill in the blank imports as essay' https://github.com/gpoore/text2qti/issues?q=is%3Aissue+is%3Aclosed

Before:

````text
8.  Who maintains gem5?
*   The gem5 community
*   gem5 community
````

After:

````text
8.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community
````

- **Auditor:** A keyword for short answers is reasonable, but the proposal has a factual error in its main justification and an unaddressed collision. `Answer:` (short answer) would sit one letter away from the existing `Answers:` line of formula questions (`Answers: 10 +- 1% sci`); both are column-0 keywords inside a question, so a typo silently changes the question type or yields a baffling error. It is only safe if `Answers:` is retired in the same release (t2q-09). The 'longer term' `Answer: contains: gem5` double-colon form should be dropped: an accepted answer containing a colon ('Answer: 10:30', 'Answer: std::vector') becomes ambiguous, which is the same latent bug the blank grammar already has.
- **Revised:** Add `Answer:` (repeatable, plain text, one accepted answer per line) as the documented short-answer line, with `*   text` kept as the text2qti alias. Precondition: in the same release rename the formula line `Answers:` (to `Variants:` per t2q-09) and make a leftover `Answers:` a deprecation warning, so the two never coexist as canonical. Improve the existing error instead of claiming a silent mis-parse: when a `*` answer's text begins with `<letter>)` or the question also has choices, say 'write *a) with no space after the asterisk'. Document that short-answer matching is case-insensitive exact text and that the answer is not Markdown. Drop the `Answer: contains:` / `Answer: ~2:` unification; if match modes are wanted, write the question as a one-blank `[[contains: gem5]]` question, which already exports the same way.

Example:
8.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community
- **Factual errors found:** '`*a ) L1` or `* a) L1` silently becomes a one-answer short-answer question' is wrong. `*a ) L1` matches neither mctf_correct (`\*[a-zA-Z]\)`) nor shortans (`\*` followed by whitespace), so it is 'unrecognized line'. `* a) L1` does parse as a short answer 'a) L1', but the neighbouring `b)` choice then fails set_type with 'a short-answer question cannot also be choice' (or the reverse order), so it is an error, not silent; the real defect is that the message does not point at the stray space. The issue #36 citation links to the generic closed-issues list and was not verified. 'Short answer text is plain single-line and undocumented in format.md' is correct.

### t2q-07: Blanks: keep `[[answer]]`, add alternatives with `|`, and replace the `~2:` sigil with a word

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** Current: `[[64]]`, `[[~2: config.py]]`, `[[contains: hits]]`, `[[regex: p]]`, `[[select: *LRU | FIFO]]`. Issues: (1) there is no documented way to give several accepted answers for one text blank, yet `|` already separates options inside `select:`; Respondus uses `[7]` / `[0.25, .25]` and the text2qti maintainer proposed `{{ans 1|ans 2}}` and `{{*Correct/Incorrect/Also incorrect}}` (issues #17, #53), so alternatives-in-the-blank is what this family expects. (2) `~2:` is cryptic next to the word prefixes. (3) `[[...]]` is wiki-link syntax in Obsidian/Foam/GitHub wikis and previews as a broken link; the text2qti maintainer explicitly warned against square brackets because Pandoc uses them for spans. (4) There is no way to name a blank, so per-blank points/feedback can never be expressed.
- **Proposal:** Keep `[[ ]]` (it is already in use, is visually blank-like, and `{{ }}` is taken by the front matter template syntax). Add: `[[64 | sixty-four]]` for alternatives; `[[within 2: config.py]]` (or `fuzzy 2:`) as the canonical spelling with `~2:` kept as an alias; treat a leading `*` option as implying a dropdown so `[[*LRU | FIFO]]` works without `select:` (matches the maintainer's own compact proposal); optional name `[[policy = *LRU | FIFO]]` reserved for future per-blank settings. Document the escape (the fixture shows `` `[[not a blank]]` `` in code is ignored; also offer `\[[`). Trade-off: `|` inside an answer then needs escaping (`\|`), and wiki-link previewers still mis-render; say so in the docs.
- **Inspired by:** text2qti issues #17 https://github.com/gpoore/text2qti/issues/17 and #53 https://github.com/gpoore/text2qti/issues/53 ; Respondus / Blackboard Ultra bracket blanks as described in #17 ; Moodle Cloze (from memory)

Before:

````text
7.  Lines are [[64]] bytes, the policy is [[select: *LRU | FIFO]],
    the file is [[~2: config.py]] and the output [[contains: hits]].
````

After:

````text
7.  Lines are [[64 | sixty-four]] bytes, the policy is [[*LRU | FIFO]],
    the file is [[within 2: config.py]] and the output [[contains: hits]].
````

- **Auditor:** Alternatives per text blank are a genuine gap (parse_blank has no way to list several accepted answers), and the maintainer quotes are real. But three of the four additions create silent mis-grading. (1) Star-implies-dropdown: once `|` means 'alternative accepted answers' in a text blank, an author who forgets the `*` in `[[LRU | FIFO]]` gets a free-text blank that accepts the wrong option, with no error. Dropdown versus text must stay explicit. It also breaks text answers that begin with `*` (`*p`, `*.txt`, `**kwargs`), common in CS quizzes. (2) `[[policy = *LRU | FIFO]]` collides with any answer containing `=` (`x = 5`, `a == b`). (3) `within 2:` reads as a numeric tolerance ('within 2 of 64'), the opposite of the intended edit distance. Also `|` inside a blank already breaks GFM table cells, and adding it to plain blanks widens that; and the existing prefix split has a latent bug worth fixing first.
- **Revised:** Keep `[[ ]]`. Add alternatives with an explicit, non-overlapping form: `[[64 | sixty-four]]` is a text blank accepting either; a dropdown always needs `select:` (or the word `choose:` as the documented spelling) and exactly one `*`. A `*` inside a non-select blank is an error with the hint 'did you mean [[select: ...]]?' unless escaped `\*`. Escapes: `\|`, `\*`, `\]`. Replace `~N:` with a word that cannot be read numerically, e.g. `[[typos 2: config.py]]` or `[[close 2: config.py]]`, alias `~2:` kept with a deprecation warning. Make modifier detection strict: a prefix is recognised only if it is one of the reserved words followed by `: ` (colon + space), matched case-insensitively; a near-miss (`Contains:`, `selct:`) is an error rather than a literal answer. Do not add named blanks until per-blank settings exist; when they do, use a separator that cannot occur in answers. Document that `[[ ]]` inside code spans/blocks and `$math$` is literal, that the mode applies to all alternatives, and that blanks inside table cells need `\|`.

Example:
7.  Lines are [[64 | sixty-four]] bytes, the policy is [[select: *LRU | FIFO]],
    the file is [[typos 2: config.py]] and the output [[contains: hits]].
- **Factual errors found:** The maintainer's `{{ans 1|ans 2}}`, `{{*Correct/Incorrect/Also incorrect}}` and the Pandoc-span / wiki-link warning are in issue #53 only (verified: https://github.com/gpoore/text2qti/issues/53). Issue #17 contains none of them; it contains only a commenter's description of Respondus `[7]` / `[0.25, .25]` (https://github.com/gpoore/text2qti/issues/17). '`{{ }}` is taken by the front matter template syntax' is only true inside front matter; in question text it is free (though it would still be confusing). Not mentioned by the researcher: parse_blank does split_once(':') and silently treats an unknown prefix as part of an exact answer, so `[[Contains: x]]` or `[[select : ...]]` typos become literal answers, and `[[~2x: a]]` errors while `[[10:30]]` is fine only by luck.

### t2q-08: Matching, categorization, ordering: drop the repeated `Match:` prefix and the `1)` vs `1.` near-collision

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** (a) Matching repeats a keyword on every row: `Match: L1 -> 1 ns`. `->` cannot appear in a prompt or answer (split_once on the first `->`), and both sides are plain text. (b) Ordering uses `1)`, `2)` while questions use `1.`, `2.`: one character apart, and the parser errors unless the numbers are exactly 1..n in order ('number ordering choices 1), 2), ... in their order') even though question numbers are ignored. `Top label:` / `Bottom label:` are Canvas UI words. (c) Categorization is the only construct whose children are indented lines under a keyword (`Category: Hardware` + indented items), a second indentation rule beside the continuation rule. (d) `Distractor:` is testing jargon. text2qti never shipped matching; issue #54 shows the maintainer wanting a start token per row (`~` rows, `x` distractors) and worrying `<=>` would collide with chemistry.
- **Proposal:** Keep a start token per row (the text2qti maintainer's requirement, and it keeps the line-oriented grammar) but make it lighter and uniform. Matching: a single `Match:` header followed by indented `left -> right` rows, mirroring `Category:`; or keep per-row `Match:` and simply also accept `=>`/`→`. Allow `\->` escape. Rename `Distractor:` to `Extra:` or `Unmatched:` (alias kept). Ordering: introduce `Order:` header with indented items in correct order (numbers optional and ignored, consistent with question numbers), and express the labels as `Order: Fastest ... Slowest`; keep `1)` lines as alias. That gives all three 'arranging' types one shape: keyword header + indented rows. Trade-off: indentation-as-structure is the thing text2qti users complain about most (issue #70), so the alternative of per-row keywords (current design) is defensible; the key fixes regardless are the `1)` strict-numbering error, the `->` escape, and the jargon.
- **Inspired by:** text2qti issue #54 https://github.com/gpoore/text2qti/issues/54 ; Moodle GIFT `=left -> right` (from memory) ; examark `[Match]` https://github.com/data-wise/examark

Before:

````text
11. Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Distractor: 1 s

13. Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
1)  L1
2)  L2
3)  DRAM
````

After:

````text
11. Match each level to its latency.
Match:
    L1 -> 1 ns
    DRAM -> 100 ns
Extra: 1 s

13. Order from fastest to slowest.
Order: Fastest ... Slowest
    L1
    L2
    DRAM
````

- **Auditor:** The diagnosis is partly right (strict 1..n numbering is verified in parse.rs and is inconsistent with ignored question numbers; `->` is split at the first occurrence with no escape; 'Distractor' is jargon), but the cure moves in the wrong direction. The researcher's own other findings say indentation-as-structure is the most complained-about property of this family (issue #70, verified), yet this proposal converts two more constructs to header + indented rows. The current per-row `Match:` is already exactly the 'start token per row' the text2qti maintainer asked for in #54 (verified). `Order:` + indented items would also downgrade ordering choices from multi-paragraph Markdown (pattern `order` is MultiPara today, and the arranged fixture uses `**cache**`) to one-line plain text, and `Order: Fastest ... Slowest` invents a microsyntax that reuses `...`, which is already the feedback marker and a common ellipsis. Marking it 'breaking' is unnecessary for the real fixes.
- **Revised:** Keep the shapes; fix the sharp edges, all non-breaking:
- Matching: keep one `Match: left -> right` per row. Split on the first ` -> ` surrounded by spaces (so `p->next` or `a->b` inside a side is safe) and allow `\->` as an escape; also accept the pasted character `→`. Do not add `=>`.
- Ordering: keep `1)` rows (Markdown, multi-line) but ignore the numbers exactly as question numbers are ignored, so `1) 1) 1)` or an edited `1) 3) 2)` is legal; order in the file is the correct order. Add a targeted error when a `N)` line appears where a question is expected ('questions are written 1. with a period').
- Labels: keep `Top label:`/`Bottom label:` (they are plain English and map 1:1 to Canvas).
- `Distractor:` gains a plain alias (`Extra:` or `Wrong answer:`), formatter picks one.
- Categorization keeps `Category:` + indented items (already shipped), but document it as the single exception, or alternatively allow `Category: Hardware: TLB, L1 cache` only if user testing asks for it.

Example:
11. Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Extra: 1 s

13. Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
1)  L1
1)  L2
1)  DRAM
- **Factual errors found:** None found on text2qti #54 (https://github.com/gpoore/text2qti/issues/54): the `~`/`x` tokens, the `<=>` chemistry concern and the per-row start token are as described. GIFT's `=left -> right` matching is from memory and unverified here, but if right it is prior art FOR keeping `->`.

### t2q-09: Formula questions: split the overloaded `Answers:` line and name the variable fields

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** `Answers: 10 +- 1% sci` packs three unrelated things into one line: a count of generated variants (10), a tolerance (1%), and a display mode (sci). It reads like 'the answer is 10 plus or minus 1%', which is exactly what `=   10 +- 1%` means two questions earlier. `Var: F [0, 1] 2` has an unlabeled trailing integer (decimal places; default 0, so `Var: F [0, 1]` silently generates only 0 and 1). Variables are referenced in question text with backticks (``F=`F` ``), which hijacks inline-code syntax: a question about a C variable named `n` that also declares `Var: n` cannot show `n` as code.
- **Proposal:** Reuse the numeric answer grammar for the formula so the two look alike, and give generation its own line: `=   1 / (1 - F + F/n) +- 1%` (or keep `Formula:`), `Var: F from 0 to 1 dp 2` (reusing the `dp`/`sig` words that already exist for `=   1.35 dp 2`), `Variants: 10`, and `sci` as a flag on the answer line. Reference variables with an unambiguous placeholder such as `{F}` or `[F]` (Canvas's own formula syntax is `[x]`; from memory), keeping backticks as a deprecated alias. Warn when a `Var:` range is non-integer but has 0 decimal places. Trade-off: `=` followed by an expression makes numeric vs formula detection depend on whether identifiers appear; keeping the `Formula:` keyword avoids that and is the lower-risk option.
- **Inspired by:** Canvas formula question `[x]` placeholders (from memory) ; text2qti issue #34 (shared definitions for generated questions) https://github.com/gpoore/text2qti/issues ; R/exams dynamic exercises (from memory)

Before:

````text
10. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
Answers: 5 +- 1%
````

After:

````text
10. What is the speedup when F={F} and n={n}?
Formula: 1 / (1 - F + F / n) +- 1%
Var: F from 0 to 1 dp 2
Var: n from 1 to 100
Variants: 5
````

- **Auditor:** Splitting the overloaded `Answers: 10 +- 1% sci` line is right (verified in parse_answers: count, margin, display mode on one line, and it reads like a numeric answer), and so is naming the trailing integer of `Var:` (VAR_RE: optional digits, default 0). The placeholder change is wrong and rests on a factual error. `{F}` collides with LaTeX (`$\frac{F}{n}$`), C blocks, JSON, set notation and Python f-strings that this audience writes; `[F]` collides with Markdown link/reference syntax and with the `[x]` correct mark of t2q-03. Putting the tolerance on the `Formula:` line (`... +- 1%`) also makes the expression grammar ambiguous to readers (binary plus followed by unary minus) and is harder to parse than a separate line. The proposed lint would not catch the motivating case.
- **Revised:** Keep `Formula:` and keep backtick placeholders (document: a code span whose whole content is a declared variable name is the placeholder; to show the literal name as code write it another way, e.g. `<code>n</code>`, and error if a `Var:` is never referenced in the question text). Split the answer line into named lines: `Variants: 10` (how many generated solutions), `Tolerance: 1%` or `Tolerance: 0.01` (reusing the meaning of `+-`), `Display: scientific`. Name the variable fields with the words already used by numeric answers: `Var: F from 0 to 1 dp 2`; keep `Var: F [0, 1] 2` as an alias with a deprecation warning. Lint: warn when a variable's range and precision yield fewer distinct values than needed for the requested variants, and warn whenever precision is omitted on a range of width under 10 ('F will only take the values 0 and 1; add dp 2'). `Answers:` becomes a deprecated alias so t2q-06's `Answer:` is not one letter away from a live keyword.

Example:
10. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1 dp 2
Var: n from 1 to 100
Variants: 5
Tolerance: 1%
- **Factual errors found:** 'Canvas's own formula syntax is `[x]`' is true only for Classic Quizzes. New Quizzes, the target this tool emits for, defines formula variables by wrapping them in backticks, which is exactly what quiztext mirrors (compile.rs rewrites `<code>F</code>` back to `` `F` `` for Canvas). See https://community.canvaslms.com/docs/DOC-26389 and university guides found by search (search-result level verification, pages not read in full). So backticks are the native Canvas convention, not a quiztext oddity. The lint 'warn when a Var range is non-integer but has 0 decimal places' does not fire on the example it is meant to catch: `Var: F [0, 1]` has integer bounds. The issue #34 link is to the generic issues page and was not verified.

### t2q-10: Numeric answers: keep the text2qti grammar, document quiztext's relaxations, add `..` ranges and `±`

- **Verdict:** revise · **priority:** low · **breaking:** no
- **Problem:** `=   5`, `=   5 +- 0.1`, `=   5 +- 10%`, `=   [2, 8]`, `=   1.345 sig 4`, `=   1.35 dp 2`. This is the best-liked part of text2qti and should stay. Known text2qti pain points here (issue #51): exact floats require `+- 0`, answers below 1e-4 are refused, ranges including zero are refused, scientific notation not allowed for exact answers. quiztext already fixes these silently (the parser accepts `=   0.5`, exponents and `_` separators) but format.md only says 'exact decimals'. Minor oddities: `[2, 8]` looks like a list of two accepted answers rather than a range, and several `=` lines mean alternatives, so `= [2, 8]` vs two lines `= 2` / `= 8` are easy to confuse; `+-` is ASCII for a symbol many instructors will paste as `±`.
- **Proposal:** Keep everything. Add synonyms: `=   5 ± 0.1`, `=   2 .. 8` (or `2 to 8`) for ranges with `[2, 8]` retained. State in the docs, as a deliberate difference from text2qti, that exact decimals, zero, tiny values and `1.2e-7` are accepted, and what Canvas does with them. Add a warning when a decimal is given exact with no tolerance (floating-point exact match is almost never what the instructor wants; text2qti forces `+- 0` to make that explicit). Trade-off: more synonyms means more to document; restrict to these two.
- **Inspired by:** text2qti issue #51 https://github.com/gpoore/text2qti/issues/51 ; text2qti README numerical section https://github.com/gpoore/text2qti ; GIFT `#3.14:0.01` and `#1..5` (from memory)

Before:

````text
6.  How many cores?
=   [2, 8]
4.  AMAT in ns?
=   6 +- 0.5
````

After:

````text
6.  How many cores?
=   2 .. 8
4.  AMAT in ns?
=   6 ± 0.5
````

- **Auditor:** Keeping the numeric grammar and documenting the deliberate relaxations is right; the text2qti rules are confirmed in its README and the parser facts are confirmed (NUMBER_RE accepts decimals, exponents, `_`; `+- 0` folds to exact). Small corrections. `..` is a poor range operator in this grammar: NUMBER_RE accepts `2.` and `.8`, so `2..8` and `1...5` are visually and lexically ambiguous, and `...` is already the feedback marker. A second range spelling is also against the 'one way to write it' goal for a low-priority item. `±` is a cheap, unambiguous alias worth taking because word processors and pasted text produce it. The 'exact decimal without tolerance' warning should be scoped so integers and `sig`/`dp` answers never trigger it.
- **Revised:** Keep `=   5`, `+-`, `%`, `[min, max]`, `sig`, `dp` unchanged. Add only: `±` as an alias of `+-`; and, if a wordier range is wanted, `=   2 to 8` (spaces required) rather than `..`. Document in a 'differences from text2qti' table that exact decimals, zero, values below 1e-4 and exponent notation are accepted, and what Canvas does with them. Warning (not error) for an exact non-integer answer with no `+-`, `sig` or `dp`: 'students must type exactly 0.028695; add a tolerance or write +- 0 to confirm'. Also error on a range whose two ends are equal and on `+- x%` of zero.

Example:
4.  AMAT in ns?
=   6 ± 0.5
6.  How many cores?
=   2 to 8
- **Factual errors found:** Issue #51 (https://github.com/gpoore/text2qti/issues/51) covers the 1e-4 floor, ranges including zero and exact zero needing `+- 0`; it does not discuss scientific notation. The 'scientific notation not allowed' rule is in the text2qti README, not that issue. GIFT `#3.14:0.01` / `#1..5` is from memory, unverified.

### t2q-11: Allow Markdown headings as section dividers / question titles, and make comments one thing

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** A column-0 `# Part 1` or `## Caches` is 'unrecognized line' today, although the file is named `.md`. text2qti issue #69 asks for exactly this ('just ignore any line starting with #') so quizzes can be folded and navigated in an editor; md2qti and examark both build on headings (`## 1. Basic addition (points: 1) {type=mc}`, `# Statistics Midterm`). Meanwhile there are three comment syntaxes (`% ...`, `COMMENT`/`END_COMMENT`, `<!-- -->`), and the HTML one has a trap documented in format.md: a column-0 `<!--` is dropped, but an indented one 'is part of that text and reaches students' browsers, unseen on the page but there in its source', which is how a commented-out answer key leaks.
- **Proposal:** (1) Column-0 ATX headings are legal. Minimum: they are ignored structurally (pure organisation). Better: `# H1` may serve as the quiz title when front matter has none, and a `##` heading immediately before a question sets that question's title (replacing `Title:`), giving outline/folding in every editor. Decide one rule and document it; the conservative choice is 'headings are organisational only, plus warn if both heading and Title: are present'. (2) Make `<!-- -->` the single documented comment form (it is the only one Markdown tooling understands), keep `%` and `COMMENT` as text2qti aliases, and strip HTML comments inside question text too by default (or at least warn loudly with the line number), since leaking is the dangerous default. Trade-off: stripping in-text comments diverges from raw-HTML passthrough and from the Go reference's bytes; an opt-out key can preserve them.
- **Inspired by:** text2qti issue #69 https://github.com/gpoore/text2qti/issues/69 ; md2qti https://github.com/tpavlic/md2qti ; examark https://github.com/data-wise/examark

Before:

````text
<!-- Part 1. Flow analysis -->
Title: Predictors
1.  Which predictor had the fewest mispredictions?
    <!-- answer is TAGE: this reaches the student's page source -->
````

After:

````text
# Part 1. Flow analysis

## Predictors
1.  Which predictor had the fewest mispredictions?
    <!-- answer is TAGE: stripped before export -->
````

- **Auditor:** Allowing column-0 ATX headings is well supported (issue #69 verified, open, no maintainer reply: https://github.com/gpoore/text2qti/issues/69) and is unambiguous: ATX needs `#` + space, column-0 `#` matches no current pattern, and indented headings inside question text are untouched. But 'a `##` immediately before a question sets its title' is a new position-dependent meaning of the kind this cleanup is trying to remove (what if `Points:`, a blank line, a settings block or an `Include:` sits between? does `#` set the quiz title only when front matter has none?), and it creates a third way to title a question. The comment half conflates two things: which comment form to document, and the leak. The leak fix as written ('strip HTML comments inside question text') is dangerous if done on lines: it would eat `<!-- -->` inside fenced code or code spans in a question about HTML.
- **Revised:** (1) Headings: a column-0 ATX heading (`# ` to `###### `) is legal and purely organisational in 2.0: it ends the current question, is not exported, and carries no title semantics. Reserve the right to give headings meaning later (sections / groups / stimulus titles) and say so. `Title:` stays the one way to title a question. Setext headings are not recognised (they would resurrect the `---` problem). (2) Comments: document `<!-- -->` as the primary form and `%` as the short text2qti form; `COMMENT`/`END_COMMENT` remains an alias. (3) Leak: by default remove HTML comments from rendered question, choice and feedback text at the Markdown AST level (comrak HTML inline/block nodes that are comments), never inside code spans or code blocks, and emit a note with the line number; front matter key `keep_html_comments: true` restores passthrough. Because this changes output bytes relative to the Go reference, it must be listed in docs/differences.md and the comparison fixture updated.

Example:
# Part 1. Flow analysis

Title: Predictors
1.  Which predictor had the fewest mispredictions?
    <!-- answer is TAGE: removed before export -->
- **Factual errors found:** None on the cited sources. Note the researcher marks this 'breaking: true' but only the comment-stripping default is breaking; headings are purely additive. The documented leak (indented `<!--` reaches students) is accurately quoted from docs/format.md and confirmed by the comments fixture.

### t2q-12: Keep the indentation rule but make its failures self-explaining (and relax it where unambiguous)

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** The rule 'every marker starts at column 0; continuation text is indented to where the text started' is inherited from text2qti and is its most-reported confusion: issue #70 ('The reason for the indentation requirement', user could not get an LLM to follow it), #62 (fenced code block indented 'at least' vs exactly; over-indented fence became an indented code block), #68 (tab-indented list in the description failed), #61 (image at column 0). The maintainer's justification is sound: without it `1.` inside a question is ambiguous with a new question. In quiztext the failure mode is the generic `unrecognized line "..."`, or worse, silent mis-parse: an under-indented continuation that happens to start with `-`, `+`, `*`, `!`, `=`, `1.` or `a)` becomes feedback/an answer/a new question. Tabs count as 4 columns, which mismatches `1.` + tab in editors with 8-wide tabs.
- **Proposal:** Keep the rule (it is what makes the format line-parsable and it is familiar), but: (1) targeted diagnostics: when an unrecognized line follows a multi-paragraph element, say 'this line is not indented under question 3 (line 41); indent it 4 spaces to make it part of the question'; when column-0 `![` appears, say 'indent images under the question'; when a column-0 ``` fence other than item/settings appears, keep the existing helpful message. (2) Lazy continuation for the safe case: a non-blank line directly following a question/choice line (no blank line between) that matches no marker pattern is accepted as continuation with a warning, like Markdown's lazy paragraph continuation. (3) Lint for numbered/bulleted lists inside question text that are under-indented. (4) Recommend spaces and warn on mixed tabs. (5) Ship `quizmd fmt` to normalise indentation. Trade-off: lazy continuation makes the grammar slightly less strict and diverges from text2qti (which errors); limit it to no-blank-line continuation and always warn.
- **Inspired by:** text2qti issues #70 https://github.com/gpoore/text2qti/issues/70 , #62 https://github.com/gpoore/text2qti/issues/62 , #68 https://github.com/gpoore/text2qti/issues/68 , #61 https://github.com/gpoore/text2qti/issues/61 ; md2qti's line-numbered validation https://github.com/tpavlic/md2qti

Before:

````text
9.  Explain execute-in-execute.
Use complete sentences.      <- error: unrecognized line
____
````

After:

````text
9.  Explain execute-in-execute.
Use complete sentences.      <- accepted, warning: indent 4 spaces to continue question 9
____
````

- **Auditor:** Keeping the rule and investing in diagnostics, lint and a formatter is right, and the cited motivation checks out (#70 and #61 verified; #62 and #68 were not checked). Point (2), lazy continuation, should be rejected. The parser's only defence against a mistyped marker is that an unmatched column-0 line is an error. With lazy continuation every near-miss marker directly under a question becomes question text with a mere warning: `a)L1` or `*a)L1` (no space), `a.) L1`, `A. L1`, `Shuffle answer: true`, `Point: 2`, `[X] L1`, `Feedback : ...`. The quiz then compiles with the answer key printed inside the question stem, and warnings are routinely ignored in batch builds. It also would not help LLM output much, since unindented continuation lines usually follow a blank line. A hard error with a precise fix-it plus `fmt --fix` gives the same convenience without the failure mode.
- **Revised:** Keep the rule strictly. (1) Replace the generic `unrecognized line` with classified errors, each carrying a fix: 'line 41 is not indented, so it is not part of question 3 (line 38); indent it 4 spaces' (computed from the open element's text column); 'a) needs a space before the choice text'; 'unknown keyword "Point:"; did you mean Points:?' (edit distance against the keyword table); 'indent images under the question' for column-0 `![`. (2) `quizmd fmt` / `quizmd check --fix` re-indents under-indented continuation lines when and only when the line matches no marker and no near-miss marker; this is the opt-in equivalent of lazy continuation. (3) Lint: a question-text or choice paragraph that follows a blank line at a smaller indent; a list inside question text indented less than the text column; mixed tabs and spaces within one element. (4) Recommend spaces; keep tab = 4 columns for text2qti compatibility and say so. (5) Warn when a column-0 marker line appears directly after an indented paragraph with no blank line and its text looks like prose continuing a sentence (starts lower-case), since that is the silent `-`/`+`/`1.` case.

Example:
9.  Explain execute-in-execute.
Use complete sentences.
-> error: line 2 is not indented, so it is not part of question 9; indent it 4 spaces (quizmd fmt can do this)
- **Factual errors found:** 'Tabs count as 4 columns' is not a quiztext quirk: it is text2qti's documented rule (README: tabs expand to 4 spaces before indentation is compared), so it is compatible behaviour. The claim that under-indented lines starting with a marker silently mis-parse is correct.

### t2q-13: Points: allow zero, and put points where people look for them

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** `Points: 0.5` must be a separate line above the question, and parse.rs rejects zero ('points must be a positive number'). text2qti's stricter integer/half-integer check is its longest-running open complaint (issue #32, open since 2020): users want arbitrary values (1.6, 1.3333) and, repeatedly, zero-point questions (honor-code acknowledgements, optional uploads, practice quizzes); one user maintains a local patch changing `<= 0` to `< 0`. quiztext already accepts any positive real but still blocks 0. Separately, the front matter has `points_possible` with no documented relationship to the sum of question points.
- **Proposal:** Accept `0` (reject only negatives). Optionally allow an inline form on the question line in addition to `Points:`/settings, e.g. `1.  (2 pts) Which level...` or trailing `[2 pts]` as examark does; if added, pick exactly one inline form. Add `default_points` to front matter. Emit a warning when `points_possible` in front matter differs from the sum of question points. Trade-off: an inline points form is a third spelling; I would only add it if user testing shows `Points:` lines are missed. Zero points is a pure win.
- **Inspired by:** text2qti issue #32 https://github.com/gpoore/text2qti/issues/32 ; examark `[2pts]` and defaultPoints https://github.com/data-wise/examark

Before:

````text
Points: 0
1.  I have read the honor code.     <- error: points must be a positive number
````

After:

````text
Points: 0
1.  I have read the honor code.
*a) Yes
b)  No
````

- **Auditor:** Zero points is well supported (issue #32 verified open since Sep 2020, with the `<= 0` to `< 0` local patch: https://github.com/gpoore/text2qti/issues/32) and the parser fact is right (`Some(p) if p > 0.0`). Two details need fixing. The inline `(2 pts)` / `[2 pts]` form should be dropped, not left as an option: a leading parenthesis or trailing bracket in question text is ordinary content ('(a) and (b) ...', 'see [2]'), `[2 pts]` sits next to `[x]`/`[*]`/`[[blank]]` bracket syntax, and it would be a third spelling. And accepting 0 is not a pure parser change: the builders must be checked for places that assume positive points (answer_points defaulting the correct choice to the question's points, partial-credit scaling, per-blank or per-pair division) and Canvas New Quizzes import of a 0-point item should be tried once.
- **Revised:** Accept `Points: 0` (reject negatives and non-numbers), after auditing compile.rs for divisions/assumptions on positive points and with a test per question type. Add front matter `default_points` (default 1). When front matter `points_possible` differs from the sum of question points, warn with both numbers (it is legitimately different when the quiz is rescaled). No inline points form. Optional nicety within the existing line: accept `Points: 2 pts`/`2 points` is NOT recommended; keep the value a bare number.

Example:
Points: 0
1.  I have read the honor code.
*a) Yes
b)  No
- **Factual errors found:** 'the front matter has points_possible with no documented relationship to the sum' is right, and stronger than stated: compile.rs silently replaces the computed sum with the front matter value, no warning. examark's `[2pts]` tag is real, but its `defaultPoints` lives in .examarkrc.json (and `default-points` in Quarto YAML), not in Markdown front matter.

### t2q-14: Question groups / pools and text regions: stop erroring on core text2qti features, give them an honest mapping

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** `GROUP` / `END_GROUP` / `pick:` / `points per question:` are recognised only to fail: 'question groups become item banks in New Quizzes, which the API cannot create; add the bank in Canvas'. `Text:` / `Text title:` fail unless preceded by `Id: 1502689` ('a text region becomes a New Quizzes stimulus, which the API cannot create'). Both error messages talk about 'the API', but this tool (quiztext) is a QTI exporter, not the canvas-sync API client it was ported from; QTI 1.2 has `<selection_ordering>` sections and QTI 2.1 has `selection`/`ordering` on `assessmentSection`, and Classic Quizzes imports groups from text2qti output today. Random-pick groups are heavily used in text2qti (issues #44 'Group questions pick number', #66 'Maximum group size?', #40 'Create objectbank instead of assessment'), so any text2qti user's real exam will fail to compile. `Id:` as a raw Canvas item number in a portable quiz file is also the least portable line in the format. Text regions not appearing in New Quizzes is a known Canvas behaviour (text2qti issue #72).
- **Proposal:** Support `GROUP`/`END_GROUP` with `pick:` and `points per question:` in the parse and model, export as a QTI section with selection, and downgrade the Canvas-New-Quizzes limitation to a typed warning (new diagnostic code, consistent with the README's 'what a version cannot hold is a warning, never an error' principle; `--strict` restores failure). Do the same for `Text:` without `Id:` (export `text_only_question`; warn that New Quizzes may drop it). Consider a friendlier spelling alongside: `Pick 2 of:` ... `End`. Move `Id:` out of the prose syntax into the settings block (`canvas_id:`) or a sidecar lock file so the quiz stays LMS-neutral. This needs an empirical check of what Canvas 'import as New Quizzes' does with a selection section (community reports say a group lands in Item Banks; unverified).
- **Inspired by:** text2qti README groups https://github.com/gpoore/text2qti ; issues #40, #44, #66, #72 https://github.com/gpoore/text2qti/issues/72 ; Canvas community threads on New Quizzes QTI import https://community.canvaslms.com/t5/Canvas-Question-Forum/QTI-files-are-not-importing-into-New-Quizzes/m-p/497592

Before:

````text
GROUP
pick: 1
points per question: 2
1.  Variant A ...
2.  Variant B ...
END_GROUP
-> error: question groups become item banks in New Quizzes, which the API cannot create
````

After:

````text
GROUP
pick: 1
points per question: 2
1.  Variant A ...
2.  Variant B ...
END_GROUP
-> exported as a QTI selection section; warning[GroupMayBecomeBank] for Canvas New Quizzes
````

- **Auditor:** The observation is right: GROUP/pick lines exist only to raise an API-flavoured error, and the stimulus error mentions 'the API' in a tool that is a QTI compiler (both verified in parse.rs). Supporting groups is valuable for text2qti migrants. But the proposal understates the work and misapplies a principle. The intermediate model is 'the quiz as Canvas's New Quizzes API describes it' (README), which has no group/selection concept except bank entries, so this is a model change, not a parser tweak. The README principle 'what a version cannot hold is a warning, never an error' is about export of a valid quiz; here the QTI 1.2 writer targets the New Quizzes dialect, and nobody has verified what Canvas does with a selection section on 'import as New Quizzes'. If Canvas flattens the group, a 'pick 1 of 5, 2 points' group becomes five 2-point questions: the quiz total and what students see are silently wrong, which is worse than today's error. Also, `Pick 2 of: ... End` and SCREAMING `GROUP`/`END_GROUP` would be two block syntaxes for one thing.
- **Revised:** Phase it. 2.0: (a) parse `GROUP`/`END_GROUP`, `pick:`, `points per question:` into the model as a first-class Group (and add a lower-case friendly alias only if headings are not going to be given that role later); (b) reword both errors so they describe the format, not an API; (c) export behind an explicit target: for a Classic Quizzes QTI 1.2 flavour emit the selection section; for the New Quizzes flavour keep failing by default with a clear message, and offer `--groups flatten|omit` so the author chooses; never silently emit something whose import behaviour is unknown. (d) `Text:` without `Id:` exports as `text_only_question` with a typed warning (this is already what the writer does for stimuli per docs/format.md, so only the parse-time error needs removing). (e) Before changing defaults, run the import experiment in a Canvas test course and record the result in the docs. Keep `Id:` out of the portable syntax eventually by moving it to a Canvas-specific place (a `canvas_id` setting or sidecar), with `Id:` as a deprecated alias.

Example:
GROUP
pick: 1
points per question: 2
1.  Variant A ...
2.  Variant B ...
END_GROUP
-> classic target: QTI selection section; new-quizzes target: error unless --groups flatten|omit is given
- **Factual errors found:** Issue #72 (https://github.com/gpoore/text2qti/issues/72) is only about `Text:` not appearing in New Quizzes; it says nothing about groups importing, so 'Classic Quizzes imports groups from text2qti output today' is plausible but not supported by the cited source. The 'community reports say a group lands in Item Banks' claim is, as the researcher admits, unverified. Issues #40, #44, #66 were not checked.

### t2q-15: Ship a text2qti compatibility contract: `--compat text2qti` (or auto-detect), a `migrate` command, and a documented list of differences

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** docs/format.md says 'Line rules are text2qti's' but the tool differs in ways a text2qti user discovers only by failure: executable code blocks and GROUP are errors; `Solutions` options (`feedback is solution`, `solutions sample groups`, ...) are unrecognized lines; Markdown is GFM via comrak rather than Python-Markdown (no `def_list`, footnotes, `md_in_html`, Pandoc image attributes `{width=10em}` requested in issue #41, no siunitx `\SI{}`/`\num{}`); `!` solutions are exported as grader notes rather than withheld; numeric rules are looser; local images are not packaged ('nothing is packaged into the zip') whereas text2qti bundles them and users ask for even more (issues #45, #55 base64). docs/differences.md compares only against the Go reference, not against text2qti.
- **Proposal:** For 2.0: (1) a `docs/text2qti.md` table of every text2qti construct with 'same / different / unsupported' and the reason; (2) `quizmd migrate old.txt` that rewrites text2qti and quizmd 1.x files to canonical 2.0 syntax (this is the migration path that licenses the breaking items above), preserving comments; (3) a version marker in front matter (`quizmd: 2`) so the parser can choose legacy vs 2.0 rules deterministically and files without front matter are treated as text2qti dialect; (4) accept-and-warn for the text2qti option lines that have no meaning here instead of 'unrecognized line'; (5) bundle local images into the QTI zip (or offer `--embed-images`), since a quiz that silently references files Canvas does not have is the classic silent import failure. Trade-off: a dialect switch is extra parser surface, but it is what lets 2.0 clean up without stranding existing files.
- **Inspired by:** text2qti README https://github.com/gpoore/text2qti ; md2qti's two-way converters md2t2qti.py / t2qti2md.py https://github.com/tpavlic/md2qti ; text2qti issues #41, #45, #55, #64/#67 (QTI to markdown) https://github.com/gpoore/text2qti/issues?q=is%3Aissue+is%3Aclosed

Before:

````text
error: quiz.txt: line 3: unrecognized line "feedback is solution: true"
````

After:

````text
---
quizmd: 2
title: Caches
---
# (file produced by: quizmd migrate quiz.txt)
````

- **Auditor:** A differences table, a `migrate` command and accept-and-warn for inert text2qti option lines are exactly the migration path the owner asked for, and the factual list of differences is mostly confirmed (`feedback is solution`, `solutions sample groups` etc. are text2qti options per its README and are unrecognized lines here; comrak GFM vs Python-Markdown with def_list/footnotes/md_in_html; docs/differences.md compares only with the Go reference; 'nothing is packaged into the zip' is quoted from docs/format.md). The dialect switch is the wrong mechanism. Front matter is optional (half the fixtures use `Quiz title:` with none) and `.question.md` files are forbidden from having front matter, so 'files without front matter are the text2qti dialect' would make every question file and every front-matter-less quiz permanently legacy, and a quiz could include question files of a different dialect than itself. Two parsers selected by a magic key is also the most expensive thing on the list. Item (5), packaging images, is a feature, not syntax, and should not ride in on this.
- **Revised:** One parser, one superset grammar, no dialect modes. Every 1.x and text2qti spelling that 2.0 retires stays parseable and emits a coded deprecation warning (`--deny-deprecated` for CI; removed in 3.0). Deliver: (1) `docs/text2qti.md`: a table of every text2qti construct marked same / different / unsupported, with reasons; (2) `quizmd migrate FILE...` that rewrites text2qti and 1.x files (quizzes and question files) to canonical 2.0 text, preserving comments and blank lines, built on the same lossless line scanner as `quizmd fmt`; (3) an optional front matter key such as `quizmd: 2` used only as a minimum-version assertion ('this file needs quizmd >= 2'), never to select grammar; (4) text2qti option lines with no meaning here (`feedback is solution:`, `solutions sample groups:`, `solutions randomize groups:`, `solutions pick:`) are accepted with a warning instead of 'unrecognized line'; executable code blocks stay an error with a pointer to the docs. (5) Track image packaging as a separate feature. Also decide and write down what 2.0 means for the 'same bytes as canvas-sync' guarantee, since any new syntax has no Go counterpart.

Example:
$ quizmd migrate quiz.txt
quiz.txt: line 3: warning[legacy-option]: 'feedback is solution' has no effect in quizmd
wrote quiz.quiz.md
- **Factual errors found:** Unverified: that text2qti bundles local images into the zip (its README only says local images must exist; bundling is from memory), and issue numbers #41, #45, #55, #64, #67 were not checked. `!` solutions are exported only as essay grader notes; on other types they are dropped, so 'exported rather than withheld' is true for essays only.

**Missed, per the auditor:**

- Silent overwrites and silent precedence are the most dangerous current behaviour and no suggestion targets them directly: a second `+`, `-`, `...` or `!` line replaces the first without a word (parse.rs apply() plain assignment), a second `Title:`/`Points:`/`Id:` before a question likewise, front matter `title`/`instructions` silently beat `Quiz title:`/`Quiz description:`, option lines silently overwrite `quiz_settings` keys, and front matter `points_possible` silently overrides the computed total. 2.0 should make every duplicate or conflicting definition an error (or at least a warning) naming both lines.
- `quiz_settings:` in front matter is a raw Canvas New Quizzes API map (`one_at_a_time_type: question`, `allow_backtracking`, `result_view_settings.display_item_correct_answer`) and is unvalidated passthrough. It is the least instructor-readable thing in the format and needs friendly, validated keys (time limit, attempts, shuffle, show answers) with the raw map kept as a namespaced escape hatch. Related: `outcomes` accepts a string, a bracketed string or a list; pick one.
- Keyword matching is inconsistent: only the first letter is case-tolerant (`[Tt]itle:`, `[Qq]uiz [Tt]itle:` but `[Qq]uiz description:` with a fixed-case second word), `GROUP`/`COMMENT` must be upper case, blank modifiers (`select:`, `contains:`) and `sig`/`dp` are lower-case only. Specify one rule for 2.0 (keywords case-insensitive, exactly one space-insensitive spelling) and add did-you-mean errors for near-miss keywords.
- The decided `---toml` rule needs a matching rule for the other two embedded-data places, or the format ends up with TOML front matter but YAML-only settings and ```` ```item ```` blocks. Specify the info-string convention once (e.g. ```` ```item toml ````, ```` ```settings toml ````), and specify how an unknown fence language is reported. Also specify front matter details gray-matter leaves open: BOM, trailing spaces on the fence, an empty block, `---yaml` explicit form, and whether `.question.md` files may carry front matter in 2.0 (today a first-line `---` there means question settings, which the fence naming makes even more confusing).
- Choice letters are decorative everywhere except `answer_points`, which maps letters to positions (`choice_index`) while the parser never checks that choices are lettered a, b, c in order. `a) a) a)` or `a) c) b)` parses, and `answer_points: {c: 0.5}` then credits the third choice, not the one labelled c. Either validate lettering when answer_points is used, or replace letter-keyed YAML with per-choice credit written on the choice itself (for example a `Credit: 50%` line after the choice, in the same family as `Feedback:`), which would also remove the main reason a YAML settings block is needed.
- The spacing rules around markers are an unlisted source of 'unrecognized line': `a)L1`, `1.Question`, `=5`, `Points:2` all fail because every pattern requires trailing whitespace, and `[ ]`/`[]` are both accepted while `[*]` has no spaced variant. Specify the whitespace rule and give each failure its own message.
- True/false is detected from choice text being exactly True/False in English (is_true_false), which silently changes the exported question type and makes `shuffle`/`answer_points` an error on such questions. Non-English courses (Vrai/Faux) and 'True, because...' choices fall on the other side. Document it and consider an explicit opt-in/out.
- Blanks are detected anywhere in question text outside code and math, so prose containing literal double brackets in a CS quiz (bash `[[ -f x ]]`, C++ `[[nodiscard]]`, nested lists `[[1, 2], [3, 4]]`, wiki links) silently turns a question into fill-in-the-blank or raises 'a choice question cannot also have [[blanks]]'. The spec needs a documented escape and a targeted error message; this matters for the owner's compilers course.
- Text regions have no way to attach questions to them. A New Quizzes stimulus exists to have questions beneath it, but `Text:` is a free-standing item that needs a hand-entered Canvas `Id:`. If headings become legal (t2q-11), a passage-with-questions section is the natural design and should be reserved now.
- A written grammar and conformance suite: the line patterns, their order (order is semantically significant in PATTERNS, e.g. mctf_correct before shortans, upload before upload_types), continuation rules and per-type validity should be published as a spec with numbered examples (CommonMark style) so `migrate`, `fmt`, editor grammars and third-party implementations agree. Include stable diagnostic codes for parse errors, not only for export warnings.
- `fmt`/`migrate` need a lossless representation. The current parser discards comments, blank lines, question numbers and marker spacing, so neither tool can be built on it without first adding a concrete-syntax layer; this is a prerequisite hidden inside several accepted suggestions and should be scheduled first.
- Relationship to the Go reference: the README promises the same bytes as canvas-sync and the tests are ported case for case. Every 2.0 syntax addition has no Go counterpart. The project needs an explicit decision (parity only for 1.x syntax via the structured model; or canvas-sync adopts quizmd as its parser; or parity is dropped), otherwise the comparison script blocks the cleanup.
- Naming consistency for 2.0: the binary and crates are `quiztext`, the release is `quizmd`, error messages still speak as canvas-sync, and files are `.quiz.md` / `.question.md` / `.quiz.yml`. Decide the command name, whether old extensions and `.txt` text2qti files are accepted, and whether `.question.md` remains a separate grammar entry point.
- Formula and numeric display details that affect students are unspecified: how many digits generated solutions show, whether tolerance applies to the rounded or unrounded value, and that `log` is base 10 while `ln` is natural (a classic trap). Also variables in New Quizzes reportedly cannot contain digits (community report, unverified); if true the parser should reject `Var: x1` early.

## Moodle and other LMS text formats


### moodle-01-feedback-keywords: Name the feedback lines, and stop deciding general vs per-choice feedback by position

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Feedback uses three punctuation markers: `...  Think about latency.` (general, or the previous choice's), `+   Well done.` (correct), `-   Look again.` (incorrect). In parse.rs the `...` line attaches to the last choice if one has been seen, otherwise to the question, so general feedback written after the last choice silently becomes that choice's feedback. `-` also reads like a Markdown bullet or a negative number. GIFT separates the two cases explicitly (`#` per answer, `####` general), and Respondus uses `@ ` after the question for general and after a choice for per-choice feedback.
- **Proposal:** Accept keyword lines `Feedback:`, `If correct:`, `If incorrect:` at column 0 for question-level feedback wherever they appear in the question, and an indented `Feedback:` (or `>` line) under a choice for that choice. Keep `...`, `+`, `-` as text2qti-compatible aliases in a compatibility mode and have a `quizmd fmt`/migrate command rewrite them. Avoid GIFT's `#`/`####`, which collide with Markdown headings. Trade-off: slightly more typing; the column-0 `Feedback:` after a choice changes meaning relative to `...`, so the migration tool must rewrite positionally.
- **Inspired by:** GIFT `#` and `####` (https://docs.moodle.org/en/GIFT_format); Respondus `@ ` feedback lines (https://teaching.charlotte.edu/academic-technologies/respondus/how-to/standard-format-0); parse.rs lines 483-490

Before:

````text
1.  Which level is closest to the core?
...  Think about latency.
*a) L1
...  Right, L1 is per core.
b)  DRAM
+   Well done.
-   Look again.
````

After:

````text
1.  Which level is closest to the core?
*a) L1
    Feedback: Right, L1 is per core.
b)  DRAM
Feedback: Think about latency.
If correct: Well done.
If incorrect: Look again.
````

- **Auditor:** The diagnosis is correct. parse.rs `"feedback"` attaches to `self.last` if any choice has been seen, so a `...` after the last choice silently becomes that choice's feedback. The GIFT (`#`, `####`) and Respondus (`@` before the choices = general, after a choice = that choice) claims match the fetched docs. Column-0 `Feedback:`, `If correct:` and `If incorrect:` are additive, because any unknown column-0 line is an error today. Two details are wrong. (1) The `>` alternative collides with Markdown: an indented `>` under a choice is a blockquote inside that choice's text, since `gather` swallows every line indented to the text column. (2) Indented `Feedback:` breaks the invariant that structure is only recognised at column 0, which moodle-12 relies on. `gather` would take the line as choice text, so the rule has to be specified exactly. Also, `breaking: true` is only true if the aliases are dropped by default.
- **Revised:** Column 0: `Feedback:` is always question-level, wherever it appears. `If correct:` and `If incorrect:` replace `+` and `-`. Per-choice feedback is a `Feedback:` line indented to the choice's text column, and it must be the last block of that choice. It is recognised only outside fenced code, and only when the line begins with that exact keyword. A literal is written `\Feedback:`. Drop the `>` form. Keep `...`, `+`, `-` readable in 2.0 with a deprecation warning, and have `quizmd fmt` rewrite them positionally. Add a lint for a `...` that follows the last choice with a blank line between, which is the likely-misattached case.

Example:
1.  Which level is closest to the core?
*a) L1
    Feedback: Right, L1 is per core.
b)  DRAM
Feedback: Think about latency.
If correct: Well done.
If incorrect: Look again.
- **Factual errors found:** None found. The parse.rs line reference is approximate (the feedback arm is near line 505), but the behaviour is as described.

### moodle-02-inline-partial-credit: Put partial credit on the choice itself instead of a YAML map keyed by letter

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** Partial credit for multiple choice lives in a separate YAML block that refers to choices by letter: `---\nanswer_points: {b: 1, c: 0.5}\n---\nPoints: 2`. Reordering or inserting a choice silently moves the credit, the values are absolute points that must be kept in step with `Points:`, and the reader has to cross-reference two places. GIFT writes the weight next to the answer (`~%50%half credit answer`); Cloze does the same (`%50%Marseille`); D2L's CSV puts a percent in each Option row (from memory).
- **Proposal:** Allow a percent weight in the choice marker, scale-invariant with respect to `Points:`. Suggested form: `b 50%)` or a trailing `{50%}` attribute; pick one and reject the other. `*a)` stays shorthand for 100%. Keep `answer_points` as a deprecated alias for one release. For multiple answers, the same marker could later carry negative weights (GIFT `~%-50%`), but Canvas New Quizzes cannot hold per-answer weights there, so that should be a diagnostic, not silent. Avoid GIFT's `%50%` double-percent spelling and its requirement that weights match a fixed grade list.
- **Inspired by:** GIFT percentage weights, Cloze `%N%` (https://docs.moodle.org/en/GIFT_format, https://docs.moodle.org/en/Embedded_Answers_(Cloze)_question_type); tests/fixtures/scored.quiz.md

Before:

````text
---
answer_points: {b: 1, c: 0.5}
---
Points: 2
1.  Which level is closest to the core?
*a) L1
b)  L2
c)  L3
````

After:

````text
Points: 2
1.  Which level is closest to the core?
*a) L1
b)  L2 {50%}
c)  L3 {25%}
````

- **Auditor:** The problem is real. docs/format.md defines `answer_points` as absolute points keyed by letter, and scored.quiz.md shows the stacked fences. GIFT `~%50%` is verified. The proposal leaves the syntax open ("`b 50%)` or `{50%}`; pick one"), and a spec needs one. `b 50%)` changes the marker regex and reads badly. Three details are missing. (1) Where the attribute sits on a multi-paragraph choice. (2) Fixture question 3 uses `answer_points: {a: 1.5}` on a 2-point question, so the correct choice can be worth less than 100% and `*a) Right {75%}` must be legal. (3) Canvas stores points, so the percent-to-points rounding must be defined. A literal trailing `{50%}` in choice text needs an escape.
- **Revised:** Use only a trailing `{N%}` at the end of the marker's first line. It is allowed on `a)` and `*a)` lines: `*a)` defaults to 100%, an unmarked choice to 0%, and either may be overridden. N is 0 to 100, and decimals are allowed. Points are `Points * N / 100`, emitted unrounded. `\{50%}` is a literal. Negative weights and weights on `[*]` lines are a parse error in 2.0, not a diagnostic, until a writer can hold them. `answer_points` is still read for one release with a warning, and `fmt` converts it.

Example:
Points: 2
1.  Which level is closest to the core?
*a) L1
b)  L2 {50%}
c)  L3 {25%}
- **Factual errors found:** "GIFT's requirement that weights match a fixed grade list" is overstated. Per the GIFT docs, off-list weights are handled by the import page's Match Grades setting (error, or round to nearest). The D2L claim is from memory and unverified.

### moodle-03-choice-and-question-markers: Accept the marker spellings instructors already use (`A.`, `a.`, `1)`), and move ordering off `1)`

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Questions must be `1.` and choices `a)`; `1)` means an ordering choice. So `1.` vs `1)` is a one-character difference between 'new question' and 'ordering item', and a file pasted from Aiken (`A. First option`) or Respondus (`a. Albert Einstein`, `3) Who determined...`) fails with 'matches no marker' or, worse, parses `3)` as an ordering choice with a confusing 'number ordering choices 1), 2)...' error.
- **Proposal:** Accept `a)`, `a.`, `A)`, `A.` for choices and both `1.` and `1)` for questions, as Respondus does. Give ordering its own keyword list, symmetric with `Match:`: `Order:` lines in the correct order (Blackboard's ORD and D2L's O rows work the same way: list in correct order, the tool shuffles). Trade-off: `1)` ordering files break and need migration; `a.` at column 0 could in theory collide with question text continuation, but continuation lines are indented so it does not.
- **Inspired by:** Aiken (https://docs.moodle.org/en/Aiken_format); Respondus standard format (https://teaching.charlotte.edu/academic-technologies/respondus/how-to/standard-format-0); Blackboard ORD rows (https://help.blackboard.com/Learn/Instructor/Original/Tests_Pools_Surveys/Reuse_Questions/Upload_Questions)

Before:

````text
3.  Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
1)  L1
2)  L2
3)  DRAM
````

After:

````text
3.  Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
Order: L1
Order: L2
Order: DRAM
````

- **Auditor:** Moving ordering off `1)` is right: `\d+\.` and `\d+\)` differ by one character, and the parser's order arm gives the confusing error described. The Respondus claim is verified ("a period or a parentheses" for both numbers and letters). Accepting `1)` as a question in 2.0 is the wrong half. It reassigns an existing marker to a different meaning in the same release, so an old ordering file changes meaning instead of getting a targeted error. Permanent dual spellings also contradict the proposal's own non-goal list (one way to write things), and the importers in moodle-13 already cover pasted Aiken and Respondus text. Repeating `Order:` per item reads oddly, and ordering items are currently multi-paragraph Markdown, which single-line keyword values would lose.
- **Revised:** 1. Ordering becomes an `Order:` header with items on indented lines below it, the same shape as `Category:`. `1)` lines are still read for one release with a deprecation warning, and `fmt` rewrites them.
2. Questions stay `1.` only. `1)` is never a question; once ordering has moved, it is an error with a hint: "questions are written `1.`; ordering items go under `Order:`".
3. `a.`, `A.` and `A)` may be accepted as input aliases for `a)`, but `fmt` normalises them to `a)` and the spec documents only `a)`. If the owner wants a strict grammar instead, emit the error hint "choices are written `a)`" and leave leniency to `quizmd import`.

Example:
3.  Order from fastest to slowest.
Top label: Fastest
Bottom label: Slowest
Order:
    L1
    L2
    DRAM
- **Factual errors found:** None found. Blackboard ORD and D2L O rows being "in correct order" are from memory on my side too.

### moodle-04-short-answer-marker: Replace the `*   answer` short-answer marker with a named line and share the blank modifiers

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Short answer is `*   The gem5 community` / `*   gem5 community`. A bare `*` at column 0 looks exactly like a Markdown bullet (and editors will auto-format it as one), it is one character away from `*a)`, and it cannot use the matching modes that `[[...]]` blanks have (`~2:`, `contains:`, `regex:`). The same concept therefore has two unrelated syntaxes.
- **Proposal:** Use `Answer:` lines, one per accepted answer, taking the same optional modifiers as blanks. Internally a short-answer question is then just a one-blank fill question, which is what the QTI writers already emit. GIFT does this with repeated `=answer` inside one brace; Blackboard FIB lists answers in columns. Keep `*` as a compatibility alias. Note the name clash with the existing formula line `Answers: 5 +- 1%` (see moodle-09) which should be renamed at the same time.
- **Inspired by:** GIFT short answer `{=a =b}` (https://docs.moodle.org/en/GIFT_format); Blackboard FIB (https://help.blackboard.com/Learn/Instructor/Original/Tests_Pools_Surveys/Reuse_Questions/Upload_Questions)

Before:

````text
8.  Who maintains gem5?
*   The gem5 community
*   gem5 community
````

After:

````text
8.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community
Answer: contains: gem5
````

- **Auditor:** The goal is sound: one concept, one syntax, sharing the blank modes. compile.rs already treats `Short | Fill` together. Three problems. (1) `Answer:` invites `Answer: 42` on a numeric question, which would silently become a text match that rejects `42.0`; the proposal has no guard. (2) `Answer: contains: gem5` has a double colon and no way to write a literal answer that starts with `contains:`. (3) moodle-08 reuses `Answer: False` for true/false, so one keyword would mean two things. The claim that `*   x` is a Markdown bullet is true, but it is weak as a harm: previews render it as a tidy bullet list. The real costs are the near-collision with `*a)` and the missing modes.
- **Revised:** Use `Answer:` lines, one per accepted answer. An optional mode is the first word from a closed set, written exactly as in blanks after moodle-06 (`Answer: contains: gem5`, `Answer: close 2: gem5`, `Answer: regex: ...`). A literal answer that begins with a mode word is quoted: `Answer: "contains: x"`. If every `Answer:` line of a question parses as a number, emit a lint: "did you mean a numeric answer (`=   42`)?". Do not reuse `Answer:` for true/false. Rename the formula line `Answers:` in the same release (moodle-09) so the two never coexist. `*   text` is still read for one release with a warning.

Example:
8.  Who maintains gem5?
Answer: The gem5 community
Answer: contains: gem5
- **Factual errors found:** "The same concept therefore has two unrelated syntaxes" is fair. GIFT `{=a =b}` is verified. Blackboard FIB is unverified.

### moodle-05-numeric-answers: Friendlier numeric spellings, plus per-answer credit and feedback on `=` lines

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Numeric answers are `=   6 +- 0.5`, `=   0.028695 +- 10%`, `=   [2, 8]`, `=   1.345 sig 4`, `=   1.35 dp 2`. `sig`/`dp` are jargon, `+-` is ASCII-only, and several `=` lines are all worth full credit with no feedback. GIFT expresses a graded ladder readably: `=1822:0 # Correct!` then `=%50%1822:2 # Half credit for being close`; Cloze has the same (`=23.8:0.1#Exact~%50%23.8:2#Half credit`). Blackboard NUM is just answer plus optional tolerance.
- **Proposal:** (a) Accept `±` as well as `+-`, and `2..8` (GIFT's range spelling) as well as `[2, 8]`; accept `to 4 sig figs` / `to 2 decimals` alongside `sig 4` / `dp 2`. (b) Allow the choice-weight attribute from moodle-02 and indented feedback on `=` lines. Be honest in the docs: Canvas New Quizzes numeric answers cannot hold per-answer credit, so the QTI 1.2 writer must warn (a new diagnostic code) and keep only full-credit answers; QTI 2.1 and a future Moodle XML writer can hold it. Avoid GIFT's `value:tolerance` colon form, which is terse but unreadable to newcomers. Units (Moodle numerical units) are out of scope: no target here supports them well.
- **Inspired by:** GIFT numerical (`#3.14159:0.0005`, `#3.141..3.142`, multiple numeric answers with `=%50%`) (https://docs.moodle.org/en/GIFT_format); Cloze NUMERICAL (https://docs.moodle.org/en/Embedded_Answers_(Cloze)_question_type); parse.rs parse_numeric

Before:

````text
4.  When was Grant born?
=   1822

5.  Miss rate?
=   0.028695 sig 4
````

After:

````text
4.  When was Grant born?
=   1822
=   1822 ± 2 {50%}
    Feedback: Close; he was born in 1822.

5.  Miss rate?
=   0.028695 to 4 sig figs
````

- **Auditor:** Part (a) is mostly alias inflation. `[2, 8]` is ordinary interval notation and is text2qti-compatible; adding GIFT's `2..8` gives a second spelling for no gain and contradicts moodle-09, which proposes `from 0 to 1` for the same concept in `Var:`. `±` is a harmless alias, though hard to type, so `+-` must stay canonical. Part (b), per-answer credit and feedback on `=` lines, cannot be held by the primary target, as the proposal admits. It also needs first-match semantics for overlapping answers (`1822` then `1822 ± 2 {50%}`), which are not defined. Shipping syntax that the default writer drops is a trap for instructors.
- **Revised:** Accept `±` as an alias of `+-`. Keep `[min, max]` as the only range spelling and use it in `Var:` too. Replace the jargon with one word form each and keep the short ones as aliases: `=   1.345 to 4 significant figures`, `=   1.35 to 2 decimal places` (`sig 4`, `dp 2`). Defer weighted or per-answer-feedback numeric lines until a writer that can hold them exists (Moodle XML). When added, they reuse `{N%}` and indented `Feedback:`, with the rule that the first matching line wins. Units stay out of scope.
- **Factual errors found:** The GIFT numeric claims (`:tolerance`, `..`, `=%50%1822:2`) are verified. The statement that Canvas New Quizzes numeric answers hold no per-answer credit is from memory and unverified.

### moodle-06-blank-syntax: Keep `[[...]]` blanks (do not copy Cloze), but allow alternatives, weights and case in a readable way

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** Blanks are `[[64]]`, `[[~2: config.py]]`, `[[contains: hits]]`, `[[regex: p]]`, `[[select: *LRU | FIFO]]`. This is already far more readable than Cloze's `{1:SHORTANSWER:%100%Paris#Right~%50%Marseille#Half~*#Wrong}`, whose own documentation calls it hard to read and lists a set of fragile escape sequences. But `~2:` is cryptic (and `~` means 'wrong answer' to anyone from Moodle), a text blank appears to take a single accepted answer, and there is no way to say case-sensitive or to weight blanks.
- **Proposal:** Keep the `[[...]]` container. Spell the fuzzy mode as a word (`[[close: config.py]]` or `[[typos 2: config.py]]`), keeping `~N:` as an alias. Let `|` separate alternatives in text blanks the same way it separates dropdown options (`[[colour | color]]`), add `exact:` for case-sensitive matching (Cloze SAC / GIFT usecase), and document one escape rule: backslash before `|`, `*`, `]` and `:`. Do not add Cloze's per-blank integer weights or per-option feedback inside the brackets; if needed, put them in the question's settings keyed by blank order. Trade-off: `|` in an existing answer text changes meaning, so this is technically breaking for answers containing a pipe.
- **Inspired by:** Moodle Cloze as the anti-pattern (https://docs.moodle.org/en/Embedded_Answers_(Cloze)_question_type); GIFT missing-word (https://docs.moodle.org/en/GIFT_format); crates/quiztext/src/inline.rs

Before:

````text
7.  The file is [[~2: config.py]] and the policy is [[select: *LRU | FIFO]].
````

After:

````text
7.  The file is [[close: config.py]], spelled [[colour | color]],
    and the policy is [[select: *LRU | FIFO]].
````

- **Auditor:** Keeping `[[...]]` and not copying Cloze is right. `parse_blank` confirms a text blank takes a single answer and has no case option. Three faults. (1) The escape rule "backslash before `|`, `*`, `]` and `:`" would wreck `[[regex: ...]]` blanks, which are made of exactly those characters and backslashes; regex content must be exempt. (2) `exact:` for case-sensitive is misleading, because the default mode is already called Exact in the code (`BlankKind::Exact`) and in Canvas. (3) `[[close: x]]` has no distance, while today's form requires one. Also, `scan_line` ends a blank at the first `]]` and handles backslashes only outside blanks, so any escape inside a blank is new parser work, not documentation.
- **Revised:** Keep `[[...]]`. Fuzzy mode: `[[close 2: config.py]]`, distance required, `~2:` as alias. Alternatives: `[[colour | color]]` in exact, contains and close modes. Case: `[[case: McCarthy]]`, only if a target can hold it, otherwise leave it out. `[[regex: ...]]` is raw up to the closing `]]`, with no escapes and no `|` splitting. In the other modes the only escapes are `\|` and a leading `\*`. A blank whose answer contains `]]` is not expressible; say so. No per-blank weights or feedback in the brackets. Migration: `fmt` escapes `|` in existing exact, contains and close answers.

Example:
7.  The file is [[close 2: config.py]], spelled [[colour | color]], and the policy is [[select: *LRU | FIFO]].
- **Factual errors found:** The Cloze example syntax is plausible but was not fetched this session. Whether Canvas New Quizzes can express a case-sensitive exact match is unverified; check before adding the mode.

### moodle-07-matching-categorization: Keep `Match: a -> b` (it is GIFT's best idea) and make matching, categorization and ordering one consistent family

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Matching is `Match: L1 -> 1 ns` with `Distractor: 1 s`; categorization is `Category: Hardware` with items on indented lines and `Distractor: Coffee`; ordering is `1)` lines. Three list-like question types use three different shapes (keyword per line, keyword plus indented block, numbered marker). The docs also say matching and categorization text is plain text while ordering choices are Markdown, which an author cannot guess. There is no stated way to write a prompt containing ` -> `.
- **Proposal:** Keep `->` exactly as GIFT has it (`=Canada -> Ottawa`), since it is the most recognisable matching notation in any of these formats. Make the three types parallel: `Match: left -> right`, `Category: name` with either indented items or `Category: Hardware -> TLB, L1 cache` rejected in favour of one form only, and `Order: item` (moodle-03). State one rule for all three: text is plain unless the target supports rich text, and `\->` escapes the arrow. Borrow GIFT's check that warns under three pairs (Moodle refuses fewer than three) as a lint when exporting to Moodle. Avoid Moodle XML's way of expressing distractors (a subquestion with empty text), which is unreadable; `Distractor:` is better.
- **Inspired by:** GIFT matching and its three-pair minimum (https://docs.moodle.org/en/GIFT_format); Blackboard MAT/ORD rows (https://help.blackboard.com/Learn/Instructor/Original/Tests_Pools_Surveys/Reuse_Questions/Upload_Questions); Moodle XML matching subquestions (from memory)

Before:

````text
12. Classify each component.
Category: Hardware
    TLB
Category: Software
    Scheduler
Distractor: Coffee
````

After:

````text
12. Classify each component.
Category: Hardware
    TLB
    L1 cache
Category: Software
    Scheduler
Distractor: Coffee

(unchanged shape; documented escape `\->`, same plain-text rule for Match/Category/Order)
````

- **Auditor:** This is mostly "keep what exists", which is fine. GIFT `=x -> y` and the three-pair minimum are verified. The proposal sentence about `Category: Hardware -> TLB, L1 cache` is garbled; read charitably, it means the indented form only, which is right. The important miss is in parse.rs: `text.split_once("->")` splits at the first arrow with no whitespace required. In a compilers or C course, `Match: p->next -> the following node` splits in the wrong place. Requiring spaces around the separator fixes nearly every real case without an escape. The Moodle three-pair lint is premature while no Moodle writer exists.
- **Revised:** `Match: left -> right` splits at the first ` -> ` with whitespace on both sides, so `p->next` is literal. `\->` covers the rare remaining case. Ordering joins the family as an `Order:` block (see moodle-03), so Category and Order share the header-plus-indented-items shape, and Match is one line per pair. One documented rule: Match and Category text is plain; Order items are Markdown. Define behaviour for duplicate right-hand answers (merge them into one option). Record the three-pair lint as a requirement of the future Moodle writer, not as 2.0 syntax work.

Example:
Match: p->next -> the following node
Match: L1 -> 1 ns
Distractor: 1 s
- **Factual errors found:** None found. The Moodle XML empty-subquestion distractor is from memory and matches my recollection.

### moodle-08-explicit-type: Optional `Type:` line so the question type is not only inferred from punctuation

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** The type is inferred: `____` means essay, `^^^^ pdf, zip` means file upload, and a multiple choice becomes true/false only if its two choices are literally `True` and `False` (parse.rs is_true_false). An instructor cannot tell from the file what `^^^^` is, and a typo ('Ture') silently produces a different question type. Respondus declares the type up front (`Type: E`, `Type: F`, `Type: MT`), Blackboard and D2L start each record with a type code (MC, MA, TF, ESS, ORD, MAT, FIB, NUM / WR, SA, M, MC, TF, MS, O), and GIFT has explicit `{T}`, `{F}` and `{}`.
- **Proposal:** Add an optional `Type:` line with full words (`Type: essay`, `Type: file upload`, `Type: true/false`, `Type: multiple choice`). When present it is an assertion: the parser errors if the body does not match, and for essay and upload it replaces the symbol line (`Type: essay` needs no `____`; `Type: file upload pdf, zip`). Add a true/false shorthand `Answer: False` valid only under `Type: true/false`. Keep `____` and `^^^^` for text2qti compatibility. Do not use Respondus's one-letter codes or make the line mandatory; inference is the right default for MC. Trade-off: two ways to write an essay.
- **Inspired by:** Respondus `Type: E` etc. (search results from several university Respondus guides, e.g. https://its.gmu.edu/wp-content/uploads/respondus-4-standard-question-formats.pdf, details from memory); Blackboard type codes (https://help.blackboard.com/Learn/Instructor/Original/Tests_Pools_Surveys/Reuse_Questions/Upload_Questions); GIFT `{T}`/`{}`

Before:

````text
8.  Why are larger lines slower to fill?
____

9.  Upload your patch.
^^^^ pdf, zip

2.  DRAM keeps its contents without power.
a)  True
*b) False
````

After:

````text
Type: essay
8.  Why are larger lines slower to fill?

Type: file upload
9.  Upload your patch.
Accept: pdf, zip

Type: true/false
2.  DRAM keeps its contents without power.
Answer: False
````

- **Auditor:** `____` and `^^^^` are cryptic, and that part deserves fixing. A general optional `Type:` assertion is the wrong fix. Authors who omit it gain nothing, and authors who use it get two ways to write every question plus a new class of "type does not match body" errors. The true/false argument is weak: a typo such as "Ture" yields a two-choice multiple choice that students see identically. The example is also inconsistent with the proposal text: it invents an `Accept: pdf, zip` line after the question, while the text says `Type: file upload pdf, zip`. `Answer: False` collides with moodle-04's `Answer:`.
- **Revised:** No general `Type:` line. Give the two symbol-only response lines word forms in the same position, after the question: `Essay` (alias `____`) and `Upload: pdf, zip` or bare `Upload` (alias `^^^^`). Leave true/false inferred, matching case-insensitively as `is_true_false` does today. Add a lint for a two-choice question whose choices are within edit distance 1 of True/False. The explicit type is already present in the `build` output for machines.

Example:
8.  Why are larger lines slower to fill?
Essay

9.  Upload your patch.
Upload: pdf, zip
- **Factual errors found:** Respondus `Type: E`, `Type: F`, `Type: MA`, `Type: MT` are confirmed by search results from several university guides. The Blackboard and D2L type codes are from memory.

### moodle-09-formula-lines: Make formula questions read like sentences; fix the `Answers:` name and the backtick variable references

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** Formula questions are `Formula: 1 / (1 - F + F / n)`, `Var: F [0, 1] 2`, `Answers: 5 +- 1% sci`. The trailing `2` (decimal places), the bare `5` (number of generated solutions) and `sci` are positional and unexplained; `Answers:` does not contain an answer; and variables are referenced in question text as code spans (``when F=`F` and n=`n` ``), so a real code span that happens to equal a variable name is replaced (compile.rs replaces `<code>name</code>`). Moodle's calculated type and Cloze use braces (`{x}`), Canvas classic uses `[x]`.
- **Proposal:** Use labelled forms: `Var: F from 0 to 1, 2 decimals`, `Tolerance: 1%`, `Generate: 5 answers`, `Show as: scientific`. Reference variables in text with single braces `{F}` (Moodle's convention; front matter templates use `{{ .Vars.x }}` so there is no clash, but document it). Keep the current positional forms as aliases for one release. Trade-off: `{F}` in question text becomes special in formula questions only, which needs a backslash escape; the backtick form is breaking to remove.
- **Inspired by:** Moodle calculated questions and Moodle XML dataset definitions with `{x}` wildcards (from memory); parse.rs parse_var/parse_answers; compile.rs line 544

Before:

````text
10. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
Answers: 5 +- 1% sci
````

After:

````text
10. What is the speedup when F={F} and n={n}?
Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100, whole
Tolerance: 1%
Generate: 5 answers
Show as: scientific
````

- **Auditor:** The positional `Var: F [0, 1] 2` and `Answers: 5 +- 1% sci` are opaque, and `Answers:` is misnamed; `parse_var` and `parse_answers` confirm this. Three faults. (1) The backtick reference is not arbitrary. compile.rs `formula_vars` shows `` `name` `` is how Canvas New Quizzes itself writes variables, so it is what instructors see in Canvas. Replacing it with Moodle's `{F}` trades one collision (a code span equal to a variable name) for another (braces in prose and set notation), with a breaking change. (2) `from 0 to 1` introduces a third range spelling beside `[0, 1]` and the proposed `2..8`. (3) Three new one-purpose keywords (`Tolerance:`, `Generate:`, `Show as:`) for one question type is heavy.
- **Revised:** Keep backtick references and document the rule: in a formula question, a code span exactly equal to a declared variable name is that variable; write a literal with double backticks. Variables: `Var: F in [0, 1], 2 decimals` and `Var: n in [1, 100], whole`. The range spelling is the same as numeric answers, and the old positional form is an alias. Replace `Answers:` with two labelled lines: `Tolerance: 1%` (or `Tolerance: 0.01`) and `Solutions: 5` (default 10), with an optional `, scientific` on Tolerance or a `Show as: scientific` line. Do not put the tolerance on the `Formula:` line: `expr +- 1` is ambiguous with the expression grammar.

Example:
10. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F in [0, 1], 2 decimals
Var: n in [1, 100], whole
Tolerance: 1%
Solutions: 5
- **Factual errors found:** "Moodle's calculated type uses `{x}`" and "Canvas classic uses `[x]`" are from memory and match my recollection. Omitted: New Quizzes natively uses backticks, which is why the current syntax exists.

### moodle-10-question-header: One header mechanism per question: fold `Title:`, `Points:` and the `---` settings block together

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** A question can be preceded by a YAML block and by keyword lines, in that order: `---\nanswer_points: {b: 1, c: 0.5}\n---\nPoints: 2\n1.  ...`. After front matter this produces stacked fences (`---\ntitle: Scored\n---\n---\nanswer_points: ...\n---`, as in scored.quiz.md), and a `---` block on line 1 means front matter in a quiz file but question settings in a question file. Quiz-level options are also split between front matter and lines such as `Shuffle answers: true`.
- **Proposal:** Treat `Title:`/`Points:` as the model: let every simple per-question setting be a `Key: value` line before the question (`Shuffle: no`, `Scoring: all or nothing`, `Word limit: 50-200`, `Max files: 3`), which is how Respondus (`Points:`, `Title:`) and D2L rows (Title, Points, Difficulty, Hint, Feedback) read. Keep the YAML block only for nested or rare settings, and give it a distinct fence or require a blank line so it cannot be confused with front matter. Explicitly do NOT copy Respondus's sticky `Points:` (the value applies to every following question until changed): it makes questions order-dependent and breaks `Include:`. Offer a quiz-level `default_points` in front matter instead. Also avoid GIFT's `::Title::` inline prefix.
- **Inspired by:** Respondus `Title:`/`Points:` lines (https://teaching.charlotte.edu/academic-technologies/respondus/how-to/standard-format-0 and university guides found by search); D2L CSV row names (from memory); tests/fixtures/scored.quiz.md

Before:

````text
---
min_words: 50
max_words: 200
word_count: true
---
7.  Explain.
____
````

After:

````text
Word limit: 50-200
Word count: shown
7.  Explain.
____
````

- **Auditor:** The problem is real and bigger than stated. Fences stack after front matter (scored.quiz.md lines 1-6). The same `---` means front matter or question settings depending on file type (parse_with's `front` flag). A paragraph followed by `---` is a setext heading in any Markdown preview, and a lone `---` is a thematic break. Respondus's sticky `Points:` is confirmed by the university guides found in search, and avoiding it is right. Faults: the proposal invents new names (`Word limit: 50-200`, `Word count: shown`, `Scoring: all or nothing`, `Shuffle: no`) that match neither the YAML keys nor the existing boolean spelling (`Shuffle answers: true`). It also leaves the YAML block alive "with a distinct fence or a blank line", which is vague. It does not address how per-question blocks interact with the owner's `---toml` decision.
- **Revised:** One mechanical rule: every setting in the question-settings table is also a `Key: value` line before the question, with the key being the YAML key with underscores as spaces, case-insensitive: `Scoring: all-or-nothing`, `Shuffle: false`, `Min words: 50`, `Max words: 200`, `Word count: true`, `Spell check: true`, `Rich text: false`, `Max files: 3`. Booleans take true/false and yes/no everywhere, including quiz options. An unknown key is an error listing the valid ones, as today. With `answer_points` replaced by moodle-02, no nested setting remains, so the per-question `---` block is deprecated in 2.0: read with a warning, rewritten by `fmt`, then removed. That removes the stacked-fence and `---toml` questions for question blocks entirely. No sticky values. An optional front-matter `default_points` is acceptable.

Example:
Min words: 50
Max words: 200
Word count: true
7.  Explain.
Essay
- **Factual errors found:** The D2L row names are from memory and unverified. Otherwise none.

### moodle-11-sections-categories-tags: Sections, random-pick groups and tags, mapped to Moodle categories and QTI sections

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** `GROUP`/`END_GROUP`/`Pick:`/`Points per question:` are recognised only to be rejected ('Question groups (`GROUP`) ... are not supported and are errors'), and there is no way to label a part of a quiz or tag a question for a bank beyond the file path in `Include: bank/caches/amat.question.md`. GIFT's `$CATEGORY: tom/dick/harry` gives a one-line, path-like way to file every following question in a bank category; Moodle XML has a `category` pseudo-question and `<tags>` (from memory).
- **Proposal:** Use Markdown headings as sections: `# Caches` starts a section whose title is exported as a QTI section and, for Moodle targets, as a category path (`# Architecture / Caches`). Attach options as key lines under the heading: `Pick: 2`, `Points each: 1` (text2qti's group semantics with a readable frame). Add `Tags: caches, week-3` as a per-question key line carried into QTI metadata and Moodle XML tags. For `Include:`, derive a default category from the directory path, which is what the bank layout already implies. Trade-off: a line starting with `#` at column 0 is currently an error, so this is additive; but headings inside question text must stay indented. Avoid GIFT's sticky `$CATEGORY` semantics applying across includes.
- **Inspired by:** GIFT `$CATEGORY:` (https://docs.moodle.org/en/GIFT_format); text2qti GROUP; Moodle XML category/tags (from memory)

Before:

````text
GROUP
Pick: 2
Points per question: 1
1.  ...
END_GROUP
(an error today)
````

After:

````text
# Caches
Pick: 2
Points each: 1

Tags: amat, week-3
1.  What is the AMAT?
=   6 ± 0.5
````

- **Auditor:** Headings as section labels are a good, additive idea. A column-0 `#` line is an "unrecognized line" error today, it renders well in previews, and docs/format.md already shows authors faking sections with `<!-- Part 1. Flow analysis -->`. GIFT `$CATEGORY: a/b/c` is verified. The "high" priority for Pick-N is not justified. parse.rs rejects groups deliberately: "question groups become item banks in New Quizzes, which the API cannot create". Whether a QTI 1.2 import into New Quizzes preserves selection groups is unverified, and I am unsure. The proposal also does not say where a section ends, what heading levels mean, or how `Pick:` scopes. Deriving categories from include paths is hidden behaviour. `/` in a heading as a path separator will misfire on titles such as "I/O".
- **Revised:** Phase 1 (2.0): `# Title` at column 0 starts a section that runs to the next `#` heading or end of file. Only level 1 is allowed, and it is only allowed between questions. It is a label carried into the `build` output and into QTI section titles where the writer has them. `Tags: a, b` is a per-question key line carried into the model, with a diagnostic when a writer drops it. No path semantics for `/`, and no category derived from include paths; an explicit `Category path:` key under the heading can come with the Moodle writer.
Phase 2 (after verifying on a real Canvas import what New Quizzes does with QTI selection groups): `Pick: 2` and `Points each: 1` lines directly under a heading, with a new diagnostic code when the target cannot hold them. Priority: medium for phase 1, low for phase 2.

Example:
# Caches

Tags: amat, week-3
1.  What is the AMAT?
=   6 +- 0.5
- **Factual errors found:** The docs sentence is quoted slightly inaccurately but the substance is right. Moodle XML category and tags are from memory. Missing fact: the GROUP rejection is about a New Quizzes limitation, not an oversight.

### moodle-12-escaping-rules: Write down one small escaping rule, and never require escapes in ordinary prose

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** The format doc gives no escaping rules. Literal `[[` is only avoidable via a code span (the fixture says 'Ignore `[[not a blank]]`'), `$5 or $10` relies on text2qti's math heuristics, and nothing says how to put `|` or a leading `*` inside `[[select: ...]]`, or ` -> ` inside a `Match:` side. GIFT and Cloze show where this ends up without discipline: GIFT requires escaping `~ = # { } :` everywhere in text, and the Cloze docs list forbidden character sequences (`%#`, `=}`, `~#`) and call escaping tricky.
- **Proposal:** Adopt and document a minimal rule: structure is only recognised at column 0 (already true) or inside `[[...]]`/`Match:`; inside those, backslash escapes the delimiter characters (`\|`, `\*`, `\]`, `\->`), and `\[[` and `\$` produce literals in question text. Add tests for each. The explicit goal, opposite to GIFT, is that an instructor can paste a paragraph containing `=`, `~`, `#`, `{}` or `:` and nothing happens. Mostly additive; `\[[` currently passes the backslash through to Markdown, so behaviour changes slightly.
- **Inspired by:** GIFT special characters and Cloze escaping notes (https://docs.moodle.org/en/GIFT_format, https://docs.moodle.org/en/Embedded_Answers_(Cloze)_question_type); crates/quiztext/src/inline.rs

Before:

````text
Ignore `[[not a blank]]`.
Match: a -> x
````

After:

````text
Ignore \[[not a blank]].
Match: f(x) \-> y -> a function arrow
````

- **Auditor:** Writing down a small escape rule and adding tests is right, and the anti-GIFT goal is right; GIFT's escape list `~ = # { } :` is verified. Faults. (1) The claim that `\[[` "currently passes the backslash through to Markdown, so behaviour changes" is misleading. inline.rs `scan_line` already skips a backslash and the next byte, so `\[[x]]` is already not a blank and `\$` is already not math; Markdown then drops the backslash. This is existing behaviour that needs documenting and testing, not a change. (2) Escapes inside blanks do not exist today (a blank ends at the first `]]`), and a blanket rule would break `[[regex:]]`. (3) `\->` is better avoided by requiring spaces around the arrow. (4) New constructs from other suggestions need the same treatment: trailing `{50%}` and indented `Feedback:`.
- **Revised:** Spec section "Literal characters". (a) Structure is recognised only at column 0, inside `[[...]]`, and in the two indented or trailing forms (`Feedback:` under a choice, trailing `{N%}`). (b) In text, `\[[` and `\$` are literals (existing behaviour; add tests), and a code span also protects both. (c) Inside non-regex blanks, `\|` and a leading `\*` are literals; regex blanks are raw. (d) `Match:` splits on the first ` -> ` with surrounding whitespace, and `\->` is a literal. (e) `\{50%}` at end of a choice and `\Feedback:` at the start of an indented line are literals. (f) Nothing else ever needs escaping; add a test that a paragraph containing `= ~ # { } : -> |` at non-structural positions compiles unchanged.
- **Factual errors found:** The description of `\[[` behaviour is wrong as noted. The Cloze forbidden-sequence list is unverified this session.

### moodle-13-importers: Importers for Aiken, GIFT and Respondus text rather than new core syntax for answer keys

- **Verdict:** accept · **priority:** medium · **breaking:** no
- **Problem:** Many instructors already hold question banks as Aiken (`A. ...` then `ANSWER: B`), GIFT, or Respondus text with an answer key at the end (`Answers:\n1. A\n2. C`). Today the only input is quiztext's own format, so adopting the tool means retyping. A separate answer key is attractive (the question sheet can be printed for students) but adding it to the core grammar would create a second way to mark correctness and make every question non-local.
- **Proposal:** Add `quizmd import --from aiken|gift|respondus file` that emits canonical `.quiz.md`, with warnings for what does not map (GIFT weights outside the supported set, Cloze sub-questions, Respondus formatting). Do not add `ANSWER:` or trailing `Answers:` keys to the core syntax. Cover the printing use case separately with `quizmd render --student` (strips `*`, feedback and solutions) and `--key`. Aiken is trivial (MC only, question on one line); GIFT needs a real parser because of its escapes; Respondus is close to the current syntax already (`*b)`, `Title:`, `Points:`).
- **Inspired by:** Aiken (https://docs.moodle.org/en/Aiken_format); Respondus answer key (https://teaching.charlotte.edu/academic-technologies/respondus/how-to/standard-format-0); GIFT

After:

````text
quizmd import --from aiken bank.txt > bank.question.md
quizmd render --student caches.quiz.md -o caches.pdf
````

- **Auditor:** Keeping answer keys out of the core grammar and handling foreign formats with a converter is the right split. It also removes the need for the lenient markers in moodle-03. The Aiken and Respondus facts are verified: `ANSWER:` and the trailing `Answers:` list, `*b)`, `Title:`, and Respondus defaulting to A. Note that Respondus `Points:` is sticky, so the importer must expand it per question. `render --student|--key` is a separate feature and should be tracked separately; it is not import work. Suggested order: Aiken and Respondus first (both are simple line formats), then GIFT.
- **Factual errors found:** None found. "Aiken question on one line" is from memory and matches the Moodle docs as I recall them.

### moodle-14-moodle-xml-export: Add a Moodle XML writer (and optionally lossy GIFT) as the third export target

- **Verdict:** accept · **priority:** medium · **breaking:** no
- **Problem:** Exports are QTI 1.2 (Canvas flavour) and QTI 2.1 only, and the README notes Canvas reads 2.1 poorly. Moodle does not import QTI 2.1 natively, so the format currently has no path to the most widely used open LMS. The model already has almost everything Moodle XML needs: per-answer fractions and feedback, numeric tolerance, matching, general/correct/incorrect feedback, formula variables.
- **Proposal:** Add `quizmd moodle` writing Moodle XML: multichoice (single and multi, with `fraction`), truefalse, shortanswer (wildcards for `contains:`), numerical (`tolerance`), matching, essay, cloze for fill-in-multiple-blanks (generate the `{1:SA:=x}` codes so nobody has to write them), calculated for formulas, categories from sections, base64-embedded images. Follow the existing diagnostic pattern for what cannot be held (categorization, ordering and upload need plugins or have no core type; edit-distance blanks). GIFT export is cheap to add afterwards but lossy and text-only. Trade-off: a third writer to keep in step with the model; mitigated by the existing warning codes design.
- **Inspired by:** Moodle XML format (https://docs.moodle.org/en/Moodle_XML_format, structure from memory); Cloze type codes (https://docs.moodle.org/en/Embedded_Answers_(Cloze)_question_type)

Before:

````text
quiztext qti --qti-version 2.1 caches.quiz.md -o caches.zip
````

After:

````text
quizmd moodle caches.quiz.md -o caches.xml
````

- **Auditor:** This is a sensible third target, and it is the only one that makes several other suggestions meaningful (weighted numeric answers, tags, category paths, the three-pair lint). The model mapping listed is plausible. It is scope, not syntax, so it should not block the 2.0 grammar, but the grammar should be checked against it. All Moodle XML details are from memory, in the proposal and in my review, and must be verified against the Moodle docs before design.
- **Factual errors found:** Probably outdated, from memory and unverified: "ordering ... needs plugins or has no core type". I recall the Ordering question type being merged into Moodle core in 4.5. "Moodle does not import QTI 2.1 natively" matches my recollection but was not checked.

### moodle-15-things-to-avoid: Record the anti-patterns from these formats as explicit non-goals in the 2.0 spec

- **Verdict:** accept · **priority:** low · **breaking:** no
- **Problem:** Several ideas in the surveyed formats look compact but are the main source of author errors, and at least one already exists here in a mild form (position-dependent `...`). Without a written list they tend to creep in as 'compatibility' features.
- **Proposal:** State as non-goals: (1) sticky state across questions (Respondus `Points:` carrying forward, GIFT `$CATEGORY` carrying forward); (2) single-letter or all-caps type codes (Cloze `MCVS`, Blackboard `FIB_PLUS`, D2L `WR`); (3) global escaping of common punctuation (GIFT `~ = # { } :`); (4) one-line-per-question or column-position formats (Aiken's one-line question, Blackboard's tab-delimited rows, D2L's CSV) that cannot hold code blocks or multi-paragraph text; (5) silent defaults when no answer is marked (Respondus picks A with a warning; quiztext correctly errors); (6) truncating or deriving titles from question text (Respondus 20 characters, GIFT whole text); (7) case-sensitive keywords (Aiken's `ANSWER:` must be capitalised; the current parser accepts `Title:`/`title:` but not `TITLE:`, so make keywords fully case-insensitive).
- **Inspired by:** GIFT, Aiken, Cloze docs (docs.moodle.org URLs above); Respondus guides; Blackboard upload format; D2L CSV (from memory)

- **Auditor:** A written non-goal list is cheap and useful, and the items are well grounded. Sticky Respondus `Points:` is confirmed by search. The Respondus 20-character title truncation and default-to-A are verified. GIFT's escape set is verified. check_question does error when no answer is marked. The patterns are `[Tt]itle:` style, so `TITLE:` fails today. Three consistency notes for the spec. (a) The format's own all-caps tokens (`GROUP`, `END_GROUP`, `COMMENT`, `END_COMMENT`) fall under non-goal 2 and should be retired or aliased. (b) Non-goal 1 must be reconciled with section-scoped `Pick:` and `Points each:` in moodle-11, which is scoped state, not sticky state; say so. (c) Add "one canonical spelling per construct; aliases exist only for migration and are rewritten by `fmt`", which the researcher's own moodle-03 and moodle-05 violate.
- **Factual errors found:** None found. Blackboard `FIB_PLUS` and D2L `WR` are from memory.

**Missed, per the auditor:**

- Multiple-answers markers: only `[*]` and `[ ]` are read (parse.rs `\[\*\]`, `\[ ?\]`). An instructor used to Markdown task lists will write `[x]` and get "unrecognized line". Accept `[x]` and `[X]` as correct. Decide whether `- [x]` is read or gets a targeted error.
- `!` (solution or grader notes) and `%` (comment) are as cryptic as `...`, `+` and `-`, but were not covered. Add `Solution:` or `Grader notes:` as the word form. Reduce the three comment syntaxes (`%`, `COMMENT`/`END_COMMENT`, `<!-- -->`) to one documented form, the HTML comment, with the others as migration aliases.
- The continuation-indent rule is probably the biggest practical trap for non-programmers, and no suggestion addresses it. Text must be indented to the marker's text column (`gather` uses the marker width), and a code fence at column 0 is an error unless it is an ```item block. GIFT and Respondus let text run until the next marker. At minimum, add targeted errors: "this looks like a continuation of question N; indent it by 4 spaces". Consider accepting any indent of 2 or more.
- Per-question `---` blocks and ```item blocks are documented as "always YAML". The owner's `---toml` decision for front matter leaves open whether those accept TOML. Either define it or remove the per-question block (see moodle-10).
- `---` at column 0 is also a Markdown thematic break, and it makes the line above it a setext heading. A file with question settings blocks previews badly on GitHub and in editors. This is a further argument for key lines over fenced blocks.
- Lone lines of `-` and `+` feedback render as Markdown bullets in previews, and `=   5` after a text line can be read as a setext underline. No one checked how a .quiz.md file renders in a standard Markdown previewer. That should be an explicit 2.0 design test, since the file is named `.md`.
- An `Answer: 42` versus `=   42` confusion lint (see moodle-04). More generally, numeric input details were not discussed: negative numbers, scientific notation (`1e-3`), a decimal comma, and percent answers.
- Stimulus regions (`Text title:` and `Text:` requiring `Id:`) and `Id:` lines are Canvas-specific plumbing mixed into the author-facing syntax. Decide whether they belong in the 2.0 core spec or in a documented Canvas extension section.
- A reverse path: decompiling existing Canvas or QTI quizzes, or Moodle XML, into `.quiz.md`. For adoption this matters at least as much as the Aiken and GIFT importers, since most instructors' existing quizzes live in the LMS.
- A machine-readable spec version marker, for example front matter `quizmd: 2`. The parser can then choose the 1.x or 2.0 grammar deterministically, which is cleaner than a `--dialect` flag and gives `fmt` and `migrate` a clear trigger.
- Matching semantics that Moodle and Canvas handle differently: duplicate right-hand answers and many-to-one pairs. Also whether per-pair or per-category feedback is intentionally unsupported.
- Web access note for this audit: the GIFT docs and one Respondus guide were fetched, and a search confirmed Respondus `Type:` lines and sticky `Points:`. All claims about Cloze, Moodle XML, Blackboard, D2L and Canvas New Quizzes capabilities are from memory.

## Programmatic and randomized systems

_The workflow's auditor for this list failed; see `audit-programmatic.md` for the audit run afterwards._


### formula-placeholders: Give formula variables their own placeholder syntax instead of reusing code spans

- **Verdict:** see separate audit · **priority:** high · **breaking:** yes
- **Problem:** A variable is shown to students by writing it as inline code: "10. What is the speedup when F=`F` and n=`n`?". compile.rs `formula_vars` then rewrites every rendered `<code>NAME</code>` whose content equals a variable name. Consequences: (1) a question cannot show real inline code that happens to equal a variable name (`n`, `x`, `e`, `F` are exactly the names instructors pick); (2) nothing tells the reader that `F` is a substitution rather than code; (3) a typo such as `f` is silently left as literal code, with no error; (4) a declared variable that never appears in the text is not flagged.
- **Proposal:** Introduce an explicit placeholder, `{{F}}`, in formula question text. Every tool surveyed has a dedicated marker distinct from code: PrairieLearn `{{params.m}}` (Mustache), STACK `{@p@}`, PGML `[$a]`, R/exams `` `r a` ``. `{{name}}` is the most widely recognised and the project already uses `{{ .Vars.name }}` in front matter, so one brace family covers both (see the template-unification suggestion). Rules: `{{name}}` must name a declared variable (error with line number otherwise); a declared variable never referenced is a warning; inside `$...$` math the placeholder is still substituted so `$F = {{F}}$` works; `\{{` escapes. The exporter still emits Canvas's backtick form. Migration: in 2.0 keep accepting `` `F` `` when it exactly matches a declared variable but warn, and have `quizmd migrate` rewrite it. Trade-off: `{{ }}` can collide with literal Mustache/Jinja/Go-template text in a question about templating, hence the escape; `[[F]]` is not available (blanks).
- **Inspired by:** PrairieLearn Mustache params https://docs.prairielearn.com/question/overview/ ; STACK {@a@} https://docs.stack-assessment.org/en/CAS/Random/ ; WeBWorK PGML [$a] https://wiki.openwebwork.org/wiki/Introduction_to_PGML ; R/exams inline `r a` https://www.r-exams.org/tutorials/first_steps/

Before:

````text
10. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
````

After:

````text
10. What is the speedup when F={{F}} and n={{n}}?
=   1 / (1 - F + F / n) +- 1%
````

### var-declaration: Make the variable line self-describing: named range, step or decimals, and value lists

- **Verdict:** see separate audit · **priority:** high · **breaking:** yes
- **Problem:** "Var: F [0, 1] 2" and "Var: n [1, 100] 0". The trailing bare integer is decimal places; nothing on the line says so, and it reads like a count or a default value. It defaults to 0 when omitted (parse.rs `unwrap_or(0)`), so `Var: F [0, 1]` silently yields only the integers 0 and 1. There is no way to say 'one of 2, 4, 8, 16', 'multiples of 0.25', or 'any integer except 0' -- the three things instructors most often need, and the main reason people reach for R/exams or STACK.
- **Proposal:** Keep one line per variable (it is the right granularity and matches Canvas's variable table) but spell out the parts with words. Grammar: `Var: NAME = LOW to HIGH [step S | dp N] [except V, V]` or `Var: NAME = one of V, V, V`. `step` and `dp` are mutually exclusive; with neither, the precision is inferred from the bounds as written (`0 to 1` -> integers, `0.00 to 1.00` -> 2 dp) and that inference is stated in the docs. `one of` and `except` map to STACK's `rand([a,b,c])` and `rand_with_prohib`, `step` to `rand_with_step`, and R/exams' idiomatic `sample(seq(...), 1)`. Honest trade-off: Canvas's native formula question and QTI 2.1 `randomInteger/randomFloat` only know min/max/precision. Since quizmd pre-generates the solution table for Canvas, `one of`/`step`/`except` can be honoured in the generated solutions, but Canvas will show a min/max in its editor and a later 'regenerate' inside Canvas would ignore the constraint -- emit a warning diagnostic (a new `Code`, e.g. `VariableConstraintApproximated`). For QTI 2.1, `step` maps exactly to `randomInteger step=` / scaled integer, and `one of` to `<random>` over an ordered container. Keep the old bracket form parsing with a deprecation warning for one release; `quizmd migrate` rewrites it.
- **Inspired by:** STACK rand_with_step / rand_with_prohib / rand([..]) https://docs.stack-assessment.org/en/CAS/Random/ ; WeBWorK random(2,5,1) https://wiki.openwebwork.org/wiki/Introduction_to_PGML ; R/exams sample() chunks https://www.r-exams.org/tutorials/first_steps/

Before:

````text
Var: F [0, 1] 2
Var: n [1, 100] 0
````

After:

````text
Var: F = 0.10 to 0.95 step 0.05
Var: n = one of 2, 4, 8, 16, 32
Var: k = -5 to 5 except 0
````

### formula-answer-line: Fold `Formula:` and `Answers:` into the existing `=` numeric answer line

- **Verdict:** see separate audit · **priority:** high · **breaking:** yes
- **Problem:** "Formula: 1 / (1 - F + F / n)" plus "Answers: 5 +- 1%" (and "Answers: 10 +- 1% sci"). `Answers: 5 +- 1%` is the single most misleading line in the format: it reads as 'the answer is 5, within 1%', but 5 is the number of pre-generated solution rows, a Canvas implementation detail. Meanwhile the numeric question already has a well-designed answer line, `=   6 +- 0.5`, `=   1.345 sig 4`, `=   [2, 8]`, with its own tolerance grammar that the formula question duplicates in a slightly different form (no `sig`/`dp`, an extra `sci`).
- **Proposal:** A formula question is a numeric question whose `=` line is an expression over declared variables. One answer grammar for both: `=   EXPR [+- MARGIN[%]] [sig N | dp N] [sci]`. The parser decides numeric-vs-formula by whether any `Var:` lines are present (an identifier on an `=` line with no `Var:` is an error naming the missing variable, as today). The number of generated variants moves out of the answer line into an optional, clearly named line or setting, `Variants: 10` (default 10, the current default in parse.rs) -- or the per-question settings block key `variants: 10`. This mirrors every surveyed system, where the answer is just a value computed from the parameters with a tolerance attached: R/exams `exsolution: `r fmt(res)`` + `extol: 0.01`; PrairieLearn `data["correct_answers"]["F"] = m * a`; PGML `[____]{$a**2}`. Trade-offs: (1) Canvas formula questions do not support `sig`/`dp` precise answers, so either reject those on formula `=` lines for the Canvas target or round the generated outputs and warn; (2) only one `=` line is allowed for a formula question while plain numeric allows several -- say so in the error; (3) the `Formula:` keyword is discoverable and greppable, so keep `Formula:` as an accepted synonym for `=` if the owner prefers explicitness. Old `Answers: N ...` keeps parsing with a deprecation warning; migration is mechanical.
- **Inspired by:** R/exams exsolution/extol https://www.r-exams.org/tutorials/first_steps/ ; PrairieLearn correct_answers https://docs.prairielearn.com/question/overview/ ; PGML answer-after-blank https://wiki.openwebwork.org/wiki/Introduction_to_PGML ; Moodle GIFT {#3.14159:0.0005} https://docs.moodle.org/en/GIFT_format

Before:

````text
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
Answers: 5 +- 1%
````

After:

````text
Var: F = 0.10 to 0.95 step 0.05
Var: n = one of 2, 4, 8, 16
=   1 / (1 - F + F / n) +- 1%
Variants: 5
````

### pools: Support question pools (`Pick N from`) instead of rejecting GROUP outright

- **Verdict:** see separate audit · **priority:** high · **breaking:** no
- **Problem:** docs/format.md: "Question groups (`GROUP`) and executable code blocks are not supported and are errors." parse.rs recognises `GROUP`, `END_GROUP`, `pick:`, `points per question:` only to fail with "question groups become item banks in New Quizzes, which the API cannot create; add the bank in Canvas". That reason is about the Canvas REST API of the Go tool this was ported from; quizmd is now a file compiler whose targets (QTI 1.2, QTI 2.1) both have a native representation of 'draw N of these'. Pools are the single most-requested randomisation feature in every surveyed system and the main integrity tool for online quizzes.
- **Proposal:** Add a pool block with a readable header and reuse of the existing include mechanism:

    Pool: Cache arithmetic
    Pick: 2
    Points: 1
    Include: bank/caches/amat.question.md
    Include: bank/caches/replacement.question.md
    1.  An inline question that only lives in this pool.
    =   6 +- 0.5
    End pool

Semantics follow text2qti (pick defaults to 1, all questions in a pool are worth the same points -- a hard error if a member sets its own `Points:`) and PrairieLearn (`{"numberChoose": 1, "points": 5, "alternatives": [...]}`, where alternatives inherit the slot's points), and R/exams (a list element that is a vector of files means 'draw one'). Accept text2qti's `GROUP / pick: / points per question: / END_GROUP` verbatim as a compatibility spelling so existing text2qti files work. Export: QTI 2.1 -> an `assessmentSection` with `<selection select="N"/>` and `<ordering shuffle="true"/>` (standard; from memory of the spec). QTI 1.2 -> a `<section>` with `<selection_ordering><selection><selection_number>N</selection_number><selection_extension><points_per_item>P</points_per_item>...` which is what text2qti emits and Canvas Classic imports as a question group. Honest caveat, to be tested before promising it: how Canvas's 'import as New Quizzes' migration treats such a section (it is reported to create an item bank, but I could not verify this from documentation in this session -- from memory). If it does not survive, emit a new diagnostic (`PoolFlattened`) and include all members, and let `--strict` refuse. Also add a CLI escape hatch that needs no LMS support at all: `quizmd qti --variants 4 --seed 2026` writes four packages with the pools resolved at compile time (the R/exams model, `exams2canvas(..., n = 4)`). Not breaking: these lines are errors today.
- **Inspired by:** text2qti GROUP https://github.com/gpoore/text2qti ; PrairieLearn zones/alternatives/numberChoose https://docs.prairielearn.com/assessment/configuration/ ; R/exams xexams file list with vectors of alternatives https://search.r-project.org/CRAN/refmans/exams/html/xexams.html ; IMS QTI 2.1 assessmentSection selection/ordering (from memory)

Before:

````text
GROUP
pick: 1
points per question: 1
...
END_GROUP        (currently: error)
````

After:

````text
Pool: Cache arithmetic
Pick: 2
Points: 1
Include: bank/caches/amat.question.md
Include: bank/caches/replacement.question.md
End pool
````

### stable-seed: Make randomisation stable under edits: seed from a question id plus an explicit seed, not from position and wording

- **Verdict:** see separate audit · **priority:** high · **breaking:** yes
- **Problem:** docs/format.md: "Solutions are generated by evaluating the formula at values chosen deterministically from the question, so compiling a quiz twice gives the same quiz." In compile.rs the seed is `format!("{index}\0{}", q.text)` plus the formula text. So inserting a question above, moving the question into a `.question.md` file at a different position, or fixing a typo in the wording regenerates every solution row (and every derived item id). An instructor who fixes a spelling mistake after publishing gets a different answer table, and the same bank question included in two quizzes has different variants in each. STACK's docs warn about exactly this failure mode: all random calls draw from one sequence, so adding or reordering one changes every variant, and deployed variants must be re-checked.
- **Proposal:** Three-level seed, most specific wins: (1) per-question `seed:` in the settings block; (2) quiz-level `seed:` in front matter and `--seed` on the CLI; (3) default derived from a stable question identity (the proposed `id:`/slug, see metadata suggestion; falling back to the title, and only then to today's position+text hash, with a `check` hint that the question has no stable id). Draw each variable from its own stream keyed by `(seed, question id, variable name, row)` so adding a variable or reordering `Var:` lines does not disturb the others -- the direct fix for the STACK caveat. Add `quizmd build --show-variants` (or `quizmd variants FILE`) to print the generated input/output table for review, the equivalent of STACK's 'deploy and test every variant' and R/exams' habit of rendering several random replications before use. Breaking only in the sense that generated solution rows change once between 1.x and 2.0; the byte-for-byte parity with the Go reference (scripts/compare-with-go.sh) is lost for formula questions unless a `--compat-seed` mode keeps the old derivation. That parity goal should be explicitly retired or scoped for 2.0.
- **Inspired by:** STACK seeds and deployed variants https://docs.stack-assessment.org/en/CAS/Random/ ; R/exams seed argument of exams2canvas https://search.r-project.org/CRAN/refmans/exams/html/exams2canvas.html ; PrairieLearn variants / singleVariant https://docs.prairielearn.com/question/overview/

Before:

````text
(implicit) seed = sha256(question index, question text, formula)
````

After:

````text
---
title: Assignment 1
seed: 2026
---

---
id: amdahl-speedup
seed: 7
---
10. What is the speedup when F={{F}} and n={{n}}?
````

### derived-values: Allow derived (computed) variables and constraints, but no general-purpose code

- **Verdict:** see separate audit · **priority:** medium · **breaking:** no
- **Problem:** A formula question has exactly one expression: "Formula: 1 / (1 - F + F / n)". Realistic parameterised questions need intermediate quantities that are shown in the text (a miss penalty computed from a block size), a second dependent variable (`sets = size / (ways * line)`), or a rejection condition (`F != 1`, `a > b`). Today the only handling is the hidden retry loop in compile.rs (100 redraws until the formula is finite, else "formula has no finite value over its variables' ranges"). text2qti solves this with executable code blocks, which docs/format.md rejects (rightly: text2qti itself ships them disabled 'as a security measure').
- **Proposal:** Add two declarative lines in the same tiny expression language that formula.rs already implements (no I/O, no loops, total, deterministic): `Let: NAME = EXPR` for a derived value usable in later `Let:` lines, in the answer and as `{{NAME}}` in text; and `Where: CONDITION` (comparisons `< <= > >= != ==` joined by `and`/`or`) to reject draws. This covers the large majority of R/exams/STACK numeric exercises without embedding R, Python, Perl or Maxima, and keeps files safe to compile from untrusted sources -- a real differentiator against R/exams (.Rmd chunks), PrairieLearn (server.py), WeBWorK (Perl) and text2qti. Honest limits: (1) Canvas's formula question has no notion of derived or constrained variables, but because quizmd pre-generates the solution rows it only needs inputs and outputs; derived values shown in the question text are a problem, since Canvas substitutes only real variables per student -- so for the Canvas target a `Let:` value may be used in the answer but showing `{{derived}}` in text must be an error (or the question must be exported as N static numeric questions in a pool, see next suggestion). (2) QTI 2.1 can express both exactly (`setTemplateValue` with expressions, `templateConstraint`). (3) Define the number formatting of displayed values (`{{F:.2f}}` or `{{F | dp 2}}`) at the same time; PrairieLearn and R/exams (`fmt(res)`) both needed one. Explicitly record as a non-goal: no embedded scripting language in 2.0.
- **Inspired by:** STACK question variables (Maxima) https://docs.stack-assessment.org/en/CAS/Random/ ; PrairieLearn generate(data) https://docs.prairielearn.com/question/overview/ ; R/exams data-generation chunk https://www.r-exams.org/tutorials/first_steps/ ; text2qti executable code blocks (disabled by default) https://github.com/gpoore/text2qti ; QTI 2.1 templateProcessing/templateConstraint (from memory)

Before:

````text
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
````

After:

````text
Var: hit = 1 to 4
Var: rate = 0.01 to 0.10 step 0.01
Var: penalty = one of 50, 100, 200
Let: amat = hit + rate * penalty
Where: amat < 20
=   amat +- 0.05
````

### static-variants: Compile-time expansion: turn any parameterised question into a pool of static variants

- **Verdict:** see separate audit · **priority:** medium · **breaking:** no
- **Problem:** Parameterisation currently exists for one question type only: numeric-answer formula questions ("Formula:", "Var:", "Answers:"), because that is the one type Canvas randomises natively. A multiple-choice question with computed distractors, a fill-in-the-blank with a computed blank, or a matching question over random values cannot be written at all. Every surveyed system separates 'parameters' from 'question type': R/exams randomises schoice/mchoice/num/string/cloze alike, PrairieLearn's generate() feeds any element, PGML puts `[$a]` anywhere.
- **Proposal:** Allow `Var:`/`Let:`/`Where:` before any question type, and `{{name}}` / `{{= expr}}` in question text, choices, blanks and feedback. When the question is not a plain formula question, the compiler expands it at build time into `Variants: N` concrete questions wrapped in an implicit pool with `Pick: 1` (this is precisely the R/exams architecture: generate n random replications, upload them as a pool/question group). This reuses the pool export from the pools suggestion and needs no LMS-side randomisation, so it works on QTI 1.2, QTI 2.1 and any future target. Trade-offs to state plainly: package size grows N-fold; analytics in the LMS are per variant, not per question; and it depends on pools surviving the Canvas New Quizzes import (same open verification as the pools suggestion). Stage it: 2.0 ships pools + the cleaned formula syntax; expansion for other types can be 2.1, but the syntax (`Var:` not tied to `Formula:`) should be designed now so it does not need a second break.
- **Inspired by:** R/exams dynamic exercises and n replications https://www.r-exams.org/intro/dynamic/ and https://search.r-project.org/CRAN/refmans/exams/html/exams2canvas.html ; PrairieLearn params in any element https://docs.prairielearn.com/question/overview/ ; PGML https://wiki.openwebwork.org/wiki/Introduction_to_PGML

Before:

````text
(no equivalent; only numeric formula questions can use Var:)
````

After:

````text
Var: n = one of 2, 4, 8
Variants: 3
1.  With {{n}} cores and F = 0.5, the speedup is closest to:
*a) {{= 1 / (0.5 + 0.5 / n) | dp 2}}
b)  {{= n | dp 2}}
c)  {{= n / 2 | dp 2}}
````

### choice-subsampling: Distractor subsampling for choice questions (`show: N`)

- **Verdict:** see separate audit · **priority:** low · **breaking:** no
- **Problem:** The only choice randomisation is order: quiz option "Shuffle answers: true" and per-question `shuffle: true|false`. A multiple-choice question always shows every choice written, so every student sees the same set.
- **Proposal:** Add a per-question setting `show: 4` (name open: `sample`, `choices_shown`) meaning: display the correct choice plus N-1 wrong choices drawn at random from those written. This is R/exams' `exshuffle: 5` (documented as '1 correct and 4 random wrong alternatives are subsampled and shuffled'), the cheapest high-value randomisation in that ecosystem. Neither Canvas nor QTI 1.2/2.1 choiceInteraction does this natively (QTI 2.1 has `maxChoices`/`shuffle` but no subsampling -- from memory), so implement it via the compile-time variant expansion above: N variants in a pick-1 pool. Therefore it depends on pools and should be scheduled after them; flag in the docs that per-choice feedback follows its choice. For multiple-answers questions define the rule explicitly (keep all correct, sample the wrong ones) or reject. Do not overload `shuffle:` with a number the way R/exams does (`exshuffle: 5` vs `exshuffle: TRUE`) -- that conflation is one of its less readable conventions.
- **Inspired by:** R/exams exshuffle https://www.r-exams.org/tutorials/first_steps/ ; PrairieLearn pl-multiple-choice number-answers (from memory)

Before:

````text
---
shuffle: true
---
1.  Which level is closest to the core?
*a) L1
b)  L2
c)  L3
````

After:

````text
---
shuffle: true
show: 4
---
1.  Which is a volatile memory?
*a) DRAM
b)  NAND flash
c)  HDD
d)  Optane
e)  Tape
f)  EEPROM
````

### question-metadata: Standard per-question metadata: id, topic, tags, difficulty, objectives

- **Verdict:** see separate audit · **priority:** high · **breaking:** yes
- **Problem:** The per-question settings block accepts only behaviour keys (`scoring`, `answer_points`, `shuffle`, `min_words`, `max_words`, `word_count`, `spell_check`, `rich_text`, `max_files`); "An unknown key in the front matter or in a settings block is an error". Identity is expressed two other ways: "Title: Predictors" lines, and "`Id: 1502689` before a question or text region: the Canvas item it is" -- an LMS-assigned number, not an author-chosen name, and forbidden in question files. A `.question.md` bank file therefore carries no machine-readable description of what its questions are about, so pools can only be built by listing file paths.
- **Proposal:** Reserve a small, documented metadata vocabulary in the settings block, shared by every question type and allowed in question files: `id:` (author-chosen slug, unique per file; the stable identity used for seeding, for diagnostics, and for future round-tripping), `topic:` (one string, optionally `a/b` hierarchical), `tags: [..]`, `difficulty:`, `objectives: [..]`, plus an `x-` / `meta:` escape for site-specific keys so unknown keys can stay a hard error. This is the convention every bank-oriented system converges on: PrairieLearn info.json requires `uuid`, `title`, `topic` and optional `tags`; R/exams has `exname`, `exsection` (slash-separated hierarchy), `extags` (latter two from memory -- not shown on the pages I could fetch); Moodle GIFT has `::title::` and `$CATEGORY: tom/dick/harry`; QTI 2.1 carries LOM metadata in imsmanifest.xml. Rename the Canvas `Id:` line to something that says what it is (`canvas_id:` in the settings block) so `id:` is free for the author's name -- that part is breaking, mechanical to migrate. Export: write id/topic/tags into QTI 2.1 manifest LOM keywords and QTI 1.2 `qtimetadata` fields; `quizmd build` output keeps them. Also allow a `---` front-matter block at the top of a `.question.md` file that sets defaults (topic, tags, points) for every question in it; today docs say "A question file has no front matter, so there a block on the first line belongs to the first question", an invisible positional rule worth removing (breaking for files that rely on it).
- **Inspired by:** PrairieLearn info.json https://docs.prairielearn.com/question/overview/ ; R/exams meta-information (exname, extype, exsolution, extol confirmed at https://www.r-exams.org/tutorials/first_steps/ ; exsection/extags from memory) ; Moodle GIFT ::title:: and $CATEGORY https://docs.moodle.org/en/GIFT_format

Before:

````text
Id: 1502689
Title: Amdahl
10. What is the speedup ...
````

After:

````text
---
id: amdahl-speedup
topic: performance/amdahl
tags: [formula, week3]
difficulty: 2
canvas_id: 1502689
---
Title: Amdahl
10. What is the speedup ...
````

### pool-by-query: Fill pools from a directory, glob or tag query, not only file lists

- **Verdict:** see separate audit · **priority:** medium · **breaking:** no
- **Problem:** "Include: bank/caches/amat.question.md" / "Include: bank/caches/replacement.question.md": every bank file is named one by one, and an include always pulls in every question of the file ("its questions take the line's place"). There is no way to say 'two questions on caches from the bank'.
- **Proposal:** Once questions have `id`/`topic`/`tags`, let `Include:` (inside or outside a pool) take: a glob (`Include: bank/caches/*.question.md`), a single question from a file (`Include: bank/caches/amat.question.md#amat-basic`), and a filter (`Include: bank/ where topic = caches and tag = week3`). Resolution is at compile time and deterministic (sorted paths), and `quizmd check` lists what a pool resolved to so nothing is implicit. This is the plain-text analogue of Moodle 'random question from category' and of building an R/exams exam list from exsection; PrairieLearn deliberately stays with explicit ids, which is the conservative option -- so ship glob + `#id` first and treat the `where` query as optional. Trade-off: a quiz's content now depends on the bank directory's state, so reproducibility needs the resolved list recorded (print it in `build` output; consider a lock/manifest). Also relax "A question file ... holds questions ... and nothing else: no ... includes of its own" only if cycles are detected; otherwise keep that rule.
- **Inspired by:** Moodle random questions from a category / GIFT $CATEGORY https://docs.moodle.org/en/GIFT_format ; R/exams exercise lists https://search.r-project.org/CRAN/refmans/exams/html/xexams.html ; PrairieLearn explicit ids in alternatives https://docs.prairielearn.com/assessment/configuration/

Before:

````text
Include: bank/caches/amat.question.md
Include: bank/caches/replacement.question.md
````

After:

````text
Pool: Caches
Pick: 3
Include: bank/caches/*.question.md
Include: bank/perf/amdahl.question.md#amdahl-speedup
End pool
````

### sections: Named sections with their own shuffle/pick, so pools and ordering share one concept

- **Verdict:** see separate audit · **priority:** medium · **breaking:** no
- **Problem:** A quiz is a flat list; the only grouping is the HTML-comment convention shown in docs ("<!-- Part 1. Flow analysis -->"), which is invisible to the tool, and the stimulus ("`Text title:`, `Text:` ... it needs an `Id:`"). Question shuffling is a quiz-wide Canvas setting hidden under `quiz_settings:`.
- **Proposal:** Use a Markdown heading as a section marker: `# Part 1: Flow analysis`, optionally followed by a settings block (`shuffle_questions: true`, `pick: 3`, `points: 1`). A pool is then just a section with `pick:`; `Pool:`/`End pool` remains as the compact inline spelling. This is PrairieLearn's zone model (zones are ordered, each has a `title`, `numberChoose`, `maxPoints`, `bestQuestions`, and questions inside may be alternatives) and maps one-to-one onto QTI 2.1 `assessmentSection` (title, selection, ordering) and QTI 1.2 `<section>`. Trade-offs: `#` at column 0 is currently an error ('A line that matches no marker is an error'), so it is free to claim, but it makes a heading inside a multi-line quiz description ambiguous -- require description continuation lines to be indented as they already are. Canvas New Quizzes has no visible sections, so for that target a section title is dropped (or emitted as a stimulus/text item) with a diagnostic; it is fully meaningful for QTI 2.1 targets. Decide between 'sections + pick' and 'Pool: blocks' as the primary spelling before 2.0; supporting both from day one doubles the surface area.
- **Inspired by:** PrairieLearn zones https://docs.prairielearn.com/assessment/configuration/ ; QTI 2.1 assessmentSection (from memory) ; learnr / Quarto heading-delimited exercises (from memory)

Before:

````text
<!-- Part 1. Flow analysis -->
1.  ...
2.  ...
````

After:

````text
# Part 1: Flow analysis
---
pick: 2
points: 1
---
1.  ...
2.  ...
3.  ...
````

### unify-templates: One `{{ }}` language for front-matter variables and question variables

- **Verdict:** see separate audit · **priority:** medium · **breaking:** yes
- **Problem:** "In front matter, `{{ .Vars.name }}` is replaced by `--var name=value`; no other template syntax is understood." The `.Vars.` prefix and leading dot are Go text/template leftovers from canvas-sync; they mean nothing to an instructor, are only valid in front matter, and question text has a second, unrelated substitution mechanism (backticked variable names).
- **Proposal:** Define a single placeholder form `{{name}}` with two scopes: quiz variables (from `--var name=value`, a `vars:` map in front matter, or a course-level vars file -- tests/fixtures/course.yml suggests one already exists upstream) and question variables (`Var:`/`Let:`), the inner scope shadowing with a warning. Allow quiz variables in question text too (course name, term, a dataset URL), which docs/differences.md notes neither implementation does today. Keep `{{ .Vars.name }}` as an accepted legacy spelling in front matter for one major version. An undefined name is an error listing the names that exist, matching the existing unknown-key behaviour. Deliberately do not grow this into Mustache sections or Jinja logic; PrairieLearn's use of Mustache shows the value of the brace syntax, and its server.py shows where logic belongs (here: `Let:`). Trade-off: with one syntax, a quiz variable and a random variable look identical in text; `quizmd check --explain` can show which is which.
- **Inspired by:** PrairieLearn Mustache https://docs.prairielearn.com/question/overview/ ; gray-matter/Jekyll/Quarto-style front-matter variables (from memory)

Before:

````text
due_at: "{{ .Vars.a1_due }}"
...
10. What is the speedup when F=`F` and n=`n`?
````

After:

````text
due_at: "{{a1_due}}"
...
10. In {{term}}, what is the speedup when F={{F}} and n={{n}}?
````

### units-and-display: Number display and units for parameterised answers

- **Verdict:** see separate audit · **priority:** low · **breaking:** no
- **Problem:** "Answers: 10 +- 1% sci" has a bare trailing `sci` flag; numeric answers have "=   1.345 sig 4", "=   1.35 dp 2". There is no way to control how a variable's value is displayed apart from the variable's decimal places, and no unit handling, although the fixtures are full of unit-bearing answers ("AMAT in ns?", "Match: L1 -> 1 ns").
- **Proposal:** (a) Replace the positional `sci` flag with the same vocabulary used elsewhere: `=   EXPR +- 1% sci` is acceptable on the unified `=` line, but document it alongside `sig`/`dp` as one 'answer format' family and add display formatting for placeholders (`{{F | dp 2}}`, `{{t | sci 3}}`). (b) Add an optional unit suffix on the answer line that is display-only by default, `=   hit + rate * penalty +- 0.05 ns`, rendered after the input box where the target allows and otherwise appended to the question text with a diagnostic. Real unit-aware grading (STACK's units input, WeBWorK's NumberWithUnits, PrairieLearn's pl-units-input -- all from memory) cannot be expressed in Canvas New Quizzes or portable QTI, so state explicitly that 2.0 does not grade units. Low priority; listed because the syntax position (after the tolerance on the `=` line) should be reserved now to avoid a later break.
- **Inspired by:** R/exams fmt() https://www.r-exams.org/tutorials/first_steps/ ; STACK units, WeBWorK parserNumberWithUnits, PrairieLearn pl-units-input (all from memory)

Before:

````text
Answers: 10 +- 1% sci
````

After:

````text
=   6.02e23 * n +- 1% sci 3
=   hit + rate * penalty +- 0.05 ns
````

### expression-language-spec: Specify the expression language once, including the ambiguous bits

- **Verdict:** see separate audit · **priority:** medium · **breaking:** yes
- **Problem:** docs/format.md lists the formula language in a sentence: "`+ - * / ^`, parentheses, the constants `pi` and `e`, and the functions `sqrt`, `abs`, `ln`, `log` (base 10), `exp`, `sin`, ... `pow`, `min`, `max`, `round`, `floor` and `ceil`". Left unspecified: whether `e` shadows a variable named `e` (and `pi`), precedence and associativity of `^` and unary minus (`-2^2`), implicit multiplication (`2n`), degrees vs radians, whether `log` is base 10 in every target (Canvas's own formula evaluator and QTI 2.1 `mathOperator name="log"` differ in conventions -- from memory, needs checking), and integer vs float semantics for `round`. docs/differences.md item 8 already admits last-digit differences between Go and Rust math functions.
- **Proposal:** Write a short normative grammar (EBNF plus a table) in the 2.0 spec: reserved names (`pi`, `e`, function names) cannot be declared as variables -- an error at the `Var:` line rather than silent shadowing; `^` right-associative and binding tighter than unary minus; no implicit multiplication; trig in radians; `log` = base 10, `ln` = natural, plus `log2` (the fixtures are computer-architecture quizzes) and `mod`; comparison operators only inside `Where:`. Ship a conformance fixture of expressions with expected values so the Canvas `calculated` export and the QTI 2.1 `mathOperator` export are tested against the same table, and round generated outputs to a defined number of significant digits before formatting so platform libm differences cannot leak into packages. WeBWorK's MathObjects Context and STACK's Maxima show the cost of leaving this to a host language: authors must learn that language. A closed, documented mini-language is the feature. Breaking only for files that declare a variable named `e` or `pi`.
- **Inspired by:** WeBWorK MathObjects/Context https://wiki.openwebwork.org/wiki/Introduction_to_PGML ; STACK Maxima question variables https://docs.stack-assessment.org/en/CAS/Random/ ; QTI 2.1 mathOperator (from memory)

Before:

````text
Formula: 1 / (1 - F + F / n)        (grammar described informally)
````

After:

````text
Var: e = 1 to 5      -> error: line 3: `e` is a constant (2.718...); choose another name
=   log2(size / line) - log2(ways)
````

## Markdown-native quiz tools


### nested-answers: Put answers inside the question's list item instead of at column 0

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Every marker must start at column 0 (`1.  Which level...` then `*a) L1`, `b)  DRAM`, `=   6 +- 0.5`, `[*] L1D`). In CommonMark those lines are lazy continuations of the list item's paragraph, so GitHub and editor previews should run question and answers together as one paragraph (reasoned from the CommonMark rules, not rendered). Structure lives only in quiztext's own line grammar; Markdown tools (formatters, folding, outline, linters) see none of it, and a formatter such as Prettier may reflow the lines.
- **Proposal:** Make the question a real ordered-list item and its answers, feedback and settings children of that item, indented to the item's content column like any nested Markdown. The file then parses to the same tree in CommonMark as in quiztext. Keep the column-0 text2qti form readable through a legacy mode or `quiztext migrate`. Trade-offs: indentation matters more (though the current hanging-indent rule for multi-paragraph question text already requires it), and it is breaking because an indented task list in a question is question text today, so it needs a version switch.
- **Inspired by:** quizdown (https://unpkg.com/quizdown-extended@1.2.1/docs/syntax.md), md2qti (https://github.com/tpavlic/md2qti), mkdocs-quiz (https://github.com/ewels/mkdocs-quiz); all use ordinary Markdown lists for choices

Before:

````text
1.  Which level is closest to the core?
*a) L1
b)  DRAM

2.  AMAT in ns?
=   6 +- 0.5
````

After:

````text
1. Which level is closest to the core?
   - (x) L1
   - ( ) DRAM

2. AMAT in ns?

   = 6 +- 0.5
````

- **Auditor:** Direction is sound and the diagnosis is mostly right: I checked the CommonMark rules against the fixtures and `*a)`, `b)`, `[*]`, `=` lines are lazy paragraph continuations today. But the proposal overclaims and under-specifies. (1) 'Parses to the same tree in CommonMark as in quiztext' is false: `(x)` and `= 6 +- 0.5` mean nothing to CommonMark, and consecutive `=` lines merge into one paragraph. (2) 'Indented to the item's content column' is a trap for instructors: the column is 3 for `1.`, 4 for `10.` and 4 for the fixtures' `1.  ` style; one space short and CommonMark silently de-nests. The quiztext parser must not copy that rule. (3) Once answers are indented, nothing but marker shape separates prompt from answers, and tests/fixtures/markdown.quiz.md already has bullets, a nested ordered list, a blockquote and (in the description) a task list as content. The rule for where the prompt ends is not given. (4) The competing layout, one heading per question with the body at column 0 (md2qti, PyPI quizmd, quizdown), was never compared; it removes hanging indents for code blocks, which is the hardest part of the current format for non-programmers.
- **Revised:** Adopt nested answers, with these rules. (a) An answer line is any line inside a question whose first non-space text is an answer marker (`- [x]`, `- [ ]`, `- (x)`, `- ( )`, `= `). Accept any indentation from 0 up to the content column, tabs included; `quiztext fmt` normalises to the content column so GitHub nests it. Never error or change meaning on indent depth alone. (b) The prompt ends at the first answer marker. A prompt task list that must stay content is escaped (`- \[ ] step`), and `check` warns when a prompt contains an unescaped look-alike. (c) Legacy column-0 markers (`*a)`, `[*]`, `...`) and 2.0 markers may not be mixed in one file; the dialect is chosen by an explicit version key, not guessed. (d) Before committing, prototype the heading-per-question layout on gem5.quiz.md and markdown.quiz.md and let the owner choose between the two. Example:

1. Which level is closest to the core?
   - (x) L1
   - ( ) DRAM

10. AMAT in ns?

    = 6 +- 0.5
- **Factual errors found:** `*   answer`, `+   text` and `-   text` at column 0 are not lazy continuations: they are bullet markers that interrupt the paragraph and end the ordered list. 'Same tree as CommonMark' is not achievable with `(x)` and `=` markers.

### choice-markers: Use task-list style choice markers: `[x]` for pick-many, `(x)` for pick-one

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Three unrelated marks mean "correct": `*a)` (multiple choice), `[*]` (multiple answers) and `*   answer` (short answer, which is also a Markdown bullet). `[*]` is one character away from the GFM task list `[x]` that every Markdown user already knows, yet `[x] L1D` is an "unrecognized line" today. The letters in `a)`, `b)` must be maintained by hand and are referenced elsewhere (`answer_points: {b: 0.5}`).
- **Proposal:** Choices are bullets: `- [x]` / `- [ ]` for multiple answers (GitHub renders checkboxes, ticked = correct) and `- (x)` / `- ( )` for single choice (radio-button look; GitHub shows it as literal text, still readable). Accept `[*]` as an alias. Letters disappear; exporters generate them. Alternative considered: `[x]` for both and infer the type from the number of ticks (mkdocs-quiz does this) or from ordered vs unordered list (quizdown). I advise against inference for graded quizzes: editing a pick-many question down to one correct answer would silently turn it into radio buttons. Accepting `[x]` at column 0 is additive and could ship before 2.0.
- **Inspired by:** GFM task lists; quizdown; mkdocs-quiz; md2qti; `( )`/`(x)` radio convention in learn.co-style quiz Markdown (from memory, not fetched)

Before:

````text
3.  Which are caches?
[*] L1D
[ ] TLB
[*] L2
````

After:

````text
3. Which are caches?
   - [x] L1D
   - [ ] TLB
   - [x] L2
````

- **Auditor:** Good idea; details need correcting. Verified in parse.rs: the patterns are `\[\*\]` and `\[ ?\]`, so `[x] L1D` is indeed an 'unrecognized line', and accepting it is additive. quizdown really does infer type from ordered vs unordered list and mkdocs-quiz from the count of ticks (both fetched), so rejecting inference for graded quizzes is right. Problems: the cited precedent for `( )`/`(x)` is unverified ('learn.co, from memory'). The real precedent is Open edX's simple problem editor, which uses `( )`/`(x)` for single choice and `[ ]`/`[x]` for checkboxes; a search confirmed the parentheses form only, the bracket form is from my memory. md2qti, cited as inspiration, does not use `(x)`: it uses `[x]` for both and an explicit `{type=mc|ma}`. The proposal also omits tolerance (`(X)`, `(*)`, `()`), and the collision with a real task list in a prompt.
- **Revised:** `- (x)` / `- ( )` for pick-one, `- [x]` / `- [ ]` for pick-many, no letters. Accept `x`, `X` and `*` inside either bracket and an empty `()`/`[]`; `fmt` rewrites to lowercase `x` and a single space. Keep the existing checks (exactly one `(x)`; at least one `[x]`) and add an error when one question mixes the two shapes. A prompt bullet that really starts with `[ ]` or `(x)` is escaped with a backslash. Ship `[x]` at column 0 as an alias in 1.x. Example:

3. Which are caches?
   - [x] L1D
   - [ ] TLB
   - [x] L2
- **Factual errors found:** md2qti does not distinguish single from multiple by marker; it uses `- [x]` for both plus `{type=mc}`/`{type=ma}` (https://github.com/tpavlic/md2qti). The 'learn.co' attribution is unverified; Open edX is the documentable source.

### attribute-braces: Replace `---` question settings blocks with one attribute syntax `{key=value}`

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** A `---` YAML block before a question reuses the front-matter fence, so tests/fixtures/scored.quiz.md opens with `---`/`title: Scored`/`---`/`---`/`answer_points: {b: 1, c: 0.5}`/`---`. The docs need a paragraph to explain which block is which, and question files flip the rule ("there a block on the first line belongs to the first question"). In CommonMark a text line followed by `---` is a setext H2, so GitHub should show the settings as a large heading. Question metadata is also split over four mechanisms: `Title:`, `Points:`, `Id:` lines and the YAML block.
- **Proposal:** Reserve `---` for front matter only. Give question metadata one home: a Pandoc/Djot-style attribute block, either at the end of the question's first line or on its own line directly above it (Djot's block-attribute placement). Keys stay the same (`points`, `shuffle`, `scoring`, `max_words`, `id`, `title`); unknown keys stay errors. Keep `Title:` and `Points:` lines as readable aliases if the owner likes them, but drop the YAML block. Trade-off: braces are less familiar to instructors than `Points: 2`, and GitHub shows them literally; in return there is one rule, no fence ambiguity, and it is the syntax Pandoc, Quarto, Djot, kramdown and remark-directive users already know.
- **Inspired by:** Pandoc header_attributes / fenced_code_attributes and Djot block attributes (from memory; the Pandoc manual fetch was truncated before the Extensions section); md2qti `## 1. Title (points: 1) {type=mc}` (https://github.com/tpavlic/md2qti); remark-directive `{attrs}` (https://github.com/remarkjs/remark-directive)

Before:

````text
---
max_words: 300
word_count: true
---
Points: 2
2.  Explain write-back caching.
____
````

After:

````text
2. Explain write-back caching. {points=2 max_words=300 word_count=true}

   ____
````

- **Auditor:** The diagnosis is right: scored.quiz.md does open `---`/`title`/`---`/`---`/`answer_points`/`---`, a text line followed by `---` is a setext H2, and question files flip the rule (parse_with's `front` flag). Reserving `---` for front matter is correct. The remedy is wrong for the stated audience. `{points=2 max_words=300 word_count=true}` is programmer syntax, and the format already has the instructor-friendly mechanism, `Points: 2`. It also collides with content: a first line ending in a set (`... the set {1, 2, 3}`), C code, LaTeX groups, and this same researcher's `{F}` formula placeholder in blanks-and-variables. Values with spaces need quotes. And Pandoc does not accept attributes on list items or paragraphs, so the position is not one Pandoc users know.
- **Revised:** Reserve `---` for front matter, and give question settings one mechanism that already exists: `Key: value` lines directly above the question, extended to every setting, case-insensitive, with spaces or underscores (`Points: 2`, `Max words: 300`, `Word count: true`, `Shuffle: false`, `Scoring: all-or-nothing`, `Id: 1502689`). Unknown keys stay errors that list the valid keys. `migrate` rewrites `---` blocks. If a compact form is wanted, allow only a points shorthand at the end of the question's first line, `(2 points)`, as md2qti and examark do. Example:

Points: 2
Max words: 300
Word count: true
2. Explain write-back caching.

   ____
- **Factual errors found:** kramdown's syntax is `{: .class key="v"}` (with a colon), not Pandoc's. Pandoc attributes attach to headings, fenced code, spans, divs, links and images, not to list items, so `1. text {points=2}` is not Pandoc syntax. md2qti puts points in `(points: 1)`, not in braces; only `type` is in braces.

### choice-attributes: Attach per-choice points to the choice, not to a letter map

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** `answer_points: {b: 1, c: 0.5}` addresses choices by letter from a separate block above the question. Reordering or inserting a choice silently moves the partial credit to a different answer.
- **Proposal:** Allow the same attribute braces on a choice line. This falls out of the attribute suggestion and removes the last need for hand-written letters.
- **Inspired by:** Pandoc bracketed spans / attributes (from memory); jupyterquiz keeps `correct` and `feedback` on each answer object (https://github.com/jmshea/jupyterquiz)

Before:

````text
---
answer_points: {b: 1, c: 0.5}
---
Points: 2
1.  Which is closest to the core?
*a) L1
b)  L2
c)  L3
````

After:

````text
1. Which is closest to the core? {points=2}
   - (x) L1
   - ( ) L2 {points=1}
   - ( ) L3 {points=0.5}
````

- **Auditor:** The problem is real and verified: `answer_points` is keyed by letter (`choice_index` in parse.rs), so reordering choices silently moves partial credit. Putting the credit on the choice is right. But general trailing braces on a choice collide with choices that are sets or code (`- ( ) {1, 2}`, `- ( ) int f() {}`), and it is not said where the braces go on a multi-line choice.
- **Revised:** Allow exactly one trailing form on the first line of a choice, `{N points}` or `{points=N}`, preceded by a space and outside code spans; anything else in braces is text. Keep today's meaning (absolute points; the correct choice is worth the question's points unless listed). An error if the value exceeds the question's points. `migrate` converts `answer_points` maps. Example:

Points: 2
1. Which is closest to the core?
   - (x) L1
   - ( ) L2 {1 point}
   - ( ) L3 {0.5 points}

### blockquote-feedback: Write feedback and solutions as labelled blockquotes

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Feedback uses four punctuation marks: `...` (general, or per-choice when it follows a choice), `+` (correct), `-` (incorrect), `!` (solution / grader notes). `+` and `-` are Markdown bullet characters, so GitHub should render `+   Well done.` and `-   Look again.` as a two-item list, and `-` would collide with choice bullets in a list-based layout. What `...` attaches to depends on position.
- **Proposal:** A blockquote nested under a choice is that choice's feedback; a blockquote after the answers is question feedback, with an optional leading label: `> Correct:`, `> Incorrect:`, `> Solution:` (no label = general). This is exactly md2qti's mapping of text2qti's `+`, `-`, `...`, and quizdown uses blockquotes for hints and per-answer comments. Rule needed: blockquotes before the first answer line are still prompt text (tests/fixtures/markdown.quiz.md has `> quoted text` in a prompt). Trade-off: general feedback can no longer sit between the question and its choices as in gem5.quiz.md; more characters than `+`/`-`.
- **Inspired by:** md2qti `> Correct:` / `> Incorrect:` / `> General:` (https://github.com/tpavlic/md2qti); quizdown hint and answer-comment blockquotes (https://unpkg.com/quizdown-extended@1.2.1/docs/syntax.md)

Before:

````text
1.  Which predictor had the fewest mispredictions?
...   General feedback.
a)  `LocalBP()`
*b) `TAGE()`
...  TAGE is the best here.
+   Well done.
-   Look at stats.txt.
````

After:

````text
1. Which predictor had the fewest mispredictions?
   - ( ) `LocalBP()`
   - (x) `TAGE()`
     > TAGE is the best here.

   > General feedback.
   > Correct: Well done.
   > Incorrect: Look at stats.txt.
````

- **Auditor:** The md2qti mapping is confirmed (`> Correct:`, `> Incorrect:`, `> General:`, a blockquote under a choice for per-choice feedback), as are quizdown's blockquote hints and comments. Two real defects. (1) 'No label = general' is ambiguous: fill-in-the-blank questions have no answer line at all, so there is no 'after the answers', and markdown.quiz.md already has a blockquote in a prompt. md2qti requires `> General:`. (2) Adjacent `>` lines are one blockquote paragraph in CommonMark, so the three-line example renders as one run-on paragraph, and it is unclear whether an unlabelled second line continues the labelled feedback or is general feedback.
- **Revised:** Question-level feedback is a blockquote that starts with a required label: `> Feedback:` (accept `General:`), `> Correct:`, `> Incorrect:`, `> Solution:`. One blockquote is one feedback; the label is read only on its first line, later lines are continuation; separate feedbacks with a blank line (`fmt` inserts it). An unlabelled blockquote is per-choice feedback only when nested directly under a choice; anywhere else it is prompt text. A prompt quote that must begin with one of the labels is escaped. Example:

1. Which predictor had the fewest mispredictions?
   - ( ) `LocalBP()`
   - (x) `TAGE()`
     > TAGE is the best here.

   > Feedback: General feedback.

   > Correct: Well done.

   > Incorrect: Look at stats.txt.
- **Factual errors found:** `+   Well done.` followed by `-   Look again.` renders as two separate one-item lists, not one two-item list (a change of bullet character starts a new list). md2qti labels general feedback `> General:`; it is not unlabelled.

### title-and-description: Take the quiz title from `# Heading` and the description from the prose under it

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** `Quiz title:` and `Quiz description:` are key lines whose continuation must be indented to where the text started, which gives 18-space hanging indents in the fixtures (`Quiz description: Answer every question.` then a blank line and `                  Show your work.`; markdown.quiz.md indents a whole table and task list that far). The title can also be set in front matter, so there are two places.
- **Proposal:** A leading `# Title` is the quiz title (front matter `title:` wins if both are present, or make having both an error), and ordinary Markdown between it and the first question is the description, at column 0 with no indent. GitHub renders this as a normal document. Trade-off: a level-1 heading can no longer appear in the description; prose before the first question stops being an error (see the stimulus suggestion for the safety concern).
- **Inspired by:** PyPI quizmd uses a single `#` quiz title with `##` question blocks (https://github.com/steliosot/quizmd, via search summary); md2qti; quizdown

Before:

````text
Quiz title: Caches
Quiz description: Answer every question.

                  Show your work.
````

After:

````text
# Caches

Answer every question.

Show your work.
````

- **Auditor:** The 18-space hanging indent is real (gem5.quiz.md, markdown.quiz.md) and `# Title` plus prose renders well. Missed facts and a collision. Front matter already has `instructions`, which overrides `Quiz description:` (compile.rs lines 57-68), so this makes a third place for the description, not a second. And a description at column 0 that contains a numbered list ('1. Read every question') is indistinguishable from questions; today the indent protects it. The PyPI quizmd `#`/`##` claim matches the search summary only.
- **Revised:** `# Title` is the quiz title and the Markdown between it and the first question (or first `##`) is the description. Rules: at most one H1, on the first content line after front matter; an error in a `.question.md` file. If front matter also has `title` or `instructions`, that is an error naming both lines (no silent precedence). A column-0 ordered list in the description is read as questions, so the 'question needs answers' error gains a hint: write `1)` or indent the list. `migrate` converts `Quiz title:`/`Quiz description:`.
- **Factual errors found:** The description is not limited to `Quiz description:`; front matter `instructions` exists and takes precedence. 'Two places' understates it.

### options-in-front-matter: Keep all quiz-level options in front matter; the body is content only

- **Verdict:** accept · **priority:** medium · **breaking:** yes
- **Problem:** Quiz options live in two places with two spellings. tests/fixtures/includes.quiz.md has `quiz_settings: {has_time_limit: true, ...}` in front matter and, directly below, body lines `Show correct answers: false`, `One question at a time: true`, `Can't go back: true`. A reader cannot tell which options belong where, and the body lines render as a run-on paragraph on GitHub.
- **Proposal:** Move text2qti's option lines into front matter as snake_case keys (`shuffle_answers`, `show_correct_answers`, `one_question_at_a_time`, `cant_go_back`), validated with the existing unknown-key error. This also means the already-decided `---toml` front matter covers every option. Keep reading the body lines in legacy/text2qti mode and have `migrate` hoist them.
- **Inspired by:** quizdown front matter options `shuffleQuestions`, `shuffleAnswers` (https://github.com/bonartm/quizdown-js); examark/Quarto YAML (https://github.com/data-wise/examark)

Before:

````text
---
title: Included
---
Show correct answers: false
One question at a time: true
Can't go back: true
````

After:

````text
---
title: Included
show_correct_answers: false
one_question_at_a_time: true
cant_go_back: true
---
````

- **Auditor:** Verified: includes.quiz.md has `quiz_settings:` in front matter and three option lines in the body, and the parser stores those four under their spaced names. One home with the existing unknown-key error is right, and it lets `---toml` cover everything. Two details to settle when implementing: `quiz_settings` already carries Canvas API settings, so define how the four new keys relate to it (an error if the same option is set in both), and state plainly that body option lines are legacy-only. The quizdown front-matter option names are from the researcher's memory; the syntax page I fetched does not list them.

### unified-answer-line: Use `=` for every typed-in answer and retire `*   answer`

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** Short answers are `*   The gem5 community`, which is a Markdown bullet, is visually close to `*a)`, and reuses `*` with a third meaning. Numeric answers use a different marker, `=   5 +- 0.1`. Precision is spelled with bare words: `=   1.345 sig 4`, `=   1.35 dp 2`.
- **Proposal:** `=` means "an accepted answer". If the value parses as a number, tolerance or range it is numerical; otherwise it is a short answer; quotes force text (`= "1984"`). Also accept `±` for `+-` and a more spelled-out precision such as `(4 sig figs)` / `(2 decimals)`, keeping `sig`/`dp` as aliases. md2qti keeps text2qti's `= value +- tolerance`, so the numeric half stays portable. Trade-off: type by inference needs the quoting escape hatch and a clear error or warning when all-numeric text answers are probably meant as text.
- **Inspired by:** md2qti numeric `= 1.4142 +- 0.0001` and `### Answers` bullet lists (https://github.com/tpavlic/md2qti); jupyterquiz value/range/precision answers (https://github.com/jmshea/jupyterquiz)

Before:

````text
8.  Who maintains gem5?
*   The gem5 community
*   gem5 community
````

After:

````text
8. Who maintains gem5?

   = The gem5 community
   = gem5 community
````

- **Auditor:** Merging by inference turns today's hard errors into silent wrong answer keys. parse_numeric rejects `= 6 +_ 0.5` with a clear message; under this proposal it becomes a short answer accepting the literal string '6 +_ 0.5'. A text answer such as `[1, 2]` (a list literal in a CS course) would become a numeric range, `1e3` or `1_000` a number. For a graded quiz that is worse than the `*` oddity it removes. Adding `(4 sig figs)` / `(2 decimals)` beside `sig`/`dp` creates more spellings, not fewer. Also note `*   answer` renders correctly on GitHub as a bullet; the real issues are the three meanings of `*` and that it will clash with list-based layouts.
- **Revised:** `=` stays one marker for 'accepted answer' but with no inference: an unquoted value must be a number form (`= 6`, `= 6 +- 0.5`, `= 6 ± 10%`, `= [2, 8]`, `= 1.345 sig 4`), and a text answer is always quoted (`= "The gem5 community"`). An unquoted non-number is an error that says 'put text answers in quotes'. Mixing number and text lines in one question is an error. Accept `±` for `+-`; keep `sig`/`dp` as the only precision spelling. `*   answer` is legacy and `migrate` rewrites it. Example:

8. Who maintains gem5?

   = "The gem5 community"
   = "gem5 community"
- **Factual errors found:** Not checked against edX docs, but from memory Open edX's simple editor does use `=` for both numeric and text input and needs `s=` to force text, which is the same wart this proposal would import.

### list-based-arranging: Express matching, categorization and ordering as Markdown lists

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** These types repeat a keyword per line and render as one merged paragraph on GitHub: `Match: L1 -> 1 ns` / `Match: DRAM -> 100 ns` / `Distractor: 1 s`; `Category: Hardware` with items on indented lines (plain indented text, not a list); ordering uses `1)`, `2)` at column 0 and errors unless numbered consecutively, plus `Top label:` / `Bottom label:` lines.
- **Proposal:** Matching: bullets containing an arrow, `- L1 -> 1 ns` (accept `→`), and a bullet with an empty left side for a distractor. Categorization: a two-level bullet list (category, then items), with `Distractor:` kept or a reserved top-level bullet for uncategorized items. Ordering: a plain nested ordered list in the correct order, as in quizdown's sequence type, accepting `1.` or `1)` and not requiring exact numbering (Markdown authors often write `1.` repeatedly); labels move to attributes `{top="Fastest" bottom="Slowest"}`. Trade-offs: type is inferred from list shape, so a plain bullet list after the prompt needs a clear rule (an arrow means matching; nested means categorization; ordered means ordering); an alternative for matching is a two-column GFM table, which renders best but is tedious to type and collides with tables in prompts.
- **Inspired by:** quizdown sequence questions as plain ordered lists (https://unpkg.com/quizdown-extended@1.2.1/docs/syntax.md); Obsidian spaced-repetition `question::answer` pairs (https://github.com/st3v3nmw/obsidian-spaced-repetition)

Before:

````text
11. Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Distractor: 1 s

13. Order from fastest to slowest.
Top label: Fastest
1)  L1
2)  DRAM
````

After:

````text
11. Match each level to its latency.
    - L1 -> 1 ns
    - DRAM -> 100 ns
    - -> 1 s

13. Order from fastest to slowest. {top="Fastest"}
    1. L1
    2. DRAM
````

- **Auditor:** Using real lists is right, and the strict numbering check is verified (parse.rs lines 407-412). Inferring the type from list shape is not workable: choices are protected by `[x]`/`(x)` markers but these lists have none, and prompts legitimately contain bullets and nested ordered lists (markdown.quiz.md question 2 has both). An ordered list at the end of any prompt would become an ordering question. `- -> 1 s` for a distractor is more cryptic than the word it replaces, and `{top="Fastest"}` is worse for an instructor than `Top label: Fastest`. The Obsidian `question::answer` citation is real syntax but irrelevant here.
- **Revised:** Keep the keyword and make it introduce a list; no inference. Matching: `Match:` then bullets `- L1 -> 1 ns` (accept `→`; split on the first arrow with spaces around it, so `p->x` in a prompt survives). Distractors: `Distractors:` then bullets. Categorization: `Category: Hardware` then bullets. Ordering: `Order:` then an ordered list, any numbering accepted (`1.` repeated, or `1)`); `Top label:`/`Bottom label:` stay as lines. A paragraph line followed by a list renders correctly on GitHub. Example:

11. Match each level to its latency.
    Match:
    - L1 -> 1 ns
    - DRAM -> 100 ns

    Distractors:
    - 1 s

13. Order from fastest to slowest.
    Top label: Fastest
    Order:
    1. L1
    2. DRAM

### named-open-response: Give essay and file upload a word, keeping `____` as an alias

- **Verdict:** revise · **priority:** low · **breaking:** no
- **Problem:** `____` (essay) and `^^^^` / `^^^^ pdf, zip` (upload) are ASCII art a newcomer has to look up. `____` is a thematic break in CommonMark, so GitHub draws a rule; `^^^^` is literal carets. In markdown.quiz.md the type list is `^^^^ pdf, zip  docx`, mixing comma and space separators.
- **Proposal:** Name the type where it cannot be inferred: either a class in the attribute block, `{.essay}` / `{.upload types="pdf,zip" max_files=3}`, or keyword lines in the style the extensions already use (`Essay`, `Upload: pdf, zip`). `____` is arguably intuitive (a line to write on) and is text2qti's, so keep it as a permanent alias; `^^^^` is the weaker one to keep. md2qti does the former with `{type=essay}` / `{type=file}`; examark tags the question line with `[Essay, 10pts]`. Low priority: this is taste more than a defect.
- **Inspired by:** md2qti `{type=essay}` (https://github.com/tpavlic/md2qti); examark `[Essay, 10pts]` tags (https://github.com/data-wise/examark)

Before:

````text
9.  Upload your patch.
^^^^ pdf, zip
````

After:

````text
9. Upload your patch. {.upload types="pdf, zip"}
````

- **Auditor:** Facts check out: `____` is a CommonMark thematic break (pattern `___+`), `^^^^ pdf, zip  docx` is in markdown.quiz.md and the parser normalises commas and spaces, md2qti uses `{type=essay}`/`{type=file}`, and examark's tags are confirmed (`[Essay, 10pts]`). But `{.essay}` / `{.upload types="pdf, zip"}` is Pandoc class syntax, the least instructor-friendly option offered, and it is the one shown in the example.
- **Revised:** Keep `____` as the canonical essay marker (a line to write on; it is text2qti's and reads well). Replace `^^^^` with a keyword line in the existing family: `Upload:` (any type) or `Upload: pdf, zip`, with `Max files: 3` as a settings line. `^^^^` stays as a legacy alias. No brace or class syntax. Example:

9. Upload your patch.

   Upload: pdf, zip

### one-comment-syntax: Make `<!-- -->` the only comment form and never ship comments to students

- **Verdict:** accept · **priority:** medium · **breaking:** yes
- **Problem:** Three comment forms are read: `<!-- -->`, `% a text2qti comment`, and `COMMENT` ... `END_COMMENT`. Only the HTML form is hidden when the file is viewed on GitHub; the other two show as text. docs/format.md also documents a trap: a comment "indented into a question's text is part of that text and reaches students' browsers, unseen on the page but there in its source", so a commented-out answer hint inside a question leaks.
- **Proposal:** Document only HTML comments; keep `%` and `COMMENT` in legacy mode and let `migrate` rewrite them. Strip HTML comments from rendered question text by default (or at least warn), with an opt-in to pass them through. This becomes more important with nested answers, where most content is indented. The stripping is a behaviour change to output bytes, so it conflicts with byte-for-byte parity with the Go reference and should be 2.0-only.
- **Inspired by:** HTML comments are the only comment form CommonMark/GFM hides; mkdocs-quiz uses `<!-- mkdocs-quiz intro -->` comments as markers (https://github.com/ewels/mkdocs-quiz)

Before:

````text
% a text2qti comment
COMMENT
2.  Nor is this one in the quiz.
END_COMMENT
````

After:

````text
<!-- a note -->
<!--
2. Nor is this one in the quiz.
-->
````

- **Auditor:** Verified: three comment forms are read (parse.rs lines 348-376), docs/format.md documents that an indented comment reaches students' browsers, and mkdocs-quiz does use HTML comment markers. Stripping is the right default and matters more once answers are nested. The README confirms the byte-for-byte Go comparison (scripts/compare-with-go.sh), so making this 2.0-only is correct. Implementation notes: drop comment nodes in the Markdown renderer rather than by regex on the source, so `<!-- -->` inside a code block or code span in a prompt (an HTML question) survives; and with nested content the 'starts a line' rule must allow leading indentation.

### blanks-and-variables: Keep `[[blank]]`, but stop using backticks for formula variables

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** Blanks are `[[64]]`, `[[~2: config.py]]`, `[[contains: hits]]`, `[[regex: p]]`, `[[select: *LRU | FIFO]]`. `[[...]]` is wiki-link syntax in Obsidian and GitHub wikis, so answers show as links there. Separately, formula variables are named in the prompt with a code span (``when F=`F` and n=`n` ``), which collides with real code: a formula question about a loop over `n` cannot show `n` as code.
- **Proposal:** Keep `[[...]]`: it is compact, already documented, renders as harmless literal text on GitHub, and the alternatives are worse (Anki's `{{c1::answer::hint}}` and Obsidian's `{{answer}}` collide with the `{{ .Vars.name }}` front-matter templates; `==answer==` is highlight syntax). Document the wiki-link caveat and an escape for a literal `[[`. For formula variables use a distinct placeholder such as `{F}` or `[[=F]]`, keeping the backtick form in legacy mode. Optionally let a blank list alternatives, `[[LRU | least recently used]]`, to mirror several `=` lines.
- **Inspired by:** Anki cloze `{{c1::Canberra::city}}` (https://docs.ankiweb.net/editing.html); Obsidian spaced-repetition cloze `==x==` / `{{x}}` (https://github.com/st3v3nmw/obsidian-spaced-repetition)

Before:

````text
10. What is the speedup when F=`F` and n=`n`?
````

After:

````text
10. What is the speedup when F={F} and n={n}?
````

- **Auditor:** Keeping `[[...]]` is right, and the Anki and Obsidian syntaxes cited are correct. The formula-variable half should be rejected. `{F}` collides with LaTeX groups in the same prompt (`$\frac{F}{n}$` contains `{F}` and `{n}`) and with the researcher's own attribute braces. More important, backticks are not a quiztext invention: Canvas New Quizzes itself asks authors to name formula variables in backticks, while Classic uses `[x]` (https://community.canvaslms.com/docs/DOC-26389), so the current syntax is what Canvas instructors already know. The collision described is real but narrow: only a code span that is exactly a declared variable name. `[[LRU | least recently used]]` needs care: regex blanks already contain `|` (markdown.quiz.md) and `select:` uses it for options.
- **Revised:** Keep `[[...]]` and document the wiki-link caveat (GitHub wikis, Obsidian) and the existing escape (a code span, as in gem5.quiz.md's `[[not a blank]]`). Keep backtick formula variables. Add one escape for showing a declared name as code without substitution (a backslash inside the span, or double backticks) and have `check` warn when a code span equals a declared variable in a question that also contains code blocks. Alternatives in a blank only for plain blanks, never `regex:` or `select:`, and only if Canvas's per-blank model supports several accepted answers.
- **Factual errors found:** The proposal presents the backtick variable form as an oddity of this tool; it mirrors Canvas New Quizzes' own authoring syntax.

### readable-formula: Make formula declarations self-describing

- **Verdict:** revise · **priority:** low · **breaking:** no
- **Problem:** `Formula: 1 / (1 - F + F / n)`, `Var: F [0, 1] 2`, `Answers: 5 +- 1%`. The trailing `2` on `Var:` is a positional decimal-places count, and `Answers: 5` means "generate five solutions", which reads like "the answer is 5". `Answers: 3 sci` adds another bare word.
- **Proposal:** Reuse the answer marker for the formula and name the positional parts: `= 1 / (1 - F + F/n) +- 1%`, `Var: F from 0 to 1 (2 decimals)` or `F = [0, 1] dp 2` consistent with numeric answers, and `Solutions: 5`. Keep the old lines as aliases. This is a readability change only; the model does not change.
- **Inspired by:** jupyterquiz named `precision` / `range` keys rather than positional values (https://github.com/jmshea/jupyterquiz)

Before:

````text
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
Answers: 5 +- 1%
````

After:

````text
= 1 / (1 - F + F / n) +- 1%
Var: F = [0, 1] dp 2
Var: n = [1, 100] dp 0
Solutions: 5
````

- **Auditor:** The readability complaints are fair and verified: VAR_RE takes an optional trailing digit as decimal places, and `Answers: 5` is a count (default 10, range 1-200). But moving the formula onto `=` with a trailing `+- 1%` is ambiguous with the expression grammar, where `a +- 1` is a valid expression (a plus negative one), and it reintroduces type inference on `=`. `Var: F = [0, 1] dp 2` reads as assignment and reuses `dp`, which on answers means the precision of the response, not of generated values.
- **Revised:** Keep `Formula:` as its own keyword. Name the positional parts: `Var: F from 0 to 1, 2 decimals` (accept the old `F [0, 1] 2`), `Solutions: 5` in place of `Answers: 5`, and `Tolerance: 1%` (or `± 1%`) and `Scientific: true` as their own lines. Old spellings stay in legacy mode. Example:

Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100, 0 decimals
Solutions: 5
Tolerance: 1%

### include-as-link: Write includes as Markdown links, relative to the including file

- **Verdict:** revise · **priority:** low · **breaking:** no
- **Problem:** `Include: bank/caches/amat.question.md` is resolved from the root directory (`-C`), while "relative links in a question file are relative to it, not to the quiz". Two path rules in one format, and the include is dead text on GitHub.
- **Proposal:** Accept a link as the include target, `Include: [AMAT](bank/caches/amat.question.md)`, so GitHub and editors can follow it, and resolve it relative to the including file like every other link, keeping a leading `/` for root-relative. The bare-path form keeps working. Changing the base of bare relative paths is breaking; either keep them root-relative with a deprecation warning or let `migrate` rewrite them. Alternatives seen elsewhere are tool-specific and not rendered by GitHub: mdBook's `{{#quiz ../quizzes/x.toml}}`, MyST `{include}`, Obsidian `![[file]]`.
- **Inspired by:** mdbook-quiz `{{#quiz path}}` (https://github.com/cognitive-engineering-lab/mdbook-quiz); Obsidian embeds (from memory)

Before:

````text
Include: bank/caches/amat.question.md
Include: /bank/order.question.md
````

After:

````text
Include: [AMAT](bank/caches/amat.question.md)
Include: [Ordering](/bank/order.question.md)
````

- **Auditor:** The two path rules are real (README: `-C` is what `Include:` paths and `/` links are relative to; docs: links in a question file are relative to it). A clickable link is a small but genuine gain. As written, though, it creates a third rule: the bare form resolves from the root and the link form from the including file, so the same path means two things depending on brackets. On GitHub a leading `/` is repository-root-relative, which only matches `-C` when the root is the repository root; say so.
- **Revised:** In 2.0 every path (includes, links, images) is relative to the file that contains it, and a leading `/` means the root (`-C`). `Include:` accepts either a bare path or a Markdown link, with the same resolution. 1.x files keep root-relative bare includes under the version switch, and `migrate` rewrites them. Document that `/` links work on GitHub only when the root is the repository root.

### headings-and-stimulus: Let headings and top-level prose be sections and text regions

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** Text regions need key lines, `Text title:` and `Text:`, plus an `Id:`; a question title is a separate `Title: Levels` line; and any other line is an error ("A line that matches no marker is an error"). A file therefore cannot have headings or connecting prose, which is what makes a Markdown document navigable in GitHub's outline and editor folding.
- **Proposal:** `## Heading` before a question is its title (replacing `Title:`, and carrying attributes: `## Predictors {points=0.5}`); a heading followed by prose and no answers is a text region (stimulus), as md2qti does with `{type=text}`. Trade-off, and it is a real one: today's strictness catches typos, and accepting free prose means a mistyped marker could silently become text shown to students. Mitigate with the nested layout (answers are indented, prose is at column 0), a lint in `check` for lines that look like near-miss markers, and requiring a heading to open a text region. If the owner values strictness above outline support, keep `Title:` and `Text:` and skip this one.
- **Inspired by:** md2qti `## Formulas {type=text}` and `## 1. Title (points: 1) {type=mc}` (https://github.com/tpavlic/md2qti); quizdown question headings; MyST exercise/solution directives with labels (https://ebp-sphinx-exercise.readthedocs.io/en/latest/syntax.html)

Before:

````text
Title: Levels
1.  Which level is closest to the core?

Text title: Reference
Text: Use the latency table for the next two questions.
````

After:

````text
## Levels

1. Which level is closest to the core?

## Reference

Use the latency table for the next two questions.
````

- **Auditor:** md2qti's `## 1. Title (points: 1) {type=mc}` and `## Formulas {type=text}` are confirmed, but md2qti makes the heading the question and states the type explicitly. This proposal instead infers the role of a heading from what follows: a question title if a question follows, a text region if prose and no answers follow. `## Part 2`, an intro paragraph, then three questions is exactly what instructors will write, and it is unclear whether that is a stimulus, a title for question 1 only, or a section. A text region also still needs its `Id:` (check_question errors without one), which the example drops. The researcher's own caveat about losing the unrecognized-line error stands.
- **Revised:** No inference. (a) `## Heading` between questions is a section label only: allowed, exported as nothing (and the natural home for groups later). (b) A text region is opened explicitly by `## Text: Reference`; its body is column-0 Markdown up to the next question or heading, and it keeps its `Id:` line. (c) Question titles stay on `Title:` with the other settings lines. (d) Any other column-0 prose remains an error. Example:

## Part 1

Title: Levels
1. Which level is closest to the core?
   - (x) L1
   - ( ) DRAM

Id: 1502689
## Text: Reference

Use the latency table for the next two questions.
- **Factual errors found:** md2qti does not infer text regions from the absence of answers; it requires `{type=text}`. The 'after' example omits the `Id:` that the current tool requires for every text region.

**Missed, per the auditor:**

- Heading-per-question layout was never compared head to head with nested list items. md2qti (`## 1. Title (points: 1) {type=mc}`), PyPI quizmd (`##` blocks) and quizdown put each question under a heading with its body at column 0. That removes hanging indents for multi-paragraph prompts and code blocks, the hardest part of the current format for non-programmers, at the cost of heavier one-line questions. This is the main structural decision for 2.0 and should be prototyped on gem5.quiz.md and markdown.quiz.md before choosing.
- Open edX's simple problem editor is the closest prior art for an instructor-facing answer syntax and was not cited: `( )`/`(x)` for single choice, and (from my memory, not confirmed by search) `[ ]`/`[x]` for checkboxes, `= ` for numeric and text input with `+-` tolerance, `>>question<<`, `||hint||`. The parentheses form was confirmed in the Open edX docs (https://edx.readthedocs.io/projects/open-edx-building-and-running-a-course/en/open-release-ficus.master/course_components/create_problem.html).
- Canvas's own authoring conventions should be a named input to the design: New Quizzes uses backticks for formula variables and Classic uses `[x]` (https://community.canvaslms.com/docs/DOC-26389). Where quiztext already matches what instructors type in Canvas, changing it costs familiarity.
- One escaping rule for the whole format. Every 2.0 marker (`- [x]`, `- (x)`, `= `, `> Correct:`, `[[`, `Key:` lines) can appear as genuine prompt content. The spec needs a single rule (a backslash before the marker, plus 'never inside code spans or fences') and `check` warnings for look-alikes. The researcher handled this per suggestion or not at all.
- An explicit indentation and tab policy: which indents are accepted, how tabs expand (parse.rs has expand_tabs), and that meaning never depends on being one space short of the CommonMark content column. Without it, nested answers will fail in ways instructors cannot see.
- Where machine-written data lives. `Id:` lines hold Canvas item ids that a sync tool writes back; they are noise to an instructor. A reserved HTML comment (for example `<!-- quiz: id=1502689 -->`), invisible on GitHub, would keep them out of the prose, but it must be defined together with the comment-stripping rule so it is not treated as an ordinary comment.
- A readable points shorthand on the question line, as the peers have: md2qti `(points: 1)`, examark `[2pts]`. `1. Explain write-back caching. (2 points)` is the most common setting and reads as plain English.
- A machine-readable side of the format beyond a front-matter schema: a written grammar, a conformance fixture set, and a JSON export of the parsed quiz (`quiztext ast --json`) with its own JSON Schema, so other tools can consume or generate quizzes without re-implementing the parser. The owner asked for machine- and human-readable definitions; only the human side was addressed.
- Dialect selection must be explicit and whole-file. Several proposals reuse characters with new meanings (`-` bullets vs incorrect feedback, `*`, `=`), so mixed or auto-detected dialects would misparse silently. State that a file is 1.x or 2.0 by a version key, mixing is an error, and question files inherit the dialect of the including quiz or declare their own.
- Name collision is worse than reported: the PyPI `quizmd` package is now at 2.4.x (https://pypi.org/project/quizmd/), so 'quizmd 2.0' is an existing, different release there. npm `quizmd` 0.0.7 (last modified 2022-10-21) and the crates.io 404 are confirmed.
- ` ```item ` blocks and question settings are 'always YAML' in docs/format.md. With `---toml` front matter decided, say whether item blocks may also be TOML (for example ` ```item toml `) or stay YAML only, so the metadata story is consistent.

## Interoperability targets


### interop-01-neutral-model: Make the internal model neutral; turn the Canvas New Quizzes shape into one exporter

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** crates/quiztext/src/model.rs describes itself as "a quiz as Canvas's New Quizzes API describes it". Each Item carries an untyped `entry` map (`interaction_type_slug`, `item_body`, `interaction_data`, `scoring_data`) and bodies are already rendered HTML. Both QTI writers therefore reverse-engineer Canvas JSON, and any new target (Moodle XML, GIFT, print) would have to do the same. Canvas-only concepts (`BankEntry`, `Stimulus` that "can only be added in Canvas", `scoring_algorithm` names) leak into every exporter. The parser's own `Quiz`/`Question` structs are much closer to a neutral model but are thrown away by `build`.
- **Proposal:** Define a typed, versioned neutral model (serde structs plus a published JSON Schema) and make `canvas-new-quizzes` an exporter beside `qti12-canvas`, `qti21`, etc. Minimum contents, derived from what QTI 2.x, Moodle XML, GIFT and print each need: (1) quiz: title, description (source markup, not only HTML), sections, defaults (points, shuffle), delivery hints (time limit, attempts, one-at-a-time) and a namespaced per-target extension map; (2) item: stable id, title, type enum, prompt as source Markdown with math kept as TeX spans, points, tags/outcomes, general/correct/incorrect feedback, grader notes; (3) per-type response declarations: choices with per-choice credit fraction and feedback; text answers with match mode (exact, case-sensitive, contains, regex, edit distance); numeric answers as exact / tolerance (abs or %) / range / precision with optional unit; pairs, categories, ordering, blanks (each a nested response); formula as expression + variables + sample count + seed; essay/upload constraints; (4) passages (shared stimulus) with child items; (5) pools (pick N of M); (6) assets (referenced files with paths and media types); (7) an `extensions` map per target for things with no neutral form (hot spot, `quiz_settings`). Keep reading the old `name.quiz.yml` Canvas shape as an import format. Trade-off: this is the largest change and ends byte-for-byte parity with the Go reference for `build` output; QTI output parity can be kept as a regression test.
- **Inspired by:** QTI 2.1 responseDeclaration/interaction split; Moodle XML answer fraction model (https://docs.moodle.org/en/Moodle_XML_format); R/exams one-source-many-targets design (https://www.r-exams.org/intro/elearning/)

Before:

````text
entry_type: Item
entry:
  interaction_type_slug: choice
  item_body: "<p>Which level is closest?</p>"
  interaction_data: {choices: [...]}
  scoring_data: {value: "<uuid>"}
  scoring_algorithm: Equivalence
````

After:

````text
- id: closest-level
  type: multiple_choice
  prompt: {markdown: "Which level is closest to the core?"}
  points: 1
  choices:
    - {id: a, text: L1, credit: 1}
    - {id: b, text: DRAM, credit: 0}
````

- **Auditor:** The diagnosis is correct. model.rs calls itself 'a quiz as Canvas's New Quizzes API describes it', Item.entry is an untyped map, and both QTI writers read Canvas strings back out of it (v12.rs and v21.rs switch on 'TextEquivalence', 'TextCloseEnough'). Three details are wrong. (1) `prompt: {markdown: "..."}` as a bare source string cannot work: docs/format.md says relative links in a question file are relative to that file, so a string detached from its origin can no longer be resolved; the same applies to file:/page: links and `{{ .Vars }}`. (2) Giving up byte parity for `build` is unnecessary. If canvas-new-quizzes becomes an exporter, `build` output from that exporter can and should stay byte-identical to the Go reference, because name.quiz.yml is what canvas-sync consumes. (3) Publishing a JSON Schema for the neutral model in 2.0 freezes a second public format before a third exporter has tested it. Also, an `extensions` map plus a namespaced verbatim block are two escape hatches for the same job.
- **Revised:** Stage it. Step 1 (2.0): promote the parser's existing Quiz/Question structs to a typed internal IR. Prompts, choices and feedback are held as a parsed inline/block tree with math spans and already-resolved link targets (origin file recorded), not as a source string. compile.rs becomes the `canvas-new-quizzes` exporter from that IR; its output is the legacy name.quiz.yml and the Go byte-parity test is kept as that exporter's regression test. Step 2: port the QTI 1.2 and 2.1 writers to read the IR instead of Canvas JSON (keep golden files). Step 3: only after a third exporter (print or Moodle) exists, publish the IR as versioned JSON with a schema, marked unstable until then. Contents as the researcher listed, with these changes: credit stored as points or an exact rational, not a float percentage (see interop-09); one escape hatch only (the ```item block tagged with a target); name.quiz.yml remains readable as input only through that verbatim path. Example IR dump:
- id: closest-level
  type: multiple_choice
  points: 1
  prompt: [{text: "Which level is closest to the core?"}]
  choices:
    - {key: a, credit: 1, text: [{text: L1}]}
    - {key: b, credit: 0, text: [{text: DRAM}]}
- **Factual errors found:** 'ends byte-for-byte parity with the Go reference for build output' is not a necessary consequence. The other claims about model.rs check out.

### interop-02-target-order: Fix an explicit export roadmap: Canvas QTI 1.2, Moodle XML, print, QTI 2.1/2.2, GIFT, then the rest

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Today there are two outputs, `quiztext qti` (QTI 1.2 in Canvas New Quizzes dialect) and `--qti-version 2.1`, and docs/format.md itself says "Canvas imports QTI 2.1 poorly". Generic QTI 2.1 has few faithful consumers among mainstream LMSs, so the second target buys little for an ordinary instructor, while Moodle and paper exams are not served at all.
- **Proposal:** Recommended order, with reasons. Tier 1: (a) keep QTI 1.2 Canvas New Quizzes; (b) add QTI 1.2 Canvas Classic dialect (what text2qti emits; Instructure has set no retirement date for Classic Quizzes, so many sites still use it); (c) Moodle XML, which Moodle's docs call the recommended import format and which covers multichoice, truefalse, shortanswer, numerical, matching, essay, description and cloze; (d) printable output with an answer key (LaTeX exam class and/or HTML/Typst), the only target every instructor can use. Tier 2: QTI 2.1 hardened and validated against the XSD, with a 2.2 flavour (TAO, OpenOlat, Inspera are the realistic consumers; from memory); GIFT export for simple types; Common Cartridge wrapper around the QTI 1.2 output. Tier 3: QTI 3.0 (mostly a mechanical re-serialisation of the 2.x item model to qti-kebab-case elements; from memory, and I found no evidence Canvas accepts 3.0); Kahoot .xlsx (multiple choice only, max 4 answers, 120-char questions, 75-char answers, fixed time limits per Kahoot's support page); Open edX OLX; Blackboard/D2L via their QTI or CSV dialects. Not worth building: Gradescope (search found no question import for Online Assignments at all), H5P Question Set (JSON-in-zip tied to library versions, weak scoring model; from memory), Google Forms (no native file import; only reachable through the Forms API or Apps Script, which means credentials and network access that a compiler should not own; at most emit a script or JSON for the user to run).
- **Inspired by:** R/exams exams2moodle/exams2canvas/exams2nops; text2qti solutions export to PDF/HTML (https://github.com/gpoore/text2qti); Moodle import docs (https://docs.moodle.org/en/Import_questions); Kahoot import (https://support.kahoot.com/hc/articles/115002812547); Canvas QTI versions (https://community.instructure.com/en/kb/articles/664245-faq-new-quizzes)

Before:

````text
quiztext qti --qti-version 2.1 caches.quiz.md -o caches.zip
````

After:

````text
quizmd export caches.quiz.md --to canvas        # QTI 1.2, New Quizzes dialect
quizmd export caches.quiz.md --to canvas-classic
quizmd export caches.quiz.md --to moodle -o caches.xml
quizmd export caches.quiz.md --to pdf --key
quizmd export caches.quiz.md --to qti21
````

- **Auditor:** Having a roadmap is right and print is correctly near the top, but several facts and the CLI example need fixing. (a) QTI 2.1 is undersold: Blackboard Learn documents QTI 2.1 package import and export (true/false, multiple choice, fill-in-the-blank, essay, and multiple answer on the older page; into pools/banks). So the existing 2.1 writer is the cheapest route to Blackboard, and Common Cartridge is not needed first. (b) Canvas Classic dialect as Tier 1 is weak. Instructure has no vendor end-of-life date (confirmed), but institutions are disabling Classic creation on their own schedules (one memo cites May 2026, one district plans summer 2027), and Canvas already imports QTI 1.2 into either engine. Building a second Canvas dialect for a shrinking target ranks below Moodle and print; its one real advantage is question groups. (c) `--to pdf` makes a compiler depend on a TeX toolchain. text2qti itself writes Pandoc Markdown/HTML and only produces PDF if Pandoc and LaTeX are installed (verified in its README). (d) The Moodle type list comes from an outdated docs page; see factual errors. (e) Removing `quiztext qti` outright breaks scripts without need.
- **Revised:** Order: (1) Canvas QTI 1.2 New Quizzes (keep). (2) Print: emit self-contained HTML and Pandoc Markdown or LaTeX source, student copy and answer key; PDF only by shelling out to an installed pandoc/typst, as text2qti does. (3) Moodle XML, mapping to the full core type set (multichoice single/multi, truefalse, shortanswer, numerical, match, essay, description, cloze or gapselect for blanks, ordering where available) after checking the current exporter source rather than the wiki page. (4) QTI 2.1 hardened and XSD-validated, documented as the Blackboard/TAO/OpenOlat path, with a per-consumer smoke test. (5) Canvas Classic dialect only if question groups are wanted for Canvas. (6) GIFT, Common Cartridge, QTI 3.0 and Kahoot on demand. Not building Gradescope, H5P or Google Forms is agreed. CLI: add `quizmd export --to <target>` and keep `qti [--qti-version]` as an alias for at least one major version:
quizmd export caches.quiz.md --to canvas -o caches.zip
quizmd export caches.quiz.md --to print --key -o caches-key.html
quizmd export caches.quiz.md --to moodle -o caches.xml
quizmd export caches.quiz.md --to qti21 -o caches.zip
- **Factual errors found:** 'Generic QTI 2.1 has few faithful consumers among mainstream LMSs' is wrong for Blackboard (https://help.blackboard.com/node/29076, https://help.anthology.com/blackboard/instructor/en/assessments/questions/reuse-questions/qti-packages.html). The Moodle XML type list is incomplete: the wiki page lists only the old types, but Moodle XML round-trips every core question type, including calculated, drag-and-drop into text, select missing words and (from memory, Moodle 4.4+) ordering; I could not confirm the 4.4 detail on the web in this run. Kahoot's 120/75 limits are confirmed by Kahoot's own pages, though older templates say 95/60; allowed time limits are 5/10/20/30/60/90/120 (sources differ on 90). The text2qti, Gradescope and Google Forms claims match what I found. The Classic 'no retirement date' claim is correct at vendor level.

### interop-03-import-and-migration: Add `import` (GIFT, Aiken, Moodle XML, Canvas QTI 1.2, legacy quiz.yml) and a canonical writer that doubles as the 2.0 migration tool

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** The tool only reads its own text format and the Canvas-shaped `name.quiz.yml`. There is no way to bring an existing Moodle or Canvas question bank into the format, and no writer that emits `.quiz.md`, so any 2.0 syntax break has no automated migration path.
- **Proposal:** Build one pretty-printer from the neutral model back to canonical `.quiz.md`. With it: `quizmd fmt` normalises files, `quizmd migrate` reads 1.x syntax and writes 2.0, and each importer is just a reader into the model. Import order by value and effort: text2qti/1.x (already parsed), Aiken and GIFT (small line grammars, large installed base of Moodle banks; syntax from memory), Canvas QTI 1.2 export zips (lets instructors pull existing quizzes out of Canvas; the dialect is already known from the writer), Moodle XML, then generic QTI 2.1. Imports are lossy by nature: report what was dropped with the same diagnostic codes as exports. Trade-off: importers are a maintenance surface; cap scope to the question types the text format can express and put the rest in a verbatim block.
- **Inspired by:** pandoc reader/writer architecture; Moodle GIFT and Aiken formats (https://docs.moodle.org/en/Import_questions); gofmt/rustfmt

Before:

````text
(no import command; `quiztext qti` also takes `name.quiz.yml`)
````

After:

````text
quizmd import bank.gift -o bank.quiz.md
quizmd import canvas-export.zip -o midterm.quiz.md
quizmd migrate old/*.quiz.md        # 1.x syntax -> 2.0
quizmd fmt quizzes/*.quiz.md
````

- **Auditor:** The goal is right: 2.0 needs an automated migration and a formatter. The mechanism is wrong. A printer from the neutral model back to text destroys everything the model does not hold: `%` comments, `<!-- -->` and COMMENT blocks (docs/format.md shows these holding whole questions 'set aside for next term'), `Include:` lines (the model has them expanded), `{{ .Vars.x }}` templates in front matter, question numbers, blank lines and layout. Running that `migrate` over a real course repository would silently delete parked questions and inline every question bank. Separately, five importers rated 'high' is scope creep for a release whose aim is syntax cleanup. Importers are lossy and each is a permanent maintenance surface; only the 1.x reader is needed for 2.0. 'Put the rest in a verbatim block' also does not work for GIFT or Moodle sources, because the verbatim block holds Canvas item YAML.
- **Revised:** Split it in two. (A) High priority, 2.0: `quizmd migrate` and `quizmd fmt` work on a lossless line-level syntax tree (each line keeps its marker, text, comments and blank lines; includes stay as Include lines) and rewrite only the constructs that changed. Test: migrate, then compile, gives the same `build` output as the 1.x file; `fmt` is idempotent; comments and includes survive. (B) Later, on demand: `quizmd import` as readers into the IR plus a separate model-to-text writer (which may legitimately be lossy), in the order Canvas QTI 1.2 export zips, GIFT/Aiken, Moodle XML. Each import reports dropped features with the capability-matrix codes, and unsupported items become a commented-out stub with a diagnostic, not a Canvas verbatim block.
quizmd migrate --check old/*.quiz.md   # report what would change
quizmd migrate --write old/*.quiz.md   # in place, comments and includes kept
quizmd fmt quizzes/*.quiz.md
- **Factual errors found:** 'The tool only reads its own text format and the Canvas-shaped name.quiz.yml' is correct. The claim that one model-to-text printer gives migration is the flaw.

### interop-04-capability-matrix: Publish a per-target capability matrix and let `check` validate against chosen targets

- **Verdict:** accept · **priority:** high · **breaking:** no
- **Problem:** Loss is reported only at export time and only for two targets: "What a version cannot express is a warning, never an error", with codes such as `UnsupportedQuestionType`, `AnswerApproximated`, `RegexUnsupported`, `UploadLimitDropped`. An author cannot ask up front whether a quiz will survive Moodle or print, and more targets will multiply the silent approximations (e.g. categorization has no Moodle XML core type, Kahoot has only 4 short choices, GIFT has no ordering).
- **Proposal:** Keep one table in code (feature x target -> exact | approximated | dropped, with a reason) and generate both the docs and the diagnostics from it. Add `quizmd check --target moodle,canvas` so authors see losses before exporting, and an optional front-matter `targets:` list that makes `check` and CI enforce them. Keep `--strict`, and add a level that also fails on approximations. This also gives a principled answer to which syntax belongs in the core format: features exact in at least two or three major targets are core; the rest live behind target extensions.
- **Inspired by:** pandoc format/extension tables; caniuse; existing quiztext Diagnostic codes

Before:

````text
warning: quiz.yml: item 3: left out a hot-spot question, which QTI 2.1 cannot hold
````

After:

````text
---
title: Caches
targets: [canvas, moodle, pdf]
---

$ quizmd check caches.quiz.md
caches.quiz.md:41: question 12 (categorization): moodle has no such type; would export as matching [approximated]
caches.quiz.md:19: question 7 blank 3 (~2 edit distance): moodle matches exactly [approximated]
````

- **Auditor:** Sound and implementable. It builds on the existing Diagnostic codes and `--strict` (README: `--strict` refuses only omitted items, so a stricter level for approximations is a real gap). One table that generates both the docs and the diagnostics removes the drift between docs/format.md's two QTI tables and the code. `targets:` in front matter works under both YAML and `---toml`. Two points to keep straight: question files have no front matter, so the target list must come from the including quiz or the command line; and `check` should validate every target block's keys regardless of which targets are listed. The 'core = exact in two or three targets' rule is a reasonable heuristic, not a hard rule (fuzzy match and formula are Canvas-strong features worth keeping in core).
- **Factual errors found:** 'Categorization has no Moodle XML core type' is true only as an exact match; drag-and-drop into text or matching are approximations. 'GIFT has no ordering' is correct from memory.

### interop-05-stable-ids: Separate author-stable question ids from Canvas item ids

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** `Id: 1502689` before a question means "the Canvas item it is", and identifiers in exports are otherwise generated from position/content ("quiztext generates the item structure, the identifiers"). Reordering or editing a question changes its exported identifier, which breaks re-import/update semantics everywhere: QTI item `identifier`, Moodle `idnumber`, Common Cartridge resource ids, item-bank deduplication. A numeric Canvas id is also meaningless to every other target.
- **Proposal:** Give `id` a neutral meaning: an optional author-chosen slug, unique within the quiz, used to derive every exported identifier (QTI ident, Moodle idnumber, file names in a 2.1 package). When absent, derive a deterministic id from content as today and have `check` warn on duplicates. Move the Canvas item number to a target key. Breaking for files that use `Id:` for Canvas items and stimuli; `migrate` rewrites `Id: 1502689` to `canvas.id: 1502689`.
- **Inspired by:** QTI assessmentItem identifier; Moodle idnumber; Open edX url_name

Before:

````text
Id: 1502689
Title: Levels
1.  Which level is closest to the core?
````

After:

````text
---
id: cache-levels
canvas: {id: 1502689}
---
Title: Levels
1.  Which level is closest to the core?
````

- **Auditor:** The problem is real and I confirmed it in code: qti/v12.rs derives the assessment ident from hash_id(title) and each item ident from hash_id(ident + index), so reordering questions or renaming the quiz changes every exported identifier. The proposed syntax is a regression. It turns the one-line `Id: 1502689` into a four-line YAML block with a flow mapping (`canvas: {id: 1502689}`), which is exactly the syntax non-programmers struggle with. Worse, redefining the existing `Id:` line is a silent-failure trap: an unmigrated 1.x file still parses and the Canvas number quietly becomes a slug. The proposal also omits the quiz-level id, which is equally unstable because it is derived from the title, and ignores that `Id:` is currently mandatory for text regions.
- **Revised:** Do not reuse the `Id:` spelling for a new meaning. Keep line syntax, one line each, beside Title: and Points::
Key: cache-levels            (author slug: letters, digits, dashes; unique in the quiz including included files; `check` errors on duplicates)
Canvas id: 1502689           (the existing Canvas item; replaces Id:)
Title: Levels
1.  Which level is closest to the core?
In 2.0 a bare `Id:` line is an error that names the replacement ('Id: is now Canvas id:; run quizmd migrate'), so nothing changes meaning silently. Add a quiz-level `id:` (slug) in front matter and derive the assessment ident from it, falling back to the title. When `Key:` is absent, derive the item ident from the question's content hash rather than its position, so reordering is stable, and warn that editing the text changes the id. Every exporter derives its identifier from quiz id + key. `Canvas id:` matters only to the canvas-new-quizzes/API exporter and is ignored with no warning elsewhere.
- **Factual errors found:** 'Identifiers are generated from position/content' is right for QTI 1.2 item idents (title + position). Part ids inside an item come from a per-question seed in compile.rs. No error in the description of `Id:`.

### interop-06-neutral-front-matter: Split front matter into neutral quiz settings and namespaced per-target blocks

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Front-matter keys are Canvas assignment fields: `published`, `points_possible`, `grading_type`, `group`, `outcomes`, `due_at`, `unlock_at`, `lock_at`, `instructions`, `quiz_settings`. Meanwhile neutral delivery options live outside front matter as text2qti lines (`Quiz description:`, `Shuffle answers: true`, `one question at a time`), so there are two places and two syntaxes for quiz-level metadata, and nothing a Moodle or print exporter can use for time limit, attempts or instructions-on-paper.
- **Proposal:** Neutral keys at top level: `title`, `description`, `shuffle_answers`, `shuffle_questions`, `time_limit`, `attempts`, `show_correct_answers`, `one_question_at_a_time`, `points` (default per question), `language`, `tags`. Everything LMS-specific goes under a key named for the target: `canvas:` (published, due_at, lock_at, assignment group, quiz_settings, outcomes), `moodle:` (category path, penalty, answer numbering), `print:` (course, date, paper size, version count). Unknown top-level keys stay an error; unknown keys inside a target block are an error only for that exporter. Keep `Quiz title:`/`Quiz description:`/`Shuffle answers:` lines readable for text2qti compatibility but have `fmt` move them into front matter. Works unchanged under the decided YAML default and `---toml` fences. Breaking for existing front matter; mechanical to migrate.
- **Inspired by:** Quarto format-specific YAML keys (format: html: / pdf:); pandoc metadata; text2qti quiz options (https://github.com/gpoore/text2qti)

Before:

````text
---
title: Assignment 1
published: false
due_at: "{{ .Vars.a1_due }}"
group: Assignments
---
Shuffle answers: true
Quiz description: Answer every question.
````

After:

````text
---
title: Assignment 1
description: Answer every question.
shuffle_answers: true
time_limit: 30min
canvas:
  published: false
  due_at: "{{ .Vars.a1_due }}"
  assignment_group: Assignments
moodle:
  category: CMPT 101/Caches
---
````

- **Auditor:** Splitting neutral keys from per-target blocks is right and matches Quarto. Details to fix: (1) `time_limit: 30min` invents a duration micro-syntax that is a string in YAML and TOML and has no stated grammar; use a number with the unit in the key. (2) 'Unknown keys inside a target block are an error only for that exporter' means a typo in `moodle:` goes unnoticed for as long as the author only exports to Canvas; validate every known target block on every run and only skip blocks for targets the tool does not know. (3) A quiz-default `points` beside Canvas's `points_possible` (the assignment total) invites confusion; name it for what it is. (4) Keys such as attempts, show_correct_answers and time_limit are not carried by a Canvas New Quizzes QTI import, as far as I know (New Quizzes settings are set in Canvas or by API); they must appear in the capability matrix as 'dropped' for that target, or authors will believe they are applied. I could not verify this on the web in this run. (5) Renaming `group` to `assignment_group` adds a second rename on top of the move for little gain; keep the Canvas API names inside `canvas:` so the block mirrors Canvas documentation. (6) `instructions` and `description` must be declared one field. (7) `{{ .Vars.x }}` Go-template syntax survives unremarked; it is one of the odd spellings for a non-programmer.
- **Revised:** Neutral top-level keys: title, id, description (alias instructions, one field), shuffle_answers, shuffle_questions, time_limit_minutes (number), attempts (number or `unlimited`), show_correct_answers, one_question_at_a_time, cant_go_back, default_points, language, tags, targets. Target blocks `canvas:`, `moodle:`, `print:` keep each system's own field names (canvas: published, due_at, unlock_at, lock_at, group, grading_type, points_possible, outcomes, quiz_settings). All blocks for known targets are validated on every command; an unknown top-level key is still an error listing the valid keys. text2qti option lines stay readable; `migrate` moves them into front matter. Each neutral key has a capability-matrix row.
---
title: Assignment 1
description: Answer every question.
shuffle_answers: true
time_limit_minutes: 30
canvas:
  published: false
  due_at: "{{ .Vars.a1_due }}"
  group: Assignments
---
And the same in TOML:
---toml
title = "Assignment 1"
time_limit_minutes = 30
[canvas]
published = false
---
- **Factual errors found:** The list of current front-matter keys and text2qti option lines is correct (verified against docs/format.md and the parser's patterns; text2qti's README lists shuffle answers, show correct answers, one question at a time, can't go back).

### interop-07-pools-and-sections: Support question groups (pick N of M) and sections as first-class structure

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** docs/format.md: "Question groups (`GROUP`) and executable code blocks are not supported and are errors", and item banks only exist as `BankEntry` items that are "left out, with a warning". Random selection is one of the most-used LMS features and every serious target has it: Canvas Classic question groups (text2qti `GROUP` / `pick:` / `points per question:`), QTI 2.1 `selection`/`ordering` on `assessmentSection`, Moodle random questions from a category, multiple versions of a printed exam.
- **Proposal:** Accept text2qti's GROUP block as is (free compatibility) and model it neutrally as a pool: members, pick count, points each. Map to Canvas Classic groups, QTI 2.1 section selection, Moodle category plus a note (Moodle XML carries the category, not the random draw), and for print draw deterministically per version from a seed. For New Quizzes, where a file import cannot create bank-backed draws reliably (there is an open Instructure known issue about bank-linked questions in QTI exports), emit all members with a diagnostic. Add optional sections with a heading for print and QTI `assessmentSection`. Note Markdown `#` headings are a natural section syntax but conflict with nothing today, since an unknown line is an error.
- **Inspired by:** text2qti GROUP syntax (https://github.com/gpoore/text2qti); QTI 2.1 selection/ordering; Moodle question categories; Canvas known issue (https://community.instructure.com/en/discussion/655710/qti-exports-of-new-quizzes-with-questions-linked-from-a-item-bank-import-without-questions-in)

Before:

````text
GROUP            <- error today
...
END_GROUP
````

After:

````text
# Part A: Caches

GROUP
pick: 2
points per question: 1

1.  Which level is closest to the core?
*a) L1
b)  DRAM

2.  Which level is largest?
a)  L1
*b) DRAM
END_GROUP
````

- **Auditor:** Accepting text2qti's GROUP block is cheap: parse.rs already has patterns for GROUP, END_GROUP, `pick:` and `points per question:` and only raises an error afterwards, and the text2qti README confirms the syntax and defaults (pick 1, points 1, all members worth the same). Problems: (1) The stated New Quizzes fallback, 'emit all members with a diagnostic', changes the exam: a pick-2-of-10 group becomes 10 questions and the total points change. That must be a refused omission under `--strict` and a loud warning otherwise, never a quiet approximation. New Quizzes is this tool's primary target, so the feature is degraded exactly where it is used most; say so in the docs. (2) `# Part A` sections are bundled in with no semantics: do sections nest, do they scope passages, are they shuffled as units, what do `##` headings mean, and may they appear in question files? A `#` at column 0 is indeed free today, since an unmatched line is an error, but the meaning has to be specified before the marker is spent. (3) The sentence 'conflict with nothing today' is true only at column 0; indented `#` lines inside a question remain Markdown headings, which needs stating. (4) Whether GROUP may contain Include: lines is not addressed, and that is the natural way to draw from a bank.
- **Revised:** Pools: accept text2qti's block unchanged, allow Include: lines inside it, and require all members to be worth `points per question`.
GROUP
pick: 2
points per question: 1
Include: bank/caches/levels.question.md

1.  Which level is largest?
a)  L1
*b) DRAM
END_GROUP
Mapping: Canvas Classic question group; QTI 2.1 assessmentSection with selection; Moodle a category of questions plus a diagnostic that the draw must be set up in the quiz; print a deterministic draw per version from --seed; Canvas New Quizzes has no file form, so report code PoolFlattened, refused by --strict, and state in the message how many questions and points the flattened quiz has. Sections: a separate, later proposal. If adopted, only a single level, `# Heading` at column 0, flat, ending at the next `#` line or end of file, allowed only in quiz files, mapped to a QTI section and a print heading and ignored with no loss for Canvas.
- **Factual errors found:** The text2qti GROUP syntax is correct. The cited Canvas known issue about bank-linked questions in QTI exports was not re-checked by me. 'Moodle XML carries the category, not the random draw' is correct from memory.

### interop-08-asset-packaging: Package images and files into exports instead of only rewriting URLs

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** docs/format.md: "With `--base-url`, the QTI export makes relative URLs absolute; nothing is packaged into the zip." Links may be `file:alias` (needs `--file alias=URL`) or `page:slug` (needs `--course-id`). That design assumes a Canvas course where files already exist. For any other target an image must travel with the quiz: Moodle XML embeds files as base64, QTI 2.x and Common Cartridge list them as manifest resources, PDF needs the bytes, Kahoot/GIFT cannot carry them at all.
- **Proposal:** Record every local image/link as an asset in the neutral model (path relative to root, media type, hash) and give each exporter a policy: embed (Moodle base64, QTI/CC zip resources with manifest `file` entries, Canvas QTI `web_resources` with `$IMS-CC-FILEBASE$` references; the last from memory), link (`--base-url`), or fail/warn if the target cannot carry media. Default to embed for local paths. Require alt text to survive into every target. `file:` and `page:` links become a Canvas-only link scheme handled by the Canvas exporter and reported as unresolvable elsewhere. Trade-off: packages get larger and the exporter must read files, so keep the existing Renderer/LinkResolver trait boundary for the lookup.
- **Inspired by:** Moodle XML embedded files (https://docs.moodle.org/en/Moodle_XML_format); IMS content packaging manifests; pandoc --embed-resources / --extract-media

Before:

````text
![Cache hierarchy](figures/hierarchy.png)

quiztext qti --base-url https://example.edu/course/ caches.quiz.md -o caches.zip
````

After:

````text
![Cache hierarchy](figures/hierarchy.png)

quizmd export caches.quiz.md --to moodle            # image embedded as base64
quizmd export caches.quiz.md --to canvas --assets link --base-url https://example.edu/course/
````

- **Auditor:** Needed for every non-Canvas target, and docs/format.md does say 'nothing is packaged into the zip'. Corrections: (1) It is labelled non-breaking, but 'default to embed for local paths' changes what today's Canvas export contains and how relative paths behave; either keep `link` as the default for the canvas target or mark it breaking. (2) Whether a Canvas 'import as New Quizzes' migration honours images packaged in the zip with `$IMS-CC-FILEBASE$` references is asserted from memory. text2qti does this for Classic imports; I could not verify it for New Quizzes and it must be tested on a real instance before becoming a default. (3) Security: embedding means the compiler reads whatever path a quiz or included question file names; paths must be confined to the root directory (`-C`), with `..` escapes and absolute paths refused, and a size limit, or a shared question bank can pull arbitrary local files into a package sent to students. (4) Moodle XML's current mechanism is a base64 `<file name= path= encoding="base64">` element inside the text element with `@@PLUGINFILE@@/name` in the HTML; the wiki's `<image_base64>` is the legacy form. (5) Requiring alt text everywhere should be a warning first; making it an error breaks existing quizzes.
- **Revised:** Record each local image or link as an asset (path relative to root, media type, content hash). Policy per export: `--assets embed|link|error`. Defaults: `embed` for moodle, print, qti21 and common cartridge; `link` (today's behaviour, with --base-url) for canvas until embedding has been verified against a real New Quizzes import, then switch in a later minor release. Only files inside the root directory are readable; anything else is an error naming the line. Missing alt text is a warning (MissingAltText), an error under --strict. `file:` and `page:` links are resolved only by the Canvas exporter and reported as LinkUnresolvable by the others.
quizmd export caches.quiz.md --to moodle                      # figures/hierarchy.png embedded
quizmd export caches.quiz.md --to canvas --base-url https://example.edu/course/   # linked, as today
- **Factual errors found:** 'Moodle XML embeds files as base64' is true in outline, but the docs page the researcher cites describes the legacy `<image_base64>` tag, not the current `<file>` plus `@@PLUGINFILE@@` form (from memory; verify against a current Moodle export). The `$IMS-CC-FILEBASE$` claim is unverified for New Quizzes.

### interop-09-partial-credit: Express per-choice credit as a neutral fraction rather than Canvas points by letter

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** Partial credit is a settings block keyed by choice letter in absolute points: `answer_points: {b: 1, c: 0.5}` with a separate `Points: 2`, and multiple-answers scoring is `scoring: partial | all-or-nothing`. Letters break when choices are reordered, points must be kept in step with `Points:`, and the portable representation in every other format is a percentage per answer (Moodle XML `<answer fraction="50">`, GIFT `~%50%`, QTI 2.1 `mapping` entries). Negative marking for wrong selections (common in Moodle multi-answer and in QTI mappings) cannot be written at all.
- **Proposal:** Store credit per choice as a fraction of the question's points in the model, and allow it inline on the choice so it travels with the text. Keep `*` as shorthand for 100% and unmarked as 0%. Keep `answer_points` readable for one release with a deprecation warning; `migrate` converts points to percentages. Exporters that lack partial credit round to right/wrong with an `AnswerApproximated` diagnostic. The exact inline spelling should be settled with the syntax-focused reviewers; the interop requirement is only that the value be a fraction attached to the choice.
- **Inspired by:** GIFT answer weights ~%50% (from memory); Moodle XML answer fraction (https://docs.moodle.org/en/Moodle_XML_format); QTI 2.1 mapping/mapEntry

Before:

````text
---
answer_points: {b: 1, c: 0.5}
---
Points: 2
1.  Which level is closest to the core?
*a) L1
b)  L2
c)  L3
````

After:

````text
Points: 2
1.  Which level is closest to the core?
*a)      L1
b) =50%  L2
c) =25%  L3
````

- **Auditor:** Moving credit onto the choice is right: `answer_points: {b: 1}` keyed by letter does break when choices are reordered. Two things are wrong. Syntax: `b) =50%  L2` places a marker inside the choice text where instructors write real content. `=` is already the numeric-answer marker, and choices that start with `=` are plausible in any math or programming quiz (`a) = 0.5`, `b) == compares`, `c) =50% of the total`). Negative marking, cited as a motivation, has no spelling in the proposal. It also says nothing for `[*]`/`[ ]` multiple-answers choices. Model: a percentage is not neutral. Canvas New Quizzes stores absolute points per answer; 0.5 of 3 points is 16.67 percent and does not round-trip; and Moodle only accepts grades from a fixed list (100, 90, 83.333, 80, 75, 70, 66.667, 60, 50, 40, 33.333, 30, 25, 20, 16.667, 14.286, 12.5, 11.111, 10, 5, 0 and negatives), otherwise import errors or rounds to the nearest listed grade depending on an import option (from memory).
- **Revised:** Put the weight in the marker, before the letter, extending the existing `*` (which means 100%). Lines still begin at column 0 and the choice text is untouched:
Points: 2
1.  Which level is closest to the core?
*a)      L1
*50% b)  L2
*25% c)  L3
-25% d)  DRAM          (optional negative weight)
Grammar: `^(\*|[*-]\d+(\.\d+)?%[ \t]+)[a-zA-Z]\)[ \t]+`. It cannot be confused with the short-answer marker (`*` followed by whitespace), the incorrect-feedback marker (`-` followed by whitespace) or Markdown emphasis, because of the digit, the `%` and the following `x)`. Same prefix before `[*]` if weights on multiple answers are wanted; otherwise leave that to `scoring:`. Model: store credit as the number written plus its unit (percent or points) and compute points exactly; the Moodle exporter snaps to its allowed grades and reports AnswerApproximated when it has to. Keep `answer_points` readable for one release; `migrate` rewrites it, in points if the percentage would not be exact (allow `*0.5pt b)` or keep the settings key for that case). The final spelling should be settled with the syntax reviewers, with the constraint that it lives in the marker and not in the text.
- **Factual errors found:** GIFT `~%50%` and Moodle `fraction="50"` are correct (the Moodle fraction attribute is confirmed on the docs page). 'Negative marking cannot be written at all' is right for the text format, although the QTI 2.1 writer already applies negative mapping for multiple answers (v21.rs). The proposal's own after-example does not show negative marking either.

### interop-10-passages: Make text regions and stimuli a portable passage with attached questions; drop the Canvas `Id:` requirement for file exports

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** `Text title:` / `Text:` is documented as "a text region (a New Quizzes stimulus); it needs an `Id:`", and the parser errors with "a text region becomes a New Quizzes stimulus, which the API cannot create: add it in Canvas and give this region its Id: line". That is a limitation of one Canvas API, yet it blocks a plain text2qti feature for every target, even though the QTI 1.2 writer already emits `text_only_question` and 2.1 emits "an item with nothing to answer". There is also no way to say which questions belong to a passage.
- **Proposal:** Model a passage as content plus an optional list of child questions. Exports: QTI 1.2 `text_only_question`; QTI 2.1 a no-interaction item or (2.2/3.0) shared stimulus referenced by the child items; Moodle XML `description` question; print a boxed passage; GIFT/Kahoot drop with a diagnostic. Only a Canvas API sync (outside this tool) needs an existing id, so remove the error from the parser and move it to that exporter. For attachment, indent or bracket the dependent questions under the passage, or end the passage at the next section/passage.
- **Inspired by:** text2qti text regions; QTI 2.2/3.0 shared stimulus (from memory); Moodle description question type; Canvas New Quizzes stimulus

Before:

````text
Id: 99812
Text title: Passage
Text: Read the following trace before answering.
````

After:

````text
Text title: Trace
Text: Read the following trace before answering questions 4-6.

4.  How many misses occur?
=   3
````

- **Auditor:** The diagnosis is confirmed: parse.rs rejects a text region without `Id:` ('which the API cannot create'), although v12.rs already writes a Stimulus as `text_only_question` ('Canvas imports a text-only question as a stimulus'). That is an API limitation leaking into the file format, and it blocks a plain text2qti feature. The attachment proposal is not a specification: 'indent or bracket the dependent questions, or end the passage at the next section/passage' offers three incompatible designs, and the after-example shows none of them. Indenting questions is impossible in this grammar, since every marker must start at column 0 and indented lines are continuation text. In text2qti a text region is a standalone block with no attachment, so implicit attachment to all following questions would change the meaning of existing files. One more point: the id check cannot simply 'move to the exporter', because `build` output is the API input; `build` must still fail or warn there.
- **Revised:** Phase 1 (2.0, no new syntax): a text region without an id is legal. QTI 1.2 writes text_only_question, QTI 2.1 a no-interaction item, Moodle a `description` question, print a boxed passage. Only `build` for the Canvas API reports the missing `Canvas id:`, as a diagnostic refused under --strict. Phase 2 (explicit attachment, only if exporters can use it): a bracketed block in the style of GROUP, so nothing is implicit and old files keep their meaning:
PASSAGE
Text title: Trace
Text: Read the following trace before answering.

4.  How many misses occur?
=   3

5.  Which access evicts line 2?
=   7
END_PASSAGE
A passage block cannot nest and cannot sit inside GROUP in the first version. A text region outside a PASSAGE block stays a standalone region, as in text2qti.
- **Factual errors found:** The claims about the current tool are correct. QTI 2.2/3.0 shared stimulus is 'from memory' and I did not verify it. Whether a New Quizzes QTI import attaches following questions to an imported stimulus is unverified.

### interop-11-text-matching: Give text and numeric answers a complete, portable matching vocabulary (case, units, per-answer credit)

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Blank matchers are `[[answer]]`, `[[~2: answer]]`, `[[contains: x]]`, `[[regex: p]]`, `[[select: *right | wrong]]`, and short answer is `*   answer`. Case sensitivity cannot be stated, although every target has a switch for it (Moodle `<usecase>`, QTI `stringMatch caseSensitive`, Canvas algorithm variants). Numeric answers (`=   5 +- 10%`, `sig 4`, `dp 2`, `[min, max]`) have no unit, though Moodle numerical supports units and print needs them. Edit distance and regex are Canvas-flavoured: the README already lists `AnswerApproximated` and `RegexUnsupported` for QTI 2.1.
- **Proposal:** In the model, each accepted text answer carries {value, mode: exact|contains|regex|fuzzy(n), case_sensitive, credit}; each numeric answer {value | range, tolerance abs|rel, precision sig|dp, unit?, credit}. Add a per-question (and quiz default) `case_sensitive` setting and an optional unit on numeric answers. Document regex as a restricted common subset (what XSD patterns, Canvas and Moodle regex plugins can all express) and warn outside it. Keep the existing `[[...]]` spellings; they are already close to Moodle cloze and need no break.
- **Inspired by:** Moodle shortanswer usecase and numerical tolerance/unit (https://docs.moodle.org/en/Moodle_XML_format); QTI 2.1 stringMatch/patternMatch/equalRounded; Moodle cloze syntax (from memory)

Before:

````text
7.  Lines are [[64]] bytes and the file is [[~2: config.py]].

4.  AMAT in ns?
=   6 +- 0.5
````

After:

````text
---
case_sensitive: true
---
7.  Lines are [[64]] bytes and the file is [[~2: config.py]].

4.  AMAT?
=   6 +- 0.5 ns
````

- **Auditor:** The model vocabulary (mode, case_sensitive, credit; tolerance, precision) is sound and case sensitivity is a real gap: compile.rs sets `ignore_case` only on TextCloseEnough and v21.rs already emits `caseSensitive`. The inline unit is the problem. `=   6 +- 0.5 ns` adds a free-text trailing token to a line that already has trailing keywords (`sig 4`, `dp 2`) and a `%` tolerance suffix; `= 5 +- 10 %` then reads either as ten percent or as unit percent, and `= 1e3 m`, `= 3 dp` or `= 5 sig` become ambiguous. Units also do not grade portably: Canvas numeric questions accept a bare number, so a student typing '6 ns' is marked wrong, while Moodle has its own unit-grading and penalty options. A unit therefore has to be a declared setting with stated per-target behaviour. Per-answer credit on short answers is listed in the model with no syntax; that is fine, but it should be recorded as unsupported in text for now. 'A restricted common regex subset' is not definable today without a survey: Moodle core short answer only has the `*` wildcard, and regex needs a third-party question type. The after-example is also ambiguous about whether its `---` block is quiz front matter or a question settings block.
- **Revised:** Add `case_sensitive: true|false` as a question setting and as a quiz default in front matter (default false, matching today's behaviour). Add `unit:` as a question setting for numerical and formula questions, not inline:
---
unit: ns
---
4.  AMAT?
=   6 +- 0.5
Behaviour: print and the Canvas prompt show the unit after the answer box or text ('Answer in ns'); Moodle exports a `<unit>` with unit grading off; QTI appends it to the prompt. The `=` line grammar does not change. Regex stays as it is, with the existing RegexUnsupported diagnostic per target, and a documented list of constructs known to be safe (literals, classes, `?`, `*`, `+`, alternation, anchors implied). The model carries {value, mode, case_sensitive, credit} and {value|range, tolerance, precision, unit}.
- **Factual errors found:** Moodle `<usecase>`, `<tolerance>` and `<unit>` are confirmed on the Moodle XML docs page. 'Moodle regex plugins' are third-party (qtype_regexp, from memory), not core. The current syntax is described correctly.

### interop-12-tags-outcomes: Add neutral tags, learning objectives and bank category metadata per question

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** The only classification is quiz-level `outcomes:` (Canvas vendor_guids, which per model.rs "are carried in the model but no exporter writes them") and the `Title:` line. Question banks in every system are organised by metadata: Moodle `<tags>` and category paths, QTI/LOM metadata in the manifest, Canvas item-bank tags, Open edX tags. Without it an exported bank arrives as an unsorted pile, and include files (`Include: bank/caches/amat.question.md`) lose the directory structure that already encodes a category.
- **Proposal:** Allow `tags`, `objectives`, `difficulty` and `category` in question settings and as quiz-level defaults; default `category` for an included question file to its directory path. Export to Moodle `<tags>` and a `type="category"` pseudo-question, QTI manifest LOM keywords / `qtiMetadata`, Canvas QTI item metadata fields where they exist, and a margin note or nothing in print. Purely additive.
- **Inspired by:** Moodle XML tags and category pseudo-question (https://docs.moodle.org/en/Moodle_XML_format); IMS LOM metadata in QTI packages; R/exams exsection/extag metadata (from memory)

Before:

````text
Include: bank/caches/amat.question.md
````

After:

````text
---
tags: [caches, amat]
objectives: [LO3]
difficulty: medium
---
1.  What is the AMAT of this hierarchy?
=   6 +- 0.5
````

- **Auditor:** Tags are worthwhile and cheap, and Moodle `<tags>` plus the `category` pseudo-question are confirmed. The rest is speculative. `difficulty` and `objectives` have no consumer among the planned exporters: the Canvas QTI import does not create item-bank tags or outcome alignments as far as I know, and model.rs notes that even the existing `outcomes` are written by no exporter. Defaulting `category` to an included file's directory path is hidden behaviour: moving a file silently changes exported metadata, and the path is relative to `-C`, which varies per invocation. The syntax also forces a YAML block with flow sequences for what could be a single line, the same readability problem the project is trying to remove.
- **Revised:** Add only tags now, as a one-line marker beside Title: and Points:, plus a quiz-level `tags:` default in front matter that is merged with each question's own:
Tags: caches, amat
Title: AMAT
1.  What is the AMAT of this hierarchy?
=   6 +- 0.5
Comma-separated, trimmed, case-preserving; `Tags:` matches no existing pattern in parse.rs. Export: Moodle `<tags>`; QTI 2.1 manifest LOM keywords; print omits them; Canvas drops them with no warning (matrix row 'dropped'). The Moodle category is an explicit `moodle: {category: ...}` front-matter key or `--category`, never inferred from paths. Defer objectives/outcomes until an exporter actually writes them, and drop `difficulty`.
- **Factual errors found:** 'Canvas QTI item metadata fields where they exist' is unverified and I believe there is none for tags on a New Quizzes import. LOM keywords in QTI manifests are real but, from memory, ignored by Canvas.

### interop-13-formula-portability: Keep formula questions as expression + variables + seed in the model, with a fixed-instance fallback for every target

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** `Formula: 1 / (1 - F + F/n)`, `Var: F [0, 1] 2`, `Answers: 10 +- 1% sci` compile to Canvas's `calculated` extension with pre-generated solutions in QTI 1.2, and to template variables in QTI 2.1. The function set (`log` base 10, `ln`, `round`, ...) is the tool's own. Moodle's calculated type uses its own formula syntax and dataset definitions that are awkward to import, GIFT/Kahoot/print have no parameterised questions, and the variable reference in text is a bare backtick span (``when F=`F` ``), which collides with ordinary inline code.
- **Proposal:** Store the parsed expression tree, variable ranges/precision, tolerance, sample count and the seed in the neutral model, never just Canvas's generated table. Each exporter then picks: native parameterisation (Canvas calculated, QTI 2.x templateProcessing, Open edX script-based numerical problems), or instantiation: `--instances N` emits N concrete numeric questions (as a pool where the target has pools, per-version for print). That makes formula questions exportable everywhere with an honest diagnostic. Separately, flag the backtick variable reference to the syntax reviewers: a distinct marker such as `{F}` or `{{F}}` avoids the inline-code collision and matches Moodle's `{x}` convention, at the cost of a breaking change.
- **Inspired by:** Moodle calculated questions {x} wildcards (from memory); QTI 2.1 templateDeclaration/templateProcessing; R/exams random replication (https://www.r-exams.org/intro/elearning/)

Before:

````text
10. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
Answers: 5 +- 1%
````

After:

````text
10. What is the speedup when F={F} and n={n}?
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
Answers: 5 +- 1%

quizmd export amdahl.quiz.md --to pdf --instances 3 --seed 2026
````

- **Auditor:** The model half is right: keep expression tree, variable ranges, tolerance, sample count and seed, and let targets without parameterised questions take fixed instances. `--instances N` is a clean fallback. The syntax half should be rejected. `{F}` collides with content these quizzes are full of: LaTeX arguments (`$\frac{F}{n}$`, `$x^{n}$`, where both F and n are declared variables in the fixture's own Amdahl question), C/Rust/Python code and set notation. `{{F}}` collides with the front-matter template syntax `{{ .Vars.name }}` and with nested LaTeX braces. The existing backtick form is already narrowly scoped: compile.rs formula_vars only rewrites a code span whose entire content equals a declared variable name, and only in formula questions. That is a much smaller collision surface than braces and it is what Canvas's own formula editor shows. The backtick collision is real but small; an escape is cheaper than a breaking change.
- **Revised:** Keep the backtick variable reference. Document the rule precisely (a code span that is exactly a declared variable name, in a formula question) and add an escape for literal code: a double-backtick span such as `` `` n `` `` is never a variable. `check` warns when a formula question declares a variable that the text never references. Model and export as the researcher proposed: IR holds expression tree, variables, tolerance, count and seed; exporters choose native parameterisation (Canvas calculated, QTI 2.1 templates, Moodle calculated with function translation) or instantiation:
quizmd export amdahl.quiz.md --to print --instances 3 --seed 2026
Instances become a pool where the target has pools and one question per version in print, each with diagnostic FormulaInstantiated.
- **Factual errors found:** Moodle `{x}` wildcards and QTI templateProcessing are correct (from memory). The description of the current behaviour is correct. 'Collides with ordinary inline code' overstates it, since only exact declared names in formula questions are affected. Note that the function set is the tool's own and `log` is base 10; every native exporter (Moodle uses PHP-style functions where log is natural) must translate, which the proposal does not mention.

### interop-14-content-fidelity: Carry source Markdown and TeX math through the model so each target renders them its own way

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** "Text is Markdown ..., raw HTML is passed through, and `$x^2$` is inline LaTeX", but the model stores only rendered HTML, and for 2.1 "HTML is reduced to the XHTML subset QTI 2.1 allows". Matching and categorization text is "plain text, as in Canvas" while ordering choices are Markdown, an inconsistency inherited from one LMS. Non-HTML targets cannot be produced well from HTML: LaTeX/PDF needs the TeX source of math, GIFT and Kahoot need plain text with escaping, Moodle wants `\( \)` or `$$` for its MathJax filter, QTI 3.0 prefers MathML, Canvas wants its equation image/LaTeX markup.
- **Proposal:** Keep prompt, choices and feedback in the model as a parsed document (or source Markdown plus a parsed math span list) and render per target: HTML for Canvas/Moodle, restricted XHTML for QTI 2.x, MathML option for QTI 3.0, LaTeX for print, stripped plain text with a diagnostic for Kahoot/GIFT. Treat all answer text uniformly as inline Markdown in the model and let the Canvas exporter flatten matching/categorization text to plain, warning when formatting is lost, rather than making it a format rule. Decide and document display math (`$$...$$`) alongside inline. Trade-off: Markdown-to-LaTeX is real work; pandoc can be an optional external backend for print instead of an in-tree renderer.
- **Inspired by:** pandoc AST; Moodle questiontext format attribute incl. markdown (https://docs.moodle.org/en/Moodle_XML_format); QTI 3.0 HTML5/MathML support (https://www.imsglobal.org/spec/qti/v3p0/oview)

Before:

````text
Match: L1 -> 1 ns          (plain text only, "as in Canvas")
1)  L1                     (Markdown)
````

After:

````text
Match: $L_1$ cache -> about **1 ns**      (Markdown everywhere; Canvas export flattens with a warning)
````

- **Auditor:** The direction is right and overlaps interop-01: LaTeX, plain-text and MathML targets cannot be produced well from pre-rendered HTML. Corrections. (1) The representation has to be a parsed tree with resolved links, not 'source Markdown plus a span list', for the include-relative-link reason given under interop-01. (2) The format passes raw HTML through (the fixture has `Answer <b>every</b> question.`); the proposal does not say what a LaTeX or plain-text exporter does with it. It needs a rule (a small whitelist converted, the rest dropped with HtmlDropped). (3) MathML is not a QTI 3.0 novelty: QTI 2.1 already uses MathML for math, so the present 2.1 writer's handling of `$...$` should be reviewed under the same item. (4) 'Markdown everywhere' for matching and categorization makes the primary target, Canvas, the one that warns. That is acceptable only if the warning fires solely when formatting is actually present, and inline math in matching text needs a tested answer (Canvas matching answers are plain strings in dropdowns). (5) Display math: inline.rs deliberately skips `$$` runs to follow text2qti, so supporting `$$...$$` is a behaviour change that must be flagged as breaking for text containing literal `$$`. (6) Moodle's `format="markdown"` exists, but Moodle's Markdown is its own flavour; export HTML.
- **Revised:** IR text fields are a parsed tree (paragraphs, emphasis, code, links and images with resolved targets, math spans holding TeX, raw-HTML nodes). Renderers per target: HTML (Canvas, Moodle), XHTML subset with MathML or the current math form (QTI 2.x/3.0), LaTeX or Pandoc Markdown (print), plain text (Kahoot, GIFT). Raw HTML: a whitelist (b, i, em, strong, code, sub, sup, br) is converted for non-HTML targets and anything else is dropped with HtmlDropped. Matching and categorization text is parsed as inline Markdown; the Canvas exporter flattens it and reports FormattingFlattened only when the text contained formatting or math. Display math `$$...$$` on its own indented line becomes a block math node, listed as a breaking change with a migration note.
Match: $L_1$ cache -> about **1 ns**     (Canvas: flattened to 'L_1 cache' and 'about 1 ns', with one warning)
- **Factual errors found:** 'QTI 3.0 prefers MathML' implies 2.x does not; QTI 2.1 also specifies MathML (from memory). Moodle format attribute values html, moodle_auto_format, plain_text and markdown are confirmed. The plain-text-versus-Markdown inconsistency for matching and ordering is quoted correctly.

### interop-15-conformance: Version the format and validate every exporter against the target's own schema or importer

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Correctness today is defined as byte equality with the Go reference (`scripts/compare-with-go.sh`), and files carry no format version. Once 2.0 diverges from the reference that oracle disappears, and new targets (Moodle XML, QTI 3.0, CC) have no reference implementation to compare with. A file also cannot say which syntax generation it was written for, which the migration path needs.
- **Proposal:** Add an optional front-matter `quizmd: 2` marker (absent means sniff, and `migrate` adds it). For conformance: validate QTI 2.1/2.2/3.0 and Common Cartridge output against the published 1EdTech XSDs in CI; keep golden files per target built from one `every-type` fixture; add documented manual or containerised import smoke tests for Moodle and Canvas; and add round-trip tests (text -> model -> text, and import(export(x)) preserves the model for lossless targets). Publish the JSON Schema of the neutral model so other tools and LLMs can emit it directly, which serves the machine-readable goal.
- **Inspired by:** 1EdTech QTI XSDs and conformance certification; Quarto/pandoc golden tests; JSON Schema for YAML front matter

Before:

````text
---
title: Caches
---
````

After:

````text
---
quizmd: 2
title: Caches
---
````

- **Auditor:** The testing plan is good: XSD validation for QTI 2.x, golden files per target from the every-type fixture, import smoke tests and round-trips replace the Go byte-equality oracle once 2.0 diverges. The version marker needs correcting. 'Absent means sniff' is fragile, because 1.x and 2.0 files share the extension and most of the grammar, and a wrong guess silently changes meaning. `quizmd: 2` also ties a file-format key to a product name that is still being chosen, and a required version line is noise for the instructors the release is meant to serve. The schema half repeats interop-01's premature freeze. The Go-parity test should not be discarded either: it remains valid for the canvas exporter fed with files that use no 2.0-only feature.
- **Revised:** No sniffing. A 2.0 parser reads 2.0 only and gives a specific error for each removed 1.x construct, naming the fix ('line 12: Id: is now Canvas id:; run quizmd migrate'). `quizmd migrate` is the only reader of 1.x. An optional front-matter `format: 2` key is accepted and checked (a higher number is an error asking for a newer tool); it is not required and `fmt` does not add it. Conformance: QTI 2.1/2.2 output validated against the 1EdTech XSDs in CI (an external xmllint step is fine); golden files per target; the Go byte-parity test kept for the canvas exporter; migrate tests (1.x file, migrated, same `build` output); fmt idempotence; documented manual import smoke tests for Canvas New Quizzes and Moodle with a dated results table. A JSON Schema for front matter (useful for editor completion) can ship in 2.0; the IR schema waits, as in interop-01.
---
format: 2
title: Caches
---
- **Factual errors found:** 'Correctness today is defined as byte equality with the Go reference' matches the README ('produces the same bytes for the same quiz'). I did not confirm that 1EdTech's QTI 1.2 Canvas dialect or Common Cartridge profiles have usable public XSDs for CI; QTI 2.1 and 3.0 XSDs are public.

**Missed, per the auditor:**

- Quiz identity is as unstable as item identity: qti/v12.rs derives the assessment ident, the folder and the manifest id from hash_id(title), so renaming a quiz or fixing a typo in its title makes Canvas import it as a new quiz. A front-matter `id:` slug should feed the assessment ident; the researcher only covered item ids.
- Migration must preserve comments, COMMENT blocks, Include lines and `{{ .Vars }}` templates. This needs a lossless line-level syntax tree, which is a different artefact from the neutral model; the researcher's single model-to-text printer would delete parked questions and inline question banks. It is the most important engineering requirement for a breaking 2.0.
- Points are not neutral. Canvas stores absolute points per answer, Moodle stores a defaultgrade plus fractions from a fixed list of allowed grades, QTI stores mapped values, and the QTI 1.2 writer rounds per-blank shares to two decimals of a percentage (v12.rs). The model needs exact arithmetic (points or rationals) and a diagnostic when a target has to round, otherwise totals drift between targets.
- Scoring-rule differences between targets are not in the proposed matrix: multiple-answers partial credit (Canvas subtracts for wrong picks, the QTI 2.1 writer maps +share/-share floored at zero, Moodle uses per-choice fractions), matching scored per pair versus categorization and ordering all-or-nothing, and per-blank weighting. The same quiz can give different marks per system; the capability matrix needs a scoring-semantics row per type, not only presence or absence of the type.
- Quiz-level delivery settings may not survive the primary export at all. Time limit, attempts, shuffle and show-correct-answers in a QTI 1.2 package are, as far as I know, not applied by a New Quizzes import (unverified on the web in this run). Before promoting these to neutral front-matter keys, test each one on a real Canvas instance and record the result, or authors will trust settings that are discarded.
- Path safety for includes and assets: `Include:` allows a leading `/` and paths from the root, and asset embedding would read image paths. A shared question bank from a colleague should not be able to read outside the root directory (`..`, absolute paths, symlinks). No suggestion sets this rule.
- True/false is recognised only by English choice text ('a multiple choice whose choices are True and False' in docs/format.md). Moodle, GIFT and Kahoot have a distinct true/false type and non-English courses write Vrai/Faux or Wahr/Falsch, so the model needs an explicit boolean type and the text format a language-independent rule (for example exactly two choices matching a per-language word list driven by the `language` key).
- Feedback mapping across targets is unaddressed: the format has general (`...`), correct (`+`), incorrect (`-`) and per-choice feedback, while Moodle adds partially-correct feedback and per-answer feedback on short and numeric answers, Kahoot and Aiken have none, and print needs a rule for whether feedback appears in the key. `!` solution lines currently mean essay grader notes only; a neutral 'solution' field for every type is needed for answer keys.
- The verbatim ```item block is Canvas New Quizzes YAML, and its fence syntax is the one place where an unlabelled or differently labelled code block at column 0 is an error. The researcher mentions namespacing it in the goals only; the 2.0 spelling (for example ```item canvas) and what other exporters do with it (omit, refused by --strict) should be a numbered suggestion because it is the escape hatch every other proposal relies on.
- Import into Canvas item banks rather than quizzes: New Quizzes can import a QTI package into an item bank, and question files (`name.question.md`) are already a bank-shaped unit. Exporting a question file or a directory of them as a bank package (and as a Moodle category) is a natural target that was not listed.
- Deterministic seeds need a stated source. Formula sample values are 'chosen deterministically from the question', so editing the question text changes every generated solution; pool draws and print versions would add more seeded choices. A front-matter `seed:` and per-question key-based derivation should be specified alongside stable ids.
- Naming: before tagging quizmd-2.0, check that the name is free on crates.io, npm and PyPI and does not collide with an existing quiz-in-Markdown project; I did not verify this in this run. Also decide whether the `.quiz.md` extension and the `quiztext` command stay as aliases.
- Verification caveats for the coordinator: the Kahoot help page and the Instructure New Quizzes FAQ could not be fetched directly in this run (403 and truncated content), so those points rest on search summaries; Moodle 4.4 ordering in core, Moodle's allowed-grade list, the current Moodle `<file>`/@@PLUGINFILE@@ embedding form and QTI 2.1 MathML are from memory.

## Metadata design


### meta-01-one-fence-one-meaning: Make `---` mean file front matter only; stop reusing it for question settings

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** The same fence has three meanings depending on position and file type. docs/format.md: "A quiz's front matter is the `---` block on its first line, so a block for the first question follows the front matter. A question file has no front matter, so there a block on the first line belongs to the first question." tests/fixtures/scored.quiz.md literally starts `---\ntitle: Scored\n---\n---\nanswer_points: {b: 1, c: 0.5}\n---`. In parse.rs front matter is only recognised when line index 0 is the fence (`if front && !lines.is_empty() && is_fence(lines[0])`), so a blank line or a `<!-- comment -->` above the front matter silently turns it into a question-settings block and the user gets `question settings (scoring, answer_points, ...): unknown field title`. `---` is also Markdown's thematic break / setext underline, so previewers render every settings block as a rule or turn the YAML into an H2.
- **Proposal:** In 2.0, `---` (optionally `---yaml` / `---toml`) is legal only as the first non-blank, non-comment construct of a file and always means that file's metadata. Any later column-0 `---` is an error with a hint ("question settings now go on `Key: value` lines before the question; run `quizmd migrate`"). Question-level settings move to the header lines of suggestion meta-02. Question files get real front matter too (file-level defaults, tags; see meta-08), which removes the 'first block belongs to the first question' special case. Precedent: gray-matter, Hugo and Quarto all treat the fence as a once-per-file construct; only MyST reuses `---` and only inside a directive where the enclosing fence disambiguates (https://mystmd.org/guide/syntax-overview). Pandoc does allow YAML blocks anywhere (from memory: must be preceded by a blank line, later blocks merge) and that feature is widely regarded as a source of surprises. Trade-off: breaking for every file that uses per-question `---` blocks, but the rewrite is mechanical.
- **Inspired by:** gray-matter https://github.com/jonschlinkert/gray-matter ; Hugo https://gohugo.io/content-management/front-matter/ ; MyST directive options https://mystmd.org/guide/syntax-overview ; Pandoc yaml_metadata_block (from memory)

Before:

````text
---
title: Scored
---
---
answer_points: {b: 1, c: 0.5}
---
Points: 2
1.  Which is closest to the core?
*a) L1
b)  L2
c)  L3
````

After:

````text
---
title: Scored
---

Points: 2
Answer points: b=1, c=0.5
1.  Which is closest to the core?
*a) L1
b)  L2
c)  L3
````

- **Auditor:** The problem statement checks out against parse.rs: front matter is only taken when lines[0] is a fence, so a blank line or comment above it sends the block to settings_block and yields `question settings (...): unknown field title`. tests/fixtures/scored.quiz.md does start with two stacked blocks. The Pandoc claim is confirmed by the manual (a block may occur anywhere, must follow a blank line if not first, the second block wins on a shared field). The flaw is the proposed detection rule: allowing the fence as the 'first non-blank, non-comment construct' contradicts the researcher's own goal of matching gray-matter. gray-matter's index.js requires the delimiter at the very start of the string, and GitHub and editor previews only treat a line-1 fence as front matter.
- **Revised:** Keep the fence on physical line 1 only (after an optional BOM), for quiz files and question files alike. Any other column-0 `---` is an error, with two targeted messages. (a) If only blank lines or comments precede it: 'front matter must start on line 1; move the comment below it'. (b) Otherwise: 'question settings are now Key: value lines before the question; run quizmd migrate'. An indented `---` inside question text stays a Markdown rule. Note for migration: a question file whose line 1 is today a settings block changes meaning, so the restricted question-file schema must reject question-setting keys with a hint; that keeps the change loud instead of silent.

Example:
---
title: Scored
---

Points: 2
Answer points: b=1, c=0.5
1.  Which is closest to the core?
*a) L1
b)  L2
- **Factual errors found:** 'Only MyST reuses ---' is too strong: Pandoc also allows repeated blocks, as the researcher notes two sentences later. The 'widely regarded as a source of surprises' remark about Pandoc is opinion with no source.

### meta-02-question-header-lines: One question-level mechanism: `Key: value` header lines for every setting

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** A question's metadata is split across two syntaxes with an ordering rule: `Title:` / `Points:` / `Id:` lines (text2qti style) and a YAML `---` block for everything else (`scoring`, `answer_points`, `shuffle`, `min_words`, `max_words`, `word_count`, `spell_check`, `rich_text`, `max_files`). An instructor must know that `Points: 2` is a line but `shuffle: false` needs a fenced YAML block, and that the block is YAML even though the rest of the file is not. It also forces YAML on a user who chose `---toml` front matter.
- **Proposal:** Extend the existing header-line grammar to cover every question setting, so there is exactly one place and one look: a contiguous run of `Key: value` lines immediately before the `1.` line. Keys are the schema's snake_case names written case-insensitively with spaces or underscores (`Max words:` == `max_words`). Values are typed by the schema: strings take the raw rest of the line (so `Title: Caches: part 2` keeps working, which a YAML parse would reject), booleans are true/false, numbers are numbers, small maps use `k=v, k=v`. This is format-neutral, so it reads the same under YAML or TOML front matter. It is the Quarto cell-option idea (`#| echo: true` lines at the top of the unit they configure, overriding document defaults — https://quarto.org/docs/computations/execution-options.html) and MyST's short `:key: val` form, adapted to text2qti's existing `Title:`/`Points:` look. Considered and not recommended as the primary form: Pandoc/Djot attribute braces (`1. {points=2 .shuffle}`) — compact and well specified (https://raw.githubusercontent.com/jgm/djot/main/doc/syntax.md) but braces collide with LaTeX (`$x^{2}$`), `{{ }}` variables and are unfamiliar to instructors. Trade-off: new header keywords enlarge the reserved-word set at column 0 (a question text line can never start at column 0 anyway, so real collision risk is low), and deeply structured values do not fit on a line — those belong in the vendor block of meta-04.
- **Inspired by:** Quarto `#|` cell options https://quarto.org/docs/computations/execution-options.html ; MyST `:key: val` https://mystmd.org/guide/syntax-overview ; text2qti Title:/Points: https://github.com/gpoore/text2qti ; Djot attributes (rejected alternative)

Before:

````text
---
min_words: 50
max_words: 200
word_count: true
rich_text: false
---
7.  Explain.
____
````

After:

````text
Title: Write-back
Points: 3
Min words: 50
Max words: 200
Word count: true
Rich text: false
7.  Explain.
____
````

- **Auditor:** The direction is right: it is implementable in the existing PATTERNS table, column-0 lines are already all markers, and it removes the second YAML island. The details are under-specified in ways that create new ambiguity.
1. Keyword collisions. `Answers:` (formula), `Shuffle answers:` (quiz option), `Title:` versus `Text title:` and `Quiz title:` already exist. A question-level `Shuffle: false` beside a quiz-level `Shuffle answers: true` is exactly the two-spellings problem meta-13 complains about.
2. Scope is positional. A quiz option line and a question header line look identical, and the proposal does not say what distinguishes them.
3. `k=v, k=v` is a third value syntax, invented for one key (`answer_points`).
4. 'Case-insensitive with spaces or underscores' is more than the parser does today (only the first letter may vary) and breeds spelling variants such as `max_words:`, `MAX WORDS:`, `Max Words:`.
5. Title is gathered in Paragraph mode (continuation lines indented two spaces); typed keys need a stated mode.
- **Revised:** One closed, documented list of header keywords, each a fixed phrase: first letter either case, single spaces, no underscore variants. Title, Points, Shuffle, Scoring, Answer points, Min words, Max words, Word count, Spell check, Rich text, Max files, plus `Canvas id` if meta-04 lands. Rules:
- A header run binds to the next `N.`, `Text:`, `Text title:` or item block. A blank line or comment inside the run is allowed.
- A dangling run is an error, as today. A duplicate key in a run is an error.
- Quiz-level option lines are legal only before the first question or header run.
- Every value takes the Single mode except Title.
- Avoid the k=v mini-language: write `Answer points: b 1, c 0.5`, or better, put partial credit on the choice itself (see missed items) so letters do not go stale when choices are reordered.
- Unknown `Word word:` lines at column 0 get a did-you-mean against the list.

Example:
Title: Write-back
Points: 3
Min words: 50
Max words: 200
Rich text: false
7.  Explain.
____
- **Factual errors found:** The Quarto `#|` and MyST `:key: val` precedents are plausible but I did not fetch them; treat as from memory. 'A question text line can never start at column 0' is true (an unmatched column-0 line is an error). text2qti documents its option names in lowercase and says Title must precede other attributes, so the 'existing look' is narrower than implied.

### meta-03-single-source-quiz-level: One canonical home for quiz-level data; make duplicates an error instead of silent precedence

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** Quiz-level data can be written in four places: front matter (`title`, `instructions`), text2qti lines (`Quiz title:`, `Quiz description:`), text2qti option lines (`Shuffle answers: true`, `Show correct answers:`, `One question at a time:`, `Can't go back:`), and raw `quiz_settings:`. Precedence is implicit in compile.rs: front-matter `title` silently beats `Quiz title:`, `instructions` silently beats `Quiz description:`, and option lines silently overwrite keys inside `quiz_settings` (`apply_options` inserts `shuffle_answers`, `one_at_a_time_type`, `allow_backtracking`). The same thing also has two names: `instructions` vs `Quiz description:`.
- **Proposal:** Front matter is canonical in 2.0. Promote the four text2qti options to portable top-level keys (`shuffle_answers`, `show_correct_answers`, `one_question_at_a_time`, `allow_backtracking`) and pick one name, `description` (keep `instructions` as a deprecated alias). Keep `Quiz title:` / `Quiz description:` / option lines as a documented text2qti-compatibility layer (so plain text2qti files still compile), but (a) setting the same thing in two places is an error naming both lines, and (b) `quizmd migrate` lifts them into front matter. Long descriptions stay comfortable via YAML block scalars or TOML multi-line strings. Trade-off: front matter is less friendly than `Quiz description:` for multi-paragraph Markdown, which is why the compat lines should stay accepted rather than removed.
- **Inspired by:** text2qti quiz options https://github.com/gpoore/text2qti ; Hugo reserved front matter fields https://gohugo.io/content-management/front-matter/

Before:

````text
---
title: Caches
quiz_settings:
  shuffle_answers: false
---
Shuffle answers: true
Quiz description: Answer <b>every</b> question.
````

After:

````text
---
title: Caches
description: Answer **every** question.
shuffle_answers: true
---
````

- **Auditor:** The precedence claims are verified in compile.rs: front matter `title` and `instructions` win silently, and apply_options overwrites `shuffle_answers`, `one_at_a_time_type`, `allow_backtracking` and `result_view_settings.display_item_correct_answer` inside quiz_settings. Making duplicates an error is sound. Two problems remain.
1. Moving the description into YAML is hostile to non-programmers. Markdown that starts with `*`, a backtick, `[`, `#`, `>` or `!`, or that contains `: `, is a YAML error or a silent misparse (`description: *Note* read this` is an alias error). The 'after' example only works because the text starts with a letter. Having `migrate` lift `Quiz description:` into front matter would therefore create failures.
2. The rename from `instructions` to `description` is churn without a stated benefit, and it overlaps meta-13.
- **Revised:** Front matter is canonical for scalar settings: title, shuffle_answers, show_correct_answers, one_question_at_a_time, allow_backtracking. `Quiz description:` stays a first-class, non-deprecated home for the Markdown description (multi-paragraph, no quoting rules). Front matter `description` is also allowed, with documentation recommending a block scalar (`description: |`). The same datum set in two places is an error naming both lines. `migrate` lifts option lines and `Quiz title:` into front matter but leaves `Quiz description:` where it is. Keep one name: either keep `instructions` or rename it once, not both as an alias pair.

Example:
---
title: Caches
shuffle_answers: true
---
Quiz description: Answer **every** question.

    *Note:* calculators are allowed.
- **Factual errors found:** text2qti's README writes the options in lowercase (`shuffle answers: true`); both spellings parse here because the first letter may be either case. The claim of 'four places' is accurate.

### meta-04-vendor-namespace: Namespace vendor data under `canvas:` (and `qti:`), reserve `x-` for user data

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Canvas concepts sit unmarked beside portable ones: front matter `published`, `grading_type`, `group`, `outcomes`, `points_possible`, `due_at`/`unlock_at`/`lock_at`, `quiz_settings` (an opaque Canvas New Quizzes map, e.g. `has_time_limit`, `session_time_limit_in_seconds`); the `Id: 1502689` line ("the Canvas item it is"); and ```` ```item ```` blocks holding a raw New Quizzes item with Canvas field names (`interaction_type_slug`, `scoring_algorithm`). A reader cannot tell which keys survive a QTI 2.1 export to another LMS, and `item` / `Id` are generic names spent on one vendor.
- **Proposal:** Split metadata into a small portable core and vendor tables. Core quiz keys: `title`, `description`, `shuffle_answers`, `show_correct_answers`, `one_question_at_a_time`, `allow_backtracking`, `time_limit`, `due`, `available_from`, `available_until`, `defaults`, `vars`, `tags`. Everything else moves under `canvas:` — `canvas.published`, `canvas.grading_type`, `canvas.assignment_group`, `canvas.outcomes`, `canvas.points_possible`, `canvas.settings` (was `quiz_settings`). At question level: header line `Canvas id: 1502689` (was `Id:`), and the verbatim block becomes ```` ```canvas-item ````. Rules: each exporter reads core + its own namespace; a foreign namespace is ignored (warning only under `--strict`); unknown keys inside the core are errors as today; keys starting `x-` are always allowed and passed through to `build` output untouched (OpenAPI convention, from memory). This mirrors Quarto's `format: html: ...` (options at top level apply everywhere, options under a format key only to that format — https://quarto.org/docs/projects/quarto-projects.html), Hugo's `params` namespace for non-reserved fields, and MyST's `options` dictionary (https://mystmd.org/guide/frontmatter). Trade-off: one more indentation level for Canvas-only users, who are today's whole user base; mitigate by having `migrate` do it and by keeping the old top-level names as deprecated aliases with a warning for one release.
- **Inspired by:** Quarto format namespacing https://quarto.org/docs/projects/quarto-projects.html ; Hugo params https://gohugo.io/content-management/front-matter/ ; MyST options https://mystmd.org/guide/frontmatter ; OpenAPI x- extensions (from memory)

Before:

````text
---
title: Included
published: false
group: Quizzes
points_possible: 10
quiz_settings:
  has_time_limit: true
  session_time_limit_in_seconds: 1800
---
Id: 1502689
Text: Read this passage.
````

After:

````text
---
title: Included
time_limit: 30min
canvas:
  published: false
  assignment_group: Quizzes
  points_possible: 10
  settings:
    calculator_type: scientific
---
Canvas id: 1502689
Text: Read this passage.
````

- **Auditor:** Namespacing Canvas data is sound, and the inventory of Canvas keys matches FRONT_KEYS and docs/format.md. Problems:
1. The before/after is not equivalent. The 'before' has has_time_limit and session_time_limit_in_seconds; the 'after' invents `time_limit: 30min` and a `calculator_type` that was never there.
2. The 'portable core' includes keys that nothing portable consumes. In this codebase due_at, lock_at and unlock_at are only written to Canvas's own assessment_meta.xml in the QTI 1.2 dialect (qti/v12.rs line 131), and I found no time limit in the exporters. Calling them core promises portability the tool does not deliver. A key should be core only if at least two exporters honour it or QTI 2.1 has a slot.
3. `x-` keys everywhere is speculative, has no consumer, and reopens the typo hole the strict key check closes (`x-titel`). A single `extra:` table, like Hugo's `params`, does the same with one schema rule.
4. 'A foreign namespace is ignored' needs a closed list of known namespaces, or `canva:` is silently dropped.
5. Renaming `group` to `assignment_group` and `quiz_settings` to `settings` is good, but aliases should be handled by migrate, not kept for a release as a second spelling.
- **Revised:** Core holds only what is exported to every target: title, description or instructions, shuffle_answers, show_correct_answers, one_question_at_a_time, allow_backtracking, defaults, vars, tags. Everything else goes under `canvas:` with Canvas's own names unchanged (published, grading_type, assignment_group, outcomes, points_possible, due_at, unlock_at, lock_at, settings), so instructors can look them up in Canvas documentation. Known namespaces are a closed list (`canvas`; reserve `qti` and `moodle`); any other top-level key is an error with did-you-mean. One `extra:` table for user data instead of `x-*`. Per question: a `Canvas id: 1502689` header and a `canvas-item` code block. Promote a key from `canvas:` to core only when a second exporter implements it.

Example:
---
title: Included
canvas:
  published: false
  assignment_group: Quizzes
  due_at: "2026-12-10T23:59:00-07:00"
  settings:
    has_time_limit: true
    session_time_limit_in_seconds: 1800
---
Canvas id: 1502689
Text: Read this passage.
- **Factual errors found:** The Quarto page does not state that options under a format key apply only to that format; it shows global and format-specific options and implies scoping. Hugo `params` and OpenAPI `x-` are from memory and not checked. MyST `options` is confirmed.

### meta-05-toml-fence-rules: Pin down the exact `---toml` rules so YAML and TOML are one data model

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** Today `is_fence` accepts only a bare `---` and everything is hard-wired to serde_yaml_ng ("Metadata is always YAML: the front matter, the settings blocks and the ```item blocks"). Adding `---toml` without rules leaves open: is `--- toml` (with a space) allowed, what closes the block, what about Hugo's `+++`, how do TOML datetimes map, and what happens to the other YAML islands in the file.
- **Proposal:** Specify: (1) opening fence is `---` immediately followed by an optional language word, `yaml` or `toml`, no space (gray-matter: "automatically detect the language defined after the first delimiter", example `---toml`, default yaml — https://github.com/jonschlinkert/gray-matter); anything else (`---json`, `--- toml`) is an error listing the two accepted words. (2) The closing fence is always a bare `---`. (3) `+++` (Hugo's TOML delimiter, https://gohugo.io/content-management/front-matter/) is not accepted but gets a targeted error: "use ---toml". (4) Both languages deserialize into the same JSON value tree and are validated by the same JSON Schema, so documentation shows every key once. (5) TOML offset date-times are normalised to RFC 3339 strings; YAML dates must be strings in RFC 3339 (no implicit YAML timestamps). (6) Restrict YAML to the 1.2 core schema and reject duplicate keys, anchors/merge keys and non-string keys so YAML and TOML stay equivalent and convertible (`quizmd fmt --front-matter toml`). (7) With header lines (meta-02) there are no other YAML islands left except the vendor block, which takes the same optional word: ```` ```canvas-item toml ````. Trade-offs: gray-matter itself tolerates more (custom delimiters, JSON, JS engines); deliberately do not copy that. Note that editors/GitHub preview render only bare `---` YAML as front matter; `---toml` shows up as a thematic break plus text in most previewers — worth stating in the docs so users choose knowingly.
- **Inspired by:** gray-matter https://github.com/jonschlinkert/gray-matter ; Hugo +++ https://gohugo.io/content-management/front-matter/

Before:

````text
---
title: Assignment 1
published: false
due_at: "{{ .Vars.a1_due }}"
---
````

After:

````text
---toml
title = "Assignment 1"
due = 2026-12-10T23:59:00-07:00

[canvas]
published = false
---
````

- **Auditor:** Pinning the rules is necessary, and the decision itself is not in question. Several details are wrong or missing.
1. gray-matter trims the language word (index.js: `name: language.trim()`), so `--- toml` is accepted there. Rejecting it is defensible, but it is not gray-matter's rule.
2. gray-matter does not bundle a TOML engine. Its README lists YAML, JSON and JavaScript as defaults and shows TOML registered by the user. So 'JS tooling can read quizmd front matter unchanged' is false without configuration, and remark-frontmatter's TOML preset uses `+++` (from memory).
3. gray-matter finds the close with indexOf('\n---'). A TOML multi-line string or YAML block scalar with a column-0 `---` line ends the block early in both tools. The spec must say the first column-0 `---` line closes, and warn about it.
4. TOML has no null, while compile.rs treats a YAML null as 'absent'. Either reject null in YAML or define it as absent.
5. TOML has four date-time types. Local date-time, local date and local time need a rule (reject, or apply a project timezone). With the Rust toml crate a datetime does not deserialize into serde_json::Value as a plain string, so normalisation is real work.
6. Banning YAML anchors and merge keys is unnecessary for equivalence, since they resolve before the data model; duplicate keys and non-string keys are the real issues.
7. `canvas-item toml` adds a second place where the language is chosen. Simpler: the item block is always YAML, because it mirrors a Canvas API payload, or it follows the file's front matter language.
- **Revised:** 1. Line 1 is `---`, `---yaml` or `---toml`. Trailing spaces are allowed and one space before the word is tolerated (as gray-matter does); any other word is an error listing the two accepted. `----` is not a fence.
2. The first later line that is exactly `---` closes the block. Document that a column-0 `---` cannot appear inside a TOML multi-line string.
3. `+++` on line 1 gives the error 'use ---toml'.
4. Both languages produce one JSON tree. Null is rejected in YAML ('remove the key'). Duplicate keys and non-string keys are errors.
5. A TOML offset date-time becomes an RFC 3339 string. A local date-time or date is an error unless a timezone is configured.
6. The item block is always YAML.
7. Document plainly that gray-matter needs a TOML engine registered and that previewers will not hide `---toml` blocks.

Example:
---toml
title = "Assignment 1"

[canvas]
published = false
due_at = 2026-12-10T23:59:00-07:00
---
- **Factual errors found:** The 'no space' rule is attributed to gray-matter, but its code trims the language word. The tools_to_support entry claiming Eleventy, Astro and remark-frontmatter read `---toml` unchanged is wrong for stock gray-matter (no TOML engine by default). The statement that GitHub renders only bare `---` YAML front matter is from memory and I could not verify it here.

### meta-06-variables: Replace Go-template `{{ .Vars.name }}` with a plain `{{ name }}` variable syntax and a `vars:` table

- **Verdict:** accept · **priority:** medium · **breaking:** no
- **Problem:** `due_at: "{{ .Vars.a1_due }}"` exposes the Go reference implementation's text/template syntax in a Rust tool that implements none of it: render.rs matches one regex (`\{\{-?\s*\.Vars\.([A-Za-z_][A-Za-z0-9_]*)\s*-?\}\}`) and errors on anything else ("only {{ .Vars.name }} templates are supported"). The leading dot and capital V mean nothing to an instructor. Substitution only happens for seven string keys (`title`, `grading_type`, `group`, `due_at`, `unlock_at`, `lock_at`, `instructions`) — not in `quiz_settings` or question text — and values can only come from `--var` flags. In YAML an unquoted `due_at: {{ .Vars.due }}` parses as a nested flow mapping, so the quotes are mandatory and the failure is obscure.
- **Proposal:** Define variables as a format feature, not a template engine: `{{ name }}` (letters, digits, `_`, `-`), nothing else — no pipes, no logic. Keep `{{ .Vars.name }}` as a deprecated alias that `migrate` rewrites. Sources, lowest to highest precedence: project file `vars` (meta-07), front matter `vars:`, `--var name=value`. State exactly where substitution applies (recommended: every string value in front matter including vendor tables; optionally question text behind an explicit `substitute: true`, since `{{` can legitimately occur in code samples). Undefined variable = error naming the variable and the three places to define it (already the behaviour for `--var`). Detect the unquoted-YAML case (value is a mapping whose single key is a mapping) and say "quote the value". Alternatives weighed: `${name}` (shell/Compose style) collides with `$...$` LaTeX if ever allowed in question text; Quarto's `{{< var name >}}` shortcode (from memory) is heavier than needed. Trade-off: a second syntax during the deprecation window.
- **Inspired by:** Quarto variables/_variables.yml (from memory) ; Hugo params ; Pandoc -M / --metadata-file precedence https://pandoc.org/MANUAL.html

Before:

````text
due_at: "{{ .Vars.a1_due }}"      # plus: quiztext qti --var a1_due=2026-12-10T23:59:00-07:00
````

After:

````text
---
title: Assignment 1
due: "{{ a1_due }}"
vars:
  a1_due: 2026-12-10T23:59:00-07:00   # default; --var a1_due=... or quizmd.toml overrides
---
````

- **Auditor:** The claims are verified. render.rs has the single `.Vars` regex and the 'only {{ .Vars.name }} templates are supported' error. Substitution runs through `text()` for exactly seven keys. Values come only from `--var`. The unquoted-YAML flow-mapping hazard is real. A plain `{{ name }}` plus a `vars:` table with a stated precedence is simpler for instructors and trivial to implement. Caveats to carry into the spec:
- Define an escape for a literal `{{`.
- Do not allow `-` in names if `{{-` trim markers stay accepted for the deprecated form.
- Keep substitution out of question text entirely (LaTeX such as `\frac{{a}}{b}` and template-language code samples), not 'optional'.
- Decide whether the Go reference (canvas-sync) still reads the same .quiz.md files. If so, `{{ name }}` is a hard fork of the source format, not only a deprecation.
- **Factual errors found:** None found. The Quarto `{{< var >}}` shortcode is from memory on both sides.

### meta-07-project-file-and-cascade: A project file (`quizmd.toml`) for shared metadata, with a documented merge order

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Everything that is shared across a course's quizzes is passed as repeated CLI flags: `--root`, `--base-url`, `--course-id`, `--file NAME=URL`, `--var NAME=VALUE`. The repo already carries the shape of the missing file: tests/fixtures/course.yml (`canvas: {base_url, course_id}`, `render: {files: {diagram: ...}}`, `vars: {due: ...}`) is "Read only by the Go reference" while the Rust tool needs the same values re-typed as flags. There is also no way to say "all quizzes in this course are unpublished / shuffled".
- **Proposal:** Read an optional `quizmd.toml` (or `_quiz.yml`) found by walking up from the quiz file to `--root`. It holds `vars`, `files` (aliases), `canvas.course_id`, `base_url`, and a `defaults` table for quiz front matter. Merge order, lowest first: project file, directory file, quiz front matter, CLI flags — objects merge key by key, scalars and arrays are replaced (simpler than Quarto, which concatenates arrays; say so explicitly). This is Quarto's `_quarto.yml` / `_metadata.yml` model ("Document level options take priority, followed by directory options and finally project-level options" — https://quarto.org/docs/projects/quarto-projects.html), Hugo's `cascade`, and Pandoc's `--metadata-file`/defaults files ("Metadata values specified inside the document, or by using -M, overwrite values specified with this option" — https://pandoc.org/MANUAL.html). Add `quizmd meta FILE` to print the effective merged metadata with the origin of each value, because cascades are otherwise hard to debug. Trade-off: a quiz file is no longer fully self-describing; keep the project file optional and never required for a single-file quiz.
- **Inspired by:** Quarto projects https://quarto.org/docs/projects/quarto-projects.html ; Hugo cascade https://gohugo.io/content-management/front-matter/ ; Pandoc metadata/defaults files https://pandoc.org/MANUAL.html ; MyST myst.yml https://mystmd.org/guide/frontmatter

Before:

````text
quiztext qti a1.quiz.md --course-id 1 --base-url https://canvas.example.edu --file diagram=/courses/1/files/9/preview --var due=2026-12-10T23:59:00-07:00
````

After:

````text
# quizmd.toml
base_url = "https://canvas.example.edu"

[vars]
due = 2026-12-10T23:59:00-07:00

[files]
diagram = "/courses/1/files/9/preview"

[canvas]
course_id = "1"

[defaults.canvas]
published = false
````

- **Auditor:** The need is real: README lists -C/--root, --base-url, --course-id, --file and --var as flags, and tests/fixtures/course.yml carries the same values for the Go tool. The Quarto precedence quote is confirmed, including that arrays are combined. The proposal is loose where it matters.
1. It offers two file names and two formats ('quizmd.toml (or _quiz.yml)'). Pick one.
2. It lists a 'directory file' in the merge order without defining it. A three-level cascade is more machinery than a course of quizzes needs and makes a quiz's meaning depend on its location.
3. It ignores that a project file shape already exists (course.yml: canvas.base_url, canvas.course_id, render.files, vars). A third shape should be justified, or the existing one read.
4. `[vars] due = 2026-12-10T23:59:00-07:00` is a TOML datetime being used as a string variable, which needs the normalisation rule from meta-05.
- **Revised:** Exactly one optional project file, `quizmd.toml`, looked up only in the root directory (`-C`), with no directory-level files. Tables: `[vars]`, `[files]`, `[canvas]` (base_url, course_id), `[defaults]` (question defaults) and `[quiz]` (front matter defaults). Merge order: project file, then front matter, then CLI flags. Tables merge by key; scalars and arrays are replaced. Unknown keys are errors. `quizmd check --explain FILE` prints each effective value with its origin. Document the mapping from course.yml so the two can be generated from each other while the Go reference is still used.

Example:
# quizmd.toml
[canvas]
base_url = "https://canvas.example.edu"
course_id = "1"

[vars]
due = "2026-12-10T23:59:00-07:00"

[files]
diagram = "/courses/1/files/9/preview"

[quiz.canvas]
published = false
- **Factual errors found:** The Hugo `cascade` and MyST myst.yml precedents were not checked (from memory). 'Walking up to --root' assumes a flag that is spelled `-C`/`--root` and defaults to `.`; that part is correct.

### meta-08-defaults-and-question-file-front-matter: Question defaults (`defaults:`) and real front matter for question files

- **Verdict:** accept · **priority:** medium · **breaking:** no
- **Problem:** Only one question setting can be set once for the whole quiz: `Shuffle answers: true` (parse.rs `shuffles()` falls back to the quiz option). Everything else must be repeated per question — scored.quiz.md repeats `---\nscoring: all-or-nothing\n---` and `Points: 2` blocks. Question files (`name.question.md`) are forbidden any metadata of their own ("no front matter, quiz options, Id: lines or includes"), so a bank file cannot say what topic it covers or that its questions are worth 2 points, and `Include:` rejects overrides ("Title:, Points:, Id: and --- blocks belong in the question file, not before Include:").
- **Proposal:** Add a `defaults:` table in quiz front matter whose keys are exactly the question-setting keys (`points`, `shuffle`, `scoring`, `rich_text`, ...). Resolution order: built-in default, project `defaults`, quiz `defaults`, question-file front matter, the question's own header lines. A type-specific default only applies to questions of that type (no error for `scoring` on an essay when it came from defaults; still an error when written on the question itself). Give question files front matter with a restricted schema: `defaults`, `tags`, `title` (bank name), `x-*`. This is Quarto's `execute:` defaults overridden per cell, and MyST's field-behaviour table (page can override project). Trade-off: a question's effective settings are no longer all visible next to it; `quizmd build` output and `quizmd meta` must show resolved values.
- **Inspired by:** Quarto execute defaults https://quarto.org/docs/computations/execution-options.html ; MyST field behaviour https://mystmd.org/guide/frontmatter ; Hugo cascade

Before:

````text
---
scoring: all-or-nothing
---
Points: 2
1.  Which affect AMAT?
[*] hit time
[ ] word size

---
scoring: all-or-nothing
---
Points: 2
2.  Which are caches?
[*] L1D
[ ] TLB
````

After:

````text
---
tags: [caches, amat]
defaults:
  points: 2
  scoring: all-or-nothing
---

1.  Which affect AMAT?
[*] hit time
[ ] word size

2.  Which are caches?
[*] L1D
[ ] TLB
````

- **Auditor:** Verified: `shuffles()` is the only quiz-wide fallback, scored.quiz.md repeats settings blocks, question files may hold nothing but questions, and `Include:` rejects pending Title/Points/Id/settings. A `defaults:` table keyed by the question-setting names is small, familiar, and removes most of the reasons to write per-question settings at all. The rule that a type-specific default applies only to matching types is the right one. Caveats for the spec:
- State the order between the including quiz's defaults and the question file's own (file wins, as proposed).
- Avoid `title` in question-file front matter, since `Title:` already means a question title; use `bank` or `name`.
- A line-1 block in an existing question file changes meaning. Reject question-setting keys there with a hint so the change is loud.
- **Factual errors found:** None found in the claims about this tool. The Quarto `execute:` precedent is from memory; the MyST field-behaviour table is confirmed.

### meta-09-json-schema: Publish a JSON Schema generated from the Rust types, and a `quizmd schema` command

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** The key lists live as hand-maintained string arrays that can drift from the code and docs: compile.rs `FRONT_KEYS = ["title", "published", "points_possible", "grading_type", "group", "outcomes", "due_at", "unlock_at", "lock_at", "instructions", "quiz_settings"]` and parse.rs `SETTING_KEYS`. Front matter is parsed into an untyped `serde_json::Map` and checked field by field, so type errors are ad hoc (`published must be true or false`) or missing: `quiz_settings: 5` is silently ignored (`if let Some(Value::Object(s))`), `outcomes` accepts a string and splits it on commas and spaces. Editors get no completion or validation.
- **Proposal:** Make typed structs the single source of truth (FrontMatter, QuestionSettings, CanvasQuiz, CanvasItem, ProjectFile, and the existing model::File for `.quiz.yml`), derive the schema with schemars (from memory) and ship it as `schemas/quizmd-2.schema.json` (draft 2020-12) with `$defs` for each. `quizmd schema [front-matter|question|project|quiz-yml]` prints it; `quizmd check` validates against it and reports YAML/TOML line numbers with did-you-mean for unknown keys. Policy encoded in the schema: `additionalProperties: false` on core objects, `patternProperties: {"^x-": {}}` everywhere, `canvas.settings` left open (`additionalProperties: true`) because it mirrors a vendor API. Type-conditional rules ("`max_words` only on essays") stay in the parser because the question type is inferred from answer lines, not declared — be honest that the schema cannot express them. Editor wiring, with limits stated: yaml-language-server's modeline `# yaml-language-server: $schema=<url>` and `yaml.schemas` globs are documented for YAML files (https://github.com/redhat-developer/yaml-language-server); its README does not mention Markdown front matter, so in practice the schema helps `.quiz.yml` and `_quiz.yml` in editors immediately, `quizmd.toml` via Taplo's `#:schema` directive (from memory), and `.quiz.md` front matter only through `quizmd check` or a future LSP. Sketch: {"$schema":"https://json-schema.org/draft/2020-12/schema","$id":".../quizmd-2.schema.json","type":"object","required":["title"],"additionalProperties":false,"patternProperties":{"^x-":{}},"properties":{"quizmd":{"const":2},"title":{"type":"string"},"description":{"type":"string"},"shuffle_answers":{"type":"boolean"},"due":{"type":"string","format":"date-time"},"vars":{"type":"object","additionalProperties":{"type":["string","number","boolean"]}},"defaults":{"$ref":"#/$defs/questionSettings"},"canvas":{"$ref":"#/$defs/canvasQuiz"}},"$defs":{"questionSettings":{"type":"object","additionalProperties":false,"properties":{"points":{"type":"number","exclusiveMinimum":0},"shuffle":{"type":"boolean"},"scoring":{"enum":["partial","all-or-nothing"]},"answer_points":{"type":"object","propertyNames":{"pattern":"^[a-z]$"},"additionalProperties":{"type":"number","minimum":0}},"min_words":{"type":"integer","minimum":0},"max_words":{"type":"integer","minimum":0},"max_files":{"type":"integer","minimum":0}}},"canvasQuiz":{"type":"object","additionalProperties":false,"properties":{"published":{"type":"boolean"},"assignment_group":{"type":"string"},"grading_type":{"type":"string"},"outcomes":{"type":"array","items":{"type":"string"}},"points_possible":{"type":"number"},"settings":{"type":"object"}}}}}
- **Inspired by:** yaml-language-server https://github.com/redhat-developer/yaml-language-server ; Quarto's schema-validated YAML (from memory) ; schemars, Taplo, SchemaStore (from memory)

Before:

````text
const FRONT_KEYS: &[&str] = &["title", "published", "points_possible", "grading_type", "group", "outcomes", "due_at", "unlock_at", "lock_at", "instructions", "quiz_settings"];
````

After:

````text
quizmd schema front-matter > quizmd-2.schema.json
quizmd check --format json quizzes/*.quiz.md

# a1.quiz.yml (build output)
# yaml-language-server: $schema=https://example.org/schemas/quizmd-2.quiz.schema.json
````

- **Auditor:** The drift and silent-acceptance facts are verified: FRONT_KEYS and SETTING_KEYS are hand lists, `quiz_settings: 5` is ignored, and an `outcomes` string is split on commas and spaces. Typed structs as the single source are worth doing. The schema itself is oversold for this audience.
1. By the researcher's own admission, editors cannot apply it to .quiz.md front matter, and it cannot see header lines at all; those are the only things an instructor writes.
2. Validating with a JSON Schema engine in addition to serde is redundant and gives worse messages than typed deserialisation with spans.
3. The sketch has `required: [title]`, which contradicts the kept `Quiz title:` line and project-level defaults.
4. The sketch's `answer_points` pattern `^[a-z]$` is narrower than the parser (choice letters are `[a-zA-Z]`).
5. The alias table and the case-insensitive header keys of meta-02 and meta-13 are not expressible through a schemars derive without hand work.
Priority should be medium, not high.
- **Revised:** Typed serde structs (FrontMatter, CanvasQuiz, QuestionSettings, ProjectFile, model::File) with deny_unknown_fields are the validator; errors carry line numbers and did-you-mean. `quizmd schema` prints a generated JSON Schema as a derived artifact for `.quiz.yml` and for external tools, with a CI test that it matches the structs. Do not ship a second validation path. `title` is not required in the schema; the check 'a quiz has a title from some source' stays in compile. Generate the key tables in docs/format.md from the same structs. Priority medium.

Example:
quizmd schema quiz-yml > schemas/quiz.schema.json
# a1.quiz.yml
# yaml-language-server: $schema=./schemas/quiz.schema.json
- **Factual errors found:** yaml-language-server does support draft 2020-12 and the modeline syntax is as quoted; its README does not mention Markdown front matter (confirmed). schemars, Taplo's `#:schema` and SchemaStore are from memory on both sides. `points` exclusiveMinimum 0 matches the parser (`p > 0.0`).

### meta-10-strict-metadata-parsing: Close the silent-acceptance holes in metadata parsing

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Several inputs are accepted and quietly do something else. parse.rs: a front matter that is not a mapping is replaced by an empty map (`_ => serde_json::Map::new()`), so `---\n- title: X\n---` or a bare string loses all metadata without a message; an empty `---\n---` question block is a valid no-op; front matter not on physical line 1 becomes question settings. compile.rs: `quiz_settings` that is not a mapping is ignored; `points_possible` in front matter silently overrides the computed sum of question points; `text()` stringifies any YAML value via `model::str`, so `title: [a, b]` or `title: 5` is coerced rather than rejected; duplicate-key behaviour is whatever the YAML library does.
- **Proposal:** Specify and enforce: front matter must be a mapping (error otherwise, with the line); every key is type-checked by the schema (meta-09), no coercion except number-to-string for `title`; duplicate keys are errors in both YAML and TOML; leading blank lines and `<!-- -->` / `%` comments are allowed before the front matter fence (so a licence header comment does not change the meaning of the file); an unterminated fence reports the opening line. Turn `canvas.points_possible` from an override into either an explicit override with a warning when it differs from the sum, or a check ("declared 10, questions total 7") — pick one and document it; the check is the more useful default for instructors. Report all metadata errors in one pass rather than first-error-only where cheap. Trade-off: files that accidentally relied on coercion (e.g. numeric titles) start failing; these are few and the messages can name the fix.
- **Inspired by:** MyST frontmatter validation https://mystmd.org/guide/frontmatter ; Quarto YAML validation (from memory)

Before:

````text
---
- title: Caches        # a list, not a mapping: accepted, all metadata dropped
---

---
title: Caches
points_possible: 10     # silently replaces the real total
quiz_settings: true     # silently ignored
---
````

After:

````text
error: caches.quiz.md: line 1: front matter must be a mapping of key: value pairs, found a list
error: caches.quiz.md: line 4: canvas.settings must be a mapping, found true
warning: caches.quiz.md: line 3: canvas.points_possible is 10 but the questions total 7
````

- **Auditor:** Every hole listed is real in the code: non-mapping front matter becomes an empty map; an empty settings block is a no-op; `quiz_settings` that is not a mapping is skipped; `points_possible` overrides the computed total; `text()` stringifies any value. Closing them is high value. Two details are wrong.
1. 'Allow leading blank lines and comments before the fence' breaks gray-matter and previewer compatibility (both need the fence at byte 0) and contradicts the tools_to_support claim; see meta-01. Give a targeted error instead.
2. 'Pick one' for points_possible is not a specification. There is a legitimate reason for an override (verbatim items, and items the exporter leaves out), so it should be a declared total that warns on mismatch.
Also, `%` is not a comment inside YAML or TOML, so 'comments before the fence' would have meant three comment syntaxes at the top of the file.
- **Revised:** 1. Front matter must be a mapping, or it is an error with the line.
2. Every key is type-checked. The only coercion is number to string for `title`.
3. Duplicate keys are errors in both languages.
4. The fence must be on line 1. A `---` block preceded only by blanks or comments gets 'front matter must start on line 1'.
5. An unterminated fence reports its opening line.
6. An empty question settings construct is an error.
7. `canvas.points_possible` is kept as an explicit declared total: a warning when it differs from the sum of question points, never silent.
8. Collect all metadata errors in one pass.

Example:
error: caches.quiz.md: line 1: front matter must be key: value pairs, found a list
error: caches.quiz.md: line 3: front matter must start on line 1 (move the comment below the closing ---)
warning: caches.quiz.md: line 4: canvas.points_possible is 10 but the questions total 7
- **Factual errors found:** The MyST page does not describe validation of unknown keys (checked), so citing it as a precedent for strict validation is unsupported. Quarto validation is from memory.

### meta-11-portable-ids-and-tags: Separate a portable question `id` and `tags` from the Canvas item id

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** `Id: 1502689` is documented as "before a question or text region: the Canvas item it is" — the only identity a question can have is a vendor database id, it is required for text regions ("a text region becomes a New Quizzes stimulus, which the API cannot create: add it in Canvas and give this region its Id: line"), and it is forbidden in question files. There is no way to tag a question with topic, difficulty or learning outcome, although quiz-level `outcomes:` exists. QTI identifiers are generated from position, so reordering questions changes them.
- **Proposal:** Add portable question metadata as header lines: `Id: amat-latency` (a slug, unique per quiz, used to derive stable QTI item identifiers and as the target for future cross-references/analytics), `Tags: caches, amat`, optionally `Outcomes:`. Move the Canvas item reference to `Canvas id: 1502689` (meta-04). Because this changes the meaning of an existing keyword, make the transition loud: in 2.0 an all-digit `Id:` value is an error with the hint "Canvas item ids are now written `Canvas id:`", and `migrate` rewrites it. Tags and ids flow into `build` output and into QTI metadata where the version has a slot (QTI 2.1 manifest LOM keywords, from memory). Trade-offs: slugs are one more thing to keep unique (make them optional; auto-derive from file + ordinal when absent); changing identifier derivation changes exported bytes, which conflicts with the current byte-for-byte parity test against the Go reference — parity would have to be scoped to a legacy mode.
- **Inspired by:** Pandoc/Djot `{#id}` identifiers https://raw.githubusercontent.com/jgm/djot/main/doc/syntax.md ; Hugo taxonomies (from memory) ; QTI item identifiers

Before:

````text
Id: 1502689
Title: Predictors
Points: 0.5
1.  Which predictor had the fewest mispredictions?
````

After:

````text
Id: bp-fewest-mispredictions
Title: Predictors
Points: 0.5
Tags: branch-prediction, gem5
Canvas id: 1502689
1.  Which predictor had the fewest mispredictions?
````

- **Auditor:** The facts hold. `Id:` is the Canvas item id, required for stimuli and forbidden in question files. QTI 1.2 item identifiers are `hash_id("{quiz ident}\0{i}")` with the quiz ident hashed from the title (qti/v12.rs lines 56-61), so both reordering and retitling change them. Tags are a clear gap. The proposal, however, reuses the keyword `Id:` with a new meaning in the same release, which is the worst kind of break, and adds slugs with no consumer named. The stable-identifier benefit depends on whether Canvas matches re-imported items by identifier, which the researcher does not establish and I have not verified. Tags written inline as `Tags: a, b` also need a value grammar (comma-separated, no spaces inside a tag) and a quiz-level and question-file-level counterpart.
- **Revised:** Split the proposal in two.
(a) Now: rename the Canvas reference to `Canvas id:`. Keep `Id:` reserved and rejected in 2.0, with the hint 'Canvas item ids are now written Canvas id:', and no new meaning yet. Add `Tags: caches, amat` (comma-separated; letters, digits, `-`, `_`) at question level and `tags:` in front matter and question-file front matter, emitted in `build` output.
(b) Later, behind a named consumer (stable QTI identifiers or cross-references): introduce a portable key under a new word such as `Key: amat-latency`, unique per quiz, and only then change identifier derivation, with parity against the Go reference scoped to files that have no keys.

Example:
Title: Predictors
Points: 0.5
Tags: branch-prediction, gem5
Canvas id: 1502689
1.  Which predictor had the fewest mispredictions?
- **Factual errors found:** The QTI 2.1 LOM keywords slot is from memory and unverified. Djot/Pandoc `{#id}` is cited as inspiration but is not the proposed syntax.

### meta-12-format-version-and-migrate: A format version key and a `quizmd migrate` rewriter

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** Nothing in a file says which syntax it is written in; docs/format.md describes a single implicit version. 2.0 will change the meaning of existing constructs (`---` after line 1, `Id:`, top-level `quiz_settings`, `{{ .Vars.x }}`), and a 1.x file fed to a 2.0 parser would otherwise produce confusing errors or, worse, parse differently.
- **Proposal:** Add an optional `quizmd: 2` key in front matter (and `quizmd = 2` in the project file, which sets the default for the tree) — like Cargo's `edition` or Compose's `version` (from memory). Absent key: 2.0 parses as v2 but, on hitting a v1-only construct, emits one error that names the construct and says "this looks like a quiztext 1.x file; run `quizmd migrate FILE`". `quizmd migrate` is a source-to-source rewrite preserving comments and line order: per-question `---` blocks to header lines, `Id: <digits>` to `Canvas id:`, vendor keys under `canvas:`, `instructions` to `description`, `{{ .Vars.x }}` to `{{ x }}`, ```` ```item ```` to ```` ```canvas-item ````, and it stamps `quizmd: 2`. Ship `--check` (exit 1 if a file would change) for CI. Verify migrations by asserting `build` output is identical before and after — the existing byte-for-byte fixture comparison makes this cheap. Trade-off: maintaining a v1 reader inside the migrator for at least one major version.
- **Inspired by:** Cargo editions, Compose file version, `cargo fix --edition` (all from memory)

Before:

````text
---
title: Gem5 basics
published: false
due_at: "{{ .Vars.due }}"
---
````

After:

````text
---
quizmd: 2
title: Gem5 basics
due: "{{ due }}"
canvas:
  published: false
---
````

- **Auditor:** A migrator with `--check`, verified by comparing `build` output before and after, is the right way to pay for the breaking changes, and the v1 constructs listed are all mechanically detectable. The version key is the weak part. As specified, a file without the key is parsed as v2 and v1 files never carry it, so in 2.0 the key decides nothing. Stamping `quizmd: 2` into every instructor's file is noise, and it puts the tool name in the data. Not addressed: the migrator must rewrite text, not round-trip through serde, to keep comments and key order in front matter; moving keys under `canvas:` while preserving comments is the hard case and needs fixtures. It must also migrate question files, where the line-1 block changes meaning.
- **Revised:** Ship `quizmd migrate [--check] FILES` as a line-level rewriter. It converts settings blocks to header lines, `Id: <digits>` to `Canvas id:`, vendor keys to `canvas:`, `{{ .Vars.x }}` to `{{ x }}`, and the item block's name. It covers .question.md files and refuses, with a message, where it cannot preserve a comment. The 2.0 parser recognises each v1 construct and emits one error naming it and the migrate command. Accept an optional `format: 2` key for future use, but do not write it by default and do not require it. The migration test asserts identical `build` output across all fixtures.

Example:
$ quizmd migrate --check quizzes/
quizzes/a1.quiz.md: would change (3 settings blocks, 1 Id: line, 2 vendor keys)
- **Factual errors found:** Cargo editions and the Compose `version` key are from memory. The Compose `version` key was later made obsolete as unhelpful, which argues against the stamp (also from memory).

### meta-13-key-naming-and-portable-dates: One naming convention and portable types for dates, durations and points

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Key names mix three vocabularies: Canvas API names (`due_at`, `unlock_at`, `lock_at`, `points_possible`, `quiz_settings.session_time_limit_in_seconds: 1800` paired with `has_time_limit: true`), text2qti prose keys with apostrophes (`Can't go back:`, `One question at a time:`), and the tool's own snake_case (`answer_points`, `max_words`). Two different spellings mean the same thing at different levels (`Points:` line vs `points_possible` in `.quiz.yml`; `Shuffle answers:` vs `shuffle`). Negative-sense options invert on the way through (`Can't go back: true` becomes `allow_backtracking: false`). Dates are opaque strings passed through unvalidated.
- **Proposal:** Write the rule down: canonical keys are lower snake_case, positive-sense booleans, no vendor suffixes in the core; header lines accept the same key with spaces and any case. Core names: `due`, `available_from`, `available_until` (RFC 3339 with offset, or a native TOML datetime; validate and reject dates without a zone unless the project file sets `timezone`), `time_limit` as a duration (`30min`, `1h30m`, or ISO 8601 `PT30M`) instead of a boolean plus seconds, `points` everywhere a point value is written. Keep every old spelling as a documented alias table in the schema (MyST does exactly this — e.g. `jupyter`/`thebe`, `twitter`/`x` — https://mystmd.org/guide/frontmatter), warn on aliases, and let `migrate` normalise. Canvas-shaped names remain valid inside `canvas:` where they mirror the API. Trade-off: an alias table is permanent surface area; cap it at the 1.x names and never add new aliases.
- **Inspired by:** MyST key aliases https://mystmd.org/guide/frontmatter ; TOML native datetimes ; text2qti options https://github.com/gpoore/text2qti

Before:

````text
due_at: "2026-12-10T23:59:00-07:00"
lock_at: "2026-12-12T23:59:00-07:00"
quiz_settings:
  has_time_limit: true
  session_time_limit_in_seconds: 1800
---
Can't go back: true
````

After:

````text
due: 2026-12-10T23:59:00-07:00
available_until: 2026-12-12T23:59:00-07:00
time_limit: 30min
allow_backtracking: false
---
````

- **Auditor:** Writing down one naming rule (snake_case, positive-sense booleans) is good, and the inversion of `Can't go back` is verified in apply_options. The rest conflicts with other suggestions or adds syntax.
1. It renames due_at, unlock_at and lock_at to core names, although only the Canvas-dialect export uses them (see meta-04). Instructors lose the ability to look the key up in Canvas documentation.
2. `time_limit: 30min | 1h30m | PT30M` is a new three-dialect duration mini-language for a setting the exporters do not currently write.
3. A permanent alias table with warnings, next to a migrator, is two mechanisms for one job, and it doubles the surface the schema and docs must describe.
4. It overlaps heavily with meta-03 and meta-04; it should be folded into them, not carried as a separate medium item.
Validating dates as RFC 3339 with an offset is worth keeping.
- **Revised:** Fold into meta-03 and meta-04. Rules:
- Front matter keys are lower snake_case with positive-sense booleans. Header lines are the fixed phrases from meta-02.
- Canvas-only keys keep Canvas's names under `canvas:`.
- Date values must be RFC 3339 with an offset (or a TOML offset date-time), validated at check time with a message that shows a correct example.
- No duration type until an exporter writes a time limit; when it does, use a plain number of minutes (`time_limit_minutes: 30`).
- No alias table: old spellings are errors with a migrate hint.

Example:
---
title: Assignment 1
allow_backtracking: false
canvas:
  due_at: "2026-12-10T23:59:00-07:00"
---
- **Factual errors found:** MyST does present `jupyter`/`thebe` and `twitter`/`x` as alternative names (confirmed), though the page does not call them aliases or describe warnings. No time-limit handling was found in the QTI exporters, so 'portable time_limit' has no implementation behind it today.

### meta-14-machine-readable-metadata-output: Emit metadata and diagnostics as JSON with source locations

- **Verdict:** accept · **priority:** medium · **breaking:** no
- **Problem:** The only machine-readable view is `quiztext build`, which prints the compiled Canvas-shaped model (`entry_type`, `interaction_type_slug`, generated HTML) — the authored metadata (which keys were set, where, in which file after `Include:`) is gone by then. Errors are single text lines (`error: caches.quiz.md: line 2: ...`) and only the first is reported. The crate's `parse::Quiz` keeps front matter as an untyped map and per-question settings without spans.
- **Proposal:** Add `quizmd meta FILE --format json` that prints the parsed (not compiled) document: effective quiz metadata with the origin of each value (project file / front matter / CLI), and for each question its id, type, points, tags, resolved settings, source file and line range. Add `--format json` to `check` with `{file, line, column, code, message, hint}` records and stable diagnostic codes (the README already has codes for export warnings: `UnsupportedQuestionType`, `UploadLimitDropped`, ...; extend the same idea to metadata errors). This is what makes the format "machine-readable" for other tools — editors, CI, question-bank indexers, LLM-based authoring — without them re-implementing the line grammar, and it is the foundation for an LSP. Analogues: `pandoc -t json` AST, `quarto inspect`, `hugo list --format` (all from memory). Trade-off: the JSON shape becomes a compatibility surface; version it (`"quizmd": 2`) and cover it with its own schema.
- **Inspired by:** pandoc JSON AST, quarto inspect (from memory) ; existing Package::diagnostics codes in README.md

Before:

````text
error: caches.quiz.md: line 2: a multiple choice question needs at least two choices and exactly one marked correct with *
````

After:

````text
$ quizmd check --format json caches.quiz.md
{"file":"caches.quiz.md","line":4,"column":3,"code":"unknown-key","message":"unknown front matter key \"quiz_setings\"","hint":"did you mean canvas.settings?"}

$ quizmd meta caches.quiz.md --format json
{"quizmd":2,"quiz":{"title":{"value":"Caches","from":"caches.quiz.md:2"}},"questions":[{"id":"levels","type":"choice","points":2,"lines":[8,11],"settings":{"shuffle":{"value":false,"from":"defaults"}}}]}
````

- **Auditor:** Accurate about today: `build` prints only the compiled Canvas-shaped model, parse and compile return the first error only, and README already defines stable codes for export warnings (for example UnsupportedQuestionType). JSON diagnostics with file, line, code and hint, plus a dump of the parsed document, are cheap in a line-oriented parser that already tracks line numbers, and they are what editors, CI and later an LSP need. Caveats:
- Column numbers are not tracked today; make them optional.
- The provenance (`from`) fields only matter if the project file of meta-07 lands.
- Keep one command (`check --format json`, `check --explain`) instead of adding a separate `meta` command twice (it also appears in meta-07).
Medium priority is right.
- **Factual errors found:** `pandoc -t json`, `quarto inspect` and `hugo list` are from memory and not checked.

**Missed, per the auditor:**

- Scope and binding rules for header lines are never specified. Once every setting is a `Key: value` line, the spec must say: where quiz-level option lines may appear (only before the first question or header run); what a header run binds to (`N.`, `Text:`, `Text title:`, item block, and whether `Include:` may take overrides such as Points, which parse.rs rejects today); whether blank lines or comments may split a run; and that duplicate keys in a run are errors. Without this the new syntax is as position-dependent as the block it replaces.
- Markdown inside YAML or TOML values is a trap for non-programmers. A title or description starting with `*`, a backtick, `[`, `#`, `>`, `!`, `@` or `&`, or containing `: ` or ` #`, fails or is silently truncated in YAML. The spec needs a rule (prose lives in `Quiz description:` or block scalars) and targeted errors that say 'quote this value' with the corrected line.
- gray-matter compatibility needs to be stated precisely, not assumed. Verified from its source and README: the delimiter must be at byte 0; the language word is trimmed (`--- toml` works); `----` is not front matter; the close is the first `\n---` (so a column-0 `---` inside a TOML multi-line string ends the block); TOML is not a built-in engine. A conformance fixture set for these cases should be part of the spec.
- YAML and TOML data-model mismatches beyond dates: TOML has no null (compile.rs treats YAML null as absent); TOML integers versus floats for points (`points = 2` versus `2.0`); TOML local date and local date-time types; YAML 1.1 leftovers users expect (`yes`/`no`, unquoted `12:30`). Each needs a stated rule and an error message, or the two languages are not one model.
- Per-answer metadata is addressed by letter (`answer_points: {b: 1, c: 0.5}`), which silently goes stale when choices are reordered or inserted. The metadata design should consider putting partial credit on the choice line itself (for example a marker such as `b) [0.5] L2`, or a `Points:` line under the choice like `...` feedback), and say how per-blank and per-pair data would be attached in future.
- The `.quiz.yml` build output is a second, Canvas-shaped metadata surface (entry_type, interaction_type_slug, points_possible) that `qti` also accepts as input. Namespacing the authored form without deciding whether this model is also versioned, renamed or frozen leaves the 'machine-readable' half of the format undefined.
- Relationship to the Go reference (canvas-sync) as a co-reader of the same .quiz.md files and course.yml. If it stays in use, every syntax change (variables, namespacing, header lines) forks the source format, not only the output bytes. The plan needs an explicit decision: 2.0 files are quizmd-only, or `quizmd build` output remains the interchange point for canvas-sync.
- No escape or literal mechanism is defined for the metadata syntaxes: a literal `{{` in a front matter string, a tag containing a comma, a Title that begins with a keyword, or a header value that needs leading or trailing spaces.
- Uniform keyword case rule. Today each pattern allows only its first letter in either case (`[Tt]itle:`), text2qti documents options in lowercase, and `TITLE:` or `Quiz Description:` fail with 'unrecognized line'. The spec should state one rule for all keywords and give a did-you-mean error for near misses instead of the generic message.
- Stimulus linkage as metadata. A text region needs a Canvas id and questions presumably attach to it by position; a portable design needs an explicit way to say which questions belong to a passage (a range, or a reference to the region), especially if the stimulus is to export to QTI 2.1 for other systems. I did not verify how attachment works today.
- Error-message design for the migration itself was treated as an afterthought. For a non-programmer audience the highest-value metadata work may be the diagnostics: every v1 construct, every near-miss key and every YAML quoting failure should name the line, show the corrected text, and avoid serde's raw wording (today the user sees `unknown field title, expected one of ...` from serde).

## Novice usability


### novice-01-silent-misparse: Turn the silent mis-parses into errors with a hint (lint pass before any syntax change)

- **Verdict:** accept · **priority:** high · **breaking:** no
- **Problem:** Several natural novice spellings are accepted and mean something else. Verified against target/debug/quiztext and parse.rs: (1) a Markdown bullet list of choices, `- Paris` / `- Rome` at column 0, matches the `-` incorrect-feedback pattern; each line overwrites `q.incorrect` and the only error is the unrelated `question needs answers, a response line (____, ^^^^, =) or [[blanks]]`. (2) `* a) x` (space after the star) is read as a short answer whose text is `a) x`, giving `a short-answer question cannot also be choice`. (3) Ordering written `1. a` / `2. b` instead of `1)` / `2)` becomes two new questions. (4) `Points: 2` written under the question line stays pending and silently attaches to the NEXT question; it is only an error if it is the last thing in the file. (5) `[[Contains: y]]` (capital C) and `[[a | b]]` become exact answers with the literal text `Contains: y` / `a | b`. (6) Choices indented 3+ spaces under `1. ` are swallowed into the question text.
- **Proposal:** Add a diagnostics layer that recognises these near-misses and reports them as errors (or warnings under a `--lenient` flag) naming the intended form. Specific rules: `-`/`+` feedback given twice on one question is an error; a `*` short answer whose text starts with `<letter>)` is an error suggesting `*a)`; a question with no answers followed immediately by another `N.` line suggests `N)` for ordering; `Title:`/`Points:` directly after a question line with no blank line between says 'put Points: above the question'; blank prefixes are matched case-insensitively and an unknown `word:` prefix that is within edit distance 2 of contains/regex/select is an error; question text whose continuation lines look like `a)` or `*a)` warns that choices must start at column 0. None of this changes the meaning of any file that compiles correctly today, so it can ship first.
- **Inspired by:** Own probing of target/debug/quiztext; Rust/Elm-style diagnostics; text2qti README https://github.com/gpoore/text2qti

Before:

````text
1.  Capital of France?
- Rome
- Paris
=> error: line 1: question needs answers, a response line (____, ^^^^, =) or [[blanks]]
````

After:

````text
error: quiz.md:2:1: '- Rome' is feedback for an incorrect answer, and this question already has one.
  hint: choices are written 'a) Rome'; mark the right one '*b) Paris'
````

- **Auditor:** Verified against parse.rs: '-' matches incorrect_feedback and overwrites q.incorrect; '* a) x' matches shortans (Single); pending Points:/Title: attach to the next question and only error at EOF; parse_blank compares prefixes case-sensitively and falls through to Exact; gather() swallows over-indented choice lines. All proposed checks are lints on input that is already wrong or meaningless, so shipping them first is right. Two caveats for the implementer: (a) the continuation-looks-like-a-choice warning must be limited to `a)`, `*a)`, `[*]`, `[ ]` shapes; tests/fixtures/markdown.quiz.md legitimately has an indented `- [x] a done task` and nested lists inside question text. (b) The rule 'Points: directly under a question line is an error' contradicts novice-11, which makes that position legal; pick one (I recommend this one, see novice-11).
- **Factual errors found:** Item (3) is not silent: `1. a` / `2. b` under an answerless question fails with 'question needs answers...' reported on the first question's line (finish() runs when the next question starts). It is an unhelpful error, not an accepted mis-parse. Making blank prefixes case-insensitive is a grammar change, not a lint; it belongs in novice-09.

### novice-02-diagnostics-quality: Error messages: column, source excerpt, did-you-mean, all errors at once, no Canvas-API jargon

- **Verdict:** accept · **priority:** high · **breaking:** no
- **Problem:** Errors are one per run and line-only: `error: caches.quiz.md: line 2: unrecognized line "## What?"`. `unrecognized line` is the answer to every unknown construct (`# Quiz`, `A. x`, `[x] a`, `__`, `____ write here`, `1.What?`, an unindented wrapped line, a stray paragraph) with no hint about which marker was probably intended. Some messages are wrong or leak implementation: a bare numeric that fails says `expected "<integer>", ...` although `= 5.5` is accepted (parse_numeric calls number(), which takes decimals); the type names in conflicts are internal (`a short-answer question cannot also be choice`); `GROUP` and text regions answer with Canvas API statements (`which the API cannot create`) that mean nothing to someone exporting QTI. Front matter errors carry no line number (`front matter: unknown key "titel" (expected one of ...)`) and do not suggest `title`.
- **Proposal:** Collect diagnostics instead of returning on the first error (recover at the next question line). Give each a file:line:col span, a one-line source excerpt with a caret, a stable code (E0xx) documented in docs/errors.md, and where possible a `hint:`. Add a table of near-miss recognisers for unknown lines: `#`-headings ('use `Quiz title:` or front matter `title:`; section headings are not supported'), `A.`/`a.`/`(a)` ('choices are `a)`'), `[x]` ('use `[*]`' until suggestion 4 lands), `__` ('an essay line is three or more underscores, alone on the line'), unindented continuation ('indent wrapped lines to line up with the text above'), `1.What` ('put a space after `1.`'). Use Levenshtein did-you-mean for unknown front-matter and settings keys and for `Keyword:` lines. Fix the `<integer>` wording. Offer `--message-format json` so editors and CI can consume them.
- **Inspired by:** rustc/miette/ariadne diagnostics (from memory); own probing

Before:

````text
error: quiz.md: line 2: unrecognized line "the answer?"
````

After:

````text
error[E012]: quiz.md:2:1: this line is not part of the question above
  2 | the answer?
    | ^ indent wrapped lines by 4 spaces so they line up with the question text
````

- **Auditor:** All quoted messages exist in parse.rs (unrecognized line, the '<integer>' wording although number() accepts decimals, 'a short-answer question cannot also be choice', the API-flavoured GROUP and stimulus messages, front matter errors without a line). Error::at carries only a line and parsing returns on first error, so multi-error + spans + hints is real work but entirely line-oriented and non-breaking. Recovering at the next `N.` line is the correct sync point. Keep the near-miss table in one place shared with docs. Minor: stable E-codes and JSON output are nice-to-have, not novice-facing; schedule after the hints.

### novice-03-continuation-indent: Relax continuation indentation: any indent of 2+ spaces (or a tab) continues the item above

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** `the text after it may continue on following lines indented to where the text started`. The required indent is the byte width of the marker plus all its trailing whitespace (`width(&line[..end])` in gather()), so it is 4 after `1.  `, 3 after `1. `, 4 after `10. `, 5 after `...  ` and 4 after `*a) `. A line indented less is `unrecognized line`; `Title:` uses a different rule (2 spaces); `Category:` items use a third (any indent). A novice has to count columns, and an editor that re-indents to 2 spaces breaks the quiz. Conversely, indenting 4 more than needed silently turns the text into a Markdown code block.
- **Proposal:** One rule for every marker: a non-blank line that starts with at least 2 spaces or a tab and matches no column-0 marker continues the current item. The common leading indent of the continuation lines is stripped (dedent, like YAML block scalars or Python textwrap.dedent), so relative indentation for nested lists and code blocks survives. Blank lines between indented paragraphs stay as now. Also consider allowing the unindented lazy continuation that CommonMark allows for paragraphs, but only as a warning-level recovery, since it is ambiguous with markers. Migration: every file valid today stays valid except one that deliberately over-indents by 4+ to get an indented code block under a first line of text; `quiztext migrate` rewrites those to fenced code. Document 'tabs count as 4' once, or reject mixed tabs/spaces with a clear error.
- **Inspired by:** CommonMark list-item continuation; YAML block scalar dedent; text2qti README https://github.com/gpoore/text2qti

Before:

````text
1. What is
 the answer?        <- error: unrecognized line
10. Explain.
    More.            <- ok only because 10.+space is 4 wide
````

After:

````text
1. What is
  the answer?        <- ok: any indent of 2+ continues

  A second paragraph.
````

- **Auditor:** The diagnosis is right (three different rules: gather() uses marker width incl. trailing whitespace, gather_title() uses 2 spaces, indented() uses any indent). But the proposed fix, 'strip the common leading indent of the continuation lines', is needlessly breaking and breaks a case that is in the repo's own fixtures: markdown.quiz.md uses deeper-indented code/list content under a question, and a question whose only continuation is an indented code block would lose the block. It also makes the silent 'choices swallowed into question text' trap from novice-01 strictly worse (any 2-space-indented `a)` line now disappears into the stem). The 'lazy unindented continuation' idea should be dropped outright: every column-0 line is a marker, and accepting stray column-0 text destroys typo detection for keywords.
- **Revised:** Non-breaking rule: strip indent = min(text-start column of the marker line, smallest indent among the item's non-blank continuation lines), with a floor of 1 space or a tab. If every continuation line reaches the text column the result is byte-identical to today; only files that are errors today gain meaning. Apply the same function to Title:/Text title: (still joined into one paragraph) and Category: items. Never accept column-0 continuation. Add a warning when a dedented continuation line matches a choice/answer marker (`a)`, `*a)`, `[*]`, `[ ]`, `[x]`, `=`, `____`): 'this looks like an answer but is indented, so it is part of the question text; start it at column 0'. Tabs: keep 'tab = to next multiple of 4' and error on mixed tabs/spaces inside one item.

Example (valid after, error today):
1. What is
  the answer?

  Second paragraph.
Example (unchanged):
1.  Consider:

        for (i...)   <- still an indented code block
- **Factual errors found:** text2qti's README states the rule as 'indented to at least the same level as the start of the first paragraph on the initial line' and says width is flexible as long as it is consistent within the element; so the current behaviour is text2qti's, not a quirk of this port. The claim that only deliberate over-indentation breaks is understated (see fixtures).

### novice-04-choice-markers: Accept the choice spellings people actually type: `[x]`, `- [x]`, `A.`, `(a)`, upper/lower case

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Multiple choice is `a)` with `*a)` for the right one; multiple answers is `[*]` / `[ ]`. Nothing else is accepted: `[x] a` is `unrecognized line`, `A. x` is `unrecognized line`, `- [x] a` is silently incorrect-feedback. `[*]` is a text2qti invention; every Markdown user and every other Markdown quiz tool I checked uses the task-list `[x]`. The star position is also unguessable from memory (`*a)` vs `a*)` vs `a) x *`), and `*` followed by a space flips the question to short answer.
- **Proposal:** Keep `*a)` and `[*]` as valid forms. Additionally accept: `[x]`/`[X]` as correct in multiple answers; GitHub task-list lines `- [x]` / `- [ ]` / `* [x]` as the same thing (this makes the file render as checkboxes in any Markdown preview); `a.` / `A.` / `(a)` as choice labels equivalent to `a)`; and a trailing-mark error with a fix-it for `a) Paris *`. Decide and document one canonical form that `quiztext fmt` emits (suggest `*a)` and `[x]`). Trade-off: `- [x] text` currently parses as incorrect-feedback whose text is `[x] text`, and `a.`/`A.` at column 0 are currently errors, so only the first is a behaviour change, and an implausible one; flag it in the migration notes. Do not accept bare `- choice` bullets for single-choice questions: there is no place to mark the answer and it collides with `-` feedback (see suggestion 5).
- **Inspired by:** quizdown https://www.github.com/jjfiv/quizdown ; mkdocs-quiz https://ewels.github.io/mkdocs-quiz/quick-start (accepts [x], [X], []); examark https://data-wise.github.io/examark/markdown/syntax/ ; GFM task lists

Before:

````text
3.  Which are caches?
[*] L1D
[ ] TLB
[*] L2
````

After:

````text
3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2

(or, rendering as checkboxes in a preview)
- [x] L1D
- [ ] TLB
````

- **Auditor:** `[x]`/`[X]` as a synonym of `[*]` is sound and additive (pattern today is `\[\*\]` / `\[ ?\]`). The rest over-reaches. (1) Six spellings of a choice (`a)`, `a.`, `A.`, `(a)`, `- [x]`, `* [x]`) make the format harder to teach, highlight and re-implement; the stated goal is a clean spec. (2) Task-list lines always produce a multiple-answers question; an instructor who writes a single-correct `- [x]` list (which quizdown and mkdocs-quiz treat as single choice) silently gets checkboxes instead of radio buttons. (3) `* [x] text` is a valid short-answer line today (answer text '[x] text'), a second behaviour change the researcher did not list. (4) `- [x]` makes `-` mean two things depending on what follows.
- **Revised:** Accept in the grammar: `[x]`/`[X]` = `[*]` (canonical form for fmt: `[x]`, since it previews as a checkbox-like token and matches GFM habit). Optionally accept `- [x]` / `- [ ]` as multiple-answers lines only, documented as 'always checkboxes; for one correct answer use *a)'; emit a warning when a task-list question has exactly one checked box. Everything else becomes a targeted error with a fix-it rather than an alias: `A.`/`a.`/`(a)` -> 'write a)'; `a) Paris *`, `a) Paris [x]`, `a) Paris ✓` -> 'put * before the letter: *a) Paris'; `* a)` -> '*a)'. `quiztext migrate`/an importer can rewrite those forms.
- **Factual errors found:** examark does not use a leading `[x]` checkbox: its form is a trailing mark, `b) Paris [x]` (also ✓ / [correct]), for both MC and MA (https://data-wise.github.io/examark/markdown/syntax/). So the proposed 'trailing mark is an error' rejects the closest competitor's actual syntax. The mkdocs-quiz quick-start shows only `- [x]` / `- [ ]`; I could not confirm '[X], []' there. quizdown uses `1. [x]` / `- [x]` list items under a heading (confirmed). Upper-case labels `A)` are already accepted (`[a-zA-Z]\)`); 'only the first is a behaviour change' is wrong (`* [x]` also changes).

### novice-05-feedback-keywords: Keyword aliases for the punctuation-only feedback markers `...`, `+`, `-`, `!`

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** `...` is `general feedback after a question; feedback for a choice after that choice`; `+`, `-` are `feedback on a correct and on an incorrect answer`; `!` is `a solution: an essay's grader notes`. None of the four is guessable, `+`/`-` look like Markdown bullets or a diff, and `...` changes meaning by position: before the first choice it is general feedback, after any choice it belongs to that choice, so there is no way to write general feedback at the end of a question, and a novice who does so silently attaches it to the last choice. `!` is called a solution in one place and grader notes in another, and it is only exported for essays.
- **Proposal:** Add keyword lines, case-insensitive, usable anywhere after the question's first line: `Feedback:` (general, regardless of position), `Correct:` / `If correct:`, `Incorrect:` / `If wrong:`, `Solution:` / `Grader notes:`. Per-choice feedback stays positional but gets a readable alias too: an indented `Feedback:` line under a choice, or `> text` under a choice. Keep `...`, `+`, `-`, `!` as text2qti-compatible short forms so existing files and text2qti users are untouched; `quiztext fmt --long` / `--short` converts between them. Warn when `...` follows the last choice and no other choice has feedback (probably meant as general). Trade-off: more keywords means more words that cannot start a line of free text at column 0, but free text at column 0 is already an error.
- **Inspired by:** Respondus standard format uses `@` lines for feedback (per https://help.biz.colostate.edu/support/solutions/articles/11000076154-standard-formatting-for-importing-quizzes-with-respondus and search summaries; details from memory); GIFT uses `#` and `####` https://docs.moodle.org/en/GIFT_format ; examark `//` and `> [feedback]` https://data-wise.github.io/examark/markdown/syntax/

Before:

````text
1.  Which level is closest to the core?
...  Think about latency.
*a) L1
...  Right, L1 is per core.
b)  DRAM
+   Well done.
-   Look again.

8.  Why are larger lines slower?
____
!   They take more bus cycles.
````

After:

````text
1.  Which level is closest to the core?
*a) L1
    Feedback: Right, L1 is per core.
b)  DRAM
Feedback: Think about latency.
Correct: Well done.
Incorrect: Look again.

8.  Why are larger lines slower?
____
Grader notes: They take more bus cycles.
````

- **Auditor:** Column-0 keyword aliases for `...`, `+`, `-`, `!` are a good, additive idea (all are 'unrecognized line' today) and the positional trap of `...` is real (apply(): feedback goes to q.choices[last] once any choice exists). Problems: (1) 'an indented `Feedback:` line under a choice' is not additive: indented lines are the choice's continuation text today (and more so under novice-03), so this silently changes meaning and breaks the one invariant novices can rely on, 'markers start at column 0'. (2) `> text` under a choice hijacks Markdown blockquote. (3) `Correct:` reads like Aiken/Respondus 'the correct answer is' (`Correct: b`); an instructor will write that and get it stored as feedback. (4) The proposal leaves no readable column-0 form for per-choice feedback. (5) `fmt --long/--short` doubles the canonical forms.
- **Revised:** Column-0 keyword lines, case-insensitive: `Feedback:` = general feedback wherever it appears in the question; `Choice feedback:` (or keep `...`) directly after a choice = that choice; `If correct:` / `If incorrect:` = `+` / `-`; `Grader notes:` = `!` (accept `Solution:` as alias). Keep `...`, `+`, `-`, `!` as the short forms. No indented or `>` forms. Warn when `...` follows the last choice and no other choice has feedback ('did you mean Feedback:?'). Error on `Correct: <single letter>` with hint 'mark the right choice with *b)'. One canonical output for fmt (keywords).

1.  Which level is closest to the core?
*a) L1
Choice feedback: Right, L1 is per core.
b)  DRAM
Feedback: Think about latency.
If correct: Well done.
If incorrect: Look again.
- **Factual errors found:** Respondus '@' feedback: my search of Respondus guides confirmed Type:/Title:/Points: lines but did not surface a verbatim '@' example; I believe it is right (from memory) but it is unverified. GIFT '#'/'####' and examark '//' and '> [feedback]' are confirmed. '`!` is only exported for essays' matches docs ('an essay's grader notes'); text2qti itself uses `!` only for the solutions export, never QTI.

### novice-06-response-keywords: Readable aliases for `____` and `^^^^`, and an explicit `Type:` line

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Essay is `____` and file upload is `^^^^` (optionally `^^^^ pdf, zip`). `____` reads as a blank to fill and is plausible; `^^^^` is not guessable at all. Both must be alone on the line with 3+ characters: `__` and `____ write here` are `unrecognized line`. The question type is always inferred from which marker appears, so a reader has to know the marker table to tell what kind of question they are looking at, and a conflict produces messages like `a short-answer question cannot also be choice`.
- **Proposal:** Accept `Essay` / `Essay:` and `Upload:` / `File upload: pdf, zip` as aliases for the two response lines (keep `____` and `^^^^` for text2qti compatibility). Add an optional `Type:` line before the question, alongside `Title:` and `Points:`, with human names: multiple choice, true/false, multiple answers, short answer, numeric, essay, file upload, fill in the blank, formula, matching, categorization, ordering. When present it is checked against what the markers imply, so mistakes become 'this is declared `Type: multiple answers` but uses `a)` choices' instead of a count error. It also gives a place to force a type where inference is wrong (see suggestion 7). Use the same human names in every error message and in `quiztext build` output. Not breaking: `Type:`, `Essay`, `Upload:` at column 0 are errors today.
- **Inspired by:** Respondus `Type: E`, `Type: MR`, `Type: F`, `Type: MT` lines (https://help.biz.colostate.edu/support/solutions/articles/11000076154-standard-formatting-for-importing-quizzes-with-respondus ; code letters from memory); examark `[MC]`, `[TF]`, `[Essay]` tags https://data-wise.github.io/examark/markdown/syntax/

Before:

````text
9.  Upload your patch.
^^^^ pdf, zip
````

After:

````text
9.  Upload your patch.
Upload: pdf, zip

Type: essay
8.  Why are larger lines slower to fill?
Essay
````

- **Auditor:** `Essay` (alone on the line) and `Upload: pdf, zip` are additive and far more guessable than `^^^^`. Human type names in every message is correct (QuestionType::name() returns reference-internal names). An optional `Type:` assertion line is defensible and mirrors Respondus, but it is a second source of truth and the proposal lets it both assert and override inference; limit the override to the one case that needs it (true/false vs multiple choice). Also relax `____ write here` / `__` into hints rather than leaving them to the generic error.
- **Revised:** Add `Essay` and `Upload:` / `File upload: pdf, zip` as aliases of `____` and `^^^^`. Add optional `Type:` among the pre-question attribute lines with the human names; it is checked against the markers ('declared multiple answers but uses a) choices') and overrides inference only for `Type: multiple choice` on a True/False pair. Use the same human names in all diagnostics and `build` output. Do not accept abbreviations (MC/TF) in the grammar; leave those to a Respondus importer.
- **Factual errors found:** Respondus's multiple-answers code is `Type: MA`, not `Type: MR`; guides list Type: E, F, MT, MA, with MC and TF untyped (e.g. https://help.biz.colostate.edu/support/solutions/articles/11000076154-standard-formatting-for-importing-quizzes-with-respondus and other university guides). examark tags are confirmed but are inline after the number (`1. [MC, 2pts]`).

### novice-07-true-false: Make true/false explicit instead of inferred from the choice text

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** `True/false | a multiple choice whose choices are True and False`. is_true_false() fires when there are exactly two choices whose lowercased text is `true` and `false`. Consequences a novice cannot predict: `Yes`/`No`, `T`/`F`, `True.` or `**True**` give an ordinary multiple choice; adding a third choice changes the question type; and because the type flipped, `shuffle:` and `answer_points:` on the same question become errors with messages that never mention true/false (`answer_points applies to multiple choice questions`). An instructor who really wants a two-option multiple choice labelled True/False cannot have one.
- **Proposal:** Add a one-line form: the question followed by `Answer: true` or `Answer: false` (also `= true` / `= false` as the short form, parallel to numeric). Keep the inferred form working, but (a) say so in the error when a setting is rejected for that reason ('this question is true/false because its choices are True and False'), and (b) let `Type: multiple choice` (suggestion 6) switch the inference off. Optionally let the front matter choose the displayed labels for other languages. Not breaking: `Answer:` and `= true` are errors today (`= true` fails number()).
- **Inspired by:** GIFT `{T}` / `{FALSE}` https://docs.moodle.org/en/GIFT_format ; examark `[TF] ... -> True` https://data-wise.github.io/examark/markdown/syntax/

Before:

````text
2.  DRAM keeps its contents without power.
a)  True
*b) False
````

After:

````text
2.  DRAM keeps its contents without power.
Answer: false
````

- **Auditor:** The problem is verified: is_true_false() needs exactly two choices whose lowercased text is 'true'/'false', and check_settings rejects shuffle/answer_points for that case with messages that never mention true/false. An explicit one-line form is good. But `= true` overloads the numeric marker, and `Answer:` sits one letter from the existing `Answers:` formula line with an unrelated meaning (a did-you-mean engine will cross-suggest them). Combined with novice-08 (`Answer:` for numeric, text and T/F decided by value) it reintroduces exactly the content-based inference this suggestion criticises (`Answer: true` as a short answer, `Answer: 42` as text). Front-matter label localisation is not something QTI true/false carries for Canvas; drop it.
- **Revised:** Add `Answer: true` / `Answer: false` (case-insensitive; also yes/no rejected with a hint) as the explicit true/false form, and make it the only use of `Answer:`; `Answer: <anything else>` is an error with a hint ('numbers use `= 5`, text answers use `* Paris`'). Rename the formula `Answers:` line to `Variants:` (novice-13) so the two never coexist in canonical files. Keep the inferred `a) True / *b) False` form; when a setting is rejected because of it, say 'this question is true/false because its two choices are True and False; add `Type: multiple choice` to keep it multiple choice'.
- **Factual errors found:** GIFT {T}/{F}/{TRUE}/{FALSE} and examark `[TF] ... → True` confirmed. No errors about the current tool.

### novice-08-numeric: Numeric answers: accept `±`, `+/-`, `5 to 8`, `2..8`, and spell out `sig`/`dp`

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Numeric is `=   5`, `=   5 +- 0.1`, `=   5 +- 10%`, `=   [min, max]`, plus `=   1.345 sig 4`, `=   1.35 dp 2`. Tried from memory I wrote `= 5 ± 0.1`, `= 5 +/- 0.1` and `= 2-8`; all three fail with the same catch-all `expected "<integer>", "<number> +- <margin>", "[<min>, <max>]" or "<number> sig|dp <digits>"`, which also wrongly says integer. `= 5 ns` (a unit) fails the same way. `sig` and `dp` are abbreviations a novice would not produce, and `=` as a line marker next to `*` (short answer) is arbitrary: nothing says why text answers use a star and numbers an equals sign.
- **Proposal:** In parse_numeric accept `±` and `+/-` as synonyms of `+-`; `<a> to <b>`, `<a>..<b>` and `between <a> and <b>` as synonyms of `[a, b]`; `sig figs 4` / `significant digits 4` and `decimals 2` / `decimal places 2` as synonyms of `sig 4` / `dp 2`. Allow `Answer:` as an alias for the `=` marker so numeric, true/false and short answer share one keyword (`Answer: 6 ± 0.5`, `Answer: false`, `Answer: Paris`; numeric vs text is decided by whether the value parses as one of the numeric forms, with `Type: short answer` to force text such as an answer of `42`). Give each failure its own message (trailing unit: 'Canvas numeric answers cannot carry a unit; put the unit in the question'; `2-8`: 'write a range as `2 to 8` or `[2, 8]`'). Trade-off: the `Answer:` numeric-vs-text inference is one more piece of magic; if that is unwelcome keep `=` for numbers and add only `Answer:` for short text. Apply the same margin grammar to formula `Answers:`.
- **Inspired by:** GIFT `{#1822:5}` and `{#3.141..3.142}` https://docs.moodle.org/en/GIFT_format ; examark `Answer: 3.14 ± 0.01` https://data-wise.github.io/examark/markdown/syntax/

Before:

````text
4.  AMAT in ns?
=   6 +- 0.5
5.  Miss rate?
=   0.028695 sig 4
6.  How many cores?
=   [2, 8]
````

After:

````text
4.  AMAT in ns?
Answer: 6 ± 0.5
5.  Miss rate?
Answer: 0.028695 (4 significant digits)   or   = 0.028695 sig figs 4
6.  How many cores?
Answer: 2 to 8
````

- **Auditor:** Accepting `±` and `+/-`, `a to b`, `a..b`, and clearer per-failure messages is sound and additive (all fail today with the catch-all, which does wrongly say '<integer>'; `// text2qti accepts only integers here` explains the leftover). Split on `..` before number(), since NUMBER_RE accepts `2.`. Problems: (1) the unified `Answer:` with numeric-vs-text inference should be rejected (see novice-07): an answer of '42', '1e3' or 'true' changes type by content. (2) Three spellings each for sig/dp plus `between a and b` plus an undocumented parenthetical `(4 significant digits)` in the 'after' example is alias sprawl; pick one long form. (3) `=` is at least mnemonic; keep it.
- **Revised:** In parse_numeric accept: `±` and `+/-` = `+-`; `<a> to <b>` and `<a>..<b>` = `[a, b]`; `<n> sig figs <d>` = `sig`, `<n> decimals <d>` = `dp` (old spellings stay). Targeted errors: `2-8` -> 'write a range as 2 to 8'; trailing word (`5 ns`) -> 'numeric answers cannot carry a unit; put the unit in the question'; `5%` etc. Fix the '<integer>' wording. Same margin grammar on the formula tolerance line. No `Answer:` for numbers.

=   6 ± 0.5
=   2 to 8
=   0.028695 sig figs 4
- **Factual errors found:** GIFT `{#1822:5}` and `{#3.141..3.142}` confirmed; examark `Answer: 3.14 ± 0.01` confirmed. The 'after' example uses a parenthetical form the proposal never defines.

### novice-09-blanks: Blanks: alternatives, case-insensitive keywords, words instead of `~2:`, and a friendlier dropdown

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Blanks are `[[answer]]`, `[[~2: answer]]`, `[[contains: x]]`, `[[regex: p]]`, `[[select: *right | wrong]]`. Problems found in parse_blank(): there is no way to accept two spellings in a text blank, and the obvious attempt `[[colour | color]]` silently becomes one exact answer `colour | color`; keywords are case-sensitive, so `[[Contains: x]]` is silently an exact answer; `~2:` is opaque (a novice reads `~` as 'approximately' at best and has no idea what 2 counts); an answer that itself starts with `contains:`/`select:` cannot be written; and the separator `|` must be escaped as `\|` inside a Markdown table cell (the docs table already has to do this). `[[select: *a, b]]` with commas fails with `needs two or more choices, one marked *` without saying the separator is `|`.
- **Proposal:** (1) Allow `|` alternatives in plain blanks: `[[colour | color]]` accepts either. This is breaking only for a blank whose single correct answer contains a literal `|`; provide `\|` or quotes (`[["a | b"]]`) for that and have `migrate` quote existing ones. (2) Match keywords case-insensitively and error on an unknown `word:` prefix that is close to a known one. (3) Add readable synonyms: `[[close: config.py]]` / `[[typos 2: config.py]]` for `~2:`, `[[choose: *LRU | FIFO]]` or `[[dropdown: ...]]` for `select:`; keep the old spellings. (4) A quoted form `[["contains: x"]]` for literal answers. (5) Targeted errors: commas in select ('separate choices with |'), no star ('mark the right choice with *'), `[[ ]]` empty. Consider `{{ }}` or `___answer___` no further: `[[ ]]` is fine and already distinct from Markdown links.
- **Inspired by:** GIFT missing-word `{~lots of money =nothing ~a small amount}` and `{=four =4}` https://docs.moodle.org/en/GIFT_format ; examark `[var1]: y, Y` https://data-wise.github.io/examark/markdown/syntax/

Before:

````text
7.  Lines are [[64]] bytes, the policy is [[select: *LRU | FIFO]],
    the file is [[~2: config.py]].
````

After:

````text
7.  Lines are [[64 | sixty-four]] bytes, the policy is [[choose: *LRU | FIFO]],
    the file is [[typos 2: config.py]].
````

- **Auditor:** Verified in inline.rs parse_blank: prefixes are case-sensitive, no alternatives, `[[a | b]]` is one literal answer, select errors do not name the separator. Case-insensitive keywords, targeted select errors and a readable name for `~2:` are good. Objections: (1) the quoted escape `[["a | b"]]` collides with answers that are string literals, which are plausible in exactly this user's domain (a compilers/programming course: `[["hello"]]`). Use a keyword escape instead. (2) Literal `|` answers (`||`, `a | b`, a shell pipe) are also plausible there, so the breaking change needs the escape and a migrate rewrite, plus a 2.0 warning period. (3) 'error on unknown word: prefix within edit distance 2' must be a warning: answers with colons are legitimate (`std::vector`, `10:30`, URLs). (4) `typos 2:` and `close:` and `choose:` and `dropdown:` is four new words for two concepts; Canvas calls the match 'Close Enough', so use `close`. (5) Whether one New Quizzes blank can carry several exact answers in the QTI 1.2 export must be checked before promising alternatives (from memory Canvas has a 'specify correct answers' mode; unverified); otherwise compile alternatives to an anchored, escaped regex.
- **Revised:** (1) `[[colour | color]]` accepts either (trimmed, same separator as select). (2) New prefix `exact:` takes the rest literally: `[[exact: a | b]]`, `[[exact: contains: x]]`; `migrate` rewrites every 1.x plain blank containing `|` to `exact:`. `\|` also allowed. (3) Prefixes matched case-insensitively; unknown near-miss prefix is a warning with did-you-mean. (4) Synonyms: `[[close 2: config.py]]` for `[[~2: ...]]` and `[[choose: *LRU | FIFO]]` for `select:`; old spellings stay; fmt emits one. (5) Errors: commas in select ('separate choices with |'), no star, more than one star, empty.

7.  Lines are [[64 | sixty-four]] bytes, the operator is [[exact: ||]], the file is [[close 2: config.py]].
- **Factual errors found:** GIFT `{=four =4}` and missing-word syntax confirmed; examark `[var1]: y, Y` confirmed. 'An answer that starts with contains:/select: cannot be written' is correct.

### novice-10-matching-category-ordering: Matching, categorization and ordering: lighter, more forgiving forms

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** `Match: L1 -> 1 ns` per pair, `Distractor: 1 s`; `Category: Hardware` with `items on indented lines below`; ordering as `1)`, `2)` with `Top label:` / `Bottom label:`. Issues: `Match:` must be repeated on every line and only ASCII `->` works (`Match: a → b` and `Match: a = b` fail with `expected "Match: <prompt> -> <answer>"`); a prompt or answer containing `->` cannot be written; `Distractor` is test-design jargon and means two different things (an extra right-hand answer in matching, an item belonging to no category in categorization); `Category: H: TLB, L1` gives the baffling `category "H: TLB, L1" needs its items on indented lines below it`; ordering differs from a question only by `)` vs `.` so `1. a` / `2. b` silently becomes new questions, and the numbers are checked strictly (`number ordering choices 1), 2), ... in their order; expected 2)`) although question numbers are ignored. Matching and category text is plain text while ordering is Markdown, which is a Canvas constraint the author has to remember.
- **Proposal:** Matching: accept `→`, `=>` and `->`; allow a block form with one header and indented pairs; alias `Distractor:` as `Extra answer:` / `Wrong answer:`. Categorization: allow comma-separated items on the `Category:` line as well as indented lines; alias the distractor as `No category:` / `Uncategorized:`. Ordering: add a header keyword `Order:` (optionally `Order: Fastest to Slowest` replacing the two label lines) followed by indented or `1)` lines, and stop validating the numbers (warn if they are not ascending). When Markdown formatting characters appear in matching/category text, warn that Canvas shows them literally. All additive; existing files unchanged.
- **Inspired by:** GIFT `=cat -> cat food` https://docs.moodle.org/en/GIFT_format ; examark `- France => Paris` https://data-wise.github.io/examark/markdown/syntax/

Before:

````text
11. Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Distractor: 1 s

12. Classify each component.
Category: Hardware
    TLB
Distractor: Coffee

13. Order from fastest to slowest.
Top label: Fastest
1)  L1
2)  DRAM
````

After:

````text
11. Match each level to its latency.
Match:
    L1 → 1 ns
    DRAM → 100 ns
Extra answer: 1 s

12. Classify each component.
Category: Hardware: TLB, L1 cache
No category: Coffee

13. Order from fastest to slowest.
Order: Fastest to Slowest
    L1
    DRAM
````

- **Auditor:** Good parts: `→`/`=>` arrows, friendlier distractor aliases, warning on Markdown characters in plain-text fields, better errors. Flaws: (1) 'All additive' is false: `Category: Time: fast` with indented items is a valid category named 'Time: fast' today; the inline `Category: Name: a, b` form changes it, and items containing commas cannot be written inline. (2) `Order: Fastest to Slowest` parses labels by splitting on ' to ', which breaks on labels containing 'to' ('Closest to the core to Farthest'). (3) Dropping number validation is harmful: a novice may plausibly write the items scrambled and expect the numbers to define the order (`3) DRAM`, `1) L1`); the strict check is the only thing catching that. (4) Adding `=>` without a separator rule makes the existing weakness worse: split_once("->") already mis-splits prompts such as `p->next` (C code is plausible content here).
- **Revised:** Matching: the separator is `->`, `=>` or `→` surrounded by whitespace, split at the first such occurrence; unspaced `a->b` is no longer a separator (breaking for unspaced 1.x pairs; migrate inserts spaces; error says 'put spaces around ->'). Block form: a bare `Match:` followed by indented `left -> right` lines. Aliases `Extra answer:` (matching) and `No category:` (categorization) for `Distractor:`. Categorization: inline form only as `Category: Hardware = TLB; L1 cache`? No: keep items on indented lines only, and when a Category has no items and its name contains ':' or ',', error with 'put each item on its own indented line below'. Ordering: keep `1)`, `2)` with the strict check but reword ('ordering items are listed in the correct order and numbered 1), 2), ...; found 3) where 2) was expected'); optional bare `Order:` header before the items so the type is visible; keep `Top label:`/`Bottom label:` as they are. Add the novice-01 hint for `1.` vs `1)`.
- **Factual errors found:** GIFT `=cat -> cat food` and examark `- France => Paris` (also `::`) confirmed. 'A prompt or answer containing -> cannot be written' is half right: only the prompt cannot (split is on the first occurrence).

### novice-11-question-attributes: Put Points/Title/settings where people look for them, and retire the anonymous `---` block before a question

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** `Title:`, `Points:`, `Id:` and a `---` YAML block all go BEFORE the question line they describe. From memory I wrote `Points: 2` under the question; that is accepted and silently moves the points to the following question. The settings block is visually confusing: scored.quiz.md opens with `---` / `title: Scored` / `---` / `---` / `answer_points: {b: 1, c: 0.5}` / `---`, three fences in five lines, and nothing ties a block to the question after it except position. The block is YAML with flow-mapping syntax (`{b: 1, c: 0.5}`) and snake_case keys, a second language inside the quiz, and it refers to choices by letter although the letters written in the file are never checked (`*a)`, `a)`, `z)` is accepted and `answer_points` counts positions). It is also unclear whether the newly decided `---toml` fence applies to these blocks.
- **Proposal:** (1) Accept `Points:` (and other attribute lines) directly after the question's first line as well as before it; a keyword line with a blank line above it and a question below binds forward, one directly under a question binds to that question. Also accept the very common inline form `1. (2 points) Text` / `1. [2 pts] Text`. (2) Promote the common settings to keyword lines so most quizzes never need a block: `Shuffle: no`, `Scoring: all or nothing`, `Words: 50 to 200`, `Max files: 3`, and per-choice partial credit written on the choice itself, e.g. `c) [0.5] L3` or `c) L3 (0.5 points)`, which removes the letter lookup entirely. (3) Keep the `---` block as the escape hatch for everything else and state in the spec that it follows the same fence rule as front matter (`---toml` allowed). (4) Validate that choice letters are a), b), c) in sequence, or ignore them explicitly and say so. Breaking part: `Points:` directly under a question currently binds to the next question; files relying on that (no blank line between a question's answers and the next `Points:`) change meaning, so `migrate` must insert the blank line and the 2.0 parser should warn for one release.
- **Inspired by:** examark `[2pts]` / `[MC, 2pts]` https://data-wise.github.io/examark/markdown/syntax/ ; GIFT per-answer weights `~%50%Galilee` https://docs.moodle.org/en/GIFT_format ; Respondus `Points:` / `Title:` lines (from memory)

Before:

````text
---
answer_points: {b: 1, c: 0.5}
shuffle: false
---
Points: 2
1.  Which level is closest to the core?
*a) L1
b)  L2
c)  L3
````

After:

````text
1.  (2 points) Which level is closest to the core?
Shuffle: no
*a) L1
b)  [1] L2
c)  [0.5] L3
````

- **Auditor:** The observations are right (pending attributes bind forward silently; `answer_points` letters are positional and the written letters are never checked: pattern is just `[a-zA-Z]\)` and choice_index counts position; fence clutter; the ---toml question for settings blocks is a real open spec point). The fix is not. (1) Binding `Points:` by whether a blank line precedes it makes blank lines semantic for the first time and silently re-targets points in compact 1.x files; that is a worse trap than the one it removes. (2) `c) [0.5] L3` collides with choice text that starts with a bracket: intervals `[0, 1]`, array literals `[1]`, Markdown links, and it sits next to `[x]`/`[ ]`. (3) New per-question keyword lines (`Shuffle:`, `Scoring:`, `Words:`, `Max files:`) create a third metadata dialect and put `Shuffle:` beside the quiz-level `Shuffle answers:`, contradicting novice-14's 'one place, one spelling'. (4) It contradicts novice-01, which makes `Points:` under a question an error.
- **Revised:** (1) Keep attributes before the question. A `Title:`/`Points:`/`Type:`/`Id:`/`---` block that appears while the open question has no answers or response line yet is an ERROR: 'Points: goes above the question line (or write `1. (2 points) ...`)'. No blank-line semantics. (2) Accept the inline form `1. (2 points) Text` / `(0.5 pts)` immediately after the number only; error if both inline and `Points:` are given. (3) Keep the `---` settings block as the single place for per-question options; state that it follows the front matter fence rule (`---toml` allowed) and allow block-style YAML in docs examples instead of flow maps. (4) Per-choice credit: allow a trailing `(0.5 points)` on a choice line as sugar for answer_points, or leave answer_points alone; do not use a leading `[n]`. (5) Warn (2.0) when choice letters are not a, b, c in sequence, and error when answer_points names a letter that does not match a written one.
- **Factual errors found:** scored.quiz.md opens with four fence lines in six lines, not 'three fences in five'. Respondus does have `Title:`/`Points:` lines before a question, but there `Points:` persists for all following questions until changed, a different semantics from this format. examark `[2pts]` / `[MC, 2pts]` and GIFT `~%50%` confirmed.

### novice-12-text-regions-sections: Text regions and sections that work without a Canvas `Id:`, and headings that are not errors

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** `Text title:`, `Text:` is `a text region (a New Quizzes stimulus); it needs an Id:`. Writing a passage before a question gives `a text region becomes a New Quizzes stimulus, which the API cannot create: add it in Canvas and give this region its Id: line`. For a tool whose job is to write a QTI zip this is a leftover of the canvas-sync origin: docs/format.md itself maps a stimulus to `text_only_question` (1.2) and `an item with nothing to answer` (2.1), neither of which needs a pre-existing Canvas object. A novice cannot know what an Id is or where to find one. Separately, any `# Heading` is `unrecognized line`, although a file named .quiz.md invites headings to divide parts, and `GROUP` answers with another API statement.
- **Proposal:** Make `Id:` optional for text regions when exporting QTI (it stays required only for a caller that syncs through the Canvas API; that check belongs in that caller, not in parse). Reword the message. Accept `# Title` on the first content line as the quiz title and `## Section name` as a section divider: at minimum ignored-with-meaning (carried into the model as a section label, usable for numbering restarts and for a future group/bank mapping), instead of an error. Define the scope of a text region explicitly (the docs do not say which questions a stimulus is attached to): propose 'until the next `Text:` or `##` heading or an `End text` line'. Reconsider `GROUP ... END_GROUP` with `pick:` as a later 2.x feature, since QTI 1.2 sections with selection can express it without the API.
- **Inspired by:** text2qti text regions and GROUP https://github.com/gpoore/text2qti ; examark `# Section: Name` https://data-wise.github.io/examark/markdown/syntax/ ; GIFT `$CATEGORY:` https://docs.moodle.org/en/GIFT_format

Before:

````text
Id: 1502689
Text title: Passage
Text: Read the trace below.

1.  What missed?
````

After:

````text
## Part 1. Caches

Text: Read the trace below.

1.  What missed?
````

- **Auditor:** Making `Id:` optional for text regions is correct and verified: check_question() in the parser hard-requires it, yet qti/v12.rs writes a stimulus as text_only_question and v21.rs as a no-interaction item, neither needing a Canvas object. Moving API constraints out of parse is the right layering. Headings need tightening: `# Title` as quiz title adds a third home for the title (front matter `title:`, `Quiz title:`), against novice-14; and the cited precedent (examark) uses `# Section: Name`, i.e. H1 for sections. The stimulus scope proposal invents an `End text` keyword without checking how compile.rs attaches questions to a stimulus today (it emits the stimulus as a standalone item); scope should be specified from what the exporters can express, and sections should not implicitly end a passage unless that is defined.
- **Revised:** (1) `Id:` optional for `Text:` regions in parse; the Canvas-sync caller enforces it. Reword GROUP and stimulus messages without 'the API'. (2) Headings at column 0: any `#`..`######` line is a section label (carried in the model, exported as a QTI section title where possible, otherwise ignored with no warning). A single leading `# Heading` before any question is taken as the quiz title only when neither front matter `title:` nor `Quiz title:` is present; if both exist, error on mismatch. (3) Specify stimulus scope as 'the questions that follow, up to the next `Text:`/`Text title:` region or section heading', and only add an explicit terminator if an exporter actually needs it. (4) GROUP stays an error in 2.0 with a plain message; revisit in 2.x.
- **Factual errors found:** examark sections are `# Section: Name` (level 1), not `##`. text2qti text regions and GROUP (with pick: and points per question:) confirmed. Whether Canvas imports QTI 1.2 selection sections into New Quizzes as item banks is unverified; keep GROUP as a labelled future item.

### novice-13-formula: Formula questions: say what the numbers mean

- **Verdict:** revise · **priority:** low · **breaking:** no
- **Problem:** `Formula: 1 / (1 - F + F/n)`, `Var: F [0, 1] 2` (range, decimal places), `Answers: 10 +- 1% sci`. The trailing bare `2` on `Var:` and the leading bare `10` on `Answers:` are positional numbers with no label; `Answers: 5 +- 1%` reads as 'the answer is 5 plus or minus 1%' when it means 'generate 5 variants'. `sci` is an abbreviation. Variables are referenced in the question text with backticks (``when F=`F` ``), which collides with wanting to show a literal one-letter code span such as `n`. Errors are format echoes: `expected "Var: <name> [<min>, <max>] <decimal places>"`.
- **Proposal:** Accept labelled, order-free forms alongside the positional ones: `Var: F from 0 to 1, 2 decimals` (also `F = 0 to 1 step 0.01`), `Variants: 10`, `Tolerance: 1%` (or `± 1%`), `Display: scientific`. Keep `Var: F [0, 1] 2` and `Answers:` as accepted legacy spellings. For references in text, add an unambiguous placeholder, e.g. `{F}` or `[F]` as Canvas itself shows them, and warn when a backticked name matches a variable so the author knows it will be substituted; decide whether backtick substitution stays (compat) or is deprecated in 2.0 with a migrate rewrite. Report an unused `Var:` and a formula variable with no `Var:` with the offending name and line.
- **Inspired by:** Canvas formula question editor, which uses [x] placeholders and labelled min/max/decimals fields (from memory); R/exams style parameterised items (from memory)

Before:

````text
10. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
Answers: 5 +- 1%
````

After:

````text
10. What is the speedup when F={F} and n={n}?
Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100, whole numbers
Variants: 5
Tolerance: 1%
````

- **Auditor:** Labelled, self-describing forms are worthwhile: `Answers: 5 +- 1%` really does read as an answer, and the trailing bare digit on `Var:` is unguessable (VAR_RE / parse_answers verified). But the placeholder change is wrong for this tool's target: Canvas New Quizzes itself marks formula variables with backticks; `[x]` is the Classic Quizzes convention. `{F}` collides with LaTeX braces (`$\frac{F}{n}$`) and code, `[F]` with links, blanks and array syntax. `step 0.01` has no counterpart in the Canvas model (precision is decimal places).
- **Revised:** Keep backtick references. Add: `Var: F from 0 to 1, 2 decimals` (and `whole numbers` = 0 decimals) alongside `Var: F [0, 1] 2`; `Variants: 10` and `Tolerance: 1%` / `Tolerance: 0.01` and `Display: scientific` replacing `Answers: 10 +- 1% sci` (old line accepted, fmt rewrites it; this also frees the word for novice-07's `Answer:`). Diagnostics: unused `Var:`, formula variable without `Var:` (exists), a `Var:` never referenced in the text in backticks (warning), and a note when a backticked one-letter code span equals a variable name. To show a literal code span that equals a variable name, document an escape (e.g. double backticks) after checking what the renderer does.
- **Factual errors found:** '{F} or [F] as Canvas itself shows them' is true only of Classic Quizzes; New Quizzes uses backticks (https://community.canvaslms.com/docs/DOC-26389 and university guides contrasting the two). The R/exams reference is from memory and not checked.

### novice-14-one-place-for-options: One place and one spelling for quiz-level options; unify keyword case and comment forms

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Quiz metadata lives in three dialects: front matter keys in snake_case (`title`, `due_at`, `quiz_settings`), column-0 option lines in sentence case with spaces (`Quiz title:`, `Quiz description:`, `Shuffle answers: true`, `can't go back:`), and per-question YAML (`shuffle: false`). `title:` in front matter and `Quiz title:` duplicate each other, and `Title:` alone means the NEXT QUESTION's title, an easy slip. Keyword matching is half case-insensitive (`[Tt]itle:` matches `Title:`/`title:` but not `TITLE:`; `[Qq]uiz [Tt]itle:` but `[Qq]uiz description:`). There are three comment syntaxes (`%`, `COMMENT`/`END_COMMENT`, `<!-- -->`), and `%` at column 0 is a trap for a line that starts with a percentage. Booleans are `true`/`false` only.
- **Proposal:** Declare front matter the canonical home for quiz-level settings and give every text2qti option line a front-matter key (`shuffle_answers`, `show_correct_answers`, `one_question_at_a_time`, `cant_go_back`, `description`). Keep the option lines as compatibility input, flagged by `quiztext check --pedantic` and rewritten by `fmt`. Make all `Keyword:` lines fully case-insensitive and tolerant of extra inner spaces. Accept yes/no/on/off for booleans on keyword lines. Recommend `<!-- -->` as the one comment form in the docs (it is the only one a Markdown preview hides), keep `%` and `COMMENT` as legacy, and add `//` only if GIFT import habits matter. Warn on a bare `Title:` that precedes the first question when the quiz has no title ('did you mean `Quiz title:`?'); today the result is `quiz needs a title` with no pointer.
- **Inspired by:** text2qti quiz options https://github.com/gpoore/text2qti ; gray-matter-style front matter as already decided by the owner

Before:

````text
---
title: Caches
---
Shuffle answers: true
Quiz description: Answer <b>every</b> question.
````

After:

````text
---
title: Caches
description: Answer **every** question.
shuffle_answers: true
---
````

- **Auditor:** Direction is right: front matter as the canonical home, fully case-insensitive keywords (verified: `[Tt]itle:` style patterns, `[Qq]uiz description:` not even capital-D tolerant), `<!-- -->` as the recommended comment, and the `Title:`-meant-`Quiz title:` hint. But the proposal misses what already exists and so would create new duplicates.
- **Revised:** Spec: quiz-level settings live in front matter. Map text2qti option lines onto existing keys (`Quiz title:` -> `title`, `Quiz description:` -> `instructions`, the four booleans -> named keys inside or beside `quiz_settings`, decided after reading compile.rs), error when a file sets the same thing in both places, and have `migrate`/`fmt` move option lines into front matter. All `Keyword:` lines case-insensitive with flexible inner whitespace. Booleans on keyword lines: true/false/yes/no, case-insensitive. Docs recommend `<!-- -->`; `%` and COMMENT stay as text2qti input. Hint on a bare `Title:` before the first question when the quiz has no title. No `//` comments.
- **Factual errors found:** (1) Front matter already has `instructions`, and compile.rs falls back to `Quiz description:` when it is empty; proposing a new `description` key duplicates it. (2) Front matter already has a `quiz_settings` map; the new top-level `shuffle_answers` etc. must be reconciled with it (check what keys it holds) rather than added beside it. (3) 'Booleans are true/false only' is wrong: parse_bool is Go's ParseBool set (1, t, T, TRUE, true, True, 0, f, F, FALSE, false, False); yes/no are what is missing, and `1`/`t` should probably be dropped from the 2.0 spec. (4) '% at column 0 is a trap for a line that starts with a percentage' is not really reachable: free text can never start at column 0, so such a line would be an error anyway; `%` only matters if lazy continuation (novice-03) were adopted.

### novice-15-migrate-fmt-compat: Ship `quiztext migrate`, `quiztext fmt`, a format version key and a strict text2qti mode as the migration path for everything above

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** docs/format.md says `Line rules are text2qti's` and the tests assert byte-for-byte equality with the Go reference, so every relaxation above is in tension with compatibility, and several suggestions (3, 4, 9, 11) change the meaning of rare existing inputs. There is currently no formatter, no version marker in a file, and no way to tell a 1.x file from a 2.0 file.
- **Proposal:** (1) A front-matter key `format: 2` (absent means 1.x rules, with a deprecation warning), or equivalently a CLI `--syntax 1|2`. (2) `quiztext migrate file...` that parses with 1.x rules and prints 2.0 canonical text, covering the breaking cases: over-indented continuation to fenced code, literal `|` in blanks quoted, blank line inserted before forward-binding `Points:`, option lines moved into front matter. (3) `quiztext fmt` with one canonical spelling per construct (and `--style short|long` for symbol vs keyword forms) so teams converge, and round-trip tests `parse(fmt(x)) == parse(x)` over tests/fixtures. (4) `--compat text2qti` that accepts only the original grammar, keeping the compare-with-go.sh guarantee meaningful for that mode. (5) A one-page cheat sheet generated from the same marker table the parser uses, and `quiztext new` that writes a commented starter quiz with one question of each type, since my own from-memory attempt needed the table for 7 of 12 question types.
- **Inspired by:** rustfmt/gofmt and `cargo fix --edition` (from memory); text2qti https://github.com/gpoore/text2qti

After:

````text
---
format: 2
title: Caches
---
````

- **Auditor:** A migration tool, a formatter with round-trip tests, a starter file and a generated cheat sheet are the right enabling work, and the README does assert byte-for-byte parity with a Go reference (scripts/compare-with-go.sh), so the tension is real. Details to fix: (1) a `format: 2` front matter key cannot work for `name.question.md` files, which by spec have no front matter; and 'absent means 1.x rules' forces every new novice file to carry boilerplate and forces two live parsers in every code path forever. (2) `fmt --style short|long` gives two canonical forms, defeating the point of a formatter. (3) The parity target is the Go canvas-sync reference, not text2qti; a `--compat text2qti` mode would be a third grammar (the current one already differs from text2qti: no GROUP, no executable code, extensions).
- **Revised:** (1) 2.0 syntax is the default with no marker. Keep the breaking set minimal (after the revisions above: `|` in plain blanks, unspaced `->` in Match, Points-under-question becoming an error) and make each one a hard error or warning with a fix-it rather than a silent reinterpretation where possible. (2) `quizmd migrate [--write] files...` embeds the frozen 1.x reader and emits canonical 2.0; it also handles .question.md. (3) `--syntax 1` on check/build/qti selects the frozen 1.x reader, which is what compare-with-go.sh runs against; no separate text2qti mode. (4) `quizmd fmt` with exactly one canonical spelling per construct; test `parse(fmt(x)) == parse(x)` and `fmt(fmt(x)) == fmt(x)` over tests/fixtures. (5) `quizmd new` starter file and a cheat sheet generated from the parser's marker table. Optional front matter `quizmd: 2` may be accepted and ignored for forward use, never required.
- **Factual errors found:** 'the tests assert byte-for-byte equality with the Go reference': the README says the tests are the reference's ported case for case and the script compares bytes; correct in substance. But the reference is the Go canvas-sync implementation, not text2qti itself.

**Missed, per the auditor:**

- Cross-suggestion consistency: the set contradicts itself in three places and needs one decision each: (a) novice-01 makes `Points:` under a question an error while novice-11 makes it legal; (b) novice-05/-11 add indented or post-question keyword lines while the format's one easy invariant is 'markers at column 0, attributes before the question'; (c) novice-14 says 'one place, one spelling' while 04/05/06/08/09/10/11 add roughly 30 aliases. The spec needs an explicit alias policy: at most one short (text2qti) and one long (keyword) spelling per construct, one canonical form emitted by fmt, everything else a diagnostic with a fix-it rather than accepted grammar.
- Keyword namespace collisions were not audited: `Answer:` vs existing `Answers:`; `Title:` vs `Quiz title:` vs `Text title:`; `Points:` vs `Points per question:`; proposed `Shuffle:` vs `Shuffle answers:`; proposed `Order:`/`Type:`/`Feedback:`. Since patterns are tried in order with first-match-wins (PATTERNS vec), the 2.0 spec should define keyword matching as longest-match over a closed table, case-insensitive, and state that the table is reserved at column 0.
- Markers inside fenced code in question text: a ``` fence at column 0 is only allowed as ```item, so code belonging to a question must be indented; the error says so, but novices paste fenced code at column 0 constantly. Suggest allowing a column-0 fenced block (other than ```item) directly after a question/choice line as part of that item, or at least a hint. Related: lines inside an indented fenced block that fall below the text column end the item mid-fence; the gatherer should be fence-aware.
- The `---` settings block vs Markdown thematic break and vs front matter: a novice who writes `---` as a visual separator between questions gets 'unterminated --- block' or YAML errors. Needs a targeted diagnostic ('--- starts a settings block; to separate questions just leave a blank line'), and the spec must say whether `---toml` applies to settings blocks and whether question files (no front matter) may use it on line 1.
- Question numbering: `1.` numbers are ignored, so Markdown-style all-`1.` lists work, but duplicated or skipped numbers are also silently accepted. A warning for non-ascending numbers (and support for `#.` or auto-number in fmt) helps instructors who reorder questions; fmt should renumber.
- Points semantics for importers and novices: there is no quiz-level default points and Respondus users expect `Points:` to persist to following questions. Add a front matter `default_points` (or document clearly that Points: applies to one question) and a total-points summary in `check` output, checked against front matter `points_possible`.
- Type inference summary for the author: `check` should print one line per question with its inferred human type and points (e.g. '3. multiple answers, 2 pts'), which addresses most 'I got a different question type than I meant' problems (true/false inference, task-list single-correct, short answer vs choice) without any new syntax.
- Short answer `*` vs Markdown bullet: a novice writing a bullet list of choices with `* Paris` / `* Rome` gets a valid short-answer question accepting both strings, with no error at all. This is the most dangerous silent mis-parse and is not in novice-01's list (only the `-` variant is). Warn when a short-answer question has several answers and the stem reads like a choice question, or at least document it; the keyword alias `Accept: Paris` would make short answers explicit.
- Escaping rules are unspecified: how to write literal `[[`, `$`, a choice whose text begins with `*`, a continuation line that must begin with a marker-like token, or a backticked name equal to a formula variable. A 2.0 spec needs one escape mechanism (backslash) stated once.
- Non-ASCII and paste robustness deserves to be a concrete suggestion rather than a goal: normalise NBSP and full-width punctuation at marker positions, treat `…` (U+2026, Word autocorrect of `...`), smart-quoted `can’t go back:`, en/em dash for `-`, and `•` bullets as recognised near-misses with hints. `...` to `…` autocorrect in Word/macOS breaks the feedback marker today.
- Accessibility/export goals a novice hits early: images in questions are referenced but 'nothing is packaged into the zip' (docs), so a local image path silently yields a broken image in Canvas unless --base-url is used. Packaging local images into the QTI zip (or a clear warning) is a larger usability win than most syntax aliases.
- A printable/answer-key export was listed only as a goal; text2qti's `--solutions`/`--only-solutions` (md, pdf, html) is confirmed in its README and is the reason `!` exists. Since `!` is otherwise only used for essay grader notes here, the spec should define what `Solution:` means for non-essay questions (kept in the model for a solutions export, not sent to the LMS) rather than leaving it dropped.

## Machine readability and tooling


### spec-conformance: Write a versioned, standalone spec whose examples are the conformance suite

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** docs/format.md defines the format by reference to another tool: "Line rules are text2qti's" and "`Shuffle answers: true` and text2qti's other options". There is no format version and no implementation-independent test corpus; the tests are "the Go reference's, ported case for case" and the oracle is byte equality with canvas-sync (scripts/compare-with-go.sh). A second implementation, an LLM or an editor plugin has nothing normative to target, and 2.0 will deliberately diverge from the Go reference anyway.
- **Proposal:** Make docs/spec.md normative and self-contained (no 'as text2qti does'). Embed numbered examples as input + expected neutral JSON, CommonMark style, and extract them into tests/spec/NNN-name/{input.quiz.md,expected.json,expected.diagnostics.json}; include must-fail cases with expected diagnostic codes, as KDL's suite does. Run the corpus in cargo test and ship it so other implementations can use it. Let a file declare the format version in front matter; absent means 'current', and `quizmd migrate` (see migrate suggestion) uses it. Keep the Go byte-comparison only as a frozen 1.x regression check. Cost: the spec becomes a maintained artifact and every syntax change needs a spec + example change in the same commit.
- **Inspired by:** CommonMark spec: examples 'are intended to double as conformance tests', run with spec_tests.py (https://spec.commonmark.org/0.31.2/); KDL: spec versioned 2.0.0 with a compatibility test suite in tests/ (https://github.com/kdl-org/kdl); Djot syntax reference + stated design goals (https://github.com/jgm/djot)

Before:

````text
Line rules are text2qti's. Every marker starts at column 0 ...
````

After:

````text
---
quizmd: 2
title: Caches
---

# spec.md
```example 47
1.  AMAT in ns?
=   6 +- 0.5
.
{"questions":[{"type":"numeric","answers":[{"value":6,"margin":0.5}]}]}
```
````

- **Auditor:** The diagnosis is right: docs/format.md says "Line rules are text2qti's" and "text2qti's other options", and the README says the tests are the Go reference's. The CommonMark and KDL precedents check out. Four details are wrong. (1) The corpus expects neutral JSON, which does not exist until the researcher's own step 3, so the roadmap order is inverted. (2) The example writes `{"value":6,"margin":0.5}` as JSON numbers, but parse.rs keeps numeric answers as strings on purpose (`1_000`, `1.350 dp 2`, exact decimals); JSON numbers would lose that. (3) `quizmd: 2` in front matter and `"quizmd":"2.0"` in the model are two different versions under one name. (4) Must-fail cases with expected diagnostic codes are not "as KDL's suite does": KDL only marks them with a `_fail` filename suffix. Question files and `Quiz title:`-style files have no front matter, so a front-matter version key cannot be the only version mechanism.
- **Revised:** Write docs/spec.md as normative and self-contained, with numbered examples extracted into tests/spec/. Phase it. Phase 1 (now): each example is input plus either `ok` and a snapshot of the parse-level `Quiz` (derive Serialize on parse::Quiz), or `fail` and a diagnostic code. Phase 2: switch the expected side to the neutral JSON model once it exists. Expected output must hold Markdown source, never rendered HTML, so the corpus is not tied to the Markdown renderer. Numeric values are strings in the expected JSON: `{"value":"6","margin":"0.5","margin_type":"absolute"}`. Use two differently named versions: format version (`quizmd: 2`, optional front-matter key, integer major only) and model version (`"model_version":"2.0"`). Make this rule normative: a later format version may never silently reinterpret a line that was valid before; removed constructs are hard errors that name `quizmd migrate`. With that rule, an absent version can safely mean "current" and question files need no marker. The spec must also state what the code already does but no doc says: BOM stripped, CRLF normalised, a tab is 4 columns, trailing whitespace on fences ignored. Keep the Go byte comparison as a frozen 1.x regression.
- **Factual errors found:** KDL's suite has no diagnostic codes; must-fail inputs carry a `_fail` suffix and have no expected file (https://github.com/kdl-org/kdl/blob/main/tests/README.md). The other claims were verified.

### formal-grammar: Publish a formal two-level grammar and remove context-dependent rules

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** The grammar lives in parse.rs as prefix checks and regexes (`line.starts_with("<!--")`, `line.starts_with('%')`, NUMBER_RE, VAR_RE). Several rules depend on context rather than on the line: (a) a `---` block means front matter on line 1 of a quiz but 'belongs to the first question' on line 1 of a question file; (b) `*   answer` is a short answer while `*a)` is a correct choice and `* item` is a Markdown bullet inside indented text; (c) `1.` starts a question at column 0 but is an ordered list when indented; (d) `...`, `+`, `-`, `!`, `%`, `=` are single-character markers that collide with Markdown list bullets and prose; (e) continuation is 'indented to where the text started', so the required indent varies with marker width (`10. ` vs `1.  `); (f) question type is inferred from which answer lines follow, and True/False is inferred from the choice texts being exactly `True`/`False`.
- **Proposal:** Specify two layers in EBNF (or a pest/ungrammar file kept in the repo and tested against the parser): a line/block grammar (marker, payload, continuation) and micro-grammars for payloads (numeric answer, `[[blank]]`, `Var:`, `Answers:`, formula expressions, upload types). State the design invariants explicitly, as Djot does: line classification needs only the line itself plus one bit of state (inside fence/comment), no backtracking, every marker at column 0, continuation = any indent of >= 2 spaces (not marker-width dependent). Fix the context-dependent cases: make the first `---` block of a question file unambiguous (see one-metadata-mechanism), and require a space after single-character markers. Trade-off: fixing the continuation rule and marker spacing changes what a few existing files mean, so it is breaking but mechanically migratable.
- **Inspired by:** Hurl publishes its grammar as named rules with `|`, `*`, `+` (https://hurl.dev/docs/grammar.html) - note it is incomplete in places (an `xml` rule is 'To Be Defined'), which is the failure mode to avoid; Djot goal: 'parse djot markup in linear time, with no backtracking' (https://github.com/jgm/djot); rust-analyzer ungrammar (from memory)

Before:

````text
10. What is the speedup?
    continuation must align at column 4
1.  Short one
    also column 4, but '1. ' + 1 space would need 3
````

After:

````text
line      = marker , [ sp , payload ] | continuation | blank | comment ;
continuation = 2*sp , text ;           (* fixed minimum, not marker width *)
numeric   = "=" , sp , number , [ tolerance | precision ] | "=" , sp , range ;
tolerance = sp , "+-" , sp , number , [ "%" ] ;
precision = sp , ( "sig" | "dp" ) , sp , digits ;
````

- **Auditor:** Publishing a grammar is right, and items (a), (b), (c), (e) and (f) are accurate against parse.rs. Three proposed fixes are wrong. (1) "Require a space after single-character markers" is already the rule: `pat()` appends `[ \t]+` to every content marker. It does nothing for collision (d), because a Markdown bullet has that space too. A column-0 `- item` after a question silently becomes incorrect-answer feedback, `+ item` correct feedback, and `* item` a short answer. (2) The invariant "classification needs only the line plus one bit of state" is false for this format and stays false under the proposal: an indented line is continuation text, a `Category:` item, or (for `Title:`) a wrapped title depending on the previous marker's mode, and `---` opens YAML. (3) "Continuation = any indent >= 2 spaces" is underspecified: the text is Markdown, so how much indent is stripped decides whether nested lists and code inside a question survive (tests/fixtures/markdown.quiz.md has both). The sample EBNF also demands spaces around `+-`, which the parser does not (`split_once("+-")`).
- **Revised:** Publish the grammar in two levels (line classes; payload micro-grammars) as a tested artifact. State the real invariant: classification of a column-0 line depends only on that line; an indented or blank line belongs to the preceding marker and is read according to that marker's declared mode (single / paragraph / block / item list); there are three verbatim regions (front matter, ```item, comment). No backtracking. Continuation rule: a block is every following line that is blank or indented by >= 2 columns (tab = 4); the indent removed is the minimum indent of the block's non-blank continuation lines, as in YAML block scalars; the first line's text starts after the marker's whitespace. This accepts every currently valid file, since they all indent to text start, and stops depending on marker width. Fix collision (d) for real: replace the bullet-lookalike markers `+`, `-`, `*   answer` (and probably `...`, `!`) with word markers or other non-bullet spellings. That choice belongs to the syntax angles, but the grammar requirement is that no column-0 marker is a valid CommonMark bullet, thematic break or setext underline. Until then, lint on `-`/`+`/`*` lines that look like a list (two or more consecutive). Document the payload grammars as the parser really reads them, e.g. `+-` with optional spaces, `[min, max]`, `sig`/`dp`, `_` digit separators, no decimal comma.
- **Factual errors found:** A space (or tab) after single-character markers is already required. The "one bit of state" invariant does not hold. `____` is also a CommonMark thematic break and `---` a thematic break or setext underline; the collision list omits both.

### neutral-json-model: Add a neutral, schema'd JSON quiz model between the text and the Canvas-shaped model

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** The only machine output is `quiztext build`, which prints YAML in the shape of Canvas's New Quizzes API: `entry_type: Item`, `interaction_type_slug: file-upload`, `interaction_data`, `scoring_data`, with `entry` an untyped `Map<String, Value>` ('keeps the API's own structure ... as a JSON-like map'). It contains rendered HTML rather than the author's Markdown, generated UUIDs, and no source positions. The parse-level `parse::Quiz` (the quiz 'as written') is richer and neutral but is not serializable and not exposed by the CLI. So no downstream tool can consume a quiz without either learning Canvas's API or re-parsing the text.
- **Proposal:** Define three documented layers: (1) syntax tree - lossless, with spans and comments, for fmt/LSP; (2) the quiz model - neutral JSON, typed per question kind, Markdown source text preserved, optional rendered HTML, every node with `span`; (3) target models (Canvas New Quizzes YAML, QTI 1.2, QTI 2.1). Publish JSON Schema (draft 2020-12) for layer 2 at a stable URL, generated from the Rust types with schemars so it cannot drift, and emit it with `quizmd schema model`. `quizmd export --to json` writes it; `quizmd export --to canvas-yaml` keeps today's `build` output. Accept the JSON model as input too, so generators can skip the text syntax. Trade-off: one more model to keep stable; version it (`"quizmd": "2.0"`) and promise only additive changes within a major.
- **Inspired by:** hurlfmt exports Hurl files to JSON/HTML (https://docs.rs/crate/hurlfmt/4.2.0/source/README.md); Djot issue asking for a documented AST and noting the CLI 'will happily accept a malformed one' (https://github.com/jgm/djot/issues/95); Pandoc JSON AST and Markdoc's parse/transform/render stages (from memory); KDL's JSON-in-KDL and schema spec (https://github.com/kdl-org/kdl)

Before:

````text
- position: 4
  points_possible: 1
  entry_type: Item
  entry:
    interaction_type_slug: file-upload
    interaction_data: {files_count: 2, restrict_count: true}
    properties: {allowed_types: pdf, restrict_types: true}
````

After:

````text
{"$schema":"https://quizmd.example/schema/2.0/quiz.json","quizmd":"2.0",
 "title":"Caches",
 "questions":[{"id":"upload-patch","type":"upload","points":1,
   "text":{"markdown":"Upload your patch."},
   "allowed_types":["pdf"],"max_files":2,
   "span":{"file":"caches.quiz.md","start":{"line":40,"col":1},"end":{"line":41,"col":5}}}]}
````

- **Auditor:** The claims are accurate: `build` prints the Canvas New Quizzes shape, and `parse::Quiz` derives only Debug/Clone/Default and is not exposed. The idea is sound and is the prerequisite for preview, import and bindings. Four problems. (1) Putting `span` on every node contradicts the formatter suggestion's guarantee that "fmt never changes the JSON model", and makes two identical quizzes compare unequal. (2) Numeric values must be strings, not JSON numbers; parse.rs NumericAnswer stores strings so `1.350 dp 2` and exact decimals survive. (3) The model must say what happens to `Include:` (expanded or kept as a reference), to verbatim ```item blocks and hot-spot items (a Canvas-typed escape hatch is unavoidable), and to front-matter templates (`{{ .Vars.x }}` before or after substitution). (4) There would be three machine inputs (text, Canvas-shaped quiz.yml, neutral JSON); the fate of quiz.yml as an input must be decided. The Djot issue 95 citation was not re-checked.
- **Revised:** Define the neutral model as the serialised, cleaned-up parse-level quiz: typed per question kind, Markdown source kept, no Canvas API names, generated by serde plus schemars and emitted by `quizmd schema`. Rules: (a) no spans in the canonical model; source positions go in an optional parallel `source_map` (or `--with-spans`) keyed by question id, so model equality is meaningful and fmt-invariant; (b) every number an author typed is a string with a documented decimal lexical form; (c) includes are expanded in the model, with `origin: {file, line}` only in the source map; a separate outline (`inspect`) lists the include lines; (d) one escape hatch question type `canvas_item` holding the verbatim item, flagged non-portable; (e) rendered HTML is not in the model, it is a property of a target; (f) version field `model_version`, additive changes only within a major. Keep the Canvas-shaped YAML as a named target (`--to canvas-yaml`) and keep reading `name.quiz.yml` for canvas-sync interop, documented as a target-model input and not a second authoring format. Accepting neutral JSON as input comes after the schema has survived one release.
- **Factual errors found:** None found in the claims about quiztext. The example's JSON numbers conflict with how the parser stores numeric answers (strings).

### stable-ids: Give questions stable author-visible identifiers; stop deriving IDs from position and text

- **Verdict:** revise · **priority:** high · **breaking:** yes
- **Problem:** Identifiers are derived from position and content: compile.rs seeds `IdSource::new(format!("{index}\0{}", q.text))` and v12.rs uses `hash_id(&format!("{ident}\0{i}"))` where `ident = hash_id(&f.title)`. Inserting one question changes the ID of every later question; fixing a typo in a question changes its ID and all its choice IDs; renaming the quiz changes everything. That defeats re-import/update, diffing two exports, analytics joins, and any QTI -> text round trip. Meanwhile the one explicit ID line, `Id: 1502689`, is not the question's identity but 'the Canvas item it is' - LMS state stored in the source, forbidden in question files ('Id: names an item of one quiz'), and mandatory for text regions.
- **Proposal:** Introduce an optional author slug per question, unique within a quiz, from which all generated identifiers (item, choices, blanks) are derived: `hash(quiz-id, question-id, kind, n)`. Without a slug, fall back to a hash of the normalized question text alone (not the index), and have `quizmd lint` warn on duplicates and `quizmd fmt --assign-ids` write slugs in. Give the quiz a stable `id:` in front matter so renaming the title does not re-identify it. Move LMS binding out of the identity: rename today's `Id:` to an explicit `Canvas id:` (or keep it in a sidecar `name.quiz.lock` mapping slug -> Canvas item id, which is friendlier to question banks shared across quizzes). Breaking: the meaning of `Id:` changes and every generated identifier changes once; `migrate` can rewrite `Id: 1502689` mechanically. Trade-off: a sidecar file is one more thing to commit; the inline form is simpler but keeps course state in the content.
- **Inspired by:** Pandoc/Djot heading identifiers and attribute syntax `{#id}` (https://github.com/jgm/djot); Typst labels queried from the CLI, e.g. `#metadata("...") <note>` (https://typst.app/docs/reference/introspection/query/); lock files as in Cargo/Terraform (from memory)

Before:

````text
Id: 1502689
Title: Levels
1.  Which level is closest to the core?
*a) L1
b)  DRAM
````

After:

````text
Id: closest-level
Title: Levels
1.  Which level is closest to the core?
*a) L1
b)  DRAM

# caches.quiz.lock (generated, optional)
canvas:
  closest-level: 1502689
````

- **Auditor:** The diagnosis is verified: compile.rs seeds ids with `{index}\0{text}`, and qti/v12.rs uses `hash_id(title)` then `{ident}\0{i}`. Inserting a question or fixing a typo re-identifies things. The fix has four problems. (1) Reusing the `Id:` spelling with a new meaning is a silent reinterpretation: an unmigrated `Id: 1502689` parses happily as slug "1502689" and the Canvas binding is lost with no error. (2) The fallback "hash of normalised question text alone" collides for two questions with the same text (common in banks and formula variants, or one file included twice), and still changes on every typo fix, so it does not deliver stability. (3) The `.quiz.lock` sidecar has no writer: quiztext only exports QTI and never talks to Canvas (canvas-sync does), so nothing in this tool can generate or update it. (4) The stated payoff, re-import updating instead of duplicating, is unverified for Canvas New Quizzes QTI import; I believe Classic Quizzes migrations match on ident-derived migration ids (from memory) and am unsure about New Quizzes. It also breaks byte equality with the Go reference, which is fine for 2.0 but must be explicit.
- **Revised:** Add an optional author slug under a new spelling that 1.x never accepted, e.g. a `Name: closest-level` line before the question (the exact spelling is for the syntax angle): `[a-z0-9][a-z0-9-]*`, unique per quiz after include expansion, with a duplicate being an error that names both locations. Rename the Canvas binding to `Canvas id: 1502689` and make a bare `Id:` in a 2.0 file a hard error with a migrate hint, never a reinterpretation. Derive ids as hash(quiz id, slug, kind, n) when a slug exists; otherwise keep today's derivation, which is deterministic, and say plainly that unnamed questions have positional ids. `lint` can suggest naming questions; `fmt --assign-ids` is optional and later. Add an optional `id:` to front matter so a title change does not re-identify the quiz. Drop the lock file from this tool; if canvas-sync wants one it owns it. Before promising "update on re-import", test it against a real Canvas New Quizzes import and record the result in the docs. Seed formula solutions from the slug when present.
- **Factual errors found:** No false claims about the code. "`Id:` ... mandatory for text regions" is true (check_question). The lock-file proposal assumes a component that does not exist in this tool. The claim that stable ids enable re-import/update in Canvas is unverified.

### structured-diagnostics: Structured diagnostics: stable codes, full spans, many errors per run, JSON output

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** `Error` is `{ file: Option<String>, line: Option<usize>, message: String }` and prints as `error: caches.quiz.md: line 2: a multiple choice question needs at least two choices and exactly one marked correct with *`. There is no column or end position, no code, parsing stops at the first error, and YAML errors surface the library's own wording (``unknown field `shuffled`, expected one of ...``). Only export warnings have a `Code` (`UnsupportedQuestionType`, `HtmlDropped`, ...), and they are located by `item 3`, not by source line. `check` prints `file: ok (N questions)` as prose. An editor, a CI annotation step or an LLM repair loop has to regex the message.
- **Proposal:** One `Diagnostic` type for parse, compile and export: `{code, severity, message, file, range{start,end}{line,col}, related[], help, fix?{range,text}}`. Codes are stable and documented one page each (`quizmd explain Q0102`). Recover at question boundaries (a blank line followed by a question marker is a natural sync point) so one run reports every broken question. Map export diagnostics back to the source span of the question. Add `--message-format human|json|rdjsonl|sarif|github` on every subcommand; human output shows the source line with a caret. Reserve exit codes: 0 ok, 1 diagnostics at error level, 2 usage/IO. Keep 'did you mean' for unknown keys as a machine-applicable fix. Trade-off: error recovery makes the parser more complex and message text can no longer be byte-identical with the Go reference (already true in places per docs/differences.md).
- **Inspired by:** Markdoc validation errors carry `type`, `lines`, `location{start,end}` and `error{id, level, message}` (https://markdoc.dev/docs/validation); Reviewdog Diagnostic Format rdjson/rdjsonl with `location.range`, `severity`, `code.value`, `code.url`, `suggestions` (https://github.com/reviewdog/reviewdog/tree/master/proto/rdf); Ruff `output-format` values full/concise/json/junit/github/gitlab (https://docs.astral.sh/ruff/settings/); rustc `--error-format=json` and `--explain`, SARIF (from memory)

Before:

````text
error: caches.quiz.md: line 2: a multiple choice question needs at least two choices and exactly one marked correct with *
````

After:

````text
{"code":"Q0102","severity":"error","message":"multiple choice question has no choice marked correct",
 "location":{"path":"caches.quiz.md","range":{"start":{"line":2,"column":1},"end":{"line":4,"column":8}}},
 "help":"mark exactly one choice with *, e.g. `*a) L1`"}
````

- **Auditor:** The claims are verified: error.rs has only file/line/message, the first error aborts, export warnings alone have a `Code`, and `check` prints `file: ok (N questions)`. This is the highest-value item for instructors and tools alike. Three details need fixing. (1) The sync point "a blank line followed by a question marker" is wrong for this grammar: blank lines are optional between questions and occur inside question text. The natural sync is the next column-0 question start. (2) Five output formats on day one is scope creep; SARIF and rdjsonl can come when someone needs them. (3) Column units are undefined (bytes, chars or UTF-16), and LSP and GitHub annotations disagree. Also missed: front-matter YAML errors currently carry no line at all (`Error::new(format!("front matter: {e}"))`), and block YAML errors need the library's line/column offset by the block start. Recovery cannot cross unterminated regions (front matter, `<!--`, COMMENT, ```item).
- **Revised:** Use one Diagnostic `{code, severity, message, file, range, help, fix?}` for parse, compile and export. Ranges are 1-based line plus column in Unicode scalar values, with the documented conversion to UTF-16 done in the LSP layer. Recovery: on an error inside a question, record it, skip to the next column-0 line that starts a question (`N.`, `Title:`/`Points:`/settings preceding one, `Include:`, `Text:`, ```item), and continue; errors in unterminated verbatim regions end the run. Map serde_yaml error locations into file coordinates for front matter, settings and item blocks, and replace serde's `unknown field` wording with the tool's own did-you-mean message. Map export diagnostics to the question's source line (Question.line and .file already exist). Output: `--message-format human|json` first (JSON Lines, one diagnostic per line, schema published), `github` annotations next; SARIF and rdjsonl only on demand. Human output shows the source line and a caret, and wording is written for instructors, not programmers. Exit codes: 0 ok, 1 errors, 2 usage/IO. `explain CODE` can be a docs page before it is a subcommand.
- **Factual errors found:** None found. The Ruff, Markdoc and reviewdog descriptions match their docs as far as checked (Ruff has more formats than listed).

### formatter: Ship `quizmd fmt` with one canonical style, built on a lossless syntax tree

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** The layout is alignment-based and easy to get subtly wrong by hand: `*a) L1` vs `b)  DRAM` (one space vs two to keep text aligned), `1.  ` vs `10. `, `...  TAGE is the best here.` (three dots, two spaces), `=   5`, `!   Grader notes`, and continuation lines 'indented to where the text started'. Three comment forms are accepted (`<!-- -->`, `%`, `COMMENT`/`END_COMMENT`) and feedback may sit before or after the choices. Nothing normalizes any of this, so diffs are noisy and machine-written files look different from hand-written ones. The parser discards comments and exact layout, so no tool can rewrite a file safely.
- **Proposal:** Add a lossless concrete syntax tree (every byte, including comments and blank lines, owned by some node - rowan-style) and build `quizmd fmt` on it: `fmt` rewrites in place, `fmt --check` exits 1 with a diff for CI, `fmt -` reads stdin for editors. Canonical style is fixed and unconfigurable (gofmt/typstyle philosophy): one space after every marker rather than column alignment, renumber questions 1..N, one blank line between questions, front matter keys in schema order, one comment form. Guarantee idempotence and 'fmt never changes the JSON model' as conformance-suite properties. Markdown inside question text is left untouched. Trade-off: a CST is the largest single piece of engineering here, but fmt, migrate, LSP code actions and `--assign-ids` all need it.
- **Inspired by:** hurlfmt: 'formats Hurl files and converts them from/to other formats' (https://man.archlinux.org/man/hurlfmt.1.en); typstyle, gofmt, rustfmt, taplo fmt, rust-analyzer's rowan lossless trees (from memory)

Before:

````text
1.  Which level is closest to the core?
...  Think about latency.
*a) L1
b)  DRAM
12. Next question
````

After:

````text
1. Which level is closest to the core?
... Think about latency.
*a) L1
b) DRAM

2. Next question
````

- **Auditor:** A formatter is worth having and the claim that the parser discards comments and layout is true. Five details are wrong. (1) "Renumber questions 1..N" creates the diff noise it claims to remove (insert one question and every later line changes), and with `Include:` lines the number is not the position anyway. (2) "Front matter keys in schema order" requires rewriting YAML while keeping comments and quoting; no maintained Rust YAML crate round-trips comments (serde_yaml_ng drops them). TOML could via toml_edit, YAML cannot safely. (3) A rowan-style CST is over-engineering: the format is two levels deep and line-oriented, so a lossless list of classified lines with byte ranges is enough for fmt, migrate and code actions. (4) One space after markers changes continuation width, so fmt must re-indent Markdown bodies; that is only safe once the dedent rule in the grammar is fixed, and it contradicts "Markdown inside question text is left untouched". (5) The guarantee "fmt never changes the JSON model" fails if the model carries spans, as the neutral-model suggestion proposes. Also, typstyle is configurable (line width), so "unconfigurable like typstyle" is loose.
- **Revised:** `quizmd fmt` works on a lossless line list (each physical line classified, with marker, gap, payload and trailing ranges; comments and blank lines are lines like any other). No tree library. Canonical style, not configurable: marker spacing normalised to one fixed rule (pick one: single space, or text2qti's 4-column alignment, which keeps continuation at a constant 4 spaces and choices aligned; I would keep 4-column alignment because the continuation indent is then the same for every marker); continuation blocks shifted as a whole by a uniform amount, with relative indentation and code fences preserved; exactly one blank line between questions; trailing whitespace removed except Markdown hard breaks (two trailing spaces, used in tests/fixtures/markdown.quiz.md); one comment form. It does not renumber by default: either leave numbers alone or make every question `1.` (numbers are unused, and Markdown renders `1.` lists correctly); offer `--renumber` as an opt-in. It does not touch the bytes inside front matter, settings blocks or ```item blocks. CLI: `fmt FILE...` writes in place, `--check` exits 1 and prints a diff, `-` is stdin to stdout. Tested properties: idempotence, and model(fmt(x)) == model(x) on the span-free model.
- **Factual errors found:** typstyle is not unconfigurable (from memory). The spans-in-model proposal contradicts this suggestion's own invariant. The parser does not require the alignment described as "easy to get subtly wrong": any run of spaces after a marker is accepted; only continuation indent matters.

### migrate: `quizmd migrate`: mechanical 1.x -> 2.0 rewriting, with a 1.x reader kept behind a flag

- **Verdict:** revise · **priority:** high · **breaking:** no
- **Problem:** 2.0 'may break compatibility if a migration path exists', but there is no version marker in a file and no tool that rewrites one. Files currently mix text2qti heritage (`Quiz title:`, `Shuffle answers: true`, `% comment`, `COMMENT ... END_COMMENT`) with the extensions, and existing text2qti users are the most likely adopters.
- **Proposal:** Keep the 1.x line parser as `--syntax 1` (also selected by `quizmd: 1` or auto-detected with a warning) and implement `quizmd migrate [--write] FILE...` as parse-with-v1 -> print-with-v2-formatter, preserving comments via the CST. It prints a per-file summary of rules applied (also as JSON). Every breaking syntax decision in 2.0 must come with a migrate rule and a pair of fixtures, enforced in CI by checking that model(v1 file) == model(migrated file). Also accept plain text2qti files as input to `migrate`, which makes the tool the upgrade path for that community. Trade-off: two parsers to maintain for one major version; drop v1 reading in 3.0.
- **Inspired by:** KDL keeps the 1.0.0 spec as legacy alongside 2.0.0 (https://github.com/kdl-org/kdl); `cargo fix --edition`, `terraform 0.12upgrade`, Go's `gofmt -r`/`go fix` (from memory)

Before:

````text
Quiz title: Comments
Shuffle answers: true
% a text2qti comment
COMMENT
2.  nor this
END_COMMENT
````

After:

````text
$ quizmd migrate --write quizzes/*.quiz.md
quizzes/comments.quiz.md: 4 changes (quiz-title-to-front-matter, option-to-front-matter, comment-form x2)

---
quizmd: 2
title: Comments
shuffle_answers: true
---
<!-- a text2qti comment -->
````

- **Auditor:** A migration tool is required by the owner's own condition, and the KDL, cargo fix and terraform precedents are real. Four details need correcting. (1) A version key in front matter cannot identify the many files that have no front matter: question files (which have none by rule) and `Quiz title:`-style files. (2) "Auto-detected with a warning" is undefined and unsafe unless 2.0 guarantees that no 1.x line is silently reinterpreted; that guarantee is the real design rule and it is missing. (3) "Accept plain text2qti files" overpromises: this parser rejects text2qti's GROUP/END_GROUP, `Pick:`, `Points per question:` and executable code blocks, so text2qti files using them cannot be migrated. (4) Preserving comments "via the CST" implies two lossless parsers; migration rules here are line-local respellings plus moving option lines into front matter, which a line-level rewriter over the frozen v1 line classifier does.
- **Revised:** Design rule first: every 2.0 syntax change must turn the old spelling into a hard error with a code and a "run `quizmd migrate`" hint, never into a different meaning. Then no version sniffing is needed: the 2.0 parser reads 2.0, and anything else fails loudly. `quizmd migrate FILE...` (dry run prints a diff; `--write` rewrites) uses the frozen 1.x line classifier and a table of line-level rewrite rules, keeps every comment and blank line, and prints the rules applied per file (JSON with `--message-format json`). It handles question files and front-matter-less files, and creates front matter when it moves `Quiz title:` or option lines into it. CI check per rule: model_v1(input) == model_v2(migrated), plus fmt idempotence on the output. Document what text2qti input is not supported (groups, executable blocks) and report those lines without guessing. Keep `--syntax 1` reading for one major so old files still export, with a deprecation warning. An optional `quizmd: 2` front-matter key may exist for humans and future majors but is never required and is not the detection mechanism.
- **Factual errors found:** text2qti compatibility is partial today (question groups and executable code blocks are errors in parse.rs), so quizmd is not a complete upgrade path for text2qti users.

### one-metadata-mechanism: One way to say each thing: a single schema-driven metadata channel per level

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** Quiz-level metadata has three channels: front matter (`title: Caches`), marker lines (`Quiz title:`, `Quiz description:`), and text2qti option lines (`Shuffle answers: true`, `One question at a time: true`, `Can't go back: true`) - beside `quiz_settings: {has_time_limit: true}` in front matter using Canvas API names. Question-level metadata has three too: `Title:`/`Points:`/`Id:` lines, a `---` YAML block ('answer_points: {b: 1, c: 0.5}'), and marker lines after the text (`Top label:`). The `---` block is the same token as front matter and is disambiguated by position ('A question file has no front matter, so there a block on the first line belongs to the first question'). For a generator or validator, every fact has several spellings and the schema is split across two syntaxes.
- **Proposal:** Quiz level: front matter only (YAML default, `---toml` when named, as decided); `Quiz title:`/`Quiz description:`/option lines become migrate-only legacy; options get snake_case keys in the published front-matter schema. Question level: pick one channel and make the other sugar with a defined mapping in the spec. Recommended for readability: `Key: value` lines before the question for everything scalar (`Points: 2`, `Shuffle: false`, `Scoring: all-or-nothing`, `Max words: 300`), with the `---` block kept only for structured values and given the same fence-language rule as front matter. Allow optional front matter in question files and say that a first-line `---` block there is always file front matter, removing the positional ambiguity. Trade-off: this is the most opinionated change in the list and overlaps the syntax-focused research angles; the machine-readability requirement is only that each fact has exactly one canonical spelling that `fmt` emits and one JSON Schema that validates it.
- **Inspired by:** Quarto and Hugo: one front-matter block with a published YAML schema driving editor completion (from memory - the Quarto reference page I tried returned 404); gray-matter fence languages (owner's decision); Markdoc's schema-validated attributes (https://markdoc.dev/docs/validation)

Before:

````text
---
title: Included
---
Show correct answers: false
One question at a time: true

---
max_words: 300
word_count: true
---
Points: 2
2.  Explain write-back caching.
____
````

After:

````text
---
title: Included
show_correct_answers: false
one_question_at_a_time: true
---

Points: 2
Max words: 300
Word count: true
2. Explain write-back caching.
____
````

- **Auditor:** The inventory of channels is accurate (parse.rs has `Quiz title:`, four option lines, `Title:`/`Points:`/`Id:`, the `---` block, and after-text lines). The quiz-level half is right: front matter only, old lines migrate-only. The question-level half does not achieve its title: it keeps two channels (key lines plus a `---` block "for structured values") and adds a third meaning for `---` (optional front matter in question files). Of the nine settings in SETTING_KEYS only `answer_points` is structured, so the block can go entirely. Making a first-line `---` in a question file "always front matter" reinterprets existing files (tests/fixtures/bank/caches/amat.question.md starts with a settings block); it only fails loudly if front-matter and settings key sets stay disjoint, which the proposal does not require. `---` at column 0 is also a Markdown thematic break and, after a text line, a setext heading underline. The Quarto claim is from memory by the researcher's own admission.
- **Revised:** Quiz level: front matter only (YAML, or `---toml`), snake_case option keys (`shuffle_answers`, `show_correct_answers`, `one_question_at_a_time`, `cant_go_back`), one published schema; `Quiz title:`, `Quiz description:` and option lines become 2.0 errors with a migrate rule. Decide whether a long Markdown description belongs in front matter (`instructions: |`) or keeps one body marker; a YAML block scalar holding a Markdown table is unfriendly, so keeping a single `Description:` body line is defensible. Question level: exactly one channel, `Key: value` lines before the question, for every setting: `Points: 2`, `Shuffle: false`, `Scoring: all-or-nothing`, `Min words:`, `Max words:`, `Word count: true`, `Spell check:`, `Rich text: false`, `Max files: 2`, and `Answer points: b=1, c=0.5`. The `---` settings block is removed (migrate rewrites it). Then `---` has one meaning in the whole format: front matter, line 1 only; anywhere else at column 0 it is an error with a hint. Question files may have front matter if and only if a use is defined for it (defaults such as points or shuffle, tags); otherwise a `---` there stays an error. Unknown key lines are errors with did-you-mean, and a key that does not apply to the question type stays an error as today. Put `Top label:`/`Bottom label:` under the same before-the-question rule or document why they follow it.
- **Factual errors found:** None about quiztext. Not stated: only one setting (`answer_points`) needs structure, which undercuts keeping the block.

### cli-shape: Reshape the CLI around verbs and targets, with JSON on every command

- **Verdict:** revise · **priority:** medium · **breaking:** yes
- **Problem:** Subcommands today are `quiztext qti` (a noun naming one target, with `--qti-version 1.2|2.1` as a string), `quiztext build` (which means 'print Canvas-shaped YAML'), and `quiztext check`. `-o` is required for `qti` and optional for `build`; there is no stdin input, no machine-readable output mode, no way to list what a file contains, and `--strict` exists only on `qti`. Options must be 'given after the subcommand'. Adding fmt, import, preview and an LSP to this shape would make it incoherent.
- **Proposal:** quizmd check FILES... [--strict] | fmt [--check] [--write] | lint | export FILE --to canvas-qti|qti-2.1|json|canvas-yaml|html [-o OUT] | import PACKAGE.zip|FILE.json [-o DIR] | migrate | preview [--watch] | inspect FILE (JSON outline: ids, types, points, includes, spans) | schema front-matter|model|diagnostics | explain CODE | lsp. Global flags: `--message-format`, `-C/--root`, `--color`, `-` for stdin/stdout, `--var`/`--file` unchanged. Move course bindings (`--course-id`, `--file NAME=URL`, `--base-url`, vars) into an optional `quizmd.toml` found by walking up from the file, so editors and CI get the same answers as the command line. Keep `qti` and `build` as hidden deprecated aliases for one major. Add shell completions and a man page generated from clap. Trade-off: a project config file is new surface; keep it optional and flag-overridable.
- **Inspired by:** Hurl splits `hurl` and `hurlfmt` and offers `--json` per-file results (https://man.archlinux.org/man/hurl.1.en); Typst exposes document queries/eval as JSON from the CLI (https://typst.app/docs/reference/introspection/query/); examark has `verify package.qti.zip` (https://github.com/data-wise/examark); `quarto inspect`, `mdbook test`, `cargo metadata` (from memory)

Before:

````text
quiztext qti --qti-version 2.1 caches.quiz.md -o caches.zip
quiztext build caches.quiz.md
quiztext check quizzes/*.quiz.md bank/*.question.md
````

After:

````text
quizmd export caches.quiz.md --to qti-2.1 -o caches.zip
quizmd export caches.quiz.md --to json
quizmd check quizzes/ bank/ --message-format json
quizmd fmt --check .
quizmd inspect caches.quiz.md | jq '.questions[].id'
````

- **Auditor:** The claims are verified against main.rs: `-o` is a required PathBuf on `qti` and optional on `build`, `--strict` is only on `qti`, and `--qti-version` is a string. Verb-plus-target is the right shape. Problems: eleven subcommands is too many for the stated audience, and three overlap (`lint` vs `check`, `inspect` vs `export --to json`, `explain` vs docs). It contradicts the formatter suggestion: there `fmt` writes in place, here `fmt [--write]`. `canvas-qti` hides the version while `qti-2.1` shows it. `-` for stdin has no answer for what `Include:` paths and relative links resolve against. A `quizmd.toml` found by walking up directories makes output depend on invisible state and introduces TOML as the project config for a format whose default metadata is YAML; the existing reference already uses a YAML course file (tests/fixtures/course.yml holds base_url, course_id, files, vars).
- **Revised:** Core for 2.0: `quizmd check FILES|DIRS...` (syntax plus lint warnings, `--target qti-1.2|qti-2.1`, `--strict` turns warnings into failure); `quizmd fmt FILES...` (writes in place; `--check`; `-`); `quizmd export FILE --to qti-1.2|qti-2.1|json|canvas-yaml|html [-o OUT]` (default `--to qti-1.2`, default output name derived from the input so the common case is `quizmd export caches.quiz.md`); `quizmd migrate FILES... [--write]`. Later, each when its feature exists: `preview`, `import`, `lsp`, `schema`. No `lint`, `inspect` or `explain` subcommands: use `check`, `export --to json` (plus `--outline` if needed) and a docs URL in each diagnostic. Global: `--message-format human|json`, `-C/--root`, `--color`. Stdin requires `--stdin-filename` so includes and links resolve. Course bindings: an explicit `--course FILE` (YAML, same vocabulary as canvas-sync's course file) and not directory-walk discovery; the flags remain and override it. Keep `qti` and `build` as deprecated visible aliases with a one-line notice for one major; hidden aliases help nobody who reads old docs. Generate completions and a man page from clap.
- **Factual errors found:** None found in the claims about the current CLI. Internal inconsistency with the formatter suggestion on `fmt` defaults.

### qti-import-roundtrip: Add `import` (QTI/JSON -> text) and define round-trip guarantees precisely

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** The pipeline is one-way: text -> Canvas model -> QTI. `qti` accepts a structured `name.quiz.yml` but nothing turns a package or a structured quiz back into `name.quiz.md`. Instructors with existing Canvas quizzes cannot adopt the format without retyping, and there is no way to test that export is faithful other than byte comparison with the Go tool. My search found no mature QTI -> text tool among text2qti's neighbours (md2qti round-trips Markdown <-> text2qti text only; examark and the UIW converter are one-way), so this would be a differentiator.
- **Proposal:** Define three guarantees and test each in the conformance suite: (1) text -> model -> text via fmt is idempotent and model-preserving (lossless for meaning, canonical for layout); (2) model -> QTI 1.2 -> model is lossless for packages quizmd itself wrote, achieved by writing the quizmd question id and a `quizmd_source` hash into item metadata; (3) import of foreign Canvas exports is best-effort, with every loss reported as a coded diagnostic, and anything not expressible falling back to a verbatim ```` ```item ```` block rather than being dropped. `quizmd import pkg.zip -o quiz.quiz.md` converts HTML bodies back to Markdown where clean and leaves raw HTML otherwise. Be honest in the docs that HTML -> Markdown is lossy and that Classic Quizzes and New Quizzes exports differ. Trade-off: an XML reader and an HTML-to-Markdown step are sizeable; schedule after the JSON model and stable ids, which it depends on.
- **Inspired by:** md2qti's stated goal of Markdown -> text2qti -> Markdown round trips 'with whitespace and comments preserved sensibly' (https://github.com/tpavlic/md2qti); examark `verify` and import emulator (https://github.com/data-wise/examark); hurlfmt converting 'from/to other formats' (https://man.archlinux.org/man/hurlfmt.1.en); pandoc reader/writer pairs (from memory)

After:

````text
$ quizmd import canvas-export.zip -o caches.quiz.md --message-format json
{"code":"I0301","severity":"warning","message":"hot-spot question kept as a verbatim item block",...}
$ quizmd export caches.quiz.md --to json | quizmd import - | diff - caches.quiz.md
````

- **Auditor:** Import is a real adoption path, and the claims about md2qti and examark are verified (md2qti round-trips Markdown and text2qti text; examark has `verify` and `emulate-canvas` but no import). Corrections: (1) "No mature QTI to text tool" is roughly right but incomplete: a search turns up rolfis/qti-convert, which converts Canvas QTI exports to other formats; I did not verify its outputs. (2) Guarantee 2 (lossless model to QTI to model for packages quizmd wrote, via custom item metadata) only holds for packages that never passed through Canvas, where the author still has the source; I would not expect Canvas to preserve foreign metadata on re-export (unverified). It is a test oracle, not a user feature. (3) The example `export --to json | import - | diff - caches.quiz.md` cannot hold for any file with comments, `Include:` lines or non-canonical layout, because the model carries none of them. (4) The cheapest import is missed: the tool already reads the Canvas-shaped `name.quiz.yml`, so a writer from the model to text gives yml to md first, with no XML reader.
- **Revised:** Build one text writer (neutral model to canonical `.quiz.md`), shared by fmt's tests, import and migrate. Stage 1: `quizmd import quiz.yml` (Canvas-shaped structured quiz to text), which is small because the reader exists. Stage 2: `quizmd import export.zip` for Canvas QTI 1.2 exports, best effort, HTML to Markdown only for a whitelisted clean subset and raw HTML otherwise; every loss is a coded diagnostic; anything inexpressible becomes a ```item block or is reported, never dropped silently. Before designing stage 2, collect real Canvas exports (Classic and New Quizzes differ) as fixtures. Guarantees, stated honestly: (a) text to model to text gives a canonical file with the same model (comments and includes are not preserved by this path; fmt preserves them, import cannot); (b) model to QTI to model equality for quizmd's own packages is a CI property test of the exporters, relying on no private metadata beyond what is needed; (c) foreign import is best effort. Schedule after the neutral model; it does not need stable ids.
- **Factual errors found:** examark has no import command (the proposal's "import emulator" is `emulate-canvas`, which simulates Canvas importing a package). The diff example overstates the round trip.

### editor-tooling: Editor support in cost order: front-matter schema, TextMate grammar, LSP, then tree-sitter

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** There is no editor support, and the `.quiz.md` extension makes every editor and formatter treat the file as ordinary Markdown: a Markdown formatter such as Prettier or markdownlint --fix will renumber or re-indent `1.  ` lines, reflow continuation lines, and rewrite `*a)`/`[*]`/`*   answer` as list bullets, silently changing the quiz; a GitHub preview renders answer lines as one run-on paragraph. Front matter errors are only reported at compile time ('An unknown key in the front matter ... is an error that lists the keys there are').
- **Proposal:** Step 1 (hours): publish JSON Schemas for front matter and settings blocks from the Rust `Settings` types via `quizmd schema`, register them with SchemaStore, and document the `# yaml-language-server: $schema=...` modeline and the Taplo equivalent for `---toml`. Step 2: a VS Code extension with a TextMate grammar that embeds Markdown, YAML/TOML and LaTeX, registers a `quizmd` language for `*.quiz.md`/`*.question.md`, and runs `quizmd check --message-format json`. Step 3: `quizmd lsp` (tower-lsp) on the CST: diagnostics, format, document outline of questions, completion for front-matter/settings keys and `Include:` paths, go-to-definition on includes, code actions from diagnostic fixes, hover showing the compiled type and points. Step 4: tree-sitter grammar for Neovim/Helix/Zed and GitHub highlighting. Decide and document the Markdown-formatter story: ship a `.prettierignore`/`.markdownlint` snippet, and state in the goals whether a 2.0 quiz file is meant to be valid, sensibly rendering CommonMark - that choice constrains the syntax more than anything else. Trade-off: the format is line- and indent-sensitive with embedded Markdown, so tree-sitter needs an external scanner and injections; that is why it comes last.
- **Inspired by:** KDL lists Tree-sitter, VS Code, Vim, IntelliJ, Sublime, Kate and Zed plugins (https://github.com/kdl-org/kdl); Djot has a tree-sitter grammar, Vim/Emacs tooling, built-in Helix/Zed highlighting and VS Code extensions (https://github.com/jgm/djot); Markdoc positions validation for 'dev-tools like editor extensions' (https://markdoc.dev/docs/validation); Typst's tinymist LSP, Quarto's YAML-schema-driven completion, SchemaStore (from memory)

After:

````text
# yaml-language-server: $schema=https://quizmd.example/schema/2.0/front-matter.json
---
title: Caches
shufle_answers: true   # editor: unknown key, did you mean shuffle_answers?
---
````

- **Auditor:** The ordering by cost is sensible and the Markdown-formatter threat is real and understated: under CommonMark `____` is a thematic break that a formatter rewrites as `---` (which this format reads as a settings fence), and `*`/`+`/`-` lines are bullets that formatters normalise to one bullet character, turning short answers or correct feedback into incorrect feedback. Step 1 is wrong as written. yaml-language-server attaches to YAML documents, not to front matter inside a Markdown file; I found no evidence it reads a modeline there, and SchemaStore fileMatch does not apply schemas to `.md` front matter. The "after" example puts the modeline above the `---`, which makes the file fail quiztext's own front-matter detection (front matter must be line 1; parse_with checks lines[0]) and then fail as an unrecognised line. The Taplo equivalent for `---toml` has the same problem. Also, GitHub highlighting comes from Linguist's TextMate grammars, not tree-sitter, and a `.md` file is highlighted as Markdown unless `.gitattributes` overrides it.
- **Revised:** Step 0 (a decision, no code): state whether a 2.0 file must survive Markdown formatters and render sensibly as CommonMark. If not, ship ignore snippets (.prettierignore, .markdownlintignore, an .editorconfig note) in `quizmd init` or the docs and say so prominently; if yes, that constrains the marker syntax (no bullet, thematic-break or setext lookalikes at column 0). Step 1: publish JSON Schemas (`quizmd schema front-matter|settings|model`) and use them inside quizmd's own tooling; SchemaStore registration helps only the standalone YAML files (`*.quiz.yml`, course file). Step 2: a VS Code extension that registers a `quizmd` language for `*.quiz.md` and `*.question.md` via filenamePatterns, a TextMate grammar embedding Markdown/YAML/TOML/LaTeX, diagnostics from `quizmd check --message-format json`, format-on-save through `quizmd fmt -`, and front-matter key completion driven by the schema inside the extension. Step 3: `quizmd lsp` when the extension's shelling-out is the bottleneck. Step 4: tree-sitter for Neovim/Helix/Zed. For GitHub, a `.gitattributes` linguist override is the available lever, and a Linguist grammar contribution is only possible once the format has enough public use.
- **Factual errors found:** The yaml-language-server modeline/SchemaStore route does not validate front matter in `.md` files (documented for standalone YAML files only: https://github.com/redhat-developer/yaml-language-server). The example with a comment line before `---` breaks front-matter detection. tree-sitter does not provide GitHub syntax highlighting; Linguist uses TextMate grammars (from memory). KDL's editor list was verified.

### lint: Separate `lint` rules for quiz quality from syntax errors

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Today everything is either a hard error ('A setting on a question it does not apply to is an error') or silent. Nothing flags problems that are valid syntax but probably mistakes: duplicate choices, a multiple-answers question with no wrong option, `Points:` summing to something other than front matter `points_possible`, a numeric range with min > max, a `[[regex: p]]` that QTI 2.1 cannot express (only discovered at export as `RegexUnsupported`), an HTML comment indented into question text that 'reaches students' browsers', a duplicate question id, an unused `Var:`.
- **Proposal:** `quizmd lint` (also run by `check`) with named, individually switchable rules, severities, and the same JSON diagnostics; configuration in `quizmd.toml` (`[lint] points-mismatch = "error"`) and inline suppression via a comment (`<!-- quizmd-allow: duplicate-choice -->`). Add `--target canvas-qti|qti-2.1` so portability problems are reported at authoring time instead of export time, reusing the existing export `Code`s. Start with ~10 rules that need no configuration. Trade-off: rule sprawl; keep rules to things that are objectively checkable from the model.
- **Inspired by:** Markdoc custom `validate` functions on nodes and tags (https://markdoc.dev/docs/validation); Ruff's rule codes and output formats (https://docs.astral.sh/ruff/settings/); examark `verify` (https://github.com/data-wise/examark); markdownlint/vale rule naming (from memory)

Before:

````text
warning: quiz.yml: item 3: left out a hot-spot question, which QTI 2.1 cannot hold   (only at export)
````

After:

````text
$ quizmd lint caches.quiz.md --target qti-2.1
caches.quiz.md:31:44: warning[L0007 leaked-comment]: HTML comment inside question text is sent to students
caches.quiz.md:52:1: warning[L0012 points-mismatch]: questions total 17 points but points_possible is 10
````

- **Auditor:** Separating "probably a mistake" from "invalid" is right, and `--target` at authoring time is a good reuse of the export codes. Corrections: one headline example is already a hard error (parse_numeric returns "range minimum is above its maximum"), so it is not a lint. A separate `lint` subcommand that `check` also runs is redundant. Configuration in a `quizmd.toml` plus inline suppression comments is machinery for a rule set that does not exist yet. The most valuable rules for this format, the ones that catch silent misparses, are missing from the list.
- **Revised:** Lint rules are warnings inside `quizmd check` (no separate subcommand), each with a stable code, on by default, with `--deny CODE` / `--allow CODE` flags and `--strict` to fail on any; inline `<!-- quizmd-allow: CODE -->` on the line before a question only if a real need appears. `--target qti-1.2|qti-2.1` reports export losses early using the existing codes. First rules, chosen for silent-misparse risk: two or more consecutive column-0 `-`/`+`/`*` lines (a bullet list read as feedback or short answers); a second `...`/`+`/`-`/`!` overwriting the first (apply() assigns, so the earlier text is lost silently); `...` after the last choice that was probably meant as general feedback; choices `True`/`False` plus others, or a one-letter-case variant that misses true/false detection; duplicate choices or short answers; multiple-answers with every choice correct; HTML comment inside question text (reaches students); points total differing from `points_possible`; unused `Var:`; regex blanks under `--target qti-2.1`; images without alt text; `[[ ]]` that looks like a blank inside prose where a literal was meant. Keep rules to facts checkable from the model or the line list.
- **Factual errors found:** A numeric range with min > max is already rejected by the parser, not silently accepted.

### preview: HTML preview and printable output as an export target

- **Verdict:** accept · **priority:** medium · **breaking:** no
- **Problem:** The only way to see what a quiz looks like is to export a zip and import it into Canvas (a content migration). There is no local rendering, no answer key, and no paper version. Authors therefore find layout and LaTeX mistakes late, and reviewers of a pull request see only the raw text.
- **Proposal:** `quizmd export --to html` writes one self-contained page (student view; `--key` adds answers, feedback and grader notes; print CSS for paper exams) from the neutral model, and `quizmd preview --watch` serves it with live reload. Each rendered question carries `data-quizmd-id` and its source line so an editor extension can sync scroll. Formula questions render with one deterministic sample. This also gives CI an artifact to attach to pull requests. Trade-off: the preview will never match Canvas pixel for pixel; label it as a preview and keep it dependency-free (MathJax/KaTeX from a CDN is the one external reference to decide on).
- **Inspired by:** mdBook `serve` and Quarto `preview` live reload, Typst `watch` (from memory); hurlfmt's HTML export (https://docs.rs/crate/hurlfmt/4.2.0/source/README.md)

Before:

````text
quiztext qti caches.quiz.md -o caches.zip   # then import into Canvas to look at it
````

After:

````text
quizmd preview caches.quiz.md --watch          # http://localhost:4173, reloads on save
quizmd export caches.quiz.md --to html --key -o caches-key.html
````

- **Auditor:** Sound, and under-prioritised: for an instructor a local preview and an answer key are the most visible gain in the whole list, and they are cheap here because the Markdown-to-HTML renderer already exists (MarkdownRenderer) and question structure is in the parse model. It also gives pull-request reviewers something readable. The precedents (mdbook serve, quarto preview, typst watch, hurlfmt HTML output) are real. Notes for whoever implements it: do the static `export --to html [--key]` first and `preview --watch` (a server, file watching, websockets) second; bundle or inline the math renderer so the page works offline and does not fetch from a CDN by default; escape or sandbox raw HTML, since quiz text passes HTML through and a preview of someone else's file runs it in a browser; print CSS for paper exams should be an explicit non-pixel-match goal. I would raise the priority to high for the static export.

### bindings: WASM and Python bindings over a filesystem-free core

- **Verdict:** revise · **priority:** low · **breaking:** no
- **Problem:** The tool is reachable only as a Rust crate or a binary built with `cargo build --release`. The audience ('ordinary instructors') mostly does not have a Rust toolchain; the text2qti community installs with pip; a browser playground or a VS Code web extension needs WASM. The library is already close: includes and link resolution go through the `Renderer` and `LinkResolver` traits, but `MarkdownRenderer::new(".")` reads the filesystem directly.
- **Proposal:** Keep the core crate free of std::fs and of process/time dependencies (an in-memory file provider trait for `Include:`), then publish: (1) prebuilt binaries per platform plus `cargo binstall`, Homebrew and a `pip install quizmd` wheel that ships the CLI (maturin `bindings = "bin"`), which is the cheapest way to reach instructors; (2) a PyO3 module exposing `parse`, `check`, `export`, `format` returning the JSON model as dicts, for notebooks and autograder scripts; (3) a wasm-bindgen package powering a web playground (text on the left, preview/JSON/diagnostics on the right) and the web editor extension. Both bindings exchange only the JSON model and JSON diagnostics, so they add no new API surface to stabilize. Trade-off: release engineering for three ecosystems; do binaries first, the rest on demand.
- **Inspired by:** Ruff/uv distributing Rust binaries through pip via maturin, Typst and Djot web playgrounds, comrak's WASM package (from memory)

Before:

````text
cargo build --release          # target/release/quiztext
````

After:

````text
pip install quizmd     # or: brew install quizmd / cargo binstall quizmd
>>> import quizmd
>>> quiz, diags = quizmd.parse(open('caches.quiz.md').read())
>>> quiz['questions'][0]['type']
'multiple_choice'
````

- **Auditor:** Reaching instructors without a Rust toolchain matters, and maturin `bindings = "bin"` is a real way to ship a CLI through pip. Two corrections. The problem statement overstates the filesystem coupling: the README shows includes, templates and links already go through the `Renderer` and `LinkResolver` traits; only the stock `MarkdownRenderer` touches std::fs (render.rs line 312), so "keep the core free of std::fs" is mostly done and needs an in-memory Renderer, not a refactor. And the suggestion bundles a high-value, low-cost item (prebuilt binaries) with speculative ones (PyO3 module, WASM playground) under one low priority.
- **Revised:** Split in two. (1) Distribution, high priority and due with 2.0: prebuilt binaries for Linux/macOS/Windows from CI (cargo-dist or equivalent), `cargo binstall`, and a `pip install quizmd` wheel that ships the binary; Homebrew when asked. Check that the names `quizmd` on crates.io and PyPI are free before the rename. (2) Bindings, low priority and on demand: an in-memory `Renderer` implementation and a wasm-bindgen build for a playground (text in; diagnostics, JSON model and HTML preview out), which doubles as the zero-install route for instructors; a PyO3 module only if someone asks, since Python users can call the CLI with `--message-format json`. Bindings exchange only the JSON model and JSON diagnostics.
- **Factual errors found:** The core is already abstracted from the filesystem by the Renderer trait; only the default renderer reads files.

### llm-friendly: Make the format a deliberate LLM generation and repair target

- **Verdict:** revise · **priority:** medium · **breaking:** no
- **Problem:** Much quiz authoring will be machine-assisted, and the current syntax has properties that models get wrong: meaning carried by column alignment and exact space counts (`*a) ` vs `b)  `, `...  `), question type inferred from the answer lines rather than stated, many terse sigils (`...`, `+`, `-`, `!`, `=`, `____`, `^^^^`) that collide with Markdown habits, several spellings for the same fact, and Go template syntax in front matter (`due_at: "{{ .Vars.a1_due }}"`). The spec is spread over format.md, the README and text2qti's own documentation, so there is no single document to put in a prompt, and errors come back as one prose line at a time.
- **Proposal:** Ship a compact, self-contained reference generated from the spec (`quizmd spec --brief`, also published as llms.txt) with one example per question type, small enough to paste into a prompt. Publish the JSON model schema so tools can use structured output and convert with `quizmd import model.json`, bypassing the text syntax when layout fidelity matters. Make `check --message-format json` return all diagnostics with fixes so a generate -> check -> repair loop converges in one or two rounds. Hold the syntax to rules that help models and people alike: whitespace-insensitive markers, one canonical spelling, markers that do not look like Markdown lists, and consider an optional explicit `Type:` line that must agree with the inferred type (an assertion, cheap to implement, catches silent mis-typing such as a short-answer `*` line turning a question into something unintended). Add a small eval to CI: N prompts -> generated quizzes -> pass rate of `check`, tracked per release. Trade-off: `Type:` is redundant for careful human authors, so keep it optional.
- **Inspired by:** llms.txt convention and JSON-Schema-constrained generation (from memory); Hurl and KDL's single-page specs (https://hurl.dev/docs/grammar.html, https://github.com/kdl-org/kdl); Markdoc's machine-readable validation output (https://markdoc.dev/docs/validation)

Before:

````text
7.  Lines are [[64]] bytes ...
(type 'fill-blanks' is inferred from the presence of [[ ]])
````

After:

````text
Type: fill-in-the-blanks
7. Lines are [[64]] bytes ...

$ quizmd spec --brief > quizmd-llms.txt
$ quizmd check gen.quiz.md --message-format json | llm-repair
````

- **Auditor:** A single self-contained reference and JSON diagnostics with fixes are useful for people and models. Three parts are wrong or not worth it. (1) "Meaning carried by column alignment and exact space counts (`*a) ` vs `b)  `, `...  `)" is false: every marker accepts any run of spaces or tabs (`[ \t]+` in `pat()`); only continuation-line indentation carries meaning. (2) An optional `Type:` line is a second spelling of a fact, against the suggestion's own "one canonical spelling" rule, and leaves open whether fmt emits it. The real hazard it targets (a stray `*` line creating a short answer) is better handled by non-bullet markers and lints. (3) A CI eval that prompts a model N times per release needs API keys, costs money and is nondeterministic; for a small project that is maintenance without a clear decision it would inform. `quizmd spec --brief` as a subcommand is also unnecessary; a file does the job.
- **Revised:** Ship `docs/quickref.md`: one page, generated from or tested against the spec corpus so it cannot rot, with one minimal example per question type and the five rules that matter (markers at column 0, continuation indented, one blank line between questions, front matter first, what `[[ ]]` means). Print it with `quizmd help format` so no file hunt is needed; publish it as llms.txt if a website ever exists. Rely on `check --message-format json` reporting all errors with fixes for repair loops. Publish the model schema, but treat direct JSON generation as secondary: the text format is the product. No `Type:` line; if the syntax angle introduces explicit types, it should be the only spelling, not an optional assertion. No LLM eval in CI; instead keep a few hand-checked model-written quizzes in the test corpus.
- **Factual errors found:** Marker spacing is not significant in the current parser; `*a) L1` followed by `b) DRAM` with one space parses the same. The claims about the spec being spread across three documents and about the Go-template syntax are correct.

**Missed, per the auditor:**

- Silent overwrites in the current parser that no suggestion mentions: `apply()` assigns feedback, correct/incorrect feedback, solution, and Top/Bottom labels, so a second `...`, `+`, `-` or `!` line on one question silently replaces the first, and a `...` placed after the last choice attaches to that choice, not the question. A 2.0 spec should make duplicates an error and make the feedback target explicit.
- No escape mechanism is specified for inline micro-syntax: how to write a literal `[[x]]` or a literal `$` pair in question text outside code (tests/fixtures/markdown.quiz.md relies on `$5 or $10` heuristics and on code blocks). The spec needs stated escape rules (`\[[`, `\$`) and the rule for where blanks and LaTeX are not recognised (code spans, fences).
- Export validation as the new oracle: once byte equality with the Go reference is frozen, nothing checks that exported XML is valid. Add XSD validation of QTI 2.1 output against the 1EdTech schemas in CI, golden snapshots of both packages per fixture, a documented manual or scripted Canvas import smoke test per release, and a check that the zip is byte-reproducible (fixed timestamps and entry order).
- Safety for untrusted input, which becomes relevant with CI on pull requests, a web playground and an LSP: `Include:` paths (a leading `/` is allowed; `..` handling should be specified and confined to the root), raw HTML passed through to preview, author-supplied `[[regex: ...]]`, and size or recursion limits. State the trust model in the spec.
- Localisation limits are unstated: true/false is detected only from the English words `True`/`False`, key lines are English, and numbers reject a decimal comma (NUMBER_RE). Either document these as deliberate or give true/false an explicit spelling that does not depend on choice text.
- Forward-compatibility policy for metadata: unknown front-matter and settings keys are hard errors today, so a file written for 2.1 fails on 2.0 with a confusing message. Decide on a reserved extension namespace (`x-...` keys or an `extra:` map carried through to the model) and on what an older tool does with a newer format version.
- The fate of the three accepted inputs and of the file naming: `.quiz.md`, `.question.md`, `.quiz.yml` (Canvas-shaped) and the proposed JSON. Decide whether `.quiz.md` stays despite Markdown tools mistreating it, whether `.quiz.yml` remains an input, and reserve the `quizmd` name on crates.io/PyPI and for the VS Code language id before release.
- Assets: both exports reference images by URL and package nothing. For any LMS other than Canvas, and for an offline HTML preview, local images must be bundled into the package or page; this affects the model (asset list) and belongs in the roadmap, not only in the tools list.
- A semantic diff for review (`quizmd diff old new`, or a stable `export --to json` that diffs well): which questions were added, removed, re-pointed or re-keyed. This is the reviewer-facing payoff of the model and of author slugs, and it is cheap once the span-free model exists.
- Question groups and banks: text2qti's GROUP/`Pick:` is rejected today with a Canvas-API-specific message. For a format that claims LMS neutrality (QTI 2.1 has selection and ordering in assessmentSection), the spec should say whether random selection from a pool is out of scope for 2.0 or gets a syntax, because existing text2qti users will hit it during migration.
- Accessibility checks with content: image alt text, table headers, and colour-only meaning in raw HTML are checkable from the rendered HTML and matter to instructors under institutional accessibility rules; the researcher lists accessibility as a goal without any concrete rule.
- Sources consulted for this audit: https://hurl.dev/docs/grammar.html, https://github.com/kdl-org/kdl, https://github.com/kdl-org/kdl/blob/main/tests/README.md, https://github.com/data-wise/examark, https://github.com/tpavlic/md2qti, https://github.com/redhat-developer/yaml-language-server, https://github.com/rolfis/qti-convert (search result only, not opened). Not re-checked and therefore from memory: Djot issue 95, Markdoc validation fields, reviewdog RDF, Ruff formats, Typst query, Canvas re-import matching behaviour, GitHub Linguist's grammar source, typstyle options, the state of Rust YAML crates for comment-preserving edits.
