//! A collect of inputs a repeat makes (`<collect from="$r">`): a repeat
//! over it reads each input's math as a math (`$v.value`), where the
//! template typed it a number and showed `NaN`, or a handle's id, and a
//! group holding the collect names what it gathers by index (`gc[2]`),
//! so a value typed there goes to its source (lists.md).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn enter(doc: &mut Document, name: &str, s: &str) {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("{name} resolves"));
    let h = doc.parse_math_for(c, s).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_repeat_over_a_collect_of_inputs_reads_their_maths() {
    let mut doc = load(
        r#"<p><repeat for="1 2" name="r"><mathInput name="mi"/></repeat></p>
           <collect name="ci" componentType="mathInput" from="$r"/>
           <p name="p"><repeat for="$ci" valueName="v">$v.value</repeat>|<repeat for="$ci" valueName="v">$v.immediateValue</repeat></p>"#,
    )
    .unwrap();
    enter(&mut doc, "r[1].mi", "y");
    assert_eq!(shown(&doc, "p"), "y, ＿|y, ＿");
}

#[test]
fn a_group_of_a_collect_names_what_it_gathers() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/>
           <p><repeatForSequence length="$n" name="r"><mathInput name="mi"/></repeatForSequence></p>
           <p><collect name="col" componentType="mathInput" from="$r"/></p>
           <p name="g"><group name="gc">$col</group></p>"#,
    )
    .unwrap();
    enter(&mut doc, "gc[1]", "x");
    enter(&mut doc, "n", "3");
    enter(&mut doc, "gc[3]", "z");
    assert_eq!(shown(&doc, "g"), "x, ＿, z");
    assert_eq!(shown(&doc, "r[3].mi"), "z");
}

/// A copy of a group holding a bare copy of a collect loads (an unplaced
/// copy's style read past its ports overflowed), and an index into a
/// group of that copy names what the collect gathers, so a value typed
/// there goes to its source.
#[test]
fn a_group_of_a_copy_of_a_group_of_a_collect_names_what_it_gathers() {
    let mut doc = load(
        r#"<p><repeat for="1 2" name="r"><mathInput name="mi"/></repeat></p>
           <collect name="col" componentType="mathInput" from="$r"/>
           <group name="g3a">$col</group>
           <p name="p"><group name="w2">$g3a</group></p>"#,
    )
    .unwrap();
    enter(&mut doc, "w2[2]", "z");
    assert_eq!(shown(&doc, "r[2].mi"), "z");
    assert_eq!(shown(&doc, "p"), "＿, z");
}
