//! The project file, `quizmd.toml`: it marks the root directory and holds
//! what the quizzes under it share.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, Result};

pub const PROJECT_FILE: &str = "quizmd.toml";

/// The contents of a project file. Every key is optional.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Project {
    /// The version of quizmd the file is written for, as `"2.0"`. A file
    /// that names a later one than the tool at hand is refused with that
    /// reason, in place of a complaint about a key the tool does not know.
    pub quizmd: Option<String>,
    /// Values for `{{ name }}` in front matter.
    pub vars: BTreeMap<String, toml::Value>,
    pub canvas: Canvas,
    pub export: Export,
}

/// How the HTML page and the paper exams look.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Export {
    /// The built-in style: `plain`, `exam` or `compact`.
    pub style: Option<String>,
    /// What a style's heading shows: `course`, `term`, `date`,
    /// `instructor`, and any other name a template of your own asks for.
    pub fields: BTreeMap<String, toml::Value>,
    pub html: Target,
    pub typst: Target,
    pub latex: Target,
}

/// One format's own files, by their paths from the root.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Target {
    /// A template that replaces the built-in one.
    pub template: Option<String>,
    /// HTML only: a stylesheet added after the style's own.
    pub css: Option<String>,
}

/// The `major.minor` of a version, or `None` if it is not written so.
fn major_minor(v: &str) -> Option<(u64, u64)> {
    let mut parts = v.trim().split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = match parts.next() {
        Some(m) => m.parse().ok()?,
        None => 0,
    };
    parts.all(|p| p.parse::<u64>().is_ok()).then_some((major, minor))
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Canvas {
    /// The course of `page:slug` links.
    pub course_id: Option<toml::Value>,
    /// The address relative links are made absolute under.
    pub base_url: String,
    /// The addresses of `file:name` links.
    pub files: BTreeMap<String, String>,
}

fn scalar(v: &toml::Value) -> Option<String> {
    match v {
        toml::Value::String(s) => Some(s.clone()),
        toml::Value::Integer(_) | toml::Value::Float(_) | toml::Value::Boolean(_) => Some(v.to_string()),
        // As written: a date without quotes is still that date.
        toml::Value::Datetime(d) => Some(d.to_string()),
        _ => None,
    }
}

impl Project {
    pub fn parse(src: &str) -> Result<Project> {
        // The version is read first: it says whether the rest can be.
        let table: toml::Table = toml::from_str(src).map_err(|e| Error::new(e.message().to_string()))?;
        if let Some(v) = table.get("quizmd") {
            let this = major_minor(env!("CARGO_PKG_VERSION")).expect("the crate's version");
            match v.as_str().and_then(major_minor) {
                None => return Err(Error::new(format!("quizmd = {v}: the version is written as text, as in quizmd = \"{}.{}\"", this.0, this.1))),
                Some(want) if want.0 != this.0 || want.1 > this.1 => {
                    return Err(Error::new(format!("the project is written for quizmd {}.{}, and this is quizmd {}.{}", want.0, want.1, this.0, this.1)));
                }
                Some(_) => {}
            }
        }
        let p: Project = toml::from_str(src).map_err(|e| Error::new(e.message().to_string()))?;
        if let Some(style) = p.export.style.as_deref().filter(|s| crate::export::Style::parse(s).is_none()) {
            return Err(Error::new(format!("export.style is one of {}, not {style:?}", crate::export::Style::NAMES.join(", "))));
        }
        for (name, target) in [("typst", &p.export.typst), ("latex", &p.export.latex)] {
            if target.css.is_some() {
                return Err(Error::new(format!("export.{name}.css: a stylesheet is for export.html")));
            }
        }
        if let Some(name) = p.export.fields.keys().find(|k| !crate::export::field_name(k)) {
            return Err(Error::new(format!("export.fields.{name}: a field's name is lower-case letters and hyphens")));
        }
        if let Some(name) = p.export.fields.iter().find(|(_, v)| scalar(v).is_none()).map(|(k, _)| k) {
            return Err(Error::new(format!("export.fields.{name} must be text, a number or true/false")));
        }
        if let Some(name) = p.vars.iter().find(|(_, v)| scalar(v).is_none()).map(|(k, _)| k) {
            return Err(Error::new(format!("vars.{name} must be text, a number or true/false")));
        }
        Ok(p)
    }

    /// The project file of the nearest directory, from `dir` upward, that
    /// has one, and that directory: the root.
    pub fn find(dir: &Path) -> Result<Option<(PathBuf, Project)>> {
        for d in dir.ancestors() {
            let file = d.join(PROJECT_FILE);
            if file.is_file() {
                let src = std::fs::read_to_string(&file).map_err(|e| Error::new(format!("{}: {e}", file.display())))?;
                let p = Project::parse(&src).map_err(|e| Error::new(format!("{}: {}", file.display(), e.message)))?;
                return Ok(Some((d.to_path_buf(), p)));
            }
        }
        Ok(None)
    }

    pub fn vars(&self) -> BTreeMap<String, String> {
        self.vars.iter().filter_map(|(k, v)| scalar(v).map(|s| (k.clone(), s))).collect()
    }

    pub fn course_id(&self) -> String {
        self.canvas.course_id.as_ref().and_then(scalar).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_project_file() {
        let p = Project::parse("[vars]\ndue = \"soon\"\nn = 3\n[canvas]\ncourse_id = 7\n[canvas.files]\na = \"/x\"\n").unwrap();
        assert_eq!(p.vars()["n"], "3");
        let dated = Project::parse("[vars]\ndue = 2026-12-10T23:59:00-07:00\nday = 2026-01-02\n").unwrap();
        assert_eq!(dated.vars()["due"], "2026-12-10T23:59:00-07:00");
        assert_eq!(dated.vars()["day"], "2026-01-02");
        assert_eq!(p.course_id(), "7");
        assert_eq!(p.canvas.files["a"], "/x");
        assert!(Project::parse("[other]\n").is_err());
        assert_eq!(Project::parse("").unwrap(), Project::default());
    }
}
