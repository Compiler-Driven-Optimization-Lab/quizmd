//! Compiling a parsed quiz to the structured quiz ([`crate::model::File`]):
//! item structure, choice and blank IDs, and HTML are generated.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::formula::{format_solution, parse_expr, FormulaAnswer, Pcg, Var};
use crate::gofmt::{fixed, parse_float, quote_meta};
use crate::include::expand;
use crate::inline::{any_of_pattern, equation, parse_blank, parse_blank2, protect, restore, Blank, BlankKind};
use crate::model::{self, File, Item};
use crate::parse::{parse, shuffles, Answer, Question, QuestionType, Quiz, Settings};
use crate::diag::{Diagnostic, Severity};
use crate::render::{dir_of, Renderer};

/// Reads a text quiz and compiles it.
pub fn compile(src: &str, r: &dyn Renderer) -> Result<File> {
    build(parse(src)?, r)
}

const FRONT_KEYS: &[&str] =
    &["title", "published", "points_possible", "grading_type", "group", "outcomes", "due_at", "unlock_at", "lock_at", "instructions", "quiz_settings"];

/// Compiles a parsed quiz. Its items have no IDs. Stops at the first
/// error, as the reference does; [`build_all`] reports every one.
pub fn build(q: Quiz, r: &dyn Renderer) -> Result<File> {
    let mut errors = Vec::new();
    match build_in(q, r, &mut errors, false) {
        Some(f) if errors.is_empty() => Ok(f),
        _ => Err(errors.swap_remove(0)),
    }
}

/// Compiles a parsed quiz, going on past a mistake to find the rest: one
/// diagnostic for each setting of the front matter and each question that
/// cannot be compiled, in the order of the file. `file` names the quiz in
/// them.
pub fn build_all(q: Quiz, r: &dyn Renderer, file: &str) -> std::result::Result<File, Vec<Diagnostic>> {
    let mut errors = Vec::new();
    match build_in(q, r, &mut errors, true) {
        Some(f) if errors.is_empty() => Ok(f),
        _ => Err(errors
            .into_iter()
            .map(|e| Diagnostic {
                code: if e.code.is_empty() { "compile" } else { e.code }.to_string(),
                severity: Severity::Error,
                file: e.file.unwrap_or_else(|| file.to_string()),
                line: e.line.unwrap_or(0),
                message: e.message,
            })
            .collect()),
    }
}

/// The compiler proper. With `all`, an error is recorded and the work goes
/// on with an empty value in its place; without, the first one ends it.
fn build_in(mut q: Quiz, r: &dyn Renderer, errors: &mut Vec<Error>, all: bool) -> Option<File> {
    // What a failed step leaves: its error, and a default to go on with.
    macro_rules! check {
        ($result:expr) => {
            match $result {
                Ok(v) => v,
                Err(e) => {
                    errors.push(e);
                    if !all {
                        return None;
                    }
                    Default::default()
                }
            }
        };
    }
    // 1.x reads math and blanks in indented code, as its reference does.
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            crate::inline::INDENTED_CODE.set(true);
        }
    }
    let _restore = Restore;
    crate::inline::INDENTED_CODE.set(q.syntax2);
    let mut f = File::default();
    if let Err(e) = expand(&mut q, &|p| r.read_file(p)) {
        errors.push(e.coded("include"));
        return None;
    }
    let front = q.front.clone().unwrap_or_default();
    for key in front.keys() {
        if !FRONT_KEYS.contains(&key.as_str()) {
            check!(Err::<(), _>(Error::new(format!("front matter: unknown key {key:?} (expected one of {})", FRONT_KEYS.join(", "))).coded("front-matter")));
        }
    }
    let text = |key: &str| -> Result<String> {
        match front.get(key) {
            None | Some(Value::Null) => Ok(String::new()),
            Some(v) => {
                let s = model::str(v);
                if s.contains("{{") {
                    r.template(key, &s).map_err(|e| e.coded("template"))
                } else {
                    Ok(s)
                }
            }
        }
    };
    f.title = check!(text("title"));
    f.grading_type = check!(text("grading_type"));
    f.group = check!(text("group"));
    f.due_at = check!(text("due_at"));
    f.unlock_at = check!(text("unlock_at"));
    f.lock_at = check!(text("lock_at"));
    let mut instructions = check!(text("instructions"));
    if f.title.is_empty() {
        f.title = q.title.clone();
    }
    if f.title.is_empty() && errors.is_empty() {
        check!(Err::<(), _>(Error::new("quiz needs a title (front matter title or a Quiz title: line)").coded("front-matter")));
    }
    if let Some(v) = front.get("published") {
        f.published = check!(v.as_bool().ok_or_else(|| Error::new("front matter: published must be true or false").coded("front-matter")));
    }
    if instructions.is_empty() {
        instructions = q.description.clone();
    }
    if !instructions.is_empty() {
        f.instructions = check!(render_text(&instructions, r, None, None).map_err(|e| e.context("instructions").coded("render")));
    }
    if let Some(Value::Object(s)) = front.get("quiz_settings") {
        f.settings = Some(s.clone());
    }
    match front.get("outcomes") {
        None | Some(Value::Null) => {}
        Some(Value::String(s)) => {
            let s = s.trim();
            let s = s.strip_prefix('[').unwrap_or(s);
            let s = s.strip_suffix(']').unwrap_or(s);
            f.outcomes = s.split([',', ' ']).filter(|g| !g.is_empty()).map(String::from).collect();
        }
        Some(Value::Array(a)) => f.outcomes = a.iter().map(model::str).collect(),
        Some(_) => check!(Err(Error::new("front matter: outcomes is a list of outcomes' vendor_guids").coded("front-matter"))),
    }
    apply_options(&mut f, &q.options);

    let mut total = 0.0;
    for (i, question) in q.questions.iter().enumerate() {
        // ./ links in a question file are relative to that file.
        let dir = (!question.file.is_empty()).then(|| dir_of(&question.file));
        let place = |e: Error| {
            let at = Error { line: Some(question.line), file: None, ..e };
            if question.file.is_empty() {
                at
            } else {
                at.in_file(&question.file)
            }
        };
        if all {
            SOFT.with(|s| *s.borrow_mut() = Some(Vec::new()));
        }
        let built = build_item(i, question, &q, r, dir.as_deref());
        let soft = SOFT.with(|s| s.borrow_mut().take()).unwrap_or_default();
        errors.extend(soft.into_iter().map(place));
        let mut it: Item = check!(built.map_err(place));
        it.position = i as i64 + 1;
        it.entry.values_mut().for_each(whole_numbers);
        it.pool = question.pool;
        if q.syntax2 {
            it.key = question.key.clone();
        }
        if question.pool.is_none() {
            total += it.points_possible;
        }
        f.items.push(it);
    }
    f.syntax2 = q.syntax2;
    for p in &q.pools {
        total += p.pick as f64 * p.points_each;
        f.pools.push(model::Pool { title: p.title.clone(), pick: p.pick, points_each: p.points_each });
    }
    f.points_possible = total;
    if let Some(v) = front.get("points_possible") {
        f.points_possible = check!(v.as_f64().ok_or_else(|| Error::new("front matter: points_possible must be a number").coded("front-matter")));
    }
    Some(f)
}

fn whole_numbers(v: &mut Value) {
    match v {
        Value::Number(n) if n.is_f64() => {
            let f = n.as_f64().unwrap_or(0.0);
            if f.fract() == 0.0 && f.abs() < 1e15 {
                *v = json!(f as i64);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(whole_numbers),
        Value::Object(m) => m.values_mut().for_each(whole_numbers),
        _ => {}
    }
}

fn apply_options(f: &mut File, opts: &BTreeMap<String, bool>) {
    if opts.is_empty() {
        return;
    }
    let settings = f.settings.get_or_insert_with(Map::new);
    for (name, &v) in opts {
        match name.as_str() {
            "shuffle answers" => {
                settings.insert("shuffle_answers".into(), json!(v));
            }
            "one question at a time" => {
                settings.insert("one_at_a_time_type".into(), json!(if v { "question" } else { "none" }));
            }
            "can't go back" => {
                settings.insert("allow_backtracking".into(), json!(!v));
            }
            "show correct answers" => {
                let rv = settings.entry("result_view_settings").or_insert_with(|| json!({}));
                if !rv.is_object() {
                    *rv = json!({});
                }
                rv["display_item_correct_answer"] = json!(v);
            }
            _ => {}
        }
    }
}

fn build_item(index: usize, q: &Question, quiz: &Quiz, r: &dyn Renderer, dir: Option<&str>) -> Result<Item> {
    use QuestionType::*;
    let opts = &quiz.options;
    let v2 = quiz.syntax2;
    let kind = q.kind.ok_or_else(|| Error::new("question has no type"))?;
    if kind == Verbatim {
        return Ok(q.item.clone().unwrap_or_default());
    }
    if kind == Stimulus {
        let body = render_text(&q.text, r, dir, None)?;
        let entry = json!({"title": q.title, "body": body, "instructions": "", "source_url": "", "orientation": "top", "passage": true});
        return Ok(Item { id: q.id.clone(), entry_type: "Stimulus".into(), entry: into_map(entry), ..Default::default() });
    }
    // A key names a question for good, so its IDs survive rewording.
    let mut ids = IdSource::new(if v2 && !q.key.is_empty() { format!("key\0{}", q.key) } else { format!("{index}\0{}", q.text) });
    // Code in double backticks is literal even when it names a variable.
    let mut literals: Vec<String> = Vec::new();
    let mut text = q.text.clone();
    if v2 && kind == Formula {
        for v in q.formula.iter().flat_map(|f| &f.vars) {
            let token = format!("QZXLIT{}X", literals.len());
            let code = format!("``{}``", v.name);
            if text.contains(&code) {
                text = text.replace(&code, &token);
                literals.push(format!("<code>{}</code>", v.name));
            } else {
                literals.push(String::new());
            }
        }
    }
    let title = match (q.title.is_empty(), v2) {
        (false, _) => q.title.clone(),
        (true, false) => default_title(&q.text),
        // A blank's answer does not belong in a title.
        (true, true) => {
            let (protected, spans) = protect(&q.text);
            default_title(&restore(&protected, &spans, |s| if s.math { format!("${}$", s.text) } else { "____".to_string() }))
        }
    };
    let mut entry = into_map(json!({
        "title": title,
        "calculator_type": "none",
        "properties": {},
        "answer_feedback": {},
        "feedback": {},
    }));
    let mut blanks: Vec<Blank> = Vec::new();
    let mut body = {
        let mut blank_fn = |text: &str| -> Result<String> {
            blanks.push(if v2 { parse_blank2(text).map_err(|e| Error::new(e.1))? } else { parse_blank(text)? });
            Ok(format!(r#"<span id="blank_{}"></span>"#, ids.next("blank")))
        };
        render_text(&text, r, dir, Some(&mut blank_fn))?
    };
    let mut feedback = Map::new();
    for (key, text) in [("neutral", &q.feedback), ("correct", &q.correct), ("incorrect", &q.incorrect)] {
        if !text.is_empty() {
            feedback.insert(key.into(), json!(render_text(text, r, dir, None)?));
        }
    }
    entry.insert("feedback".into(), Value::Object(feedback));

    let shuffled = shuffles(&q.settings, opts.get("shuffle answers").copied().unwrap_or(false));
    let default_settings = Settings::default();
    let set = q.settings.as_ref().unwrap_or(&default_settings);
    macro_rules! put {
        ($key:expr, $v:expr $(,)?) => {
            entry.insert($key.into(), $v)
        };
    }
    match kind {
        TrueFalse => {
            put!("interaction_type_slug", json!("true-false"));
            put!("interaction_data", json!({"true_choice": "True", "false_choice": "False"}));
            put!("scoring_algorithm", json!("Equivalence"));
            put!("scoring_data", json!({"value": q.true_false.unwrap_or(false)}));
        }
        Choice | Multi => {
            let (choices, correct, answer_feedback) = build_choices(&q.choices, &mut ids, r, dir)?;
            put!("answer_feedback", Value::Object(answer_feedback));
            let mut properties = json!({"shuffle_rules": {"choices": {"shuffled": shuffled, "to_lock": []}}});
            if kind == Choice {
                properties["vary_points_by_answer"] = json!(!set.answer_points.is_empty());
                put!("interaction_type_slug", json!("choice"));
                put!("scoring_algorithm", json!("Equivalence"));
                let mut scoring = json!({"value": correct[0]});
                if !set.answer_points.is_empty() {
                    let values: Vec<Value> = choices
                        .iter()
                        .enumerate()
                        .map(|(i, c)| {
                            let id = model::str(model::field(c, "id"));
                            let letter = ((b'a' + i as u8) as char).to_string();
                            let pts = match set.answer_points.get(&letter) {
                                Some(p) => *p,
                                None if id == correct[0] => q.points,
                                None => 0.0,
                            };
                            json!({"value": id, "points": pts})
                        })
                        .collect();
                    put!("scoring_algorithm", json!("VaryPointsByAnswer"));
                    scoring["values"] = Value::Array(values);
                }
                put!("scoring_data", scoring);
            } else {
                put!("interaction_type_slug", json!("multi-answer"));
                put!("scoring_algorithm", json!(if set.scoring == "all-or-nothing" { "AllOrNothing" } else { "PartialScore" }));
                put!("scoring_data", json!({"value": correct}));
            }
            put!("interaction_data", json!({"choices": choices}));
            put!("properties", properties);
        }
        Short | Fill => {
            if kind == Short {
                // New Quizzes has no short answer type; it is one blank.
                let b = if v2 && q.answers.len() > 1 {
                    let mut b = Blank::new(BlankKind::Regex, any_of_pattern(&q.answers));
                    b.display = q.answers[0].clone();
                    b
                } else if q.answers.len() > 1 {
                    let alts: Vec<String> = q.answers.iter().map(|a| quote_meta(a)).collect();
                    Blank::new(BlankKind::Regex, format!(r"^\s*(?:{})\s*$", alts.join("|")))
                } else {
                    Blank::new(BlankKind::Exact, q.answers[0].clone())
                };
                blanks.push(b);
                body.push_str(&format!("\n<p><span id=\"blank_{}\"></span></p>", ids.next("blank")));
            }
            fill_blanks(&mut entry, &body, &blanks, &mut ids, shuffled);
        }
        Numeric => {
            let values: Vec<Value> = q
                .numeric
                .iter()
                .map(|n| {
                    let mut v = into_map(json!({"id": ids.next("answer"), "type": n.kind}));
                    for (k, s) in [
                        ("value", &n.value),
                        ("margin", &n.margin),
                        ("margin_type", &n.margin_type),
                        ("start", &n.start),
                        ("end", &n.end),
                        ("precision", &n.precision),
                        ("precision_type", &n.precision_type),
                    ] {
                        if !s.is_empty() {
                            v.insert(k.into(), json!(s));
                        }
                    }
                    Value::Object(v)
                })
                .collect();
            put!("interaction_type_slug", json!("numeric"));
            put!("interaction_data", json!({}));
            put!("scoring_algorithm", json!("Numeric"));
            put!("scoring_data", json!({"value": values}));
        }
        Essay => {
            let (data, props) = essay_data(set);
            put!("interaction_type_slug", json!("essay"));
            put!("interaction_data", data);
            put!("properties", props);
            put!("scoring_algorithm", json!("None"));
            put!("scoring_data", json!({"value": q.grader_notes}));
        }
        Upload => {
            put!("interaction_type_slug", json!("file-upload"));
            put!("interaction_data", upload_data(set));
            put!("properties", json!({"allowed_types": q.types, "restrict_types": !q.types.is_empty()}));
            put!("scoring_algorithm", json!("None"));
            put!("scoring_data", json!({"value": ""}));
        }
        Matching => {
            let (mut questions, mut matches) = (Vec::new(), Vec::new());
            let mut answers: Vec<String> = Vec::new();
            let mut value = Map::new();
            for m in &q.matches {
                let id = ids.next("match");
                questions.push(json!({"id": id, "item_body": m.prompt}));
                matches.push(json!({"answer_body": m.answer, "question_id": id, "question_body": m.prompt}));
                value.insert(id, json!(m.answer));
                if !answers.contains(&m.answer) {
                    answers.push(m.answer.clone());
                }
            }
            for d in &q.distractors {
                if answers.contains(d) {
                    return Err(Error::new(format!("distractor {d:?} is also an answer")).coded("distractor-is-answer"));
                }
                answers.push(d.clone());
            }
            // Sorted, so that the answers' order does not give away the matches.
            answers.sort();
            put!("interaction_type_slug", json!("matching"));
            put!("interaction_data", json!({"answers": answers, "questions": questions}));
            put!("properties", json!({"shuffle_rules": {"questions": {"shuffled": shuffled}}}));
            put!("scoring_algorithm", json!(if set.scoring == "all-or-nothing" { "DeepEquals" } else { "PartialDeep" }));
            put!("scoring_data", json!({"value": value, "edit_data": {"matches": matches, "distractors": q.distractors}}));
        }
        Category => {
            let (mut categories, mut items) = (Map::new(), Map::new());
            let (mut order, mut value) = (Vec::new(), Vec::new());
            let mut add = |ids: &mut IdSource, text: &str| {
                let id = ids.next("item");
                items.insert(id.clone(), json!({"id": id, "item_body": text}));
                id
            };
            for g in &q.categories {
                let id = ids.next("category");
                categories.insert(id.clone(), json!({"id": id, "item_body": g.name}));
                order.push(json!(id));
                let members: Vec<String> = g.items.iter().map(|text| add(&mut ids, text)).collect();
                value.push(json!({"id": id, "scoring_algorithm": "AllOrNothing", "scoring_data": {"value": members}}));
            }
            for d in &q.distractors {
                add(&mut ids, d);
            }
            put!("interaction_type_slug", json!("categorization"));
            // Canvas calls every item to sort a distractor, right or wrong.
            put!("interaction_data", json!({"categories": categories, "distractors": items, "category_order": order}));
            put!("properties", json!({"shuffle_rules": {"questions": {"shuffled": shuffled}}}));
            put!("scoring_algorithm", json!("Categorization"));
            put!("scoring_data", json!({"value": value, "score_method": "all_or_nothing"}));
        }
        Ordering => {
            let mut choices = Map::new();
            let mut value = Vec::new();
            for text in &q.order {
                let id = ids.next("choice");
                let body = render_text(text, r, dir, None)?;
                choices.insert(id.clone(), json!({"id": id, "item_body": body}));
                value.push(json!(id));
            }
            put!("interaction_type_slug", json!("ordering"));
            put!("interaction_data", json!({"choices": choices}));
            put!(
                "properties",
                json!({
                    "top_label": q.labels[0], "bottom_label": q.labels[1], "include_labels": q.labels.iter().any(|l| !l.is_empty()),
                    "shuffle_rules": null, "display_answers_paragraph": false,
                }),
            );
            put!("scoring_algorithm", json!("DeepEquals"));
            put!("scoring_data", json!({"value": value}));
        }
        Formula => {
            let f = q.formula.as_ref().ok_or_else(|| Error::new("a formula question needs a Formula: line").coded("formula-missing"))?;
            let seed = if v2 { formula_seed(&quiz.seed, f) } else { ids.seed.clone() };
            let value = build_formula(f, &seed)?;
            body = formula_vars(body, &f.vars);
            for (i, code) in literals.iter().enumerate() {
                body = body.replace(&format!("QZXLIT{i}X"), code);
            }
            put!("interaction_type_slug", json!("formula"));
            put!("interaction_data", json!({}));
            put!("scoring_algorithm", json!("Numeric"));
            put!("scoring_data", json!({"value": value}));
        }
        Verbatim | Stimulus | Include => {}
    }
    entry.insert("item_body".into(), json!(body));
    if kind != Fill && kind != Short && !blanks.is_empty() {
        return Err(Error::new("[[blanks]] belong in fill-in-the-blank questions").coded("blank-misplaced"));
    }
    Ok(Item { id: q.id.clone(), entry_type: "Item".into(), points_possible: q.points, entry, ..Default::default() })
}

fn into_map(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

type Choices = (Vec<Value>, Vec<String>, Map<String, Value>);

fn build_choices(answers: &[Answer], ids: &mut IdSource, r: &dyn Renderer, dir: Option<&str>) -> Result<Choices> {
    let (mut choices, mut correct, mut feedback) = (Vec::new(), Vec::new(), Map::new());
    for (i, a) in answers.iter().enumerate() {
        let id = ids.next("choice");
        let body = render_text(&a.text, r, dir, None)?;
        choices.push(json!({"id": id, "position": i + 1, "item_body": body}));
        if a.correct {
            correct.push(id.clone());
        }
        if !a.feedback.is_empty() {
            feedback.insert(id, json!(render_text(&a.feedback, r, dir, None)?));
        }
    }
    Ok((choices, correct, feedback))
}

fn fill_blanks(entry: &mut Map<String, Value>, body: &str, blanks: &[Blank], ids: &mut IdSource, shuffled: bool) {
    ids.reset("blank");
    let (mut data, mut scoring) = (Vec::new(), Vec::new());
    let mut children = Map::new();
    // working_item_body is the editor's form of the body, with each blank
    // written as its answer in backticks. Canvas fails (HTTP 502) when the
    // two disagree.
    let mut working = body.to_string();
    for (i, b) in blanks.iter().enumerate() {
        let id = ids.next("blank");
        children.insert(i.to_string(), json!({"children": null}));
        let mut bd = json!({"id": id, "answer_type": "openEntry", "choices": null});
        let shown = if b.display.is_empty() { &b.answer } else { &b.display };
        let mut sd = json!({"blank_text": shown, "value": b.answer});
        let algorithm = match b.kind {
            BlankKind::Exact => "TextEquivalence",
            BlankKind::Close => {
                sd["edit_distance"] = json!(b.distance);
                sd["ignore_case"] = json!(true);
                "TextCloseEnough"
            }
            BlankKind::Contains => "TextContainsAnswer",
            BlankKind::Regex => "TextRegex",
            BlankKind::Select => {
                let mut choices = Vec::new();
                for (j, c) in b.choices.iter().enumerate() {
                    let cid = ids.next("blank-choice");
                    choices.push(json!({"id": cid, "item_body": c.text, "position": (j + 1).to_string()}));
                    if c.correct {
                        sd = json!({"blank_text": c.text, "value": cid});
                    }
                }
                bd["answer_type"] = json!("dropdown");
                bd["choices"] = Value::Array(choices);
                children.insert(i.to_string(), json!({"children": {"choices": {"shuffled": shuffled}}}));
                "Equivalence"
            }
        };
        let span = format!(r#"<span id="blank_{id}"></span>"#);
        working = working.replacen(&span, &format!("`{}`", model::str(&sd["blank_text"])), 1);
        data.push(bd);
        scoring.push(json!({"id": id, "scoring_algorithm": algorithm, "scoring_data": sd}));
    }
    entry.insert("interaction_type_slug".into(), json!("rich-fill-blank"));
    entry.insert("interaction_data".into(), json!({"blanks": data}));
    entry.insert("properties".into(), json!({"shuffle_rules": {"blanks": {"children": children}}}));
    entry.insert("scoring_algorithm".into(), json!("MultipleMethods"));
    entry.insert("scoring_data".into(), json!({"value": scoring, "working_item_body": working}));
}

/// An essay's interaction data and properties. Canvas keeps most options
/// in both.
fn essay_data(set: &Settings) -> (Value, Value) {
    let limited = set.min_words != 0 || set.max_words != 0;
    let least = if set.min_words != 0 { json!(set.min_words) } else { Value::Null };
    let most = if set.max_words != 0 { json!(set.max_words) } else { Value::Null };
    let data = json!({
        "essay": null, "file_upload": false, "rce": set.rich_text.unwrap_or(true), "spell_check": set.spell_check,
        "userResponse": {"value": {}}, "word_count": set.word_count,
        "word_limit_enabled": limited, "word_limit_max": most, "word_limit_min": least,
    });
    let props = json!({
        "rich_content_editor": false, "show_word_count": set.word_count, "spell_check": set.spell_check,
        "word_limit": limited, "word_limit_max": set.max_words, "word_limit_min": set.min_words,
    });
    (data, props)
}

fn upload_data(set: &Settings) -> Value {
    if set.max_files == 0 {
        json!({"files_count": 1, "restrict_count": false})
    } else {
        json!({"files_count": set.max_files, "restrict_count": true})
    }
}

/// Evaluates the formula at random values of its variables to produce the
/// solutions New Quizzes grades against. The values derive from the
/// question, so compiling again gives the same solutions.
/// What a 2.0 formula's generated values derive from: the quiz's seed and
/// the variables, so that rewording a question does not change them.
pub(crate) fn formula_seed(quiz_seed: &str, f: &FormulaAnswer) -> String {
    let vars: Vec<String> = f.vars.iter().map(|v| format!("{} {} {} {}", v.name, v.min, v.max, v.precision)).collect();
    format!("{quiz_seed}\0{}\0", vars.join("\0"))
}

pub(crate) fn build_formula(f: &FormulaAnswer, seed: &str) -> Result<Value> {
    let e = parse_expr(&f.expr).map_err(Error::new)?;
    let sum = Sha256::digest(format!("{seed}{}", f.expr).as_bytes());
    let word = |i: usize| u64::from_le_bytes(sum[i..i + 8].try_into().expect("eight bytes"));
    let mut rng = Pcg::new(word(0), word(8));

    let variables: Vec<Value> = f
        .vars
        .iter()
        .map(|v| json!({"name": v.name, "min": fixed(v.min, v.precision), "max": fixed(v.max, v.precision), "precision": v.precision}))
        .collect();
    let mut solutions = Vec::new();
    while solutions.len() < f.count {
        let mut inputs = Vec::new();
        let mut env = BTreeMap::new();
        let mut out = None;
        for _ in 0..100 {
            inputs.clear();
            for v in &f.vars {
                let x = v.min + rng.float64() * (v.max - v.min);
                let x = parse_float(&fixed(x, v.precision)).unwrap_or(x);
                env.insert(v.name.clone(), x);
                inputs.push(json!({"name": v.name, "value": x}));
            }
            if let Ok(y) = e.eval(&env) {
                if y.is_finite() {
                    out = Some(y);
                    break;
                }
            }
        }
        let out = out.ok_or_else(|| Error::new("formula has no finite value over its variables' ranges").coded("formula-no-value"))?;
        solutions.push(json!({"inputs": inputs, "output": format_solution(out, f.scientific)}));
    }
    let numeric = if f.margin.is_empty() {
        json!({"type": "exactResponse"})
    } else {
        json!({"type": "marginOfError", "margin": f.margin, "margin_type": f.margin_type})
    };
    Ok(json!({
        "formula": f.expr,
        "variables": variables,
        "answer_count": f.count.to_string(),
        "numeric": numeric,
        "scientific_notation": f.scientific,
        "generated_solutions": solutions,
    }))
}

/// Writes a formula's variables as New Quizzes expects them in the
/// question, `` `name` ``, whether the source quoted them as code or not.
fn formula_vars(mut body: String, vars: &[Var]) -> String {
    for v in vars {
        body = body.replace(&format!("<code>{}</code>", v.name), &format!("`{}`", v.name));
    }
    body
}

type BlankFn<'a> = &'a mut dyn FnMut(&str) -> Result<String>;

thread_local! {
    /// While every error of a question is wanted: those of its texts so
    /// far. Each such text is compiled as empty, and the question goes on.
    static SOFT: std::cell::RefCell<Option<Vec<Error>>> = const { std::cell::RefCell::new(None) };
}

/// Keeps an error of one text for the end of its question, if they are
/// being gathered.
fn soften(e: Error) -> Result<String> {
    SOFT.with(|s| match s.borrow_mut().as_mut() {
        Some(list) => {
            if !list.contains(&e) {
                list.push(e);
            }
            Ok(String::new())
        }
        None => Err(e),
    })
}

/// Renders Markdown with math as Canvas equations and, when `blank_fn` is
/// set, `[[blanks]]` as the HTML it returns.
fn render_text(md: &str, r: &dyn Renderer, dir: Option<&str>, mut blank_fn: Option<BlankFn>) -> Result<String> {
    let (protected, spans) = protect(md);
    let out = match r.fragment(&protected, dir) {
        Ok(out) => out,
        Err(e) => return soften(e),
    };
    let mut blank_err = None;
    let out = restore(&out, &spans, |s| {
        if s.math {
            return equation(&s.text);
        }
        let Some(f) = blank_fn.as_mut() else {
            blank_err.get_or_insert(Error::new("[[blanks]] belong in question text").coded("blank-misplaced"));
            return String::new();
        };
        f(&s.text).unwrap_or_else(|e| {
            blank_err.get_or_insert(e);
            String::new()
        })
    });
    match blank_err {
        Some(e) => soften(e),
        None => Ok(out),
    }
}

/// Derives UUID-shaped IDs for a question's parts from the question, so
/// that compiling twice gives the same IDs.
struct IdSource {
    seed: String,
    counts: BTreeMap<String, usize>,
}

impl IdSource {
    fn new(seed: String) -> Self {
        IdSource { seed, counts: BTreeMap::new() }
    }

    fn next(&mut self, kind: &str) -> String {
        let n = self.counts.entry(kind.to_string()).or_insert(0);
        let sum = Sha256::digest(format!("{}\0{kind}\0{n}", self.seed).as_bytes());
        *n += 1;
        let h: String = sum[..16].iter().map(|b| format!("{b:02x}")).collect();
        format!("{}-{}-4{}-a{}-{}", &h[..8], &h[8..12], &h[13..16], &h[17..20], &h[20..32])
    }

    /// Restarts a kind's sequence, so blanks rendered in the body and
    /// listed in the item data get the same IDs.
    fn reset(&mut self, kind: &str) {
        self.counts.insert(kind.to_string(), 0);
    }
}

/// A Markdown link or image, whose text stays in a title.
static LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!?\[([^\]]*)\]\([^)]*\)").unwrap());
static MARKUP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[*_`#>\[\]$]|<[^>]*>").unwrap());

/// Names an untitled question after its text, which unlike its number does
/// not change when questions are inserted before it.
pub fn default_title(text: &str) -> String {
    let line = text.trim().split('\n').next().unwrap_or("");
    let line = LINK_RE.replace_all(line, "$1");
    let line = MARKUP_RE.replace_all(&line, "");
    let mut line = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > 50 {
        line = format!("{}…", line.chars().take(50).collect::<String>().trim());
    }
    if line.is_empty() {
        "Question".into()
    } else {
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_titles() {
        for (text, want) in [
            ("Explain [the cache](/courses/1/pages/caches).", "Explain the cache."),
            ("See ![a diagram](img/x.png) and `code` **here**", "See a diagram and code here"),
            ("[[64]] bytes per line", "64 bytes per line"),
            ("", "Question"),
        ] {
            assert_eq!(default_title(text), want);
        }
    }
}
