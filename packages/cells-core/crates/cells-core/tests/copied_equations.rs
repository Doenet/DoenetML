//! A copy of a numbered equation is numbered where it is shown, as a
//! copied section is (#4811): it counts on among the document's equations,
//! and what names it (its `equationTag`, a `<ref>`, its display's LaTeX)
//! says that number.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::text;

fn shows(source: &str, asked: &str, expected: &str) {
    for load in [load, load_unpruned] {
        let doc = load(&format!(r#"{source}<p name="asked">{asked}</p>"#)).unwrap();
        assert_eq!(text(&doc, "asked"), expected, "{source}");
    }
}

#[test]
fn a_copied_equation_counts_on() {
    let two = r#"<men name="m">a</men><men name="n">b</men>"#;
    let after = r#"<men name="z">z</men>"#;
    let asked = r#"$m.equationTag|$c.equationTag|$z.equationTag|<ref to="$c"/>"#;
    for copy in [
        r#"<men extend="$m" name="c"/>"#,
        r#"<men copy="$m" name="c"/>"#,
        r#"<men extend="$m" name="c" hide/>"#,
    ] {
        shows(&format!("{two}{copy}{after}"), asked, "1|3|4|(3)");
    }
    // Before its source, it is the first.
    shows(
        &format!(r#"<men extend="$m" name="c"/>{two}{after}"#),
        asked,
        "2|1|4|(1)",
    );
    // A reference written where it stands is one more equation.
    shows(&format!("{two}$m{after}"), "$z.equationTag", "4");
}

#[test]
fn an_equation_in_a_copied_container_counts_on() {
    for tag in ["section", "p"] {
        shows(
            &format!(
                r#"<{tag} name="s"><men name="m">a</men></{tag}><{tag} extend="$s" name="t"/><men name="z">z</men>"#
            ),
            "$m.equationTag|$t.m.equationTag|$z.equationTag",
            "1|2|3",
        );
    }
}

#[test]
fn the_rows_of_a_copied_display_count_on() {
    let z = r#"<men name="z">z</men>"#;
    for (source, asked, expected) in [
        (
            r#"<mdn name="m"><mrow name="r">a</mrow><mrow name="s">b</mrow></mdn><mdn extend="$m" name="c"/>"#,
            "$m.s.equationTag|$c.r.equationTag|$c.s.equationTag|$c.latex|$z.equationTag",
            r"2|3|4|\tag{3}a\\\tag{4}b|5",
        ),
        (
            r#"<md name="m"><mrow name="r" number>a</mrow><mrow name="s">b</mrow></md><md extend="$m" name="c"/>"#,
            "$c.r.equationTag|$c.s.equationTag|$c.latex|$z.equationTag",
            r"2||\tag{2}a\\\notag b|3",
        ),
        // A copied row by its source's `number`, else by its own display.
        (
            r#"<mdn name="m"><mrow name="r">a</mrow></mdn><mdn name="c"><mrow extend="$m.r" name="q"/></mdn>"#,
            "$q.equationTag|$c.latex|$z.equationTag",
            r"2|\tag{2}a|3",
        ),
        (
            r#"<mdn name="m"><mrow name="r">a</mrow></mdn><md name="c"><mrow extend="$m.r" name="q"/></md>"#,
            "$q.equationTag|$c.latex|$z.equationTag",
            r"|\notag a|2",
        ),
        (
            r#"<md name="m"><mrow name="r" number>a</mrow></md><md name="c"><mrow extend="$m.r" name="q"/></md>"#,
            "$q.equationTag|$c.latex|$z.equationTag",
            r"2|\tag{2}a|3",
        ),
    ] {
        shows(&format!("{source}{z}"), asked, expected);
    }
}
