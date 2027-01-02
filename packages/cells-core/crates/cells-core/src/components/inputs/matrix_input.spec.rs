//! `<matrixInput>`: its grid of boxes, sized by `numRows` and
//! `numColumns`, and the matrix they make (ADR 0045; `matrixinput.test.ts`).
//! Typing into a box (`mi[i][j]`, row then column) and resizing.

use crate::spec;

spec! {
    matrix_input;

    case "no attributes: one blank box" {
        doenet r#"<matrixInput name="mi"/>"#;
        expect { "mi.expr" = "[[＿]]", "mi.numRows" = 1, "mi.numColumns" = 1 }
    }

    case "a prefill gives the size and the boxes" {
        doenet r#"<matrixInput name="mi" prefill="(a,b)"/>"#;
        expect { "mi.expr" = "[[a], [b]]", "mi.matrixSize" = [2, 1] }
    }

    case "a size larger than the prefill fills with the default entry" {
        doenet r#"<matrixInput name="mi" prefill="(a,b)^T" numRows="2" numColumns="3" defaultEntry="0"/>"#;
        expect { "mi.expr" = "[[a, b, 0], [0, 0, 0]]" }
    }

    // `mi[i][j]` is the box in row `i`, column `j`.
    case "typing into its boxes makes the matrix" {
        doenet r#"<matrixInput name="mi" numRows="2" numColumns="2"/>"#;
        request { "mi[1][1][1].expr" = "a" }
        request { "mi[2][1][2].expr" = "d" }
        expect { "mi.expr" = "[[a, ＿], [＿, d]]" }
    }

    // Its rows and columns, of the matrix it holds, as a `<matrix>`'s and
    // the current core's (#2866): `$mi.rows[2]` a matrix of one row.
    case "its rows and columns follow what is typed" {
        doenet r#"<matrixInput name="mi" numRows="2" numColumns="2" defaultEntry="0"/>
                  <math name="r" extend="$mi.rows[2]"/><math name="c" extend="$mi.columns[1]"/>"#;
        // A reader can resize it: an info at load (DIAGNOSTICS-2.9, #5180).
        diagnostics["doenet-i0054"]
        expect { "r.expr" = "(0, 0)", "c.expr" = "(0, 0)" }
        request { "mi[2][1][1].expr" = "b" }
        expect { "r.expr" = "(b, 0)", "c.expr" = "(0, b)" }
    }

    // As the current core's `accumulatedComponents` does.
    case "a resize keeps what was typed by row and column" {
        doenet r#"<matrixInput name="mi"/>"#;
        request { "mi[1][1][1].expr" = "a" }
        request { "mi.numRows" = 2 }
        request { "mi[2][1][1].expr" = "b" }
        request { "mi.numColumns" = 2 }
        expect { "mi.expr" = "[[a, ＿], [b, ＿]]" }
        request { "mi[1][1][2].expr" = "c" }
        request { "mi[2][1][2].expr" = "d" }
        request { "mi.numRows" = 1 }
        expect { "mi.expr" = "[[a, c]]" }
        request { "mi[1][1][2].expr" = "e" }
        request { "mi.numColumns" = 1 }
        request { "mi[1][1][1].expr" = "f" }
        expect { "mi.expr" = "[[f]]" }
        request { "mi.numColumns" = 2 }
        request { "mi.numRows" = 2 }
        expect { "mi.expr" = "[[f, e], [b, d]]" }
        // Three columns: the third is new, and the second keeps its entries.
        request { "mi.numColumns" = 3 }
        expect { "mi.expr" = "[[f, e, ＿], [b, d, ＿]]" }
        request { "mi.numRows" = 0 }
        expect { "mi.numRows" = 0 }
    }

    // A size that is no number counts none.
    case "a size that follows an input, which a resize writes" {
        doenet r#"<mathInput name="n"/>
                  <matrixInput name="mi" prefill="(a,b)^T" numRows="$n" numColumns="2"/>"#;
        diagnostics ["cells-setting-default"]
        expect { "mi.numRows" = 0 }
        request { "mi.numRows" = 2 }
        expect { "n.value" = 2, "mi.expr" = "[[a, b], [＿, ＿]]" }
    }

    case "bound to a value, its boxes are the value's entries" {
        doenet r#"<mathInput name="m" prefill="(a,b)"/>
                  <matrixInput name="mi" bindValueTo="$m"/>"#;
        expect { "mi.numRows" = 2, "mi.expr" = "[[a], [b]]" }
        request { "mi[2][1][1].expr" = "q" }
        expect { "m.expr" = "(a, q)", "mi.expr" = "[[a], [q]]" }
        request { "mi.numRows" = 3 }
        expect { "m.expr" = "(a, q, ＿)" }
        request { "mi.numColumns" = 2 }
        expect { "mi.expr" = "[[a, ＿], [q, ＿], [＿, ＿]]" }
    }

    // ADR 0060: the matrix's size is fixed, so a resize is dropped.
    case "bound to a matrix, typing writes its entry" {
        doenet r#"<matrix name="A"><row>a b</row><row>c d</row></matrix>
                  <matrix name="A2" extend="$A.value"/>
                  <matrixInput name="mi" bindValueTo="$A"/>
                  <matrixInput name="mi2" bindValueTo="$A2"/>"#;
        diagnostics["cells-matrix-size-controls", "cells-matrix-size-controls"]
        expect { "mi.expr" = "[[a, b], [c, d]]" }
        request { "mi[1][1][2].expr" = "x" }
        expect { "A.expr" = "[[a, x], [c, d]]", "A2.expr" = "[[a, x], [c, d]]" }
        // Through the copy of its value, to the matrix it copies.
        request { "mi2[2][1][1].expr" = "y" }
        expect { "A.expr" = "[[a, x], [y, d]]" }
        request { "mi.numRows" = 3 }
        dropped(1)
        expect { "mi.numRows" = 2 }
    }

    // ADR 0018: math text that is an expression (a matrix in LaTeX) is
    // resized by a resize, as the current core's `matrixinput.test.ts`
    // ("bind to matrix") does.
    case "bound to math text of a matrix, a resize writes it" {
        doenet r#"<math name="m0" format="latex">\begin{matrix}a &amp; b\\c &amp; d\end{matrix}</math>
                  <matrixInput name="mi" bindValueTo="$m0"/>
                  <matrix extend="$mi.value" name="m1"/>"#;
        request { "mi.numRows" = 3 }
        expect { "m0.expr" = "[[a, b], [c, d], [＿, ＿]]" }
        request { "mi[3][1][1].expr" = "q" }
        expect { "m0.expr" = "[[a, b], [c, d], [q, ＿]]", "m1.expr" = "[[a, b], [c, d], [q, ＿]]" }
    }

    // A math that names nothing takes a tuple of another size (#3480); one
    // whose entry names a value has as many as are written.
    case "bound to a tuple, typing writes its entry, and a resize only what holds one" {
        doenet r#"<math name="t">(a,b)</math>
                  <matrixInput name="mi" bindValueTo="$t"/>"#;
        expect { "mi.expr" = "[[a], [b]]" }
        request { "mi[2][1][1].expr" = "q" }
        expect { "t.expr" = "(a, q)" }
        request { "mi.numRows" = 3 }
        expect { "t.expr" = "(a, q, ＿)", "mi.numRows" = 3 }
    }

    // ADR 0094: what a shrink cut off comes back when it grows again.
    case "bound, it remembers its largest grid" {
        doenet r#"<mathInput name="m" prefill="(a,b)"/>
                  <matrixInput name="mi" bindValueTo="$m"/>"#;
        request { "mi.numRows" = 3 }
        request { "mi[3][1][1].expr" = "q" }
        expect { "m.expr" = "(a, b, q)" }
        request { "mi.numRows" = 2 }
        expect { "m.expr" = "(a, b)" }
        request { "mi.numColumns" = 2 }
        expect { "m.expr" = "[[a, ＿], [b, ＿]]" }
        request { "mi[1][1][2].expr" = "c" }
        request { "mi.numColumns" = 1 }
        request { "mi.numRows" = 3 }
        expect { "m.expr" = "[[a], [b], [q]]" }
        request { "mi.numColumns" = 2 }
        expect { "m.expr" = "[[a, c], [b, ＿], [q, ＿]]" }
    }

    case "as an answer's input, its matrix is the response" {
        doenet r#"<matrix name="A"><row>1 x</row></matrix>
                  <answer name="ans"><matrixInput name="mi" numRows="1" numColumns="2"/>
                    <award>$A</award></answer>"#;
        request { "mi[1][1][1].expr" = "1" }
        request { "mi[1][1][2].expr" = "x" }
        act("ans", "submitAnswer")
        expect { "ans.creditAchieved" = 1 }
    }

    // `matrix` is its value, as the current core's.
    case "its matrix is its value" {
        doenet r#"<matrixInput name="mi" prefill="(a,b)"/><math name="m">$mi.matrix</math><math name="v">$mi.value</math>"#;
        expect { "m.expr" = "[[a], [b]]", "v.expr" = "[[a], [b]]" }
        request { "mi[1][1][1].expr" = "c" }
        expect { "m.expr" = "[[c], [b]]", "v.expr" = "[[c], [b]]" }
    }

    // An extend is the same input (REFERENCES-1.9): its boxes and its size
    // are its source's, whichever is written.
    case "an extend has its source's boxes and size" {
        doenet r#"<matrixInput name="mi" prefill="(a,b)^T"/><matrixInput name="m2" extend="$mi"/>"#;
        expect { "m2.expr" = "[[a, b]]" }
        request { "mi[1][1][1].expr" = "p" }
        expect { "m2.expr" = "[[p, b]]", "m2[1][1][1].expr" = "p" }
        request { "m2[1][1][2].expr" = "q" }
        expect { "mi.expr" = "[[p, q]]", "mi[1][1][2].expr" = "q" }
        request { "m2.numRows" = 2 }
        expect { "mi.expr" = "[[p, q], [＿, ＿]]", "m2.numRows" = 2 }
        request { "m2[2][1][1].expr" = "r" }
        expect { "mi.expr" = "[[p, q], [r, ＿]]" }
    }

    // A copy is an input of its own, made as its source was (COPIES-1.1).
    case "a copy has boxes and a size of its own" {
        doenet r#"<matrixInput name="mi" prefill="(a,b)^T" defaultEntry="0"/><matrixInput name="m3" copy="$mi"/>"#;
        request { "mi[1][1][1].expr" = "p" }
        request { "m3[1][1][2].expr" = "q" }
        request { "m3.numRows" = 2 }
        expect { "mi.expr" = "[[p, b]]", "m3.expr" = "[[a, q], [0, 0]]" }
    }

    case "in a container extended or copied" {
        doenet r#"<group name="g"><matrixInput name="mi" numColumns="2"/></group>
                  <group name="e" extend="$g"/><group name="c" copy="$g"/><group name="ee" extend="$e"/>"#;
        request { "g.mi[1][1][1].expr" = "p" }
        request { "e.mi[1][1][2].expr" = "q" }
        request { "c.mi[1][1][2].expr" = "z" }
        expect { "g.mi.expr" = "[[p, q]]", "e.mi.expr" = "[[p, q]]", "ee.mi.expr" = "[[p, q]]", "c.mi.expr" = "[[＿, z]]" }
        request { "ee.mi.numColumns" = 1 }
        expect { "g.mi.expr" = "[[p]]", "c.mi.numColumns" = 2 }
    }

    case "an extend and a copy of one whose prefill is followed" {
        doenet r#"<mathInput name="m" prefill="a"/><matrixInput name="mi" prefill="($m,b)^T"/>
                  <matrixInput name="m2" extend="$mi"/><matrixInput name="m3" copy="$mi"/>"#;
        request { "m.expr" = "c" }
        expect { "mi.expr" = "[[c, b]]", "m2.expr" = "[[c, b]]", "m3.expr" = "[[c, b]]" }
        request { "m2[1][1][1].expr" = "p" }
        request { "m.expr" = "d" }
        expect { "mi.expr" = "[[p, b]]", "m2.expr" = "[[p, b]]", "m3.expr" = "[[d, b]]" }
    }

    case "a bound one in a container extended or copied" {
        doenet r#"<mathInput name="m" prefill="(a,b)"/><group name="g"><matrixInput name="mi" bindValueTo="$m"/></group>
                  <group name="e" extend="$g"/><group name="c" copy="$g"/>"#;
        request { "e.mi[1][1][1].expr" = "p" }
        request { "c.mi[2][1][1].expr" = "q" }
        expect { "m.expr" = "(p, q)", "g.mi.expr" = "[[p], [q]]", "e.mi.expr" = "[[p], [q]]", "c.mi.expr" = "[[p], [q]]" }
    }

    case "an extend with settings of its own" {
        doenet r#"<matrixInput name="mi" numColumns="2"/><matrixInput name="m2" extend="$mi" showSizeControls="false" hide><label>L</label></matrixInput>"#;
        request { "m2[1][1][1].expr" = "p" }
        expect { "mi.expr" = "[[p, ＿]]" }
    }

    // Text is no child of its (#4937): a warning, and the rest is read.
    case "text written in it is left out, with a warning" {
        doenet r#"<matrixInput name="m">(1,2)</matrixInput><matrixInput name="p" prefill="7">x<label>L</label></matrixInput><matrixInput name="b">$p and 3</matrixInput><matrixInput name="c" bindValueTo="$p">y</matrixInput>"#;
        diagnostics["doenet-w0107", "doenet-w0107", "doenet-w0107", "doenet-w0107"]
        expect { "m.expr" = "[[＿]]", "p.expr" = "[[7]]", "b.expr" = "[[7]]", "c.expr" = "[[7]]" }
        request { "m[1][1][1].expr" = "3" }
        expect { "m.expr" = "[[3]]" }
    }

    case "an extend takes no content" {
        doenet r#"<math name="a">3</math><matrixInput name="m"/><matrixInput extend="$m">x</matrixInput><matrixInput extend="$m">$a</matrixInput>"#;
        diagnostics["doenet-e0057", "doenet-e0057"]
    }

    // In a copied container it extends the copy of its source, and its
    // source itself where that wasn't copied (COPIES-1.4).
    case "an extend in a copied section is its source's copy" {
        doenet r#"<matrixInput name="out" prefill="1"/><section name="s"><matrixInput name="mi" prefill="2"/><matrixInput name="m2" extend="$mi"/><matrixInput name="o2" extend="$out"/></section>
                  <section name="t" copy="$s"/>"#;
        request { "t.m2[1][1][1].expr" = "p" }
        request { "t.o2[1][1][1].expr" = "q" }
        expect { "mi.expr" = "[[2]]", "t.mi.expr" = "[[p]]", "t.m2.expr" = "[[p]]", "out.expr" = "[[q]]", "t.o2.expr" = "[[q]]" }
    }

    // Refused rather than boxes no typing reaches.
    case "an extend with a size of its own is refused" {
        doenet r#"<matrixInput name="mi" numColumns="2"/><matrixInput name="m2" extend="$mi" numRows="2"/>"#;
        diagnostics["cells-unsupported"]
    }

    // Its boxes and its size start as its source's are, and are its own
    // (COPIES-1.2, #5826); a row it adds starts as the default entry.
    case "a copyWithState starts as its source is" {
        doenet r#"<matrixInput name="mi" prefill="(a,b)" defaultEntry="7"/><matrixInput name="mc" copyWithState="$mi"/>"#;
        request { "mi[1][1][1].expr" = "x" }
        expect { "mi.expr" = "[[x], [b]]", "mc.expr" = "[[a], [b]]", "mc.prefill" = "(a, b)" }
        request { "mc[2][1][1].expr" = "y" }
        request { "mc.numRows" = 3 }
        expect { "mi.expr" = "[[x], [b]]", "mc.expr" = "[[a], [y], [7]]" }
    }

    case "a copyWithState may write a size and a default entry" {
        doenet r#"<matrixInput name="mi" prefill="1"/><matrixInput name="mc" copyWithState="$mi" numRows="2" defaultEntry="8"/>"#;
        expect { "mc.expr" = "[[1], [8]]" }
    }

    // Refused: which boxes still follow the prefill isn't copied; and a
    // prefill would start boxes that start as the source's.
    case "a copyWithState with a prefill, or of one that follows its prefill, is refused" {
        doenet r#"<math name="y">3</math><matrixInput name="mi" prefill="($y,2)"/><matrixInput copyWithState="$mi"/><matrixInput name="m2"/><matrixInput copyWithState="$m2" prefill="5"/>"#;
        diagnostics["cells-unsupported", "cells-unsupported"]
    }

    // Its boxes start as those of its source, and are its own (COPIES-1.2).
    case "a copyWithState of a container holding one has its entries" {
        doenet r#"<group name="g"><matrixInput name="mi" numRows="2" prefill="(1,2)"/></group>
            <group name="h" copyWithState="$g"/><math name="m">$h.mi</math>"#;
        diagnostics[]
        expect { "m.expr" = "[[1], [2]]" }
    }
}
