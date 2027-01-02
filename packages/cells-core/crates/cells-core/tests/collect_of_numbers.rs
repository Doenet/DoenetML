//! What a collect of maths and one of numbers gather: every number is a
//! math, and a math whose value is a number is a number (VALUES-1.8, #5975).

mod common;

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::{text, type_into};

const P: &str = r#"<p name="p"><collect componentType="number" from="$s" name="n"/>|<collect componentType="math" from="$s" name="m"/></p>"#;

fn gathered(source: &str) -> String {
    let source = format!(r#"<p name="s">{source}</p>{P}"#);
    text(&load(&source).unwrap(), "p")
}

#[test]
fn numbers_and_maths_by_their_values() {
    for (source, shown) in [
        (
            "<math>x</math> <math>2</math> <number>3</number> <integer>4</integer> <math>3+1</math>",
            "2, 3, 4, 3 + 1|x, 2, 3, 4, 3 + 1",
        ),
        (
            r#"<list type="math">x 2</list> <number>y</number>"#,
            "2, NaN|x, 2, NaN",
        ),
        (
            r#"<math displayDigits="2">3.14159</math> <number displayDecimals="1">1.2345</number> <number hide>7</number>"#,
            "3.1, 1.2|3.1, 1.2",
        ),
        ("<interval>(1,2)</interval> <math>(1,2)</math>", "|(1, 2)"),
        (
            "<cumulativeSum>1 2</cumulativeSum> <sequence to=\"2\"/>",
            "1, 3, 1, 2|1, 3, 1, 2",
        ),
    ] {
        assert_eq!(gathered(source), shown, "{source}");
    }
}

#[test]
fn what_a_tag_computes_is_gathered() {
    let doc = load(
        r#"<p name="s"><sum><number>1</number> <math>2</math></sum> <mean>4 6</mean> <max>3 9</max> <product>2 x</product> <count>1 2</count> <and>true false</and></p>
    <p name="p"><collect componentType="number" from="$s"/>|<collect componentType="math" from="$s"/>|<collect componentType="boolean" from="$s"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3, 5, 9, 2|3, 5, 9, 2 x, 2|false");
}

#[test]
fn a_math_is_gathered_while_it_is_a_number() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="x"/><p name="s"><number>1</number> <math>$mi+1</math> <number>3</number></p>
    <p name="p"><collect name="c" componentType="number" from="$s"/>|$c.numItems|$c[2]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 3|2|3");
    type_into(&mut doc, "mi", "5");
    assert_eq!(text(&doc, "p"), "1, 5 + 1, 3|3|5 + 1");
    type_into(&mut doc, "mi", "y");
    assert_eq!(text(&doc, "p"), "1, 3|2|3");
}

#[test]
fn a_number_gathered_is_written_back() {
    let mut doc = load(
        r#"<p name="s"><math>x</math> <number name="k">3</number></p><setup><collect componentType="math" from="$s" name="m"/><collect componentType="number" from="$s" name="n"/></setup>
    <mathInput name="a" bindValueTo="$m[2]"/><mathInput name="b" bindValueTo="$n[1]"/><p name="p">$k</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "a", "5");
    assert_eq!(text(&doc, "p"), "5");
    type_into(&mut doc, "b", "7");
    assert_eq!(text(&doc, "p"), "7");
}

#[test]
fn what_is_made_of_a_gathered_math_keeps_its_style_and_hide() {
    let doc = load(
        r#"<section name="s"><math styleNumber="3">2</math><math hide>5</math></section>
           <collect componentType="number" from="$s" name="c"/>
           <p><number extend="$c[1]" name="n"/><number extend="$c[2]" name="h"/></p>
           <p name="p">$n.styleNumber $n $h.hide</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3 2 true");
}

/// Its color too, which the page draws whether anything names it or not; a
/// property has none (PROPERTIES-1.1).
#[test]
fn a_tag_made_as_another_type_is_drawn_in_its_color() {
    let held = r#"<section name="s"><number styleNumber="3">4</number> <math>x</math></section>
        <collect componentType="number" from="$s" name="c"/><collect componentType="math" from="$s" name="d"/>
        <math name="m" styleNumber="3">4</math><p styleNumber="2"><math name="q">4</math></p>"#;
    for (extend, colored) in [
        ("$m", true),
        ("$c[1]", true),
        ("$d[1]", true),
        ("$d[2]", false),
        ("$m.value", false),
        ("$q", false),
    ] {
        let doc = load(&format!(r#"{held}<number extend="{extend}"/>"#)).unwrap();
        let tree = View::new(&doc, DisplayFlags::default(), HashMap::new()).tree(&doc);
        let last = tree.elements.iter().max_by_key(|(id, _)| **id).unwrap().1;
        let Element::Component {
            component_type,
            properties,
            ..
        } = last
        else {
            panic!("{extend}: an error");
        };
        assert_eq!(component_type, "number", "{extend}");
        assert_eq!(
            properties.contains_key("selectedStyle"),
            colored,
            "{extend}"
        );
    }
}

#[test]
fn a_sort_of_a_list_and_a_collect_has_every_entry() {
    let doc = load(
        r#"<section name="s"><math>7</math><number>1</number></section><list name="a" type="number">9 4</list>
           <p name="p"><sort>$a <collect componentType="number" from="$s"/></sort></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 4, 7, 9");
}

#[test]
fn an_info_where_a_reader_decides_what_is_a_number() {
    for (source, infos) in [
        (
            r#"<mathInput name="i"/><p name="s"><math>$i</math></p><p><collect componentType="number" from="$s"/></p>"#,
            1,
        ),
        (
            r#"<mathInput name="i"/><p name="s"><math>$i</math></p><p><collect componentType="math" from="$s"/></p>"#,
            0,
        ),
        (
            r#"<p name="s"><math>x</math> <math>2</math></p><p><collect componentType="number" from="$s"/></p>"#,
            0,
        ),
    ] {
        let doc = load(source).unwrap();
        let codes: Vec<&str> = (doc.diagnostics().iter().map(|d| d.code))
            .filter(|code| code.starts_with("cells-"))
            .collect();
        assert_eq!(
            codes,
            vec!["cells-collect-numbers-may-change"; infos],
            "{source}"
        );
    }
}

/// What shows each of `cases`, a document each, in its `<p name="p">`.
fn shows(cases: &[(&str, &str)]) {
    for &(src, shown) in cases {
        assert_eq!(text(&load(src).unwrap(), "p"), shown, "{src}");
    }
}

/// A `<text>` of a collect writes what it gathers, each a math the build
/// makes of a number or of a list's entry too (VALUES-1.8, VALUES-2.1), and
/// loads where another reference reads the same item.
#[test]
fn a_text_of_a_collect_writes_the_numbers_it_gathers() {
    shows(&[
        (
            r#"<section name="g"><number>1</number><number>2</number></section><collect name="d" componentType="math" from="$g"/><p name="p"><text>$d</text>|<text>-$d-</text></p>"#,
            "1, 2|-1, 2-",
        ),
        (
            r#"<section name="g"><list type="math">x 2</list></section><collect name="d" componentType="math" from="$g"/><p name="p"><text>$d</text></p>"#,
            "x, 2",
        ),
        (
            r#"<section name="g"><math>x</math><number>1.5</number></section><collect name="d" componentType="number" from="$g"/><p name="p"><text>$d</text>|$d[1].text|$d[1]</p>"#,
            "1.5|1.5|1.5",
        ),
    ]);
}

/// A sort of a collect of numbers orders a math by its number and shows it
/// as written (VALUES-1.8); of more than an order of maths reads, as numbers.
#[test]
fn a_sort_of_a_collect_of_numbers() {
    shows(&[(
        r#"<section name="g"><number>4</number><math>pi</math><number>1</number></section><collect name="r" componentType="number" from="$g"/><p name="p"><sort>$r</sort></p>"#,
        "1, π, 4",
    )]);
    for (n, held) in [(70, "<number>$v</number>"), (70, "<math>$v</math>")] {
        let src = format!(
            r#"<repeatForSequence name="s" length="{n}" valueName="v"><group>{held}</group></repeatForSequence><collect name="r" componentType="number" from="$s"/><p name="p"><sort>$r</sort></p>"#
        );
        let all: Vec<String> = (1..=n).map(|k| k.to_string()).collect();
        shows(&[(&src, &all.join(", "))]);
    }
}

/// A number gathered as a math shows as its source does, and what the
/// collect writes wins (LISTS-1.5).
#[test]
fn the_digits_a_collect_writes_win_for_a_number_among_maths() {
    let held = r#"<section name="s"><math displayDigits="2">3.14159265</math> <number displayDecimals="1">1.2345</number></section>"#;
    for (ty, settings, shown) in [
        ("math", "", "3.1, 1.2"),
        ("number", "", "3.1, 1.2"),
        ("math", r#"displayDigits="5""#, "3.1416, 1.2345"),
        ("number", r#"displayDecimals="2""#, "3.14, 1.23"),
    ] {
        let doc = load(&format!(
            r#"{held}<p name="p"><collect componentType="{ty}" from="$s" {settings}/></p>"#
        ));
        let doc = doc.unwrap();
        assert_eq!(text(&doc, "p"), shown, "{ty} {settings}");
        // As it is drawn too.
        let tree = View::new(&doc, DisplayFlags::default(), HashMap::new()).tree(&doc);
        let last = tree.elements.iter().max_by_key(|(id, _)| **id).unwrap().1;
        let Element::Component { properties, .. } = last else {
            panic!("{ty}: an error");
        };
        let drawn = shown.split(", ").last().unwrap();
        assert_eq!(properties["text"], drawn, "{ty} {settings}");
    }
}
