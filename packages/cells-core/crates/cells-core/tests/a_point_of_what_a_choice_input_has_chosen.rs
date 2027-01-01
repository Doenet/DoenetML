//! A point made from what a choice input has chosen has an info, as it is
//! missing while nothing, or no pair, is chosen; none where a pair is always
//! chosen (TYPES-2.1, DIAGNOSTICS-2.9).

use cells_core::testing::test_utils::load;

fn infos(input: &str) -> usize {
    let doc = load(&format!(
        r#"<setup><choice name="c">dog</choice></setup>{input}<p><point extend="$a.selectedValue"/></p>"#
    ))
    .unwrap();
    (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-i0053")
        .count()
}

#[test]
fn an_info_only_where_a_reader_can_choose_no_pair() {
    const PAIR: &str = "<choice><math>(1,2)</math></choice>";
    const NEXT: &str = "<choice preSelect><math>((3+1)/2, 4)</math></choice>";
    const NONE: &str = "<choice><math>(x+1)(x-1)</math></choice>";
    for (attrs, choices, n) in [
        (r#"preselectChoice="1""#, format!("{PAIR}$c"), 0),
        ("", format!("{PAIR}{NEXT}"), 0),
        // Nothing chosen at first.
        ("", PAIR.to_string(), 1),
        (r#"preselectChoice="3""#, PAIR.to_string(), 1),
        // One that is no pair, or any number of them chosen.
        (r#"preselectChoice="1""#, format!("{PAIR}{NONE}"), 1),
        (r#"preselectChoice="1" selectMultiple"#, PAIR.to_string(), 1),
    ] {
        let input =
            format!(r#"<choiceInput name="a" {attrs}><label>a</label>{choices}</choiceInput>"#);
        assert_eq!(infos(&input), n, "{input}");
    }
}
