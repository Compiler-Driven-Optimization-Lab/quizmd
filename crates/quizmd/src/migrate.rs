//! `quizmd migrate`: rewriting a 1.x file in the 2.0 syntax, line by
//! line, so that comments, blank lines and the layout of text survive.
//! Section 17 of the specification lists what changes.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use regex::Regex;
use serde_yaml_ng::{Mapping, Value};

use crate::error::{Error, Result};
use crate::gofmt::float;
use crate::inline::find_blanks;
use crate::parse::{gather, gather_title, indented, is_fence, parse, parse_questions, width, Mode, Question, QuestionType, Settings, PATTERNS};

static OLD_VAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{-?\s*\.Vars\.([A-Za-z_][A-Za-z0-9_]*)\s*-?\}\}").unwrap());
static VAR_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([A-Za-z_]\w*)\s*\[\s*([^,\]]+?)\s*,\s*([^\]]+?)\s*\]\s*(\d+)?$").unwrap());

const CANVAS_KEYS: &[&str] = &["published", "points_possible", "grading_type", "group", "outcomes", "due_at", "unlock_at", "lock_at"];

fn new_vars(v: &mut Value) {
    match v {
        Value::String(s) => *s = OLD_VAR_RE.replace_all(s, "{{ $1 }}").into_owned(),
        Value::Sequence(a) => a.iter_mut().for_each(new_vars),
        Value::Mapping(m) => m.iter_mut().for_each(|(_, v)| new_vars(v)),
        _ => {}
    }
}

/// The 2.0 front matter for a 1.x quiz: its own front matter with the
/// Canvas keys under `canvas:`, and the quiz's title and option lines.
fn front_matter(old: Option<Mapping>, title: &str, options: &BTreeMap<String, bool>, keep_comments: bool) -> Result<String> {
    let old = old.unwrap_or_default();
    let mut out = Mapping::new();
    let mut canvas = Mapping::new();
    let key = |k: &str| Value::String(k.to_string());
    match old.get("title") {
        Some(t) => {
            out.insert(key("title"), t.clone());
        }
        None if !title.is_empty() => {
            out.insert(key("title"), Value::String(title.to_string()));
        }
        None => {}
    }
    for (k, v) in &old {
        let name = k.as_str().unwrap_or("");
        match name {
            "title" => {}
            "instructions" => {
                out.insert(key("description"), v.clone());
            }
            "quiz_settings" => {
                canvas.insert(key("settings"), v.clone());
            }
            _ if CANVAS_KEYS.contains(&name) => {
                canvas.insert(k.clone(), v.clone());
            }
            _ => {
                out.insert(k.clone(), v.clone());
            }
        }
    }
    for (option, name, invert) in [
        ("shuffle answers", "shuffle_answers", false),
        ("show correct answers", "show_correct_answers", false),
        ("one question at a time", "one_question_at_a_time", false),
        ("can't go back", "allow_backtracking", true),
    ] {
        if let Some(v) = options.get(option) {
            out.insert(key(name), Value::Bool(*v != invert));
        }
    }
    if keep_comments {
        // 1.x sent HTML comments in text to students; 2.0 removes them.
        out.insert(key("keep_html_comments"), Value::Bool(true));
    }
    if !canvas.is_empty() {
        out.insert(key("canvas"), Value::Mapping(canvas));
    }
    if out.is_empty() {
        return Ok(String::new());
    }
    let mut value = Value::Mapping(out);
    new_vars(&mut value);
    let yaml = serde_yaml_ng::to_string(&value).map_err(|e| Error::new(e.to_string()))?;
    Ok(format!("---\n{yaml}---\n"))
}

/// A 1.x blank in the 2.0 syntax.
fn new_blank(text: &str) -> String {
    let t = text.trim();
    if let Some((prefix, rest)) = t.split_once(':') {
        let p = prefix.trim();
        if matches!(p, "contains" | "regex" | "select") {
            return format!("{p}: {}", rest.trim());
        }
        if let Some(d) = p.strip_prefix('~') {
            return format!("close {}: {}", d.trim(), rest.trim());
        }
    }
    // Anything else was one answer, as written. In 2.0 a bar separates
    // alternatives and a mode word starts the blank, so say so.
    if t.contains('|') || crate::inline::parse_blank2(t).map(|b| b.accepted != vec![t.to_string()]).unwrap_or(true) {
        return format!("exact: {t}");
    }
    t.to_string()
}

fn new_blanks(lines: &mut [String], text: &str) {
    for b in find_blanks(text) {
        let (old, new) = (format!("[[{}]]", b.text), format!("[[{}]]", new_blank(&b.text)));
        if old != new {
            if let Some(l) = lines.iter_mut().find(|l| l.contains(&old)) {
                *l = l.replacen(&old, &new, 1);
            }
        }
    }
}

fn comment(text: &str) -> String {
    format!("<!-- {} -->", text.trim().replace("-->", "--&gt;"))
}

struct Migrator<'a> {
    lines: Vec<&'a str>,
    out: Vec<String>,
    by_line: HashMap<usize, &'a Question>,
    /// The question being rewritten.
    current: Option<&'a Question>,
    /// Lines that 1.x writes above a question and 2.0 below it.
    pending: Vec<String>,
    /// `answer_points`, by the index of the choice.
    credits: BTreeMap<usize, f64>,
    choices: usize,
    after_choice: bool,
    text_title: Option<String>,
    true_false_written: bool,
    front_has_description: bool,
}

/// Rewrites a 1.x quiz, or question file, in the 2.0 syntax.
pub fn migrate(src: &str, question_file: bool) -> Result<String> {
    // A file that is 2.0 already is returned as it is: read as 1.x, its
    // lines below a question would be taken for the next question's.
    if crate::v2::is_v2(src, question_file) {
        return Ok(src.to_string());
    }
    let text = src.strip_prefix('\u{feff}').unwrap_or(src).replace("\r\n", "\n");
    let quiz = if question_file { parse_questions(&text)? } else { parse(&text)? };
    let lines: Vec<&str> = text.split('\n').collect();
    let mut first = 0;
    let mut front = None;
    if !question_file && lines.first().is_some_and(|l| is_fence(l)) {
        let end = (1..lines.len()).find(|&i| is_fence(lines[i])).ok_or_else(|| Error::new("unterminated front matter"))?;
        let value: Value = serde_yaml_ng::from_str(&lines[1..end].join("\n")).map_err(|e| Error::new(format!("front matter: {e}")))?;
        front = value.as_mapping().cloned();
        first = end + 1;
    }
    let commented = |q: &Question| {
        let choices = q.choices.iter().flat_map(|c| [&c.text, &c.feedback]);
        [&q.text, &q.feedback, &q.correct, &q.incorrect, &q.solution].into_iter().chain(choices).chain(&q.order).any(|t| t.contains("<!--"))
    };
    let keep_comments = quiz.questions.iter().any(commented) || quiz.description.contains("<!--");
    let front_has_description = front.as_ref().is_some_and(|f| f.contains_key("instructions"));
    let head = if question_file { String::new() } else { front_matter(front, &quiz.title, &quiz.options, keep_comments)? };
    let mut m = Migrator {
        lines,
        out: Vec::new(),
        by_line: quiz.questions.iter().map(|q| (q.line, q)).collect(),
        current: None,
        pending: Vec::new(),
        credits: BTreeMap::new(),
        choices: 0,
        after_choice: false,
        text_title: None,
        true_false_written: false,
        front_has_description,
    };
    m.run(first)?;
    while m.out.last().is_some_and(|l| l.trim().is_empty()) {
        m.out.pop();
    }
    let body = m.out.join("\n");
    let body = body.trim_start_matches('\n');
    Ok(if head.is_empty() { format!("{body}\n") } else { format!("{head}\n{body}\n") })
}

impl<'a> Migrator<'a> {
    fn kind(&self) -> Option<QuestionType> {
        self.current.and_then(|q| q.kind)
    }

    /// Writes a block under a new marker, its text where it was.
    fn block(&mut self, marker: &str, i: usize, end: usize, next: usize) -> usize {
        let line = self.lines[i];
        let column = width(&line[..end]);
        let rest = line[end..].trim_end();
        let at = self.out.len();
        if rest.is_empty() {
            self.out.push(marker.to_string());
        } else {
            let pad = column.max(marker.len() + 1);
            self.out.push(format!("{marker:<pad$}{rest}"));
        }
        let last = (i + 1..next).rev().find(|&j| !self.lines[j].trim().is_empty()).map(|j| j + 1).unwrap_or(i + 1);
        self.out.extend(self.lines[i + 1..last].iter().map(|l| l.to_string()));
        // Blank lines after the block stay where they were, after
        // whatever is written below it.
        last - (i + 1) + at + 1
    }

    fn start(&mut self, line: usize) {
        self.current = self.by_line.get(&line).copied();
        self.choices = 0;
        self.after_choice = false;
        self.true_false_written = false;
    }

    fn flush_pending(&mut self) {
        let pending = std::mem::take(&mut self.pending);
        self.out.extend(pending);
    }

    fn flush_text_title(&mut self) {
        if let Some(title) = self.text_title.take() {
            self.out.push("Text:".to_string());
            self.out.push(format!("Title: {title}"));
            self.flush_pending();
        }
    }

    fn settings(&mut self, set: &Settings) {
        let mut add = |line: String| self.pending.push(line);
        if !set.scoring.is_empty() {
            add(format!("Scoring: {}", set.scoring));
        }
        if let Some(b) = set.shuffle {
            add(format!("Shuffle: {b}"));
        }
        if set.min_words != 0 {
            add(format!("Min words: {}", set.min_words));
        }
        if set.max_words != 0 {
            add(format!("Max words: {}", set.max_words));
        }
        if set.word_count {
            add("Word count: true".into());
        }
        if set.spell_check {
            add("Spell check: true".into());
        }
        if let Some(b) = set.rich_text {
            add(format!("Rich text: {b}"));
        }
        if set.max_files != 0 {
            add(format!("Max files: {}", set.max_files));
        }
        for (letter, points) in &set.answer_points {
            self.credits.insert((letter.as_bytes()[0] - b'a') as usize, *points);
        }
    }

    fn run(&mut self, first: usize) -> Result<()> {
        let mut i = first;
        while i < self.lines.len() {
            let line = self.lines[i];
            let num = i + 1;
            if line.trim().is_empty() {
                self.out.push(String::new());
                i += 1;
                continue;
            }
            if let Some(text) = line.strip_prefix('%') {
                self.out.push(comment(text));
                i += 1;
                continue;
            }
            if line.starts_with("<!--") {
                let (mut j, mut from) = (i, 4);
                while !self.lines[j][from..].contains("-->") {
                    j += 1;
                    from = 0;
                }
                self.out.extend(self.lines[i..=j].iter().map(|l| l.to_string()));
                i = j + 1;
                continue;
            }
            if line.trim_end() == "COMMENT" {
                let j = (i + 1..self.lines.len()).find(|&j| self.lines[j].trim() == "END_COMMENT").expect("the parser found it");
                self.out.push("<!--".to_string());
                self.out.extend(self.lines[i + 1..j].iter().map(|l| l.replace("-->", "--&gt;")));
                self.out.push("-->".to_string());
                i = j + 1;
                continue;
            }
            if is_fence(line) {
                let j = (i + 1..self.lines.len()).find(|&j| is_fence(self.lines[j])).expect("the parser found it");
                let value: Value = serde_yaml_ng::from_str(&self.lines[i + 1..j].join("\n")).map_err(|e| Error::at(num, e.to_string()))?;
                if !value.is_null() {
                    let set: Settings = serde_yaml_ng::from_value(value).map_err(|e| Error::at(num, e.to_string()))?;
                    self.settings(&set);
                }
                i = j + 1;
                continue;
            }
            if line.starts_with("```") {
                let delim = &line[..line.len() - line.trim_start_matches('`').len()];
                let j = (i + 1..self.lines.len()).find(|&j| self.lines[j].trim_end() == delim).expect("the parser found it");
                self.flush_text_title();
                self.start(num);
                // 1.x ignored what stood above an item block.
                for p in std::mem::take(&mut self.pending) {
                    self.out.push(comment(&p));
                }
                self.out.push(format!("{delim}canvas-item"));
                self.out.extend(self.lines[i + 1..=j].iter().map(|l| l.to_string()));
                i = j + 1;
                continue;
            }
            let (pt, end) = PATTERNS.iter().find_map(|pt| pt.re.find(line).map(|m| (pt, m.end()))).expect("the parser read this line");
            let rest = line[end..].trim().to_string();
            let next = match pt.mode {
                Mode::MultiPara => gather(&self.lines, i, width(&line[..end])).1,
                Mode::Paragraph => gather_title(&self.lines, i, &rest).1,
                _ => i + 1,
            };
            let was_after_choice = self.after_choice;
            self.after_choice = false;
            if pt.name != "text" {
                self.flush_text_title();
            }
            let mut tail = None;
            match pt.name {
                "question" => {
                    self.start(num);
                    let at = self.out.len();
                    let stop = self.block(line[..end].trim_end(), i, end, next);
                    if let Some(q) = self.current {
                        new_blanks(&mut self.out[at..], &q.text);
                    }
                    tail = Some(stop);
                }
                "mctf_correct" | "mctf_incorrect" | "multans_correct" | "multans_incorrect" => {
                    let index = self.choices;
                    self.choices += 1;
                    if self.kind() == Some(QuestionType::TrueFalse) {
                        if !self.true_false_written {
                            let answer = self.current.and_then(|q| q.true_false).unwrap_or(false);
                            self.out.push(format!("True or false: {answer}"));
                            self.true_false_written = true;
                        }
                    } else {
                        let marker = match pt.name {
                            "multans_correct" => "[x]",
                            "multans_incorrect" => "[ ]",
                            _ => line[..end].trim_end(),
                        };
                        let stop = self.block(marker, i, end, next);
                        if let Some(points) = self.credits.remove(&index) {
                            let unit = if points == 1.0 { "point" } else { "points" };
                            self.out.insert(stop, format!("Credit: {} {unit}", float(points)));
                        }
                        self.after_choice = true;
                    }
                }
                "shortans" => self.out.push(format!("Answer: {rest}")),
                "feedback" => {
                    if self.kind() == Some(QuestionType::TrueFalse) && self.choices > 0 {
                        // A true/false question shows no feedback for a choice.
                        let (text, _) = gather(&self.lines, i, width(&line[..end]));
                        self.out.push(comment(&format!("feedback for a choice, which true/false questions do not show: {}", text.replace('\n', " "))));
                    } else {
                        let marker = if was_after_choice { "Feedback:" } else { "General feedback:" };
                        self.block(marker, i, end, next);
                    }
                }
                "correct_feedback" => {
                    self.block("If correct:", i, end, next);
                }
                "incorrect_feedback" => {
                    self.block("If incorrect:", i, end, next);
                }
                "solution" => {
                    let marker = if self.kind() == Some(QuestionType::Essay) { "Grader notes:" } else { "Solution:" };
                    self.block(marker, i, end, next);
                }
                "essay" => self.out.push("Essay:".to_string()),
                "upload" => self.out.push("Upload:".to_string()),
                "upload_types" => {
                    let types: Vec<&str> = rest.split([',', ' ']).filter(|t| !t.is_empty()).collect();
                    self.out.push(format!("Upload: {}", types.join(", ")));
                }
                "question_title" => {
                    let (title, _) = gather_title(&self.lines, i, &rest);
                    self.pending.push(format!("Title: {title}"));
                }
                "question_points" => self.pending.push(format!("Points: {rest}")),
                "item_id" => self.pending.push(format!("Canvas id: {rest}")),
                "text_title" => {
                    self.start(num);
                    let (title, _) = gather_title(&self.lines, i, &rest);
                    self.text_title = Some(title);
                }
                "text" => {
                    let title = self.text_title.take();
                    if title.is_none() {
                        self.start(num);
                    }
                    let stop = self.block("Text:", i, end, next);
                    let mut below: Vec<String> = title.map(|t| format!("Title: {t}")).into_iter().collect();
                    below.append(&mut self.pending);
                    for (k, l) in below.into_iter().enumerate() {
                        self.out.insert(stop + k, l);
                    }
                }
                "quiz_title" | "shuffle answers" | "show correct answers" | "one question at a time" | "can't go back" => {
                    // These are in the front matter now.
                    if self.out.last().is_some_and(|l| l.is_empty()) {
                        self.out.pop();
                    }
                }
                "quiz_description" => {
                    if self.front_has_description {
                        let (text, _) = gather(&self.lines, i, width(&line[..end]));
                        self.out.push(comment(&format!("a second description, which 1.x ignored: {}", text.replace('\n', " "))));
                    } else {
                        self.block("Description:", i, end, next);
                    }
                }
                "var" => match VAR_LINE_RE.captures(&rest) {
                    Some(c) => {
                        let decimals = match c.get(4).map(|d| d.as_str()) {
                            None | Some("0") => String::new(),
                            Some("1") => ", 1 decimal".to_string(),
                            Some(d) => format!(", {d} decimals"),
                        };
                        self.out.push(format!("Var: {} from {} to {}{decimals}", &c[1], &c[2], &c[3]));
                    }
                    None => self.out.push(line.to_string()),
                },
                "answers" => {
                    let mut fields: Vec<&str> = rest.split_whitespace().collect();
                    let scientific = fields.last() == Some(&"sci");
                    if scientific {
                        fields.pop();
                    }
                    self.out.push(format!("Variants: {}", fields[0]));
                    if fields.len() == 3 {
                        self.out.push(format!("Tolerance: {}", fields[2]));
                    }
                    if scientific {
                        self.out.push("Display: scientific".to_string());
                    }
                }
                "match" => {
                    let (prompt, answer) = rest.split_once("->").expect("the parser split it");
                    self.out.push(format!("Match: {} -> {}", prompt.trim(), answer.trim()));
                }
                "category" => {
                    self.out.push(format!("Category: {rest}"));
                    let (items, after) = indented(&self.lines, i + 1);
                    self.out.extend(items.iter().map(|it| format!("Item: {it}")));
                    i = after;
                    continue;
                }
                "order" => {
                    self.block("Order:", i, end, next);
                }
                "include" => {
                    self.start(num);
                    self.out.push(format!("Include: /{}", rest.trim_start_matches('/')));
                }
                // Formula:, Distractor:, the labels and = read the same.
                _ => {
                    self.block(line[..end].trim_end(), i, end, next);
                }
            }
            if let Some(stop) = tail {
                for (k, l) in std::mem::take(&mut self.pending).into_iter().enumerate() {
                    self.out.insert(stop + k, l);
                }
            }
            // The blank lines a block ended with.
            let blanks = (i + 1..next).rev().take_while(|&j| self.lines[j].trim().is_empty()).count();
            self.out.extend(std::iter::repeat_n(String::new(), blanks));
            i = next;
        }
        self.flush_text_title();
        Ok(())
    }
}
