//! A property after an index of a list (`$l[2].matrixSize`): the entry is a
//! component of its type, and has what one has (LISTS-1.4, #4378).

mod common;

use cells_core::testing::test_utils::load;

const LISTS: &str = r#"<setup><list name="l" type="math">1 (2,3)</list><list name="t" type="text">ab b</list><sequence name="s" type="letters" length="3"/></setup>"#;

fn shown(p: &str) -> (String, Vec<&'static str>) {
    let doc = load(&format!(r#"{LISTS}<p name="p">{p}</p>"#)).unwrap();
    let codes = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    (common::text(&doc, "p"), codes)
}

#[test]
fn an_entry_has_the_properties_of_what_it_holds() {
    let (text, codes) = shown(
        "$l[2].matrixSize; $l[2].matrix[2][1]; $l[1].isNumeric; $t[1].numCharacters; $s[2].math",
    );
    assert_eq!(text, "2, 1; 3; true; 2; b");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn it_is_read_where_an_expression_a_condition_or_a_repeat_writes_it() {
    let (text, codes) = shown(
        r#"<math>$l[2].numRows+x</math>; <conditionalContent><case condition="$l[2].numRows=2">yes</case><else>no</else></conditionalContent>; <repeat for="1 2" valueName="v">$l[$v].numRows</repeat>"#,
    );
    assert_eq!(text, "2 + x; yes; 1, 2");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn past_the_end_it_is_nothing_and_an_error() {
    let (text, codes) = shown("$l[5].numRows");
    assert_eq!(text, "\u{ff3f}");
    assert_eq!(codes, ["cells-no-entry"]);
}

#[test]
fn while_an_index_names_no_entry_it_is_nothing() {
    let mut doc = load(&format!(
        r#"{LISTS}<mathInput name="i" prefill="5"/><p name="p">$l[$i].matrixSize $l[$i].isNumber</p>"#
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "\u{ff3f} \u{ff3f}");
    common::type_into(&mut doc, "i", "2");
    assert_eq!(common::text(&doc, "p"), "2, 1 false");
}
