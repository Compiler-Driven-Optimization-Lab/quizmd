//! `quizmd lsp`: the language server.
//!
//! It speaks the Language Server Protocol on standard input and output and
//! says what `quizmd check` says, about the text in the editor rather than
//! the file on disk. Whole documents are sent on each change: a quiz is a
//! small file, and checking one takes less time than a keystroke.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lsp_server::{Connection, Message, Notification, Request, Response};
use quizmd::v2;
use quizmd::{Diagnostic, Severity};
use serde_json::{json, Value};

use super::{Common, MessageFormat};

/// What each keyword is for, shown on hover and beside a completion.
const KEYWORDS: &[(&str, &str)] = &[
    ("Description", "The quiz's instructions, shown above its questions. Indented lines continue it."),
    ("Include", "Brings in the questions of a question file: a path from this file, `/a/path` from the root, a pattern (`bank/*.question.md`), or one question by key (`bank/amat.question.md#miss-rate`)."),
    ("Pool", "Starts a pool, named by the text after it: each student gets some of its questions. Close it with `End pool:`."),
    ("Pick", "How many of a pool's questions each student gets."),
    ("Points each", "What each question of a pool is worth."),
    ("End pool", "Ends the pool."),
    ("Text", "A text region: text shown between questions, such as a passage that several questions are about."),
    ("Title", "A short name for the question or text region, shown in question lists."),
    ("Points", "What the question is worth. Without it, the quiz's `default_points`, or 1."),
    ("Key", "A name for the question that stays the same when questions move: lower-case letters, digits and hyphens. `Include:` can pick a question by it, and QTI exports name the item by it."),
    ("Tags", "Labels for the question, separated by commas."),
    ("Canvas id", "The id of the item in Canvas, so that a later upload updates it."),
    ("Shuffle", "`yes` or `no`: whether this question's choices are shuffled, whatever the quiz's `shuffle_answers` says."),
    ("Scoring", "How a question with several right answers gives credit: `all or nothing`, `partial`, or `right minus wrong`."),
    ("Min words", "Essay: the fewest words accepted."),
    ("Max words", "Essay: the most words accepted."),
    ("Word count", "Essay: `yes` shows the student a count of their words."),
    ("Spell check", "Essay: `yes` turns on the spelling checker."),
    ("Rich text", "Essay: `no` gives a plain text box."),
    ("Max files", "Upload: the most files a student may submit."),
    ("True or false", "Makes a true/false question: `true` or `false` is the right answer."),
    ("Answer", "Makes a short answer question. Each `Answer:` line is one accepted answer."),
    ("Essay", "Makes an essay question, graded by hand. Nothing follows the colon."),
    ("Upload", "Makes a file upload question. The file types accepted follow, such as `pdf, zip`; nothing means any."),
    ("Formula", "Makes a formula question: an expression of the `Var:` variables that gives each student's answer."),
    ("Var", "A variable of a formula: `Var: x from 1 to 10`, with `, 2 decimals` for a fraction. Show it in the text as `` `x` ``."),
    ("Variants", "Formula: how many sets of values are generated."),
    ("Tolerance", "Formula: how far an answer may be from the right one, as a number or a percentage (`0.5`, `1%`)."),
    ("Display", "Formula: `scientific` shows answers in scientific notation."),
    ("Match", "Makes a matching question. Each line is `prompt -> answer`."),
    ("Distractor", "An extra, wrong option of a matching or categorization question."),
    ("Category", "Makes a categorization question: starts a category, whose `Item:` lines follow."),
    ("Item", "One thing that belongs in the `Category:` above."),
    ("Order", "Makes an ordering question: each `Order:` line is the next item in the right order."),
    ("Top label", "Ordering: the label at the first end, such as `Fastest`."),
    ("Bottom label", "Ordering: the label at the last end."),
    ("Credit", "Partial credit for the choice above: points (`1 point`) or a percentage (`50%`), the same unit throughout a quiz."),
    ("Feedback", "Directly after a choice: feedback for that choice. Directly after the question's text: general feedback."),
    ("General feedback", "Shown to every student after answering."),
    ("If correct", "Shown to a student who answered correctly."),
    ("If incorrect", "Shown to a student who answered incorrectly."),
    ("Grader notes", "Notes for whoever grades an essay or upload. Students do not see them."),
    ("Solution", "The worked answer, shown with the answers and in an answer key."),
];

const FRONT_MATTER: &[(&str, &str)] = &[
    ("quizmd", "The version of the format the file is written for, such as `\"2.0\"`."),
    ("title", "The quiz's title. Required, unless the first line of the file is a `#` heading."),
    ("description", "The quiz's instructions. A `Description:` line does the same; use one."),
    ("shuffle_answers", "`true` shuffles the choices of every question that does not say `Shuffle: no`."),
    ("show_correct_answers", "`false` keeps the right answers from students after they submit."),
    ("one_question_at_a_time", "`true` shows one question on each page."),
    ("allow_backtracking", "`false` stops students going back to a question."),
    ("default_points", "What a question is worth when it has no `Points:` line. 1 unless set."),
    ("credit", "The unit of `Credit:` lines in this quiz: `points` or `percent`."),
    ("seed", "The seed formula questions generate their values from."),
    ("tags", "Labels given to every question of the quiz."),
    ("vars", "Values for `{{ name }}` in the front matter."),
    ("keep_html_comments", "`true` leaves HTML comments in question text instead of removing them."),
    ("canvas", "Settings only Canvas has: `published`, `due_at`, `unlock_at`, `lock_at`, `points_possible`, `grading_type`, `group`, `outcomes`, `settings`."),
];

const BLANK_MODES: &[(&str, &str)] = &[
    ("exact", "The answer must match exactly, case included. Also how to write an answer that begins with a word and a colon."),
    ("contains", "The answer must contain this text."),
    ("close", "`close N:` accepts an answer within N edits of this one."),
    ("regex", "The answer must match this regular expression."),
    ("select", "A dropdown: options separated by `|`, the right one marked with `*`."),
];

fn doc(table: &'static [(&str, &str)], name: &str) -> Option<(&'static str, &'static str)> {
    table.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).copied()
}

/// What the server knows about a document it has checked.
#[derive(Default)]
struct Checked {
    diagnostics: Vec<Value>,
    symbols: Vec<Value>,
}

struct Server {
    connection: Connection,
    /// The text of each open document, by URI.
    documents: BTreeMap<String, String>,
}

pub fn run() -> Result<(), String> {
    let (connection, threads) = Connection::stdio();
    let capabilities = json!({
        "textDocumentSync": { "openClose": true, "change": 1, "save": { "includeText": false } },
        "documentFormattingProvider": true,
        "hoverProvider": true,
        "documentSymbolProvider": true,
        "codeActionProvider": { "codeActionKinds": ["quickfix"] },
        "completionProvider": { "triggerCharacters": ["["] },
    });
    let (id, _) = connection.initialize_start().map_err(|e| e.to_string())?;
    let answer = json!({ "capabilities": capabilities, "serverInfo": { "name": "quizmd", "version": env!("CARGO_PKG_VERSION") } });
    connection.initialize_finish(id, answer).map_err(|e| e.to_string())?;
    let mut server = Server { connection, documents: BTreeMap::new() };
    server.serve()?;
    drop(server);
    threads.join().map_err(|e| e.to_string())
}

fn path_of(uri: &str) -> Option<PathBuf> {
    url::Url::parse(uri).ok().filter(|u| u.scheme() == "file")?.to_file_path().ok()
}

/// The length of a line as the protocol counts it, in UTF-16 units.
fn width(line: &str) -> usize {
    line.encode_utf16().count()
}

fn range(line: usize, from: usize, to: usize) -> Value {
    json!({ "start": { "line": line, "character": from }, "end": { "line": line, "character": to } })
}

/// The range of a whole line, without its indent. `line` counts from 1,
/// and 0 is a problem with no line, shown on the first.
fn line_range(text: &str, line: usize) -> Value {
    let n = line.saturating_sub(1);
    let src = text.lines().nth(n).unwrap_or("");
    let indent = width(src) - width(src.trim_start());
    range(n, indent, width(src).max(indent + 1))
}

/// Checks a document as `quizmd check` checks a file, from the text given.
fn check(path: &Path, text: &str) -> Checked {
    let name = path.display().to_string();
    let common = Common { root: None, vars: Vec::new(), course_id: None, files: Vec::new(), syntax: "2".into(), message_format: MessageFormat::Human };
    let whole = |severity: Severity, code: &str, message: String| Diagnostic { code: code.into(), severity, file: name.clone(), line: 0, message };
    let mut out = Checked::default();
    let mut found: Vec<Diagnostic> = Vec::new();
    let mut included: Vec<(String, Vec<String>)> = Vec::new();
    match common.place(path) {
        // A file not yet saved, or a project file that cannot be used.
        Err(e) => found.push(whole(Severity::Error, "project", e.0)),
        Ok(place) => {
            let loaded = v2::load(&name, &place.path, text, &place.renderer, &place.options);
            for q in loaded.quiz.questions.iter().filter(|q| q.file.is_empty() && q.line > 0) {
                let first = q.text.lines().next().unwrap_or("").trim();
                let label = if q.title.is_empty() { first.to_string() } else { q.title.clone() };
                let label: String = label.chars().take(80).collect();
                let at = line_range(text, q.line);
                out.symbols.push(json!({
                    "name": if label.is_empty() { format!("line {}", q.line) } else { label },
                    "detail": if q.points > 0.0 { format!("{} pt", q.points) } else { String::new() },
                    "kind": 13,
                    "range": at,
                    "selectionRange": at,
                }));
            }
            let ok = loaded.ok();
            found.extend(loaded.diagnostics);
            included = loaded.included;
            if ok {
                let mut quiz = loaded.quiz;
                if place.options.question_file {
                    quiz.title = place.path.clone();
                }
                if let Err(errors) = quizmd::build_all(quiz, &place.renderer, &name) {
                    found.extend(errors);
                }
            }
        }
    }
    for d in found {
        // What an included file reports is shown on the line that includes it.
        let (line, message) = if d.file == name {
            (d.line, d.message.clone())
        } else {
            let at = text.lines().position(|l| {
                let Some(pattern) = l.strip_prefix("Include:").map(str::trim) else { return false };
                let path = pattern.split('#').next().unwrap_or(pattern);
                d.file.ends_with(path.trim_start_matches(['/', '.'])) || included.iter().any(|(p, files)| p == pattern && files.contains(&d.file))
            });
            (at.map_or(0, |i| i + 1), format!("{}:{}: {}", d.file, d.line, d.message))
        };
        out.diagnostics.push(json!({
            "range": line_range(text, line),
            "severity": if d.severity == Severity::Error { 1 } else { 2 },
            "code": d.code,
            "source": "quizmd",
            "message": message,
        }));
    }
    out
}

/// Where in a file the cursor is, for completion and hover.
enum Spot {
    FrontMatter,
    /// Inside `[[`, before any colon.
    Blank,
    /// At the margin, where a keyword may start.
    Margin,
    Elsewhere,
}

fn spot(text: &str, line: usize, character: usize) -> Spot {
    let lines: Vec<&str> = text.lines().collect();
    let current = lines.get(line).copied().unwrap_or("");
    // The cursor, as a byte offset of the line.
    let mut units = 0;
    let at = current.char_indices().find(|(_, c)| { let here = units >= character; units += c.len_utf16(); here }).map_or(current.len(), |(i, _)| i);
    let before = &current[..at];
    if lines.first().is_some_and(|l| l.starts_with("---")) {
        let close = lines.iter().skip(1).position(|l| l.trim_end() == "---").map(|i| i + 1);
        if line > 0 && close.is_none_or(|c| line < c) {
            return Spot::FrontMatter;
        }
    }
    if let Some(open) = before.rfind("[[") {
        let inside = &before[open + 2..];
        if !inside.contains("]]") && !inside.contains(':') && !inside.contains('|') {
            return Spot::Blank;
        }
    }
    if !before.is_empty() && !before.contains(':') && before.chars().all(|c| c.is_ascii_alphabetic() || c == ' ') && !before.starts_with(' ') {
        return Spot::Margin;
    }
    if before.is_empty() {
        return Spot::Margin;
    }
    Spot::Elsewhere
}

fn completion(text: &str, line: usize, character: usize) -> Value {
    let words = v2::vocabulary();
    let item = |label: &str, insert: String, kind: u32, detail: &str| json!({ "label": label, "insertText": insert, "kind": kind, "documentation": { "kind": "markdown", "value": detail } });
    let items: Vec<Value> = match spot(text, line, character) {
        Spot::FrontMatter => {
            let indented = text.lines().nth(line).is_some_and(|l| l.starts_with(' '));
            if indented {
                words.canvas.iter().map(|k| item(k, format!("{k}: "), 10, "A Canvas setting, under `canvas:`.")).collect()
            } else {
                words.front_matter.iter().map(|k| item(k, format!("{k}: "), 10, doc(FRONT_MATTER, k).map_or("", |d| d.1))).collect()
            }
        }
        Spot::Blank => words.blank_modes.iter().map(|m| item(m, if *m == "close" { "close 1: ".into() } else { format!("{m}: ") }, 14, doc(BLANK_MODES, m).map_or("", |d| d.1))).collect(),
        Spot::Margin => words
            .keywords
            .iter()
            .map(|(k, takes)| item(&format!("{k}:"), if *takes { format!("{k}: ") } else { format!("{k}:") }, 14, doc(KEYWORDS, k).map_or("", |d| d.1)))
            .collect(),
        Spot::Elsewhere => Vec::new(),
    };
    json!(items)
}

fn hover(text: &str, line: usize, character: usize) -> Value {
    let Some(current) = text.lines().nth(line) else { return Value::Null };
    let found = match spot(text, line, 0) {
        Spot::FrontMatter => current.split_once(':').and_then(|(k, _)| doc(FRONT_MATTER, k.trim())).map(|(k, d)| (format!("{k}:"), d, width(current.split(':').next().unwrap_or("")))),
        _ if current.starts_with(' ') => None,
        _ => current.split_once(':').and_then(|(k, _)| doc(KEYWORDS, k)).map(|(k, d)| (format!("{k}:"), d, k.len())),
    };
    match found {
        // Only over the keyword itself, not the text after it.
        Some((name, text, end)) if character <= end => json!({ "contents": { "kind": "markdown", "value": format!("**`{name}`** — {text}") }, "range": range(line, 0, end) }),
        _ => Value::Null,
    }
}

/// The fix a diagnostic names: `unknown keyword Feedbak: (did you mean Feedback:?)`.
fn fixes(uri: &str, text: &str, diagnostics: &[Value]) -> Value {
    let mut out = Vec::new();
    for d in diagnostics {
        let message = d["message"].as_str().unwrap_or("");
        let (Some(wrong), Some(right)) = (
            message.strip_prefix("unknown keyword ").and_then(|m| m.split_once(": (").map(|(w, _)| w)),
            message.split_once("(did you mean ").and_then(|(_, m)| m.split_once(":?)").map(|(r, _)| r)),
        ) else {
            continue;
        };
        let line = d["range"]["start"]["line"].as_u64().unwrap_or(0) as usize;
        if !text.lines().nth(line).is_some_and(|l| l.starts_with(wrong)) {
            continue;
        }
        out.push(json!({
            "title": format!("Change to {right}:"),
            "kind": "quickfix",
            "diagnostics": [d],
            "isPreferred": true,
            "edit": { "changes": { uri: [{ "range": range(line, 0, width(wrong)), "newText": right }] } },
        }));
    }
    json!(out)
}

impl Server {
    fn send(&self, message: Message) -> Result<(), String> {
        self.connection.sender.send(message).map_err(|e| e.to_string())
    }

    fn publish(&self, uri: &str) -> Result<(), String> {
        let diagnostics = match (path_of(uri), self.documents.get(uri)) {
            (Some(path), Some(text)) => check(&path, text).diagnostics,
            _ => Vec::new(),
        };
        self.send(Message::Notification(Notification::new("textDocument/publishDiagnostics".into(), json!({ "uri": uri, "diagnostics": diagnostics }))))
    }

    fn serve(&mut self) -> Result<(), String> {
        while let Ok(message) = self.connection.receiver.recv() {
            match message {
                Message::Request(request) => {
                    if self.connection.handle_shutdown(&request).map_err(|e| e.to_string())? {
                        return Ok(());
                    }
                    let answer = self.answer(&request);
                    self.send(Message::Response(Response::new_ok(request.id, answer)))?;
                }
                Message::Notification(n) => self.notified(&n)?,
                Message::Response(_) => {}
            }
        }
        Ok(())
    }

    fn notified(&mut self, n: &Notification) -> Result<(), String> {
        let uri = n.params["textDocument"]["uri"].as_str().unwrap_or("").to_string();
        match n.method.as_str() {
            "textDocument/didOpen" => {
                self.documents.insert(uri.clone(), n.params["textDocument"]["text"].as_str().unwrap_or("").to_string());
                self.publish(&uri)
            }
            "textDocument/didChange" => {
                // Whole documents are asked for, so the last change is the text.
                if let Some(text) = n.params["contentChanges"].as_array().and_then(|c| c.last()).and_then(|c| c["text"].as_str()) {
                    self.documents.insert(uri.clone(), text.to_string());
                }
                self.publish(&uri)
            }
            // A saved file may be one that other open quizzes include.
            "textDocument/didSave" => self.documents.keys().cloned().collect::<Vec<_>>().iter().try_for_each(|uri| self.publish(uri)),
            "textDocument/didClose" => {
                self.documents.remove(&uri);
                self.send(Message::Notification(Notification::new("textDocument/publishDiagnostics".into(), json!({ "uri": uri, "diagnostics": [] }))))
            }
            _ => Ok(()),
        }
    }

    fn answer(&self, request: &Request) -> Value {
        let p = &request.params;
        let uri = p["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(text) = self.documents.get(uri) else { return Value::Null };
        let line = p["position"]["line"].as_u64().unwrap_or(0) as usize;
        let character = p["position"]["character"].as_u64().unwrap_or(0) as usize;
        match request.method.as_str() {
            "textDocument/formatting" => match v2::fmt::format(uri, text) {
                Ok(new) if new != *text => {
                    let lines = text.split('\n').count();
                    json!([{ "range": { "start": { "line": 0, "character": 0 }, "end": { "line": lines, "character": 0 } }, "newText": new }])
                }
                // Nothing to change, or a file with errors, which is left alone.
                _ => json!([]),
            },
            "textDocument/completion" => completion(text, line, character),
            "textDocument/hover" => hover(text, line, character),
            "textDocument/documentSymbol" => path_of(uri).map_or(json!([]), |path| json!(check(&path, text).symbols)),
            "textDocument/codeAction" => fixes(uri, text, p["context"]["diagnostics"].as_array().map_or(&[], Vec::as_slice)),
            _ => Value::Null,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every word the format has is explained, and nothing else is.
    #[test]
    fn the_tables_are_the_vocabulary() {
        let words = v2::vocabulary();
        let names = |table: &[(&'static str, &'static str)]| table.iter().map(|k| k.0).collect::<Vec<_>>();
        let mut keywords: Vec<&str> = words.keywords.iter().map(|k| k.0).collect();
        let mut documented = names(KEYWORDS);
        keywords.sort();
        documented.sort();
        assert_eq!(keywords, documented);
        assert_eq!(words.front_matter.to_vec(), names(FRONT_MATTER));
        assert_eq!(words.blank_modes.to_vec(), names(BLANK_MODES));
    }

    #[test]
    fn where_the_cursor_is() {
        let text = "---\ntitle: T\n---\n\n1.  A [[\nFee\n    more\n";
        assert!(matches!(spot(text, 1, 0), Spot::FrontMatter));
        assert!(matches!(spot(text, 4, 8), Spot::Blank));
        assert!(matches!(spot(text, 5, 3), Spot::Margin));
        assert!(matches!(spot(text, 6, 8), Spot::Elsewhere));
    }
}
