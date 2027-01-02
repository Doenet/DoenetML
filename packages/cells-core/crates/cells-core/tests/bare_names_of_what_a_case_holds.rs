//! A bare reference to a name in a conditional's cases (`$cc.x`) shows
//! what the case shown holds, one blank while no case is shown
//! (CHOICES-1.5), and in a copy of the section or module around it the
//! copy's own (COPIES-1.1, #2978).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

const HELD: &str = r#"<booleanInput name="b"/><number name="n">2</number><conditionalContent name="cc"><case condition="$b"><p name="x">a</p><repeat name="r" for="4 5" valueName="v"><number>$v</number></repeat><sequence name="z" length="3"/><sequence name="d" length="$n"/><list name="l" type="number">6 7</list></case>ELSE</conditionalContent>"#;

/// What a conditional with no else shows by name, as its case comes and
/// goes.
#[test]
fn one_blank_while_no_case_is_shown() {
    let doc = HELD.replace("ELSE", "");
    let mut doc = load(&format!(
        r#"{doc}<div name="x1">$cc.x</div><div name="r1">$cc.r</div><p name="z1">[$cc.z]</p><p name="d1">[$cc.d]</p><p name="l1">[$cc.l]</p>"#
    ))
    .unwrap();
    let names = ["x1", "r1", "z1", "d1", "l1"];
    let blank = ["＿", "＿", "[＿]", "[＿]", "[＿]"];
    for on in [false, true, false] {
        set(&mut doc, "b", "value", if on { 1.0 } else { 0.0 });
        let shown = names.map(|n| text(&doc, n));
        if on {
            assert_eq!(shown, ["a", "4, 5", "[1, 2, 3]", "[1, 2]", "[6, 7]"]);
        } else {
            assert_eq!(shown, blank);
        }
    }
    let infos = (doc.diagnostics().iter()).filter(|d| d.code == "doenet-i0055");
    assert_eq!(infos.count(), names.len(), "one at each reference");
}

/// With an else there is always a case, and no blank; a graph draws none.
#[test]
fn no_blank_where_a_case_is_always_shown_or_in_a_graph() {
    let doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><p name="x">a</p></case><else><p name="x">c</p></else></conditionalContent><div name="x1">$cc.x</div>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "x1"), "c");
    let doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="q" for="1 2" valueName="v"><point>($v,2)</point></repeat></case></conditionalContent><graph name="g">$cc.q</graph>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().all(|d| d.code != "doenet-i0055"));
}

/// A module's copy shows the names of its own conditional.
#[test]
fn a_copy_shows_its_own() {
    let doc = load(
        r#"<setup><module name="m"><moduleAttributes><number name="n">2</number></moduleAttributes><conditionalContent name="cc"><case condition="1=1"><number name="x">$n</number><repeatForSequence name="r" length="$n" valueName="v"><number>$v</number></repeatForSequence><sequence name="z" length="$n"/></case></conditionalContent><p name="p">[$cc.x] [$cc.r] [$cc.z]</p></module></setup><module copy="$m" n="4" name="c"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "c.p"), "[4] [1, 2, 3, 4] [1, 2, 3, 4]");
}

/// A copied section's follow the copy's input, not the original's.
#[test]
fn a_copied_section_follows_its_own_input() {
    let mut doc = load(
        r#"<section name="k"><mathInput name="n" prefill="2"/><conditionalContent name="cc"><case condition="1=1"><sequence name="z" length="$n"/></case></conditionalContent><p name="p">[$cc.z]</p></section><section copy="$k" name="k2"/>"#,
    )
    .unwrap();
    let four = doc.parse_math("4").unwrap();
    let n = doc.resolve_path("k2.n").unwrap();
    doc.act(n, "updateImmediateValue", &[four]);
    doc.act(n, "updateValue", &[]);
    assert_eq!(text(&doc, "k.p"), "[1, 2]");
    assert_eq!(text(&doc, "k2.p"), "[1, 2, 3, 4]");
}
