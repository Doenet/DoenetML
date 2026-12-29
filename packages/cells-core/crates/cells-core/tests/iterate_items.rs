//! A repeat's item over a `<functionIterates>`' iterates is that
//! iteration's value: the one number of a function of one variable, the
//! tuple of a function of several, as the current core's iterates are.
//! It was a tuple padded to eight entries, `(2, ＿, ＿, …)` (#3417). Its
//! entries are still read by index, as numbers.

mod common;

use cells_core::testing::prop_value;
use cells_core::testing::test_utils::load;

const DOC: &str = r#"<function name="f">2x</function>
    <function name="g" variables="u v">(u+1, v*2)</function>
    <functionIterates name="fi" function="$f" initialValue="1" numIterates="2"/>
    <functionIterates name="gi" function="$g" initialValue="(1,1)" numIterates="2"/>
    <repeat name="r" for="$fi.iterates" valueName="x">
      <math name="m">$x</math><text name="t">$x</text><math name="e" extend="$x"/>
    </repeat>
    <repeat name="s" for="$gi.allIteratesWithInitial" valueName="x" indexName="i">
      <math name="m">$x</math><text name="t">$x</text>
      <number name="k">$x[2]</number><point name="P">($i - 1, $x[2])</point>
    </repeat>"#;

#[test]
fn an_iterate_item_is_its_value() {
    let doc = load(DOC).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |path: &str| doc.rendered_text(doc.resolve_path(path).unwrap());
    // One variable: a number.
    assert_eq!(text("r[1].m"), "2");
    assert_eq!(text("r[1].t"), "2");
    assert_eq!(text("r[2].e"), "4");
    // Two: the pair.
    assert_eq!(text("s[1].m"), "(1, 1)");
    assert_eq!(text("s[2].t"), "(2, 2)");
}

#[test]
fn an_iterate_items_entries_are_numbers() {
    let doc = load(DOC).unwrap();
    assert_eq!(prop_value(&doc, "s[3].k.value"), 4.0);
    // A point of them holds numbers, not the value's math.
    assert_eq!(prop_value(&doc, "s[3].P.y"), 4.0);
    assert_eq!(prop_value(&doc, "s[3].P.x"), 2.0);
}

/// A `<functionIterates>` is a collection of its iterates (LISTS-1.3):
/// read whole, a list of them, its iterates and its iterates with the
/// initial value first likewise; an index picks one (#3423).
#[test]
fn function_iterates_read_whole_are_their_lists() {
    let doc = load(
        r#"<function name="f">2x</function>
    <functionIterates name="fI" function="$f" numIterates="3" initialValue="1"/>
    <p name="p1">Iterates: $fI.iterates</p>
    <p name="p2">$fI</p>
    <p name="p3">$fI.allIteratesWithInitial</p>
    <p name="p4">$fI.iterates[1] $fI[2] $fI.finalIterate $fI.numItems</p>
    <p name="p5">$gi.iterates[1]</p>
    <function name="g" variables="u v">(u+1, v*2)</function>
    <functionIterates name="gi" function="$g" initialValue="(1,1)" numIterates="2"/>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |path: &str| doc.rendered_text(doc.resolve_path(path).unwrap());
    assert_eq!(text("p1"), "Iterates: 2, 4, 8");
    assert_eq!(text("p2"), "2, 4, 8");
    assert_eq!(text("p3"), "1, 2, 4, 8");
    assert_eq!(text("p4"), "2 4 8 3");
    assert_eq!(text("p5"), "(2, 2)");
}

/// A `<functionIterates>` shows its iterates separated by commas unless
/// `asList="false"`, as a list does (LISTS-1.1), and takes `forceSymbolic`:
/// a function with a formula is iterated symbolically already.
#[test]
fn function_iterates_take_as_list_and_force_symbolic() {
    let f = r#"<function name="f">x^2</function>"#;
    for (iterates, expected) in [
        (r#"initialValue="2" numIterates="3""#, "4, 16, 256"),
        (
            r#"initialValue="2" numIterates="3" asList="false""#,
            "416256",
        ),
        (
            r#"initialValue="2" numIterates="3" forceSymbolic"#,
            "4, 16, 256",
        ),
        (
            r#"initialValue="a" numIterates="2" forceSymbolic"#,
            "a², a⁴",
        ),
    ] {
        let doc = cells_core::testing::test_utils::load(&format!(
            r#"{f}<p name="q"><functionIterates function="$f" {iterates}/></p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "q"), expected, "{iterates}");
    }
}
