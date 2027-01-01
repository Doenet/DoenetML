//! Brackets that don't match in a list are ignored, with a warning: a piece
//! cut out of them is a blank, and the rest of the list stands (LISTS-1.6,
//! #4389).
use cells_core::testing::test_utils::load;

#[test]
fn a_piece_cut_out_of_brackets_is_a_blank() {
    for (list, shows) in [
        (r#"<list type="point" name="l">( $x 2</list>"#, "＿, 1, 2"),
        (r#"<list type="point" name="l">( 1 2</list>"#, "＿, 1, 2"),
        (r#"<list type="vector" name="l">( 1 2</list>"#, "＿, 1, 2"),
        // A reference in the piece, also in a list of maths.
        (
            r#"<list type="point" name="l">(1,2) ($x, 3</list>"#,
            "＿, ＿, 3",
        ),
        (r#"<list name="l">(1,2) ($x, 3</list>"#, "＿, ＿, 3"),
        // One an input writes whole.
        (
            r#"<list name="l">( 1 2</list><mathInput list bindValueTo="$l"/>"#,
            "＿, 1, 2",
        ),
    ] {
        let doc = load(&format!(
            r#"<setup><number name="x">1</number></setup><div name="d">{list}</div><p name="p">$l</p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), shows, "{list}");
        let said: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code != "doenet-a0003")
            .map(|d| d.code)
            .collect();
        assert_eq!(said, ["doenet-i0058"], "{list}");
    }
}
