//! `<evaluate function="$f" input="..">`: the function at its inputs,
//! symbolic or numeric as the function is (ADR 0081), its `value` the
//! number that is.

use crate::spec;

spec! {
    evaluate;

    // Its formula: the function's at its inputs, evaluated symbolically;
    // a piecewise function's, and with no function, the blank, as the
    // current core's.
    case "its formula" {
        doenet r#"<function name="f">x^2+a</function><function name="g" variables="s t">s t</function>
                  <piecewiseFunction name="p"><function>x^2</function></piecewiseFunction>
                  <evaluate name="e1" function="$f" input="3"/><evaluate name="e2" function="$g" input="2 z"/>
                  <evaluate name="e3" function="$p" input="-2"/><evaluate name="e4" input="3"/>
                  <text name="o">$e1.formula | $e2.formula | $e3.formula | $e4.formula</text>"#;
        expect { "o.value" = "a + 9 | 2 z | ＿ | ＿" }
    }

    case "a symbolic math at a number follows both" {
        doenet r#"<numberInput name="a" value="2"><label>a</label></numberInput>
                  <numberInput name="t" value="3"><label>t</label></numberInput>
                  <math name="f">x^2 + $a</math>
                  <evaluate name="e" function="$f" input="$t"/>
                  <graph><point name="p" x="$t" y="$e"/></graph>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input", "cells-position-from-input"]
        expect { "e.value" = 11 }
        request { "t.value" = 4 }
        expect { "e.value" = 18 }
        request { "a.value" = 1 }
        expect { "e.value" = 17 }
        // No inverse through the evaluation: dragging the point moves
        // only its x.
        request { "p.coords" = (2, 5) }
        dropped(1)
        expect { "t.value" = 2, "e.value" = 5 }
    }

    case "an evaluation of a math input, read in a math" {
        doenet r#"<mathInput name="mi" prefill="x^2"><label>m</label></mathInput>
                  <numberInput name="t" value="2"><label>t</label></numberInput>
                  <evaluate name="e" function="$mi" input="$t"/>
                  <math name="m" simplify>$e x + $mi</math>"#;
        expect { "e.value" = 4, "m.expr" = "x^2 + 4 x" }
        request { "mi.expr" = "x^3" }
        expect { "m.expr" = "x^3 + 8 x" }
    }

    case "a function of several variables takes its inputs in order" {
        doenet r#"<function name="h" variables="s t">s - t</function>
                  <math name="m">$$h(5, 3)</math>
                  <math name="sym">$$h(q, 3)</math>
                  <function name="k" variables="u v"><evaluate function="$h" input="u v"/> + 1</function>
                  <evaluate name="k1" function="$k" input="7 2"/>
                  <evaluate name="h1" function="$h" input="5, 3"/>"#;
        expect {
            "m.value" = 2, "sym.expr" = "q - 3", "k1.value" = 6,
            "h1.value" = 2,
        }
    }

    case "a free symbol of the formula stays free" {
        doenet r#"<function name="g" variables="t">t + x</function>
                  <math name="m">$$g(2)</math>
                  <function name="h" variables="s">$$g(s) + 1</function>
                  <evaluate name="h1" function="$h" input="3"/>"#;
        expect { "m.expr" = "x + 2", "h1.expr" = "x + 4", "h1.value" = f64::NAN }
    }

    case "a function defined by an evaluation is one formula" {
        doenet r#"<function name="f">x^2</function>
                  <function name="g">$$f(x + 1) + 1</function>
                  <evaluate name="g2" function="$g" input="2"/>"#;
        expect { "g2.value" = 10 }
    }

    case "at a symbol, an expression" {
        doenet r#"<function name="f">x^2</function>
                  <evaluate name="e" function="$f" input="y"/>"#;
        expect { "e.expr" = "y^2", "e.value" = f64::NAN }
    }

    // ADR 0095.
    case "a numeric function at a pole is an infinity" {
        doenet r#"<function name="f1" symbolic="false">1/x</function>
                  <function name="f2" symbolic="false">1/(-x)</function>
                  <function name="f5" symbolic="false">1/(x(x-1))</function>
                  <evaluate name="a" function="$f1" input="0" />
                  <evaluate name="b" function="$f2" input="0" />
                  <evaluate name="c" function="$f5" input="0" />
                  <evaluate name="d" function="$f5" input="1" />"#;
        expect {
            "a.value" = f64::INFINITY, "b.value" = f64::NEG_INFINITY,
            "c.value" = f64::NEG_INFINITY, "d.value" = f64::INFINITY,
        }
    }

    // ADR 0104: a `<function simplify="none">`'s value, simplified or
    // expanded by its `<evaluate>`, as the current core's (a math).
    case "it simplifies or expands its value as written" {
        doenet r#"<function name="f" simplify="none">(x+1)^2 + 0 x</function>
                  <evaluate name="plain" function="$f" input="y" forceSymbolic/>
                  <evaluate name="s" function="$f" input="y" forceSymbolic simplify/>
                  <evaluate name="e" function="$f" input="y" forceSymbolic expand/>"#;
        expect { "plain.expr" = "(y + 1)^2 + 0 y", "s.expr" = "(y + 1)^2", "e.expr" = "y^2 + 2 y + 1" }
    }
    case "an evaluation of a function no formula inlines is a leaf, as inlining reads" {
        // `g` extends `f`, so `$$g(3)` is built as an <evaluate> whose
        // value the math reads; `$$f(3)` is inlined. The two agree, and
        // follow the input both read.
        doenet r#"<numberInput name="c" value="2"><label>c</label></numberInput>
                  <function name="f">x^2 + $c</function>
                  <function name="g" extend="$f"/>
                  <math name="a">$$f(3) + 1</math>
                  <math name="b">$$g(3) + 1</math>
                  <math name="s" simplify>$$g(q) - q^2</math>"#;
        expect { "a.value" = 12, "b.value" = 12, "s.expr" = "2" }
        request { "c.value" = 5 }
        expect { "a.value" = 15, "b.value" = 15, "s.expr" = "5" }
    }

    case "an evaluation as an answer's content" {
        doenet r#"<function name="f">x^2</function>
                  <function name="g" extend="$f"/>
                  <answer name="ans"><mathInput name="mi"/>$$g(2)</answer>"#;
        request { "mi.expr" = "4" }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 1 }
        request { "mi.expr" = "5" }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 0 }
    }
    case "in a condition, an evaluation of a function no formula inlines is its value" {
        doenet r#"<function name="f">x^2</function>
                  <function name="g" extend="$f"/>
                  <answer name="ans"><mathInput name="mi"/><award><when>$mi = $$g(2)</when></award></answer>
                  <boolean name="b">$$g(2) = 4</boolean><boolean name="c">$$g(2) = 5</boolean>"#;
        expect { "b.value" = 1, "c.value" = 0 }
        request { "mi.expr" = "4" }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 1 }
    }

    // Its text, LaTeX and shape, as a `<math>`'s: the current core's
    // `<evaluate>` is one (#2866).
    case "its text and shape read back as a math's" {
        doenet r#"<function name="f">x^2</function><evaluate name="e" function="$f" input="2"/>
                  <function name="g">(x,2x)</function><evaluate name="v" function="$g" input="2"/>
                  <text name="et">$e.text</text><text name="vt">$v.text</text><text name="vl">$v.latex</text>
                  <number name="r" extend="$v.numRows"/><number name="c" extend="$v.numColumns"/>
                  <number name="d" extend="$v.numDimensions"/><number name="er" extend="$e.numRows"/>"#;
        expect {
            "et.value" = "4", "vt.value" = "(2, 4)", "vl.value" = "\\left( 2, 4 \\right)",
            "r.value" = 2, "c.value" = 1, "d.value" = 2, "er.value" = 1,
        }
    }

    // Its `formula`: its function at its inputs as an expression,
    // symbolic whatever `forceNumeric` or the function's `symbolic` say;
    // the blank with no function (the current core's).
    case "formula is the function at the inputs, symbolic" {
        doenet r#"<function name="f">x^2+a</function><function name="h" symbolic="false">x^2</function>
                  <evaluate name="e" function="$f" input="3"/>
                  <evaluate name="n" forceNumeric function="$f" input="y"/>
                  <evaluate name="m" function="$h" input="t"/>
                  <evaluate name="g"/>
                  <text name="t">$e.formula|$n.formula|$m.formula|$g.formula</text>"#;
        expect { "t.value" = "a + 9|y² + a|t²|＿" }
    }

    // A math's `createVectors` and `createIntervals`, which the current
    // core's `<evaluate>` does not apply: accepted and read back (#2866).
    case "createVectors and createIntervals change nothing" {
        doenet r#"<function name="f">(x, 2x)</function>
                  <evaluate name="v" function="$f" input="1" createVectors/>
                  <evaluate name="i" function="$f" input="1" createIntervals/>
                  <number name="d" extend="$i.numDimensions"/>
                  <text name="t">$v.createVectors $i.createIntervals</text>"#;
        expect { "v.expr" = "(1, 2)", "i.expr" = "(1, 2)", "d.value" = 2, "t.value" = "true true" }
    }

    // The text of its `input` read as a `<math>`'s, by its
    // `splitSymbols`, `functionSymbols` and `parseScientificNotation`, as
    // the current core's (#2866).
    case "its input's text is read as a math's" {
        doenet r#"<function name="g">x^2</function><function name="f" variables="x y">x+y</function>
                  <evaluate name="e" function="$g" input="1.2E1" parseScientificNotation/>
                  <evaluate name="s" function="$g" input="xy" splitSymbols="false"/>
                  <evaluate name="h" function="$g" input="h(2)" functionSymbols="h"/>
                  <evaluate name="t" function="$f" input="1E1, 2E1" parseScientificNotation/>
                  <evaluate name="p" function="$g" input="xy"/>"#;
        expect { "e.value" = 144, "s.expr" = "xy^2", "h.expr" = "h(2)^2", "t.value" = 30, "p.expr" = "x^2 y^2" }
    }

    // True or false is no number a function takes (VALUES-1.4, #4581): the
    // blank, with a warning at the reference, one or a list of them.
    case "a boolean or a list of booleans given to a function is a blank" {
        doenet r#"<function name="f" variables="x y">x+y</function><function name="g">x^2</function>
                  <list name="bl" type="boolean">true false</list><boolean name="b">true</boolean>
                  <number name="k" convertBoolean>$bl[1]</number>
                  <evaluate name="l" function="$f" input="$bl"/><evaluate name="o" function="$g" input="$b"/>
                  <evaluate name="c" function="$f" input="$k 2"/>"#;
        diagnostics["doenet-w0203", "doenet-w0203"]
        expect { "l.value" = crate::program::MISSING, "c.value" = 3 }
    }

    // A conditional given to a function is what it shows, no input while it
    // shows nothing (LISTS-1.7, CHOICES-1.8, #4581): the hidden value never
    // reaches the function.
    case "a conditional given to a function is what it shows" {
        doenet r#"<number name="b">0</number><function name="f" variables="x y">x+y</function>
                  <conditionalContent name="c"><case condition="$b = 1"><math>1</math></case></conditionalContent>
                  <conditionalContent name="d"><case condition="$b = 1"><math>1</math></case><case condition="$b = 0"><math>7</math></case></conditionalContent>
                  <conditionalContent name="l"><case condition="$b = 1"><list>1 2</list></case><case condition="$b = 0"><list>3 4</list></case></conditionalContent>
                  <evaluate name="h" function="$f" input="$c 4"/><evaluate name="i" function="$f" input="$d 4"/>
                  <evaluate name="j" function="$f" input="$l"/>"#;
        expect { "h.expr" = "＿", "i.value" = 11, "j.value" = 7 }
    }

    // A list of a length a value gives is its items beside another input too,
    // an input each (LISTS-1.7).
    case "a list of a live length beside another input is its items" {
        doenet r#"<function name="f" variables="x y">x+y</function><function name="h" variables="x y z">x+y+z</function>
                  <number name="n">2</number><list name="l"><sequence length="$n"/></list>
                  <evaluate name="a" function="$f" input="$l 7"/><evaluate name="b" function="$h" input="$l 7"/>
                  <evaluate name="c" function="$h" input="7 $l"/>"#;
        expect { "a.expr" = "＿", "b.value" = 10, "c.value" = 10 }
    }

    // A function and an interval are no arguments (#4655); a list of `<m>`s
    // is their maths (REFERENCES-2.2).
    case "a function or an interval given to a function is a blank, and a list of m's its maths" {
        doenet r#"<function name="f" variables="x y">x+y</function><function name="g">10x</function>
                  <interval name="iv">(1,2)</interval><list name="il"><interval>(1,2)</interval><interval>(3,4)</interval></list>
                  <list name="ml"><m>x</m><m>y</m></list>
                  <evaluate name="a" function="$g" input="$f"/><evaluate name="b" function="$g" input="$iv"/>
                  <evaluate name="c" function="$f" input="$il"/><evaluate name="d" function="$f" input="$ml"/>"#;
        diagnostics["doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "a.expr" = "10 ＿", "b.expr" = "10 ＿", "c.expr" = "＿", "d.expr" = "x + y" }
    }

    // A point, an entry and a value are each one argument, and a list its
    // items (LISTS-1.7): a wrong count of them is a warning.
    case "a wrong count of referenced arguments is a warning" {
        doenet r#"<function name="f" variables="x y">x+y</function><function name="g">x^2</function>
                  <point name="P">(1,2)</point><list name="l">2 5</list>
                  <evaluate name="a" function="$f" input="$P"/><evaluate name="b" function="$g" input="$l"/>
                  <evaluate name="c" function="$f" input="$l[1]"/><evaluate name="d" function="$f" input="$l"/>"#;
        diagnostics["doenet-w0249", "doenet-w0249", "doenet-w0249"]
        expect { "a.expr" = "＿", "b.expr" = "＿", "c.expr" = "＿", "d.value" = 7 }
    }

    // A math input's value, and a tuple, are one input whatever they hold
    // (LISTS-1.7): a function of two variables given one is a blank, a
    // warning, or an error at a written `input` (#5234).
    case "an input's value and a tuple are one input" {
        doenet r#"<setup><function name="f" variables="x y">x^2/y^3</function></setup>
                  <mathInput name="t" prefill="(2,3)"><label>t</label></mathInput><mathInput name="a" prefill="2"><label>a</label></mathInput><mathInput name="b" prefill="3"><label>b</label></mathInput>
                  <evaluate name="e1" function="$f" input="$t"/><evaluate name="e2" function="$f" input="($a, $b)"/>"#;
        diagnostics["doenet-w0249", "doenet-w0249"]
        expect { "e1.value" = crate::program::MISSING, "e2.value" = crate::program::MISSING }
        request { "t.expr" = "(-3, 5)" }
        expect { "e1.value" = crate::program::MISSING }
    }
}
