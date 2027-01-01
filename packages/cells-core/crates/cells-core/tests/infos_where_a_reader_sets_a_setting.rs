//! What a reader enters may be no value the place that reads it takes: an
//! info there at load, and none where the DoenetML shows that no reader can
//! cause it (DIAGNOSTICS-2.9, #5180).

use cells_core::testing::test_utils::load;

/// The codes of the infos at load of `source`.
fn infos(source: &str) -> Vec<&'static str> {
    let doc = load(source).unwrap_or_else(|e| panic!("{source}: {e}"));
    (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Info)
        .map(|d| d.code)
        .collect()
}

const SETTING: &str = "cells-setting-default";
const POSITION: &str = "cells-position-from-input";
const COMMA: &str = "doenet-i0065";

#[test]
fn one_a_reader_can_cause() {
    for (source, code) in [
        (
            r#"<mathInput name="n" prefill="2"/><matrixInput numRows="$n"/>"#,
            SETTING,
        ),
        (
            r#"<number name="n">2</number><mathInput bindValueTo="$n"/><matrixInput numColumns="$n"/>"#,
            SETTING,
        ),
        (
            r#"<mathInput name="e"/><p><repeatForSequence length="3" exclude="$e" valueName="v">$v</repeatForSequence></p>"#,
            SETTING,
        ),
        (
            r#"<mathInput name="d" prefill="(1,0)"/><graph><line through="(0,0)" parallelTo="$d"/></graph>"#,
            POSITION,
        ),
        (
            r#"<mathInput name="d" prefill="(1,0)"/><graph><line through="(0,0)" perpendicularTo="$d"/></graph>"#,
            POSITION,
        ),
        // An input bound to an angle sets what the angle is made from.
        (
            r#"<setup><math name="r">1</math><angle name="a" radians="$r"/></setup><mathInput bindValueTo="$a"/>"#,
            SETTING,
        ),
        (
            r#"<mathInput name="a"/><graph><point>(3,4)<constrainToAngles center="($a,0)">0</constrainToAngles></point></graph>"#,
            "cells-constraint-center-from-input",
        ),
        (
            r#"<booleanInput name="b"/><section weight="3" aggregateScores="$b"><answer>x</answer></section>"#,
            "doenet-w0254",
        ),
        (
            r#"<mathInput name="n" prefill="1"/><p><binCounts bins="0 2 4">0 $n 3</binCounts></p>"#,
            "doenet-w0140",
        ),
        (
            r#"<mathInput name="q" prefill="x=1"/><solveEquations>$q</solveEquations>"#,
            "doenet-w0057",
        ),
        // A spreadsheet's cell is typed in.
        (
            r#"<spreadsheet><cell name="c" prefill="(1,2)"/></spreadsheet><graph><point coords="$(c.math)"/></graph>"#,
            POSITION,
        ),
        (
            r#"<textInput name="t" prefill="a, b"/><p><list type="text">$t c</list></p>"#,
            COMMA,
        ),
        (
            r#"<setup><module name="m"><p><list type="text"><text>d, e</text></list></p></module></setup><module copy="$m"/><module copy="$m"/>"#,
            COMMA,
        ),
    ] {
        assert_eq!(infos(source), [code], "{source}");
    }
}

#[test]
fn none_where_no_reader_can() {
    for source in [
        r#"<number name="n">2</number><matrixInput numRows="$n"/>"#,
        r#"<slider name="n" from="1" to="3"/><matrixInput numRows="$n"/>"#,
        // Its size is the math's.
        r#"<mathInput name="n"/><math name="x">(a,b)</math><matrixInput numRows="$n">$x</matrixInput>"#,
        r#"<math name="d">(1,0)</math><graph><line through="(0,0)" parallelTo="$d"/></graph>"#,
        r#"<setup><math name="r">1</math><angle name="a" radians="$r"/></setup><p>$a</p>"#,
        r#"<p><binCounts bins="0 2 4"><number name="n">1</number> 3</binCounts></p><p>$n</p>"#,
        r#"<spreadsheet><cell name="c" prefill="(1,2)" fixed/></spreadsheet><graph><point coords="$(c.math)"/></graph>"#,
        r#"<tabular><row><cell name="c">(1,2)</cell></row></tabular><graph><point coords="$(c.math)"/></graph>"#,
        r#"<textInput name="t" prefill="a"/><p><list type="text">$t c</list></p>"#,
        r#"<setup><module name="m"><p><list type="text"><text>d, e</text></list></p></module></setup>"#,
    ] {
        assert!(infos(source).is_empty(), "{source}: {:?}", infos(source));
    }
}
