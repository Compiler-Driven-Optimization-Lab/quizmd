//! The conformance examples of docs/spec/quizmd-2.0.md.
//!
//! `tests/conformance/valid/NAME.quiz.md` must load without an error, and
//! its summary must be `NAME.expect`. `tests/conformance/invalid/NAME.md`
//! must give exactly the diagnostics listed in `NAME.expect`, one a line:
//! `[FILE:]LINE SEVERITY CODE`. Run with `QUIZMD_BLESS=1` to write the
//! expectations again; read the difference before committing it.

use std::fs;
use std::path::{Path, PathBuf};

use quizmd::qti::{self, Version};
use quizmd::v2::{self, Options};
use quizmd::MarkdownRenderer;

fn dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance").join(name)
}

fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "md")).collect();
    files.sort();
    files
}

fn expect(source: &Path, actual: &str) {
    let name = source.file_name().unwrap().to_str().unwrap();
    let stem = name.strip_suffix(".quiz.md").or_else(|| name.strip_suffix(".question.md")).unwrap();
    let path = source.with_file_name(format!("{stem}.expect"));
    if std::env::var_os("QUIZMD_BLESS").is_some() {
        fs::write(&path, actual).unwrap();
        return;
    }
    let want = fs::read_to_string(&path).unwrap_or_else(|_| panic!("{} is missing", path.display()));
    assert_eq!(actual, want, "{name}");
}

fn load(source: &Path) -> (v2::Loaded, MarkdownRenderer) {
    let name = source.file_name().unwrap().to_str().unwrap();
    let r = MarkdownRenderer::new(source.parent().unwrap());
    let opts = Options { question_file: name.ends_with(".question.md"), ..Default::default() };
    (v2::load(name, name, &fs::read_to_string(source).unwrap(), &r, &opts), r)
}

#[test]
fn valid() {
    let files = sources(&dir("valid"));
    assert!(files.len() >= 9);
    for source in files {
        let (loaded, r) = load(&source);
        let errors: Vec<String> = loaded.errors().map(|d| d.to_string()).collect();
        assert!(errors.is_empty(), "{}", errors.join("\n"));
        let mut actual = v2::summary(&loaded.quiz);
        for d in &loaded.diagnostics {
            actual.push_str(&format!("{} warning {}\n", d.line, d.code));
        }
        expect(&source, &actual);
        // Every valid example compiles and exports.
        let file = quizmd::build(loaded.quiz, &r).unwrap_or_else(|e| panic!("{}: {e}", source.display()));
        for version in [Version::V1_2, Version::V2_1] {
            qti::export(&file, version, &qti::Options::default()).unwrap_or_else(|e| panic!("{}: {version}: {e}", source.display()));
        }
    }
}

#[test]
fn invalid() {
    let files = sources(&dir("invalid"));
    assert!(files.len() >= 10);
    for source in files {
        let name = source.file_name().unwrap().to_str().unwrap().to_string();
        let (loaded, _) = load(&source);
        assert!(!loaded.ok(), "{name} has no errors");
        let mut lines: Vec<(String, usize, String)> = loaded
            .diagnostics
            .iter()
            .map(|d| {
                let file = if d.file == name { String::new() } else { format!("{}:", d.file) };
                let severity = if d.is_error() { "error" } else { "warning" };
                (file, d.line, format!("{severity} {}", d.code))
            })
            .collect();
        lines.sort();
        let actual: String = lines.iter().map(|(f, l, rest)| format!("{f}{l} {rest}\n")).collect();
        expect(&source, &actual);
    }
}
