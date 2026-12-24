//! What a `<collect>` gathers from a list among what it collects: each of
//! the list's entries, one by one (`collect.list-entries`, #3849), a list of
//! maths' among them.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).expect(name))
}

/// `src` loads with no error.
fn clean(src: &str) -> Document {
    let doc = load(src).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
    doc
}

/// A list operator's results, a list of maths' literals and a sort's
/// components, each an item: shown, counted, by index and for `maxNumber`.
#[test]
fn a_collect_of_maths_gathers_the_entries_of_a_list_of_maths() {
    let doc = clean(
        r#"<group name="g"><cumulativeSum>1 2 3</cumulativeSum><math>x</math></group>
        <p name="p"><collect name="c" componentType="math" from="$g"/>|$c[2]|$c[4]|$c.numItems|<collect componentType="math" from="$g" maxNumber="2"/></p>
        <group name="h"><list>1 y</list><sort><math>30</math><math>10</math></sort><shuffle><math>5</math></shuffle></group>
        <p name="q"><collect name="d" componentType="math" from="$h"/>|$d.numItems</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "1, 3, 6, x|3|x|4|1, 3");
    assert_eq!(shown(&doc, "q"), "1, y, 10, 30, 5|5");
}

/// A gathered entry is a `<math>`: read as a number, in a math, by its props
/// and by an input bound to it, beside a math lowered to a number too.
#[test]
fn a_gathered_entry_reads_as_a_math() {
    let doc = clean(
        r#"<number name="n">2</number><group name="g"><math>$n+1</math><list>x y</list><cumulativeSum displayDigits="3">1.23456 1</cumulativeSum></group>
        <collect name="c" componentType="math" from="$g" styleNumber="2"/>
        <mathInput name="b" bindValueTo="$c[2]"/><mathInput name="b1" bindValueTo="$c[1]"/>
        <p name="p">$b $b1</p>
        <p name="q"><number>$c[1]</number>|<math>$c[1]+z</math>|<math>$c[2]+z</math>|<number>$c[5]</number></p>
        <p name="r">$c[2].text|$c[2].isNumber|$c[2].numDimensions|$c[2].styleNumber|$c[1].styleNumber|$c[4]</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "x 3");
    assert_eq!(shown(&doc, "q"), "3|3 + z|x + z|2.23");
    assert_eq!(shown(&doc, "r"), "x|false|1|2|2|1.23");
}

/// The entries follow the values they are made from, and the count the
/// iterations and the cases that hold a list.
#[test]
fn gathered_entries_follow_their_list() {
    let mut doc = clean(
        r#"<mathInput name="n" prefill="3"/><group name="g"><repeat for="1 2" valueName="v"><cumulativeSum>$v $n</cumulativeSum></repeat><conditionalContent condition="$n > 2"><list>a b</list></conditionalContent></group>
        <p name="p"><collect name="c" componentType="math" from="$g"/>|$c.numItems</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "1, 4, 2, 5, a, b|6");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(shown(&doc, "p"), "1, 2, 2, 3|4");
}

/// An entry hidden in its list is hidden in the collect, and counted.
#[test]
fn a_hidden_entry_is_gathered_hidden() {
    let doc = clean(
        r#"<group name="g"><list><math hide>a</math><math>b</math></list><list>x y</list></group>
        <p name="p"><collect name="c" componentType="math" from="$g"/>|$c.numItems</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "b, x, y|4");
}

/// The operator's own `hide` is not its entries': collected on their own,
/// they are shown (INHERITANCE-2.4), in the collect's style.
#[test]
fn the_entries_of_a_hidden_operator_are_shown() {
    let doc = clean(
        r#"<booleanInput name="b"/><group name="g"><cumulativeSum hide="not $b">1 2</cumulativeSum><sort hide>y 2</sort></group>
        <p name="p"><collect name="c" componentType="math" from="$g"/>|$c.numItems</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "1, 3, 2, y|4");
}

/// A list whose length a value gives holds a place for each entry it might
/// have: a collect of its maths, which would count them all, is refused.
#[test]
fn a_list_whose_length_follows_a_value_is_refused() {
    let doc = load(
        r#"<mathInput name="n" prefill="2"/><group name="g"><list name="l" type="number"><sequence length="$n"/></list><cumulativeSum>$l</cumulativeSum></group>
        <p name="p"><collect componentType="math" from="$g"/></p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(codes, ["cells-unsupported"]);
}
