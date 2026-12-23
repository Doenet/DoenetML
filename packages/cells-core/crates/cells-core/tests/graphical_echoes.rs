//! A graphical object's attributes read back as props where a reference
//! reads them (ADR 0124, 0127): its number display settings, and an
//! extend's echo of what its referent writes.

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// A point's, a circle's and a graph's number display settings: as
/// written, else the current core's defaults; `displayDigits` is 0 where
/// `displayDecimals` is written, and `displayDecimals` -Infinity where
/// `displayDigits` is (`numberDisplay.js`).
#[test]
fn a_graphical_objects_number_display_settings_read_back() {
    let doc = load(
        r#"<graph name="g"><shortDescription>G</shortDescription>
             <point name="P" displayDigits="5">(1,2)</point>
             <point name="Q" displayDecimals="4">(1,2)</point><point name="Z" padZeros>(1,2)</point>
             <circle name="c"/></graph>
           <p name="p">$P.displayDigits $P.displayDecimals $Q.displayDigits $Q.displayDecimals $Z.padZeros</p>
           <p name="d">$c.displayDigits $c.displayDecimals $c.padZeros $c.avoidScientificNotation $g.displayDigits</p>
           <p name="z">$c.displaySmallAsZero</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "5 -∞ 0 4 true");
    assert_eq!(text(&doc, "d"), "3 2 false false 3");
    assert_eq!(text(&doc, "z"), "1 * 10^(-14)");
}

/// An extend that writes none of an attribute echoes what its referent
/// writes, where the extend aliases the referent's props as a point's
/// does (ADR 0124 §5).
#[test]
fn an_extended_points_echo_is_its_referents() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription>
             <point name="P" displayDigits="5" layer="2">(1,2)</point>
             <point name="R" extend="$P"/><point name="S" extend="$P" layer="3"/></graph>
           <p name="p">$R.displayDigits $R.layer $S.layer</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "5 2 3");
}
