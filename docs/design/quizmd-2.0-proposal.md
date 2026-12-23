# quizmd 2.0: proposal

Status: a proposal for discussion, written 2026-12-23. Nothing here is
implemented. It merges a research run (eight research agents, an auditor
for each, three specification drafts, three judges) with the lead's own
list. The record is in [research/](research/):

| File | What |
|---|---|
| [research/suggestions.md](research/suggestions.md) | 118 suggestions from eight angles, each with its auditor's verdict |
| [research/audit-programmatic.md](research/audit-programmatic.md) | the audit of the formula and pool suggestions, run separately |
| [research/draft-evolution.md](research/draft-evolution.md) | specification draft: keep the text2qti line grammar, fix it |
| [research/draft-markdown-native.md](research/draft-markdown-native.md) | specification draft: a quiz as an ordinary Markdown document |
| [research/draft-model-first.md](research/draft-model-first.md) | specification draft: define the neutral model, then the text |
| [research/judgements.md](research/judgements.md) | the three judges' scores, grafts and defect lists |

How far to trust it: the auditors accepted 13 suggestions as written and
revised the other 91 they saw, mostly to correct a detail or a claim about
another tool. The separate audit of the 14 formula and pool suggestions
accepted one, revised ten and rejected three. The research
agents checked other tools on the web; the drafters and judges worked from
memory. Claims about what Canvas does on import (pools, blanks with several
answers, delivery settings) are **unverified** throughout and are marked so
below.

## The outcome in one paragraph

Two of three judges (instructor, parser implementer) preferred the
**evolution** draft; the interoperability judge preferred **model-first**.
The Markdown-native draft lost on both counts that matter: every existing
file must be rewritten, and free column-0 Markdown makes ordinary prose
collide with structure (`= 5` wrapped onto its own line becomes an answer).
The recommendation is the evolution draft's text syntax, on top of the
model-first draft's neutral model, with the fixes the judges asked for.

## What changes for an author

The line grammar stays text2qti's: a question is `1.`, a choice `a)`, the
right one `*a)`. What changes is everything around it.

```text
---
title: Caches
shuffle_answers: true
canvas:
  due_at: "{{ due }}"
---

1.  Which level is closest to the core?
Points: 2
*a) L1
Choice feedback: Right, L1 is per core.
b)  L2
Credit: 50%
c)  DRAM
Feedback: Think about latency.

2.  DRAM keeps its contents without power.
True or false: false

3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2

4.  AMAT in ns?
=   6 +- 0.5

5.  Lines are [[64 | sixty-four]] bytes and the policy is [[select: *LRU | FIFO]].

6.  Explain write-back caching.
Essay:
Max words: 300
Grader notes: Look for the dirty bit and deferred writes.

7.  Upload your patch.
Upload: pdf, zip
```

| Today | Proposed | Why |
|---|---|---|
| `---` YAML block before a question | keyword lines: `Shuffle:`, `Scoring:`, `Max words:` ... | one fence means one thing (front matter); no YAML needed for a setting |
| `...`, `+`, `-`, `!` | `Feedback:`, `Choice feedback:`, `If correct:`, `If incorrect:`, `Grader notes:`, `Solution:` | `-` and `+` are Markdown bullets; `...` means two things by position; `!` collides with images |
| `*   answer` | `Answer: answer` | `*` is a Markdown bullet |
| `[*]` | `[x]` (and `[*]` still read) | what every Markdown editor and LLM writes |
| `____`, `^^^^ pdf` | `Essay:`, `Upload: pdf` (`____` still read) | guessable |
| two choices named True and False | `True or false: false` | explicit; not tied to English; a real two-choice question stays possible |
| `answer_points: {b: 1}` in YAML | `Credit: 50%` under the choice | next to the thing it describes |
| `[[~2: x]]` | `[[close 2: x]]`; `[[a \| b]]` lists alternatives; `[[exact: ...]]` escapes | readable modes |
| `Var: F [0, 1] 2`, `Answers: 10 +- 1% sci` | `Var: F from 0 to 1, 2 decimals`, `Variants: 10`, `Tolerance: 1%` | one fact per line, in words |
| `Quiz title:`, `Shuffle answers: true` lines beside front matter | front matter only | one home for quiz-level data |
| `published`, `due_at`, `quiz_settings`, `Id:` at top level | under `canvas:`; `Canvas id:` | the core is LMS-neutral; vendor data is namespaced |
| `{{ .Vars.name }}` | `{{ name }}`, with defaults in front matter `vars:` | no Go-isms |
| ```` ```item ```` | ```` ```canvas-item ```` | says whose item it is |
| `GROUP` rejected | `Pool:` / `Pick:` / `End pool:` | pick N of M |
| continuation must align with the text column | any indent of two or more columns | the top source of "unrecognized line" |
| "unrecognized line" | a targeted message per near miss (`a.`, `- [x]`, `=5`, `a) Paris *`) | most first errors are near misses |
| indented `<!-- -->` reaches students | stripped by default | instructors put answer notes in comments |

### Front matter

Decided: YAML by default; TOML when named on the fence, as gray-matter
does. Proposed rules around that decision:

- Front matter exists only if line 1 is `---`, `---yaml` or `---toml`, and
  ends at the next line that is exactly `---`. `+++` is an error that says
  "use ---toml".
- Both languages deserialize into the same typed structure, from which the
  key tables in the documentation, the "unknown key, did you mean" errors
  and a JSON Schema are generated.
- With question settings moved to keyword lines, front matter is the only
  metadata block in a file, so the TOML question does not arise anywhere
  else. (The `canvas-item` block stays YAML: it is Canvas's data.)
- A quiz with only a title should not need front matter at all: `# Title`
  as the first heading can supply it.
- Known traps get their own messages: `title: Quiz 3: Caches` (a YAML
  error today), an unquoted `due_at: {{ due }}`, a date without an offset.

## Recommended changes to the winning draft

These are the lead's rulings on the judges' findings. Each is open to
challenge; the ones that need the owner are in the next section.

1. **Keywords go below the question line, not above.** The draft keeps
   text2qti's `Title:` and `Points:` above the question and puts the new
   settings there too. The instructor judge's first defect follows from
   that: a `Points: 2` written after a question's answers silently binds
   to the *next* question, and which keyword goes above or below is
   arbitrary (`Max files:` above, `Upload:` below). In 2.0 the question
   line should open the question and every keyword line up to the next
   question should belong to it. `Title:` and `Points:` above a question
   then exist only in 1.x files.
2. **A strict 2.0 grammar, not a superset.** The draft keeps every 1.x
   spelling parsing with a warning. Most of the judges' defects come from
   that superset: a stray `- note` under a question is silently feedback,
   `* Paris` a short answer, and change 1 above cannot coexist with the
   old binding. Instead: a 2.0 parser that rejects 1.x spellings with a
   message naming the fix, `quizmd migrate` to rewrite files, and the
   current parser frozen behind `--syntax 1` (which also keeps the
   byte-for-byte comparison with canvas-sync meaningful).
3. **`True or false:`** replaces inference from choice text (from the
   model-first draft; all three judges asked for it).
4. **Ordering** as repeated `Order:` lines rather than `1)`, which is one
   character from a question number and fails a numbering check when
   items are reordered by cut and paste.
5. **A fenced code block at column 0 directly under a question belongs to
   that question.** Pasting code is the commonest multi-line content, and
   hand-indenting it is the largest remaining ergonomic cost.
6. **Every question must have a response** (answers, a response keyword or
   a blank); none is an error. Today a mistyped marker can leave a
   question that parses.
7. **Blank syntax fixes** found by the parser judge: a blank ends at the
   first `]]` not followed by `]` (so `[[regex: [a-f]]]` works); blanks
   are found after code, math and comments are set aside; a mistyped mode
   word (`[[contain: x]]`) is an error, not an answer nobody can type.
8. **Accept what people type**: `+/-` and `±` for tolerance, `→` for `->`,
   `Points: 2 pts`, smart quotes and non-breaking spaces at marker
   positions (instructors paste from Word).
9. **Keep `Grader notes:` separate from `Solution:`** and keep the word
   `Distractor:` (QTI's and Moodle's term).
10. **Diagnostics**: stable codes, several errors per run, a JSON output
    format, and one "this looks like a 1.x file; run quizmd migrate" line
    instead of a warning per line.

## The neutral model

Today the structured quiz is Canvas's New Quizzes API item shape
(`interaction_type_slug`, `scoring_data`). The proposal, from the
model-first draft:

- a versioned, LMS-neutral model with a typed entry per question kind, text
  kept as Markdown source, numbers as decimal strings, and vendor data
  under `vendor.canvas`;
- a JSON Schema generated from the Rust types (`quizmd schema`);
- sections and passages as real containers in the model now, even though
  2.0 text only writes flat questions, because adding nesting later is not
  an additive change;
- shipped in 2.0 marked **unstable** until a third exporter (Moodle XML or
  print) has exercised it. The interoperability judge's objection to the
  model-first draft was that it froze the model too early and promised a
  lossless text round trip it could not keep.

The Canvas-shaped `name.quiz.yml` remains an export target
(`--to canvas-yaml`), so canvas-sync can keep consuming it.

## Decisions for the owner

1. **Legacy policy.** Strict 2.0 grammar plus `migrate` and `--syntax 1`
   (recommended, change 2 above), or one parser that accepts 1.x spellings
   with warnings until 3.0? Agreed
2. **Where keywords go.** Below the question line (recommended, change 1),
   or text2qti's position above it? Agreed, below
3. **Is "renders sensibly in a Markdown preview" a requirement?** Under
   this proposal a quiz is harmless in a preview (headings, comments, no
   mid-file `---`) but answer lines still collapse into a paragraph.
   Making it render properly means list-based choices and the
   Markdown-native draft's much larger break. I
   would argue this proposal maintains sensible
   markdown rendering, so strictly 'markdown
   preview' compliance is not necessary.
4. **The name.** The research reports that `quizmd` is already a PyPI
   package (a terminal quiz runner, past version 2) and an npm package,
   while crates.io appeared free. Not checked beyond the agents' report.
   Keep the name, the binary and the `.quiz.md` extension? We can perhaps use mdquiz as our name? Or perhaps quizmd-rs. I think the other quizmd packages are suboptimal and lack principle in their designs.
5. **canvas-sync.** Does it keep reading the same `.quiz.md` files (then
   2.0 syntax forks the source format), or does it consume
   `quizmd export --to canvas-yaml`? We will look
   at this later. I'm not sure what that tool will
   accept.
6. **Feedback words.** `Feedback:` general and `Choice feedback:` after a
   choice (drafted), or `Feedback:` after a choice meaning that choice's
   and `General feedback:` for the question? Auditors split.
   I think we can say Feedback after a choice and
   then general feedback. I think that makes more
   sense and less verbosity than the choice
   feedback after every choice. We can also
   shorthand general feedback to feedback if it
   appears immediately under the question.
7. **Partial credit.** A `Credit: 50%` line under the choice (drafted), or
   an inline form? Percent, points, or both? Negative credit?
   What did the auditors say here? I would lean
   towards having the point system just be
   consistent within a quiz. We can either have
   this specified in metadata or have it decided
   by the first item in the quiz? I'm not exactly
   sure which way to go.
8. **Include paths.** Stay relative to the root (as now) while links in a
   question file are relative to that file, or make every path
   file-relative with a leading `/` for the root?
   I think I like file relative with a leading /
   for root
9. **Front matter names.** `description` or `instructions`;
   `allow_backtracking` or text2qti's `cant_go_back`; the version key
   `quizmd: 2` or `format: 2`, optional or written by `fmt`.
   Sounds good.
10. **Pools on Canvas.** Nobody has verified what "import as New Quizzes"
    does with a QTI section that selects N of M. Someone with a test
    course needs to try it before `Pool:` is promised for Canvas; a Canvas
    Classic export profile would give pools a known target.
    I'll check that.
11. **Which exporter is third.** Print/HTML with an answer key, Moodle
    XML, or Canvas Classic. It decides when the model can be called
    stable. I think HTML and LaTeX/Typst can be
    targets, with a 'solution' option also
    rendered alongside.
12. **A project file** (`quizmd.toml`: shared variables, file aliases,
    course ID) in 2.0, or later?
    I think we can keep the toml file, that makes
    sense as a sentinel

## Additional goals found

- **No embedded code execution**, stated as a property: a quiz file is safe
  to compile from an untrusted source. Formula questions and includes are
  the answer to text2qti's executable blocks.
- **Reproducible output**: same source, seed and major version give the
  same package. Seed formula solutions from a stable question key, not
  from position and wording, so editing a typo does not regenerate every
  solution set.
- **Stable question identity** (`Key:`), so a re-import updates questions
  instead of duplicating them.
- **A written specification** with a grammar, a table of every keyword
  (generated from the same source as the parser), and a conformance corpus
  of valid and invalid files with their expected diagnostics.
- **Images in the package.** Today nothing is packaged into the zip, which
  only works when links point at Canvas. Other systems need the files.
- **Math rules** written down: `$...$`, block math, a literal dollar sign,
  and what each target receives (QTI 2.1 expects MathML).
- **Per-target capability table**, normative: what each exporter does with
  each construct, backed by the existing typed diagnostics.
- **Accessibility**: alt text required on images (a lint), a language tag.
- **Friendly to generators**: few position-dependent meanings, keyword
  lines, precise errors. text2qti users report language models failing on
  its indentation rule.
- **Distribution for non-programmers**: prebuilt binaries, a pip wheel, a
  web playground (WebAssembly).
- **Retire Go parity as the definition of correct**: freeze it as the
  regression suite for `--syntax 1`.

## Tools and formats worth supporting

In suggested order within each group.

| Group | Target | Note |
|---|---|---|
| Export, have | QTI 1.2 for Canvas New Quizzes; IMS QTI 2.1 | keep; validate 2.1 against the XSD |
| Export, next | HTML preview and printable paper with answer key | the most requested text2qti feature; usable by everyone; exercises the model |
| | Moodle XML | the largest non-Canvas audience; holds per-answer credit, feedback, tolerance, tags |
| | QTI 1.2 for Canvas Classic | has native question groups, so pools get a real Canvas target |
| | neutral JSON model | the machine-readable half of the format |
| Export, later | QTI 2.2 and 3.0; Common Cartridge; GIFT for simple types | 3.0 is current at 1EdTech, but no evidence was found that Canvas accepts it |
| Import | text2qti files | the on-ramp; this is `quizmd migrate` |
| | a Canvas QTI 1.2 export | pulls existing quizzes into text; makes round-trip tests possible |
| | Aiken, GIFT, Respondus standard format | existing question banks; Aiken is what language models emit for multiple choice |
| Not recommended | H5P, Gradescope, Google Forms, Kahoot | no file import, or a format bound to one tool's versions |
| Editors | JSON Schema for front matter (yaml-language-server, Taplo) | completion and validation with no extension to write |
| | VS Code extension with a TextMate grammar; then an LSP; then tree-sitter | highlighting first, diagnostics second |
| CI | `quizmd fmt --check`, `quizmd check --format json`, a pre-commit hook and a GitHub Action | course repositories are where quiz files live |
| Bindings | WebAssembly, Python | playground; notebooks and pip distribution |
| Peers to read | md2qti, examark, R/exams | the closest tools; examark's verify commands, R/exams' per-target limits |

## Suggested order of work

1. Settle the decisions above; write the 2.0 specification and a
   conformance corpus from the evolution draft plus the changes here.
2. Diagnostics: codes, spans, several per run, JSON output.
3. The neutral model and generated schemas; the Canvas shape becomes an
   exporter.
4. The 2.0 parser beside the frozen 1.x one; `migrate`; `fmt`.
5. `True or false:`, `Credit:`, `Key:`, `Tags:`, blank alternatives.
6. HTML preview and print, as the third exporter.
7. Pools, once the Canvas import behaviour is known, and the formula
   fixes from [research/audit-programmatic.md](research/audit-programmatic.md):
   a seed taken from the `Var:` lines and formula, a stated answer
   precision, and `Points each:` inside a pool.
8. Import from Canvas QTI; Moodle XML; editor support.
