//! `migrate` rewrites every 1.x fixture into a 2.0 file that compiles to
//! the same quiz, but for what section 17 of the specification says
//! changes: generated formula values, and how several accepted answers
//! are matched.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use quizmd::model::File;
use quizmd::v2::{self, Options};
use quizmd::{MarkdownRenderer, StaticLinks};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures")
}

fn markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            markdown(&p, out);
        } else if p.extension().is_some_and(|e| e == "md") {
            out.push(p);
        }
    }
}

fn links() -> StaticLinks {
    StaticLinks { course_id: "1".into(), files: BTreeMap::from([("diagram".to_string(), "/courses/1/files/9/preview".to_string())]) }
}

/// Drops what is meant to differ between the two syntaxes.
fn normalize(mut f: File) -> File {
    for it in &mut f.items {
        let slug = it.entry.get("interaction_type_slug").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if slug == "formula" {
            if let Some(v) = it.entry.get_mut("scoring_data").and_then(|s| s.get_mut("value")) {
                v["generated_solutions"] = serde_json::Value::Null;
            }
        }
        if slug == "rich-fill-blank" {
            // Several accepted answers are one pattern, which 2.0 writes
            // without regard to case.
            if let Some(values) = it.entry.get_mut("scoring_data").and_then(|s| s.get_mut("value")).and_then(|v| v.as_array_mut()) {
                for v in values {
                    if v["scoring_algorithm"] == "TextRegex" && v["scoring_data"]["value"].as_str().is_some_and(|s| s.starts_with(r"^\s*(?:")) {
                        v["scoring_data"] = serde_json::Value::Null;
                    }
                }
            }
            // 2.0 leaves a blank's answer out of the title it makes up.
            it.entry.insert("title".into(), serde_json::Value::Null);
            if let Some(body) = it.entry.get_mut("scoring_data").and_then(|s| s.get_mut("working_item_body")) {
                *body = serde_json::Value::Null;
            }
        }
    }
    f
}

/// Generated IDs derive from a question's text, which migration may
/// respell; name them by their order instead.
fn renumber(yaml: &str) -> String {
    let re = regex::Regex::new(r"[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-a[0-9a-f]{3}-[0-9a-f]{12}").unwrap();
    let mut seen: Vec<String> = Vec::new();
    re.replace_all(yaml, |m: &regex::Captures| {
        let id = m[0].to_string();
        let n = seen.iter().position(|s| *s == id).unwrap_or_else(|| {
            seen.push(id);
            seen.len() - 1
        });
        format!("id-{n}")
    })
    .into_owned()
}

#[test]
fn migrated_fixtures_compile_to_the_same_quiz() {
    let root = fixtures();
    let tmp = tempfile::tempdir().unwrap();
    let mut files = Vec::new();
    markdown(&root, &mut files);
    files.sort();
    let vars = BTreeMap::from([("due".to_string(), "2026-12-10T23:59:00-07:00".to_string())]);
    let mut quizzes = 0;
    for file in &files {
        let rel = file.strip_prefix(&root).unwrap();
        let name = rel.to_str().unwrap();
        let src = fs::read_to_string(file).unwrap();
        let migrated = quizmd::migrate::migrate(&src, name.ends_with(".question.md")).unwrap_or_else(|e| panic!("{name}: {e}"));
        // Migrating twice is migrating once: a 2.0 file is left as it is.
        assert_eq!(quizmd::migrate::migrate(&migrated, name.ends_with(".question.md")).unwrap(), migrated, "{name}: second migration");
        let to = tmp.path().join(rel);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::write(&to, &migrated).unwrap();
        // What migrate writes is already formatted, but for its layout.
        let formatted = v2::fmt::format(name, &migrated).unwrap_or_else(|d| panic!("{name}: {}\n{migrated}", d[0]));
        assert_eq!(v2::fmt::format(name, &formatted).unwrap(), formatted, "{name}: fmt is not stable");
    }
    for file in files.iter().filter(|f| f.to_str().unwrap().ends_with(".quiz.md")) {
        let name = file.strip_prefix(&root).unwrap().to_str().unwrap();
        let old = MarkdownRenderer::new(&root).with_vars(vars.clone()).with_links(links());
        let want = quizmd::compile(&fs::read_to_string(file).unwrap(), &old).unwrap_or_else(|e| panic!("{name}: {e}"));
        let new = MarkdownRenderer::new(tmp.path()).with_links(links());
        let src = fs::read_to_string(tmp.path().join(name)).unwrap();
        let opts = Options { cli_vars: vars.clone(), ..Default::default() };
        let loaded = v2::load(name, name, &src, &new, &opts);
        let errors: Vec<String> = loaded.errors().map(|d| d.to_string()).collect();
        assert!(errors.is_empty(), "{}\n{src}", errors.join("\n"));
        let got = quizmd::build(loaded.quiz, &new).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (got, want) = (renumber(&normalize(got).to_yaml().unwrap()), renumber(&normalize(want).to_yaml().unwrap()));
        if got != want {
            let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
            fs::write(dir.join("got.yml"), &got).unwrap();
            fs::write(dir.join("want.yml"), &want).unwrap();
            fs::write(dir.join("migrated.md"), &src).unwrap();
            panic!("{name}: the migrated quiz compiles differently; see {}", dir.display());
        }
        quizzes += 1;
    }
    assert!(quizzes >= 6);
}
