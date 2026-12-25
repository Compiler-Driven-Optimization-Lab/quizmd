# Working with AI agents

A coding agent such as Claude Code can write and fix quizzes for you if
it knows the format and can run `quizmd`. This page says what quizmd
gives an agent, and how to hand it over.

## The skill

`quizmd skill` prints a skill: one Markdown file that teaches an agent
the format, with a valid quiz of every question type, and the loop to
work in (write, check, read the diagnostics, fix, format). It is built
into the program, so it always matches the version you have installed.
The same file is in the repository as
[`agents/skills/quizmd/SKILL.md`](../agents/skills/quizmd/SKILL.md).

For Claude Code, in a project:

```bash
mkdir -p .claude/skills/quizmd && quizmd skill > .claude/skills/quizmd/SKILL.md
```

For every project of yours, write it under `~/.claude/skills/quizmd/`
instead. Claude then loads it when you ask for a quiz.

For an agent that reads `AGENTS.md` or a similar instructions file,
append the skill to it, or keep it beside and point at it:

```bash
quizmd skill > docs/quizmd-skill.md
```

and in `AGENTS.md`: "Quizzes are quizmd files (`*.quiz.md`). Read
`docs/quizmd-skill.md` before writing or editing one, and run
`quizmd check --message-format json` on every file you change."

Run the command again after you update quizmd.

## What an agent can rely on

These are the parts of quizmd made to be read by a program:

| What | How |
|---|---|
| Every problem in one run | `quizmd check --message-format json FILE...` prints one JSON object per line on standard output: `code`, `severity`, `file`, `line`, `message` |
| Whether it worked | exit status 0 (no errors), 1 (the quiz has errors), 2 (the command could not run as asked) |
| A stable name for each problem | the `code`; [diagnostics.md](diagnostics.md) explains each, and codes do not change within 2.x |
| One canonical layout | `quizmd fmt --write FILE`; `fmt --check` exits 1 when a file is not in it |
| A quiz as data | `quizmd export FILE --to json`, described by the JSON Schema that `quizmd schema` prints (unstable in 2.x) |
| The old syntax, rewritten | `quizmd migrate --write FILE` |

[cli.md](cli.md) has the details of each.

## In an editor

An agent that works through an editor's language server gets the same
diagnostics from `quizmd lsp`, along with the fix for a misspelt keyword
as a code action. [editors.md](editors.md) covers the server.

## What to check yourself

An agent can make a quiz that is valid and still wrong: `quizmd check`
knows that a question has a right answer marked, not that it is the right
one. Read the answer key before a quiz reaches students:

```bash
quizmd export quiz.quiz.md --to html --solutions -o key.html
```
