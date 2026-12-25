//! How the HTML page and the paper exams look: the built-in styles, the
//! templates behind them, and the template of one's own that replaces one.

use std::collections::BTreeMap;

use regex::Regex;

use crate::error::{Error, Result};

/// A built-in look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// A page to read: the default.
    #[default]
    Plain,
    /// A paper to sit: the course above the title, a line for a name,
    /// each question's points at the right.
    Exam,
    /// As much on a page as reads well.
    Compact,
}

impl Style {
    pub const NAMES: &'static [&'static str] = &["plain", "exam", "compact"];

    pub fn parse(name: &str) -> Option<Style> {
        match name {
            "plain" => Some(Style::Plain),
            "exam" => Some(Style::Exam),
            "compact" => Some(Style::Compact),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Style::Plain => "plain",
            Style::Exam => "exam",
            Style::Compact => "compact",
        }
    }
}

/// A format that has a template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Html,
    Typst,
    Latex,
}

/// What the HTML page and the paper exams are written with.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Also show the answers, feedback and solutions.
    pub solutions: bool,
    /// Shuffle what the quiz says is shuffled, the same way for the same
    /// number. Unset, everything stands in the order written.
    pub seed: Option<u64>,
    pub style: Style,
    /// The text of a template that replaces the style's own.
    pub template: Option<String>,
    /// HTML: a stylesheet added after the style's own.
    pub css: Option<String>,
    /// What the heading shows, by name: `course`, `term`, `date`,
    /// `instructor`, `version`, and any other a template asks for.
    pub fields: BTreeMap<String, String>,
    /// The quiz's own directory, from the root. With it, the path of an
    /// image in a question included from another directory is written as
    /// the way there from the quiz, which is where the export is read from.
    pub dir: Option<String>,
}

/// The path of an image as the export names it: `url` is written in a file
/// of `dir` (the quiz's own when unset), or from the root when it starts
/// with `/`; the result is from the quiz's directory.
pub(crate) fn image_path(opts: &Options, dir: Option<&str>, url: &str) -> String {
    let Some(home) = opts.dir.as_deref() else { return url.to_string() };
    let (base, rest) = match url.strip_prefix('/') {
        Some(rest) => ("", rest),
        None => (dir.unwrap_or(home), url),
    };
    let parts = |p: &str| p.split('/').filter(|s| !s.is_empty() && *s != ".").map(str::to_string).collect::<Vec<_>>();
    let (from, to) = (parts(home), parts(base));
    let same = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut out: Vec<String> = vec!["..".to_string(); from.len() - same];
    out.extend(to[same..].iter().cloned());
    out.push(rest.to_string());
    out.join("/")
}

impl Options {
    /// The fields, with the seed as the version when none is given.
    pub(crate) fn all_fields(&self) -> BTreeMap<String, String> {
        let mut fields = self.fields.clone();
        if let Some(seed) = self.seed {
            fields.entry("version".to_string()).or_insert_with(|| seed.to_string());
        }
        fields.retain(|_, v| !v.is_empty());
        fields
    }
}

/// Whether a field's name can be used in every format.
pub fn field_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '-') && !name.starts_with('-')
}

const PAGE: &str = include_str!("templates/page.html");
const BASE_CSS: &str = include_str!("templates/base.css");
const TYPST: &str = include_str!("templates/quiz.typ");
const LATEX: &str = include_str!("templates/quiz.tex");

/// The stylesheet of a style.
pub fn css(style: Style) -> String {
    let own = match style {
        Style::Plain => include_str!("templates/plain.css"),
        Style::Exam => include_str!("templates/exam.css"),
        Style::Compact => include_str!("templates/compact.css"),
    };
    format!("{BASE_CSS}{own}")
}

/// The built-in template of a format in a style: what `--template`
/// replaces, and the place to start one of your own from.
pub fn template(format: Format, style: Style) -> String {
    let name = style.name();
    match format {
        Format::Html => PAGE.to_string(),
        Format::Typst => {
            let look = match style {
                Style::Plain => "(size: 11pt, margin: 2cm, gap: 0.8em, line: 0.7cm, name-line: false, points-right: false)",
                Style::Exam => "(size: 11pt, margin: 2.2cm, gap: 0.9em, line: 0.8cm, name-line: true, points-right: true)",
                Style::Compact => "(size: 9.5pt, margin: 1.3cm, gap: 0.45em, line: 0.5cm, name-line: false, points-right: false)",
            };
            format!("// quizmd template for Typst, style: {name}\n#let quiz-look = {look}\n\n{TYPST}")
        }
        Format::Latex => {
            let (size, margin, name_line, right, gap, line) = match style {
                Style::Plain => ("11pt", "2cm", "false", "false", "\\medskip", "0.7cm"),
                Style::Exam => ("11pt", "2.2cm", "true", "true", "\\bigskip", "0.8cm"),
                Style::Compact => ("10pt", "1.3cm", "false", "false", "\\smallskip", "0.5cm"),
            };
            format!(
                "% quizmd template for LaTeX, style: {name}\n\\documentclass[{size}]{{article}}\n\\usepackage[margin={margin}]{{geometry}}\n\\newif\\ifquiznameline \\quiznameline{name_line}\n\\newif\\ifquizpointsright \\quizpointsright{right}\n\\newcommand{{\\quizgap}}{{{gap}}}\n\\newcommand{{\\quizlineheight}}{{{line}}}\n\n{LATEX}"
            )
        }
    }
}

/// Fills the `{{name}}` places of an HTML template. What is put in is
/// not read again, so quiz text that holds braces stays text.
pub(crate) fn fill(template: &str, values: &BTreeMap<&str, String>, fields: &BTreeMap<String, String>) -> Result<String> {
    let place = Regex::new(r"\{\{\s*([a-z][a-z.-]*)\s*\}\}").expect("pattern");
    let mut unknown = None;
    let out = place.replace_all(template, |c: &regex::Captures| {
        let name = &c[1];
        if let Some(v) = values.get(name) {
            return v.clone();
        }
        match name.strip_prefix("field.") {
            Some(f) => crate::gofmt::html_escape(fields.get(f).map(String::as_str).unwrap_or("")),
            None => {
                unknown.get_or_insert(name.to_string());
                String::new()
            }
        }
    });
    match unknown {
        Some(name) => {
            let known: Vec<&str> = values.keys().copied().collect();
            Err(Error::new(format!("the template has {{{{{name}}}}}, which is not a place; the places are {}, and field.NAME", known.join(", "))).coded("template"))
        }
        None => Ok(out.into_owned()),
    }
}

/// A small generator, the same on every machine: SplitMix64.
pub(crate) struct Shuffler(u64);

impl Shuffler {
    /// One for each question, so that adding a question moves no other.
    pub fn new(seed: u64, question: usize) -> Self {
        Shuffler(seed ^ (question as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            items.swap(i, j);
        }
    }
}
