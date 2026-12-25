//! A quiz laid out for reading: what the HTML page and the paper exams
//! show, in one form that each of them renders.

use crate::compile::{build_formula, formula_seed};
use crate::error::Result;
use crate::gofmt::float;
use crate::inline::{parse_blank2, protect, restore, BlankKind};
use super::look::{Options, Shuffler};
use crate::parse::{shuffles, NumericAnswer, Question, QuestionType, Quiz};
use crate::render::dir_of;

/// A blank is written between these two characters, which no text holds:
/// what is between them is shown on the blank's line.
pub(crate) const BLANK_OPEN: char = '\u{e000}';
pub(crate) const BLANK_CLOSE: char = '\u{e001}';

pub(crate) struct Sheet {
    pub title: String,
    pub description: String,
    pub points: f64,
    pub blocks: Vec<Block>,
    /// What the sheet cannot show, for the caller to report.
    pub omitted: Vec<String>,
}

pub(crate) enum Block {
    /// The sentence that opens a pool.
    PoolStart(String),
    PoolEnd,
    Text { title: String, body: String, dir: Option<String> },
    Question { number: usize, points: f64, parts: Vec<Part>, dir: Option<String> },
}

/// A piece of a question. Every string is Markdown.
pub(crate) enum Part {
    Body(String),
    Choices { multiple: bool, items: Vec<ChoiceLine> },
    /// Ruled lines to write an answer on.
    Lines(usize),
    List { label: String, items: Vec<String>, numbered: bool },
    /// Shown with solutions only.
    Note { label: &'static str, text: String },
}

pub(crate) struct ChoiceLine {
    pub text: String,
    pub correct: bool,
    pub note: String,
}

/// Writes plain text as Markdown that reads as itself.
pub(crate) fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if r"\`*_[]<>$|#~".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn numeric(n: &NumericAnswer) -> String {
    match n.kind.as_str() {
        "marginOfError" => format!("{} ± {}{}", n.value, n.margin, if n.margin_type == "percent" { "%" } else { "" }),
        "withinARange" => format!("from {} to {}", n.start, n.end),
        "preciseResponse" => {
            let unit = if n.precision_type == "decimalPlaces" { "decimal places" } else { "significant digits" };
            format!("{} to {} {unit}", n.value, n.precision)
        }
        _ => n.value.clone(),
    }
}

/// The question text with each blank between the blank characters:
/// empty, or holding its answer.
fn with_blanks(text: &str, solutions: bool, mut shuffler: Option<Shuffler>) -> String {
    let (protected, spans) = protect(text);
    restore(&protected, &spans, |s| {
        if s.math {
            return format!("${}$", s.text);
        }
        let shown = match parse_blank2(&s.text) {
            Ok(b) if b.kind == BlankKind::Select => {
                let mut options: Vec<&str> = b.choices.iter().filter(|c| !solutions || c.correct).map(|c| c.text.as_str()).collect();
                if let Some(s) = shuffler.as_mut() {
                    s.shuffle(&mut options);
                }
                options.join(" / ")
            }
            Ok(b) if solutions => match b.kind {
                BlankKind::Contains => format!("…{}…", b.accepted.join(" / ")),
                BlankKind::Regex if b.accepted.len() == 1 => format!("/{}/", b.accepted[0]),
                _ => b.accepted.join(" / "),
            },
            _ => String::new(),
        };
        format!("{BLANK_OPEN}{}{BLANK_CLOSE}", plain(&shown))
    })
}

fn question(q: &Question, index: usize, quiz: &Quiz, opts: &Options, omitted: &mut Vec<String>) -> Result<Option<Vec<Part>>> {
    use QuestionType::*;
    let solutions = opts.solutions;
    let kind = q.kind.unwrap_or(Stimulus);
    let set = q.settings.clone().unwrap_or_default();
    // With a seed, what the quiz shuffles for each student is shuffled
    // here, the same in the paper and in its answer key.
    let shuffled = shuffles(&q.settings, quiz.options.get("shuffle answers").copied().unwrap_or(false));
    let shuffler = || opts.seed.filter(|_| shuffled).map(|seed| Shuffler::new(seed, index));
    let mut text = with_blanks(&q.text, solutions, shuffler());
    let mut parts = Vec::new();
    let answer = |text: String| Part::Note { label: "Answer", text };
    let mut after = Vec::new();
    match kind {
        Choice | Multi => {
            let mut items: Vec<ChoiceLine> = q.choices.iter().map(|c| ChoiceLine { text: c.text.clone(), correct: solutions && c.correct, note: if solutions { c.feedback.clone() } else { String::new() } }).collect();
            if let Some(mut s) = shuffler() {
                s.shuffle(&mut items);
            }
            after.push(Part::Choices { multiple: kind == Multi, items });
        }
        TrueFalse => {
            let line = |label: &str, value: bool| ChoiceLine { text: label.into(), correct: solutions && q.true_false == Some(value), note: String::new() };
            after.push(Part::Choices { multiple: false, items: vec![line("True", true), line("False", false)] });
        }
        Short => {
            after.push(Part::Lines(1));
            after.push(answer(q.answers.iter().map(|a| plain(a)).collect::<Vec<_>>().join(" *or* ")));
        }
        Numeric => {
            after.push(Part::Lines(1));
            after.push(answer(q.numeric.iter().map(|n| plain(&numeric(n))).collect::<Vec<_>>().join(" *or* ")));
        }
        Fill => {}
        Essay => {
            if set.min_words != 0 || set.max_words != 0 {
                let limit = match (set.min_words, set.max_words) {
                    (0, max) => format!("at most {max} words"),
                    (min, 0) => format!("at least {min} words"),
                    (min, max) => format!("{min} to {max} words"),
                };
                after.push(Part::Body(format!("*Write {limit}.*")));
            }
            after.push(Part::Lines(8));
            after.push(Part::Note { label: "Grader notes", text: q.grader_notes.clone() });
        }
        Upload => {
            let types = if q.types.is_empty() { String::new() } else { format!(" ({})", q.types.replace(',', ", ")) };
            after.push(Part::Body(format!("*Submit a file{types}.*")));
            after.push(Part::Note { label: "Grader notes", text: q.grader_notes.clone() });
        }
        Formula => {
            // A sheet shows one variant: the first that is generated.
            let f = q.formula.clone().unwrap_or_default();
            let value = build_formula(&f, &formula_seed(&quiz.seed, &f))?;
            let first = &value["generated_solutions"][0];
            // A span in double backticks is literal code, whatever it holds.
            static LITERAL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"``.+?``").expect("pattern"));
            let fill = |part: &str| {
                let mut part = part.to_string();
                for v in &f.vars {
                    let input = first["inputs"].as_array().and_then(|a| a.iter().find(|i| i["name"] == v.name.as_str()));
                    let shown = input.and_then(|i| i["value"].as_f64()).map(|x| crate::gofmt::fixed(x, v.precision)).unwrap_or_default();
                    part = part.replace(&format!("`{}`", v.name), &shown);
                }
                part
            };
            let mut filled = String::new();
            let mut at = 0;
            for m in LITERAL.find_iter(&text) {
                filled.push_str(&fill(&text[at..m.start()]));
                filled.push_str(m.as_str());
                at = m.end();
            }
            filled.push_str(&fill(&text[at..]));
            text = filled;
            after.push(Part::Lines(1));
            let margin = if f.margin.is_empty() { String::new() } else { format!(" ± {}{}", f.margin, if f.margin_type == "percent" { "%" } else { "" }) };
            after.push(answer(format!("{}{margin} (from `{}`)", plain(first["output"].as_str().unwrap_or("")), f.expr)));
        }
        Matching => {
            let prompts = q.matches.iter().map(|m| if solutions { format!("{} → **{}**", plain(&m.prompt), plain(&m.answer)) } else { format!("{} → {BLANK_OPEN}{BLANK_CLOSE}", plain(&m.prompt)) }).collect();
            after.push(Part::List { label: String::new(), items: prompts, numbered: true });
            if !solutions {
                let mut answers: Vec<String> = q.matches.iter().map(|m| m.answer.clone()).chain(q.distractors.iter().cloned()).collect();
                answers.sort();
                answers.dedup();
                after.push(Part::List { label: "Choose from".into(), items: answers.iter().map(|a| plain(a)).collect(), numbered: false });
            }
        }
        Category => {
            if solutions {
                let items = q.categories.iter().map(|g| format!("**{}**: {}", plain(&g.name), g.items.iter().map(|i| plain(i)).collect::<Vec<_>>().join(", "))).collect();
                after.push(Part::List { label: String::new(), items, numbered: false });
                if !q.distractors.is_empty() {
                    after.push(Part::Note { label: "In no category", text: q.distractors.iter().map(|i| plain(i)).collect::<Vec<_>>().join(", ") });
                }
            } else {
                after.push(Part::List { label: "Categories".into(), items: q.categories.iter().map(|g| plain(&g.name)).collect(), numbered: false });
                let mut items: Vec<String> = q.categories.iter().flat_map(|g| g.items.iter().cloned()).chain(q.distractors.iter().cloned()).collect();
                items.sort();
                after.push(Part::List { label: "Items".into(), items: items.iter().map(|i| plain(i)).collect(), numbered: false });
            }
        }
        Ordering => {
            let label = match (q.labels[0].is_empty(), q.labels[1].is_empty()) {
                (false, false) => format!("From {} to {}", plain(&q.labels[0]), plain(&q.labels[1])),
                _ => String::new(),
            };
            if solutions {
                after.push(Part::List { label, items: q.order.clone(), numbered: true });
            } else {
                // Sorted, so that the order written does not give the answer away.
                let mut items = q.order.clone();
                items.sort();
                after.push(Part::List { label, items, numbered: false });
            }
        }
        Verbatim => {
            omitted.push(format!("line {}: left out a canvas-item block, which only Canvas can show", q.line));
            return Ok(None);
        }
        Stimulus | Include => return Ok(None),
    }
    parts.push(Part::Body(text));
    parts.extend(after);
    for (label, text) in [("Feedback", &q.feedback), ("If correct", &q.correct), ("If incorrect", &q.incorrect), ("Solution", &q.solution)] {
        parts.push(Part::Note { label, text: text.clone() });
    }
    // Notes are for solutions, and an empty one is not worth a line.
    parts.retain(|p| !matches!(p, Part::Note { text, .. } if !solutions || text.is_empty()));
    Ok(Some(parts))
}

pub(crate) fn sheet(quiz: &Quiz, opts: &Options) -> Result<Sheet> {
    let description = quiz.front.as_ref().and_then(|f| f.get("instructions")).and_then(|v| v.as_str()).map(String::from).unwrap_or_else(|| quiz.description.clone());
    let mut out = Sheet { title: quiz.title.clone(), description, points: crate::v2::total_points(quiz), blocks: Vec::new(), omitted: Vec::new() };
    let mut number = 0;
    let mut pool = None;
    for (index, q) in quiz.questions.iter().enumerate() {
        if q.pool != pool {
            if pool.is_some() {
                out.blocks.push(Block::PoolEnd);
            }
            if let Some(p) = q.pool {
                let members = quiz.questions.iter().filter(|m| m.pool == Some(p)).count();
                let p = &quiz.pools[p];
                let name = if p.title.is_empty() { String::new() } else { format!(" “{}”", p.title) };
                out.blocks.push(Block::PoolStart(format!(
                    "Pool{name}: each student gets {} of these {members} questions, worth {} point{} each.",
                    p.pick,
                    float(p.points_each),
                    if p.points_each == 1.0 { "" } else { "s" }
                )));
            }
            pool = q.pool;
        }
        let dir = (!q.file.is_empty()).then(|| dir_of(&q.file));
        if q.kind == Some(QuestionType::Stimulus) {
            out.blocks.push(Block::Text { title: q.title.clone(), body: q.text.clone(), dir });
            continue;
        }
        let Some(parts) = question(q, index, quiz, opts, &mut out.omitted).map_err(|e| e.on_line(q.line))? else { continue };
        number += 1;
        out.blocks.push(Block::Question { number, points: q.points, parts, dir });
    }
    if pool.is_some() {
        out.blocks.push(Block::PoolEnd);
    }
    Ok(out)
}
