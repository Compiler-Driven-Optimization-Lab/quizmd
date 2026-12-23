//! The line grammar of text quizzes: text2qti's, with the extensions listed
//! in the crate documentation.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;

use crate::error::{Error, Result};
use crate::formula::{parse_expr, FormulaAnswer, Var};
use crate::gofmt::{parse_bool, parse_float};
use crate::inline::find_blanks;
use crate::model::Item;

/// A parsed text quiz, before it is compiled.
#[derive(Debug, Clone, Default)]
pub struct Quiz {
    /// YAML front matter; `None` without.
    pub front: Option<serde_json::Map<String, serde_json::Value>>,
    /// `Quiz title:`
    pub title: String,
    /// `Quiz description:`, Markdown.
    pub description: String,
    /// Quiz options (`Shuffle answers:` and the like), by lowercase name.
    pub options: BTreeMap<String, bool>,
    pub questions: Vec<Question>,
    /// Whether the quiz was written in the 2.0 syntax.
    pub syntax2: bool,
    /// The quiz's pools; a question names its pool by index.
    pub pools: Vec<Pool>,
    /// The quiz's `seed`, which changes every generated value.
    pub seed: String,
    /// The points of a question that states none (2.0).
    pub default_points: f64,
    /// The unit of `Credit:` lines the front matter names: percent or not.
    pub credit_percent: Option<bool>,
    /// Tags every question of the quiz gets.
    pub tags: Vec<String>,
    /// Whether HTML comments in text are kept (2.0 removes them).
    pub keep_comments: bool,
}

/// The worth of one choice of a multiple choice question.
#[derive(Debug, Clone, PartialEq)]
pub struct Credit {
    pub line: usize,
    /// The index of the choice.
    pub choice: usize,
    pub value: f64,
    /// Whether `value` is a percentage of the question's points.
    pub percent: bool,
}

/// A pool: each student gets `pick` of its members.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pool {
    pub line: usize,
    pub title: String,
    pub pick: usize,
    pub points_each: f64,
}

/// What kind of question a [`Question`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionType {
    Choice,
    TrueFalse,
    Multi,
    Short,
    Numeric,
    Essay,
    Upload,
    Formula,
    Fill,
    Matching,
    Category,
    Ordering,
    /// A ```` ```item ```` block holding a New Quizzes item verbatim.
    Verbatim,
    /// A text region (`Text:`).
    Stimulus,
    /// An `Include:` line, before [`crate::expand`] replaces it.
    Include,
}

impl QuestionType {
    /// The name used in error messages, which is the reference's.
    pub fn name(self) -> &'static str {
        match self {
            QuestionType::Choice => "choice",
            QuestionType::TrueFalse => "true-false",
            QuestionType::Multi => "multi-answer",
            QuestionType::Short => "short-answer",
            QuestionType::Numeric => "numeric",
            QuestionType::Essay => "essay",
            QuestionType::Upload => "file-upload",
            QuestionType::Formula => "formula",
            QuestionType::Fill => "fill-blanks",
            QuestionType::Matching => "matching",
            QuestionType::Category => "categorization",
            QuestionType::Ordering => "ordering",
            QuestionType::Verbatim => "item",
            QuestionType::Stimulus => "stimulus",
            QuestionType::Include => "include",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Question {
    pub line: usize,
    /// `Id:`, the Canvas item; required for stimuli.
    pub id: String,
    pub title: String,
    pub points: f64,
    /// Markdown.
    pub text: String,
    pub kind: Option<QuestionType>,

    /// Choice and Multi.
    pub choices: Vec<Answer>,
    /// Short.
    pub answers: Vec<String>,
    pub numeric: Vec<NumericAnswer>,
    /// Upload: allowed file types, comma-separated.
    pub types: String,
    pub formula: Option<FormulaAnswer>,
    /// Verbatim.
    pub item: Option<Item>,

    /// Matching.
    pub matches: Vec<Match>,
    /// Category.
    pub categories: Vec<Group>,
    /// Matching answers or Category items that are wrong.
    pub distractors: Vec<String>,
    /// Ordering: the choices in order, Markdown.
    pub order: Vec<String>,
    /// Ordering: the top and bottom labels.
    pub labels: [String; 2],
    /// From a `---` block; `None` without.
    pub settings: Option<Settings>,
    /// Include: the question file, from the repository root.
    pub path: String,
    /// The question file this came from; empty for the quiz's own.
    pub file: String,

    /// A name for the question that is unique in its quiz (2.0).
    pub key: String,
    pub tags: Vec<String>,
    /// The answer of a true/false question.
    pub true_false: Option<bool>,
    /// The index of the pool the question is a member of.
    pub pool: Option<usize>,
    /// The key an `Include:` line picks one question by.
    pub fragment: String,
    /// Notes for the grader of an essay.
    pub grader_notes: String,
    /// Whether the question states its points.
    pub points_given: bool,
    pub credits: Vec<Credit>,

    /// `...` after the question text.
    pub feedback: String,
    /// `+`
    pub correct: String,
    /// `-`
    pub incorrect: String,
    /// `!`; an essay's grader notes.
    pub solution: String,
}

/// A matching question's prompt and its answer, both plain text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub prompt: String,
    pub answer: String,
}

/// A category and the items that belong in it, plain text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Group {
    pub name: String,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Answer {
    pub text: String,
    pub correct: bool,
    pub feedback: String,
}

/// A numerical answer, mirroring a New Quizzes numeric scoring value.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NumericAnswer {
    /// exactResponse, marginOfError, withinARange or preciseResponse.
    pub kind: String,
    pub value: String,
    pub margin: String,
    /// absolute or percent.
    pub margin_type: String,
    pub start: String,
    pub end: String,
    pub precision: String,
    /// significantDigits or decimalPlaces.
    pub precision_type: String,
}

/// A question's options, set in a `---` block of YAML before it.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// "partial" (the default) or "all-or-nothing", for multiple answers
    /// and matching questions.
    pub scoring: String,
    /// The points multiple choice answers are worth, by letter: the correct
    /// one the question's points unless given, the others none.
    pub answer_points: BTreeMap<String, f64>,
    /// Shuffles the choices (or prompts, or items) for each student. Unset,
    /// the quiz's `Shuffle answers:` option decides.
    pub shuffle: Option<bool>,
    /// Essay options.
    pub min_words: i64,
    pub max_words: i64,
    pub word_count: bool,
    pub spell_check: bool,
    pub rich_text: Option<bool>,
    /// The most files a file upload question accepts.
    pub max_files: i64,
}

pub(crate) const SETTING_KEYS: &[&str] =
    &["scoring", "answer_points", "shuffle", "min_words", "max_words", "word_count", "spell_check", "rich_text", "max_files"];

impl Settings {
    pub fn is_empty(&self) -> bool {
        *self == Settings::default()
    }
}

/// Whether a question shuffles, given the quiz's option.
pub(crate) fn shuffles(settings: &Option<Settings>, quiz: bool) -> bool {
    settings.as_ref().and_then(|s| s.shuffle).unwrap_or(quiz)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// The rest of the line.
    Single,
    /// One paragraph, wrapped lines indented at least two spaces.
    Paragraph,
    /// Paragraphs indented to the text's start.
    MultiPara,
    /// Nothing after the marker.
    NoContent,
}

pub(crate) struct Pattern {
    pub name: &'static str,
    pub re: Regex,
    pub mode: Mode,
}

fn pat(name: &'static str, re: &str, mode: Mode) -> Pattern {
    let full = if mode == Mode::NoContent { format!(r"^(?:{re})[ \t]*$") } else { format!(r"^(?:{re})[ \t]+") };
    Pattern { name, re: Regex::new(&full).expect("pattern"), mode }
}

/// The line patterns, following text2qti's `start_patterns` in its order.
pub(crate) static PATTERNS: LazyLock<Vec<Pattern>> = LazyLock::new(|| {
    use Mode::*;
    vec![
        pat("question", r"\d+\.", MultiPara),
        pat("mctf_correct", r"\*[a-zA-Z]\)", MultiPara),
        pat("mctf_incorrect", r"[a-zA-Z]\)", MultiPara),
        pat("multans_correct", r"\[\*\]", MultiPara),
        pat("multans_incorrect", r"\[ ?\]", MultiPara),
        pat("shortans", r"\*", Single),
        pat("feedback", r"\.\.\.", MultiPara),
        pat("correct_feedback", r"\+", MultiPara),
        pat("incorrect_feedback", r"-", MultiPara),
        pat("solution", r"!", MultiPara),
        pat("essay", r"___+", NoContent),
        pat("upload", r"\^\^\^+", NoContent),
        pat("upload_types", r"\^\^\^+", Single),
        pat("numerical", r"=", Single),
        pat("question_title", r"[Tt]itle:", Paragraph),
        pat("question_points", r"[Pp]oints:", Single),
        pat("item_id", r"[Ii]d:", Single),
        pat("text_title", r"[Tt]ext [Tt]itle:", Paragraph),
        pat("text", r"[Tt]ext:", MultiPara),
        pat("quiz_title", r"[Qq]uiz [Tt]itle:", Paragraph),
        pat("quiz_description", r"[Qq]uiz description:", MultiPara),
        pat("start_group", r"GROUP", NoContent),
        pat("end_group", r"END_GROUP", NoContent),
        pat("group_pick", r"[Pp]ick:", Single),
        pat("group_points", r"[Pp]oints per question:", Single),
        pat("shuffle answers", r"[Ss]huffle answers:", Single),
        pat("show correct answers", r"[Ss]how correct answers:", Single),
        pat("one question at a time", r"[Oo]ne question at a time:", Single),
        pat("can't go back", r"[Cc]an't go back:", Single),
        pat("formula", r"[Ff]ormula:", Single),
        pat("var", r"[Vv]ar:", Single),
        pat("answers", r"[Aa]nswers:", Single),
        pat("match", r"[Mm]atch:", Single),
        pat("category", r"[Cc]ategory:", Single),
        pat("distractor", r"[Dd]istractor:", Single),
        pat("order", r"\d+\)", MultiPara),
        pat("top_label", r"[Tt]op label:", Single),
        pat("bottom_label", r"[Bb]ottom label:", Single),
        pat("include", r"[Ii]nclude:", Single),
    ]
});

/// Reads a text quiz (`name.quiz.md`).
pub fn parse(src: &str) -> Result<Quiz> {
    parse_with(src, true)
}

/// Reads a question file (`name.question.md`), which has no front matter:
/// a `---` block on its first line is its first question's settings.
pub fn parse_questions(src: &str) -> Result<Quiz> {
    parse_with(src, false)
}

fn parse_with(src: &str, front: bool) -> Result<Quiz> {
    let text = src.strip_prefix('\u{feff}').unwrap_or(src).replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut quiz = Quiz::default();
    let mut first = 0;
    if front && !lines.is_empty() && is_fence(lines[0]) {
        let end = (1..lines.len()).find(|&i| is_fence(lines[i])).ok_or_else(|| Error::new("unterminated front matter"))?;
        let value: serde_json::Value = serde_yaml_ng::from_str(&lines[1..end].join("\n"))
            .map_err(|e| Error::new(format!("front matter: {e}")))?;
        quiz.front = Some(match value {
            serde_json::Value::Object(m) => m,
            _ => serde_json::Map::new(),
        });
        first = end + 1;
    }
    let mut p = Parser { quiz, open: false, last: None, title: String::new(), points: String::new(), id: String::new(), settings: None, attr_line: 0 };
    p.run(&lines, first)?;
    Ok(p.quiz)
}

struct Parser {
    quiz: Quiz,
    /// Whether the last question is still being read.
    open: bool,
    /// The latest choice, which `...` feedback follows.
    last: Option<usize>,
    /// `Title:`, `Points:` and `Id:` for the next question.
    title: String,
    points: String,
    id: String,
    settings: Option<Settings>,
    attr_line: usize,
}

pub(crate) fn is_fence(line: &str) -> bool {
    line.trim_end_matches([' ', '\t']) == "---"
}

impl Parser {
    fn q(&mut self) -> Option<&mut Question> {
        if self.open {
            self.quiz.questions.last_mut()
        } else {
            None
        }
    }

    fn pending(&self) -> bool {
        !self.title.is_empty() || !self.points.is_empty() || !self.id.is_empty() || self.settings.is_some()
    }

    /// Reads a `---` block of question settings starting at line `i`.
    fn settings_block(&mut self, lines: &[&str], i: usize) -> Result<usize> {
        let num = i + 1;
        let j = (i + 1..lines.len()).find(|&j| is_fence(lines[j])).ok_or_else(|| Error::at(num, "unterminated --- block"))?;
        if self.settings.is_some() {
            return Err(Error::at(num, "a question has one --- block"));
        }
        let fail = |e: String| Error::at(num, format!("question settings ({}): {e}", SETTING_KEYS.join(", ")));
        let value: serde_yaml_ng::Value = serde_yaml_ng::from_str(&lines[i + 1..j].join("\n")).map_err(|e| fail(e.to_string()))?;
        let set = if value.is_null() { Settings::default() } else { serde_yaml_ng::from_value(value).map_err(|e| fail(e.to_string()))? };
        self.settings = Some(set);
        self.attr_line = num;
        Ok(j + 1)
    }

    fn run(&mut self, lines: &[&str], first: usize) -> Result<()> {
        let mut i = first;
        while i < lines.len() {
            let line = lines[i];
            let num = i + 1;
            if line.trim().is_empty() || line.starts_with('%') {
                i += 1;
                continue;
            }
            if line.starts_with("<!--") {
                // An HTML comment that starts a line, to the first --> on
                // that line or a later one. An indented one is question text.
                let (mut j, mut from) = (i, "<!--".len());
                while j < lines.len() && !lines[j][from..].contains("-->") {
                    j += 1;
                    from = 0;
                }
                if j == lines.len() {
                    return Err(Error::at(num, "<!-- without -->"));
                }
                let end = from + lines[j][from..].find("-->").expect("found above") + "-->".len();
                if !lines[j][end..].trim().is_empty() {
                    return Err(Error::at(j + 1, "text after a comment's -->"));
                }
                i = j + 1;
                continue;
            }
            if line.trim_end_matches([' ', '\t']) == "COMMENT" {
                let j = (i + 1..lines.len())
                    .find(|&j| lines[j].trim() == "END_COMMENT")
                    .ok_or_else(|| Error::at(num, "COMMENT without END_COMMENT"))?;
                i = j + 1;
                continue;
            }
            if is_fence(line) {
                i = self.settings_block(lines, i)?;
                continue;
            }
            if line.starts_with("```") {
                i = self.fence(lines, i)?;
                continue;
            }

            let Some((pt, end)) = PATTERNS.iter().find_map(|pt| pt.re.find(line).map(|m| (pt, m.end()))) else {
                return Err(Error::at(num, format!("unrecognized line {line:?}")));
            };
            let mut text = line[end..].trim().to_string();
            let mut next = i + 1;
            match pt.mode {
                Mode::MultiPara => (text, next) = gather(lines, i, width(&line[..end])),
                Mode::Paragraph => (text, next) = gather_title(lines, i, &text),
                _ => {}
            }
            let mut items = Vec::new();
            if pt.name == "category" {
                (items, next) = indented(lines, i + 1);
            }
            self.apply(pt.name, text, num).map_err(|e| e.on_line(num))?;
            match pt.name {
                "category" => {
                    if let Some(g) = self.q().and_then(|q| q.categories.last_mut()) {
                        g.items = items;
                    }
                }
                "order" => {
                    let n: usize = line[..end].trim().trim_end_matches(')').parse().unwrap_or(0);
                    let want = self.q().map(|q| q.order.len()).unwrap_or(0);
                    if n != want {
                        return Err(Error::at(num, format!("number ordering choices 1), 2), ... in their order; expected {want})")));
                    }
                }
                _ => {}
            }
            i = next;
        }
        self.finish()?;
        if self.pending() {
            return Err(Error::at(self.attr_line, "Title:, Points:, Id: and --- blocks must come before a question"));
        }
        Ok(())
    }

    /// Reads a ```` ```item ```` block holding a verbatim New Quizzes item.
    fn fence(&mut self, lines: &[&str], i: usize) -> Result<usize> {
        let line = lines[i];
        let num = i + 1;
        let delim = &line[..line.len() - line.trim_start_matches('`').len()];
        if line[delim.len()..].trim() != "item" {
            return Err(Error::at(num, "code blocks at the start of a line must be ```item blocks; indent code that belongs to a question (text2qti's executable blocks are not supported)"));
        }
        let j = (i + 1..lines.len())
            .find(|&j| lines[j].trim_end_matches([' ', '\t']) == delim)
            .ok_or_else(|| Error::at(num, "unterminated ```item block"))?;
        let item: Item = serde_yaml_ng::from_str(&lines[i + 1..j].join("\n")).map_err(|e| Error::at(num, format!("item block: {e}")))?;
        self.start(num, String::new()).map_err(|e| e.on_line(num))?;
        let q = self.q().expect("started");
        q.kind = Some(QuestionType::Verbatim);
        q.item = Some(item);
        Ok(j + 1)
    }

    fn need_q(&mut self) -> Result<&mut Question> {
        self.q().ok_or_else(|| Error::new("this must follow a question"))
    }

    fn set_type(&mut self, t: QuestionType) -> Result<&mut Question> {
        let q = self.need_q()?;
        if let Some(have) = q.kind {
            if have != t {
                return Err(Error::new(format!("a {} question cannot also be {}", have.name(), t.name())));
            }
        }
        q.kind = Some(t);
        Ok(q)
    }

    fn formula(&mut self) -> Result<&mut FormulaAnswer> {
        let q = self.need_q()?;
        Ok(q.formula.get_or_insert_with(|| FormulaAnswer { count: 10, ..Default::default() }))
    }

    fn apply(&mut self, name: &str, text: String, line: usize) -> Result<()> {
        match name {
            "quiz_title" => self.quiz.title = text,
            "quiz_description" => self.quiz.description = text,
            "shuffle answers" | "show correct answers" | "one question at a time" | "can't go back" => {
                let v = parse_bool(&text).ok_or_else(|| Error::new(format!("{name}: expected true or false")))?;
                self.quiz.options.insert(name.to_string(), v);
            }
            "question_title" => (self.title, self.attr_line) = (text, line),
            "question_points" => (self.points, self.attr_line) = (text, line),
            "item_id" => (self.id, self.attr_line) = (text, line),
            "question" => return self.start(line, text),
            "mctf_correct" | "mctf_incorrect" | "multans_correct" | "multans_incorrect" => {
                let t = if name.starts_with("mctf") { QuestionType::Choice } else { QuestionType::Multi };
                let q = self.set_type(t)?;
                q.choices.push(Answer { text, correct: name.ends_with("_correct"), feedback: String::new() });
                self.last = Some(q.choices.len() - 1);
            }
            "shortans" => self.set_type(QuestionType::Short)?.answers.push(text),
            "feedback" => {
                let last = self.last;
                let q = self.need_q()?;
                match last {
                    Some(i) => q.choices[i].feedback = text,
                    None => q.feedback = text,
                }
            }
            "correct_feedback" => self.need_q()?.correct = text,
            "incorrect_feedback" => self.need_q()?.incorrect = text,
            "solution" => self.need_q()?.solution = text,
            "essay" => {
                self.set_type(QuestionType::Essay)?;
            }
            "upload" => {
                self.set_type(QuestionType::Upload)?;
            }
            "upload_types" => {
                let q = self.set_type(QuestionType::Upload)?;
                q.types = text.replace(',', " ").split_whitespace().collect::<Vec<_>>().join(",");
            }
            "numerical" => {
                let q = self.set_type(QuestionType::Numeric)?;
                q.numeric.push(parse_numeric(&text)?);
            }
            "formula" => {
                self.set_type(QuestionType::Formula)?;
                parse_expr(&text).map_err(|e| Error::new(format!("formula: {e}")))?;
                self.formula()?.expr = text;
            }
            "var" => {
                self.need_q()?;
                let v = parse_var(&text)?;
                self.formula()?.vars.push(v);
            }
            "answers" => {
                self.need_q()?;
                parse_answers(&text, self.formula()?)?;
            }
            "text_title" => {
                self.start(line, String::new())?;
                let q = self.q().expect("started");
                q.kind = Some(QuestionType::Stimulus);
                q.title = text;
            }
            "text" => {
                let fresh = match self.q() {
                    Some(q) => q.kind != Some(QuestionType::Stimulus) || !q.text.is_empty(),
                    None => true,
                };
                if fresh {
                    self.start(line, String::new())?;
                    self.q().expect("started").kind = Some(QuestionType::Stimulus);
                }
                self.q().expect("open").text = text;
            }
            "match" => {
                let q = self.set_type(QuestionType::Matching)?;
                let pair = text.split_once("->").map(|(p, a)| (p.trim(), a.trim())).filter(|(p, a)| !p.is_empty() && !a.is_empty());
                let (prompt, answer) = pair.ok_or_else(|| Error::new(r#"expected "Match: <prompt> -> <answer>""#))?;
                q.matches.push(Match { prompt: prompt.to_string(), answer: answer.to_string() });
            }
            "category" => self.set_type(QuestionType::Category)?.categories.push(Group { name: text, items: Vec::new() }),
            "distractor" => self.need_q()?.distractors.push(text),
            "order" => self.set_type(QuestionType::Ordering)?.order.push(text),
            "top_label" => self.set_type(QuestionType::Ordering)?.labels[0] = text,
            "bottom_label" => self.set_type(QuestionType::Ordering)?.labels[1] = text,
            "include" => {
                if self.pending() {
                    return Err(Error::new("Title:, Points:, Id: and --- blocks belong in the question file, not before Include:"));
                }
                self.start(line, String::new())?;
                let q = self.q().expect("started");
                q.kind = Some(QuestionType::Include);
                q.path = text;
            }
            "start_group" | "end_group" | "group_pick" | "group_points" => {
                return Err(Error::new("question groups become item banks in New Quizzes, which the API cannot create; add the bank in Canvas"));
            }
            _ => {}
        }
        Ok(())
    }

    /// Finishes the current question and begins the next.
    fn start(&mut self, line: usize, text: String) -> Result<()> {
        self.finish()?;
        let mut q = Question { line, points: 1.0, text, ..Default::default() };
        if !self.points.is_empty() {
            match parse_float(&self.points) {
                Some(p) if p > 0.0 => q.points = p,
                _ => return Err(Error::new(format!("points must be a positive number, not {:?}", self.points))),
            }
        }
        q.id = std::mem::take(&mut self.id);
        q.title = std::mem::take(&mut self.title);
        q.settings = self.settings.take();
        self.points.clear();
        self.last = None;
        self.quiz.questions.push(q);
        self.open = true;
        Ok(())
    }

    /// Validates the current question.
    fn finish(&mut self) -> Result<()> {
        let Some(q) = self.q() else { return Ok(()) };
        let line = q.line;
        check_question(q).map_err(|e| e.on_line(line))?;
        self.open = false;
        Ok(())
    }
}

fn check_question(q: &mut Question) -> Result<()> {
    use QuestionType::*;
    if !find_blanks(&q.text).is_empty() {
        if let Some(t) = q.kind {
            return Err(Error::new(format!("a {} question cannot also have [[blanks]]", t.name())));
        }
        q.kind = Some(Fill);
    }
    if !q.distractors.is_empty() && q.kind != Some(Matching) && q.kind != Some(Category) {
        return Err(Error::new("Distractor: lines belong in matching and categorization questions"));
    }
    check_settings(q)?;
    let correct = q.choices.iter().filter(|c| c.correct).count();
    match q.kind {
        None => return Err(Error::new("question needs answers, a response line (____, ^^^^, =) or [[blanks]]")),
        Some(Stimulus) if q.id.is_empty() => {
            return Err(Error::new("a text region becomes a New Quizzes stimulus, which the API cannot create: add it in Canvas and give this region its Id: line"));
        }
        Some(Choice) if q.choices.len() < 2 || correct != 1 => {
            return Err(Error::new("a multiple choice question needs at least two choices and exactly one marked correct with *"));
        }
        Some(Multi) if q.choices.len() < 2 || correct < 1 => {
            return Err(Error::new("a multiple answers question needs at least two choices and one marked [*]"));
        }
        Some(Matching) if q.matches.is_empty() => return Err(Error::new("a matching question needs Match: lines")),
        Some(Category) => {
            if let Some(g) = q.categories.iter().find(|g| g.items.is_empty()) {
                return Err(Error::new(format!("category {:?} needs its items on indented lines below it", g.name)));
            }
        }
        Some(Ordering) if q.order.len() < 2 => return Err(Error::new("an ordering question needs at least two choices, 1), 2), ...")),
        Some(Formula) => {
            let f = q.formula.as_ref().expect("formula questions have a formula");
            if f.expr.is_empty() {
                return Err(Error::new("a formula question needs a Formula: line"));
            }
            let expr = parse_expr(&f.expr).map_err(Error::new)?;
            for name in expr.vars() {
                if !f.vars.iter().any(|v| v.name == name) {
                    return Err(Error::new(format!("formula uses {name}, which has no Var: line")));
                }
            }
        }
        _ => {}
    }
    // What the 2.0 syntax writes outright, 1.x infers.
    if q.kind == Some(Choice) && is_true_false(&q.choices) {
        q.true_false = Some(q.choices.iter().any(|c| c.correct && c.text.eq_ignore_ascii_case("true")));
        q.kind = Some(TrueFalse);
    }
    if q.kind == Some(Essay) {
        q.grader_notes = q.solution.clone();
    }
    Ok(())
}

/// Reads the non-blank lines from `i` that are indented, trimmed, such as
/// a category's items, and the index of the next line.
pub(crate) fn indented(lines: &[&str], mut i: usize) -> (Vec<String>, usize) {
    let mut out = Vec::new();
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() || !line.starts_with([' ', '\t']) {
            break;
        }
        out.push(line.trim().to_string());
        i += 1;
    }
    (out, i)
}

/// Reads a multi-paragraph value: the rest of line `i`, then every line
/// indented to at least `indent` (tabs counting as four spaces), with blank
/// lines between. Returns the text and the index of the next line.
pub(crate) fn gather(lines: &[&str], i: usize, indent: usize) -> (String, usize) {
    let first = expand_tabs(lines[i]);
    let rest = first.get(indent..).unwrap_or("");
    let mut text = vec![rest.trim().to_string()];
    let pad = " ".repeat(indent);
    let mut j = i + 1;
    while j < lines.len() {
        let line = lines[j].replace('\t', "    ");
        if line.trim().is_empty() {
            text.push(String::new());
        } else if !line.starts_with(&pad) {
            break;
        } else {
            text.push(line[indent..].trim_end_matches([' ', '\t']).to_string());
        }
        j += 1;
    }
    while text.len() > 1 && text.last().is_some_and(|s| s.is_empty()) {
        text.pop();
    }
    (text.join("\n"), j)
}

/// Reads a one-paragraph title whose wrapped lines are indented by at
/// least two spaces.
pub(crate) fn gather_title(lines: &[&str], i: usize, first: &str) -> (String, usize) {
    let mut text = vec![first.to_string()];
    let mut j = i + 1;
    while j < lines.len() {
        let line = lines[j].replace('\t', "    ");
        if line.trim().is_empty() || !line.starts_with("  ") {
            break;
        }
        text.push(line.trim().to_string());
        j += 1;
    }
    (text.join(" "), j)
}

/// The width of `s` in bytes with tabs expanded to four columns.
pub(crate) fn width(s: &str) -> usize {
    expand_tabs(s).len()
}

fn expand_tabs(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut col = 0;
    for c in s.chars() {
        if c == '\t' {
            let n = 4 - col % 4;
            out.push_str(&" ".repeat(n));
            col += n;
        } else {
            out.push(c);
            col += 1;
        }
    }
    out
}

static NUMBER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[+-]?(?:\d[\d_]*)?\.?\d*(?:[eE][+-]?\d+)?$").unwrap());

/// Checks that `s` is a number and returns it without separators.
pub(crate) fn number(s: &str) -> Result<String> {
    let s = s.trim().replace('_', "");
    if s.is_empty() || !NUMBER_RE.is_match(&s) || parse_float(&s).is_none() {
        return Err(Error::new(format!("{s:?} is not a number")));
    }
    Ok(s)
}

fn to_f64(s: &str) -> f64 {
    parse_float(s).unwrap_or(0.0)
}

/// Reads a numerical answer.
pub(crate) fn parse_numeric(text: &str) -> Result<NumericAnswer> {
    if let Some(rest) = text.strip_prefix('[') {
        let inner = rest.strip_suffix(']').filter(|s| s.contains(',')).ok_or_else(|| Error::new(r#"expected "[<min>, <max>]""#))?;
        let (lo, hi) = inner.split_once(',').expect("has a comma");
        let (start, end) = match (number(lo), number(hi)) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(a), Err(b)) => return Err(Error::new(format!("{}\n{}", a.message, b.message))),
            (Err(e), _) | (_, Err(e)) => return Err(e),
        };
        if to_f64(&start) > to_f64(&end) {
            return Err(Error::new("range minimum is above its maximum"));
        }
        return Ok(NumericAnswer { kind: "withinARange".into(), start, end, ..Default::default() });
    }
    if let Some((v, m)) = text.split_once("+-") {
        let value = number(v)?;
        let mut m = m.trim();
        let mut kind = "absolute";
        if let Some(pct) = m.strip_suffix('%') {
            (kind, m) = ("percent", pct);
        }
        let margin = number(m)?;
        if to_f64(&margin) == 0.0 {
            return Ok(NumericAnswer { kind: "exactResponse".into(), value, ..Default::default() });
        }
        return Ok(NumericAnswer { kind: "marginOfError".into(), value, margin, margin_type: kind.into(), ..Default::default() });
    }
    let fields: Vec<&str> = text.split_whitespace().collect();
    if fields.len() == 3 && (fields[1] == "sig" || fields[1] == "dp") {
        let value = number(fields[0])?;
        if !fields[2].parse::<i64>().is_ok_and(|d| d >= 0) {
            return Err(Error::new(format!("{:?} is not a number of digits", fields[2])));
        }
        let kind = if fields[1] == "dp" { "decimalPlaces" } else { "significantDigits" };
        return Ok(NumericAnswer { kind: "preciseResponse".into(), value, precision: fields[2].into(), precision_type: kind.into(), ..Default::default() });
    }
    let value = number(text)
        .map_err(|_| Error::new(r#"expected "<integer>", "<number> +- <margin>", "[<min>, <max>]" or "<number> sig|dp <digits>""#))?;
    // text2qti accepts only integers here.
    Ok(NumericAnswer { kind: "exactResponse".into(), value, ..Default::default() })
}

static VAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([A-Za-z_]\w*)\s*\[\s*([^,\]]+)\s*,\s*([^\]]+)\]\s*(\d+)?$").unwrap());

fn parse_var(text: &str) -> Result<Var> {
    let m = VAR_RE.captures(text).ok_or_else(|| Error::new(r#"expected "Var: <name> [<min>, <max>] <decimal places>""#))?;
    let min = to_f64(&number(&m[2])?);
    let max = to_f64(&number(&m[3])?);
    if min > max {
        return Err(Error::new("variable minimum is above its maximum"));
    }
    let precision = m.get(4).and_then(|p| p.as_str().parse().ok()).unwrap_or(0);
    Ok(Var { name: m[1].to_string(), min, max, precision })
}

/// Reads `Answers: <count> [+- <margin>[%]] [sci]`.
fn parse_answers(text: &str, f: &mut FormulaAnswer) -> Result<()> {
    let mut fields: Vec<&str> = text.split_whitespace().collect();
    if fields.last() == Some(&"sci") {
        f.scientific = true;
        fields.pop();
    }
    if fields.len() != 1 && !(fields.len() == 3 && fields[1] == "+-") {
        return Err(Error::new(r#"expected "Answers: <count> [+- <margin>[%]] [sci]""#));
    }
    f.count = match fields[0].parse::<usize>() {
        Ok(n) if (1..=200).contains(&n) => n,
        _ => return Err(Error::new("answer count must be between 1 and 200")),
    };
    if fields.len() == 3 {
        let (m, kind) = match fields[2].strip_suffix('%') {
            Some(m) => (m, "percent"),
            None => (fields[2], "absolute"),
        };
        f.margin = number(m)?;
        f.margin_type = kind.to_string();
    }
    Ok(())
}

pub(crate) fn is_true_false(choices: &[Answer]) -> bool {
    if choices.len() != 2 {
        return false;
    }
    let mut texts = [choices[0].text.to_lowercase(), choices[1].text.to_lowercase()];
    texts.sort();
    texts[0] == "false" && texts[1] == "true"
}

/// The position of a choice's letter, if it is one.
fn choice_index(letter: &str) -> Option<usize> {
    match letter.as_bytes() {
        [b @ b'a'..=b'z'] => Some((b - b'a') as usize),
        _ => None,
    }
}

/// Checks that a question's settings suit its type.
fn check_settings(q: &Question) -> Result<()> {
    use QuestionType::*;
    let Some(set) = &q.settings else { return Ok(()) };
    let kind = q.kind;
    let is = |types: &[QuestionType]| kind.is_some_and(|k| types.contains(&k));
    match set.scoring.as_str() {
        "" => {}
        "partial" | "all-or-nothing" => {
            if !is(&[Multi, Matching]) {
                return Err(Error::new("scoring applies to multiple answers and matching questions"));
            }
        }
        other => return Err(Error::new(format!("scoring is partial or all-or-nothing, not {other:?}"))),
    }
    let true_false = kind == Some(Choice) && is_true_false(&q.choices);
    if set.shuffle.is_some() && (true_false || !is(&[Choice, Multi, Fill, Matching, Category])) {
        return Err(Error::new("shuffle applies to multiple choice, multiple answers, fill-in-the-blank, matching and categorization questions"));
    }
    if (set.min_words != 0 || set.max_words != 0 || set.word_count || set.spell_check || set.rich_text.is_some()) && kind != Some(Essay) {
        return Err(Error::new("min_words, max_words, word_count, spell_check and rich_text apply to essay questions"));
    }
    if set.min_words < 0 || set.max_words < 0 || set.max_words != 0 && set.max_words < set.min_words {
        return Err(Error::new(format!("the word limit, {} to {} words, is not a range", set.min_words, set.max_words)));
    }
    if set.max_files != 0 && kind != Some(Upload) {
        return Err(Error::new("max_files applies to file upload questions"));
    }
    if set.max_files < 0 {
        return Err(Error::new("max_files cannot be negative"));
    }
    if set.answer_points.is_empty() {
        return Ok(());
    }
    if kind != Some(Choice) || true_false {
        return Err(Error::new("answer_points applies to multiple choice questions"));
    }
    for (letter, pts) in &set.answer_points {
        if !choice_index(letter).is_some_and(|i| i < q.choices.len()) {
            let last = (b'a' + q.choices.len() as u8 - 1) as char;
            return Err(Error::new(format!("answer_points: {letter:?} is not one of the question's choices, a) to {last})")));
        }
        if *pts < 0.0 {
            return Err(Error::new(format!("answer_points: {letter} is worth {}; points cannot be negative", crate::gofmt::float(*pts))));
        }
    }
    Ok(())
}
