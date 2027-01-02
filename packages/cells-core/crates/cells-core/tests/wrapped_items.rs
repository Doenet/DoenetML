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
        "[ [ 1, 2 ] ]",
    );
    reads(
        r#"<piecewiseFunction name="x"><function domain="(0,1)">x</function>%</piecewiseFunction><p name="z">$$x(2)</p>"#,
        r#"<function domain="(1,3)">x^2</function>"#,
        "4",
    );
    reads(
        r#"<graph><line name="l">y=0</line><point name="x">(1.2,2.3)<constrainTo>%</constrainTo></point></graph><p name="z">$x</p>"#,
        "<line>y=0</line>",
        "( 1.2, 0 )",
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
