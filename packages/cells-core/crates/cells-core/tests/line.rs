//! Machinery around `<line>`: a group of point requests against a
//! constrained point, and an equation's references resolved whatever the
//! document order. What a line shows and where a drag lands is its spec,
//! `src/components/geometry/line.spec.rs`.

mod common;
use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::{PointRequest, Request};
use common::*;

/// Two points requested as one group, as a renderer drags a whole line,
/// one of them constrained to a grid: both move by the snapped shift.
/// The same requests as plain scalars move only what they name.
#[test]
fn a_group_of_point_requests_moves_by_the_snapped_shift_and_scalars_do_not() {
    let mut doc = load(
        r#"<graph>
             <point name="a">(0,0)<constrainToGrid dx="2" dy="3"/></point>
             <point name="b">(5,5)</point>
             <line name="l" through="$a $b"/>
           </graph>"#,
    )
    .unwrap();
    let pts = [
        PointRequest {
            cells: [doc.cell("a", "x").unwrap(), doc.cell("a", "y").unwrap()],
            values: [1.2, 1.9],
        },
        PointRequest {
            cells: [doc.cell("b", "x").unwrap(), doc.cell("b", "y").unwrap()],
            values: [6.2, 6.9],
        },
    ];
    doc.request_points(&pts);
    assert_eq!((v(&doc, "a", "x"), v(&doc, "a", "y")), (2.0, 3.0));
    assert_close!(v(&doc, "b", "x"), 7.0);
    assert_close!(v(&doc, "b", "y"), 8.0);
    doc.request(&[
        req(&doc, "a", "x", 3.1),
        req(&doc, "a", "y", 5.9),
        req(&doc, "b", "x", 8.1),
        req(&doc, "b", "y", 10.9),
    ]);
    assert_eq!((v(&doc, "a", "x"), v(&doc, "a", "y")), (4.0, 6.0));
    assert_close!(v(&doc, "b", "x"), 8.1);
}

/// A line's equation inlines the maths it names, and the maths they name,
/// though they are written after it: the line reads their source, not
/// their plans. (Written before it, the line spec's case.)
#[test]
fn a_line_equation_inlines_maths_written_after_it() {
    let doc = load_unpruned(
        r#"<graph><line name="l">y = $b</line></graph>
           <number name="k">1</number><math name="a">x</math><math name="b">2$a + x - x + $k</math>"#,
    )
    .unwrap();
    assert_close!(v(&doc, "l", "slope"), 2.0);
    assert_close!(v(&doc, "l", "yIntercept"), 1.0);
}

/// An equilibrium line is a line (the current core's `EquilibriumLine`
/// extends `Line`): its equation's variables, and its equation as text
/// and as LaTeX in them, as the current core's.
#[test]
fn an_equilibrium_lines_equation_reads_as_a_lines() {
    let d = cells_core::testing::test_utils::load(
        r#"<graph><equilibriumLine name="e" through="(1,2) (3,7)"/>
           <equilibriumLine name="v" variables="s t" through="(1,2) (3,7)" displayDigits="2"/></graph>
           <p name="p">$e.variables|$e.text|$e.latex</p><p name="q">$v.variables|$v.text|$v.latex</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&d, "p"),
        "x, y|0 = -5 x + 2 y + 1|0 = -5 x + 2 y + 1"
    );
    assert_eq!(
        common::text(&d, "q"),
        "s, t|0 = -5 s + 2 t + 1|0 = -5 s + 2 t + 1"
    );
}

/// A line's `variables` is a list of two, in the line, its extends and a
/// copied graph's: read whole beside other text, by index and in a list
/// (#2999).
#[test]
fn a_lines_variables_are_a_list_of_two() {
    let d = load(
        r#"<graph name="g"><line name="l" variables="u v">v = 2u + 1</line></graph>
           <graph name="h" extend="$g"/><graph><line name="k" extend="$g.l"/></graph>
           <p name="p">$h.l.variables|$k.variables|$k.equation</p>
           <p name="q">$k.variables[1] $h.l.variables[2] <count>$k.variables</count></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&d, "p"), "u, v|u, v|v = 2 u + 1");
    assert_eq!(common::text(&d, "q"), "u v 2");
}

/// Math that is no equation, that doesn't parse, or an equation of no
/// line: the line is blank, warned of once where it is written (#4170).
#[test]
fn an_equation_of_no_line_is_a_blank_line_with_a_warning() {
    for math in ["/2", "x+y", "x^2=y"] {
        let d = load(&format!(
            r#"<graph><line name="a">{math}</line><line name="b" equation="{math}"/></graph>
               <p name="p">$a.coeff0, $b.coeffVar1, $a.slope, $b.yIntercept</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&d, "p"), "＿, ＿, ＿, ＿", "{math}");
        let said: Vec<_> = d
            .diagnostics()
            .iter()
            .filter(|x| x.code == "doenet-w0004")
            .map(|x| x.attribute.as_deref())
            .collect();
        assert_eq!(said, [None, Some("equation")], "{math}");
    }
}

/// A line through a point with a symbol has its equation, slope,
/// intercepts and coefficients as math, as the current core does
/// (ADR 0139, #4066), its second point by a slope or a direction too; one
/// whose slope is a symbol is blank.
#[test]
fn a_line_through_symbolic_points_has_its_equation() {
    for (line, shown) in [
        (
            r#"through="(a,b) (c,d)""#,
            "0 = a d - b c + x (b - d) + y (-a + c) | (b - d)/(a - c) | (a d - b c)/(-b + d) | (a d - b c)/(a - c) | b - d | -a + c | a d - b c",
        ),
        (
            r#"through="$A (3,m)" variables="s t""#,
            "0 = m + s (-m + 2) + 2 t - 6 | (m - 2)/2 | (m - 6)/(m - 2) | (-m + 6)/2 | -m + 2 | 2 | m - 6",
        ),
        (
            r#"through="(1,b)" slope="2""#,
            "0 = -0.447 b - 0.894 x + 0.447 y + 0.894 | 2 | 1.12 (-0.447 b + 0.894) | 2.24 (0.447 b - 0.894) | -0.894 | 0.447 | -0.447 b + 0.894",
        ),
        (
            r#"through="(a,2) (a,5)""#,
            "0 = 3 a - 3 x | ∞ | a | NaN | -3 | 0 | 3 a",
        ),
        (r#"through="(a,b) (a,b)""#, "＿ | ＿ | ＿ | ＿ | 0 | 0 | 0"),
        (
            r#"through="(a,b)" slope="m""#,
            "＿ | ＿ | ＿ | ＿ | ＿ | ＿ | ＿",
        ),
        (
            r#"through="(1,2) (3,5)""#,
            "0 = -3 x + 2 y - 1 | 1.5 | -0.333 | 0.5 | -3 | 2 | -1",
        ),
    ] {
        let doc = load(&format!(
            r#"<setup><point name="A">(1,2)</point></setup><line name="l" {line}/>
            <p name="p">$l.equation | $l.slope | $l.xIntercept | $l.yIntercept | $l.coeffvar1 | $l.coeffvar2 | $l.coeff0</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shown, "{line}");
    }
}

/// Moves both points of line `name` at once, as a drag of it does.
fn drag_line(doc: &mut cells_core::Document, name: &str, to: [f64; 4]) {
    let l = doc.resolve_path(name).unwrap();
    let requests: Vec<Request> = ["x1", "y1", "x2", "y2"]
        .iter()
        .zip(to)
        .map(|(prop, value)| Request {
            cell: doc.prop_cells(l, prop).unwrap()[0],
            value,
        })
        .collect();
    doc.request(&requests);
}

/// The rendered text of the component `name`.
fn shown(doc: &cells_core::Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_drag_is_written_back_to_the_equation_a_line_reads() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="y=2x"/><graph name="g"><line name="l" equation="$mi"/><line name="k" extend="$l"/></graph><p name="p">$mi | $l.slope, $l.yIntercept | $k.slope, $k.yIntercept</p>"#,
    )
    .unwrap();
    drag_line(&mut doc, "k", [-0.4, 0.2, -0.2, 0.6]);
    assert_eq!(shown(&doc, "p"), "0 = -2 x + y - 1 | 2, 1 | 2, 1");
    // Turned, it takes the coefficients of its points.
    drag_line(&mut doc, "l", [0.0, 0.0, 1.0, 3.0]);
    assert_eq!(shown(&doc, "p"), "0 = 3 x - y | 3, 0 | 3, 0");
}

#[test]
fn a_lines_equation_takes_a_change() {
    for line in [
        r#"<graph><line name="l">y = 2x + 3</line></graph>"#,
        r#"<graph><line name="l" equation="y = 2x + 3"/></graph>"#,
        r#"<mathInput name="mi" prefill="y=2x+3"/><graph><line name="l" equation="$mi"/></graph>"#,
    ] {
        let mut doc = load(&format!(
            r#"{line}<updateValue name="u" target="$l.equation" newValue="y = -x + 3"/><mathInput name="i" bindValueTo="$l.equation"/><p name="p">$l.equation | $l.slope | $l.yIntercept</p>"#
        ))
        .unwrap();
        assert_eq!(shown(&doc, "p"), "y = 2 x + 3 | 2 | 3", "{line}");
        let u = doc.resolve_path("u").unwrap();
        doc.act(u, "updateValue", &[]);
        assert_eq!(shown(&doc, "p"), "y = -x + 3 | -1 | 3", "{line}");
        let i = doc.resolve_path("i").unwrap();
        let value = doc.parse_math_latex_for(i, "2x+y=6").unwrap();
        let cell = doc.prop_cells(i, "expr").unwrap()[0];
        doc.request(&[Request { cell, value }]);
        assert_eq!(shown(&doc, "p"), "2 x + y = 6 | -2 | 6", "{line}");
        // One of a line written so, dragged, still has its equation.
        drag_line(&mut doc, "l", [0.0, 5.0, 1.0, 3.0]);
        assert_eq!(shown(&doc, "p"), "0 = 2 x + y - 5 | -2 | 5", "{line}");
    }
}

#[test]
fn a_math_takes_an_equation_or_an_inequality_as_a_new_value() {
    let mut doc = load(
        r#"<number name="n">3</number><math name="a">x</math><updateValue name="u" target="$a" newValue="y = 2x"/><updateValue name="v" target="$a" newValue="$n > 2"/>"#,
    )
    .unwrap();
    for (act, want) in [("u", "y = 2 x"), ("v", "3 > 2")] {
        let c = doc.resolve_path(act).unwrap();
        doc.act(c, "updateValue", &[]);
        assert_eq!(shown(&doc, "a"), want);
    }
}

/// A dragged line opens where it was left in a core that reads other things
/// of it than the one that saved it.
#[test]
fn a_dragged_line_is_restored_whatever_reads_it() {
    let line = r#"<graph><line name="l">y = 2x - 4</line></graph>"#;
    let read = format!(r#"{line}<p name="p">$l.equation</p>"#);
    for (from, to) in [(line, read.as_str()), (read.as_str(), line)] {
        let mut doc = load(from).unwrap();
        drag_line(&mut doc, "l", [0.0, 3.0, 1.0, 5.0]);
        let c = |d: &cells_core::Document| {
            [
                d.value("l", "coeff0"),
                d.value("l", "coeffvar1"),
                d.value("l", "coeffvar2"),
            ]
        };
        let was = c(&doc);
        assert_ne!(was, c(&load(from).unwrap()));
        let mut again = load(to).unwrap();
        again.restore_state(&doc.save_state()).unwrap();
        assert_eq!(c(&again), was);
    }
}
