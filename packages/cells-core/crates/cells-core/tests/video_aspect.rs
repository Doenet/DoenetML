//! A video's `aspectRatio`, its player's width over its height: as
//! written, else 16/9, also where that is no number above 0, an error at
//! it (video.aspect-ratio, #5854).

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn a_videos_aspect_ratio_is_written_or_sixteen_ninths() {
    let d = load(
        r#"<video name="a" youtube="tJ4ypc5L6uU"><shortDescription>v</shortDescription></video>
           <video name="b" aspectRatio="2" youtube="tJ4ypc5L6uU"><shortDescription>v</shortDescription></video>
           <video name="c" aspectRatio="x" youtube="tJ4ypc5L6uU"><shortDescription>v</shortDescription></video>
           <p name="p">$a.aspectRatio $b.aspectRatio $c.aspectRatio</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&d, "p"), "1.78 2 1.78");
}

#[test]
fn one_that_is_no_number_above_0_is_read_as_not_written() {
    let mut d = load(
        r#"<mathInput name="i" prefill="-1"/><setup><video name="a" aspectRatio="abc"/><video name="b" aspectRatio="-4/3"/><video name="c" aspectRatio="$i"/></setup>
           <p name="p">$a.aspectRatio $b.aspectRatio $c.aspectRatio</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&d, "p"), "1.78 1.78 1.78");
    let errors = d.diagnostics().iter();
    let errors = errors.filter(|d| d.kind == cells_core::DiagnosticKind::Error);
    assert_eq!(errors.count(), 2);
    common::type_into(&mut d, "i", "3");
    assert_eq!(common::text(&d, "p"), "1.78 1.78 3");
}
