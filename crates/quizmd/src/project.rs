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
    /// Values for `{{ name }}` in front matter.
    pub vars: BTreeMap<String, toml::Value>,
    pub canvas: Canvas,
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
        let p: Project = toml::from_str(src).map_err(|e| Error::new(e.message().to_string()))?;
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
