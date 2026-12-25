//! Building a quiz from the elements of a 2.0 file.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use super::lex::{Element, Kw, Lexer, Tok};
use crate::diag::{nearest, Diags};
use crate::formula::{parse_expr, FormulaAnswer, Var};
use crate::gofmt::parse_float;
use crate::inline::{find_blanks, parse_blank2};
use crate::model::{self, Item};
use crate::parse::{parse_numeric, Credit, Group, Match, Pool, Question, QuestionType, Quiz, Settings};

/// What a file is parsed with.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// A question file: questions only, no front matter.
    pub question_file: bool,
    /// `[vars]` of the project file.
    pub project_vars: BTreeMap<String, String>,
    /// `--var` values, which override the file's own.
    pub cli_vars: BTreeMap<String, String>,
    /// Keep HTML comments in the text of a question file, as the quiz
    /// that includes it asks with `keep_html_comments`.
    pub keep_html_comments: bool,
}

pub(crate) const FRONT_KEYS: &[&str] = &[
    "quizmd",
    "title",
    "description",
    "shuffle_answers",
    "show_correct_answers",
    "one_question_at_a_time",
    "allow_backtracking",
    "default_points",
    "credit",
    "seed",
    "tags",
    "vars",
    "keep_html_comments",
    "canvas",
];
pub(crate) const CANVAS_KEYS: &[&str] = &["published", "points_possible", "grading_type", "group", "outcomes", "due_at", "unlock_at", "lock_at", "settings"];
/// Where a 1.x front matter key went.
const MOVED_KEYS: &[(&str, &str)] = &[
    ("instructions", "description"),
    ("quiz_settings", "canvas.settings"),
    ("published", "canvas.published"),
    ("points_possible", "canvas.points_possible"),
    ("grading_type", "canvas.grading_type"),
    ("group", "canvas.group"),
    ("outcomes", "canvas.outcomes"),
    ("due_at", "canvas.due_at"),
    ("unlock_at", "canvas.unlock_at"),
    ("lock_at", "canvas.lock_at"),
];

static VAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{\s*([A-Za-z0-9_]+)\s*\}\}").unwrap());
static BRACES_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*[\w-]+\s*:\s*\{\{").unwrap());
static OFFSET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}-\d\d-\d\d[Tt ]\d\d:\d\d(:\d\d(\.\d+)?)?\s*([Zz]|[+-]\d\d:?\d\d)$").unwrap());
static KEY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").unwrap());
static POINTS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\S+?)\s*(?:pts?|points?)?$").unwrap());
static CREDIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(-?[0-9.]+)\s*(%|pts?|points?)$").unwrap());
static VAR_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z_][A-Za-z_0-9]*)\s+from\s+(\S+)\s+to\s+([^\s,]+)(?:\s*,\s*(\d+)\s+decimals?)?$").unwrap());
static ARROW_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s(?:->|→)\s").unwrap());

/// The line of a front matter key, for a diagnostic. A key written
/// `canvas.name` is looked for after the line that opens `canvas`.
fn key_line(lines: &[&str], end: usize, key: &str) -> usize {
    let leaf = key.rsplit('.').next().unwrap_or(key);
    let from = match key.split_once('.') {
        Some((table, _)) => (1..end).find(|&i| lines[i].starts_with(table) || lines[i].starts_with(&format!("[{table}"))).unwrap_or(0) + 1,
        None => 1,
    };
    (from..end).find(|&i| lines[i].trim_start().starts_with(leaf) && lines[i].trim_start()[leaf.len()..].trim_start().starts_with([':', '='])).map(|i| i + 1).unwrap_or(1)
}

fn toml_value(v: toml::Value) -> Value {
    match v {
        toml::Value::String(s) => Value::String(s),
        toml::Value::Integer(i) => Value::from(i),
        toml::Value::Float(f) => Value::from(f),
        toml::Value::Boolean(b) => Value::Bool(b),
        toml::Value::Datetime(d) => Value::String(d.to_string()),
        toml::Value::Array(a) => Value::Array(a.into_iter().map(toml_value).collect()),
        toml::Value::Table(t) => Value::Object(t.into_iter().map(|(k, v)| (k, toml_value(v))).collect()),
    }
}

/// Reads the front matter block, if the file opens with one. Returns its
/// mapping and the index of the first line after it.
fn read_front(lines: &[&str], d: &mut Diags) -> (Option<Map<String, Value>>, usize) {
    let Some(first) = lines.first().map(|l| l.trim_end()) else { return (None, 0) };
    if first.starts_with("+++") {
        d.err(1, "front-matter-fence", "front matter opens with --- (YAML) or ---toml; +++ is not read");
        let end = (1..lines.len()).find(|&i| lines[i].trim_end() == "+++");
        return (None, end.map(|i| i + 1).unwrap_or(1));
    }
    let Some(lang) = first.strip_prefix("---") else { return (None, 0) };
    if !matches!(lang, "" | "yaml" | "toml") {
        d.err(1, "front-matter-fence", format!("front matter is ---, ---yaml or ---toml, not ---{lang}"));
        return (None, lines.len());
    }
    let Some(end) = (1..lines.len()).find(|&i| lines[i].trim_end() == "---") else {
        d.err(1, "front-matter-unclosed", "the front matter is never closed; end it with a line that is exactly ---");
        return (None, lines.len());
    };
    let body = lines[1..end].join("\n");
    let value = if lang == "toml" {
        match body.parse::<toml::Table>() {
            Ok(t) => toml_value(toml::Value::Table(t)),
            Err(e) => {
                let line = e.span().map(|s| body[..s.start.min(body.len())].matches('\n').count() + 2).unwrap_or(1);
                d.err(line, "front-matter-syntax", format!("TOML: {}", if e.message().trim().is_empty() { "a value is missing or cut short" } else { e.message() }).lines().next().unwrap_or("TOML").to_string());
                return (None, end + 1);
            }
        }
    } else {
        for (i, l) in lines[1..end].iter().enumerate() {
            if BRACES_RE.is_match(l) {
                d.err(i + 2, "yaml-braces", "YAML reads a value that starts with {{ as a mapping; put it in quotes, as in due_at: \"{{ due }}\"");
            }
        }
        if d.errors() > 0 {
            return (None, end + 1);
        }
        match serde_yaml_ng::from_str::<Value>(&body) {
            Ok(v) => v,
            Err(e) => {
                let line = e.location().map(|l| l.line() + 1).unwrap_or(1);
                let msg = e.to_string();
                let help = if msg.contains("mapping values are not allowed") {
                    "; a value that contains a colon and a space needs quotes, as in title: \"Quiz 3: Caches\""
                } else {
                    ""
                };
                d.err(line, "front-matter-syntax", format!("YAML: {msg}{help}"));
                return (None, end + 1);
            }
        }
    };
    match value {
        Value::Object(m) => (Some(m), end + 1),
        Value::Null => (Some(Map::new()), end + 1),
        _ => {
            d.err(1, "front-matter-syntax", "the front matter must be a mapping of keys to values");
            (None, end + 1)
        }
    }
}

fn substitute(v: &mut Value, vars: &BTreeMap<String, String>, errors: &mut Vec<String>) {
    match v {
        Value::String(s) if s.contains("{{") => {
            let out = VAR_RE.replace_all(s, |m: &regex::Captures| match vars.get(&m[1]) {
                Some(v) => v.clone(),
                None => {
                    let known: Vec<&str> = vars.keys().map(String::as_str).collect();
                    let list = if known.is_empty() { "none are defined".to_string() } else { format!("known: {}", known.join(", ")) };
                    errors.push(format!("no variable {:?} ({list}); give it under vars: or with --var {}=value", &m[1], &m[1]));
                    String::new()
                }
            });
            if out.contains("{{") {
                errors.push(format!("{s:?}: a variable is written {{{{ name }}}}, with letters, digits and _ only"));
            }
            *s = out.into_owned();
        }
        Value::Array(a) => a.iter_mut().for_each(|x| substitute(x, vars, errors)),
        Value::Object(m) => m.values_mut().for_each(|x| substitute(x, vars, errors)),
        _ => {}
    }
}

fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::String(_) | Value::Number(_) | Value::Bool(_) => Some(model::str(v)),
        _ => None,
    }
}

struct Builder<'a> {
    d: &'a mut Diags,
    quiz: Quiz,
    question_file: bool,
    /// Whether the last element opened or belongs to a question or text.
    open: bool,
    /// Whether the open element is a pool's header.
    pool_head: bool,
    pool: Option<usize>,
    /// Whether the last line was a choice, or that choice's own lines.
    after_choice: bool,
    choice_feedback: Vec<usize>,
    letters: Vec<char>,
    used: Vec<(Kw, usize)>,
    description_line: usize,
    /// Whether a bad line was met since the last question line.
    poisoned: bool,
    /// Whether the element at hand directly follows its question line.
    first: bool,
    was_first: bool,
    /// The line of a Feedback: that is general but not first.
    loose_feedback: Option<usize>,
    /// The line of the heading that is the quiz's title.
    title_line: usize,
}

/// Parses a 2.0 file. The quiz may be partial when `d` holds errors.
pub(crate) fn parse(src: &str, opts: &Options, d: &mut Diags) -> Quiz {
    let text = src.strip_prefix('\u{feff}').unwrap_or(src).replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut quiz = Quiz { syntax2: true, default_points: 1.0, ..Default::default() };
    let mut keep_comments = opts.keep_html_comments;
    let mut first = 0;
    if opts.question_file {
        if lines.first().is_some_and(|l| l.starts_with("---")) {
            d.err(1, "question-file", "a question file has no front matter; quiz settings belong in the quizzes that include it");
            first = (1..lines.len()).find(|&i| lines[i].trim_end() == "---").map(|i| i + 1).unwrap_or(1);
        }
    } else {
        let (front, next) = read_front(&lines, d);
        first = next;
        if let Some(mut map) = front {
            keep_comments = map.get("keep_html_comments") == Some(&Value::Bool(true));
            apply_front(&mut quiz, &mut map, &lines, next, opts, d);
            quiz.keep_comments = keep_comments;
            // A comment in the description is a note too.
            if !keep_comments {
                if let Some(Value::String(text)) = quiz.front.as_mut().and_then(|f| f.get_mut("instructions")) {
                    *text = super::lex::strip_comments(text);
                }
            }
        }
    }
    let mut elements = Lexer { lines: &lines, keep_comments }.run(first, d);
    if !keep_comments {
        // The value of a line keyword is text as well: Match:, Answer:, a title.
        for e in &mut elements {
            if matches!(e.tok, Tok::Kw(_) | Tok::Numeric) && e.text.contains("<!--") {
                e.text = super::lex::strip_comments(&e.text).split_whitespace().collect::<Vec<_>>().join(" ");
            }
        }
    }
    let mut b = Builder {
        d,
        quiz,
        question_file: opts.question_file,
        open: false,
        pool_head: false,
        pool: None,
        after_choice: false,
        choice_feedback: Vec::new(),
        letters: Vec::new(),
        used: Vec::new(),
        description_line: 0,
        poisoned: false,
        first: false,
        was_first: false,
        loose_feedback: None,
        title_line: 0,
    };
    let mut body = elements.iter().filter(|e| e.tok != Tok::Comment);
    if let Some(e) = body.next() {
        if e.tok == Tok::Heading && lines[e.line - 1].starts_with("# ") && b.quiz.title.is_empty() && !opts.question_file {
            b.quiz.title = e.text.clone();
            b.title_line = e.line;
        }
    }
    for e in &elements {
        b.element(e);
    }
    b.finish();
    if let Some(p) = b.pool {
        let line = b.quiz.pools[p].line;
        b.d.err(line, "pool-unclosed", "this pool is never closed; end it with an End pool: line");
    }
    if !opts.question_file && b.quiz.title.is_empty() && b.d.errors() == 0 {
        b.d.err(1, "missing-title", "the quiz has no title; give one as title: in the front matter or as a # heading on the first line");
    }
    b.quiz
}

fn apply_front(quiz: &mut Quiz, map: &mut Map<String, Value>, lines: &[&str], end: usize, opts: &Options, d: &mut Diags) {
    let line = |key: &str| key_line(lines, end, key);
    for (key, v) in map.iter() {
        if !FRONT_KEYS.contains(&key.as_str()) {
            let hint = match MOVED_KEYS.iter().find(|m| m.0 == key) {
                Some(m) => format!("; it is written {} in 2.0", m.1),
                None => match nearest(key, FRONT_KEYS.iter().copied()) {
                    Some(k) => format!("; did you mean {k}?"),
                    None => format!("; the keys are {}", FRONT_KEYS.join(", ")),
                },
            };
            d.err(line(key), "unknown-key", format!("unknown front matter key {key}{hint}"));
        } else if v.is_null() {
            d.err(line(key), "null-value", format!("{key} has no value; remove the key or give it one"));
        }
    }
    // Variables: the project file's, then the quiz's, then the command line's.
    let mut vars = opts.project_vars.clone();
    match map.get("vars") {
        None | Some(Value::Null) => {}
        Some(Value::Object(m)) => {
            for (k, v) in m {
                match scalar(v) {
                    Some(s) => {
                        vars.insert(k.clone(), s);
                    }
                    None => d.err(line(k), "front-matter-type", format!("vars.{k} must be text, a number or true/false")),
                }
            }
        }
        Some(_) => d.err(line("vars"), "front-matter-type", "vars is a mapping of names to values"),
    }
    vars.extend(opts.cli_vars.clone());
    for (key, v) in map.iter_mut() {
        if key == "vars" {
            continue;
        }
        let mut errors = Vec::new();
        substitute(v, &vars, &mut errors);
        for e in errors {
            let code = if e.starts_with("no variable") { "unknown-variable" } else { "variable-syntax" };
            let at = (1..end).find(|&i| lines[i].contains("{{") && VAR_RE.captures_iter(lines[i]).any(|c| e.contains(&format!("{:?}", &c[1]))));
            d.err(at.map(|i| i + 1).unwrap_or_else(|| key_line(lines, end, key)), code, e);
        }
    }
    let line = |key: &str| key_line(lines, end, key);
    let mut out = Map::new();
    let text = |d: &mut Diags, m: &Map<String, Value>, key: &str, path: &str| -> Option<String> {
        match m.get(key) {
            None | Some(Value::Null) => None,
            Some(v) => match scalar(v) {
                Some(s) => Some(s),
                None => {
                    d.err(line(key), "front-matter-type", format!("{path} must be text"));
                    None
                }
            },
        }
    };
    let flag = |d: &mut Diags, m: &Map<String, Value>, key: &str| -> Option<bool> {
        match m.get(key) {
            None | Some(Value::Null) => None,
            Some(Value::Bool(b)) => Some(*b),
            Some(_) => {
                d.err(line(key), "front-matter-type", format!("{key} must be true or false"));
                None
            }
        }
    };
    if let Some(v) = map.get("quizmd") {
        if v.as_i64() != Some(2) {
            d.err(line("quizmd"), "version", format!("this is quizmd 2; the file asks for version {}", model::str(v)));
        }
    }
    if let Some(s) = text(d, map, "title", "title") {
        quiz.title = s.clone();
        out.insert("title".into(), Value::String(s));
    }
    if let Some(s) = text(d, map, "description", "description") {
        out.insert("instructions".into(), Value::String(s));
    }
    if let Some(s) = text(d, map, "seed", "seed") {
        quiz.seed = s;
    }
    for (key, option, invert) in [
        ("shuffle_answers", "shuffle answers", false),
        ("show_correct_answers", "show correct answers", false),
        ("one_question_at_a_time", "one question at a time", false),
        ("allow_backtracking", "can't go back", true),
    ] {
        if let Some(b) = flag(d, map, key) {
            quiz.options.insert(option.to_string(), b != invert);
        }
    }
    flag(d, map, "keep_html_comments");
    match map.get("default_points") {
        None | Some(Value::Null) => {}
        Some(v) => match v.as_f64().filter(|p| *p >= 0.0) {
            Some(p) => quiz.default_points = p,
            None => d.err(line("default_points"), "front-matter-type", "default_points must be a number, 0 or more"),
        },
    }
    match map.get("credit").map(model::str).as_deref() {
        None | Some("") => {}
        Some("percent") => quiz.credit_percent = Some(true),
        Some("points") => quiz.credit_percent = Some(false),
        Some(other) => d.err(line("credit"), "front-matter-type", format!("credit is percent or points, not {other}")),
    }
    match map.get("tags") {
        None | Some(Value::Null) => {}
        Some(Value::Array(a)) if a.iter().all(|t| scalar(t).is_some()) => quiz.tags = a.iter().map(model::str).collect(),
        Some(_) => d.err(line("tags"), "front-matter-type", "tags is a list, as in tags: [caches, week-3]"),
    }
    match map.get("canvas") {
        None | Some(Value::Null) => {}
        Some(Value::Object(c)) => {
            for (key, v) in c {
                if !CANVAS_KEYS.contains(&key.as_str()) {
                    let hint = nearest(key, CANVAS_KEYS.iter().copied()).map(|k| format!("; did you mean {k}?")).unwrap_or_default();
                    d.err(line(&format!("canvas.{key}")), "unknown-key", format!("unknown key canvas.{key}{hint}"));
                    continue;
                }
                let key_path = format!("canvas.{key}");
                let line = |_: &str| line(&key_path);
                match key.as_str() {
                    "published" => {
                        if !v.is_boolean() {
                            d.err(line(key), "front-matter-type", "canvas.published must be true or false");
                        }
                    }
                    "points_possible" => {
                        if !v.is_number() {
                            d.err(line(key), "front-matter-type", "canvas.points_possible must be a number");
                        }
                    }
                    "settings" => {
                        if !v.is_object() {
                            d.err(line(key), "front-matter-type", "canvas.settings is a mapping");
                        }
                    }
                    "due_at" | "unlock_at" | "lock_at" => {
                        let s = model::str(v);
                        if !s.is_empty() && !OFFSET_RE.is_match(s.trim()) {
                            d.err(
                                line(key),
                                "date-offset",
                                format!("canvas.{key}: write a date with its time and offset, as in 2026-12-10T23:59:00-07:00, not {s:?}"),
                            );
                        }
                    }
                    _ => {}
                }
                let name = if key == "settings" { "quiz_settings" } else { key.as_str() };
                out.insert(name.to_string(), v.clone());
            }
        }
        Some(_) => d.err(line("canvas"), "front-matter-type", "canvas is a mapping"),
    }
    quiz.front = Some(out);
}

/// The name `quizmd check` gives a question type.
pub fn type_name(k: QuestionType) -> &'static str {
    use QuestionType::*;
    match k {
        Choice => "multiple-choice",
        TrueFalse => "true-false",
        Multi => "multiple-answers",
        Short => "short-answer",
        Numeric => "numerical",
        Essay => "essay",
        Upload => "file-upload",
        Formula => "formula",
        Fill => "fill-in-blanks",
        Matching => "matching",
        Category => "categorization",
        Ordering => "ordering",
        Verbatim => "canvas-item",
        Stimulus => "text",
        Include => "include",
    }
}

/// The types a keyword applies to; empty for all.
fn applies(k: Kw) -> &'static [QuestionType] {
    use QuestionType::*;
    match k {
        Kw::Shuffle => &[Choice, Multi, Fill, Matching, Category],
        Kw::Scoring => &[Multi, Matching],
        Kw::MinWords | Kw::MaxWords | Kw::WordCount | Kw::SpellCheck | Kw::RichText => &[Essay],
        Kw::MaxFiles => &[Upload],
        Kw::GraderNotes => &[Essay, Upload],
        Kw::Distractor => &[Matching, Category],
        Kw::TopLabel | Kw::BottomLabel => &[Ordering],
        Kw::Var | Kw::Variants | Kw::Tolerance | Kw::Display => &[Formula],
        Kw::Credit => &[Choice],
        _ => &[],
    }
}

/// Keywords a question takes any number of.
fn repeats(k: Kw) -> bool {
    matches!(k, Kw::Answer | Kw::Var | Kw::Match | Kw::Distractor | Kw::Category | Kw::Item | Kw::Order | Kw::Credit | Kw::Feedback)
}

fn boolean(s: &str) -> Option<bool> {
    match s.to_lowercase().as_str() {
        "true" | "yes" => Some(true),
        "false" | "no" => Some(false),
        _ => None,
    }
}

impl Builder<'_> {
    fn q(&mut self) -> Option<&mut Question> {
        if self.open {
            self.quiz.questions.last_mut()
        } else {
            None
        }
    }

    fn start(&mut self, line: usize, text: String, kind: Option<QuestionType>) {
        self.finish();
        let q = Question { line, text, kind, points: self.quiz.default_points, pool: self.pool, ..Default::default() };
        self.quiz.questions.push(q);
        self.open = true;
    }

    fn set_type(&mut self, line: usize, t: QuestionType) -> bool {
        let have = self.q().and_then(|q| q.kind);
        match have {
            Some(have) if have != t => {
                self.d.err(line, "mixed-answers", format!("a question has one kind of answer; this one is {} and cannot also be {}", type_name(have), type_name(t)));
                false
            }
            _ => {
                if let Some(q) = self.q() {
                    q.kind = Some(t);
                }
                true
            }
        }
    }

    fn element(&mut self, e: &Element) {
        let line = e.line;
        let text = e.text.clone();
        // After a bad line, wait for the next line that starts afresh.
        match &e.tok {
            Tok::Bad => {
                self.poisoned = true;
                return;
            }
            Tok::Question | Tok::Heading | Tok::CanvasItem | Tok::Kw(Kw::Pool | Kw::EndPool | Kw::Text | Kw::Include | Kw::Description) => {
                if self.poisoned {
                    self.open = false;
                    self.used.clear();
                    self.letters.clear();
                }
                self.poisoned = false;
            }
            Tok::Comment => {}
            _ if self.poisoned => return,
            _ => {}
        }
        let was_after_choice = self.after_choice;
        self.after_choice = false;
        let pool_head = self.pool_head;
        let first = self.first;
        if !matches!(e.tok, Tok::Comment) {
            self.pool_head = false;
            self.first = false;
        }
        match &e.tok {
            Tok::Comment => {
                self.after_choice = was_after_choice;
                self.pool_head = pool_head;
            }
            Tok::Bad => {}
            Tok::Heading => {
                self.finish();
                if line != self.title_line {
                    self.d.warn(line, "heading-ignored", "headings are reserved for sections, which 2.0 does not have yet: this one is in no export (a Text: block is shown to students)");
                }
            }
            Tok::Question => {
                if text.is_empty() {
                    self.d.err(line, "empty-text", "a question needs its text after the number");
                }
                self.start(line, text, None);
                self.first = true;
            }
            Tok::CanvasItem => match serde_yaml_ng::from_str::<Item>(&text) {
                Ok(item) => {
                    self.start(line, String::new(), Some(QuestionType::Verbatim));
                    if let Some(q) = self.q() {
                        q.points = item.points_possible;
                        q.points_given = true;
                        q.item = Some(item);
                    }
                    self.finish();
                }
                Err(err) => self.d.err(line, "canvas-item", format!("canvas-item: {err}")),
            },
            Tok::Choice { .. } | Tok::Checkbox { .. } | Tok::Numeric => {
                if self.q().is_none_or(|q| matches!(q.kind, Some(QuestionType::Stimulus))) {
                    self.d.err(line, "answer-before-question", "an answer line must follow a question");
                    return;
                }
                match &e.tok {
                    Tok::Choice { correct, letter } => {
                        if self.set_type(line, QuestionType::Choice) {
                            self.letters.push(*letter);
                            self.push_choice(text, *correct);
                        }
                    }
                    Tok::Checkbox { correct } => {
                        if self.set_type(line, QuestionType::Multi) {
                            self.push_choice(text, *correct);
                        }
                    }
                    _ => {
                        if self.set_type(line, QuestionType::Numeric) {
                            let t = text.replace("+/-", "+-").replace('±', "+-");
                            match parse_numeric(&t) {
                                Ok(n) => self.q().expect("open").numeric.push(n),
                                Err(err) => self.d.err(line, "numeric-syntax", format!("{}; a numerical answer has no unit", err.message.replace('\n', "; "))),
                            }
                        }
                    }
                }
            }
            Tok::Kw(k) => {
                self.was_first = first;
                self.keyword(*k, line, text, was_after_choice, pool_head)
            }
        }
    }

    fn push_choice(&mut self, text: String, correct: bool) {
        let q = self.q().expect("open");
        q.choices.push(crate::parse::Answer { text, correct, feedback: String::new() });
        self.after_choice = true;
    }

    fn keyword(&mut self, k: Kw, line: usize, text: String, after_choice: bool, pool_head: bool) {
        let name = k.name();
        // Lines of the quiz itself.
        match k {
            Kw::Description => {
                if self.question_file {
                    self.d.err(line, "question-file", "a question file holds questions only; Description: belongs in a quiz");
                } else if !self.quiz.questions.is_empty() || self.pool.is_some() {
                    self.d.err(line, "description-position", "Description: comes before the first question");
                } else if self.description_line > 0 || self.quiz.front.as_ref().is_some_and(|f| f.contains_key("instructions")) {
                    self.d.err(line, "duplicate-keyword", "the quiz already has a description; keep the front matter's description or this line, not both");
                } else {
                    self.description_line = line;
                    self.quiz.description = text;
                }
                return;
            }
            Kw::Include => {
                if self.question_file {
                    self.d.err(line, "include-nested", "a question file cannot include another");
                    return;
                }
                if text.is_empty() {
                    self.d.err(line, "empty-value", "Include: needs the path of a question file");
                    return;
                }
                let (path, key) = text.split_once('#').unwrap_or((&text, ""));
                self.start(line, String::new(), Some(QuestionType::Include));
                let q = self.q().expect("started");
                q.path = path.trim().to_string();
                q.fragment = key.trim().to_string();
                self.finish();
                return;
            }
            Kw::Pool => {
                self.finish();
                if self.question_file {
                    self.d.err(line, "question-file", "a question file holds questions only; a pool belongs in a quiz");
                } else if self.pool.is_some() {
                    self.d.err(line, "pool-nested", "pools do not nest; close the pool above with End pool: first");
                } else {
                    let points_each = self.quiz.default_points;
                    self.quiz.pools.push(Pool { line, title: text, pick: 1, points_each });
                    self.pool = Some(self.quiz.pools.len() - 1);
                    self.pool_head = true;
                }
                return;
            }
            Kw::Pick | Kw::PointsEach => {
                let Some(p) = self.pool.filter(|_| pool_head) else {
                    self.d.err(line, "pool-header", format!("{name}: follows a Pool: line directly"));
                    return;
                };
                self.pool_head = true;
                if k == Kw::Pick {
                    match text.parse::<usize>().ok().filter(|n| *n >= 1) {
                        Some(n) => self.quiz.pools[p].pick = n,
                        None => self.d.err(line, "number", format!("Pick: takes a whole number, 1 or more, not {text:?}")),
                    }
                } else {
                    match points(&text) {
                        Some(n) => self.quiz.pools[p].points_each = n,
                        None => self.d.err(line, "points", format!("Points each: takes a number, 0 or more, not {text:?}")),
                    }
                }
                return;
            }
            Kw::EndPool => {
                self.finish();
                if self.pool.take().is_none() {
                    self.d.err(line, "pool-end", "End pool: with no pool open");
                }
                return;
            }
            Kw::Text => {
                if self.question_file {
                    self.d.err(line, "question-file", "a question file holds questions only; a text region belongs in a quiz");
                } else if self.pool.is_some() {
                    self.d.err(line, "pool-text", "a pool holds questions and includes only");
                } else {
                    self.start(line, text, Some(QuestionType::Stimulus));
                }
                return;
            }
            _ => {}
        }
        let Some(kind) = self.q().map(|q| q.kind) else {
            let msg = match k {
                Kw::Title | Kw::Points | Kw::Key | Kw::Tags | Kw::CanvasId | Kw::Shuffle | Kw::Scoring => {
                    format!("{name}: goes below the question line, not above it")
                }
                _ => format!("{name}: must follow a question"),
            };
            self.d.err(line, "keyword-before-question", msg);
            return;
        };
        if kind == Some(QuestionType::Stimulus) && !matches!(k, Kw::Title | Kw::Key | Kw::CanvasId) {
            self.d.err(line, "setting-not-applicable", format!("{name}: does not apply to a text region, which takes Title:, Key: and Canvas id:"));
            return;
        }
        if !repeats(k) && self.used.iter().any(|u| u.0 == k) {
            self.d.err(line, "duplicate-keyword", format!("the question already has a {name}: line"));
            return;
        }
        self.used.push((k, line));
        let value = |d: &mut Diags| -> bool {
            if text.is_empty() {
                d.err(line, "empty-value", format!("{name}: needs a value"));
            }
            !text.is_empty()
        };
        let flag = |d: &mut Diags| -> Option<bool> {
            let b = boolean(&text);
            if b.is_none() {
                d.err(line, "boolean", format!("{name}: takes true or false, not {text:?}"));
            }
            b
        };
        let count = |d: &mut Diags| -> Option<i64> {
            let n = text.parse::<i64>().ok().filter(|n| *n >= 0);
            if n.is_none() {
                d.err(line, "number", format!("{name}: takes a whole number, not {text:?}"));
            }
            n
        };
        macro_rules! q {
            () => {
                self.quiz.questions.last_mut().expect("open")
            };
        }
        macro_rules! settings {
            () => {
                q!().settings.get_or_insert_with(Settings::default)
            };
        }
        match k {
            Kw::Title => {
                if value(self.d) {
                    q!().title = text;
                }
            }
            Kw::Points => match points(&text) {
                Some(p) => {
                    q!().points = p;
                    q!().points_given = true;
                    if self.pool.is_some() {
                        self.d.err(line, "pool-points", "a pool's members are all worth its Points each:; remove this Points: line");
                    }
                }
                None => self.d.err(line, "points", format!("Points: takes a number, 0 or more, not {text:?}")),
            },
            Kw::Key => {
                if KEY_RE.is_match(&text) {
                    q!().key = text;
                } else {
                    self.d.err(line, "key-syntax", format!("a key is lower-case letters, digits and hyphens, as in cache-amat, not {text:?}"));
                }
            }
            Kw::Tags => q!().tags = text.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
            Kw::CanvasId => {
                if value(self.d) {
                    q!().id = text;
                }
            }
            Kw::Shuffle => {
                if let Some(b) = flag(self.d) {
                    settings!().shuffle = Some(b);
                }
            }
            Kw::Scoring => match text.as_str() {
                "partial" | "all-or-nothing" => settings!().scoring = text,
                _ => self.d.err(line, "scoring", format!("Scoring: is partial or all-or-nothing, not {text:?}")),
            },
            Kw::MinWords => {
                if let Some(n) = count(self.d) {
                    settings!().min_words = n;
                }
            }
            Kw::MaxWords => {
                if let Some(n) = count(self.d) {
                    settings!().max_words = n;
                }
            }
            Kw::MaxFiles => {
                if let Some(n) = count(self.d) {
                    settings!().max_files = n;
                }
            }
            Kw::WordCount => {
                if let Some(b) = flag(self.d) {
                    settings!().word_count = b;
                }
            }
            Kw::SpellCheck => {
                if let Some(b) = flag(self.d) {
                    settings!().spell_check = b;
                }
            }
            Kw::RichText => {
                if let Some(b) = flag(self.d) {
                    settings!().rich_text = Some(b);
                }
            }
            Kw::TrueOrFalse => {
                if self.set_type(line, QuestionType::TrueFalse) {
                    q!().true_false = flag(self.d);
                }
            }
            Kw::Answer => {
                if self.set_type(line, QuestionType::Short) && value(self.d) {
                    q!().answers.push(text);
                }
            }
            Kw::Essay => {
                self.set_type(line, QuestionType::Essay);
            }
            Kw::Upload => {
                if self.set_type(line, QuestionType::Upload) {
                    let types: Vec<String> = text.split([',', ' ']).map(|t| t.trim().trim_start_matches('.').to_lowercase()).filter(|t| !t.is_empty()).collect();
                    q!().types = types.join(",");
                }
            }
            Kw::Formula => {
                if self.set_type(line, QuestionType::Formula) {
                    // The parser recurses on every bracket and operator.
                    let nested = text.chars().filter(|c| "(-^".contains(*c)).count();
                    match if text.len() > 1000 || nested > 200 { Err("the formula is too long or too deeply nested".to_string()) } else { parse_expr(&text) } {
                        Ok(_) => formula(q!()).expr = text,
                        Err(err) => self.d.err(line, "formula-syntax", format!("Formula: {err}")),
                    }
                }
            }
            Kw::Var => match parse_var(&text) {
                Ok(v) => formula(q!()).vars.push(v),
                Err(msg) => self.d.err(line, "var-syntax", msg),
            },
            Kw::Variants => match text.parse::<usize>().ok().filter(|n| (1..=200).contains(n)) {
                Some(n) => formula(q!()).count = n,
                None => self.d.err(line, "number", format!("Variants: takes a whole number from 1 to 200, not {text:?}")),
            },
            Kw::Tolerance => {
                let (m, kind) = match text.strip_suffix('%') {
                    Some(m) => (m.trim(), "percent"),
                    None => (text.as_str(), "absolute"),
                };
                match crate::parse::number(m) {
                    Ok(n) if parse_float(&n).is_some_and(|x| x >= 0.0) => {
                        let f = formula(q!());
                        if parse_float(&n) != Some(0.0) {
                            f.margin = n;
                            f.margin_type = kind.to_string();
                        }
                    }
                    _ => self.d.err(line, "tolerance-syntax", format!("Tolerance: is a margin such as 0.01 or 1%, not {text:?}")),
                }
            }
            Kw::Display => match text.as_str() {
                "scientific" => formula(q!()).scientific = true,
                "decimal" => {}
                _ => self.d.err(line, "display", format!("Display: is decimal or scientific, not {text:?}")),
            },
            Kw::Match => {
                if self.set_type(line, QuestionType::Matching) {
                    let pair = ARROW_RE.find(&text).map(|m| (text[..m.start()].trim(), text[m.end()..].trim())).filter(|(p, a)| !p.is_empty() && !a.is_empty());
                    match pair {
                        Some((prompt, answer)) => {
                            let unescape = |s: &str| s.replace(r"\->", "->");
                            q!().matches.push(Match { prompt: unescape(prompt), answer: unescape(answer) });
                        }
                        None => self.d.err(line, "match-arrow", "a pair is written Match: prompt -> answer, with a space on each side of the arrow"),
                    }
                }
            }
            Kw::Distractor => {
                if value(self.d) {
                    q!().distractors.push(text);
                }
            }
            Kw::Category => {
                if self.set_type(line, QuestionType::Category) && value(self.d) {
                    q!().categories.push(Group { name: text, items: Vec::new() });
                }
            }
            Kw::Item => {
                if self.set_type(line, QuestionType::Category) && value(self.d) {
                    match q!().categories.last_mut() {
                        Some(g) => g.items.push(text),
                        None => self.d.err(line, "item-outside-category", "an Item: line belongs to the Category: line above it; this one has none"),
                    }
                }
            }
            Kw::Order => {
                if self.set_type(line, QuestionType::Ordering) && value(self.d) {
                    q!().order.push(text);
                }
            }
            Kw::TopLabel => q!().labels[0] = text,
            Kw::BottomLabel => q!().labels[1] = text,
            Kw::Credit => {
                let Some(choice) = q!().choices.len().checked_sub(1).filter(|_| after_choice) else {
                    self.d.err(line, "credit-position", "a Credit: line directly follows the choice it is for");
                    return;
                };
                self.after_choice = true;
                match CREDIT_RE.captures(&text).and_then(|c| parse_float(&c[1]).map(|v| (v, &c[2] == "%"))) {
                    Some((v, _)) if v < 0.0 => self.d.err(line, "credit-range", "credit cannot be negative"),
                    Some((v, true)) if v > 100.0 => self.d.err(line, "credit-range", "credit is at most 100%"),
                    Some((value, percent)) => q!().credits.push(Credit { line, choice, value, percent }),
                    None => self.d.err(line, "credit-syntax", format!("credit is written with its unit, as in Credit: 50% or Credit: 1 point, not {text:?}")),
                }
            }
            Kw::Feedback => {
                if after_choice {
                    self.after_choice = true;
                    let i = q!().choices.len() - 1;
                    if self.choice_feedback.contains(&i) {
                        self.d.err(line, "duplicate-keyword", "this choice already has feedback; General feedback: is the question's");
                    } else {
                        self.choice_feedback.push(i);
                        q!().choices[i].feedback = text;
                    }
                } else {
                    if !self.was_first {
                        self.loose_feedback = Some(line);
                    }
                    self.general_feedback(line, text);
                }
            }
            Kw::GeneralFeedback => self.general_feedback(line, text),
            Kw::IfCorrect => q!().correct = text,
            Kw::IfIncorrect => q!().incorrect = text,
            Kw::GraderNotes => q!().grader_notes = text,
            Kw::Solution => q!().solution = text,
            _ => {}
        }
    }

    fn general_feedback(&mut self, line: usize, text: String) {
        let q = self.quiz.questions.last_mut().expect("open");
        if q.feedback.is_empty() {
            q.feedback = text;
        } else {
            self.d.err(line, "duplicate-keyword", "the question already has general feedback");
        }
    }

    /// Checks and closes the open question.
    fn finish(&mut self) {
        let used = std::mem::take(&mut self.used);
        let letters = std::mem::take(&mut self.letters);
        self.choice_feedback.clear();
        self.after_choice = false;
        let loose_feedback = self.loose_feedback.take();
        if !self.open || self.poisoned {
            self.open = false;
            return;
        }
        self.open = false;
        let d = &mut *self.d;
        let q = self.quiz.questions.last_mut().expect("open");
        let line = q.line;
        if matches!(q.kind, Some(QuestionType::Stimulus | QuestionType::Verbatim | QuestionType::Include)) {
            return;
        }
        // Feedback: belongs to the choice above it, or to the question when
        // it comes first. Anywhere else among choices, which is it?
        if let Some(at) = loose_feedback.filter(|_| !q.choices.is_empty()) {
            d.err(at, "feedback-position", "Feedback: here follows neither a choice nor the question line; write General feedback: for the question's, or move it under its choice");
        }
        let mut blanks_ok = true;
        let blanks = find_blanks(&q.text);
        for b in &blanks {
            if b.glued {
                d.err(line, "blank-in-word", format!(r"[[{0}]] directly follows a letter or digit, as an index does; write \[[{0}]] for the brackets themselves, or put a space before a blank", b.text));
                blanks_ok = false;
            } else if let Err((code, msg)) = parse_blank2(&b.text) {
                d.err(line, code, msg);
                blanks_ok = false;
            }
        }
        // A blank that is an index by mistake does not also make the
        // question a fill-in-blanks one.
        if blanks.iter().any(|b| !b.glued) {
            match q.kind {
                Some(k) => d.err(line, "mixed-answers", format!("a question with [[blanks]] takes no other answer lines; this one is also {}", type_name(k))),
                None => q.kind = Some(QuestionType::Fill),
            }
        }
        let Some(kind) = q.kind else {
            if blanks_ok {
                d.err(line, "no-response", "this question has no answer: add choices, an answer line (Answer:, =, Essay:, Upload:, ...) or [[blanks]]");
            }
            return;
        };
        for (k, at) in &used {
            let types = applies(*k);
            if !types.is_empty() && !types.contains(&kind) {
                let list: Vec<&str> = types.iter().map(|t| type_name(*t)).collect();
                d.err(*at, "setting-not-applicable", format!("{}: applies to {} questions, and this one is {}", k.name(), list.join(", "), type_name(kind)));
            }
        }
        let correct = q.choices.iter().filter(|c| c.correct).count();
        if q.choices.len() > MAX_CHOICES {
            d.err(line, "choice-count", format!("a question has at most {MAX_CHOICES} choices, and this one has {}", q.choices.len()));
        }
        use QuestionType::*;
        match kind {
            Choice => {
                if q.choices.len() < 2 {
                    d.err(line, "choice-count", "a multiple choice question needs two or more choices");
                } else if correct == 0 && q.choices.iter().any(|c| c.text.ends_with('*')) {
                    d.err(line, "correct-mark-position", "the * that marks the correct choice goes before its letter, as in *a)");
                } else if correct != 1 {
                    d.err(line, "correct-count", format!("a multiple choice question has exactly one choice marked *; this one has {correct} (use [x] and [ ] for several)"));
                }
                let in_order = letters.iter().enumerate().all(|(i, l)| l.to_ascii_lowercase() as u32 == 'a' as u32 + i as u32);
                if !in_order {
                    d.warn(line, "choice-letters", "the choices are not lettered a, b, c in order; quizmd fmt letters them again");
                }
                if q.choices.iter().any(|c| c.text.is_empty()) {
                    d.err(line, "empty-text", "a choice needs its text");
                }
            }
            Multi => {
                if q.choices.len() < 2 {
                    d.err(line, "choice-count", "a multiple answers question needs two or more checkboxes");
                } else if correct == 0 {
                    d.err(line, "correct-count", "a multiple answers question needs at least one [x]");
                }
            }
            Short => {
                if !q.answers.is_empty() && q.answers.iter().all(|a| crate::parse::number(a).is_ok()) {
                    d.warn(line, "numeric-looking-answer", format!("every answer is a number, which Answer: compares as text; did you mean = {}?", q.answers[0]));
                }
            }
            Category => {
                if let Some(g) = q.categories.iter().find(|g| g.items.is_empty()) {
                    d.err(line, "empty-category", format!("category {:?} has no Item: lines", g.name));
                }
            }
            Ordering => {
                if q.order.len() < 2 {
                    d.err(line, "order-count", "an ordering question needs two or more Order: lines");
                }
            }
            Formula => check_formula(q, d),
            Essay => {
                let s = q.settings.clone().unwrap_or_default();
                if s.max_words != 0 && s.max_words < s.min_words {
                    d.err(line, "word-limit", format!("the word limit, {} to {} words, is not a range", s.min_words, s.max_words));
                }
            }
            _ => {}
        }
        if kind == Matching || kind == Category {
            let answers: Vec<&String> = q.matches.iter().map(|m| &m.answer).collect();
            if let Some(dup) = q.distractors.iter().find(|x| answers.contains(x)) {
                d.err(line, "distractor-is-answer", format!("distractor {dup:?} is also an answer"));
            }
        }
    }
}

fn formula(q: &mut Question) -> &mut FormulaAnswer {
    q.formula.get_or_insert_with(|| FormulaAnswer { count: 10, ..Default::default() })
}

/// The most points one question or pool member is worth.
const MAX_POINTS: f64 = 1e6;

/// The most choices a question has: one for each letter.
const MAX_CHOICES: usize = 26;

fn points(text: &str) -> Option<f64> {
    let c = POINTS_RE.captures(text.trim())?;
    crate::parse::number(&c[1]).ok().and_then(|n| parse_float(&n)).filter(|p| p.is_finite() && *p >= 0.0 && *p <= MAX_POINTS)
}

const RESERVED: &[&str] = &["pi", "e", "sqrt", "abs", "ln", "log", "exp", "sin", "cos", "tan", "asin", "acos", "atan", "floor", "ceil", "round", "min", "max", "pow"];

fn parse_var(text: &str) -> Result<Var, String> {
    let m = VAR_LINE_RE.captures(text).ok_or_else(|| format!("a variable is written Var: x from 1 to 10, or Var: x from 0 to 1, 2 decimals; not {text:?}"))?;
    let name = m[1].to_string();
    if RESERVED.contains(&name.as_str()) {
        return Err(format!("{name} is a constant or function of formulas; give the variable another name"));
    }
    let bound = |s: &str| crate::parse::number(s).ok().and_then(|n| parse_float(&n)).ok_or_else(|| format!("{s:?} is not a number"));
    let (min, max) = (bound(&m[2])?, bound(&m[3])?);
    if min > max {
        return Err(format!("{name} runs from {} to {}: the minimum is above the maximum", &m[2], &m[3]));
    }
    let precision = m.get(4).and_then(|p| p.as_str().parse().ok()).unwrap_or(0);
    Ok(Var { name, min, max, precision })
}

fn check_formula(q: &mut Question, d: &mut Diags) {
    let line = q.line;
    let Some(f) = q.formula.as_ref().filter(|f| !f.expr.is_empty()) else { return };
    let Ok(expr) = parse_expr(&f.expr) else { return };
    let used = expr.vars();
    for name in &used {
        if !f.vars.iter().any(|v| &v.name == name) {
            d.err(line, "formula-undeclared", format!("the formula uses {name}, which has no Var: line"));
        }
    }
    let mut seen: HashMap<&str, ()> = HashMap::new();
    for v in &f.vars {
        if seen.insert(&v.name, ()).is_some() {
            d.err(line, "var-syntax", format!("{} has two Var: lines", v.name));
        }
        if !used.contains(&v.name) {
            d.err(line, "formula-unused", format!("Var: {} is not used by the formula", v.name));
        } else if !q.text.contains(&format!("`{}`", v.name)) {
            d.warn(line, "formula-variable-unused-in-text", format!("the question text never shows {0}; write it as `{0}` where its value belongs", v.name));
        }
    }
}
