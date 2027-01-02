//! `addChildren` where the button or its target is in an iteration, a case,
//! or a copy of what holds one (ACTIONS-1.5, COPIES-1.1 to 1.4): each
//! addition goes to the target the button names now, with the values there
//! when it is made, and a reload makes the same.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

const TARGET: &str = r#"<section name="t"><p>a</p></section>"#;
const COUNT: &str = r#"<updateValue name="u" target="$n" newValue="$n+1" triggerWith="$add"/>"#;
const N: &str = r#"<number name="n">1</number>"#;

fn button(target: &str) -> String {
    format!(
        r#"<callAction name="add" target="${target}" actionName="addChildren"><p>x<number copyWithState="$n"/></p></callAction>"#
    )
}

fn repeat() -> String {
    format!(r#"<repeat name="r" for="1 2">{TARGET}</repeat>"#)
}

fn cases() -> String {
    format!(
        r#"<boolean name="z">true</boolean><updateValue name="other" target="$z" newValue="not $z" type="boolean"/>
        <conditionalContent><case condition="$z">{TARGET}</case><else><section name="t"><p>b</p></section></else></conditionalContent>"#
    )
}

/// Press each of `presses`, then check what each of `shows` holds, before
/// and after a reload.
fn check(src: &str, presses: &[&str], shows: &[(&str, &str)]) {
    let mut doc = load(src).unwrap();
    for name in presses {
        let button = doc.resolve_path(name).unwrap();
        doc.act(button, "trigger", &[]);
        assert_eq!(reference::check(&doc), None, "{src}");
    }
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    for (when, doc) in [("run", &doc), ("loaded again", &fresh)] {
        for &(name, text) in shows {
            assert_eq!(common::text(doc, name), text, "{name}, {when}: {src}");
        }
    }
}

#[test]
fn a_target_in_an_iteration() {
    check(
        &format!("{N}{}{}{COUNT}", repeat(), button("r[2].t")),
        &["add", "add"],
        &[("r[1].t", "a"), ("r[2].t", "ax1x2")],
    );
    // The one the index names as the button is pressed.
    check(
        &format!("{N}{}{}{COUNT}", repeat(), button("r[$n].t")),
        &["add", "add", "add"],
        &[("r[1].t", "ax1"), ("r[2].t", "ax2")],
    );
}

#[test]
fn a_target_in_each_case() {
    let src = format!("{N}{}{}{COUNT}", cases(), button("t"));
    check(&src, &["add", "add"], &[("t", "ax1x2")]);
    check(&src, &["add", "other", "add"], &[("t", "bx2")]);
    check(&src, &["add", "other", "add", "other"], &[("t", "ax1")]);
}

#[test]
fn a_copy_of_what_holds_the_button_and_such_a_target() {
    let held = [
        (
            format!("{N}{}{}{COUNT}", repeat(), button("r[2].t")),
            "",
            "r[2].t",
        ),
        (
            format!("{}{N}{}{COUNT}", button("r[2].t"), repeat()),
            "",
            "r[2].t",
        ),
        (format!("{N}{}{}{COUNT}", cases(), button("t")), "", "t"),
        (
            format!(
                r#"<repeat name="r" for="1 2">{N}{TARGET}{}{COUNT}</repeat>"#,
                button("t")
            ),
            "r[2].",
            "r[2].t",
        ),
        (format!("{N}{TARGET}{}{COUNT}", button("t")), "", "t"),
    ];
    for (held, place, target) in held {
        for copy in ["copy", "copyWithState"] {
            check(
                &format!(r#"<section name="s">{held}</section><section name="c" {copy}="$s"/>"#),
                &[
                    &format!("c.{place}add"),
                    &format!("c.{place}add"),
                    &format!("s.{place}add"),
                ],
                &[
                    (&format!("s.{target}"), "ax1"),
                    (&format!("c.{target}"), "ax1x2"),
                ],
            );
        }
        // An extend is its source again (REFERENCES-1.9).
        let src = format!(r#"<section name="s">{held}</section><section name="c" extend="$s"/>"#);
        let mut doc = load(&src).unwrap();
        for of in ["c", "s"] {
            let button = doc.resolve_path(&format!("{of}.{place}add")).unwrap();
            doc.act(button, "trigger", &[]);
        }
        let shows = |of: &str| common::text(&doc, &format!("{of}.{target}"));
        assert_eq!(shows("s").matches('x').count(), 2, "{src}");
        assert_eq!(shows("c"), shows("s"), "{src}");
    }
}

#[test]
fn what_was_added_before_a_copy_with_state_keeps_its_values() {
    let src = format!(
        r#"<section name="s">{N}{TARGET}{}{COUNT}</section><section name="q"><p>q</p></section>
        <callAction name="make" target="$q" actionName="addChildren"><section copyWithState="$s"/></callAction>"#,
        button("t")
    );
    check(
        &src,
        &["s.add", "s.add", "make", "s.add"],
        &[("s.t", "ax1x2x3"), ("q", "q3ax1x2")],
    );
}

#[test]
fn a_button_in_an_iteration_or_a_case() {
    let src = format!(
        r#"{N}{TARGET}<repeat name="r" for="1 2">{}</repeat><updateValue name="u" target="$n" newValue="$n+1" triggerWith="$r[1].add $r[2].add"/>"#,
        button("t")
    );
    check(&src, &["r[2].add", "r[1].add"], &[("t", "ax1x2")]);
    let case = format!(
        r#"{N}{TARGET}<boolean name="z">true</boolean><conditionalContent><case condition="$z">{}</case></conditionalContent>"#,
        button("t")
    );
    check(&case, &["add", "add"], &[("t", "ax1x1")]);
}

/// What it adds names a component that can't be read from the target: it
/// adds nothing, with a warning, and never the original's values.
#[test]
fn a_button_whose_children_can_not_be_read_there_adds_nothing() {
    let module = format!(
        "{TARGET}<module name=\"s\">{N}{}{COUNT}</module>",
        button("t")
    );
    for (src, press) in [
        (
            format!(r#"{module}<repeat name="r" for="1 2"><module name="c" copy="$s"/></repeat>"#),
            "r[2].c.add",
        ),
        (
            format!(
                r#"{module}<boolean name="z">true</boolean><conditionalContent><case condition="$z"><module name="c" copy="$s"/></case></conditionalContent>"#
            ),
            "c.add",
        ),
        (
            format!(
                r#"{TARGET}<repeat name="r" for="1 2">{N}{}</repeat>"#,
                button("t")
            ),
            "r[2].add",
        ),
        // Of a target in an iteration too, whose type is not known.
        (
            format!(
                r#"<repeat name="q" for="1"><section name="t"><p>a</p></section></repeat><boolean name="z">true</boolean><conditionalContent><case condition="$z">{N}{}</case></conditionalContent>"#,
                button("q[1].t")
            ),
            "add",
        ),
    ] {
        let doc = load(&src).unwrap();
        let told: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        // That alone: no error at a tag it never makes.
        assert_eq!(told, ["cells-action-unsupported"], "{src}");
        let t = if src.contains("q[1]") { "q[1].t" } else { "t" };
        check(&src, &[press, press], &[(t, "a")]);
    }
}

/// Any action of a target an index from a value names (`$r[$k].t`).
#[test]
fn an_action_of_the_target_an_index_names_now() {
    let src = r#"<number name="k">2</number><updateValue name="first" target="$k" newValue="1"/>
        <repeat name="r" for="1 2"><section name="t"><answer name="a"><mathInput name="m" prefill="3"/><award><when>$m=3</when></award></answer></section></repeat>
        <callAction name="submit" target="$r[$k].t" actionName="submitAllAnswers"/>
        <p name="p">$r[1].t.a.creditAchieved $r[2].t.a.creditAchieved</p>"#;
    check(src, &["submit"], &[("p", "0 1")]);
    check(src, &["first", "submit"], &[("p", "1 0")]);
}
