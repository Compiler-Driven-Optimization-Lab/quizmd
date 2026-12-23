//! Canvas HTML to the XHTML subset QTI 2.1 bodies allow, and link
//! handling shared by both versions.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use regex::Regex;

use super::xml::{el, escape_attr, escape_text, Node as Xml};
use super::{Code, Package};
use crate::html::{self, Element, Node};
use crate::render::has_scheme;

// QTI 2.1 bodies are a subset of XHTML: these elements, with only id,
// class, xml:lang and label attributes plus the ones listed here, and no
// styles.
const INLINE: &[&str] =
    &["a", "abbr", "acronym", "b", "big", "cite", "code", "dfn", "em", "i", "kbd", "q", "samp", "small", "span", "strong", "sub", "sup", "tt", "var"];
const VOID: &[&str] = &["br", "img", "hr"];
/// Blocks whose content is inline only.
const TEXT_BLOCKS: &[&str] = &["p", "h1", "h2", "h3", "h4", "h5", "h6", "pre", "address", "dt", "caption"];
/// Blocks that hold blocks and inline content alike.
const FLOW_BLOCKS: &[&str] = &["div", "li", "dd", "td", "th"];
/// Elements left out with their content, since QTI cannot hold them.
const DROPPED: &[&str] = &[
    "script", "style", "iframe", "video", "audio", "svg", "math", "object", "embed", "canvas", "form", "input", "button", "select", "textarea",
    "noscript", "link", "meta", "template",
];
const DROPPED_SILENTLY: &[&str] = &["script", "style", "link", "meta", "noscript", "template"];

/// Containers and the children they take.
fn structural(tag: &str) -> Option<&'static [&'static str]> {
    Some(match tag {
        "ul" | "ol" => &["li"],
        "dl" => &["dt", "dd"],
        "table" => &["caption", "colgroup", "col", "thead", "tbody", "tfoot", "tr"],
        "thead" | "tbody" | "tfoot" => &["tr"],
        "tr" => &["td", "th"],
        "colgroup" => &["col"],
        _ => return None,
    })
}

fn attrs_allowed(tag: &str) -> &'static [&'static str] {
    match tag {
        "a" => &["href"],
        "img" => &["src", "alt", "width", "height", "longdesc"],
        "q" => &["cite"],
        "td" | "th" => &["rowspan", "colspan", "headers", "scope", "abbr"],
        "col" | "colgroup" => &["span"],
        "table" => &["summary"],
        _ => &[],
    }
}

/// Elements written as another: QTI has no sectioning elements, and its
/// blockquote takes only blocks.
fn renamed(tag: &str) -> &str {
    match tag {
        "section" | "article" | "aside" | "header" | "footer" | "main" | "nav" | "figure" | "figcaption" | "center" | "blockquote" => "div",
        _ => tag,
    }
}

fn is_block(tag: &str) -> bool {
    structural(tag).is_some() || TEXT_BLOCKS.contains(&tag) || FLOW_BLOCKS.contains(&tag)
}

static BLANK_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^blank_(.+)$").unwrap());
static SIZE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+%?$").unwrap());

/// Turns Canvas HTML into a QTI body fragment, and collects diagnostics
/// for one item.
pub(crate) struct Converter<'a> {
    /// The absolute URL that relative links resolve against.
    pub base: Option<&'a url::Url>,
    /// The interaction for each fill-in blank's span, by blank ID.
    pub blanks: Option<BTreeMap<String, Xml>>,
    /// The blanks the text held.
    pub used: BTreeSet<String>,
    /// Formula variables, written `` `name` `` in text.
    pub vars: Vec<String>,
    pub package: &'a mut Package,
    /// The item, for diagnostics.
    pub location: String,
    /// The elements enclosing the node being written.
    ancestors: Vec<String>,
}

impl<'a> Converter<'a> {
    pub fn new(base: Option<&'a url::Url>, package: &'a mut Package, location: impl Into<String>) -> Self {
        Converter { base, blanks: None, used: BTreeSet::new(), vars: Vec::new(), package, location: location.into(), ancestors: Vec::new() }
    }

    pub fn warn(&mut self, code: Code, message: String) {
        self.package.warn(code, &self.location, message);
    }

    pub fn convert(&mut self, src: &str) -> String {
        let nodes = html::parse(src, "div");
        let mut b = String::new();
        for n in &nodes {
            self.node(&mut b, n, false);
        }
        b
    }

    /// Writes `n`. `inline_only` is set where only inline content is
    /// allowed, so that blocks are unwrapped.
    fn node(&mut self, b: &mut String, n: &Node, inline_only: bool) {
        let e = match n {
            Node::Text(t) => return self.text(b, t),
            Node::Comment(_) => return,
            Node::Element(e) => e,
        };
        let tag = renamed(&e.name);
        if tag == "span" {
            if let (Some(blanks), Some(m)) = (&self.blanks, BLANK_ID.captures(e.attr("id"))) {
                self.used.insert(m[1].to_string());
                if let Some(interaction) = blanks.get(&m[1]) {
                    interaction.write(b, "");
                    return;
                }
            }
        }
        if DROPPED.contains(&tag) {
            if !DROPPED_SILENTLY.contains(&tag) {
                self.warn(Code::HtmlDropped, format!("left out a <{tag}>, which QTI cannot hold"));
            }
            return;
        }
        if (tag == "hr" && inline_only) || (tag == "img" && e.attr("src").is_empty()) {
            return;
        }
        if VOID.contains(&tag) {
            self.open(b, e, tag);
            b.push_str("/>");
            return;
        }
        if tag == "a" && self.ancestors.iter().any(|a| a == "a") {
            return self.children(b, e, inline_only);
        }
        if INLINE.contains(&tag) {
            self.open(b, e, tag);
            b.push('>');
            self.children(b, e, true);
            b.push_str(&format!("</{tag}>"));
            return;
        }
        if !is_block(tag) {
            // Unknown or presentational elements (u, s, font, mark, ...)
            // give way to their content.
            return self.children(b, e, inline_only);
        }
        if inline_only {
            self.children(b, e, true);
            b.push(' ');
            return;
        }
        if let Some(kids) = structural(tag) {
            self.open(b, e, tag);
            b.push('>');
            let ordered;
            let (wrap, children) = if tag == "table" {
                ordered = table_order(e);
                ("", &ordered)
            } else {
                (kids[0], &e.children)
            };
            self.ancestors.push(e.name.clone());
            for k in children {
                match k {
                    Node::Element(ke) if kids.contains(&ke.name.as_str()) => self.node(b, k, false),
                    Node::Text(t) if t.trim().is_empty() => {}
                    _ if !wrap.is_empty() => {
                        b.push_str(&format!("<{wrap}>"));
                        self.node(b, k, false);
                        b.push_str(&format!("</{wrap}>"));
                    }
                    _ => {}
                }
            }
            self.ancestors.pop();
            b.push_str(&format!("</{tag}>"));
            return;
        }
        self.open(b, e, tag);
        b.push('>');
        self.children(b, e, TEXT_BLOCKS.contains(&tag));
        b.push_str(&format!("</{tag}>"));
    }

    fn children(&mut self, b: &mut String, e: &Element, inline_only: bool) {
        self.ancestors.push(e.name.clone());
        for k in &e.children {
            self.node(b, k, inline_only);
        }
        self.ancestors.pop();
    }

    fn open(&mut self, b: &mut String, e: &Element, tag: &str) {
        b.push('<');
        b.push_str(tag);
        let allowed = attrs_allowed(tag);
        let mut has_alt = false;
        for a in &e.attrs {
            if !a.namespace.is_empty() || !(a.key == "class" || allowed.contains(&a.key.as_str())) {
                continue;
            }
            let mut v = a.val.clone();
            match a.key.as_str() {
                "href" | "src" | "longdesc" | "cite" => v = absolute(self.base, &v),
                "width" | "height" | "rowspan" | "colspan" | "span" if !SIZE_RE.is_match(&v) => continue,
                "alt" => has_alt = true,
                _ => {}
            }
            b.push_str(&format!(" {}=\"{}\"", a.key, escape_attr(&v)));
        }
        if tag == "img" && !has_alt {
            b.push_str(" alt=\"\"");
        }
    }

    /// Writes text, turning a formula's `` `name` `` into the variable's
    /// value.
    fn text(&mut self, b: &mut String, s: &str) {
        for i in 0..self.vars.len() {
            let mark = format!("`{}`", self.vars[i]);
            if !s.contains(&mark) {
                continue;
            }
            for (j, part) in s.split(&mark).enumerate() {
                if j > 0 {
                    el("printedVariable", &[("identifier", &self.vars[i])]).write(b, "");
                }
                self.text(b, part);
            }
            return;
        }
        b.push_str(&escape_text(s));
    }
}

/// Makes a link absolute under `base`; absolute URLs, fragments and links
/// that do not parse are kept as written.
pub(crate) fn absolute(base: Option<&url::Url>, v: &str) -> String {
    let Some(base) = base else { return v.to_string() };
    if has_scheme(v) || v.starts_with('#') || v.split(['/', '?', '#']).next().is_some_and(|first| first.contains(':')) {
        return v.to_string();
    }
    match base.join(v) {
        Ok(u) => u.to_string(),
        Err(_) => v.to_string(),
    }
}

/// A table's children in the order XHTML requires (HTML allows tfoot after
/// tbody), with rows outside a section in a tbody.
fn table_order(t: &Element) -> Vec<Node> {
    const ORDER: &[&str] = &["caption", "colgroup", "col", "thead", "tfoot", "tbody"];
    let mut out = Vec::new();
    for (r, section) in ORDER.iter().enumerate() {
        let mut loose: Option<usize> = None;
        for k in &t.children {
            let Node::Element(ke) = k else { continue };
            if ke.name == "tr" {
                if r != ORDER.len() - 1 {
                    continue;
                }
                let at = *loose.get_or_insert_with(|| {
                    out.push(Node::Element(Element { name: "tbody".into(), html: true, ..Default::default() }));
                    out.len() - 1
                });
                if let Node::Element(body) = &mut out[at] {
                    body.children.push(k.clone());
                }
            } else if ke.name == *section {
                out.push(k.clone());
            }
        }
    }
    out
}

static LINK_ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(\s(?:href|src)=")([^"]*)""#).unwrap());

/// Makes the links of an HTML string absolute, leaving the rest as it is.
pub(crate) fn absolute_links(base: Option<&url::Url>, html: &str) -> String {
    LINK_ATTR.replace_all(html, |m: &regex::Captures| format!("{}{}\"", &m[1], absolute(base, &m[2]))).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_html() {
        let base = url::Url::parse("https://canvas.example.edu/").unwrap();
        let mut package = Package::default();
        let mut c = Converter::new(Some(&base), &mut package, "");
        for (src, want) in [
            (r#"<p style="color: red" id="x" data-a="1">Hi <u>there</u></p>"#, "<p>Hi there</p>"),
            ("<span><p>one</p><p>two</p></span>", "<span>one two </span>"),
            (r#"<img src="/courses/1/files/2/preview">"#, r#"<img src="https://canvas.example.edu/courses/1/files/2/preview" alt=""/>"#),
            (r#"<img alt="no source">"#, ""),
            ("<blockquote>quoted</blockquote>", "<div>quoted</div>"),
            ("<ul>loose<li>item</li></ul>", "<ul><li>loose</li><li>item</li></ul>"),
            (
                "<table><tbody><tr><td>b</td></tr></tbody><tfoot><tr><td>f</td></tr></tfoot></table>",
                "<table><tfoot><tr><td>f</td></tr></tfoot><tbody><tr><td>b</td></tr></tbody></table>",
            ),
            (r#"<p>a<iframe src="x"></iframe>b</p>"#, "<p>ab</p>"),
            ("<p>x &lt; y &amp; z</p>", "<p>x &lt; y &amp; z</p>"),
        ] {
            assert_eq!(c.convert(src), want, "convert({src:?})");
        }
        assert_eq!(package.diagnostics.len(), 1);
        assert!(package.diagnostics[0].message.contains("<iframe>"));
    }
}
