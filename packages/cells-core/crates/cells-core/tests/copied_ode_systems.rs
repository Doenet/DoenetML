//! A copy of a numbered `<odeSystem>` (a copy of a type with a list) is
//! numbered where it is shown, as a copy of a `<men>` is (me.number): it
//! counts on among the document's equations, and its `equationTag` and the
//! LaTeX it tags say its own number. Once its copy panicked the build.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::text;

fn shows(source: &str, asked: &str, expected: &str) {
    for load in [load, load_unpruned] {
        let doc = load(&format!(r#"{source}<p name="asked">{asked}</p>"#)).unwrap();
        assert_eq!(text(&doc, "asked"), expected, "{source}");
    }
}

const ODE: &str = r#"<odeSystem name="a" number><rightHandSide>x</rightHandSide></odeSystem>"#;

#[test]
fn a_copied_numbered_ode_system_counts_on() {
    let asked = "$a.equationTag|$c.equationTag|$z.equationTag";
    for copy in [
        r#"<odeSystem extend="$a" name="c"/>"#,
        r#"<odeSystem copy="$a" name="c"/>"#,
    ] {
        shows(
            &format!(r#"{ODE}{copy}<men name="z">z</men>"#),
            asked,
            "1|2|3",
        );
    }
    // A copy of the copy is one more.
    shows(
        &format!(
            r#"{ODE}<odeSystem extend="$a" name="b"/><odeSystem extend="$b" name="c"/><men name="z">z</men>"#
        ),
        asked,
        "1|3|4",
    );
}

#[test]
fn a_copied_ode_system_tags_its_latex_with_its_own_number() {
    shows(
        &format!(r#"{ODE}<odeSystem extend="$a" name="c"/>"#),
        "$c.latex",
        r"\frac{dx}{dt} &=  x\tag{2}\\x(0) &= 0\notag",
    );
}

#[test]
fn an_ode_system_in_an_extended_section_is_numbered_there() {
    shows(
        r#"<section name="sec"><odeSystem name="a" number/></section><section extend="$sec" name="s2"/><men name="z">z</men>"#,
        "$a.equationTag|$s2.a.equationTag|$z.equationTag",
        "1|2|3",
    );
    // Unnumbered, it takes none, nor does its copy.
    shows(
        r#"<section name="sec"><odeSystem name="a"/></section><section extend="$sec" name="s2"/><men name="z">z</men>"#,
        "$a.equationTag|$s2.a.equationTag|$z.equationTag",
        "||1",
    );
}
