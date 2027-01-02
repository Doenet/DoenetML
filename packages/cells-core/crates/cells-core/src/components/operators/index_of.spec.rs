//! `<argMin>`, `<argMax>`, `<indexOf>` and `<searchSorted>`: a position
//! among their operands, as the current core's index operators give it
//! (`listoperators.test.ts`).

use crate::spec;

spec! {
    index_of;

    case "the least and the greatest, the first of equal ones" {
        doenet r#"<argMin name="lo">3 1 4 1 5 9 2 6</argMin>
                  <argMax name="hi">3 1 4 1 5 9 2 9</argMax>
                  <argMin name="none"></argMin>"#;
        diagnostics["doenet-w0268"]
        expect { "lo.value" = 2, "hi.value" = 6, "none.value" = 0 }
    }

    // #3984: a list target, whatever its count, gives a list of
    // positions, one per target entry; an action's target is what it
    // writes, an indexOf's what it reads, so the list stays as written.
    case "an indexOf of a list target is a list of positions" {
        doenet r#"<list name="t">30 10 5</list><list name="one">20</list><list name="w" type="text">b z</list>
                  <indexOf name="i" target="$t">10 20 30</indexOf>
                  <indexOf name="j" target="$one">10 20 30</indexOf>
                  <indexOf name="k" target="$w">a b c</indexOf>"#;
        expect {
            "i.numItems" = 3, "i.number1" = 3, "i.number2" = 1, "i.number3" = 0,
            "j.numItems" = 1, "j.number1" = 2,
            "k.numItems" = 2, "k.number1" = 2, "k.number2" = 0,
        }
    }

    // #3005: a searchSorted's list target gives a place per entry, with
    // its side; none for an empty target.
    case "a searchSorted of a list target is a list of places" {
        doenet r#"<list name="t">0 4 9</list>
                  <searchSorted name="s" target="$t">1 3 5</searchSorted>
                  <searchSorted name="r" target="1 3" side="right">1 3 5</searchSorted>
                  <searchSorted name="e" target="">1 2</searchSorted>"#;
        expect {
            "s.numItems" = 3, "s.number1" = 1, "s.number2" = 3, "s.number3" = 4,
            "r.numItems" = 2, "r.number1" = 2, "r.number2" = 3,
            "e.numItems" = 0,
        }
    }

    // #3984: targets written as several pieces, or none, are a list too;
    // one piece is one target, one value.
    case "targets written as several pieces, or none, give a list" {
        doenet r#"<indexOf name="i" target="3 1">1 3 5</indexOf>
                  <indexOf name="e" target="">1 2</indexOf>
                  <indexOf name="one" target="3">1 3 5</indexOf>"#;
        expect { "i.numItems" = 2, "i.number1" = 2, "i.number2" = 1, "e.numItems" = 0, "one.value" = 2 }
    }

    case "the first equal to the target, or 0" {
        doenet r#"<indexOf name="i" target="20">10 20 30 20</indexOf>
                  <indexOf name="j" target="99">10 20 30</indexOf>"#;
        expect { "i.value" = 2, "j.value" = 0 }
    }

    case "a target from an input follows it" {
        doenet r#"<numberInput name="t" value="1"><label>t</label></numberInput>
                  <indexOf name="i" target="$t">10 20 30</indexOf>"#;
        expect { "i.value" = 0 }
        request { "t.value" = 30 }
        expect { "i.value" = 3 }
    }

    case "where the target goes among sorted values, before or after equal ones" {
        doenet r#"<searchSorted name="mid" target="25">10 20 30</searchSorted>
                  <searchSorted name="left" target="20">10 20 20 30</searchSorted>
                  <searchSorted name="right" target="20" side="right">10 20 20 30</searchSorted>
                  <searchSorted name="past" target="99">10 20 30</searchSorted>
                  <searchSorted name="empty" target="5"></searchSorted>"#;
        diagnostics["doenet-w0268"]
        expect {
            "mid.value" = 3, "left.value" = 2, "right.value" = 4,
            "past.value" = 4, "empty.value" = 0,
        }
    }

    case "unsorted values get 0, unless allowUnsorted" {
        doenet r#"<searchSorted name="no" target="25">30 10 20</searchSorted>
                  <searchSorted name="yes" target="25" allowUnsorted>30 10 20</searchSorted>"#;
        diagnostics["doenet-w0164"]
        expect { "no.value" = 0, "yes.value" = 3 }
    }

    // LISTS-2.12, #1965.
    case "a target with no place in the ordering gets 0, warned of where it is written" {
        doenet r#"<searchSorted name="n" target="x">1 3 5</searchSorted>
                  <searchSorted name="u" target="x" allowUnsorted>5 3 1</searchSorted>
                  <searchSorted name="m" type="math" target="i">1 2 3</searchSorted>
                  <searchSorted name="l" target="4 x 1/2">1 3 5</searchSorted>
                  <searchSorted name="w" target="y">1 9 x</searchSorted>"#;
        diagnostics["cells-target-no-place", "cells-target-no-place", "cells-target-no-place", "cells-target-no-place"]
        expect {
            "n.value" = 0, "u.value" = 0, "m.value" = 0,
            "l.number1" = 3, "l.number2" = 0, "l.number3" = 1, "w.value" = 4,
        }
    }

    // LISTS-2.5, #4396.
    case "a type written converts, and with none two types are an error" {
        doenet r#"<argMin name="n" type="number"><number>10</number> <text>9</text></argMin>
                  <argMin name="t" type="text"><number>10</number> <text>9</text></argMin>
                  <indexOf name="b" target="true"><boolean>false</boolean> <boolean>true</boolean></indexOf>
                  <searchSorted name="p" target="b">a <text>c</text></searchSorted>"#;
        expect { "n.value" = 2, "t.value" = 1, "b.value" = 2, "p.value" = 2 }
    }

    case "items of two types are an error" {
        doenet r#"<argMin name="n"><number>3</number> <text>1</text></argMin>"#;
        diagnostics["doenet-e0076"]
    }

    // No position, as the current core's `listoperators.test.ts` has it.
    // An attribute it can't work without: an error at it, boxing it
    // (DIAGNOSTICS-2.1, #5235).
    case "no target is an error" {
        doenet r#"<indexOf name="i">10 20 30</indexOf>
                  <searchSorted name="s">10 20 30</searchSorted>"#;
        diagnostics["cells-missing-attribute", "cells-missing-attribute"]
    }

    // An operator with no operands written is reported, a warning.
    case "no values to look through is a warning, and no position" {
        doenet r#"<argMin name="a"></argMin>
                  <searchSorted name="s" target="5"></searchSorted>"#;
        diagnostics["doenet-w0268", "doenet-w0268"]
        expect { "a.value" = 0, "s.value" = 0 }
    }

    // Texts compare as text (ADR 0108), as the current core's do.
    case "texts compare as text, a referenced text list too" {
        doenet r#"<list type="text" name="tl">pear apple</list>
                  <text name="t">apple</text>
                  <argMin name="a">$tl</argMin>
                  <argMax name="b" type="text">pear apple fig</argMax>
                  <indexOf name="c" target="$t">pear apple fig</indexOf>
                  <searchSorted name="d" type="text" target="b">a c d</searchSorted>
                  <searchSorted name="e" type="text" target="cherry" allowUnsorted>pear apple cherry</searchSorted>"#;
        expect { "a.value" = 2, "b.value" = 1, "c.value" = 2, "d.value" = 2, "e.value" = 2 }
    }

    // Sortedness is judged by the comparison the search uses: `2 10` is
    // out of order as text.
    case "text values out of text order are warned of" {
        doenet r#"<searchSorted name="s" type="text" target="b">2 10</searchSorted>"#;
        diagnostics["doenet-w0164"]
        expect { "s.value" = 0 }
    }

    // DIAGNOSTICS-2.2, #4352, #4179.
    case "items written out of order in components or a named list are warned of" {
        doenet r#"<list name="l" type="number">30 87 75</list><list name="t" type="text">pear fig</list>
                  <sort name="o">$l</sort><mathInput name="mi" prefill="0"><label>a</label></mathInput>
                  <searchSorted name="a" target="4"><math>1</math><math>x</math><math>9</math></searchSorted>
                  <searchSorted name="b" target="80">$l</searchSorted>
                  <searchSorted name="c" type="text" target="g">$t</searchSorted>
                  <searchSorted name="d" target="80">$o</searchSorted>
                  <searchSorted name="e" target="4">1 $mi 5</searchSorted>
                  <searchSorted name="f" target="80" allowUnsorted>$l</searchSorted>"#;
        diagnostics["doenet-w0164", "doenet-w0164", "doenet-w0164", "cells-items-may-be-unsorted"]
        expect {
            "a.value" = 0, "b.value" = 0, "c.value" = 0, "d.value" = 3, "e.value" = 0,
            "f.value" = 3,
        }
    }

    case "booleans compare false before true" {
        doenet r#"<argMin name="a" type="boolean">true false true</argMin>
                  <argMax name="b" type="boolean">false true false</argMax>
                  <indexOf name="c" type="boolean" target="true">false true false</indexOf>"#;
        expect { "a.value" = 2, "b.value" = 2, "c.value" = 2 }
    }

    case "a target on argMin is refused" {
        doenet r#"<argMin name="a" target="2">1 2</argMin>"#;
        diagnostics["cells-unsupported"]
    }

    // Its text and LaTeX, its value shown; one entry, as the current
    // core's (a math there, #2866).
    case "argMax and argMin show their positions" {
        doenet r#"<argMax name="a">3 7 2</argMax><argMin name="b" displayDigits="2">3 7 2</argMin>
                  <text name="at">$a.text</text><text name="bl">$b.latex</text>
                  <number name="d" extend="$a.numDimensions"/>"#;
        expect { "at.value" = "2", "bl.value" = "3", "d.value" = 1 }
    }

    // #4535: plain text is maths, ordered as a sort orders them: by
    // value, those with none after them by their text.
    case "plain text is maths, ordered as a sort orders them" {
        doenet r#"<argMin name="a">10 9 x</argMin><argMax name="b">10 9 x</argMax>
                  <argMin name="c">4/2 2 x</argMin>
                  <searchSorted name="d" target="9.5">9 10 x</searchSorted>
                  <searchSorted name="e" target="y">9 10 x z</searchSorted>
                  <indexOf name="f" target="0.5">1/2 x</indexOf>
                  <indexOf name="g" target="0.5">1/2 3</indexOf>
                  <indexOf name="h" target="x">1/2 x</indexOf>"#;
        expect {
            "a.value" = 2, "b.value" = 3, "c.value" = 1, "d.value" = 2,
            "e.value" = 4, "f.value" = 1, "g.value" = 1, "h.value" = 2,
        }
        diagnostics[]
    }

    // A math's attributes that change no position, an `<argMax>`'s and an
    // `<argMin>`'s as the current core's (#2866): accepted and read back;
    // refused on an `<indexOf>`, no math there.
    case "a math's attributes that change no position" {
        doenet r#"<argMax name="a" simplify expand createVectors createIntervals>3 7 2</argMax>
                  <argMin name="b" simplify="full">3 7 2</argMin>
                  <indexOf name="i" target="7" createVectors>3 7 2</indexOf>
                  <text name="t">$a.simplify $a.createVectors $b.expand</text>"#;
        diagnostics ["cells-unsupported-attribute"]
        expect { "a.value" = 2, "b.value" = 3, "i.value" = 2, "t.value" = "full true false" }
    }

    // An `<argMin>`'s and an `<argMax>`'s operands' text read as their
    // reading settings say.
    case "the reading settings of an argMin and an argMax read their operands" {
        doenet r#"<argMin name="a">2E-3 1</argMin><argMin name="b" parseScientificNotation>2E-3 1</argMin>
                  <argMax name="c" format="latex">1 \frac{9}{2}</argMax>
                  <argMin name="d" splitSymbols="false" unordered>xy 3 1</argMin>"#;
        expect { "a.value" = 2.0, "b.value" = 1.0, "c.value" = 2.0, "d.value" = 3.0 }
        diagnostics []
    }

    case "one of numbers or of texts takes no setting that reads maths" {
        doenet r#"<argMin name="a" type="number" splitSymbols="false">3 1</argMin>
                  <argMax name="b" type="text" parseScientificNotation>c b</argMax>
                  <indexOf name="i" target="1" format="text">3 1</indexOf>"#;
        expect { "a.value" = 2.0, "b.value" = 1.0, "i.value" = 2.0 }
        diagnostics["cells-unsupported-attribute", "cells-unsupported-attribute", "cells-unsupported-attribute"]
    }

    // argMin.blank, argMax.blank (#5981)
    case "items all written as blanks have no least or greatest" {
        doenet r#"<argMax name="a"><math/></argMax><argMin name="b"><math/> <math>2+()</math></argMin>
                  <argMax name="c"><math>2+()</math> <number>5</number> <number>1</number></argMax>
                  <argMin name="d"><math>2+()</math> <number>5</number> <number>1</number></argMin>
                  <text name="t">$a|$b</text>"#;
        diagnostics["cells-content-needed", "cells-content-needed"]
        expect { "c.value" = 2, "d.value" = 3, "t.value" = "＿|＿" }
    }
}
