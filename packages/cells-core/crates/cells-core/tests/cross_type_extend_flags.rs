//! A tag of another type made from a component (`<number extend="$m"/>`)
//! names that component: a change to its `fixed` or `fixLocation` goes to
//! the source, as one through an extend of the same type does; one made
//! from a property it names (`extend="$m.value"`), or from an input's
//! value, is refused (ATTRIBUTES-2.4, #4997).

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::*;

/// `q`'s text after `i`'s value is set to true, pruned and unpruned alike.
fn after_check(doenetml: &str) -> String {
    let mut out = Vec::new();
    for mut doc in [load(doenetml).unwrap(), load_unpruned(doenetml).unwrap()] {
        assert_eq!(text(&doc, "q"), "false false false", "{doenetml}");
        set_unchecked(&mut doc, "i", "value", 1.0);
        out.push(text(&doc, "q"));
    }
    assert_eq!(out[0], out[1], "pruned and unpruned: {doenetml}");
    out.remove(0)
}

#[test]
fn a_change_through_an_extend_of_another_type_goes_to_its_source() {
    for (source, tag, flag) in [
        (r#"<math name="s">1</math>"#, "number", "fixed"),
        (r#"<math name="s">1</math>"#, "number", "fixLocation"),
        (r#"<point name="s">(1,2)</point>"#, "vector", "fixLocation"),
        (r#"<math name="s">1</math>"#, "math", "fixed"),
    ] {
        let doenetml = format!(
            r#"{source} <{tag} extend="$s" name="r"/> <booleanInput name="i" bindValueTo="$r.{flag}"/>
<p name="q">$s.{flag} $r.{flag} $i</p>"#
        );
        assert_eq!(after_check(&doenetml), "true true true", "{tag} {flag}");
    }
}

#[test]
fn a_change_through_an_extend_of_a_property_or_an_inputs_value_is_refused() {
    for (source, extend) in [
        (
            r#"<math name="s">1</math>"#,
            r#"<math extend="$s.value" name="r"/>"#,
        ),
        (
            r#"<point name="s">(1,2)</point>"#,
            r#"<list extend="$s.xs" name="r"/>"#,
        ),
        (
            r#"<mathInput name="s"/>"#,
            r#"<math extend="$s" name="r"/>"#,
        ),
    ] {
        let doenetml = format!(
            r#"{source} {extend} <booleanInput name="i" bindValueTo="$r.fixed"/>
<p name="q">$s.fixed $r.fixed $i</p>"#
        );
        assert_eq!(after_check(&doenetml), "false false false", "{extend}");
    }
}
