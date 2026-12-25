//! IMS QTI 2.1 content packages: a manifest, an assessmentTest and an
//! assessmentItem per question.
//!
//! Scoring is carried over as response processing, with each item's SCORE
//! worth its points: choices and true/false match the correct response (or
//! give each answer its points, when they vary), multiple answers score
//! partially (each correct choice adds, each wrong one takes away, never
//! below zero) unless all or nothing, numeric answers compare exactly,
//! within a margin, within a range or after rounding, fill-in blanks share
//! the points between blanks, matching questions score each pair while
//! categorization and ordering score only a complete answer, and formula
//! questions become template variables drawn at random from their ranges,
//! with the answer computed from them. Essays and file uploads are left
//! for a grader. Feedback becomes modal feedback, and an essay's grader
//! notes a scorer-only rubric.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{json, Map, Value};

use super::html::Converter;
use super::xml::{document, el, plain, raw, text, Kid, Node};
use super::{base_url, slugify, Code, ItemError, Options, Package};
use crate::error::{Error, Result};
use crate::formula::{parse_formula, Node as FormulaNode};
use crate::gofmt::{float as num, parse_float};
use crate::model::{field, get, is_false, is_true, list, num64, str, File, Item};

const NS: &str = "http://www.imsglobal.org/xsd/imsqti_v2p1";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
const SCHEMA: &str = "http://www.imsglobal.org/xsd/imsqti_v2p1 http://www.imsglobal.org/xsd/qti/qtiv2p1/imsqti_v2p1.xsd";
const METADATA_NS: &str = "http://www.imsglobal.org/xsd/imsqti_metadata_v2p1";
const CP_NS: &str = "http://www.imsglobal.org/xsd/imscp_v1p1";
const CP_SCHEMA: &str = "http://www.imsglobal.org/xsd/imscp_v1p1 http://www.imsglobal.org/xsd/imscp_v1p1.xsd";
const ITEM_TYPE: &str = "imsqti_item_xmlv2p1";
const TEST_TYPE: &str = "imsqti_test_xmlv2p1";
const ITEMS_FOLDER: &str = "items";

pub(crate) fn export(f: &File, options: &Options) -> Result<Package> {
    let mut p = Package::default();
    let base = base_url(options)?;
    let test_id = format!("test-{}", slugify(&f.title));
    let (mut refs, mut resources) = (Vec::new(), Vec::new());
    // A pool is a section of its own, which selects among its items; it
    // stands where its first member does.
    let mut members: Vec<Vec<Node>> = vec![Vec::new(); f.pools.len()];
    let mut written = 0.0;
    V2.set(f.syntax2);
    let mut pool_at: Vec<Option<usize>> = vec![None; f.pools.len()];
    let mut n = 0;
    let mut item_ids: Vec<String> = Vec::new();
    for (i, it) in f.items.iter().enumerate() {
        let location = format!("item {}", i + 1);
        if it.entry_type == "BankEntry" {
            p.warn(Code::BankEntryOmitted, &location, "left out an item bank entry, whose questions are in a bank the export cannot read".into());
            continue;
        }
        // A keyed question keeps its identifier wherever it stands.
        let id = if it.key.is_empty() { format!("item-{}", n + 1) } else { format!("q-{}", it.key) };
        let mut c = Converter::new(base.as_ref(), &mut p, location.clone());
        let item = if it.entry_type == "Stimulus" {
            stimulus(&id, it, &mut c)
        } else {
            match question(&id, it, &mut c) {
                Ok(item) => item,
                Err(ItemError::Unsupported(msg)) => {
                    p.warn(Code::UnsupportedQuestionType, &location, msg);
                    continue;
                }
                Err(ItemError::Invalid(msg)) => return Err(Error::new(format!("{location}: {msg}"))),
            }
        };
        n += 1;
        item_ids.push(id.clone());
        let file = format!("{ITEMS_FOLDER}/{id}.xml");
        p.files.insert(file.clone(), document(&item));
        // Canvas's importer takes a question's points from its weight.
        let item_ref = el("assessmentItemRef", &[("identifier", &id), ("href", &file)])
            .add(el("weight", &[("identifier", "WEIGHT"), ("value", &num(it.points_possible))]));
        match it.pool.filter(|p| *p < members.len()) {
            Some(p) => {
                if pool_at[p].is_none() {
                    pool_at[p] = Some(refs.len());
                    refs.push(None);
                }
                members[p].push(item_ref);
            }
            None => {
                written += it.points_possible;
                refs.push(Some(item_ref));
            }
        }
        resources
            .push(el("resource", &[("identifier", &id), ("type", ITEM_TYPE), ("href", &file)]).add(metadata(&item)).add(el("file", &[("href", &file)])));
    }
    if n == 0 {
        return Err(Error::new("the quiz has no questions to export"));
    }

    // Invisible: the section only groups the items, and Canvas's importer
    // would make a visible section's title a question of its own.
    let mut section = el("assessmentSection", &[("identifier", "section-1"), ("title", &f.title), ("visible", "false")]);
    if !plain(&f.instructions).trim().is_empty() {
        let mut c = Converter::new(base.as_ref(), &mut p, "instructions");
        let body = c.convert(&f.instructions);
        section.push(el("rubricBlock", &[("view", "candidate")]).add(raw(div(&body))));
    }
    // A pool gives no more questions than were written for it, and a pool
    // with none is left out.
    let mut pools: Vec<Option<Node>> = Vec::new();
    for (i, pool) in f.pools.iter().enumerate() {
        let kept = std::mem::take(&mut members[i]);
        let pick = pool.pick.min(kept.len());
        written += pick as f64 * pool.points_each;
        pools.push((!kept.is_empty()).then(|| {
            el("assessmentSection", &[("identifier", &format!("pool-{}", i + 1)), ("title", &pool.title), ("visible", "false")])
                .add(el("selection", &[("select", &pick.to_string())]))
                .add(el("ordering", &[("shuffle", "true")]))
                .add_all(kept)
        }));
    }
    // What a student can score is what was written; they differ when a
    // pool's question had to be left out.
    let max_score = if f.pools.is_empty() { f.points_possible } else { written };
    let refs: Vec<Node> = (0..refs.len())
        .filter_map(|i| match refs[i].take() {
            Some(item_ref) => Some(item_ref),
            None => pool_at.iter().position(|at| *at == Some(i)).and_then(|p| pools[p].take()),
        })
        .collect();
    let section = section.add_all(refs);
    let outcome = |id: &str, value: &str| {
        el("outcomeDeclaration", &[("identifier", id), ("cardinality", "single"), ("baseType", "float")]).add(default_value(value))
    };
    let total = |id: &str| el("setOutcomeValue", &[("identifier", id)]).add(el("sum", &[]).add(el("testVariables", &[("variableIdentifier", id)])));
    // From a 2.0 quiz: a quiz that cannot be gone back in is linear, and
    // one shown a question at a time takes each answer as it is given.
    let setting = |name: &str| f.settings.as_ref().and_then(|s| s.get(name));
    let navigation = if V2.get() && setting("allow_backtracking").is_some_and(is_false) { "linear" } else { "nonlinear" };
    let submission = if V2.get() && setting("one_at_a_time_type").and_then(|v| v.as_str()) == Some("question") { "individual" } else { "simultaneous" };
    let test = el("assessmentTest", &[("xmlns", NS), ("xmlns:xsi", XSI), ("xsi:schemaLocation", SCHEMA), ("identifier", &test_id), ("title", &f.title)])
        .add(outcome("SCORE", "0"))
        .add(outcome("MAXSCORE", &num(max_score)))
        .add(el("testPart", &[("identifier", "part-1"), ("navigationMode", navigation), ("submissionMode", submission)]).add(section))
        .add(el("outcomeProcessing", &[]).add(total("SCORE")).add(total("MAXSCORE")));
    p.files.insert("assessment.xml".into(), document(&test));

    let mut test_res = el("resource", &[("identifier", &test_id), ("type", TEST_TYPE), ("href", "assessment.xml")]).add(el("file", &[("href", "assessment.xml")]));
    for id in &item_ids {
        test_res.push(el("dependency", &[("identifierref", id)]));
    }
    let manifest = el("manifest", &[("xmlns", CP_NS), ("xmlns:xsi", XSI), ("xsi:schemaLocation", CP_SCHEMA), ("identifier", &format!("manifest-{test_id}"))])
        .add(
            el("metadata", &[])
                .add(el("schema", &[]).add(text("QTIv2.1 Package")))
                .add(el("schemaversion", &[]).add(text("1.0.0"))),
        )
        .add(el("organizations", &[]))
        .add(el("resources", &[]).add(test_res).add_all(resources));
    p.files.insert("imsmanifest.xml".into(), document(&manifest));
    Ok(p)
}

/// Describes an item for the manifest: its interactions, in QTI's metadata
/// (qtiMetadata). Canvas's importer reads the interaction type only from
/// the QTI namespace itself and recognizes ordering questions only from
/// it, so an ordering item's is written there too.
fn metadata(item: &Node) -> Node {
    fn walk(n: &Node, types: &mut Vec<String>) {
        if n.name.ends_with("Interaction") && !types.contains(&n.name) {
            types.push(n.name.clone());
        }
        for k in &n.kids {
            if let Kid::El(k) = k {
                walk(k, types);
            }
        }
    }
    let mut types = Vec::new();
    walk(item, &mut types);
    let mut md = el("metadata", &[]);
    if types.is_empty() {
        return md;
    }
    let mut qm = el("qtiMetadata", &[("xmlns", METADATA_NS)]);
    for t in &types {
        qm.push(el("interactionType", &[]).add(text(t)));
    }
    md.push(qm);
    if types == ["orderInteraction"] {
        md.push(el("qtiMetadata", &[("xmlns", NS)]).add(el("interactionType", &[]).add(text("orderInteraction"))));
    }
    md
}

/// Writes a passage as an item with nothing to answer, since QTI 2.1 has
/// no shared stimuli.
fn stimulus(id: &str, it: &Item, c: &mut Converter) -> Node {
    let mut title = str(get(&it.entry, "title"));
    if title.is_empty() {
        title = "Passage".into();
    }
    let body = c.convert(&str(get(&it.entry, "body")));
    item_root(id, &title).add(el("itemBody", &[]).add(raw(div(&body))))
}

fn item_root(id: &str, title: &str) -> Node {
    el(
        "assessmentItem",
        &[("xmlns", NS), ("xmlns:xsi", XSI), ("xsi:schemaLocation", SCHEMA), ("identifier", id), ("title", title), ("adaptive", "false"), ("timeDependent", "false")],
    )
}

/// The parts of an assessmentItem, which the schema orders.
#[derive(Default)]
struct Parts {
    responses: Vec<Node>,
    outcomes: Vec<Node>,
    templates: Vec<Node>,
    /// templateProcessing rules.
    templating: Vec<Node>,
    body: Vec<Node>,
    /// responseProcessing rules.
    processing: Vec<Node>,
    /// modalFeedback.
    feedback: Vec<Node>,
}

fn response(id: &str, cardinality: &str, base_type: &str) -> Node {
    el("responseDeclaration", &[("identifier", id), ("cardinality", cardinality), ("baseType", base_type)])
}

fn correct_response<S: AsRef<str>>(values: impl IntoIterator<Item = S>) -> Node {
    el("correctResponse", &[]).add_all(values.into_iter().map(|v| el("value", &[]).add(text(v.as_ref()))))
}

fn question(id: &str, it: &Item, c: &mut Converter) -> std::result::Result<Node, ItemError> {
    let e = &it.entry;
    let slug = str(get(e, "interaction_type_slug"));
    let mut title = str(get(e, "title"));
    if title.is_empty() {
        title = id.to_string();
    }
    let points = it.points_possible;
    let data = get(e, "interaction_data");
    let scoring = get(e, "scoring_data");
    let value = field(scoring, "value");
    let props = get(e, "properties");
    let shuffle = is_true(field(field(field(props, "shuffle_rules"), "choices"), "shuffled"));
    let algorithm = str(get(e, "scoring_algorithm"));

    let mut q = Parts::default();
    let mut blank_ids: Option<Vec<String>> = None; // checked after the question text is converted
    let mut notes: Option<Node> = None; // a grader's rubric, first in the body
    let outcome = |id: &str, v: &str| el("outcomeDeclaration", &[("identifier", id), ("cardinality", "single"), ("baseType", "float")]).add(default_value(v));
    q.outcomes.push(outcome("SCORE", "0"));
    q.outcomes.push(outcome("MAXSCORE", &num(points)));
    let mut graded = true;
    let match_correct = || if_then(el("match", &[]).add(variable("RESPONSE")).add(correct_of("RESPONSE")), vec![set_score(points)]);
    let map_response = || el("setOutcomeValue", &[("identifier", "SCORE")]).add(el("mapResponse", &[("identifier", "RESPONSE")]));

    match slug.as_str() {
        "choice" | "multi-answer" => {
            let mut ids = Identifiers::default();
            let mut choices: Vec<&Value> = list(field(data, "choices")).iter().collect();
            choices.sort_by(|a, b| num64(field(a, "position")).total_cmp(&num64(field(b, "position"))));
            let mut interaction =
                el("choiceInteraction", &[("responseIdentifier", "RESPONSE"), ("shuffle", &shuffle.to_string()), ("maxChoices", "1")]);
            for ch in &choices {
                let cid = ids.get("choice", &str(field(ch, "id")));
                let body = c.convert(&str(field(ch, "item_body")));
                interaction.push(el("simpleChoice", &[("identifier", &cid)]).add(raw(body)));
            }
            if slug == "choice" {
                let correct = ids.get("choice", &str(value));
                let mut resp = response("RESPONSE", "single", "identifier").add(correct_response([correct]));
                let values = list(field(scoring, "values"));
                if algorithm == "VaryPointsByAnswer" && !values.is_empty() {
                    // Each answer is worth its own points.
                    let mut mapping = el("mapping", &[("defaultValue", "0")]);
                    for v in values {
                        let key = ids.get("choice", &str(field(v, "value")));
                        mapping.push(el("mapEntry", &[("mapKey", &key), ("mappedValue", &num(num64(field(v, "points"))))]));
                    }
                    resp.push(mapping);
                    q.processing.push(map_response());
                } else {
                    q.processing.push(match_correct());
                }
                q.responses.push(resp);
            } else {
                interaction.set_attr("maxChoices", "0");
                let correct: Vec<String> = list(value).iter().map(|v| ids.get("choice", &str(v))).collect();
                let mut resp = response("RESPONSE", "multiple", "identifier").add(correct_response(&correct));
                if algorithm == "AllOrNothing" || correct.is_empty() {
                    q.processing.push(match_correct());
                } else {
                    let share = points / correct.len() as f64;
                    let mut mapping = el("mapping", &[("lowerBound", "0"), ("upperBound", &num(points)), ("defaultValue", "0")]);
                    for ch in &choices {
                        let cid = ids.get("choice", &str(field(ch, "id")));
                        let v = if correct.contains(&cid) { share } else { -share };
                        mapping.push(el("mapEntry", &[("mapKey", &cid), ("mappedValue", &num(v))]));
                    }
                    resp.push(mapping);
                    q.processing.push(map_response());
                }
                q.responses.push(resp);
            }
            q.body.push(interaction);
            answer_feedback(&mut q, e, &mut ids, slug == "multi-answer", c);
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
            let correct = if is_true(value) { "true" } else { "false" };
            q.responses.push(response("RESPONSE", "single", "identifier").add(correct_response([correct])));
            q.body.push(
                el("choiceInteraction", &[("responseIdentifier", "RESPONSE"), ("shuffle", "false"), ("maxChoices", "1")])
                    .add(el("simpleChoice", &[("identifier", "true")]).add(text(label("true_choice", "True"))))
                    .add(el("simpleChoice", &[("identifier", "false")]).add(text(label("false_choice", "False")))),
            );
            q.processing.push(match_correct());
        }

        "numeric" => {
            let mut decl = response("RESPONSE", "single", "float");
            let answers = list(value);
            if let Some(first) = answers.first() {
                let v = correct_number(first);
                if !v.is_empty() {
                    decl.push(correct_response([v]));
                }
            }
            q.responses.push(decl);
            let mut conds = Vec::new();
            for v in answers {
                conds.push(numeric_condition(v, variable("RESPONSE")).map_err(ItemError::Invalid)?);
            }
            q.body.push(text_entry_paragraph());
            if !conds.is_empty() {
                q.processing.push(if_then(any_of(conds), vec![set_score(points)]));
            }
        }

        "formula" => {
            formula(&mut q, value, points, c)?;
            q.body.push(text_entry_paragraph());
        }

        "rich-fill-blank" => blank_ids = Some(blanks(&mut q, data, list(value), points, c, props)?),

        "essay" => {
            graded = false;
            q.responses.push(response("RESPONSE", "single", "string"));
            q.body.push(el("extendedTextInteraction", &[("responseIdentifier", "RESPONSE"), ("expectedLines", "10")]));
            let notes_html = str(value);
            if !plain(&notes_html).trim().is_empty() {
                let body = c.convert(&notes_html);
                notes = Some(el("rubricBlock", &[("view", "scorer")]).add(raw(div(&body))));
            }
        }

        "file-upload" => {
            graded = false;
            q.responses.push(response("RESPONSE", "single", "file"));
            q.body.push(el("uploadInteraction", &[("responseIdentifier", "RESPONSE")]));
            if is_true(field(props, "restrict_types")) {
                c.warn(Code::UploadLimitDropped, format!("file types are not restricted in QTI (Canvas allows {})", str(field(props, "allowed_types"))));
            }
            if V2.get() && is_true(field(data, "restrict_count")) {
                c.warn(Code::UploadLimitDropped, format!("the number of uploads is not limited in QTI (Canvas allows {})", str(field(data, "files_count"))));
            }
        }

        "matching" => {
            // From a 2.0 quiz the answers are shuffled when the question says so.
            let shuffled = V2.get() && is_true(field(field(field(props, "shuffle_rules"), "questions"), "shuffled"));
            matching(&mut q, data, scoring, algorithm == "PartialDeep", points, shuffled)
        }

        "categorization" => categorization(&mut q, data, list(value), points),

        "ordering" => ordering(&mut q, data, list(value), props, points, c),

        _ => return Err(ItemError::Unsupported(format!("left out a {slug} question, which QTI 2.1 cannot hold"))),
    }

    general_feedback(&mut q, e, graded, c);
    let mut root = item_root(id, &title).add_all(q.responses).add_all(q.outcomes).add_all(q.templates);
    if !q.templating.is_empty() {
        root.push(el("templateProcessing", &[]).add_all(q.templating));
    }
    let mut body = el("itemBody", &[]);
    if let Some(notes) = notes {
        body.push(notes);
    }
    let text_body = c.convert(&str(get(e, "item_body")));
    body.push(raw(div(&text_body)));
    root.push(body.add_all(q.body));
    if let Some(ids) = blank_ids {
        if let Some(missing) = ids.iter().find(|id| !c.used.contains(*id)) {
            return Err(ItemError::Invalid(format!("blank {missing} is not in the question text")));
        }
    }
    if !q.processing.is_empty() {
        root.push(el("responseProcessing", &[]).add_all(q.processing));
    }
    Ok(root.add_all(q.feedback))
}

fn text_entry_paragraph() -> Node {
    el("p", &[]).add(el("textEntryInteraction", &[("responseIdentifier", "RESPONSE"), ("expectedLength", "15")]))
}

/// Pairs prompts with answers in a matchInteraction, each correct pair
/// worth an equal share of the points when `partial` is set.
fn matching(q: &mut Parts, data: &Value, scoring: &Value, partial: bool, points: f64, shuffled: bool) {
    let prompts = list(field(data, "questions"));
    let count = prompts.len().to_string();
    let mut answers: BTreeMap<String, String> = BTreeMap::new(); // answer text -> identifier
    let mut answer_set = el("simpleMatchSet", &[]);
    for (i, a) in list(field(data, "answers")).iter().enumerate() {
        let id = format!("answer_{}", i + 1);
        answer_set.push(el("simpleAssociableChoice", &[("identifier", &id), ("matchMax", &count)]).add(text(str(a))));
        answers.insert(str(a), id);
    }
    let value = field(scoring, "value");
    let mut prompt_set = el("simpleMatchSet", &[]);
    let mut pairs = Vec::new();
    for (i, p) in prompts.iter().enumerate() {
        let id = format!("prompt_{}", i + 1);
        // The prompts stay in the order written; only the answers move.
        let mut prompt = el("simpleAssociableChoice", &[("identifier", &id), ("matchMax", "1")]);
        if shuffled {
            prompt = prompt.attr("fixed", "true");
        }
        prompt_set.push(prompt.add(text(str(field(p, "item_body")))));
        if let Some(a) = answers.get(&str(field(value, &str(field(p, "id"))))) {
            pairs.push(format!("{id} {a}"));
        }
    }
    q.body.push(
        el("matchInteraction", &[("responseIdentifier", "RESPONSE"), ("shuffle", if shuffled { "true" } else { "false" }), ("maxAssociations", &count)]).add(prompt_set).add(answer_set),
    );
    pair_response(q, &pairs, partial, points);
}

/// A matchInteraction pairing each item with its category, worth the
/// points only when every item is in place.
fn categorization(q: &mut Parts, data: &Value, scoring: &[Value], points: f64) {
    let categories = field(data, "categories");
    let mut ids = Identifiers::default();
    let mut category_set = el("simpleMatchSet", &[]);
    for c in list(field(data, "category_order")) {
        let c = str(c);
        category_set.push(
            el("simpleAssociableChoice", &[("identifier", &ids.get("category", &c)), ("matchMax", "0")])
                .add(text(str(field(field(categories, &c), "item_body")))),
        );
    }
    // Sorted by text, so that the items' order does not give their
    // categories away.
    let mut items: Vec<(&String, String)> =
        field(data, "distractors").as_object().into_iter().flatten().map(|(k, v)| (k, str(field(v, "item_body")))).collect();
    items.sort_by(|a, b| a.1.cmp(&b.1));
    let mut item_set = el("simpleMatchSet", &[]);
    for (k, body) in &items {
        item_set.push(el("simpleAssociableChoice", &[("identifier", &ids.get("item", k)), ("matchMax", "1")]).add(text(body)));
    }
    let mut pairs = Vec::new();
    for v in scoring {
        let category = ids.get("category", &str(field(v, "id")));
        for m in list(field(field(v, "scoring_data"), "value")) {
            pairs.push(format!("{} {category}", ids.get("item", &str(m))));
        }
    }
    q.body.push(
        el("matchInteraction", &[("responseIdentifier", "RESPONSE"), ("shuffle", "true"), ("maxAssociations", &items.len().to_string())])
            .add(item_set)
            .add(category_set),
    );
    pair_response(q, &pairs, false, points);
}

/// Declares a matchInteraction's response and scores it: all pairs right,
/// or each right pair worth its share when `partial` is set.
fn pair_response(q: &mut Parts, pairs: &[String], partial: bool, points: f64) {
    let mut resp = response("RESPONSE", "multiple", "directedPair").add(correct_response(pairs));
    if partial && !pairs.is_empty() {
        let mut mapping = el("mapping", &[("lowerBound", "0"), ("upperBound", &num(points)), ("defaultValue", "0")]);
        let share = num(points / pairs.len() as f64);
        for p in pairs {
            mapping.push(el("mapEntry", &[("mapKey", p), ("mappedValue", &share)]));
        }
        resp.push(mapping);
        q.processing.push(el("setOutcomeValue", &[("identifier", "SCORE")]).add(el("mapResponse", &[("identifier", "RESPONSE")])));
    } else {
        q.processing.push(if_then(el("match", &[]).add(variable("RESPONSE")).add(correct_of("RESPONSE")), vec![set_score(points)]));
    }
    q.responses.push(resp);
}

/// An orderInteraction, shuffled since its choices are listed in their
/// correct order, worth the points when the order is right. The labels for
/// the list's ends become its prompt.
fn ordering(q: &mut Parts, data: &Value, order: &[Value], props: &Value, points: f64, c: &mut Converter) {
    let choices = field(data, "choices");
    let mut ids = Identifiers::default();
    let mut interaction = el("orderInteraction", &[("responseIdentifier", "RESPONSE"), ("shuffle", "true")]);
    let (top, bottom) = (str(field(props, "top_label")), str(field(props, "bottom_label")));
    if is_true(field(props, "include_labels")) && !(top.is_empty() && bottom.is_empty()) {
        let mut ends = Vec::new();
        if !top.is_empty() {
            ends.push(format!("Top: {top}."));
        }
        if !bottom.is_empty() {
            ends.push(format!("Bottom: {bottom}."));
        }
        interaction.push(el("prompt", &[]).add(text(ends.join(" "))));
    }
    let mut correct = Vec::new();
    for id in order {
        let id = str(id);
        let cid = ids.get("choice", &id);
        let body = c.convert(&str(field(field(choices, &id), "item_body")));
        interaction.push(el("simpleChoice", &[("identifier", &cid)]).add(raw(body)));
        correct.push(cid);
    }
    q.responses.push(response("RESPONSE", "ordered", "identifier").add(correct_response(&correct)));
    q.body.push(interaction);
    q.processing.push(if_then(el("match", &[]).add(variable("RESPONSE")).add(correct_of("RESPONSE")), vec![set_score(points)]));
}

thread_local! {
    /// Whether the quiz being written is a 2.0 one ([`File::syntax2`]).
    static V2: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The identifier of a dropdown's choice. In a 2.0 quiz it names its
/// blank, so that two blanks with the same choice, or a choice called
/// SCORE, do not share an identifier.
fn blank_choice(blank: usize, id: String) -> String {
    if V2.get() {
        format!("b{}-{id}", blank + 1)
    } else {
        id
    }
}

/// The condition under which `response` matches one of a numeric
/// question's answers.
fn numeric_condition(v: &Value, response: Node) -> std::result::Result<Node, String> {
    let value = str(field(v, "value"));
    match str(field(v, "type")).as_str() {
        "exactResponse" => Ok(el("equal", &[("toleranceMode", "exact")]).add(response).add(float_value(&value))),
        "marginOfError" => {
            let mode = if str(field(v, "margin_type")) == "percent" { "relative" } else { "absolute" };
            let m = str(field(v, "margin"));
            // The standard measures a relative tolerance from the first
            // operand, so the reference's form, with the response first,
            // accepts another range than the one written; and it has no
            // meaning below zero. A 2.0 quiz states the bounds.
            if V2.get() && mode == "relative" {
                if let (Some(value), Some(margin)) = (parse_float(&value), parse_float(&m)) {
                    let delta = (value * margin / 100.0).abs();
                    return Ok(el("and", &[])
                        .add(el("gte", &[]).add(response.clone()).add(float_value(&num(value - delta))))
                        .add(el("lte", &[]).add(response).add(float_value(&num(value + delta)))));
                }
            }
            Ok(el("equal", &[("toleranceMode", mode), ("tolerance", &format!("{m} {m}"))]).add(response).add(float_value(&value)))
        }
        "withinARange" => Ok(el("and", &[])
            .add(el("gte", &[]).add(response.clone()).add(float_value(&str(field(v, "start")))))
            .add(el("lte", &[]).add(response).add(float_value(&str(field(v, "end")))))),
        "preciseResponse" => {
            let mode = if str(field(v, "precision_type")) == "significantDigits" { "significantFigures" } else { "decimalPlaces" };
            Ok(el("equalRounded", &[("roundingMode", mode), ("figures", &str(field(v, "precision")))]).add(response).add(float_value(&value)))
        }
        t => Err(format!("unknown numeric answer type {t:?}")),
    }
}

/// A correct response to a numeric answer: its value, or the middle of its
/// range.
fn correct_number(v: &Value) -> String {
    if str(field(v, "type")) == "withinARange" {
        return match (parse_float(&str(field(v, "start"))), parse_float(&str(field(v, "end")))) {
            (Some(start), Some(end)) => num((start + end) / 2.0),
            _ => String::new(),
        };
    }
    str(field(v, "value"))
}

static NC_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_.-]*$").unwrap());
static NOT_NAME_CHAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^A-Za-z0-9_.-]").unwrap());

fn is_integer(s: &str) -> bool {
    parse_float(s).is_some_and(|f| f == (f as i64) as f64)
}

fn trim_int(s: &str) -> String {
    (parse_float(s).unwrap_or(0.0) as i64).to_string()
}

/// Makes a formula question's variables template variables drawn from
/// their ranges, and its answer the formula's value at them.
fn formula(q: &mut Parts, value: &Value, points: f64, c: &mut Converter) -> std::result::Result<(), ItemError> {
    let vars = list(field(value, "variables"));
    let names: Vec<String> = vars.iter().map(|v| str(field(v, "name"))).collect();
    let expr = str(field(value, "formula"));
    let tree = parse_formula(&expr, &names).map_err(|e| ItemError::Invalid(format!("formula {expr:?}: {e}")))?;
    let answer = formula_expr(&tree).map_err(|e| ItemError::Unsupported(format!("left out a formula question: formula {expr:?}: {e}")))?;
    let template = |name: &str, param: bool| {
        let n = el("templateDeclaration", &[("identifier", name), ("cardinality", "single"), ("baseType", "float"), ("mathVariable", "true")]);
        if param {
            n.attr("paramVariable", "true")
        } else {
            n
        }
    };
    for v in vars {
        let name = str(field(v, "name"));
        if !NC_NAME.is_match(&name) {
            return Err(ItemError::Unsupported(format!("left out a formula question: variable {name:?} is not a valid QTI identifier")));
        }
        let precision = num64(field(v, "precision")) as i64;
        let (min, max) = (str(field(v, "min")), str(field(v, "max")));
        q.templates.push(template(&name, true));
        let draw = if precision <= 0 && is_integer(&min) && is_integer(&max) {
            el("integerToFloat", &[]).add(el("randomInteger", &[("min", &trim_int(&min)), ("max", &trim_int(&max))]))
        } else {
            el("roundTo", &[("roundingMode", "decimalPlaces"), ("figures", &precision.max(0).to_string())])
                .add(el("randomFloat", &[("min", &min), ("max", &max)]))
        };
        q.templating.push(el("setTemplateValue", &[("identifier", &name)]).add(draw));
    }
    q.templates.push(template("ANSWER", false));
    q.templating.push(el("setTemplateValue", &[("identifier", "ANSWER")]).add(answer));
    q.templating.push(el("setCorrectResponse", &[("identifier", "RESPONSE")]).add(variable("ANSWER")));
    q.responses.push(response("RESPONSE", "single", "float"));
    let numeric = field(value, "numeric");
    // Canvas grades against its solutions, rounded as they are written, so
    // an exact answer is one that rounds the same way.
    let mut cond = el("equal", &[("toleranceMode", "exact")]).add(variable("RESPONSE")).add(variable("ANSWER"));
    if let Some((mode, figures)) = solution_rounding(list(field(value, "generated_solutions"))) {
        cond = el("equalRounded", &[("roundingMode", mode), ("figures", &figures.to_string())]).add(variable("RESPONSE")).add(variable("ANSWER"));
    }
    if str(field(numeric, "type")) == "marginOfError" {
        let margin = json!({"type": "marginOfError", "value": "0", "margin": field(numeric, "margin"), "margin_type": field(numeric, "margin_type")});
        if V2.get() {
            // The tolerance is measured from the first operand: the answer.
            let mode = if str(field(numeric, "margin_type")) == "percent" { "relative" } else { "absolute" };
            let m = str(field(numeric, "margin"));
            cond = el("equal", &[("toleranceMode", mode), ("tolerance", &format!("{m} {m}"))]).add(variable("ANSWER")).add(variable("RESPONSE"));
        } else {
            cond = numeric_condition(&margin, variable("RESPONSE")).map_err(ItemError::Invalid)?;
            cond.kids[1] = variable("ANSWER").into();
        }
    }
    q.processing.push(if_then(cond, vec![set_score(points)]));
    c.vars = names;
    Ok(())
}

/// Infers how a formula question's solutions are rounded: to significant
/// figures in scientific notation (9.41*10^0), and to decimal places
/// otherwise, as many as the most precise solution has.
pub(crate) fn solution_rounding(solutions: &[Value]) -> Option<(&'static str, usize)> {
    let mut figures = 0;
    for sol in solutions {
        let out = str(field(sol, "output"));
        if let Some((mant, _)) = out.split_once("*10^") {
            // The mantissa is normalized, so all of its digits count.
            let digits = mant.chars().filter(|c| *c != '-' && *c != '.').count();
            return Some(("significantFigures", digits.max(1)));
        }
        if let Some((_, frac)) = out.split_once('.') {
            figures = figures.max(frac.len());
        }
    }
    (!solutions.is_empty()).then_some(("decimalPlaces", figures))
}

const MATH_OPERATORS: &[&str] = &["sin", "cos", "tan", "asin", "acos", "atan", "ln", "log", "exp", "abs", "floor", "ceil"];

fn formula_expr(n: &FormulaNode) -> std::result::Result<Node, String> {
    let mut args = n.args.iter().map(formula_expr).collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(match n.op.as_str() {
        "num" => float_value(&num(n.num)),
        "var" => variable(&n.name),
        "const" => el("mathConstant", &[("name", &n.name)]),
        "neg" => el("product", &[]).add(float_value("-1")).add_all(args),
        "+" => el("sum", &[]).add_all(args),
        "-" => el("subtract", &[]).add_all(args),
        "*" => el("product", &[]).add_all(args),
        "/" => el("divide", &[]).add_all(args),
        "^" | "pow" => {
            if args.len() != 2 {
                return Err("pow takes two arguments".into());
            }
            el("power", &[]).add_all(args)
        }
        "sqrt" => {
            if args.is_empty() {
                return Err("sqrt takes one argument".into());
            }
            el("power", &[]).add(args.remove(0)).add(float_value("0.5"))
        }
        "round" => el("integerToFloat", &[]).add(el("round", &[]).add_all(args)),
        op @ ("min" | "max") => el(op, &[]).add_all(args),
        op if MATH_OPERATORS.contains(&op) => el("mathOperator", &[("name", op)]).add_all(args),
        op => return Err(format!("function {op} has no QTI form")),
    })
}

/// Writes a fill-in-the-blank question: each blank becomes a text entry
/// or, for a dropdown, an inline choice, and earns an equal share of the
/// points. Returns the blanks' IDs, which the question text must hold.
fn blanks(q: &mut Parts, data: &Value, scoring: &[Value], points: f64, c: &mut Converter, props: &Value) -> std::result::Result<Vec<String>, ItemError> {
    let defs = list(field(data, "blanks"));
    let shuffles = field(field(field(props, "shuffle_rules"), "blanks"), "children");
    let rules: BTreeMap<String, &Value> = scoring.iter().filter(|s| s.is_object()).map(|s| (str(field(s, "id")), s)).collect();
    let mut interactions = BTreeMap::new();
    let share = if defs.is_empty() { 0.0 } else { points / defs.len() as f64 };
    q.processing.push(el("setOutcomeValue", &[("identifier", "SCORE")]).add(float_value("0")));
    for (i, d) in defs.iter().enumerate() {
        let bid = str(field(d, "id"));
        let resp = format!("RESPONSE_{}", i + 1);
        let rule = rules.get(&bid).copied().unwrap_or(&Value::Null);
        let sd = field(rule, "scoring_data");
        let mut cond = None;
        if str(field(d, "answer_type")) == "dropdown" {
            let mut ids = Identifiers::default();
            let shuffled = V2.get() && is_true(field(field(field(field(shuffles, &i.to_string()), "children"), "choices"), "shuffled"));
            let mut interaction = el("inlineChoiceInteraction", &[("responseIdentifier", &resp), ("shuffle", if shuffled { "true" } else { "false" })]);
            for ch in list(field(d, "choices")) {
                let label = plain(&str(field(ch, "item_body")));
                let cid = blank_choice(i, ids.named("choice", &str(field(ch, "id")), &label));
                interaction.push(el("inlineChoice", &[("identifier", &cid)]).add(text(label)));
            }
            let correct = blank_choice(i, ids.get("choice", &str(field(sd, "value"))));
            q.responses.push(response(&resp, "single", "identifier").add(correct_response([correct])));
            interactions.insert(bid.clone(), interaction);
            cond = Some(el("match", &[]).add(variable(&resp)).add(correct_of(&resp)));
        } else {
            let answer = str(field(sd, "value"));
            let mut decl = response(&resp, "single", "string");
            let ignore_case = !is_false(field(sd, "ignore_case"));
            match str(field(rule, "scoring_algorithm")).as_str() {
                "TextEquivalence" | "" => {
                    decl.push(correct_response([&answer]));
                    cond = Some(el("stringMatch", &[("caseSensitive", &(!ignore_case).to_string())]).add(variable(&resp)).add(string_value(&answer)));
                }
                "TextCloseEnough" => {
                    c.warn(
                        Code::AnswerApproximated,
                        format!(
                            "blank {}: accepts answers within an edit distance of {} in Canvas, but only exact ones (ignoring case) in QTI",
                            i + 1,
                            str(field(sd, "edit_distance"))
                        ),
                    );
                    decl.push(correct_response([&answer]));
                    cond = Some(el("stringMatch", &[("caseSensitive", "false")]).add(variable(&resp)).add(string_value(&answer)));
                }
                "TextContainsAnswer" => {
                    decl.push(correct_response([&answer]));
                    cond = Some(el("patternMatch", &[("pattern", &format!(".*{}.*", literal(&answer, ignore_case)))]).add(variable(&resp)));
                }
                "TextRegex" => match xsd_pattern(&answer) {
                    Ok(pattern) => cond = Some(el("patternMatch", &[("pattern", &pattern)]).add(variable(&resp))),
                    Err(e) => c.warn(
                        Code::RegexUnsupported,
                        format!("blank {}: regular expression {answer:?} has no XML Schema form ({e}), so the blank is left for a grader", i + 1),
                    ),
                },
                algo => return Err(ItemError::Invalid(format!("blank {}: unknown scoring {algo:?}", i + 1))),
            }
            q.responses.push(decl);
            interactions.insert(
                bid.clone(),
                el("textEntryInteraction", &[("responseIdentifier", &resp), ("expectedLength", &if V2.get() { "15".to_string() } else { answer.len().max(10).to_string() })]),
            );
        }
        if let Some(cond) = cond {
            let add = el("setOutcomeValue", &[("identifier", "SCORE")]).add(el("sum", &[]).add(variable("SCORE")).add(float_value(&num(share))));
            q.processing.push(if_then(cond, vec![add]));
        }
    }
    if V2.get() && share > 0.0 {
        // The shares are floating-point numbers and need not sum to the
        // points: with every blank right, the score is the points.
        let all = el("gt", &[]).add(variable("SCORE")).add(float_value(&num(points - share / 2.0)));
        q.processing.push(if_then(all, vec![set_score(points)]));
    }
    c.blanks = Some(interactions);
    Ok(defs.iter().map(|d| str(field(d, "id"))).collect())
}

/// Writes feedback on particular choices.
fn answer_feedback(q: &mut Parts, e: &Map<String, Value>, ids: &mut Identifiers, multiple: bool, c: &mut Converter) {
    // A map's keys are in order.
    for (k, v) in get(e, "answer_feedback").as_object().into_iter().flatten() {
        let html = str(v);
        if plain(&html).trim().is_empty() {
            continue;
        }
        let cid = ids.get("choice", k);
        let chosen = if multiple {
            el("member", &[]).add(identifier_value(&cid)).add(variable("RESPONSE"))
        } else {
            el("match", &[]).add(variable("RESPONSE")).add(identifier_value(&cid))
        };
        q.processing.push(if_then(chosen, vec![add_feedback(&cid)]));
        q.feedback.push(modal(&cid, &html, c));
    }
}

/// Writes the feedback shown always, and on correct and incorrect answers.
fn general_feedback(q: &mut Parts, e: &Map<String, Value>, graded: bool, c: &mut Converter) {
    let fb = get(e, "feedback");
    let html = |k: &str| str(field(fb, k));
    let has = |k: &str| !plain(&html(k)).trim().is_empty();
    let mut rules = Vec::new();
    if has("neutral") {
        rules.push(add_feedback("general"));
        q.feedback.push(modal("general", &html("neutral"), c));
    }
    if graded && (has("correct") || has("incorrect")) {
        let full = el("gte", &[]).add(variable("SCORE")).add(variable("MAXSCORE"));
        if has("correct") {
            rules.push(if_then(full.clone(), vec![add_feedback("correct")]));
            q.feedback.push(modal("correct", &html("correct"), c));
        }
        if has("incorrect") {
            rules.push(if_then(el("not", &[]).add(full), vec![add_feedback("incorrect")]));
            q.feedback.push(modal("incorrect", &html("incorrect"), c));
        }
    }
    if q.feedback.is_empty() {
        return;
    }
    q.outcomes.push(el("outcomeDeclaration", &[("identifier", "FEEDBACK"), ("cardinality", "multiple"), ("baseType", "identifier")]));
    // Feedback on correctness depends on the score, so it comes last.
    q.processing.extend(rules);
}

fn add_feedback(id: &str) -> Node {
    el("setOutcomeValue", &[("identifier", "FEEDBACK")]).add(el("multiple", &[]).add(variable("FEEDBACK")).add(identifier_value(id)))
}

fn modal(id: &str, html: &str, c: &mut Converter) -> Node {
    let body = c.convert(html);
    el("modalFeedback", &[("outcomeIdentifier", "FEEDBACK"), ("showHide", "show"), ("identifier", id)]).add(raw(div(&body)))
}

fn if_then(cond: Node, then: Vec<Node>) -> Node {
    el("responseCondition", &[]).add(el("responseIf", &[]).add(cond).add_all(then))
}

fn any_of(mut conds: Vec<Node>) -> Node {
    if conds.len() == 1 {
        return conds.remove(0);
    }
    el("or", &[]).add_all(conds)
}

fn set_score(points: f64) -> Node {
    el("setOutcomeValue", &[("identifier", "SCORE")]).add(float_value(&num(points)))
}

fn variable(id: &str) -> Node {
    el("variable", &[("identifier", id)])
}

fn correct_of(id: &str) -> Node {
    el("correct", &[("identifier", id)])
}

fn base_value(base_type: &str, v: &str) -> Node {
    el("baseValue", &[("baseType", base_type)]).add(text(v))
}

fn float_value(v: &str) -> Node {
    base_value("float", v)
}

fn string_value(v: &str) -> Node {
    base_value("string", v)
}

fn identifier_value(v: &str) -> Node {
    base_value("identifier", v)
}

fn default_value(v: &str) -> Node {
    el("defaultValue", &[]).add(el("value", &[]).add(text(v)))
}

fn div(content: &str) -> String {
    if content.trim().is_empty() {
        "<div/>".into()
    } else {
        format!("<div>{content}</div>")
    }
}

/// Maps Canvas's IDs (UUIDs, which may start with a digit) to QTI
/// identifiers.
#[derive(Default)]
struct Identifiers(BTreeMap<String, String>);

impl Identifiers {
    /// Like `get`, but uses `name` itself when it is a valid identifier
    /// not yet taken. Canvas's importer reads a dropdown in a question
    /// that also has text blanks as a text blank, whose answer is the
    /// correct identifier.
    fn named(&mut self, prefix: &str, canvas_id: &str, name: &str) -> String {
        if let Some(id) = self.0.get(canvas_id) {
            return id.clone();
        }
        if NC_NAME.is_match(name) && !self.0.values().any(|id| id == name) {
            self.0.insert(canvas_id.to_string(), name.to_string());
            return name.to_string();
        }
        self.get(prefix, canvas_id)
    }

    fn get(&mut self, prefix: &str, canvas_id: &str) -> String {
        self.0.entry(canvas_id.to_string()).or_insert_with(|| format!("{prefix}_{}", NOT_NAME_CHAR.replace_all(canvas_id, "_"))).clone()
    }
}

const PATTERN_META: &str = r"\|.-^?*+{}()[]$";

/// Writes `s` as an XML Schema pattern matching itself, with letters in
/// either case when `ignore_case` is set.
fn literal(s: &str, ignore_case: bool) -> String {
    let mut b = String::new();
    for r in s.chars() {
        let (lower, upper) = (r.to_lowercase().to_string(), r.to_uppercase().to_string());
        if PATTERN_META.contains(r) {
            b.push('\\');
            b.push(r);
        } else if ignore_case && lower != upper {
            b.push_str(&format!("[{lower}{upper}]"));
        } else {
            b.push(r);
        }
    }
    b
}

/// Translates a Canvas regular expression, which matches anywhere in the
/// answer, to an XML Schema pattern, which must match all of it.
/// Constructs XML Schema lacks (anchors other than at the ends,
/// lookaround, backreferences, lazy quantifiers, flags, word boundaries)
/// are errors.
pub(crate) fn xsd_pattern(re: &str) -> std::result::Result<String, String> {
    Regex::new(re).map_err(|e| e.to_string().lines().last().unwrap_or("invalid").trim().to_string())?;
    let anchored_start = re.starts_with('^');
    let mut body = re.strip_prefix('^').unwrap_or(re).to_string();
    let anchored_end = body.ends_with('$') && !body.ends_with(r"\$");
    if let Some(b) = body.strip_suffix('$') {
        body = b.to_string();
    }
    if !anchored_end && re.ends_with('$') && body.ends_with('\\') {
        body.push('$');
    }
    let body = body.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut in_class = false;
    let mut i = 0;
    while i < body.len() {
        let ch = body[i];
        if ch == b'\\' && i + 1 < body.len() {
            let next = body[i + 1];
            i += 2;
            if b"dDsSwWnrt".contains(&next) || PATTERN_META.as_bytes().contains(&next) {
                out.push(b'\\');
                out.push(next);
            } else if b"bBAzZ".contains(&next) || (b'1'..=b'9').contains(&next) {
                return Err(format!("\\{}", next as char));
            } else {
                out.push(next); // an escaped ordinary character is itself
            }
            continue;
        }
        if in_class {
            if ch == b']' {
                in_class = false;
            }
            out.push(ch);
        } else if ch == b'[' {
            in_class = true;
            out.push(ch);
            if i + 1 < body.len() && body[i + 1] == b'^' {
                out.push(b'^');
                i += 1;
            }
        } else if ch == b'(' && i + 1 < body.len() && body[i + 1] == b'?' {
            if i + 2 < body.len() && body[i + 2] == b':' {
                out.push(b'(');
                i += 3;
                continue;
            }
            return Err(format!("(?{}", body[(i + 2).min(body.len() - 1)] as char));
        } else if (ch == b'?' || ch == b'+') && i > 0 && b"*+?}".contains(&body[i - 1]) && (i < 2 || body[i - 2] != b'\\') {
            return Err("lazy or possessive quantifier".into());
        } else if ch == b'^' || ch == b'$' {
            return Err(format!("anchor {} inside the expression", ch as char));
        } else {
            out.push(ch);
        }
        i += 1;
    }
    let mut p = String::from_utf8_lossy(&out).into_owned();
    if !anchored_start {
        p = format!(".*{p}");
    }
    if !anchored_end {
        p.push_str(".*");
    }
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xsd_patterns() {
        for (input, want) in [
            (r"\ *n\ *\/\ *\(\ *n\ *\+\ *1\ *\)\ *", r".* *n */ *\( *n *\+ *1 *\) *.*"),
            (r"^\s*(?:yes|y)\s*$", r"\s*(yes|y)\s*"),
            (r"^[^0-9]+\d$", r"[^0-9]+\d"),
            (r"cost\$", r".*cost\$.*"),
        ] {
            assert_eq!(xsd_pattern(input).as_deref(), Ok(want), "xsd_pattern({input:?})");
        }
        for input in [r"\bword\b", "(?i)yes", "a+?", r"(a)\1", "a^b"] {
            assert!(xsd_pattern(input).is_err(), "xsd_pattern({input:?}) succeeded");
        }
    }

    #[test]
    fn solution_roundings() {
        let sols = |outputs: &[&str]| outputs.iter().map(|o| json!({"output": o})).collect::<Vec<_>>();
        assert_eq!(solution_rounding(&sols(&["9.41*10^0", "1.23*10^1"])), Some(("significantFigures", 3)));
        assert_eq!(solution_rounding(&sols(&["0.00*10^0"])), Some(("significantFigures", 3)));
        assert_eq!(solution_rounding(&sols(&["5.5", "1.2345", "7"])), Some(("decimalPlaces", 4)));
        assert_eq!(solution_rounding(&[]), None);
    }
}
