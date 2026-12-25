//! `$l[$v]` by the value of a repeat over a sequence names the entry at
//! that value, not at the iteration's position (NAMES-1.3, #4470).

mod common;

use cells_core::testing::test_utils::load;

const LIST: &str = r#"<setup><list name="l" type="point">(1,2) (3,4) (5,6)</list><math name="k">2</math><sequence name="s" from="2" to="3"/></setup>"#;

fn shown(repeat: &str) -> String {
    let doc = load(&format!(r#"{LIST}<p name="p">{repeat}</p>"#)).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    common::text(&doc, "p")
}

#[test]
fn a_value_picks_the_point_there() {
    for (from, want) in [
        (r#"from="2" to="3""#, "3, 5"),
        (r#"length="3""#, "1, 3, 5"),
        (r#"from="3" step="-1" length="2""#, "5, 3"),
        (r#"from="1" to="3" exclude="2""#, "1, 5"),
        (r#"from="$k" length="2""#, "3, 5"),
        (r#"from="0" to="$k""#, "＿, 1, 3"),
    ] {
        let body = r#"<number extend="$l[$v].x"/>"#;
        assert_eq!(
            shown(&format!(
                r#"<repeatForSequence {from} valueName="v">{body}</repeatForSequence>"#
            )),
            want,
            "{from}"
        );
    }
    assert_eq!(
        shown(r#"<repeat for="$s" valueName="v">$l[$v]</repeat>"#),
        "(3, 4), (5, 6)"
    );
    assert_eq!(
        shown(r#"<repeatForSequence length="2" indexName="i">$l[$i]</repeatForSequence>"#),
        "(1, 2), (3, 4)"
    );
}

/// One that counts by ones from a written number is known at load, so a
/// component is made from it.
#[test]
fn a_point_is_made_from_the_one_at_a_value() {
    assert_eq!(
        shown(
            r#"<repeatForSequence from="2" to="3" valueName="v"><point extend="$l[$v]"/></repeatForSequence>"#
        ),
        "(3, 4), (5, 6)"
    );
}
