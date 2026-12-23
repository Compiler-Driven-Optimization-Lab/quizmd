//! A small HTML tree, parsed by the HTML5 algorithm and written back the
//! way Go's `golang.org/x/net/html` writes it, so that rendered question
//! text matches the reference byte for byte.

use html5ever::tendril::TendrilSink;
use html5ever::{namespace_url, ns, parse_fragment, LocalName, QualName};
use markup5ever_rcdom::{Handle, NodeData, RcDom};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Node {
    Text(String),
    Comment(String),
    Element(Element),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Element {
    pub name: String,
    /// Whether the element is HTML rather than SVG or MathML.
    pub html: bool,
    pub attrs: Vec<Attr>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Attr {
    /// The namespace prefix (`xlink`, `xml`), empty for ordinary attributes.
    pub namespace: String,
    pub key: String,
    pub val: String,
}

impl Element {
    pub fn attr(&self, key: &str) -> &str {
        self.attrs.iter().find(|a| a.key == key).map(|a| a.val.as_str()).unwrap_or("")
    }
}

/// Parses an HTML fragment as the content of a `context` element.
pub(crate) fn parse(src: &str, context: &str) -> Vec<Node> {
    let name = QualName::new(None, ns!(html), LocalName::from(context));
    let dom = parse_fragment(RcDom::default(), Default::default(), name, Vec::new()).one(src);
    // The fragment's nodes are the children of a root <html> element.
    let root = dom.document.children.borrow().first().cloned();
    root.map(|r| convert_children(&r)).unwrap_or_default()
}

fn convert_children(handle: &Handle) -> Vec<Node> {
    let mut out: Vec<Node> = Vec::new();
    for child in handle.children.borrow().iter() {
        match &child.data {
            NodeData::Text { contents } => {
                let text = contents.borrow().to_string();
                // Adjacent text nodes are one node in Go's tree.
                if let Some(Node::Text(prev)) = out.last_mut() {
                    prev.push_str(&text);
                } else {
                    out.push(Node::Text(text));
                }
            }
            NodeData::Comment { contents } => out.push(Node::Comment(contents.to_string())),
            NodeData::Element { name, attrs, template_contents, .. } => {
                let attrs = attrs
                    .borrow()
                    .iter()
                    .map(|a| Attr {
                        namespace: a.name.prefix.as_ref().map(|p| p.to_string()).unwrap_or_default(),
                        key: a.name.local.to_string(),
                        val: a.value.to_string(),
                    })
                    .collect();
                let children = match template_contents.borrow().as_ref() {
                    Some(contents) => convert_children(contents),
                    None => convert_children(child),
                };
                out.push(Node::Element(Element { name: name.local.to_string(), html: name.ns == ns!(html), attrs, children }));
            }
            _ => {}
        }
    }
    out
}

const VOID: &[&str] = &["area", "base", "br", "col", "embed", "hr", "img", "input", "keygen", "link", "meta", "param", "source", "track", "wbr"];
const LITERAL: &[&str] = &["iframe", "noembed", "noframes", "noscript", "plaintext", "script", "style", "xmp"];

fn escape(out: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '\'' => out.push_str("&#39;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&#34;"),
            '\r' => out.push_str("&#13;"),
            _ => out.push(c),
        }
    }
}

/// Writes nodes as Go's `html.Render` does.
pub(crate) fn render(nodes: &[Node]) -> String {
    let mut out = String::new();
    for n in nodes {
        render_node(&mut out, n);
    }
    out
}

fn render_node(out: &mut String, n: &Node) {
    let e = match n {
        Node::Text(t) => return escape(out, t),
        Node::Comment(c) => {
            out.push_str("<!--");
            out.push_str(&c.replace('&', "&amp;"));
            out.push_str("-->");
            return;
        }
        Node::Element(e) => e,
    };
    out.push('<');
    out.push_str(&e.name);
    for a in &e.attrs {
        out.push(' ');
        if !a.namespace.is_empty() {
            out.push_str(&a.namespace);
            out.push(':');
        }
        out.push_str(&a.key);
        out.push_str("=\"");
        escape(out, &a.val);
        out.push('"');
    }
    if VOID.contains(&e.name.as_str()) {
        out.push_str("/>");
        return;
    }
    out.push('>');
    // An initial newline is added where the parser would drop one.
    if let Some(Node::Text(t)) = e.children.first() {
        if t.starts_with('\n') && matches!(e.name.as_str(), "pre" | "listing" | "textarea") {
            out.push('\n');
        }
    }
    let literal = e.html && LITERAL.contains(&e.name.as_str());
    for c in &e.children {
        match c {
            Node::Text(t) if literal => out.push_str(t),
            _ => render_node(out, c),
        }
    }
    if e.name == "plaintext" {
        return;
    }
    out.push_str("</");
    out.push_str(&e.name);
    out.push('>');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_like_go() {
        for (src, want) in [
            ("<p>a &amp; b &quot;c&quot;</p>", "<p>a &amp; b &#34;c&#34;</p>"),
            ("<p>x<br>y <img src=\"a.png\" alt=\"it's\"></p>", "<p>x<br/>y <img src=\"a.png\" alt=\"it&#39;s\"/></p>"),
            ("<table><tr><td>a</td></tr></table>", "<table><tbody><tr><td>a</td></tr></tbody></table>"),
            ("text <!-- note -->", "text <!-- note -->"),
        ] {
            assert_eq!(render(&parse(src, "body")), want);
        }
    }
}
