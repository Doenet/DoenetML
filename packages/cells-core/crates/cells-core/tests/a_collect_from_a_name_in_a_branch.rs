//! A `<collect>` whose `from` names a container in the cases of a
//! conditional or the options of a select gathers from the one shown or
//! picked, and says so where not every one holds it (DIAGNOSTICS-2.7,
//! collect.gathers-nothing, #5295).

mod common;
use cells_core::testing::test_utils::{load, load_with_seed};
use common::*;

/// What is said of the collect gathering nothing.
fn said(doc: &cells_core::Document) -> Vec<String> {
    let d = doc.diagnostics();
    assert!(
        d.iter().all(|d| format!("{:?}", d.kind) != "Error"),
        "{d:?}"
    );
    (d.iter())
        .filter(|d| d.code == "cells-collect-gathers-nothing")
        .map(|d| format!("{:?}", d.kind))
        .collect()
}

#[test]
fn it_gathers_from_the_case_shown() {
    for tag in ["group", "section"] {
        let src = format!(
            r#"<booleanInput name="b"/><section name="T"><conditionalContent name="cc"><case condition="$b"><{tag} name="S"><math>x</math><math>y</math></{tag}></case><else><{tag} name="S"><math>3</math></{tag}></else></conditionalContent>
            <p name="p">[<collect name="c" componentType="math" from="$cc.S"/>] $c.numItems $c[2] [<collect extend="$c"/>]</p></section>
            <section name="U" copy="$T"/><p name="q">[<collect componentType="math" from="$T.cc.S" maxNumber="1"/>]</p>"#
        );
        let mut doc = load(&src).unwrap();
        assert!(said(&doc).is_empty());
        assert_eq!(text(&doc, "p"), "[3] 1 ＿ [3]", "{tag}");
        assert_eq!(text(&doc, "U.p"), "[3] 1 ＿ [3]", "{tag}");
        assert_eq!(text(&doc, "q"), "[3]", "{tag}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "[x, y] 2 y [x, y]", "{tag}");
        assert_eq!(text(&doc, "U.p"), "[x, y] 2 y [x, y]", "{tag}");
        assert_eq!(text(&doc, "q"), "[x]", "{tag}");
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(text(&doc, "p"), "[3] 1 ＿ [3]", "{tag}");
    }
}

#[test]
fn a_name_not_every_case_holds_is_an_info_at_the_collect() {
    let src = r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="S"><math>x</math></group></case><else><math>3</math></else></conditionalContent>
        <p name="p">[<collect componentType="math" from="$cc.S"/>]</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(said(&doc), ["Info"]);
    assert_eq!(text(&doc, "p"), "[]");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "[x]");
}

/// The info is the same whatever is picked (DIAGNOSTICS-1.1).
#[test]
fn a_name_not_every_option_holds_is_an_info_in_every_variant() {
    let src = r#"<select name="s"><option><group name="S"><math>1</math><math>2</math></group></option><option><math>3</math></option></select>
        <p name="p">[<collect componentType="math" from="$s.S"/>]</p>"#;
    let mut shown: Vec<String> = Vec::new();
    for seed in 0..12 {
        let doc = load_with_seed(src, seed).unwrap();
        assert_eq!(said(&doc), ["Info"]);
        shown.push(text(&doc, "p"));
    }
    shown.sort();
    shown.dedup();
    assert_eq!(shown, ["[1, 2]", "[]"]);
}

#[test]
fn each_pick_of_several_is_gathered_from() {
    let src = r#"<select name="s" numToSelect="2"><option><group name="S"><math>x</math></group></option><option><group name="S"><math>y</math><math>z</math></group></option></select>
        <p name="p"><collect componentType="math" from="$s[1].S"/>|<collect componentType="math" from="$s[2].S"/></p>"#;
    let doc = load(src).unwrap();
    assert!(said(&doc).is_empty());
    let shown = text(&doc, "p");
    assert!(["x|y, z", "y, z|x"].contains(&&shown[..]), "{shown}");
}

#[test]
fn a_name_only_a_case_never_shown_holds_is_a_warning() {
    let of = |condition: &str, rest: &str| {
        let src = format!(
            r#"<conditionalContent name="cc"><case condition="{condition}"><section name="S"><math>x</math></section></case>{rest}</conditionalContent>
            <p name="p">[<collect componentType="math" from="$cc.S"/>]</p>"#
        );
        load(&src).unwrap()
    };
    let never = of("false", "");
    assert_eq!(said(&never), ["Warning"]);
    assert_eq!(text(&never, "p"), "[]");
    assert_eq!(
        said(&of("false", "<else><math>3</math></else>")),
        ["Warning"]
    );
    let always = of("true", "");
    assert!(said(&always).is_empty());
    assert_eq!(text(&always, "p"), "[x]");
}
