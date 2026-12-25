//! The line grammar of quizmd 2.0: every line is blank, indented text, or
//! a column-0 line that one rule decides alone (section 4 of the
//! specification).

use std::sync::LazyLock;

use regex::Regex;

use crate::diag::{nearest, Diags};

/// How a keyword takes its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The rest of the line.
    Line,
    /// Markdown, continued by indented lines.
    Block,
    /// The keyword stands alone.
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kw {
    Description,
    Include,
    Pool,
    Pick,
    PointsEach,
    EndPool,
    Text,
    Title,
    Points,
    Key,
    Tags,
    CanvasId,
    Shuffle,
    Scoring,
    MinWords,
    MaxWords,
    WordCount,
    SpellCheck,
    RichText,
    MaxFiles,
    TrueOrFalse,
    Answer,
    Essay,
    Upload,
    Formula,
    Var,
    Variants,
    Tolerance,
    Display,
    Match,
    Distractor,
    Category,
    Item,
    Order,
    TopLabel,
    BottomLabel,
    Credit,
    Feedback,
    GeneralFeedback,
    IfCorrect,
    IfIncorrect,
    GraderNotes,
    Solution,
}

/// Every keyword, with its canonical spelling.
pub const KEYWORDS: &[(Kw, &str, Mode)] = &[
    (Kw::Description, "Description", Mode::Block),
    (Kw::Include, "Include", Mode::Line),
    (Kw::Pool, "Pool", Mode::Line),
    (Kw::Pick, "Pick", Mode::Line),
    (Kw::PointsEach, "Points each", Mode::Line),
    (Kw::EndPool, "End pool", Mode::None),
    (Kw::Text, "Text", Mode::Block),
    (Kw::Title, "Title", Mode::Line),
    (Kw::Points, "Points", Mode::Line),
    (Kw::Key, "Key", Mode::Line),
    (Kw::Tags, "Tags", Mode::Line),
    (Kw::CanvasId, "Canvas id", Mode::Line),
    (Kw::Shuffle, "Shuffle", Mode::Line),
    (Kw::Scoring, "Scoring", Mode::Line),
    (Kw::MinWords, "Min words", Mode::Line),
    (Kw::MaxWords, "Max words", Mode::Line),
    (Kw::WordCount, "Word count", Mode::Line),
    (Kw::SpellCheck, "Spell check", Mode::Line),
    (Kw::RichText, "Rich text", Mode::Line),
    (Kw::MaxFiles, "Max files", Mode::Line),
    (Kw::TrueOrFalse, "True or false", Mode::Line),
    (Kw::Answer, "Answer", Mode::Line),
    (Kw::Essay, "Essay", Mode::None),
    (Kw::Upload, "Upload", Mode::Line),
    (Kw::Formula, "Formula", Mode::Line),
    (Kw::Var, "Var", Mode::Line),
    (Kw::Variants, "Variants", Mode::Line),
    (Kw::Tolerance, "Tolerance", Mode::Line),
    (Kw::Display, "Display", Mode::Line),
    (Kw::Match, "Match", Mode::Line),
    (Kw::Distractor, "Distractor", Mode::Line),
    (Kw::Category, "Category", Mode::Line),
    (Kw::Item, "Item", Mode::Line),
    (Kw::Order, "Order", Mode::Block),
    (Kw::TopLabel, "Top label", Mode::Line),
    (Kw::BottomLabel, "Bottom label", Mode::Line),
    (Kw::Credit, "Credit", Mode::Line),
    (Kw::Feedback, "Feedback", Mode::Block),
    (Kw::GeneralFeedback, "General feedback", Mode::Block),
    (Kw::IfCorrect, "If correct", Mode::Block),
    (Kw::IfIncorrect, "If incorrect", Mode::Block),
    (Kw::GraderNotes, "Grader notes", Mode::Block),
    (Kw::Solution, "Solution", Mode::Block),
];

impl Kw {
    pub fn name(self) -> &'static str {
        KEYWORDS.iter().find(|k| k.0 == self).map(|k| k.1).unwrap_or("")
    }

    pub fn mode(self) -> Mode {
        KEYWORDS.iter().find(|k| k.0 == self).map(|k| k.2).unwrap_or(Mode::Line)
    }
}

/// What a column-0 line is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Question,
    /// A choice and its letter.
    Choice { correct: bool, letter: char },
    Checkbox { correct: bool },
    Numeric,
    Kw(Kw),
    Heading,
    /// A `canvas-item` block; the text is its YAML.
    CanvasItem,
    Comment,
    /// A line that is nothing, already reported. What follows it, up to
    /// the next question, cannot be trusted.
    Bad,
}

/// One element of a file: a column-0 line and the text that belongs to it.
#[derive(Debug, Clone)]
pub struct Element {
    /// 1-based line of the marker.
    pub line: usize,
    /// The index after the element's last line.
    pub end: usize,
    pub tok: Tok,
    pub text: String,
    /// The marker as written, such as `12.` or `*a)` or `points:`.
    pub marker: String,
}

const WS: &str = r"[ \t\x{a0}]";

fn re(pattern: &str) -> Regex {
    Regex::new(&pattern.replace("WS", WS)).expect("pattern")
}

static QUESTION: LazyLock<Regex> = LazyLock::new(|| re(r"^\d+\.(?:WS+|$)"));
static CHOICE: LazyLock<Regex> = LazyLock::new(|| re(r"^(\*?)([A-Za-z])\)(?:WS+|$)"));
static CHECKBOX: LazyLock<Regex> = LazyLock::new(|| re(r"^\[([xX* ]?)\](?:WS+|$)"));
static NUMERIC: LazyLock<Regex> = LazyLock::new(|| re(r"^=(?:WS+|$)"));
static RULE: LazyLock<Regex> = LazyLock::new(|| re(r"^_{3,}[ \t]*$"));
static KEYWORD: LazyLock<Regex> = LazyLock::new(|| re(r"^([A-Za-z][A-Za-z' ]*?):(?:WS+|$)"));
static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"^#{1,6}(?:[ \t]+|$)"));

static MISS_QUESTION: LazyLock<Regex> = LazyLock::new(|| re(r"^\d+\)"));
static MISS_CHOICE: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:\*?\(?[A-Za-z]\)|\*?[A-Za-z]\.)(?:WS|$)"));
static MISS_LIST: LazyLock<Regex> = LazyLock::new(|| re(r"^[-+*]WS"));
static MISS_SPACE: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:\d+\.|\*?[A-Za-z]\)|=|\[[xX* ]?\])\S"));

/// The opening fence of a code block: its delimiter and info string.
pub fn fence_open(line: &str) -> Option<(String, &str)> {
    for c in ['`', '~'] {
        let n = line.len() - line.trim_start_matches(c).len();
        // A line of backticks that holds more backticks is a code span.
        if n >= 3 && !(c == '`' && line[n..].contains('`')) {
            return Some((c.to_string().repeat(n), line[n..].trim()));
        }
    }
    None
}

pub(crate) fn fence_closes(line: &str, delim: &str) -> bool {
    let c = delim.chars().next().expect("a delimiter");
    let t = line.trim_end();
    t.len() >= delim.len() && t.chars().all(|x| x == c)
}

pub fn expand_tabs(s: &str) -> String {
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

/// The columns of white space a line starts with.
fn indent(line: &str) -> usize {
    let e = expand_tabs(line);
    e.len() - e.trim_start_matches(' ').len()
}

pub struct Lexer<'a> {
    pub lines: &'a [&'a str],
    pub keep_comments: bool,
}

enum Part {
    Blank,
    /// An indented line, tabs expanded, and its indent.
    Text(usize, String),
    /// A line of a column-0 code block, as written.
    Raw(String),
}

impl Lexer<'_> {
    /// Reads the elements of the lines from index `first`.
    pub(crate) fn run(&self, first: usize, d: &mut Diags) -> Vec<Element> {
        let lines = self.lines;
        let mut out: Vec<Element> = Vec::new();
        let mut i = first;
        while i < lines.len() {
            let line = lines[i];
            let num = i + 1;
            if line.trim().is_empty() {
                i += 1;
                continue;
            }
            if line.starts_with([' ', '\t']) {
                let last = out.iter().rev().find(|e| !matches!(e.tok, Tok::Comment | Tok::Bad));
                match last {
                    Some(e) => d.err(num, "value-continued", format!("{} takes one line; this indented line continues nothing", describe(e))),
                    None => d.err(num, "unindented-text", "indented text with nothing above it to continue"),
                }
                while i < lines.len() && lines[i].starts_with([' ', '\t']) && !lines[i].trim().is_empty() {
                    i += 1;
                }
                continue;
            }
            if line.starts_with("<!--") {
                let start = i;
                let (mut j, mut from) = (i, 4);
                while j < lines.len() && !lines[j][from.min(lines[j].len())..].contains("-->") {
                    j += 1;
                    from = 0;
                }
                if j == lines.len() {
                    d.err(num, "comment-unclosed", "this <!-- comment is never closed with -->");
                    break;
                }
                let end = from + lines[j][from..].find("-->").expect("found above") + 3;
                if !lines[j][end..].trim().is_empty() {
                    d.err(j + 1, "comment-trailing", "text after a comment's -->; put it on its own line");
                }
                i = j + 1;
                out.push(Element { line: num, end: i, tok: Tok::Comment, text: lines[start..i].join("\n"), marker: String::new() });
                continue;
            }
            if line.trim_end() == "---" || line.trim_end() == "+++" {
                d.err(num, "stray-fence", "a --- line belongs only at the top of a quiz, around its front matter; question settings are keyword lines such as Shuffle: true");
                i += 1;
                continue;
            }
            if let Some((delim, info)) = fence_open(line) {
                let close = (i + 1..lines.len()).find(|&j| fence_closes(lines[j], &delim));
                let end = close.map(|j| j + 1).unwrap_or(lines.len());
                if close.is_none() {
                    d.err(num, "fence-unclosed", "this code block is never closed");
                } else if info == "canvas-item" {
                    let text = lines[i + 1..end - 1].join("\n");
                    out.push(Element { line: num, end, tok: Tok::CanvasItem, text, marker: String::new() });
                } else if info == "item" {
                    d.err(num, "fence-outside-text", "a Canvas item block is written ```canvas-item");
                } else {
                    d.err(num, "fence-outside-text", "a code block at the start of a line must directly follow the text it belongs to (a question, a choice, feedback); here nothing is open, so indent it under its text");
                }
                i = end;
                continue;
            }
            if HEADING.is_match(line) {
                let text = line.trim_start_matches('#').trim().to_string();
                out.push(Element { line: num, end: i + 1, tok: Tok::Heading, text, marker: String::new() });
                i += 1;
                continue;
            }
            let Some((tok, end)) = self.marker(line, num, d) else {
                out.push(Element { line: num, end: i + 1, tok: Tok::Bad, text: String::new(), marker: String::new() });
                // Skip what was meant to continue the bad line.
                i += 1;
                while i < lines.len() && lines[i].starts_with([' ', '\t']) && !lines[i].trim().is_empty() {
                    i += 1;
                }
                continue;
            };
            let marker = line[..end].trim_end_matches([' ', '\t', '\u{a0}']).to_string();
            let mode = match &tok {
                Tok::Kw(k) => k.mode(),
                Tok::Numeric => Mode::Line,
                _ => Mode::Block,
            };
            let (text, next) = match mode {
                Mode::Block => self.gather(i, end, d),
                _ => (line[end..].trim().to_string(), i + 1),
            };
            if mode == Mode::None && !line[end..].trim().is_empty() {
                d.err(num, "value-unexpected", format!("{marker} stands alone; remove the text after it"));
            }
            out.push(Element { line: num, end: next, tok, text, marker });
            i = next;
        }
        out
    }

    /// Classifies a column-0 line, reporting one that is nothing.
    fn marker(&self, line: &str, num: usize, d: &mut Diags) -> Option<(Tok, usize)> {
        if let Some(m) = QUESTION.find(line) {
            return Some((Tok::Question, m.end()));
        }
        if let Some(c) = CHOICE.captures(line) {
            let letter = c[2].chars().next().expect("a letter");
            return Some((Tok::Choice { correct: !c[1].is_empty(), letter }, c[0].len()));
        }
        if let Some(c) = CHECKBOX.captures(line) {
            return Some((Tok::Checkbox { correct: !c[1].trim().is_empty() }, c[0].len()));
        }
        if let Some(m) = NUMERIC.find(line) {
            return Some((Tok::Numeric, m.end()));
        }
        if RULE.is_match(line) {
            return Some((Tok::Kw(Kw::Essay), line.len()));
        }
        if let Some(c) = KEYWORD.captures(line) {
            let word = c[1].split_whitespace().collect::<Vec<_>>().join(" ");
            if let Some(k) = KEYWORDS.iter().find(|k| k.1.eq_ignore_ascii_case(&word)) {
                return Some((Tok::Kw(k.0), c[0].len()));
            }
            let hint = match word.to_lowercase().as_str() {
                "id" => " (did you mean Canvas id:?)".to_string(),
                "quiz title" | "quiz description" | "shuffle answers" | "show correct answers" | "one question at a time" | "can't go back" => {
                    " (quiz settings belong in the front matter; quizmd migrate rewrites a 1.x file)".to_string()
                }
                "answers" => " (did you mean Variants: and Tolerance:?)".to_string(),
                "text title" => " (write Text: and then Title: below it)".to_string(),
                _ => match nearest(&word, KEYWORDS.iter().map(|k| k.1)) {
                    Some(k) => format!(" (did you mean {k}:?)"),
                    None => " (indent the line if it continues the text above)".to_string(),
                },
            };
            d.err(num, "unknown-keyword", format!("unknown keyword {word}:{hint}"));
            return None;
        }
        if MISS_QUESTION.is_match(line) {
            d.err(num, "question-marker", "a question is numbered 1. and an ordering choice is an Order: line; 1) is neither");
        } else if MISS_SPACE.is_match(line) {
            d.err(num, "marker-space", "put a space after the marker");
        } else if MISS_LIST.is_match(line) {
            let rest = line[1..].trim_start();
            if rest.starts_with("[x]") || rest.starts_with("[ ]") || rest.starts_with("[X]") || rest.starts_with("[*]") {
                d.err(num, "list-marker", "a checkbox starts the line: write [x] or [ ] without the list marker before it");
            } else {
                d.err(num, "list-marker", "a list item at the start of a line is not part of the text above; indent it by two spaces or more, or write a choice as a) or [ ]");
            }
        } else if MISS_CHOICE.is_match(line) {
            d.err(num, "choice-marker", "a choice is written a) and the correct one *a)");
        } else {
            d.err(num, "unindented-text", "this line is not a question, an answer or a keyword; indent it by two spaces or more if it continues the text above");
        }
        None
    }

    /// Reads a block: the rest of line `i` after byte `end`, then every
    /// line that is blank, indented, or part of a column-0 code block.
    fn gather(&self, i: usize, end: usize, d: &mut Diags) -> (String, usize) {
        let lines = self.lines;
        let column = expand_tabs(&lines[i][..end]).chars().count();
        let first = lines[i][end..].trim().to_string();
        let mut parts: Vec<Part> = Vec::new();
        let mut j = i + 1;
        let mut last = j;
        let mut fenced: Option<String> = None;
        while j < lines.len() {
            let line = lines[j];
            if line.trim().is_empty() {
                parts.push(Part::Blank);
                j += 1;
                continue;
            }
            if let Some((delim, info)) = fence_open(line) {
                if info == "canvas-item" || info == "item" {
                    break;
                }
                let close = (j + 1..lines.len()).find(|&k| fence_closes(lines[k], &delim));
                let stop = close.map(|k| k + 1).unwrap_or(lines.len());
                if close.is_none() {
                    d.err(j + 1, "fence-unclosed", "this code block is never closed");
                }
                parts.extend(lines[j..stop].iter().map(|l| Part::Raw(l.to_string())));
                j = stop;
                last = j;
                continue;
            }
            let n = indent(line);
            if n == 0 {
                break;
            }
            if n == 1 {
                d.err(j + 1, "indent-one-column", "indent a continuation line by two spaces or more");
            }
            // A code block inside the text, fenced or indented, is as written.
            let inner = line.trim_start();
            match &fenced {
                Some(delim) => {
                    if fence_closes(inner, delim) {
                        fenced = None;
                    }
                }
                None => {
                    if let Some((delim, _)) = fence_open(inner) {
                        fenced = Some(delim);
                    } else if n < column + 4 {
                        if let Some(k) = KEYWORD.captures(inner).and_then(|c| KEYWORDS.iter().find(|k| k.1 == &c[1])) {
                            d.err(j + 1, "keyword-indented", format!("{0}: is indented, so it would be text that students read and not a setting; start the line at the margin, or write {0}\\: if it is text", k.1));
                        }
                    }
                }
            }
            parts.push(Part::Text(n, expand_tabs(line)));
            j += 1;
            last = j;
        }
        let dedent = parts.iter().filter_map(|p| if let Part::Text(n, _) = p { Some(*n) } else { None }).min().unwrap_or(0).min(column);
        let mut text = vec![first];
        for p in &parts[..last - (i + 1)] {
            text.push(match p {
                Part::Blank => String::new(),
                Part::Text(_, s) => s[dedent..].trim_end().to_string(),
                Part::Raw(s) => s.clone(),
            });
        }
        let mut text = text.join("\n").trim_matches('\n').to_string();
        if !self.keep_comments {
            text = strip_comments(&text);
        }
        (text, last)
    }
}

fn describe(e: &Element) -> String {
    match &e.tok {
        Tok::Kw(k) => format!("{}:", k.name()),
        Tok::Numeric => "a numerical answer".to_string(),
        Tok::CanvasItem => "a canvas-item block".to_string(),
        Tok::Heading => "a heading".to_string(),
        _ => "the line above".to_string(),
    }
}

/// Removes HTML comments from Markdown, leaving code alone.
pub fn strip_comments(text: &str) -> String {
    if !text.contains("<!--") {
        return text.to_string();
    }
    let mut out: Vec<String> = Vec::new();
    let mut fence: Option<String> = None;
    let mut in_comment = false;
    for line in text.split('\n') {
        if !in_comment {
            if let Some(delim) = &fence {
                if fence_closes(line.trim_start(), delim) {
                    fence = None;
                }
                out.push(line.to_string());
                continue;
            }
            if let Some((delim, _)) = fence_open(line.trim_start()) {
                fence = Some(delim);
                out.push(line.to_string());
                continue;
            }
        }
        let b = line.as_bytes();
        let find = |from: usize, needle: &[u8]| b[from..].windows(needle.len()).position(|w| w == needle);
        let mut kept: Vec<u8> = Vec::new();
        let mut removed = false;
        let mut i = 0;
        while i < b.len() {
            if in_comment {
                removed = true;
                match find(i, b"-->") {
                    Some(e) => {
                        i += e + 3;
                        in_comment = false;
                    }
                    None => i = b.len(),
                }
            } else if b[i..].starts_with(b"<!--") {
                in_comment = true;
                removed = true;
                i += 4;
            } else if b[i] == b'`' {
                let n = b[i..].iter().take_while(|c| **c == b'`').count();
                let ticks = vec![b'`'; n];
                let close = find(i + n, &ticks).map(|e| i + n + e + n).unwrap_or(i + n);
                kept.extend_from_slice(&b[i..close]);
                i = close;
            } else {
                kept.push(b[i]);
                i += 1;
            }
        }
        let kept = String::from_utf8_lossy(&kept).into_owned();
        if removed {
            if !kept.trim().is_empty() {
                out.push(kept.trim_end().to_string());
            }
        } else {
            out.push(kept);
        }
    }
    out.join("\n").trim_matches('\n').to_string()
}
