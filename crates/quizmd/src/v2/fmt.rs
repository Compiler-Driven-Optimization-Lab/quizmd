//! `quizmd fmt`: the canonical layout of a 2.0 file. Only markers change:
//! questions are numbered and choices lettered in order, keywords take
//! their canonical spelling, and aliases their canonical form. Text,
//! comments and front matter are left as written.

use super::lex::{expand_tabs, fence_closes, fence_open, Element, Kw, Lexer, Mode, Tok};
use crate::diag::{Diagnostic, Diags};

/// The index of the first line after the front matter, if there is one.
pub(crate) fn body_start(lines: &[&str]) -> usize {
    match lines.first() {
        Some(l) if l.starts_with("---") => (1..lines.len()).find(|&i| lines[i].trim_end() == "---").map(|i| i + 1).unwrap_or(0),
        _ => 0,
    }
}

/// Formats a file, or returns what is wrong with it: a file with errors
/// is not rewritten.
pub fn format(name: &str, src: &str) -> Result<String, Vec<Diagnostic>> {
    let text = src.strip_prefix('\u{feff}').unwrap_or(src).replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let first = body_start(&lines);
    let mut d = Diags::new(name);
    let elements = Lexer { lines: &lines, keep_comments: true }.run(first, &mut d);
    if d.errors() > 0 {
        return Err(d.list);
    }
    let mut out: Vec<String> = lines[..first].iter().map(|l| l.to_string()).collect();
    let mut cursor = first;
    let mut number = 0;
    let mut letter = 0usize;
    for e in &elements {
        // Lines between elements are blank; one is enough.
        if e.line - 1 > cursor && !out.is_empty() {
            out.push(String::new());
        }
        let marker = match &e.tok {
            Tok::Question => {
                number += 1;
                letter = 0;
                Some(format!("{number}."))
            }
            Tok::Choice { correct, letter: old } => {
                let l = if letter < 26 { (b'a' + letter as u8) as char } else { *old };
                letter += 1;
                Some(format!("{}{l})", if *correct { "*" } else { "" }))
            }
            Tok::Checkbox { correct } => Some(if *correct { "[x]".to_string() } else { "[ ]".to_string() }),
            Tok::Numeric => Some("=".to_string()),
            Tok::Kw(k) => Some(format!("{}:", k.name())),
            Tok::Heading | Tok::CanvasItem | Tok::Comment | Tok::Bad => None,
        };
        match marker {
            Some(marker) => rewrite(e, &marker, &lines, &mut out),
            None => out.extend(lines[e.line - 1..e.end].iter().map(|l| l.to_string())),
        }
        cursor = e.end;
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    Ok(out.join("\n") + "\n")
}

fn is_ws(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\u{a0}'
}

/// Writes an element with its marker replaced by `marker`.
fn rewrite(e: &Element, marker: &str, lines: &[&str], out: &mut Vec<String>) {
    let line = lines[e.line - 1];
    let rest = line[e.marker.len()..].trim_start_matches(is_ws);
    let old_column = expand_tabs(&line[..line.len() - rest.len()]).chars().count();
    let mode = match &e.tok {
        Tok::Kw(k) => k.mode(),
        Tok::Numeric => Mode::Line,
        _ => Mode::Block,
    };
    // Markers of answers and questions are padded to four columns, so
    // that their text lines up; a keyword takes one space.
    let width = match &e.tok {
        Tok::Kw(_) => marker.len() + 1,
        _ => (marker.len() + 1).max(4),
    };
    let value = match &e.tok {
        Tok::Numeric => rest.trim().replace("+/-", "+-").replace('±', "+-"),
        Tok::Kw(Kw::Essay) => String::new(),
        _ if mode == Mode::Block => rest.to_string(),
        _ => rest.trim().to_string(),
    };
    // Which lines of the body are a code block that starts at the margin:
    // those stay where they are. The rule is the lexer's.
    let raw = &lines[e.line..e.end];
    let mut fenced = Vec::with_capacity(raw.len());
    let mut open: Option<String> = None;
    for l in raw {
        match &open {
            Some(delim) => {
                fenced.push(true);
                if fence_closes(l, delim) {
                    open = None;
                }
            }
            None => match fence_open(l) {
                Some((delim, _)) => {
                    fenced.push(true);
                    open = Some(delim);
                }
                None => fenced.push(false),
            },
        }
    }
    // Continuation lines move with the text column, which keeps their
    // indentation relative to it. Tabs in their indentation become
    // spaces first, so that every line moves by the same amount. A marker
    // that stands alone on its line has no text column to keep to: its
    // text stays as written.
    let mut delta = if rest.is_empty() { 0 } else { width as isize - old_column as isize };
    let body: Vec<String> = raw
        .iter()
        .zip(&fenced)
        .map(|(l, fenced)| {
            let text = l.trim_start_matches(is_ws);
            if *fenced || delta == 0 || text.is_empty() {
                l.to_string()
            } else {
                format!("{}{text}", " ".repeat(expand_tabs(&l[..l.len() - text.len()]).chars().count()))
            }
        })
        .collect();
    let indent = |l: &str| (l.len() - l.trim_start_matches(' ').len()) as isize;
    let movable = body.iter().zip(&fenced).all(|(l, fenced)| *fenced || l.trim().is_empty() || indent(l) + delta >= 2);
    let marker_width = if movable {
        width
    } else {
        delta = 0;
        old_column.max(marker.len() + 1)
    };
    if value.is_empty() {
        out.push(marker.to_string());
    } else {
        out.push(format!("{marker:<marker_width$}{value}"));
    }
    for (l, fenced) in body.iter().zip(&fenced) {
        if *fenced || l.trim().is_empty() || delta == 0 {
            out.push(l.to_string());
        } else if delta > 0 {
            out.push(format!("{}{l}", " ".repeat(delta as usize)));
        } else {
            // Movable: every such line has at least -delta spaces.
            out.push(l[(-delta) as usize..].to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format;

    #[test]
    fn formats() {
        let src = "---\ntitle: T\n---\n\n\n\n3. First\n   goes on\nPOINTS:   2 pts\n*c) yes\nb)      no\n        more\n\n7.  Second\n[*] a\n[]  b\n=   1 +/- 2\n___\n";
        let want = "---\ntitle: T\n---\n\n1.  First\n    goes on\nPoints: 2 pts\n*a) yes\nb)  no\n    more\n\n2.  Second\n[x] a\n[ ] b\n=   1 +- 2\nEssay:\n";
        let got = format("t", src).unwrap();
        assert_eq!(got, want);
        assert_eq!(format("t", &got).unwrap(), got);
        assert!(format("t", "1. x\nbad line\n").is_err());
    }

    /// A marker alone on its line leaves its text where it is, however
    /// often the file is formatted.
    #[test]
    fn marker_alone() {
        for src in [
            "---\ntitle: T\n---\n\n1. Q\n*a)        \n  x\nb) y\n",
            "---\ntitle: T\n---\n\n1.      \n  héllo wörld\n*a) x\nb) y\n",
            "---\ntitle: T\n---\n\n1.\n  What is 2 + 2?\n=   4\n",
            "---\ntitle: T\n---\n\n1.  Q\n=   4\nFeedback:\n  multi\n\n      code\n",
        ] {
            let once = format("t", src).unwrap();
            assert_eq!(format("t", &once).unwrap(), once, "{src:?}");
            for text in ["  x", "  héllo wörld", "  What is 2 + 2?", "  multi\n\n      code"] {
                assert_eq!(src.contains(text), once.contains(text), "{src:?} lost {text:?}");
            }
        }
    }

    /// A fence line of another kind inside a fenced block does not end it.
    #[test]
    fn fence_within_fence() {
        let src = "---\ntitle: T\n---\n\n1. Q\n~~~\n```\n~~~\n       code7\n*a) x\nb) y\n";
        let got = format("t", src).unwrap();
        assert!(got.contains("\n~~~\n```\n~~~\n        code7\n"), "{got}");
    }
}
