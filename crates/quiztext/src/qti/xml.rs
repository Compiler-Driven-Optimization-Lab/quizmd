//! A minimal XML writer whose output matches the reference's.

/// An XML element under construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Node {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub kids: Vec<Kid>,
}

/// A child: an element, text (escaped when written) or raw markup (written
/// as is: already valid XML).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Kid {
    El(Node),
    Text(String),
    Raw(String),
}

impl From<Node> for Kid {
    fn from(n: Node) -> Kid {
        Kid::El(n)
    }
}

pub(crate) fn el(name: &str, attrs: &[(&str, &str)]) -> Node {
    Node { name: name.to_string(), attrs: attrs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), kids: Vec::new() }
}

pub(crate) fn text(s: impl Into<String>) -> Kid {
    Kid::Text(s.into())
}

pub(crate) fn raw(s: impl Into<String>) -> Kid {
    Kid::Raw(s.into())
}

impl Node {
    pub fn add(mut self, kid: impl Into<Kid>) -> Node {
        self.kids.push(kid.into());
        self
    }

    pub fn add_all<K: Into<Kid>>(mut self, kids: impl IntoIterator<Item = K>) -> Node {
        self.kids.extend(kids.into_iter().map(Into::into));
        self
    }

    pub fn push(&mut self, kid: impl Into<Kid>) {
        self.kids.push(kid.into());
    }

    pub fn attr(mut self, key: &str, value: &str) -> Node {
        self.attrs.push((key.to_string(), value.to_string()));
        self
    }

    pub fn set_attr(&mut self, key: &str, value: &str) {
        match self.attrs.iter_mut().find(|(k, _)| k == key) {
            Some(a) => a.1 = value.to_string(),
            None => self.attrs.push((key.to_string(), value.to_string())),
        }
    }

    /// Serializes the element, indenting elements whose children are all
    /// elements, and leaving mixed content (such as HTML) as it is.
    pub fn write(&self, b: &mut String, indent: &str) {
        b.push('<');
        b.push_str(&self.name);
        for (k, v) in &self.attrs {
            b.push_str(&format!(" {k}=\"{}\"", escape_attr(v)));
        }
        if self.kids.is_empty() {
            b.push_str("/>");
            return;
        }
        b.push('>');
        let elements_only = self.kids.iter().all(|k| matches!(k, Kid::El(_)));
        for k in &self.kids {
            match k {
                Kid::El(n) if elements_only => {
                    b.push('\n');
                    b.push_str(indent);
                    b.push_str("  ");
                    n.write(b, &format!("{indent}  "));
                }
                Kid::El(n) => n.write(b, indent),
                Kid::Text(t) => b.push_str(&escape_text(t)),
                Kid::Raw(r) => b.push_str(r),
            }
        }
        if elements_only {
            b.push('\n');
            b.push_str(indent);
        }
        b.push_str(&format!("</{}>", self.name));
    }

    #[cfg(test)]
    pub fn to_xml(&self) -> String {
        let mut b = String::new();
        self.write(&mut b, "");
        b
    }
}

pub(crate) fn document(root: &Node) -> Vec<u8> {
    let mut b = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    root.write(&mut b, "");
    b.push('\n');
    b.into_bytes()
}

pub(crate) fn escape_text(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub(crate) fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;").replace('\n', "&#10;")
}

/// The text of an HTML fragment.
pub(crate) fn plain(html: &str) -> String {
    let mut b = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => b.push(c),
            _ => {}
        }
    }
    unescape(&b).trim().to_string()
}

/// Decodes character references as an HTML parser does in text.
fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    // Escape the markup characters that are not references, so that the
    // parser only decodes.
    let nodes = crate::html::parse(&s.replace('<', "&lt;"), "body");
    nodes
        .iter()
        .map(|n| match n {
            crate::html::Node::Text(t) => t.as_str(),
            _ => "",
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_like_the_reference() {
        let n = el("a", &[("k", "x\"<&\n")]).add(el("b", &[]).add(text("1 < 2 & 3"))).add(el("c", &[]));
        assert_eq!(n.to_xml(), "<a k=\"x&quot;&lt;&amp;&#10;\">\n  <b>1 &lt; 2 &amp; 3</b>\n  <c/>\n</a>");
        assert_eq!(plain("<p>a &amp; b&nbsp;<b>c</b> </p>"), "a & b\u{a0}c");
    }
}
