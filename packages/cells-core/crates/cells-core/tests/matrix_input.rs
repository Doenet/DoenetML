//! `<matrixInput>`: the grid of boxes it owns (ADR 0045), each a
//! component of its own whose expression is state. Typing into them,
//! resizing, and the matrix they make are in its spec
//! (`src/components/inputs/matrix_input.spec.rs`).

mod common;

use cells_core::components::ComponentType;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::{Child, CompIdx, Document};

/// The components among `c`'s children.
fn kids(doc: &Document, c: CompIdx) -> Vec<CompIdx> {
    doc.children(c)
        .filter_map(|k| match k {
            Child::Component(k) => Some(k),
            Child::Text(_) => None,
        })
        .collect()
}

#[test]
fn its_boxes_are_components_it_owns_holding_state() {
    let doc = load_unpruned(r#"<matrixInput name="mi" numRows="2" numColumns="2"/>"#).unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    let rows = kids(&doc, mi);
    assert_eq!(rows.len(), 2);
    for r in rows {
        let row = kids(&doc, r);
        assert_eq!(row.len(), 2);
        for b in row {
            assert_eq!(doc.component_type(b), ComponentType::MatrixInputCell);
            assert!(doc.is_essential(doc.prop_cells(b, "expr").unwrap()[0]));
        }
    }
}

/// A matrix's rows and columns (CORE-REQUESTS row 73): one index a row or
/// column as a vector (#3495), two an entry, a dynamic index as a literal one.
#[test]
fn a_matrix_has_rows_and_columns() {
    let doc = cells_core::testing::test_utils::load(
        r#"<matrix name="A"><row>1 2</row><row>3 4</row></matrix>
<number name="n">2</number>
<math name="r1">$A.rows[1]</math><math name="c2">$A.columns[2]</math>
<math name="c22">$A.columns[2][1]</math><math name="r21">$A.rows[2][1]</math>
<math name="cn">$A.columns[$n]</math><math name="c3">$A.columns[3]</math>"#,
    )
    .unwrap();
    let text = |n: &str| {
        let c = doc.resolve_path(n).unwrap();
        doc.rendered_text(c)
    };
    assert_eq!(text("r1"), "(1, 2)");
    assert_eq!(text("c2"), "(2, 4)");
    assert_eq!(text("c22"), "2");
    assert_eq!(text("r21"), "3");
    assert_eq!(text("cn"), "(2, 4)");
    assert_eq!(text("c3"), "＿");
}

/// A label's notation is no box: an `<m>`, whose default prop is its math
/// (#4267), in a matrix input's label leaves its grid as its boxes make it
/// (a build once took the `<m>` for a box of a row and found no cell).
#[test]
fn a_label_holding_notation_is_no_box() {
    let doc = cells_core::testing::test_utils::load(
        r#"<matrixInput name="A" prefill="(a,b)^T" numColumns="2" defaultEntry="0"><label>Matrix <m>A</m></label></matrixInput>
        <p name="p"><m>A = $A</m> $A.numRows</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "A = [[a, b]] 1");
}

/// What was typed into a source's boxes, through its extend too, and into a
/// copy's is kept by a reload, each its own.
#[test]
fn what_is_typed_into_an_extend_and_a_copy_is_kept() {
    let src = r#"<section name="s"><matrixInput name="mi" numColumns="2"/></section><section name="e" extend="$s"/><section name="c" copy="$s"/><matrixInput name="d" extend="$s.mi"/>"#;
    let mut doc = load_unpruned(src).unwrap();
    let mut type_in = |path: &str, text: &str| {
        common::type_into(&mut doc, path, text);
    };
    type_in("e.mi[1][1][1]", "p");
    type_in("d[1][1][2]", "q");
    type_in("c.mi[1][1][1]", "z");
    let mut fresh = load_unpruned(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    for doc in [&doc, &fresh] {
        for (path, shows) in [
            ("s.mi", "[[p, q]]"),
            ("e.mi", "[[p, q]]"),
            ("d", "[[p, q]]"),
            ("c.mi", "[[z, ＿]]"),
        ] {
            assert_eq!(
                doc.rendered_text(doc.resolve_path(path).unwrap()),
                shows,
                "{path}"
            );
        }
    }
}

/// A disabled matrix input takes nothing in its boxes, however it came to
/// be disabled (INHERITANCE-1.4), nor does a fixed one (INHERITANCE-1.1); a
/// change from elsewhere still shows in them.
#[test]
fn the_boxes_of_a_disabled_or_fixed_one_take_nothing() {
    let held = [
        (r#"<matrixInput name="u" disabled/>"#, true),
        (r#"<matrixInput name="u" fixed/>"#, true),
        (
            r#"<section disabled><matrixInput name="u"/></section>"#,
            true,
        ),
        (r#"<section fixed><matrixInput name="u"/></section>"#, true),
        (
            r#"<matrixInput name="s" disabled/><matrixInput name="u" extend="$s"/>"#,
            true,
        ),
        (
            r#"<answer disabled><matrixInput name="u"/><award>x</award></answer>"#,
            true,
        ),
        (
            r#"<math name="m">(1,2)</math><matrixInput name="u" bindValueTo="$m" disabled/>"#,
            true,
        ),
        (
            r#"<section disabled><matrixInput name="u" disabled="false"/></section>"#,
            false,
        ),
        (
            r#"<matrixInput name="s" disabled/><matrixInput name="u" extend="$s" disabled="false"/>"#,
            false,
        ),
        (r#"<matrixInput name="u"/>"#, false),
    ];
    for (src, holds) in held {
        let mut doc = load_unpruned(src).unwrap();
        let was = common::text(&doc, "u");
        common::type_into(&mut doc, "u[1][1][1]", "q");
        assert_eq!(common::text(&doc, "u") == was, holds, "{src}");
        assert_eq!(reference::check(&doc), None, "{src}");
    }
}

#[test]
fn its_boxes_are_disabled_while_it_is() {
    let mut doc = load_unpruned(
        r#"<booleanInput name="b"><label>b</label></booleanInput><matrixInput name="u" disabled="$b"/>"#,
    )
    .unwrap();
    common::set(&mut doc, "b", "value", 1.0);
    common::type_into(&mut doc, "u[1][1][1]", "q");
    assert_eq!(common::text(&doc, "u"), "[[＿]]");
    common::set(&mut doc, "b", "value", 0.0);
    common::type_into(&mut doc, "u[1][1][1]", "q");
    assert_eq!(common::text(&doc, "u"), "[[q]]");
    assert_eq!(reference::check(&doc), None);
}

/// Its numbers show with 10 digits where it writes no display setting, as a
/// math input's do and as the current core's, and so do a fraction input's;
/// padded to them, and a small number is no zero. Bound, it has the same
/// properties.
#[test]
fn its_numbers_show_ten_digits() {
    for (input, want) in [
        (
            r#"<matrixInput name="i" prefill="3.14159"/>"#,
            "[[3.14159]]",
        ),
        (
            r#"<matrixInput name="i" prefill="3.14159" padZeros/>"#,
            "[[3.141590000]]",
        ),
        (
            r#"<matrixInput name="i" prefill="3.14159" displayDigits="4"/>"#,
            "[[3.142]]",
        ),
        (
            r#"<matrixInput name="i" prefill="3.14159" displayDecimals="1"/>"#,
            "[[3.1]]",
        ),
        (
            r#"<matrixInput name="i" defaultEntry="3.14159"/>"#,
            "[[3.14159]]",
        ),
        (r#"<matrixInput name="i" bindValueTo="$b"/>"#, "[[3.14159]]"),
        (
            r#"<fractionInput name="i" prefillNumerator="3.14159" prefillDenominator="x"/>"#,
            "3.14159/x",
        ),
        (r#"<fractionInput name="i" bindValueTo="$c"/>"#, "3.14159/x"),
    ] {
        let doc = load(&format!(
            r#"<setup><matrix name="b"><row>3.14159</row></matrix><math name="c">3.14159/x</math></setup>{input}<p name="p">$i|$i.text</p>"#
        ))
        .unwrap();
        let shown = common::text(&doc, "p").replace(' ', "");
        assert_eq!(shown, format!("{want}|{want}"), "{input}");
    }
    let doc = load(
        r#"<matrix name="b"><row>1.23456 x</row><row>3 4</row></matrix><matrixInput name="i" bindValueTo="$b"/><p name="p">$i.rows[1]|$i.columns[2]|$i.rows[1][1]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "(1.23456, x)|(x, 4)|1.23456");
}

/// A prefill or default entry of several values is an error at the
/// attribute, which is as if not written (LISTS-1.7, DIAGNOSTICS-2.8).
#[test]
fn a_prefill_of_several_values_is_an_error() {
    for input in [
        r#"<matrixInput name="i" prefill="(1,2),(3,4)"/>"#,
        r#"<matrixInput name="i" defaultEntry="1,2"/>"#,
        r#"<fractionInput name="i" prefillNumerator="1,2"/>"#,
        r#"<fractionInput name="i" prefillDenominator="1,2"/>"#,
    ] {
        let doc = load(input).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter().map(|d| d.code))
            .filter(|c| !c.starts_with("doenet-a"))
            .collect();
        assert_eq!(errors, ["doenet-e0098"], "{input}");
    }
    let doc = load(r#"<matrixInput prefill="((1,2),(3,4))"/>"#).unwrap();
    assert!(doc.diagnostics().iter().all(|d| d.code != "doenet-e0098"));
}

/// LaTeX it starts as is read with its other settings, as what is typed
/// into its boxes is; LaTeX that doesn't parse is the blank, and a warning.
#[test]
fn latex_prefills_are_read_with_its_other_settings() {
    for (attrs, prefill, want) in [
        (
            r#"functionSymbols="x y""#,
            r"\frac{a}{b}+x(2)",
            "a/b + x(2)",
        ),
        (r#"splitSymbols="false""#, r"abc+\frac{xy}{2}", "abc + xy/2"),
        (r#"splitSymbols="false""#, r"\frac{", "＿"),
    ] {
        let doc = load(&format!(
            r#"<matrixInput name="i" format="latex" {attrs} prefill="{prefill}"/><fractionInput name="f" format="latex" {attrs} prefillNumerator="{prefill}"/><p name="p">$i.text|$f.numerator.text</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), format!("[[{want}]]|{want}"));
    }
}

/// Bound to a tuple, each entry of it is a box, one that is a tuple too;
/// what is typed there is that entry, and the tuple stays one.
#[test]
fn a_box_bound_to_a_tuple_of_tuples_holds_one() {
    let mut doc = load_unpruned(
        r#"<math name="m">((1,2),(3,4),5)</math><matrixInput name="u" bindValueTo="$m"/>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "u"), "[[(1, 2)], [(3, 4)], [5]]");
    common::type_into(&mut doc, "u[2][1][1]", "(6,x)");
    assert_eq!(common::text(&doc, "m"), "((1, 2), (6, x), 5)");
    common::type_into(&mut doc, "u[1][1][1]", "q");
    assert_eq!(common::text(&doc, "m"), "(q, (6, x), 5)");
    assert_eq!(reference::check(&doc), None);
}

/// A number, as the math it is, and any element of one value written in it
/// (INTERACTION-1.1, #4937): one bound to a number had a blank box, and a
/// number written in it was refused.
#[test]
fn it_is_bound_to_a_number_or_what_has_a_value() {
    for (content, shown, typed) in [
        (r#"<number name="n">5</number>"#, "[[5]]|5", "[[7]]|7"),
        (r#"<integer name="n">5</integer>"#, "[[5]]|5", "[[7]]|7"),
        (r#"<math name="n">5</math>"#, "[[5]]|5", "[[7]]|7"),
        (
            r#"<vector name="n">(1,2)</vector>"#,
            "[[1], [2]]|(1, 2)",
            "[[7], [2]]|(7, 2)",
        ),
        (r#"<text name="n">x</text>"#, "[[x]]|x", "[[7]]|7"),
        // A sum takes no change.
        (r#"<sum name="n">5 6</sum>"#, "[[11]]|11", "[[11]]|11"),
    ] {
        for src in [
            format!(r#"<matrixInput name="m">{content}</matrixInput>"#),
            format!(r#"{content}<matrixInput name="m">$n</matrixInput>"#),
            format!(r#"{content}<matrixInput name="m" bindValueTo="$n"/>"#),
        ] {
            let mut doc = load(&format!(r#"{src}<p name="p">$m|$n</p>"#)).unwrap();
            assert_eq!(common::text(&doc, "p"), shown, "{src}");
            common::type_into(&mut doc, "m[1][1][1]", "7");
            assert_eq!(common::text(&doc, "p"), typed, "{src}");
        }
    }
}
