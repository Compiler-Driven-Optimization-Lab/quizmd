//! The cases of canvas-sync's internal/quiztext/quiztext_test.go, test for
//! test. `TestFormulaEvaluation` and `TestDefaultTitle` are unit tests in
//! the library; the tests of the structured-to-text converter have no
//! counterpart, because the converter was not ported.

mod common;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use quiztext::formula::format_solution;
use quiztext::model::File;
use quiztext::{build, compile, parse, LinkResolver, MarkdownRenderer, StaticLinks};
use serde_json::{json, Map, Value};

use common::{ARRANGED, GEM5, SCORED};

fn renderer(root: &Path) -> MarkdownRenderer {
    MarkdownRenderer::new(root)
        .with_links(StaticLinks {
            course_id: "1".into(),
            files: BTreeMap::from([("diagram".to_string(), "/courses/1/files/9/preview".to_string())]),
        })
        .with_vars(BTreeMap::from([("due".to_string(), "2026-12-10T23:59:00-07:00".to_string())]))
}

fn built(src: &str) -> File {
    let root = tempfile::tempdir().unwrap();
    compile(src, &renderer(root.path())).unwrap()
}

fn entry(f: &File, i: usize) -> &Map<String, Value> {
    &f.items[i].entry
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("{v} is not a string"))
}

fn write(root: &Path, path: &str, data: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, data).unwrap();
}

#[test]
fn build_sample() {
    let f = built(GEM5);
    assert_eq!(f.title, "Gem5 basics");
    assert_eq!(f.due_at, "2026-12-10T23:59:00-07:00");
    assert!(!f.published);
    assert!(f.instructions.contains("<p>Show your work.</p>"), "{}", f.instructions);
    assert_eq!(f.settings.as_ref().unwrap()["shuffle_answers"], json!(true));
    assert_eq!(f.points_possible, 11.5);

    let slugs = [
        "choice",
        "true-false",
        "multi-answer",
        "numeric",
        "numeric",
        "numeric",
        "numeric",
        "rich-fill-blank",
        "essay",
        "file-upload",
        "rich-fill-blank",
        "formula",
    ];
    assert_eq!(f.items.len(), slugs.len());
    for (i, want) in slugs.iter().enumerate() {
        assert_eq!(entry(&f, i)["interaction_type_slug"], json!(want), "item {}", i + 1);
    }

    let choice = entry(&f, 0);
    let choices = choice["interaction_data"]["choices"].as_array().unwrap();
    let correct = &choices[1]["id"];
    assert_eq!(&choice["scoring_data"]["value"], correct);
    assert_eq!(choice["title"], json!("Predictors"));
    assert_eq!(f.items[0].points_possible, 0.5);
    assert_eq!(choices[1]["item_body"], json!("<p><code>TAGE()</code></p>"));
    assert_eq!(choice["answer_feedback"][text(correct)], json!("<p>TAGE is the best here.</p>"));
    let fb = &choice["feedback"];
    assert_eq!(fb["neutral"], json!("<p>General feedback.</p>"));
    assert_eq!(fb["correct"], json!("<p>Well done.</p>"));
    assert_eq!(fb["incorrect"], json!("<p>Look at stats.txt.</p>"));

    assert_eq!(entry(&f, 1)["scoring_data"]["value"], json!(true));
    assert_eq!(entry(&f, 2)["scoring_data"]["value"].as_array().unwrap().len(), 2);
    assert!(text(&entry(&f, 2)["item_body"]).contains(r#"src="/courses/1/files/9/preview""#), "image alias not resolved");
    assert!(text(&entry(&f, 3)["item_body"]).contains(r#"class="equation_image" title="\sqrt{2}""#), "math not rendered");
    let numeric = [
        json!({"type": "marginOfError", "value": "1.4142", "margin": "0.0001", "margin_type": "absolute"}),
        json!({"type": "marginOfError", "value": "0.028695", "margin": "10", "margin_type": "percent"}),
        json!({"type": "withinARange", "start": "2", "end": "8"}),
        json!({"type": "preciseResponse", "value": "1.345", "precision": "4", "precision_type": "significantDigits"}),
    ];
    for (i, want) in numeric.iter().enumerate() {
        let got = &entry(&f, 3 + i)["scoring_data"]["value"][0];
        for (k, v) in want.as_object().unwrap() {
            assert_eq!(&got[k], v, "numeric {} {k}", i + 4);
        }
    }

    let short = &entry(&f, 7)["scoring_data"]["value"][0];
    assert_eq!(short["scoring_algorithm"], json!("TextRegex"));
    assert!(text(&entry(&f, 7)["item_body"]).contains(r#"<span id="blank_"#));
    assert_eq!(entry(&f, 8)["scoring_data"]["value"], json!("Execution happens in the execute stage."));
    assert!(text(&entry(&f, 8)["item_body"]).contains("<p>Use complete sentences.</p>"));

    let fill = entry(&f, 10);
    let body = text(&fill["item_body"]);
    let blanks = fill["interaction_data"]["blanks"].as_array().unwrap();
    let scores = fill["scoring_data"]["value"].as_array().unwrap();
    assert_eq!((blanks.len(), scores.len()), (4, 4));
    assert_eq!(body.matches(r#"<span id="blank_"#).count(), 4);
    assert!(body.contains("<code>[[not a blank]]</code>"), "{body}");
    for (i, b) in blanks.iter().enumerate() {
        let id = text(&b["id"]);
        assert!(body.contains(&format!("blank_{id}")), "blank {i} is not in the body");
        assert_eq!(scores[i]["id"], json!(id), "blank {i} id does not line up");
    }
    for (i, algorithm) in ["TextCloseEnough", "TextEquivalence", "TextContainsAnswer", "Equivalence"].iter().enumerate() {
        assert_eq!(scores[i]["scoring_algorithm"], json!(algorithm), "blank {i}");
    }
    let dropdown = &blanks[3];
    assert_eq!(dropdown["answer_type"], json!("dropdown"));
    assert_eq!(scores[3]["scoring_data"]["value"], dropdown["choices"][0]["id"]);

    let formula = entry(&f, 11);
    assert!(text(&formula["item_body"]).contains("F=`F` and n=`n`"), "formula variables not marked");
    let value = &formula["scoring_data"]["value"];
    let solutions = value["generated_solutions"].as_array().unwrap();
    assert_eq!(solutions.len(), 5);
    assert_eq!(value["answer_count"], json!("5"));
    assert_eq!(value["numeric"]["margin_type"], json!("percent"));
    for s in solutions {
        let big_f = s["inputs"][0]["value"].as_f64().unwrap();
        let n = s["inputs"][1]["value"].as_f64().unwrap();
        let want = format_solution(1.0 / (1.0 - big_f + big_f / n), false);
        assert_eq!(s["output"], json!(want), "solution for F={big_f} n={n}");
    }
}

#[test]
fn build_is_deterministic() {
    let root = tempfile::tempdir().unwrap();
    let r = renderer(root.path());
    let a = compile(GEM5, &r).unwrap().to_yaml().unwrap();
    let b = compile(GEM5, &r).unwrap().to_yaml().unwrap();
    assert_eq!(a, b, "compiling twice gives different files");
}

#[test]
fn parse_errors() {
    for (name, src) in [
        ("two correct", "Quiz title: x\n1.  q\n*a) a\n*b) b\n"),
        ("no response", "Quiz title: x\n1.  q\n"),
        ("text region", "Quiz title: x\nText: hello\n"),
        ("group", "Quiz title: x\nGROUP\n"),
        ("unknown line", "Quiz title: x\nhello\n"),
        ("blank and choices", "Quiz title: x\n1.  [[a]]\n*a) a\nb)  b\n"),
        ("undeclared var", "Quiz title: x\n1.  q\nFormula: a + b\nVar: a [0, 1] 0\n"),
        ("bad numeric", "Quiz title: x\n1.  q\n=   abc\n"),
        ("executable code", "Quiz title: x\n```{.python .run}\nprint(1)\n```\n"),
        ("orphan choice", "Quiz title: x\n*a) a\n"),
        ("match without ->", "Quiz title: x\n1.  q\nMatch: a b\n"),
        ("empty category", "Quiz title: x\n1.  q\nCategory: A\nCategory: B\n    b\n"),
        ("misnumbered order", "Quiz title: x\n1.  q\n1)  a\n3)  b\n"),
        ("one choice order", "Quiz title: x\n1.  q\n1)  a\n"),
        ("stray distractor", "Quiz title: x\n1.  q\n*a) a\nb)  b\nDistractor: c\n"),
        ("mixed types", "Quiz title: x\n1.  q\nMatch: a -> b\n1)  c\n"),
        ("points on include", "Quiz title: x\nPoints: 2\nInclude: bank/a.question.md\n"),
        ("unknown setting", "Quiz title: x\n---\nshuffled: true\n---\n1.  q\n*a) a\nb)  b\n"),
        ("shuffle an essay", "Quiz title: x\n---\nshuffle: true\n---\n1.  q\n____\n"),
        ("shuffle an order", "Quiz title: x\n---\nshuffle: false\n---\n1.  q\n1)  a\n2)  b\n"),
        ("words of a choice", "Quiz title: x\n---\nmax_words: 10\n---\n1.  q\n*a) a\nb)  b\n"),
        ("backward limit", "Quiz title: x\n---\nmin_words: 10\nmax_words: 5\n---\n1.  q\n____\n"),
        ("files of an essay", "Quiz title: x\n---\nmax_files: 2\n---\n1.  q\n____\n"),
        ("bad scoring", "Quiz title: x\n---\nscoring: most\n---\n1.  q\n[*] a\n[ ] b\n"),
        ("scoring an essay", "Quiz title: x\n---\nscoring: partial\n---\n1.  q\n____\n"),
        ("points of true", "Quiz title: x\n---\nanswer_points: {a: 1}\n---\n1.  q\n*a) True\nb)  False\n"),
        ("no such choice", "Quiz title: x\n---\nanswer_points: {c: 1}\n---\n1.  q\n*a) a\nb)  b\n"),
        ("settings at end", "Quiz title: x\n1.  q\n____\n---\nscoring: partial\n---\n"),
        ("unclosed settings", "Quiz title: x\n---\nscoring: partial\n1.  q\n____\n"),
        ("unclosed comment", "Quiz title: x\n<!-- note\n1.  q\n____\n"),
        ("text after -->", "Quiz title: x\n<!-- note --> 1.  q\n____\n"),
    ] {
        let result = parse(src);
        assert!(result.is_err(), "{name}: no error");
        let err = result.unwrap_err();
        assert!(err.line.is_some() || !err.message.is_empty(), "{name}: an empty error");
    }
}

#[test]
fn comments() {
    let q = parse(
        "Quiz title: x
<!-- a note -->
<!---->
<!--
1.  not a question
*a) a
-->
% a text2qti comment
COMMENT
2.  nor this
END_COMMENT
1.  q
<!-- between a question and its answers -->
*a) a
b)  b
",
    )
    .unwrap();
    assert_eq!(q.questions.len(), 1);
    assert_eq!(q.questions[0].text, "q");
    assert_eq!(q.questions[0].choices.len(), 2);
}

#[test]
fn build_arranged() {
    let f = built(ARRANGED);
    assert_eq!(f.items.len(), 4);
    let m = entry(&f, 0);
    let data = &m["interaction_data"];
    assert_eq!(data["answers"], json!(["1 ns", "1 s", "4 ns"]));
    let prompts = data["questions"].as_array().unwrap();
    let value = &m["scoring_data"]["value"];
    assert_eq!(prompts.len(), 3);
    assert_eq!(value[text(&prompts[2]["id"])], json!("4 ns"));
    assert_eq!(m["scoring_algorithm"], json!("PartialDeep"));
    assert_eq!(m["scoring_data"]["edit_data"]["distractors"], json!(["1 s"]));

    let c = entry(&f, 1);
    let items = c["interaction_data"]["distractors"].as_object().unwrap();
    let order = c["interaction_data"]["category_order"].as_array().unwrap();
    let values = c["scoring_data"]["value"].as_array().unwrap();
    let hardware = values[0]["scoring_data"]["value"].as_array().unwrap();
    assert_eq!((items.len(), order.len(), hardware.len()), (4, 2, 2));
    assert_eq!(values[0]["id"], order[0]);
    assert_eq!(items[text(&hardware[1])]["item_body"], json!("TLB"));

    let o = entry(&f, 2);
    let choices = &o["interaction_data"]["choices"];
    let order = o["scoring_data"]["value"].as_array().unwrap();
    assert_eq!(order.len(), 3);
    assert_eq!(choices[text(&order[0])]["item_body"], json!("<p>L1 <strong>cache</strong></p>"));
    assert_eq!(o["properties"]["top_label"], json!("Fastest"));
    assert_eq!(o["properties"]["include_labels"], json!(true));
    assert_eq!(entry(&f, 3)["properties"]["include_labels"], json!(false), "labels included without labels");
}

#[test]
fn include() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let r = MarkdownRenderer::new(root);
    write(root, "bank/caches/amat.question.md", "Points: 2\n1.  AMAT in ns?\n=   6 +- 0.5\n\n2.  Explain.\n____\n");
    write(root, "bank/order.question.md", "1.  Order.\n1)  a\n2)  b\n");
    let src = "---\ntitle: Q\n---\n1.  First?\n*a) yes\nb)  no\n\nInclude: bank/caches/amat.question.md\nInclude: /bank/order.question.md\n";
    let f = build(parse(src).unwrap(), &r).unwrap();
    assert_eq!(f.items.len(), 4);
    assert_eq!(f.items[1].points_possible, 2.0);
    assert_eq!(f.items[3].entry["interaction_type_slug"], json!("ordering"));
    assert_eq!(f.points_possible, 5.0);
    for (i, item) in f.items.iter().enumerate() {
        assert_eq!(item.position, i as i64 + 1);
    }

    write(root, "bank/nested.question.md", "Include: bank/plain.question.md\n");
    write(root, "bank/settings.question.md", "Quiz title: x\n1.  q\n____\n");
    write(root, "bank/id.question.md", "Id: 5\n1.  q\n____\n");
    write(root, "bank/broken.question.md", "1.  q\n*a) a\n*b) b\n");
    for (include, want) in [
        ("bank/missing.question.md", "no such file"),
        ("bank/quiz.quiz.md", "named like name.question.md"),
        ("../outside.question.md", "from the repository root"),
        ("bank/nested.question.md", "cannot include others"),
        ("bank/settings.question.md", "questions only"),
        ("bank/id.question.md", "belongs in the quiz"),
        ("bank/broken.question.md", "bank/broken.question.md: line 1"),
    ] {
        let result = parse(&format!("Quiz title: Q\nInclude: {include}\n")).and_then(|q| build(q, &r));
        let message = result.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(message.contains(want), "include {include}: {message:?}, want {want:?}");
    }

    // What the reference's Kind.CheckInclude and Kind.Includable do.
    let read = |p: &str| quiztext::Renderer::read_file(&r, p);
    assert!(quiztext::read_questions("bank/broken.question.md", &read).is_err(), "a broken question file passed");
    assert!(quiztext::read_questions("bank/order.question.md", &read).is_ok());
    assert!(quiztext::is_question_file("amat.question.md"));
    assert!(!quiztext::is_question_file("quiz.quiz.md"));
}

#[test]
fn build_settings() {
    let f = built(SCORED);
    let choice = entry(&f, 0);
    let points: Vec<f64> =
        choice["scoring_data"]["values"].as_array().unwrap().iter().map(|v| v["points"].as_f64().unwrap()).collect();
    assert_eq!(choice["scoring_algorithm"], json!("VaryPointsByAnswer"));
    assert_eq!(points, [2.0, 1.0, 0.5]);
    assert_eq!(choice["properties"]["vary_points_by_answer"], json!(true));
    assert_eq!(entry(&f, 1)["scoring_algorithm"], json!("AllOrNothing"));
    assert_eq!(entry(&f, 3)["scoring_algorithm"], json!("DeepEquals"));
    assert_eq!(entry(&built(GEM5), 2)["scoring_algorithm"], json!("PartialScore"));

    assert_eq!(
        entry(&f, 4)["properties"],
        json!({"shuffle_rules": {"choices": {"shuffled": true, "to_lock": []}}, "vary_points_by_answer": false})
    );
    let dropdown = json!({"children": {"choices": {"shuffled": true}}});
    assert_eq!(
        entry(&f, 5)["properties"],
        json!({"shuffle_rules": {"blanks": {"children": {"0": dropdown, "1": dropdown}}}})
    );
    let essay = &entry(&f, 6)["interaction_data"];
    assert_eq!(essay["word_limit_enabled"], json!(true));
    assert_eq!(essay["word_limit_min"], json!(50));
    assert_eq!(essay["word_limit_max"], json!(200));
    assert_eq!(essay["word_count"], json!(true));
    assert_eq!(essay["spell_check"], json!(true));
    assert_eq!(essay["rce"], json!(false));
    assert_eq!(entry(&f, 7)["interaction_data"], json!({"files_count": 3, "restrict_count": true}));

    // A question file's first --- block is its first question's.
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "q.question.md", "---\nscoring: all-or-nothing\n---\n1.  q\n[*] a\n[ ] b\n");
    let f = compile("Quiz title: Q\nInclude: q.question.md\n", &MarkdownRenderer::new(root.path())).unwrap();
    assert_eq!(f.items[0].entry["scoring_algorithm"], json!("AllOrNothing"));
}

/// Records each repository file it is asked for.
struct Recorder(Rc<RefCell<Vec<String>>>);

impl LinkResolver for Recorder {
    fn resolves_repo_files(&self) -> bool {
        true
    }

    fn repo_file(&self, path: &str, _image: bool) -> Result<Option<String>, String> {
        self.0.borrow_mut().push(path.to_string());
        Ok(Some("/courses/1/files/3/preview".to_string()))
    }
}

/// A question file's ./ links are relative to it, not to the quiz.
#[test]
fn included_question_links() {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "bank/caches/q.question.md", "1.  See ![x](./fig.png).\n____\n");
    let asked = Rc::new(RefCell::new(Vec::new()));
    let mut r = MarkdownRenderer::new(root.path()).with_links(Recorder(asked.clone()));
    r.dir = "modules/week-1".to_string();
    let f = compile("Quiz title: Q\n1.  Own ![y](./own.png)\n____\n\nInclude: bank/caches/q.question.md\n", &r).unwrap();
    assert_eq!(*asked.borrow(), ["modules/week-1/own.png", "bank/caches/fig.png"]);
    assert!(text(&f.items[1].entry["item_body"]).contains(r#"src="/courses/1/files/3/preview""#));
}

/// Outcome keys are read and kept; aligning them is the caller's business.
#[test]
fn outcomes_front_matter() {
    for front in ["outcomes: [co1, co2]", "outcomes: co1, co2"] {
        let f = built(&format!("---\ntitle: Q\n{front}\n---\n1.  Why?\n____\n"));
        assert_eq!(f.outcomes, ["co1", "co2"], "{front}");
        let again = File::from_yaml(&f.to_yaml().unwrap()).unwrap();
        assert_eq!(again.outcomes, ["co1", "co2"], "{front}: after a round trip through YAML");
    }
}
