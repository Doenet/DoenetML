//! A repeat over one value goes over one item, a math's tuple too
//! (`repeat.for`, REPEATS-2.1): only a list input's maths are an item each.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn it_is_one_item() {
    for (source, item) in [
        ("<math name=\"m\">(1,2,3)</math>", "(1, 2, 3)"),
        ("<math name=\"m\">{1,2}</math>", "{1, 2}"),
        ("<mathInput name=\"m\" prefill=\"(1,2)\"/>", "(1, 2)"),
        ("<number name=\"m\">2</number>", "2"),
        ("<text name=\"m\">a b</text>", "a b"),
    ] {
        for name in ["$m", "$m.value"] {
            let doc = load(&format!(
                r#"{source}<p name="p"><repeat for="{name}" valueName="v" indexName="i">$i:$v;</repeat></p>"#
            ))
            .unwrap();
            let shown = doc.rendered_text(doc.resolve_path("p").unwrap());
            assert_eq!(shown, format!("1:{item};"), "{name} of {source}");
        }
    }
}

/// A tuple a reader enters makes no more iterations.
#[test]
fn a_tuple_entered_is_one_item() {
    let mut doc = load(
        r#"<mathInput name="m" prefill="x"/><p name="p"><repeat for="$m" valueName="v">$v, $v[2];</repeat></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "x, \u{ff3f};");
    common::type_into(&mut doc, "m", "(4,5,6)");
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "(4, 5, 6), 5;");
}

/// A list input's are an item each, as many as are entered.
#[test]
fn a_list_entered_is_an_item_each() {
    let mut doc = load(
        r#"<mathInput name="m" list prefill="1, x, 3"/><p name="p"><repeat for="$m" valueName="v"><math simplify>2$v</math>;</repeat></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "2;, 2 x;, 6;");
    common::type_into(&mut doc, "m", "a, (b,c)");
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "2 a;, (2 b, 2 c);");
}

/// So is one an iteration of another repeat holds, by any index.
#[test]
fn one_in_an_iteration_is_one_item() {
    let mut doc = load(
        r#"<mathInput name="j" prefill="1"/><setup><repeat name="r" for="1 2" valueName="k"><math name="m">($k,2)</math><text name="t">a$k</text></repeat></setup>
        <p name="p"><repeat for="$r[2].m" valueName="v">$v;</repeat><repeat for="$r[2].t" valueName="v">$v;</repeat><repeat for="$r[$j].m" valueName="v">$v;</repeat></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "(2, 2);a2;(1, 2);");
    common::type_into(&mut doc, "j", "2");
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "(2, 2);a2;(2, 2);");
}

/// A list input there is an item for each it holds.
#[test]
fn a_list_input_in_an_iteration_is_an_item_each() {
    let mut doc = load(
        r#"<mathInput name="j" prefill="1"/><repeat name="r" for="1 2" valueName="k"><mathInput name="m" list prefill="$k, 5"/></repeat>
        <p name="p"><repeat for="$r[2].m" valueName="v">$v;</repeat>|<repeat for="$r[$j].m" valueName="v">$v;</repeat></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "2;, 5;|1;, 5;");
    common::type_into(&mut doc, "j", "2");
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "2;, 5;|2;, 5;");
}
