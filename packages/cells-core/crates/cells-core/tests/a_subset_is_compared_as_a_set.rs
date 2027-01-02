//! A comparison reads a `<subsetOfReals>` as its set, whatever its
//! `displayMode` and `variable`, and an inequality in its variable as the
//! set it holds for (#5542). Content that is no subset has a warning, or an
//! info at load where a reader decides it (DIAGNOSTICS-2.9, #5543).

use cells_core::Document;
use cells_core::testing::test_utils::load;

const SETS: &str = r#"<setup><subsetOfReals name="s" displayMode="inequalities">(4,5)</subsetOfReals><subsetOfReals name="t">(4,5)</subsetOfReals><subsetOfReals name="z" displayMode="inequalities" variable="q">(4,5)</subsetOfReals><subsetOfReals name="one" displayMode="inequalities">{5}</subsetOfReals></setup>"#;

fn truth(condition: &str) -> String {
    let src = format!(r#"{SETS}<p name="p"><boolean>{condition}</boolean></p>"#);
    let doc = load(&src).unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_comparison_reads_the_set() {
    for (condition, holds) in [
        ("4.5 elementof $s", "true"),
        ("5 elementof $s", "false"),
        ("5 notelementof $s", "true"),
        ("4.5 elementof $z", "true"),
        ("$s = $t", "true"),
        ("$s != $t", "false"),
        ("$z = $s", "true"),
        ("$s.value = $t", "true"),
        ("($s) = (4,5)", "true"),
        ("(4,5) = $s", "true"),
        ("$s = (4,6)", "false"),
        ("$s = (4 < x < 5)", "true"),
        ("$s = (5 > x > 4)", "true"),
        ("$t = (4 < x < 5)", "true"),
        ("$t = (4 < x < 6)", "false"),
        ("$z = (4 < q < 5)", "true"),
        ("$z = (4 < x < 5)", "false"),
        ("$s = foo", "false"),
        ("$one = {5}", "true"),
        ("$s subset (3,6)", "true"),
        ("(3,6) superset $s", "true"),
        ("$s subset (4,4.5)", "false"),
    ] {
        assert_eq!(truth(condition), holds, "{condition}");
    }
}

#[test]
fn an_answer_reads_the_set() {
    for award in [
        "$s",
        "<award>$s</award>",
        "<award><when>$i = $s</when></award>",
    ] {
        for (typed, credit) in [
            ("(4,5)", "1"),
            ("5 > x > 4", "1"),
            ("4 < x < 5", "1"),
            ("(4,6)", "0"),
            ("x", "0"),
        ] {
            let src = format!(
                r#"{SETS}<answer name="a"><mathInput name="i"/>{award}</answer><p name="p">$a.creditAchieved</p>"#
            );
            let mut doc = load(&src).unwrap();
            let i = doc.resolve_path("i").unwrap();
            let h = doc.parse_math(typed).unwrap();
            doc.act(i, "updateImmediateValue", &[h]);
            doc.act(i, "updateValue", &[]);
            let a = doc.resolve_path("a").unwrap();
            doc.act(a, "submitAnswer", &[]);
            let p = doc.rendered_text(doc.resolve_path("p").unwrap());
            assert_eq!(p, credit, "{award} given {typed}");
        }
    }
}

/// The codes of `src`'s diagnostics, the accessibility ones left out.
fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn content_that_is_no_subset_is_told() {
    const NONE: &[&str] = &["cells-not-a-subset"];
    const MAY: &[&str] = &["cells-subset-may-be-none"];
    for (src, expected) in [
        ("<subsetOfReals>(a,b)</subsetOfReals>", NONE),
        ("<subsetOfReals>{a}</subsetOfReals>", NONE),
        ("<subsetOfReals>x</subsetOfReals>", NONE),
        ("<subsetOfReals>x < a</subsetOfReals>", NONE),
        (r#"<subsetOfReals variable="q">x > 4</subsetOfReals>"#, NONE),
        ("<subsetOfReals/>", &[]),
        ("<subsetOfReals>(4, infinity)</subsetOfReals>", &[]),
        ("<subsetOfReals>5</subsetOfReals>", &[]),
        ("<subsetOfReals>(5,4)</subsetOfReals>", &[]),
        (
            r#"<subsetOfReals format="latex">x \in (4,5)</subsetOfReals>"#,
            &[],
        ),
        // A copy is told where its content is written; once in another
        // variable, there too.
        (
            r#"<subsetOfReals name="s">x</subsetOfReals><subsetOfReals extend="$s"/>"#,
            NONE,
        ),
        (
            r#"<subsetOfReals name="s">x > 1</subsetOfReals><subsetOfReals extend="$s" variable="y"/>"#,
            NONE,
        ),
        // Read from what is fixed.
        (
            r#"<math name="m">a</math><subsetOfReals>($m,5)</subsetOfReals>"#,
            NONE,
        ),
        (
            r#"<math name="m">1</math><subsetOfReals>($m,5)</subsetOfReals>"#,
            &[],
        ),
        // Read from what a reader enters.
        (
            r#"<mathInput name="i" prefill="1"/><subsetOfReals>($i,5)</subsetOfReals>"#,
            MAY,
        ),
        (
            r#"<mathInput name="i" prefill="1"/><math name="m">$i</math><subsetOfReals>$m</subsetOfReals>"#,
            MAY,
        ),
        (
            r#"<subsetOfRealsInput name="i"/><subsetOfReals>$i</subsetOfReals>"#,
            &[],
        ),
        (
            r#"<mathInput name="v" prefill="x"/><subsetOfReals variable="$v">x > 1</subsetOfReals>"#,
            &["cells-setting-default"],
        ),
        (
            r#"<subsetOfReals variable="3">x > 1</subsetOfReals>"#,
            &["doenet-w0017"],
        ),
        // One with a subscript names one, in an input's prefill too.
        (
            r#"<subsetOfReals variable="x_1">x_1 > 1</subsetOfReals><subsetOfRealsInput variable="x_1" prefill="x_1 > 1"/>"#,
            &[],
        ),
    ] {
        assert_eq!(codes(src), expected, "{src}");
    }
}

/// The variable a reader makes no symbol is read as not written.
#[test]
fn a_variable_that_is_no_symbol_is_x() {
    let src = r#"<mathInput name="v" prefill="y"/><p name="p"><subsetOfReals variable="$v">x > 1</subsetOfReals></p>"#;
    let mut doc = load(src).unwrap();
    let p = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p(&doc), "＿");
    let v = doc.resolve_path("v").unwrap();
    let h = doc.parse_math("3").unwrap();
    doc.act(v, "updateImmediateValue", &[h]);
    doc.act(v, "updateValue", &[]);
    assert_eq!(p(&doc), "(1, ∞)");
}
