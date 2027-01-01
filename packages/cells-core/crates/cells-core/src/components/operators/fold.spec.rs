//! `<sum>`, `<product>`, `<mean>`, `<median>`, `<min>`, `<max>`, `<mod>`,
//! `<gcd>`, `<lcm>` and `<count>`: a number over their operands, text
//! pieces and references (ADR 0041).

use crate::spec;

spec! {
    fold;

    case "text pieces" {
        doenet r#"<sum name="s">3 17 1</sum>
                  <product name="p">3 17 1</product>
                  <mean name="mean">2 3 5 7</mean>
                  <median name="m1">3 17 1</median>
                  <median name="m2">1 4 5 10000</median>
                  <min name="lo">3 17 1</min>
                  <max name="hi">3 17 1</max>
                  <count name="c">3 17 1</count>"#;
        expect {
            "s.value" = 21, "p.value" = 51, "mean.value" = 4.25, "m1.value" = 3,
            "m2.value" = 4.5, "lo.value" = 1, "hi.value" = 17, "c.value" = 3,
        }
    }

    case "references, written apart or together, follow their sources" {
        doenet r#"<number name="a">3</number><number name="b">17</number>
                  <mathInput name="mi" prefill="1"><label>c</label></mathInput>
                  <sum name="s">$a$b$mi</sum>
                  <sum name="t">$a $b $mi</sum>
                  <max name="m">$a $b $mi</max>"#;
        expect { "s.value" = 51, "t.value" = 21, "m.value" = 17 }
        request { "mi.value" = 30 }
        expect { "s.value" = 1530, "t.value" = 50, "m.value" = 30 }
    }

    case "mod, gcd and lcm" {
        doenet r#"<mod name="m">17 3</mod>
                  <mod name="neg">-7 3</mod>
                  <mod name="three">17 3 2</mod>
                  <gcd name="g">135 81 63</gcd>
                  <gcd name="gneg">-135 81</gcd>
                  <gcd name="frac">4 2.5</gcd>
                  <lcm name="l">135 81 63</lcm>
                  <lcm name="lneg">-135 -81</lcm>"#;
        expect {
            "m.value" = 2, "neg.value" = 2, "three.value" = f64::NAN, "g.value" = 9,
            "gneg.value" = 27, "frac.value" = f64::NAN, "l.value" = 2835, "lneg.value" = 405,
        }
    }

    case "no operands: a sum of none is 0, a least the blank, and a count of none 0" {
        doenet r#"<sum name="s"/><count name="c"/><min name="m"></min>"#;
        diagnostics["doenet-w0268", "doenet-w0268"]
        expect { "s.value" = 0, "c.value" = 0, "m.value" = crate::program::MISSING }
    }

    case "a count counts any piece" {
        doenet r#"<count name="c">x y 2</count>"#;
        expect { "c.value" = 3 }
    }

    case "a min or max of one operand writes it" {
        doenet r#"<number name="n">4</number>
                  <max name="m">$n</max>
                  <mathInput name="mi" bindValueTo="$m"><label>m</label></mathInput>"#;
        expect { "m.value" = 4 }
        request { "mi.value" = 9 }
        expect { "n.value" = 9, "m.value" = 9 }
    }

    case "of several operands, and a sum, a request cannot change it" {
        doenet r#"<number name="n">4</number>
                  <max name="m">$n 3</max>
                  <sum name="s">$n</sum>
                  <mathInput name="mi" bindValueTo="$m"><label>m</label></mathInput>
                  <mathInput name="mj" bindValueTo="$s"><label>s</label></mathInput>"#;
        request { "mi.value" = 9 }
        dropped(1)
        request { "mj.value" = 9 }
        dropped(1)
        expect { "n.value" = 4, "m.value" = 4, "s.value" = 4 }
        // The max of several values can never take a change: a warning at
        // its binding (INTERACTION-2.2, #3178).
        diagnostics["cells-request-lands-nowhere"]
    }

    // LISTS-2.5, #4392: a text's cell is a handle, never the number.
    case "a text among the operands is the number it writes" {
        doenet r#"<text name="t">2</text>
                  <median name="m"><number>1</number> <text>2</text> <number>9</number></median>
                  <median name="r">1 $t 9</median>
                  <min name="n" forceNumeric>5 $t 9</min>
                  <variance name="v">1 $t 3</variance>"#;
        expect { "m.value" = 2, "r.value" = 2, "n.value" = 2, "v.value" = 1 }
    }

    // LISTS-2.5, #4234: the blank, as in a list of maths.
    case "a boolean among the operands is a blank, warned of" {
        doenet r#"<boolean name="b">true</boolean><sum name="s">1 $b</sum>"#;
        diagnostics["doenet-w0203"]
        expect { "s.expr" = "1 + ＿" }
    }

    // LISTS-2.5, #4395: a tuple, as in a list of maths.
    case "a point among the operands is a tuple" {
        doenet r#"<point name="P">(1,2)</point>
                  <sum name="s">1 $P</sum><max name="m">1 $P</max><min name="one">$P</min>"#;
        expect { "s.expr" = "1 + (1, 2)", "m.expr" = "max(1, (1, 2))" }
    }

    case "a copy has its value" {
        doenet r#"<mean name="m">1 2</mean><mean name="c" extend="$m"/>
                  <number name="n">$m</number>"#;
        expect { "c.value" = 1.5, "n.value" = 1.5 }
    }

    case "over math, the engine's operator over the operands (ADR 0043)" {
        doenet r#"<sum name="s">x 2x</sum>
                  <sum name="simp" simplify>x 2x y</sum>
                  <mean name="m">x y</mean>
                  <max name="hi">x y 3</max>
                  <mod name="md">x 3</mod>
                  <mod name="three">x 3 4</mod>
                  <median name="med">x 3</median>"#;
        expect {
            "s.expr" = "x + 2 x", "s.value" = f64::NAN, "simp.expr" = "3 x + y",
            "m.expr" = "(x + y)/2", "hi.expr" = "max(x, y, 3)", "md.expr" = "mod(x, 3)",
            "three.expr" = "", "three.value" = f64::NAN, "med.expr" = "", "med.value" = f64::NAN,
        }
    }

    case "an operand that is an expression makes it symbolic, and it follows" {
        doenet r#"<mathInput name="mi" prefill="x"><label>m</label></mathInput>
                  <number name="n">2</number>
                  <sum name="s" simplify>$mi $mi $n</sum>
                  <product name="p">$n 3</product>"#;
        expect { "s.expr" = "2 x + 2", "p.expr" = "", "p.value" = 6 }
        request { "mi.value" = 4 }
        expect { "s.expr" = "10", "s.value" = 10 }
    }

    case "forced: symbolic over numbers, numeric over math; math text as written" {
        doenet r#"<sum name="sym" forceSymbolic>3 17 1</sum>
                  <sum name="simp" forceSymbolic simplify>3 17 1</sum>
                  <sum name="num" forceNumeric>x 1</sum>
                  <sum name="math">6/2 17 1</sum>"#;
        expect {
            "sym.expr" = "3 + 17 + 1", "sym.value" = 21, "simp.expr" = "21",
            "num.expr" = "", "num.value" = f64::NAN, "math.expr" = "6/2 + 17 + 1", "math.value" = 21,
        }
    }

    case "one operand per entry of a list, and per element child" {
        doenet r#"<list type="number" name="l">1 2.5 3</list>
                  <sum name="s">$l 4</sum>
                  <mean name="m">$l</mean>
                  <count name="c">$l $l</count>
                  <sum name="e"><number>3</number><number>17</number><number>5-4</number></sum>
                  <max name="past">$l[9] 5</max>"#;
        expect {
            "s.value" = 10.5, "m.value" = 6.5 / 3.0, "c.value" = 6, "e.value" = 21,
            // A number made from a missing operand is missing, whatever
            // the others are (VALUES-2.3; ADR 0046).
            "past.value" = crate::program::MISSING,
        }
        diagnostics["cells-no-entry"]
    }

    case "an element child or a list's entry that is math makes it symbolic (ADR 0043)" {
        doenet r#"<list name="ml">x y</list>
                  <sum name="s"><math>x</math><number>3</number> 2x</sum>
                  <sum name="simp" simplify><math>x</math> $ml 2</sum>
                  <sum name="num"><math>3</math><number>17</number></sum>"#;
        expect {
            "s.expr" = "x + 3 + 2 x", "simp.expr" = "2 x + y + 2",
            "num.expr" = "", "num.value" = 20,
        }
    }

    case "of more operands than one instruction reads: in chunks" {
        doenet r#"<mean name="m"><sequence to="100"/></mean>
                  <sum name="s"><sequence to="200"/></sum>
                  <max name="x"><sequence from="-1" to="-100" step="-1"/></max>"#;
        expect { "m.value" = 50.5, "s.value" = 20100, "x.value" = -1 }
    }

    // A count is numeric only, as in the current core.
    case "over math: a product, a min, a gcd and an lcm, and a count" {
        doenet r#"<product name="p">x y 3</product>
                  <min name="lo">x 3</min>
                  <gcd name="g">x 12</gcd>
                  <lcm name="l">x 12</lcm>
                  <count name="c">x 3</count>"#;
        expect {
            "p.expr" = "x y * 3", "lo.expr" = "min(x, 3)", "g.expr" = "gcd(x, 12)",
            "l.expr" = "lcm(x, 12)", "c.value" = 2,
        }
    }

    // ADR 0043: constant math text that is no number as written (`6/2`)
    // is symbolic, a `<math>` and an operand alike; a number literal stays
    // numeric.
    case "a reference to constant math text keeps it as written" {
        doenet r#"<math name="q">6/2</math><math name="three">3</math>
                  <sum name="s">$q 1</sum><sum name="t">$three 1</sum>"#;
        expect { "s.expr" = "6/2 + 1", "s.value" = 4, "t.expr" = "", "t.value" = 4 }
    }

    case "a copy is its kind" {
        doenet r#"<sum name="s">x y</sum><sum name="c" extend="$s"/>"#;
        expect { "c.expr" = "x + y" }
    }

    case "a reference to a symbolic one is an expression, and follows it" {
        doenet r#"<mathInput name="mi" prefill="x"><label>m</label></mathInput>
                  <number name="n">2</number>
                  <sum name="s" simplify>$mi $mi $n</sum>
                  <sum name="t">$s 1</sum>
                  <math name="m" simplify>3$s</math>"#;
        expect { "t.expr" = "2 x + 2 + 1", "m.expr" = "3 (2 x + 2)" }
        request { "mi.value" = 4 }
        expect { "s.value" = 10, "t.value" = 11 }
    }

    // ADR 0095: even where the type pass typed it symbolic for a reference
    // that could hold an expression; `forceSymbolic` keeps the expression.
    case "over operands that are numbers as it runs, the number" {
        doenet r#"<mathInput name="mi" prefill="5"><label>m</label></mathInput>
                  <sum name="s">1 $mi 2</sum>
                  <product name="p">2 $mi</product>
                  <mean name="me">1 $mi</mean>
                  <sum name="fs" forceSymbolic>1 $mi 2</sum>
                  <sum name="w"><math>6/2</math> $mi</sum>"#;
        expect {
            "s.expr" = "8", "s.value" = 8, "p.expr" = "10", "me.expr" = "3",
            "fs.expr" = "1 + 5 + 2", "w.expr" = "6/2 + 5", "w.value" = 8,
        }
        // An operand that becomes an expression makes it one.
        request { "mi.expr" = "x" }
        expect { "s.expr" = "1 + x + 2", "s.value" = f64::NAN, "p.expr" = "2 x" }
        request { "mi.expr" = "-3" }
        expect { "s.expr" = "0", "p.expr" = "-6" }
    }

    // A fold's text and LaTeX, as a `<math>`'s (`MathBaseOperator`).
    case "a fold reads back as a math" {
        doenet r#"<sum name="s" displayDecimals="1"><math>x</math><number>2.25</number></sum>
                  <text name="st">$s.text</text><boolean name="sn">$s.isNumeric</boolean>"#;
        expect { "st.value" = "x + 2.3", "sn.value" = 0 }
    }

    // A simplify level, as a `<math>`'s (ADR 0095): `numbers` folds the
    // numbers alone; one it does not name is an error, read as unwritten.
    case "a fold simplifies to a math's level" {
        doenet r#"<sum name="s" simplify="numbers"><math>x</math><math>x</math><number>1</number><number>2</number></sum>
                  <variance name="v" simplify="normalizeOrder"><math>y</math><math>x</math></variance>
                  <sum name="b" simplify="lots"><math>x</math><math>x</math></sum>"#;
        expect { "s.expr" = "x + x + 3", "v.expr" = "(x^2 + y^2 - (x + y)^2/2)/1", "b.expr" = "x + x" }
        diagnostics ["cells-bad-keyword"]
    }

    // Whether its value is compared in any order, as a `<math>`'s (the
    // current core's operators are maths): as written, else a sole
    // reference child's; a comparison with it reads it.
    case "it is unordered as written, or as its sole reference" {
        doenet r#"<sum name="s" unordered>(1,2) (3,4)</sum><abs name="a">-2</abs>
                  <math name="u" unordered>(1,2)</math><max name="m">$u</max>
                  <round name="r" unordered="false">(1.2,3)</round><clampNumber name="c" unordered>3</clampNumber>
                  <text name="p">$s.unordered $a.unordered $m.unordered $r.unordered $c.unordered</text>
                  <answer name="ans"><mathInput name="mi"/><award><when>$mi = $s</when></award></answer>"#;
        expect { "p.value" = "true false true false true" }
        request { "mi.expr" = "(6,4)" }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 1 }
    }

    // Text JavaScript's `Number` reads as a finite number is a number
    // operand, as the current core's: `1E-15` is no `1 E - 15`.
    case "text that is a number in JavaScript is that number" {
        doenet r#"<sum name="a" displayDigits="16">1E-15 1</sum><mean name="b">2E1 4</mean>
                  <gcd name="c">2e1 6</gcd><sum name="d">0x1F 2e1 x</sum>
                  <text name="p">$a.value; $b.value; $c.value; $d.text</text>"#;
        expect { "a.value" = 1.000000000000001, "p.value" = "1.000000000000001; 12; 2; 31 + 20 + x" }
    }

    // Its text operands, and the maths and operators over math written in
    // it, read as its `splitSymbols`, `functionSymbols` and
    // `parseScientificNotation` say where they write none, as the current
    // core's maths take their parent's; its `format` they don't take.
    // Its functionSymbols read back as the current core's text list.
    case "its functionSymbols read back as written, else f, g" {
        doenet r#"<sum name="s" functionSymbols="h  k,m">1 2</sum><abs name="a">x</abs>
                  <mathInput name="mi" functionSymbols="h k"><label>m</label></mathInput>
                  <text name="t">$s.functionSymbols | $a.functionSymbols | $mi.functionSymbols</text>"#;
        // Spaces that meet in a text are one (VALUES-2.10).
        expect { "t.value" = "h k, m | f, g | h, k" }
    }

    case "its operands read as its splitSymbols and functionSymbols say" {
        doenet r#"<sum name="a" splitSymbols="false">xy 2</sum><sum name="b">xy 2</sum>
                  <product name="c" functionSymbols="h">h(x) 2</product>
                  <sum name="d" splitSymbols="false"><math>xy</math> <abs>ab</abs></sum>
                  <max name="e" splitSymbols="false"><math splitSymbols="true">cd</math> z</max>
                  <variance name="f" splitSymbols="false">xy 1</variance>
                  <text name="p">$a.text; $b.text; $c.text; $d.text; $e.text</text>"#;
        expect { "p.value" = "xy + 2; x y + 2; h(x) * 2; xy + |ab|; max(c d, z)" }
    }

    // `createVectors` and `createIntervals` shape its value after the
    // operator, as the current core's (#2866): a tuple written in it
    // made a vector or an interval, a number unchanged. Over a reference,
    // which may hold a number, they are refused.
    case "the shapes are made after, refused over a reference" {
        doenet r#"<math name="t">(1,2)</math>
                  <sum name="v" createVectors>(1,2)</sum>
                  <sum name="i" createIntervals>(1,2)</sum>
                  <sum name="n" createVectors>1 2</sum>
                  <sum name="r" createVectors>$t</sum>
                  <number name="di" extend="$i.numDimensions"/><number name="dv" extend="$v.numDimensions"/>"#;
        diagnostics ["cells-unsupported-attribute"]
        expect { "v.expr" = "(1, 2)", "n.value" = 3, "r.expr" = "(1, 2)", "di.value" = 1, "dv.value" = 2 }
    }

    // An lcm with a 0 is NaN, as the current core's, whose gcd of the
    // others' products (`0 / 0` among them) ends at the NaN: not a loop
    // that never ends.
    case "an lcm with a zero is NaN" {
        doenet r#"<lcm name="a">0 5</lcm><lcm name="b">0 0</lcm><lcm name="c">2 0 3</lcm><lcm name="d">4 6</lcm><gcd name="e">0 5</gcd>"#;
        expect { "a.value" = f64::NAN, "b.value" = f64::NAN, "c.value" = f64::NAN, "d.value" = 12, "e.value" = 5 }
    }

    // Exact values are compared by value and the item given; only an item
    // with no value keeps the operator (#4236).
    case "a min and a max of exact values" {
        doenet r#"<list name="l">1/2 0.3 2/3</list><mathInput name="i" prefill="x"/>
                  <min name="a">$l</min><max name="b">$l</max><max name="c">1/2 2/3</max>
                  <min name="d">$l[1] $l[3]</min><max name="e">1/2 $i</max><min name="f">2 <math/></min>
                  <text name="p">$a; $b; $c; $d; $e; $f</text>"#;
        expect { "p.value" = "0.3; 2/3; 2/3; 1/2; max(1/2, x); min(2, ＿)" }
    }
}
