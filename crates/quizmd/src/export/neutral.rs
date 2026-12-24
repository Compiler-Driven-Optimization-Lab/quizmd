//! The neutral model: a quiz as written, with nothing of any one
//! learning management system outside the `canvas` fields. Text is
//! Markdown, as in the source.

use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

use crate::inline::{find_blanks, parse_blank2, BlankKind};
use crate::parse::{NumericAnswer, Question, QuestionType, Quiz};

fn is_false(b: &bool) -> bool {
    !*b
}

/// A quiz.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Document {
    /// The version of the format: 2.
    pub quizmd: u8,
    pub title: String,
    /// The instructions, Markdown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shuffle_answers: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_correct_answers: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one_question_at_a_time: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_backtracking: Option<bool>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub seed: String,
    /// What a student can score.
    pub points: f64,
    /// What the front matter's `canvas` table holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canvas: Option<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pools: Vec<Pool>,
    pub items: Vec<Item>,
}

/// A pool: each student gets `pick` of the items that name it.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Pool {
    pub title: String,
    pub pick: usize,
    pub points_each: f64,
}

/// A question or a text region.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Item {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// The text, Markdown. In a fill-in-blanks question it holds the
    /// blanks as `[[...]]`, in the order of `blanks`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// The index of the item's pool in `pools`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<usize>,
    /// Feedback shown whatever the answer.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub feedback: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub if_correct: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub if_incorrect: String,
    /// A worked solution, never shown to students.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub solution: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub canvas_id: String,
    /// The question file the item came from, and its line there.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub file: String,
    pub line: usize,
    #[serde(flatten)]
    pub body: Body,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Choice {
    pub text: String,
    pub correct: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub feedback: String,
    /// The points the choice is worth, when the question varies them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<f64>,
}

/// A numerical answer. `type` is exact, margin, range or precision.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Numeric {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub margin: String,
    /// absolute or percent.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub margin_type: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub min: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub max: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub digits: String,
    /// significant or decimal.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub digits_type: String,
}

/// A blank. `mode` is exact (any of `answers`, without regard to case),
/// contains, close (within `distance` edits), regex or select.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Blank {
    pub mode: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<Choice>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Variable {
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub decimals: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Pair {
    pub prompt: String,
    pub answer: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Category {
    pub name: String,
    pub items: Vec<String>,
}

/// What kind of item this is, and its answer.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Body {
    MultipleChoice {
        choices: Vec<Choice>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shuffle: Option<bool>,
    },
    TrueFalse {
        answer: bool,
    },
    MultipleAnswers {
        choices: Vec<Choice>,
        /// partial or all-or-nothing.
        scoring: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shuffle: Option<bool>,
    },
    ShortAnswer {
        answers: Vec<String>,
    },
    Numerical {
        answers: Vec<Numeric>,
    },
    FillInBlanks {
        blanks: Vec<Blank>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shuffle: Option<bool>,
    },
    Essay {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_words: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_words: Option<i64>,
        #[serde(default, skip_serializing_if = "is_false")]
        word_count: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        spell_check: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rich_text: Option<bool>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        grader_notes: String,
    },
    FileUpload {
        /// The extensions accepted; empty for any.
        types: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_files: Option<i64>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        grader_notes: String,
    },
    Formula {
        formula: String,
        variables: Vec<Variable>,
        variants: usize,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        tolerance: String,
        /// absolute or percent.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        tolerance_type: String,
        #[serde(default, skip_serializing_if = "is_false")]
        scientific: bool,
    },
    Matching {
        pairs: Vec<Pair>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        distractors: Vec<String>,
        scoring: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shuffle: Option<bool>,
    },
    Categorization {
        categories: Vec<Category>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        distractors: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shuffle: Option<bool>,
    },
    Ordering {
        /// In the correct order; Markdown.
        items: Vec<String>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        top_label: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        bottom_label: String,
    },
    /// A passage shown between questions.
    Text {},
    /// A Canvas New Quizzes item, as its API describes it.
    CanvasItem {
        item: Value,
    },
}

fn numeric(n: &NumericAnswer) -> Numeric {
    let kind = match n.kind.as_str() {
        "marginOfError" => "margin",
        "withinARange" => "range",
        "preciseResponse" => "precision",
        _ => "exact",
    };
    let digits_type = match n.precision_type.as_str() {
        "significantDigits" => "significant",
        "decimalPlaces" => "decimal",
        _ => "",
    };
    Numeric {
        kind: kind.into(),
        value: n.value.clone(),
        margin: n.margin.clone(),
        margin_type: n.margin_type.clone(),
        min: n.start.clone(),
        max: n.end.clone(),
        digits: n.precision.clone(),
        digits_type: digits_type.into(),
    }
}

pub(crate) fn blanks(text: &str) -> Vec<Blank> {
    find_blanks(text)
        .iter()
        .filter_map(|s| parse_blank2(&s.text).ok())
        .map(|b| {
            let mode = match b.kind {
                BlankKind::Contains => "contains",
                BlankKind::Close => "close",
                BlankKind::Select => "select",
                BlankKind::Regex if b.accepted.len() == 1 => "regex",
                _ => "exact",
            };
            Blank {
                mode: mode.into(),
                answers: b.accepted.clone(),
                distance: (b.kind == BlankKind::Close).then_some(b.distance),
                options: b.choices.iter().map(|c| Choice { text: c.text.clone(), correct: c.correct, feedback: String::new(), points: None }).collect(),
            }
        })
        .collect()
}

fn body(q: &Question) -> Body {
    use QuestionType as T;
    let set = q.settings.clone().unwrap_or_default();
    let some = |n: i64| (n != 0).then_some(n);
    let scoring = if set.scoring.is_empty() { "partial".to_string() } else { set.scoring.clone() };
    let choices = || -> Vec<Choice> {
        q.choices
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let letter = ((b'a' + i as u8) as char).to_string();
                let points = (!set.answer_points.is_empty()).then(|| set.answer_points.get(&letter).copied().unwrap_or(if c.correct { q.points } else { 0.0 }));
                Choice { text: c.text.clone(), correct: c.correct, feedback: c.feedback.clone(), points }
            })
            .collect()
    };
    match q.kind.unwrap_or(T::Stimulus) {
        T::Choice => Body::MultipleChoice { choices: choices(), shuffle: set.shuffle },
        T::TrueFalse => Body::TrueFalse { answer: q.true_false.unwrap_or(false) },
        T::Multi => Body::MultipleAnswers { choices: choices(), scoring, shuffle: set.shuffle },
        T::Short => Body::ShortAnswer { answers: q.answers.clone() },
        T::Numeric => Body::Numerical { answers: q.numeric.iter().map(numeric).collect() },
        T::Fill => Body::FillInBlanks { blanks: blanks(&q.text), shuffle: set.shuffle },
        T::Essay => Body::Essay {
            min_words: some(set.min_words),
            max_words: some(set.max_words),
            word_count: set.word_count,
            spell_check: set.spell_check,
            rich_text: set.rich_text,
            grader_notes: q.grader_notes.clone(),
        },
        T::Upload => Body::FileUpload {
            types: q.types.split(',').filter(|t| !t.is_empty()).map(String::from).collect(),
            max_files: some(set.max_files),
            grader_notes: q.grader_notes.clone(),
        },
        T::Formula => {
            let f = q.formula.clone().unwrap_or_default();
            Body::Formula {
                formula: f.expr,
                variables: f.vars.iter().map(|v| Variable { name: v.name.clone(), min: v.min, max: v.max, decimals: v.precision }).collect(),
                variants: f.count,
                tolerance: f.margin,
                tolerance_type: f.margin_type,
                scientific: f.scientific,
            }
        }
        T::Matching => Body::Matching {
            pairs: q.matches.iter().map(|m| Pair { prompt: m.prompt.clone(), answer: m.answer.clone() }).collect(),
            distractors: q.distractors.clone(),
            scoring,
            shuffle: set.shuffle,
        },
        T::Category => Body::Categorization {
            categories: q.categories.iter().map(|g| Category { name: g.name.clone(), items: g.items.clone() }).collect(),
            distractors: q.distractors.clone(),
            shuffle: set.shuffle,
        },
        T::Ordering => Body::Ordering { items: q.order.clone(), top_label: q.labels[0].clone(), bottom_label: q.labels[1].clone() },
        T::Verbatim => Body::CanvasItem { item: q.item.as_ref().and_then(|i| serde_json::to_value(i).ok()).unwrap_or(Value::Null) },
        T::Stimulus | T::Include => Body::Text {},
    }
}

/// The neutral model of a quiz read in the 2.0 syntax.
pub fn document(quiz: &Quiz) -> Document {
    let front = quiz.front.clone().unwrap_or_default();
    let mut canvas = serde_json::Map::new();
    for (k, v) in &front {
        match k.as_str() {
            "title" | "instructions" => {}
            "quiz_settings" => {
                canvas.insert("settings".into(), v.clone());
            }
            _ => {
                canvas.insert(k.clone(), v.clone());
            }
        }
    }
    let description = front.get("instructions").and_then(|v| v.as_str()).map(String::from).unwrap_or_else(|| quiz.description.clone());
    let option = |name: &str| quiz.options.get(name).copied();
    Document {
        quizmd: 2,
        title: quiz.title.clone(),
        description,
        shuffle_answers: option("shuffle answers"),
        show_correct_answers: option("show correct answers"),
        one_question_at_a_time: option("one question at a time"),
        allow_backtracking: option("can't go back").map(|b| !b),
        seed: quiz.seed.clone(),
        points: crate::v2::total_points(quiz),
        canvas: (!canvas.is_empty()).then_some(Value::Object(canvas)),
        pools: quiz.pools.iter().map(|p| Pool { title: p.title.clone(), pick: p.pick, points_each: p.points_each }).collect(),
        items: quiz
            .questions
            .iter()
            .map(|q| {
                let text = q.kind == Some(QuestionType::Stimulus);
                Item {
                    key: q.key.clone(),
                    title: q.title.clone(),
                    text: q.text.clone(),
                    points: (!text).then_some(q.points),
                    tags: q.tags.clone(),
                    pool: q.pool,
                    feedback: q.feedback.clone(),
                    if_correct: q.correct.clone(),
                    if_incorrect: q.incorrect.clone(),
                    solution: q.solution.clone(),
                    canvas_id: q.id.clone(),
                    file: q.file.clone(),
                    line: q.line,
                    body: body(q),
                }
            })
            .collect(),
    }
}
