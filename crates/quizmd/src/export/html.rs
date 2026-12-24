//! A quiz as one HTML page, for preview and print.

use std::cell::Cell;

use super::sheet::{sheet, Block, Part, BLANK_CLOSE, BLANK_OPEN};
use super::Output;
use crate::error::Result;
use crate::gofmt::{float, html_escape};
use crate::inline::{protect, restore};
use crate::parse::Quiz;
use crate::render::Renderer;

const STYLE: &str = r#"
body { font: 16px/1.5 system-ui, sans-serif; max-width: 46rem; margin: 2rem auto; padding: 0 1rem; color: #1a1a1a; }
h1 { margin-bottom: 0; }
.total, .points { color: #555; font-style: italic; }
.question, .text, .pool-note { margin: 1.6rem 0; }
.question { break-inside: avoid; }
.number { font-weight: 700; margin-right: .4rem; }
.choices { list-style: none; padding-left: .5rem; }
.choices li { display: flex; gap: .6rem; margin: .35rem 0; }
.choices p, .list p, .note p:last-child { margin: 0; }
.note > p:first-of-type { display: inline; }
.mark { flex: none; width: 1rem; text-align: center; }
.correct { font-weight: 600; }
.blank { display: inline-block; min-width: 6rem; border-bottom: 1px solid currentColor; text-align: center; }
.line { border-bottom: 1px solid #999; height: 2rem; }
.note { background: #f0f0f0; border-left: 3px solid #888; padding: .4rem .8rem; margin: .5rem 0; }
.choice-note { color: #555; font-size: .9em; }
.pool { border: 1px dashed #999; padding: 0 1rem; margin: 1.6rem 0; }
.text { border-left: 3px solid #ccc; padding-left: 1rem; }
pre { background: #f6f6f6; padding: .6rem; overflow-x: auto; }
table { border-collapse: collapse; } td, th { border: 1px solid #bbb; padding: .2rem .5rem; }
img { max-width: 100%; }
@media print { body { margin: 0; max-width: none; } .note { background: none; } }
"#;

const MATHJAX: &str = r#"<script>window.MathJax = { loader: { load: ['ui/safe'] }, tex: { inlineMath: [['\\(', '\\)']] } };</script>
<script async src="https://cdn.jsdelivr.net/npm/mathjax@3/es5/tex-chtml.js"></script>
"#;

/// Keeps the HTML of a quiz to what shows text: no scripts, no event
/// handlers, no links but to the web and to mail. A quiz may hold HTML,
/// and may include question files that someone else wrote.
fn sanitize(html: &str) -> String {
    ammonia::Builder::default()
        .add_generic_attributes(["class", "align"])
        .url_schemes(["http", "https", "mailto"].into())
        .link_rel(Some("noopener noreferrer"))
        .clean(html)
        .to_string()
}

struct Page<'a> {
    r: &'a dyn Renderer,
    math: Cell<bool>,
}

impl Page<'_> {
    /// Renders Markdown, with math left for MathJax and blanks as lines.
    fn md(&self, text: &str, dir: Option<&str>) -> Result<String> {
        let (protected, spans) = protect(text);
        let html = sanitize(&self.r.fragment(&protected, dir)?);
        let html = restore(&html, &spans, |s| {
            if s.math {
                self.math.set(true);
                format!(r#"<span class="math">\({}\)</span>"#, html_escape(&s.text))
            } else {
                html_escape(&format!("[[{}]]", s.text))
            }
        });
        Ok(html.replace(BLANK_OPEN, r#"<span class="blank">"#).replace(BLANK_CLOSE, "</span>"))
    }
}

/// Writes a quiz as an HTML page. With `solutions`, the page also shows
/// the answers, feedback and solutions.
pub fn html(quiz: &Quiz, r: &dyn Renderer, solutions: bool) -> Result<Output> {
    let sheet = sheet(quiz, solutions)?;
    let page = Page { r, math: Cell::new(false) };
    let mut b = String::new();
    b.push_str(&format!("<h1>{}</h1>\n", html_escape(&sheet.title)));
    let key = if solutions { " — answer key" } else { "" };
    b.push_str(&format!("<p class=\"total\">{} point{}{key}</p>\n", float(sheet.points), if sheet.points == 1.0 { "" } else { "s" }));
    if !sheet.description.is_empty() {
        b.push_str(&format!("<div class=\"description\">{}</div>\n", page.md(&sheet.description, None)?));
    }
    for block in &sheet.blocks {
        match block {
            Block::PoolStart(note) => b.push_str(&format!("<section class=\"pool\">\n<p class=\"pool-note\">{}</p>\n", html_escape(note))),
            Block::PoolEnd => b.push_str("</section>\n"),
            Block::Text { title, body, dir } => {
                b.push_str("<section class=\"text\">\n");
                if !title.is_empty() {
                    b.push_str(&format!("<h2>{}</h2>\n", html_escape(title)));
                }
                b.push_str(&format!("{}\n</section>\n", page.md(body, dir.as_deref())?));
            }
            Block::Question { number, points, parts, dir } => {
                let dir = dir.as_deref();
                b.push_str("<section class=\"question\">\n");
                b.push_str(&format!(
                    "<p><span class=\"number\">{number}.</span><span class=\"points\">({} point{})</span></p>\n",
                    float(*points),
                    if *points == 1.0 { "" } else { "s" }
                ));
                for part in parts {
                    match part {
                        Part::Body(text) => b.push_str(&format!("{}\n", page.md(text, dir)?)),
                        Part::Choices { multiple, items } => {
                            b.push_str("<ul class=\"choices\">\n");
                            for item in items {
                                let mark = match (multiple, item.correct) {
                                    (true, false) => "☐",
                                    (true, true) => "☑",
                                    (false, false) => "○",
                                    (false, true) => "●",
                                };
                                let class = if item.correct { " class=\"correct\"" } else { "" };
                                let note = if item.note.is_empty() { String::new() } else { format!("<div class=\"choice-note\">{}</div>", page.md(&item.note, dir)?) };
                                b.push_str(&format!("<li{class}><span class=\"mark\">{mark}</span><div>{}{note}</div></li>\n", page.md(&item.text, dir)?));
                            }
                            b.push_str("</ul>\n");
                        }
                        Part::Lines(n) => b.push_str(&"<div class=\"line\"></div>\n".repeat(*n)),
                        Part::List { label, items, numbered } => {
                            if !label.is_empty() {
                                b.push_str(&format!("<p>{}:</p>\n", page.md(label, dir)?.trim_start_matches("<p>").trim_end_matches("</p>")));
                            }
                            let tag = if *numbered { "ol" } else { "ul" };
                            b.push_str(&format!("<{tag} class=\"list\">\n"));
                            for item in items {
                                b.push_str(&format!("<li>{}</li>\n", page.md(item, dir)?));
                            }
                            b.push_str(&format!("</{tag}>\n"));
                        }
                        Part::Note { label, text } => {
                            b.push_str(&format!("<div class=\"note\"><strong>{label}.</strong> {}</div>\n", page.md(text, dir)?));
                        }
                    }
                }
                b.push_str("</section>\n");
            }
        }
    }
    let script = if page.math.get() { MATHJAX } else { "" };
    let text = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{STYLE}</style>\n{script}</head>\n<body>\n{b}</body>\n</html>\n",
        html_escape(&sheet.title)
    );
    Ok(Output { text, omitted: sheet.omitted })
}
