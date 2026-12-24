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
