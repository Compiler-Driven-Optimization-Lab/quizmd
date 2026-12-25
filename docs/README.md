# quizmd documentation

Start with the [guide](guide.md) if you are writing quizzes, and with the
[command reference](cli.md) if you are wiring quizmd into a build.

| Document | What it is |
|---|---|
| [guide.md](guide.md) | Writing quizzes: the shape of a file, every question type, pools, includes, with examples |
| [cli.md](cli.md) | The `quizmd` command: subcommands, options, exit statuses, the project file |
| [exporting.md](exporting.md) | The seven export formats, what each can hold, and what happens when one cannot |
| [styling.md](styling.md) | How the HTML page and the paper exams look: styles, heading fields, seeds, templates |
| [editors.md](editors.md) | Editor support: the language server (`quizmd lsp`) and how to set up VS Code, Neovim, Helix and others |
| [agents.md](agents.md) | Working with AI agents: the skill that `quizmd skill` prints, and what a program can rely on |
| [diagnostics.md](diagnostics.md) | Every error and warning code, what it means and how to fix it |
| [install.md](install.md) | Installing quizmd, and what turns the paper formats into PDFs |
| [migrating.md](migrating.md) | Coming from the 1.x syntax, `canvas-sync` or text2qti |
| [development.md](development.md) | Building, testing and releasing quizmd itself |

Reference material:

| Document | What it is |
|---|---|
| [spec/quizmd-2.0.md](spec/quizmd-2.0.md) | The specification. Where another document and this one disagree, this one is right |
| [spec/quiz.schema.json](spec/quiz.schema.json) | The JSON Schema of `quizmd export --to json` |
| [syntax-1.md](syntax-1.md) | The 1.x syntax, which `--syntax 1` reads |
| [differences.md](differences.md) | How quizmd's output compares with the Go tool it replaces |
| [design/](design/) | Why 2.0 is as it is: the proposal, the review, the research behind them |
