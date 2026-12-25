//! A `<matrix>` with no row or column is the matrix its content, one math,
//! is read as, as the current core's `<math>` of it is: a matrix itself, a
//! vector its column, a transposed one its row, anything else one entry
//! (once the math itself, a blank for a number's); and it writes back what
//! is typed in a matrix input bound to it.

mod common;

use cells_core::testing::test_utils::load;
use common::{text, type_into};

#[test]
fn it_is_the_matrix_its_content_is_read_as() {
    for (content, shows) in [
        ("x", "[[x]]"),
        ("<math>x</math>", "[[x]]"),
        ("<math>$k</math>", "[[3]]"),
        ("$k", "[[3]]"),
        ("$m", "[[x + 1]]"),
        ("$v", "[[1], [2]]"),
        ("$v^T", "[[1, 2]]"),
        ("(1,2)", "[[1], [2]]"),
        ("($k,2)^T", "[[3, 2]]"),
        ("$M", "[[1, 2]]"),
        ("<math>$M</math>", "[[1, 2]]"),
        ("<math/>", "[[＿]]"),
    ] {
        let doc = load(&format!(
            r#"<number name="k">3</number><math name="m">x+1</math><math name="v">(1,2)</math><matrix name="M"><row>1 2</row></matrix><p name="p"><matrix>{content}</matrix></p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), shows, "{content}");
    }
}

/// Several maths by commas are no one value: refused, not their product.
#[test]
fn its_content_takes_no_commas_outside_brackets() {
    let doc = load("<matrix>1,2</matrix>").unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0098"));
}

/// What is typed for it is written to the math it is made of.
#[test]
fn it_writes_to_the_math_it_is_made_of() {
    for content in ["$m", "<math>$m</math>", "<math>$k</math>"] {
        let mut doc = load(&format!(
            r#"<math name="m">x</math><number name="k">3</number><matrix name="N">{content}</matrix><mathInput name="mi" bindValueTo="$N"/><p name="p">$m $k $N</p>"#
        ))
        .unwrap();
        type_into(&mut doc, "mi", "5");
        let want = if content.contains("$m") {
            "5 3 [[5]]"
        } else {
            "x 5 [[5]]"
        };
        assert_eq!(text(&doc, "p"), want, "{content}");
    }
}
