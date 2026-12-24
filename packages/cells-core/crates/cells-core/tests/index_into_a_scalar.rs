//! A scalar has no entries (NAMES-1.3): an index into one number, text,
//! boolean, coordinate or set, or one more than a matrix's two or a list
//! of points' two, names nothing in any state, an error at load
//! (DIAGNOSTICS-2.7, #4547). One value a chooser picks or samples is that
//! value.

mod common;
use cells_core::testing::test_utils::load;

const SETUP: &str = r#"<setup><math name="ms">5</math><number name="n">5</number><point name="P">(3,4)</point><matrix name="M"><row>1 2</row><row>3 4</row></matrix><math name="mm" format="latex">\begin{bmatrix}1 &amp; 2\\3 &amp; 4\end{bmatrix}</math><function name="f">x^3-x</function><subsetOfReals name="s">(0,1)</subsetOfReals><selectFromSequence name="sq" from="5" to="5"/><selectFromSequence name="sl" type="letters" from="d" to="d"/><selectFromSequence name="s2" extend="$sq"/><selectFromSequence name="s4" from="1" to="5" numToSelect="2"/><sampleRandomNumbers name="s6" type="discreteUniform" from="4" to="4"/><text name="t">hi there</text></setup><choiceInput name="ct" preselectChoice="1"><choice>a</choice><choice>b</choice></choiceInput>"#;

fn errors(written: &str) -> usize {
    let doc = load(&format!(r#"{SETUP}<p name="p">{written}</p>"#)).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .count()
}

#[test]
fn an_index_into_a_scalar_is_an_error() {
    for written in [
        "$ms.value[1]",
        "$n.value[1]",
        "$P.x[1]",
        "$P.y[1]",
        "$M[1][2][3]",
        "$M.matrix[1][2][3]",
        "$mm[1][2][1]",
        "$f.maxima[1][2][1]",
        "$s[1]",
        "$ct.selectedValue[1]",
        "$sq[1]",
        "$sl[1]",
        "$s2[1]",
        "$s6[1]",
        "$t.words[1][1]",
    ] {
        assert_eq!(errors(written), 1, "{written}");
    }
}

#[test]
fn an_index_into_what_has_entries_is_read() {
    for (written, shows) in [
        ("$M[1][2]", "2"),
        ("$mm[1][2]", "2"),
        ("$f.maxima[1][2]", "0.385"),
        ("$s4[2]", "3"),
        ("$sq", "5"),
        ("$t.words[2]", "there"),
    ] {
        assert_eq!(errors(written), 0, "{written}");
        let doc = load(&format!(r#"{SETUP}<p name="p">{written}</p>"#)).unwrap();
        assert_eq!(common::text(&doc, "p"), shows, "{written}");
    }
}

/// One component stands for its wrapper, an iteration or a one-pick
/// select, and an index reads into it; an entry of a list of points is
/// the point (LISTS-2.3, LISTS-2.4, CHOICES-1.8, #4546, #4584).
#[test]
fn an_index_reads_into_the_one_component_a_reference_stands_for() {
    const L: &str = r#"<list name="l" type="point">(1,2) (3,4)</list><number name="i">2</number>"#;
    const S: &str = r#"<select name="s"><option><math>(1,2,3)</math></option></select>"#;
    const S2: &str = r#"<select name="s"><option><math>(1,2,3)</math></option><option><math>(4,2,6)</math></option></select>"#;
    const R: &str = r#"<repeat name="r" for="1 2" valueName="v"><setup><number name="n">5</number></setup><math>($v,8)</math></repeat>"#;
    const RR: &str = r#"<repeat name="r" for="1 2" valueName="v"><repeat for="7 8" valueName="w"><math>($v,$w)</math></repeat></repeat>"#;
    for (setup, written, shows) in [
        (L, "$l[2][1]", "3"),
        (L, "$l[$i][$i]", "4"),
        (L, r#"<text extend="$l[1][2]"/>"#, "2"),
        (S, "$s[2]", "2"),
        (S2, "$s[2]", "2"),
        (S, r#"<text extend="$s[3]"/>"#, "3"),
        (R, "$r[2][1]", "2"),
        (R, "$r[2][2]", "8"),
        // An index read through an iteration, a load crash before.
        (R, "$r[2][$r[1][1]]", "2"),
        (RR, "$r[2][1][2]", "7"),
    ] {
        let doc = load(&format!(r#"{setup}<p name="p">{written}</p>"#)).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != cells_core::DiagnosticKind::Error),
            "{written}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(common::text(&doc, "p"), shows, "{written}");
    }
    const TWO: &str = r#"<repeat name="r" for="1 2"><math>1</math><math>2</math></repeat>"#;
    const T: &str = r#"<select name="s"><option><text>a</text></option></select>"#;
    const T2: &str = r#"<select name="s"><option><text>a</text></option><option><text>b</text></option></select>"#;
    const G: &str = r#"<group name="g"><math>(1,2)</math></group>"#;
    const CC: &str = r#"<booleanInput name="b"/><conditionalContent name="c"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent>"#;
    for (setup, written) in [
        (L, "$l[1][3]"),
        (L, "$l[1][1][1]"),
        (T, "$s[1]"),
        (T2, "$s[1]"),
        (TWO, "$r[1][2]"),
        // A `<boolean>` is not made from an entry of a math.
        (G, r#"<boolean extend="$g[1]"/>"#),
        (CC, r#"<boolean extend="$c[1]"/>"#),
    ] {
        let doc = load(&format!(r#"{setup}<p name="p">{written}</p>"#)).unwrap();
        let errors = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .count();
        assert_eq!(errors, 1, "{written}: {:?}", doc.diagnostics());
    }
}

/// As the document runs a scalar has no entries either: its first is the
/// blank, not the scalar (NAMES-1.3, #3816), nor has it a `.x` (LISTS-1.3).
#[test]
fn an_entry_of_a_value_that_is_a_scalar_is_blank() {
    const L: &str = r#"<setup><list name="l">(1,2) 5 (3,4,7)</list></setup>"#;
    const M: &str = r#"<mathInput name="m" prefill="5"/><number name="i">1</number>"#;
    for (setup, written, shows) in [
        (
            L,
            r#"<repeat for="$l" valueName="x"><math>$x[1]</math></repeat>"#,
            "1, ＿, 3",
        ),
        (
            L,
            r#"<repeat for="$l" valueName="x"><number>$x[1]</number></repeat>"#,
            "1, ＿, 3",
        ),
        (M, "$m[1]|$m[$i]|$m.value[1]|$m", "＿|＿|＿|5"),
        // A math of a scalar math holds that scalar.
        (
            r#"<math name="m">5</math><math name="c">$m</math>"#,
            "$c[1]|$c",
            "＿|5",
        ),
        // A list input holding one entry is a list, an extend of one too.
        (
            r#"<mathInput name="m" list prefill="3"/><mathInput name="n" extend="$m"/>"#,
            "$m[1]|$m.value[1]|$m[2]|$n[1]",
            "3|3|＿|3",
        ),
        (
            r#"<mathInput name="m" prefill="(5,6)"/>"#,
            "$m[1]|$m.value[2]|$m.x|$m[2][1]",
            "5|6|5|＿",
        ),
    ] {
        let doc = load(&format!(r#"{setup}<p name="p">{written}</p>"#)).unwrap();
        assert_eq!(common::text(&doc, "p"), shows, "{written}");
        assert_eq!(cells_core::testing::reference::check(&doc), None);
    }
    // Written with a scalar there, it is an error at load (DIAGNOSTICS-2.7).
    const ML: &str = r#"<list name="ml" type="math">(a, b) c</list>"#;
    for (written, shows, count) in [
        ("$ml[1][1]", "a", 0),
        ("$ml[2][1]", "＿", 1),
        ("$ml[1][2][1]", "＿", 1),
    ] {
        let doc = load(&format!(r#"{ML}<p name="p">{written}</p>"#)).unwrap();
        assert_eq!(common::text(&doc, "p"), shows, "{written}");
        let errors = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .count();
        assert_eq!(errors, count, "{written}: {:?}", doc.diagnostics());
    }
}

/// A value typed into a box bound to an entry of a scalar changes nothing.
#[test]
fn a_write_through_an_index_into_a_scalar_is_dropped() {
    let mut doc = load(
        r#"<mathInput name="m" prefill="5"/><mathInput name="b" bindValueTo="$m[1]"/><p name="p">$m</p>"#,
    )
    .unwrap();
    let b = doc.resolve_path("b").unwrap();
    let value = doc.parse_math_for(b, "9").unwrap();
    let cell = doc.cell("b", "expr").unwrap();
    doc.request(&[cells_core::Request { cell, value }]);
    assert_eq!(common::text(&doc, "p"), "5");
}
