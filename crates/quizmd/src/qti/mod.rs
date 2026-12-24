//! Writing quizzes as QTI packages.
//!
//! [`Version::V1_2`] is QTI 1.2 in the form Canvas itself exports New
//! Quizzes in, which Canvas imports back as a New Quiz with every question
//! type intact. [`Version::V2_1`] is an IMS QTI 2.1 content package
//! (`imsmanifest.xml`, an `assessmentTest` and an `assessmentItem` per
//! question) for other assessment systems.
//!
//! # What an export reports
//!
//! An export fails, with an [`Error`], only when the quiz cannot be
//! written at all: it has no questions to export, or an item's data is
//! malformed (an unknown numeric answer type, a formula that does not
//! parse). Everything a format merely cannot express is **not fatal**: the
//! export goes on, and the [`Package`] lists a [`Diagnostic`] for each
//! thing that was left out or approximated. In particular a question whose
//! type a format has no form for (a hot spot question in either version,
//! say) is left out of the package and reported with
//! [`Code::UnsupportedQuestionType`], naming the item, its type and the
//! format. Callers who would rather fail can check
//! [`Package::omitted`].

mod html;
mod v12;
mod v21;
mod xml;

use std::collections::BTreeMap;
use std::fmt;
use std::io::{Seek, Write};

use crate::error::{Error, Result};
use crate::model::File;

/// The QTI version to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    /// QTI 1.2 as Canvas exports New Quizzes.
    V1_2,
    /// IMS QTI 2.1.
    V2_1,
}

impl Version {
    /// The version as people write it: `1.2` or `2.1`.
    pub fn name(self) -> &'static str {
        match self {
            Version::V1_2 => "1.2",
            Version::V2_1 => "2.1",
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "QTI {}", self.name())
    }
}

impl std::str::FromStr for Version {
    type Err = Error;

    fn from_str(s: &str) -> Result<Version> {
        match s {
            "1.2" => Ok(Version::V1_2),
            "2.1" => Ok(Version::V2_1),
            _ => Err(Error::new(format!("QTI version is 1.2 or 2.1, not {s:?}"))),
        }
    }
}

/// Options for an export.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// A Canvas address such as `https://canvas.example.edu`, which makes
    /// relative links and images absolute. Empty leaves them as they are.
    pub base_url: String,
}

/// What kind of thing a [`Diagnostic`] reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Code {
    /// The question's type has no form in the chosen QTI version, so the
    /// question was left out of the package. Hot spot questions are the
    /// usual case; so is a formula or blank scored in a way the version
    /// cannot write.
    UnsupportedQuestionType,
    /// An item bank entry was left out: its questions are in a bank the
    /// export cannot read.
    BankEntryOmitted,
    /// A limit on an upload's file types or count does not survive.
    UploadLimitDropped,
    /// An answer is matched more loosely or more strictly than in Canvas:
    /// an edit-distance blank exported as an exact match.
    AnswerApproximated,
    /// A blank's regular expression has no XML Schema form, so the blank
    /// is left for a grader.
    RegexUnsupported,
    /// An HTML element QTI cannot hold was left out of some text.
    HtmlDropped,
    /// A pool was left out: the format's form for pools is not one this
    /// exporter is known to write correctly.
    PoolUnsupported,
}

impl Code {
    /// The code as diagnostics print it.
    pub fn name(self) -> &'static str {
        match self {
            Code::UnsupportedQuestionType => "unsupported-question-type",
            Code::BankEntryOmitted => "bank-entry-omitted",
            Code::UploadLimitDropped => "upload-limit-dropped",
            Code::AnswerApproximated => "answer-approximated",
            Code::RegexUnsupported => "regex-unsupported",
            Code::HtmlDropped => "html-dropped",
            Code::PoolUnsupported => "pool-unsupported",
        }
    }
}

/// Something an export could not carry over exactly. Not an error: the
/// package was still written. It prints as `item 3: message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: Code,
    /// Where in the quiz: `item 3` (counting every item of the quiz from
    /// 1) or `instructions`.
    pub location: String,
    pub message: String,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.location.is_empty() {
            f.write_str(&self.message)
        } else {
            write!(f, "{}: {}", self.location, self.message)
        }
    }
}

/// An exported quiz: its files by their path in the zip.
#[derive(Debug, Clone, Default)]
pub struct Package {
    pub files: BTreeMap<String, Vec<u8>>,
    /// What could not be carried over exactly, in the order found.
    pub diagnostics: Vec<Diagnostic>,
}

impl Package {
    /// The diagnostics for questions and bank entries that were left out
    /// of the package altogether.
    pub fn omitted(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().filter(|d| matches!(d.code, Code::UnsupportedQuestionType | Code::BankEntryOmitted | Code::PoolUnsupported))
    }

    /// The file names in the order they are zipped: the manifest first.
    pub fn file_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.files.keys().map(String::as_str).collect();
        names.sort_by_key(|n| (*n != "imsmanifest.xml", *n));
        names
    }

    /// Writes the package as a zip archive, manifest first.
    pub fn zip<W: Write + Seek>(&self, w: W) -> std::io::Result<()> {
        let mut z = zip::ZipWriter::new(w);
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for name in self.file_names() {
            z.start_file(name, options)?;
            z.write_all(&self.files[name])?;
        }
        z.finish()?;
        Ok(())
    }

    pub(crate) fn warn(&mut self, code: Code, location: &str, message: String) {
        let d = Diagnostic { code, location: location.to_string(), message };
        if !self.diagnostics.contains(&d) {
            self.diagnostics.push(d);
        }
    }
}

/// Why one item could not be written.
/// Reports each pool of `f` as left out of `target`, which has no form
/// for pools that is known to work. Callers skip the pools' items.
pub(crate) fn omit_pools(f: &File, target: &str, p: &mut Package) {
    for (i, pool) in f.pools.iter().enumerate() {
        let members = f.items.iter().filter(|it| it.pool == Some(i)).count();
        p.warn(
            Code::PoolUnsupported,
            &format!("pool {:?}", pool.title),
            format!("left out the pool and its {members} question(s): pools are not yet verified for {target}"),
        );
    }
}

/// The quiz without its pools and their questions: what a format with no
/// form for pools is given. Its total is what is left.
pub(crate) fn without_pools(f: &File) -> File {
    let mut flat = f.clone();
    let pooled: f64 = f.pools.iter().map(|p| p.pick as f64 * p.points_each).sum();
    flat.points_possible = (f.points_possible - pooled).max(0.0);
    flat.pools.clear();
    flat.items.retain(|it| it.pool.is_none());
    for (i, it) in flat.items.iter_mut().enumerate() {
        it.position = i as i64 + 1;
    }
    flat
}

/// The quiz as Canvas's API describes it, which has no pools: the pools
/// and their questions are left out, and reported.
pub fn canvas_yaml(f: &File) -> Result<(String, Vec<Diagnostic>)> {
    let mut p = Package::default();
    omit_pools(f, "the Canvas API", &mut p);
    Ok((without_pools(f).to_yaml()?, p.diagnostics))
}

pub(crate) enum ItemError {
    /// The format has no form for it: the item is left out, with a
    /// diagnostic.
    Unsupported(String),
    /// Its data is malformed: the export fails.
    Invalid(String),
}

/// Writes a quiz as a QTI package of the given version.
pub fn export(f: &File, version: Version, options: &Options) -> Result<Package> {
    match version {
        Version::V1_2 => v12::export(f, options),
        Version::V2_1 => v21::export(f, options),
    }
}

/// A stable identifier for `s`, of the form Canvas uses.
pub fn hash_id(s: &str) -> String {
    use sha2::{Digest, Sha256};
    let sum = Sha256::digest(s.as_bytes());
    format!("g{}", sum[..16].iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// Go's `kind.Slugify`: lowercase ASCII letters and digits, dashes
/// between.
pub(crate) fn slugify(s: &str) -> String {
    let mut b = String::new();
    let mut dash = false;
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            b.push(c);
            dash = false;
        } else if !dash && !b.is_empty() {
            b.push('-');
            dash = true;
        }
    }
    let slug = b.strip_suffix('-').unwrap_or(&b);
    if slug.is_empty() {
        "untitled".into()
    } else {
        slug.to_string()
    }
}

/// Parses the base URL that relative links resolve against.
pub(crate) fn base_url(options: &Options) -> Result<Option<url::Url>> {
    if options.base_url.is_empty() {
        return Ok(None);
    }
    let s = format!("{}/", options.base_url.strip_suffix('/').unwrap_or(&options.base_url));
    url::Url::parse(&s).map(Some).map_err(|e| Error::new(format!("base URL {:?}: {e}", options.base_url)))
}
