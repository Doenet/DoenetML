//! `<cumulativeSum>`, `<cumulativeProduct>`, `<cumulativeMin>`,
//! `<cumulativeMax>` and `<differences>`: a list of numbers over the
//! prefixes of their operands, as the current core's list operators give
//! them (`listoperators.test.ts`).

use crate::spec;

spec! {
    scan;

    case "running sums, by every name and by index" {
        doenet r#"<cumulativeSum name="c">30 45 12 60</cumulativeSum>
                  <number name="last">$c[4]</number>"#;
        expect {
            "c.numbers" = [30, 75, 87, 147], "c.values" = [30, 75, 87, 147],
            "c.number2" = 75, "c.numComponents" = 4, "c.numValues" = 4,
            "last.value" = 147,
        }
    }

    case "running products" {
        doenet r#"<cumulativeProduct name="c">1 2 3 4 5</cumulativeProduct>"#;
        expect { "c.numbers" = [1, 2, 6, 24, 120] }
    }

    case "running minima and maxima" {
        doenet r#"<cumulativeMin name="lo">3 1 4 1 5 9 2 6</cumulativeMin>
                  <cumulativeMax name="hi">3 1 4 1 5 9 2 6</cumulativeMax>"#;
        expect {
            "lo.numbers" = [3, 1, 1, 1, 1, 1, 1, 1],
            "hi.numbers" = [3, 3, 4, 4, 5, 9, 9, 9],
        }
    }

    case "differences are one fewer than the operands" {
        doenet r#"<differences name="d">30 75 87 147</differences>"#;
        expect { "d.numbers" = [45, 12, 60], "d.numComponents" = 3 }
    }

    case "one operand, and none" {
        doenet r#"<cumulativeSum name="one">7</cumulativeSum>
                  <differences name="diffOne">7</differences>
                  <cumulativeSum name="none"></cumulativeSum>"#;
        expect {
            "one.numbers" = 7, "diffOne.numComponents" = 0,
            "none.numComponents" = 0,
        }
    }

    case "an operand from an input follows it" {
        doenet r#"<numberInput name="a" value="5"><label>a</label></numberInput>
                  <cumulativeSum name="c">1 $a 2</cumulativeSum>"#;
        expect { "c.numbers" = [1, 6, 8] }
        request { "a.value" = 10 }
        expect { "c.numbers" = [1, 11, 13] }
    }

    case "a request on an entry cannot change it" {
        doenet r#"<cumulativeSum name="c">1 2 3</cumulativeSum>
                  <mathInput name="mi" bindValueTo="$c[2]"><label>m</label></mathInput>"#;
        expect { "mi.value" = 3 }
        request { "mi.value" = 9 }
        dropped(1)
        expect { "c.numbers" = [1, 3, 6] }
    }

    case "a copy has the referent's entries" {
        doenet r#"<cumulativeSum name="c">1 2 3</cumulativeSum>
                  <cumulativeSum name="d" extend="$c"/>"#;
        expect { "d.numbers" = [1, 3, 6] }
    }

    // Its entries are then expressions (ADR 0043; below).
    case "a piece that is no number makes it symbolic" {
        doenet r#"<cumulativeSum name="c">x 1</cumulativeSum>"#;
        expect { "c.numComponents" = 2 }
    }

    // A math list's entry holds a handle, not the number: read
    // numerically, each is the number its expression evaluates to
    // (`listoperators.test.ts`). Without `forceNumeric` a scan over them is
    // symbolic, as the type pass types a math list's entries math (ADR
    // 0043).
    case "a math list's entries are the numbers they hold" {
        doenet r#"<list name="ml">10 20 30</list>
                  <cumulativeSum name="c" forceNumeric>$ml</cumulativeSum>
                  <median name="m">$ml</median>
                  <indexOf name="i" target="20">$ml</indexOf>"#;
        expect { "c.numbers" = [10, 30, 60], "m.value" = 20, "i.value" = 2 }
    }

    // ADR 0043, per element (ADR 0075): each entry the expression over its
    // prefix, shown as written.
    case "over math, each entry the expression over its prefix" {
        doenet r#"<list name="ml">x y z</list>
                  <cumulativeSum name="sum">$ml</cumulativeSum>
                  <cumulativeProduct name="prod">$ml</cumulativeProduct>
                  <cumulativeMin name="lo">$ml</cumulativeMin>
                  <cumulativeMax name="hi">$ml</cumulativeMax>
                  <differences name="diff">$ml</differences>"#;
        expect {
            "sum.number1" = "x", "sum.number2" = "x + y", "sum.number3" = "x + y + z",
            "prod.number2" = "x y", "prod.number3" = "x y z",
            "lo.number3" = "min(x, y, z)", "hi.number2" = "max(x, y)",
            "diff.numComponents" = 2, "diff.number1" = "y - x", "diff.number2" = "z - y",
        }
    }

    // ADR 0043, Consequences: a math list's entries are math cells, so the
    // type pass types it symbolic; they hold numbers as it runs, so each
    // entry is the number (ADR 0095), held as math. `forceSymbolic` and
    // `forceNumeric` decide instead.
    case "over a math list of numbers, the numbers; forced, as forced" {
        doenet r#"<list name="nl">10 20 30</list>
                  <cumulativeSum name="c">$nl</cumulativeSum>
                  <cumulativeSum name="forced" forceSymbolic>1 2 3</cumulativeSum>
                  <cumulativeSum name="numeric" forceNumeric>1 x 3</cumulativeSum>"#;
        expect {
            "c.number1" = "10", "c.number2" = "30", "c.number3" = "60", "forced.number2" = "1 + 2", "forced.number3" = "1 + 2 + 3",
            "numeric.numbers" = [1.0, f64::NAN, f64::NAN],
        }
    }

    case "an operand that becomes an expression makes its entries expressions" {
        doenet r#"<mathInput name="mi" prefill="5"><label>m</label></mathInput>
                  <cumulativeSum name="c">1 $mi 2</cumulativeSum>"#;
        expect { "c.number1" = "1", "c.number2" = "6", "c.number3" = "8" }
        request { "mi.expr" = "y" }
        expect { "c.number2" = "1 + y", "c.number3" = "1 + y + 2" }
    }

    // As a `<min>` or `<max>` of the items so far (LISTS-2.5, #4236).
    case "exact values compare by value, and from an item with none on an entry is an expression" {
        doenet r#"<mathInput name="mi" prefill="1/2"><label>m</label></mathInput>
                  <cumulativeMax name="hi">$mi 0.3 2/3</cumulativeMax>
                  <cumulativeMin name="lo">$mi 0.3 2/3</cumulativeMin>
                  <cumulativeMax name="x">3 1 x</cumulativeMax>
                  <cumulativeMax name="forced" forceSymbolic>1/2 2/3</cumulativeMax>"#;
        expect {
            "hi.number1" = "1/2", "hi.number2" = "1/2", "hi.number3" = "2/3",
            "lo.number2" = "0.3", "lo.number3" = "0.3",
            "x.number2" = "3", "x.number3" = "max(3, 1, x)", "forced.number2" = "max(1/2, 2/3)",
        }
        request { "mi.expr" = "y" }
        expect { "hi.number2" = "max(y, 0.3)", "lo.number3" = "min(y, 0.3, 2/3)" }
        request { "mi.expr" = "3/4" }
        expect { "hi.number3" = "3/4", "lo.number3" = "0.3" }
    }
}
