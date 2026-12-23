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
        let out = quizmd(dir.path(), &["export", "q.quiz.md", "--to", format, "--solutions"]);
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
