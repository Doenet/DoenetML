//! A division shown as a list (`asList`, a `<problems>`'s default) draws
//! only its items: what else is written beside them is a warning at it,
//! and loose text one at the division (section.as-list, DIAGNOSTICS-2.1,
//! #5558).

use cells_core::testing::test_utils::load;

fn warned(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "cells-not-a-list-item")
        .map(|d| format!("{:?}", d.node))
        .collect()
}

#[test]
fn its_items_are_no_warning() {
    for src in [
        "<problems><introduction>I</introduction><problem><p>a</p></problem><conclusion>C</conclusion></problems>",
        "<problems><title>T</title><problem><p>a</p></problem><cascade><problem><p>b</p></problem><cascadeMessage>m</cascadeMessage></cascade></problems>",
        "<problems><problem><p>a</p></problem><proof><p>h</p></proof><aside><p>h</p></aside><definition><p>d</p></definition></problems>",
        "<problems><page><problem><p>a</p></problem></page></problems>",
        "<problems>\n  <problem><p>a</p></problem>\n</problems>",
    ] {
        assert_eq!(warned(src), Vec::<String>::new(), "{src}");
    }
}

#[test]
fn what_else_is_written_is() {
    assert_eq!(
        warned("<problems><p>stray</p><problem><p>a</p></problem><math>x</math></problems>").len(),
        2
    );
    assert_eq!(
        warned("<problems>loose<problem><p>a</p></problem></problems>").len(),
        1
    );
    assert_eq!(
        warned("<problems><cascade><p>q</p><problem><p>a</p></problem></cascade></problems>").len(),
        1
    );
}

#[test]
fn what_draws_nothing_is_no_warning() {
    let src = r#"<setup><boolean name="b">false</boolean><number name="n">1</number></setup>
    <problems><styleDefinition styleNumber="4" lineColor="red"/><variantControl numVariants="3"/><problem><p>a</p></problem><updateValue target="$n" newValue="2" triggerWhen="$b"/></problems>"#;
    assert_eq!(warned(src), Vec::<String>::new());
}
