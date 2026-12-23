//! quizmd: quizzes written as plain text (`name.quiz.md`), checked, and
//! exported as QTI, HTML, Typst, LaTeX or JSON.
//!
//! The stages are separate, each usable on its own:
//!
//! 1. [`v2::load`] reads a quiz in the 2.0 syntax, and what it includes,
//!    into a [`Quiz`]: the quiz as written. It reports every mistake it
//!    finds as a [`Diagnostic`]. ([`parse`] is the frozen 1.x parser, which
//!    gives the same [`Quiz`] and stops at the first error.)
//! 2. [`export`] writes a [`Quiz`] as JSON, an HTML page or a paper exam.
//! 3. [`build`] turns a [`Quiz`] into a [`model::File`], the quiz as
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

mod compile;
pub mod diag;
mod error;
pub mod export;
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

pub use compile::{build, compile, default_title};
pub use error::{Error, Result};
pub use include::{expand, is_question_file, question_path, read_questions, QUESTION_SUFFIX};
pub use diag::{Diagnostic, Severity};
pub use parse::{parse, parse_questions, Answer, Credit, Group, Match, NumericAnswer, Pool, Question, QuestionType, Quiz, Settings};
pub use render::{LinkResolver, MarkdownRenderer, OutcomeLink, Renderer, StaticLinks};
