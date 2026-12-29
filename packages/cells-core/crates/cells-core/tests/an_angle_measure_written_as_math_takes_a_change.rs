//! A measure written as math (`radians="pi/3"`) or in degrees takes a
//! change in either unit, kept through a reload (ATTRIBUTES-2.1, #5432).

use cells_core::Document;
use cells_core::testing::test_utils::load;

const SRC: &str = r#"<graph><angle name="a" radians="pi/3" radius="2"/><angle name="b" degrees="60"/><angle name="c">pi/4</angle></graph>
    <mathInput name="ar">$a.radians</mathInput><mathInput name="ad">$a.degrees</mathInput>
    <mathInput name="bd">$b.degrees</mathInput><mathInput name="br">$b.radians</mathInput><mathInput name="cd">$c.degrees</mathInput>
    <p name="p">$a.radians $a.degrees $b.radians $b.degrees $c.degrees</p>"#;

fn typ(doc: &mut Document, name: &str, v: &str) {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math(v).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

fn p(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_measure_written_as_math_takes_a_change_in_either_unit() {
    let mut doc = load(SRC).unwrap();
    assert_eq!(p(&doc), "π/3 60 π/3 60 45");
    for (name, v, shows) in [
        ("ar", "pi/2", "π/2 90 π/3 60 45"),
        ("ad", "45", "π/4 45 π/3 60 45"),
        ("bd", "30", "π/4 45 π/6 30 45"),
        ("br", "pi", "π/4 45 π 180 45"),
        ("cd", "30", "π/4 45 π 180 30"),
    ] {
        typ(&mut doc, name, v);
        assert_eq!(p(&doc), shows, "after {name}");
    }
    let saved = doc.save_state();
    let mut doc = load(SRC).unwrap();
    doc.restore_state(&saved).unwrap();
    assert_eq!(p(&doc), "π/4 45 π 180 30");
}
