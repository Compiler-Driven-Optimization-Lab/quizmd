//! quizmd: quizzes written as plain text (`name.quiz.md`), checked, and
//! exported as QTI, HTML, Typst, LaTeX or JSON.
//!
//! The stages are separate, each usable on its own:
//!
//! 1. [`v2::load`] reads a quiz in the 2.0 syntax, and what it includes,
//!    into a [`Quiz`]: the quiz as written. It reports every mistake it
//!    finds as a [`Diagnostic`]. (The 1.x syntax has its own
//!    parser, hidden here, which gives the same [`Quiz`] and stops at the
//!    first error.)
//! 2. [`export`] writes a [`Quiz`] as JSON, an HTML page or a paper exam,
//!    the last two in a built-in style or a template of your own.
//! 3. [`build_all`] turns a [`Quiz`] into a [`model::File`], the quiz as
//!    Canvas's New Quizzes describes it, using a [`Renderer`] for Markdown
//!    and links.
//! 4. [`qti::export`] writes a [`model::File`] as a QTI 1.2 package (the
//!    form Canvas imports as a New Quiz) or an IMS QTI 2.1 package.
//!
//! ```
//! use quizmd::v2::{self, Options};
//! use quizmd::{qti, MarkdownRenderer};
//!
//! let src = "---\ntitle: Caches\n---\n\n1.  Which level is closest to the core?\n*a) L1\nb)  DRAM\n";
//! let renderer = MarkdownRenderer::new(".");
//! let loaded = v2::load("caches.quiz.md", "caches.quiz.md", src, &renderer, &Options::default());
//! assert!(loaded.ok(), "{:?}", loaded.diagnostics);
//! let quiz = quizmd::build(loaded.quiz, &renderer).unwrap();
//! let package = qti::export(&quiz, qti::Version::V1_2, &qti::Options::default()).unwrap();
//! assert!(package.files.contains_key("imsmanifest.xml"));
//! assert!(package.diagnostics.is_empty());
//! ```
//!
//! `docs/spec/quizmd-2.0.md` in the repository is the format, and
//! `docs/syntax-1.md` the syntax before it.
//!
//! # Stability
//!
//! What quizmd 2.x promises to keep is the format (the specification),
//! the `quizmd` command and the diagnostic codes. This library is how the
//! command is built, and it is **not** stable within 2.x: a minor release
//! may change any item here. Pin an exact version if you build on it.

mod compile;
pub mod diag;
mod error;
pub mod export;
#[doc(hidden)]
pub mod formula;
mod gofmt;
mod html;
mod include;
pub mod migrate;
mod inline;
pub mod model;
mod parse;
pub mod project;
pub mod qti;
mod render;
pub mod v2;

pub use compile::{build, build_all};
// The 1.x syntax, frozen: what `--syntax 1` and `quizmd migrate` read.
#[doc(hidden)]
pub use compile::{compile, default_title};
pub use error::{Error, Result};
pub use include::{is_question_file, QUESTION_SUFFIX};
#[doc(hidden)]
pub use include::{expand, question_path, read_questions};
pub use diag::{Diagnostic, Severity};
#[doc(hidden)]
pub use parse::{parse, parse_questions};
pub use parse::{Answer, Credit, Group, Match, NumericAnswer, Pool, Question, QuestionType, Quiz, Settings};
pub use render::{LinkResolver, MarkdownRenderer, OutcomeLink, Renderer, StaticLinks};
