//! `<clampNumber>`: its content held between `lowerValue` and
//! `upperValue`, 0 and 1 unless given; a request lands within them.

use crate::spec;

spec! {
    clamp_number;

    case "between 0 and 1 by default" {
        doenet r#"<clampNumber name="a">5</clampNumber>
                  <clampNumber name="b">-2</clampNumber>
                  <clampNumber name="c">0.3</clampNumber>"#;
        expect {
            "a.value" = 1, "b.value" = 0, "c.value" = 0.3,
            "a.lowerValue" = 0, "a.upperValue" = 1,
        }
    }

    case "the bounds given, and an unbounded side" {
        doenet r#"<clampNumber name="a" lowerValue="-3" upperValue="3">-7</clampNumber>
                  <clampNumber name="b" lowerValue="-3" upperValue="3">2.5</clampNumber>
                  <clampNumber name="c" lowerValue="0" upperValue="Infinity">1000000000</clampNumber>"#;
        expect { "a.value" = -3, "b.value" = 2.5, "c.value" = 1e9 }
    }

    case "it follows its content and its bounds" {
        doenet r#"<numberInput name="x" value="5"><label>x</label></numberInput>
                  <numberInput name="hi" value="2"><label>hi</label></numberInput>
                  <clampNumber name="c" upperValue="$hi">$x</clampNumber>"#;
        expect { "c.value" = 2 }
        request { "hi.value" = 10 }
        expect { "c.value" = 5 }
        request { "x.value" = -1 }
        expect { "c.value" = 0 }
    }

    case "a request lands on its content, held within the bounds" {
        doenet r#"<number name="n">0.5</number>
                  <clampNumber name="c" lowerValue="0" upperValue="2">$n</clampNumber>
                  <mathInput name="mi" bindValueTo="$c"><label>c</label></mathInput>"#;
        request { "mi.value" = 1.5 }
        expect { "n.value" = 1.5, "c.value" = 1.5 }
        request { "mi.value" = 3 }
        expect { "n.value" = 2, "c.value" = 2 }
        request { "mi.value" = -4 }
        expect { "n.value" = 0, "c.value" = 0 }
    }

    // A number held as a math's one entry, as the current core's (a math
    // there, #2866): one row, one column, one dimension, its list, vector
    // and matrix; a value that is no number is no number.
    case "its shape is one entry" {
        doenet r#"<clampNumber name="c" lowerValue="0" upperValue="5">7</clampNumber>
                  <wrapNumberPeriodic name="w" lowerValue="0" upperValue="5">x</wrapNumberPeriodic>
                  <argMax name="a">3 7 2</argMax>
                  <number name="r" extend="$c.numRows"/><number name="k" extend="$c.numColumns"/>
                  <number name="d" extend="$w.numDimensions"/><number name="n" extend="$a.number"/>
                  <math name="m" extend="$c.matrix"/><math name="v" extend="$a.vector"/>
                  <boolean name="ci" extend="$c.isNumber"/><boolean name="wi" extend="$w.isNumber"/>"#;
        expect {
            "r.value" = 1, "k.value" = 1, "d.value" = 1, "n.value" = 2,
            "m.expr" = "[[5]]", "v.expr" = "2", "ci.value" = 1, "wi.value" = 0,
        }
    }

    // A `<math>`'s attributes, as the current core's (a math there,
    // #2866): `parseScientificNotation` reads `1.2E2` as one number; the
    // rest change no number, and are read back as written.
    case "a math's attributes: scientific notation read, the rest no change" {
        doenet r#"<clampNumber name="c" upperValue="1000" parseScientificNotation>1.2E2</clampNumber>
                  <clampNumber name="d" upperValue="1000">1.2E2</clampNumber>
                  <clampNumber name="e" upperValue="10" simplify expand>(1+2)^2</clampNumber>
                  <clampNumber name="f" upperValue="10" splitSymbols="false" functionSymbols="g">g(2)</clampNumber>
                  <wrapNumberPeriodic name="w" upperValue="10" createIntervals createVectors>(1,2)</wrapNumberPeriodic>
                  <text name="t">$c.parseScientificNotation $w.createIntervals $w.createVectors $e.simplify $f.splitSymbols</text>"#;
        expect {
            "c.value" = 120, "d.value" = f64::NAN, "e.value" = 9, "f.value" = f64::NAN, "w.value" = f64::NAN,
            "t.value" = "true true true full false",
        }
    }

    // Bounds the DoenetML shows the wrong way round, a default included,
    // are an error that boxes it (clampNumber.impossible); equal bounds
    // give that bound, and bounds read from elsewhere are its props'.
    case "a lowerValue above upperValue is an error" {
        doenet r#"<clampNumber name="w" lowerValue="10" upperValue="0">5</clampNumber>
                  <clampNumber name="d" lowerValue="10">5</clampNumber>
                  <clampNumber name="q" lowerValue="3" upperValue="3">5</clampNumber>
                  <number name="n">10</number><clampNumber name="r" lowerValue="$n">5</clampNumber>"#;
        expect { "q.value" = 3, "r.value" = 1 }
        diagnostics ["cells-clamp-empty-range", "cells-clamp-empty-range"]
    }
}
