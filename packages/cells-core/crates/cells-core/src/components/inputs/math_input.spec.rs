//! `<mathInput>`: an expression a student types, starting at its
//! `prefill`; bound by `bindValueTo` or a reference child to what it
//! names, an expression where that holds one and a number where it is a
//! number.

use crate::spec;

spec! {
    math_input;

    // Its text and LaTeX are its value, rounded by its display settings,
    // as a math's (#2996).
    // Its size read as a matrix's (#2996): a tuple is a column.
    // Its entries as a list (#2996): a tuple's, a list itself, anything
    // else one item.
    // Its function names read back as written, nothing where none is.
    case "its function names read back" {
        doenet r#"<mathInput name="mi" additionalFunctionNames="foo bar" removedFunctionNames="sin"><label>a</label></mathInput>
                  <mathInput name="mj" resetFunctionNames="abc, de"><label>b</label></mathInput>
                  <text name="o">[$mi.additionalFunctionNames] [$mi.removedFunctionNames] [$mi.resetFunctionNames] [$mj.resetFunctionNames]</text>"#;
        expect { "o.value" = "[foo, bar] [sin] [] [abc, de]" }
    }

    case "list is its entries as a list" {
        doenet r#"<mathInput name="mi" prefill="(4,5)"/><mathInput name="mj" prefill="x+1"/>
                  <list name="l">$mi.list</list><list name="k">$mj.list</list>"#;
        expect { "l.numItems" = 2, "k.numItems" = 1 }
        request { "mi.expr" = "(1,2,3)" }
        expect { "l.numItems" = 3 }
    }

    case "numRows and numColumns read its value as a matrix" {
        doenet r#"<mathInput name="mi" prefill="(1,2)"/>
                  <number name="r" extend="$mi.numRows"/><number name="c" extend="$mi.numColumns"/>"#;
        expect { "r.value" = 2, "c.value" = 1 }
        request { "mi.expr" = "(5,4,3)" }
        expect { "r.value" = 3, "c.value" = 1 }
    }

    // A prefill read with the input's options (CORE-REQUESTS rows 137,
    // 148, 149): LaTeX the build's parse can't hold is read at load, as a
    // `<math format="latex">` is; `splitSymbols="false"` keeps `xy`
    // whole; `format="latex"` reads the prefill as LaTeX.
    case "a prefill is read with the input's options" {
        doenet r#"<mathInput name="a" prefillLatex="a\mid b"/><mathInput name="b" prefill="xy" splitSymbols="false"/>
                  <mathInput name="c" prefill="A \cup B" format="latex"/>"#;
        expect { "a.expr" = "a | b", "b.expr" = "xy", "c.expr" = "A ∪ B" }
        request { "a.expr" = "c" }
        expect { "a.expr" = "c" }
    }

    // One index on its matrix names a row, a 1 by n matrix, as `rows`
    // does (#2996).
    case "an index on its matrix is a row" {
        doenet r#"<mathInput name="mi" prefill="(1,2)"/><math name="r" extend="$mi.matrix[2]"/>"#;
        // What a reader types may have no second row: an info at load
        // (DIAGNOSTICS-2.9, #5180).
        diagnostics["doenet-i0054"]
        expect { "r.expr" = "[[2]]" }
    }

    // A prefillLatex naming an element is the LaTeX that element writes
    // (#2996).
    case "a prefillLatex naming an element reads its LaTeX" {
        doenet r#"<math name="u" format="latex" hide>A \cup B</math><m name="um" hide>x^2</m>
                  <mathInput name="a" prefillLatex="$u"/><mathInput name="b" prefillLatex="$um"/>"#;
        expect { "a.expr" = "A ∪ B", "b.expr" = "x^2" }
    }

    case "matrix and matrixSize read its value as a matrix" {
        doenet r#"<mathInput name="mi" prefill="(1,2)"/><math name="m" extend="$mi.matrix"/>
                  <list name="s" type="number">$mi.matrixSize</list>"#;
        expect { "m.expr" = "[[1], [2]]", "s.numItems" = 2 }
        request { "mi.expr" = "(5,4,3)" }
        expect { "m.expr" = "[[5], [4], [3]]", "s.numItems" = 2 }
    }

    case "text and latex are the value, rounded by the input's settings" {
        doenet r#"<mathInput name="mi" displayDigits="3" prefill="2.4295639461593x"/>
                  <mathInput name="mj" padZeros avoidScientificNotation/>
                  <text name="t" extend="$mi.text"/><text name="l" extend="$mi.latex"/>
                  <text name="u" extend="$mj.text"/>"#;
        expect { "t.value" = "2.43 x", "l.value" = "2.43 x", "u.value" = "＿" }
        request { "mj.expr" = "0.0000000007" }
        expect { "u.value" = "0.0000000007000000000" }
    }

    // Its own defaults: 10 significant digits, and no small number shown
    // as zero; one written as zero there is. A math holding it takes
    // them, as what the value brings (INHERITANCE-1.8, VALUES-2.1). Its own `text`
    // writes the power with `^` (#3603).
    case "a small number shows, not as zero, unless written so" {
        doenet r#"<mathInput name="mi"/><mathInput name="mz" displaySmallAsZero="false"/>
                  <text name="t" extend="$mi.text"/>
                  <math name="m">$mi</math><text name="u" extend="$m.text"/>
                  <math name="n">$mz</math><text name="v" extend="$n.text"/>"#;
        request { "mi.expr" = "0.00000000000000004736286523434185" }
        request { "mz.expr" = "0.00000000000000004736286523434185" }
        expect { "t.value" = "4.736286523 * 10^(-17)", "u.value" = "4.736286523 * 10⁻¹⁷", "v.value" = "4.736286523 * 10⁻¹⁷" }
    }

    case "unbound: what is typed, its value the number it is" {
        doenet r#"<mathInput name="mi" prefill="x+1"><label>m</label></mathInput>
                  <math name="m" simplify>$mi + $mi</math>"#;
        expect { "mi.expr" = "x + 1", "m.expr" = "2 x + 2" }
        request { "mi.expr" = "y" }
        expect { "m.expr" = "2 y", "mi.value" = f64::NAN }
        // A number asked of its value is a constant expression.
        request { "mi.value" = 5 }
        expect { "mi.expr" = "5", "mi.value" = 5, "m.value" = 10 }
        // Emptied: no expression.
        request { "mi.value" = f64::NAN }
        expect { "mi.expr" = "" }
    }

    case "a numeric prefill is its value" {
        doenet r#"<mathInput name="mi" prefill="1/4"><label>m</label></mathInput>"#;
        expect { "mi.value" = 0.25 }
        request { "mi.expr" = "2^3" }
        expect { "mi.value" = 8 }
    }

    case "a prefill reference seeds it without binding it" {
        doenet r#"<number name="d">0.1</number>
                  <mathInput name="a" prefill="$d"><label>a</label></mathInput>
                  <triggerSet name="reset"><label>Reset</label><updateValue target="$a" newValue="$d"/></triggerSet>"#;
        expect { "a.value" = 0.1, "a.expr" = "0.1" }
        request { "a.expr" = "0.3" }
        expect { "a.value" = 0.3, "d.value" = 0.1 }
        act("reset", "trigger")
        expect { "a.value" = 0.1 }
    }

    case "bound to a number it stays numeric" {
        doenet r#"<number name="n">3</number>
                  <mathInput name="mi" bindValueTo="$n"><label>m</label></mathInput>
                  <numberInput name="a" value="2"><label>a</label></numberInput>
                  <mathInput name="ma" bindValueTo="$a"><label>m</label></mathInput>"#;
        expect { "mi.value" = 3, "mi.expr" = "", "ma.value" = 2 }
        request { "mi.value" = 7 }
        expect { "n.value" = 7 }
        request { "ma.value" = 7 }
        expect { "a.value" = 7 }
    }

    // Its label and its short description name it; they are no part of what
    // the expression binds it to (INTERACTION-1.3, #5927).
    case "bound to an expression, with a label or a short description" {
        doenet r#"<number name="a">60</number>
                  <mathInput name="m" bindValueTo="100-$a"/>
                  <mathInput name="l" bindValueTo="100-$a"><label>b</label></mathInput>
                  <mathInput name="s" bindValueTo="100-$a"><shortDescription>b</shortDescription></mathInput>"#;
        expect { "m.expr" = "100 - 60", "l.expr" = "100 - 60", "s.expr" = "100 - 60" }
        request { "l.expr" = "30" }
        expect { "a.value" = 70, "s.expr" = "100 - 70" }
    }

    case "a reference child binds it as bindValueTo does" {
        doenet r#"<number name="n">3</number>
                  <mathInput name="mi">$n<label>m</label></mathInput>"#;
        expect { "mi.value" = 3 }
        request { "mi.value" = 4 }
        expect { "n.value" = 4 }
    }

    case "bound to a math list's entry, typing writes an expression there" {
        doenet r#"<list name="ml">x y+1</list>
                  <mathInput name="mi" bindValueTo="$ml[1]"><label>m</label></mathInput>
                  <mathInput name="mj">$ml[2]<label>m</label></mathInput>"#;
        expect { "mi.expr" = "x", "mj.expr" = "y + 1" }
        request { "mi.expr" = "z^2" }
        expect { "mi.expr" = "z^2", "ml.text" = "z², y + 1" }
        // A number typed is an expression too.
        request { "mj.expr" = "5" }
        expect { "mj.expr" = "5", "ml.text" = "z², 5" }
    }

    case "bound to a symbolic math, it shows and writes its expression" {
        doenet r#"<mathInput name="mi0" prefill="(0,1)"><label>m</label></mathInput>
                  <math name="a">$mi0</math>
                  <mathInput name="mi" bindValueTo="$a"><label>m</label></mathInput>
                  <math name="c">x+1</math>
                  <mathInput name="mc" bindValueTo="$c"><label>m</label></mathInput>"#;
        expect { "mi.expr" = "(0, 1)", "mc.expr" = "x + 1" }
        request { "mi.expr" = "z^2" }
        expect { "a.expr" = "z^2", "mi0.expr" = "z^2" }
    }

    // Bound to a point, a value of two cells, its expression is the tuple
    // of them (ADR 0089), and typing a tuple writes each coordinate; a
    // tuple of another length is dropped.
    case "bound to a point, typing a pair writes its coordinates" {
        doenet r#"<point name="P">(1,2)</point>
                  <graph><circle name="c" center="(3,4)" radius="2"/></graph>
                  <mathInput name="mi" bindValueTo="$P"/>
                  <mathInput name="cc" bindValueTo="$c.center"/>
                  <math name="m">x+1</math>
                  <mathInput name="mm" bindValueTo="$m"/>"#;
        expect { "mi.expr" = "(1, 2)", "cc.expr" = "(3, 4)" }
        request { "mi.expr" = "(5, 6)" }
        expect { "P.x" = 5, "P.y" = 6, "mi.expr" = "(5, 6)" }
        request { "cc.expr" = "(7, -8)" }
        expect { "c.centerX" = 7, "c.centerY" = -8 }
        request { "mi.expr" = "(1, 2, 3)" }
        dropped(1)
        expect { "P.x" = 5, "P.y" = 6 }
        request { "mm.expr" = "y^2" }
        expect { "m.expr" = "y^2" }
    }

    // ADR 0098: only a literal `splitSymbols`.
    case "splitSymbols written with a reference is an error at it" {
        doenet r#"<booleanInput name="b"/><mathInput name="mi" splitSymbols="$b"/>"#;
        diagnostics["doenet-e0090"]
    }

    // #2996: what is typed, the prefill and prefillLatex are read with the
    // input's settings; x, y and z are its entries; numItems counts a list
    // input's items.
    case "reading settings, prefillLatex and entries" {
        doenet r#"<mathInput name="a" prefill="5E+1" parseScientificNotation/>
                  <mathInput name="b" prefillLatex="x^{2}"/>
                  <mathInput name="c" prefill="(1,2)"/>
                  <mathInput name="d" list/>
                  <mathInput name="e" list prefill="1,2,3"/>"#;
        expect { "a.value" = 50, "b.expr" = "x^2", "c.x" = "1", "c.y" = "2",
                 "d.numItems" = 0, "e.numItems" = 3 }
    }

    // Its `prefillLatex` read back as written, `""` unwritten (ADR 0124).
    case "prefillLatex reads back as written" {
        doenet r#"<mathInput name="a" prefillLatex="\frac{1}{2}"><label>a</label></mathInput>
                  <mathInput name="b"><label>b</label></mathInput>
                  <text name="t">$a.prefillLatex</text><text name="u">$b.prefillLatex</text>"#;
        expect { "t.value" = "\\frac{1}{2}", "u.value" = "" }
    }

    // A typed tuple writing one value twice: the first write wins
    // (INTERACTION-2.4), with no warning at load (#3163).
    case "a typed tuple writing one value twice: the first write wins" {
        doenet r#"<number name="a">1</number><math name="m">($a,$a)</math><mathInput name="mi">$m</mathInput>"#;
        request { "mi.expr" = "(3,5)" }
        expect { "a.value" = 3 }
    }

    // A typed tuple writes the entries that run backward; one through a
    // power has no way back and is left (INTERACTION-2.4).
    case "a typed tuple writes the entries that run backward" {
        doenet r#"<number name="a">2</number><number name="b">3</number><math name="m">($a^2,$b)</math><mathInput name="mi">$m</mathInput>"#;
        request { "mi.expr" = "(5,6)" }
        dropped(1)
        expect { "a.value" = 2, "b.value" = 6 }
    }

    // Bound to a number, which has no expression, what it shows while
    // nothing is typed is that number.
    case "immediateValue of an input bound to a number is that number" {
        doenet r#"<number name="n">5</number><mathInput name="a">$n</mathInput><mathInput name="b"/>
                  <math name="m">$a.immediateValue</math><text name="t">[$a.immediateValue] [$b.prefill]</text>"#;
        expect { "m.expr" = "5", "t.value" = "[5] [＿]" }
        request { "a.value" = 8 }
        expect { "m.expr" = "8", "t.value" = "[8] [＿]" }
    }

    // Its content a formula of a reference: an entry is written back
    // through it (mathInput.child-formula, #3601).
    case "content mixing text and a reference is a formula written back through" {
        doenet r#"<math name="m">x</math><number name="n">3</number>
                  <mathInput name="mi"><label>a</label>2$m+1</mathInput>
                  <mathInput name="mj"><label>b</label>2$n+1</mathInput>"#;
        expect { "mi.expr" = "2 x + 1", "mj.value" = 7 }
        request { "mi.expr" = "2y+1" }
        expect { "m.expr" = "y", "mi.expr" = "2 y + 1" }
        request { "mj.expr" = "11" }
        expect { "n.value" = 5, "mj.value" = 11 }
    }

    // Its content comes before `bindValueTo` (INTERACTION-1.1, #3607).
    case "content comes before bindValueTo" {
        doenet r#"<math name="m">x</math><number name="n">3</number>
                  <mathInput name="mi" bindValueTo="$m"><label>a</label>y</mathInput>
                  <mathInput name="mj" bindValueTo="$m"><label>b</label>$n</mathInput>
                  <mathInput name="mk" bindValueTo="$m"><label>c</label></mathInput>"#;
        expect { "mi.expr" = "y", "mj.value" = 3, "mk.expr" = "x" }
        request { "mi.expr" = "2z" }
        expect { "mi.expr" = "2 z", "m.expr" = "x" }
        request { "mj.value" = 5 }
        expect { "n.value" = 5, "m.expr" = "x" }
    }

    // `list` is read at load: an error at a reference there, and the input
    // a plain one (TYPES-2.5, #3625).
    case "list written with a reference is an error, and the input is plain" {
        doenet r#"<booleanInput name="b"><label>b</label></booleanInput>
                  <mathInput name="mi" list="$b" prefill="x"><label>a</label></mathInput>"#;
        diagnostics["doenet-e0090"]
        expect { "mi.expr" = "x" }
    }

    // Math with references in it is followed as one reference is, and never
    // written through (INTERACTION-1.2, #3649).
    case "a prefill of math with references is followed until an entry" {
        doenet r#"<mathInput name="m" prefill="2"/><mathInput name="n" prefill="$m+x"/>
                  <mathInput name="o" prefill="$m+1"/>"#;
        expect { "n.expr" = "2 + x", "o.expr" = "2 + 1", "o.value" = 3 }
        request { "m.expr" = "5" }
        expect { "n.expr" = "5 + x", "o.expr" = "5 + 1" }
        request { "o.expr" = "10" }
        expect { "m.expr" = "5", "o.expr" = "10" }
        request { "m.expr" = "y" }
        expect { "n.expr" = "y + x", "o.expr" = "10" }
    }

    // A point's coordinate written as math of no reference is the author's
    // value, which typing changes as it changes a number written there.
    case "bound to a symbolic coordinate, typing writes it" {
        doenet r#"<point name="Q">(2x,2)</point><mathInput name="mi" bindValueTo="$Q.x"/>"#;
        expect { "mi.expr" = "2 x" }
        request { "mi.expr" = "3y" }
        expect { "mi.expr" = "3 y" }
    }

    // VALUES-1.4, INTERACTION-1.1 (#4317): the input is bound to a blank, and
    // an entry is its own.
    case "bound to a boolean, or starting as one, it is a blank with a warning" {
        doenet r#"<list name="bl" type="boolean">true false</list><boolean name="b">true</boolean>
                  <mathInput name="i" bindValueTo="$bl[1]"/><mathInput name="j">$b</mathInput><mathInput name="k" prefill="$b"/>"#;
        diagnostics ["doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "i.expr" = "", "j.expr" = "", "k.expr" = "" }
        request { "i.expr" = "0" }
        request { "j.expr" = "x" }
        expect { "i.expr" = "0", "j.expr" = "x", "k.expr" = "", "bl[1].value" = 1, "b.value" = 1 }
    }

    // The coordinate is the number `$a`, or computed from it, which no math
    // that is no number is written to; a point's entry is taken whole or not.
    case "bound to a point over a number, an entry that is no number is refused whole" {
        doenet r#"<number name="a">1</number><point name="P">($a,2$a)</point><point name="Q">($a,5)</point>
                  <mathInput name="x">$P.x</mathInput><mathInput name="y">$P.y</mathInput><mathInput name="q">$Q</mathInput>"#;
        request { "x.expr" = "z+1" }
        dropped(1)
        request { "y.expr" = "z+1" }
        dropped(1)
        request { "q.expr" = "(z,7)" }
        dropped(1)
        expect { "a.value" = 1.0, "Q.y" = 5.0 }
        request { "q.expr" = "(4,7)" }
        expect { "a.value" = 4.0, "Q.y" = 7.0, "P.y" = 8.0 }
    }

    // The constraint moves a number, and leaves a math that is none.
    case "bound to a coordinate on a grid, an entry that is no number is taken" {
        doenet r#"<point name="P">(1,2)<constrainToGrid/></point><mathInput name="i">$P.x</mathInput><text name="s">$P</text>"#;
        request { "i.expr" = "z+1" }
        expect { "s.value" = "(z + 1, 2)" }
        request { "i.expr" = "3.2" }
        expect { "s.value" = "(3, 2)" }
    }

    // An extend is its source, and a copy a `<math>` of its own.
    case "bound to an extend or a copy of a math that is a number, an entry is written" {
        doenet r#"<math name="m">3</math><math name="c" extend="$m"/><math name="d" copy="$m"/>
                  <mathInput name="i">$c</mathInput><mathInput name="j">$d</mathInput><text name="s">$m, $c, $d</text>"#;
        request { "i.expr" = "x" }
        expect { "s.value" = "x, x, 3" }
        request { "j.expr" = "7" }
        expect { "s.value" = "x, x, 7" }
    }

    // VALUES-1.2, DIAGNOSTICS-2.2: the reader still has a box to enter in.
    case "a prefill that is no math is a warning, and the input blank" {
        doenet r#"<mathInput name="a" prefill="("><label>l</label></mathInput>
                  <mathInput name="b" format="latex" prefill="\frac{1"><label>l</label></mathInput>
                  <mathInput name="c" list prefill="(,1"><label>l</label></mathInput>
                  <mathInput name="d" prefill=")"><label>l</label></mathInput>
                  <text name="t">$a|$b|$c|$d.prefill|$d</text>"#;
        diagnostics["cells-bad-math", "cells-bad-math", "cells-bad-math", "cells-bad-math"]
        expect { "t.value" = "\u{ff3f}|\u{ff3f}||\u{ff3f}|\u{ff3f}" }
        request { "a.expr" = "3" }
        expect { "a.value" = 3 }
    }

    // A coordinate of a point a shape has, symbolic, shows in an input
    // bound to it as its math, as a reference to it does (C5).
    case "an input bound to a symbolic coordinate of a shape's point shows it" {
        doenet r#"<mathInput name="a" prefill="q"/>
                  <lineSegment name="l" endpoints="($a,0) (2,0)"/>
                  <mathInput name="mi">$l.midpoint.x</mathInput>
                  <mathInput name="mj">$l.endpoints[1].x</mathInput>
                  <mathInput name="ms" bindValueTo="$s.midpoint.x"/>
                  <lineSegment name="s" endpoints="(0,0) (4,0)"/>
                  <text name="t">$l.midpoint</text><text name="u">$s.midpoint</text>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input"]
        expect { "mi.expr" = "(q + 2)/2", "mj.expr" = "q", "ms.expr" = "2" }
        // Typed, it translates the segment, as a write to its midpoint does.
        request { "mi.expr" = "5" }
        expect { "t.value" = "(5, 0)" }
        request { "ms.expr" = "3" }
        expect { "u.value" = "(3, 0)" }
    }
}
