//! A copy of a fraction input is a new one with its value, with boxes of
//! its own; an extend is the input again, bound to its source; one that
//! holds a value of its own is refused, not drawn with no boxes (#4905).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_copy_is_a_new_input_and_an_extend_with_content_is_refused() {
    let mut doc = load(
        r#"<fractionInput name="fr" prefillNumerator="2" prefillDenominator="3"/>
<updateValue name="u" target="$fr.numerator" newValue="4"/>
<fractionInput name="c" copy="$fr"/><fractionInput name="w" copyWithState="$fr"/>
<p name="p">$fr|$c.value|$w.value|$c.numerator</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "2/3|2/3|2/3|2");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(common::text(&doc, "p"), "4/3|2/3|2/3|2");

    let doc = load(
        r#"<fractionInput name="fr"/><math name="h">1/2</math><fractionInput name="e" extend="$fr">$h</fractionInput>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0057"
            || d.code == "cells-unsupported" && d.message.contains("extend of a <fractionInput>")),
        "{:?}",
        doc.diagnostics()
    );
}

// An extend is the input again (REFERENCES-1.3, #4905): bound to its
// source, its boxes and the source's are one value, which a change in
// either writes; a copy keeps its own.
#[test]
fn an_extend_shares_the_value() {
    let src = r#"<fractionInput name="fr" prefillNumerator="2" prefillDenominator="3"/>
<updateValue name="u" target="$fr.numerator" newValue="4"/>
<updateValue name="x" target="$e.denominator" newValue="7"/>
<fractionInput name="e" extend="$fr"><label>Again</label></fractionInput><fractionInput name="c" copy="$fr"/>
<p name="p">$fr|$e.value|$c.value|$e.label</p>"#;
    let mut doc = load(src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "2/3|2/3|2/3|Again");
    for (b, want) in [("u", "4/3|4/3|2/3|Again"), ("x", "4/7|4/7|2/3|Again")] {
        let id = doc.resolve_path(b).unwrap();
        doc.act(id, "updateValue", &[]);
        assert_eq!(common::text(&doc, "p"), want, "after {b}");
    }
}

/// Types `value` into the box `name.part` as a reader does.
fn type_in_box(doc: &mut cells_core::Document, name: &str, part: &str, value: &str) {
    let input = doc.resolve_path(name).unwrap();
    let h = doc.parse_math_for(input, value).unwrap();
    let r = common::req(doc, name, part, h);
    doc.request(&[r]);
}

/// A copy with state holds what its source's boxes held when it was first
/// made or shown (COPIES-1.2, #4905): in a case that opens later, in an
/// iteration made later; a box whose prefill it writes holds that.
#[test]
fn a_copy_with_state_starts_as_its_source_is() {
    let src = r#"<fractionInput name="fr" prefillNumerator="4"/><booleanInput name="s"/><numberInput name="n"/>
<conditionalContent condition="$s"><fractionInput name="w" copyWithState="$fr"/><fractionInput name="v" copyWithState="$fr" prefillDenominator="8"/></conditionalContent>
<repeatForSequence name="r" length="$n"><fractionInput name="i" copyWithState="$fr"/></repeatForSequence>
<p name="p">$fr.text $w.text $v.text $r[1].i.text</p>"#;
    let mut doc = load(src).unwrap();
    type_in_box(&mut doc, "fr", "numerator", "2");
    type_in_box(&mut doc, "fr", "denominator", "3");
    common::set(&mut doc, "s", "value", 1.0);
    common::set(&mut doc, "n", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "2/3 2/3 2/8 2/3");
    type_in_box(&mut doc, "w", "numerator", "7");
    type_in_box(&mut doc, "fr", "numerator", "5");
    assert_eq!(common::text(&doc, "p"), "5/3 7/3 2/8 2/3");
    // Shown again, it is as it was left.
    common::set(&mut doc, "s", "value", 0.0);
    common::set(&mut doc, "s", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "5/3 7/3 2/8 2/3");
}

/// A copy of an extend is a new input with the extend's settings, not one
/// more extend of its source; an extend of an extend is the source again.
#[test]
fn a_copy_of_an_extend_is_its_own() {
    let src = r#"<fractionInput name="fr" prefillNumerator="4"/><fractionInput name="e" extend="$fr" minComponentWidth="70"/>
<fractionInput name="c" copy="$e"/><fractionInput name="w" copyWithState="$e"/>
<fractionInput name="e2" extend="$e"/><fractionInput name="c2" copy="$e2"/>
<p name="p">$fr.text $e2.text $c.text $w.text $c2.text $c.minComponentWidth</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "p"), "4/＿ 4/＿ 4/＿ 4/＿ 4/＿ 70px");
    for (name, want) in [
        ("c", "4/＿ 4/＿ 1/＿ 4/＿ 4/＿ 70px"),
        ("w", "4/＿ 4/＿ 1/＿ 2/＿ 4/＿ 70px"),
        ("c2", "4/＿ 4/＿ 1/＿ 2/＿ 3/＿ 70px"),
        ("e2", "5/＿ 5/＿ 1/＿ 2/＿ 3/＿ 70px"),
    ] {
        let value = match name {
            "c" => "1",
            "w" => "2",
            "c2" => "3",
            _ => "5",
        };
        type_in_box(&mut doc, name, "numerator", value);
        assert_eq!(common::text(&doc, "p"), want, "after {name}");
    }
}

/// An extend's boxes are its source's: what is being typed in one is in the
/// other, and typing in either writes what the source is bound to; in a
/// copied section, its copy's (REFERENCES-1.3, COPIES-1.4).
#[test]
fn an_extend_shares_what_is_typed_and_has_boxes_in_a_copied_section() {
    let src = r#"<fractionInput name="f"/><fractionInput name="g" extend="$f"/>
<math name="m">x/2</math><fractionInput name="b" bindValueTo="$m"/><fractionInput name="c" extend="$b"/>
<section name="s"><fractionInput name="i" prefillNumerator="2"/><fractionInput name="j" extend="$i"/></section><section name="t" copy="$s"/>
<p name="p">$f.immediateValue $g.immediateValue $f.immediateValueChanged $f</p><p name="q">$m $b $c</p><p name="r">$s.i $t.i $t.j</p>"#;
    let mut doc = load(src).unwrap();
    // But that it has no label.
    let told = doc.diagnostics();
    assert!(told.iter().all(|d| d.code == "doenet-a0003"), "{told:?}");
    let g = doc.resolve_path("g").unwrap();
    // Its boxes, in order.
    let boxes: Vec<_> = (doc.children(g))
        .filter_map(|k| match k {
            cells_core::Child::Component(x) => Some(x),
            _ => None,
        })
        .collect();
    let &[_, den] = &boxes[..] else {
        panic!("two boxes: {boxes:?}")
    };
    let h = doc.parse_math_for(g, "5").unwrap();
    doc.act(den, "updateImmediateValue", &[h]);
    assert_eq!(common::text(&doc, "p"), "＿/5 ＿/5 true ＿");
    type_in_box(&mut doc, "c", "numerator", "3");
    assert_eq!(common::text(&doc, "q"), "3/2 3/2 3/2");
    type_in_box(&mut doc, "t.j", "denominator", "7");
    assert_eq!(common::text(&doc, "r"), "2/＿ 2/7 2/7");
}
