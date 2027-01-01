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

/// So is one of a tag made from an entry that is a component or a
/// reference written in the list, or from a sort's: it is held as that is,
/// which the change doesn't reach.
#[test]
fn a_change_to_the_flag_of_a_tag_made_from_an_entry_written_as_a_component() {
    for (setup, entry) in [
        (r#"<math>1</math> <math>2</math>"#, "$l[2]"),
        (r#"<math>1</math> $A"#, "$l[2]"),
        (r#"<math>1</math> $A"#, "$s[1]"),
    ] {
        let got = after_set(
            &format!(
                r#"<setup><math name="A">5</math><list type="math" name="l">{setup}</list><sort name="s">$l[1] $l[2]</sort></setup>
<math extend="{entry}" name="r"/> <booleanInput name="i" bindValueTo="$r.fixed"/><p name="q">$r.fixed $A.fixed $i</p>"#
            ),
            "i",
            1.0,
        );
        assert_eq!(
            got,
            ["false false false", "false false false"],
            "{setup} {entry}"
        );
    }
}

/// A tag made from an entry a value's index names (`$l[$i]`) is held as the
/// one it names now is, and one from an entry of a list of components,
/// references and words as what is written there is (INHERITANCE-1.6,
/// #3844).
#[test]
fn a_tag_made_from_an_entry_is_held_as_that_entry() {
    for mut doc in {
        let src = r#"<setup><text name="P" fixed>a</text><list type="text" name="l">$P <text>b</text> c <text fixed>d</text></list>
<list type="math" name="m"><math fixed>1</math><math>2</math></list></setup><mathInput name="i" prefill="1"/>
<text name="e" extend="$l[$i]"/><text name="f" extend="$l[1]"/><text name="g" extend="$l[2]"/><text name="h" extend="$l[3]"/><text name="k" extend="$l[4]"/>
<math name="n" extend="$m[$i]"/><booleanInput name="b" bindValueTo="$n.fixed"/>
<p name="q">$e.fixed $f.fixed $g.fixed $h.fixed $k.fixed $n.fixed</p>"#;
        [load(src).unwrap(), load_unpruned(src).unwrap()]
    } {
        assert_eq!(text(&doc, "q"), "true true false false true true");
        set_unchecked(&mut doc, "b", "value", 0.0);
        assert_eq!(text(&doc, "q"), "true true false false true true");
        set_unchecked(&mut doc, "i", "value", 2.0);
        assert_eq!(text(&doc, "q"), "false true false false true false");
        set_unchecked(&mut doc, "b", "value", 1.0);
        set_unchecked(&mut doc, "i", "value", 4.0);
        assert!(text(&doc, "q").starts_with("true true false false true"));
    }
}
