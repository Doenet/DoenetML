//! The host's clock (ADR 0120, Decision 1): the document says when it next
//! needs to hear the time, and which animation a time steps; `animateTo`
//! steps it.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn animate_to(doc: &mut Document, now: f64) {
    while let Some(c) = doc.animation_due(now) {
        doc.act(c, "animateTo", &[now]);
    }
}

#[test]
fn nothing_waits_for_the_time_until_an_animation_is_on() {
    let mut doc = load(
        r#"<number name="n">1</number>
<animateFromSequence name="a" target="$n" from="1" to="4" animationInterval="250"/>"#,
    )
    .unwrap();
    assert_eq!(doc.next_wake_at(), None);
    assert_eq!(doc.animation_due(1e9), None);
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "startAnimation", &[]);
    // At once: it learns the time from the next call.
    assert_eq!(doc.next_wake_at(), Some(f64::NEG_INFINITY));
    animate_to(&mut doc, 1000.0);
    assert_eq!(doc.next_wake_at(), Some(1250.0));
    assert_eq!(doc.value("n", "value"), Some(1.0));
    animate_to(&mut doc, 1600.0);
    assert_eq!(doc.value("n", "value"), Some(3.0));
    assert_eq!(doc.next_wake_at(), Some(1750.0));
    doc.act(a, "stopAnimation", &[]);
    assert_eq!(doc.next_wake_at(), None);
}

#[test]
fn the_earliest_of_two_animations_wakes_the_host() {
    let mut doc = load(
        r#"<number name="n">1</number><number name="m">1</number>
<animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="300" animationOn/>
<animateFromSequence name="b" target="$m" from="1" to="9" animationInterval="200" animationOn/>"#,
    )
    .unwrap();
    animate_to(&mut doc, 0.0);
    assert_eq!(doc.next_wake_at(), Some(200.0));
    animate_to(&mut doc, 600.0);
    assert_eq!(doc.value("n", "value"), Some(3.0));
    assert_eq!(doc.value("m", "value"), Some(4.0));
    assert_eq!(doc.next_wake_at(), Some(800.0));
}

#[test]
fn a_mode_that_runs_once_stops_waking_the_host_at_its_end() {
    let mut doc = load(
        r#"<number name="n">1</number>
<animateFromSequence name="a" target="$n" from="1" to="3" animationMode="increase once" animationInterval="100" animationOn/>"#,
    )
    .unwrap();
    animate_to(&mut doc, 0.0);
    animate_to(&mut doc, 1000.0);
    assert_eq!(doc.value("n", "value"), Some(3.0));
    assert_eq!(doc.next_wake_at(), None);
}

#[test]
fn the_time_it_last_stepped_is_saved() {
    let src = r#"<number name="n">1</number>
<animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="100" animationOn/>"#;
    let mut doc = load(src).unwrap();
    animate_to(&mut doc, 0.0);
    animate_to(&mut doc, 250.0);
    let state = doc.save_state();
    let mut again = load(src).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(again.value("n", "value"), Some(3.0));
    assert_eq!(again.next_wake_at(), Some(300.0));
}

#[test]
fn a_read_only_document_does_not_wait_for_the_time() {
    let mut doc = load(
        r#"<number name="n">1</number>
<animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="100" animationOn/>"#,
    )
    .unwrap();
    doc.set_read_only(true);
    assert_eq!(doc.next_wake_at(), None);
    assert_eq!(doc.animation_due(1e9), None);
}

/// On at load (a written `animationOn`), it starts with the first time it
/// hears, as `startAnimation` would: from the value nearest its target's
/// (animateFromSequence.start, CORE-REQUESTS row 86).
#[test]
fn on_at_load_it_starts_from_its_targets_value_when_it_first_hears_the_time() {
    let mut doc = load(
        r#"<number name="n">2.6</number>
<animateFromSequence name="a" target="$n" from="1" to="5" animationInterval="100" animationOn/>"#,
    )
    .unwrap();
    assert_eq!(doc.next_wake_at(), Some(f64::NEG_INFINITY));
    animate_to(&mut doc, 0.0);
    assert_eq!(doc.value("n", "value"), Some(3.0));
    assert_eq!(doc.value("a", "selectedIndex"), Some(3.0));
    animate_to(&mut doc, 100.0);
    assert_eq!(doc.value("n", "value"), Some(4.0));
}
