//! The structured quiz that sits between the parser and the exporters: a
//! quiz as Canvas's New Quizzes API describes it, which is also the shape
//! of a `name.quiz.yml` file.
//!
//! An item's `entry` keeps the API's own structure (`item_body`,
//! `interaction_data`, `scoring_data`, ...) as a JSON-like map, so that
//! items written by hand or pulled from Canvas pass through unchanged.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::error::{Error, Result};
use crate::gofmt;

/// A quiz: its settings, instructions and items.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    #[serde(default, deserialize_with = "scalar")]
    pub title: String,
    #[serde(default)]
    pub published: bool,
    #[serde(default, serialize_with = "go_float")]
    pub points_possible: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub grading_type: String,
    /// The assignment group's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    /// The outcomes the quiz is aligned with, by vendor_guid. They are
    /// carried in the model but no exporter writes them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outcomes: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub due_at: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unlock_at: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lock_at: String,
    #[serde(default, rename = "quiz_settings", skip_serializing_if = "Option::is_none")]
    pub settings: Option<Map<String, Value>>,
    /// HTML.
    #[serde(default)]
    pub instructions: String,
    #[serde(default)]
    pub items: Vec<Item>,
    /// Pools, which an item names by index. Canvas's API has no form for
    /// them; exporters that have none either leave their members out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pools: Vec<Pool>,

    /// Whether the quiz was written in the 2.0 syntax. The QTI 2.1 writer
    /// then scores as the standard defines; for a 1.x quiz it writes what
    /// the Go reference writes, byte for byte, defects included.
    #[serde(skip)]
    pub syntax2: bool,
}

/// A pool: each student gets `pick` of the items that name it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pool {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub pick: usize,
    #[serde(default, serialize_with = "go_float")]
    pub points_each: f64,
}

/// One quiz entry. `entry_type` is `Item` (a question), `Stimulus` (a
/// passage that questions refer to) or `BankEntry` (a link to an item
/// bank).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    #[serde(default, deserialize_with = "scalar", skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default)]
    pub position: i64,
    #[serde(default, serialize_with = "go_float")]
    pub points_possible: f64,
    #[serde(default)]
    pub entry_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub properties: Option<Map<String, Value>>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub entry: Map<String, Value>,
    /// The index of the pool the item is a member of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<usize>,    /// The question's `Key:` in a 2.0 quiz. An item with one is named by
    /// it in a package, so that it is the same item after questions are
    /// added or moved around it.
    #[serde(skip)]
    pub key: String,
}

/// Reads a string field that YAML may have typed as a number.
fn scalar<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<String, D::Error> {
    Ok(str(&Value::deserialize(d)?))
}

fn null_as_empty<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Map<String, Value>, D::Error> {
    Ok(Option::<Map<String, Value>>::deserialize(d)?.unwrap_or_default())
}

/// Writes a whole number without a fraction, as Go's YAML encoder does.
fn go_float<S: Serializer>(f: &f64, s: S) -> std::result::Result<S::Ok, S::Error> {
    if f.fract() == 0.0 && f.abs() < 1e15 {
        s.serialize_i64(*f as i64)
    } else {
        s.serialize_f64(*f)
    }
}

impl File {
    /// Reads a structured quiz file (`name.quiz.yml`).
    pub fn from_yaml(data: &str) -> Result<File> {
        let f: File = serde_yaml_ng::from_str(data).map_err(|e| Error::new(e.to_string()))?;
        if f.title.is_empty() {
            return Err(Error::new("quiz needs a title"));
        }
        for (i, it) in f.items.iter().enumerate() {
            match it.entry_type.as_str() {
                "Item" => {}
                // The API creates only questions.
                "Stimulus" | "BankEntry" if it.id.is_empty() => {
                    return Err(Error::new(format!("item {}: a {} can only be added in Canvas", i + 1, it.entry_type)));
                }
                "Stimulus" | "BankEntry" => {}
                _ => return Err(Error::new(format!("item {}: entry_type must be Item, Stimulus or BankEntry", i + 1))),
            }
        }
        Ok(f)
    }

    /// Writes the quiz as a structured quiz file.
    pub fn to_yaml(&self) -> Result<String> {
        serde_yaml_ng::to_string(self).map_err(|e| Error::new(e.to_string()))
    }
}

// Helpers for reading entries the way the reference does: missing keys and
// values of another type read as nothing rather than as errors.

static NULL: Value = Value::Null;

/// `v[key]`, or null when `v` is not a map or lacks the key.
pub(crate) fn field<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or(&NULL)
}

/// `m[key]`, or null.
pub(crate) fn get<'a>(m: &'a Map<String, Value>, key: &str) -> &'a Value {
    m.get(key).unwrap_or(&NULL)
}

/// `v` as a list; empty when it is not one.
pub(crate) fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}

/// `v` printed as Go's `fmt.Sprint` prints it, with null as "".
pub(crate) fn str(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::String(s) => s.clone(),
        Value::Number(n) => match (n.as_i64(), n.as_u64(), n.as_f64()) {
            (Some(i), _, _) => i.to_string(),
            (_, Some(u), _) => u.to_string(),
            (_, _, Some(f)) => gofmt::float(f),
            _ => n.to_string(),
        },
        Value::Array(a) => format!("[{}]", a.iter().map(str).collect::<Vec<_>>().join(" ")),
        Value::Object(m) => format!("map[{}]", m.iter().map(|(k, v)| format!("{k}:{}", str(v))).collect::<Vec<_>>().join(" ")),
    }
}

/// `v` as a number, by way of its printed form; 0 when it is not one.
pub(crate) fn num64(v: &Value) -> f64 {
    gofmt::parse_float(&str(v)).unwrap_or(0.0)
}

pub(crate) fn is_true(v: &Value) -> bool {
    v == &Value::Bool(true)
}

pub(crate) fn is_false(v: &Value) -> bool {
    v == &Value::Bool(false)
}
