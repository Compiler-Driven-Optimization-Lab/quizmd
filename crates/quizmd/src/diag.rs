//! Diagnostics: what the 2.0 parser reports, each with a stable code.

use std::fmt;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

/// One problem in a source file. `code` is one of the names the
/// specification gives (`choice-marker`, `unknown-keyword`, ...).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub file: String,
    /// 1-based; 0 when the problem has no line.
    pub line: usize,
    pub message: String,
}

impl Diagnostic {
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = if self.is_error() { "error" } else { "warning" };
        if !self.file.is_empty() {
            write!(f, "{}:", self.file)?;
        }
        if self.line > 0 {
            write!(f, "{}:", self.line)?;
        }
        write!(f, " {kind}[{}]: {}", self.code, self.message)
    }
}

/// The diagnostics of one file, as they are found.
#[derive(Debug, Default)]
pub(crate) struct Diags {
    pub file: String,
    pub list: Vec<Diagnostic>,
}

impl Diags {
    pub fn new(file: &str) -> Self {
        Diags { file: file.to_string(), list: Vec::new() }
    }

    pub fn err(&mut self, line: usize, code: &str, message: impl Into<String>) {
        self.push(line, code, Severity::Error, message.into());
    }

    pub fn warn(&mut self, line: usize, code: &str, message: impl Into<String>) {
        self.push(line, code, Severity::Warning, message.into());
    }

    fn push(&mut self, line: usize, code: &str, severity: Severity, message: String) {
        self.list.push(Diagnostic { code: code.to_string(), severity, file: self.file.clone(), line, message });
    }

    pub fn errors(&self) -> usize {
        self.list.iter().filter(|d| d.is_error()).count()
    }
}

/// The edit distance between two short strings.
pub(crate) fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { prev } else { prev + 1 };
            prev = row[j];
            row[j] = cost.min(row[j] + 1).min(row[j - 1] + 1);
        }
    }
    row[b.len()]
}

/// The candidate nearest `word`, if one is near enough to be a typo of it.
pub(crate) fn nearest<'a>(word: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let w = word.to_lowercase();
    candidates
        .into_iter()
        .map(|c| (distance(&w, &c.to_lowercase()), c))
        .filter(|(d, c)| *d <= (c.len() / 3).max(1))
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}
