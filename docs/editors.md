# Editor support

quizmd has a language server, `quizmd lsp`, built into the same program
as everything else. Any editor that speaks the Language Server Protocol
can use it. This page says what it does, then how to set up VS Code,
Neovim, Helix and others.

Install quizmd first ([install.md](install.md)) and check that your editor
will find it:

```bash
quizmd --version
```

## What you get

| Feature | What it does |
|---|---|
| Diagnostics | Everything `quizmd check` reports, as you type, on the line it is about. A problem in an included question file is shown on the `Include:` line, with the file and line it came from |
| Formatting | The editor's format command rewrites the file as `quizmd fmt` would. A file with errors is left as it is |
| Highlighting | Question numbers, answer markers, keywords, blanks, variables and comments, as semantic tokens, in any editor that shows them. The text itself is left to the editor's Markdown |
| Completion | Keywords at the left margin, the keys of front matter, the modes of a blank after `[[`, and the project's question files after `Include:` |
| Hover | What a keyword or a front matter key means |
| Outline | The quiz's questions, by title or first line, with their points |
| Quick fix | For a misspelt keyword, the correction that the diagnostic suggests |
| Go to definition | From an `Include:` line to the file it names, at the question it picks by key; to each file, when it is a pattern |
| Rename | On a `Key:` line: renames the key there and in every `Include:` of the project that picks the question by it |
| Folding | The front matter, each question with its answers, and each pool |

The server reads the text in the editor, not the file on disk, so you see
problems before you save. It finds the root directory and `quizmd.toml` as
the command does ([cli.md](cli.md#the-root-directory)), so variables,
`file:` addresses and includes resolve the same way in the editor and on
the command line. Included files are read from disk: save a question file
to see its changes in the quizzes that include it.

Not there yet: a preview, and finding every quiz that includes a
question. Files in the 1.x syntax are reported as full of errors;
run `quizmd migrate` on them first ([migrating.md](migrating.md)).

A file is treated as a quiz by its name: `name.quiz.md` for a quiz and
`name.question.md` for a question file. Other Markdown files are left to
your editor's Markdown support.

## VS Code

The extension in [`editors/vscode`](../editors/vscode) adds a `quizmd`
language for those two file names, with highlighting of questions,
answers, keywords, blanks and comments, and starts the language server.
The grammar colours a file at once; the server's highlighting then
refines it.
It works in editors built on VS Code as well.

Each release has the extension as `quizmd-vscode-VERSION.vsix`. Install
it from the Extensions view (the `...` menu, then "Install from VSIX"), or:

```bash
code --install-extension quizmd-vscode-2.1.0.vsix
```

To build it from a checkout, with Node.js:

```bash
cd editors/vscode && npm ci && npm run bundle && npm run package
```

Settings and commands:

| Name | Meaning |
|---|---|
| `quizmd.path` | The program to run. `quizmd` by default, which must be on your `PATH`; give a full path otherwise |
| `quizmd: Restart the language server` | A command, for after you update quizmd |

To format on save, add to your settings:

```json
"[quizmd]": { "editor.formatOnSave": true }
```

## Neovim

For Neovim 0.10 or later, [`editors/neovim/quizmd.lua`](../editors/neovim/quizmd.lua)
is the whole setup: it gives the two file names the filetype `quizmd`,
borrows Markdown's highlighting, and starts the server. Copy it to
`~/.config/nvim/plugin/quizmd.lua`, or paste it into your `init.lua`.

If `quizmd` is not on your `PATH`, say where it is before the file loads:

```lua
vim.g.quizmd_path = "/full/path/to/quizmd"
```

Everything then goes through Neovim's own LSP commands: `K` for hover,
`vim.lsp.buf.format()` to format, `vim.lsp.buf.code_action()` for the
quick fix, `vim.lsp.buf.definition()` on an `Include:` line,
`vim.lsp.buf.rename()` on a `Key:` line, `vim.diagnostic.open_float()` to
read a problem. The server's highlighting is applied on top of
Markdown's, and from Neovim 0.11 questions fold (`za`).

## Helix

Add the contents of [`editors/helix/languages.toml`](../editors/helix/languages.toml)
to `~/.config/helix/languages.toml`. It defines the `quizmd` language for
the two file names, with Markdown's highlighting and the server. Check it
with:

```bash
hx --health quizmd
```

## Other editors

Tell the editor three things: the files are those named `*.quiz.md` and
`*.question.md`; the server is the command `quizmd lsp`, speaking on
standard input and output; and the root of a project is the directory
with `quizmd.toml`.

For Emacs with Eglot:

```elisp
(define-derived-mode quizmd-mode markdown-mode "quizmd")
(add-to-list 'auto-mode-alist '("\\.\\(quiz\\|question\\)\\.md\\'" . quizmd-mode))
(with-eval-after-load 'eglot
  (add-to-list 'eglot-server-programs '(quizmd-mode . ("quizmd" "lsp"))))
```

Zed adds a language through an extension; there is none for quizmd yet.

## What has been tested

The server is tested in this repository by a scripted editor session, and
the Neovim setup was run against it, highlighting and folding included. The VS Code extension builds and
packages, and its grammar was run through VS Code's own tokeniser, but it
has not been tried in a running VS Code. The Helix and Emacs setups have
not been run. If one does not work, the server itself can be checked from
any editor's LSP log: it names itself `quizmd` and its version when it
starts.
