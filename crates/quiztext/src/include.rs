//! `Include:` lines, which bring in the questions of question files.

use crate::error::{Error, Result};
use crate::parse::{parse_questions, Quiz, QuestionType};
use crate::render::clean_path;

/// The suffix of question files: text quizzes holding only questions,
/// which quizzes include with `Include:` lines, so that one question can
/// be in several quizzes.
pub const QUESTION_SUFFIX: &str = ".question.md";

/// Replaces each `Include:` line's question with the questions of the file
/// it names, read by `read` with its path from the repository root.
pub fn expand(q: &mut Quiz, read: &dyn Fn(&str) -> Result<Vec<u8>>) -> Result<()> {
    let mut out = Vec::with_capacity(q.questions.len());
    for question in std::mem::take(&mut q.questions) {
        if question.kind != Some(QuestionType::Include) {
            out.push(question);
            continue;
        }
        let included = read_questions(&question.path, read).map_err(|e| Error::at(question.line, e.to_string()))?;
        out.extend(included.questions);
    }
    q.questions = out;
    Ok(())
}

/// Reads and parses a question file. The result's title is the file's path
/// from the repository root, as is each question's `file`.
pub fn read_questions(path: &str, read: &dyn Fn(&str) -> Result<Vec<u8>>) -> Result<Quiz> {
    let p = question_path(path)?;
    let data = read(&p)?;
    let src = String::from_utf8_lossy(&data);
    let mut q = parse_questions(&src).map_err(|e| e.in_file(&p))?;
    let fail = |msg: String| Err(Error::new(msg).in_file(&p));
    if !q.title.is_empty() || !q.description.is_empty() || !q.options.is_empty() {
        return fail("a question file holds questions only; quiz settings belong in the quizzes that include it".into());
    }
    if q.questions.is_empty() {
        return fail("no questions".into());
    }
    for question in &mut q.questions {
        if question.kind == Some(QuestionType::Include) {
            return fail(format!("line {}: question files cannot include others", question.line));
        }
        if !question.id.is_empty() {
            return fail(format!("line {}: Id: names an item of one quiz, so it belongs in the quiz, not a question file", question.line));
        }
        question.file = p.clone();
    }
    q.title = p;
    Ok(q)
}

/// Cleans an `Include:` path, which is from the repository root with or
/// without a leading slash.
pub fn question_path(p: &str) -> Result<String> {
    let trimmed = p.trim();
    let clean = clean_path(trimmed.strip_prefix('/').unwrap_or(trimmed));
    if p.is_empty() || clean == "." || clean == ".." || clean.starts_with("../") {
        return Err(Error::new(format!("include {p:?}: expected a path from the repository root")));
    }
    let base = clean.rsplit('/').next().unwrap_or(&clean);
    if !clean.ends_with(QUESTION_SUFFIX) || base == QUESTION_SUFFIX {
        return Err(Error::new(format!("include {p}: question files are named like name{QUESTION_SUFFIX}")));
    }
    Ok(clean)
}

/// Whether `name` is a question file's name.
pub fn is_question_file(name: &str) -> bool {
    name.ends_with(QUESTION_SUFFIX) && name != QUESTION_SUFFIX
}
