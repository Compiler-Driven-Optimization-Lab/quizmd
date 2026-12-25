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
    ("Shuffle", "A boolean (`yes` or `no`): whether this question's choices are shuffled, whatever the quiz's `shuffle_answers` says."),
    ("Scoring", "How a question with several right answers gives credit: `partial` (the default) or `all-or-nothing`."),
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
        "completionProvider": { "triggerCharacters": ["[", "/"] },
        "foldingRangeProvider": true,
        "definitionProvider": true,
        "renameProvider": { "prepareProvider": true },
        "semanticTokensProvider": { "legend": { "tokenTypes": TOKEN_TYPES, "tokenModifiers": [] }, "full": true },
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

fn common() -> Common {
    Common { root: None, vars: Vec::new(), course_id: None, files: Vec::new(), syntax: "2".into(), message_format: MessageFormat::Human }
}

/// Checks a document as `quizmd check` checks a file, from the text given.
fn check(path: &Path, text: &str) -> Checked {
    let name = path.display().to_string();
    let common = common();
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
    /// After `Include:`, where a path goes; the column the path starts at.
    Include(usize),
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
    if let Some(path) = before.strip_prefix("Include:") {
        return Spot::Include(width(before) - width(path.trim_start()));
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

fn completion(path: Option<&Path>, text: &str, line: usize, character: usize) -> Value {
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
        Spot::Include(from) => path
            .and_then(|path| common().place(path).ok())
            .map(|place| {
                project_files(&place.root)
                    .iter()
                    .filter(|f| quizmd::is_question_file(&f.to_string_lossy()) && Some(f.as_path()) != path.and_then(|p| p.canonicalize().ok()).as_deref())
                    .filter_map(|f| f.strip_prefix(&place.root).ok().map(|rel| format!("/{}", rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))))
                    .map(|rel| json!({ "label": rel, "kind": 17, "textEdit": { "range": range(line, from, character), "newText": rel } }))
                    .collect()
            })
            .unwrap_or_default(),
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
                    let response = match self.answer(&request) {
                        Ok(answer) => Response::new_ok(request.id, answer),
                        // -32602: the request was understood and cannot be done as asked.
                        Err(message) => Response::new_err(request.id, -32602, message),
                    };
                    self.send(Message::Response(response))?;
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

    fn answer(&self, request: &Request) -> Result<Value, String> {
        let p = &request.params;
        let uri = p["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(text) = self.documents.get(uri) else { return Ok(Value::Null) };
        let path = path_of(uri);
        let line = p["position"]["line"].as_u64().unwrap_or(0) as usize;
        let character = p["position"]["character"].as_u64().unwrap_or(0) as usize;
        Ok(match request.method.as_str() {
            "textDocument/semanticTokens/full" => json!({ "data": encode(&tokens(text)) }),
            "textDocument/foldingRange" => json!(folds(text)),
            "textDocument/definition" => path.as_deref().map_or(Value::Null, |path| definition(path, text, line)),
            "textDocument/prepareRename" => key_at(text, line).map_or(Value::Null, |(from, key)| range(line, from, from + width(key))),
            "textDocument/rename" => match path.as_deref() {
                Some(path) => self.rename(path, uri, text, line, p["newName"].as_str().unwrap_or(""))?,
                None => Value::Null,
            },
            "textDocument/formatting" => match v2::fmt::format(uri, text) {
                Ok(new) if new != *text => {
                    let lines = text.split('\n').count();
                    json!([{ "range": { "start": { "line": 0, "character": 0 }, "end": { "line": lines, "character": 0 } }, "newText": new }])
                }
                // Nothing to change, or a file with errors, which is left alone.
                _ => json!([]),
            },
            "textDocument/completion" => completion(path.as_deref(), text, line, character),
            "textDocument/hover" => hover(text, line, character),
            "textDocument/documentSymbol" => path_of(uri).map_or(json!([]), |path| json!(check(&path, text).symbols)),
            "textDocument/codeAction" => fixes(uri, text, p["context"]["diagnostics"].as_array().map_or(&[], Vec::as_slice)),
            _ => Value::Null,
        })
    }

    /// Renames the key on a line, here and in every `Include:` of the
    /// project that picks the question by it.
    fn rename(&self, path: &Path, uri: &str, text: &str, line: usize, new: &str) -> Result<Value, String> {
        let Some((from, old)) = key_at(text, line) else { return Err("only a Key: can be renamed; put the cursor on its line".into()) };
        if new.is_empty() || !new.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return Err(format!("a key is lower-case letters, digits and hyphens, which {new:?} is not"));
        }
        let mut changes = serde_json::Map::new();
        changes.insert(uri.to_string(), json!([{ "range": range(line, from, from + width(old)), "newText": new }]));
        let (Ok(place), Ok(this)) = (common().place(path), path.canonicalize()) else { return Ok(json!({ "changes": changes })) };
        for file in project_files(&place.root) {
            let Ok(other) = url::Url::from_file_path(&file) else { continue };
            // What is open is read as it stands in the editor.
            let open = self.documents.iter().find(|(u, _)| path_of(u).and_then(|p| p.canonicalize().ok()).as_deref() == Some(file.as_path()));
            let (other, source) = match open {
                Some((u, t)) => (u.clone(), t.clone()),
                None => (other.to_string(), std::fs::read_to_string(&file).unwrap_or_default()),
            };
            let mut edits = Vec::new();
            for (n, l) in source.lines().enumerate() {
                let Some(pattern) = l.strip_prefix("Include:").map(str::trim) else { continue };
                let Some((_, key)) = pattern.rsplit_once('#') else { continue };
                if key == old && included(&place.root, &file, pattern).iter().any(|f| f.canonicalize().ok().as_deref() == Some(this.as_path())) {
                    let at = width(l.trim_end()) - width(key);
                    edits.push(json!({ "range": range(n, at, at + width(key)), "newText": new }));
                }
            }
            if !edits.is_empty() && other != uri {
                changes.insert(other, json!(edits));
            }
        }
        Ok(json!({ "changes": changes }))
    }
}

/// The kinds of token the server colours, in the protocol's own names so
/// that every theme has a colour for them.
const TOKEN_TYPES: &[&str] = &["keyword", "number", "string", "comment", "operator", "property", "variable", "enumMember"];
const KEYWORD: u32 = 0;
const NUMBER: u32 = 1;
const STRING: u32 = 2;
const COMMENT: u32 = 3;
const OPERATOR: u32 = 4;
const PROPERTY: u32 = 5;
const VARIABLE: u32 = 6;
const MARKER: u32 = 7;

/// The tokens of a document: line, then start and length in UTF-16 units,
/// then the kind. Text itself is left to the editor's Markdown.
fn tokens(text: &str) -> Vec<(usize, usize, usize, u32)> {
    let words = v2::vocabulary();
    let mut out = Vec::new();
    let (mut front, mut comment, mut fence): (bool, bool, Option<String>) = (false, false, None);
    for (i, l) in text.lines().enumerate() {
        // Byte offsets of the line, pushed as UTF-16 ones.
        let mut push = |from: usize, to: usize, kind: u32| {
            if to > from {
                out.push((i, width(&l[..from]), width(&l[from..to]), kind));
            }
        };
        if i == 0 && l.starts_with("---") {
            front = true;
            continue;
        }
        if front {
            if l.trim_end() == "---" {
                front = false;
            } else if let Some((key, _)) = l.split_once(':') {
                let name = key.trim_start();
                if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    push(key.len() - name.len(), key.len(), PROPERTY);
                }
            }
            continue;
        }
        let trimmed = l.trim();
        if let Some(mark) = &fence {
            if trimmed.starts_with(mark.as_str()) && trimmed.chars().all(|c| mark.starts_with(c)) {
                fence = None;
            }
            continue;
        }
        if !comment && (trimmed.starts_with("```") || trimmed.starts_with("~~~")) {
            let c = trimmed.chars().next().unwrap_or('`');
            fence = Some(trimmed.chars().take_while(|x| *x == c).collect());
            continue;
        }
        // Comments first; the rest of the line is read up to the first.
        let started_in_comment = comment;
        let mut code = l.len();
        let mut at = 0;
        loop {
            if comment {
                let end = l[at..].find("-->").map_or(l.len(), |e| at + e + 3);
                push(at, end, COMMENT);
                comment = end == l.len() && !l[at..].contains("-->");
                at = end;
                if comment {
                    break;
                }
            } else if let Some(open) = l[at..].find("<!--") {
                code = code.min(at + open);
                comment = true;
                at += open;
            } else {
                break;
            }
        }
        if started_in_comment {
            continue;
        }
        let l2 = &l[..code];
        let mut inline_from = 0;
        if !l2.starts_with(' ') {
            let bytes = l2.as_bytes();
            let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
            let star = usize::from(bytes.first() == Some(&b'*'));
            if let Some((key, _)) = l2.split_once(':').filter(|(k, _)| words.keywords.iter().any(|w| w.0.eq_ignore_ascii_case(k))) {
                push(0, key.len(), KEYWORD);
                inline_from = key.len() + 1;
            } else if digits > 0 && bytes.get(digits) == Some(&b'.') && bytes.get(digits + 1).is_none_or(|b| *b == b' ') {
                push(0, digits + 1, NUMBER);
                inline_from = digits + 1;
            } else if bytes.get(star).is_some_and(u8::is_ascii_alphabetic) && bytes.get(star + 1) == Some(&b')') && bytes.get(star + 2).is_none_or(|b| *b == b' ') {
                push(0, star, OPERATOR);
                push(star, star + 2, MARKER);
                inline_from = star + 2;
            } else if bytes.len() >= 3 && bytes[0] == b'[' && matches!(bytes[1], b' ' | b'x' | b'X') && bytes[2] == b']' && bytes.get(3).is_none_or(|b| *b == b' ') {
                push(0, 3, if bytes[1] == b' ' { MARKER } else { OPERATOR });
                inline_from = 3;
            } else if bytes.first() == Some(&b'=') && bytes.get(1).is_none_or(|b| *b == b' ') {
                push(0, 1, OPERATOR);
                let value = l2[1..].trim();
                let start = l2.len() - l2[1..].trim_start().len();
                push(start, start + value.len(), NUMBER);
                continue;
            }
        }
        // Blanks and variables, wherever text is.
        let mut at = inline_from.min(l2.len());
        while let Some(found) = l2[at..].find("[[").map(|x| (x, true)).into_iter().chain(l2[at..].find("{{").map(|x| (x, false))).min() {
            let open = at + found.0;
            let close = if found.1 { "]]" } else { "}}" };
            let Some(end) = l2[open + 2..].find(close).map(|e| open + 2 + e) else { break };
            if open > 0 && l2.as_bytes()[open - 1] == b'\\' {
                at = open + 2;
                continue;
            }
            if found.1 {
                push(open, open + 2, OPERATOR);
                let inner = &l2[open + 2..end];
                let mode = inner.split_once(':').map(|(m, _)| m).filter(|m| {
                    let m = m.trim();
                    words.blank_modes.contains(&m) || m.strip_prefix("close ").is_some_and(|n| n.trim().parse::<u32>().is_ok())
                });
                let from = match mode {
                    Some(m) => {
                        push(open + 2, open + 2 + m.len(), KEYWORD);
                        open + 2 + m.len() + 1
                    }
                    None => open + 2,
                };
                push(from, end, STRING);
                push(end, end + 2, OPERATOR);
            } else {
                push(open, end + 2, VARIABLE);
            }
            at = end + 2;
        }
    }
    out.sort();
    out
}

/// The protocol's form of the tokens: each relative to the one before.
fn encode(tokens: &[(usize, usize, usize, u32)]) -> Vec<u32> {
    let mut data = Vec::with_capacity(tokens.len() * 5);
    let (mut line, mut start) = (0, 0);
    for &(l, s, len, kind) in tokens {
        if l != line {
            start = 0;
        }
        data.extend([(l - line) as u32, (s - start) as u32, len as u32, kind, 0]);
        (line, start) = (l, s);
    }
    data
}

/// What folds: the front matter, each question with what follows it, and
/// each pool.
fn folds(text: &str) -> Vec<Value> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut fold = |from: usize, mut to: usize| {
        while to > from && lines[to].trim().is_empty() {
            to -= 1;
        }
        if to > from {
            out.push(json!({ "startLine": from, "endLine": to }));
        }
    };
    let is_question = |l: &str| {
        let digits = l.bytes().take_while(u8::is_ascii_digit).count();
        (digits > 0 && l[digits..].starts_with('.')) || l.starts_with("Text:")
    };
    let breaks = |l: &str| is_question(l) || ["Pool:", "End pool:", "Include:", "#"].iter().any(|k| l.starts_with(k));
    let (mut open, mut pool, mut start) = (None, None, 0);
    if lines.first().is_some_and(|l| l.starts_with("---")) {
        if let Some(close) = lines.iter().skip(1).position(|l| l.trim_end() == "---") {
            fold(0, close + 1);
            start = close + 2;
        }
    }
    for (i, l) in lines.iter().enumerate().skip(start) {
        if breaks(l) {
            if let Some(from) = open.take() {
                fold(from, i - 1);
            }
        }
        if is_question(l) {
            open = Some(i);
        } else if l.starts_with("Pool:") {
            pool = Some(i);
        } else if l.starts_with("End pool:") {
            if let Some(from) = pool.take() {
                fold(from, i);
            }
        }
    }
    if let Some(from) = open {
        fold(from, lines.len() - 1);
    }
    out
}

/// The key on a line that is `Key: name`: where it starts, and the name.
fn key_at(text: &str, line: usize) -> Option<(usize, &str)> {
    let l = text.lines().nth(line)?;
    let value = l.strip_prefix("Key:")?;
    let key = value.trim();
    (!key.is_empty()).then(|| (width(l) - width(value.trim_start()), key))
}

/// Every quiz and question file of a project.
fn project_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut dirs = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = dirs.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let (path, name) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
            if path.is_dir() {
                // Not what a build or a package manager leaves behind.
                if depth < 8 && !name.starts_with('.') && name != "target" && name != "node_modules" {
                    dirs.push((path, depth + 1));
                }
            } else if (name.ends_with(".quiz.md") || name.ends_with(".question.md")) && out.len() < 5000 {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// The files an `Include:` in `file` names: one, or those a `*` matches.
fn included(root: &Path, file: &Path, pattern: &str) -> Vec<PathBuf> {
    let path = pattern.split('#').next().unwrap_or(pattern).trim();
    let full = match path.strip_prefix('/') {
        Some(rest) => root.join(rest),
        None => file.parent().unwrap_or(root).join(path),
    };
    let name = full.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !name.contains('*') {
        return if full.is_file() { vec![full] } else { Vec::new() };
    }
    let parts: Vec<&str> = name.split('*').collect();
    let matches = |n: &str| {
        let Some(mut rest) = n.strip_prefix(parts[0]) else { return false };
        for (k, part) in parts.iter().enumerate().skip(1) {
            if k == parts.len() - 1 {
                return rest.ends_with(part);
            }
            match rest.find(part) {
                Some(at) => rest = &rest[at + part.len()..],
                None => return false,
            }
        }
        true
    };
    let mut out: Vec<PathBuf> = std::fs::read_dir(full.parent().unwrap_or(root))
        .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.is_file() && p.file_name().is_some_and(|n| matches(&n.to_string_lossy()))).collect())
        .unwrap_or_default();
    out.sort();
    out
}

/// Where an `Include:` line leads: its file, at the question it picks.
fn definition(path: &Path, text: &str, line: usize) -> Value {
    let Some(pattern) = text.lines().nth(line).and_then(|l| l.strip_prefix("Include:")).map(str::trim) else { return Value::Null };
    let Ok(place) = common().place(path) else { return Value::Null };
    let key = pattern.split_once('#').map(|(_, k)| k);
    let places: Vec<Value> = included(&place.root, path, pattern)
        .iter()
        .filter_map(|file| {
            let at = key
                .and_then(|key| std::fs::read_to_string(file).ok()?.lines().position(|l| l.strip_prefix("Key:").is_some_and(|k| k.trim() == key)))
                .unwrap_or(0);
            Some(json!({ "uri": url::Url::from_file_path(file).ok()?.to_string(), "range": range(at, 0, 0) }))
        })
        .collect();
    json!(places)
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
