//! An `<m>` written in a list of texts is its text, and a `<label>` in a
//! list of booleans is false with a warning, as a reference to either
//! is (VALUES-1.1, #4970).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn notation_and_labels_written_in_typed_lists_read_as_named() {
    let setup = r#"<setup><list name="l" type="text">a b</list><list name="b" type="boolean">true true</list><m name="rM">8</m><label name="rL">L</label></setup>"#;
    for (body, shows, warnings) in [
        (
            r#"<list type="text" copy="$l"><m>8</m></list>"#,
            "a, b, 8",
            0,
        ),
        (r#"<list type="text">$l <m>8</m></list>"#, "a, b, 8", 0),
        (r#"<list type="text">$l $rM</list>"#, "a, b, 8", 0),
        (r#"<list type="text">a <label>L</label></list>"#, "a, L", 0),
        (
            r#"<list type="boolean" copy="$b"><label>L</label></list>"#,
            "true, true, false",
            1,
        ),
        (
            r#"<list type="boolean">$b <label>L</label></list>"#,
            "true, true, false",
            1,
        ),
        (
            r#"<list type="boolean">$b $rL</list>"#,
            "true, true, false",
            1,
        ),
    ] {
        let doc = load(&format!(r#"{setup}<p name="p">{body}</p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), shows, "{body}");
        let warned = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "doenet-w0203")
            .count();
        assert_eq!(warned, warnings, "{body}: {:?}", doc.diagnostics());
        assert!(
            !doc.diagnostics().iter().any(|d| d.code == "doenet-e0076"),
            "{body}"
        );
    }
}

/// An interval in a list of points or vectors, written there or named, is
/// a blank entry with `doenet-i0053` at the list, a warning (#4971, #4972).
#[test]
fn an_interval_in_a_list_of_points_is_a_blank_with_a_warning() {
    for ty in ["point", "vector"] {
        for body in [
            r#"<list type="TY" copy="$l"><interval>(7,8)</interval></list>"#,
            r#"<list type="TY">$l <interval>(7,8)</interval></list>"#,
            r#"<list type="TY" copy="$l">$rI</list>"#,
            r#"<list type="TY">$l $rI</list>"#,
        ] {
            let body = body.replace("TY", ty);
            let doc = load(&format!(
                r#"<setup><list name="l" type="{ty}">(1,2) (5,6)</list><interval name="rI">(7,8)</interval></setup><p name="p">{body}</p>"#
            ))
            .unwrap();
            assert_eq!(text(&doc, "p"), "(1, 2), (5, 6), ＿", "{body}");
            let warned: Vec<_> = doc
                .diagnostics()
                .iter()
                .filter(|d| d.code == "doenet-i0053")
                .collect();
            assert_eq!(warned.len(), 1, "{body}");
        }
    }
}

/// A value written in a copy of a list of points is an entry after the
/// source's, as beside a reference to the list (LISTS-2.10, #4971).
#[test]
fn a_value_in_a_copy_of_a_list_of_points_is_an_entry_after_the_sources() {
    for (body, shows) in [
        (
            r#"<list type="point" copy="$l"><math>3</math></list>"#,
            "(1, 2), (5, 6), 3",
        ),
        (
            r#"<list type="point" copy="$l">$a</list>"#,
            "(1, 2), (5, 6), 3",
        ),
        (
            r#"<list type="point" copy="$l"><point>(3,4)</point></list>"#,
            "(1, 2), (5, 6), (3, 4)",
        ),
        (r#"<list type="point" copy="$l"/>"#, "(1, 2), (5, 6)"),
    ] {
        let doc = load(&format!(
            r#"<setup><list name="l" type="point">(1,2) (5,6)</list><math name="a">3</math></setup><p name="p">{body}</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shows, "{body}");
        assert!(
            doc.diagnostics().is_empty(),
            "{body}: {:?}",
            doc.diagnostics()
        );
    }
}

#[test]
fn text_beside_an_item_another_list_of_components_gives_by_an_index_is_an_error() {
    let doc = load(
        r#"<list name="a"><atom symbol="H"/><atom symbol="C"/></list><p name="p"><list>$a[2] 5</list></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "");
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0076"),
        "{:?}",
        doc.diagnostics()
    );
}
