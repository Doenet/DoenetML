//! `hide`, `hidden`, `disabled` and `isResponse` on every type (ADR 0133,
//! #2982): one mechanism, not a tag's.

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// Every type takes `hide`, `false` included, and reads it back
/// (INHERITANCE-1.12).
#[test]
fn every_type_takes_hide_and_reads_it_back() {
    let doc = load(
        r#"<graph name="g" hide><shortDescription>G</shortDescription><point>(1,2)</point></graph>
           <interval name="i" hide>(1,2)</interval>
           <abs name="a" hide="false">-3</abs>
           <sum name="s" hide>1 2</sum>
           <p name="p">$g.hide $i.hide $a.hide $s.hide</p>
           <p name="q">$s.value $a</p><p name="r">$s</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "true true false true");
    // A reference to its value is shown; a bare one takes its own `hide`
    // (INHERITANCE-2.4).
    assert_eq!(text(&doc, "q"), "3 3");
    assert_eq!(text(&doc, "r"), "");
}

/// `hide` bound to a boolean follows it on a type that had none.
#[test]
fn a_hide_bound_to_a_boolean_follows_it() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>B</label></booleanInput><sum name="s" hide="$b">1 2</sum>
           <p name="p">$s.hide $s.hidden</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "false false");
    let r = req(&doc, "b", "value", 1.0);
    doc.request(&[r]);
    assert_eq!(text(&doc, "p"), "true true");
}

/// `hidden` is its own `hide` or an ancestor's (INHERITANCE-1.5).
#[test]
fn hidden_is_its_own_hide_or_an_ancestors() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>B</label></booleanInput>
           <section hide="$b"><p><text name="t">a</text></p></section>
           <p hide><math name="m">x</math></p>
           <text name="u">b</text>
           <p name="out">$t.hidden $m.hidden $u.hidden</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "out"), "false true false");
    let r = req(&doc, "b", "value", 1.0);
    doc.request(&[r]);
    assert_eq!(text(&doc, "out"), "true true false");
}

/// A type with no `disabled` attribute reads its container's (ADR 0122,
/// ADR 0133); one with none around it is not disabled.
#[test]
fn disabled_of_a_type_with_no_flag_is_its_containers() {
    let doc = load(
        r#"<p disabled><math name="m">x</math></p>
           <math name="n">y</math>
           <p name="out">$m.disabled $n.disabled</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "out"), "true false");
}

/// `isResponse` is read back as written, `false` by default.
#[test]
fn is_response_is_read_back() {
    let doc = load(
        r#"<mathInput name="mi"><label>M</label></mathInput>
           <answer><award><when><math name="r" isResponse>$mi</math> = x</when></award></answer>
           <math name="n">y</math>
           <p name="out">$r.isResponse $n.isResponse</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "out"), "true false");
}

/// An element of a repeat is hidden with the repeat, through the
/// iteration (ADR 0133).
#[test]
fn hidden_reaches_through_a_repeat() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>B</label></booleanInput>
           <p><repeat name="r" for="1 2" valueName="v" hide="$b"><number name="y">$v</number></repeat></p>
           <p name="out">$r[1].y.hidden $r[2].y.hidden</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "out"), "false false");
    let r = req(&doc, "b", "value", 1.0);
    doc.request(&[r]);
    assert_eq!(text(&doc, "out"), "true true");
}

/// A dynamic `disabled` on a container reaches what has no flag.
#[test]
fn disabled_follows_a_containers_dynamic_flag() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>B</label></booleanInput>
           <section disabled="$b"><p><math name="m">x</math></p></section>
           <p name="out">$m.disabled</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "out"), "false");
    let r = req(&doc, "b", "value", 1.0);
    doc.request(&[r]);
    assert_eq!(text(&doc, "out"), "true");
}

/// A select's and a conditional content's `disabled` and `hidden` are
/// their own, not a picked option's: it needs no index (LISTS-2.3).
#[test]
fn a_choices_disabled_and_hidden_are_its_own() {
    let doc = load(
        r#"<section disabled><title>T</title><conditionalContent name="cc"><case condition="true"><point>(5,6)</point></case></conditionalContent>
           <select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select></section>
           <select name="t" numToSelect="2" hide><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select>
           <p name="p">$cc.disabled $s.disabled $t.disabled $t.hidden $s.hidden</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "true true false true false");
}

/// A label hides with its polygon by `hide="$T.hidden"` (CORE-REQUESTS
/// row 128): `hidden` is a prop of a polygon too.
#[test]
fn a_hide_bound_to_a_polygons_hidden_follows_it() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription><setup><point name="A">(0,0)</point><point name="B">(2,0)</point><point name="C">(1,2)</point></setup>
           <polygon name="T" vertices="$A $B $C" hide/><label name="L" anchor="$A+(1,1)" hide="$T.hidden">L1</label></graph>
           <p name="p">$L.hide $T.hidden</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "true true");
}

/// A point's constraint takes `hide` and holds nothing by it: nothing
/// draws a constraint, and the point it constrains is shown (ADR 0133).
#[test]
fn a_constraint_takes_hide_and_hides_nothing() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription><point name="P">(1.2,2)<constrainToGrid hide/></point><point name="Q">(1,2)<attractTo hide><point>(1,2)</point></attractTo></point></graph>
           <p name="p">$P.hidden $P.x</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "false 1");
}

/// `disabled` written on a repeat or a conditional content reaches what
/// it makes, as a container's does (INHERITANCE-1.4): the current core's
/// replacements read their composite's.
#[test]
fn disabled_on_a_repeat_or_conditional_content_reaches_what_it_makes() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>B</label></booleanInput>
           <repeatForSequence name="r" from="1" to="2" valueName="v" disabled="$b"><mathInput name="mi"><label>M</label></mathInput><math name="y">$v</math></repeatForSequence>
           <conditionalContent name="cc" disabled><case condition="true"><mathInput name="ci"><label>C</label></mathInput><math name="z">x</math></case></conditionalContent>
           <p name="out">$r[1].mi.disabled $r[2].y.disabled $ci.disabled $z.disabled</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "out"), "false false true true");
    let r = req(&doc, "b", "value", 1.0);
    doc.request(&[r]);
    assert_eq!(text(&doc, "out"), "true true true true");
}

/// A reference to a hidden select, bare or by an extend, is hidden with
/// it, and follows a `hide` that follows a value (INHERITANCE-2.4, #3897).
#[test]
fn a_reference_to_a_select_is_hidden_with_it() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<booleanInput name="h1"/><booleanInput name="h2" prefill="true"/>
        <p><select name="c" hide="$h1"><option><text>a</text></option><option><text>b</text></option></select>, <select name="d" hide="$h2"><option><text>c</text></option><option><text>d</text></option></select></p>
        <p name="r">$c, $d|<text extend="$c"/>|<text extend="$d"/></p>"#,
    )
    .unwrap();
    let r = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("r").unwrap());
    assert_eq!(r(&doc), "a, |a|");
    common::set(&mut doc, "h1", "value", 1.0);
    assert_eq!(r(&doc), ", ||");
    common::set(&mut doc, "h2", "value", 0.0);
    assert_eq!(r(&doc), ", c||c");
    common::set(&mut doc, "h1", "value", 0.0);
    assert_eq!(r(&doc), "a, c|a|c");
}

/// A reference into a select in `<setup>`, by an index or bare, loads:
/// a select's `hide` that is a value from the start is read as that value,
/// not by its slot, which has no cell there (#3897, a load crash).
#[test]
fn a_reference_into_a_select_in_setup_loads() {
    for (src, want) in [
        (
            r#"<setup><select name="s" numToSelect="2"><option><text>a</text></option><option><text>b</text></option><option><text>c</text></option></select></setup><p name="p">$s[2]</p>"#,
            "b",
        ),
        (
            r#"<setup><select name="s"><option><text>a</text></option><option><text>b</text></option></select></setup><p name="p">$s[1] $s</p>"#,
            "b b",
        ),
    ] {
        let doc = load(src).unwrap();
        assert_eq!(text(&doc, "p"), want, "{src}");
    }
}

/// Whatever is made from a whole hidden choice is hidden with it, as its
/// `hide` changes: a select of several shown again, a tag of any type made
/// from a pick or from a conditional, a container; one that writes
/// `hide="false"` is shown, and an entry of the select is a part of it,
/// shown (INHERITANCE-2.4, #3897, #3871).
#[test]
fn what_is_made_from_a_hidden_choice_is_hidden_with_it() {
    for (choice, uses, shown, hidden) in [
        (
            r#"<select name="s" hide="$h" numToSelect="2"><option><text>a</text></option><option><text>a</text></option></select>"#,
            r#"$s|<select extend="$s"/>|<select extend="$s" hide="false"/>|$s[1]|<text extend="$s[1]"/>"#,
            "aa|aa|aa|a|a",
            "||aa|a|a",
        ),
        (
            r#"<select name="s" hide="$h"><option><number>3</number></option></select>"#,
            r#"$s|<number extend="$s"/>|<number extend="$s" styleNumber="2"/>|<number copy="$s"/>|<number extend="$s" hide="false"/>"#,
            "3|3|3|3|3",
            "||||3",
        ),
        (
            r#"<setup><select name="s" hide="$h"><option><math>x</math></option></select></setup>"#,
            r#"$s|<math extend="$s"/>|<math extend="$s" displayDigits="2"/>|<math extend="$s" hide="false"/>"#,
            "x|x|x|x",
            "|||x",
        ),
        (
            r#"<conditionalContent name="cc" hide="$h"><case condition="true"><math>x</math></case><else><math>y</math></else></conditionalContent>"#,
            r#"$cc|<math extend="$cc"/>|<math copy="$cc"/>|<conditionalContent extend="$cc"/>|<conditionalContent extend="$cc" hide="false"/>"#,
            "x|x|x|x|x",
            "||||x",
        ),
        (
            r#"<conditionalContent name="cc" hide="$h"><case condition="true">m <text>k</text></case><else>n</else></conditionalContent>"#,
            r#"$cc|<conditionalContent extend="$cc"/>|<conditionalContent extend="$cc" hide="false"/>"#,
            "m k|m k|m k",
            "||m k",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="h"><label>H</label></booleanInput>{choice}<p name="p">{uses}</p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(text(&doc, "p"), shown, "{uses}");
        common::set(&mut doc, "h", "value", 1.0);
        assert_eq!(text(&doc, "p"), hidden, "{uses}");
        common::set(&mut doc, "h", "value", 0.0);
        assert_eq!(text(&doc, "p"), shown, "{uses}");
    }
    // A container.
    let doc = load(
        r#"<select name="s" hide><option><p>a</p></option></select><section name="q"><p extend="$s"/><p extend="$s" hide="false"/></section>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "a");
}
