//! The command, end to end: what it prints, writes and exits with.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn quizmd(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_quizmd")).current_dir(dir).args(args).output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn write(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

const QUIZ: &str = "---\ntitle: Caches\n---\n\n1.  Which level is closest to the core?\n*a) L1\nb)  DRAM\n";

#[test]
fn check_exit_codes_and_messages() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "good.quiz.md", QUIZ);
    write(dir.path(), "bad.quiz.md", "---\ntitle: Bad\n---\n\n1.  One choice?\n*a) L1\n");
    let out = quizmd(dir.path(), &["check", "good.quiz.md"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stderr), "good.quiz.md: ok (1 item, 1 point)\n");

    let out = quizmd(dir.path(), &["check", "good.quiz.md", "bad.quiz.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("bad.quiz.md:5: error[choice-count]"), "{}", text(&out.stderr));

    let out = quizmd(dir.path(), &["check", "--message-format", "json", "bad.quiz.md"]);
    let line = text(&out.stdout);
    let d: serde_json::Value = serde_json::from_str(line.lines().next().unwrap()).unwrap();
    assert_eq!((d["code"].as_str(), d["line"].as_u64(), d["severity"].as_str()), (Some("choice-count"), Some(5), Some("error")));

    let out = quizmd(dir.path(), &["check", "missing.quiz.md"]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn project_file_marks_the_root_and_gives_variables() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "quizmd.toml", "[vars]\nterm = \"Fall\"\n");
    write(dir.path(), "bank/one.question.md", "1.  From the bank?\nKey: banked\nTrue or false: true\n");
    write(dir.path(), "quizzes/week1/q.quiz.md", "---\ntitle: \"{{ term }} quiz\"\n---\n\nInclude: /bank/one.question.md\n");
    // From any directory: the root is found from the quiz, not from here.
    for (cwd, path) in [(dir.path().to_path_buf(), "quizzes/week1/q.quiz.md"), (dir.path().join("quizzes/week1"), "q.quiz.md")] {
        let out = quizmd(&cwd, &["export", path, "--to", "json"]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["title"], "Fall quiz");
        assert_eq!(json["items"][0]["key"], "banked");
    }
    // --var wins over the project file.
    let out = quizmd(dir.path(), &["export", "quizzes/week1/q.quiz.md", "--to", "json", "--var", "term=Winter"]);
    assert!(text(&out.stdout).contains("Winter quiz"));
    // Without the project file, / is the quiz's own directory.
    fs::remove_file(dir.path().join("quizmd.toml")).unwrap();
    let out = quizmd(dir.path(), &["check", "quizzes/week1/q.quiz.md"]);
    assert_eq!(out.status.code(), Some(1));
    let err = text(&out.stderr);
    assert!(err.contains("error[unknown-variable]") && err.contains("error[include-not-found]"), "{err}");
}

#[test]
fn export_writes_packages_and_strict_refuses() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "q.quiz.md", &format!("{QUIZ}\nPool: Extra\n2.  Yes?\nTrue or false: true\n\n3.  No?\nTrue or false: false\nEnd pool:\n"));
    for format in ["qti-1.2", "qti-2.1"] {
        let out = quizmd(dir.path(), &["export", "q.quiz.md", "--to", format, "-o", "out.zip"]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        assert_eq!(&fs::read(dir.path().join("out.zip")).unwrap()[..2], b"PK");
        assert_eq!(text(&out.stderr).contains("warning[pool-unsupported]"), format == "qti-1.2");
        fs::remove_file(dir.path().join("out.zip")).unwrap();
    }
    let out = quizmd(dir.path(), &["export", "q.quiz.md", "--to", "qti-1.2", "-o", "out.zip", "--strict"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!dir.path().join("out.zip").exists());
    // A package is not written to a terminal or a pipe.
    assert_eq!(quizmd(dir.path(), &["export", "q.quiz.md", "--to", "qti-2.1"]).status.code(), Some(2));
    for format in ["html", "typst", "latex", "canvas-yaml"] {
        // How a format looks is asked only of the formats that are looked at.
        let shown = format != "canvas-yaml";
        let out = quizmd(dir.path(), &["export", "q.quiz.md", "--to", format, "--solutions"]);
        assert_eq!(out.status.code(), Some(if shown { 0 } else { 2 }), "{format}: {}", text(&out.stderr));
        let out = quizmd(dir.path(), &["export", "q.quiz.md", "--to", format]);
        assert_eq!(out.status.code(), Some(0), "{format}: {}", text(&out.stderr));
        assert!(text(&out.stdout).contains("Which level is closest to the core?"), "{format}");
    }
}

#[test]
fn migrate_then_fmt() {
    let dir = tempfile::tempdir().unwrap();
    let old = "Quiz title: Old\n\nPoints: 2\n1.  Which?\n*a) L1\n... Yes.\nb) DRAM\n\n2. Explain.\n____\n! Look for the dirty bit.\n";
    write(dir.path(), "old.quiz.md", old);
    // A 1.x file is not a 2.0 file, and the message says what to run.
    let out = quizmd(dir.path(), &["check", "old.quiz.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(quizmd(dir.path(), &["check", "--syntax", "1", "old.quiz.md"]).status.code(), Some(0));

    let out = quizmd(dir.path(), &["migrate", "old.quiz.md"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(fs::read_to_string(dir.path().join("old.quiz.md")).unwrap(), old, "without --write the file is untouched");
    let new = text(&out.stdout);
    assert!(new.contains("title: Old") && new.contains("Points: 2") && new.contains("Feedback: Yes.") && new.contains("Grader notes: Look for the dirty bit."), "{new}");

    assert_eq!(quizmd(dir.path(), &["migrate", "--write", "old.quiz.md"]).status.code(), Some(0));
    assert_eq!(quizmd(dir.path(), &["check", "old.quiz.md"]).status.code(), Some(0));
    quizmd(dir.path(), &["fmt", "--write", "old.quiz.md"]);
    assert_eq!(quizmd(dir.path(), &["fmt", "--check", "old.quiz.md"]).status.code(), Some(0));
    write(dir.path(), "messy.quiz.md", "---\ntitle: Messy\n---\n7. Which?\n*c) L1\na) DRAM\n");
    assert_eq!(quizmd(dir.path(), &["fmt", "--check", "messy.quiz.md"]).status.code(), Some(1));
    let out = quizmd(dir.path(), &["fmt", "messy.quiz.md"]);
    assert!(text(&out.stdout).contains("1.  Which?\n*a) L1\nb)  DRAM\n"), "{}", text(&out.stdout));
}

#[test]
fn schema_is_json() {
    let dir = tempfile::tempdir().unwrap();
    let out = quizmd(dir.path(), &["schema"]);
    assert!(serde_json::from_slice::<serde_json::Value>(&out.stdout).is_ok());
}

#[test]
fn strict_refuses_anything_left_out() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "u.quiz.md", "---\ntitle: T\n---\n\n1.  Upload it.\nUpload: pdf\n");
    let out = quizmd(dir.path(), &["export", "u.quiz.md", "--to", "qti-2.1", "-o", "u.zip"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stderr).contains("warning[upload-limit-dropped]"));
    fs::remove_file(dir.path().join("u.zip")).unwrap();
    let out = quizmd(dir.path(), &["export", "u.quiz.md", "--to", "qti-2.1", "-o", "u.zip", "--strict"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!dir.path().join("u.zip").exists());
}

#[test]
fn dash_is_standard_output() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "q.quiz.md", QUIZ);
    let out = quizmd(dir.path(), &["export", "q.quiz.md", "--to", "json", "-o", "-"]);
    assert!(serde_json::from_slice::<serde_json::Value>(&out.stdout).is_ok());
    let out = quizmd(dir.path(), &["export", "q.quiz.md", "--to", "qti-2.1", "-o", "-"]);
    assert_eq!(&out.stdout[..2], b"PK");
    assert!(!dir.path().join("-").exists());
}

#[test]
fn migrate_leaves_a_2_0_file_alone() {
    let dir = tempfile::tempdir().unwrap();
    let new = "---\ntitle: T\n---\n\n1.  Which?\nPoints: 2\n*a) L1\nb)  L2\n\n2.  Next?\n*a) x\nb)  y\n";
    write(dir.path(), "new.quiz.md", new);
    let out = quizmd(dir.path(), &["migrate", "--write", "new.quiz.md"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stderr).contains("already in the 2.0 syntax"));
    assert_eq!(fs::read_to_string(dir.path().join("new.quiz.md")).unwrap(), new);
}

/// An error that only one format meets names the file and exits 1.
#[test]
fn export_errors_are_diagnostics() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "s.quiz.md", "---\ntitle: T\n---\n\n1.  Short?\nAnswer: a\nSolution: see [x](file:nope)\n");
    let out = quizmd(dir.path(), &["export", "s.quiz.md", "--to", "html", "--solutions"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("s.quiz.md: error[link]"), "{}", text(&out.stderr));
}

#[cfg(unix)]
#[test]
fn an_include_does_not_follow_a_link_out_of_the_root() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "outside/o.question.md", "1.  Outside\nAnswer: x\n");
    write(dir.path(), "root/quizmd.toml", "");
    write(dir.path(), "root/q.quiz.md", "---\ntitle: T\n---\n\nInclude: bank/link.question.md\n");
    fs::create_dir_all(dir.path().join("root/bank")).unwrap();
    std::os::unix::fs::symlink(dir.path().join("outside/o.question.md"), dir.path().join("root/bank/link.question.md")).unwrap();
    let out = quizmd(dir.path(), &["check", "root/q.quiz.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("error[path-outside-root]"), "{}", text(&out.stderr));
    // A link that stays inside the root is an ordinary file.
    write(dir.path(), "root/real/r.question.md", "1.  Inside\nAnswer: x\n");
    fs::remove_file(dir.path().join("root/bank/link.question.md")).unwrap();
    std::os::unix::fs::symlink(dir.path().join("root/real/r.question.md"), dir.path().join("root/bank/link.question.md")).unwrap();
    assert_eq!(quizmd(dir.path(), &["check", "root/q.quiz.md"]).status.code(), Some(0));
}

/// Compilation goes on past a mistake: every question's are reported.
#[test]
fn compile_errors_are_gathered() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "a.quiz.md", "---\ntitle: T\n---\n\n1.  See [x](file:nope)\n*a) x [[b]]\nb)  y\n\n2.  Fine\n*a) x\nb)  y\n\n3.  See [x](file:gone)\nAnswer: a\n");
    let out = quizmd(dir.path(), &["check", "a.quiz.md"]);
    assert_eq!(out.status.code(), Some(1));
    let err = text(&out.stderr);
    for want in ["a.quiz.md:5: error[link]", "a.quiz.md:5: error[blank-misplaced]", "a.quiz.md:13: error[link]"] {
        assert!(err.contains(want), "{want} in {err}");
    }
}

/// Styles, fields, a seed and templates, from the command line and from
/// the project file.
#[test]
fn presentation() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "q.quiz.md", QUIZ);
    write(dir.path(), "quizmd.toml", "quizmd = \"2.0\"\n[export]\nstyle = \"exam\"\n[export.fields]\ncourse = \"CS 101\"\n[export.html]\ncss = \"own.css\"\n");
    write(dir.path(), "own.css", "h1 { color: teal }\n");
    let out = quizmd(dir.path(), &["export", "q.quiz.md", "--to", "html", "--field", "term=Fall"]);
    let html = text(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    for want in ["style-exam", "CS 101", "Fall", "color: teal"] {
        assert!(html.contains(want), "{want}");
    }
    // The command line wins over the project file.
    let out = quizmd(dir.path(), &["export", "q.quiz.md", "--to", "typst", "--style", "compact", "--seed", "3"]);
    assert!(text(&out.stdout).contains("style: compact") && text(&out.stdout).contains("\"version\": \"3\""));
    // A template printed, saved and named gives the same export.
    for (format, file) in [("typst", "own.typ"), ("latex", "own.tex"), ("html", "own.html")] {
        let template = quizmd(dir.path(), &["template", "--to", format, "--style", "exam"]);
        assert_eq!(template.status.code(), Some(0));
        fs::write(dir.path().join(file), &template.stdout).unwrap();
        let built_in = quizmd(dir.path(), &["export", "q.quiz.md", "--to", format]);
        let own = quizmd(dir.path(), &["export", "q.quiz.md", "--to", format, "--template", file]);
        assert_eq!(text(&built_in.stdout), text(&own.stdout), "{format}");
    }
    assert!(text(&quizmd(dir.path(), &["template", "--to", "css", "--style", "exam"]).stdout).contains(".student"));
    // A project file for a later quizmd says so.
    write(dir.path(), "quizmd.toml", "quizmd = \"2.9\"\nnew_key = 1\n");
    let out = quizmd(dir.path(), &["check", "q.quiz.md"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("written for quizmd 2.9"), "{}", text(&out.stderr));
}

/// What the documentation pass found: a formula's percent tolerance in
/// QTI 2.1, the count limit of an upload, images in included files, and
/// TeX's other spelling of a backslash.
#[test]
fn exports_of_included_images_formulas_and_math() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "quizmd.toml", "");
    write(dir.path(), "bank/one.question.md", "1.  See ![fig](img/y.png) and ![r](/bank/img/y.png)\nAnswer: a\n");
    write(
        dir.path(),
        "quizzes/m.quiz.md",
        "---\ntitle: M\n---\n\nInclude: /bank/one.question.md\n\n2.  Own ![o](o.png) $^^5cinput{/etc/hostname}$\nAnswer: b\n\n3.  Twice `a`?\nFormula: a * 2\nVar: a from 1 to 5\nTolerance: 1%\n\n4.  Up\nUpload: pdf\nMax files: 2\n",
    );
    let latex = text(&quizmd(dir.path(), &["export", "quizzes/m.quiz.md", "--to", "latex"]).stdout);
    assert_eq!(latex.matches("{../bank/img/y.png}").count(), 2, "{latex}");
    assert!(latex.contains("{o.png}") && !latex.contains("$^^5c"), "{latex}");
    let typst = text(&quizmd(dir.path(), &["export", "quizzes/m.quiz.md", "--to", "typst"]).stdout);
    assert_eq!(typst.matches("#image(\"../bank/img/y.png\"").count(), 2, "{typst}");
    let html = text(&quizmd(dir.path(), &["export", "quizzes/m.quiz.md", "--to", "html"]).stdout);
    assert_eq!(html.matches("src=\"../bank/img/y.png\"").count(), 2, "{html}");
    assert!(html.contains("src=\"o.png\""));

    let out = quizmd(dir.path(), &["export", "quizzes/m.quiz.md", "--to", "qti-2.1", "-o", "m.zip"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stderr).contains("the number of uploads is not limited in QTI"), "{}", text(&out.stderr));
    let mut zip = zip::ZipArchive::new(fs::File::open(dir.path().join("m.zip")).unwrap()).unwrap();
    let mut item = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("items/item-3.xml").unwrap(), &mut item).unwrap();
    let flat: String = item.split_whitespace().collect::<Vec<_>>().join("");
    assert!(flat.contains(r#"<equaltoleranceMode="relative"tolerance="11"><variableidentifier="ANSWER"/><variableidentifier="RESPONSE"/></equal>"#), "{item}");

    // What is not a quiz, and what a format has no use for, is said.
    assert_eq!(quizmd(dir.path(), &["export", "bank/one.question.md", "--to", "html"]).status.code(), Some(2));
    assert_eq!(quizmd(dir.path(), &["export", "quizzes/m.quiz.md", "--to", "html", "--base-url", "https://x.example"]).status.code(), Some(2));
    write(dir.path(), "quizmd.toml", "[export]\nstyle = \"fancy\"\n");
    assert_eq!(quizmd(dir.path(), &["check", "quizzes/m.quiz.md"]).status.code(), Some(2));
}

/// One editor session with `quizmd lsp`: open a quiz with mistakes, ask for
/// the fix, completion, hover, the outline and formatting, and leave.
#[test]
fn language_server_session() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::process::{Command, Stdio};

    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "bank/b.question.md", "1.  Inc?\nFeedbak: x\nAnswer: a\n");
    let text = "---\ntitle: T\n---\n\nInclude: bank/b.question.md\n\n1.  Which é?\n*a) x\nb)  y\nFeedbak: no\n\n2.  Fill [[\nPoi\n";
    write(dir.path(), "q.quiz.md", text);
    let uri = format!("file://{}", dir.path().canonicalize().unwrap().join("q.quiz.md").display());

    let mut child = Command::new(env!("CARGO_BIN_EXE_quizmd")).arg("lsp").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut to = child.stdin.take().unwrap();
    let mut from = BufReader::new(child.stdout.take().unwrap());
    let mut send = |m: serde_json::Value| {
        let body = m.to_string();
        write!(to, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        to.flush().unwrap();
    };
    let mut recv = || {
        let mut length = 0;
        loop {
            let mut line = String::new();
            from.read_line(&mut line).unwrap();
            if line.trim().is_empty() {
                break;
            }
            if let Some(n) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                length = n.trim().parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        from.read_exact(&mut body).unwrap();
        serde_json::from_slice::<serde_json::Value>(&body).unwrap()
    };
    macro_rules! ask {
        ($id:expr, $method:expr, $params:expr) => {{
            send(serde_json::json!({"jsonrpc": "2.0", "id": $id, "method": $method, "params": $params}));
            loop {
                let m = recv();
                if m["id"] == $id {
                    break m["result"].clone();
                }
            }
        }};
    }
    let init = ask!(1, "initialize", serde_json::json!({"capabilities": {}}));
    assert_eq!(init["serverInfo"]["name"], "quizmd");
    send(serde_json::json!({"jsonrpc": "2.0", "method": "initialized", "params": {}}));
    send(serde_json::json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument": {"uri": uri, "languageId": "quizmd", "version": 1, "text": text}}}));
    let published = recv();
    let found = published["params"]["diagnostics"].as_array().unwrap().clone();
    let at = |code: &str, line: u64| found.iter().any(|d| d["code"] == code && d["range"]["start"]["line"] == line);
    assert!(at("unknown-keyword", 9), "{found:?}");
    // What the included file reports is on the line that includes it.
    assert!(found.iter().any(|d| d["range"]["start"]["line"] == 4 && d["message"].as_str().unwrap().starts_with("bank/b.question.md:2: ")), "{found:?}");

    let td = serde_json::json!({"uri": uri});
    let fix = ask!(2, "textDocument/codeAction", serde_json::json!({"textDocument": td, "range": found[0]["range"], "context": {"diagnostics": found}}));
    assert_eq!(fix[0]["edit"]["changes"][&uri][0]["newText"], "Feedback", "{fix}");
    let labels = |v: &serde_json::Value| v.as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let keywords = ask!(3, "textDocument/completion", serde_json::json!({"textDocument": td, "position": {"line": 12, "character": 3}}));
    assert!(labels(&keywords).contains(&"Points:".to_string()));
    let modes = ask!(4, "textDocument/completion", serde_json::json!({"textDocument": td, "position": {"line": 11, "character": 11}}));
    assert_eq!(labels(&modes), ["exact", "contains", "close", "regex", "select"]);
    let keys = ask!(5, "textDocument/completion", serde_json::json!({"textDocument": td, "position": {"line": 1, "character": 0}}));
    assert!(labels(&keys).contains(&"shuffle_answers".to_string()));
    let hover = ask!(6, "textDocument/hover", serde_json::json!({"textDocument": td, "position": {"line": 4, "character": 2}}));
    assert!(hover["contents"]["value"].as_str().unwrap().starts_with("**`Include:`**"), "{hover}");
    let outline = ask!(7, "textDocument/documentSymbol", serde_json::json!({"textDocument": td}));
    assert_eq!(outline[0]["name"], "Which é?");
    assert_eq!(outline[0]["range"]["start"]["line"], 6);

    // Highlighting: the first token is the front matter's key, a property.
    let tokens = ask!(20, "textDocument/semanticTokens/full", serde_json::json!({"textDocument": td}));
    assert_eq!(tokens["data"].as_array().unwrap()[..5], serde_json::json!([1, 0, 5, 5, 0]).as_array().unwrap()[..]);
    let folds = ask!(21, "textDocument/foldingRange", serde_json::json!({"textDocument": td}));
    assert!(folds.as_array().unwrap().contains(&serde_json::json!({"startLine": 6, "endLine": 9})), "{folds}");
    let target = ask!(22, "textDocument/definition", serde_json::json!({"textDocument": td, "position": {"line": 4, "character": 3}}));
    assert!(target[0]["uri"].as_str().unwrap().ends_with("/bank/b.question.md"), "{target}");

    // A key is renamed where it is written and where an Include: picks it.
    write(dir.path(), "quizmd.toml", "");
    write(dir.path(), "bank/k.question.md", "1.  Keyed?\nKey: old-key\nAnswer: a\n");
    write(dir.path(), "user.quiz.md", "---\ntitle: U\n---\n\nInclude: bank/k.question.md#old-key\n");
    let key_uri = format!("file://{}", dir.path().canonicalize().unwrap().join("bank/k.question.md").display());
    send(serde_json::json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument": {"uri": key_uri, "languageId": "quizmd", "version": 1, "text": "1.  Keyed?\nKey: old-key\nAnswer: a\n"}}}));
    recv();
    let renamed = ask!(23, "textDocument/rename", serde_json::json!({"textDocument": {"uri": key_uri}, "position": {"line": 1, "character": 6}, "newName": "new-key"}));
    let changes = renamed["changes"].as_object().unwrap();
    assert_eq!(changes.len(), 2, "{renamed}");
    assert!(changes.iter().all(|(_, edits)| edits[0]["newText"] == "new-key"));
    assert!(changes.keys().any(|u| u.ends_with("/user.quiz.md")));

    let untidy = "---\ntitle: T\n---\n\n1. Which?\n*a) x\nb) y\n";
    send(serde_json::json!({"jsonrpc": "2.0", "method": "textDocument/didChange", "params": {"textDocument": {"uri": uri, "version": 2}, "contentChanges": [{"text": untidy}]}}));
    assert_eq!(recv()["params"]["diagnostics"], serde_json::json!([]));
    let edits = ask!(8, "textDocument/formatting", serde_json::json!({"textDocument": td, "options": {"tabSize": 4, "insertSpaces": true}}));
    assert_eq!(edits[0]["newText"], "---\ntitle: T\n---\n\n1.  Which?\n*a) x\nb)  y\n");

    ask!(9, "shutdown", serde_json::Value::Null);
    send(serde_json::json!({"jsonrpc": "2.0", "method": "exit"}));
    assert!(child.wait().unwrap().success());
}

/// The skill an agent is given is the one in the repository, and the quiz
/// it shows as valid is valid.
#[test]
fn the_agent_skill_teaches_a_valid_quiz() {
    let dir = tempfile::tempdir().unwrap();
    let skill = text(&quizmd(dir.path(), &["skill"]).stdout);
    let kept = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../agents/skills/quizmd/SKILL.md")).unwrap();
    assert_eq!(skill, kept, "agents/skills/quizmd/SKILL.md and crates/quizmd-cli/src/skill.md differ: copy one to the other");
    assert!(skill.starts_with("---\nname: quizmd\ndescription: "));
    let quiz: Vec<&str> = skill.lines().skip_while(|l| *l != "```text").skip(1).take_while(|l| *l != "```").collect();
    write(dir.path(), "all.quiz.md", &(quiz.join("\n") + "\n"));
    let out = quizmd(dir.path(), &["check", "--message-format", "json", "all.quiz.md"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
    assert!(out.stdout.is_empty(), "the example has warnings: {}", text(&out.stdout));
    let out = quizmd(dir.path(), &["fmt", "--check", "all.quiz.md"]);
    assert_eq!(out.status.code(), Some(0), "the example is not in the canonical layout");
}
