//! A name in a conditional, a repeat or a select shown again (`$s.c`, an
//! extend) means what it means where it is written (REFERENCES-1.9), not
//! where it is shown.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::{text, type_into};

/// `held`, in a section with an `x` of its own, 5, and a `<p name="p">` of
/// `shown` beside another `x`, 6.
fn doc(held: &str, shown: &str) -> String {
    format!(
        r#"<section name="s"><mathInput name="x" prefill="5"><label>x</label></mathInput>{held}</section>
        <number name="x">6</number><p name="p">{shown}</p>"#
    )
}

#[test]
fn a_name_is_read_where_it_is_written() {
    let cc = r#"<conditionalContent name="c"><case condition="$x=5">y$x <number>$x+1</number></case><else>n$x</else></conditionalContent>"#;
    let repeat =
        r#"<repeatForSequence name="c" length="2" valueName="v">$v:$x </repeatForSequence>"#;
    let select = r#"<select name="c"><option>$x a</option></select>"#;
    for (held, shown, five, seven) in [
        (cc, "$s.c", "y5 6", "n7"),
        (cc, r#"<conditionalContent extend="$s.c"/>"#, "y5 6", "n7"),
        (repeat, "$s.c", "1:5, 2:5", "1:7, 2:7"),
        (select, "$s.c", "5 a", "7 a"),
    ] {
        let source = doc(held, shown);
        for load in [load, load_unpruned] {
            let mut d = load(&source).unwrap();
            assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
            assert_eq!(text(&d, "p"), five, "{source}");
            type_into(&mut d, "s.x", "7");
            assert_eq!(text(&d, "p"), seven, "{source}");
            assert_eq!(reference::check(&d), None);
        }
    }
}

/// A name of the iteration it is shown in is not the one it means.
#[test]
fn a_repeat_s_value_does_not_take_a_name_of_what_it_shows() {
    let d = load(
        r#"<section name="s"><number name="x">5</number><conditionalContent name="c"><case condition="$x=5">y$x</case><else>n</else></conditionalContent></section>
        <repeatForSequence length="2" valueName="x" name="r"><p name="p">$x$s.c</p></repeatForSequence>"#,
    )
    .unwrap();
    assert_eq!(text(&d, "r[2].p"), "2y5");
}

/// What is shown again in what is itself copied reads what its original
/// does.
#[test]
fn a_copy_of_what_shows_it_again_reads_the_same_names() {
    let cc = r#"<conditionalContent name="c"><case condition="$x=5">y$x</case><else>n$x</else></conditionalContent>"#;
    let repeat = r#"<repeat name="c" for="$x 2" valueName="v">$v</repeat>"#;
    for (held, five, seven) in [(cc, "y5", "n7"), (repeat, "5, 2", "7, 2")] {
        for after in [
            r#"<group name="g">$s.c</group><p name="p">$g</p>"#,
            r#"<group name="g">$s.c</group><p name="p"><group extend="$g"/></p>"#,
            r#"<p name="q">$s.c</p><p name="p" extend="$q"/>"#,
        ] {
            let source = format!(
                r#"<section name="s"><mathInput name="x" prefill="5"><label>x</label></mathInput>{held}</section><number name="x">6</number>{after}"#
            );
            let mut d = load(&source).unwrap();
            assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
            assert_eq!(text(&d, "p"), five, "{source}");
            type_into(&mut d, "s.x", "7");
            assert_eq!(text(&d, "p"), seven, "{source}");
        }
    }
}

/// One in an extend or a copy of a section is named through it: an
/// extend's follows the section's input, a copy's its own.
#[test]
fn one_in_a_copied_section_is_shown_again() {
    let cc = r#"<conditionalContent name="c"><case condition="$x=5">y$x</case><else>n$x</else></conditionalContent>"#;
    let repeat =
        r#"<repeatForSequence name="c" length="2" valueName="v">$v:$x</repeatForSequence>"#;
    let select = r#"<select name="c"><option>$x a</option></select>"#;
    for (held, tag, five, seven) in [
        (cc, "conditionalContent", "y5", "n7"),
        (repeat, "repeatForSequence", "1:5, 2:5", "1:7, 2:7"),
        (select, "select", "5 a", "7 a"),
    ] {
        for shown in [
            "$s2.c;$s3.c".to_string(),
            format!(r#"<{tag} extend="$s2.c"/>;<{tag} extend="$s3.c"/>"#),
            "$g;$s3.c".to_string(),
        ] {
            let source = format!(
                r#"<section name="s"><mathInput name="x" prefill="5"><label>x</label></mathInput>{held}</section>
                <section name="s2" extend="$s"/><section name="s3" copy="$s"/><group name="g">$s2.c</group>
                <number name="x">6</number><p name="p">{shown}</p>"#
            );
            for load in [load, load_unpruned] {
                let mut d = load(&source).unwrap();
                assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
                assert_eq!(text(&d, "p"), format!("{five};{five}"), "{source}");
                type_into(&mut d, "s.x", "7");
                assert_eq!(text(&d, "p"), format!("{seven};{five}"), "{source}");
                assert_eq!(reference::check(&d), None);
            }
        }
    }
}

/// So is one named in a repeat of a section that is extended.
#[test]
fn one_named_in_a_copied_repeat_is_shown_again() {
    let d = load(
        r#"<section name="s"><number name="x">5</number><conditionalContent name="c"><case condition="$x=5">y$x</case><else>n</else></conditionalContent></section>
        <section name="s2" extend="$s"/><number name="x">6</number>
        <section name="k"><repeatForSequence length="1" name="r"><p name="q">$s.c;$s2.c</p></repeatForSequence></section>
        <section name="k2" extend="$k"/><section name="k3" copy="$k"/>"#,
    )
    .unwrap();
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    assert_eq!(text(&d, "k2.r[1].q"), "y5;y5");
    assert_eq!(text(&d, "k3.r[1].q"), "y5;y5");
}

/// A reference to a copy of a spreadsheet's place, whose clones wait for
/// the grids, doesn't hold up the load.
#[test]
fn a_reference_to_a_copied_cell_loads() {
    let d = load(
        r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2"><row><cell>a</cell><cell name="b">2</cell></row></spreadsheet>
        <cell name="e" extend="$s.cellB1"/><p name="p">[$b.text] [$e.text]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&d, "p"), "[2] [2]");
}

/// One in a repeat's iteration (`$r[2].c`) reads that iteration's value and
/// components; a copy holds its own.
#[test]
fn one_in_an_iteration_is_shown_again() {
    let r = r#"<repeatForSequence name="r" length="3" valueName="v"><mathInput name="z" prefill="4"><label>z</label></mathInput><conditionalContent name="c"><case condition="$z=5">y$v</case><else>n$v</else></conditionalContent></repeatForSequence>"#;
    for (after, before, typed) in [
        (r#"<p name="p">$r[1].c $r[2].c</p>"#, "n1 n2", "n1 y2"),
        (
            r#"<p name="p"><conditionalContent extend="$r[2].c"/></p>"#,
            "n2",
            "y2",
        ),
        (
            r#"<group name="g">$r[2].c</group><p name="p">$g</p>"#,
            "n2",
            "y2",
        ),
        (
            r#"<repeatForSequence name="q" length="3" valueName="k"><p name="w">$r[$k].c</p></repeatForSequence><p name="p">$q[1].w.text $q[2].w.text</p>"#,
            "n1 n2",
            "n1 y2",
        ),
    ] {
        let source = format!("{r}{after}");
        for load in [load, load_unpruned] {
            let mut d = load(&source).unwrap();
            assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
            assert_eq!(text(&d, "p"), before, "{source}");
            type_into(&mut d, "r[2].z", "5");
            assert_eq!(text(&d, "p"), typed, "{source}");
            assert_eq!(reference::check(&d), None);
        }
    }
    // In a section and its copy: each reads its own repeat.
    let mut d = load(&format!(
        r#"<section name="s">{r}<p name="q">$r[2].c</p></section><section name="t" copy="$s"/><section name="u" extend="$s"/>"#
    ))
    .unwrap();
    type_into(&mut d, "s.r[2].z", "5");
    assert_eq!(
        ["s.q", "t.q", "u.q"].map(|q| text(&d, q)),
        ["y2", "n2", "y2"]
    );
    type_into(&mut d, "t.r[2].z", "5");
    type_into(&mut d, "s.r[2].z", "1");
    assert_eq!(
        ["s.q", "t.q", "u.q"].map(|q| text(&d, q)),
        ["n2", "y2", "n2"]
    );
}

/// A copy that holds the repeat reads its own, wherever it stands in it,
/// for a repeat in an iteration too.
#[test]
fn a_copy_of_the_repeat_reads_its_own_iteration() {
    let z = r#"<mathInput name="z" prefill="4"><label>z</label></mathInput>"#;
    for (held, four, five) in [
        (
            r#"<conditionalContent name="c"><case condition="$z=5">y$z</case><else>n$z</else></conditionalContent>"#,
            "n4",
            "y5",
        ),
        (
            r#"<repeatForSequence name="c" length="2" valueName="w">$w:$z</repeatForSequence>"#,
            "1:4, 2:4",
            "1:5, 2:5",
        ),
    ] {
        let r = format!(
            r#"<repeatForSequence name="r" length="3" valueName="v">{z}{held}</repeatForSequence>"#
        );
        let q = r#"<p name="q">$r[2].c</p>"#;
        for inside in [format!("{r}{q}"), format!("{q}{r}")] {
            let mut d = load(&format!(
                r#"<section name="s">{inside}</section><section name="t" copy="$s"/>"#
            ))
            .unwrap();
            type_into(&mut d, "s.r[2].z", "5");
            assert_eq!(
                ["s.q", "t.q"].map(|q| text(&d, q)),
                [five, four],
                "{inside}"
            );
            type_into(&mut d, "t.r[2].z", "5");
            type_into(&mut d, "s.r[2].z", "4");
            assert_eq!(
                ["s.q", "t.q"].map(|q| text(&d, q)),
                [four, five],
                "{inside}"
            );
        }
    }
}

/// So is a repeat or a select in one, with the draws it has there; one
/// whose iteration may be missing is refused, a conditional's shows
/// nothing while it is.
#[test]
fn a_repeat_or_a_select_in_an_iteration_is_shown_again() {
    let d = load(
        r#"<p name="p">$r[2].c</p><repeatForSequence name="r" length="3" valueName="v"><repeatForSequence name="c" length="2" valueName="w">$v$w</repeatForSequence></repeatForSequence>"#,
    )
    .unwrap();
    assert_eq!(text(&d, "p"), "21, 22");
    let d = load(
        r#"<p name="p">$r[2].c</p><repeatForSequence name="r" length="3" valueName="v"><p name="q"><select name="c" numToSelect="2"><option>$v a</option><option>b</option><option>d</option></select></p></repeatForSequence>"#,
    )
    .unwrap();
    assert_eq!(text(&d, "p"), text(&d, "r[2].q"));
    let live = |held: &str| {
        load(&format!(
            r#"<mathInput name="n" prefill="1"><label>n</label></mathInput><repeatForSequence name="r" length="$n" valueName="v">{held}</repeatForSequence><p name="p">$r[2].c</p>"#
        ))
        .unwrap()
    };
    let d = live(r#"<repeatForSequence name="c" length="2" valueName="w">w$w</repeatForSequence>"#);
    assert!(!d.diagnostics().is_empty());
    assert_eq!(text(&d, "p"), "");
    let mut d = live(
        r#"<conditionalContent name="c"><case condition="$v=2">y$v</case><else>n</else></conditionalContent>"#,
    );
    assert_eq!(text(&d, "p"), "");
    type_into(&mut d, "n", "2");
    assert_eq!(text(&d, "p"), "y2");
}

/// Nor does a copy that holds both a section and what shows its
/// conditional again read the original's.
#[test]
fn a_copy_of_both_reads_its_own_names() {
    let s = r#"<section name="s"><mathInput name="x" prefill="4"><label>x</label></mathInput><conditionalContent name="c"><case condition="$x=5">y$x</case><else>n$x</else></conditionalContent></section>"#;
    let q = r#"<p name="q">$s.c</p>"#;
    for inside in [format!("{s}{q}"), format!("{q}{s}")] {
        let mut d = load(&format!(
            r#"<section name="g">{inside}</section><section name="h" copy="$g"/><number name="x">9</number>"#
        ))
        .unwrap();
        type_into(&mut d, "g.s.x", "5");
        assert_eq!(
            ["g.q", "h.q"].map(|q| text(&d, q)),
            ["y5", "n4"],
            "{inside}"
        );
        type_into(&mut d, "h.s.x", "5");
        type_into(&mut d, "g.s.x", "4");
        assert_eq!(
            ["g.q", "h.q"].map(|q| text(&d, q)),
            ["n4", "y5"],
            "{inside}"
        );
    }
}
