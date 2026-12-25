# Installing quizmd

quizmd is one program, `quizmd`, with no files of its own to install
beside it. Pick whichever of these suits you.

## A prebuilt program, with cargo-binstall

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) downloads
the program for your system from this project's releases and puts it where
Cargo puts programs (`~/.cargo/bin`).

```bash
cargo binstall --git https://github.com/Compiler-Driven-Optimization-Lab/quizmd quizmd-cli
```

The package is named `quizmd-cli`; the program it installs is `quizmd`.
There are builds for Linux (x86-64 and ARM, static), macOS (Apple silicon
and Intel) and Windows (x86-64). On any other system cargo-binstall
compiles from source instead, which needs a Rust toolchain.

## A prebuilt program, by hand

Each release on the [releases page](https://github.com/Compiler-Driven-Optimization-Lab/quizmd/releases) has one archive per
system, named `quizmd-VERSION-TARGET.tar.gz` (`.zip` for Windows), and a
`SHA256SUMS` file. Each archive holds one directory with the program, the
README and the specification.

```bash
sha256sum --check --ignore-missing SHA256SUMS
```

```bash
tar xzf quizmd-2.1.0-x86_64-unknown-linux-musl.tar.gz
```

Then move `quizmd` to a directory on your `PATH`.

## From source, with Cargo

With a Rust toolchain ([rustup.rs](https://rustup.rs)):

```bash
cargo install --locked --git https://github.com/Compiler-Driven-Optimization-Lab/quizmd quizmd-cli
```

Or from a checkout:

```bash
cargo install --locked --path crates/quizmd-cli
```

`--locked` builds with the dependency versions the release was tested
with.

## With Nix

The repository is a flake whose default package is the program.

```bash
nix run github:Compiler-Driven-Optimization-Lab/quizmd -- --help
```

```bash
nix profile install github:Compiler-Driven-Optimization-Lab/quizmd
```

## Check the installation

```bash
quizmd --version
```

## To turn the paper formats into PDFs

`quizmd export --to typst` and `--to latex` write source, not PDFs. You
need one of:

- **Typst**, and its `mitex` package if a quiz has math. Typst fetches the
  package the first time it is used.

  ```bash
  typst compile quiz.typ
  ```

- **LaTeX** (pdfLaTeX) with `amsmath`, `amssymb`, `graphicx`, `ulem`,
  `hyperref` and `geometry`, which every usual distribution has.

  ```bash
  pdflatex quiz.tex
  ```

In a checkout, `nix develop` gives a shell with both, with `mitex`
included, so that nothing is fetched while compiling.

## Updating and removing

Run the same install command again to update. To remove:

```bash
cargo uninstall quizmd-cli
```
