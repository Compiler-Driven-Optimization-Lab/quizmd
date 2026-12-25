//! quizmd 2.0: reading a quiz file, its includes and its pools.

pub mod fmt;
pub(crate) mod lex;
mod parse;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;

pub use self::parse::{type_name, Options};
use crate::diag::{Diagnostic, Diags, Severity};
use crate::include::QUESTION_SUFFIX;
use crate::model;
use crate::parse::{Question, QuestionType, Quiz, Settings};
use crate::render::{clean_path, dir_of, Renderer};

/// A file read in the 2.0 syntax.
#[derive(Debug, Default)]
pub struct Loaded {
    /// The quiz, with its includes in place. Use it only when
    /// [`Loaded::ok`]: after an error it may be partial.
    pub quiz: Quiz,
    pub diagnostics: Vec<Diagnostic>,
    /// Each `Include:` pattern and the files it resolved to.
    pub included: Vec<(String, Vec<String>)>,
}

impl Loaded {
    pub fn ok(&self) -> bool {
        !self.diagnostics.iter().any(Diagnostic::is_error)
    }

    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().filter(|d| d.is_error())
    }
}

/// Reads a quiz or question file. `name` is the file as diagnostics
/// should call it and `path` its path from the root directory, which
/// `Include:` lines are resolved against; `r` reads the included files.
pub fn load(name: &str, path: &str, src: &str, r: &dyn Renderer, opts: &Options) -> Loaded {
    let mut d = Diags::new(name);
    let mut quiz = parse::parse(src, opts, &mut d);
    let mut out = Loaded { diagnostics: std::mem::take(&mut d.list), ..Default::default() };
    if !opts.question_file {
        expand(&mut quiz, name, path, r, &mut out);
    }
    finalize(&mut quiz, name, opts.question_file, &mut out.diagnostics);
    // In the order of the file, with what its includes report after it.
    out.diagnostics.sort_by(|a, b| (a.file != name, &a.file, a.line).cmp(&(b.file != name, &b.file, b.line)));
    out.quiz = quiz;
    out
}

/// Whether a file, taken alone, is already in the 2.0 syntax: it parses
/// with no error but for the variables it uses, which only its project
/// may know.
pub fn is_v2(src: &str, question_file: bool) -> bool {
    let mut d = Diags::new("");
    parse::parse(src, &Options { question_file, ..Options::default() }, &mut d);
    d.list.iter().all(|x| x.severity != Severity::Error || x.code == "unknown-variable")
}

use crate::render::OUTSIDE;

fn glob_match(pattern: &str, name: &str) -> bool {
    let re = format!("^{}$", regex::escape(pattern).replace(r"\*", ".*"));
    Regex::new(&re).is_ok_and(|re| re.is_match(name))
}

fn expand(quiz: &mut Quiz, name: &str, path: &str, r: &dyn Renderer, out: &mut Loaded) {
    let keep = quiz.keep_comments;
    let mut questions = Vec::with_capacity(quiz.questions.len());
    for q in std::mem::take(&mut quiz.questions) {
        if q.kind != Some(QuestionType::Include) {
            questions.push(q);
            continue;
        }
        if let Err((code, message)) = include(&q, path, keep, r, out, &mut questions) {
            out.diagnostics.push(Diagnostic { code: code.into(), severity: Severity::Error, file: name.into(), line: q.line, message });
        }
    }
    quiz.questions = questions;
}

type IncludeError = (&'static str, String);

/// The files an `Include:` line names, by their paths from the root.
fn include_files(q: &Question, path: &str, r: &dyn Renderer, out: &mut Loaded) -> Result<Vec<String>, IncludeError> {
    let joined = match q.path.strip_prefix('/') {
        Some(p) => clean_path(p),
        None => clean_path(&format!("{}/{}", dir_of(path), q.path)),
    };
    if joined == "." || joined == ".." || joined.starts_with("../") || joined.starts_with('/') {
        return Err(("path-outside-root", format!("Include: {} leads outside the root directory", q.path)));
    }
    if !joined.ends_with(QUESTION_SUFFIX) {
        return Err(("include-not-question-file", format!("Include: {}: a question file is named like name{QUESTION_SUFFIX}", q.path)));
    }
    let (dir, base) = joined.rsplit_once('/').unwrap_or((".", &joined));
    if !base.contains('*') {
        return Ok(vec![joined.clone()]);
    }
    if dir.contains('*') {
        return Err(("include-not-found", format!("Include: {}: a * stands for part of a file name, not of a directory", q.path)));
    }
    if !q.fragment.is_empty() {
        return Err(("include-key-not-found", format!("Include: {}: #{} picks one question of one file, not of a pattern", q.path, q.fragment)));
    }
    let mut names: Vec<String> = r.list_dir(dir).map_err(|e| (if e.message.contains(OUTSIDE) { "path-outside-root" } else { "include-not-found" }, format!("Include: {}: {}", q.path, e.message)))?;
    names.retain(|n| glob_match(base, n));
    names.sort();
    let files: Vec<String> = names.iter().map(|n| if dir == "." { n.clone() } else { format!("{dir}/{n}") }).collect();
    if files.is_empty() {
        return Err(("include-empty-glob", format!("Include: {} matches no file", q.path)));
    }
    out.included.push((q.path.clone(), files.clone()));
    Ok(files)
}

/// Reads the questions an `Include:` line stands for into `questions`.
fn include(q: &Question, path: &str, keep_html_comments: bool, r: &dyn Renderer, out: &mut Loaded, questions: &mut Vec<Question>) -> Result<(), IncludeError> {
    for file in include_files(q, path, r, out)? {
        let outside = |e: &crate::Error| if e.message.contains(OUTSIDE) { "path-outside-root" } else { "include-not-found" };
        let data = r.read_file(&file).map_err(|e| (outside(&e), format!("Include: {}: {}", q.path, e.message)))?;
        let text = String::from_utf8(data).map_err(|_| ("include-not-utf8", format!("Include: {}: {file} is not UTF-8", q.path)))?;
        let mut d = Diags::new(&file);
        let sub = parse::parse(&text, &Options { question_file: true, keep_html_comments, ..Default::default() }, &mut d);
        let failed = d.errors() > 0;
        let mut found = false;
        for mut question in sub.questions {
            if !q.fragment.is_empty() && question.key != q.fragment {
                continue;
            }
            found = true;
            if !question.id.is_empty() {
                d.err(question.line, "canvas-id-in-question-file", "Canvas id: names an item of one quiz, so it belongs in the quiz, not in a question file");
            }
            question.file = file.clone();
            question.pool = q.pool;
            questions.push(question);
        }
        out.diagnostics.append(&mut d.list);
        if !found && !failed {
            return Err(if q.fragment.is_empty() {
                ("include-not-found", format!("Include: {}: {file} has no questions", q.path))
            } else {
                ("include-key-not-found", format!("Include: {}: {file} has no question with Key: {}", q.path, q.fragment))
            });
        }
    }
    Ok(())
}

static EMPTY_ALT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!\[\s*\]\(").unwrap());

/// The checks and defaults that need the whole quiz.
fn finalize(quiz: &mut Quiz, name: &str, question_file: bool, out: &mut Vec<Diagnostic>) {
    let mut emit = |q: &Question, line: usize, severity: Severity, code: &str, message: String| {
        let file = if q.file.is_empty() { name.to_string() } else { q.file.clone() };
        out.push(Diagnostic { code: code.into(), severity, file, line, message });
    };
    // One unit of credit for the quiz: the front matter's, or the first line's.
    let mut unit: Option<(bool, String)> = quiz.credit_percent.map(|p| (p, "the front matter's credit:".to_string()));
    let mut keys: BTreeMap<String, String> = BTreeMap::new();
    let unit_name = |percent: bool| if percent { "percent" } else { "points" };
    for q in &mut quiz.questions {
        if q.kind == Some(QuestionType::Stimulus) {
            q.points = 0.0;
        } else if let Some(p) = q.pool {
            q.points = quiz.pools[p].points_each;
        } else if !q.points_given {
            q.points = quiz.default_points;
        }
        let mut tags = quiz.tags.clone();
        for t in std::mem::take(&mut q.tags) {
            if !tags.contains(&t) {
                tags.push(t);
            }
        }
        q.tags = tags;
        let place = |line: usize| if q.file.is_empty() { format!("line {line}") } else { format!("{}:{line}", q.file) };
        for c in q.credits.clone() {
            match &unit {
                None => unit = Some((c.percent, format!("the first Credit: line, {}", place(c.line)))),
                Some((percent, from)) if *percent != c.percent => {
                    emit(
                        q,
                        c.line,
                        Severity::Error,
                        "credit-unit",
                        format!("this quiz gives credit in {} ({from}), but this line gives it in {}; use one unit in a quiz", unit_name(*percent), unit_name(c.percent)),
                    );
                    continue;
                }
                _ => {}
            }
            let worth = if c.percent { c.value / 100.0 * q.points } else { c.value };
            if worth > q.points + 1e-9 {
                emit(q, c.line, Severity::Error, "credit-range", format!("a choice cannot be worth more than its question's {} points", crate::gofmt::float(q.points)));
                continue;
            }
            let letter = ((b'a' + c.choice as u8) as char).to_string();
            q.settings.get_or_insert_with(Settings::default).answer_points.insert(letter, worth);
        }
        if !q.key.is_empty() {
            if let Some(first) = keys.get(&q.key) {
                emit(q, q.line, Severity::Error, "duplicate-key", format!("Key: {} is already the key of the question at {first}", q.key));
            } else {
                keys.insert(q.key.clone(), place(q.line));
            }
        }
        if EMPTY_ALT_RE.is_match(&q.text) {
            emit(q, q.line, Severity::Warning, "image-alt", "an image has no alternative text; describe it between the [ ]".into());
        }
    }
    let failed = out.iter().any(Diagnostic::is_error);
    let mut push = |line: usize, severity: Severity, code: &str, message: String| {
        out.push(Diagnostic { code: code.into(), severity, file: name.to_string(), line, message });
    };
    for (i, p) in quiz.pools.iter().enumerate() {
        let members = quiz.questions.iter().filter(|q| q.pool == Some(i)).count();
        if members == 0 {
            push(p.line, Severity::Error, "pool-pick", format!("pool {:?} has no questions", p.title));
        } else if p.pick > members {
            push(p.line, Severity::Error, "pool-pick", format!("pool {:?} picks {} questions but holds {members}", p.title, p.pick));
        }
    }
    let questions = quiz.questions.iter().filter(|q| q.kind != Some(QuestionType::Stimulus)).count();
    if questions == 0 && !failed {
        push(1, Severity::Error, "no-questions", if question_file { "the file has no questions".into() } else { "the quiz has no questions".into() });
    }
    let declared = quiz.front.as_ref().and_then(|f| f.get("points_possible")).map(model::num64);
    if let Some(declared) = declared {
        let total = total_points(quiz);
        if (declared - total).abs() > 1e-9 {
            push(
                1,
                Severity::Warning,
                "points-mismatch",
                format!("canvas.points_possible is {}, but the questions add up to {}", crate::gofmt::float(declared), crate::gofmt::float(total)),
            );
        }
    }
}

/// What a student can score: every question outside a pool, and each
/// pool's picks.
pub fn total_points(quiz: &Quiz) -> f64 {
    let own: f64 = quiz.questions.iter().filter(|q| q.pool.is_none()).map(|q| q.points).sum();
    own + quiz.pools.iter().map(|p| p.pick as f64 * p.points_each).sum::<f64>()
}

/// One line for each item of a quiz: its position, type and points, and
/// its pool if it has one; then the total. The conformance examples are
/// written against this.
pub fn summary(quiz: &Quiz) -> String {
    let mut out = format!("title {}\n", quiz.title);
    for (i, p) in quiz.pools.iter().enumerate() {
        let members = quiz.questions.iter().filter(|q| q.pool == Some(i)).count();
        out.push_str(&format!("pool {} pick {} of {members} at {}\n", i + 1, p.pick, crate::gofmt::float(p.points_each)));
    }
    for (i, q) in quiz.questions.iter().enumerate() {
        let kind = q.kind.map(type_name).unwrap_or("none");
        let pool = q.pool.map(|p| format!(" pool {}", p + 1)).unwrap_or_default();
        if q.kind == Some(QuestionType::Stimulus) {
            out.push_str(&format!("{} {kind}\n", i + 1));
        } else {
            out.push_str(&format!("{} {kind} {}{pool}\n", i + 1, crate::gofmt::float(q.points)));
        }
    }
    out.push_str(&format!("total {}\n", crate::gofmt::float(total_points(quiz))));
    out
}

/// The words of the format, for a tool that completes or explains them.
pub struct Vocabulary {
    /// Each keyword as written, without its colon, and whether text follows it.
    pub keywords: Vec<(&'static str, bool)>,
    /// The keys of front matter, and those under `canvas`.
    pub front_matter: &'static [&'static str],
    pub canvas: &'static [&'static str],
    /// The modes of a blank: `[[mode: ...]]`.
    pub blank_modes: &'static [&'static str],
}

pub fn vocabulary() -> Vocabulary {
    Vocabulary {
        keywords: lex::KEYWORDS.iter().map(|k| (k.1, k.2 != lex::Mode::None)).collect(),
        front_matter: parse::FRONT_KEYS,
        canvas: parse::CANVAS_KEYS,
        blank_modes: crate::inline::BLANK_MODES,
    }
}
