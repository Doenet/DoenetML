//! The `fixed` and `fixLocation` of a tag made from a list's entry, or of
//! the entry itself, read the entry's source, and a change to them is
//! refused, as one to a tag made from a property is (ATTRIBUTES-2.4,
//! INHERITANCE-2.3, LISTS-1.4, #4998).

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::*;

/// `q`'s text after the load and after `i`'s value is set to `to`, pruned
/// and unpruned alike.
fn after_set(doenetml: &str, i: &str, to: f64) -> [String; 2] {
    let mut out = Vec::new();
    for mut doc in [load(doenetml).unwrap(), load_unpruned(doenetml).unwrap()] {
        // No binding here is a formula with no way back (INTERACTION-2.2).
        let told: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| !d.code.starts_with("doenet-a"))
            .collect();
        assert!(told.is_empty(), "{told:?}");
        let before = text(&doc, "q");
        set_unchecked(&mut doc, i, "value", to);
        out.push([before, text(&doc, "q")]);
    }
    assert_eq!(out[0], out[1], "pruned and unpruned: {doenetml}");
    out.remove(0)
}

#[test]
fn a_change_to_the_flag_of_a_tag_made_from_a_lists_entry_is_refused() {
    for (list, tag) in [
        (r#"<list type="math" name="l">1 2</list>"#, "math"),
        (r#"<list type="point" name="l">(1,2) (3,4)</list>"#, "point"),
        (r#"<list type="math" name="l">1 2</list>"#, "number"),
    ] {
        for flag in ["fixed", "fixLocation"] {
            let got = after_set(
                &format!(
                    r#"{list} <{tag} extend="$l[1]" name="r"/> <booleanInput name="i" bindValueTo="$r.{flag}"/>
<p name="q">$l.{flag} $r.{flag} $i</p>"#
                ),
                "i",
                1.0,
            );
            assert_eq!(
                got,
                ["false false false", "false false false"],
                "{tag} {flag}"
            );
        }
    }
}

#[test]
fn a_change_to_an_entrys_own_flag_is_refused() {
    let doenetml = r#"<booleanInput name="f"/> <setup><list type="math" name="l"><math fixed="$f">1</math><math>2</math></list></setup>
<booleanInput name="i1">$l[1].fixed</booleanInput> <booleanInput name="i2">$l[2].fixed</booleanInput> <booleanInput name="b1" bindValueTo="$l[1].fixed"/> <booleanInput name="l1">$l[1].fixLocation</booleanInput>
<p name="q">$l[1].fixed $l[2].fixed $l[1].fixLocation $f|$i1 $i2 $b1 $l1</p>"#;
    for mut doc in [load(doenetml).unwrap(), load_unpruned(doenetml).unwrap()] {
        let told: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| !d.code.starts_with("doenet-a"))
            .collect();
        assert!(told.is_empty(), "{told:?}");
        set(&mut doc, "f", "value", 1.0);
        assert_eq!(
            text(&doc, "q"),
            "true false false true|true false true false"
        );
        for (i, to) in [("i1", 0.0), ("b1", 0.0), ("i2", 1.0), ("l1", 1.0)] {
            set_unchecked(&mut doc, i, "value", to);
            assert_eq!(
                text(&doc, "q"),
                "true false false true|true false true false",
                "{i}"
            );
        }
    }
}
