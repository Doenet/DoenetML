//! An entry of a fixed list an index reads is a constant to what is
//! computed from it, so the sum's other operand takes the change
//! (INTERACTION-2.2).

use cells_core::Document;
use cells_core::testing::test_utils::load;

/// Types `text` into the input, as a reader does.
fn enter(doc: &mut Document, text: &str) {
    let mi = doc.resolve_path("mi").unwrap();
    let h = doc.parse_math_for(mi, text).unwrap();
    doc.act(mi, "updateImmediateValue", &[h]);
    doc.act(mi, "updateValue", &[]);
}

#[test]
fn the_other_operand_of_a_sum_takes_the_change() {
    for list in [
        r#"<numberList name="l" fixed>1 2 3</numberList>"#,
        r#"<list name="l" fixed><number>1</number><number>2</number><number>3</number></list>"#,
    ] {
        for sum in [
            r#"<number name="s">$l[$p]+$n</number>"#,
            r#"<math name="s" simplify>$l[$p]+$n</math>"#,
        ] {
            let mut doc = load(&format!(
                r#"{list}<number name="p">2</number><number name="n">10</number>
                {sum}<mathInput name="mi" bindValueTo="$s"/><p name="out">$l[2] $n $s</p>"#
            ))
            .unwrap();
            enter(&mut doc, "20");
            let out = doc.resolve_path("out").unwrap();
            assert_eq!(doc.rendered_text(out), "2 18 20", "{list}{sum}");
        }
    }
}

#[test]
fn with_two_changeable_operands_neither_takes_it() {
    let mut doc = load(
        r#"<numberList name="l">1 2 3</numberList><number name="p">2</number><number name="n">10</number>
        <number name="s">$l[$p]+$n</number><mathInput name="mi" bindValueTo="$s"/>
        <p name="out">$l[2] $n $s</p>"#,
    )
    .unwrap();
    enter(&mut doc, "20");
    let out = doc.resolve_path("out").unwrap();
    assert_eq!(doc.rendered_text(out), "2 10 12");
}
