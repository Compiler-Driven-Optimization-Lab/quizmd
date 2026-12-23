//! The exporters that work from the quiz as written: JSON, HTML and the
//! paper formats, over the valid conformance examples; and pools in QTI.

use std::fs;
use std::path::{Path, PathBuf};

use quizmd::export::{self, Paper};
use quizmd::qti::{self, Code, Version};
use quizmd::v2::{self, Options};
use quizmd::{MarkdownRenderer, Quiz};

fn valid() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance/valid")
}

fn load(name: &str) -> (Quiz, MarkdownRenderer) {
    let dir = valid();
    let r = MarkdownRenderer::new(&dir);
    let loaded = v2::load(name, name, &fs::read_to_string(dir.join(name)).unwrap(), &r, &Options::default());
    assert!(loaded.ok(), "{name}");
    (loaded.quiz, r)
}

fn quizzes() -> Vec<String> {
    let mut names: Vec<String> =
        fs::read_dir(valid()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| n.ends_with(".quiz.md")).collect();
    names.sort();
    names
}

/// Whether every opening bracket outside a string closes, in order.
fn balanced(text: &str, pairs: &[(char, char)], strings: bool) -> bool {
    let mut stack = Vec::new();
    let mut chars = text.chars();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if strings && c == '"' {
            in_string = !in_string;
        } else if in_string {
        } else if let Some(p) = pairs.iter().find(|p| p.0 == c) {
            stack.push(p.1);
        } else if pairs.iter().any(|p| p.1 == c) && stack.pop() != Some(c) {
            return false;
        }
    }
    stack.is_empty() && !in_string
}

#[test]
fn every_example_exports() {
    for name in quizzes() {
        let (quiz, r) = load(&name);
        let json: serde_json::Value = serde_json::from_str(&export::json(&quiz).unwrap()).unwrap();
        assert_eq!(json["quizmd"], 2, "{name}");
        assert_eq!(json["items"].as_array().unwrap().len(), quiz.questions.len(), "{name}");
        for solutions in [false, true] {
            let html = export::html(&quiz, &r, solutions).unwrap();
            assert!(html.text.starts_with("<!DOCTYPE html>") && html.omitted.is_empty(), "{name}");
            assert!(!html.text.contains('\u{e000}') && !html.text.contains("QZXSPAN"), "{name}");
            let typst = export::paper(&quiz, Paper::Typst, solutions).unwrap().text;
            assert!(balanced(&typst, &[('[', ']'), ('(', ')')], true), "{name}: typst\n{typst}");
            let latex = export::paper(&quiz, Paper::Latex, solutions).unwrap().text;
            // verbatim blocks hold code as written, braces and all.
            let outside: String = latex.split("\\begin{verbatim}").map(|part| part.split_once("\\end{verbatim}").map(|p| p.1).unwrap_or(part)).collect();
            assert!(balanced(&outside, &[('{', '}')], false), "{name}: latex\n{latex}");
            assert_eq!(latex.matches("\\begin{").count(), latex.matches("\\end{").count(), "{name}");
            for text in [&typst, &latex] {
                assert!(!text.contains('\u{e000}') && !text.contains("QZXSPAN"), "{name}");
            }
        }
    }
}

#[test]
fn solutions_show_answers_only_when_asked() {
    let (quiz, r) = load("types.quiz.md");
    let plain = export::html(&quiz, &r, false).unwrap().text;
    let key = export::html(&quiz, &r, true).unwrap().text;
    for secret in ["Right, L1 is per core.", "Look for the dirty bit", "sixty-four", "A write-back cache defers"] {
        assert!(!plain.contains(secret), "{secret} is shown to students");
        assert!(key.contains(secret), "{secret} is missing from the answer key");
    }
    assert!(plain.contains("<span class=\"blank\"></span>"));
    let latex = export::paper(&quiz, Paper::Latex, false).unwrap().text;
    assert!(!latex.contains("\\bullet") && !latex.contains("blacksquare") && !latex.contains("Look for the dirty bit"));
    let typst = export::paper(&quiz, Paper::Typst, false).unwrap().text;
    assert!(!typst.contains("fill: black") && !typst.contains("Look for the dirty bit"));
}

#[test]
fn schema_describes_the_json() {
    let schema: serde_json::Value = serde_json::from_str(&export::schema()).unwrap();
    assert_eq!(schema["title"], "Document");
    let text = export::schema();
    for kind in ["multiple-choice", "true-false", "fill-in-blanks", "categorization", "canvas-item"] {
        assert!(text.contains(kind), "{kind}");
    }
}

#[test]
fn pools() {
    let (quiz, r) = load("pools.quiz.md");
    let file = quizmd::build(quiz, &r).unwrap();
    assert_eq!(file.points_possible, 13.0);
    assert_eq!(file.pools.len(), 2);

    // QTI 2.1: a section for each pool, which selects among its items.
    let package = qti::export(&file, Version::V2_1, &qti::Options::default()).unwrap();
    assert_eq!(package.omitted().count(), 0);
    let xml = String::from_utf8(package.files["assessment.xml"].clone()).unwrap();
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let sections: Vec<_> = doc.descendants().filter(|n| n.has_tag_name("assessmentSection") && n.attribute("identifier").is_some_and(|i| i.starts_with("pool-"))).collect();
    assert_eq!(sections.len(), 2);
    let select = |n: &roxmltree::Node| n.children().find(|c| c.has_tag_name("selection")).and_then(|s| s.attribute("select")).map(String::from);
    let members = |n: &roxmltree::Node| n.children().filter(|c| c.has_tag_name("assessmentItemRef")).count();
    assert_eq!((select(&sections[0]).as_deref(), members(&sections[0])), (Some("2"), 4));
    assert_eq!((select(&sections[1]).as_deref(), members(&sections[1])), (Some("1"), 2));
    let root = doc.descendants().find(|n| n.attribute("identifier") == Some("section-1")).unwrap();
    let order: Vec<&str> = root.children().filter(|c| c.is_element() && !c.has_tag_name("rubricBlock")).map(|c| c.attribute("identifier").unwrap()).collect();
    assert_eq!(order, ["item-1", "pool-1", "pool-2", "item-8"]);

    // Canvas QTI 1.2 and the Canvas API: left out, and said so.
    let package = qti::export(&file, Version::V1_2, &qti::Options::default()).unwrap();
    let left_out: Vec<_> = package.omitted().collect();
    assert_eq!(left_out.len(), 2);
    assert!(left_out.iter().all(|d| d.code == Code::PoolUnsupported));
    let (yaml, warnings) = qti::canvas_yaml(&file).unwrap();
    assert_eq!(warnings.len(), 2);
    let flat = quizmd::model::File::from_yaml(&yaml).unwrap();
    assert_eq!(flat.items.len(), 2);
    assert!(flat.pools.is_empty());
}
