//! What is chained to a button or an object in a container is, in an extend
//! of the container, chained to the extend's own: one click runs it once, in
//! the container clicked (ACTIONS-1.1, #6027).

mod common;

use cells_core::testing::test_utils::load;

/// What `p` holds after each of `clicks`, a component and its action.
fn after(src: &str, clicks: &[(&str, &str)]) -> Vec<String> {
    let mut doc = load(src).unwrap();
    (clicks.iter())
        .map(|&(name, action)| {
            let at = doc.resolve_path(name).unwrap_or_else(|| panic!("{name}"));
            doc.act(at, action, &[]);
            common::text(&doc, "p")
        })
        .collect()
}

const COUNTS: &str =
    r#"<number name="t">0</number><number name="u">0</number><number name="w">0</number>"#;

#[test]
fn an_action_chained_inside_follows_its_own_containers_button() {
    for (inside, outside) in [
        (
            r#"<updateValue triggerWith="$b" target="$u" newValue="$u+10"/>"#,
            r#"<updateValue triggerWith="$s.b" target="$w" newValue="$w+100"/>"#,
        ),
        (
            r#"<triggerSet triggerWith="$b"><updateValue target="$u" newValue="$u+10"/></triggerSet>"#,
            r#"<triggerSet triggerWith="$s.b"><updateValue target="$w" newValue="$w+100"/></triggerSet>"#,
        ),
    ] {
        for copy in ["extend", "copy", "copyWithState"] {
            let src = format!(
                r#"{COUNTS}<section name="s"><updateValue name="b" target="$t" newValue="$t+1"/><group>{inside}</group></section>
                <section name="e" {copy}="$s"/><section name="e2" extend="$e"/>{outside}<p name="p">$t $u $w</p>"#
            );
            let clicks = ["s.b", "e.b", "e2.b"].map(|b| (b, "trigger"));
            assert_eq!(
                after(&src, &clicks),
                ["1 10 100", "2 20 100", "3 30 100"],
                "{src}"
            );
        }
    }
}

#[test]
fn a_click_on_an_object_of_an_extend_is_what_is_chained_there_waits_for() {
    let src = format!(
        r#"{COUNTS}<section name="s"><graph name="g"><point name="P">(1,2)</point></graph><updateValue triggerWhenObjectsClicked="$g.P" target="$u" newValue="$u+10"/></section>
        <section name="e" extend="$s"/><updateValue triggerWhenObjectsClicked="$s.g.P" target="$w" newValue="$w+100"/><p name="p">$t $u $w</p>"#
    );
    let clicks = ["s.g.P", "e.g.P"].map(|b| (b, "pointClicked"));
    assert_eq!(after(&src, &clicks), ["0 10 100", "0 20 100"]);
    let doc = load(&src).unwrap();
    assert!(doc.click_target(doc.resolve_path("e.g.P").unwrap()));
}

/// An action chained to a button outside the container runs in the
/// original alone.
#[test]
fn an_action_chained_to_what_is_outside_runs_once() {
    let src = format!(
        r#"{COUNTS}<updateValue name="b" target="$t" newValue="$t+1"/><section name="s"><updateValue triggerWith="$b" target="$u" newValue="$u+10"/></section>
        <section name="e" extend="$s"/><p name="p">$t $u $w</p>"#
    );
    assert_eq!(after(&src, &[("b", "trigger")]), ["1 10 0"]);
}
