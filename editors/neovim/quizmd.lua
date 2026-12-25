-- quizmd for Neovim (0.10 or later). Put this file on your runtime path as
-- plugin/quizmd.lua, or paste it into your init.lua.
--
-- *.quiz.md and *.question.md become the filetype "quizmd", which borrows
-- Markdown's highlighting and starts `quizmd lsp` for diagnostics,
-- formatting (vim.lsp.buf.format), completion, hover (K), the outline and
-- the quick fix (vim.lsp.buf.code_action).

vim.filetype.add({
  pattern = {
    [".*%.quiz%.md"] = "quizmd",
    [".*%.question%.md"] = "quizmd",
  },
})

-- Markdown's highlighting, by tree-sitter where it is installed.
pcall(vim.treesitter.language.register, "markdown", "quizmd")

vim.api.nvim_create_autocmd("FileType", {
  pattern = "quizmd",
  callback = function(args)
    vim.bo[args.buf].syntax = "markdown"
    vim.bo[args.buf].commentstring = "<!-- %s -->"
    pcall(vim.treesitter.start, args.buf, "markdown")
    vim.lsp.start({
      name = "quizmd",
      cmd = { vim.g.quizmd_path or "quizmd", "lsp" },
      -- The project, where there is one; the file's own directory otherwise.
      root_dir = vim.fs.root(args.buf, { "quizmd.toml" }) or vim.fs.dirname(vim.api.nvim_buf_get_name(args.buf)),
    })
  end,
})
