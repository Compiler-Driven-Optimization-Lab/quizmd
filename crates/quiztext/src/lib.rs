//! Text quizzes: a plain-text quiz format in the style of
//! [text2qti](https://github.com/gpoore/text2qti), compiled to a structured
//! quiz and exported as QTI.
//!
//! The pipeline has three stages, each usable on its own:
//!
//! 1. [`parse`] reads a `name.quiz.md` into a [`Quiz`]: the line grammar.
//! 2. [`build`] (or [`compile`], which also parses) turns it into a
//!    [`model::File`], the quiz as Canvas's New Quizzes describes it, using
//!    a [`Renderer`] for Markdown and links.
//! 3. [`qti::export`] writes a [`model::File`] as a QTI 1.2 package (the
//!    form Canvas imports as a New Quiz) or an IMS QTI 2.1 package.
//!
//! ```
//! use quiztext::{compile, qti, MarkdownRenderer};
//!
//! let src = "Quiz title: Caches\n\n1.  Which level is closest to the core?\n*a) L1\nb)  DRAM\n";
//! let quiz = compile(src, &MarkdownRenderer::new(".")).unwrap();
//! let package = qti::export(&quiz, qti::Version::V1_2, &qti::Options::default()).unwrap();
//! assert!(package.files.contains_key("imsmanifest.xml"));
//! assert!(package.diagnostics.is_empty());
//! ```
//!
//! The format is text2qti's with extensions: YAML front matter, fill in
//! multiple blanks (`[[answer]]`), formula questions (`Formula:`, `Var:`,
//! `Answers:`), precise numerical answers, upload file types, matching,
//! categorization and ordering questions, per-question settings in a `---`
//! block, `Include:` of question files, `Id:` lines, verbatim
//! ```` ```item ```` blocks, and HTML comments beside text2qti's `%` and
//! `COMMENT` ones. `docs/format.md` in the repository describes it.

mod compile;
mod error;
pub mod formula;
mod gofmt;
mod html;
mod include;
mod inline;
pub mod model;
mod parse;
pub mod qti;
mod render;

pub use compile::{build, compile, default_title};
pub use error::{Error, Result};
pub use include::{expand, is_question_file, question_path, read_questions, QUESTION_SUFFIX};
pub use parse::{parse, parse_questions, Answer, Group, Match, NumericAnswer, Question, QuestionType, Quiz, Settings};
pub use render::{LinkResolver, MarkdownRenderer, OutcomeLink, Renderer, StaticLinks};
