//! Cases that pin a DoenetML principle (Doenet/DoenetML,
//! `docs/principles/`), each named by the principle's id. A construction
//! the core cannot honor is a diagnostic, never a wrong value.

mod common;
use common::*;

use cells_core::testing::test_utils::{load, load_error};
use cells_core::{DiagnosticKind, Document};

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

/// PLACEMENT-1.1 and VALUES-1.1 (ADR 0113): an element written inside math is its
/// value written there, as a reference to it would be; `hide` does not
/// pass into a value position (VALUES-2.2). A composite has no value of its
/// own, and is still refused rather than dropped.
#[test]
fn placement_1_1_an_element_inside_math_is_its_value() {
    let doc = load(
        r#"<math name="m">x<math>y</math></math>
           <math name="h"><number hide>5</number>+x</math>
           <number name="n">2<number>3</number></number>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "m"), "x y");
    assert_eq!(text(&doc, "h"), "5 + x");
    assert_eq!(v(&doc, "n", "value"), 6.0);
    // A group there is its content, read as part of the expression.
    let doc = load(
        r#"<math name="m">2 <group>x</group></math>
           <number name="n">2 <group>3</group></number>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "m"), "2 x");
    assert_eq!(v(&doc, "n", "value"), 6.0);
    // A label is presentation, not content.
    let doc = load(r#"<graph><point name="P">(1,2)<label>A</label></point></graph>"#).unwrap();
    assert_eq!(v(&doc, "P", "x"), 1.0);
}

/// REPEATS-1.1: an iteration's value and index cannot share a name; the load
/// says so instead of failing.
#[test]
fn repeats_1_1_value_name_and_index_name_must_differ() {
    let (code, message) = load_error(
        r#"<repeatForSequence from="1" to="2" valueName="v" indexName="v">$v</repeatForSequence>"#,
    );
    assert_eq!(code, "doenet-w0189");
    assert!(message.contains("valueName"), "{message}");
}

/// REFERENCES-2.2: a boolean extends only a boolean value; of a number or a text it
/// is refused, where it read the cell as a boolean.
#[test]
fn references_2_2_a_boolean_extends_only_a_boolean() {
    for src in [
        r#"<number name="n">3</number><boolean name="b" extend="$n"/>"#,
        r#"<text name="s">true</text><boolean name="b" extend="$s"/>"#,
    ] {
        assert_eq!(load_error(src).0, "doenet-e0065", "{src}");
    }
    let mut doc =
        load(r#"<booleanInput name="bi"/><boolean name="b" extend="$bi"/><p name="p">$b</p>"#)
            .unwrap();
    assert_eq!(text(&doc, "p"), "false");
    set(&mut doc, "bi", "value", 1.0);
    assert_eq!(text(&doc, "p"), "true");
}

/// REFERENCES-1.5, REFERENCES-1.8: an attribute written on an extend of a math replaces the
/// referent's and inherits the rest, its expression among them, planned
/// where the referent sits.
#[test]
fn references_1_5_an_attribute_on_a_math_extend_keeps_the_referents_expression() {
    let doc = load(
        r#"<section name="A"><number name="n">1</number><math name="m">x+$n</math></section>
           <section name="T"><number name="n">2</number>
             <math name="e" extend="$A.m" displayDecimals="3"/>
             <p name="p">$e</p>
           </section>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "T.p"), "x + 1");
}

/// REFERENCES-2.4: settings that control how content is read apply to an
/// extend's reading of the referent's text.
#[test]
fn references_2_4_a_math_extend_reads_the_referents_text_with_its_own_settings() {
    let doc = load(
        r#"<math name="m" simplify>x+x</math><math name="e" extend="$m" simplify="none"/>
           <p name="p">$m; $e</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2 x; x + x");
}

/// INHERITANCE-1.1, INHERITANCE-1.6: a fixed extend of a math follows its referent and takes
/// no write.
#[test]
fn inheritance_1_1_a_fixed_math_extend_follows_its_referent() {
    let mut doc = load(
        r#"<numberInput name="n" value="1"/>
           <math name="m">$n+1</math>
           <math name="f" extend="$m" fixed/>
           <p name="p">$f</p>"#,
    )
    .unwrap();
    // A math shows what is written, its number in it (#3471).
    assert_eq!(text(&doc, "p"), "1 + 1");
    set(&mut doc, "n", "value", 4.0);
    assert_eq!(text(&doc, "p"), "4 + 1");
    assert_eq!(set(&mut doc, "f", "value", 9.0).dropped.len(), 1);
    assert_eq!(v(&doc, "n", "value"), 4.0);
}

/// ATTRIBUTES-1.2, TYPES-2.5: an attribute read as written takes no reference; one
/// written with a reference is refused, where it was read as absent.
#[test]
fn attributes_1_2_a_literal_only_attribute_refuses_a_reference() {
    for src in [
        // (A math's `simplify` and `expand` follow a reference, #3010,
        // #5710; whether a tuple of it is a vector is read as written.)
        r#"<booleanInput name="b"/><math createVectors="$b">(x,y)</math>"#,
        r#"<text name="t">number</text><selectFromSequence type="$t" from="1" to="3"/>"#,
    ] {
        let (code, message) = load_error(src);
        assert_eq!(code, "doenet-e0090", "{src}");
        assert!(
            message.contains("can't be written with a reference"),
            "{src}: {message}"
        );
    }
}

/// ATTRIBUTES-1.3: a flag given as an expression is not read as a bare (true)
/// attribute; it is refused until the core recomputes one.
#[test]
fn attributes_1_3_a_flag_written_as_an_expression_is_refused() {
    let (code, message) = load_error(
        r#"<numberInput name="a" value="3"/><graph><point name="P" hide="$a - 3">(1,2)</point></graph>"#,
    );
    assert_eq!(code, "cells-banned");
    assert!(message.contains("hide"), "{message}");
    // One reference is still bound.
    let mut doc =
        load(r#"<booleanInput name="b"/><graph><point name="P" hide="$b">(1,2)</point></graph>"#)
            .unwrap();
    assert_eq!(v(&doc, "P", "hide"), 0.0);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(v(&doc, "P", "hide"), 1.0);
}

/// NAMES-1.1: a keyword in an attribute's value can be written in any case.
#[test]
fn names_1_1_a_keyword_value_is_matched_in_any_case() {
    let doc =
        load(r#"<booleanInput name="b" prefill="TRUE"/><booleanInput name="c" prefill="False"/>"#)
            .unwrap();
    assert_eq!(v(&doc, "b", "value"), 1.0);
    assert_eq!(v(&doc, "c", "value"), 0.0);
}

/// INTERACTION-1.2: what a reader writes into one math stays there. Two equal
/// literal maths are two values, not one shared cell.
#[test]
fn interaction_1_2_equal_literal_maths_are_written_apart() {
    let mut doc = load(
        r#"<math name="a">1</math><math name="b">1</math>
           <mathInput name="ia" bindValueTo="$a"/><mathInput name="ib" bindValueTo="$b"/>
           <p name="pa">$a</p><p name="pb">$b</p>"#,
    )
    .unwrap();
    set(&mut doc, "ia", "value", 5.0);
    assert_eq!(
        (text(&doc, "pa"), text(&doc, "pb")),
        ("5".into(), "1".into())
    );
}

/// DIAGNOSTICS-2.5, DIAGNOSTICS-2.8: an error does not stop the rest of the document. An
/// attribute nothing reads is an error, and the tag, here the root, is
/// made without it.
#[test]
fn diagnostics_2_5_an_unread_attribute_on_the_document_is_an_error_and_ignored() {
    let doc = load(r#"<document foo="1"><p name="p">hi</p></document>"#).unwrap();
    assert_eq!(text(&doc, "p"), "hi");
    let d = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "doenet-e0004")
        .expect("a diagnostic for foo");
    assert_eq!(d.kind, DiagnosticKind::Error);
}

/// DIAGNOSTICS-2.5, NAMES-1.7 (DIAGNOSTICS-2.5): a cycle is an error on a component it runs
/// through, which is boxed; the rest of the document renders.
#[test]
fn diagnostics_2_5_a_cycle_boxes_its_component_and_the_rest_renders() {
    let doc = load(
        r#"<number name="a">$b</number><number name="b">$a</number>
           <p name="p">still here</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "still here");
    let cycle = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "doenet-e0005")
        .expect("the cycle is reported");
    assert_eq!(cycle.kind, DiagnosticKind::Error);
    assert!(cycle.node.is_some(), "located where the author wrote it");
}

/// VALUES-1.2, DIAGNOSTICS-2.7: a reference that names nothing (an unknown name, an
/// ambiguous one, a property the type does not have) is an error at the
/// reference, and the element it is in still builds, holding the missing
/// value (DIAGNOSTICS-2.5).
#[test]
fn values_1_2_d75_a_reference_that_names_nothing_is_an_error_and_a_blank() {
    let doc = load(
        r#"<section><number name="n">1</number></section><section><number name="n">2</number></section>
           <graph><point name="P" x="$typo" y="2"/></graph>
           <p name="unknown">[$typo]</p><p name="ambiguous">[$n]</p><p name="prop">[$P.nothere]</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .filter(|d| d.code.starts_with("doenet-w010") || d.code == "doenet-e0106")
            .all(|d| d.kind == DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    for (code, n) in [("doenet-e0104", 2), ("doenet-e0105", 1)] {
        assert_eq!(
            doc.diagnostics().iter().filter(|d| d.code == code).count(),
            n,
            "{code}"
        );
    }
    for name in ["unknown", "ambiguous", "prop"] {
        assert_eq!(text(&doc, name), "[＿]", "{name}");
    }
    // The point is there, its x missing and its y its own.
    assert!(cells_core::program::is_missing(v(&doc, "P", "x")));
    assert_eq!(v(&doc, "P", "y"), 2.0);
}

/// VALUES-1.2, VALUES-2.3: missing is not NaN. A number made from a missing value is
/// missing; a math holds the blank; a comparison with one is false, and
/// a boolean is never blank (VALUES-1.3); NaN stays for a computation that
/// has no value.
#[test]
fn values_1_2_missing_propagates_and_is_not_nan() {
    use cells_core::program::is_missing;
    let doc = load(
        r#"<list type="number" name="l">1 2</list><list type="boolean" name="bl">true</list>
           <number name="sum">$l[5] + 3</number>
           <number name="nan">0/0</number>
           <boolean name="and">$bl[3] and true</boolean>
           <boolean name="eq">$l[5] = $l[5]</boolean>
           <p name="math"><math>x + $l[5]</math></p>
           <p name="texts"><number>$l[5]</number> <number>0/0</number></p>"#,
    )
    .unwrap();
    assert!(is_missing(v(&doc, "sum", "value")));
    let nan = v(&doc, "nan", "value");
    assert!(nan.is_nan() && !is_missing(nan));
    assert_eq!(v(&doc, "and", "value"), 0.0);
    assert_eq!(v(&doc, "eq", "value"), 0.0);
    assert_eq!(text(&doc, "math"), "x + ＿");
    assert_eq!(text(&doc, "texts"), "＿ NaN");
}

/// VALUES-1.2: a missing value never equals anything, so an award comparing
/// one earns no credit.
#[test]
fn values_1_2_a_missing_value_earns_no_credit() {
    let mut doc = load(
        r#"<list type="number" name="l">1</list>
           <answer name="a"><award><when>$l[5] = $l[5]</when></award></answer>"#,
    )
    .unwrap();
    doc.submit(doc.resolve_path("a").unwrap());
    assert_eq!(v(&doc, "a", "creditAchieved"), 0.0);
}

/// VALUES-1.2, VALUES-2.3: a math holds the blank, a lowered one too (ADR 0005): its
/// expression is made, in the order written, while its value is missing,
/// and goes when the value comes back.
#[test]
fn values_1_2_a_lowered_math_shows_the_blank_in_its_expression() {
    let mut doc = load(
        r#"<list type="number" name="l">1 2</list><numberInput name="k" value="7"/>
           <p name="a"><math>$l[5]+1</math></p>
           <p name="b"><math>1 + $l[5]</math></p>
           <p name="c"><math>2 $l[$k] - 3</math></p>
           <p name="calls"><math>round($l[5]) + 1</math>; <math>floor($l[5] + 1)</math>;
             <math>min($l[5], 3)</math>; <math>max(1, $l[5], 4)</math></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), "＿ + 1");
    assert_eq!(text(&doc, "b"), "1 + ＿");
    assert_eq!(text(&doc, "c"), "2 ＿ - 3");
    // The functions numeric math calls show the blank too.
    assert_eq!(
        text(&doc, "calls")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        "round(＿) + 1; floor(＿ + 1); min(＿, 3); max(1, ＿, 4)"
    );
    // Filled in, it shows what is written, the number in it (#3471).
    set(&mut doc, "k", "value", 2.0);
    assert_eq!(text(&doc, "c"), "2 * 2 - 3");
}

/// TYPES-1.1, VALUES-1.1: a text read where a number is wanted never reads its
/// string id as the number: it is the number the text writes, or NaN, which
/// is no string id (`references_2_2_a_number_reads_a_text_as_math_does`).
#[test]
fn types_1_1_a_text_is_never_read_as_its_string_id() {
    let doc = load(r#"<text name="t">hi</text><number name="n">$t</number>"#).unwrap();
    let x = v(&doc, "n", "value");
    assert!(x.is_nan() && !missing(&doc, "n", "value"));
    let doc = load(r#"<text name="t">3</text><number name="n">$t</number>"#).unwrap();
    assert_eq!(v(&doc, "n", "value"), 3.0);
}

/// REFERENCES-2.2, TYPES-1.1: a tuple with a free symbol is a math, not a point whose
/// coordinate is a NaN.
#[test]
fn types_1_1_a_tuple_with_a_symbol_is_a_math() {
    let doc = load(r#"<math name="m">(x, 1)</math><math name="m3">(x, 1, 2)</math>"#).unwrap();
    assert_eq!(text(&doc, "m"), "(x, 1)");
    assert_eq!(text(&doc, "m3"), "(x, 1, 2)");
}

/// DIAGNOSTICS-2.1, VALUES-1.1: a reference to a point compared in a condition is
/// checked at load like any reference inside math, and compares its
/// coordinates, a tuple in the expression (ADR 0089).
#[test]
fn diagnostics_2_1_a_point_in_a_condition_compares_its_coordinates() {
    let mut doc =
        load(r#"<point name="P">(1,2)</point><boolean name="b">$P = (1,2)</boolean>"#).unwrap();
    assert!(doc.diagnostics().is_empty());
    assert_eq!(v(&doc, "b", "value"), 1.0);
    move_point(&mut doc, "P", 3.0, 4.0);
    assert_eq!(v(&doc, "b", "value"), 0.0);
    // A math holding a pair compares its entries; a math is no point to
    // drag (ADR 0047), so a math input bound to it changes them.
    let mut doc = load(
        r#"<math name="P">(1,2)</math><boolean name="b">$P = (1,2)</boolean>
           <mathInput name="mi" bindValueTo="$P"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a"))
    );
    assert_eq!(v(&doc, "b", "value"), 1.0);
    type_into(&mut doc, "mi", "(3, 4)");
    assert_eq!(v(&doc, "b", "value"), 0.0);
    // A reference that names one cell in numeric math still must.
    let (code, _) = load_error(r#"<point name="P">(1,2)</point><number name="n">$P + 1</number>"#);
    assert_eq!(code, "cells-bad-math");
}

/// The warnings a document's load gave with `code`.
fn warned(doc: &Document, code: &str) -> usize {
    doc.diagnostics().iter().filter(|d| d.code == code).count()
}

/// Whether `name.prop` holds the missing value (VALUES-1.2, ADR 0046).
fn missing(doc: &Document, name: &str, prop: &str) -> bool {
    cells_core::program::is_missing(v(doc, name, prop))
}

/// VALUES-1.4: a boolean is 1 or 0 only where the author asks
/// (`convertBoolean`); read as a number anywhere else it is a type mix, a
/// blank in its place and a warning at load.
#[test]
fn d47_a_boolean_is_not_a_number() {
    let doc = load(
        r#"<boolean name="b">true</boolean><booleanInput name="bi"/>
           <math name="m">$b + 1</math><number name="n">$b</number><math name="mb">$bi + 1</math>
           <number name="c" convertBoolean>$b</number><number name="c2" convertBoolean>$b + 1</number>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "m"), "＿ + 1");
    assert!(missing(&doc, "n", "value"));
    assert_eq!(text(&doc, "mb"), "＿ + 1");
    assert_eq!(v(&doc, "c", "value"), 1.0);
    assert_eq!(v(&doc, "c2", "value"), 2.0);
    assert_eq!(warned(&doc, "doenet-w0203"), 3);
}

/// VALUES-1.4: a number, a math or a text is not true or false;
/// read as one it is a type mix, reported, and false (VALUES-1.3). A
/// comparison decides a boolean.
#[test]
fn d47_d68_a_number_or_a_text_is_not_a_boolean() {
    let doc = load(
        r#"<number name="n">2</number><text name="t">true</text><boolean name="b">true</boolean>
           <boolean name="bn">$n</boolean><boolean name="lit">1</boolean><boolean name="bt">$t</boolean>
           <boolean name="b1">$b = 1</boolean><boolean name="arith">$b + 1 = 2</boolean>
           <boolean name="and">$b and $n</boolean>
           <boolean name="cmp">$n != 0</boolean><boolean name="tcmp">$t = true</boolean>
           <boolean name="bb">$b = true</boolean><boolean name="nb">not $b</boolean>"#,
    )
    .unwrap();
    for name in ["bn", "lit", "bt", "b1", "arith", "and"] {
        assert_eq!(v(&doc, name, "value"), 0.0, "{name}");
    }
    assert_eq!(warned(&doc, "doenet-w0203"), 6);
    assert_eq!(v(&doc, "cmp", "value"), 1.0);
    assert_eq!(v(&doc, "tcmp", "value"), 1.0);
    assert_eq!(v(&doc, "bb", "value"), 1.0);
    assert_eq!(v(&doc, "nb", "value"), 0.0);
}

/// REFERENCES-2.2, VALUES-1.4: a text shows a number, a boolean, a math or a
/// point as its text: never the string a number's cell would be read as.
#[test]
fn references_2_2_a_text_shows_a_value_of_another_type() {
    let doc = load(
        r#"<number name="n">3.5</number><boolean name="b">true</boolean>
           <math name="m">x+1</math><math name="m3">3</math><math name="tu">(1,2)</math>
           <point name="P">(1,2)</point>
           <text name="tn">$n</text><text name="tb">$b</text><text name="tm">$m</text>
           <text name="tm3">$m3</text><text name="ttu">$tu</text><text name="tp">$P</text>"#,
    )
    .unwrap();
    for (name, shown) in [
        ("tn", "3.5"),
        ("tb", "true"),
        ("tm", "x + 1"),
        ("tm3", "3"),
        ("ttu", "(1, 2)"),
        ("tp", "(1, 2)"),
    ] {
        assert_eq!(text(&doc, name), shown, "{name}");
    }
}

/// REFERENCES-2.2, VALUES-1.4: a list's entry of another type than its entries is
/// converted where the principles allow (a text list shows a number, a
/// boolean or a math), a type mix where a boolean meets a number or a
/// number or a text meets a boolean (false in a list of booleans, as a
/// boolean is never blank, VALUES-1.3), and refused where a text would be
/// read as a number, as `<number>$t</number>` is: never a string id read
/// as a number, or a number as a string id.
#[test]
fn references_2_2_d47_d68_a_list_entry_of_another_type() {
    let doc = load(
        r#"<number name="n">3</number><boolean name="b">true</boolean><math name="m">x</math>
           <text name="t">true</text>
           <list type="text" name="tl">$n $b $m <number>4</number> hi</list>
           <list type="number" name="nl">$b <boolean>false</boolean> 2</list>
           <list type="math" name="ml">$b 2</list>
           <list type="boolean" name="bl">true $n $t <text>true</text> $b</list>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "tl"), "3, true, x, 4, hi");
    assert_eq!(text(&doc, "nl"), "＿, ＿, 2");
    assert_eq!(text(&doc, "ml"), "＿, 2");
    assert_eq!(text(&doc, "bl"), "true, false, false, false, true");
    assert_eq!(warned(&doc, "doenet-w0203"), 6);
}

/// LISTS-1.7: a math is one value, so a comma outside brackets in what a
/// type reads as one math (a `<math>`, a `<number>`, a point's content or
/// `coords`, a `<mathInput>`'s `prefill`) is `doenet-e0098` at load, saying
/// what to write instead; that element is boxed and the rest renders.
/// Commas inside brackets are one value, and `<m>` and texts keep theirs.
#[test]
fn d81_a_comma_in_a_math_is_an_error() {
    for (src, message) in [
        (
            r#"<math>1, 2</math>"#,
            "A `<math>` is one value, so it can't hold several values separated by commas. For several values, write a `<list>`, as `<list>1, 2</list>`; for one value such as a tuple, put it in brackets.",
        ),
        (
            r#"<math name="a">x</math><math>$a, 2</math>"#,
            "A `<math>` is one value, so it can't hold several values separated by commas. For several values, write a `<list>`, as `<list>$a, 2</list>`; for one value such as a tuple, put it in brackets.",
        ),
        (
            r#"<number>1,000</number>"#,
            "A `<number>` is one number, so it can't hold several values separated by commas (`1,000`). For the number 1000, write it without the comma, as `<number>1000</number>`. For several numbers, write a `<list>` in place of the `<number>`, as `<list>1,000</list>`, or `<list type=\"number\">1,000</list>`.",
        ),
        (
            r#"<point>1, 2</point>"#,
            "A `<point>` holds one value, so what is written in it can't be several values separated by commas (`1, 2`). Write one value, or put a tuple in brackets, as `(1, 2)`.",
        ),
        (
            r#"<point coords="3, 4"/>"#,
            "`coords` on a `<point>` is one value, so it can't hold several values separated by commas (`coords=\"3, 4\"`). Write one value, or put a tuple in brackets, as `(1, 2)`.",
        ),
        (
            r#"<mathInput prefill="1, 2"/>"#,
            "`prefill` on a `<mathInput>` is one value, so it can't hold several values separated by commas (`prefill=\"1, 2\"`). For an input that takes a list, write `<mathInput list>`.",
        ),
    ] {
        assert_eq!(
            load_error(src),
            ("doenet-e0098", message.to_string()),
            "{src}"
        );
    }
    let doc = load(
        r#"<setup><math name="m">1, 2</math><math name="n">3</math></setup>
           <p name="p">$m $n</p>
           <p name="ok"><math>(1, 2)</math> <math>[1, 2)</math> <math>{1, 2}</math> <math>f(1, 2)</math> <math>⟨1, 2⟩</math> <math format="latex">\int x\,dx</math> <m>1, 2</m> <text>a, b</text></p>
           <text name="t">1, 2</text><p name="tm"><math>$t + 1</math></p>"#,
    )
    .unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .count();
    assert_eq!(errors, 1);
    assert_eq!(text(&doc, "p"), "＿ 3");
    assert_eq!(
        text(&doc, "ok"),
        "(1, 2) [1, 2) {1, 2} f(1, 2) ⟨1, 2⟩ ∫ x dx 1, 2 a, b"
    );
    // A text of several values read as math is the blank, and so is
    // typing several into a plain math input: it is refused (LISTS-1.7).
    assert_eq!(text(&doc, "tm"), "＿ + 1");
    let mut doc = doc;
    assert!(doc.parse_math("1, 2").is_err());
    assert!(doc.parse_math("(1, 2)").is_ok());
}

/// REFERENCES-2.2, ADR 0064 §3: a math reads a text as the expression it writes,
/// in every form (inside math text, made from a text, a math list's
/// entry), and as the text changes; a text that is no math is the blank.
/// Math lowered to numbers reads it as the number it writes.
#[test]
fn references_2_2_a_math_reads_a_text_as_the_expression_it_writes() {
    let mut doc = load(
        r#"<text name="t">x^2</text><text name="sum">2+3</text><text name="bad">)(</text>
           <p name="inside"><math>$t + 1</math></p>
           <math name="made" extend="$t"/><p name="shown">$made</p>
           <math name="m5">$sum</math><number name="n5">$m5</number>
           <p name="list"><list type="math">$t <text>y</text> 1</list></p>
           <p name="blank"><math>$bad + 1</math></p>
           <number name="lowered">$sum + 1</number>
           <textInput name="ti" prefill="a"/><p name="typed"><math>2$ti</math></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error)
    );
    assert_eq!(text(&doc, "inside"), "x² + 1");
    assert_eq!(text(&doc, "shown"), "x²");
    assert_eq!(v(&doc, "n5", "value"), 5.0);
    assert_eq!(text(&doc, "list"), "x², y, 1");
    assert_eq!(text(&doc, "blank"), "＿ + 1");
    assert_eq!(v(&doc, "lowered", "value"), 6.0);
    assert_eq!(text(&doc, "typed"), "2 a");
    let id = doc.intern("b+c");
    set(&mut doc, "ti", "value", id);
    assert_eq!(text(&doc, "typed"), "2 (b + c)");
}

/// REFERENCES-2.2, VALUES-2.8: a number reads a text as the number it
/// writes, as math reads text (`1/2` is 0.5, `pi` π, no JavaScript
/// literal such as `1e3`), and a text that is no number as the missing
/// value; in every form, and as the text changes.
#[test]
fn references_2_2_a_number_reads_a_text_as_math_does() {
    let mut doc = load(
        r#"<text name="seven">7</text><text name="half">1/2</text><text name="pi">pi</text>
           <text name="hello">hello</text><text name="lit">1e3</text><text name="blank"></text>
           <number name="n7">$seven</number><number name="nhalf">$half</number>
           <number name="npi">$pi</number><number name="nhello">$hello</number>
           <number name="nlit">$lit</number><number name="nblank">$blank</number>
           <integer name="i">$half</integer><number name="e" extend="$half"/>
           <list type="number" name="l">$seven <text>2/4</text> $hello 1</list>
           <textInput name="ti" prefill="3"/><number name="nti">$ti</number>
           <number name="eti" extend="$ti"/>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "n7", "value"), 7.0);
    assert_eq!(v(&doc, "nhalf", "value"), 0.5);
    assert_close!(v(&doc, "npi", "value"), std::f64::consts::PI);
    // A text math reads as no number is NaN (`1e3` without
    // `parseScientificNotation`); a blank one is missing (VALUES-2.8, #4335).
    for name in ["nhello", "nlit"] {
        let x = v(&doc, name, "value");
        assert!(x.is_nan() && !missing(&doc, name, "value"), "{name}");
    }
    assert!(missing(&doc, "nblank", "value"));
    assert_eq!(v(&doc, "i", "value"), 1.0);
    assert_eq!(v(&doc, "e", "value"), 0.5);
    assert_eq!(text(&doc, "l"), "7, 0.5, NaN, 1");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error)
    );
    assert_eq!(v(&doc, "nti", "value"), 3.0);
    let id = doc.intern("2/5");
    set(&mut doc, "ti", "value", id);
    assert_eq!(v(&doc, "nti", "value"), 0.4);
    assert_eq!(v(&doc, "eti", "value"), 0.4);
    let id = doc.intern("x");
    set(&mut doc, "ti", "value", id);
    let x = v(&doc, "nti", "value");
    assert!(x.is_nan() && !missing(&doc, "nti", "value"));
}

/// VALUES-1.4: `hide` is true or false, so a number or a text
/// given it is a type mix, the missing value, which hides nothing (VALUES-1.3).
#[test]
fn d47_d68_hide_given_a_number_or_a_text_is_a_type_mix() {
    let doc = load(
        r#"<number name="n">1</number><text name="t">true</text>
           <p name="p"><math hide="$n">x</math> <math hide="$t">y</math> z</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "x y z");
    assert_eq!(warned(&doc, "doenet-w0203"), 2);
}

/// LISTS-2.5: a `<sort>`'s or `<shuffle>`'s items have one type, decided at
/// load, a number and a math one (LISTS-2.5): a mix is `doenet-e0076`. Bare
/// text beside components is read as their type; a value type written
/// converts the other values, but no object (LISTS-2.8).
#[test]
fn lists_2_5_a_sort_or_shuffle_takes_one_type() {
    for (src, kinds) in [
        (
            r#"<sort><text>b</text><number>1</number></sort>"#,
            "<text>, <number>",
        ),
        (
            r#"<shuffle><text>b</text><boolean>true</boolean></shuffle>"#,
            "<text>, <boolean>",
        ),
        (
            r#"<number name="n">2</number><boolean name="b">true</boolean><sort>$n $b</sort>"#,
            "<number>, <boolean>",
        ),
        (
            r#"<point name="P">(1,2)</point><sort>$P <number>1</number></sort>"#,
            "<point>, <number>",
        ),
        (
            r#"<sort type="number">3 $P</sort><point name="P">(1,2)</point>"#,
            "<number>, <point>",
        ),
    ] {
        let (code, message) = load_error(src);
        assert_eq!(code, "doenet-e0076", "{src}");
        assert!(message.ends_with(kinds), "{src}: {message}");
    }
    let doc = load(
        r#"<number name="n">2</number><boolean name="b">true</boolean><math name="m">pi</math>
           <p name="nm"><sort><number>4</number> $m 1</sort></p>
           <p name="texts"><sort><text>b</text> a 1</sort></p>
           <p name="maths"><sort>$n x 1</sort></p>
           <p name="bools"><sort>$b false</sort></p>
           <p name="typed"><sort type="text">$n <text>b</text> $b 10</sort></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "typed"), "10, 2, b, true");
    assert_eq!(text(&doc, "nm"), "1, π, 4");
    assert_eq!(text(&doc, "texts"), "1, a, b");
    assert_eq!(text(&doc, "maths"), "1, 2, x");
    assert_eq!(text(&doc, "bools"), "false, true");
}

/// VALUES-1.4: a text ordered against a number can never hold: false (VALUES-1.3), with a warning of its own. `=` compares texts as before.
#[test]
fn d58_a_text_ordered_against_a_number_is_a_type_mix() {
    let doc = load(
        r#"<text name="t">10</text><number name="n">2</number>
           <boolean name="gt">$t > $n</boolean><boolean name="eq">$t = 10</boolean>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "gt", "value"), 0.0);
    assert_eq!(warned(&doc, "doenet-w0204"), 1);
    assert_eq!(v(&doc, "eq", "value"), 1.0);
}

/// REFERENCES-2.2: an input is not the value it holds, so one made from a value
/// is refused, suggesting `bindValueTo` or `prefill`. A value made from an
/// input is its value (REFERENCES-1.3).
#[test]
fn references_2_2_an_input_is_not_made_from_a_value() {
    for src in [
        r#"<math name="m">3</math><mathInput name="mi" extend="$m"/>"#,
        r#"<number name="n">3</number><mathInput name="mi" extend="$n"/>"#,
        r#"<text name="t">a</text><textInput name="ti" extend="$t"/>"#,
    ] {
        let (code, message) = load_error(src);
        assert_eq!(code, "doenet-e0062", "{src}");
        assert!(
            message.contains("bindValueTo") && message.contains("prefill"),
            "{message}"
        );
    }
    let doc = load(r#"<mathInput name="mi" prefill="2"/><math name="m" extend="$mi"/>"#).unwrap();
    assert_eq!(text(&doc, "m"), "2");
}

/// ADR 0076 §4: a tag over an extend wants its own type. A referent that
/// *is a* one, or stands in as one, is read as it; one no chain connects
/// is refused at load, saying the form that works (DIAGNOSTICS-2.3).
#[test]
fn adr_0076_a_tag_over_an_extend_wants_its_type() {
    // A sum is a math, an `and` a boolean, an integer a number.
    let doc = load(
        r#"<sum name="s">1 2</sum><math name="m" extend="$s"/>
           <and name="a"><boolean>true</boolean><boolean>true</boolean></and>
           <boolean name="b" extend="$a"/>
           <integer name="i">7</integer><number name="n" extend="$i"/>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "m", "value"), 3.0);
    assert_eq!(text(&doc, "b"), "true");
    assert_eq!(v(&doc, "n", "value"), 7.0);
    for (src, hint) in [
        (
            r#"<number name="n">3</number><boolean name="b" extend="$n"/>"#,
            "<boolean>$n != 0</boolean>",
        ),
        (
            r#"<text name="t">true</text><boolean name="b" extend="$t"/>"#,
            "<boolean>$t = true</boolean>",
        ),
        (
            r#"<boolean name="b">true</boolean><number name="n" extend="$b"/>"#,
            "<number convertBoolean>$b</number>",
        ),
        (
            r#"<p name="p">hi</p><text name="t" extend="$p"/>"#,
            "<text extend=\"$p.text\"/>",
        ),
    ] {
        let (code, message) = load_error(src);
        // A container made into another tag is its own code (ADR 0064 §3).
        let want = if src.contains("<p ") {
            "doenet-e0063"
        } else {
            "doenet-e0065"
        };
        assert_eq!(code, want, "{src}");
        assert!(
            message.contains("nothing it stands in as"),
            "{src}: {message}"
        );
        assert!(message.contains(hint), "{src}: {message}");
    }
}

/// ADR 0076 §4, VALUES-1.4: an on/off attribute wants a boolean. A number or a
/// text bound to one is the missing value there, with a warning naming
/// the comparison meant; a boolean, or an input that is one, binds it.
#[test]
fn adr_0076_an_on_off_attribute_wants_a_boolean() {
    let doc = load(
        r#"<number name="n">1</number><text name="t">true</text>
           <boolean name="b">true</boolean><booleanInput name="bi" prefill="true"/>
           <graph>
             <point name="Pn" hide="$n">(1,2)</point>
             <point name="Pt" hide="$t">(1,2)</point>
             <point name="Pb" hide="$b">(1,2)</point>
             <point name="Pbi" hide="$bi">(1,2)</point>
           </graph>"#,
    )
    .unwrap();
    // Read as not written (VALUES-1.4, #3311): shown.
    assert_eq!(v(&doc, "Pn", "hide"), 0.0);
    assert_eq!(v(&doc, "Pt", "hide"), 0.0);
    assert_eq!(v(&doc, "Pb", "hide"), 1.0);
    assert_eq!(v(&doc, "Pbi", "hide"), 1.0);
    assert_eq!(warned(&doc, "doenet-w0203"), 2);
    let messages: Vec<&str> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0203")
        .map(|d| d.message.as_str())
        .collect();
    assert!(
        messages.iter().any(|m| m.contains("`$n != 0`")),
        "{messages:?}"
    );
    assert!(
        messages.iter().any(|m| m.contains("`$t = true`")),
        "{messages:?}"
    );
}

/// VALUES-1.4, ADR 0064's open case: a boolean among an operator's operands is no
/// number, whether a reference names it or it is written there; it is the
/// missing value in its place, with a warning.
#[test]
fn d47_a_boolean_is_no_operand_of_an_operator_over_numbers() {
    let doc = load(
        r#"<boolean name="b">true</boolean>
           <sum name="s1"><boolean>true</boolean> 3</sum>
           <sum name="s2">$b 3</sum>
           <sum name="ok">2 3</sum>"#,
    )
    .unwrap();
    assert!(missing(&doc, "s1", "value"));
    assert!(missing(&doc, "s2", "value"));
    assert_eq!(v(&doc, "ok", "value"), 5.0);
    assert_eq!(warned(&doc, "doenet-w0203"), 2);
}

/// DIAGNOSTICS-2.7, ADR 0076 §9: an index the DoenetML proves can never name an
/// entry is an error at load: past a point's two coordinates, past a
/// written tuple's entries, into a math written with none. One the
/// DoenetML does not prove (a math input's, a computed index) is the
/// missing value until it names one.
/// ADR 0105 §3: `cells-no-entry` reads what is written: the element's own
/// text, or, for an extend that writes no value of its own or a math of one
/// reference alone, its referent's (NAMES-1.3, DIAGNOSTICS-2.2, #5378). One
/// written as an operation (`2$m0`) has none, whatever it is of
/// (DIAGNOSTICS-2.7, #5378); an index into any other with more than a
/// reference in its text loads, whatever the core could work out.
#[test]
fn d75_only_an_element_written_with_its_entries_or_made_of_one_is_refused() {
    let doc = load(
        r#"<math name="m0">(1,2,3)</math><math name="mt" extend="$m0"/>
           <math name="mr">$m0</math><math name="empty"></math>
           <p name="a">$mt[2]</p><p name="b">$mt[4]</p>
           <p name="c">$mr[2]</p><p name="d">$mr[4]</p><p name="e">$empty[1]</p>
           <math name="mx">2$m0</math><p name="f">$mx[4]</p>
           <math name="my">$m0'</math><p name="g">$my[4]</p>"#,
    )
    .unwrap();
    let never: Vec<&str> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-no-entry")
        .map(|d| d.message.as_str())
        .collect();
    assert_eq!(
        never,
        [
            "'$mt[4]' can never give anything: $mt has 3 entries",
            "'$mr[4]' can never give anything: $mr has 3 entries",
            "'$mx[4]' can never give anything: $mx has no entries"
        ]
    );
    assert_eq!(text(&doc, "a"), "2");
    assert_eq!(text(&doc, "c"), "2");
}

#[test]
fn d75_an_index_that_can_never_give_anything_is_an_error() {
    let doc = load(
        r#"<point name="P">(1,2)</point><math name="mt">(1,2,3)</math><math name="ms">5</math>
           <mathInput name="mi" prefill="(1,2)"/>
           <p name="a">$P[3]</p><p name="b">$mt[4]</p><p name="c">$ms[1]</p>
           <p name="ok">$mt[2]</p><p name="later">$mi[4]</p>"#,
    )
    .unwrap();
    let never: Vec<&str> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-no-entry")
        .map(|d| d.message.as_str())
        .collect();
    // `$P[3]` is the point's `z`, the blank for a point of two (#2989).
    assert_eq!(never.len(), 3, "{never:?}");
    assert_eq!(text(&doc, "a"), "＿");
    assert!(
        never
            .iter()
            .any(|m| m.contains("'$mt[4]'") && m.contains("has 3 entries"))
    );
    assert!(
        never
            .iter()
            .any(|m| m.contains("'$ms[1]'") && m.contains("has no entries"))
    );
    assert_eq!(text(&doc, "ok"), "2");
    assert_eq!(text(&doc, "later"), "＿");
}

/// DIAGNOSTICS-2.7 (#3075): a literal index past an end the DoenetML
/// fixes at any depth, into a tuple's entry, a matrix's rows or a row, a
/// math list's entry, or past a list of points (read whole or through a
/// property of the point), is an error at the reference, not a silent
/// blank; one in range is none.
#[test]
fn d75_an_index_past_a_fixed_end_at_any_depth_is_an_error() {
    let setup = r#"<setup><math name="tt">((1,2),(3,4))</math><matrix name="M"><row>1 2</row><row>3 4</row></matrix><list name="tl" type="math">(1,2) (3,4)</list><list name="pl" type="point">(1,2) (3,4)</list></setup>"#;
    for (body, past) in [
        ("$tt[1][3]", true),
        ("$M[3]", true),
        ("$M[1][3]", true),
        ("$tl[2][3]", true),
        ("$pl[3]", true),
        ("$pl[3].coords[1]", true),
        ("$pl[2].xs[3]", true),
        ("$tt[1][2]", false),
        ("$M[2][2]", false),
        ("$tl[2][1]", false),
        ("$pl[2].xs[2]", false),
        // By its name too (#2674).
        ("$pl[2].z", true),
    ] {
        let doc = load(&format!(r#"{setup}<p name="p">{body}</p>"#)).unwrap();
        let errors: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code.starts_with("cells-") || d.code.starts_with("doenet-e"))
            .map(|d| d.message.clone())
            .collect();
        assert_eq!(errors.len(), usize::from(past), "{body}: {errors:?}");
        if past {
            assert!(
                errors[0].contains(&format!("'{body}'")),
                "{body}: {errors:?}"
            );
        }
    }
}

/// DIAGNOSTICS-2.7 (#3075): a reference in an attribute past an end the
/// DoenetML fixes (`bindValueTo="$l[5]"` of a list of three) is an error
/// where it is written, as among a list's children; one within is none.
#[test]
fn d75_a_binding_past_a_fixed_end_is_an_error_at_it() {
    let doc = load(
        r#"<list name="l" type="number">1 2 3</list><mathInput name="mp" bindValueTo="$l[5]"/><mathInput name="mi" bindValueTo="$l[2]"/>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-") || d.code.starts_with("doenet-e"))
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("'$l[5]'"), "{errors:?}");
}

/// ADR 0076 §5: a group the DoenetML guarantees holds one component stands
/// in as it, so a tag over an extend of it is judged by that component.
#[test]
fn adr_0076_a_group_of_one_stands_in_as_its_component() {
    let doc = load(
        r#"<group name="g"><number>3</number></group><math name="m" extend="$g"/>
           <group name="gg"><group><text>hi</text></group></group><text name="t" extend="$gg"/>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "m", "value"), 3.0);
    assert_eq!(text(&doc, "t"), "hi");
}

/// ADR 0064 §1, ADR 0076 step 8 in part: a `<math>` written as a tuple is
/// a math to an author, however the core holds it. A math extending it is
/// the math again, and a diagnostic names the `<math>` written.
#[test]
fn adr_0064_a_math_written_as_a_tuple_is_a_math() {
    let doc = load(
        r#"<math name="m">(1,2)</math><math name="e" extend="$m"/>
           <math name="m3">(1,2,3)</math><math name="e3" extend="$m3"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "e"), "(1, 2)");
    assert_eq!(text(&doc, "e3"), "(1, 2, 3)");
    // A text of it is the math shown (REFERENCES-2.2), as of any math.
    let doc = load(r#"<math name="m">(1,2)</math><text name="t" extend="$m"/>"#).unwrap();
    assert_eq!(text(&doc, "t"), "(1, 2)");
}

/// REFERENCES-2.2, ADR 0076 step 8 in part: a point, a vector and a math convert
/// among each other, entries to entries, and back: a drag of a point
/// made of a vector moves the vector.
#[test]
fn references_2_2_points_vectors_and_maths_convert_entries_to_entries() {
    let mut doc = load(
        r#"<graph>
             <point name="P">(1,2)</point><vector name="vP" extend="$P"/>
             <vector name="v" tail="(1,1)" displacement="(3,4)"/><point name="Pv" extend="$v"/>
             <math name="m2">(7,8)</math><vector name="vm" extend="$m2"/>
           </graph>
           <math name="mP" extend="$P"/><math name="mv" extend="$v"/>"#,
    )
    .unwrap();
    assert_eq!((v(&doc, "vP", "x"), v(&doc, "vP", "y")), (1.0, 2.0));
    assert_eq!((v(&doc, "Pv", "x"), v(&doc, "Pv", "y")), (3.0, 4.0));
    assert_eq!((v(&doc, "vm", "x"), v(&doc, "vm", "y")), (7.0, 8.0));
    assert_eq!(text(&doc, "mP"), "(1, 2)");
    assert_eq!(text(&doc, "mv"), "(3, 4)");
    move_point(&mut doc, "Pv", 9.0, 9.0);
    assert_eq!((v(&doc, "v", "x"), v(&doc, "v", "y")), (9.0, 9.0));
}

/// ADR 0064 §2: a text of a point shows the tuple its coordinates are, and
/// follows them.
#[test]
fn adr_0064_a_text_of_a_point_is_its_tuple() {
    let mut doc =
        load(r#"<graph><point name="P">(1,2)</point></graph><text name="t">$P</text>"#).unwrap();
    assert_eq!(text(&doc, "t"), "(1, 2)");
    move_point(&mut doc, "P", 5.0, 6.0);
    assert_eq!(text(&doc, "t"), "(5, 6)");
}

/// ADR 0064 §1: a `<math>` written as a tuple holds its entries; its
/// `value` and `expr` index them (NAMES-1.3).
#[test]
fn adr_0064_a_math_held_as_a_tuple_has_a_maths_value() {
    let doc = load(
        r#"<math name="m">(1,2,3)</math><p name="a">$m.value[2]</p>
           <math name="m2">(4,5)</math><p name="b">$m2.expr[2]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), "2");
    assert_eq!(text(&doc, "b"), "5");
}

/// ADR 0024, ADR 0064 §2: a reference child naming several cells presents
/// them whole. A prop that is its referent's own value (a point's
/// `coords`, a math held as a point's `value`) shows as the referent;
/// another pair of cells (a circle's `center`) as a point; an index still
/// names one cell.
#[test]
fn adr_0024_a_reference_child_of_several_cells_shows_them_all() {
    let mut doc = load(
        r#"<graph><point name="P">(1,2)</point><circle name="c" center="(3,4)" radius="1"/></graph>
           <math name="m">(1,2)</math><math name="m3">(1,2,3)</math>
           <p name="a">$P.coords</p><p name="b">$m.value</p><p name="d">$m3.value</p>
           <p name="e">$c.center</p><p name="g">$P.coords[2]</p>"#,
    )
    .unwrap();
    let shown = |doc: &Document, n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shown(&doc, "a"), "(1, 2)");
    assert_eq!(shown(&doc, "b"), "(1, 2)");
    assert_eq!(shown(&doc, "d"), "(1, 2, 3)");
    assert_eq!(shown(&doc, "e"), "(3, 4)");
    assert_eq!(shown(&doc, "g"), "2");
    move_point(&mut doc, "P", 5.0, 6.0);
    assert_eq!(shown(&doc, "a"), "(5, 6)");
}

/// A reference child naming a math's `value` shows the math, whose value
/// it is (the current core's `value` of a `<math>`), as the math shows:
/// `2 + 3` for `<math>2+3</math>`, whose value read as a number is 5.
#[test]
fn a_reference_child_of_a_maths_value_shows_the_math() {
    let doc = load(
        r#"<math name="s">x+1</math><math name="n">2+3</math><math name="t">(1,2,3)</math>
           <p name="a">$s.value</p><p name="b">$n.value</p><p name="c">$t.value</p>"#,
    )
    .unwrap();
    for name in ["s", "n", "t"] {
        let shown = text(&doc, name);
        let child = ["a", "b", "c"][["s", "n", "t"].iter().position(|n| *n == name).unwrap()];
        assert_eq!(text(&doc, child), shown, "{name}");
    }
    assert_eq!(text(&doc, "a"), "x + 1");
    assert_eq!(text(&doc, "c"), "(1, 2, 3)");
}

/// ADR 0064 §3, REFERENCES-2.2: the conversion table. A text is made from a
/// math, a number or a boolean, the value shown (a boolean as the word);
/// an angle from a math, a number or a text, its measure, and from
/// nothing else; a line is made into a math, its equation, and nothing
/// further. The refusals carry the principles' codes: `e0065` for an
/// unrelated pair, `e0062` for an input from a value, `e0063` for a
/// container (§5).
#[test]
fn adr_0064_the_conversion_table() {
    let doc = load(
        r#"<number name="n">3.5</number><math name="m">x+1</math><boolean name="b">true</boolean>
           <text name="tn" extend="$n"/><text name="tm" extend="$m"/><text name="tb" extend="$b"/>
           <text name="t">pi/2</text>
           <angle name="an" extend="$n"/><angle name="at" extend="$t"/>
           <line name="l" through="(0,0) (1,1)"/><math name="eq" extend="$l"/>
           <line name="l2" through="(0,1) (2,1)" variables="s t"/><math name="eq2" extend="$l2"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "tn"), "3.5");
    assert_eq!(text(&doc, "tm"), "x + 1");
    assert_eq!(text(&doc, "tb"), "true");
    assert_eq!(v(&doc, "an", "radians"), 3.5);
    assert!(close(v(&doc, "at", "radians"), std::f64::consts::FRAC_PI_2));
    assert_eq!(text(&doc, "eq"), "0 = -x + y");
    assert_eq!(text(&doc, "eq2"), "0 = 2 t - 2");
    for (src, code) in [
        (
            r#"<point name="P">(1,2)</point><angle name="a" extend="$P"/>"#,
            "doenet-e0065",
        ),
        (
            r#"<line name="l" through="(0,0) (1,1)"/><number name="n" extend="$l"/>"#,
            "doenet-e0065",
        ),
        (
            r#"<number name="n">3</number><mathInput name="mi" extend="$n"/>"#,
            "doenet-e0062",
        ),
        (
            r#"<p name="p">hi</p><math name="m" extend="$p"/>"#,
            "doenet-e0063",
        ),
    ] {
        assert_eq!(load_error(src).0, code, "{src}");
    }
    // An operand of another type in content is a blank with `w0203`.
    let doc = load(r#"<boolean name="b">true</boolean><math name="m">$b + 1</math>"#).unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-w0203"));
}

/// DIAGNOSTICS-1.2: every error shows as a box. A reference that names nothing is
/// replaced by its box; a tag with an attribute in error is followed by
/// one, as is a `<math>` that can't show it inside and the graph around
/// an object; content not shown (a `<setup>`, a hidden text, a case not
/// chosen) has it before its place; a box an `_error` stands for is not
/// repeated.
#[test]
fn diagnostics_1_2_every_error_shows_as_a_box() {
    use cells_core::BoxPlace::{After, Before, Instead};
    use cells_core::components::ComponentType as T;
    let cases: &[(&str, cells_core::BoxPlace, T)] = &[
        (r#"<p>a $zz b</p>"#, Instead, T::Number),
        (r#"<p>a <math foo="1">x</math> b</p>"#, After, T::Math),
        (r#"<p><math>$zz + 1</math></p>"#, After, T::Math),
        (r#"<graph><point x="$zz"/></graph>"#, After, T::Graph),
        (
            r#"<setup><number foo="2">1</number></setup>"#,
            Before,
            T::Setup,
        ),
        (r#"<p>a <text hide><foo/></text> b</p>"#, Before, T::Text),
        (
            r#"<boolean name="c">false</boolean><conditionalContent><case condition="$c"><p><foo/></p></case></conditionalContent>"#,
            Before,
            T::Case,
        ),
    ];
    for &(src, place, ty) in cases {
        let doc = load(src).unwrap();
        let boxes = doc.error_boxes();
        assert_eq!(boxes.len(), 1, "{src}: {boxes:?}");
        assert_eq!(boxes[0].place, place, "{src}");
        assert_eq!(doc.component_type(boxes[0].at), ty, "{src}");
        assert_eq!(
            doc.diagnostics()[boxes[0].diagnostic].kind,
            DiagnosticKind::Error
        );
    }
    // An `_error` in place is its own box.
    assert!(
        load(r#"<p>a <foo/> b</p>"#)
            .unwrap()
            .error_boxes()
            .is_empty()
    );
}

/// LISTS-2.8: an extend of a list with `type` written reads its added
/// children (REFERENCES-1.6) with that type, as if wrapped in the type's
/// tag; an extend of a list whose type is decided from its items, or a
/// `copy`, types its items and the added ones together, and a mix is
/// `doenet-e0076`.
#[test]
fn lists_2_8_an_extend_reads_its_added_children_with_its_sources_type() {
    for src in [
        r#"<list name="ml" type="math"><math>1</math></list><list name="e" extend="$ml"><point>(1,2)</point></list>"#,
        r#"<list name="a" type="math">1</list><list name="b" extend="$a"/><list name="e" extend="$b"><point>(1,2)</point></list>"#,
        r#"<list name="ml" type="math">1 2</list><list name="e" extend="$ml"><text>a</text></list>"#,
        // A copy's type is its source's too (COPIES-1.9, #4964).
        r#"<list name="ml" type="math"><math>1</math></list><list copy="$ml"><point>(1,2)</point></list>"#,
    ] {
        let doc = load(src).unwrap();
        let errors: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| d.message.clone())
            .collect();
        assert!(errors.is_empty(), "{src}: {errors:?}");
    }
    let src = r#"<list name="ml"><math>1</math><math>2</math></list><list extend="$ml"><point>(1,2)</point></list>"#;
    let (code, _) = load_error(src);
    assert_eq!(code, "doenet-e0076", "{src}");
}

/// LISTS-2.8, TYPES-2.5: an extend of a list whose `type` is written in
/// another letter case (`Math`) takes the type, with the one warning at the
/// source's `type`, none at the extend, which has none written.
#[test]
fn lists_2_8_an_extend_of_a_type_in_another_case_warns_once() {
    let doc = load(
        r#"<list name="ml" type="Math">1</list><list extend="$ml"><point>(1,2)</point></list>"#,
    )
    .unwrap();
    let warnings = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0197")
        .count();
    assert_eq!(warnings, 1, "{:?}", doc.diagnostics());
}

/// NAMES-2.1: an attribute resolves as if it were written in a child of its
/// tag, so a child of the tag with the name comes first; on a copy, only
/// the children written inside it, not its clones.
#[test]
fn names_2_1_an_attribute_sees_its_tags_children_first() {
    let doc = load(
        r#"<p name="q" hide="$h"><boolean name="h">true</boolean></p><boolean name="h">false</boolean>
           <boolean name="g">false</boolean><p name="orig">hi</p>
           <p name="c" copy="$orig" hide="$g"><boolean name="g">true</boolean></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code != "doenet-e0105"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.value("q", "hide"), Some(1.0));
    assert_eq!(doc.value("c", "hide"), Some(1.0));
}

/// NAMES-1.2: from outside, a name inside a component of the same name is
/// behind it; inside, the same-named child comes first.
#[test]
fn names_1_2_the_nearest_of_two_nested_names_wins() {
    let doc = load(
        r#"<group name="y"><number name="y">1</number><number>2</number></group><number name="a">$y.y</number>
           <p name="P"><number name="P">3</number><number name="b">$P</number></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code != "doenet-e0105"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.value("a", "value"), Some(1.0));
    assert_eq!(doc.value("b", "value"), Some(3.0));
}

/// NAMES-1.3 (#3078, decided on #2880): a computed index is rounded to an
/// integer, into a list, a point's coordinates and a repeat's iterations;
/// one that rounds below 1 names nothing.
#[test]
fn names_1_3_an_index_is_rounded() {
    let mut doc = load(
        r#"<list name="l">10 20 30</list><mathInput name="i" prefill="2.4"/>
           <number name="a">$l[$i]</number><number name="b">$l[$i+0.2]</number>
           <point name="P">(3,4)</point><number name="c">$P.coords[$i]</number>
           <repeat name="r" for="1 2 3" valueName="v"><number name="n">$v</number></repeat>
           <number name="d">$r[$i].n</number>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "a", "value"), 20.0);
    assert_eq!(v(&doc, "b", "value"), 30.0);
    assert_eq!(v(&doc, "c", "value"), 4.0);
    assert_eq!(v(&doc, "d", "value"), 2.0);
    type_into(&mut doc, "i", "1.5");
    let each = load(
        r#"<list name="l">10 20 30</list><repeat for="1 2" valueName="v" indexName="k"><number name="n">$l[$k+0.6]</number></repeat>
           <p name="p">$l[$k2-0.6]</p><number name="k2">2</number>"#,
    )
    .unwrap();
    assert!(
        !each
            .diagnostics()
            .iter()
            .any(|d| format!("{:?}", d.kind) == "Error"),
        "{:?}",
        each.diagnostics()
    );
    assert_eq!(v(&doc, "a", "value"), 20.0);
    type_into(&mut doc, "i", "0.4");
    assert!(v(&doc, "a", "value").is_nan());
}

/// An index written as a number that is no whole number is an error, not
/// rounded (DIAGNOSTICS-2.7, #3078, #4416); `2.0` is a whole number.
#[test]
fn a_written_index_that_is_no_whole_number_is_an_error() {
    let list = r#"<list name="l">10 20 30</list>"#;
    let several = r#"<answer name="a"><choiceInput name="ci" selectMultiple><choice credit="1">x</choice><choice>y</choice></choiceInput></answer>"#;
    let repeat =
        r#"<repeat name="r" for="1 2 3" valueName="v"><number name="n">$v</number></repeat>"#;
    for (source, reads) in [
        (list, "<p>$l[1.5]</p>"),
        (list, "<number>$l[1.5]</number>"),
        (list, r#"<number extend="$l[2.6]"/>"#),
        (r#"<point name="P">(3,4)</point>"#, "<p>$P[1.5]</p>"),
        (repeat, "<p>$r[1.5].n</p>"),
        (several, r#"<text extend="$a.currentResponses.ci[1.5]"/>"#),
        (several, "<p>$a.currentResponses.ci[1.5]</p>"),
    ] {
        let doc = load(&format!("{source}{reads}")).unwrap();
        let errors = (doc.diagnostics().iter())
            .filter(|d| format!("{:?}", d.kind) == "Error")
            .count();
        assert_eq!(errors, 1, "{reads}: {:?}", doc.diagnostics());
    }
    let doc = load(&format!(r#"{list}<number name="n">$l[2.0]</number>"#)).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(v(&doc, "n", "value"), 20.0);
}

/// REFERENCES-1.9 (#3015): an extend of an answer is the same answer, its
/// input a clone of the source's, so a submission through either is both
/// answers'; an attribute that decides how it grades is `doenet-e0083`, an
/// award written inside it `doenet-e0084`, and an appearance setting is
/// allowed.
#[test]
fn references_1_9_an_extend_of_an_answer_is_the_same_answer() {
    let mut doc = load(
        r#"<answer name="a1"><mathInput name="mi"/><award><when>$mi = x+y</when></award></answer>
           <answer extend="$a1" name="a2" showCorrectness="false"/>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Error)
    );
    type_into(&mut doc, "a2.mi", "x+y");
    let a2 = doc.resolve_path("a2").unwrap();
    doc.act(a2, "submitAnswer", &[]);
    assert_eq!(v(&doc, "a1", "creditAchieved"), 1.0);
    assert_eq!(v(&doc, "a2", "creditAchieved"), 1.0);
    let codes = |src: &str| -> Vec<String> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| d.code.to_string())
            .collect()
    };
    let a =
        r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>"#;
    assert_eq!(
        codes(&format!(r#"{a}<answer extend="$a" weight="2"/>"#)),
        ["doenet-e0083"]
    );
    assert_eq!(
        codes(&format!(
            r#"{a}<answer extend="$a"><award><when>$mi = y</when></award></answer>"#
        )),
        ["doenet-e0084"]
    );
}

/// CHOICES-1.5: over a repeat whose iterations hold several components,
/// the item is a record: a name after it (`$d.P`) names that component of
/// its iteration, from any depth in the body and through a group holding
/// the repeat, and follows a length the reader enters. Read whole it is
/// refused, not shown empty.
#[test]
fn choices_1_5_a_name_after_a_record_item_names_its_component() {
    let doc = load(
        r#"<repeat name="data" for="1 2" valueName="k"><point name="P">($k, 0)</point><text name="L">P$k</text></repeat>
           <p name="a"><repeat for="$data" valueName="d">$d.P.x</repeat></p>
           <p name="b"><repeat for="$data" valueName="d"><repeat for="5 6" valueName="z">[$d.L $z]</repeat></repeat></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), "1, 2");
    assert_eq!(text(&doc, "b"), "[P1 5], [P1 6], [P2 5], [P2 6]");
    let doc = load(
        r#"<setup><group name="g"><repeat for="1 2 3" valueName="k"><point name="P">($k, 0)</point><text name="L">P$k</text></repeat></group></setup>
           <p name="a"><repeat for="$g" valueName="d" indexName="i">[$i $d.L]</repeat></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), "[1 P1], [2 P2], [3 P3]");
    let mut doc = load(
        r#"<mathInput name="mi" prefill="2"><label>n</label></mathInput><repeatForSequence name="data" length="$mi" valueName="k"><number name="N">$k^2</number><text>x</text></repeatForSequence>
           <p name="a"><repeat for="$data" valueName="d">$d.N</repeat></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), "1, 4");
    assert!(
        doc.diagnostics().iter().all(|d| d.code != "doenet-i0054"),
        "an iteration's own position names something always"
    );
    type_into(&mut doc, "mi", "3");
    assert_eq!(text(&doc, "a"), "1, 4, 9");
    // Read whole, the item is its iteration's components (#3825).
    let doc = load(
        r#"<repeat name="data" for="1 2" valueName="k"><math>$k</math><text>a</text></repeat>
           <p name="a"><repeat for="$data" valueName="d">[$d]</repeat></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "a"), "[1a], [2a]");
}

/// CHOICES-1.5: over several references whose items hold several
/// components each, a name after the item must be declared by every kind
/// of item, with one type: an error at the reference otherwise, the
/// repeat still made, one iteration per item.
#[test]
fn choices_1_5_a_name_after_items_of_several_references_is_checked() {
    let doc = load(
        r#"<setup><group name="a"><point name="P">(1,2)</point><text>x</text></group><group name="b"><text name="P">y</text><text>z</text></group></setup>
           <repeat name="r" for="$a $b" valueName="d"><p>$d.P</p></repeat>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0094"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(v(&doc, "r", "numItems"), 2.0);
    let doc = load(
        r#"<setup><repeat name="t" for="1 2" valueName="k"><point name="P">($k,0)</point><text>z</text></repeat><group name="b"><text name="Q">y</text><text>z</text></group></setup>
           <repeat name="r" for="$t $b" valueName="d"><p>$d.P</p></repeat>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0093"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(v(&doc, "r", "numItems"), 3.0);
}

/// COPIES-1.4 (#4073): an answer inside a copied section is graded against
/// the copy's own input, and the original's against its own.
#[test]
fn copies_1_4_an_answer_in_a_copied_section_grades_its_own_input() {
    let mut doc = load(
        r#"<section name="s"><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></section>
           <section copy="$s" name="s2"/>"#,
    )
    .unwrap();
    type_into(&mut doc, "s2.a.mi", "x");
    let a = doc.resolve_path("s2.a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(v(&doc, "s2.a", "creditAchieved"), 1.0);
    assert_eq!(v(&doc, "s.a", "creditAchieved"), 0.0);
    type_into(&mut doc, "s.a.mi", "y");
    let a = doc.resolve_path("s.a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(v(&doc, "s.a", "creditAchieved"), 0.0);
    assert_eq!(v(&doc, "s2.a", "creditAchieved"), 1.0);
}

/// COPIES-1.4 (#3839): a conditional inside a copied section is the
/// copy's own, deciding its case from the copy's input.
#[test]
fn copies_1_4_a_conditional_in_a_copied_section_reads_its_own_input() {
    let mut doc = load(
        r#"<section name="s"><booleanInput name="b"/><p name="p"><conditionalContent><case condition="$b">yes</case><else>no</else></conditionalContent></p></section>
           <section copy="$s" name="s2"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "s.p"), "no");
    assert_eq!(text(&doc, "s2.p"), "no");
    set(&mut doc, "s.b", "value", 1.0);
    assert_eq!(text(&doc, "s.p"), "yes");
    assert_eq!(text(&doc, "s2.p"), "no");
    set(&mut doc, "s2.b", "value", 1.0);
    assert_eq!(text(&doc, "s2.p"), "yes");
}

/// REFERENCES-1.9 (#3839): an extend of what holds a conditional shows
/// the case its original shows; one whose cases hold an input shows that
/// input again, linked to its original's (ADR 0140 decision 3, #3868):
/// what is typed in either is in both.
#[test]
fn references_1_9_an_extend_of_what_holds_a_conditional() {
    let mut doc = load(
        r#"<booleanInput name="b"/><p name="p">G: <conditionalContent><case condition="$b">hi</case><else>bye</else></conditionalContent></p>
           <p extend="$p" name="q"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "G: bye");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "q"), "G: hi");
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/><group name="g"><conditionalContent condition="$b"><mathInput name="mi"/></conditionalContent></group>
           <p name="q">$g</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported" && d.message.contains("conditional")),
        "{:?}",
        doc.diagnostics()
    );
    type_into(&mut doc, "q.mi", "5");
    assert_eq!((text(&doc, "g"), text(&doc, "q")), ("5".into(), "5".into()));
    type_into(&mut doc, "g.mi", "7");
    assert_eq!((text(&doc, "g"), text(&doc, "q")), ("7".into(), "7".into()));
}

/// REFERENCES-1.2 (#3868): a bare `$g` written in a case shows the group
/// again, as it does outside one.
#[test]
fn references_1_2_a_bare_group_reference_in_a_case_shows_it() {
    let mut doc = load(
        r#"<p name="a"><group name="g">Hello $n</group></p><number name="n">1</number>
           <booleanInput name="b"/>
           <p name="q"><conditionalContent condition="$b">$g</conditionalContent></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error)
    );
    assert_eq!(text(&doc, "q"), "");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "q"), "Hello 1");
}

/// REFERENCES-1.9 (#3868): an extend of a graph holding a collect gathers
/// what the original's collect does, and its collect's `fixed` follows
/// the reference written on the original's.
#[test]
fn references_1_9_an_extend_of_a_graph_holding_a_collect() {
    let mut doc = load(
        r#"<booleanInput name="f"/>
           <graph name="g1"><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
           <graph name="g2"><collect componentType="point" from="$g1" fixed="$f" name="c"/></graph>
           <graph extend="$g2" name="g3"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error)
    );
    assert_eq!(v(&doc, "g3.c[2]", "x"), 3.0);
    assert_eq!(v(&doc, "g3.c", "fixed"), 0.0);
    set(&mut doc, "f", "value", 1.0);
    assert_eq!(v(&doc, "g3.c", "fixed"), 1.0);
    move_point(&mut doc, "A", 5.0, 6.0);
    assert_eq!(v(&doc, "g3.c[1]", "x"), 5.0);
}

/// COPIES-1.1 (#3015): a copy of an answer is a new answer, its input its
/// own: each grades what is submitted to it alone.
#[test]
fn copies_1_1_a_copy_of_an_answer_grades_on_its_own() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer copy="$a" name="b"/>"#,
    )
    .unwrap();
    type_into(&mut doc, "b.mi", "x");
    let b = doc.resolve_path("b").unwrap();
    doc.act(b, "submitAnswer", &[]);
    assert_eq!(v(&doc, "b", "creditAchieved"), 1.0);
    assert_eq!(v(&doc, "a", "creditAchieved"), 0.0);
    type_into(&mut doc, "a.mi", "y");
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(v(&doc, "a", "creditAchieved"), 0.0);
    assert_eq!(v(&doc, "b", "creditAchieved"), 1.0);
}

/// REFERENCES-1.9: an extend of a repeat is the repeat again, rebuilt
/// where it stands: it shows the same iterations, takes presentation
/// settings, and refuses what would make other iterations (`for`: e0056;
/// content: e0057).
#[test]
fn references_1_9_an_extend_of_a_repeat() {
    let doc = load(
        r#"<repeat name="r" for="1 2 3" valueName="v"><number>$v^2</number></repeat>
           <p name="p"><repeat extend="$r" displayWithCommas="false"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "149");
    for (src, code) in [
        (
            r#"<repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat><repeat extend="$r" for="3 4"/>"#,
            "doenet-e0056",
        ),
        (
            r#"<repeat name="r" for="1 2" valueName="v">$v</repeat><repeat extend="$r"><math>9</math></repeat>"#,
            "doenet-e0057",
        ),
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics().iter().any(|d| d.code == code),
            "{src}: {:?}",
            doc.diagnostics()
        );
    }
}

/// REPEATS-2.1: over several references to components of one object type,
/// the item is that type, each prop the one of the iteration's component.
#[test]
fn repeats_2_1_an_item_over_points_is_each_point() {
    let doc = load(
        r#"<setup><point name="A">(1,2)</point><point name="B">(3,4)</point></setup>
           <p name="p"><repeat for="$A $B" valueName="v" indexName="i">$i:$v.y</repeat></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1:2, 2:4");
}

/// REFERENCES-1.9 (ADR 0128): an extend of a repeat, and a bare `$r`, show
/// the repeat's own iterations: the same draws, and a write through the
/// extend's iteration is the repeat's.
#[test]
fn references_1_9_a_linked_rebuild_is_the_repeats_iterations() {
    let doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><selectRandomNumbers from="1" to="1000"/></repeat>
           <p name="a">$r</p><p name="b"><repeat extend="$r"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), text(&doc, "b"));
    assert_eq!(
        text(&doc, "a"),
        doc.rendered_text(doc.resolve_path("r").unwrap())
    );
    let mut doc = load(
        r#"<p name="p"><repeatForSequence name="r" from="1" to="3"><math>x</math></repeatForSequence></p>
           <p name="q" extend="$p"/><mathInput name="mi" bindValueTo="$q.r[3]"><label>m</label></mathInput>"#,
    )
    .unwrap();
    type_into(&mut doc, "mi", "30");
    assert_eq!(text(&doc, "p"), "x, x, 30");
    assert_eq!(text(&doc, "q"), "x, x, 30");
}

/// The codes of `src`'s errors, and what `p` shows.
fn errors_and_shown(src: &str) -> (Vec<&'static str>, String) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    (codes, text(&doc, "p"))
}

/// DIAGNOSTICS-2.7: a literal index past an end the DoenetML fixes, or into
/// an entry that is one value, is one error at each reference, wherever it
/// is read; one a value may reach is not.
#[test]
fn a_literal_index_that_names_nothing_is_an_error_wherever_it_is_read() {
    let list = r#"<list name="l" type="number">1 2</list><number name="i">6</number>"#;
    for (read, codes, shown) in [
        (
            "<boolean>$l[6] = 1</boolean>",
            vec!["cells-no-entry"],
            "false",
        ),
        ("<math>$l[6]+1</math>", vec!["cells-no-entry"], "＿ + 1"),
        ("$l[2][1]", vec!["cells-no-entry"], "＿"),
        ("<boolean>$l[$i] = 1</boolean>", vec![], "false"),
        ("<boolean>$l[2] = 2</boolean>", vec![], "true"),
    ] {
        let got = errors_and_shown(&format!(r#"{list}<p name="p">{read}</p>"#));
        assert_eq!(got, (codes, shown.to_string()), "{read}");
    }
    let iterates = r#"<setup><function name="f">2x</function><functionIterates name="fi" function="$f" initialValue="1" numIterates="3"/></setup><p name="p">$fi[3] $fi[4]</p>"#;
    assert_eq!(
        errors_and_shown(iterates),
        (vec!["cells-no-entry"], "8 ＿".to_string())
    );
    // One number per entry of the math's list, so three are there.
    let sampler = r#"<setup><list name="g"><math>(2,3,4)</math></list><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="$g[1].list" numDraws="9"/></setup><p name="p">$s[3]</p>"#;
    assert_eq!(errors_and_shown(sampler), (vec![], "4".to_string()));
}

/// DIAGNOSTICS-2.8: a number attribute that holds none, and a one-value
/// math attribute with a comma, are as if not written.
#[test]
fn an_attribute_value_that_cant_be_read_is_as_if_not_written() {
    for (src, code, shown) in [
        (
            r#"<answer name="a" weight="x">y</answer><p name="p">$a.weight</p>"#,
            "doenet-i0051",
            "1",
        ),
        (
            r#"<answer name="a" maxNumAttempts="x">y</answer><p name="p">$a.maxNumAttempts</p>"#,
            "doenet-i0051",
            "∞",
        ),
        (
            r#"<point name="a" coords="3, 4"/><p name="p">$a</p>"#,
            "doenet-e0098",
            "(0, 0)",
        ),
        (
            r#"<mathInput name="a" prefill="1, 2"/><p name="p">$a</p>"#,
            "doenet-e0098",
            "＿",
        ),
    ] {
        assert_eq!(
            errors_and_shown(src),
            (vec![code], shown.to_string()),
            "{src}"
        );
    }
}

/// DIAGNOSTICS-2.7: a copy of what names nothing has the reference's error
/// alone, and a list of it no entries.
#[test]
fn what_is_made_from_nothing_has_one_error() {
    for (src, shown) in [
        (r#"<p name="p"><math copy="$nothing"/></p>"#, "＿"),
        (
            r#"<list name="l" extend="$nothing"/><p name="p">$l.numItems</p>"#,
            "0",
        ),
    ] {
        assert_eq!(
            errors_and_shown(src),
            (vec!["doenet-e0104"], shown.to_string()),
            "{src}"
        );
    }
}

/// REFERENCES-1.11: an input in a group a tag reads the values of is an
/// error at the input, and the rest is read.
#[test]
fn an_input_in_a_group_read_as_values_is_an_error_at_it() {
    for tag in ["tally", "count"] {
        let src = format!(
            r#"<{tag} name="t"><group><mathInput/> <math>4</math></group></{tag}><p name="p">$t</p>"#
        );
        assert_eq!(
            errors_and_shown(&src),
            (vec!["doenet-e0100"], "1".to_string())
        );
    }
}

/// NAMES-1.7: a loop through an index is marked at the reference and at
/// the index.
#[test]
fn a_cycle_through_an_index_is_marked_at_the_references() {
    for (src, n) in [
        (
            r#"<list name="l" type="number">1 2 3</list><p name="p"><number name="i">$l[$i]</number></p>"#,
            2,
        ),
        (
            r#"<p name="p"><sequence name="a" from="1" to="5" exclude="$a[1]"/></p>"#,
            1,
        ),
    ] {
        let (codes, _) = errors_and_shown(src);
        assert_eq!(codes, vec!["doenet-e0005"; n], "{src}");
    }
}

/// DIAGNOSTICS-2.7: a literal index past what a collect gathers is an
/// error where its source says how many; not where a repeat decides it, or
/// where it holds items the collect doesn't gather yet (#3849, #3846).
#[test]
fn a_literal_index_past_a_collect_is_an_error() {
    for (from, codes) in [
        ("<math>1</math><math>2</math>", vec!["cells-no-entry"]),
        (
            r#"<math>1</math><repeat for="1 2"><math>2</math></repeat>"#,
            vec![],
        ),
        ("<math>1</math><cumulativeSum>1 2</cumulativeSum>", vec![]),
    ] {
        let src = format!(
            r#"<group name="g">{from}</group><collect name="c" from="$g" componentType="math"/><p name="p">$c[4]</p>"#
        );
        assert_eq!(errors_and_shown(&src), (codes, "＿".to_string()), "{from}");
    }
}

/// DIAGNOSTICS-2.1: a table's part, a table or a short description where
/// no parent uses it is a warning; one in a `<setup>`, one made by a
/// repeat or a select where it is used, and a matrix's row are not.
#[test]
fn a_misplaced_table_part_or_description_is_a_warning() {
    let warnings = |src: &str| -> Vec<String> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| matches!(d.code, "doenet-w0107" | "doenet-w0266"))
            .map(|d| d.code.to_string())
            .collect()
    };
    for src in [
        "<p>x <cell>A</cell></p>",
        "<row><cell>D</cell></row>",
        "<p>a <tabular><row><cell>1</cell></row></tabular></p>",
        "<tabular><row>loose <cell>A</cell></row></tabular>",
        "<tabular><column><cell>X</cell></column></tabular>",
        "<section><shortDescription>s</shortDescription></section>",
    ] {
        assert_eq!(warnings(src).len(), 1, "{src}");
    }
    for src in [
        "<setup><row><cell>D</cell></row></setup>",
        "<matrix><row>1 2</row></matrix>",
        r#"<tabular><repeat for="1 2" valueName="v"><row><cell>$v</cell></row></repeat></tabular>"#,
        r#"<tabular><select><option><row><cell>1</cell></row></option></select></tabular>"#,
        "<tabular><shuffle><row><cell>1</cell></row><row><cell>2</cell></row></shuffle></tabular>",
        "<mathInput><shortDescription>s</shortDescription></mathInput>",
    ] {
        assert_eq!(warnings(src), Vec::<String>::new(), "{src}");
    }
}

/// DIAGNOSTICS-2.8: what a graph writes that can't all be as written, and
/// an attribute of one value written empty, are each a diagnostic.
#[test]
fn a_graph_setting_ignored_and_an_empty_style_setting_are_told() {
    for (src, codes) in [
        (
            r#"<graph xMin="5" xMax="-5"/>"#,
            vec!["cells-graph-bounds-cross"],
        ),
        (r#"<graph xMin="20"/>"#, vec!["cells-graph-bounds-cross"]),
        (r#"<graph xMin="-20" yMax="3"/>"#, vec![]),
        (
            r#"<graph size="small" width="500px"/>"#,
            vec!["cells-attribute-ignored"],
        ),
        (
            r#"<graph fixed fixAxes="false"/>"#,
            vec!["cells-attribute-ignored"],
        ),
        (
            r#"<graph identicalAxisScales aspectRatio="2" xMin="0" xMax="10" yMin="0" yMax="10"/>"#,
            vec!["cells-attribute-ignored"],
        ),
        (
            r#"<graph identicalAxisScales aspectRatio="2" xMin="0" xMax="20" yMin="0" yMax="10"/>"#,
            vec![],
        ),
        (
            r#"<graph><text anchor="(3,4)" positionFromAnchor="bogus">a</text></graph>"#,
            vec!["cells-bad-keyword"],
        ),
        (
            r#"<graph><text anchor="(3,4)" positionFromAnchor="upperRight">a</text></graph>"#,
            vec![],
        ),
        (
            r#"<graph><point styleNumber="" markerSize="">(1,2)</point></graph>"#,
            vec!["doenet-e0072", "doenet-e0072"],
        ),
    ] {
        let doc = load(src).unwrap();
        let found: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind != DiagnosticKind::Accessibility)
            .map(|d| d.code)
            .collect();
        assert_eq!(found, codes, "{src}");
    }
}

/// DIAGNOSTICS-1.3, VALUES-1.4, #4164: what a reader never meets, or a copy
/// named by its source, isn't reported; each boolean read as a number is
/// warned about; and an equation with no variable left is no line.
#[test]
fn unnamed_components_booleans_as_numbers_and_empty_equations_are_told() {
    for (src, codes) in [
        (r#"<graph/>"#, vec!["doenet-a0001"]),
        (r#"<setup><graph/><answer>x</answer></setup>"#, vec![]),
        (
            r#"<p hide><textInput/></p><textInput hide="false"/>"#,
            vec!["doenet-a0003"],
        ),
        (
            r#"<graph name="g"><shortDescription>A</shortDescription></graph><graph name="h" extend="$g"/><graph copy="$h"/>"#,
            vec![],
        ),
        (
            r#"<graph name="g" decorative/><graph extend="$g"/><graph extend="$g" decorative="false"/>"#,
            vec!["doenet-a0001"],
        ),
        (
            r#"<boolean name="a">true</boolean><boolean>$a$a = true</boolean>"#,
            vec!["doenet-w0203", "doenet-w0203"],
        ),
        (
            r#"<graph decorative><line>1 = 2</line><line>x = x</line><line>y = x</line></graph>"#,
            vec!["doenet-w0004", "doenet-w0004"],
        ),
    ] {
        let doc = load(src).unwrap();
        let found: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(found, codes, "{src}");
    }
}

/// A sequence's literal parameter that is no value of its is an error at
/// it, a blank one a warning, and the sequence is made as if it weren't
/// written (`sequence.invalid`, DIAGNOSTICS-2.8, #3798).
#[test]
fn a_sequences_invalid_parameters_are_told_and_not_read() {
    const EMPTY: &str = "doenet-e0072";
    const VALUE: &str = "cells-bad-attribute-value";
    const NUMBER: &str = "doenet-i0051";
    for (src, codes, shown) in [
        (r#"<sequence name="s" length="-0.4"/>"#, vec![], ""),
        (
            r#"<sequence name="s" length="-1"/>"#,
            vec![VALUE],
            "1, 2, 3, 4, 5, 6, 7, 8, 9, 10",
        ),
        (r#"<sequence name="s" to="2+1"/>"#, vec![], "1, 2, 3"),
        (
            r#"<sequence name="s" to="y" length="2"/>"#,
            vec![NUMBER],
            "1, 2",
        ),
        (
            r#"<sequence name="s" type="letters" from="1" length="3"/>"#,
            vec![VALUE],
            "a, b, c",
        ),
        (
            r#"<sequence name="s" type="math" from="x" step="y" length="3"/>"#,
            vec![],
            "x, x + y, x + 2 y",
        ),
        (
            r#"<number name="n"/><sequence name="s" from="$n" to=" " length="3"/>"#,
            vec![EMPTY, EMPTY],
            "1, 2, 3",
        ),
        // Not blank: it holds a value.
        (
            r#"<number name="n">4</number><sequence name="s" to="$n"/>"#,
            vec![],
            "1, 2, 3, 4",
        ),
    ] {
        let doc = load(&format!(r#"{src}<p name="t">$s</p>"#)).unwrap();
        let found: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(found, codes, "{src}");
        assert_eq!(text(&doc, "t"), shown, "{src}");
    }
}

/// An error at a reference or a sort quotes what the author wrote: a
/// function reference whole, what an index can't select in, and the group
/// a sort can't compare (DIAGNOSTICS-2.7, #3045).
#[test]
fn an_error_quotes_what_the_author_wrote() {
    const SECTION: &str = r#"<section name="sec"><math>a</math><p name="q">b</p></section>"#;
    const OPTION: &str = r#"<select name="s"><option name="o"><math>a</math></option></select>"#;
    const GROUP: &str = r#"<setup><group name="g"><math>3</math><text>4</text></group></setup>"#;
    for (before, src, code, quotes) in [
        ("", "<p>$$f(2)</p>", "doenet-e0104", vec!["`$$f(2)`"]),
        (
            "<math name=\"m\">2</math>",
            "<p>$$f($m, 3)</p>",
            "doenet-e0104",
            vec!["`$$f($m, 3)`"],
        ),
        (
            "",
            r#"<evaluate function="$f" input="2"/>"#,
            "doenet-e0104",
            vec!["'$f'"],
        ),
        (
            SECTION,
            "<p>$sec[2]</p>",
            "doenet-w0180",
            vec!["`$sec[2]`", "`<section>`"],
        ),
        (
            SECTION,
            "<p>$sec.q[1]</p>",
            "doenet-w0180",
            vec!["`$sec.q[1]`", "`<p>`"],
        ),
        (
            OPTION,
            "<p>$o[1]</p>",
            "doenet-w0180",
            vec!["`$o[1]`", "`<option>`"],
        ),
        (
            GROUP,
            "<sort>$g</sort>",
            "doenet-e0077",
            vec!["`<sort>`", "`<group>` of 2 components", "\"math\""],
        ),
        (
            GROUP,
            "<sortIndices>$g</sortIndices>",
            "doenet-e0077",
            vec!["`<sortIndices>`", "`<group>` of 2 components"],
        ),
    ] {
        let doc = load(&format!("{before}{src}")).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == DiagnosticKind::Error)
            .collect();
        assert!(!errors.is_empty(), "{src}");
        assert_eq!(errors[0].code, code, "{src}: {}", errors[0].message);
        for quote in quotes {
            assert!(
                errors[0].message.contains(quote),
                "{src}: {}",
                errors[0].message
            );
        }
    }
}

/// A reference read where one value is that names a component with none is
/// a warning at it, and what reads it is made with the blank (VALUES-1.4,
/// REFERENCES-1.3, #3163); a list, an operator over several, an action,
/// and a conditional with a value in one of its cases refuse it.
#[test]
fn a_component_with_no_value_read_as_one_is_a_blank_with_a_warning() {
    const MIX: &str = "doenet-w0203";
    const SETUP: &str = r#"<setup><circle name="c"/><p name="q">a</p>
        <list name="l"><group><math>1</math><math>x</math></group></list>
        <group name="g"><math>1</math><math>x</math></group>
        <conditionalContent name="cc"><case condition="$b"><circle/></case><else><math>2</math></else></conditionalContent></setup>
        <boolean name="b">true</boolean>"#;
    for (src, codes) in [
        ("<math>($l)</math>", vec![MIX]),
        ("<math>2$c + 1</math>", vec![MIX]),
        ("<number>$l + 1</number>", vec![MIX]),
        ("<math>$c + $q</math>", vec![MIX, MIX]),
        (r#"<point xs="$l"/>"#, vec![MIX]),
        (r#"<point x="$g" y="2"/>"#, vec![MIX]),
        ("<sum>$l</sum>", vec!["cells-no-default-prop"]),
        ("<number>$cc</number>", vec!["cells-no-default-prop"]),
    ] {
        let doc = load(&format!("{SETUP}{src}")).unwrap();
        let found: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(found, codes, "{src}");
    }
}

/// A point written in a number is left out, with a warning at the number,
/// and its name is still reached; so a copy with one written in it keeps
/// its source's value (DIAGNOSTICS-2.1, #3163). A reference to a
/// description in a paragraph is a warning at the reference, and none in a
/// graph, which takes it (#4128).
#[test]
fn a_child_a_tag_leaves_out_is_a_warning() {
    for (src, codes) in [
        (
            r#"<number>2<point>(1,2)</point></number>"#,
            vec!["doenet-w0107"],
        ),
        (
            r#"<number name="n">2</number><number copy="$n"><point/></number>"#,
            vec!["doenet-w0107"],
        ),
        (
            r#"<number>2<point name="P"/></number><p>$P</p>"#,
            vec!["doenet-w0107"],
        ),
        (
            r#"<setup><description name="d"><p>a</p></description></setup><p>b $d</p>"#,
            vec!["doenet-w0107"],
        ),
        (
            r#"<setup><description name="d"><p>a</p></description></setup><graph decorative>$d</graph>"#,
            vec![],
        ),
    ] {
        let doc = load(src).unwrap();
        let found: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(found, codes, "{src}");
    }
}

/// The error box of a function reference that names nothing is in its
/// place, not beside a blank (DIAGNOSTICS-1.2, #3163).
#[test]
fn a_function_reference_that_names_nothing_is_its_error_box() {
    let doc = load("<p>$$f(2)</p>").unwrap();
    let places: Vec<_> = doc.error_boxes().iter().map(|b| b.place).collect();
    assert_eq!(places, [cells_core::BoxPlace::Instead]);
}

/// An item in error is a blank in the list it is written in, which has the
/// type of the rest (DIAGNOSTICS-2.5, #3163), a repeat that would make a
/// list of lists among them (LISTS-2.11).
#[test]
fn an_item_in_error_is_a_blank_in_its_list() {
    const REPEATS: &str = r#"<repeat for="1 2"><repeat for="3 4" valueName="j"><number>$j</number></repeat></repeat>"#;
    for (items, shown) in [
        ("<foo/>", "＿"),
        ("1 <foo/> 2", "1, ＿, 2"),
        ("<text>x</text><foo/><text>a</text>", "x, ＿, a"),
        (REPEATS, "＿"),
        (&format!("<math>1</math>{REPEATS}"), "1, ＿"),
    ] {
        let doc = load(&format!(
            r#"<list name="l">{items}</list><text name="t">$l</text>"#
        ))
        .unwrap();
        let errors = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Error);
        assert_eq!(errors.count(), 1, "{items}: {:?}", doc.diagnostics());
        assert_eq!(text(&doc, "t"), shown, "{items}");
    }
}

/// What does nothing where it is written is a warning (DIAGNOSTICS-2.1,
/// DIAGNOSTICS-2.8): a style no division reads (#4196, #4197), a collect
/// that can gather nothing (#3887), and a place on a tabular's row or cell
/// (#4037). None where something reads it, or could be gathered.
#[test]
fn what_does_nothing_where_it_is_written_is_a_warning() {
    for (src, codes) in [
        (
            r#"<p><stylePalette palette="okabeIto"/>a</p>"#,
            vec!["doenet-w0107"],
        ),
        (
            r#"<p><setup><styleDefinition styleNumber="2"/></setup>a</p>"#,
            vec!["doenet-w0107"],
        ),
        (
            r#"<setup><stylePalette palette="okabeIto"/></setup><section><group><styleDefinition styleNumber="2" lineColor="red"/></group></section>"#,
            vec![],
        ),
        (
            r#"<p name="q"><math>1</math></p><collect from="$q" componentType="point"/>"#,
            vec!["cells-collect-gathers-nothing"],
        ),
        (
            r#"<p name="q"><math>1</math></p><collect from="$q" componentType="math" maxNumber="0"/>"#,
            vec!["cells-collect-gathers-nothing"],
        ),
        (
            r#"<math name="m">1</math><p name="q">$m</p><collect from="$q" componentType="point"/>"#,
            vec![],
        ),
        (
            r#"<tabular><row rowNum="5"><cell colNum="3">A</cell></row></tabular>"#,
            vec!["cells-attribute-ignored"; 2],
        ),
        (
            r#"<spreadsheet><row rowNum="2"><cell colNum="3">1</cell></row></spreadsheet>"#,
            vec![],
        ),
    ] {
        let doc = load(src).unwrap();
        let found: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(found, codes, "{src}");
    }
}

/// A `type` in another case is applied with a warning (TYPES-2.5, #4567);
/// a quoted text compared with a text keeps its quotes, with an info
/// (#4370); and content the attributes of a point cover is a warning, or an
/// info where an input decides it (VALUES-2.6, #4608).
#[test]
fn what_is_read_otherwise_than_it_looks_is_said() {
    use DiagnosticKind::{Info, Warning};
    const INPUT: &str = r#"<mathInput name="i" prefill="1"/><math name="m">$i</math>"#;
    const TEXT: &str = r#"<setup><text name="u">ab</text><text name="v">"ab"</text></setup>"#;
    for (src, said) in [
        (
            r#"<sequence type="LETTERS" from="a" to="c"/>"#.to_string(),
            vec![(Warning, "doenet-w0197")],
        ),
        (
            r#"<sort type="Text">b a</sort>"#.to_string(),
            vec![(Warning, "doenet-w0197")],
        ),
        (r#"<sort type="text">b a</sort>"#.to_string(), vec![]),
        (
            format!(r#"{TEXT}<boolean>$u = "ab"</boolean>"#),
            vec![(Info, "cells-quotes-compared")],
        ),
        (
            format!(r#"{TEXT}<boolean>'ab' != $v</boolean>"#),
            vec![(Info, "cells-quotes-compared")],
        ),
        (format!(r#"{TEXT}<boolean>$v = "ab"</boolean>"#), vec![]),
        (format!(r#"{TEXT}<boolean>$u = ab</boolean>"#), vec![]),
        (
            format!(r#"{INPUT}<point x="3" y="4">$m</point>"#),
            vec![(Info, "doenet-w0202")],
        ),
        (
            format!(r#"{INPUT}<point x="3" y="4">(1,2)</point>"#),
            vec![(Warning, "doenet-w0202")],
        ),
    ] {
        let doc = load(&src).unwrap();
        let found: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind != DiagnosticKind::Accessibility)
            .map(|d| (d.kind, d.code))
            .collect();
        assert_eq!(found, said, "{src}");
    }
}

/// What the DoenetML alone shows does nothing where it is written is a
/// warning: an attribute at it (DIAGNOSTICS-2.8), a child at the tag that
/// holds it (DIAGNOSTICS-2.1); and what is read gives none.
/// What is written on purpose is no mistake: an ion's charge, a leading
/// superscript (#4323, #4366), and a constraint in a copy of a list of
/// points (#4632).
#[test]
fn what_is_written_on_purpose_is_no_warning() {
    for src in [
        "<p><math>Na^+</math><math>Ca^(++)</math><math>SO_4^(2-)</math><math>^14C</math></p>",
        r#"<graph><list type="point" name="l">(1.2,3.4) (5.1,6.2)</list><list copy="$l"><constrainToGrid/></list><list copyWithState="$l"><constrainToGrid/></list></graph>"#,
        // Widths take either separator (#4688).
        r#"<sideBySide widths="30%, 70%"><p>a</p><p>b</p></sideBySide>"#,
    ] {
        let doc = load(src).unwrap();
        let codes: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind != DiagnosticKind::Accessibility)
            .map(|d| d.code)
            .collect();
        assert!(codes.is_empty(), "{src}: {codes:?}");
    }
}

/// What a reader's entry or an empty list makes a blank is an info from the
/// load on (ADR 0013): an index into what has as many as an input says,
/// through what a repeat is for (#4642), and an empty list of any making in
/// brackets (#3847, #4577).
#[test]
fn a_blank_the_document_can_come_to_is_an_info() {
    const N: &str = r#"<mathInput name="n" prefill="3"><label>n</label></mathInput>"#;
    for (src, codes) in [
        (
            format!(
                r#"{N}<setup><function name="f">2x</function><functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/></setup><p>$fi[4]</p>"#
            ),
            // And the count a reader enters, at `numIterates` (#5180).
            vec!["cells-setting-default", "doenet-i0054"],
        ),
        (
            format!(
                r#"{N}<setup><sequence name="s" length="$n"/></setup><p><repeat name="r" for="$s" valueName="k"><point name="pt">($k, 1)</point></repeat></p><p><repeat name="r2" for="$r" valueName="q"><point name="pt">($q.x, 2)</point></repeat></p><p>$r2[2].pt</p>"#
            ),
            vec!["doenet-i0054"],
        ),
        // The first of a repeat for the same list as the one it is read in.
        (
            format!(
                r#"{N}<setup><sequence name="s" length="$n"/></setup><p><repeat name="r" for="$s" valueName="k"><math name="m">$k</math></repeat></p><p><repeat for="$s" valueName="k"><math>$r[1].m+$k</math></repeat></p>"#
            ),
            vec![],
        ),
        (
            r#"<setup><group name="g"/><collect name="c" from="$g" componentType="math"/><sort name="so"/><shuffle name="sh"/></setup><p><math>($c)</math><math>($so)</math><math>[$sh]</math><math>{$so}</math><math>($so, 7)</math></p>"#.into(),
            vec!["doenet-i0064"; 3],
        ),
    ] {
        let doc = load(&src).unwrap();
        let found: Vec<_> = (doc.diagnostics().iter())
            // The info at a count a reader enters is DIAGNOSTICS-2.9's.
            .filter(|d| d.code != "cells-collect-gathers-nothing")
            .filter(|d| d.code != "cells-parameter-may-empty")
            .map(|d| d.code)
            .collect();
        assert_eq!(found, codes, "{src}");
    }
}

/// Brackets that don't balance are ignored in every list written as text,
/// which is said once, whatever they leave unreadable (LISTS-1.6, #4691).
#[test]
fn unbalanced_brackets_are_said_once() {
    for (src, code, kind) in [
        ("<sum>1 2)</sum>", "doenet-i0058", "Warning"),
        ("<and>true (false</and>", "doenet-i0058", "Warning"),
        ("<count>1 (2</count>", "doenet-i0058", "Warning"),
        ("<list>1 (2</list>", "doenet-i0058", "Warning"),
        ("<sort>3 (1</sort>", "doenet-i0058", "Warning"),
        ("<shuffle>3 (1</shuffle>", "doenet-i0058", "Warning"),
        (r#"<sort type="text">b) a</sort>"#, "doenet-i0058", "Info"),
        (
            r#"<graph decorative><curve through="(0,0) (1,1)"><bezierControls>(1,1) (2,2</bezierControls></curve></graph>"#,
            "doenet-i0058",
            "Warning",
        ),
        (
            r#"<function minima="(1, 2) (3, 4"/>"#,
            "cells-bad-attribute-value",
            "Error",
        ),
    ] {
        let doc = load(src).unwrap();
        let found: Vec<_> = (doc.diagnostics().iter())
            .map(|d| (d.code, format!("{:?}", d.kind)))
            .collect();
        assert_eq!(found, [(code, kind.to_string())], "{src}");
    }
    for src in ["<sum>1 (2)</sum>", "<list>(1, 2] [3, 4)</list>"] {
        assert!(load(src).unwrap().diagnostics().is_empty(), "{src}");
    }
}

/// An item of a tally that equals no category is an info where every item is
/// written there, as text or as a tag's (#4180), a number with no value
/// among them.
#[test]
fn a_tally_s_item_outside_its_categories_is_an_info() {
    for (items, outside) in [
        ("<number>1</number><number>x</number>", true),
        ("<number>1</number><number>3</number>", true),
        ("<number>1</number><number>4/2</number>", false),
        ("1 2 1", false),
        ("1 5", true),
        ("<math>x</math><number>1</number>", true),
    ] {
        let doc = load(&format!(r#"<tally categories="1 2">{items}</tally>"#)).unwrap();
        let found = doc.diagnostics().iter().any(|d| d.code == "doenet-i0050");
        assert_eq!(found, outside, "{items}: {:?}", doc.diagnostics());
    }
    // A number with no value is NaN, which equals nothing, a category NaN
    // included, so it is outside them (#4342).
    let doc = load(r#"<tally categories="NaN 1"><number>x</number><number>1</number></tally>"#);
    let codes: Vec<_> = doc.unwrap().diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-i0050"]);
    // As a text, a number is its value's, not what is written.
    let doc = load(r#"<tally type="text" categories="0.5"><number>1/2</number></tally>"#).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

/// A `callAction`'s target that is a property is quoted as written (#4573).
#[test]
fn a_target_that_is_a_property_is_quoted() {
    let doc = load(
        r#"<point name="p">(1,2)</point><callAction target="$p.xs[1]" actionName="movePoint"><label>X</label></callAction>"#,
    )
    .unwrap();
    assert!(
        (doc.diagnostics().iter()).any(|d| d.message.contains(r#"target="$p.xs[1]""#)),
        "{:?}",
        doc.diagnostics()
    );
}

/// A literal index past an end the DoenetML fixes is an error in what an
/// action acts on or waits for too (DIAGNOSTICS-2.7, #4696).
#[test]
fn an_action_on_an_entry_past_a_fixed_end_is_an_error() {
    for (reference, bad) in [("$pl[5]", true), ("$pl[2]", false)] {
        for action in [
            format!(
                r#"<updateValue target="$n" newValue="1" triggerWhenObjectsClicked="{reference}"/>"#
            ),
            format!(
                r#"<callAction target="{reference}" actionName="pointClicked"><label>C</label></callAction>"#
            ),
        ] {
            let doc = load(&format!(
                r#"<graph decorative><list name="pl" type="point">(1,2) (3,4)</list></graph><number name="n">0</number>{action}"#
            ))
            .unwrap();
            let found = doc.diagnostics().iter().any(|d| d.code == "cells-no-entry");
            assert_eq!(found, bad, "{action}: {:?}", doc.diagnostics());
        }
    }
}

/// A short description that shows math by a reference is read as one that
/// holds it (#4247), a number or a text not.
#[test]
fn math_named_in_a_short_description_is_an_advisory() {
    for (reference, advised) in [("$m", true), ("$mi", true), ("$n", false), ("$t", false)] {
        let doc = load(&format!(
            r#"<setup><math name="m">x</math><number name="n">1</number><text name="t">a</text></setup><mathInput name="mi"><label>M</label></mathInput><graph><shortDescription>Note {reference}</shortDescription></graph>"#
        ))
        .unwrap();
        let found = doc.diagnostics().iter().any(|d| d.code == "doenet-a0005");
        assert_eq!(found, advised, "{reference}");
    }
}

/// A value an attribute can't take is an error at it: a comma in a center
/// (#4402), no variable (#4298), and a `sortByProp` no item has (#4503).
#[test]
fn a_value_an_attribute_cannot_take_is_an_error_at_it() {
    for (src, code, attr) in [
        (
            r#"<graph><circle center="1,2"/></graph>"#,
            Some("doenet-e0098"),
            "center",
        ),
        (
            r#"<function variables="">x^2</function>"#,
            Some("doenet-w0017"),
            "variables",
        ),
        (
            r#"<sort sortByProp="nope">3 1 2</sort>"#,
            Some("doenet-w0198"),
            "sortByProp",
        ),
        (
            r#"<graph><point name="P">(3,1)</point><point name="Q">(1,2)</point></graph><p><sort sortByProp="x">$P $Q</sort></p>"#,
            None,
            "sortByProp",
        ),
    ] {
        let doc = load(src).unwrap();
        let found: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| (d.code, d.attribute.clone()))
            .collect();
        let want: Vec<_> = code
            .map(|c| (c, Some(attr.to_string())))
            .into_iter()
            .collect();
        assert_eq!(found, want, "{src}");
    }
}

#[test]
fn what_does_nothing_as_written_is_a_warning() {
    const IGNORED: &str = "cells-attribute-ignored";
    const ACTS: &str = r#"<number name="n">1</number><booleanInput name="b"/>"#;
    const ACT: &str = r#"<updateValue name="a" target="$n" newValue="2"/>"#;
    let acts = |rest: &str| format!("{ACTS}{ACT}{rest}");
    for (src, said) in [
        // A triggerWhen alone triggers (#4114).
        (
            acts(
                r#"<updateValue target="$n" newValue="3" triggerWhen="$b" triggerWith="$a"/>"#,
            ),
            vec![(IGNORED, Some("triggerWith"))],
        ),
        (
            acts(r#"<updateValue target="$n" newValue="3" triggerWith="$a"/>"#),
            vec![],
        ),
        // An inner graph's bounds (#4131).
        (
            r#"<graph><group><graph xMin="1"/></group></graph><graph xMin="1"/>"#.into(),
            vec![(IGNORED, Some("xMin"))],
        ),
        // startOpen where nothing opens (#4115).
        (
            r#"<section startOpen="false"/><section startOpen collapsible/><aside startOpen/>"#
                .into(),
            vec![("doenet-w0217", Some("startOpen"))],
        ),
        // One of two attributes (#4231).
        (
            r#"<round numDecimals="1" numDigits="2">3</round><round numDecimals="1">3</round>"#
                .into(),
            vec![(IGNORED, Some("numDecimals"))],
        ),
        // A sampler's parameters its distribution doesn't read (#3926).
        (
            r#"<sampleRandomNumbers mean="3" step="2" to="4"/><selectRandomNumbers type="poisson" mean="3" from="1"/>"#
                .into(),
            vec![
                ("doenet-w0217", Some("mean")),
                ("doenet-w0217", Some("step")),
                ("doenet-w0217", Some("from")),
            ],
        ),
        // Credits beside an award (#3771).
        (
            r#"<answer><choice credit="1">a</choice><choice>b</choice></answer>"#.into(),
            vec![],
        ),
        (
            r#"<answer><choiceInput name="c"><choice credit="1">a</choice></choiceInput><award><when>$c = a</when></award></answer>"#
                .into(),
            vec![(IGNORED, Some("credit"))],
        ),
        // Children where they aren't taken (#4124, #4087, #4359, #4413).
        (
            r#"<ol><li>a</li><p>b</p></ol><ul><li>a</li></ul>"#.into(),
            vec![("doenet-w0107", None)],
        ),
        (
            r#"<p><section><p>x</p></section></p>"#.into(),
            vec![("doenet-w0107", None)],
        ),
        (
            r#"<sideBySide><p>a</p><math>x</math></sideBySide><sideBySide><p>a</p><stack><math>x</math></stack></sideBySide>"#
                .into(),
            vec![("cells-side-by-side-not-a-block", None)],
        ),
        (
            r#"<m>x = <answer>5</answer></m>"#.into(),
            vec![("cells-answer-in-math", None)],
        ),
    ] {
        let doc = load(&src).unwrap();
        let found: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind != DiagnosticKind::Accessibility)
            .map(|d| (d.code, d.attribute.as_deref()))
            .collect();
        assert_eq!(found, said, "{src}");
    }
}
