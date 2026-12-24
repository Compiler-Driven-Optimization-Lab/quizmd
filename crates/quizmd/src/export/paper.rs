//! A quiz as a paper exam: Typst or LaTeX source.

use std::cell::Cell;

use comrak::nodes::{AstNode, ListType, NodeValue};
use regex::Regex;

use super::sheet::{sheet, Block, Part, BLANK_CLOSE, BLANK_OPEN};
use super::Output;
use crate::error::Result;
use crate::gofmt::float;
use crate::inline::{protect, restore};
use crate::parse::Quiz;
use crate::render::has_scheme;

/// The language of a paper exam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paper {
    Typst,
    Latex,
}

struct Writer {
    t: Paper,
    math: Cell<bool>,
}

/// A URL as an argument of \href or \url: what TeX would read as markup
/// is percent-encoded, which leaves the address the same.
fn latex_url(url: &str) -> String {
    let mut out = String::with_capacity(url.len());
    for c in url.chars() {
        match c {
            '%' => out.push_str("\\%"),
            '#' => out.push_str("\\#"),
            '\\' | '{' | '}' | '^' | '~' | '$' | '&' | ' ' | '"' | '<' | '>' | '|' | '`' => out.push_str(&format!("\\%{:02X}", c as u32)),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Whether LaTeX math uses a command that reads or writes files, runs
/// programs or redefines TeX: such math is shown as its source instead.
/// This keeps the plain mistakes and the plain attacks out; it does not
/// make TeX a sandbox.
fn unsafe_math(tex: &str) -> bool {
    const COMMANDS: &[&str] = &[
        "input", "include", "openin", "openout", "read", "write", "immediate", "closein", "closeout", "catcode", "csname", "def", "edef", "gdef",
        "xdef", "let", "futurelet", "newcommand", "renewcommand", "providecommand", "usepackage", "documentclass", "special", "pdf", "lua",
        "directlua", "verbatiminput", "lstinputlisting", "includegraphics", "newread", "newwrite", "expandafter", "scantokens", "jobname",
        "endinput", "end", "begin", "loop", "href", "url",
    ];
    let mut rest = tex;
    while let Some(i) = rest.find('\\') {
        rest = &rest[i + 1..];
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphabetic() || *c == '@').collect();
        // \begin and \end are for environments of math, such as matrices.
        if matches!(name.as_str(), "begin" | "end") {
            let arg: String = rest[name.len()..].trim_start().chars().take_while(|c| *c != '}').collect();
            let env = arg.trim_start_matches('{').trim_end_matches('*');
            if !matches!(env, "matrix" | "pmatrix" | "bmatrix" | "Bmatrix" | "vmatrix" | "Vmatrix" | "smallmatrix" | "cases" | "aligned" | "array" | "split" | "gathered") {
                return true;
            }
        } else if COMMANDS.contains(&name.as_str()) || name.starts_with("pdf") || name.starts_with("lua") || name.contains('@') {
            return true;
        }
    }
    false
}

/// A code block in LaTeX. The verbatim environment ends at its own
/// closing line wherever that stands, so code that holds one is set line
/// by line instead.
fn latex_code(w: &Writer, literal: &str) -> String {
    if !literal.contains("\\end{verbatim}") {
        return format!("\\begin{{verbatim}}\n{literal}\n\\end{{verbatim}}\n\n");
    }
    let lines: Vec<String> = literal.lines().map(|l| format!("\\texttt{{{}}}", w.escape(l).replace(' ', "~"))).collect();
    format!("\\begin{{flushleft}}\n{}\n\\end{{flushleft}}\n\n", lines.join("\\\\\n\\mbox{}"))
}

fn web(url: &str) -> bool {
    !has_scheme(url) || url.starts_with("http:") || url.starts_with("https:") || url.starts_with("mailto:")
}

/// The words of an image's alternative text, without markup.
fn alt_text<'a>(node: &'a AstNode<'a>) -> String {
    node.descendants().filter_map(|n| match &n.data.borrow().value {
        NodeValue::Text(t) => Some(t.to_string()),
        _ => None,
    }).collect()
}

fn typst_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

impl Writer {
    /// Text that reads as itself.
    fn escape(&self, s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for c in s.chars() {
            match self.t {
                Paper::Typst => {
                    if r"\#$*_`<>@[]~/=+-".contains(c) {
                        out.push('\\');
                    }
                    out.push(c);
                }
                Paper::Latex => match c {
                    '\\' => out.push_str(r"\textbackslash{}"),
                    '{' | '}' | '$' | '&' | '#' | '_' | '%' => {
                        out.push('\\');
                        out.push(c);
                    }
                    '~' => out.push_str(r"\textasciitilde{}"),
                    '^' => out.push_str(r"\textasciicircum{}"),
                    '<' => out.push_str(r"\textless{}"),
                    '>' => out.push_str(r"\textgreater{}"),
                    '|' => out.push_str(r"\textbar{}"),
                    '→' => out.push_str(r"$\rightarrow$"),
                    '±' => out.push_str(r"$\pm$"),
                    '≤' => out.push_str(r"$\leq$"),
                    '≥' => out.push_str(r"$\geq$"),
                    '×' => out.push_str(r"$\times$"),
                    '…' => out.push_str(r"\ldots{}"),
                    '“' => out.push_str("``"),
                    '”' => out.push_str("''"),
                    '‘' => out.push('`'),
                    '’' => out.push('\''),
                    '—' => out.push_str("---"),
                    '–' => out.push_str("--"),
                    '\u{a0}' => out.push('~'),
                    _ => out.push(c),
                },
            }
        }
        out
    }

    fn children<'a>(&self, node: &'a AstNode<'a>, out: &mut String) {
        for child in node.children() {
            self.node(child, out);
        }
    }

    fn inner<'a>(&self, node: &'a AstNode<'a>) -> String {
        let mut s = String::new();
        self.children(node, &mut s);
        s.trim().to_string()
    }

    fn node<'a>(&self, node: &'a AstNode<'a>, out: &mut String) {
        let typst = self.t == Paper::Typst;
        let value = node.data.borrow().value.clone();
        match value {
            NodeValue::Paragraph => {
                self.children(node, out);
                out.push_str("\n\n");
            }
            NodeValue::Heading(_) => {
                let text = self.inner(node);
                out.push_str(&if typst { format!("#strong[{text}]\n\n") } else { format!("\\textbf{{{text}}}\\par\n\n") });
            }
            NodeValue::BlockQuote => {
                let text = self.inner(node);
                out.push_str(&if typst { format!("#quote(block: true)[\n{text}\n]\n\n") } else { format!("\\begin{{quote}}\n{text}\n\\end{{quote}}\n\n") });
            }
            NodeValue::List(list) => {
                let ordered = list.list_type == ListType::Ordered;
                if typst {
                    out.push_str(if ordered { "#enum(\n" } else { "#list(\n" });
                    for item in node.children() {
                        out.push_str(&format!("[{}],\n", self.inner(item)));
                    }
                    out.push_str(")\n\n");
                } else {
                    let env = if ordered { "enumerate" } else { "itemize" };
                    out.push_str(&format!("\\begin{{{env}}}\n"));
                    for item in node.children() {
                        out.push_str(&format!("\\item{{}} {}\n", self.inner(item)));
                    }
                    out.push_str(&format!("\\end{{{env}}}\n\n"));
                }
            }
            NodeValue::CodeBlock(code) => {
                let literal = code.literal.trim_end_matches('\n');
                if typst {
                    let lang = code.info.split_whitespace().next().map(|l| format!("lang: {}, ", typst_string(l))).unwrap_or_default();
                    out.push_str(&format!("#raw(block: true, {lang}{})\n\n", typst_string(literal)));
                } else {
                    out.push_str(&latex_code(self, literal));
                }
            }
            NodeValue::ThematicBreak => out.push_str(if typst { "#line(length: 100%)\n\n" } else { "\\par\\hrulefill\\par\n\n" }),
            NodeValue::Table(table) => {
                let n = table.num_columns.max(1);
                if typst {
                    out.push_str(&format!("#table(columns: {n},\n"));
                    for row in node.children() {
                        for cell in row.children() {
                            out.push_str(&format!("[{}], ", self.inner(cell)));
                        }
                        out.push('\n');
                    }
                    out.push_str(")\n\n");
                } else {
                    out.push_str(&format!("\\begin{{tabular}}{{|{}}}\n\\hline\n", "l|".repeat(n)));
                    for row in node.children() {
                        let cells: Vec<String> = row.children().map(|c| self.inner(c)).collect();
                        out.push_str(&format!("{} \\\\ \\hline\n", cells.join(" & ")));
                    }
                    out.push_str("\\end{tabular}\n\n");
                }
            }
            NodeValue::Text(text) => out.push_str(&self.escape(&text)),
            NodeValue::SoftBreak => out.push(' '),
            NodeValue::LineBreak => out.push_str(if typst { " \\\n" } else { "\\\\\n" }),
            NodeValue::Code(code) => {
                out.push_str(&if typst { format!("#raw({});", typst_string(&code.literal)) } else { format!("\\texttt{{{}}}", self.escape(&code.literal)) });
            }
            NodeValue::Emph => {
                let text = self.inner(node);
                out.push_str(&if typst { format!("#emph[{text}];") } else { format!("\\emph{{{text}}}") });
            }
            NodeValue::Strong => {
                let text = self.inner(node);
                out.push_str(&if typst { format!("#strong[{text}];") } else { format!("\\textbf{{{text}}}") });
            }
            NodeValue::Strikethrough => {
                let text = self.inner(node);
                out.push_str(&if typst { format!("#strike[{text}];") } else { format!("\\sout{{{text}}}") });
            }
            NodeValue::Link(link) => {
                let text = self.inner(node);
                // Paper has no course to follow a file: or page: link into.
                if !web(&link.url) {
                    out.push_str(&text);
                } else if typst {
                    out.push_str(&format!("#link({})[{text}];", typst_string(&link.url)));
                } else {
                    out.push_str(&format!("\\href{{{}}}{{{text}}}", latex_url(&link.url)));
                }
            }
            NodeValue::Image(link) => {
                let alt = self.inner(node);
                // A paper exam holds only the images that are files beside it.
                out.push_str(&match (typst, has_scheme(&link.url)) {
                    (_, true) if !web(&link.url) => self.escape(&format!("[image: {}]", alt_text(node))),
                    (true, true) => format!("#link({})[{alt}];", typst_string(&link.url)),
                    // A path that TeX would read as more than a path is not included.
                    (_, false) if link.url.chars().any(|c| r"\{}%#^~$&".contains(c) || c.is_control()) => self.escape(&format!("[image: {}]", alt_text(node))),
                    (true, false) => format!("#image({}, width: 80%);", typst_string(&link.url)),
                    (false, true) => format!("\\url{{{}}}", latex_url(&link.url)),
                    (false, false) => format!("\\includegraphics[width=0.8\\linewidth]{{{}}}", link.url),
                });
            }
            NodeValue::HtmlBlock(_) | NodeValue::HtmlInline(_) => {}
            _ => self.children(node, out),
        }
    }

    /// Converts Markdown.
    fn md(&self, text: &str) -> String {
        let (protected, spans) = protect(text);
        let mut options = comrak::Options::default();
        options.extension.table = true;
        options.extension.strikethrough = true;
        options.extension.autolink = true;
        let arena = comrak::Arena::new();
        let root = comrak::parse_document(&arena, &protected, &options);
        let mut out = String::new();
        self.children(root, &mut out);
        let out = restore(out.trim(), &spans, |s| {
            if !s.math {
                return self.escape(&format!("[[{}]]", s.text));
            }
            self.math.set(self.math.get() || !unsafe_math(&s.text));
            match self.t {
                Paper::Typst if unsafe_math(&s.text) => format!("#raw({});", typst_string(&format!("${}$", s.text))),
                Paper::Typst => format!("#mi({});", typst_string(&s.text)),
                Paper::Latex if unsafe_math(&s.text) => format!("\\texttt{{{}}}", self.escape(&format!("${}$", s.text))),
                Paper::Latex => format!("${}$", s.text),
            }
        });
        let blank = Regex::new(&format!("{BLANK_OPEN}([^{BLANK_CLOSE}]*){BLANK_CLOSE}")).expect("pattern");
        blank
            .replace_all(&out, |m: &regex::Captures| match (self.t, m[1].is_empty()) {
                (Paper::Typst, true) => "#box(width: 3cm, height: 0.9em, stroke: (bottom: 0.5pt));".to_string(),
                (Paper::Typst, false) => format!("#underline[~{}~];", &m[1]),
                (Paper::Latex, true) => "\\underline{\\hspace{3cm}}".to_string(),
                (Paper::Latex, false) => format!("\\underline{{~{}~}}", &m[1]),
            })
            .into_owned()
    }
}

/// Writes a quiz as a paper exam. With `solutions`, it also shows the
/// answers, feedback and solutions.
pub fn paper(quiz: &Quiz, t: Paper, solutions: bool) -> Result<Output> {
    let sheet = sheet(quiz, solutions)?;
    let w = Writer { t, math: Cell::new(false) };
    let typst = t == Paper::Typst;
    let points = |p: f64| format!("{} point{}", float(p), if p == 1.0 { "" } else { "s" });
    let mut b = String::new();
    let total = format!("{}{}", points(sheet.points), if solutions { " — answer key" } else { "" });
    if typst {
        b.push_str(&format!("#align(center)[#text(size: 17pt, weight: \"bold\")[{}]]\n", w.escape(&sheet.title)));
        b.push_str(&format!("#align(center)[#emph[{}]]\n\n", w.escape(&total)));
    } else {
        b.push_str(&format!("{{\\centering\\LARGE\\bfseries {}\\par}}\n", w.escape(&sheet.title)));
        b.push_str(&format!("{{\\centering\\emph{{{}}}\\par}}\n\n", w.escape(&total)));
    }
    if !sheet.description.is_empty() {
        b.push_str(&format!("{}\n\n", w.md(&sheet.description)));
    }
    let rule = if typst { "#line(length: 100%, stroke: 0.5pt)\n\n" } else { "\\par\\hrulefill\\par\n\n" };
    b.push_str(rule);
    for block in &sheet.blocks {
        match block {
            Block::PoolStart(note) => {
                b.push_str(rule);
                b.push_str(&if typst { format!("#emph[{}]\n\n", w.escape(note)) } else { format!("\\emph{{{}}}\\par\n\n", w.escape(note)) });
            }
            Block::PoolEnd => b.push_str(rule),
            Block::Text { title, body, .. } => {
                if !title.is_empty() {
                    b.push_str(&if typst { format!("#strong[{}]\n\n", w.escape(title)) } else { format!("\\textbf{{{}}}\\par\n\n", w.escape(title)) });
                }
                b.push_str(&format!("{}\n\n", w.md(body)));
            }
            Block::Question { number, points: p, parts, .. } => {
                let head = w.escape(&format!("({})", points(*p)));
                b.push_str(&if typst { format!("#strong[{number}.] #h(0.4em) #emph[{head}]\n\n") } else { format!("\\textbf{{{number}.}}\\enspace\\emph{{{head}}}\\par\n\n") });
                for part in parts {
                    match part {
                        Part::Body(text) => b.push_str(&format!("{}\n\n", w.md(text))),
                        Part::Choices { multiple, items } => {
                            if typst {
                                b.push_str("#grid(columns: (auto, auto, 1fr), column-gutter: 0.5em, row-gutter: 0.8em,\n");
                            } else {
                                b.push_str("\\begin{itemize}\n");
                            }
                            for (i, item) in items.iter().enumerate() {
                                let letter = ((b'a' + (i % 26) as u8) as char).to_string();
                                let mut text = w.md(&item.text);
                                if !item.note.is_empty() {
                                    let note = w.md(&item.note);
                                    text.push_str(&if typst { format!("\n\n#emph[{note}]") } else { format!("\\par\\emph{{{note}}}") });
                                }
                                if typst {
                                    let fill = if item.correct { ", fill: black" } else { "" };
                                    let mark = if *multiple {
                                        format!("#box(width: 0.8em, height: 0.8em, stroke: 0.5pt{fill})")
                                    } else {
                                        format!("#box(circle(radius: 0.4em, stroke: 0.5pt{fill}))")
                                    };
                                    b.push_str(&format!("[{mark}], [({letter})], [{text}],\n"));
                                } else {
                                    let mark = match (multiple, item.correct) {
                                        (true, false) => "$\\square$",
                                        (true, true) => "$\\blacksquare$",
                                        (false, false) => "$\\bigcirc$",
                                        (false, true) => "\\raisebox{-0.25ex}{\\LARGE$\\bullet$}",
                                    };
                                    b.push_str(&format!("\\item[{mark}] ({letter}) {text}\n"));
                                }
                            }
                            b.push_str(if typst { ")\n\n" } else { "\\end{itemize}\n\n" });
                        }
                        Part::Lines(n) => {
                            for _ in 0..*n {
                                b.push_str(if typst { "#v(0.7cm)\n#line(length: 100%, stroke: 0.4pt)\n" } else { "\\vspace{0.7cm}\\hrule\n" });
                            }
                            b.push('\n');
                        }
                        Part::List { label, items, numbered } => {
                            if !label.is_empty() {
                                b.push_str(&format!("{}:\n\n", w.md(label)));
                            }
                            if typst {
                                b.push_str(if *numbered { "#enum(\n" } else { "#list(\n" });
                                for item in items {
                                    b.push_str(&format!("[{}],\n", w.md(item)));
                                }
                                b.push_str(")\n\n");
                            } else {
                                let env = if *numbered { "enumerate" } else { "itemize" };
                                b.push_str(&format!("\\begin{{{env}}}\n"));
                                for item in items {
                                    b.push_str(&format!("\\item{{}} {}\n", w.md(item)));
                                }
                                b.push_str(&format!("\\end{{{env}}}\n\n"));
                            }
                        }
                        Part::Note { label, text } => {
                            let text = w.md(text);
                            b.push_str(&if typst {
                                format!("#block(fill: luma(235), inset: 6pt, radius: 3pt, width: 100%)[#strong[{label}.]; {text}]\n\n")
                            } else {
                                format!("\\begin{{quote}}\n\\textbf{{{label}.}} {text}\n\\end{{quote}}\n\n")
                            });
                        }
                    }
                }
                b.push_str(if typst { "#v(0.8em)\n\n" } else { "\\medskip\n\n" });
            }
        }
    }
    let text = if typst {
        let mitex = if w.math.get() { "// Math is written in LaTeX, which the mitex package reads.\n#import \"@preview/mitex:0.2.7\": mi\n" } else { "" };
        format!("#set page(paper: \"a4\", margin: 2cm, numbering: \"1\")\n#set text(size: 11pt)\n{mitex}\n{b}")
    } else {
        format!(
            "\\documentclass[11pt]{{article}}\n\\usepackage[margin=2cm]{{geometry}}\n\\usepackage[T1]{{fontenc}}\n\\usepackage[utf8]{{inputenc}}\n\\usepackage{{amsmath,amssymb,graphicx}}\n\\usepackage[normalem]{{ulem}}\n\\usepackage[hidelinks]{{hyperref}}\n\\setlength{{\\parindent}}{{0pt}}\n\\setlength{{\\parskip}}{{0.6em}}\n\\begin{{document}}\n\n{b}\\end{{document}}\n"
        )
    };
    Ok(Output { text, omitted: sheet.omitted })
}
