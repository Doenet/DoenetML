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

    // A literal row past those written names nothing in any state: an
    // error at the reference, its box in the math's place (DIAGNOSTICS-2.7,
    // #3075).
    case "an entry by cells, and an error past the end" {
        doenet r#"<matrix name="A"><row>a b</row><row>c d</row></matrix>
                  <number name="i">1</number><number name="j">2</number>
                  <math name="e">$A[$i][$j] + 1</math><math name="f">$A[3][1]</math>"#;
        diagnostics["cells-no-entry"]
        expect { "e.expr" = "b + 1" }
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

    // REFERENCES-1.7: a matrix uses one <math> child, the last written, an
    // info at each other (#5444); a <math> beside rows is ignored, a warning
    // (`doenet-w0194`).
    case "of several maths, the last is used, with an info" {
        doenet r#"<matrix name="M"><math format="latex">\begin{bmatrix}1 & 2\end{bmatrix}</math><math format="latex">\begin{bmatrix}5\\6\end{bmatrix}</math></matrix>"#;
        diagnostics["cells-replaced-by-a-later-one"]
        expect { "M.expr" = "[[5], [6]]", "M.matrixSize" = [2, 1] }
    }

    case "a math beside rows is ignored, with a warning" {
        doenet r#"<matrix name="M"><row>1 2</row><math>5</math></matrix><number name="c">$M.numColumns</number>"#;
        diagnostics["doenet-w0194"]
        expect { "c.value" = 2 }
    }

    // A `<cell>` in a row is one entry, as in a tabular's row (#3241).
    case "a row of cells" {
        doenet r#"<matrix name="A"><row><cell>1</cell><cell>2</cell></row><row><cell>3</cell><cell>x</cell></row></matrix>"#;
        expect { "A.expr" = "[[1, 2], [3, x]]", "A.matrixSize" = [2, 2] }
    }

    // LISTS-1.3: a matrix has no coordinates, and its row is a vector
    // (NAMES-1.3), which equals a vector and not an interval (#3241).
    case "no coordinates, and a row is a vector" {
        doenet r#"<matrix name="A"><row>1 2</row><row>3 4</row></matrix>
                  <math name="i" createIntervals>(1,2)</math>
                  <boolean name="v">$A[1] = ⟨1,2⟩</boolean><boolean name="n">$A[1] = $i</boolean>
                  <p>$A.x</p>"#;
        diagnostics["doenet-e0106"]
        expect { "v.value" = 1, "n.value" = 0 }
    }

    // An entry read as a number is its value, not the engine's handle
    // (#3326).
    case "an entry in arithmetic is its number" {
        doenet r#"<matrix name="A"><row>3 -1</row><row>1 2</row></matrix>
                  <number name="n">2$A[1][1]</number><point name="P" x="$A[2][1]+1" y="2$A[1][2]"/>"#;
        expect { "n.value" = 6, "P.x" = 2, "P.y" = -2 }
    }

    // `<point>$A$P</point>`: the pair a column (#3326).
    case "a matrix times a point" {
        doenet r#"<matrix name="A"><row>3 -1</row><row>1 2</row></matrix>
                  <point name="P">(1,2)</point><point name="Q">$A$P</point>
                  <point name="R">$A(1,0) + (1,1)</point>"#;
        // Each coordinate of Q is a sum of two changeable terms, which
        // doesn't run backward (INTERACTION-1.1): no diagnostic, as for a
        // point written from any formula with no way back.
        expect { "Q.x" = 1, "Q.y" = 5, "R.x" = 4, "R.y" = 2 }
    }

    // An entry read in <m> and through `.matrix` (CORE-REQUESTS row 157):
    // the entry, as `$A[2][3]` gives it.
    case "an entry through .matrix, and in an m" {
        doenet r#"<matrix name="A"><row>1 2 3</row><row>4 5 6</row><row>7 8 9</row></matrix>
                  <math name="e">$A.matrix[2][3]</math><m name="m1">a = $A.matrix[2][3]</m><m name="m2">$A[2][3]</m>
                  <text name="t">$e</text><p>$m1.latex $m2.latex</p>"#;
        expect { "e.expr" = "6", "t.value" = "6", "m1.latex" = "a = 6", "m2.latex" = "6" }
    }

    // A column's functionSymbols, and a simplified math in it: f(x) is f
    // applied to x (CORE-REQUESTS row 158).
    case "functions in a column" {
        doenet r#"<matrix name="A"><column><math simplify>(f(x) + f(x))</math><math>g(x)</math></column>
                  <column functionSymbols="h">g(x) h(x)</column></matrix>
                  <matrix name="B"><column functionSymbols="v x">x(t) v(t) a(t)</column><column>x(t) v(t) a(t)</column></matrix>
                  <math name="a">$A.columns[2][2]</math><math name="b">$A.columns[1]</math><math name="c">$B.columns[1]</math><math name="d">$B.columns[2]</math>
                  <text name="t">$a.latex|$b.latex|$c.latex|$d.latex</text>"#;
        expect { "t.value" = r"h\left(x\right)|\left( 2 f\left(x\right), g\left(x\right) \right)|\left( x\left(t\right), v\left(t\right), a t \right)|\left( x t, v t, a t \right)" }
    }

    // References named function symbols in a column or a row, and a
    // list's functionSymbols in an entry mixing text and references
    // (CORE-REQUESTS row 158).
    case "references as function symbols in a line" {
        doenet r#"<math name="f">h</math><math name="g">k</math><math name="a">y</math>
                  <matrix name="A"><column referencesAreFunctionSymbols="$f">$f(x) $g(x)</column><column functionSymbols="q">q($a) $f(x)</column></matrix>
                  <matrix name="B"><row referencesAreFunctionSymbols="$f $g">$f(x) $g(x)</row></matrix>
                  <math name="c">$A.columns[1]</math><math name="d">$A.columns[2]</math><math name="b">$B.rows[1]</math>
                  <text name="t">$c.latex|$d.latex|$b.latex</text>"#;
        expect { "t.value" = r"\left( h\left(x\right), k x \right)|\left( q\left(y\right), h x \right)|\left( h\left(x\right), k\left(x\right) \right)" }
        diagnostics []
    }

    // Each a vector, counted by numItems (#3495).
    case "rows and columns are lists of vectors" {
        doenet r#"<matrix name="A"><row>1 2 3</row><row>4 5 6</row></matrix>
                  <text name="n">$A.rows.numItems $A.columns.numItems</text>
                  <boolean name="r">$A.rows[2] = ⟨4,5,6⟩</boolean><boolean name="c">$A.columns[2] = ⟨2,5⟩</boolean>"#;
        expect { "n.value" = "2 3", "r.value" = 1, "c.value" = 1 }
    }

    // ATTRIBUTES-1.2, #2965: a size follows the value it is given by, no
    // size a matrix has read as not written; an info where a reader can
    // enter one.
    case "a size from a value follows it" {
        doenet r#"<mathInput name="r" prefill="3"/><number name="n">2</number>
                  <matrix name="A" numRows="$r" numColumns="2"><row>a b c</row><row>d e f</row></matrix>
                  <matrix name="B" numColumns="$n"><column>1 2</column></matrix>
                  <matrix name="C" numRows="$n">x</matrix><matrix name="D" numRows="$n"/>"#;
        expect {
            "A.expr" = "[[a, b], [d, e], [0, 0]]", "A.numRows" = 3, "B.expr" = "[[1, 0], [2, 0]]",
            "C.expr" = "[[x], [0]]", "D.expr" = "[[0], [0]]",
        }
        request { "r.value" = 1 }
        expect { "A.expr" = "[[a, b]]", "A.numRows" = 1 }
        request { "r.value" = -1 }
        expect { "A.expr" = "[[a, b], [d, e]]" }
        diagnostics ["cells-setting-default"]
    }

    // Its text and LaTeX, as it shows, and whether it is a number (#2866).
    case "a matrix's text, latex and isNumber read back as a math's" {
        doenet r#"<matrix name="m"><row>1 2</row><row>3 4</row></matrix>
                  <text name="b">$m.text|$m.isNumber|$m.numListItems</text>"#;
        expect { "b.value" = "[[1, 2], [3, 4]]|false|1" }
        // Its other name for `numDimensions`, retired (#3585).
        diagnostics ["cells-renamed-prop"]
    }

    // Its entries' text is read as its reading settings say, a row's and
    // a column's too, and beside a reference.
    case "its reading settings read its rows' and columns' text" {
        doenet r#"<math name="r">z</math>
                  <matrix name="a" splitSymbols="false"><row>xy 2</row></matrix>
                  <matrix name="b" functionSymbols="h"><column>h(x) f(x) h($r)</column></matrix>
                  <matrix name="c" parseScientificNotation><row>2E3 1</row></matrix>
                  <matrix name="d"><row>xy</row></matrix>"#;
        expect { "a.expr" = "[[xy, 2]]", "b.expr" = "[[h(x)], [f x], [h(z)]]",
                 "c.expr" = "[[2000, 1]]", "d.expr" = "[[x y]]" }
    }

    // Its simplify to a level short of full, and its expand, as a
    // `<math>`'s.
    case "a level of simplify folds only what it says, and expand expands its entries" {
        doenet r#"<matrix name="a" simplify="numbers"><row>2+3 x+x</row></matrix>
                  <matrix name="b" simplify><row>2+3 x+x</row></matrix>
                  <matrix name="c" expand><row>x(x+1) 2</row></matrix>
                  <math name="k">x(x+1)</math><matrix name="d" expand><math>$k</math></matrix>
                  <math name="a1" extend="$a[1][1]"/><math name="a2" extend="$a[1][2]"/>
                  <math name="b2" extend="$b[1][2]"/><math name="c1" extend="$c[1][1]"/>"#;
        expect { "a1.expr" = "5", "a2.expr" = "x + x", "b2.expr" = "2 x",
                 "c1.expr" = "x^2 + x", "d.expr" = "[[x^2 + x]]" }
    }

    case "a simplify it does not take is an error at it, and the matrix is made without it" {
        doenet r#"<matrix name="a" simplify="some"><row>x+x 2</row></matrix><math name="e" extend="$a[1][1]"/>"#;
        expect { "e.expr" = "x + x" }
        diagnostics["cells-bad-keyword"]
    }
}
