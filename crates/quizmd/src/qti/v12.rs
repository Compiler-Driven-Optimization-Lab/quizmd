//! QTI 1.2 as Canvas writes it: New Quizzes' own export, whose question
//! types and extensions (blanks, categorization, ordering, formulas, essay
//! options) Canvas reads back into New Quizzes.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use super::html::absolute_links;
use super::xml::{document, el, plain, text, Kid, Node};
use super::{base_url, hash_id, Code, ItemError, Options, Package};
use crate::error::{Error, Result};
use crate::gofmt::{exponent, float as num, parse_float, round_significant};
use crate::model::{field, get, is_false, is_true, list, num64, str, File, Item};

const NS: &str = "http://www.imsglobal.org/xsd/ims_qtiasiv1p2";
const SCHEMA: &str = "http://www.imsglobal.org/xsd/ims_qtiasiv1p2 http://www.imsglobal.org/xsd/ims_qtiasiv1p2p1.xsd";
const CC_NS: &str = "http://www.imsglobal.org/xsd/imsccv1p1/imscp_v1p1";
const CANVAS_NS: &str = "http://canvas.instructure.com/xsd/cccv1p0";
const CANVAS_XSD: &str = "http://canvas.instructure.com/xsd/cccv1p0 https://canvas.instructure.com/xsd/cccv1p0.xsd";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
const QTI_TYPE: &str = "imsqti_xmlv1p2";
const META_TYPE: &str = "associatedcontent/imscc_xmlv1p1/learning-application-resource";
const FULL_SCORE: &str = "100";

/// What an item's conversion needs: the base URL and where to report.
struct Ctx<'a> {
    base: Option<&'a url::Url>,
    package: &'a mut Package,
    location: String,
}

impl Ctx<'_> {
    fn warn(&mut self, code: Code, message: String) {
        self.package.warn(code, &self.location, message);
    }

    /// HTML held as text, with its links made absolute.
    fn mattext(&self, html: &str) -> Node {
        el("mattext", &[("texttype", "text/html")]).add(text(absolute_links(self.base, html)))
    }

    fn itemfeedback(&self, ident: &str, html: &str) -> Node {
        el("itemfeedback", &[("ident", ident)]).add(el("flow_mat", &[]).add(el("material", &[]).add(self.mattext(html))))
    }
}

/// Converts a quiz to a QTI 1.2 package in Canvas's form: a manifest, the
/// assessment, and Canvas's quiz settings beside it. Canvas matches the
/// three by one identifier, derived from the quiz's title.
pub(crate) fn export(f: &File, options: &Options) -> Result<Package> {
    let mut p = Package::default();
    let base = base_url(options)?;
    let ident = hash_id(&f.title);
    let mut section = el("section", &[("ident", "root_section")]);
    let mut n = 0;
    super::omit_pools(f, "Canvas QTI 1.2", &mut p);
    // An item is named by its place in the quiz as written, pools included.
    let places: Vec<usize> = f.items.iter().enumerate().filter(|(_, it)| f.pools.is_empty() || it.pool.is_none()).map(|(i, _)| i + 1).collect();
    let flat;
    let f = if f.pools.is_empty() {
        f
    } else {
        flat = super::without_pools(f);
        &flat
    };
    for (i, it) in f.items.iter().enumerate() {
        let mut c = Ctx { base: base.as_ref(), package: &mut p, location: format!("item {}", places.get(i).copied().unwrap_or(i + 1)) };
        // A keyed question keeps its identifier wherever it stands.
        let id = if it.key.is_empty() { hash_id(&format!("{ident}\0{i}")) } else { hash_id(&format!("{ident}\0key\0{}", it.key)) };
        let item = match it.entry_type.as_str() {
            "BankEntry" => {
                c.warn(Code::BankEntryOmitted, "left out an item bank entry, whose questions are in a bank the export cannot read".into());
                continue;
            }
            // Canvas imports a text-only question as a stimulus.
            "Stimulus" => item12(&id, &str(get(&it.entry, "title")), meta12("text_only_question", 0.0, &[]))
                .add(el("presentation", &[]).add(el("material", &[]).add(c.mattext(&str(get(&it.entry, "body")))))),
            _ => match question(&id, it, &mut c) {
                Ok(item) => item,
                Err(ItemError::Unsupported(msg)) => {
                    c.warn(Code::UnsupportedQuestionType, msg);
                    continue;
                }
                Err(ItemError::Invalid(msg)) => return Err(Error::new(format!("item {}: {msg}", i + 1))),
            },
        };
        n += 1;
        section.push(item);
    }
    if n == 0 {
        return Err(Error::new("the quiz has no questions to export"));
    }
    let assessment = el("questestinterop", &[("xmlns", NS), ("xmlns:xsi", XSI), ("xsi:schemaLocation", SCHEMA)])
        .add(el("assessment", &[("ident", &ident), ("title", &f.title)]).add(section));
    let file = format!("{ident}/{ident}.xml");
    let meta_file = format!("{ident}/assessment_meta.xml");
    p.files.insert(file.clone(), document(&assessment));
    let meta = quiz_meta(&ident, f, base.as_ref());
    p.files.insert(meta_file.clone(), document(&meta));
    let manifest = el("manifest", &[("identifier", &format!("manifest-{ident}")), ("xmlns", CC_NS)])
        .add(
            el("metadata", &[])
                .add(el("schema", &[]).add(text("IMS Content")))
                .add(el("schemaversion", &[]).add(text("1.1.3"))),
        )
        .add(el("organizations", &[]))
        .add(
            el("resources", &[])
                .add(
                    el("resource", &[("identifier", &ident), ("type", QTI_TYPE)])
                        .add(el("file", &[("href", &file)]))
                        .add(el("dependency", &[("identifierref", &format!("{ident}_meta"))])),
                )
                .add(
                    el("resource", &[("identifier", &format!("{ident}_meta")), ("type", META_TYPE), ("href", &meta_file)])
                        .add(el("file", &[("href", &meta_file)])),
                ),
        );
    p.files.insert("imsmanifest.xml".into(), document(&manifest));
    Ok(p)
}

/// Canvas's description of the quiz: its settings, imported with it.
fn quiz_meta(ident: &str, f: &File, base: Option<&url::Url>) -> Node {
    let empty = Map::new();
    let settings = f.settings.as_ref().unwrap_or(&empty);
    let rv = get(settings, "result_view_settings");
    let flag = |b: bool| text(b.to_string());
    let simple = |name: &str, kid: Kid| el(name, &[]).add(kid);
    let mut q = el("quiz", &[("identifier", ident), ("xmlns", CANVAS_NS), ("xmlns:xsi", XSI), ("xsi:schemaLocation", CANVAS_XSD)])
        .add(simple("title", text(&f.title)))
        .add(simple("description", text(absolute_links(base, &f.instructions))))
        .add(simple("shuffle_answers", flag(is_true(get(settings, "shuffle_answers")))))
        .add(simple("quiz_type", text("assignment")))
        .add(simple("points_possible", text(num(f.points_possible))))
        .add(simple("show_correct_answers", flag(is_true(field(rv, "display_item_correct_answer")))))
        .add(simple("one_question_at_a_time", flag(get(settings, "one_at_a_time_type").as_str() == Some("question"))))
        .add(simple("cant_go_back", flag(is_false(get(settings, "allow_backtracking")))));
    for (name, value) in [("due_at", &f.due_at), ("lock_at", &f.lock_at), ("unlock_at", &f.unlock_at)] {
        if !value.is_empty() {
            q.push(simple(name, text(value)));
        }
    }
    let grading = if f.grading_type.is_empty() { "points" } else { &f.grading_type };
    q.add(
        el("assignment", &[("identifier", &format!("{ident}_assignment"))])
            .add(simple("title", text(&f.title)))
            .add(simple("workflow_state", text("unpublished")))
            .add(simple("quiz_identifierref", text(ident)))
            .add(simple("points_possible", text(num(f.points_possible))))
            .add(simple("grading_type", text(grading)))
            .add(simple("submission_types", text("online_quiz"))),
    )
}

fn item12(id: &str, title: &str, meta: Node) -> Node {
    el("item", &[("ident", id), ("title", title)]).add(el("itemmetadata", &[]).add(meta))
}

/// An item's metadata: its Canvas question type and points, and any
/// further fields.
fn meta12(question_type: &str, points: f64, fields: &[(&str, &str)]) -> Node {
    let mut md = el("qtimetadata", &[]);
    let mut add = |name: &str, value: &str| {
        md.push(el("qtimetadatafield", &[]).add(el("fieldlabel", &[]).add(text(name))).add(el("fieldentry", &[]).add(text(value))));
    };
    add("question_type", question_type);
    add("points_possible", &num(points));
    for (name, value) in fields {
        add(name, value);
    }
    md
}

fn yes_no(b: bool) -> &'static str {
    if b {
        "Yes"
    } else {
        "No"
    }
}

fn json_string_array(ids: &[String]) -> String {
    serde_json::to_string(ids).unwrap_or_default()
}

fn question(id: &str, it: &Item, c: &mut Ctx) -> std::result::Result<Node, ItemError> {
    let e = &it.entry;
    let slug = str(get(e, "interaction_type_slug"));
    let title = str(get(e, "title"));
    let points = it.points_possible;
    let data = get(e, "interaction_data");
    let scoring = get(e, "scoring_data");
    let value = field(scoring, "value");
    let props = get(e, "properties");
    // Choices keep their shuffle rule as choices, matching and
    // categorization as questions.
    let rules = field(props, "shuffle_rules");
    let shuffle = yes_no(is_true(field(field(rules, "choices"), "shuffled")) || is_true(field(field(rules, "questions"), "shuffled")));
    let algorithm = str(get(e, "scoring_algorithm"));

    let mut body = str(get(e, "item_body"));
    let meta;
    let mut responses: Vec<Node> = Vec::new(); // presentation's responses, after the question text
    let mut conds: Vec<Node> = Vec::new(); // resprocessing's conditions, after the outcomes
    let mut feedback: Vec<Node> = Vec::new(); // itemfeedback
    let mut extension: Option<Node> = None; // itemproc_extension
    let mut outcome = el("decvar", &[("maxvalue", "100"), ("minvalue", "0"), ("varname", "SCORE"), ("vartype", "Decimal")]);

    match slug.as_str() {
        "choice" | "multi-answer" => {
            let mut choices: Vec<&Value> = list(field(data, "choices")).iter().collect();
            choices.sort_by(|a, b| num64(field(a, "position")).total_cmp(&num64(field(b, "position"))));
            let mut ids = Vec::new();
            let mut render = el("render_choice", &[("shuffle", shuffle)]);
            for ch in &choices {
                let cid = str(field(ch, "id"));
                render.push(el("response_label", &[("ident", &cid)]).add(el("material", &[]).add(c.mattext(&str(field(ch, "item_body"))))));
                ids.push(cid);
            }
            let cardinality = if slug == "multi-answer" { "Multiple" } else { "Single" };
            responses.push(el("response_lid", &[("ident", "response1"), ("rcardinality", cardinality)]).add(render));
            (conds, feedback) = answer_feedback(e, c);
            let joined = ids.join(",");
            if slug == "multi-answer" {
                meta = meta12("multiple_answers_question", points, &[("original_answer_ids", &joined), ("scoring_algorithm", &algorithm)]);
                let correct: BTreeSet<String> = list(value).iter().map(str).collect();
                let mut and = el("and", &[]);
                let mut wrong = Vec::new();
                for cid in &ids {
                    if correct.contains(cid) {
                        and.push(varequal("response1", cid, &[]));
                    } else {
                        wrong.push(el("not", &[]).add(varequal("response1", cid, &[])));
                    }
                }
                conds.push(respcondition("No").add(el("conditionvar", &[]).add(and.add_all(wrong))).add(setvar("Set", FULL_SCORE)));
            } else if algorithm == "VaryPointsByAnswer" {
                meta = meta12("multiple_choice_question", points, &[("original_answer_ids", &joined)]);
                // Each answer's points, as points rather than a percentage.
                for v in list(field(scoring, "values")) {
                    let cid = str(field(v, "value"));
                    let mut cond = respcondition("No")
                        .add(el("conditionvar", &[]).add(varequal("response1", &cid, &[])))
                        .add(setvar("Set", &num(num64(field(v, "points")))));
                    if cid == str(value) {
                        cond = cond.attr("correctanswer", "Yes");
                    }
                    conds.push(cond);
                }
            } else {
                meta = meta12("multiple_choice_question", points, &[("original_answer_ids", &joined)]);
                conds.push(respcondition("No").add(el("conditionvar", &[]).add(varequal("response1", &str(value), &[]))).add(setvar("Set", FULL_SCORE)));
            }
        }

        "true-false" => {
            let label = |key: &str, default: &str| {
                let s = str(field(data, key));
                if s.is_empty() {
                    default.to_string()
                } else {
                    s
                }
            };
            let plain_label = |ident: &str, label: String| {
                el("response_label", &[("ident", ident)]).add(el("material", &[]).add(el("mattext", &[("texttype", "text/plain")]).add(text(label))))
            };
            meta = meta12("true_false_question", points, &[("original_answer_ids", "true_choice,false_choice")]);
            responses.push(
                el("response_lid", &[("ident", "response1"), ("rcardinality", "Single")]).add(
                    el("render_choice", &[])
                        .add(plain_label("true_choice", label("true_choice", "True")))
                        .add(plain_label("false_choice", label("false_choice", "False"))),
                ),
            );
            let correct = if is_true(value) { "true_choice" } else { "false_choice" };
            conds.push(respcondition("No").add(el("conditionvar", &[]).add(varequal("response1", correct, &[]))).add(setvar("Set", FULL_SCORE)));
        }

        "numeric" => {
            meta = meta12("numerical_question", points, &[]);
            responses.push(number_response());
            for v in list(value) {
                let cond = numeric_condition(v).map_err(ItemError::Invalid)?;
                conds.push(respcondition("No").add(el("conditionvar", &[]).add(cond)).add(setvar("Set", FULL_SCORE)));
            }
        }

        "formula" => {
            meta = meta12("calculated_question", points, &[]);
            responses.push(number_response());
            conds.push(el("respcondition", &[("title", "correct")]).add(el("conditionvar", &[]).add(el("other", &[]))).add(setvar("Set", FULL_SCORE)));
            conds.push(
                el("respcondition", &[("title", "incorrect")])
                    .add(el("conditionvar", &[]).add(el("not", &[]).add(el("other", &[]))))
                    .add(setvar("Set", "0")),
            );
            extension = Some(calculated(value)?);
        }

        "rich-fill-blank" => {
            let ids;
            (body, responses, conds, ids) = blanks(&body, data, props, list(value))?;
            meta = meta12("fill_in_multiple_blanks_question", points, &[("original_answer_ids", &json_string_array(&ids))]);
        }

        "essay" => {
            meta = meta12("essay_question", points, &[("grading_notes", &plain(&str(value)))]);
            let on = |key: &str| yes_no(is_true(field(data, key)));
            let mut resp = el(
                "response_str",
                &[
                    ("ident", "response1"),
                    ("rcardinality", "Single"),
                    ("rce", yes_no(!is_false(field(data, "rce")))),
                    ("word_count", on("word_count")),
                    ("spell_check", on("spell_check")),
                    ("word_limit_enabled", on("word_limit_enabled")),
                ],
            );
            if is_true(field(data, "word_limit_enabled")) {
                for k in ["word_limit_min", "word_limit_max"] {
                    let v = str(field(data, k));
                    if !v.is_empty() {
                        resp = resp.attr(k, &v);
                    }
                }
            }
            responses.push(resp.add(el("render_fib", &[]).add(el("response_label", &[("ident", "answer1"), ("rshuffle", "No")]))));
            conds.push(respcondition("No").add(el("conditionvar", &[]).add(el("other", &[]))));
        }

        "file-upload" => {
            meta = meta12("file_upload_question", points, &[]);
            if is_true(field(props, "restrict_types")) {
                c.warn(
                    Code::UploadLimitDropped,
                    format!("upload file types are not restricted after import (Canvas allows {})", str(field(props, "allowed_types"))),
                );
            }
            if is_true(field(data, "restrict_count")) {
                c.warn(
                    Code::UploadLimitDropped,
                    format!("the number of uploads is not limited after import (Canvas allows {})", str(field(data, "files_count"))),
                );
            }
        }

        "matching" => {
            meta = meta12("matching_question", points, &[("scoring_algorithm", &algorithm)]);
            (responses, conds) = matching(data, scoring, shuffle);
        }

        "categorization" => {
            meta = meta12("categorization_question", points, &[("score_method", &str(field(scoring, "score_method")))]);
            (responses, conds) = categorization(data, list(value), shuffle);
        }

        "ordering" => {
            meta = meta12("ordering_question", points, &[]);
            (responses, conds) = ordering(data, list(value), props, c);
            outcome = el("decvar", &[("defaultval", "1"), ("varname", "ORDERSCORE"), ("vartype", "Integer")]);
        }

        _ => {
            return Err(ItemError::Unsupported(format!("left out a {slug} question, which QTI 1.2 cannot hold")));
        }
    }

    let fb = get(e, "feedback");
    for (key, ident) in [("correct", "correct_fb"), ("neutral", "general_fb"), ("incorrect", "general_incorrect_fb")] {
        let s = str(field(fb, key));
        if !plain(&s).trim().is_empty() {
            feedback.push(c.itemfeedback(ident, &s));
        }
    }

    let mut item = item12(id, &title, meta);
    item.push(el("presentation", &[]).add(el("material", &[]).add(c.mattext(&body))).add_all(responses));
    item.push(el("resprocessing", &[]).add(el("outcomes", &[]).add(outcome)).add_all(conds));
    if let Some(ext) = extension {
        item.push(ext);
    }
    Ok(item.add_all(feedback))
}

/// Shows the feedback on the choice a student picked.
fn answer_feedback(e: &Map<String, Value>, c: &Ctx) -> (Vec<Node>, Vec<Node>) {
    let (mut conds, mut feedback) = (Vec::new(), Vec::new());
    // A map's keys are in order.
    if let Some(fb) = get(e, "answer_feedback").as_object() {
        for (k, v) in fb {
            let html = str(v);
            if plain(&html).trim().is_empty() {
                continue;
            }
            let link = format!("{k}_fb");
            conds.push(
                respcondition("Yes")
                    .add(el("conditionvar", &[]).add(varequal("response1", k, &[])))
                    .add(el("displayfeedback", &[("feedbacktype", "Response"), ("linkrefid", &link)])),
            );
            feedback.push(c.itemfeedback(&link, &html));
        }
    }
    (conds, feedback)
}

fn number_response() -> Node {
    el("response_str", &[("ident", "response1"), ("rcardinality", "Single")])
        .add(el("render_fib", &[("fibtype", "Decimal")]).add(el("response_label", &[("ident", "answer1")])))
}

fn between(lo: Node, hi: Node) -> Node {
    el("and", &[]).add(lo).add(hi)
}

/// Matches one numeric answer, as Canvas writes it: the answer, with its
/// margin or precision as attributes, or the range of numbers it stands
/// for. Canvas drops a question whose exact answer has no range, so an
/// exact answer has an empty one.
fn numeric_condition(v: &Value) -> std::result::Result<Node, String> {
    let value = str(field(v, "value"));
    let x = parse_float(&value).unwrap_or(0.0);
    match str(field(v, "type")).as_str() {
        "exactResponse" => {
            Ok(el("or", &[]).add(varequal("response1", &value, &[])).add(between(vcompare("vargte", &value), vcompare("varlte", &value))))
        }
        "marginOfError" => {
            let margin = str(field(v, "margin"));
            let mut m = parse_float(&margin).unwrap_or(0.0);
            let mut mode = "absolute";
            if str(field(v, "margin_type")) == "percent" {
                mode = "percent";
                m = (x * m / 100.0).abs();
            }
            Ok(el("or", &[])
                .add(varequal("response1", &value, &[("margintype", mode), ("margin", &margin)]))
                .add(between(vcompare("vargte", &round12(x - m)), vcompare("varlte", &round12(x + m)))))
        }
        "withinARange" => Ok(between(vcompare("vargte", &str(field(v, "start"))), vcompare("varlte", &str(field(v, "end"))))),
        "preciseResponse" => {
            let (kind, precision) = (str(field(v, "precision_type")), str(field(v, "precision")));
            let p: i32 = precision.parse().unwrap_or(0);
            // Half a unit in the last place kept.
            let half = if kind == "significantDigits" { 5.0 * pow10(exponent(x) - p) } else { 5.0 * pow10(-p - 1) };
            Ok(el("or", &[])
                .add(varequal("response1", &value, &[("precisiontype", &kind), ("precision", &precision)]))
                .add(between(vcompare("vargt", &round12(x - half)), vcompare("varlte", &round12(x + half)))))
        }
        t => Err(format!("unknown numeric answer type {t:?}")),
    }
}

/// Writes a solution in scientific notation, a*10^b, as a number.
pub(crate) fn plain_number(s: &str) -> String {
    let Some((mantissa, exp)) = s.split_once("*10^") else { return s.to_string() };
    match (parse_float(mantissa), exp.parse::<i32>()) {
        (Some(m), Ok(e)) => num(m * pow10(e)),
        _ => s.to_string(),
    }
}

/// Writes a computed bound without the noise of binary floating point
/// (0.028690000000000004).
fn round12(f: f64) -> String {
    num(round_significant(f, 12))
}

fn pow10(n: i32) -> f64 {
    format!("1e{n}").parse().unwrap_or(0.0)
}

/// A formula question's extension: its formula, variables and the
/// solutions generated for them.
fn calculated(value: &Value) -> std::result::Result<Node, ItemError> {
    let numeric = field(value, "numeric");
    let mut tolerance = el("answer_tolerance", &[]);
    match str(field(numeric, "type")).as_str() {
        "marginOfError" => {
            let mut margin = str(field(numeric, "margin"));
            if str(field(numeric, "margin_type")) == "percent" {
                tolerance = tolerance.attr("margin_type", "percent");
                margin.push('%');
            } else {
                tolerance = tolerance.attr("margin_type", "absolute");
            }
            tolerance.push(text(margin));
        }
        "exactResponse" | "" => tolerance.push(text("0")),
        t => return Err(ItemError::Unsupported(format!("left out a formula question: answers of type {t:?} have no QTI 1.2 form"))),
    }
    let mut vars = el("vars", &[]);
    for v in list(field(value, "variables")) {
        vars.push(
            el("var", &[("name", &str(field(v, "name"))), ("scale", &str(field(v, "precision")))])
                .add(el("min", &[]).add(text(str(field(v, "min")))))
                .add(el("max", &[]).add(text(str(field(v, "max"))))),
        );
    }
    let mut sets = el("var_sets", &[]);
    let mut places = 0; // the most decimal places of any answer, which Canvas rounds to
    let formula = str(field(value, "formula"));
    for (i, s) in list(field(value, "generated_solutions")).iter().enumerate() {
        let answer = plain_number(&str(field(s, "output")));
        if let Some((_, frac)) = answer.split_once('.') {
            places = places.max(frac.len());
        }
        let mut set = el("var_set", &[("ident", &hash_id(&format!("{formula}\0{i}")))]);
        for input in list(field(s, "inputs")) {
            set.push(el("var", &[("name", &str(field(input, "name")))]).add(text(str(field(input, "value")))));
        }
        sets.push(set.add(el("answer", &[]).add(text(answer))));
    }
    if sets.kids.is_empty() {
        return Err(ItemError::Invalid("formula question has no generated solutions".into()));
    }
    let scientific = is_true(field(value, "scientific_notation")).to_string();
    Ok(el("itemproc_extension", &[]).add(
        el("calculated", &[])
            .add(tolerance)
            .add(el("formulas", &[("decimal_places", &places.to_string()), ("scientific_notation", &scientific)]).add(el("formula", &[]).add(text(formula))))
            .add(vars)
            .add(sets),
    ))
}

static BLANK_SPAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<span id="blank_([^"]+)"></span>"#).unwrap());

type Blanks = (String, Vec<Node>, Vec<Node>, Vec<String>);

/// Writes each blank as [id] in the question text and as a response
/// listing its answers, each blank worth an equal share.
fn blanks(body: &str, data: &Value, props: &Value, scores: &[Value]) -> std::result::Result<Blanks, ItemError> {
    let mut choices: BTreeMap<String, &[Value]> = BTreeMap::new();
    let mut shuffles: BTreeSet<String> = BTreeSet::new();
    // Canvas keeps dropdowns' shuffle rules by the blanks' positions.
    let children = field(field(field(props, "shuffle_rules"), "blanks"), "children");
    for (i, b) in list(field(data, "blanks")).iter().enumerate() {
        let bid = str(field(b, "id"));
        choices.insert(bid.clone(), list(field(b, "choices")));
        if is_true(field(field(field(field(children, &i.to_string()), "children"), "choices"), "shuffled")) {
            shuffles.insert(bid);
        }
    }
    let (mut responses, mut conds, mut ids) = (Vec::new(), Vec::new(), Vec::new());
    let share = format!("{:.2}", 100.0 / scores.len().max(1) as f64);
    for s in scores {
        let bid = str(field(s, "id"));
        let sd = field(s, "scoring_data");
        let alg = str(field(s, "scoring_algorithm"));
        let mut render = el("render_choice", &[]);
        let mut correct = format!("{bid}-0");
        match alg.as_str() {
            "Equivalence" => {
                if shuffles.contains(&bid) {
                    render = render.attr("shuffle", "Yes");
                }
                for (i, ch) in choices.get(&bid).copied().unwrap_or(&[]).iter().enumerate() {
                    let cid = str(field(ch, "id"));
                    render.push(
                        el("response_label", &[("scoring_algorithm", &alg), ("answer_type", "dropdown"), ("ident", &cid), ("position", &(i + 1).to_string())])
                            .add(el("material", &[]).add(el("mattext", &[("texttype", "text/plain")]).add(text(plain(&str(field(ch, "item_body"))))))),
                    );
                    ids.push(cid);
                }
                correct = str(field(sd, "value"));
            }
            "TextEquivalence" | "TextContainsAnswer" | "TextRegex" | "TextCloseEnough" => {
                let mut label = el("response_label", &[("scoring_algorithm", &alg), ("answer_type", "openEntry"), ("ident", &correct)]);
                if alg == "TextCloseEnough" {
                    label = label
                        .attr("levenshtein_distance", &str(field(sd, "edit_distance")))
                        .attr("ignore_case", &is_true(field(sd, "ignore_case")).to_string());
                }
                ids.push(correct.clone());
                render.push(label.add(el("material", &[]).add(el("mattext", &[("texttype", "text/plain")]).add(text(str(field(sd, "value")))))));
            }
            _ => return Err(ItemError::Unsupported(format!("left out a fill-in-the-blank question: blanks scored by {alg} have no QTI 1.2 form"))),
        }
        let respident = format!("response_{bid}");
        responses.push(
            el("response_lid", &[("ident", &respident)])
                .add(el("material", &[]).add(el("mattext", &[]).add(text(str(field(sd, "blank_text"))))))
                .add(render),
        );
        conds.push(el("respcondition", &[]).add(el("conditionvar", &[]).add(varequal(&respident, &correct, &[]))).add(setvar("Add", &share)));
    }
    Ok((BLANK_SPAN.replace_all(body, "[$1]").into_owned(), responses, conds, ids))
}

/// Writes a response per prompt, offering every answer; an answer's
/// identifier is the first prompt it answers, or distractor_n.
fn matching(data: &Value, scoring: &Value, shuffle: &str) -> (Vec<Node>, Vec<Node>) {
    let value = field(scoring, "value");
    let prompts = list(field(data, "questions"));
    let mut answer_id: BTreeMap<String, String> = BTreeMap::new();
    for p in prompts {
        let pid = str(field(p, "id"));
        answer_id.entry(str(field(value, &pid))).or_insert(pid);
    }
    let labels = || {
        let mut render = el("render_choice", &[("shuffle", shuffle)]);
        let mut d = 0;
        for a in list(field(data, "answers")) {
            let id = answer_id.get(&str(a)).cloned().unwrap_or_else(|| {
                d += 1;
                format!("distractor_{}", d - 1)
            });
            render.push(el("response_label", &[("ident", &id)]).add(el("material", &[]).add(el("mattext", &[]).add(text(str(a))))));
        }
        render
    };
    let share = format!("{:.2}", 100.0 / prompts.len().max(1) as f64);
    let (mut responses, mut conds) = (Vec::new(), Vec::new());
    for p in prompts {
        let pid = str(field(p, "id"));
        let respident = format!("response_{pid}");
        responses.push(
            el("response_lid", &[("ident", &respident)])
                .add(el("material", &[]).add(el("mattext", &[("texttype", "text/plain")]).add(text(str(field(p, "item_body"))))))
                .add(labels()),
        );
        let answer = answer_id.get(&str(field(value, &pid))).cloned().unwrap_or_default();
        conds.push(el("respcondition", &[]).add(el("conditionvar", &[]).add(varequal(&respident, &answer, &[]))).add(setvar("Add", &share)));
    }
    (responses, conds)
}

/// Writes a response per category, offering every item, and a condition
/// per category listing its members.
fn categorization(data: &Value, scoring: &[Value], shuffle: &str) -> (Vec<Node>, Vec<Node>) {
    let categories = field(data, "categories");
    let items = field(data, "distractors");
    let plain_text = |s: String| el("material", &[]).add(el("mattext", &[("texttype", "text/plain")]).add(text(s)));
    let (mut responses, mut conds) = (Vec::new(), Vec::new());
    for cat in list(field(data, "category_order")) {
        let cat = str(cat);
        let mut render = el("render_choice", &[("shuffle", shuffle)]);
        // By ID, which says nothing of an item's category.
        for (k, item) in items.as_object().into_iter().flatten() {
            render.push(el("response_label", &[("ident", k)]).add(plain_text(str(field(item, "item_body")))));
        }
        responses.push(
            el("response_lid", &[("ident", &cat), ("rcardinality", "Multiple")])
                .add(plain_text(str(field(field(categories, &cat), "item_body"))))
                .add(render),
        );
    }
    let share = format!("{:.2}", 100.0 / scoring.len().max(1) as f64);
    for v in scoring {
        let mut cv = el("conditionvar", &[]);
        for m in list(field(field(v, "scoring_data"), "value")) {
            cv.push(varequal(&str(field(v, "id")), &str(m), &[]));
        }
        conds.push(el("respcondition", &[]).add(cv).add(setvar("Add", &share)));
    }
    (responses, conds)
}

/// Lists the choices by ID, which says nothing of their order, between the
/// labels for the list's ends, and requires the right order.
fn ordering(data: &Value, order: &[Value], props: &Value, c: &Ctx) -> (Vec<Node>, Vec<Node>) {
    let mut flow = el("flow_label", &[]);
    for (k, choice) in field(data, "choices").as_object().into_iter().flatten() {
        flow.push(el("response_label", &[("ident", k)]).add(el("material", &[]).add(c.mattext(&str(field(choice, "item_body"))))));
    }
    let mut ext = el("render_extension", &[]);
    let labels = is_true(field(props, "include_labels"));
    let end = |position: &str, label: String| el("material", &[("position", position)]).add(el("mattext", &[]).add(text(label)));
    let top = str(field(props, "top_label"));
    if labels && !top.is_empty() {
        ext.push(end("top", top));
    }
    ext.push(el("ims_render_object", &[("shuffle", "No")]).add(flow));
    let bottom = str(field(props, "bottom_label"));
    if labels && !bottom.is_empty() {
        ext.push(end("bottom", bottom));
    }
    let responses = vec![el("response_lid", &[("ident", "response1"), ("rcardinality", "Ordered")]).add(ext)];
    let mut cv = el("conditionvar", &[]);
    for id in order {
        cv.push(varequal("response1", &str(id), &[]));
    }
    (responses, vec![respcondition("No").add(cv).add(setvar("Set", FULL_SCORE))])
}

fn respcondition(cont: &str) -> Node {
    el("respcondition", &[("continue", cont)])
}

fn varequal(respident: &str, value: &str, attrs: &[(&str, &str)]) -> Node {
    let mut n = el("varequal", &[("respident", respident)]);
    for (k, v) in attrs {
        n = n.attr(k, v);
    }
    n.add(text(value))
}

fn vcompare(name: &str, value: &str) -> Node {
    el(name, &[("respident", "response1")]).add(text(value))
}

fn setvar(action: &str, value: &str) -> Node {
    el("setvar", &[("action", action), ("varname", "SCORE")]).add(text(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_numbers() {
        for (input, want) in [("9.41*10^0", "9.41"), ("1.23*10^1", "12.3"), ("5*10^-3", "0.005"), ("4.1916", "4.1916")] {
            assert_eq!(plain_number(input), want);
        }
    }
}
