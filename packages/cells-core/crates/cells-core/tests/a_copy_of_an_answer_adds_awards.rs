//! What a copy of an answer holds is added to what its source holds
//! (COPIES-1.10), also where either writes what it compares with no award
//! around it (`<answer>2</answer>`): that is an award of its own beside the
//! other's. The source's was left out, and its right answer earned nothing.

use cells_core::testing::test_utils::load;

mod common;
use common::v;

fn earns(source: &str, credits: &[(&str, f64)]) {
    for &(typed, credit) in credits {
        let mut doc = load(source).unwrap();
        let a = doc.resolve_path("a").unwrap();
        let input = doc.answer_inputs(a)[0];
        if let Some(expr) = doc.prop_cells(input, "expr").map(|c| c[0]) {
            let value = doc.parse_math_for(input, typed).unwrap();
            doc.request(&[cells_core::Request { cell: expr, value }]);
        } else {
            let id = doc.typed_text(typed);
            doc.act(input, "updateImmediateValue", &[id]);
            doc.act(input, "updateValue", &[]);
        }
        doc.submit(a);
        assert_eq!(
            v(&doc, "a", "creditAchieved"),
            credit,
            "{source} {typed}: {:?}",
            doc.diagnostics()
        );
    }
}

#[test]
fn the_sources_content_is_an_award_beside_its_own() {
    let half = r#"<award credit="0.5">3</award>"#;
    for content in ["2", "<math>2</math>", "$n"] {
        for (path, before, after) in [
            ("b", "", ""),
            ("s.b", r#"<section name="s">"#, "</section>"),
        ] {
            earns(
                &format!(
                    r#"<number name="n">2</number>{before}<answer name="b">{content}</answer>{after}<answer name="a" copy="${path}">{half}</answer>"#
                ),
                &[("2", 1.0), ("3", 0.5), ("4", 0.0)],
            );
        }
    }
    earns(
        &format!(r#"<answer name="b">{half}</answer><answer name="a" copy="$b">2</answer>"#),
        &[("2", 1.0), ("3", 0.5), ("4", 0.0)],
    );
    earns(
        r#"<answer name="b"><math>2</math></answer><answer name="a" copy="$b"><math>3</math></answer>"#,
        &[("2", 1.0), ("3", 1.0), ("6", 0.0)],
    );
    earns(
        r#"<answer name="b" type="text">cat</answer><answer name="a" copy="$b"><award credit="0.5">dog</award></answer>"#,
        &[("cat", 1.0), ("dog", 0.5), ("catdog", 0.0)],
    );
}

/// Named by an index, or in a copied section, it has its source's awards
/// too: it had its own alone.
#[test]
fn one_by_an_index_or_in_a_copied_section_has_its_sources() {
    let half = r#"<award credit="0.5">7</award>"#;
    for held in ["2", "<award>2</award>", "<mathInput/><award>2</award>"] {
        earns(
            &format!(
                r#"<repeat name="r" for="2 3"><answer name="b">{held}</answer></repeat><answer name="a" copy="$r[1].b">{half}</answer>"#
            ),
            &[("2", 1.0)],
        );
        for own in [half, ""] {
            earns(
                &format!(
                    r#"<section name="s"><answer name="b">{held}</answer></section><section name="t" copy="$s"/><answer name="a" copy="$t.b" weight="2">{own}</answer>"#
                ),
                &[("2", 1.0)],
            );
        }
    }
}

/// What the source names is what it names there (COPIES-1.1): its own name
/// is the copy, whose input the copy's `<when>` reads, and one beside it is
/// found from the source, not from the copy.
#[test]
fn the_sources_names_are_read_from_it() {
    for own in ["", r#"<award credit="0.5">7</award>"#] {
        earns(
            &format!(
                r#"<answer name="b"><award><when>$b.i=2</when></award><mathInput name="i"/></answer><answer name="a" copy="$b" weight="2">{own}</answer>"#
            ),
            &[("2", 1.0), ("3", 0.0)],
        );
    }
    for (outer, inner, typed) in [
        (
            "<number name=\"n\">9</number>",
            "<number name=\"n\">2</number>",
            "2",
        ),
        (
            "<number name=\"n\">9</number>",
            "<text name=\"n\">cat</text>",
            "cat",
        ),
        (
            "<list name=\"n\">5</list>",
            "<list name=\"n\" type=\"text\" unordered>cat dog</list>",
            "dog, cat",
        ),
    ] {
        let source = format!(
            r#"{outer}<section name="s">{inner}<answer name="b"><award name="w">$n</award></answer></section><answer name="a" copy="$s.b" weight="2"/>"#
        );
        earns(&source, &[(typed, 1.0)]);
        let doc = load(&source).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-e0105")
            .collect();
        assert!(errors.is_empty(), "{source}: {errors:?}");
    }
}

/// An award a case holds counts only while the case is shown, in a copy too.
#[test]
fn an_award_in_a_case_counts_while_it_is_shown() {
    earns(
        r#"<boolean name="c">false</boolean><answer name="b"><mathInput name="i"/><conditionalContent condition="$c"><award>2</award></conditionalContent><award>3</award></answer><answer name="a" copy="$b" weight="2"/>"#,
        &[("2", 0.0), ("3", 1.0)],
    );
}

/// What a case holds is compared, not shown, in a copy as in its source.
#[test]
fn a_case_of_the_source_is_not_shown() {
    for made in [
        r#"<answer name="a" copy="$b"/>"#,
        r#"<answer name="a" extend="$b"/>"#,
    ] {
        let doc = load(&format!(
            r#"<answer name="b"><conditionalContent condition="true"><math>42</math></conditionalContent></answer>{made}"#
        ))
        .unwrap();
        let shown = doc.rendered_text(doc.resolve_path("a").unwrap());
        assert!(!shown.contains("42"), "{made}: {shown}");
    }
}
