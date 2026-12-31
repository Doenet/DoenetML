//! A value's tag made from a selection or a sampler of one stands for
//! what it picks (CHOICES-1.8), by `extend`, `copy` or `copyWithState`
//! (#4876, #3861); a copy holds what is picked when it is made
//! (COPIES-1.5), and an extend follows a new draw.

mod common;
use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn a_number_made_from_a_sampler_or_a_selection_of_one_is_what_it_picks() {
    for src in [
        r#"<sampleRandomNumbers name="w" from="4" to="4" type="discreteUniform"/>"#,
        r#"<selectFromSequence name="w" from="4" to="4"/>"#,
    ] {
        let src = format!(
            r#"{src}<p name="p"><number extend="$w"/> <number copy="$w"/> <number copyWithState="$w"/> <number>$w</number></p>"#
        );
        let doc = load(&src).unwrap();
        assert!(
            doc.diagnostics().is_empty(),
            "{src}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(text(&doc, "p"), "4 4 4 4", "{src}");
    }
}

#[test]
fn a_copy_of_a_sample_holds_it_and_an_extend_follows_a_resample() {
    let src = r#"<sampleRandomNumbers name="w" from="1" to="1000000" type="discreteUniform"/>
        <p name="p"><number name="e" extend="$w"/> <number name="c" copy="$w"/> <number name="s" copyWithState="$w"/></p>"#;
    let mut doc = load(src).unwrap();
    let before = text(&doc, "c");
    let w = doc.resolve_path("w").unwrap();
    doc.act(w, "resample", &[]);
    assert_ne!(text(&doc, "e"), before, "the extend follows the new draw");
    assert_eq!(text(&doc, "c"), before);
    assert_eq!(text(&doc, "s"), before);
}
