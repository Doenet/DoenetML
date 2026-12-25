//! An `<m>` or `<me>` written in an operator: content to a `<shuffle>` or
//! a `<sort>`, which moves it whole (LISTS-2.5); its math to an operator
//! of maths, as a reference to it is (VALUES-2.7).

use cells_core::testing::test_utils::load;

/// What `<section name="p">` of `body` shows, with its errors' codes.
fn shown(body: &str) -> (String, Vec<String>) {
    let doc = load(&format!(r#"<section name="p">{body}</section>"#))
        .unwrap_or_else(|e| panic!("{body}: {e:?}"));
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), errors)
}

fn shows(body: &str, want: &[&str]) {
    let (text, errors) = shown(body);
    assert!(errors.is_empty(), "{body}: {errors:?}");
    assert!(want.contains(&text.as_str()), "{body}: {text}");
}

#[test]
fn a_shuffle_moves_notation_whole() {
    shows("<shuffle><m>x</m><m>y</m></shuffle>", &["x, y", "y, x"]);
    shows("<shuffle><me>x</me><me>y</me></shuffle>", &["xy", "yx"]);
    shows(
        r#"<shuffle><repeat for="x y" valueName="v"><m>$v</m></repeat></shuffle>"#,
        &["x, y", "y, x"],
    );
    shows(
        r#"<shuffle name="s"><m>x</m><m>y</m></shuffle>|$s"#,
        &["x, y|x, y", "y, x|y, x"],
    );
    shows(
        r#"<sort sortByProp="text"><m>y</m><m>x</m></sort>"#,
        &["x, y"],
    );
}

#[test]
fn notation_has_no_value_to_sort_by_and_mixes_with_no_value() {
    for body in [
        "<sort><m>y</m><m>x</m></sort>",
        r#"<m name="a">x</m><sort>$a <m>y</m></sort>"#,
        "<sortIndices><m>y</m><m>x</m></sortIndices>",
    ] {
        assert_eq!(shown(body).1, ["cells-unsupported"], "{body}");
    }
    for body in [
        "<shuffle><math>x</math><m>y</m></shuffle>",
        "<shuffle><m>x</m><text>y</text></shuffle>",
        "<shuffle><m>x</m> y</shuffle>",
    ] {
        assert_eq!(shown(body).1, ["doenet-e0076"], "{body}");
    }
}

#[test]
fn an_operator_reads_the_math_of_notation_written_in_it() {
    shows(
        r#"<sum><m>1</m><m>2</m></sum>|<max><m>1</m><m>2</m></max>|<indexOf target="x"><m>y</m><m>x</m></indexOf>"#,
        &["3|2|2"],
    );
}
