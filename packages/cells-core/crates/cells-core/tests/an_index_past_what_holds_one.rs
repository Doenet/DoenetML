//! An index after a module that holds one component reads into it
//! (LISTS-2.4, #5286), and one after a choice, a branch of which holds
//! nothing, reads into the others' and names nothing while that one is
//! shown (CHOICES-1.5, VALUES-1.7, #5514).

mod common;
use cells_core::testing::test_utils::{load, load_with_seed};
use common::*;

fn codes(doc: &cells_core::Document) -> Vec<String> {
    (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn a_module_of_one_is_indexed_as_its_component() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><module name="Q"><point>(3,4)</point></module>
        <module name="L"><moduleAttributes><math name="x">9</math></moduleAttributes><list>5 6 7</list></module>
        <p name="p">$Q[2]|$L[3]|$L[$n]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "4|7|6");
    type_into(&mut doc, "n", "1");
    assert_eq!(text(&doc, "p"), "4|7|5");
    // One holding two takes no index.
    let doc = load(r#"<module name="T"><list>5 6</list><text>a</text></module><p>$T[1]</p>"#);
    assert_eq!(codes(&doc.unwrap()), ["cells-not-indexable"]);
}

#[test]
fn a_case_that_holds_nothing_leaves_the_index_a_blank() {
    let mut doc = load(
        r#"<booleanInput name="b"/><mathInput name="n" prefill="2"/>
        <conditionalContent name="cc"><case condition="$b"><list>4 5 6</list></case><else><group/></else></conditionalContent>
        <group name="g">$cc</group><p name="p">[$cc[3]] [$cc[$n]] [$g[1]]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "[＿] [＿] [＿]");
    assert_eq!(codes(&doc), ["doenet-i0054"; 3]);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "[6] [5] [4]");
    type_into(&mut doc, "n", "1");
    assert_eq!(text(&doc, "p"), "[6] [4] [4]");
}

/// The info is the same whatever is picked (DIAGNOSTICS-1.1).
#[test]
fn an_option_that_holds_nothing_has_the_info_in_every_variant() {
    for options in [
        "<option><group/></option><option><math>(1,2)</math></option>",
        "<option><select><option/><option><math>(1,2)</math></option></select></option><option><math>(1,2)</math></option>",
    ] {
        let mut shown: Vec<String> = Vec::new();
        for seed in 0..12 {
            let src = format!(r#"<select name="s">{options}</select><p name="p">[$s[1]]</p>"#);
            let doc = load_with_seed(&src, seed).unwrap();
            assert_eq!(codes(&doc), ["doenet-i0054"], "{options}");
            shown.push(text(&doc, "p"));
        }
        shown.sort();
        shown.dedup();
        assert_eq!(shown, ["[1]", "[＿]"], "{options}");
    }
}

/// Cases of unlike types, or one that holds several, are still an error.
#[test]
fn a_case_that_holds_nothing_excuses_no_other() {
    for case in [
        r#"<case condition="$b"><math>(1,2)</math></case><case condition="$b"><text>x</text></case>"#,
        r#"<case condition="$b"><math>(1,2)</math><math>1</math></case>"#,
    ] {
        let src = format!(
            r#"<booleanInput name="b"/><conditionalContent name="cc">{case}<else><group/></else></conditionalContent><p>[$cc[1]]</p>"#
        );
        assert_eq!(codes(&load(&src).unwrap()), ["doenet-e0095"], "{case}");
    }
}
