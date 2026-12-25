//! Pieces of question text that Markdown must not see: inline `$math$` and
//! `[[blanks]]`.

use std::sync::LazyLock;

use regex::Regex;

use crate::error::{Error, Result};
use crate::gofmt::html_escape;
use crate::parse::Answer;

/// A piece of question text hidden from Markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Span {
    /// LaTeX math; otherwise a `[[blank]]`.
    pub math: bool,
    /// The inner text.
    pub text: String,
    /// Whether a blank directly follows a letter or a digit, as the index
    /// in `m[[1]]` does.
    pub glued: bool,
}

thread_local! {
    /// Whether text indented as a code block is left alone, as 2.0 has
    /// it. The 1.x syntax reads math and blanks there, as its reference does.
    pub(crate) static INDENTED_CODE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

static LIST_ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:[-+*]|\d{1,9}[.)])(?:[ \t]|$)").unwrap());

/// A placeholder survives Markdown untouched; `restore` swaps it back.
fn placeholder(i: usize) -> String {
    format!("QZXSPAN{i}X")
}

static PLACEHOLDER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"QZXSPAN(\d+)X").unwrap());

/// Replaces inline math (`$...$`, as text2qti finds it) and `[[blanks]]`
/// outside code and HTML comments with placeholders.
pub(crate) fn protect(md: &str) -> (String, Vec<Span>) {
    let mut out: Vec<u8> = Vec::with_capacity(md.len());
    let mut spans = Vec::new();
    let mut fence = String::new();
    // An indented code block: four columns or more, after a blank line,
    // and not inside a list, where such a line continues an item.
    let skip_code = INDENTED_CODE.get();
    let (mut after_blank, mut in_code, mut in_list) = (true, false, false);
    for line in md.split_inclusive('\n') {
        let trimmed = line.trim_start_matches([' ', '\t']);
        if skip_code && fence.is_empty() {
            let columns = crate::v2::lex::expand_tabs(line).chars().take_while(|c| *c == ' ').count();
            if trimmed.trim().is_empty() {
                after_blank = true;
                out.extend_from_slice(line.as_bytes());
                continue;
            }
            if columns >= 4 && !in_list && (after_blank || in_code) {
                in_code = true;
                after_blank = false;
                out.extend_from_slice(line.as_bytes());
                continue;
            }
            in_code = false;
            if LIST_ITEM.is_match(trimmed) {
                in_list = true;
            } else if columns == 0 && after_blank {
                in_list = false;
            }
            after_blank = false;
        }
        if !fence.is_empty() {
            out.extend_from_slice(line.as_bytes());
            let mark = fence.chars().next().expect("non-empty");
            if trimmed.starts_with(&fence) && trimmed.trim_start_matches(mark).trim().is_empty() {
                fence.clear();
            }
            continue;
        }
        let f = fence_delim(trimmed);
        if !f.is_empty() {
            fence = f;
            out.extend_from_slice(line.as_bytes());
            continue;
        }
        scan_line(line.as_bytes(), &mut out, &mut spans);
    }
    (String::from_utf8(out).expect("bytes are copied in order"), spans)
}

fn fence_delim(s: &str) -> String {
    for c in ['`', '~'] {
        let n = s.len() - s.trim_start_matches(c).len();
        if n >= 3 {
            return c.to_string().repeat(n);
        }
    }
    String::new()
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn run_len(s: &[u8], c: u8) -> usize {
    s.iter().take_while(|b| **b == c).count()
}

fn scan_line(line: &[u8], out: &mut Vec<u8>, spans: &mut Vec<Span>) {
    let mut add = |out: &mut Vec<u8>, math: bool, text: &[u8]| {
        let glued = !math && out.last().is_some_and(|c| c.is_ascii_alphanumeric() || *c >= 0x80);
        out.extend_from_slice(placeholder(spans.len()).as_bytes());
        spans.push(Span { math, text: String::from_utf8_lossy(text).into_owned(), glued });
    };
    let mut i = 0;
    while i < line.len() {
        let c = line[i];
        let rest = &line[i..];
        if c == b'\\' && i + 1 < line.len() {
            out.extend_from_slice(&line[i..i + 2]);
            i += 2;
            continue;
        }
        if c == b'`' {
            let n = run_len(rest, b'`');
            if let Some(end) = closing_ticks(line, i + n, n) {
                out.extend_from_slice(&line[i..end + n]);
                i = end + n;
            } else {
                out.extend_from_slice(&line[i..i + n]);
                i += n;
            }
            continue;
        }
        if rest.starts_with(b"<!--") {
            if let Some(end) = find(rest, b"-->") {
                out.extend_from_slice(&rest[..end + 3]);
                i += end + 3;
                continue;
            }
        } else if rest.starts_with(b"[[") {
            if let Some(mut end) = find(&rest[2..], b"]]") {
                // A blank ends at the first ]] that no ] follows.
                while rest.get(2 + end + 2) == Some(&b']') {
                    end += 1;
                }
                add(out, false, &rest[2..2 + end]);
                i += end + 4;
                continue;
            }
        } else if c == b'$' {
            if let Some(end) = closing_dollar(line, i) {
                add(out, true, &line[i + 1..end]);
                i = end + 1;
                continue;
            }
            if rest.starts_with(b"$$") {
                // text2qti skips runs of $ rather than reading math.
                let n = run_len(rest, b'$');
                out.extend_from_slice(&rest[..n]);
                i += n;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
}

/// The index of the run of `n` backticks closing code opened before `from`.
fn closing_ticks(line: &[u8], from: usize, n: usize) -> Option<usize> {
    let delim = vec![b'`'; n];
    let mut j = from;
    while j < line.len() {
        let k = j + find(&line[j..], &delim)?;
        let after = k + n;
        if after < line.len() && line[after] == b'`' {
            j = after + run_len(&line[after..], b'`');
            continue;
        }
        return Some(k);
    }
    None
}

/// The index of the `$` closing math opened at `i`: the opening `$` is
/// followed by a non-space, the closing one preceded by a non-space and not
/// followed by another `$`, with no unescaped `$` between.
fn closing_dollar(line: &[u8], i: usize) -> Option<usize> {
    if i + 1 >= line.len() || b" \t\n$".contains(&line[i + 1]) {
        return None;
    }
    let mut j = i + 1;
    while j < line.len() {
        match line[j] {
            b'\\' => j += 1,
            b'\n' => return None,
            b'$' => {
                if b" \t".contains(&line[j - 1]) || (j + 1 < line.len() && line[j + 1] == b'$') {
                    return None;
                }
                return Some(j);
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// Replaces placeholders in rendered HTML.
pub(crate) fn restore(html: &str, spans: &[Span], mut render: impl FnMut(&Span) -> String) -> String {
    PLACEHOLDER_RE
        .replace_all(html, |m: &regex::Captures| match m[1].parse::<usize>().ok().and_then(|i| spans.get(i)) {
            Some(s) => render(s),
            None => m[0].to_string(),
        })
        .into_owned()
}

pub(crate) fn find_blanks(md: &str) -> Vec<Span> {
    protect(md).1.into_iter().filter(|s| !s.math).collect()
}

/// Renders LaTeX the way Canvas's equation editor does.
pub(crate) fn equation(latex: &str) -> String {
    let esc = html_escape(latex);
    let src = format!("/equation_images/{}?scale=1", uri_component(&uri_component(latex)));
    format!(r#"<img class="equation_image" title="{esc}" src="{src}" alt="LaTeX: {esc}" data-equation-content="{esc}" data-ignore-a11y-check="">"#)
}

/// Escapes like JavaScript's `encodeURIComponent`.
fn uri_component(s: &str) -> String {
    let mut out = String::new();
    for c in s.bytes() {
        if c.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&c) {
            out.push(c as char);
        } else {
            out.push_str(&format!("%{c:02X}"));
        }
    }
    out
}

/// How a blank's answer is matched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BlankKind {
    Exact,
    Close,
    Contains,
    Regex,
    Select,
}

/// A parsed `[[...]]` specification.
#[derive(Debug, Clone)]
pub(crate) struct Blank {
    pub kind: BlankKind,
    pub answer: String,
    pub distance: i64,
    /// Select.
    pub choices: Vec<Answer>,
    /// What stands for the answer where a person reads it, when the
    /// answer itself is a pattern; empty for the answer.
    pub display: String,
    /// Every accepted answer (2.0), as written.
    pub accepted: Vec<String>,
}

impl Blank {
    pub fn new(kind: BlankKind, answer: impl Into<String>) -> Self {
        Blank { kind, answer: answer.into(), distance: 0, choices: Vec::new(), display: String::new(), accepted: Vec::new() }
    }
}

pub(crate) fn parse_blank(text: &str) -> Result<Blank> {
    let text = text.trim();
    if let Some((prefix, rest)) = text.split_once(':') {
        let rest = rest.trim();
        let p = prefix.trim();
        if p == "contains" {
            return Ok(Blank::new(BlankKind::Contains, rest));
        }
        if p == "regex" {
            Regex::new(rest).map_err(|e| Error::new(format!("[[regex: {rest}]]: {e}")))?;
            return Ok(Blank::new(BlankKind::Regex, rest));
        }
        if p == "select" {
            let mut b = Blank::new(BlankKind::Select, "");
            for c in rest.split('|') {
                let c = c.trim();
                let correct = c.starts_with('*');
                b.choices.push(Answer { text: c.strip_prefix('*').unwrap_or(c).trim().to_string(), correct, feedback: String::new() });
            }
            if b.choices.len() < 2 || b.choices.iter().filter(|c| c.correct).count() != 1 {
                return Err(Error::new(format!("[[select: {rest}]] needs two or more choices, one marked *")));
            }
            return Ok(b);
        }
        if let Some(d) = p.strip_prefix('~') {
            let distance = d.parse::<i64>().ok().filter(|d| *d >= 1).ok_or_else(|| Error::new(format!("[[{text}]]: ~ needs a positive edit distance")))?;
            let mut b = Blank::new(BlankKind::Close, rest);
            b.distance = distance;
            return Ok(b);
        }
    }
    if text.is_empty() {
        return Err(Error::new("empty [[]] blank"));
    }
    Ok(Blank::new(BlankKind::Exact, text))
}

/// A pattern that matches any of `answers`, each as written but without
/// regard to case or to space around it. It uses only what both Canvas's
/// regular expressions and XML Schema patterns have.
pub(crate) fn any_of_pattern(answers: &[String]) -> String {
    let alt = |a: &String| -> String {
        let mut b = String::new();
        for c in a.chars() {
            let (lower, upper) = (c.to_lowercase().to_string(), c.to_uppercase().to_string());
            if r"\.+*?()|[]{}^$-".contains(c) {
                b.push('\\');
                b.push(c);
            } else if lower != upper && lower.chars().count() == 1 && upper.chars().count() == 1 {
                b.push_str(&format!("[{lower}{upper}]"));
            } else {
                b.push(c);
            }
        }
        b
    };
    format!(r"^\s*(?:{})\s*$", answers.iter().map(alt).collect::<Vec<_>>().join("|"))
}

/// Splits at each `|` that no backslash precedes; `\|` is a bar.
fn split_bars(s: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'|') {
            chars.next();
            parts.last_mut().expect("one part").push('|');
        } else if c == '|' {
            parts.push(String::new());
        } else {
            parts.last_mut().expect("one part").push(c);
        }
    }
    parts.iter().map(|p| p.trim().to_string()).collect()
}

pub(crate) const BLANK_MODES: &[&str] = &["exact", "contains", "close", "regex", "select"];

/// Reads the inside of a 2.0 `[[...]]`. An error is a diagnostic code and
/// its message.
pub(crate) fn parse_blank2(text: &str) -> std::result::Result<Blank, (&'static str, String)> {
    let text = text.trim();
    if text.is_empty() {
        return Err(("blank-empty", r"an empty [[ ]] blank; write the answer inside, or \[[ for a literal [[".into()));
    }
    // A mode is named before a colon. A known one needs no space after
    // it; any other word is a mode only with the space, so that an
    // answer such as std::move or a:b is itself.
    let mode = text
        .split_once(':')
        .filter(|(p, rest)| rest.is_empty() || rest.starts_with(' ') || (BLANK_MODES.contains(&p.split_whitespace().next().unwrap_or("")) && !rest.starts_with(':')))
        .map(|(p, rest)| (p.trim(), rest.trim()));
    if let Some((p, rest)) = mode {
        let word = p.split_whitespace().next().unwrap_or("");
        let known = BLANK_MODES.contains(&word) && (p == word || word == "close");
        if known && rest.is_empty() {
            return Err(("blank-empty", format!("[[{text}]] has no answer after {p}:")));
        }
        let one = |kind: BlankKind| {
            let mut b = Blank::new(kind, rest);
            b.accepted = vec![rest.to_string()];
            b
        };
        match (known, word) {
            (true, "exact") => return Ok(one(BlankKind::Exact)),
            (true, "contains") => return Ok(one(BlankKind::Contains)),
            (true, "regex") => {
                Regex::new(rest).map_err(|e| ("blank-regex", format!("[[regex: {rest}]]: {}", e.to_string().lines().last().unwrap_or("invalid").trim())))?;
                return Ok(one(BlankKind::Regex));
            }
            (true, "select") => {
                let mut b = Blank::new(BlankKind::Select, "");
                for c in split_bars(rest) {
                    let correct = c.starts_with('*');
                    b.choices.push(Answer { text: c.strip_prefix('*').unwrap_or(&c).trim().to_string(), correct, feedback: String::new() });
                }
                if b.choices.len() < 2 || b.choices.iter().filter(|c| c.correct).count() != 1 || b.choices.iter().any(|c| c.text.is_empty()) {
                    return Err(("blank-select", format!("[[select: {rest}]] needs two or more options separated by |, exactly one marked *")));
                }
                return Ok(b);
            }
            (true, "close") => {
                let distance = p["close".len()..].trim().parse::<i64>().ok().filter(|d| *d >= 1);
                let Some(distance) = distance else {
                    return Err(("blank-mode", format!("[[{text}]]: close needs an edit distance, as in [[close 2: {rest}]]")));
                };
                let mut b = one(BlankKind::Close);
                b.distance = distance;
                return Ok(b);
            }
            _ => {}
        }
        let single = !p.is_empty() && p.chars().all(|c| c.is_ascii_alphabetic());
        if single {
            let hint = match BLANK_MODES.iter().find(|m| crate::diag::distance(&p.to_lowercase(), m) <= 1) {
                Some(m) => format!("did you mean {m}:?"),
                None => format!("the modes are {}", BLANK_MODES.join(", ")),
            };
            return Err(("blank-mode", format!("[[{text}]]: {p}: is not a mode; {hint} (write [[exact: {text}]] if the answer really starts with {p}:)")));
        }
    }
    let answers = split_bars(text);
    if answers.len() > 1 && answers.iter().any(|a| a.starts_with('*')) {
        return Err(("blank-select", format!(r"[[{text}]] marks an alternative with *, as a dropdown does; write [[select: {text}]] for a dropdown, or \* for an answer that starts with a star")));
    }
    if answers.iter().any(|a| a.is_empty()) {
        return Err(("blank-empty", format!(r"[[{text}]] has an empty alternative; write \| for a literal bar")));
    }
    let mut b = if answers.len() == 1 {
        Blank::new(BlankKind::Exact, answers[0].clone())
    } else {
        let mut b = Blank::new(BlankKind::Regex, any_of_pattern(&answers));
        b.display = answers[0].clone();
        b
    };
    b.accepted = answers;
    Ok(b)
}
