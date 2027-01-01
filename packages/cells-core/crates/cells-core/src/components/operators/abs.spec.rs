//! `<abs>`: the absolute value of its children, and a request through it.

use crate::fmath;
use crate::spec;

spec! {
    abs;

    case "a literal, a reference and math over one" {
        doenet r#"<number name="n">-3</number>
                  <abs name="a">-5.3</abs>
                  <abs name="b">$n</abs>
                  <abs name="c">$n - 5</abs>"#;
        expect { "a.value" = 5.3, "b.value" = 3, "c.value" = 8 }
    }

    // `abs.value`, #5197: `|＿|` only of a blank that is there.
    case "nothing: the blank, with no bars; over math, its absolute value (ADR 0043)" {
        doenet r#"<abs name="a"/><abs name="b">-x</abs><abs name="c">-log(31)</abs>"#;
        expect {
            "a.value" = crate::program::MISSING, "a.expr" = "＿", "b.expr" = "|-x|", "b.value" = f64::NAN,
            "c.expr" = "3.4339872044851463", "c.value" = fmath::ln(31f64),
        }
    }

    case "over a math input: an expression, a number when it is one" {
        doenet r#"<mathInput name="mi" prefill="x"><label>m</label></mathInput>
                  <abs name="a">$mi</abs>"#;
        expect { "a.expr" = "|x|" }
        request { "mi.value" = -3 }
        expect { "a.expr" = "3", "a.value" = 3 }
    }

    case "a request writes the asked value, and 0 for a negative one" {
        doenet r#"<abs name="a">-9</abs>
                  <mathInput name="mi" bindValueTo="$a"><label>m</label></mathInput>"#;
        expect { "a.value" = 9, "mi.value" = 9 }
        request { "mi.value" = -3 }
        expect { "a.value" = 0, "a.operand" = 0 }
        request { "mi.value" = 7 }
        expect { "a.value" = 7, "a.operand" = 7 }
    }

    case "a request through a reference writes its source" {
        doenet r#"<number name="n">-2</number>
                  <abs name="a">$n</abs>
                  <mathInput name="mi" bindValueTo="$a"><label>m</label></mathInput>"#;
        request { "mi.value" = 4 }
        expect { "n.value" = 4, "a.value" = 4 }
    }

    case "a copy shares its value" {
        doenet r#"<abs name="a">-2</abs><abs name="b" extend="$a"/>
                  <number name="n">$a</number>"#;
        expect { "b.value" = 2, "n.value" = 2 }
    }

    // ADR 0043.
    case "over a constant it evaluates; over a number literal it stays numeric" {
        doenet r#"<abs name="a">-pi</abs><abs name="b">-2</abs>"#;
        expect { "a.value" = std::f64::consts::PI, "b.expr" = "", "b.value" = 2 }
    }

    case "a math reading it over an expression reads its expression" {
        doenet r#"<mathInput name="mi" prefill="x"><label>m</label></mathInput>
                  <abs name="a">$mi</abs>
                  <math name="m">2$a</math>"#;
        expect { "m.expr" = "2 |x|" }
    }

    // Its text, LaTeX and number, and whether it is a number, as a
    // `<math>`'s (`MathBaseOperator`); made where a reference reads them
    // (ADR 0127).
    case "it reads back as a math" {
        doenet r#"<abs name="a" displayDigits="2">-5.25</abs><abs name="b"><math>-x</math></abs>
                  <text name="at">$a.text</text><text name="bl">$b.latex</text>
                  <boolean name="an">$a.isNumber</boolean><boolean name="bn">$b.isNumber</boolean>
                  <number name="anum">$a.number</number><number name="bd">$b.numDimensions</number>"#;
        expect {
            "at.value" = "5.3", "bl.value" = "\\left|-x\\right|", "an.value" = 1,
            "bn.value" = 0, "anum.value" = 5.25, "bd.value" = 1,
        }
    }

    // Its shape, as a `<math>`'s (#2987).
    case "its shape reads back as a math's" {
        doenet r#"<abs name="a">-2</abs><round name="s"><math>(1.2,4.6)</math></round>
                  <list name="l">$a.list</list><math name="m" extend="$a.matrix"/>
                  <list name="v">$s.list</list><number name="r" extend="$s.numRows"/>
                  <number name="c" extend="$s.numColumns"/>"#;
        expect { "l.numItems" = 1, "m.expr" = "[[2]]", "v.numItems" = 2, "r.value" = 2, "c.value" = 1 }
    }

    // Its text is read as a `<math>`'s, by its `format`, `splitSymbols`,
    // `functionSymbols` and `parseScientificNotation` (the current core's
    // operators are maths).
    case "its text is read as a math's" {
        doenet r#"<abs name="a" format="latex">\frac{-x}{2}</abs><abs name="b" splitSymbols="false">-xy</abs>
                  <floor name="f" functionSymbols="h">h(x)</floor><round name="r" parseScientificNotation>1.234E2</round>
                  <text name="at">$a.text</text><text name="bt">$b.text</text><text name="ft">$f.text</text>"#;
        expect { "at.value" = "|-x/2|", "bt.value" = "|-xy|", "ft.value" = "floor(h(x))", "r.value" = 123 }
    }

    // One written with a reference is refused, as a `<math>`'s: they are
    // read when the document loads.
    case "refused: a reading written with a reference" {
        doenet r#"<text name="t">false</text><abs splitSymbols="$t">-xy</abs>"#;
        diagnostics ["doenet-e0090"]
    }

    // Its value simplified and expanded after the operator, as a
    // `<math>`'s `simplify` (or one of its levels) and `expand` say.
    case "it simplifies and expands as a math" {
        doenet r#"<abs name="a" simplify>x+x</abs><abs name="n" simplify="numbers">x+x+1+2</abs>
                  <floor name="f" simplify expand>(x+1)^2</floor>
                  <text name="at">$a.text</text><text name="nt">$n.text</text><text name="ft">$f.text</text>
                  <text name="ns">$n.simplify</text>"#;
        expect {
            "at.value" = "|2 x|", "nt.value" = "|x + x + 3|", "ft.value" = "floor(x² + 2 x + 1)",
            "ns.value" = "numbers",
        }
    }

    // A simplify it does not name is an error at it, read as unwritten.
    case "refused: a simplify it does not name" {
        doenet r#"<abs name="a" simplify="lots">x+x</abs><text name="at">$a.text</text>"#;
        expect { "at.value" = "|x + x|" }
        diagnostics ["cells-bad-keyword"]
    }

    // The references its `referencesAreFunctionSymbols` names are
    // function symbols in its text, as in a `<math>`'s; a one-input
    // operator over math reads them so, as the current core's.
    case "it reads the references it names as function symbols" {
        doenet r#"<math name="g">x^2</math>
                  <abs name="a" referencesAreFunctionSymbols="$g">$g(-3)</abs><abs name="b">$g(-3)</abs>
                  <setSmallToZero name="r" referencesAreFunctionSymbols="$g">$g(-3)</setSmallToZero>
                  <floor name="f" referencesAreFunctionSymbols="$g"><math>2.5</math></floor>
                  <text name="p">$a.text; $b.text; $r.text; $f.text</text>"#;
        expect { "p.value" = "|x²(-3)|; |x² (-3)|; x²(-3); 2" }
    }

    // `createVectors` and `createIntervals` shape its value after the
    // operator, as the current core's (#2866); a number is unchanged.
    case "the shapes are made after" {
        doenet r#"<round name="r" createIntervals>(1.2,2.7)</round>
                  <round name="n" createVectors>1.6</round>
                  <abs name="a" createVectors>-3</abs>
                  <number name="d" extend="$r.numDimensions"/>"#;
        expect { "r.expr" = "(1, 3)", "n.value" = 2, "a.value" = 3, "d.value" = 1 }
    }

    // #4315: a list outside brackets is a blank, shown in the expression.
    case "a list in it is a blank in its place" {
        doenet r#"<list name="e"/><abs name="a">8 $e + 1</abs>"#;
        diagnostics["doenet-w0203"]
        expect { "a.expr" = "|8 ＿ + 1|" }
    }
}
