//! An empty list adds no items, but has a type (LISTS-1.8): the one written
//! on it, else that of the list it is written in, else maths; and it takes
//! part in the one type of what an operator compares (LISTS-2.5, #4396,
//! #4332, #4536).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

/// The text of `z` and the codes, loaded pruned and unpruned.
fn shown(src: &str) -> (String, Vec<String>) {
    let src = format!(r#"<text name="a">x</text><p name="z">{src}</p>"#);
    let doc = load(&src).unwrap();
    assert_eq!(text(&doc, "z"), text(&load_unpruned(&src).unwrap(), "z"));
    let codes = doc.diagnostics().iter().map(|d| d.code.to_string());
    (text(&doc, "z"), codes.collect())
}

#[test]
fn an_empty_list_takes_the_type_of_the_list_it_is_in() {
    for (src, expected) in [
        (
            r#"<list>$k <text>c</text></list>|<list>$a <list><list name="k"/></list></list>"#,
            "c|x",
        ),
        (
            r#"<list type="boolean">true <list><list name="k"/></list></list>|<list>$k <boolean>false</boolean></list>"#,
            "true|false",
        ),
        (
            r#"<list type="point">(1,2) <list><list name="k"> </list></list></list>|<list>$k <point>(3,4)</point></list>"#,
            "(1, 2)|(3, 4)",
        ),
        (
            r#"<list><atom symbol="N"/><list name="k"/></list>|<list>$k <atom symbol="H"/></list>"#,
            r"\text{N}|\text{H}",
        ),
    ] {
        assert_eq!(shown(src), (expected.to_string(), vec![]), "{src}");
    }
    for src in [
        r#"<list><atom symbol="N"/><list name="k"/></list><list>$k <math>1</math></list>"#,
        r#"$a<list name="k"/><list>$k $a</list>"#,
        r#"<list>$a <list type="math"/></list>"#,
        r#"<list>$a <group><list/></group></list>"#,
    ] {
        assert_eq!(shown(src).1, ["doenet-e0076"], "{src}");
    }
}

#[test]
fn an_empty_list_takes_part_in_the_type_an_operator_compares() {
    for src in [
        r#"<tally><list type="text"/><number>3</number></tally>"#,
        r#"<tally><list type="text"/><list type="number"/></tally>"#,
        r#"<sort>$a <list/></sort>"#,
        r#"<shuffle>$a <list/></shuffle>"#,
        r#"<shuffle><atom symbol="C"/><list/></shuffle>"#,
        r#"<sortIndices><list type="text"/><number>2</number></sortIndices>"#,
        r#"<indexOf target="2"><list type="text"/><number>2</number></indexOf>"#,
        r#"<indexOf target="2 3"><list type="text"/><number>2</number></indexOf>"#,
        r#"<argMin><list type="text"/><number>2</number></argMin>"#,
    ] {
        assert_eq!(shown(src).1, ["doenet-e0076"], "{src}");
    }
    for (src, expected) in [
        (r#"<sort><list type="text"/>b a</sort>"#, "a, b"),
        (r#"<sort><list type="number"/>3 1</sort>"#, "1, 3"),
        (
            r#"<sort type="text"><list type="number"/>b a</sort>"#,
            "a, b",
        ),
        (r#"<tally type="number"><list type="text"/>3</tally>"#, "1"),
        (
            r#"<indexOf target="b"><list type="text"/>a b</indexOf>"#,
            "2",
        ),
        (r#"<sum><list type="text"/>3</sum>"#, "3"),
    ] {
        assert_eq!(shown(src), (expected.to_string(), vec![]), "{src}");
    }
}

/// A copy of a list that writes no `type` has its source's, and reads the
/// entries written in it with that type, as an extend does (COPIES-1.9,
/// #4964).
#[test]
fn a_copy_of_a_list_takes_the_type_written_on_its_source() {
    for kind in ["copy", "copyWithState", "extend"] {
        let (shows, codes) = shown(&format!(
            r#"<setup><list name="m" type="math">1</list><list name="n" type="number">1</list><list name="t" type="text">a</list></setup><list {kind}="$m"><point>(3,4)</point></list>|<list {kind}="$n"><math>3/4</math></list>|<list {kind}="$t"><number>3</number></list>"#
        ));
        assert_eq!(shows, "1, (3, 4)|1, 0.75|a, 3", "{kind}");
        assert!(codes.is_empty(), "{kind}: {codes:?}");
    }
}
