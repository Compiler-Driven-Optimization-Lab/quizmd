//! `quizmd`: quizzes written as text, checked, formatted and exported.

mod lsp;

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use quizmd::model::File;
use quizmd::project::Project;
use quizmd::qti::{self, Version};
use quizmd::v2::{self, Loaded, Options};
use quizmd::{export, Diagnostic, MarkdownRenderer, Quiz, Severity, StaticLinks};

#[derive(Parser)]
#[command(
    name = "quizmd",
    version,
    about = "Quizzes written as text: check, format and export them",
    long_about = "Work with quizzes written as text (name.quiz.md) in the quizmd 2.0 format, and with the \
question files (name.question.md) they include.\n\n\
The root directory, which a path that starts with / is relative to, is the nearest directory from the \
quiz upward that holds a quizmd.toml, or else the quiz's own directory; -C names it outright.\n\n\
Exit status: 0 when all is well, 1 when a quiz has errors, 2 when quizmd could not run as asked."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Target {
    /// QTI 1.2 as Canvas reads it (a zip)
    #[value(name = "qti-1.2")]
    Qti12,
    /// IMS QTI 2.1 (a zip)
    #[value(name = "qti-2.1")]
    Qti21,
    /// The quiz as the Canvas New Quizzes API describes it
    CanvasYaml,
    /// The quiz as parsed (the neutral model; unstable in 2.0)
    Json,
    /// A page for preview and print
    Html,
    /// A paper exam, as Typst source
    Typst,
    /// A paper exam, as LaTeX source
    Latex,
}

impl Target {
    fn name(self) -> &'static str {
        match self {
            Target::Qti12 => "qti-1.2",
            Target::Qti21 => "qti-2.1",
            Target::CanvasYaml => "canvas-yaml",
            Target::Json => "json",
            Target::Html => "html",
            Target::Typst => "typst",
            Target::Latex => "latex",
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Write a quiz in another format
    #[command(long_about = "Write a quiz in another format.\n\n\
What a format cannot hold is not an error: the rest is written, and each thing left out or approximated \
is printed as a warning that names the item, the construct and the format. --strict makes any omission a \
failure, with nothing written.\n\n\
A structured quiz (name.quiz.yml, what --to canvas-yaml writes) can be given in place of a text quiz for \
the QTI formats.")]
    Export {
        /// The quiz: name.quiz.md
        quiz: PathBuf,
        /// The format to write
        #[arg(long, value_name = "FORMAT")]
        to: Target,
        /// The file to write; required for the QTI formats, otherwise standard output
        #[arg(short, long, value_name = "FILE")]
        output: Option<PathBuf>,
        /// Fail, writing nothing, if anything has to be left out or approximated
        #[arg(long)]
        strict: bool,
        #[command(flatten)]
        look: Look,
        /// With the QTI formats: make relative links absolute under this address
        #[arg(long, value_name = "URL")]
        base_url: Option<String>,
        #[command(flatten)]
        common: Common,
    },
    /// Check that quizzes and question files are valid
    Check {
        /// Quizzes (name.quiz.md) and question files (name.question.md)
        #[arg(value_name = "FILE", required = true)]
        paths: Vec<PathBuf>,
        #[command(flatten)]
        common: Common,
    },
    /// Rewrite files in the canonical layout
    #[command(long_about = "Rewrite files in the canonical layout: questions numbered and choices lettered in order, \
keywords in their canonical spelling, aliases in their canonical form. Text, comments and front matter are \
left as written.\n\nWithout --write or --check, the formatted file is printed.")]
    Fmt {
        #[arg(value_name = "FILE", required = true)]
        paths: Vec<PathBuf>,
        /// Replace each file with its formatted form
        #[arg(short, long, conflicts_with = "check")]
        write: bool,
        /// Change nothing; fail if a file is not formatted
        #[arg(long)]
        check: bool,
    },
    /// Rewrite 1.x files in the 2.0 syntax
    #[command(long_about = "Rewrite 1.x files (text2qti syntax with extensions) in the 2.0 syntax. Comments, blank \
lines and the layout of text are kept; YAML comments in front matter are not.\n\n\
Without --write, the migrated file is printed.")]
    Migrate {
        #[arg(value_name = "FILE", required = true)]
        paths: Vec<PathBuf>,
        /// Replace each file with its migrated form
        #[arg(short, long)]
        write: bool,
    },
    /// Print the JSON Schema of what `export --to json` writes
    Schema,
    /// Print instructions for an AI agent that writes quizzes
    #[command(long_about = "Prints a skill: instructions that teach an AI coding agent the quizmd format and how to \
check, fix and export a quiz with this command. Save it where your agent reads skills, such as \
.claude/skills/quizmd/SKILL.md, or paste it into the project's AGENTS.md. docs/agents.md says more.")]
    Skill,
    /// Run the language server, for an editor
    #[command(long_about = "Runs the quizmd language server on standard input and output, for an editor to start. \
It reports what quizmd check reports as you type, formats, completes keywords, front matter keys and \
blank modes, explains a keyword under the cursor, outlines a quiz's questions and offers the fix for \
a misspelt keyword. docs/editors.md says how to set up an editor.")]
    Lsp,
    /// Print a built-in template or stylesheet, to start your own from
    #[command(long_about = "Print a built-in template or stylesheet, to start your own from.\n\n\
Save it, change it, and name it with export's --template (or --css), or in quizmd.toml under \
[export.html], [export.typst] or [export.latex]. The comments at its top say what the exported quiz \
gives it and what it must define.")]
    Template {
        /// What to print: the html page, its css, or the typst or latex template
        #[arg(long, value_name = "FORMAT")]
        to: TemplateOf,
        /// The built-in style to print it in
        #[arg(long, value_name = "STYLE", default_value = "plain")]
        style: StyleName,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum TemplateOf {
    Html,
    Css,
    Typst,
    Latex,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum StyleName {
    /// A page to read
    Plain,
    /// A paper to sit: course, a line for a name, points at the right
    Exam,
    /// As much on a page as reads well
    Compact,
}

impl StyleName {
    fn style(self) -> export::Style {
        match self {
            StyleName::Plain => export::Style::Plain,
            StyleName::Exam => export::Style::Exam,
            StyleName::Compact => export::Style::Compact,
        }
    }
}

/// How the html, typst and latex formats look. Each of these can also be
/// set for a whole project, under [export] in quizmd.toml.
#[derive(Args)]
struct Look {
    /// Show the answers, feedback and solutions
    #[arg(long, help_heading = "Presentation (html, typst, latex)")]
    solutions: bool,
    /// The built-in style
    #[arg(long, value_name = "STYLE", help_heading = "Presentation (html, typst, latex)")]
    style: Option<StyleName>,
    /// A template of your own in place of the style's (see `quizmd template`)
    #[arg(long, value_name = "FILE", help_heading = "Presentation (html, typst, latex)")]
    template: Option<PathBuf>,
    /// With html: a stylesheet added after the style's own
    #[arg(long, value_name = "FILE", help_heading = "Presentation (html, typst, latex)")]
    css: Option<PathBuf>,
    /// Shuffle what the quiz shuffles, the same way for the same number; it is also the paper's version
    #[arg(long, value_name = "N", help_heading = "Presentation (html, typst, latex)")]
    seed: Option<u64>,
    /// A field of the heading: course, term, date, instructor, version; may be repeated
    #[arg(long = "field", value_name = "NAME=VALUE", help_heading = "Presentation (html, typst, latex)")]
    fields: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum MessageFormat {
    Human,
    Json,
}

#[derive(Args)]
struct Common {
    /// The root directory (default: the nearest directory with a quizmd.toml, or the file's own)
    #[arg(short = 'C', long = "root", value_name = "DIR")]
    root: Option<PathBuf>,
    /// A value for {{ NAME }} in front matter; may be repeated
    #[arg(long = "var", value_name = "NAME=VALUE")]
    vars: Vec<String>,
    /// The Canvas course ID, for page:slug links
    #[arg(long, value_name = "ID")]
    course_id: Option<String>,
    /// The address of a file:NAME link or image; may be repeated
    #[arg(long = "file", value_name = "NAME=URL")]
    files: Vec<String>,
    /// The syntax of the files: 2, or 1 for files not yet migrated
    #[arg(long, value_name = "VERSION", default_value = "2", value_parser = ["1", "2"])]
    syntax: String,
    /// How diagnostics are printed: for people, or as one JSON object a line
    #[arg(long, value_name = "FORMAT", default_value = "human")]
    message_format: MessageFormat,
}

/// A failure of quizmd itself, as opposed to an error in a quiz.
struct Fatal(String);

impl<E: std::fmt::Display> From<E> for Fatal {
    fn from(e: E) -> Fatal {
        Fatal(e.to_string())
    }
}

type Run<T> = Result<T, Fatal>;

fn pairs(flag: &str, list: &[String]) -> Run<BTreeMap<String, String>> {
    list.iter()
        .map(|s| s.split_once('=').map(|(k, v)| (k.to_string(), v.to_string())).ok_or_else(|| Fatal(format!("--{flag} takes NAME=VALUE, not {s:?}"))))
        .collect()
}

fn read(path: &Path) -> Run<String> {
    fs::read_to_string(path).map_err(|e| Fatal(format!("{}: {e}", path.display())))
}

fn write(output: Option<&Path>, data: &[u8]) -> Run<()> {
    match output {
        // "-" is standard output, as it is for most commands.
        Some(path) if path == Path::new("-") => Ok(std::io::stdout().write_all(data)?),
        Some(path) => fs::write(path, data).map_err(|e| Fatal(format!("{}: {e}", path.display()))),
        None => Ok(std::io::stdout().write_all(data)?),
    }
}

/// Where a file sits: its root directory, its path from there, and what
/// the project file and the command line say about rendering it.
struct Place {
    renderer: MarkdownRenderer,
    /// The file's path from the root, with `/` between its parts.
    path: String,
    options: Options,
    base_url: String,
    root: PathBuf,
    /// What the project file says about how exports look.
    export: quizmd::project::Export,
}

impl Common {
    fn place(&self, file: &Path) -> Run<Place> {
        let full = fs::canonicalize(file).map_err(|e| Fatal(format!("{}: {e}", file.display())))?;
        let dir = full.parent().unwrap_or(Path::new("/")).to_path_buf();
        let legacy = self.syntax == "1";
        let (root, project) = match &self.root {
            Some(root) => {
                let root = fs::canonicalize(root).map_err(|e| Fatal(format!("{}: {e}", root.display())))?;
                // Only the root's own project file: one above it is not this project's.
                let file = root.join(quizmd::project::PROJECT_FILE);
                let project = if file.is_file() { Project::parse(&read(&file)?).map_err(|e| Fatal(format!("{}: {}", file.display(), e.message)))? } else { Project::default() };
                (root, project)
            }
            None if legacy => (std::env::current_dir()?, Project::default()),
            None => Project::find(&dir)?.unwrap_or((dir, Project::default())),
        };
        let path = match full.strip_prefix(&root) {
            Ok(rel) => rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"),
            // 1.x reads a quiz from anywhere; only its includes are under the root.
            Err(_) if legacy => full.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            Err(_) => return Err(Fatal(format!("{} is not under the root directory {}", file.display(), root.display()))),
        };
        let cli_vars = pairs("var", &self.vars)?;
        let mut files = project.canvas.files.clone();
        files.extend(pairs("file", &self.files)?);
        let links = StaticLinks { course_id: self.course_id.clone().unwrap_or_else(|| project.course_id()), files };
        let mut renderer = MarkdownRenderer::new(&root).with_links(links).with_vars(cli_vars.clone());
        renderer.file_relative = !legacy;
        if !legacy {
            renderer.dir = match path.rsplit_once('/') {
                Some((dir, _)) => dir.to_string(),
                None => ".".to_string(),
            };
        }
        let question_file = quizmd::is_question_file(&path);
        let options = Options { question_file, project_vars: project.vars(), cli_vars, ..Default::default() };
        Ok(Place { renderer, path, options, base_url: project.canvas.base_url.clone(), root, export: project.export.clone() })
    }

    fn report(&self, diagnostics: &[Diagnostic], to_stdout: bool) {
        for d in diagnostics {
            let line = match self.message_format {
                MessageFormat::Human => d.to_string(),
                MessageFormat::Json => serde_json::to_string(d).expect("a diagnostic is plain data"),
            };
            if to_stdout && self.message_format == MessageFormat::Json {
                println!("{line}");
            } else {
                eprintln!("{line}");
            }
        }
    }

    /// Reads a 2.0 file, printing its diagnostics. `None` when it has errors.
    fn load(&self, file: &Path, place: &Place, to_stdout: bool) -> Run<Option<Loaded>> {
        let name = file.display().to_string();
        let loaded = v2::load(&name, &place.path, &read(file)?, &place.renderer, &place.options);
        self.report(&loaded.diagnostics, to_stdout);
        for (pattern, files) in &loaded.included {
            eprintln!("{name}: Include: {pattern} is {}", files.join(", "));
        }
        Ok(loaded.ok().then_some(loaded))
    }
}

fn diagnostic(file: &Path, severity: Severity, code: &str, message: String) -> Diagnostic {
    let (line, message) = match message.strip_prefix("line ").and_then(|m| m.split_once(": ")) {
        Some((n, rest)) if n.parse::<usize>().is_ok() => (n.parse().unwrap_or(0), rest.to_string()),
        _ => (0, message),
    };
    Diagnostic { code: code.to_string(), severity, file: file.display().to_string(), line, message }
}

/// The structured quiz of a file in either syntax, and the parsed quiz
/// when the file is a 2.0 one. `None` when the file has errors.
fn compile(file: &Path, common: &Common, place: &Place) -> Run<Option<(File, Option<Quiz>)>> {
    if file.extension().is_some_and(|e| e == "yml" || e == "yaml") {
        return match File::from_yaml(&read(file)?) {
            Ok(f) => Ok(Some((f, None))),
            Err(e) => {
                common.report(&[diagnostic(file, Severity::Error, "structured-quiz", e.to_string())], false);
                Ok(None)
            }
        };
    }
    let (quiz, parsed) = if common.syntax == "1" {
        match quizmd::parse(&read(file)?) {
            Ok(q) => (q, None),
            Err(e) => {
                common.report(&[diagnostic(file, Severity::Error, "syntax-1", e.to_string())], false);
                return Ok(None);
            }
        }
    } else {
        let Some(loaded) = common.load(file, place, false)? else { return Ok(None) };
        (loaded.quiz.clone(), Some(loaded.quiz))
    };
    match quizmd::build_all(quiz, &place.renderer, &file.display().to_string()) {
        Ok(f) => Ok(Some((f, parsed))),
        Err(errors) => {
            common.report(&errors, false);
            Ok(None)
        }
    }
}

/// The look of an export: the command line over the project file.
fn look_options(to: Target, look: &Look, place: &Place) -> Run<export::Options> {
    let project = &place.export;
    let style = match (look.style, &project.style) {
        (Some(s), _) => s.style(),
        (None, Some(name)) => export::Style::parse(name)
            .ok_or_else(|| Fatal(format!("quizmd.toml: export.style is one of {}, not {name:?}", export::Style::NAMES.join(", "))))?,
        (None, None) => export::Style::default(),
    };
    let own = match to {
        Target::Html => &project.html,
        Target::Typst => &project.typst,
        _ => &project.latex,
    };
    // A path in the project file is from the root; one on the command line is as typed.
    let file = |cli: &Option<PathBuf>, project: &Option<String>| -> Run<Option<String>> {
        match (cli, project) {
            (Some(path), _) => read(path).map(Some),
            (None, Some(path)) => read(&place.root.join(path.trim_start_matches('/'))).map(Some),
            (None, None) => Ok(None),
        }
    };
    if look.css.is_some() && to != Target::Html {
        return Err(Fatal(format!("--css is for --to html, not {}", to.name())));
    }
    let mut fields: BTreeMap<String, String> = project
        .fields
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().map(String::from).unwrap_or_else(|| v.to_string())))
        .collect();
    fields.extend(pairs("field", &look.fields)?);
    if let Some(name) = fields.keys().find(|k| !export::field_name(k)) {
        return Err(Fatal(format!("a field's name is lower-case letters and hyphens, not {name:?}")));
    }
    Ok(export::Options {
        solutions: look.solutions,
        seed: look.seed,
        style,
        template: file(&look.template, &own.template)?,
        css: if to == Target::Html { file(&look.css, &own.css)? } else { None },
        fields,
        dir: Some(place.path.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default()),
    })
}

fn export_quiz(quiz: &Path, to: Target, output: Option<&Path>, strict: bool, look: &Look, base_url: Option<String>, common: &Common) -> Run<bool> {
    let place = common.place(quiz)?;
    let shown = matches!(to, Target::Html | Target::Typst | Target::Latex);
    if !shown && (look.solutions || look.style.is_some() || look.template.is_some() || look.css.is_some() || look.seed.is_some() || !look.fields.is_empty()) {
        return Err(Fatal(format!("--solutions, --style, --template, --css, --seed and --field are for --to html, typst and latex, not {}", to.name())));
    }
    if base_url.is_some() && !matches!(to, Target::Qti12 | Target::Qti21) {
        return Err(Fatal(format!("--base-url is for the QTI formats, not {}", to.name())));
    }
    if place.options.question_file {
        return Err(Fatal(format!("{} is a question file, which a quiz includes; export the quiz (quizmd check reads a question file on its own)", quiz.display())));
    }
    let Some((file, parsed)) = compile(quiz, common, &place)? else { return Ok(false) };
    let warnings = |list: &[qti::Diagnostic]| -> Vec<Diagnostic> {
        list.iter().map(|d| diagnostic(quiz, Severity::Warning, d.code.name(), d.to_string())).collect()
    };
    let refuse = |omitted: usize| {
        let d = diagnostic(quiz, Severity::Error, "strict", format!("{omitted} thing(s) cannot be written as {}; nothing was written (--strict)", to.name()));
        common.report(&[d], false);
    };
    match to {
        Target::Qti12 | Target::Qti21 => {
            let Some(output) = output else { return Err(Fatal(format!("--to {} writes a zip; name it with -o", to.name()))) };
            let version = if to == Target::Qti12 { Version::V1_2 } else { Version::V2_1 };
            let options = qti::Options { base_url: base_url.unwrap_or(place.base_url) };
            let package = match qti::export(&file, version, &options) {
                Ok(p) => p,
                Err(e) => {
                    common.report(&[diagnostic(quiz, Severity::Error, "export", e.to_string())], false);
                    return Ok(false);
                }
            };
            common.report(&warnings(&package.diagnostics), false);
            // --strict: anything left out or approximated, not only a question.
            if strict && !package.diagnostics.is_empty() {
                refuse(package.diagnostics.len());
                return Ok(false);
            }
            let mut zip = std::io::Cursor::new(Vec::new());
            package.zip(&mut zip).map_err(|e| Fatal(format!("{}: {e}", output.display())))?;
            write(Some(output), zip.get_ref())?;
        }
        Target::CanvasYaml => {
            let (yaml, left_out) = qti::canvas_yaml(&file)?;
            common.report(&warnings(&left_out), false);
            if strict && !left_out.is_empty() {
                refuse(left_out.len());
                return Ok(false);
            }
            write(output, yaml.as_bytes())?;
        }
        Target::Json | Target::Html | Target::Typst | Target::Latex => {
            let Some(parsed) = parsed else {
                return Err(Fatal(format!("--to {} needs a quiz in the 2.0 syntax; quizmd migrate rewrites a 1.x file", to.name())));
            };
            let out = match to {
                Target::Json => export::json(&parsed).map(|text| export::Output { text, omitted: Vec::new() }),
                Target::Html => export::html(&parsed, &place.renderer, &look_options(to, look, &place)?),
                Target::Typst => export::paper(&parsed, export::Paper::Typst, &look_options(to, look, &place)?),
                _ => export::paper(&parsed, export::Paper::Latex, &look_options(to, look, &place)?),
            };
            // A mistake in the quiz that only this format meets is still
            // a mistake in the quiz: exit 1, with the file named.
            let out = match out {
                Ok(out) => out,
                Err(e) => {
                    let code = if e.code.is_empty() { "export" } else { e.code };
                    common.report(&[diagnostic(quiz, Severity::Error, code, e.to_string())], false);
                    return Ok(false);
                }
            };
            let left_out: Vec<Diagnostic> = out.omitted.iter().map(|m| diagnostic(quiz, Severity::Warning, "unsupported-question-type", m.clone())).collect();
            common.report(&left_out, false);
            if strict && !left_out.is_empty() {
                refuse(left_out.len());
                return Ok(false);
            }
            write(output, out.text.as_bytes())?;
        }
    }
    Ok(true)
}

/// Checks one file, printing what is wrong with it.
fn check(file: &Path, common: &Common) -> Run<bool> {
    let place = common.place(file)?;
    if common.syntax == "1" {
        let src = read(file)?;
        let quiz = if place.options.question_file {
            quizmd::parse_questions(&src).map(|mut q| {
                q.title = place.path.clone();
                q
            })
        } else {
            quizmd::parse(&src)
        };
        let quiz = match quiz {
            Ok(q) => q,
            Err(e) => {
                common.report(&[diagnostic(file, Severity::Error, "syntax-1", e.to_string())], true);
                return Ok(false);
            }
        };
        return match quizmd::build_all(quiz, &place.renderer, &file.display().to_string()) {
            Ok(f) => {
                eprintln!("{}: ok ({} item{})", file.display(), f.items.len(), if f.items.len() == 1 { "" } else { "s" });
                Ok(true)
            }
            Err(errors) => {
                common.report(&errors, true);
                Ok(false)
            }
        };
    }
    let Some(loaded) = common.load(file, &place, true)? else { return Ok(false) };
    let points = v2::total_points(&loaded.quiz);
    let questions = loaded.quiz.questions.len();
    // A quiz must also render: its links and images resolve then.
    let mut quiz = loaded.quiz;
    if place.options.question_file {
        quiz.title = place.path.clone();
    }
    if let Err(errors) = quizmd::build_all(quiz, &place.renderer, &file.display().to_string()) {
        common.report(&errors, true);
        return Ok(false);
    }
    eprintln!("{}: ok ({questions} item{}, {points} point{})", file.display(), if questions == 1 { "" } else { "s" }, if points == 1.0 { "" } else { "s" });
    Ok(true)
}

fn run(cli: Cli) -> Run<bool> {
    match cli.command {
        Command::Export { quiz, to, output, strict, look, base_url, common } => export_quiz(&quiz, to, output.as_deref(), strict, &look, base_url, &common),
        Command::Check { paths, common } => {
            let mut ok = true;
            for file in &paths {
                ok &= check(file, &common)?;
            }
            Ok(ok)
        }
        Command::Fmt { paths, write: in_place, check } => {
            let mut ok = true;
            for file in &paths {
                let src = read(file)?;
                match v2::fmt::format(&file.display().to_string(), &src) {
                    Err(diagnostics) => {
                        diagnostics.iter().for_each(|d| eprintln!("{d}"));
                        ok = false;
                    }
                    Ok(formatted) if check => {
                        if formatted != src {
                            eprintln!("{}: not formatted", file.display());
                            ok = false;
                        }
                    }
                    Ok(formatted) if in_place => {
                        if formatted != src {
                            write(Some(file), formatted.as_bytes())?;
                            eprintln!("{}: formatted", file.display());
                        }
                    }
                    Ok(formatted) => write(None, formatted.as_bytes())?,
                }
            }
            Ok(ok)
        }
        Command::Migrate { paths, write: in_place } => {
            let mut ok = true;
            for file in &paths {
                let name = file.display().to_string();
                let src = read(file)?;
                if quizmd::v2::is_v2(&src, quizmd::is_question_file(&name)) {
                    eprintln!("{name}: already in the 2.0 syntax, left as it is");
                    if !in_place {
                        write(None, src.as_bytes())?;
                    }
                    continue;
                }
                match quizmd::migrate::migrate(&src, quizmd::is_question_file(&name)) {
                    Ok(migrated) if in_place => {
                        write(Some(file), migrated.as_bytes())?;
                        eprintln!("{name}: migrated");
                    }
                    Ok(migrated) => write(None, migrated.as_bytes())?,
                    Err(e) => {
                        eprintln!("{}", diagnostic(file, Severity::Error, "syntax-1", e.to_string()));
                        ok = false;
                    }
                }
            }
            Ok(ok)
        }
        Command::Schema => {
            println!("{}", export::schema());
            Ok(true)
        }
        Command::Skill => {
            print!("{}", include_str!("skill.md"));
            Ok(true)
        }
        Command::Lsp => {
            lsp::run().map_err(Fatal)?;
            Ok(true)
        }
        Command::Template { to, style } => {
            let style = style.style();
            let text = match to {
                TemplateOf::Html => export::template(export::Format::Html, style),
                TemplateOf::Css => export::css(style),
                TemplateOf::Typst => export::template(export::Format::Typst, style),
                TemplateOf::Latex => export::template(export::Format::Latex, style),
            };
            print!("{text}");
            Ok(true)
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // Markdown is parsed by recursion, and text nested thousands deep is
    // still text: give it room, so that it is slow before it is fatal.
    let worker = std::thread::Builder::new().stack_size(512 << 20).spawn(move || run(cli));
    let result = match worker.map(|w| w.join()) {
        Ok(Ok(result)) => result,
        Ok(Err(_)) => return ExitCode::from(101),
        Err(e) => Err(Fatal(format!("cannot start: {e}"))),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(Fatal(e)) => {
            eprintln!("quizmd: {e}");
            ExitCode::from(2)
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
