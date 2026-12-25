//! The cases of canvas-sync's internal/qti/qti12_test.go and qti_test.go.
//! `TestPlainNumber`, `TestConvertHTML`, `TestXSDPattern` and
//! `TestSolutionRounding` are unit tests in the library.

mod common;

use std::collections::BTreeMap;
use std::io::Cursor;

use quizmd::model::{File, Item};
use quizmd::qti::{export, hash_id, Code, Options, Package, Version};
use quizmd::{compile, MarkdownRenderer, StaticLinks};
use regex::Regex;
use serde_json::{json, Map, Value};

use common::EVERY_TYPE;

fn exported(version: Version, src: &str) -> Package {
    let root = tempfile::tempdir().unwrap();
    let r = MarkdownRenderer::new(root.path()).with_links(StaticLinks { course_id: "1".into(), files: BTreeMap::new() });
    let f = compile(src, &r).unwrap();
    // The reference's tests go through the YAML file, so these do too.
    let f = File::from_yaml(&f.to_yaml().unwrap()).unwrap();
    export(&f, version, &Options { base_url: "https://canvas.example.edu".into() }).unwrap()
}

fn well_formed(p: &Package) {
    for (name, data) in &p.files {
        let text = std::str::from_utf8(data).unwrap();
        if let Err(e) = roxmltree::Document::parse(text) {
            panic!("{name} is not well-formed: {e}\n{text}");
        }
    }
}

fn file<'a>(p: &'a Package, name: &str) -> &'a str {
    std::str::from_utf8(p.files.get(name).unwrap_or_else(|| panic!("no {name} in {:?}", p.file_names()))).unwrap()
}

fn item(entry_type: &str, points: f64, entry: Value) -> Item {
    let entry: Map<String, Value> = entry.as_object().unwrap().clone();
    Item { entry_type: entry_type.into(), points_possible: points, entry, ..Item::default() }
}

fn messages(p: &Package) -> Vec<String> {
    p.diagnostics.iter().map(|d| d.to_string()).collect()
}

#[test]
fn export12_every_type() {
    let src = EVERY_TYPE.replacen("---\ntitle: Caches\n---\n", "---\ntitle: Caches\n---\nShuffle answers: true\n", 1)
        + "
---
answer_points: {b: 0.5}
shuffle: false
---
14. Which is closest?
*a) L1
b)  L2

---
max_words: 100
spell_check: true
---
15. Explain [the cache](/courses/1/pages/caches).
____

---
shuffle: true
---
16. Match.
Match: a -> x
Match: b -> y

17. Exactly?
=   42
";
    let p = exported(Version::V1_2, &src);
    assert_eq!(p.files.len(), 3);
    well_formed(&p);
    let id = hash_id("Caches");
    let doc = file(&p, &format!("{id}/{id}.xml"));
    let items: Vec<&str> = Regex::new(r"(?s)<item .*?</item>").unwrap().find_iter(doc).map(|m| m.as_str()).collect();
    assert_eq!(items.len(), 17);
    let wants: [(usize, &[&str]); 17] = [
        (
            1,
            &[
                "<fieldentry>multiple_choice_question</fieldentry>",
                r#"<render_choice shuffle="Yes">"#,
                r#"<displayfeedback feedbacktype="Response" linkrefid=""#,
                r#"<itemfeedback ident="correct_fb">"#,
                r#"<itemfeedback ident="general_fb">"#,
                r#"<itemfeedback ident="general_incorrect_fb">"#,
                r#"<setvar action="Set" varname="SCORE">100</setvar>"#,
            ],
        ),
        (2, &["true_false_question", r#"<varequal respident="response1">false_choice</varequal>"#]),
        (3, &["multiple_answers_question", "<fieldentry>PartialScore</fieldentry>", r#"rcardinality="Multiple""#, "<not>"]),
        (
            4,
            &[
                "numerical_question",
                r#"<varequal respident="response1" margintype="absolute" margin="0.5">6</varequal>"#,
                r#"<vargte respident="response1">5.5</vargte>"#,
                r#"<varlte respident="response1">6.5</varlte>"#,
            ],
        ),
        (
            5,
            &[
                r#"precisiontype="significantDigits" precision="4">0.028695</varequal>"#,
                r#"<vargt respident="response1">0.02869</vargt>"#,
                r#"<varlte respident="response1">0.0287</varlte>"#,
            ],
        ),
        (6, &[r#"<vargte respident="response1">2</vargte>"#, r#"<varlte respident="response1">8</varlte>"#]),
        (
            7,
            &[
                "fill_in_multiple_blanks_question",
                r#"answer_type="dropdown""#,
                r#"levenshtein_distance="2" ignore_case="true""#,
                r#"scoring_algorithm="TextContainsAnswer""#,
                r#"<setvar action="Add" varname="SCORE">25.00</setvar>"#,
            ],
        ),
        (
            8,
            &[
                "essay_question",
                "<fieldentry>They take more bus cycles.</fieldentry>",
                r#"rce="Yes" word_count="No" spell_check="No" word_limit_enabled="No""#,
            ],
        ),
        (9, &["file_upload_question"]),
        (
            10,
            &[
                "calculated_question",
                r#"<answer_tolerance margin_type="percent">1%</answer_tolerance>"#,
                r#"<formulas decimal_places="4" scientific_notation="false">"#,
                "<formula>1 / (1 - F + F / n)</formula>",
                r#"<var name="F" scale="2">"#,
                "<var_set ident=",
            ],
        ),
        (
            11,
            &[
                "matching_question",
                "<fieldentry>PartialDeep</fieldentry>",
                r#"ident="distractor_0""#,
                r#"<setvar action="Add" varname="SCORE">50.00</setvar>"#,
            ],
        ),
        (12, &["categorization_question", "<fieldentry>all_or_nothing</fieldentry>", r#"rcardinality="Multiple""#]),
        (
            13,
            &[
                "ordering_question",
                r#"rcardinality="Ordered""#,
                r#"<material position="top">"#,
                r#"<ims_render_object shuffle="No">"#,
                r#"varname="ORDERSCORE""#,
            ],
        ),
        (
            14,
            &[r#"<render_choice shuffle="No">"#, r#"correctanswer="Yes""#, r#"<setvar action="Set" varname="SCORE">0.5</setvar>"#],
        ),
        (
            15,
            &[
                r#"spell_check="Yes" word_limit_enabled="Yes" word_limit_max="100""#,
                r#"href="https://canvas.example.edu/courses/1/pages/caches""#,
            ],
        ),
        (16, &[r#"<render_choice shuffle="Yes">"#]),
        (
            17,
            &[
                r#"<varequal respident="response1">42</varequal>"#,
                r#"<vargte respident="response1">42</vargte>"#,
                r#"<varlte respident="response1">42</varlte>"#,
            ],
        ),
    ];
    for (n, wants) in wants {
        for want in wants {
            assert!(items[n - 1].contains(want), "item {n} lacks {want}:\n{}", items[n - 1]);
        }
    }
    assert!(!items[6].contains(r#"id="blank_"#), "blanks were not written as [id]:\n{}", items[6]);
    assert!(Regex::new(r"Lines are \[[0-9a-f-]+\] bytes").unwrap().is_match(items[6]), "{}", items[6]);
    let meta = file(&p, &format!("{id}/assessment_meta.xml"));
    for want in [
        "<title>Caches</title>".to_string(),
        "<shuffle_answers>true</shuffle_answers>".to_string(),
        format!("<quiz_identifierref>{id}</quiz_identifierref>"),
        "Answer &lt;b&gt;every&lt;/b&gt; question.".to_string(),
    ] {
        assert!(meta.contains(&want), "meta lacks {want}:\n{meta}");
    }
    let m = file(&p, "imsmanifest.xml");
    assert!(m.contains(&format!(r#"<resource identifier="{id}" type="imsqti_xmlv1p2">"#)), "{m}");
    assert!(m.contains(&format!(r#"<dependency identifierref="{id}_meta"/>"#)), "{m}");
    assert!(p.diagnostics.is_empty(), "{:?}", messages(&p));
}

#[test]
fn export12_stimulus_and_warnings() {
    let f = File {
        title: "Q".into(),
        items: vec![
            item("BankEntry", 0.0, json!({})),
            item("Stimulus", 0.0, json!({"title": "Passage", "body": "<p>Read this.</p>"})),
            item("Item", 1.0, json!({"interaction_type_slug": "hot-spot", "item_body": "<p>Click.</p>"})),
            item(
                "Item",
                1.0,
                json!({"interaction_type_slug": "file-upload", "item_body": "<p>Upload.</p>",
                    "interaction_data": {"files_count": 2, "restrict_count": true},
                    "properties": {"allowed_types": "pdf", "restrict_types": true}}),
            ),
        ],
        ..File::default()
    };
    let p = export(&f, Version::V1_2, &Options::default()).unwrap();
    let warnings = messages(&p);
    assert_eq!(warnings.len(), 4, "{warnings:?}");
    assert!(warnings[0].contains("item bank") && warnings[1].contains("hot-spot"), "{warnings:?}");
    assert_eq!(p.diagnostics[0].code, Code::BankEntryOmitted);
    assert_eq!(p.diagnostics[1].code, Code::UnsupportedQuestionType);
    assert_eq!(p.diagnostics[1].location, "item 3");
    assert_eq!(p.omitted().count(), 2);
    let id = hash_id("Q");
    let doc = file(&p, &format!("{id}/{id}.xml"));
    assert!(doc.contains("text_only_question"), "{doc}");
    assert_eq!(doc.matches("<item ").count(), 2, "{doc}");
    assert!(doc.contains("<material>\n            <mattext texttype=\"text/html\">&lt;p&gt;Read this."), "{doc}");
    assert!(export(&File { title: "Q".into(), ..File::default() }, Version::V1_2, &Options::default()).is_err());
}

#[test]
fn export21_every_type() {
    let p = exported(Version::V2_1, EVERY_TYPE);
    assert_eq!(p.files.len(), 15, "manifest, test, 13 items");
    well_formed(&p);
    for (name, data) in &p.files {
        assert!(!String::from_utf8_lossy(data).contains("style="), "{name} keeps a style attribute");
    }
    let wants: [(&str, &[&str]); 13] = [
        (
            "1",
            &[
                r#"<choiceInteraction responseIdentifier="RESPONSE" shuffle="false" maxChoices="1">"#,
                r#"<modalFeedback outcomeIdentifier="FEEDBACK" showHide="show" identifier="general">"#,
                r#"identifier="correct""#,
                r#"identifier="incorrect""#,
                "<gte>",
                "<value>1</value>",
            ],
        ),
        ("2", &[r#"<simpleChoice identifier="true">True</simpleChoice>"#, "<value>false</value>"]),
        (
            "3",
            &[
                r#"maxChoices="0""#,
                r#"cardinality="multiple""#,
                r#"<mapping lowerBound="0" upperBound="1" defaultValue="0">"#,
                r#"mappedValue="0.5""#,
                r#"mappedValue="-0.5""#,
                r#"<mapResponse identifier="RESPONSE"/>"#,
            ],
        ),
        ("4", &[r#"<equal toleranceMode="absolute" tolerance="0.5 0.5">"#, "<correctResponse>"]),
        ("5", &[r#"<equalRounded roundingMode="significantFigures" figures="4">"#]),
        ("6", &["<gte>", "<lte>", "<value>5</value>"]),
        (
            "7",
            &[
                r#"<textEntryInteraction responseIdentifier="RESPONSE_1""#,
                r#"<inlineChoiceInteraction responseIdentifier="RESPONSE_2" shuffle="false">"#,
                r#"<inlineChoice identifier="LRU">LRU</inlineChoice>"#,
                r#"<stringMatch caseSensitive="false">"#,
                r#"pattern=".*[hH][iI][tT][sS].*""#,
                "0.25",
            ],
        ),
        ("8", &[r#"<rubricBlock view="scorer">"#, "<extendedTextInteraction", "bus cycles"]),
        ("9", &[r#"baseType="file""#, r#"<uploadInteraction responseIdentifier="RESPONSE"/>"#]),
        (
            "10",
            &[
                r#"<templateDeclaration identifier="F""#,
                r#"<randomFloat min="0.00" max="1.00"/>"#,
                r#"<randomInteger min="1" max="100"/>"#,
                r#"<printedVariable identifier="F"/>"#,
                r#"<setCorrectResponse identifier="RESPONSE">"#,
                r#"<equal toleranceMode="relative" tolerance="1 1">"#,
            ],
        ),
        (
            "11",
            &[
                r#"baseType="directedPair""#,
                "<value>prompt_2 answer_3</value>",
                r#"<simpleAssociableChoice identifier="answer_2" matchMax="2">1 s</simpleAssociableChoice>"#,
                r#"mappedValue="0.5""#,
                r#"<mapResponse identifier="RESPONSE"/>"#,
            ],
        ),
        (
            "12",
            &[
                r#"<matchInteraction responseIdentifier="RESPONSE" shuffle="true" maxAssociations="3">"#,
                r#"matchMax="0">Software</simpleAssociableChoice>"#,
                "<match>",
            ],
        ),
        (
            "13",
            &[
                r#"cardinality="ordered""#,
                r#"<orderInteraction responseIdentifier="RESPONSE" shuffle="true">"#,
                "<prompt>Top: Fastest.</prompt>",
            ],
        ),
    ];
    for (n, wants) in wants {
        let item = file(&p, &format!("items/item-{n}.xml"));
        for want in wants {
            assert!(item.contains(want), "item {n} lacks {want}:\n{item}");
        }
    }
    assert!(!file(&p, "items/item-7.xml").contains(r#"id="blank_"#), "blanks were not replaced");
    let warnings = messages(&p);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("edit distance of 2"), "{warnings:?}");
    assert_eq!(p.diagnostics[0].code, Code::AnswerApproximated);

    let test = file(&p, "assessment.xml");
    for want in [
        r#"<rubricBlock view="candidate"><div><p>Answer <b>every</b> question.</p></div></rubricBlock>"#,
        r#"<assessmentItemRef identifier="item-10" href="items/item-10.xml">"#,
        r#"<weight identifier="WEIGHT" value="1"/>"#,
        r#"visible="false""#,
    ] {
        assert!(test.contains(want), "test lacks {want}:\n{test}");
    }
    let m = file(&p, "imsmanifest.xml");
    assert!(m.contains(r#"type="imsqti_test_xmlv2p1""#), "{m}");
    assert_eq!(m.matches(r#"type="imsqti_item_xmlv2p1""#).count(), 13);
    assert!(m.contains("<interactionType>textEntryInteraction</interactionType>"));
    assert_eq!(m.matches("<interactionType>orderInteraction</interactionType>").count(), 2);
    assert_eq!(m.matches(r#"<qtiMetadata xmlns="http://www.imsglobal.org/xsd/imsqti_v2p1">"#).count(), 1);

    let mut buf = Cursor::new(Vec::new());
    p.zip(&mut buf).unwrap();
    let mut z = zip::ZipArchive::new(Cursor::new(buf.into_inner())).unwrap();
    assert_eq!(z.len(), 15);
    assert_eq!(z.by_index(0).unwrap().name().unwrap(), "imsmanifest.xml");
}

#[test]
fn export21_vary_points() {
    let p = exported(
        Version::V2_1,
        "Quiz title: Q\n---\nanswer_points: {b: 1}\n---\nPoints: 2\n1.  Pick.\n*a) right\nb)  close\nc)  wrong\n",
    );
    let item = file(&p, "items/item-1.xml");
    for want in [
        r#"<mapping defaultValue="0">"#,
        r#"mappedValue="2"/>"#,
        r#"mappedValue="1"/>"#,
        r#"mappedValue="0"/>"#,
        r#"<mapResponse identifier="RESPONSE"/>"#,
    ] {
        assert!(item.contains(want), "item lacks {want}:\n{item}");
    }
}

#[test]
fn export21_skips_bank_entries() {
    let f = File {
        title: "Q".into(),
        items: vec![
            item("BankEntry", 0.0, json!({})),
            item("Stimulus", 0.0, json!({"title": "Passage", "body": "<p>Read this.</p>"})),
        ],
        ..File::default()
    };
    let p = export(&f, Version::V2_1, &Options::default()).unwrap();
    let warnings = messages(&p);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("item bank"), "{warnings:?}");
    let got = file(&p, "items/item-1.xml");
    assert!(got.contains("<p>Read this.</p>") && !got.contains("responseDeclaration"), "{got}");
    assert!(export(&File { title: "Q".into(), ..File::default() }, Version::V2_1, &Options::default()).is_err());
}

/// Where the reference fails the whole export, quizmd leaves the question
/// out and says so: a question type QTI 2.1 cannot hold is not fatal.
#[test]
fn export21_unsupported_type_is_not_fatal() {
    let f = File {
        title: "Q".into(),
        items: vec![
            item("Item", 1.0, json!({"interaction_type_slug": "hot-spot", "item_body": "<p>Click.</p>"})),
            item(
                "Item",
                1.0,
                json!({"interaction_type_slug": "true-false", "item_body": "<p>Yes?</p>",
                    "interaction_data": {"true_choice": "True", "false_choice": "False"},
                    "scoring_data": {"value": true}}),
            ),
        ],
        ..File::default()
    };
    let p = export(&f, Version::V2_1, &Options::default()).unwrap();
    assert_eq!(p.diagnostics.len(), 1, "{:?}", messages(&p));
    let d = &p.diagnostics[0];
    assert_eq!((d.code, d.location.as_str()), (Code::UnsupportedQuestionType, "item 1"));
    assert!(d.message.contains("hot-spot") && d.message.contains("QTI 2.1"), "{}", d.message);
    assert_eq!(p.omitted().count(), 1);
    assert_eq!(p.files.keys().filter(|k| k.starts_with("items/")).count(), 1);
    well_formed(&p);
}
