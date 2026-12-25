//! A quiz as one HTML page, for preview and print.

use std::cell::Cell;

use std::collections::BTreeMap;

use super::look::{self, Format, Options};
use super::sheet::{sheet, Block, Part, BLANK_CLOSE, BLANK_OPEN};
use super::Output;
use crate::error::Result;
use crate::gofmt::{float, html_escape};
use crate::inline::{protect, restore};
use crate::parse::Quiz;
use crate::render::Renderer;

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
    opts: &'a Options,
}

impl Page<'_> {
    /// Names each image that is a file by its way from the quiz.
    fn images(&self, html: &str, dir: Option<&str>) -> String {
        if self.opts.dir.is_none() || !html.contains("<img") {
            return html.to_string();
        }
        static SRC: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"(<img\b[^>]*?\bsrc=")([^"]*)"#).unwrap());
        SRC.replace_all(html, |c: &regex::Captures| {
            let url = &c[2];
            let file = !url.starts_with('#') && !url.starts_with("//") && url::Url::parse(url).is_err();
            format!("{}{}", &c[1], if file { super::look::image_path(self.opts, dir, url) } else { url.to_string() })
        })
        .into_owned()
    }

    /// Renders Markdown, with math left for MathJax and blanks as lines.
    fn md(&self, text: &str, dir: Option<&str>) -> Result<String> {
        let (protected, spans) = protect(text);
        let html = sanitize(&self.r.fragment(&protected, dir)?);
        let html = self.images(&html, dir);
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

/// Writes a quiz as an HTML page, in the style or the template that
/// `opts` names. With solutions, the page also shows the answers,
/// feedback and solutions.
pub fn html(quiz: &Quiz, r: &dyn Renderer, opts: &Options) -> Result<Output> {
    let solutions = opts.solutions;
    let sheet = sheet(quiz, opts)?;
    let page = Page { r, math: Cell::new(false), opts };
    let fields = opts.all_fields();
    let spans = |names: &[&str]| -> String {
        names
            .iter()
            .filter_map(|n| fields.get(*n).map(|v| (n, v)))
            .map(|(n, v)| format!("<span class=\"field {n}\">{}{}</span>", if *n == "version" { "Version " } else { "" }, html_escape(v)))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut h = String::from("<header class=\"quiz-header\">\n");
    let above = spans(&["course", "term"]);
    if !above.is_empty() {
        h.push_str(&format!("<p class=\"fields\">{above}</p>\n"));
    }
    h.push_str(&format!("<h1>{}</h1>\n", html_escape(&sheet.title)));
    let below = spans(&["instructor", "date", "version"]);
    if !below.is_empty() {
        h.push_str(&format!("<p class=\"fields\">{below}</p>\n"));
    }
    let key = if solutions { " — answer key" } else { "" };
    h.push_str(&format!("<p class=\"total\">{} point{}{key}</p>\n", float(sheet.points), if sheet.points == 1.0 { "" } else { "s" }));
    if !solutions {
        h.push_str("<p class=\"student\"><span>Name:</span><span class=\"rule\"></span><span>ID:</span><span class=\"rule short\"></span></p>\n");
    }
    h.push_str("</header>");
    let mut b = String::new();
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
                    "<p class=\"head\"><span class=\"number\">{number}.</span><span class=\"points\">({} point{})</span></p>\n",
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
    let mut style = look::css(opts.style);
    if let Some(css) = &opts.css {
        // A stylesheet cannot close the element it is written in.
        style.push_str(&css.replace("</", "<\\/"));
    }
    let class = format!("quiz style-{}{}", opts.style.name(), if solutions { " solutions" } else { "" });
    let values = BTreeMap::from([
        ("title", html_escape(&sheet.title)),
        ("style", style),
        ("head", if page.math.get() { MATHJAX.trim_end().to_string() } else { String::new() }),
        ("class", class),
        ("header", h),
        ("body", b.trim_end().to_string()),
    ]);
    let template = opts.template.clone().unwrap_or_else(|| look::template(Format::Html, opts.style));
    let text = look::fill(&template, &values, &fields)?;
    Ok(Output { text, omitted: sheet.omitted })
}
