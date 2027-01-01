//! What is chosen, by a conditional or an index, among a number and a math
//! that is none takes an entry into the number as into the math
//! (INTERACTION-1.1); only a `<math>`'s may be one that is no number
//! (ADR 0139).

use cells_core::testing::test_utils::load;

fn after(source: &str, entry: &str) -> String {
    let mut doc = load(&format!(
        r#"<booleanInput name="b" prefill="true"/><mathInput name="k" prefill="1"/>{source}
        <mathInput name="i" bindValueTo="$m"/>"#
    ))
    .unwrap();
    let i = doc.resolve_path("i").unwrap();
    let h = doc.parse_math_for(i, entry).unwrap();
    doc.act(i, "updateImmediateValue", &[h]);
    doc.act(i, "updateValue", &[]);
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn of_a_case() {
    let of = |tag: &str, content: &str| {
        format!(
            r#"<number name="q">2</number><{tag} name="n">{content}</{tag}>
            <math name="m"><conditionalContent><case condition="$b">$n</case><else><math>y</math></else></conditionalContent></math>
            <p name="p">$n $m $q</p>"#
        )
    };
    assert_eq!(after(&of("math", "1"), "8"), "8 8 2");
    assert_eq!(after(&of("math", "1"), "z"), "z z 2");
    assert_eq!(after(&of("math", "$q"), "8"), "8 8 8");
    assert_eq!(after(&of("number", "1"), "8"), "8 8 2");
    assert_eq!(after(&of("number", "$q+1"), "8"), "8 8 7");
    // A number is no letter.
    assert_eq!(after(&of("number", "1"), "z"), "1 1 2");
    assert_eq!(after(&of("math", "$q"), "z"), "2 2 2");
}

#[test]
fn of_what_an_index_names() {
    let collected = r#"<group name="g"><math>1</math><math>y</math></group>
        <collect name="c" componentType="math" from="$g"/><math name="m">$c[$k]</math>
        <p name="p">$m | $c</p>"#;
    let repeated = r#"<repeat name="r" for="1 2" indexName="j"><conditionalContent>
            <case condition="$j=1"><math>1</math></case><else><math>y</math></else>
        </conditionalContent></repeat><math name="m">$r[$k]</math><p name="p">$m</p>"#;
    assert_eq!(after(collected, "8"), "8 | 8, y");
    assert_eq!(after(collected, "z"), "z | z, y");
    assert_eq!(after(repeated, "8"), "8");
    assert_eq!(after(repeated, "z"), "z");
}
