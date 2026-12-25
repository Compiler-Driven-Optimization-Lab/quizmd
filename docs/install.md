# Installing quizmd

quizmd is one program, `quizmd`, with no files of its own to install
beside it. Pick whichever of these suits you.

## A prebuilt program

Each release on the [releases page](https://github.com/Compiler-Driven-Optimization-Lab/quizmd/releases) has one archive per
system, named `quizmd-VERSION-TARGET.tar.gz` (`.zip` for Windows), and a
`SHA256SUMS` file. There are builds for Linux (x86-64 and ARM, static),
macOS (Apple silicon and Intel) and Windows (x86-64). Each archive holds
one directory with the program, the README, the licence and the
specification.

```bash
sha256sum --check --ignore-missing SHA256SUMS
```

```bash
tar xzf quizmd-2.2.0-x86_64-unknown-linux-musl.tar.gz
```

Then move `quizmd` to a directory on your `PATH`.

## From a clone

The rest start from a clone of the repository:

```bash
git clone https://github.com/Compiler-Driven-Optimization-Lab/quizmd.git
```

The repository uses SHA-256 object names, which Git reads from version
2.29 on. Cargo and Nix do not yet read such a repository over the
network, so `cargo install --git`, `cargo binstall --git` and Nix's
`github:` references do not work with it; the commands below, run inside
the clone, do.

### With cargo-binstall

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) downloads
the program for your system from the releases and puts it where Cargo
puts programs (`~/.cargo/bin`). It installs the release whose version the
clone has; on a system with no build it compiles instead.

```bash
cargo binstall --manifest-path crates/quizmd-cli quizmd-cli
```

### With Cargo

With a Rust toolchain ([rustup.rs](https://rustup.rs)):

```bash
cargo install --locked --path crates/quizmd-cli
```

`--locked` builds with the dependency versions the release was tested
with. The package is named `quizmd-cli`; the program is `quizmd`.

### With Nix

The repository is a flake whose default package is the program. Name it
as a path, which Nix copies as it is, so do this in a fresh clone rather
than one with a build directory:

```bash
nix profile install path:.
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

In a clone, `nix develop path:.` gives a shell with both, with `mitex`
included, so that nothing is fetched while compiling.

## Updating and removing

Run the same install command again to update. To remove:

```bash
cargo uninstall quizmd-cli
```
