//! A copy of a copy is what the first was made of, written out again: it has
//! the `fixed` and the `hide` written on the source of that one
//! (COPIES-2.1, #4766).

use cells_core::testing::test_utils::load;

#[test]
fn a_copy_of_a_copy_is_fixed_and_hidden_as_the_source_is_written() {
    let doc = load(
        r#"<setup><list name="l" type="math" fixed>1 2</list><list copy="$l" name="l1"/><list copy="$l1" name="l2"/><list extend="$l2" name="l3"/>
        <list name="n" type="math">1 2</list><list copy="$n" name="n1"/><list copy="$n1" name="n2"/>
        <point name="A" fixed>(1,2)</point><point copy="$A" name="A1"/><point copy="$A1" name="A2"/>
        <point copy="$A1" fixed="false" name="B1"/><point copy="$B1" name="B2"/>
        <point name="P" hide>(1,2)</point><list extend="$P" name="p1"/><list copy="$p1" name="p2"/></setup>
        <p name="p">$l1.fixed $l2.fixed $l3.fixed|$n1.fixed $n2.fixed|$A1.fixed $A2.fixed|$B1.fixed $B2.fixed|$p1.hidden $p2.hidden</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(
        doc.rendered_text(p),
        "true true true|false false|true true|false false|true true"
    );
}
