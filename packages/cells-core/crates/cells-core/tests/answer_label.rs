//! An answer's `<label>` labels its one input written out with no label of
//! its own; otherwise it labels none, a warning at the label
//! (`doenet-w0209`, ANSWERS-1.7).

use cells_core::testing::test_utils::load;

/// The codes of the document's warnings about labels.
fn w0209(src: &str) -> usize {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0209")
        .count()
}

/// With several inputs, the label labels none of them.
#[test]
fn with_several_inputs_the_label_labels_none() {
    assert_eq!(
        w0209(
            r#"<answer><label>Speed</label><mathInput/><mathInput/><award><when>true</when></award></answer>"#
        ),
        1
    );
}

/// An input with a label of its own isn't labeled by the answer.
#[test]
fn an_input_with_its_own_label_is_not_labeled() {
    assert_eq!(
        w0209(
            r#"<answer><label>Speed</label><mathInput><label>v</label></mathInput><award><when>true</when></award></answer>"#
        ),
        1
    );
}

/// One input with no label of its own is labeled: no warning. Nor is
/// there one for an answer with no label.
#[test]
fn one_unlabeled_input_takes_the_label() {
    assert_eq!(
        w0209(
            r#"<answer><label>Speed</label><mathInput/><award><when>true</when></award></answer>"#
        ),
        0
    );
    assert_eq!(
        w0209(r#"<answer><mathInput/><mathInput/><award><when>true</when></award></answer>"#),
        0
    );
}
