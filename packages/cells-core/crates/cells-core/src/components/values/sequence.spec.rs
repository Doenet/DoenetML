//! `<sequence>`: numbers from whichever of `from`, `to`, `step` and
//! `length` are given, as the current core counts them
//! (`sequence.test.ts`).

use crate::spec;

spec! {
    sequence;

    // An index that sums references and literals is read when the
    // document runs (row 8 of the viewer's core requests).
    case "an index that sums references and literals" {
        doenet r#"<sequence name="s" from="1" to="5"/>
                  <numberInput name="i" value="1"><label>i</label></numberInput>
                  <number name="j">1</number>
                  <number name="sum" extend="$s[$i+$j]"/>
                  <number name="plus" extend="$s[$i + 1]"/>
                  <number name="less" extend="$s[$j - 1]"/>
                  <number name="three" extend="$s[$i + $j + 1]"/>"#;
        diagnostics["doenet-i0054", "doenet-i0054", "cells-no-entry", "doenet-i0054"]
        expect { "sum.value" = 2, "plus.value" = 2, "less.value" = crate::program::MISSING, "three.value" = 3 }
        request { "i.value" = 3 }
        expect { "sum.value" = 4, "plus.value" = 4, "three.value" = 5 }
        request { "i.value" = 5 }
        expect { "sum.value" = crate::program::MISSING, "plus.value" = crate::program::MISSING, "three.value" = crate::program::MISSING }
    }

    case "an index that subtracts a reference, read when the document runs" {
        doenet r#"<sequence name="s" from="1" to="5"/><numberInput name="j" value="1"/><numberInput name="i" value="4"/>
                  <number name="d" extend="$s[$i-$j]"/><number name="n" extend="$s[6-$i-$j]"/>"#;
        diagnostics["doenet-i0054", "doenet-i0054"]
        expect { "d.value" = 3, "n.value" = 1 }
        request { "j.value" = 2 }
        expect { "d.value" = 2, "n.value" = crate::program::MISSING }
    }

    case "refused: a sign with nothing after it" {
        doenet r#"<sequence name="s" from="1" to="5"/><number name="i">2</number><p>$s[$i-]</p>"#;
        diagnostics["cells-dynamic-index"]
    }

    case "from and to, by every name and by index" {
        doenet r#"<sequence name="s" from="1" to="5"/>
                  <number name="third">$s[3]</number>"#;
        expect {
            "s.numbers" = [1, 2, 3, 4, 5], "s.values" = [1, 2, 3, 4, 5],
            "s.number2" = 2, "s.numComponents" = 5, "third.value" = 3,
        }
    }

    case "nothing given: one to ten" {
        doenet r#"<sequence name="s"/>"#;
        expect { "s.numbers" = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] }
    }

    case "from, step and length" {
        doenet r#"<sequence name="s" from="2" step="3" length="3"/>"#;
        expect { "s.numbers" = [2, 5, 8] }
    }

    case "to alone counts from 1" {
        doenet r#"<sequence name="s" to="4"/>"#;
        expect { "s.numbers" = [1, 2, 3, 4] }
    }

    case "to and length end at to" {
        doenet r#"<sequence name="s" to="10" step="2" length="3"/>"#;
        expect { "s.numbers" = [6, 8, 10] }
    }

    case "from, to and length give the step" {
        doenet r#"<sequence name="s" from="0" to="1" length="5"/>"#;
        expect { "s.numbers" = [0.0, 0.25, 0.5, 0.75, 1.0] }
    }

    case "a negative step, stopping before to" {
        doenet r#"<sequence name="s" from="10" to="3" step="-3"/>"#;
        expect { "s.numbers" = [10, 7, 4] }
    }

    case "excluded values are left out" {
        doenet r#"<sequence name="s" from="1" to="6" exclude="2 5"/>"#;
        expect { "s.numbers" = [1, 3, 4, 6], "s.numComponents" = 4 }
    }

    case "an empty sequence" {
        doenet r#"<sequence name="s" from="5" to="1"/>"#;
        expect { "s.numComponents" = 0 }
    }

    case "a count that follows a reference is a structural sequence" {
        doenet r#"<number name="n">4</number>
                  <sequence name="s" to="$n"/>"#;
        expect { "s.numComponents" = 4 }
    }

    case "its entries among a list's and an operator's children" {
        doenet r#"<sequence name="s" from="2" to="4"/>
                  <list type="number" name="l">$s 7</list>
                  <sum name="t">$s</sum>"#;
        expect { "l.numbers" = [2, 3, 4, 7], "t.value" = 9 }
    }

    case "a sequence of math steps symbolically (ADR 0074)" {
        doenet r#"<sequence name="s" type="math" from="x" step="y" length="3"/>
                  <sequence name="t" type="math" from="3x" to="3y" length="4"/>"#;
        expect {
            "s.number1" = "x", "s.number3" = "x + 2 y", "s.numComponents" = 3,
            "t.number2" = "2 x + y",
        }
    }

    case "a sequence of letters counts its letters (ADR 0074)" {
        doenet r#"<sequence name="s" type="letters" from="a" to="e" exclude="c"/>
                  <sequence name="t" type="letters" from="Y" to="f" step="-4"/>"#;
        expect { "s.numComponents" = 4, "t.numComponents" = 5 }
    }

    case "letters as the current core counts them (ADR 0074)" {
        doenet r#"<sequence name="a" type="letters" from="c" to="Q" length="5"/>
                  <sequence name="b" type="letters" from="Y" to="f" step="-4"/>
                  <sequence name="c" type="letters" from="aZ" step="3" length="4"/>
                  <sequence name="d" type="letters" to="q" step="3" length="10"/>
                  <sequence name="e" type="letters"/>
                  <sequence name="f" type="letters" length="6" exclude="b  f"/>
                  <sequence name="s" type="letters" from="x" to="z"/>
                  <text name="t">$s[2]</text>"#;
        expect {
            "a.numComponents" = 5, "a.number1" = "c", "a.number2" = "f", "a.number5" = "o",
            "b.numComponents" = 5, "b.number2" = "U", "b.number5" = "I",
            "c.numComponents" = 4, "c.number1" = "az", "c.number2" = "bc", "c.number4" = "bi",
            "d.numComponents" = 6, "d.number1" = "b", "d.number6" = "q",
            "e.numComponents" = 10, "e.number10" = "j",
            "f.numComponents" = 4, "f.number2" = "c", "f.number4" = "e",
            "s.numComponents" = 3, "t.value" = "y",
        }
    }

    case "math from numbers steps as math" {
        doenet r#"<sequence name="r" type="math" from="1" to="(0.1+0.7)*10"/>
                  <sequence name="q" type="math" from=".1" to=".8" step=".1" exclude=".3 .6 .7"/>"#;
        expect { "r.numComponents" = 8, "r.number8" = "8", "q.numComponents" = 5 }
    }
}
