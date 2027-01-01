//! A `<list>` whose items a repeat in it makes, written in a condition
//! (LISTS-1.3, ANSWERS-1.3): compared by those items, the iteration's value
//! read in the repeat alone.

use cells_core::testing::test_utils::load;

fn holds(condition: &str, shown: &str) {
    let doc = load(&format!(
        r#"<mathInput name="m" prefill="2"><shortDescription>m</shortDescription></mathInput><p name="p"><boolean>{condition}</boolean></p>"#
    ))
    .unwrap();
    assert!(
        doc.diagnostics().is_empty(),
        "{condition}: {:?}",
        doc.diagnostics()
    );
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        shown,
        "{condition}"
    );
}

#[test]
fn it_is_compared_by_its_items() {
    let list = r#"<list><repeat for="1 2" valueName="v">$v</repeat></list>"#;
    holds(&format!("{list} = <list>1 2</list>"), "true");
    holds(&format!("{list} = <list>1 3</list>"), "false");
    let maths =
        r#"<list type="math"><repeat for="1 2" valueName="v"><math>$v x</math></repeat></list>"#;
    holds(&format!("{maths} = <list>x 2x</list>"), "true");
    holds(
        r#"$m = <list><repeat for="2" valueName="v">$v</repeat></list>"#,
        "true",
    );
}
