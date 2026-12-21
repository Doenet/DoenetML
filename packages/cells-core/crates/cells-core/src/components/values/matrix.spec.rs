//! `<matrix>`: a math holding a matrix of its rows or columns, `<row>` and
//! `<column>` under it its own types (ADR 0055; `matrix.test.ts`).

use crate::spec;

spec! {
    matrix;

    case "by rows" {
        doenet r#"<matrix name="A"><row>a b c</row><row>d e f</row></matrix>"#;
        expect {
            "A.expr" = "[[a, b, c], [d, e, f]]",
            "A.numRows" = 2, "A.numColumns" = 3, "A.matrixSize" = [2, 3],
        }
    }

    case "by columns" {
        doenet r#"<matrix name="A"><column>a d</column><column>b e</column><column>c f</column></matrix>"#;
        expect { "A.expr" = "[[a, b, c], [d, e, f]]", "A.numRows" = 2 }
    }

    case "a size fills with the default entry and cuts" {
        doenet r#"<matrix name="A" numRows="3" numColumns="2" defaultEntry="z"><row>a b c</row><row>d e f</row></matrix>"#;
        expect { "A.expr" = "[[a, b], [d, e], [z, z]]", "A.numColumns" = 2 }
    }

    case "nothing given, and a size alone" {
        doenet r#"<matrix name="A"/><matrix name="B" numRows="2"/>"#;
        expect { "A.numRows" = 0, "B.expr" = "[[0], [0]]", "B.numColumns" = 1 }
    }

    case "an entry that reads a value, and children that are one entry" {
        doenet r#"<number name="n">5</number>
                  <matrix name="A"><row>$n x</row></matrix>
                  <matrix name="B" simplify>2<math>x</math></matrix>"#;
        expect { "A.expr" = "[[5, x]]", "B.expr" = "[[2 x]]" }
    }

    case "a copy of its value, by a child or extend, reads its size from the value" {
        doenet r#"<matrix name="A"><row>a b c</row><row>d e f</row></matrix>
                  <matrix name="B">$A</matrix><matrix name="C" extend="$A.value"/>
                  <matrix name="D" extend="$A"/>"#;
        expect {
            "B.expr" = "[[a, b, c], [d, e, f]]", "B.matrixSize" = [2, 3],
            "C.expr" = "[[a, b, c], [d, e, f]]", "C.numColumns" = 3,
            "D.numRows" = 2,
        }
    }

    case "an entry by row then column" {
        doenet r#"<matrix name="A"><row>a b</row><row>c d</row></matrix>
                  <math name="e">$A[2][1]</math>"#;
        expect { "e.expr" = "c" }
    }

    case "an entry by cells, the missing value past the end" {
        doenet r#"<matrix name="A"><row>a b</row><row>c d</row></matrix>
                  <number name="i">1</number><number name="j">2</number>
                  <math name="e">$A[$i][$j] + 1</math><math name="f">$A[3][1]</math>"#;
        expect { "e.expr" = "b + 1", "f.expr" = "＿" }
    }

    // ADR 0041, decisions 3 and 9.
    case "an entry by inputs follows them, and an input bound to one writes it" {
        doenet r#"<matrix name="A"><row>a b</row><row>c d</row></matrix>
                  <mathInput name="i" prefill="1"/><mathInput name="j" prefill="2"/>
                  <math name="e">$A[$i][$j]</math>
                  <mathInput name="w" bindValueTo="$A[2][1]"/>"#;
        // An index from an input can name nothing: a permanent info (#3949).
        diagnostics["doenet-i0054"]
        expect { "e.expr" = "b" }
        request { "w.expr" = "z" }
        expect { "A.expr" = "[[a, b], [z, d]]" }
        request { "i.value" = 2 }
        request { "j.value" = 1 }
        expect { "e.expr" = "z" }
    }

    case "a size that follows a value is refused" {
        doenet r#"<number name="n">2</number><matrix name="A" numRows="$n"/>"#;
        diagnostics["cells-unsupported"]
    }

    // REFERENCES-1.7: a matrix uses one <math> child, the last written, and
    // a <math> beside rows is ignored; each is a warning (`doenet-w0194`).
    case "of several maths, the last is used, with a warning" {
        doenet r#"<matrix name="M"><math format="latex">\begin{bmatrix}1 & 2\end{bmatrix}</math><math format="latex">\begin{bmatrix}5\\6\end{bmatrix}</math></matrix>"#;
        diagnostics["doenet-w0194"]
        expect { "M.expr" = "[[5], [6]]", "M.matrixSize" = [2, 1] }
    }

    case "a math beside rows is ignored, with a warning" {
        doenet r#"<matrix name="M"><row>1 2</row><math>5</math></matrix><number name="c">$M.numColumns</number>"#;
        diagnostics["doenet-w0194"]
        expect { "c.value" = 2 }
    }
}
