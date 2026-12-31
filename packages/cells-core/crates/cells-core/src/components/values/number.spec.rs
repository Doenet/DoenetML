//! `<number>`: its content read as math and evaluated to a number, and a
//! literal number a request reaches written by it.

use crate::fmath;
use crate::spec;

spec! {
    number;

    // A list is not one value, whatever its count (LISTS-1.7, #4458): the
    // blank, with a warning at the reference; in brackets, a function's
    // arguments.
    case "a list of one where a number, an index or an attribute reads one value" {
        doenet r#"<list name="one" type="number">2</list><list name="l" type="number">5 6 7</list>
                  <number name="n">$one</number><number name="sum">$one + 1</number>
                  <number name="ix">$l[$one]</number><number name="most">max($one, 1)</number>
                  <number name="entry">$one[1] + 1</number><number name="ixe">$l[$one[1]]</number>"#;
        diagnostics["doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "most.value" = 2, "entry.value" = 3, "ixe.value" = 6 }
    }


    // A number or an integer whose content is a conditional is the value
    // of the case shown, missing while none holds (unit-circle, venn).
    case "a conditional in a number is the case it shows" {
        doenet r#"<mathInput name="y" prefill="1"/><number name="a">5</number><number name="b">7</number>
                  <integer name="i"><conditionalContent><case condition="$y < 0">$a</case><else>$b + 1</else></conditionalContent></integer>
                  <number name="n"><conditionalContent><case condition="$y > 2">1.5</case></conditionalContent></number>"#;
        expect { "i.value" = 8, "n.value" = crate::program::MISSING }
        request { "y.value" = -1 }
        expect { "i.value" = 5 }
        request { "y.value" = 3 }
        expect { "i.value" = 8, "n.value" = 1.5 }
    }

    // A text math reads as a math that is no number is NaN; one it reads
    // as the blank is the blank (VALUES-2.8, #4335).
    case "a number reading a text that is no number is NaN, a blank one blank" {
        doenet r#"<textInput name="ti" prefill="hello"/><number name="a">$ti</number>
                  <text name="ta" extend="$a.text"/><number name="b"><text></text></number>
                  <text name="tb" extend="$b.text"/>"#;
        expect { "ta.value" = "NaN", "tb.value" = "＿" }
        request { "ti.value" = "7" }
        expect { "a.value" = 7, "ta.value" = "7" }
    }

    // `i` is the imaginary unit, as `<math>i^2</math>` and its number read
    // it: what is real is its number, what isn't is NaN (what a complex
    // number is in a number is open, #3501).
    case "powers and products of i that are real are their number" {
        doenet r#"<number name="a">i^2</number><number name="b">(1+i)(1-i)</number>
                  <number name="c">|3+4i|</number><number name="d">i</number>
                  <mathInput name="t" prefill="2"/><number name="e">i^$t + 3</number>
                  <number name="m"><math>i^2</math></number>
                  <integer name="j">i^2</integer><number name="x">i^2 + x</number>
                  <list type="number" name="l">i^2 3</list><number name="l1">$l[1]</number>"#;
        diagnostics["cells-unsupported"]
        expect { "a.value" = -1, "b.value" = 2, "c.value" = 5, "d.value" = f64::NAN,
                 "e.value" = 2, "m.value" = -1, "j.value" = -1, "x.value" = f64::NAN,
                 "l1.value" = -1 }
        request { "t.value" = 4 }
        expect { "e.value" = 4 }
    }

    case "a display setting written as math text is read as math (ATTRIBUTES-1.1)" {
        doenet r#"<number name="n" displayDigits="2+2">1.23456</number>"#;
        expect { "n.displayDigits" = 4 }
    }

    case "its content is math text, evaluated" {
        doenet r#"<numberInput name="a" value="3"><label>a</label></numberInput>
                  <number name="lit">3</number>
                  <number name="n">2$a^2 - (1 + $a)/2</number>
                  <number name="k">4 * pi</number>"#;
        expect { "lit.value" = 3, "n.value" = 16, "k.value" = 4.0 * std::f64::consts::PI }
        request { "a.value" = 1 }
        expect { "n.value" = 1 }
    }

    case "a function of a literal is its value" {
        doenet r#"<number name="s">sin(1)</number>
                  <number name="c">5cos(2)</number>
                  <number name="r">sqrt(2)</number>
                  <number name="l">log(e^2)</number>
                  <number name="l10">log10(1000)</number>
                  <number name="x">exp(1)</number>
                  <number name="e">e</number>
                  <number name="t">arctan(1)</number>
                  <number name="sec">sec(0)</number>
                  <number name="acot">arccot(1)</number>
                  <number name="ab">abs(-3)</number>
                  <number name="ce">ceil(2.1)</number>
                  <number name="sh">cosh(0)</number>"#;
        expect {
            "s.value" = fmath::sin(1f64), "c.value" = 5.0 * fmath::cos(2f64), "r.value" = 2f64.sqrt(),
            "l.value" = 2, "l10.value" = 3, "x.value" = std::f64::consts::E,
            "e.value" = std::f64::consts::E, "t.value" = std::f64::consts::FRAC_PI_4,
            "sec.value" = 1, "acot.value" = std::f64::consts::FRAC_PI_4, "ab.value" = 3,
            "ce.value" = 3, "sh.value" = 1,
        }
    }

    case "a function of a number follows it" {
        doenet r#"<number name="t">1</number>
                  <mathInput name="mi" bindValueTo="$t"><label>t</label></mathInput>
                  <number name="s">5sin($t)</number>
                  <number name="c">cos($t)</number>"#;
        expect { "s.value" = 5.0 * fmath::sin(1f64), "c.value" = fmath::cos(1f64) }
        request { "mi.value" = 2 }
        expect { "s.value" = 5.0 * fmath::sin(2f64), "c.value" = fmath::cos(2f64) }
    }

    case "named constants and division by zero are numbers" {
        doenet r#"<number name="inf">Infinity</number>
                  <number name="inf2">∞ + 1</number>
                  <number name="pos">1/0</number>
                  <number name="neg">4/-0</number>
                  <number name="ee">e^2</number>"#;
        expect {
            "inf.value" = f64::INFINITY, "inf2.value" = f64::INFINITY,
            "pos.value" = f64::INFINITY, "neg.value" = f64::NEG_INFINITY,
            "ee.value" = std::f64::consts::E.powi(2),
        }
    }

    case "an indeterminate form is NaN" {
        doenet r#"<number name="a">0^0</number>
                  <number name="b">Infinity^0</number>
                  <number name="c">1^Infinity</number>
                  <number name="z">0</number>
                  <number name="d">$z^$z</number>
                  <number name="e">2^3</number>"#;
        expect {
            "a.value" = f64::NAN, "b.value" = f64::NAN, "c.value" = f64::NAN,
            "d.value" = f64::NAN, "e.value" = 8,
        }
    }

    case "a number reading a math cell holds the number its expression is" {
        // An entry inside a math input's value, a math list's entry, a
        // function's extremum; a number it names stays one a request
        // reaches.
        doenet r#"<mathInput name="mi" prefill="(1, 2, 3)"><label>m</label></mathInput>
                  <list name="ml">4 5 6</list>
                  <function name="f">x^4-8x^2+8</function>
                  <number name="n0">7</number>
                  <number name="n1" extend="$mi[2]"/>
                  <number name="n2" extend="$ml[3]"/>
                  <number name="n3">$f.maxima[1][2]</number>
                  <number name="n4">$mi[3]</number>
                  <number name="n5" extend="$n0"/>
                  <mathInput name="w" bindValueTo="$n5"><label>w</label></mathInput>"#;
        // What a reader types in `mi` may have no entry there: an info at
        // load (DIAGNOSTICS-2.9, #5180).
        diagnostics["doenet-i0054", "doenet-i0054"]
        expect { "n1.value" = 2, "n2.value" = 6, "n3.value" = 8, "n4.value" = 3 }
        request { "mi.expr" = "(1, x, 9)" }
        expect { "n1.value" = f64::NAN, "n4.value" = 9 }
        request { "w.value" = 4 }
        expect { "n0.value" = 4 }
    }

    case "an input bound to a literal number writes it" {
        doenet r#"<number name="n">3</number>
                  <mathInput name="mi" bindValueTo="$n"><label>n</label></mathInput>
                  <number name="twice">2 $n</number>"#;
        request { "mi.value" = 5 }
        expect { "n.value" = 5, "mi.value" = 5, "twice.value" = 10 }
    }

    case "an updateValue targeting a literal number sets it" {
        doenet r#"<number name="n">3</number>
                  <triggerSet name="t"><label>Go</label><updateValue target="$n" newValue="7"/></triggerSet>"#;
        act("t", "trigger")
        expect { "n.value" = 7 }
    }

    case "dragging a point whose coordinate is a literal number writes it" {
        doenet r#"<number name="n">3</number>
                  <graph><point name="p">($n, 0)</point></graph>"#;
        request { "p.coords" = (8, 0) }
        expect { "n.value" = 8 }
    }

    case "a request through a lowered expression lands on the number it reads" {
        doenet r#"<number name="n">1</number>
                  <number name="m">3$n + 2</number>
                  <mathInput name="mi" bindValueTo="$m"><label>m</label></mathInput>"#;
        expect { "m.value" = 5 }
        request { "mi.value" = 14 }
        expect { "n.value" = 4, "m.value" = 14 }
    }

    // Numeric math reads a text as the number it writes, never its
    // string id: NaN for `hi`, which is no number (VALUES-2.8, #4335).
    case "a text inside its math is the number it writes" {
        doenet r#"<text name="t">hi</text><number name="o">-$t</number>
                  <text name="u">2</text><number name="p">-$u</number>"#;
        expect { "o.value" = f64::NAN, "p.value" = -2 }
    }

    // ADR 0058: a literal is the number it means, a reference follows
    // what it names.
    case "display settings are values" {
        doenet r#"<mathInput name="k" prefill="3"><label>k</label></mathInput>
                  <number name="n" displayDecimals="$k" displaySmallAsZero>1.23456</number>"#;
        // Read from an input: an info at load (#3494).
        diagnostics["cells-setting-default"]
        expect { "n.displayDecimals" = 3, "n.displaySmallAsZero" = 1e-14 }
        request { "k.expr" = "5" }
        expect { "n.displayDecimals" = 5 }
    }

    // Where it is drawn in a graph, its anchor.
    case "a copy shares its referent's anchor unless it gives its own" {
        doenet r#"<graph>
                    <number name="n" anchor="(1,2)">3</number>
                    <number name="same" extend="$n" />
                    <number name="own" extend="$n" anchor="(5,6)" />
                  </graph>"#;
        expect { "same.anchorX" = 1, "own.anchorX" = 5 }
        request { "n.anchorX" = 4 }
        expect { "same.anchorX" = 4, "own.anchorX" = 5 }
    }

    // ADR 0095, as the current core computes them.
    case "a negative base to a power with an odd denominator is the real root" {
        doenet r#"<number name="n1">(-8)^(1/3)</number>
                  <number name="n2">(-27)^(-2/3)</number>
                  <number name="n3">(-32)^(3/5)</number>
                  <number name="n4">(-4)^(1/2)</number>"#;
        diagnostics["cells-unsupported"]
        expect { "n1.value" = -2, "n2.value" = 1.0 / 9.0, "n3.value" = -8, "n4.value" = f64::NAN }
    }

    case "calls over numbers are their operators" {
        doenet r#"<numberInput name="a" value="2.6"><label>a</label></numberInput>
                  <numberInput name="b" value="-4"><label>b</label></numberInput>
                  <number name="r">round($a)</number>
                  <number name="f">floor($a) + 1</number>
                  <number name="lo">min($a, $b, 0)</number>
                  <number name="hi">max($a, 2$b)</number>
                  <number name="c">clamp(3$a, -2*3, 6)</number>
                  <number name="k">max(1, round(2.5)) + floor(-0.5)</number>"#;
        expect {
            "r.value" = 3, "f.value" = 3, "lo.value" = -4, "hi.value" = 2.6, "c.value" = 6,
            "k.value" = 2,
        }
        request { "a.value" = 0.5 }
        expect { "r.value" = 1, "f.value" = 1, "lo.value" = -4, "hi.value" = 0.5, "c.value" = 1.5 }
    }

    // ADR 0089: numeric math does not read a value of several cells.
    case "a point in its math is refused" {
        doenet r#"<point name="P">(1,2)</point><number name="n">$P + 1</number>"#;
        diagnostics["cells-bad-math"]
    }

    // VALUES-2.5: `valueOnBlank` is the value when it would be `＿`; a NaN
    // from a computation stays.
    case "valueOnBlank" {
        doenet r#"<mathInput name="mi"><label>m</label></mathInput>
                  <number name="n" valueOnBlank="0">$mi</number>
                  <number name="z" valueOnBlank="7">0/0</number>
                  <integer name="i" valueOnBlank="2">$mi</integer>
                  <boolean name="b">isblank($n)</boolean>"#;
        expect { "n.value" = 0, "i.value" = 2, "b.value" = 0, "z.value" = f64::NAN }
        request { "mi.expr" = "3.6" }
        expect { "n.value" = 3.6, "i.value" = 4 }
    }

    // A math held where a number is read is the number it evaluates to,
    // never its handle read as a number: an untyped list's entries are
    // maths, and a point's coordinate or a circle's radius may hold one.
    case "a number of a coordinate or a radius that holds a list's math entry is its value" {
        doenet r#"<list name="l">5 6</list>
                  <point name="Q" x="$l[2]" y="3"/><number name="a">$Q.x</number>
                  <circle name="C" radius="$l[1]"/><number name="r">$C.radius</number>
                  <number name="d">$C.diameter</number>
                  <mathInput name="n" bindValueTo="$a"><label>a</label></mathInput>"#;
        expect { "a.value" = 6, "r.value" = 5, "d.value" = 10 }
        request { "n.value" = 9 }
        expect { "a.value" = 9, "Q.x" = 9 }
        request { "C.radius" = 2 }
        expect { "r.value" = 2, "d.value" = 4, "a.value" = 9 }
    }

    // A numeric attribute written as an untyped list's entry is the
    // number that entry is, whichever planner reads it: never the entry's
    // math handle read as a number (`$l[1]` was 0, `$l[2]` 1).
    case "a numeric attribute that is a math list's entry is its number" {
        doenet r#"<list name="l">2 3</list>
                  <clampNumber name="c" upperValue="$l[1]">9</clampNumber>
                  <wrapNumberPeriodic name="w" upperValue="$l[2]">7</wrapNumberPeriodic>
                  <round name="r" numDecimals="$l[1]">2.71828</round>
                  <sequence name="s" from="$l[1]" to="$l[2]"/>
                  <graph><line name="ln" slope="$l[1]" through="(0,0)"/></graph>
                  <number name="s1">$s[1]</number><number name="s2">$s[2]</number>"#;
        expect {
            "c.value" = 2, "w.value" = 1, "r.value" = 2.72, "s1.value" = 2, "s2.value" = 3,
            "ln.slope" = 2,
        }
    }

    case "a text comparison counts in arithmetic with convertBoolean" {
        doenet r#"<textInput name="t" prefill="7"><label>t</label></textInput><mathInput name="m" prefill="1"><label>m</label></mathInput>
                  <number name="a" convertBoolean>($t = 7) + 1</number>
                  <number name="b" convertBoolean>($t = 7) + ($t != 7)</number>
                  <number name="c" convertBoolean>3($t = hi) - 1</number>
                  <number name="d" convertBoolean>($t = 7 and $m = 1) + 1</number>"#;
        expect { "a.value" = 2, "b.value" = 1, "c.value" = -1, "d.value" = 2 }
        request { "t.value" = "hi" }
        expect { "a.value" = 1, "b.value" = 1, "c.value" = 2, "d.value" = 1 }
    }

    // `true` and `false` are 1 and 0 only where booleans are counted
    // (`convertBoolean`, VALUES-1.4); else a number reads them as a math
    // does, NaN (VALUES-2.8), as the current core's.
    case "a true or false written in it is a number only with convertBoolean" {
        doenet r#"<number name="a">true</number><number name="b">FALSE</number><integer name="i">true</integer>
                  <number name="c" convertBoolean>true</number><number name="d" convertBoolean>False</number>"#;
        expect { "a.value" = f64::NAN, "b.value" = f64::NAN, "i.value" = f64::NAN, "c.value" = 1, "d.value" = 0 }
    }
}
