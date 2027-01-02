//! A list that names one value twice takes an entry, the first write of
//! that value winning (INTERACTION-2.4): every entry through a list input
//! was refused, one that changes another value of it too.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn the_first_write_wins() {
    for input in [
        r#"<list name="w">$m $m 7</list><mathInput list name="iw" bindValueTo="$w"/>"#,
        r#"<mathInput list name="iw">$m $m 7</mathInput>"#,
    ] {
        let mut doc = load(&format!(
            r#"<math name="m">3</math>{input}<p name="p">$iw|$m</p>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).all(|d| d.code != "cells-request-reaches-its-source-twice"),
            "{input}"
        );
        let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
        for (typed, after) in [
            ("3, 3, 8", "3, 3, 8|3"),
            ("4, 5, 9", "4, 4, 9|4"),
            ("1, 1, 1", "1, 1, 1|1"),
        ] {
            common::type_into(&mut doc, "iw", typed);
            assert_eq!(shown(&doc), after, "{input}");
        }
    }
}

/// A sort's item writes one value or another by the order, so a list of
/// them takes no entry, with a warning (INTERACTION-1.7).
#[test]
fn a_sort_still_takes_none() {
    for bound in [
        r#"<mathInput list name="iw" bindValueTo="$so"/>"#,
        r#"<list name="w">$so</list><mathInput list name="iw" bindValueTo="$w"/>"#,
    ] {
        let mut doc = load(&format!(
            r#"<list name="l">2 1</list><sort name="so">$l</sort>{bound}<p name="p">$so|$l</p>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.code == "cells-request-reaches-its-source-twice"),
            "{bound}"
        );
        common::type_into(&mut doc, "iw", "5, 6");
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "1, 2|2, 1", "{bound}");
    }
}
