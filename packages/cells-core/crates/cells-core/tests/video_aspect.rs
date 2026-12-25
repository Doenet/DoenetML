//! A video's `aspectRatio`, its player's width over its height: as
//! written, 1 where that is no number, else 16/9, as the current core's.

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
    assert_eq!(common::text(&d, "p"), "1.78 2 1");
}
