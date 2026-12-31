//! A point's or a vector's content that a reader's entry may make one
//! coordinate, beside an `x` that overrides it then, is an info at load
//! (VALUES-2.6, DIAGNOSTICS-2.2, #4608): a math input's value, or an entry
//! an input picks of a list of maths one of whose entries is one. The
//! vector has one coordinate while its content has one.

mod common;

use cells_core::testing::test_utils::load;

/// The text of `p` and the levels of `doenet-w0202`.
fn read(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let infos = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0202")
        .map(|d| format!("{:?}", d.kind))
        .collect();
    (common::text(&doc, "p"), infos)
}

#[test]
fn an_entry_an_input_picks_that_may_be_one_coordinate_is_an_info() {
    let src = r#"<setup><list name="ml" type="math">5 (4,5)</list></setup><mathInput name="i" prefill="1"/>
    <graph><point name="P" x="3">$ml[$i]</point><vector name="V" x="3">$ml[$i]</vector></graph><p name="p">[$P] [$V]</p>"#;
    assert_eq!(
        read(src),
        ("[3] [3]".into(), vec!["Info".into(), "Info".into()])
    );
    // Of tuples alone, it never is one: nothing to say.
    let src = r#"<setup><list name="ml" type="math">(1,2) (4,5)</list></setup><mathInput name="i" prefill="1"/>
    <graph><point name="P" x="3">$ml[$i]</point></graph><p name="p">[$P]</p>"#;
    assert_eq!(read(src), ("[(3, 2)]".into(), Vec::new()));
}

#[test]
fn a_vector_beside_x_of_a_math_inputs_value_has_its_count() {
    let src = r#"<mathInput name="m" prefill="5"/><graph><vector name="P" x="3">$m</vector></graph><p name="p">[$P]</p>"#;
    assert_eq!(read(src), ("[3]".into(), vec!["Info".into()]));
    let mut doc = load(src).unwrap();
    common::type_into(&mut doc, "m", "(4,5)");
    assert_eq!(common::text(&doc, "p"), "[(3, 5)]");
    common::type_into(&mut doc, "m", "6");
    assert_eq!(common::text(&doc, "p"), "[3]");
}
