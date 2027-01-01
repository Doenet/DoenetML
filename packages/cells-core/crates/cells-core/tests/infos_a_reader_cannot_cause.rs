//! An info says at load what a reader can leave missing, once, and not
//! where no reader can (DIAGNOSTICS-2.9, #3949).

use cells_core::testing::test_utils::load;

fn infos(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|c| c == "doenet-i0054" || c.starts_with("cells-parabola"))
        .collect()
}

/// A copy of a line's point keeps the one the input starts at; from an
/// input that starts past them, it holds none.
#[test]
fn a_copy_of_a_point_that_is_there_has_no_info() {
    let with = |start: &str, attr: &str| {
        infos(&format!(
            r#"<graph><line name="l" through="(7,8) (9,10)"/></graph><mathInput name="i" prefill="{start}"/><math {attr}="$l.points[$i].coords"/>"#
        ))
        .len()
    };
    assert_eq!(with("1", "copy"), 0);
    assert_eq!(with("2", "copy"), 0);
    assert_eq!(with("3", "copy"), 1);
    assert_eq!(with("", "copy"), 1);
    assert_eq!(with("1", "extend"), 1);
}

/// What is read through a tag that extends an iteration by an input's
/// index is said once, at the tag.
#[test]
fn an_extended_iteration_says_it_at_its_tag() {
    let of = |rest: &str| {
        infos(&format!(
            r#"<mathInput name="k" prefill="2"/><repeatForSequence from="5" to="7" valueName="v" indexName="i" name="r"><number>$v+$i</number></repeatForSequence><setup><group extend="$r[$k]" name="h"/></setup><p>{rest}</p>"#
        ))
        .len()
    };
    assert_eq!(of("$h.v $h.i"), 1);
    assert_eq!(of("$h.v $r[$k].v"), 2);
}

/// A parabola through points a reader drags has the info where they start
/// one above the other, and none where they stand apart.
#[test]
fn a_parabola_of_dragged_points_has_the_info_where_they_start_above() {
    let of = |b: &str| {
        infos(&format!(
            r#"<graph><point name="A">(1,2)</point><point name="B"{b}</point><parabola through="$A $B"/></graph>"#
        ))
    };
    assert_eq!(of(">(1,3)"), ["cells-parabola-may-be-above"]);
    assert!(of(">(3,3)").is_empty());
    assert!(of(">(1,2)").is_empty());
}
