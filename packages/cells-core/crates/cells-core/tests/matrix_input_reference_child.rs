//! A `<matrixInput>` whose one child is a reference is bound by it, as by
//! `bindValueTo` (INTERACTION-1.1, #4937), and so is one holding a `<math>`;
//! any other child is refused, not left out.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_reference_child_binds_it() {
    let mut doc = load(
        r#"<mathInput name="x" prefill="(a,b)"/><mathInput name="n" prefill="7"/>
<matrixInput name="m" numRows="$n"><label>M</label>$x</matrixInput><p name="p">$m|$m.numRows $m.numColumns</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported" || d.message.contains("`<matrixInput>`")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "[[a], [b]]|2 1");
    let x = doc.resolve_path("x").unwrap();
    let h = doc.parse_math_latex_for(x, "(e,f,g)").unwrap();
    doc.act(x, "updateImmediateValue", &[h]);
    doc.act(x, "updateValue", &[]);
    assert_eq!(common::text(&doc, "p"), "[[e], [f], [g]]|3 1");
}

/// A `<math>` written in it binds it: its boxes are the math's entries, and
/// it follows a write to the math, and through it what the math reads
/// (matrixInput.bound, #4937). It keeps its name, and one in a repeat, a
/// copied group or an answer is found.
#[test]
fn a_math_child_binds_it() {
    let mut doc = load(
        r#"<math name="y">3</math><matrixInput name="k"><label>K</label><math name="z">(c,$y)</math></matrixInput>
<repeatForSequence name="r" length="2" valueName="i"><matrixInput name="m"><math>($i,1)^T</math></matrixInput></repeatForSequence>
<group name="g"><matrixInput name="n"><math>(5,6)</math></matrixInput></group><group name="h" copy="$g"/>
<answer name="a"><matrixInput name="o"><math>(1,2)</math></matrixInput><award><math>(1,2)</math></award></answer>
<mathInput name="mi" bindValueTo="$z"/><p name="p">$k|$z|$y|$r[2].m|$h.n|$o</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    let rest = "[[2, 1]]|[[5], [6]]|[[1], [2]]";
    assert_eq!(
        common::text(&doc, "p"),
        format!("[[c], [3]]|(c, 3)|3|{rest}")
    );
    common::type_into(&mut doc, "mi", "(c,8)");
    assert_eq!(
        common::text(&doc, "p"),
        format!("[[c], [8]]|(c, 8)|8|{rest}")
    );
}

/// Text is no child of it: a warning, and the input is made without it
/// (#4937); an element it doesn't read is still refused.
#[test]
fn text_is_left_out_and_another_child_is_refused() {
    let codes = |src: &str| -> Vec<&str> {
        let doc = load(src).unwrap();
        (doc.diagnostics().iter().map(|d| d.code))
            .filter(|c| *c != "doenet-a0003")
            .collect()
    };
    assert_eq!(
        codes(r#"<matrixInput name="k">(1,2)</matrixInput>"#),
        ["doenet-w0107"]
    );
    assert_eq!(
        codes(r#"<matrixInput name="k"><text>a</text></matrixInput>"#),
        ["cells-unsupported"]
    );
}
