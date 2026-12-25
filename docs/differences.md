# quizmd and the Go reference

> This page is about the 1.x syntax (`--syntax 1`), which is the Go
> reference's. quizmd 2.0 is a different syntax, described in
> [spec/quizmd-2.0.md](spec/quizmd-2.0.md); the last section says what 2.0
> changed in the code the two syntaxes share.

quizmd is a port of the text quiz compiler and the QTI exporters of
`canvas-sync` (Go): `internal/quiztext`, the file model of
`internal/newquiz` and `internal/qti`. This page says how the two were
compared, where they differ, and what was not ported.

## How they were compared

`scripts/compare-with-go.sh <canvas-sync binary>` compiles every quiz in
`tests/fixtures/` with both programs and compares

- the structured quiz (`canvas-sync quiz build` against `quizmd export --syntax 1 --to
  canvas-yaml`),
  as data, since the two YAML writers quote differently;
- every file of the QTI 1.2 package and of the QTI 2.1 package
  (`quiz qti`), byte for byte, and the number of files;
- the warnings each printed.

| Fixture | What it covers |
|---|---|
| `gem5.quiz.md` | the sample of the reference's quiztext tests: front matter, a template, a file alias, LaTeX, every text2qti question type, blanks, a formula |
| `every-type.quiz.md` | the sample of the reference's QTI tests, with its four added questions: every question type, feedback, per-question settings |
| `arranged.quiz.md` | matching, categorization, ordering (the reference's `arranged`) |
| `scored.quiz.md` | every question setting (the reference's `scored`) |
| `comments.quiz.md` | all three comment forms |
| `includes.quiz.md` | `Include:` of two question files, one with a settings block |
| `markdown.quiz.md` | Markdown and HTML that stress the renderer and the XHTML reduction: tables, task lists, raw HTML, entities, an `<iframe>`, numbers in exponent form |
| `unsupported.quiz.yml` | a structured quiz with an item bank entry, a stimulus, a hot spot question and a restricted upload |

Result, with canvas-sync built from its working tree on 2026-12-22: **all
22 comparisons the reference can run are identical** — the structured quiz
of the seven text quizzes, and both packages of all eight but one. The one
is `unsupported.quiz.yml` as QTI 2.1, which the reference refuses; see the
first difference below.

## Differences in behaviour

1. **A question type QTI 2.1 cannot hold is a warning, not a failure.**
   The reference fails the whole export (`item 3: hot-spot questions have
   no QTI 2.1 form in canvas-sync yet`). quizmd leaves the question out,
   writes the package, and reports a diagnostic with the code
   `unsupported-question-type`; `--strict` restores the failure. This was
   asked for. (QTI 1.2 already behaved this way in the reference, and the
   two agree there.) A malformed item, one whose data cannot be read at
   all, is still an error in both.
2. **Warnings are typed.** The reference's `Package.Warnings` are strings;
   quizmd's `Package::diagnostics` carry a `Code` and a location beside
   the same message. Printed, they are the same text.
3. **YAML style.** `quizmd export --to canvas-yaml` prints the same data as `canvas-sync
   quiz build`, but the two YAML libraries quote and indent differently
   (the reference quotes `"2026-12-10T23:59:00-07:00"`, quizmd does
   not), so the files are not the same bytes. Each reads the other's.
4. **YAML error text.** A YAML mistake in front matter, a settings block or
   an item block is reported at the same place with the YAML library's own
   wording, which differs: the reference says `field shuffled not found in
   type quiztext.Settings`, quizmd ``unknown field `shuffled`, expected
   one of `scoring`, ...``.
5. **Three messages were reworded** because they named canvas-sync's
   configuration or commands: an unknown `file:` alias, a path the link
   resolver does not know, and a text region without an `Id:`.
6. **Templates.** The reference runs front matter values through Go's
   `text/template` with the course's variables and functions. quizmd
   replaces `{{ .Vars.name }}` and nothing else; any other `{{ ... }}` in
   front matter is an error rather than being passed through unnoticed.
   (Neither templates question text.)
7. **Markdown renderer.** The reference uses goldmark, quizmd comrak,
   with a formatter that writes table alignment and task-list checkboxes
   goldmark's way. The fixtures give identical HTML, but two CommonMark
   implementations can disagree on unusual input that no fixture has, and
   then the item HTML (and anything derived from it) would differ.
8. **Formula solutions.** Random inputs come from a port of Go's PCG
   generator and match exactly (tested against Go's values). The formula
   is evaluated with Rust's `f64` functions where the reference uses Go's
   `math`; `sin`, `cos`, `tan`, `exp`, `ln`, `log` and `pow` are not
   guaranteed to round the last bit alike in the two, and a solution that
   sits exactly on a rounding boundary could then differ in its last
   digit. No fixture shows this: the formula fixtures use
   arithmetic, `sqrt`, `round`, `min` and `^`, and their solutions match.
9. **Styles.** canvas-sync's `render.styles` (inline styles added to
   elements) has no counterpart; the reference's QTI tests set one, the
   ported tests do not.

## What was not ported

- **Structured quiz to text** (`quiz convert`: `convert.go`, `markdown.go`,
  HTML to Markdown) and its tests (`TestConvertRoundTrip`,
  `TestConvertCanvasSettings`, `TestToMarkdown`, and the `Convert` half of
  `TestOutcomesFrontMatter`).
- **Everything that talks to Canvas**: push and pull of New Quizzes,
  matching a text quiz's questions to the items in Canvas, the signed file
  URL handling, uploading linked files, outcome alignment. Outcome keys
  are parsed and kept in `File::outcomes`; links only a course can resolve
  go through the `LinkResolver` trait, whose stock implementations resolve
  `file:` aliases and `page:` slugs from command-line options and leave
  paths as written.
- **Repository housekeeping**: `mv` rewriting `Include:` lines
  (`MoveIncludes`), `new question`, the sync "kind" registration
  (`kind.go`), and `course.yml` (the CLI takes `--course-id`, `--file`,
  `--var` and `--base-url` instead).
- **`render.styles`** and the template functions, as above.

## Tests

Every other test of the reference is ported case for case:

| Reference test | Here |
|---|---|
| `TestBuild`, `TestBuildIsDeterministic`, `TestParseErrors` (31 cases), `TestComments`, `TestBuildArranged`, `TestInclude`, `TestBuildSettings`, `TestIncludedQuestionLinks`, `TestOutcomesFrontMatter` (the build half) | `crates/quizmd/tests/quizmd.rs` |
| `TestExport12EveryType`, `TestExport12StimulusAndWarnings`, `TestExportEveryType`, `TestExportVaryPoints`, `TestExportSkipsBankEntries` | `crates/quizmd/tests/qti.rs` |
| `TestFormulaEvaluation`, `TestDefaultTitle`, `TestPlainNumber`, `TestConvertHTML`, `TestXSDPattern`, `TestSolutionRounding` | unit tests beside the code |

`export21_unsupported_type_is_not_fatal` is new, for difference 1.

## What 2.0 changed for 1.x files

The 1.x parser is frozen, and `scripts/compare-with-go.sh` still reports
all 22 comparisons identical (run on 2026-12-23). Three things changed
around it:

1. **The command.** `quizmd qti` and `quizmd build` became `quizmd export
   --to qti-1.2|qti-2.1|canvas-yaml`, and a 1.x file needs `--syntax 1`.
   Warnings are printed as `FILE: warning[code]: message`, where the
   reference prints `warning: FILE: message`.
2. **A blank ends at the first `]]` that no `]` follows.** The reference
   ends it at the first `]]`, so `[[regex: [a-c]]]` loses its last
   bracket there. This holds in both syntaxes.
3. **A true/false question is its own type in the parsed quiz**
   (`QuestionType::TrueFalse`) where it was a multiple-choice question
   with the choices True and False. What is compiled from it is unchanged.

## QTI 2.1 from a 2.0 quiz

For a 1.x quiz, quizmd writes QTI 2.1 as the reference does, byte for
byte, and that includes four things the reference gets wrong. A 2.0 quiz
has no reference to match, so there they are right. Each is a defect of
canvas-sync as well (`internal/qti/qti.go`):

1. **A percent margin.** The reference writes `<equal
   toleranceMode="relative">` with the student's response first. QTI
   measures a relative tolerance from the first operand, so `100 +- 50%`
   accepts 66.7 to 200, and a negative answer accepts nothing. A 2.0 quiz
   states the two bounds (`gte` and `lte`), and a formula's tolerance is
   measured from the answer.
2. **Blank shares.** Each blank adds its share of the points, and ten
   shares of 0.1 sum to 0.9999999999999999, which is not full marks. A 2.0
   quiz sets the score to the points when every blank is right.
3. **A blank's width.** `expectedLength` is the answer's length, or the
   length of its pattern, which a student sees as the width of the box. A
   2.0 quiz writes 15 for every blank.
4. **Dropdown identifiers.** Two dropdowns with the same choice share an
   identifier, and a choice may be named like an item variable (`SCORE`).
   A 2.0 quiz prefixes each with its blank (`b1-yes`).

Three more things a 2.0 quiz says in QTI 2.1 that the reference leaves
unsaid. These are settings it drops, not scores it gets wrong:

5. **Shuffle.** The reference writes `shuffle="false"` on every matching
   question and every dropdown. A 2.0 quiz writes what the question says,
   and fixes a matching question's prompts in place so that only the
   answers move.
6. **Navigation.** The reference writes every quiz as `nonlinear` and
   `simultaneous`. A 2.0 quiz with `allow_backtracking: false` is
   `linear`, and one with `one_question_at_a_time: true` is `individual`.
7. **Item identifiers.** The reference names items by position
   (`item-3`). A 2.0 question with a `Key:` is named by it (`q-amat`), in
   QTI 1.2 too, so that it is the same item after questions move.
