//! `<binCounts>`: how many operands fall in each bin between its cut
//! points (`countoperators.test.ts`).

use crate::spec;

spec! {
    bin_counts;

    case "left-closed bins, the last closed at its upper cut point" {
        doenet r#"<list type="number" name="edges">0 1 2</list>
                  <list type="number" name="v">0 0.5 1 1.5 2</list>
                  <binCounts name="b" bins="$edges">$v</binCounts>"#;
        expect { "b.numbers" = [2, 3], "b.numComponents" = 2, "b.number2" = 3 }
    }

    case "the result is an ordinary list" {
        doenet r#"<list type="number" name="edges">0 1 2 3</list>
                  <list type="number" name="v">0.5 0.5 1.5 2.5 2.5 2.5</list>
                  <binCounts name="b" bins="$edges">$v</binCounts>
                  <sum name="sum">$b</sum>
                  <list type="number" name="all">$b</list>"#;
        expect { "sum.value" = 6, "all.numItems" = 3, "all.number1" = 2, "all.number2" = 1, "all.number3" = 3 }
    }

    case "right-closed bins, the first closed at its lower cut point" {
        doenet r#"<binCounts name="b" bins="0 1 2" closed="right">0 0.5 1 1.5 2</binCounts>"#;
        expect { "b.numbers" = [3, 2] }
    }

    case "bare math is read as numbers, and values outside every bin are not counted" {
        doenet r#"<binCounts name="b" bins="0 1 2">-1 0 1/2 1 3/2 2 5</binCounts>
                  <binCounts bins="0 1 2"><number>1</number><number>3</number></binCounts>"#;
        // One for plain text, and one at an item (#5981).
        diagnostics["cells-outside-cut-points", "cells-outside-cut-points"]
        expect { "b.numbers" = [2, 3] }
    }

    case "zero-width bins" {
        doenet r#"<binCounts name="l" bins="0 1 1"><number>1</number></binCounts>
                  <binCounts name="r" bins="0 0 1" closed="right"><number>0</number></binCounts>
                  <binCounts name="m" bins="0 1 1 2"><number>1</number></binCounts>"#;
        expect { "l.numbers" = [0, 1], "r.numbers" = [1, 0], "m.numbers" = [0, 0, 1] }
    }

    case "a value that is no number lands in no bin" {
        doenet r#"<binCounts name="b" bins="0 1 2"><number>x</number><number>1.5</number></binCounts>"#;
        expect { "b.numbers" = [0, 1] }
        // At the item (binCounts.not-a-number, #5704).
        diagnostics["doenet-w0140"]
    }

    case "recounts when a value changes" {
        doenet r#"<numberInput name="a" value="0.5"><label>a</label></numberInput>
                  <binCounts name="b" bins="0 1 2">$a 1.5</binCounts>"#;
        diagnostics ["doenet-w0140"]
        expect { "b.numbers" = [1, 1] }
        request { "a.value" = 1.25 }
        expect { "b.numbers" = [0, 2] }
    }

    // None, as with none written (#5180): it had two missing ones.
    case "cut points that come not to ascend have no counts" {
        doenet r#"<numberInput name="c" value="1"><label>c</label></numberInput>
                  <binCounts name="b" bins="0 $c 2">0.5 1.5</binCounts>
                  <isNumber name="first">$b[1]</isNumber>"#;
        diagnostics["cells-parameter-may-empty", "doenet-i0054"]
        expect { "b.numbers" = [1, 1], "first.value" = 1 }
        request { "c.value" = 3 }
        expect { "b.numComponents" = 0, "first.value" = 0 }
    }

    // An error at the tag, boxing it (DIAGNOSTICS-2.1, #5235).
    case "omitting bins is an error" {
        doenet r#"<binCounts name="b">1 2</binCounts>"#;
        diagnostics["cells-missing-attribute"]
    }

    case "fewer than two cut points gives no counts" {
        doenet r#"<list type="number" name="edges">5</list>
                  <binCounts name="b" bins="$edges">1 2</binCounts>"#;
        expect { "b.numComponents" = 0 }
        diagnostics["doenet-w0139"]
    }

    case "written cut points that decrease, or are no number, give no counts" {
        doenet r#"<binCounts name="d" bins="0 5 2">1 3</binCounts>
                  <binCounts name="x" bins="1 x 5">1 3</binCounts>"#;
        expect { "d.numComponents" = 0, "x.numComponents" = 0 }
        diagnostics["doenet-w0141", "doenet-w0141"]
    }

    // Texts that are no numbers are in no bin; a reference to them says
    // nothing at load (#5704), where every count was 0 with a warning.
    case "texts that are no numbers are in no bin" {
        doenet r#"<list type="text" name="w">apple fig 0.5</list>
                  <binCounts name="b" bins="0 1 2">$w</binCounts>"#;
        expect { "b.numbers" = [1, 0] }
    }

    // Its cut points read back, as the current core's, whether or not
    // they describe bins (#2960).
    case "its cut points" {
        doenet r#"<list type="number" name="edges">-3 -1 1 3</list>
                  <binCounts name="h" bins="$edges">-2 0 0.5 2 2.5</binCounts>
                  <binCounts name="d" bins="3 1">1</binCounts>
                  <text name="t">$h.binEdges|$h.binEdges[2]|[$d.binEdges]</text>"#;
        expect { "t.value" = "-3, -1, 1, 3|-1|[3, 1]" }
        diagnostics["doenet-w0141"]
    }

    // Bins written that describe none are an error at `bins`, with no
    // counts (DIAGNOSTICS-2.8, #5234).
    case "bins that aren't cut points are an error at them" {
        doenet r#"<binCounts name="a" bins="5">1 2</binCounts><binCounts name="b" bins="0 5 2">1 3 4</binCounts>
                  <binCounts name="c" bins="1 x 5">0 0</binCounts>
                  <text name="t">$a|$b|$c</text>"#;
        diagnostics["doenet-w0139", "doenet-w0141", "doenet-w0141"]
        expect { "t.value" = "||" }
    }
}
