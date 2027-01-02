//! `<subsetOfReals>`, as the JavaScript core's `subsetofreals.test.ts`
//! pins it: what its expression's text cannot tell apart (an open
//! interval from a tuple, a blank from an empty set), read as the
//! JavaScript math tree, and how `displayMode="inequalities"` shows it.
//! What it holds, merged, and how a write to it lands, are in its spec
//! (`src/components/values/subset_of_reals.spec.rs`).

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::text;
use common::type_into;

fn loads(src: &str) -> Document {
    loads_with(src, &[])
}

/// Loads `src`, whose diagnostics, but for accessibility, are `codes`.
fn loads_with(src: &str, codes: &[&str]) -> Document {
    let doc = load(src).unwrap();
    let found: Vec<&str> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|code| !code.starts_with("doenet-a"))
        .collect();
    assert_eq!(found, codes, "{:?}", doc.diagnostics());
    doc
}

/// The expression a component's first cell holds, as the JavaScript math
/// tree.
fn ast(doc: &Document, name: &str) -> String {
    doc.math_ast(doc.comp_cells(doc.resolve_path(name).unwrap())[0])
}

const BLANK: &str = "\"\u{ff3f}\"";

#[test]
fn single_intervals() {
    // `oc9` holds no subset, which is told (#5543).
    let doc = loads_with(
        r#"<subsetOfReals name="o1">(4,5)</subsetOfReals>
           <subsetOfReals name="o2">(5,4)</subsetOfReals>
           <subsetOfReals name="o3">(5,5)</subsetOfReals>
           <subsetOfReals name="c3">[5,5]</subsetOfReals>
           <subsetOfReals name="c4">[4,infinity]</subsetOfReals>
           <subsetOfReals name="c8">[-infinity,infinity]</subsetOfReals>
           <subsetOfReals name="oc9">(a,b]</subsetOfReals>"#,
        &["cells-not-a-subset"],
    );
    assert_eq!(
        ast(&doc, "o1"),
        r#"["interval",["tuple",4,5],["tuple",false,false]]"#
    );
    assert_eq!(ast(&doc, "o2"), r#""emptyset""#);
    assert_eq!(ast(&doc, "o3"), r#""emptyset""#);
    assert_eq!(ast(&doc, "c3"), r#"["set",5]"#);
    assert_eq!(
        ast(&doc, "c4"),
        r#"["interval",["tuple",4,{"$":"Inf"}],["tuple",true,false]]"#
    );
    assert_eq!(ast(&doc, "c8"), r#""R""#);
    assert_eq!(ast(&doc, "oc9"), BLANK);
}

/// An inequality in a variable other than its own is blank; an equation a
/// point, or nothing where it holds no number. The rest of what it reads
/// is in the spec.
#[test]
fn inequalities_and_equations_as_trees() {
    // `c4a` and `e4` hold no subset, which is told (#5543).
    let doc = loads_with(
        r#"<subsetOfReals name="c4a">infinity >= q >= 4</subsetOfReals>
           <subsetOfReals name="e1">x=5</subsetOfReals>
           <subsetOfReals name="e2">x=infinity</subsetOfReals>
           <subsetOfReals name="e4">x=a</subsetOfReals>"#,
        &["cells-not-a-subset", "cells-not-a-subset"],
    );
    assert_eq!(ast(&doc, "c4a"), BLANK);
    assert_eq!(ast(&doc, "e1"), r#"["set",5]"#);
    assert_eq!(ast(&doc, "e2"), r#""emptyset""#);
    assert_eq!(ast(&doc, "e4"), BLANK);
}

#[test]
fn displayed_as_inequalities_in_its_variable() {
    let doc = loads(
        r#"<subsetOfReals displayMode="inequalities" name="o1">(4,5)</subsetOfReals>
           <subsetOfReals displayMode="inequalities" variable="v" name="co4">[4,infinity)</subsetOfReals>
           <subsetOfReals displayMode="inequalities" variable="v" name="oc6">(-infinity,5]</subsetOfReals>
           <subsetOfReals displayMode="inequalities" name="c3">[5,5]</subsetOfReals>
           <subsetOfReals displayMode="inequalities" name="e">(5,4)</subsetOfReals>
           <subsetOfReals displayMode="inequalities" name="r">(-infinity,infinity)</subsetOfReals>
           <subsetOfReals displayMode="inequalities" name="u">(1,3) union (6,infinity)</subsetOfReals>"#,
    );
    assert_eq!(text(&doc, "o1"), "4 < x < 5");
    assert_eq!(text(&doc, "co4"), "v ≥ 4");
    assert_eq!(text(&doc, "oc6"), "v ≤ 5");
    assert_eq!(text(&doc, "c3"), "x = 5");
    assert_eq!(ast(&doc, "e"), r#"["in","x","emptyset"]"#);
    assert_eq!(ast(&doc, "r"), r#"["in","x","R"]"#);
    assert_eq!(text(&doc, "u"), "(1 < x < 3) or (x > 6)");
}

/// The JavaScript core's "dynamic subsets", shown as inequalities: the
/// subset and its variable follow inputs. The subset itself is in the
/// spec.
#[test]
fn displayed_as_inequalities_it_follows_its_variable() {
    // Both are read from what a reader enters, told at load (#5543).
    let mut doc = loads_with(
        r#"<mathInput name="variable" prefill="x" />
           <mathInput name="input" prefill="x > 1" />
           <subsetOfReals name="ineq" variable="$variable" displayMode="inequalities">$input</subsetOfReals>"#,
        &["cells-setting-default", "cells-subset-may-be-none"],
    );
    assert_eq!(text(&doc, "ineq"), "x > 1");
    type_into(&mut doc, "variable", "y");
    type_into(&mut doc, "input", "y>1");
    assert_eq!(text(&doc, "ineq"), "y > 1");
    type_into(&mut doc, "input", "(y>1) and (y<3) or (y>6)");
    assert_eq!(text(&doc, "ineq"), "(1 < y < 3) or (y > 6)");
    assert_eq!(reference::check(&doc), None);
}

/// A subset that extends an input's, or a property that is one, reads its
/// own `variable` and shows in its own `displayMode`.
#[test]
fn an_extend_of_a_subset_value_has_its_own_settings() {
    let doc = load(
        r#"<subsetOfRealsInput name="T" prefill="(0,infinity)"/><subsetOfReals name="S">(0,1)</subsetOfReals>
        <p name="p"><subsetOfReals extend="$T" displayMode="inequalities"/>|<subsetOfReals extend="$T" variable="y" displayMode="inequalities"/>|<subsetOfReals extend="$T"/>|<subsetOfReals extend="$S.value" displayMode="inequalities"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "x > 0|y > 0|(0, ∞)|0 < x < 1");
}

/// An extend reads its source's `variable`, where it writes none.
#[test]
fn an_extend_is_in_the_variable_of_the_input_it_extends() {
    let doc = cells_core::testing::test_utils::load(
        r#"<subsetOfRealsInput name="S" variable="t" prefill="t > 0"/>
           <p name="p"><subsetOfReals extend="$S" displayMode="inequalities"/>; <subsetOfReals extend="$S" variable="u" displayMode="inequalities"/></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "t > 0; u > 0");
}
