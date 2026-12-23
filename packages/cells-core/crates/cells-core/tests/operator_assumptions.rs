//! `assumptions` on the operators over math that simplify (#2866): a full
//! simplify of the value assumes them, as the current core's operators
//! normalize their value (`normalizeMathExpression`); a lesser one
//! ignores them; over numbers the value is the number; the prop reads
//! back what is written, else the blank.

use cells_core::testing::test_utils::load;

fn shown(src: &str, names: &[&str]) -> (Vec<String>, Vec<String>) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    let texts = names
        .iter()
        .map(|n| doc.rendered_text(doc.resolve_path(n).expect("the element")))
        .collect();
    (texts, codes)
}

#[test]
fn a_full_simplify_of_an_operator_assumes_what_it_is_given() {
    let (texts, codes) = shown(
        r#"<sum name="s" simplify assumptions="x>0">sqrt(x^2) 1</sum>
        <sum name="s2" simplify>sqrt(x^2) 1</sum>
        <sum name="s3" assumptions="x>0">sqrt(x^2) 1</sum>
        <sum name="n" simplify assumptions="x>0">1 2</sum>
        <mean name="me" simplify assumptions="x>0">sqrt(x^2) x</mean>
        <variance name="va" simplify assumptions="x>0">sqrt(x^2) x</variance>
        <abs name="ab" simplify assumptions="x<0">x</abs>
        <round name="r" simplify assumptions="x>0">sqrt(x^2)</round>
        <setSmallToZero name="z" simplify assumptions="x>0">sqrt(x^2)</setSmallToZero>"#,
        &["s", "s2", "s3", "n", "me", "va", "ab", "r", "z"],
    );
    assert_eq!(
        texts,
        [
            "x + 1",
            "1 + sqrt(x²)",
            "sqrt(x²) + 1",
            "3",
            "x",
            "0",
            "-x",
            "x",
            "x"
        ]
    );
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn an_operators_assumptions_read_back_as_written_else_blank() {
    let (texts, codes) = shown(
        r#"<sum name="s" assumptions="x>0">1 2</sum><sum name="s2">1 2</sum>
        <count name="c" assumptions="x>0">1 2</count>
        <p name="a">$s.assumptions</p><p name="b">$s2.assumptions</p>
        <p name="c2">$c.assumptions</p>"#,
        &["a", "b", "c2"],
    );
    assert_eq!(texts, ["x > 0", "＿", "x > 0"]);
    assert!(codes.is_empty(), "{codes:?}");
}
