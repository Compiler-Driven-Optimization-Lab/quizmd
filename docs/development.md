# Developing quizmd

## Layout

| Path | Holds |
|---|---|
| `crates/quizmd` | the library: the parser, the checker, the exporters |
| `crates/quizmd-cli` | the `quizmd` command |
| `crates/quizmd/src/export/templates/` | the built-in HTML, CSS, Typst and LaTeX templates |
| `docs/spec/quizmd-2.0.md` | the specification, which the code follows |
| `tests/conformance/` | the specification's examples, each with what it must give |
| `tests/fixtures/` | quizzes in the 1.x syntax |
| `examples/` | a small course |
| `editors/` | the VS Code extension, and the Neovim and Helix setups |
| `agents/` | the skill for AI agents, which `quizmd skill` prints: keep it and `crates/quizmd-cli/src/skill.md` the same (a test says when they differ) |
| `scripts/` | the checks that need tools beyond Cargo |

Inside the library a quiz goes through separate stages. `v2::load` reads a
file and what it includes into a `Quiz`, the quiz as written, and reports
every mistake as a `Diagnostic`. `export::{json, html, paper}` write from
that. `build_all` compiles it into a `model::File`, the quiz as Canvas's
New Quizzes API describes it, again reporting every mistake; `qti::export`
and `qti::canvas_yaml` write from that. The 1.x syntax has its own frozen
parser, which gives the same `Quiz`.

## Build and test

```bash
cargo build
```

```bash
cargo test --workspace
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

The code is not formatted with rustfmt, and CI does not ask for it.

Three checks need more than Cargo:

```bash
nix develop path:. -c scripts/compile-papers.sh
```

exports every example to Typst and LaTeX, with and without `--solutions`
and in every style, compiles each one, and leaves the PDFs in
`target/papers/`. The flake is named as `path:.` because the repository
uses SHA-256 object names, which Nix cannot read as a Git repository; Nix
then copies the whole directory, so a large `target/` makes it slow. The
flake's shell has Typst with `mitex` and a LaTeX
with what the exports use.

```bash
scripts/compare-with-go.sh /path/to/canvas-sync
```

compares what quizmd writes for each 1.x fixture with what the Go tool it
replaces writes, byte for byte. [differences.md](differences.md) lists the
places where they differ on purpose.

```bash
cargo deny check advisories licenses
```

checks the dependencies against the RustSec database and the licences
`deny.toml` allows.

## The conformance examples

`tests/conformance/valid/` and `invalid/` hold the examples of the
specification. Beside each is a `.expect` file: for a valid file, what it
parses to; for an invalid one, the line, severity and code of each
diagnostic it must give. A change to the format is a change to the
specification, an example, and the code, in one commit.

After a deliberate change, rewrite the expectations and read the diff:

```bash
QUIZMD_BLESS=1 cargo test -p quizmd --test conformance
```

## The schema

`docs/spec/quiz.schema.json` is what `quizmd schema` prints. A test fails
when they differ, and another validates the JSON of every example against
it. After changing the neutral model:

```bash
cargo run -q -p quizmd-cli -- schema > docs/spec/quiz.schema.json
```

## Continuous integration

`.github/workflows/ci.yml` runs on every push to `main` and `develop` and
on every pull request:

| Job | Checks |
|---|---|
| Test | `cargo test` on Linux and macOS |
| Clippy and docs | Clippy and the library's documentation, warnings as errors |
| Examples and the command | checks and formats the examples, exports one to every format and style, compares the schema |
| cargo install | installs the command with `cargo install` on Linux, macOS and Windows and runs it; packages the library as a crate |
| Advisories and licences | `cargo deny` |
| Build the VS Code extension | bundles and packages `editors/vscode`; the `.vsix` is kept as an artifact |
| Compile the Typst and LaTeX exports | `scripts/compile-papers.sh`; the PDFs are kept as an artifact |

Dependabot proposes updates of the crates and of the actions weekly.

## Releasing

A release is a tag named `quizmd-` and the version in `Cargo.toml`, in
full: `quizmd-2.0.0`, `quizmd-2.1.0-rc.1`. Nothing shorter is accepted.

1. Set `version` under `[workspace.package]` in `Cargo.toml`, and the
   version of the `quizmd` dependency in `crates/quizmd-cli/Cargo.toml`.
   Run `cargo build` so that `Cargo.lock` follows.
2. Add the version to `CHANGELOG.md`. If an export writes different bytes
   for the same quiz than the last version did, say so there.
3. Commit, tag, and push the tag:

   ```bash
   git tag quizmd-2.2.0
   ```

   ```bash
   git push origin quizmd-2.2.0
   ```

If pushing the tag starts no run, start it by hand on the tag:

```bash
gh workflow run Release --ref quizmd-2.2.0
```

`.github/workflows/release.yml` then:

1. refuses the tag unless it is the version in `Cargo.toml`, and unless
   `repository` in `Cargo.toml` is the repository it runs in;
2. runs the tests;
3. builds the command for Linux (x86-64 and ARM, static), macOS (both)
   and Windows;
4. publishes a GitHub release with the archives, `SHA256SUMS` and the
   schema; a version with a hyphen is marked a pre-release;
5. installs that release with `cargo binstall` on Linux (both), macOS and
   Windows, download only, and runs it. This is the test that the archive
   names and layout still match `[package.metadata.binstall]` in
   `crates/quizmd-cli/Cargo.toml`: change the two together.

### crates.io

To publish the two crates as well, set the repository variable
`PUBLISH_TO_CRATES_IO` to `true` and add a `CARGO_REGISTRY_TOKEN` secret.
The release workflow then publishes `quizmd`, then `quizmd-cli`. After
that, `cargo install quizmd-cli` and `cargo binstall quizmd-cli` work
without a clone, which is the only way they work for a repository with
SHA-256 object names.

## Stability

What 2.x promises to keep is the format, the command and the diagnostic
codes. Adding an error for something a released version accepts is a
breaking change; adding a warning is not. The Rust API and the JSON model
are not yet promised.
