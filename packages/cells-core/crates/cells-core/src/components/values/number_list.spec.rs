//! `<list type="number">`: entries from text pieces and references, read by index,
//! and written through an entry to where it came from (ADR 0041).

use crate::spec;

spec! {
    number_list;

    case "text pieces are the entries, by every name" {
        doenet r#"<list type="number" name="l">1 2.5 3</list>"#;
        expect {
            "l.numbers" = [1.0, 2.5, 3.0], "l.values" = [1.0, 2.5, 3.0],
            "l.number2" = 2.5, "l.numComponents" = 3, "l.numValues" = 3,
        }
    }

    case "no children: no entries" {
        doenet r#"<list type="number" name="l"/>"#;
        expect { "l.numComponents" = 0 }
    }

    case "a piece that is no number is the missing value" {
        doenet r#"<list type="number" name="l">1 x 3</list>"#;
        expect { "l.numbers" = [1.0, f64::NAN, 3.0] }
    }

    case "an entry by a literal, past the end, between two, and by a cell" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <list type="number" name="l">1 2.5 3</list>
                  <number name="two">$l[2]</number>
                  <number name="past">$l[4]</number>
                  <number name="half">$l[1.5]</number>
                  <number name="byK">$l[$k]</number>"#;
        expect {
            "two.value" = 2.5, "past.value" = crate::program::MISSING, "half.value" = crate::program::MISSING,
            "byK.value" = 2.5,
        }
        request { "k.value" = 3 }
        expect { "byK.value" = 3 }
        request { "k.value" = 0 }
        expect { "byK.value" = crate::program::MISSING }
        // `$l[4]` and `$l[1.5]` never name an entry; an index from an input
        // can name nothing: a permanent info (#3949).
        diagnostics["cells-no-entry", "doenet-e0104", "doenet-i0054"]
    }

    case "a write through an entry lands on the list's own text piece" {
        doenet r#"<list type="number" name="l">1 2 3</list>
                  <mathInput name="mi" bindValueTo="$l[2]"><label>m</label></mathInput>"#;
        expect { "mi.value" = 2 }
        request { "mi.value" = 9 }
        expect { "l.numbers" = [1, 9, 3] }
    }

    case "a reference is an entry, and a write through it goes to its source" {
        doenet r#"<numberInput name="a" value="5"><label>a</label></numberInput>
                  <list type="number" name="l">$a 3</list>
                  <mathInput name="mi" bindValueTo="$l[1]"><label>m</label></mathInput>"#;
        expect { "l.numbers" = [5, 3], "l.numComponents" = 2 }
        request { "mi.value" = 8 }
        expect { "a.value" = 8, "l.numbers" = [8, 3] }
    }

    // In brackets a list is its items (LISTS-2.9); outside them it is a
    // type mismatch, whatever its count (LISTS-1.7, #4458).
    case "a list of one is its entry in brackets, and no value where one value is read" {
        doenet r#"<list type="number" name="one">7</list>
                  <number name="n">$one</number>
                  <math name="m">2 ($one)</math>"#;
        diagnostics["doenet-w0203"]
        expect { "n.value" = crate::program::MISSING, "m.value" = 14 }
    }

    case "a bare copy has the referent's entries" {
        doenet r#"<list type="number" name="l">1 2 3</list>
                  <list name="c" extend="$l"/>
                  <number name="x">$c[3]</number>"#;
        expect { "c.numbers" = [1, 2, 3], "x.value" = 3 }
    }

    // One that doesn't parse is a blank, with a warning at the list
    // (LISTS-1.8, VALUES-2.3, #5770).
    case "a piece that is math reads as the number it is" {
        doenet r#"<list type="number" name="l">5 1+1 8/2 pi @</list>"#;
        expect { "l.numbers" = [5.0, 2.0, 4.0, std::f64::consts::PI, crate::program::MISSING] }
        diagnostics["cells-bad-math"]
    }

    case "an element child is an entry" {
        doenet r#"<list type="number" name="l">-1 <number>5</number> 9 <math>1+1</math></list>"#;
        expect { "l.numbers" = [-1, 5, 9, 2], "l.numComponents" = 4 }
    }

    case "a nested list's entries are spliced, and a write through one goes to its source" {
        doenet r#"<list type="number" name="a">1 2</list>
                  <list type="number" name="l">$a 3 <list type="number">4 5</list></list>
                  <mathInput name="mi" bindValueTo="$l[2]"><label>m</label></mathInput>"#;
        expect { "l.numbers" = [1, 2, 3, 4, 5], "l.numComponents" = 5 }
        request { "mi.value" = 7 }
        expect { "a.numbers" = [1, 7], "l.numbers" = [1, 7, 3, 4, 5] }
    }

    case "maxNumber keeps the whole entries below it" {
        doenet r#"<list type="number" name="l" maxNumber="2.5">1 2 3</list>
                  <list type="number" name="z" maxNumber="-1">1 2</list>
                  <list type="number" name="m" maxNumber="3">$l 7 8</list>"#;
        expect {
            "l.numbers" = [1, 2], "z.numComponents" = 0, "m.numbers" = [1, 2, 7],
        }
    }

    // In a list a missing entry is a blank entry (VALUES-1.2, VALUES-2.3; ADR 0046).
    case "an entry past the end of a list is a blank entry" {
        doenet r#"<list type="number" name="a">7 8</list>
                  <list type="number" name="l">$a[1] $a[5] 9</list>"#;
        expect { "l.numbers" = [7.0, crate::program::MISSING, 9.0] }
        diagnostics["cells-no-entry"]
    }

    case "a reference inside brackets is part of its piece's math" {
        doenet r#"<number name="a">2</number>
                  <list type="number" name="l">($a+1) 5</list>"#;
        expect { "l.numbers" = [3, 5] }
    }

    // `$l` and `$l[2]` read a list; its entries by a name are no property
    // of it (LISTS-2.3).
    case "a list's entries by a name name nothing" {
        doenet r#"<list type="number" name="l">4 5</list>
                  <number name="a">$l.numbers[2]</number>
                  <number name="b">$l.number1</number>
                  <count name="c">$l.values</count>"#;
        diagnostics["doenet-e0106", "doenet-e0106", "doenet-e0106"]
        expect { "a.value" = crate::program::MISSING, "b.value" = crate::program::MISSING }
    }

    case "an extend of a prop is the list of that prop's entries" {
        // ADR 0073: the value is the list's one child.
        doenet r#"<matrix name="A" numRows="2" numColumns="3"/>
                  <list type="number" name="s" extend="$A.matrixSize"/>
                  <list type="number" name="l">4 5 6</list>
                  <list name="n" extend="$l"/>
                  <list type="number" name="own" extend="$A.matrixSize">7</list>
                  <mathInput name="mi" bindValueTo="$n[2]"><label>m</label></mathInput>"#;
        expect {
            "s.numbers" = [2, 3], "s.numComponents" = 2,
            "n.numbers" = [4, 5, 6], "own.numbers" = [2, 3, 7],
        }
        request { "mi.value" = 9 }
        expect { "l.numbers" = [4, 9, 6] }
    }

    // A math list's entry holds a handle: read as a number, its
    // expression evaluated (`listoperators.test.ts`).
    case "a math list's entries are the numbers they hold" {
        doenet r#"<list name="ml">10 20 x</list>
                  <list type="number" name="l">$ml 5</list>"#;
        expect { "l.numbers" = [10.0, 20.0, f64::NAN, 5.0] }
    }

    case "a list of no entries is the missing value where one value is read" {
        doenet r#"<list type="number" name="l"/>
                  <number name="n">$l</number>
                  <sum name="s">$l 2</sum>"#;
        diagnostics["doenet-w0203"]
        expect { "n.value" = crate::program::MISSING, "s.value" = 2 }
    }

    case "a list operator's entries are spliced as a list's" {
        doenet r#"<list type="number" name="nl">5 3 8 1</list>
                  <count name="c"><differences>30 75 87 147</differences></count>
                  <differences name="undo"><cumulativeSum>$nl</cumulativeSum></differences>
                  <list type="number" name="sorted"><sort>$nl</sort> 9</list>"#;
        expect {
            "c.value" = 3, "undo.numbers" = [3, 8, 1], "sorted.numbers" = [1, 3, 5, 8, 9],
        }
    }

    // Before its own entries (REFERENCES-1.6, REFERENCES-1.9).
    case "a list made from a property that lists adds to its entries" {
        doenet r#"<matrix name="A">(1,2,3) (4,5,6)</matrix><list name="m" extend="$A.matrixSize"/>
                  <list name="n" extend="$m">9</list><list name="o" extend="$A.matrixSize">9</list>
                  <list name="p" extend="$m" maxNumber="1"/>
                  <text name="t">$n; $o; $o[3]; $p; $n.numItems, $o.numItems, $p.numItems</text>"#;
        expect { "t.value" = "1, 1, 9; 1, 1, 9; 9; 1; 3, 3, 1" }
    }

    // COPIES-1.1, COPIES-1.5: a copy holds the values, as one of the
    // property does.
    case "a copy of a list made from a property holds its values" {
        doenet r#"<graph><point name="P">(1,2)</point></graph>
                  <list type="number" name="e" extend="$P.xs"/><list type="number" name="c" copy="$e"/><list type="number" name="d" copy="$c">7</list>
                  <mathInput name="i" bindValueTo="$c[1]"/><mathInput name="j" bindValueTo="$e[2]"/>
                  <text name="t">$P; $e; $c; $d</text>"#;
        expect { "t.value" = "(1, 2); 1, 2; 1, 2; 1, 2, 7" }
        request { "i.value" = 9 }
        expect { "t.value" = "(1, 2); 1, 2; 9, 2; 1, 2, 7" }
        request { "j.value" = 5 }
        expect { "t.value" = "(1, 5); 1, 5; 9, 2; 1, 2, 7" }
    }

    // COPIES-1.5: each point held as it is when the copy is made, so a
    // change to the shape doesn't reach it (#4439).
    case "a copy of a list made from a shape's points holds them" {
        doenet r#"<graph><polygon name="g" vertices="(1,2) (3,4)"/></graph>
                  <list name="e" extend="$g.vertices"/><list name="c" copy="$e"/>
                  <mathInput name="j" bindValueTo="$g.vertices[1].x"/>
                  <text name="t">$e; $c</text>"#;
        expect { "t.value" = "(1, 2), (3, 4); (1, 2), (3, 4)" }
        request { "j.value" = 5 }
        expect { "t.value" = "(5, 2), (3, 4); (1, 2), (3, 4)" }
    }
}
