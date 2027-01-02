//! An input made of one that is bound, or that another component holds, is
//! the same input again (REFERENCES-1.3, COPIES-1.1, COPIES-1.3): a matrix
//! input of a bound one, one in a section copied with its state, and a
//! fraction input of one in a repeat or a section.

mod common;

use cells_core::testing::test_utils::load;

fn shown(source: &str) -> (String, Vec<String>) {
    let doc = load(source).unwrap();
    let errors = (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|code| code.starts_with("cells-") || code.starts_with("doenet-e"))
        .collect();
    (common::text(&doc, "p"), errors)
}

#[test]
fn a_matrix_input_of_a_bound_one() {
    for made in ["extend", "copy", "copyWithState"] {
        let (text, errors) = shown(&format!(
            r#"<math name="c">(1,2)</math><matrixInput name="a" bindValueTo="$c"/>
               <matrixInput name="b" {made}="$a"/><matrixInput name="d" {made}="$b"/>
               <p name="p">$b.numRows $d.numRows</p>"#
        ));
        assert_eq!(text, "2 2", "{made}");
        assert_eq!(errors, Vec::<String>::new(), "{made}");
    }
}

#[test]
fn a_matrix_input_in_a_section_copied_with_its_state() {
    let (text, errors) = shown(
        r#"<section name="s"><matrixInput name="a" numRows="2" prefill="(1,2)"/></section>
           <section name="s2" copyWithState="$s"/><p name="p">$s2.a.numRows|$s2.a</p>"#,
    );
    assert_eq!(text, "2|[[1], [2]]");
    assert_eq!(errors, Vec::<String>::new());
}

#[test]
fn a_fraction_input_of_one_in_a_repeat_or_a_section() {
    for (held, named) in [
        (
            r#"<repeat name="r" for="1 2" valueName="v"><fractionInput name="f" prefillNumerator="$v" prefillDenominator="3"/></repeat>"#,
            "$r[2].f",
        ),
        (
            r#"<section name="s"><fractionInput name="f" prefillNumerator="2" prefillDenominator="3"/></section>"#,
            "$s.f",
        ),
    ] {
        let (text, errors) = shown(&format!(
            r#"{held}<fractionInput name="g" extend="{named}"/><p name="p">$g</p>"#
        ));
        assert_eq!(text, "2/3", "{named}");
        assert_eq!(errors, Vec::<String>::new(), "{named}");
    }
}
