//! `shuffleOrder` on an extend of a choice input is an error at load,
//! whatever it extends: a select's pick, and in a case not shown too
//! (REFERENCES-1.9, doenet-e0059, #5086).

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> Vec<String> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn shuffle_order_on_an_extend_is_an_error() {
    assert_eq!(
        codes(
            r#"<booleanInput name="b"/><p><select name="sp" numToSelect="2"><option><choiceInput><choice>a</choice><choice>b</choice></choiceInput></option><option><choiceInput><choice>c</choice><choice>d</choice></choiceInput></option></select></p><conditionalContent><case condition="$b"><p name="p">[<choiceInput extend="$sp[1]" shuffleOrder/>]</p></case></conditionalContent>"#
        ),
        ["doenet-e0059"]
    );
    assert_eq!(
        codes(
            r#"<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><booleanInput name="b"/><conditionalContent><case condition="$b"><p>[<choiceInput extend="$ci" shuffleOrder/>]</p></case></conditionalContent>"#
        ),
        ["doenet-e0059"]
    );
}
