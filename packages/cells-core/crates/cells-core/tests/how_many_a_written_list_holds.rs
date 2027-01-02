//! How many entries a list has, where its source says, is the count the
//! list itself has (LISTS-1.6): a diagnostic that reads it agrees.

use cells_core::testing::test_utils::load;

/// Whether a math input compared with `list` is said never to be equal.
fn never_equal(list: &str) -> bool {
    let doc = load(&format!(
        r#"<mathInput name="i"/><answer><award><when>$i = {list}</when></award></answer>"#
    ))
    .unwrap();
    (doc.diagnostics().iter()).any(|d| d.code == "cells-list-never-equal")
}

#[test]
fn a_list_of_one_entry_may_equal_one_value() {
    for list in [
        "<list>(1,2)</list>",
        "<list>(1,$i)</list>",
        "<list>2$i</list>",
        r#"<list maxNumber="1">1 2 3</list>"#,
        r#"<list><sequence length="2" exclude="1"/></list>"#,
    ] {
        assert!(!never_equal(list), "{list}");
    }
}

#[test]
fn one_of_several_never_does() {
    for list in [
        "<list>1 2</list>",
        "<list>$i $i</list>",
        r#"<list><sequence from="1" to="4"/></list>"#,
        "<list>1 <number>2</number></list>",
    ] {
        assert!(never_equal(list), "{list}");
    }
}

#[test]
fn an_index_past_its_max_number_is_told() {
    let doc = load(
        r#"<mathInput name="i"/><conditionalContent name="c"><case condition="$i=1"><list name="r" maxNumber="1">1 2 3</list></case><else><list name="r">1 2 3</list></else></conditionalContent><p>$c.r[2]</p>"#,
    )
    .unwrap();
    assert!((doc.diagnostics().iter()).any(|d| d.code == "doenet-i0054"));
}
