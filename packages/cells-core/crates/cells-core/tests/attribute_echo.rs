//! An attribute read back as a prop (ADR 0124): `$m.expand` is what the
//! element writes, read as the current core shows it, else the default.

mod common;
use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn a_maths_attributes_are_read_back() {
    let doc = load(
        r#"<math name="m" simplify expand splitSymbols="false" format="LaTeX">x</math>
           <math name="d">x</math>
           <p name="pm">$m.simplify $m.expand $m.splitSymbols $m.format $m.renderMode $m.createVectors</p>
           <p name="pd">$d.simplify $d.expand $d.splitSymbols $d.format</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "pm"), "full true false latex inline false");
    assert_eq!(text(&doc, "pd"), "none false true text");
}

/// An echo written with a reference is the value it names, fitted to a
/// boolean (ADR 0124 §3).
#[test]
fn an_echo_written_with_a_reference_follows_it() {
    let doc = load(
        r#"<boolean name="b">true</boolean>
           <graph><shortDescription>P</shortDescription><point name="P" labelIsName="$b">(1,2)</point></graph>
           <angle name="a" inDegrees="$b" through="(1,0) (0,0) (0,1)"/>
           <p name="p">$P.labelIsName $a.inDegrees</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "true true");
}

/// An extend writing none of an attribute echoes its referent's (ADR
/// 0124 §5); one it writes is its own.
#[test]
fn an_extends_echo_is_its_referents() {
    let doc = load(
        r#"<math name="m" expand splitSymbols="false">x</math>
           <math name="e" extend="$m"/><math name="f" extend="$m" expand="false"/>
           <p name="pe">$e.expand $e.splitSymbols</p><p name="pf">$f.expand $f.splitSymbols</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "pe"), "true false");
    assert_eq!(text(&doc, "pf"), "false false");
}

/// An operator over math takes a `<math>`'s `renderMode` and reads it back;
/// a mode that is neither is an error at it, read as unwritten.
#[test]
fn an_operators_render_mode_is_read_back() {
    let doc = load(
        r#"<abs name="a" renderMode="display">x</abs><sum name="s"><math>x</math></sum>
           <p name="p">$a.renderMode $s.renderMode</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "display inline");
    let bad = load(r#"<abs renderMode="wide">x</abs>"#).unwrap();
    let codes: Vec<&str> = bad.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["cells-bad-keyword"], "{:?}", bad.diagnostics());
}

/// The function symbols of the other types the current core makes maths
/// of (#2866): what is written, else `f, g`.
#[test]
fn an_intervals_and_a_matrixs_function_symbols_are_read_back() {
    let doc = load(
        r#"<interval name="i">(1,2)</interval><matrix name="m">x</matrix>
           <clampNumber name="c">3</clampNumber><interval name="i2" functionSymbols="h k">(1,2)</interval>
           <p name="p">$i.functionSymbols; $m.functionSymbols; $c.functionSymbols; $i2.functionSymbols</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "f, g; f, g; f, g; h, k");
}
