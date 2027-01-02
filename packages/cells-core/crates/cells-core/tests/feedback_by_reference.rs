//! A `<feedback>` a reference gives, by itself or in a group or a module, is
//! the box with a heading it is where it is written (REFERENCES-1.9), and is
//! withheld where a host shows no feedback.

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

#[test]
fn a_feedback_by_reference_is_one() {
    const F: &str = "<feedback>good</feedback>";
    for (way, source) in [
        ("written", F.to_string()),
        ("group", format!("<group>{F}</group>")),
        (
            "reference",
            r#"<setup><feedback name="f">good</feedback></setup>$f"#.to_string(),
        ),
        (
            "a reference of a reference",
            r#"<setup><feedback name="f">good</feedback><group name="g">$f</group></setup>$g"#
                .to_string(),
        ),
        (
            "reference to a group",
            format!(r#"<setup><group name="g">{F}</group></setup>$g"#),
        ),
        (
            "copy of a group",
            format!(r#"<setup><group name="g">{F}</group></setup><group copy="$g"/>"#),
        ),
        (
            "module",
            format!(r#"<setup><module name="g">{F}</module></setup><module copy="$g"/>"#),
        ),
    ] {
        let doc = load(&source).unwrap();
        let sent = |show_feedback| {
            let flags = DisplayFlags {
                show_feedback,
                ..Default::default()
            };
            let tree = format!(
                "{:?}",
                View::new(&doc, flags, Default::default()).tree(&doc)
            );
            (tree.matches("heading").count(), tree.contains("good"))
        };
        assert_eq!(sent(true), (1, true), "{way}");
        assert_eq!(sent(false), (0, false), "{way}");
    }
}
