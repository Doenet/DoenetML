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

/// A repeat's item over a collect of inputs is written nowhere of its own:
/// a math of it takes a display setting an input it stands for writes, and
/// the inputs' own 10 digits where none does (mathInput.display).
#[test]
fn a_math_of_each_input_collected_takes_the_settings_it_writes() {
    for (inputs, shows) in [
        (
            r#"<mathInput prefill="1"/><mathInput prefill="1.23456789"/>"#,
            "1, 1.23456789",
        ),
        (
            r#"<mathInput prefill="1.23456789" displayDigits="4"/><mathInput prefill="1.23456789" displayDigits="5"/>"#,
            "1.235, 1.2346",
        ),
        // Each by its own, 10 digits written among them.
        (
            r#"<mathInput prefill="1.23456789"/><mathInput prefill="1.23456789" displayDigits="10"/><mathInput prefill="1.23456789" displayDecimals="3"/>"#,
            "1.23456789, 1.23456789, 1.235",
        ),
        (
            r#"<mathInput prefill="0.000000000000000001"/><mathInput prefill="0.000000000000000001" displaySmallAsZero="false"/>"#,
            "1 * 10⁻¹⁸, 1 * 10⁻¹⁸",
        ),
    ] {
        for body in [
            r#"<list><repeat for="$c" valueName="v"><math>$v</math></repeat></list>"#,
            r#"<repeat for="$c" valueName="v"><math>$v</math></repeat>"#,
        ] {
            let doc = cells_core::testing::test_utils::load(&format!(
                r#"<group name="g">{inputs}</group><collect name="c" componentType="mathInput" from="$g"/><p name="p">{body}</p>"#
            ))
            .unwrap();
            let p = doc.resolve_path("p").unwrap();
            assert_eq!(doc.rendered_text(p), shows, "{inputs} {body}");
            assert_eq!(cells_core::testing::reference::check(&doc), None);
        }
    }
}

/// A copy of an input's value, and a math holding the input, have the
/// input's own 10 digits (mathInput.display).
#[test]
fn a_copy_of_an_input_keeps_its_ten_digits() {
    let doc = load(
        r#"<mathInput name="a" prefill="123.4567891234"/><p name="p">$a|<math extend="$a"/>|$a.value|<math>$a</math></p>"#,
    )
    .unwrap();
    assert_eq!(
        shown(&doc, "p"),
        "123.4567891|123.4567891|123.4567891|123.4567891"
    );
}

/// The text of a collected `<textInput>` has the flags a text made from it
/// has, not a blank.
#[test]
fn a_collected_text_inputs_is_latex_is_false() {
    let doc = load(
        r#"<textInput name="ti" prefill="x^2"/><p name="w">$ti</p>
           <collect name="c" componentType="text" from="$w"/>
           <p name="p">$c[1].isLatex <text name="t">$ti</text> $t.isLatex</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "false x^2 false");
}
