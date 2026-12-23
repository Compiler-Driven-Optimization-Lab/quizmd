# Audit of the formula and pool suggestions

The workflow's auditor for the "programmatic and randomized systems" list
failed, so this audit was run separately on 2026-12-23. It covers the
suggestions under that heading in [suggestions.md](suggestions.md). Agent
output; the researcher's claims about the current code were checked against
`parse.rs`, `formula.rs` and `compile.rs` and hold.

| Suggestion | Verdict | Finding |
|---|---|---|
| formula-placeholders | revise | A placeholder inside `$...$` cannot reach Canvas, because math becomes an equation image: make it an error or warning. `{{` is common in LaTeX and in Rust, Go and Jinja code, so never scan code spans, fenced blocks or math. |
| var-declaration | revise | `LOW to HIGH step S`, `one of`, `except` are good. Drop "precision inferred from trailing zeros", an invisible rule; require `step` or a decimals count when a bound is not an integer. Canvas receives only min, max and scale, so `one of` and `except` need a warning; the QTI 2.1 writer redraws from ranges and needs real work. |
| formula-answer-line | revise | `Variants: N` is right. `= EXPR +- M` is ambiguous, since the expression parser reads `x +- 1` as `x + (-1)`: a whitespace-delimited `+-` must always be the tolerance. `sig` and `dp` cannot be exported on a formula answer. Fix where `Var:` goes; the examples put it on both sides of the question line. |
| pools | revise | The New Quizzes path is still unverified. Ship pools for Canvas Classic or QTI 2.1, and flatten with a warning for New Quizzes. `Points:` inside a pool collides with the question's `Points:`; use `Points each:`. |
| stable-seed | revise | The three-level scheme is over-built and titles are not unique. Simpler: seed from the `Var:` lines and the formula only, which is stable under rewording, reordering and includes; add an optional `seed:`. |
| derived-values | revise | `Let:` and `Where:` without code are sound. A derived value can be exported to Canvas as a pseudo-variable with pre-computed values. `{{F \| dp 2}}` breaks inside tables; use `{{F dp 2}}`. |
| static-variants | revise, defer past 2.0 | Computed choices can collide, so a duplicate check is needed; small domains must be enumerated, not sampled. Depends on the unverified pool import. |
| choice-subsampling | reject for 2.0 | No target supports it natively, and it needs pinning for "None of the above". |
| question-metadata | revise | Keep `id` and `tags`; drop `difficulty` and `objectives` until an exporter uses them. Front matter in question files must not silently reinterpret an existing first-line settings block: use an explicit `defaults:` key or an error. |
| pool-by-query | revise | Accept a glob (sorted, with the resolved list printed) and `file#id`. Reject the `where topic = ...` query language. A glob lets a new bank file change a published quiz: warn. |
| sections | reject as specified | A settings block after a heading recreates the positional ambiguity removed elsewhere. If wanted, headings are pure labels and `Pool:` is the only pick mechanism. |
| unify-templates | revise | Dropping `.Vars.` is good. Extending `{{name}}` to question text makes every existing `{{` a potential error: exempt code and math, and act only on `{{identifier}}`. |
| units-and-display | reject | A bare trailing unit after an expression cannot be told from a missing operator; `sci 3` is not exportable. Add a `Unit:` line later if needed. |
| expression-language-spec | accept, with corrections | The code already defines most of it: `^` is right-associative and binds tighter than unary minus, there is no implicit multiplication, declared variables shadow `e` and `pi`. Canvas's default `log` base is unverified: emit an explicit base. |

## Missed by the researcher

- Non-scientific solutions are rounded to 4 decimals, so 0.00002 becomes
  "0", and a percent margin on 0 is meaningless. Answer precision and a
  zero-answer rule need specifying.
- A `Var:` with the default precision 0 silently rounds its bounds as well
  as its values.
- The redraw loop allows duplicate solution rows and reports nothing about
  how many draws were rejected.
- The formula lexer reads bytes, so non-ASCII variable names misbehave:
  restrict names to ASCII.
- The formula string is exported to Canvas verbatim; functions Canvas
  lacks need translating or a warning.
- A `quizmd variants` preview should flag a declared but unused `Var:` and
  near-duplicate rows.
- Whether New Quizzes keeps generated solution sets as imported needs a
  real Canvas import to confirm.
