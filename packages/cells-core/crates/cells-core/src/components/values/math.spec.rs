//! `<math>`: an expression, its `value` the number it is (NaN with a free
//! symbol), read from its text as the current core reads it (ADR 0083),
//! and a request through it landing on the numbers it reads.

use crate::fmath;
use crate::spec;

spec! {
    math;

    case "a numeric math is its number, and a request through it lands on what it reads" {
        doenet r#"<numberInput name="a" value="2"><label>a</label></numberInput>
                  <math name="m">3$a + 2</math>
                  <mathInput name="mi" bindValueTo="$m"><label>m</label></mathInput>"#;
        expect { "m.value" = 8 }
        request { "mi.value" = 14 }
        expect { "a.value" = 4, "m.value" = 14 }
    }

    // The minus sign `−` (U+2212) is `-`, as the current core reads it.
    // CORE-REQUESTS row 116: an extend of another type's value takes the
    // math's own simplify, as an extend of a math does.
    case "an extend of a product or a sum takes its own simplify" {
        doenet r#"<product name="p">x 3y</product><sum name="s">x x</sum>
                  <math name="mp" extend="$p" simplify/><math name="ms" extend="$s" simplify/>
                  <math name="raw" extend="$p"/>"#;
        expect { "mp.expr" = "3 x y", "ms.expr" = "2 x", "raw.expr" = "x * 3 y" }
    }

    // #2984: a setting a reference names reads the type's default where
    // nothing gives it, as the current core's; a sole child's still
    // holds (`<math>$w</math>`).
    case "a display setting not given reads as its type's default" {
        doenet r#"<math name="b">x</math><mathInput name="mi"/><round name="r">1.234</round>
                  <math name="e" displayDecimals="4">x</math>
                  <math name="w" displayDigits="5">1.23456789</math><math name="c">$w</math>
                  <number name="d1">$b.displayDigits</number><number name="d2">$b.displayDecimals</number>
                  <number name="d3">$b.displaySmallAsZero</number><number name="d4">$mi.displayDigits</number>
                  <number name="d5">$mi.displaySmallAsZero</number><number name="d6">$r.displayDigits</number>
                  <number name="d7">$e.displayDigits</number><number name="d8">$c.displayDigits</number>"#;
        expect {
            "d1.value" = 3, "d2.value" = 2, "d3.value" = 1e-14, "d4.value" = 10,
            "d5.value" = 0, "d6.value" = 14, "d7.value" = 3, "d8.value" = 5,
        }
    }

    case "the minus sign is a minus" {
        doenet r#"<number name="n">−2+5</number><math name="m">x−1</math><number name="v">$m</number>"#;
        expect { "n.value" = 3 }
    }

    // #3479: a lone `-0` is kept as written, and is still the number 0.
    case "a lone -0 is kept as written, and is 0" {
        doenet r#"<math name="m">-0</math><number name="n">$m + 1</number>"#;
        expect { "n.value" = 1 }
    }

    case "a symbolic math is its expression, which follows the numbers it reads" {
        doenet r#"<numberInput name="a" value="2"><label>a</label></numberInput>
                  <math name="f">x^2 + $a</math>
                  <number name="n">$f</number>"#;
        expect { "f.expr" = "x^2 + 2", "f.value" = f64::NAN, "n.value" = f64::NAN }
        request { "a.value" = 5 }
        expect { "f.expr" = "x^2 + 5" }
    }

    case "a math of a numeric math reads it as written" {
        doenet r#"<numberInput name="a" value="2"><label>a</label></numberInput>
                  <math name="m">$a + 1</math>
                  <math name="n">2$m</math>
                  <math name="g">$m + y</math>"#;
        // A numeric math has no expression, and shows its text as
        // written, its leaves' values in it (#3471); a math of it holds it
        // as written (math.content, VALUES-1.1), and computes its number.
        expect { "n.value" = 6, "m.expr" = "", "m.written" = "2 + 1", "n.written" = "2 (2 + 1)", "g.value" = f64::NAN, "g.expr" = "2 + 1 + y" }
    }

    case "a call over numbers is a number; a constant call or one over a symbol stays as written" {
        doenet r#"<numberInput name="t" value="1"><label>t</label></numberInput>
                  <math name="m">sin($t)</math>
                  <math name="m2">2cos($t) + 1</math>
                  <math name="c">sqrt(2)</math>
                  <math name="x">sin($t x)</math>"#;
        expect {
            "m.value" = fmath::sin(1f64), "m.expr" = "", "m.written" = "sin(1)", "m2.value" = 2.0 * fmath::cos(1f64) + 1.0,
            "c.expr" = "sqrt(2)", "x.expr" = "sin(1 x)",
        }
        request { "t.value" = 0.5 }
        expect { "m.value" = fmath::sin(0.5f64) }
    }

    case "a call the engine reads with other arguments is the engine's" {
        doenet r#"<numberInput name="a" value="2"><label>a</label></numberInput>
                  <math name="m">min($a)</math>
                  <math name="r">round($a, 1)</math>
                  <math name="x">round(x) + floor(x)</math>"#;
        expect { "m.value" = 2, "r.expr" = "round(2, 1)", "x.expr" = "round(x) + floor(x)" }
    }

    case "a call nothing reads is a warning, and the math a blank (DIAGNOSTICS-2.2)" {
        doenet r#"<numberInput name="a" value="2"><label>a</label></numberInput>
                  <math>clamp($a, 0)</math>
                  <math>clamp($a, $a, 1)</math>
                  <math>clamp($a, 2, 1)</math>
                  <math>max($a, 1</math>"#;
        diagnostics["cells-bad-math", "cells-bad-math", "cells-bad-math", "cells-bad-math"]
    }

    // #3509: an operator with nothing on one side is likely a typo, a
    // warning; the math holds the blank there.
    case "text that does not parse is a warning and a blank (DIAGNOSTICS-2.2); a missing operand is a blank, with a warning" {
        doenet r#"<math name="m">(1 + 2</math><math name="b">3 +</math><boolean name="k">isblank($m)</boolean>"#;
        diagnostics["cells-bad-math", "cells-missing-operand"]
        expect { "b.expr" = "3 + ＿", "k.value" = 1 }
    }

    case "a relation or a connective over references is held as written" {
        doenet r#"<mathInput name="i" prefill="1"><label>i</label></mathInput><mathInput name="j" prefill="x"><label>j</label></mathInput>
                  <math name="n">not ($i = 1)</math><math name="a">$i = 1 and $j &lt; 2</math>
                  <math name="o">$n or x</math><math name="c">0 &lt; $i &lt;= 5</math><math name="f">$i iff $j</math>
                  <math name="s" simplify>$i + 1 &lt; $j + $j</math>
                  <boolean name="b">$c = (0 &lt; 1 &lt;= 5)</boolean>"#;
        diagnostics[]
        expect { "n.expr" = "¬(1 = 1)", "a.expr" = "(1 = 1) and (x < 2)", "o.expr" = "(¬(1 = 1)) or x",
                 "c.expr" = "0 < 1 ≤ 5", "f.expr" = "1 ⟺ x", "s.expr" = "2 < 2 x", "b.value" = 1 }
        request { "i.expr" = "y" }
        expect { "n.expr" = "¬(y = 1)", "c.expr" = "0 < y ≤ 5", "b.value" = 0 }
    }

    case "simplify and expand" {
        doenet r#"<numberInput name="n" value="3"><label>n</label></numberInput>
                  <math name="s" simplify>$n x + 2x</math>
                  <math name="e" expand>(x + $n)^2</math>"#;
        expect { "s.expr" = "5 x", "e.expr" = "x^2 + 6 x + 9" }
        request { "n.value" = 2 }
        expect { "s.expr" = "4 x", "e.expr" = "x^2 + 4 x + 4" }
    }

    case "a tuple counts its entries" {
        doenet r#"<math name="t">(1, x, 3)</math><math name="p">(1, 2)</math><math name="s">x</math>"#;
        expect { "t.numDimensions" = 3, "p.numDimensions" = 2, "s.numDimensions" = 1 }
    }

    // VALUES-2.7: a text read as math keeps its own notation, or else
    // takes the reader's.
    case "a text read as math in its own notation" {
        doenet r#"<text name="tl" isLatex>\frac{x+1}{2}</text><math name="a" format="text">$tl</math>
                  <text name="t">\frac{x}{2}</text><math name="b" format="latex">$t</math>
                  <text name="u" isLatex="false">x/3</text><math name="c" format="latex">$u</math>
                  <text name="p">x+1</text><math name="d">2$p</math>"#;
        expect { "a.expr" = "(x + 1)/2", "b.expr" = "x/2", "c.expr" = "x/3", "d.expr" = "2 (x + 1)" }
    }

    // COPIES-1.5: a copy of a number prop holds the number it had.
    case "a math copy of a number prop" {
        doenet r#"<graph><point name="P">(1,2)</point></graph><p><math name="c" copy="$P.x"/></p>"#;
        expect { "c.value" = 1 }
        request { "P.x" = 5 }
        expect { "c.value" = 1 }
    }

    // COPIES-1.5 (#3477, #4444): a copy of a math-valued prop, or of an
    // entry of a list of maths, holds the math it had, and takes a write.
    case "a math copy of a math prop or entry" {
        doenet r#"<math name="m" simplify>x+x</math><math name="c" copy="$m.value"/>
                  <list name="l" type="math">y^2 3.5</list><math name="d" copy="$l[1]"/><math name="e" copy="$l[2]"/>
                  <mathInput name="mi" bindValueTo="$m"><label>m</label></mathInput>
                  <mathInput name="ci" bindValueTo="$c"><label>c</label></mathInput>"#;
        expect { "c.expr" = "2 x", "d.expr" = "y^2", "e.value" = 3.5 }
        request { "mi.expr" = "z" }
        expect { "m.expr" = "z", "c.expr" = "2 x" }
        request { "ci.expr" = "w + 1" }
        expect { "c.expr" = "w + 1", "m.expr" = "z" }
    }

    // LISTS-1.7: a list in brackets is its items, beside other entries.
    case "a list in a tuple is its items" {
        doenet r#"<list name="l">1 2</list><math name="a">($l, 7)</math>
                  <math name="b">{$l}</math><math name="d">(0, $l)</math>"#;
        expect { "a.expr" = "(1, 2, 7)", "b.expr" = "{1, 2}", "d.expr" = "(0, 1, 2)" }
    }

    // LISTS-2.9, INTERACTION-1.3 (#4706): each item written where it
    // stands, the value beside the list held as its own; an entry of
    // another count, or one that changes an item no write reaches, takes
    // nothing.
    case "a math of a list and a value in brackets is written item by item, all or none" {
        doenet r#"<setup><list name="l" type="math"/><list name="m" type="math">a b</list></setup>
                  <math name="b">($l, x)</math><math name="c">($m, x)</math>
                  <math name="s">[$m, x]</math>
                  <math name="p">($g, x)</math><collect name="g" componentType="math" from="$h"/>
                  <group name="h"><math>u</math><math>v</math></group>
                  <mathInput name="bi" bindValueTo="$b"><label>b</label></mathInput><mathInput name="ci" bindValueTo="$c"><label>c</label></mathInput>
                  <mathInput name="pi" bindValueTo="$p"><label>p</label></mathInput>"#;
        expect { "b.expr" = "x", "c.expr" = "(a, b, x)", "s.expr" = "[a, b, x]", "p.expr" = "(u, v, x)" }
        request { "bi.expr" = "y" }
        expect { "b.expr" = "y", "c.expr" = "(a, b, x)" }
        request { "ci.expr" = "(d,b,z)" }
        expect { "c.expr" = "(d, b, z)", "s.expr" = "[d, b, x]" }
        request { "ci.expr" = "(d,z)" }
        dropped(1)
        expect { "c.expr" = "(d, b, z)" }
        request { "pi.expr" = "(u,w,z)" }
        dropped(1)
        expect { "p.expr" = "(u, v, x)" }
        request { "pi.expr" = "(u,v,z)" }
        expect { "p.expr" = "(u, v, z)" }
    }

    case "a value in brackets beside a sequence stays as the sequence's length changes" {
        doenet r#"<number name="n">2</number><sequence name="l" length="$n"/>
                  <math name="r">($l, x)</math>
                  <mathInput name="ri" bindValueTo="$r"><label>r</label></mathInput><mathInput name="ni" bindValueTo="$n"><label>n</label></mathInput>"#;
        // The length is a number an input sets, which a reader may leave
        // no value it takes: an info at load (DIAGNOSTICS-2.9, #5180).
        diagnostics["cells-parameter-may-empty"]
        expect { "r.expr" = "(1, 2, x)" }
        request { "ri.expr" = "(1,2,y)" }
        request { "ni.value" = 3 }
        expect { "r.expr" = "(1, 2, 3, y)" }
        request { "ni.value" = 0 }
        expect { "r.expr" = "y" }
        request { "ri.expr" = "z" }
        request { "ni.value" = 1 }
        expect { "r.expr" = "(1, z)" }
    }

    case "format=latex reads LaTeX" {
        doenet r#"<math name="m" format="latex">\frac{x}{z}</math>
                  <math name="h" format="latex">\frac{1}{2}</math>
                  <math name="n" format="latex">2</math>"#;
        expect { "m.expr" = "x/z", "h.expr" = "1/2", "h.value" = 0.5, "n.value" = 2 }
    }

    case "LaTeX holding a reference or a math reads each as its value; a math inside takes the reading settings but the format" {
        doenet r#"<number name="a">2</number><math name="m" format="latex">\frac{$a}{z}</math>
                  <math name="n" format="latex">1+<math>pi x</math></math>
                  <math name="s" splitSymbols="false">ab+<math>cd</math></math>"#;
        expect { "m.expr" = "2/z", "n.expr" = "1 + π x", "s.expr" = "ab + cd" }
    }

    case "symbols split unless splitSymbols is false" {
        doenet r#"<math name="a">xyz</math>
                  <math name="b" splitSymbols="false">xyz</math>
                  <math name="c" splitSymbols="true">xyz</math>"#;
        expect { "a.expr" = "x y z", "b.expr" = "xyz", "c.expr" = "x y z" }
    }

    case "functionSymbols are applied" {
        doenet r#"<math name="a">h(x)</math>
                  <math name="b" functionSymbols="h">h(x)</math>"#;
        expect { "a.expr" = "h x", "b.expr" = "h(x)" }
    }

    case "a reading attribute bound to a reference is refused" {
        doenet r#"<booleanInput name="s"><label>s</label></booleanInput>
                  <math name="m" splitSymbols="$s">xyz</math>"#;
        diagnostics["doenet-e0090"]
    }

    case "text the compile does not read is the engine's" {
        doenet r#"<number name="n">3</number>
                  <math name="a">2x_1y_23+z_456</math>
                  <math name="b">a ± b</math>
                  <math name="c">x^() + /2</math>
                  <math name="d">$n x^()</math>"#;
        // `/2` has nothing on its left (#3509); `x^()` is a blank on purpose.
        diagnostics["cells-missing-operand"]
        expect {
            "a.expr" = "2 x_1 y_23 + z_456", "b.expr" = "a ± b",
            "c.expr" = "x^＿ + ＿/2", "d.expr" = "3 x^＿",
        }
    }

    case "an evaluation in math is its value, simplified (function.evaluate)" {
        doenet r#"<function name="f">x^2</function>
                  <math name="m">$$f(2) + 1</math>
                  <math name="s">$$f(y + 1)</math>
                  <math name="n">$$f($$f(2))</math>"#;
        expect { "m.value" = 5, "s.expr" = "(y + 1)^2", "n.value" = 16 }
    }

    case "an evaluation in math follows its input and the numbers its formula reads" {
        doenet r#"<numberInput name="a" value="2"><label>a</label></numberInput>
                  <numberInput name="n" value="3"><label>n</label></numberInput>
                  <function name="g">$a x + 1</function>
                  <math name="m">$$g($n) + 1</math>"#;
        expect { "m.value" = 8 }
        request { "n.value" = 5 }
        expect { "m.value" = 12 }
        request { "a.value" = -1 }
        expect { "m.value" = -3 }
    }

    // ADR 0104: `unordered` follows the referent into a comparison and
    // into a math holding one reference to it, unless that math says not
    // (`value_references.test.ts`).
    case "a math holding one reference to an unordered math is unordered" {
        doenet r#"<math name="u" unordered>(1,2)</math>
                  <boolean name="b1">$u = (2,1)</boolean>
                  <boolean name="b2">(1,2) = (2,1)</boolean>
                  <math name="m">$u</math>
                  <boolean name="b3">$m = (2,1)</boolean>
                  <math name="m3">$m</math>
                  <math name="o" unordered="false">$u</math>
                  <boolean name="b4">$o = (2,1)</boolean>
                  <math name="plain">(1,2)</math>"#;
        expect {
            "b1.value" = 1, "b2.value" = 0, "b3.value" = 1, "b4.value" = 0,
            "u.unordered" = 1, "m.unordered" = 1, "m3.unordered" = 1, "o.unordered" = 0,
            "plain.unordered" = f64::NAN,
        }
    }

    // ADR 0064 §1: a tuple is a math holding its entries.
    case "a tuple's entries are read by index and follow what they read" {
        doenet r#"<clampNumber name="c" lowerValue="0" upperValue="Infinity">5</clampNumber>
                  <math name="t">($c, 2, $c + 1)</math>
                  <number name="second">$t[2]</number>
                  <number name="n">$t.numDimensions</number>
                  <number name="first">$t[1]</number>
                  <number name="third">$t.x3</number>
                  <mathInput name="ci" bindValueTo="$c"><label>c</label></mathInput>"#;
        // An entry read by its deprecated name (PROPERTIES-1.5, #3448).
        diagnostics["cells-entry-name"]
        expect { "n.value" = 3, "third.value" = 6, "second.value" = 2 }
        // Clamped below at 0, through the projection inverse.
        request { "ci.value" = -4 }
        expect { "c.value" = 0, "first.value" = 0 }
        request { "ci.value" = 1e9 }
        expect { "third.value" = 1e9 + 1.0 }
    }

    // ADR 0058: a literal is the number it means, a reference follows
    // what it names, and one not written is not given.
    case "display settings are values" {
        doenet r#"<mathInput name="k" prefill="3"><label>k</label></mathInput>
                  <booleanInput name="pz"><label>pz</label></booleanInput>
                  <math name="m" displayDigits="$k" padZeros="$pz">3.123456x</math>
                  <math name="lit" displayDigits="5" displayDecimals="1" padZeros avoidScientificNotation="false">2</math>
                  <math name="none">2</math>"#;
        // Read from an input: an info at load (#3494).
        diagnostics["cells-setting-default"]
        expect {
            "m.displayDigits" = 3, "m.padZeros" = 0,
            "lit.displayDigits" = 5, "lit.displayDecimals" = 1, "lit.padZeros" = 1,
            "lit.avoidScientificNotation" = 0,
            "none.displayDigits" = f64::NAN, "lit.displayBlanks" = f64::NAN,
        }
        request { "k.expr" = "5", "pz.value" = 1 }
        expect { "m.displayDigits" = 5, "m.padZeros" = 1 }
    }

    // ADR 0043: constant math text that is no number as written is kept as
    // written; a number literal stays numeric.
    case "constant math text is kept as written, its value the number" {
        doenet r#"<math name="q">6/2</math><math name="three">3</math>
                  <math name="neg">-2.5</math><math name="r">sqrt(2)</math>"#;
        expect {
            "q.expr" = "6/2", "q.value" = 3, "three.expr" = "", "three.value" = 3,
            "neg.expr" = "", "neg.value" = -2.5, "r.value" = std::f64::consts::SQRT_2,
        }
    }

    // ADR 0095, as the current core shows them (`math.test.ts`, "simplify
    // math").
    case "simplify takes the current core's levels short of full" {
        doenet r#"<math name="none" simplify="none">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>
                  <math name="full" simplify="full">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>
                  <math name="numbers" simplify="numbers">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>
                  <math name="ordered" simplify="numbersPreserveOrder">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>
                  <math name="normal" simplify="normalizeorder">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math>"#;
        expect {
            "none.expr" = "1 x^2 - 3 + 0 x^2 + 4 - 2 x^2 - 3 + 5 x^2",
            "full.expr" = "4 x^2 - 2",
            "numbers.expr" = "-2 x^2 + x^2 + 5 x^2 - 2",
            "ordered.expr" = "x^2 + 1 - 2 x^2 - 3 + 5 x^2",
            "normal.expr" = "-2 x^2 + 0 x^2 + 1 x^2 + 5 x^2 - 3 - 3 + 4",
        }
    }

    // DIAGNOSTICS-2.8: an error at the attribute, and the math made as if
    // it were not written.
    case "a simplify keyword the math does not take is an error, and the math is made without it" {
        doenet r#"<math name="m" simplify="some">x+x</math>"#;
        diagnostics["cells-bad-keyword"]
        expect { "m.expr" = "x + x" }
    }

    // ADR 0104: `math.test.ts`, "display small numbers as zero by default".
    case "parseScientificNotation reads numbers in scientific notation" {
        doenet r#"<math name="s" parseScientificNotation>2x + (1E-15)y</math>
                  <math name="p">2x + (1E-15)y</math>"#;
        expect { "s.expr" = "2 x + 1 * 10^(-15) y", "p.expr" = "2 x + (1 E - 15) y" }
    }

    // `math.test.ts`, "simplify sqrt root of powers".
    case "it simplifies under its assumptions" {
        doenet r#"<math name="m1">sqrt(x^2)</math>
                  <math name="m1a" simplify extend="$m1" />
                  <math name="m1b" simplify extend="$m1" assumptions="x > 0" />
                  <math name="m1c" simplify extend="$m1" assumptions="x elementof R" />
                  <math name="m1d" simplify extend="$m1" assumptions="x ∈ R" />
                  <math name="m3">sqrt(32 x^2 y^5)</math>
                  <math name="m3b" simplify extend="$m3" assumptions="x > 0 and y > 0" />
                  <math name="m3c" simplify extend="$m3" assumptions="x > 0, y > 0" />"#;
        diagnostics["doenet-e0098"]
        expect {
            "m1a.expr" = "sqrt(x^2)", "m1b.expr" = "x", "m1c.expr" = "|x|", "m1d.expr" = "|x|",
            "m3.expr" = "sqrt(32 x^2 y^5)", "m3b.expr" = "4 x y^2 sqrt(2 y)",
            // Two written with a comma are an error, and not assumed (#5832).
            "m3c.expr" = "4 sqrt(2 x^2 y^5)",
        }
    }

    // ADR 0089: a reference inside symbolic math to a value of several
    // cells is a tuple, as the current core reads it.
    case "a point is a tuple that follows the point" {
        doenet r#"<graph><point name="P">(1,2)</point></graph>
                  <math name="m">$P</math>
                  <math name="m2">$P + x</math>
                  <math name="m3" simplify>2$P</math>
                  <math name="m4">$P.x + $P</math>"#;
        expect { "m.expr" = "(1, 2)", "m2.expr" = "(1, 2) + x", "m3.expr" = "(2, 4)", "m4.expr" = "1 + (1, 2)" }
        request { "P.coords" = (3, -4) }
        expect { "m.expr" = "(3, -4)", "m3.expr" = "(6, -8)" }
    }

    case "a vector and a tuple are tuples" {
        doenet r#"<graph><vector name="v">(1,2)</vector></graph><math name="m">2$v</math>
                  <math name="t">(1,2,3)</math><math name="mt">$t</math>"#;
        // A tuple's entries, not the cells past them.
        expect { "m.expr" = "2 (1, 2)", "mt.expr" = "(1, 2, 3)" }
    }

    // In brackets a list is its items written there (LISTS-2.9, ADR 0089's
    // amendment of 2026-12-21): `($nl)` the tuple of them; outside them it
    // is a type mismatch (LISTS-1.7, the case below).
    case "a list in brackets is its items written there" {
        doenet r#"<numberInput name="a" value="1"><label>a</label></numberInput>
                  <list type="number" name="nl">$a 2.5 3</list>
                  <math name="m">($nl)</math>
                  <math name="m2">($nl) + 1</math>
                  <list name="ml">x y+1 (a,b)</list>
                  <math name="mm">($ml) + 1</math>
                  <sequence name="s" to="4"/>
                  <math name="ms">($s)</math>
                  <list type="point" name="pl">(1,2) (3,4)</list>
                  <math name="mp">($pl)</math>
                  <math name="mp2">$pl[2]</math>"#;
        // A point list's entries are tuples, and an entry is one.
        expect {
            "m.expr" = "(1, 2.5, 3)", "m2.expr" = "(1, 2.5, 3) + 1", "mm.expr" = "(x, y + 1, (a, b)) + 1",
            "ms.expr" = "(1, 2, 3, 4)", "mp.expr" = "((1, 2), (3, 4))", "mp2.expr" = "(3, 4)",
        }
        request { "a.value" = 7 }
        expect { "m.expr" = "(7, 2.5, 3)" }
    }

    // A list outside brackets is no one value: the blank, with a warning
    // at the reference, whatever its count (LISTS-1.7).
    case "a list outside brackets is a type mismatch, whatever its count" {
        doenet r#"<list type="number" name="nl">1 2 3</list><math name="m">$nl + 1</math>
                  <list type="number" name="one">7</list><math name="m1">2 $one</math>"#;
        expect { "m.expr" = "＿ + 1", "m1.expr" = "2 ＿" }
        diagnostics["doenet-w0203", "doenet-w0203"]
    }

    case "a list of one in brackets is its value, and a list of none the blank" {
        doenet r#"<list type="number" name="one">7</list><math name="m">2 ($one)</math>
                  <list type="number" name="none"/><math name="m0">($none)</math>
                  <math name="m1">($none) + 1</math>
                  <list name="noneM"/><math name="m2">($noneM) + 1</math>"#;
        // Each empty list all a pair of brackets holds: an info (LISTS-2.9).
        diagnostics["doenet-i0064", "doenet-i0064", "doenet-i0064"]
        expect { "m.value" = 14, "m0.expr" = "＿", "m1.expr" = "＿ + 1", "m2.expr" = "＿ + 1" }
    }

    // A `<list>` copy's entries are planned from its referent's, so a list
    // of one is its value, a number.
    case "a copy of a list whose count only a build knows" {
        doenet r#"<list type="number" name="nl">1 2 3</list><list name="c" extend="$nl"/>
                  <math name="m">($c)</math>
                  <list type="number" name="one">1</list><list name="c1" extend="$one"/>
                  <math name="m1">($c1) + 1</math>
                  <list type="point" name="pl">(1,2)</list><list name="cp" extend="$pl"/>
                  <math name="mp">($cp) + 1</math>"#;
        expect { "m.expr" = "(1, 2, 3)", "m1.value" = 2, "mp.expr" = "(1, 2) + 1" }
    }

    case "a point in each iteration, and a collected point" {
        doenet r#"<repeatForSequence name="r" length="2" valueName="v"><point name="P">($v, 1)</point><math name="m">$P + x</math></repeatForSequence>
                  <group name="g"><point>(1,2)</point><point>(3,4)</point></group>
                  <collect name="c" from="$g" componentType="point"/>
                  <math name="mc">$c[2] + x</math>"#;
        expect { "r[2].m.expr" = "(2, 1) + x", "mc.expr" = "(3, 4) + x" }
    }

    // LISTS-2.9, #4279: each the expression it writes.
    case "a list of texts in brackets in a math is its texts read as maths" {
        doenet r#"<textInput name="i" prefill="x^2"/><list type="text" name="tl">$i 3x</list>
                  <math name="m">($tl)</math><math name="s">{$tl, 7}</math>"#;
        expect { "m.expr" = "(x^2, 3 x)", "s.expr" = "{x^2, 3 x, 7}" }
    }

    // ADR 0064 §1, ADR 0076 step 8: one cell per entry, a number where the
    // entry is numeric and a math cell where it is symbolic.
    // As written (math.content).
    case "a tuple holds its entries" {
        doenet r#"<math name="m">(1,2)</math><math name="m3">(1+1, 2, 3)</math>
                  <math name="sx">(x, 1)</math><math name="sxp">(x+1, 2)</math>"#;
        expect {
            "m.expr" = "(1, 2)", "m3.expr" = "(1 + 1, 2, 3)", "m3.numDimensions" = 3,
            "sx.expr" = "(x, 1)", "sxp.expr" = "(x + 1, 2)",
        }
    }

    // math.simplify: each level simplifies a tuple's entries as it does
    // any expression; `normalizeOrder` keeps `1 + 1` (CORE-REQUESTS 138,
    // 139). A write to a simplified tuple lands.
    // A value written to a simplified math of text alone shows
    // simplified, as the current core's (#4325); a reload keeps it.
    case "a value written to a simplified math shows simplified" {
        doenet r#"<math name="m" simplify>x + x</math><math name="o" simplify="normalizeOrder">y + x</math>
                  <mathInput name="mi" bindValueTo="$m"><label>m</label></mathInput>
                  <mathInput name="oi" bindValueTo="$o"><label>o</label></mathInput>"#;
        expect { "m.expr" = "2 x", "o.expr" = "x + y" }
        request { "mi.expr" = "y + y + 1" }
        expect { "m.expr" = "2 y + 1" }
        request { "oi.expr" = "b + a" }
        expect { "o.expr" = "a + b" }
    }

    case "a simplified tuple simplifies its entries" {
        doenet r#"<math name="s" simplify>(1+1, x+x)</math>
                  <math name="o" simplify="normalizeOrder">(1+1, y+x)</math>
                  <math name="e" expand>((x+1)^2, 2)</math>
                  <math name="s2">$s[2]</math><number name="s1">$s[1] + 1</number>
                  <mathInput name="mi" bindValueTo="$s"><label>s</label></mathInput>"#;
        expect {
            "s.expr" = "(2, 2 x)", "o.expr" = "(1 + 1, x + y)", "e.expr" = "(x^2 + 2 x + 1, 2)",
            "s2.expr" = "2 x", "s1.value" = 3,
        }
        request { "mi.expr" = "(3, y+y)" }
        expect { "s.expr" = "(3, 2 y)", "s1.value" = 4 }
    }

    case "an entry follows what it reads" {
        doenet r#"<numberInput name="c" value="5"><label>c</label></numberInput>
                  <math name="mc">($c, 2)</math><math name="mx">(x+1, $c)</math>"#;
        expect { "mc.expr" = "(5, 2)", "mx.expr" = "(x + 1, 5)" }
        request { "c.value" = 9 }
        expect { "mc.expr" = "(9, 2)", "mx.expr" = "(x + 1, 9)" }
    }

    // A symbolic entry written as math text alone is state, as a
    // `<math>x</math>` is (ADR 0018, Migration 2026-12-01).
    case "a tuple writes each entry it changes" {
        doenet r#"<numberInput name="c" value="5"><label>c</label></numberInput>
                  <math name="m">(1,2)</math><mathInput name="mi" bindValueTo="$m"><label>m</label></mathInput>
                  <math name="mc">($c, 2)</math><mathInput name="mic" bindValueTo="$mc"><label>mc</label></mathInput>
                  <math name="ms">(x, 2)</math><mathInput name="mis" bindValueTo="$ms"><label>ms</label></mathInput>"#;
        request { "mi.expr" = "(7, 8)" }
        expect { "m.expr" = "(7, 8)" }
        request { "mic.expr" = "(6, 2)" }
        expect { "c.value" = 6, "mc.expr" = "(6, 2)" }
        request { "mis.expr" = "(y, 3)" }
        expect { "ms.expr" = "(y, 3)" }
        // One that names nothing takes any value (#3480); a value of
        // another count names no entries to write.
        request { "mi.expr" = "(1, 2, 3)" }
        expect { "m.expr" = "(1, 2, 3)" }
        request { "mic.expr" = "(1, 2, 3)" }
        dropped(1)
        expect { "mc.expr" = "(6, 2)" }
    }

    // Step 2: `x`, `y`, `z`, `x2`, as the current core names a math's
    // entries.
    case "an index or an entry's name is that entry" {
        doenet r#"<math name="m">(1,2)</math><math name="m3">(1+1, 2, 3)</math>
                  <math name="sx">(x, 1)</math><numberInput name="k" value="2"><label>k</label></numberInput>
                  <math name="a">$m3[1]</math><math name="b">$sx[1]</math><math name="c">$m[$k]</math>
                  <math name="d">$m.y</math><math name="e">$m3.x3</math><number name="n">$m[2] + 1</number>
                  <mathInput name="mi" bindValueTo="$m[1]"><label>m</label></mathInput>"#;
        // An index from an input can name nothing: a permanent info (#3949).
        diagnostics["doenet-i0054", "cells-entry-name"]
        expect { "a.value" = 2, "b.expr" = "x", "c.value" = 2, "d.value" = 2, "e.value" = 3, "n.value" = 3 }
        request { "mi.value" = 7 }
        expect { "m.expr" = "(7, 2)" }
        request { "k.value" = 1 }
        expect { "c.value" = 7 }
    }

    case "a literal index past its entries names none" {
        doenet r#"<math name="m">(1,2)</math><p>$m[3]</p>"#;
        diagnostics["cells-no-entry"]
    }

    // A math of two or three entries is a point of as many (#2989); of another
    // count, or an `extend` of one of three, it gives no
    // coordinates, with an info; three read as an iterate's are its three.
    case "a point's coordinates from a math are its entries, which a drag writes" {
        doenet r#"<math name="m">(1,2)</math><math name="m3">(1,2,3)</math><math name="mx">x+1</math>
                  <graph>
                    <point name="P" coords="$m"/><point name="Q">$m</point>
                    <point name="E" extend="$m"/><vector name="V" extend="$m"/>
                    <polygon name="pg" vertices="$m (3,4) (5,6)"/>
                    <point name="R" coords="$m3"/><point name="S" extend="$mx"/>
                  </graph>"#;
        diagnostics["doenet-i0053"]
        expect {
            "P.coords" = (1, 2), "Q.coords" = (1, 2), "E.coords" = (1, 2), "V.x" = 1,
            "pg.x1" = 1, "pg.y1" = 2, "R.x" = 1, "R.z" = 3,
            "S.y" = crate::program::MISSING,
        }
        request { "P.coords" = (5, 6) }
        expect { "m.expr" = "(5, 6)", "Q.coords" = (5, 6), "E.coords" = (5, 6), "V.y" = 6 }
    }

    // VALUES-2.5: `valueOnBlank` is the math when it would be `＿`;
    // a math holding a blank part keeps it.
    case "valueOnBlank" {
        doenet r#"<mathInput name="mi"><label>m</label></mathInput>
                  <math name="m" valueOnBlank="0">$mi</math>
                  <math name="p" valueOnBlank="0">$mi + x</math>
                  <math name="n" valueOnBlank="y">2</math>
                  <math name="q" valueOnBlank="y">2 $mi</math>
                  <math name="r" valueOnBlank="y">$mi</math>
                  <boolean name="b">isblank($m)</boolean>"#;
        expect { "q.expr" = "2 ＿", "p.expr" = "＿ + x", "r.expr" = "y" }
        expect { "m.expr" = "0", "m.value" = 0, "n.value" = 2, "b.value" = 0 }
        request { "mi.expr" = "3x" }
        expect { "m.expr" = "3 x", "p.expr" = "3 x + x" }
    }

    // Its shape, as the current core's (#2987): its entries as a list (a
    // tuple's, anything else one item); it as a
    // matrix (a tuple a column), its rows and columns, and its size. A
    // math lowered to a number is that number's.
    case "its shape reads back as a list and a matrix" {
        doenet r#"<math name="m">(1,x)</math><math name="n">3</math>
                  <list name="l">$m.list</list><list name="k">$n.list</list>
                  <number name="c" extend="$m.numListItems"/>
                  <math name="a" extend="$m.matrix"/><math name="b" extend="$n.matrix"/>
                  <list name="s" type="number">$m.matrixSize</list>"#;
        expect {
            "l.numItems" = 2, "k.numItems" = 1, "c.value" = 2,
            "a.expr" = "[[1], [x]]", "b.expr" = "[[3]]", "s.numItems" = 2,
        }
        // Its other name for `numDimensions`, retired (#3585).
        diagnostics["cells-renamed-prop"]
    }

    // An `<m>` written in a math, or in a list of maths, is the math its
    // LaTeX writes (#3163).
    case "an m in a math or a list of maths is its math" {
        doenet r#"<math name="a"><m>x^2</m></math>
                  <math name="b"><m>y</m>+1</math>
                  <list name="l" type="math"><m>x^2</m> 2</list>"#;
        expect { "a.expr" = "x^2", "b.expr" = "y + 1", "l.numItems" = 2 }
    }

    // Its entries as a vector and by name, what it assumes, and the
    // symbols it reads as functions, read back (#2866).
    case "a math's vector, x, assumptions, functionSymbols and draggable" {
        doenet r#"<math name="v">(1,2,3)</math><math name="w">(1,2)'</math><matrix name="c"><column>4 5</column></matrix>
                  <math name="m" simplify assumptions="x > 0" functionSymbols="h k">sqrt(x^2)</math><math name="n">h(2)</math>
                  <math name="d" draggable="false">1</math><text name="g">$v.draggable $d.draggable</text>
                  <text name="t">$v.vector|$w.vector|$c.vector|$v.vector[2]|$v.y|$m.assumptions|[$n.assumptions]|$m.functionSymbols|$n.functionSymbols</text>"#;
        expect { "t.value" = "(1, 2, 3)|(1, 2)|(4, 5)|2|2|x > 0|[＿]|h, k|f, g", "g.value" = "true false" }
        diagnostics []
    }

    // A text that is a math's vector alone is that tuple as the math shows
    // it (#3444).
    case "a math's vector as the whole of a text" {
        doenet r#"<math name="m" displayDigits="2">(3.14159,4)</math><text name="t">$m.vector</text>"#;
        expect { "t.value" = "(3.1, 4)" }
    }

    // Where a type drawn at its anchor is, a point, on each such type
    // (#2866): an operator's, an `<m>`'s, a `<text>`'s.
    case "an anchored value's anchor" {
        doenet r#"<graph decorative><sum name="s" anchor="(1,2)">1 2</sum><m name="m" anchor="(3,4)">x</m><text name="t0" anchor="(5,6)">a</text></graph>
                  <text name="q">$s.anchor|$m.anchor|$t0.anchor</text>"#;
        expect { "q.value" = "(1, 2)|(3, 4)|(5, 6)" }
        diagnostics []
    }

    // LISTS-1.7: a property of several values is a list, as `$l` is.
    case "a property of several values alone in a math or a number is a blank" {
        doenet r#"<sideBySide name="s"><p>a</p><p>b</p></sideBySide>
                  <graph><polygon name="g" vertices="(3,4) (1,2)"/></graph>
                  <math name="m">$s.widths</math><math name="k">($s.widths)</math>
                  <math name="v">$g.vertices</math><number name="n">$s.widths</number>"#;
        diagnostics["doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "m.expr" = "＿", "k.expr" = "(50, 50)", "v.expr" = "＿" }
    }

    // An extend is its source shown another way, so a write to either is one
    // to both (REFERENCES-1.1); one that simplifies still does.
    case "an extend with display settings of its own shares what is written" {
        doenet r#"<math name="m">x</math><math name="c" extend="$m" displayDigits="5"/><math name="d" extend="$m" hide="false"/>
                  <math name="e">x+x</math><math name="f" extend="$e" simplify/>
                  <updateValue name="u" target="$c" newValue="1.23456"/><updateValue name="v" target="$m" newValue="y"/><text name="s">$m, $c, $d, $f</text>"#;
        expect { "s.value" = "x, x, x, 2 x" }
        act("u", "updateValue")
        expect { "s.value" = "1.23, 1.2346, 1.23, 2 x" }
        act("v", "updateValue")
        expect { "s.value" = "y, y, y, 2 x" }
    }
}
