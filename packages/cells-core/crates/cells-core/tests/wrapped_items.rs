//! An element finds its parts through a wrapper that is settled when the
//! document loads (PLACEMENT-1.2): each document here is the same as the one
//! that writes the part in the wrapper's place.

use cells_core::testing::test_utils::load;

/// The ways in, each of a part written in it.
fn wrappers(part: &str) -> Vec<(&'static str, String, String)> {
    let none = String::new;
    vec![
        ("group", none(), format!("<group>{part}</group>")),
        ("module", none(), format!("<module>{part}</module>")),
        (
            "nested",
            none(),
            format!("<group><module>{part}</module></group>"),
        ),
        (
            "case",
            none(),
            format!(r#"<conditionalContent condition="true">{part}</conditionalContent>"#),
        ),
        (
            "else",
            none(),
            format!(
                r#"<conditionalContent><case condition="false"><p>no</p></case><else>{part}</else></conditionalContent>"#
            ),
        ),
        (
            "select",
            none(),
            format!("<select><option>{part}</option></select>"),
        ),
        (
            "reference",
            format!(r#"<setup><group name="wrapped">{part}</group></setup>"#),
            "$wrapped".into(),
        ),
        (
            "copy",
            format!(r#"<setup><module name="wrapped">{part}</module></setup>"#),
            r#"<module copy="$wrapped"/>"#.into(),
        ),
    ]
}

/// Checks that `%` in `doc` read through each wrapper of `part` gives `path`'s
/// text `shown`.
#[track_caller]
fn reads(doc: &str, part: &str, shown: &str) {
    let text = |doc: &str| {
        let doc = load(doc).unwrap_or_else(|e| panic!("{doc}: {e}"));
        let z = doc.resolve_path("z").unwrap();
        doc.rendered_text(z)
    };
    assert_eq!(text(&doc.replace('%', part)), shown, "{doc} {part}");
    for (way, before, wrapped) in wrappers(part) {
        let doc = format!("{before}{}", doc.replace('%', &wrapped));
        assert_eq!(text(&doc), shown, "{way}: {doc}");
    }
}

#[test]
fn a_label_or_a_title_is_its_parents() {
    for (tag, more) in [
        ("mathInput", ""),
        ("slider", ""),
        ("circle", ""),
        ("polygon", r#"vertices="(1,2) (3,4) (5,7)""#),
        ("updateValue", r#"target="$n" newValue="2""#),
    ] {
        reads(
            &format!(
                r#"<number name="n">1</number><{tag} name="x" {more}>%</{tag}><p name="z">$x.label</p>"#
            ),
            "<label>LL</label>",
            "LL",
        );
    }
    reads(
        r#"<section name="x">%<p>b</p></section><p name="z">$x.title</p>"#,
        "<title>TT</title>",
        "TT",
    );
}

#[test]
fn a_copied_title_is_the_sections() {
    for made in [r#"<title copy="$t"/>"#, r#"<title extend="$t"/>"#, "$t"] {
        let doc = load(&format!(
            r#"<setup><title name="t">TT</title></setup><section name="x">{made}<p>b</p></section><p name="z">$x.title</p>"#
        ))
        .unwrap();
        let z = doc.resolve_path("z").unwrap();
        assert_eq!(doc.rendered_text(z), "TT", "{made}");
    }
}

#[test]
fn a_value_looks_through_a_wrapper() {
    reads(
        r#"<matrix name="x"><row><number>1</number>%</row></matrix><p name="z">$x</p>"#,
        "<number>2</number>",
        "[[1, 2]]",
    );
    reads(
        r#"<piecewiseFunction name="x"><function domain="(0,1)">x</function>%</piecewiseFunction><p name="z">$$x(2)</p>"#,
        r#"<function domain="(1,3)">x^2</function>"#,
        "4",
    );
    reads(
        r#"<graph><line name="l">y=0</line><point name="x">(1.2,2.3)<constrainTo>%</constrainTo></point></graph><p name="z">$x</p>"#,
        "<line>y=0</line>",
        "(1.2, 0)",
    );
}

/// What is graded is the same through each.
#[test]
fn an_answer_is_graded_through_a_wrapper() {
    for (doc, part, typed) in [
        (
            r#"<answer name="a"><mathInput name="m"/>%</answer>"#,
            "<award><when>$m=3</when></award>",
            3.0,
        ),
        (
            r#"<answer name="a"><mathInput name="m"/><award>%</award></answer>"#,
            "<when>$m=3</when>",
            3.0,
        ),
        (
            r#"<answer name="a"><mathInput name="m"/><award>%</award></answer>"#,
            "<math>3</math>",
            3.0,
        ),
    ] {
        for (way, before, wrapped) in wrappers(part) {
            let source = format!("{before}{}", doc.replace('%', &wrapped));
            let mut doc = load(&source).unwrap_or_else(|e| panic!("{way}: {source}: {e}"));
            cells_core::testing::request_prop(&mut doc, "m.value", typed);
            let a = doc.resolve_path("a").unwrap();
            doc.submit(a);
            assert_eq!(
                doc.value("a", "creditAchieved"),
                Some(1.0),
                "{way}: {source}"
            );
        }
    }
}

/// A copied condition is its award's.
#[test]
fn a_copied_condition_grades() {
    for made in ["copy", "extend"] {
        let mut doc = load(&format!(
            r#"<setup><when name="w">$m=3</when></setup><answer name="a"><mathInput name="m"/><award><when {made}="$w"/></award></answer>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        for (typed, credit) in [(2.0, 0.0), (3.0, 1.0)] {
            cells_core::testing::request_prop(&mut doc, "m.value", typed);
            doc.submit(a);
            assert_eq!(doc.value("a", "creditAchieved"), Some(credit), "{made}");
        }
    }
}

/// Of a wrapper whose content changes, the label is what it holds now.
#[test]
fn a_label_in_a_case_is_there_while_the_case_is_shown() {
    for tag in ["circle", "mathInput", "fractionInput", "triggerSet"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><{tag} name="x"><conditionalContent><case condition="$b"><label>LL</label></case><else><label>MM</label></else></conditionalContent></{tag}><p name="z">$x.label</p>"#
        ))
        .unwrap();
        let z = doc.resolve_path("z").unwrap();
        assert_eq!(doc.rendered_text(z), "MM", "{tag}");
        cells_core::testing::request_prop(&mut doc, "b.value", 1.0);
        assert_eq!(doc.rendered_text(z), "LL", "{tag}");
    }
}

/// What an answer compares with is a text whichever case holds it, so it
/// has a text input (ANSWERS-1.3).
#[test]
fn a_text_in_a_case_is_a_text_answers() {
    let choice = r#"<conditionalContent><case condition="$b"><text>u</text></case><else><text>v</text></else></conditionalContent>"#;
    for held in [choice.to_string(), format!("<award>{choice}</award>")] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><answer name="a">{held}</answer>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        let input = (doc.children(a))
            .filter_map(|k| match k {
                cells_core::Child::Component(k) => Some(k),
                _ => None,
            })
            .find(|&k| doc.component_type(k).tag() == "textInput");
        assert!(input.is_some(), "{held}");
    }
}

/// A repeat in an answer gives an award for each value it has now
/// (ANSWERS-1.3).
#[test]
fn a_repeat_gives_as_many_awards_as_it_has_values() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><answer name="a"><mathInput name="m"/><repeatForSequence length="$n" valueName="v"><award credit="$v/4"><when>$m=$v</when></award></repeatForSequence></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    for (n, typed, credit) in [
        (2.0, 2.0, 0.5),
        (2.0, 3.0, 0.0),
        (4.0, 3.0, 0.75),
        (4.0, 4.0, 1.0),
        (1.0, 2.0, 0.0),
    ] {
        cells_core::testing::request_prop(&mut doc, "n.value", n);
        cells_core::testing::request_prop(&mut doc, "m.value", typed);
        doc.submit(a);
        let got = doc
            .value("a", "justSubmittedCredit")
            .or(doc.value("a", "creditAchieved"));
        assert_eq!(got, Some(credit), "{n} {typed}");
    }
}

/// A select among a choice input's choices gives those of what it picks,
/// one or several, in its order.
#[test]
fn a_select_among_choices_gives_its_picks() {
    for (select, left) in [
        ("", 1),
        (r#"numToSelect="2""#, 2),
        (r#"numToSelect="3""#, 3),
    ] {
        for seed in 1..6 {
            let mut doc = cells_core::testing::test_utils::load_with_seed(
                &format!(
                    r#"<answer name="a"><choiceInput name="x"><choice credit="1">R</choice><select {select}><option><choice>A</choice></option><option><choice>B</choice></option><option><choice>C</choice></option></select></choiceInput></answer><p name="z">$x.choiceTexts</p>"#
                ),
                seed,
            )
            .unwrap();
            let z = doc.resolve_path("z").unwrap();
            let shown = doc.rendered_text(z);
            let mut texts: Vec<&str> = shown.split(", ").collect();
            assert_eq!(texts.remove(0), "R", "{shown}");
            texts.sort_unstable();
            texts.dedup();
            assert_eq!(texts.len(), left, "{select} {seed}: {shown}");
            let (x, a) = (
                doc.resolve_path("x").unwrap(),
                doc.resolve_path("a").unwrap(),
            );
            doc.act(x, "updateSelectedIndices", &[1.0]);
            doc.submit(a);
            assert_eq!(doc.value("a", "creditAchieved"), Some(1.0));
        }
    }
}

/// Groups that name each other are told of, in a parent too.
#[test]
fn groups_that_name_each_other_load() {
    for held in [
        "<answer><award>$g</award></answer>",
        "<answer>$g</answer>",
        r#"<choiceInput><group copy="$g"/></choiceInput>"#,
    ] {
        let doc = load(&format!(
            r#"<group name="g">$h</group><group name="h">$g</group>{held}"#
        ))
        .unwrap();
        assert!(!doc.diagnostics().is_empty(), "{held}");
    }
}

/// A reference to a conditional whose cases hold labels is read as the
/// conditional written there (PLACEMENT-1.1), and its label reads back.
#[test]
fn a_label_by_reference_to_a_case_reads_back() {
    let mut doc = load(
        r#"<booleanInput name="b"/><setup><conditionalContent name="cc" condition="$b"><label>LL</label></conditionalContent></setup><graph><circle name="x">$cc</circle></graph><p name="z">$x.label</p>"#,
    )
    .unwrap();
    let z = doc.resolve_path("z").unwrap();
    assert_eq!(doc.rendered_text(z), "");
    cells_core::testing::request_prop(&mut doc, "b.value", 1.0);
    assert_eq!(doc.rendered_text(z), "LL");
}

/// A value in a group that a reference names is that one, so a button's
/// change of it is what the answer then grades; a copy of the group has its
/// own.
#[test]
fn a_value_by_reference_follows_the_one_it_names() {
    for (held, credit) in [("$g", 1.0), (r#"<group copy="$g"/>"#, 0.0)] {
        let mut doc = load(&format!(
            r#"<group name="g"><math>3</math></group><answer name="a"><mathInput name="m"/><award>{held}</award></answer><updateValue name="u" target="$g" newValue="5"/>"#
        ))
        .unwrap();
        let u = doc.resolve_path("u").unwrap();
        doc.act(u, "updateValue", &[]);
        cells_core::testing::request_prop(&mut doc, "m.value", 5.0);
        let a = doc.resolve_path("a").unwrap();
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(credit), "{held}");
    }
}

/// No error, and the same as where it is written in the wrapper's place: a
/// matching's responses, of which a `<setup>` may hold some, the value a
/// condition compares with, and what a module holds in a text.
#[test]
fn a_wrapped_part_is_no_error() {
    let matching = r#"<matching name="m"><match><premise>a</premise>%</match></matching><p name="z">$m.numPremises</p>"#;
    let when = r#"<answer name="x"><mathInput name="i"/><award><when>$i=%</when></award></answer><p name="z">$x.creditAchieved</p>"#;
    for (doc, part) in [
        (matching, "<response>b</response>"),
        (when, "<math>3</math>"),
    ] {
        for (way, before, wrapped) in wrappers(part) {
            no_error(&format!("{before}{}", doc.replace('%', &wrapped)), way);
        }
    }
    for of in ["reference", "copy"] {
        let given = match of {
            "reference" => "$r",
            _ => r#"<response copy="$r"/>"#,
        };
        let doc = matching.replace('%', given);
        no_error(
            &format!(r#"<setup><response name="r">b</response></setup>{doc}"#),
            of,
        );
    }
    for (source, shown) in [
        (r#"<text name="z">a<module>b</module></text>"#, "ab"),
        (
            r#"<text name="z"><module><text>b</text></module></text>"#,
            "b",
        ),
        (
            r#"<text name="z">a<module><text>b</text><math>x+1</math> c</module></text>"#,
            "abx + 1 c",
        ),
        (
            r#"<setup><module name="g"><text>b</text></module></setup><text name="z">a<module copy="$g"/></text>"#,
            "ab",
        ),
        (
            r#"<text name="z">a<module><moduleAttributes><text name="item">who</text></moduleAttributes>$item</module></text>"#,
            "awho",
        ),
    ] {
        no_error(source, "module");
        let doc = load(source).unwrap();
        assert_eq!(
            doc.rendered_text(doc.resolve_path("z").unwrap()),
            shown,
            "{source}"
        );
    }
}

#[track_caller]
fn no_error(source: &str, way: &str) {
    let doc = load(source).unwrap_or_else(|e| panic!("{way}: {source}: {e}"));
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| &d.message)
        .collect();
    assert!(errors.is_empty(), "{way}: {source}: {errors:?}");
}
