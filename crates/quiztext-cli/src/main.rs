//! `quiztext`: text quizzes to QTI packages.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use quiztext::model::File;
use quiztext::qti::{self, Version};
use quiztext::{MarkdownRenderer, StaticLinks};

#[derive(Parser)]
#[command(
    name = "quiztext",
    version,
    about = "Turn text quizzes (name.quiz.md) into QTI packages",
    long_about = "Work with text quizzes: quizzes written as name.quiz.md in the plain-text format of \
text2qti (https://github.com/gpoore/text2qti), with extensions for fill in multiple blanks, formula, \
matching, categorization and ordering questions and more. Include: lines bring in the questions of \
question files (name.question.md), by their path from the root directory (-C)."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write a quiz as a QTI package (a zip), for Canvas or other systems
    #[command(long_about = "Write a quiz, a text quiz (.md) or a structured one (.yml), as a QTI content package.\n\n\
By default the package is QTI 1.2 as Canvas writes it when exporting a New Quiz, which Canvas imports \
back as a New Quiz. --qti-version 2.1 writes IMS QTI 2.1 instead, for other assessment systems.\n\n\
What a version cannot express is not an error: the package is still written, and each thing left out \
or approximated is printed as a warning. A question whose type the version has no form for (a hot \
spot question, say) is left out with such a warning; --strict makes that a failure instead.")]
    Qti {
        /// The quiz: name.quiz.md, or a structured name.quiz.yml
        quiz: PathBuf,
        /// The zip file to write
        #[arg(short, long, value_name = "FILE")]
        output: PathBuf,
        /// QTI version: 1.2 (Canvas) or 2.1
        #[arg(long = "qti-version", value_name = "VERSION", default_value = "1.2")]
        qti_version: String,
        /// Make relative links and images absolute under this address, such as https://canvas.example.edu
        #[arg(long, value_name = "URL", default_value = "")]
        base_url: String,
        /// Fail, writing nothing, if any question has to be left out of the package
        #[arg(long)]
        strict: bool,
        #[command(flatten)]
        render: RenderArgs,
    },
    /// Print the structured quiz (YAML) a text quiz compiles to
    Build {
        /// The quiz: name.quiz.md
        quiz: PathBuf,
        /// Write to FILE instead of standard output
        #[arg(short, long, value_name = "FILE")]
        output: Option<PathBuf>,
        #[command(flatten)]
        render: RenderArgs,
    },
    /// Check that text quizzes and question files compile
    Check {
        /// Quizzes (name.quiz.md) and question files (name.question.md)
        #[arg(value_name = "FILE", required = true)]
        paths: Vec<PathBuf>,
        #[command(flatten)]
        render: RenderArgs,
    },
}

#[derive(Args)]
struct RenderArgs {
    /// The root directory that Include: paths are relative to
    #[arg(short = 'C', long = "root", value_name = "DIR", default_value = ".")]
    root: PathBuf,
    /// The Canvas course ID, for page:slug links
    #[arg(long, value_name = "ID", default_value = "")]
    course_id: String,
    /// A file alias for file:NAME links and images; may be repeated
    #[arg(long = "file", value_name = "NAME=URL")]
    files: Vec<String>,
    /// A value for {{ .Vars.NAME }} in front matter; may be repeated
    #[arg(long = "var", value_name = "NAME=VALUE")]
    vars: Vec<String>,
}

impl RenderArgs {
    fn renderer(&self) -> Result<MarkdownRenderer, String> {
        let pairs = |flag: &str, list: &[String]| -> Result<BTreeMap<String, String>, String> {
            list.iter()
                .map(|s| s.split_once('=').map(|(k, v)| (k.to_string(), v.to_string())).ok_or_else(|| format!("--{flag} takes NAME=VALUE, not {s:?}")))
                .collect()
        };
        let links = StaticLinks { course_id: self.course_id.clone(), files: pairs("file", &self.files)? };
        Ok(MarkdownRenderer::new(&self.root).with_links(links).with_vars(pairs("var", &self.vars)?))
    }
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "md")
}

fn load(path: &Path, r: &MarkdownRenderer) -> Result<File, String> {
    let src = read(path)?;
    let quiz = if is_markdown(path) { quiztext::compile(&src, r) } else { File::from_yaml(&src) };
    quiz.map_err(|e| format!("{}: {e}", path.display()))
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Qti { quiz, output, qti_version, base_url, strict, render } => {
            let version: Version = qti_version.parse().map_err(|_| format!("--qti-version is 1.2 or 2.1, not {qti_version:?}"))?;
            let f = load(&quiz, &render.renderer()?)?;
            let package = qti::export(&f, version, &qti::Options { base_url }).map_err(|e| format!("{}: {e}", quiz.display()))?;
            for d in &package.diagnostics {
                eprintln!("warning: {}: {d}", quiz.display());
            }
            let omitted = package.omitted().count();
            if strict && omitted > 0 {
                return Err(format!("{}: {omitted} item(s) cannot be written as {version}; nothing was written (--strict)", quiz.display()));
            }
            let file = fs::File::create(&output).map_err(|e| format!("{}: {e}", output.display()))?;
            package.zip(file).map_err(|e| format!("{}: {e}", output.display()))
        }
        Command::Build { quiz, output, render } => {
            let yaml = load(&quiz, &render.renderer()?)?.to_yaml().map_err(|e| e.to_string())?;
            match output {
                Some(path) => fs::write(&path, yaml).map_err(|e| format!("{}: {e}", path.display())),
                None => std::io::stdout().write_all(yaml.as_bytes()).map_err(|e| e.to_string()),
            }
        }
        Command::Check { paths, render } => {
            let r = render.renderer()?;
            let mut failed = Vec::new();
            for file in &paths {
                match check(file, &r) {
                    Ok(n) => println!("{}: ok ({n} question{})", file.display(), if n == 1 { "" } else { "s" }),
                    Err(e) => failed.push(format!("{}: {e}", file.display())),
                }
            }
            if failed.is_empty() {
                Ok(())
            } else {
                Err(failed.join("\n"))
            }
        }
    }
}

/// Compiles a quiz or a question file and counts its questions.
fn check(file: &Path, r: &MarkdownRenderer) -> Result<usize, String> {
    let src = read(file)?;
    let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let quiz = if quiztext::is_question_file(name) {
        let mut q = quiztext::parse_questions(&src).map_err(|e| e.to_string())?;
        q.title = name.to_string();
        q
    } else {
        quiztext::parse(&src).map_err(|e| e.to_string())?
    };
    quiztext::build(quiz, r).map(|f| f.items.len()).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    /// clap checks its argument definitions only when a command runs.
    #[test]
    fn arguments_are_consistent() {
        super::Cli::command().debug_assert();
    }
}
