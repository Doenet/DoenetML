//! A `<sort>` of objects by a property of the one type they are: a list's
//! `type`, or the nearest type they share (LISTS-2.5, LISTS-2.8, #4719).

mod common;

use cells_core::testing::test_utils::load;

/// What the paragraph `p` shows, and the codes of the errors.
fn shown(sorts: &str, p: &str) -> (String, Vec<&'static str>) {
    let doc = load(&format!(
        r#"<graph><rectangle name="a" width="4"><label>A</label></rectangle><rectangle name="b" width="2"><label>B</label></rectangle><polygon name="c" vertices="(0,0) (1,1) (2,0)"><label>C</label></polygon><list name="l" type="polygon"><rectangle width="4"><label>D</label></rectangle><rectangle width="2"><label>E</label></rectangle></list><circle name="o"/></graph><setup>{sorts}</setup><p name="p">{p}</p>"#
    ))
    .unwrap();
    let codes = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    (common::text(&doc, "p"), codes)
}

#[test]
fn a_property_of_the_type_they_are_orders_them() {
    let (text, codes) = shown(
        r#"<sort name="s" sortByProp="width">$a $b</sort><sort name="u" sortByProp="numVertices">$a $c</sort><sort name="v" sortByProp="numVertices">$l $c</sort>"#,
        "$s[1].label $s[2].label $s[1].width; $u[1].label $u[2].label; $v[1].label",
    );
    assert_eq!(text, "B A 2; C A; C");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn a_property_only_some_have_is_an_error_and_they_keep_their_order() {
    for sort in ["$l", "$b $c", "$a $l"] {
        let (text, codes) = shown(
            &format!(r#"<sort name="s" sortByProp="width">{sort}</sort>"#),
            "$s[1].label $s[2].label",
        );
        let expected = match sort {
            "$l" => "D E",
            "$b $c" => "B C",
            _ => "A D",
        };
        assert_eq!(text, expected, "{sort}");
        assert_eq!(codes, ["doenet-w0198"], "{sort}");
    }
}

#[test]
fn objects_that_share_no_type_are_two_types() {
    let (_, codes) = shown(r#"<sort name="s" sortByProp="width">$a $o</sort>"#, "x");
    assert_eq!(codes, ["doenet-e0076"]);
}
