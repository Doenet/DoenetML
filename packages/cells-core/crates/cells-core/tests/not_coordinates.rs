//! A point's or vector's content, `head` or `tail` written as an array,
//! a set or an interval isn't coordinates (LISTS-2.9): one coordinate, the
//! blank, with `doenet-i0053` at it (an array or a set as an attribute:
//! its own error there), and no `doenet-w0008` for the count it gives
//! (DIAGNOSTICS-2.4, #3327, #5234).

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> (Vec<String>, String) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .filter(|c| c == "doenet-i0053" || c == "doenet-w0008")
        .collect();
    let shown = doc.rendered_text(doc.resolve_path("o").unwrap());
    (codes, shown)
}

#[test]
fn an_array_written_as_a_point_is_blank_with_an_info() {
    let (codes, shown) = codes(r#"<p name="o"><point>[5,6]</point></p>"#);
    assert_eq!(codes, ["doenet-i0053"]);
    assert_eq!(shown, "＿");
}

#[test]
fn a_set_or_an_interval_written_as_a_vector_is_blank() {
    let (codes, shown) = codes(
        r#"<graph><vector name="w">[5,6)</vector><vector name="u">{5,6}</vector></graph><p name="o">$w $u</p>"#,
    );
    assert_eq!(codes, ["doenet-i0053", "doenet-i0053"]);
    assert_eq!(shown, "＿ ＿");
}

#[test]
fn an_array_tail_gives_only_its_own_diagnostic() {
    // Its own error at `tail`, and no info nor count warning (#5234).
    let src = r#"<vector tail="[1,2]" head="(3,4)"/><p name="o"/>"#;
    let (codes, _) = codes(src);
    assert!(codes.is_empty(), "{codes:?}");
    let doc = load(src).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.attribute.clone())
        .collect();
    assert_eq!(errors, [Some("tail".to_string())]);
}

#[test]
fn a_copy_of_a_mismatched_vector_leaves_the_warning_to_its_source() {
    let (codes, _) = codes(
        r#"<vector name="v2" tail="(1,2,3)" head="(3,4)"/><vector copy="$v2"/><vector extend="$v2"/><p name="o"/>"#,
    );
    assert_eq!(codes, ["doenet-w0008"]);
}

#[test]
fn a_tuple_is_coordinates() {
    let (codes, shown) = codes(r#"<p name="o"><point>(1,2)</point><vector>(3,4)</vector></p>"#);
    assert!(codes.is_empty());
    assert_eq!(shown, "(1, 2)(3, 4)");
}
