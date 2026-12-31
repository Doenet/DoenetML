//! A `<list>` written as nothing but a `copy` or a `copyWithState` of a
//! repeat, or of a list made from one, holds a copy of that repeat of its
//! own: a write to it doesn't reach the repeat or the list made from it,
//! nor the other way round (COPIES-1.9, #5896, #3015).

mod common;

use cells_core::testing::test_utils::load;

fn type_math(doc: &mut cells_core::Document, input: &str, value: &str) {
    let i = doc.resolve_path(input).unwrap();
    let h = doc.parse_math(value).unwrap();
    doc.act(i, "updateImmediateValue", &[h]);
    doc.act(i, "updateValue", &[]);
}

#[test]
fn each_copy_shares_nothing_with_the_repeat() {
    for c in [
        r#"<list name="c" copy="$e"/>"#,
        r#"<list name="c" copyWithState="$e"/>"#,
        r#"<list name="c" copy="$r"/>"#,
        r#"<list name="c" copyWithState="$r"/>"#,
    ] {
        let mut doc = load(&format!(
            r#"<setup><repeat name="r" for="1 2" valueName="v"><math>2$v</math></repeat></setup><p name="p1"><list name="e" extend="$r"/></p><p name="p2">{c}</p><mathInput name="ic" bindValueTo="$c[1]"/><mathInput name="ie" bindValueTo="$e[2]"/>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).all(|d| d.code.starts_with("doenet-a")),
            "{c}"
        );
        let shows = |doc: &cells_core::Document| [common::text(doc, "p1"), common::text(doc, "p2")];
        assert_eq!(shows(&doc), ["2 * 1, 2 * 2", "2 * 1, 2 * 2"], "{c}");
        type_math(&mut doc, "ic", "50");
        assert_eq!(shows(&doc), ["2 * 1, 2 * 2", "2 * 25, 2 * 2"], "{c}");
        type_math(&mut doc, "ie", "60");
        assert_eq!(shows(&doc), ["2 * 1, 2 * 30", "2 * 25, 2 * 2"], "{c}");
    }
}
