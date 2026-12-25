//! Exporters that work from the quiz as written rather than from its
//! Canvas form: the neutral JSON model, an HTML page, and paper exams.

mod html;
mod look;
mod neutral;
mod paper;
mod sheet;

pub use self::html::html;
pub use self::look::{css, field_name, template, Format, Options, Style};
pub use self::neutral::{document, Document};
pub use self::paper::{paper, Paper};
use crate::error::{Error, Result};
use crate::parse::Quiz;

/// What an exporter wrote, and what it had to leave out.
#[derive(Debug, Clone, Default)]
pub struct Output {
    pub text: String,
    /// One sentence for each thing the format cannot show.
    pub omitted: Vec<String>,
}

/// The quiz as JSON: the neutral model, which [`schema`] describes. It is
/// unstable in 2.0.
pub fn json(quiz: &Quiz) -> Result<String> {
    let mut s = serde_json::to_string_pretty(&document(quiz)).map_err(|e| Error::new(e.to_string()))?;
    s.push('\n');
    Ok(s)
}

/// The JSON Schema of what [`json`] writes, generated from its types.
pub fn schema() -> String {
    serde_json::to_string_pretty(&schemars::schema_for!(Document)).expect("a schema is plain data")
}
