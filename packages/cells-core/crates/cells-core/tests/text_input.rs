//! `<textInput>` and text that changes at tick time, in the core's
//! machinery: essential text cells, interning, a bound input as the cell it
//! names, rendered text, rebuilds, and text refused in arithmetic by what
//! it is. What a text input holds is its spec,
//! `src/components/inputs/text_input.spec.rs`; a text compared in a
//! condition, the boolean's.

mod common;

use cells_core::testing::test_utils::{load, load_error};
use cells_core::{Document, Request};
use common::set;

fn text(doc: &Document, name: &str) -> String {
    doc.text_value(doc.cell(name, "value").unwrap())
}

/// Type `s` into the text input `name`, as the worker does: the text under
/// an id of its own, not interned, then a request of that id.
fn type_text(doc: &mut Document, name: &str, s: &str) {
    let id = doc.typed_text(s);
    let t = set(doc, name, "value", id);
    assert!(t.dropped.is_empty(), "dropped {:?}", t.dropped);
}

/// An input's text is state, and so is a text an input is bound to (ADR
/// 0018). What each holds is in the text's and the text input's specs.
#[test]
fn an_inputs_text_is_state() {
    let doc = load(
        r#"<textInput name="ti" prefill="hello"/><textInput name="empty"/>
        <text name="e"/><textInput name="ei" bindValueTo="$e"/>"#,
    )
    .unwrap();
    for name in ["ti", "empty", "e"] {
        assert!(doc.is_essential(doc.cell(name, "value").unwrap()), "{name}");
    }
}

/// A bound input, by `bindValueTo` or a reference child (which wins), and a
/// text of it, are the cell of the text they name.
#[test]
fn a_bound_input_is_the_cell_it_names() {
    let doc = load(
        r#"<text name="t1">hello</text><text name="ignored">ignore me</text>
        <textInput name="ti" bindValueTo="$t1"/>
        <text name="copy">$ti</text>
        <textInput name="tc">$t1</textInput>
        <textInput name="tw" bindValueTo="$ignored">$t1</textInput>"#,
    )
    .unwrap();
    let t1 = doc.cell("t1", "value");
    for name in ["ti", "copy", "tc", "tw"] {
        assert_eq!(doc.cell(name, "value"), t1, "{name}");
    }
}

#[test]
fn text_inside_math_renders_as_what_it_writes() {
    let mut doc = load(
        r#"<textInput name="ti" prefill="x"/><p name="m"><math>$ti + 1</math></p>
           <text name="t">3</text><number name="n">$t + 1</number>"#,
    )
    .unwrap();
    let m = doc.resolve_path("m").unwrap();
    assert_eq!(doc.rendered_text(m), "x + 1");
    type_text(&mut doc, "ti", "y^2");
    assert_eq!(doc.rendered_text(m), "y² + 1");
}

#[test]
fn rendered_text_shows_the_input_and_its_references() {
    let mut doc = load(
        r#"<textInput name="ti" prefill="rain"/>
        <p name="p">You typed $ti and $ti.value.</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "You typed rain and rain.");
    type_text(&mut doc, "ti", "snow");
    assert_eq!(doc.rendered_text(p), "You typed snow and snow.");
}

#[test]
fn interning_dedups_and_the_same_text_gets_the_same_id() {
    let mut doc = load(r#"<text name="t">hello</text><textInput name="ti"/>"#).unwrap();
    let literal = doc.cells[doc.cell("t", "value").unwrap().index()];
    assert_eq!(doc.intern("hello"), literal);
    let n = doc.strings.len();
    let a = doc.intern("new words");
    let b = doc.intern("new words");
    assert_eq!(a, b);
    assert_eq!(doc.strings.len(), n + 1);
    let t = doc.request(&[Request {
        cell: doc.cell("ti", "value").unwrap(),
        value: a,
    }]);
    assert!(t.dropped.is_empty());
    assert_eq!(text(&doc, "ti"), "new words");
}

#[test]
fn interned_ids_survive_a_rebuild() {
    let mut doc = load(
        r#"<numberInput name="n">2</numberInput>
        <textInput name="ti"/>
        <text name="t"/><textInput name="tb" bindValueTo="$t"/>
        <repeatForSequence name="r" length="$n" valueName="v"><number name="m">$v</number></repeatForSequence>"#,
    )
    .unwrap();
    type_text(&mut doc, "ti", "kept");
    type_text(&mut doc, "tb", "also kept");
    let before = doc.strings.len();
    let t = set(&mut doc, "n", "value", 4.0);
    assert!(t.rebuilt);
    assert_eq!(doc.strings.len(), before);
    assert_eq!(text(&doc, "ti"), "kept");
    assert_eq!(text(&doc, "t"), "also kept");
    // Interning after the rebuild continues the same table.
    type_text(&mut doc, "ti", "after");
    assert_eq!(text(&doc, "ti"), "after");
    let t = set(&mut doc, "n", "value", 1.0);
    assert!(t.rebuilt);
    assert_eq!(text(&doc, "ti"), "after");
    assert_eq!(doc.intern("kept"), doc.intern("kept"));
}

#[test]
fn a_text_in_arithmetic_or_beside_a_number_is_never_equal_to_it() {
    // Beside a number it is unequal, as `=` is false (boolean.compare-text,
    // #5153).
    let doc = load(
        r#"<textInput name="ti"/><number name="n">3</number><boolean name="b">$ti != $n</boolean>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("b").unwrap()), "true");
    // A text in arithmetic is compared as the words written, as in the
    // current core: never equal to a number.
    let doc = load(r#"<textInput name="ti" prefill="1"/><boolean name="b">$ti + 1 = 2</boolean>"#)
        .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("b").unwrap()), "false");
}

// A choice's interface name holds what its branches hold: the value of a
// text named in every case is text, placed as one, before and after the
// case changes.
#[test]
fn a_text_interface_names_value_is_text() {
    let mut doc = load(
        r#"<booleanInput name="g"/>
<conditionalContent name="cc">
  <case condition="$g"><text name="t">yes</text></case>
  <else><text name="t">no</text></else>
</conditionalContent>
<p name="p1">$cc.t.value</p>"#,
    )
    .unwrap();
    let shown = |doc: &Document| doc.rendered_text(doc.resolve_path("p1").unwrap());
    assert_eq!(shown(&doc), "no");
    set(&mut doc, "g", "value", 1.0);
    assert_eq!(shown(&doc), "yes");
}

// The same through a select's pick.
#[test]
fn a_text_picked_by_a_select_is_text() {
    let doc = load(
        r#"<select name="s"><option><text name="t">hi</text></option></select>
<p name="p1">$s.t.value</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p1").unwrap()), "hi");
}

// A text extending another inherits its value, which is text when placed.
#[test]
fn a_text_extending_a_text_places_as_text() {
    let doc = load(
        r#"<p name="p1">$t2.value</p><text name="t1">hello</text><text name="t2" extend="$t1"/>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p1").unwrap()), "hello");
}

/// An extend shares what its referent holds even when it writes settings
/// of its own (`expanded`, a size, `hide`): what is typed in either is
/// both's (REFERENCES-1.9, textInput.expanded). So is it of one writing a
/// `prefill`, which does nothing there.
#[test]
fn an_extend_writing_settings_shares_the_text() {
    let mut doc = load(
        r#"<textInput name="ti" expanded/><textInput name="y" extend="$ti" expanded="false"/>
        <textInput name="z" extend="$ti" width="50px"/><textInput name="q" extend="$ti" prefill="own"/>"#,
    )
    .unwrap();
    type_text(&mut doc, "ti", "abc");
    for name in ["y", "z", "q"] {
        assert_eq!(text(&doc, name), "abc", "{name}");
    }
    type_text(&mut doc, "y", "def");
    assert_eq!(text(&doc, "ti"), "def");
    assert_eq!(text(&doc, "z"), "def");
}

/// A size written with a reference is read where the document runs, by
/// the rules a literal one is, with no diagnostic as it can change
/// (textInput.size, VALUES-1.1): in its normal form, 100% past it, and
/// the default for one that can't be read.
#[test]
fn a_size_from_a_reference_follows_it() {
    let mut doc = load(
        r#"<textInput name="t" expanded width="300" height="2in"/>
        <textInput name="u" expanded width="$t.width" height="$t.height"/>
        <textInput name="s"/><textInput name="v" expanded width="$s"/>"#,
    )
    .unwrap();
    let size =
        |doc: &Document, name: &str, prop: &str| doc.text_value(doc.cell(name, prop).unwrap());
    assert_eq!(size(&doc, "u", "width"), "300px");
    assert_eq!(size(&doc, "u", "height"), "192px");
    assert_eq!(size(&doc, "v", "width"), "100%");
    for (typed, read) in [
        ("2in", "192px"),
        ("150%", "100%"),
        ("abc", "100%"),
        ("3em", "3em"),
    ] {
        type_text(&mut doc, "s", typed);
        assert_eq!(size(&doc, "v", "width"), read, "{typed}");
    }
}

/// Bound to a number, an integer or a math, by its content or its
/// `bindValueTo`, a text input is bound to its text: an entry is read as
/// a number's content (`2/4` is 0.5, an integer's rounded) or as math in
/// text notation, and one that is no number, or no math, is refused, the
/// value kept (#3613).
#[test]
fn bound_to_a_number_or_a_math_it_is_bound_to_its_text() {
    fn enter(doc: &mut cells_core::Document, name: &str, s: &str) {
        let id = doc.typed_text(s);
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "updateImmediateValue", &[id]);
        doc.act(c, "updateValue", &[]);
    }
    let mut doc = cells_core::testing::test_utils::load(
        r#"<number name="n">3</number><textInput name="ti">$n</textInput><integer name="k">3</integer><textInput name="tk">$k</textInput><math name="m">x+1</math><textInput name="tm">$m</textInput><math name="b">a</math><textInput name="tb" bindValueTo="$b"/><p name="p">$n|$ti|$k|$m|$tm|$b</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind == cells_core::DiagnosticKind::Accessibility),
        "{:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "3|3|3|x + 1|x + 1|a");
    for (name, typed, shown) in [
        ("ti", "5", "5|5|3|x + 1|x + 1|a"),
        ("ti", "x", "5|5|3|x + 1|x + 1|a"),
        ("ti", "", "5|5|3|x + 1|x + 1|a"),
        ("tk", "5.5", "5|5|6|x + 1|x + 1|a"),
        ("ti", "2/4", "0.5|0.5|6|x + 1|x + 1|a"),
        ("ti", "(1", "0.5|0.5|6|x + 1|x + 1|a"),
        ("ti", r"\frac{1}{4}", "0.5|0.5|6|x + 1|x + 1|a"),
        ("tm", "y+2z", "0.5|0.5|6|y + 2 z|y + 2 z|a"),
        ("tm", "(1,2", "0.5|0.5|6|y + 2 z|y + 2 z|a"),
        ("tm", r"\frac{a}{b}", "0.5|0.5|6|y + 2 z|y + 2 z|a"),
        ("tb", "c^2", "0.5|0.5|6|y + 2 z|y + 2 z|c²"),
    ] {
        enter(&mut doc, name, typed);
        assert_eq!(doc.rendered_text(p), shown, "{name} {typed:?}");
    }
}

/// Typing over a missing value, an entry past those a choice input has
/// chosen, shows the edit and enters it: the edit's base is the missing
/// value, whatever its bits after a request (#3695).
#[test]
fn typing_over_a_missing_value_enters_it() {
    let mut doc = load(
        r#"<choiceInput name="ci" selectMultiple><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
        <textInput name="a">$ci.selectedValues[1]</textInput>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    let id = doc.typed_text("maybe");
    doc.act(a, "updateImmediateValue", &[id]);
    // The edit shows while it is typed.
    let edit = doc.cell("a", "immediateValue").unwrap();
    assert_eq!(doc.text_value(edit), "maybe");
    doc.act(a, "updateValue", &[]);
    assert_eq!(doc.value("ci", "selectedIndex"), Some(3.0));
    assert_eq!(text(&doc, "a"), "maybe");
}

/// A prefill that names a value of another kind is its text, followed until
/// something is entered, as one of text and references is.
#[test]
fn a_prefill_naming_a_value_that_is_no_text_is_what_it_shows() {
    for (named, want) in [
        (r#"<number name="n">3</number>"#, "3"),
        (
            r#"<number name="n" displayDigits="3">3.14159</number>"#,
            "3.14",
        ),
        (r#"<math name="n">x+1</math>"#, "x + 1"),
        (r#"<boolean name="n">true</boolean>"#, "true"),
        (r#"<point name="n">(1,2)</point>"#, "(1, 2)"),
        (r#"<mathInput name="n" prefill="x+1"/>"#, "x + 1"),
        (r#"<text name="n">cat</text>"#, "cat"),
    ] {
        let doc = cells_core::testing::test_utils::load(&format!(
            r#"{named}<textInput name="i" prefill="$n"/><p name="p">$i</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), want, "{named}");
    }
    let mut doc = cells_core::testing::test_utils::load(
        r#"<mathInput name="n" prefill="1"/><textInput name="i" prefill="$n"/><p name="p">$i|$n</p>"#,
    )
    .unwrap();
    common::type_into(&mut doc, "n", "2y");
    assert_eq!(common::text(&doc, "p"), "2 y|2 y");
    let i = doc.resolve_path("i").unwrap();
    let id = doc.typed_text("mine");
    doc.act(i, "updateImmediateValue", &[id]);
    doc.act(i, "updateValue", &[]);
    common::type_into(&mut doc, "n", "3");
    assert_eq!(common::text(&doc, "p"), "mine|3");
}

/// `$i.prefill` is what is written, the input bound or not, a reference to a
/// math or a formula too; a blank one where none is written.
#[test]
fn its_prefill_is_read_bound_or_not() {
    for (attrs, math, text) in [
        ("prefill='x+1'", "x + 1", "x+1"),
        ("prefill='x+1' bindValueTo='$b'", "x + 1", "x+1"),
        ("prefill='$c' bindValueTo='$b'", "z", "z"),
        ("prefill='$c+1'", "z + 1", "z+1"),
        ("prefill='$c+1' bindValueTo='$b'", "z + 1", "z+1"),
        ("bindValueTo='$b'", "＿", ""),
    ] {
        let doc = load(&format!(
            r#"<setup><math name="b">y</math><math name="c">z</math></setup><mathInput name="i" {attrs}/><textInput name="j" {attrs}/><p name="p">$i.prefill|$j.prefill</p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), format!("{math}|{text}"), "{attrs}");
    }
}
