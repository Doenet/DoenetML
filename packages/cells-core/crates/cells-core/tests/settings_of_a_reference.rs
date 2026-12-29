//! A `<math>` or a `<number>` whose whole content is one reference shows by
//! the display settings of what the reference names, however it names it
//! (VALUES-2.1, INHERITANCE-1.8, PROPERTIES-1.1, #4450), and so does a text
//! that holds it.

use cells_core::Document;
use cells_core::testing::reference::check;
use cells_core::testing::test_utils::{load, load_unpruned};

fn shows(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// `source`'s `p` shows `text`, however it is loaded.
fn all_show(source: &str, text: &str) {
    for doc in [load(source).unwrap(), load_unpruned(source).unwrap()] {
        assert_eq!(shows(&doc), text, "{source}");
        assert_eq!(check(&doc), None, "{source}");
    }
}

#[test]
fn a_property_keeps_its_owners_digits_in_a_value_tag() {
    for (source, text) in [
        (
            r#"<point name="P" displayDigits="5">(0.123456789, 0.23456789)</point><p name="p"><math>$P.x</math>|<number>$P.x</number>|<math>$P</math>|<math>$P.coords</math>|<math>$P.xs[2]</math></p>"#,
            "0.12346|0.12346|(0.12346, 0.23457)|(0.12346, 0.23457)|0.23457",
        ),
        (
            r#"<angle name="a" displayDigits="5" radians="0.123456789"/><p name="p"><math>$a.degrees</math>|<number>$a.degrees</number></p>"#,
            "7.0736|7.0736",
        ),
        (
            r#"<math name="q" displayDigits="5">0.123456789</math><p name="p"><math>$q.value</math>|<number>$q.number</number>|<math>$q.value+1</math>|<math displayDigits="2">$q.value</math></p>"#,
            "0.12346|0.12346|0.123 + 1|0.12",
        ),
        // A count is a whole number, whatever its list's digits.
        (
            r#"<list name="l" type="number" displayDecimals="2" padZeros>0.1 0.2</list><p name="p"><math>$l.numItems</math></p>"#,
            "2",
        ),
    ] {
        all_show(source, text);
    }
}

#[test]
fn a_component_named_through_others_gives_its_digits() {
    all_show(
        r#"<section name="s"><math name="q" displayDigits="5">0.123456789</math></section><p name="p"><math>$s.q</math>|<number>$s.q</number></p>"#,
        "0.12346|0.12346",
    );
    all_show(
        r#"<repeatForSequence name="r" length="3" valueName="v"><number displayDigits="5" name="q">$v/7</number></repeatForSequence><p name="p"><math>$r[2].q</math></p>"#,
        "0.28571",
    );
}

/// `$r[$n]`: by the settings of whichever it names now.
#[test]
fn what_a_live_index_names_gives_its_digits() {
    let source = r#"<mathInput name="n" prefill="1"/><group name="g"><math displayDigits="5">0.123456789</math><math displayDigits="6">0.23456789</math><math>0.3456789</math></group><collect name="r" componentType="math" from="$g"/><p name="p"><math>$r[$n]</math>|<number>$r[$n]</number>|<math>$r[$n+1]</math></p>"#;
    all_show(source, "0.12346|0.12346|0.234568");
    let mut doc = load(source).unwrap();
    for (n, text) in [
        ("2", "0.234568|0.234568|0.346"),
        ("3", "0.346|0.346|＿"),
        ("1", "0.12346|0.12346|0.234568"),
    ] {
        let c = doc.resolve_path("n").unwrap();
        let h = doc.parse_math_for(c, n).unwrap();
        doc.act(c, "updateImmediateValue", &[h]);
        doc.act(c, "updateValue", &[]);
        assert_eq!(shows(&doc), text, "{n}");
    }
    for (source, text) in [
        (
            r#"<number name="n">2</number><repeatForSequence name="r" length="3" valueName="v"><number displayDecimals="5" name="q">$v/7</number></repeatForSequence><p name="p"><math>$r[$n]</math>|<math>$r[$n].q</math></p>"#,
            "0.28571|0.28571",
        ),
        (
            r#"<mathInput name="n" prefill="2"/><sequence name="r" displayDigits="5" from="0.123456789" length="$n"/><p name="p"><math>$r[$n]</math>|$r[$n]</p>"#,
            "1.1235|1.1235",
        ),
        (
            r#"<number name="n">2</number><repeatForSequence name="r" length="3" valueName="v"><point displayDigits="5">(1,$v/7)</point></repeatForSequence><p name="p"><math>$r[$n].y</math>|$r[$n].y</p>"#,
            "0.28571|0.28571",
        ),
    ] {
        all_show(source, text);
    }
}

#[test]
fn a_text_and_a_math_of_it_read_those_digits_too() {
    for value in [
        r#"<math name="q" displayDigits="5">0.123456789</math><math name="a">$q.value</math>"#,
        r#"<math name="q" displayDigits="5">0.123456789</math><math name="a" extend="$q.value"/>"#,
        r#"<point name="P" displayDigits="5">(0.123456789, 2)</point><number name="a">$P.x</number>"#,
        r#"<mathInput name="k" prefill="5"/><point name="P" displayDigits="$k">(0.123456789, 2)</point><number name="a">$P.x</number>"#,
        r#"<list name="l" type="number" displayDigits="5">0.123456789</list><math name="a">$l[1]</math>"#,
        r#"<list name="l"><math displayDigits="5">0.123456789</math></list><number name="a">$l[1]</number>"#,
        r#"<number name="n">1</number><repeatForSequence name="r" length="2" valueName="v"><number displayDigits="5">0.123456789$v</number></repeatForSequence><math name="a">$r[$n]</math>"#,
    ] {
        all_show(
            &format!(
                r#"{value}<math name="b">$a</math><p name="p">$a|<text>$a</text>|<text>x$a</text>|$b|$a.displayDigits</p>"#
            ),
            "0.12346|0.12346|x0.12346|0.12346|5",
        );
    }
}
