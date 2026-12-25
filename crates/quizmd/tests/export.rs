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
            let html = export::html(&quiz, &r, &look(solutions)).unwrap();
            assert!(html.text.starts_with("<!DOCTYPE html>") && html.omitted.is_empty(), "{name}");
            assert!(!html.text.contains('\u{e000}') && !html.text.contains("QZXSPAN"), "{name}");
            let typst = export::paper(&quiz, Paper::Typst, &look(solutions)).unwrap().text;
            assert!(balanced(&typst, &[('[', ']'), ('(', ')')], true), "{name}: typst\n{typst}");
            let latex = export::paper(&quiz, Paper::Latex, &look(solutions)).unwrap().text;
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
    let plain = export::html(&quiz, &r, &look(false)).unwrap().text;
    let key = export::html(&quiz, &r, &look(true)).unwrap().text;
    for secret in ["Right, L1 is per core.", "Look for the dirty bit", "sixty-four", "A write-back cache defers"] {
        assert!(!plain.contains(secret), "{secret} is shown to students");
        assert!(key.contains(secret), "{secret} is missing from the answer key");
    }
    assert!(plain.contains("<span class=\"blank\"></span>"));
    let latex = export::paper(&quiz, Paper::Latex, &look(false)).unwrap().text;
    assert!(!latex.contains("\\quizradiocorrect{") && !latex.contains("\\quizboxcorrect{") && !latex.contains("Look for the dirty bit"));
    let latex_key = export::paper(&quiz, Paper::Latex, &look(true)).unwrap().text;
    assert!(latex_key.contains("\\quizradiocorrect{") && latex_key.contains("\\quizboxcorrect{"));
    let typst = export::paper(&quiz, Paper::Typst, &look(false)).unwrap().text;
    assert!(!typst.contains("(true, \"") && !typst.contains("Look for the dirty bit"));
    assert!(export::paper(&quiz, Paper::Typst, &look(true)).unwrap().text.contains("(true, \""));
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
    assert_eq!(order, ["q-page-bits", "pool-1", "pool-2", "item-8"]);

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

fn look(solutions: bool) -> export::Options {
    export::Options { solutions, ..Default::default() }
}

// ---- Regressions found by the review before 2.0 was tagged.

fn load_src(name: &str, src: &str) -> (v2::Loaded, MarkdownRenderer) {
    let r = MarkdownRenderer::new(valid());
    (v2::load(name, name, src, &r, &Options::default()), r)
}

fn quiz_of(src: &str) -> (Quiz, MarkdownRenderer) {
    let (loaded, r) = load_src("t.quiz.md", src);
    assert!(loaded.ok(), "{:?}", loaded.diagnostics);
    (loaded.quiz, r)
}

/// What `export --to json` writes is what the committed schema describes.
#[test]
fn json_validates_against_its_schema() {
    let schema: serde_json::Value = serde_json::from_str(&export::schema()).unwrap();
    let committed = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/quiz.schema.json")).unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&committed).unwrap(), schema, "docs/spec/quiz.schema.json is stale: quizmd schema writes it");
    let validator = jsonschema::validator_for(&schema).unwrap();
    for name in quizzes() {
        let (quiz, _) = load(&name);
        let json: serde_json::Value = serde_json::from_str(&export::json(&quiz).unwrap()).unwrap();
        let errors: Vec<String> = validator.iter_errors(&json).map(|e| format!("{}: {e}", e.instance_path())).collect();
        assert!(errors.is_empty(), "{name}: {errors:#?}");
    }
}

const HOSTILE: &str = r#"---
title: T
---

1.  Code:

    ```
    \end{verbatim}
    \input{canary.txt}
    \begin{verbatim}
    ```

    Then `a`.at("zz", default: read("canary.txt")) and **b**(y) and $f$(x) and $\input{canary.txt}$.
    A [link](http://example.com/}{x}\input{canary.txt}\href{http://x) and ![fig](x}\input{canary.txt}\fbox{y) and [js](javascript:alert(3)).
    <script>alert(1)</script> <img src="x" onerror="alert(2)">
=   1
"#;

/// Quiz text does not become code in the formats that have code.
#[test]
fn quiz_text_is_not_code() {
    let (quiz, r) = quiz_of(HOSTILE);
    let latex = export::paper(&quiz, Paper::Latex, &look(true)).unwrap().text;
    assert!(!latex.contains("\\input{canary.txt}"), "{latex}");
    assert!(!latex.contains("\\fbox"), "{latex}");
    let typst = export::paper(&quiz, Paper::Typst, &look(true)).unwrap().text;
    // Every inline call is closed, so the text after it is text.
    for open in ["#raw(\"a\").", "#strong[b](", "#mi(\"f\")("] {
        assert!(!typst.contains(open), "{open} in {typst}");
    }
    let html = export::html(&quiz, &r, &look(true)).unwrap().text;
    let body = html.split("<body").nth(1).unwrap();
    for bad in ["<script", "onerror", "href=\"javascript:"] {
        assert!(!body.contains(bad), "{bad} in {body}");
    }
}

/// A comment is a note to the author wherever it stands.
#[test]
fn comments_do_not_reach_students() {
    let src = "---\ntitle: T\ndescription: Read. <!-- SECRET0 -->\n---\n\n1.  Q\nMatch: a <!-- SECRET1 --> -> b <!-- SECRET2 -->\nMatch: c -> d\nDistractor: e <!-- SECRET3 -->\n\n2.  A\n    ```x``` is code <!-- SECRET4 -->\nAnswer: x <!-- SECRET5 -->\n";
    let (quiz, r) = quiz_of(src);
    let file = quizmd::build(quiz.clone(), &r).unwrap();
    let mut outputs = vec![
        export::json(&quiz).unwrap(),
        export::html(&quiz, &r, &look(true)).unwrap().text,
        export::paper(&quiz, Paper::Typst, &look(true)).unwrap().text,
        export::paper(&quiz, Paper::Latex, &look(true)).unwrap().text,
        qti::canvas_yaml(&file).unwrap().0,
    ];
    for version in [Version::V1_2, Version::V2_1] {
        let package = qti::export(&file, version, &qti::Options::default()).unwrap();
        outputs.extend(package.files.values().map(|b| String::from_utf8_lossy(b).into_owned()));
    }
    for out in &outputs {
        assert!(!out.contains("SECRET"), "{out}");
    }
}

/// A format that leaves the pools out counts only what it writes.
#[test]
fn totals_without_pools() {
    let (quiz, r) = load("pools.quiz.md");
    let file = quizmd::build(quiz, &r).unwrap();
    let (yaml, _) = qti::canvas_yaml(&file).unwrap();
    let flat = quizmd::model::File::from_yaml(&yaml).unwrap();
    assert_eq!(flat.points_possible, flat.items.iter().map(|i| i.points_possible).sum::<f64>());
    assert_eq!(flat.points_possible, 6.0);
    let package = qti::export(&file, Version::V1_2, &qti::Options::default()).unwrap();
    let meta = package.files.iter().find(|(name, _)| name.ends_with("assessment_meta.xml")).map(|(_, b)| String::from_utf8_lossy(b).into_owned()).unwrap();
    assert_eq!(meta.matches("<points_possible>6</points_possible>").count(), 2, "{meta}");
}

fn items_21(src: &str) -> String {
    let (quiz, r) = quiz_of(src);
    let file = quizmd::build(quiz, &r).unwrap();
    let package = qti::export(&file, Version::V2_1, &qti::Options::default()).unwrap();
    package.files.iter().filter(|(name, _)| name.starts_with("items/")).map(|(_, b)| String::from_utf8_lossy(b).into_owned()).collect()
}

/// QTI 2.1 from a 2.0 quiz scores what was written.
#[test]
fn qti21_scores_what_was_written() {
    // A percent margin is the range it says, below zero too.
    let xml = items_21("---\ntitle: T\n---\n\n1.  Q\n=   100 +- 50%\n\n2.  Q\n=   -10 +- 10%\n");
    assert!(!xml.contains("toleranceMode=\"relative\""), "{xml}");
    for bound in ["<baseValue baseType=\"float\">50</baseValue>", ">150<", ">-11<", ">-9<"] {
        assert!(xml.contains(bound), "{bound} in {xml}");
    }
    // Ten blanks of a tenth each are worth the point when all are right.
    let xml = items_21("---\ntitle: T\n---\n\n1.  [[a]] [[b]] [[c]] [[d]] [[e]] [[f]] [[g]] [[h]] [[i]] [[j]]\n");
    assert!(xml.contains("<gt>") && xml.contains("0.95"), "{xml}");
    // The width of a blank does not tell its answer's length.
    let xml = items_21("---\ntitle: T\n---\n\n1.  It is [[transmission control protocol]].\n");
    assert!(xml.contains("expectedLength=\"15\""), "{xml}");
    // Two dropdowns may hold the same choice, and one named like a variable.
    let xml = items_21("---\ntitle: T\n---\n\n1.  [[select: *yes | no]] and [[select: yes | *no]] and [[select: *SCORE | RESPONSE_1]]\n");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let mut ids: Vec<&str> = doc.descendants().filter(|n| n.has_tag_name("inlineChoice")).map(|n| n.attribute("identifier").unwrap()).collect();
    let n = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), n);
    assert!(!ids.iter().any(|id| *id == "SCORE" || id.starts_with("RESPONSE")), "{ids:?}");
}

/// Limits that keep a file from breaking the tools that read it.
#[test]
fn limits() {
    let codes = |src: &str| -> Vec<String> { load_src("t.quiz.md", src).0.diagnostics.iter().map(|d| d.code.clone()).collect() };
    let many = format!("---\ntitle: T\n---\n\n1.  Q\n*a) x\n{}", "b)  y\n".repeat(26));
    assert!(codes(&many).contains(&"choice-count".to_string()));
    assert!(codes("---\ntitle: T\n---\n\n1.  Q\nPoints: 1e999\n=   4\n").contains(&"points".to_string()));
    let deep = format!("---\ntitle: T\n---\n\n1.  Q `x`\nFormula: {}x{}\nVar: x from 1 to 2\n", "(".repeat(5000), ")".repeat(5000));
    assert!(codes(&deep).contains(&"formula-syntax".to_string()));
}

/// A span in double backticks stays code where a formula's values are shown.
#[test]
fn literal_spans_keep_their_text() {
    let (quiz, r) = quiz_of("---\ntitle: T\n---\n\n1.  Cost `` `v` `` and `v` and ``v``.\nFormula: v\nVar: v from 7 to 7\nVariants: 1\n");
    let html = export::html(&quiz, &r, &look(false)).unwrap().text;
    assert!(html.contains("<code>`v`</code> and 7 and <code>v</code>"), "{html}");
}

// ---- Presentation.

const SHUFFLED: &str = "---\ntitle: T\nshuffle_answers: true\n---\n\n1.  Pick.\n*a) one\nb)  two\nc)  three\nd)  four\ne)  five\nf)  six\n\n2.  Fixed.\nShuffle: false\n*a) first\nb)  second\nc)  third\n\n3.  It is [[select: *alpha | beta | gamma | delta | epsilon]].\n";

/// A seed shuffles what the quiz shuffles, the same way each time and in
/// the answer key, and leaves the rest as written.
#[test]
fn a_seed_shuffles_what_the_quiz_shuffles() {
    let (quiz, _) = quiz_of(SHUFFLED);
    let order = |seed: Option<u64>, solutions: bool| -> Vec<usize> {
        let text = export::paper(&quiz, Paper::Typst, &export::Options { seed, solutions, ..Default::default() }).unwrap().text;
        ["one", "two", "three", "four", "five", "six", "first", "second", "third"].iter().map(|w| text.find(&format!("[{w}]")).unwrap_or_else(|| panic!("{w} in {text}"))).collect()
    };
    let sorted = |v: &[usize]| v.windows(2).all(|w| w[0] < w[1]);
    assert!(sorted(&order(None, false)));
    let seven = order(Some(7), false);
    assert!(!sorted(&seven[..6]), "{seven:?}");
    assert!(sorted(&seven[6..]), "Shuffle: false keeps its order");
    assert_eq!(seven, order(Some(7), false));
    assert_ne!(seven[..6], order(Some(8), false)[..6]);
    // The key marks the same choice in the same place.
    let key = export::paper(&quiz, Paper::Typst, &export::Options { seed: Some(7), solutions: true, ..Default::default() }).unwrap().text;
    assert!(key.contains("(true, ") && key.contains("[one]"));
    let at = |text: &str, word: &str| text[..text.find(word).unwrap()].matches("\n  (").count();
    let paper = export::paper(&quiz, Paper::Typst, &export::Options { seed: Some(7), ..Default::default() }).unwrap().text;
    assert_eq!(at(&key, "[one]"), at(&paper, "[one]"));
    assert!(paper.contains("\"version\": \"7\""));
}

/// Each style and each format writes, and a template of one's own takes
/// the place of the built-in one.
#[test]
fn styles_and_templates() {
    let (quiz, r) = quiz_of(SHUFFLED);
    let fields = std::collections::BTreeMap::from([("course".to_string(), "CS <101> & {co}".to_string())]);
    for style in [export::Style::Plain, export::Style::Exam, export::Style::Compact] {
        let opts = export::Options { style, fields: fields.clone(), ..Default::default() };
        let html = export::html(&quiz, &r, &opts).unwrap().text;
        assert!(html.contains(&format!("class=\"quiz style-{}\"", style.name())), "{html}");
        assert!(html.contains("CS &lt;101&gt; &amp; {co}"));
        assert!(!html.contains("{{"), "{html}");
        let typst = export::paper(&quiz, Paper::Typst, &opts).unwrap().text;
        assert!(typst.contains(&format!("style: {}", style.name())) && typst.contains("\"course\": \"CS <101> & {co}\""));
        let latex = export::paper(&quiz, Paper::Latex, &opts).unwrap().text;
        assert!(latex.contains(&format!("style: {}", style.name())) && latex.contains("\\@namedef{quizfield@course}{CS \\textless{}101\\textgreater{} \\& \\{co\\}}"), "{latex}");
    }
    let own = export::Options { template: Some("<html><b>{{ title }}</b>{{field.course}}|{{body}}</html>".into()), fields, ..Default::default() };
    let html = export::html(&quiz, &r, &own).unwrap().text;
    assert!(html.starts_with("<html><b>T</b>CS &lt;101&gt; &amp; {co}|<section"), "{html}");
    let bad = export::Options { template: Some("{{nope}}".into()), ..Default::default() };
    assert!(export::html(&quiz, &r, &bad).unwrap_err().message.contains("nope"));
    let own = export::Options { template: Some("#let quiz-header(title: [], total: []) = [MINE]".into()), ..Default::default() };
    assert!(export::paper(&quiz, Paper::Typst, &own).unwrap().text.contains("= [MINE]\n\n// The quiz."));
    // A stylesheet is added, and cannot end the element it is in.
    let css = export::Options { css: Some("h1 { color: red } </style><script>x</script>".into()), ..Default::default() };
    let html = export::html(&quiz, &r, &css).unwrap().text;
    assert!(html.contains("h1 { color: red }") && !html.contains("</style><script>"));
}

// ---- Settings that every target carries.

fn package_21(src: &str) -> std::collections::BTreeMap<String, String> {
    let (quiz, r) = quiz_of(src);
    let file = quizmd::build(quiz, &r).unwrap();
    qti::export(&file, Version::V2_1, &qti::Options::default()).unwrap().files.into_iter().map(|(n, b)| (n, String::from_utf8_lossy(&b).into_owned())).collect()
}

const MATCHING: &str = "1.  Pair them.\nMatch: a -> 1\nMatch: b -> 2\n\n2.  It is [[select: *x | y]].\n";

/// QTI 2.1 carries a matching question's and a dropdown's shuffle, and
/// how the quiz is walked through.
#[test]
fn qti21_carries_shuffle_and_navigation() {
    let on = package_21(&format!("---\ntitle: T\nshuffle_answers: true\none_question_at_a_time: true\nallow_backtracking: false\n---\n\n{MATCHING}"));
    let items: String = on.iter().filter(|(n, _)| n.starts_with("items/")).map(|(_, x)| x.as_str()).collect();
    assert!(items.contains("<matchInteraction responseIdentifier=\"RESPONSE\" shuffle=\"true\""), "{items}");
    // The prompts stay where they were written; the answers move.
    assert_eq!(items.matches("fixed=\"true\"").count(), 2, "{items}");
    assert!(items.contains("<inlineChoiceInteraction responseIdentifier=\"RESPONSE_1\" shuffle=\"true\""), "{items}");
    assert!(on["assessment.xml"].contains("navigationMode=\"linear\" submissionMode=\"individual\""), "{}", on["assessment.xml"]);
    let off = package_21(&format!("---\ntitle: T\n---\n\n{MATCHING}"));
    let items: String = off.iter().filter(|(n, _)| n.starts_with("items/")).map(|(_, x)| x.as_str()).collect();
    assert!(items.contains("<matchInteraction responseIdentifier=\"RESPONSE\" shuffle=\"false\"") && !items.contains("fixed="));
    assert!(items.contains("<inlineChoiceInteraction responseIdentifier=\"RESPONSE_1\" shuffle=\"false\""));
    assert!(off["assessment.xml"].contains("navigationMode=\"nonlinear\" submissionMode=\"simultaneous\""));
}

/// Every other target says the same of the same quiz.
#[test]
fn every_target_carries_shuffle() {
    let src = format!("---\ntitle: T\nshuffle_answers: true\n---\n\n{MATCHING}\n3.  Pick.\nShuffle: false\n*a) x\nb)  y\n");
    let (quiz, r) = quiz_of(&src);
    let json: serde_json::Value = serde_json::from_str(&export::json(&quiz).unwrap()).unwrap();
    assert_eq!(json["shuffle_answers"], true);
    assert_eq!(json["items"][2]["shuffle"], false);
    let file = quizmd::build(quiz, &r).unwrap();
    let (yaml, _) = qti::canvas_yaml(&file).unwrap();
    assert!(yaml.contains("shuffle_answers: true"));
    assert_eq!(yaml.matches("shuffled: true").count(), 2, "{yaml}");
    assert_eq!(yaml.matches("shuffled: false").count(), 1, "{yaml}");
    let package = qti::export(&file, Version::V1_2, &qti::Options::default()).unwrap();
    let all: String = package.files.values().map(|b| String::from_utf8_lossy(b).into_owned()).collect();
    assert!(all.contains("<shuffle_answers>true</shuffle_answers>"));
    assert_eq!(all.matches("shuffle=\"Yes\"").count(), 3, "{all}");
    assert_eq!(all.matches("render_choice shuffle=\"No\"").count(), 1, "{all}");
}

/// A question with a key is the same item in a package wherever it stands.
#[test]
fn a_key_names_an_item() {
    let one = "1.  Keyed?\nKey: the-one\n*a) x\nb)  y\n";
    let other = "1.  New?\n*a) x\nb)  y\n";
    for version in [Version::V1_2, Version::V2_1] {
        let ids = |src: &str| -> Vec<String> {
            let (quiz, r) = quiz_of(&format!("---\ntitle: T\n---\n\n{src}"));
            let package = qti::export(&quizmd::build(quiz, &r).unwrap(), version, &qti::Options::default()).unwrap();
            let all: String = package.files.iter().filter(|(n, _)| !n.contains("manifest") && !n.contains("meta")).map(|(_, b)| String::from_utf8_lossy(b).into_owned()).collect();
            let doc_ids = regex::Regex::new(r#"<(?:item ident|assessmentItem [^>]*?identifier)="([^"]+)""#).unwrap();
            doc_ids.captures_iter(&all).map(|c| c[1].to_string()).collect()
        };
        let alone = ids(one);
        let second = ids(&format!("{other}\n{}", one.replace("1.", "2.")));
        assert_eq!(alone.len(), 1, "{alone:?}");
        assert!(second.contains(&alone[0]), "{version:?}: {alone:?} in {second:?}");
    }
}
