//! A list whose content, or whose `extend` or `copy`, is one reference to a
//! collection: its items are the list's (LISTS-2.5, REFERENCES-2.2, #3015).

use cells_core::testing::test_utils::load;

/// What `p` shows, and the codes of the document's diagnostics, in order.
fn shown(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let text = doc.rendered_text(doc.resolve_path("p").unwrap());
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    (text, codes)
}

#[test]
fn a_list_extends_or_copies_a_collect() {
    for (items, ty, want) in [
        ("<text>x</text><text>y</text>", "text", "x, y"),
        ("<math>x</math><math>y</math>", "math", "x, y"),
        ("<number>1</number><number>2</number>", "number", "1, 2"),
    ] {
        let source = format!(
            r#"<section name="z">{items}</section><collect name="r" from="$z" componentType="{ty}"/>"#
        );
        for list in [
            r#"<list extend="$r"/>"#.to_string(),
            r#"<list copy="$r"/>"#.to_string(),
            // (A `type` on the extend is an error, LISTS-2.8.)
            format!(r#"<list type="{ty}" copy="$r"/>"#),
        ] {
            let (text, codes) = shown(&format!(r#"{source}<p name="p">{list}</p>"#));
            assert_eq!(text, want, "{list}");
            assert!(codes.is_empty(), "{list}: {codes:?}");
        }
    }
}

#[test]
fn each_pick_of_a_select_of_several_is_an_item_of_a_list() {
    for (option, one) in [
        ("<math>x</math>", "x"),
        ("<number>1</number>", "1"),
        ("<text>a</text>", "a"),
    ] {
        let select = format!(
            r#"<select name="s" numToSelect="2"><option>{option}</option><option>{option}</option></select>"#
        );
        for list in [
            r#"<list name="l">$s</list>"#,
            r#"<list name="l" extend="$s"/>"#,
            r#"<list name="l" copy="$s"/>"#,
        ] {
            let (text, codes) = shown(&format!(
                r#"{select}<p name="p">{list}|$l[2]|$l.numItems</p>"#
            ));
            assert_eq!(text, format!("{one}, {one}|{one}|2"), "{list}");
            assert!(codes.is_empty(), "{list}: {codes:?}");
        }
    }
}

#[test]
fn picks_are_items_beside_others_a_tuple_in_brackets_and_a_blank_beside_text() {
    let select = r#"<select name="s" numToSelect="2"><option><math>x</math></option><option><math>x</math></option></select>"#;
    for (list, want, warns) in [
        ("<list>$s, 3</list>", "x, x, 3", false),
        (r#"<list type="math">y $s</list>"#, "y, x, x", false),
        (r#"<list type="math">($s) y</list>"#, "(x, x), y", false),
        (r#"<list type="math">2$s y</list>"#, "2 ＿, y", true),
    ] {
        let (text, codes) = shown(&format!(r#"{select}<p name="p">{list}</p>"#));
        assert_eq!(text, want, "{list}");
        assert_eq!(codes == ["doenet-w0203"], warns, "{list}: {codes:?}");
        assert!(warns || codes.is_empty(), "{list}: {codes:?}");
    }
}

/// Refused, not shown with something left out: options holding text beside
/// their component, which have no one type either (LISTS-1.8), and a group
/// holding a collection (LISTS-2.11).
#[test]
fn what_a_list_can_t_hold_as_items_is_an_error() {
    for (source, list, want) in [
        (
            r#"<select name="s" numToSelect="2"><option><math>x</math> t</option><option><math>x</math> t</option></select>"#,
            "<list>$s</list>",
            &["doenet-w0213", "cells-banned"][..],
        ),
        (
            r#"<group name="s"><repeat for="1 2" valueName="v"><math>x$v</math></repeat></group>"#,
            r#"<list extend="$s"/>"#,
            &["cells-list-of-lists"][..],
        ),
        (
            r#"<section name="z"><math>x</math></section><group name="s"><collect from="$z" componentType="math"/></group>"#,
            r#"<list extend="$s"/>"#,
            &["cells-list-of-lists"][..],
        ),
    ] {
        let (_, codes) = shown(&format!(r#"{source}<p name="p">{list}</p>"#));
        assert_eq!(codes, want, "{source}");
    }
}

/// Picks that each hold a list would make a list of lists: one error at
/// the reference, and one blank (LISTS-2.11). One pick, named by its
/// index, gives its items.
#[test]
fn picks_that_hold_lists_are_an_error() {
    let select = r#"<select name="s" numToSelect="2"><option><list>1 2</list></option><option><list>1 2</list></option></select>"#;
    for (list, want, codes) in [
        ("<list>$s</list>", "＿", &["cells-list-of-lists"][..]),
        (r#"<list extend="$s"/>"#, "＿", &["cells-list-of-lists"][..]),
        ("<list>$s[1]</list>", "1, 2", &[][..]),
    ] {
        let (text, found) = shown(&format!(r#"{select}<p name="p">{list}</p>"#));
        assert_eq!(text, want, "{list}");
        assert_eq!(found, codes, "{list}");
    }
}

/// A select of one stands for its pick, a list, whose items are the list's.
#[test]
fn a_list_of_a_one_pick_select_of_a_list_has_its_items() {
    for select in [
        r#"<select name="s"><option><list>1 2</list></option></select>"#,
        r#"<select name="s" numToSelect="1"><option><list>1 2</list></option></select>"#,
        r#"<select name="s0"><option><list>1 2</list></option></select><select name="s" extend="$s0"/>"#,
    ] {
        for list in ["<list>$s</list>", r#"<list extend="$s"/>"#] {
            let (text, codes) = shown(&format!(r#"{select}<p name="p">{list}</p>"#));
            assert_eq!(text, "1, 2", "{list} of {select}");
            assert!(codes.is_empty(), "{list} of {select}: {codes:?}");
        }
    }
}

/// A component inside one pick, extended as a math, is that component.
#[test]
fn a_name_in_a_pick_of_several_is_extended() {
    let (text, codes) = shown(
        r#"<select name="s" numToSelect="2"><option><p><math name="x">u</math></p></option><option><p><math name="x">u</math></p></option></select><p name="p"><math extend="$s[1].x"/></p>"#,
    );
    assert_eq!((text.as_str(), codes.len()), ("u", 0));
}

/// A `<list>` written as the `extend` or `copy` of one thing that is no list
/// is the list of it alone; a text beside an atom is a mix of types, not
/// left out (LISTS-1.8, LISTS-2.5, #4579).
#[test]
fn a_list_made_from_one_thing_is_the_list_of_it() {
    let shows = |src: &str| {
        let doc = cells_core::testing::test_utils::load(src).unwrap();
        let codes: Vec<String> = doc
            .diagnostics()
            .iter()
            .map(|d| d.code.to_string())
            .collect();
        (doc.rendered_text(doc.resolve_path("p").unwrap()), codes)
    };
    for (source, x, shown) in [
        (r#"<atom name="a" atomicNumber="1"/>"#, "$a", r"\text{H}"),
        (
            r#"<repeatForSequence name="r" length="2" valueName="v"><repeatForSequence name="inner" length="1"><atom name="a" atomicNumber="$v"/></repeatForSequence></repeatForSequence>"#,
            "$r[1].inner[1].a",
            r"\text{H}",
        ),
        (r#"<math name="m">x</math>"#, "$m", "x"),
        (r#"<text name="s">hi</text>"#, "$s", "hi"),
        (r#"<point name="P">(1,2)</point>"#, "$P", "(1, 2)"),
        (
            r#"<repeatForSequence name="r" length="2" valueName="v"><math>$v</math></repeatForSequence>"#,
            "$r[1]",
            "1",
        ),
        (
            r#"<repeatForSequence name="r" length="2" valueName="v"><atom atomicNumber="$v"/></repeatForSequence>"#,
            "$r[1]",
            r"\text{H}",
        ),
    ] {
        for way in ["extend", "copy"] {
            let src =
                format!(r#"{source}<p name="p"><list name="w" {way}="{x}"/>|$w.numItems</p>"#);
            assert_eq!(shows(&src), (format!("{shown}|1"), vec![]), "{src}");
        }
    }
    for list in [
        r#"<list>3 $a</list>"#,
        r#"<list>$a 3</list>"#,
        r#"<list>3 <atom symbol="C"/></list>"#,
        r#"<list name="l">3 $l[1] $a</list>"#,
    ] {
        let src = format!(r#"<atom name="a" atomicNumber="1"/><p name="p">{list}</p>"#);
        assert_eq!(shows(&src).1, ["doenet-e0076"], "{list}");
    }
    let src = r#"<atom name="a" atomicNumber="1"/><p><list name="l">$a, <atom symbol="C"/></list></p><p name="p">$l.numItems</p>"#;
    assert_eq!(shows(src), ("2".into(), vec![]));
}
