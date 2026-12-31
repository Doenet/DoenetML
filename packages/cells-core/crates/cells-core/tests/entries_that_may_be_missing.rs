//! An index past what one of a conditional's cases holds, of a math that
//! is one number, or that a variant draws (DIAGNOSTICS-2.7,
//! DIAGNOSTICS-2.9): where there is nothing to say. What is said is in
//! `principles/diagnostics.md`.

use cells_core::testing::test_utils::load;

fn infos(src: &str) -> usize {
    let doc = load(src).unwrap();
    let missing = ["doenet-i0054", "doenet-i0055", "doenet-w0072"];
    doc.diagnostics()
        .iter()
        .filter(|d| missing.contains(&d.code))
        .count()
}

#[test]
fn an_entry_every_case_has_is_no_info() {
    let cases = |index: usize| {
        format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2 3" valueName="v"><text>a$v</text></repeat></case><else><repeat name="r" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent><p>$cc.r[{index}]</p>"#
        )
    };
    assert_eq!([2, 3].map(|k| infos(&cases(k))), [0, 1]);
}

#[test]
fn a_case_always_shown_is_no_info() {
    for src in [
        r#"<conditionalContent name="cc"><case condition="true"><math>(1,2)</math></case></conditionalContent><p>$cc[1]</p>"#,
        r#"<conditionalContent name="cc"><case condition="true"><section name="S"><math>x</math></section></case></conditionalContent><collect from="$cc.S" componentType="math"/>"#,
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="z">1 2</list></case><else><list name="z">3</list></else></conditionalContent><list extend="$cc.z"/>"#,
    ] {
        assert_eq!(infos(src), 0, "{src}");
    }
}

#[test]
fn an_index_every_variant_draws_in_the_list_is_no_info() {
    let drawn = |to: usize| {
        format!(
            r#"<list name="l">1 2 3</list><selectFromSequence name="s" from="2" to="{to}"/><p>$l[$s]</p>"#
        )
    };
    assert_eq!([3, 4].map(|to| infos(&drawn(to))), [0, 1]);
}
