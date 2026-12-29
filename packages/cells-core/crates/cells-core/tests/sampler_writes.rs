//! What a random sampler draws takes a write where `fixed` is written on
//! it, as a `<selectFromSequence>`'s does (INHERITANCE-2.3, #3892, #4848).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// Each of `<selectRandomNumbers>`, `<sampleRandomNumbers>`,
/// `<selectPrimeNumbers>` and `<samplePrimeNumbers>` with
/// `fixed="false"` takes a drag of a point made from its numbers; one
/// with none written stays fixed.
#[test]
fn a_sampler_with_fixed_false_takes_a_write() {
    let mut doc = load(
        r#"<p><selectRandomNumbers name="a1" fixed="false"/>
      <selectRandomNumbers name="a3" from="0" to="10" numToSelect="2" fixed="false"/>
      <sampleRandomNumbers name="a5" from="0" to="10" numSamples="2" fixed="false"/>
      <selectPrimeNumbers name="a6" to="20" fixed="false"/>
      <samplePrimeNumbers name="a7" to="20" fixed="false"/><selectRandomNumbers name="z"/></p>
    <graph><point name="P1">($a1,2)</point><point name="P3">($a3)</point><point name="P5">($a5)</point>
    <point name="P6">($a6,2)</point><point name="P7">($a7,2)</point><point name="Z">($z,2)</point></graph>
    <p name="p">$P1 $P3 $P5 $P6 $P7</p>"#,
    )
    .unwrap();
    for n in ["P1", "P3", "P5", "P6", "P7"] {
        move_point(&mut doc, n, 7.0, 8.0);
    }
    assert_eq!(text(&doc, "p"), "(7, 8) (7, 8) (7, 8) (7, 8) (7, 8)");
    let before = text(&doc, "Z");
    let t = doc.request(&[req(&doc, "Z", "x", 7.0)]);
    assert_eq!(t.dropped.len(), 1);
    assert_eq!(text(&doc, "Z"), before);
}
