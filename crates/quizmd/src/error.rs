//! The error type shared by the parser, the compiler and the exporters.

use std::fmt;

/// An error in a quiz: what is wrong and, when known, where.
///
/// It prints as Go's reference implementation prints its errors:
/// `bank/a.question.md: line 3: message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The question file the error is in; `None` for the quiz itself.
    pub file: Option<String>,
    /// The 1-based line of the question or line at fault.
    pub line: Option<usize>,
    pub message: String,
    /// The diagnostic code of the error, `""` when it has none of its own.
    pub code: &'static str,
}

impl Error {
    pub fn new(message: impl Into<String>) -> Self {
        Error { file: None, line: None, message: message.into(), code: "" }
    }

    pub fn at(line: usize, message: impl Into<String>) -> Self {
        Error { file: None, line: Some(line), message: message.into(), code: "" }
    }

    /// Sets the diagnostic code unless the error already has one.
    pub fn coded(mut self, code: &'static str) -> Self {
        if self.code.is_empty() {
            self.code = code;
        }
        self
    }

    /// Sets the line unless the error already has one.
    pub fn on_line(mut self, line: usize) -> Self {
        if self.line.is_none() {
            self.line = Some(line);
        }
        self
    }

    /// Sets the file unless the error already has one.
    pub fn in_file(mut self, file: &str) -> Self {
        if self.file.is_none() {
            self.file = Some(file.to_string());
        }
        self
    }

    /// Prefixes the message, as Go's `fmt.Errorf("prefix: %w", err)`.
    pub fn context(mut self, prefix: &str) -> Self {
        self.message = format!("{prefix}: {}", self.message);
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{file}: ")?;
        }
        if let Some(line) = self.line {
            write!(f, "line {line}: ")?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
