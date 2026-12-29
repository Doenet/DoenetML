//! A number, a math or a list compared with `true` or `false` is a type
//! mix, a blank with a warning, which equals neither (VALUES-1.4, #3539).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn what_is_no_boolean_equals_neither_word() {
    // What it shows, and whether it warns.
    for (content, shows, warns) in [
        ("1 = true", "false", true),
        ("$n = true", "false", true),
        ("true = $n", "false", true),
        ("$m = true", "false", true),
        ("$mi = true", "false", true),
        ("$m + 0 = true", "false", true),
        ("$l = true", "false", true),
        ("$n != true", "true", true),
        ("$b != 1", "true", true),
        ("$b + 1 != 2", "true", true),
        ("$b = true", "true", false),
        ("($b) = true", "true", false),
        ("(true) = $b", "true", false),
        ("$t = true", "true", false),
        ("$bl[1] = true", "true", false),
        ("true != false", "true", false),
    ] {
        let src = format!(
            r#"<setup><boolean name="b">true</boolean><number name="n">1</number><math name="m">1</math><mathInput name="mi" prefill="1"/><text name="t">true</text><list name="l" type="math">1 2</list><list name="bl" type="boolean">true false</list></setup><p name="p"><boolean>{content}</boolean></p>"#
        );
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "p"), shows, "{content}");
            let said = doc.diagnostics();
            let mixes = said.iter().any(|d| d.code == "doenet-w0203");
            assert_eq!(mixes, warns, "{content}: {said:?}");
        }
    }
}

/// One alone, as an expression with a reference in it (`$n + 0`), is no
/// boolean either (#3553).
#[test]
fn an_expression_of_a_number_is_not_true() {
    for (content, shows, warns) in [
        ("$n + 0", "false", true),
        ("not ($n + 0)", "true", true),
        ("$n^2 and true", "false", true),
        ("$m + 1", "false", true),
        ("$n + 0 = 2", "true", false),
        ("isnumber($n)", "true", false),
        ("1 elementof {1,2}", "true", false),
    ] {
        let src = format!(
            r#"<setup><number name="n">2</number><math name="m">x</math></setup><p name="p"><boolean>{content}</boolean></p>"#
        );
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "p"), shows, "{content}");
            let said = doc.diagnostics();
            let mixes = said.iter().any(|d| d.code == "doenet-w0203");
            assert_eq!(mixes, warns, "{content}: {said:?}");
        }
    }
}
