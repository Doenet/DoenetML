use cells_core::testing::test_utils::load;
const SRC: &str = r#"<setup>
  <function name="f" variables="x">1/3 x (3 - x) + x</function>
</setup>
<mathInput name="x0" prefill="0.5">
  <label>Enter initial condition <m>x_0</m></label>
</mathInput>
<graph name="g" xMin="-2" xMax="5" yMin="-2.2" yMax="4.5">
  <shortDescription name="sd">A cobweb plot showing the solution with initial condition <number name="n">$x0</number></shortDescription>
  $f
  <cobwebPolyline name="cobweb"
    function="$f"
    initialPoint="$x0"
    numPoints="20"
    lockToSolution />
</graph>"#;
#[test]
fn scratch() {
    let doc = load(SRC).unwrap();
    eprintln!("before {:?} {:?}", doc.value("n","value"), doc.rendered_text(doc.resolve_path("sd").unwrap()));
    let saved = doc.save_state();
    eprintln!("saved {saved}");
    let mut fresh = load(SRC).unwrap();
    fresh.restore_state(&saved).unwrap();
    eprintln!("after {:?} {:?}", fresh.value("n","value"), fresh.rendered_text(fresh.resolve_path("sd").unwrap()));
}
