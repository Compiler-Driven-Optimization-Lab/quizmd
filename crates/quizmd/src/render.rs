//! Rendering question text: Markdown to the HTML Canvas stores, with links
//! resolved by a [`LinkResolver`].
//!
//! Everything specific to a Canvas course sits behind two traits.
//! [`Renderer`] is what the compiler needs: Markdown to HTML, front matter
//! templates, and reading included question files. [`LinkResolver`] is
//! what the stock [`MarkdownRenderer`] asks about each link and image, so
//! that a caller who knows a course (its file aliases, pages, synced files
//! and outcomes) can turn `file:alias`, `page:slug`, `outcome:guid` and
//! repository paths into Canvas URLs. The defaults know nothing about a
//! course and behave as `canvas-sync quiz` does outside a course
//! repository.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use crate::error::{Error, Result};
use crate::html::{self, Node};

/// Renders a quiz's text. See the module documentation.
pub trait Renderer {
    /// Converts Markdown text to an HTML fragment. `dir` is the directory
    /// of the question file the text is in, from the repository root, for
    /// links that start with `./` or `../`; `None` for the quiz's own text.
    fn fragment(&self, markdown: &str, dir: Option<&str>) -> Result<String>;

    /// Expands a front matter value that contains `{{`, such as
    /// `due_at: "{{ .Vars.a1_due }}"`. `key` is the value's key.
    fn template(&self, key: &str, text: &str) -> Result<String>;

    /// Reads a file by its slash-separated path from the repository root,
    /// for `Include:` lines.
    fn read_file(&self, path: &str) -> Result<Vec<u8>>;

    /// The names of the files in a directory, given by its path from the
    /// root; `Include:` patterns are matched against them.
    fn list_dir(&self, dir: &str) -> Result<Vec<String>> {
        Err(Error::new(format!("{dir}: this renderer cannot list directories, so Include: patterns are not available")))
    }
}

/// What a link to an outcome resolves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutcomeLink {
    pub url: String,
    /// The text of a link written without any, `[](outcome:guid)`.
    pub label: String,
}

/// Resolves the links and images of rendered Markdown to Canvas URLs.
///
/// Every method has a default, which is what a renderer with no course
/// does: `file:` and `outcome:` links are errors, `page:` links point into
/// an unnamed course, and paths are left as written.
pub trait LinkResolver {
    /// The URL of `file:alias`.
    fn file_alias(&self, alias: &str) -> std::result::Result<String, String> {
        Err(format!("unknown file alias {alias:?}: no URL was given for it"))
    }

    /// The URL of `page:slug`.
    fn page(&self, slug: &str) -> std::result::Result<String, String> {
        Ok(format!("/courses//pages/{slug}"))
    }

    /// The URL and name of `outcome:guid`.
    fn outcome(&self, guid: &str) -> std::result::Result<OutcomeLink, String> {
        Err(format!("unknown outcome {guid:?}: this renderer has no outcomes"))
    }

    /// Whether [`LinkResolver::repo_file`] should be asked about links
    /// that are paths. When false such links are left as written.
    fn resolves_repo_files(&self) -> bool {
        false
    }

    /// The Canvas URL of a repository file, given by its cleaned path from
    /// the repository root: a plain file's (an image's preview URL when
    /// `image` is set) or synced content's. `Ok(None)` when the path is
    /// neither.
    fn repo_file(&self, _path: &str, _image: bool) -> std::result::Result<Option<String>, String> {
        Ok(None)
    }
}

/// A resolver for a course known only by its ID and file aliases, the
/// `render.files` section of canvas-sync's `course.yml`.
#[derive(Debug, Clone, Default)]
pub struct StaticLinks {
    /// The Canvas course ID, for `page:` links.
    pub course_id: String,
    /// Alias to Canvas file URL, for `file:alias` links.
    pub files: BTreeMap<String, String>,
}

impl LinkResolver for StaticLinks {
    fn file_alias(&self, alias: &str) -> std::result::Result<String, String> {
        self.files.get(alias).cloned().ok_or_else(|| format!("unknown file alias {alias:?}: no URL was given for it"))
    }

    fn page(&self, slug: &str) -> std::result::Result<String, String> {
        Ok(format!("/courses/{}/pages/{slug}", self.course_id))
    }
}

/// The stock renderer: GitHub-flavoured Markdown with raw HTML passed
/// through, links resolved by a [`LinkResolver`], `{{ .Vars.name }}`
/// templates, and files read from a root directory.
pub struct MarkdownRenderer {
    /// The repository root, which `Include:` paths are relative to.
    pub root: PathBuf,
    /// The quiz's own directory from the root, for its `./` links.
    pub dir: String,
    pub links: Box<dyn LinkResolver>,
    /// Values for `{{ .Vars.name }}` in front matter.
    pub vars: BTreeMap<String, String>,
    /// Whether a path with no leading / is relative to the file it is
    /// written in, as in quizmd 2.0, rather than to the root.
    pub file_relative: bool,
}

impl MarkdownRenderer {
    /// A renderer rooted at `root` that knows no course.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        MarkdownRenderer { root: root.into(), dir: String::new(), links: Box::new(StaticLinks::default()), vars: BTreeMap::new(), file_relative: false }
    }

    pub fn with_links(mut self, links: impl LinkResolver + 'static) -> Self {
        self.links = Box::new(links);
        self
    }

    pub fn with_vars(mut self, vars: BTreeMap<String, String>) -> Self {
        self.vars = vars;
        self
    }

    /// Resolves `file:`, `page:` and `outcome:` URLs and repository paths
    /// in rendered HTML.
    fn decorate(&self, fragment: &str, dir: &str) -> Result<String> {
        let mut nodes = html::parse(fragment, "body");
        let mut err = None;
        for n in &mut nodes {
            self.walk(n, dir, &mut err);
        }
        match err {
            Some(e) => Err(Error::new(e).coded("link")),
            None => Ok(html::render(&nodes)),
        }
    }

    fn walk(&self, n: &mut Node, dir: &str, err: &mut Option<String>) {
        let Node::Element(e) = n else { return };
        let image = e.name == "img";
        let mut label = None;
        for a in &mut e.attrs {
            if a.key != "href" && a.key != "src" {
                continue;
            }
            let resolved = match a.val.strip_prefix("outcome:") {
                Some(reference) => {
                    let (guid, fragment) = reference.split_once('#').unwrap_or((reference, ""));
                    self.links.outcome(guid).map_err(|e| format!("link outcome:{guid}: {e}")).map(|o| {
                        label = Some(o.label);
                        if fragment.is_empty() {
                            o.url
                        } else {
                            format!("{}#{fragment}", o.url)
                        }
                    })
                }
                None => self.resolve(&a.val, image, dir),
            };
            match resolved {
                Ok(v) => a.val = v,
                Err(e) => {
                    err.get_or_insert(e);
                }
            }
        }
        if let Some(label) = label {
            if e.name == "a" && e.children.is_empty() {
                e.children.push(Node::Text(label));
            }
        }
        for c in &mut e.children {
            self.walk(c, dir, err);
        }
    }

    fn resolve(&self, v: &str, image: bool, dir: &str) -> std::result::Result<String, String> {
        if let Some(alias) = v.strip_prefix("file:") {
            return self.links.file_alias(alias);
        }
        if let Some(slug) = v.strip_prefix("page:") {
            return self.links.page(slug);
        }
        self.repo_file(v, image, dir)
    }

    /// Resolves a link to a file in the repository. A path is from the
    /// repository root, or from the rendered file's directory when it
    /// starts with `./` or `../`. A leading slash may also start a Canvas
    /// path (`/courses/1/pages/x`), which is kept when no repository file
    /// has it; any other path must name one.
    fn repo_file(&self, v: &str, image: bool, dir: &str) -> std::result::Result<String, String> {
        if !self.links.resolves_repo_files() || v.starts_with("//") {
            return Ok(v.to_string());
        }
        let Some(link) = split_link(v) else { return Ok(v.to_string()) };
        if link.path.is_empty() {
            return Ok(v.to_string());
        }
        let rooted = link.path.starts_with('/');
        let p = if link.path.starts_with("./") || link.path.starts_with("../") || (self.file_relative && !rooted) {
            clean_path(&format!("{dir}/{}", link.path))
        } else {
            clean_path(link.path.trim_start_matches('/'))
        };
        if !is_local(&p) {
            if rooted {
                return Ok(v.to_string());
            }
            return Err(format!("link {v} leads outside the course repository"));
        }
        match self.links.repo_file(&p, image)? {
            Some(url) if link.fragment.is_empty() => Ok(url),
            Some(url) => Ok(format!("{url}#{}", link.fragment)),
            None if rooted => Ok(v.to_string()),
            None => Err(format!(
                "link {v}: {p} is not a file the link resolver knows (paths are from the repository root; start a path with ./ for one relative to this file)"
            )),
        }
    }
}

// The reference renders Markdown with goldmark, which writes two things
// differently from comrak: a table cell's alignment as a style, and a
// task list's checkbox with its attributes in another order.
use comrak::nodes::NodeValue;
use std::io::Write as _;

comrak::create_formatter!(GoldmarkHtml, {
    NodeValue::TableCell => |context, node, entering| {
        let header = node.parent().is_some_and(|row| matches!(row.data.borrow().value, NodeValue::TableRow(true)));
        let tag = if header { "th" } else { "td" };
        if !entering {
            context.write_all(format!("</{tag}>").as_bytes())?;
        } else {
            let column = node.preceding_siblings().count() - 1;
            let alignment = node.parent().and_then(|row| row.parent()).and_then(|table| match &table.data.borrow().value {
                NodeValue::Table(t) => t.alignments.get(column).copied(),
                _ => None,
            });
            let style = match alignment {
                Some(comrak::nodes::TableAlignment::Left) => " style=\"text-align:left\"",
                Some(comrak::nodes::TableAlignment::Right) => " style=\"text-align:right\"",
                Some(comrak::nodes::TableAlignment::Center) => " style=\"text-align:center\"",
                _ => "",
            };
            context.cr()?;
            context.write_all(format!("<{tag}{style}>").as_bytes())?;
        }
    },
    NodeValue::TaskItem(symbol) => |context, entering| {
        if entering {
            context.cr()?;
            let checked = if symbol.is_some() { " checked=\"\"" } else { "" };
            context.write_all(format!("<li><input{checked} disabled=\"\" type=\"checkbox\"> ").as_bytes())?;
        } else {
            context.write_all(b"</li>\n")?;
        }
    },
});

static VAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{-?\s*\.Vars\.([A-Za-z_][A-Za-z0-9_]*)\s*-?\}\}").unwrap());

impl Renderer for MarkdownRenderer {
    fn fragment(&self, markdown: &str, dir: Option<&str>) -> Result<String> {
        let mut options = comrak::Options::default();
        options.extension.table = true;
        options.extension.strikethrough = true;
        options.extension.autolink = true;
        options.extension.tasklist = true;
        // Raw HTML passes through so prose can embed Canvas markup.
        options.render.unsafe_ = true;
        let arena = comrak::Arena::new();
        let doc = comrak::parse_document(&arena, markdown, &options);
        let mut out = Vec::new();
        GoldmarkHtml::format_document(doc, &options, &mut out).map_err(|e| Error::new(e.to_string()))?;
        let rendered = String::from_utf8_lossy(&out);
        self.decorate(rendered.strip_suffix('\n').unwrap_or(&rendered), dir.unwrap_or(&self.dir))
    }

    fn template(&self, key: &str, text: &str) -> Result<String> {
        let mut missing = None;
        let out = VAR_RE.replace_all(text, |m: &regex::Captures| match self.vars.get(&m[1]) {
            Some(v) => v.clone(),
            None => {
                missing.get_or_insert(m[1].to_string());
                String::new()
            }
        });
        if let Some(name) = missing {
            return Err(Error::new(format!("header {key}: no variable {name:?} (pass it with --var {name}=value)")));
        }
        if out.contains("{{") {
            return Err(Error::new(format!("header {key}: only {{{{ .Vars.name }}}} templates are supported, not {text:?}")));
        }
        Ok(out.into_owned())
    }

    fn list_dir(&self, dir: &str) -> Result<Vec<String>> {
        if !is_local(dir) && dir != "." {
            return Err(Error::new(format!("{dir} is not a directory inside the root")));
        }
        let path = self.root.join(Path::new(dir));
        self.inside(&path)?;
        let entries = std::fs::read_dir(&path).map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
        Ok(entries.filter_map(|e| e.ok()).filter(|e| e.path().is_file()).filter_map(|e| e.file_name().into_string().ok()).collect())
    }

    fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        if !is_local(path) {
            return Err(Error::new(format!("{path} is not a path inside the course repository")));
        }
        let file = self.root.join(Path::new(path));
        self.inside(&file)?;
        std::fs::read(&file).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => Error::new(format!("open {}: no such file or directory", file.display())),
            _ => Error::new(format!("open {}: {e}", file.display())),
        })
    }
}

/// What an error says when a path leads out of the root by a link.
pub(crate) const OUTSIDE: &str = "outside the root directory";

impl MarkdownRenderer {
    /// In 2.0, a file is read only from under the root, whatever links
    /// its path goes through. (A file that does not exist is left for the
    /// read to report.)
    fn inside(&self, path: &Path) -> Result<()> {
        if !self.file_relative {
            return Ok(());
        }
        match (path.canonicalize(), self.root.canonicalize()) {
            (Ok(real), Ok(root)) if !real.starts_with(&root) => Err(Error::new(format!("{} is a link to a file {OUTSIDE}", path.display()))),
            _ => Ok(()),
        }
    }
}

struct Link {
    /// The path, percent-decoded.
    path: String,
    fragment: String,
}

static SCHEME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9+.-]*:").unwrap());

/// Whether `v` is an absolute URL, one with a scheme.
pub(crate) fn has_scheme(v: &str) -> bool {
    SCHEME_RE.is_match(v)
}

/// Splits a relative link into its path and fragment; `None` for an
/// absolute URL or one that does not parse.
fn split_link(v: &str) -> Option<Link> {
    if has_scheme(v) {
        return None;
    }
    let (rest, fragment) = v.split_once('#').unwrap_or((v, ""));
    let (path, _query) = rest.split_once('?').unwrap_or((rest, ""));
    if path.split('/').next().is_some_and(|first| first.contains(':')) {
        return None;
    }
    Some(Link { path: percent_decode(path)?, fragment: fragment.to_string() })
}

fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Go's `path.Clean`.
pub(crate) fn clean_path(p: &str) -> String {
    let rooted = p.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in p.split('/') {
        match part {
            "" | "." => {}
            ".." => match parts.last() {
                Some(&last) if last != ".." => {
                    parts.pop();
                }
                _ if rooted => {}
                _ => parts.push(".."),
            },
            _ => parts.push(part),
        }
    }
    let joined = parts.join("/");
    match (rooted, joined.is_empty()) {
        (true, _) => format!("/{joined}"),
        (false, true) => ".".into(),
        (false, false) => joined,
    }
}

/// Go's `path.Dir`.
pub(crate) fn dir_of(p: &str) -> String {
    match p.rfind('/') {
        Some(i) => clean_path(&p[..i + 1]),
        None => ".".into(),
    }
}

/// Go's `filepath.IsLocal`: a relative path that stays inside its root.
fn is_local(p: &str) -> bool {
    if p.is_empty() {
        return false;
    }
    let mut depth = 0i32;
    for c in Path::new(p).components() {
        match c {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(clean_path("a/./b/../c"), "a/c");
        assert_eq!(clean_path("../x"), "../x");
        assert_eq!(clean_path(""), ".");
        assert_eq!(dir_of("bank/caches/q.question.md"), "bank/caches");
        assert_eq!(dir_of("q.question.md"), ".");
        assert!(is_local("a/b") && !is_local("../a") && !is_local("/a"));
    }

    #[test]
    fn templates() {
        let r = MarkdownRenderer::new(".").with_vars(BTreeMap::from([("due".to_string(), "2026".to_string())]));
        assert_eq!(r.template("due_at", "{{ .Vars.due }}").unwrap(), "2026");
        assert!(r.template("due_at", "{{ .Vars.other }}").is_err());
        assert!(r.template("due_at", "{{ file \"x\" }}").is_err());
    }
}
