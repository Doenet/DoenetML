//! `<eigenDecomposition>` (`eigenDecomposition.test.ts`): the eigenvalues
//! and eigenvectors of a numeric square matrix.

use crate::spec;

spec! {
    eigen_decomposition;

    case "real and complex eigenvalues, in order of magnitude" {
        doenet r#"<matrix name="A"><row>1 2</row><row>2 1</row></matrix>
                  <matrix name="B"><row>1 2</row><row>-2 1</row></matrix>
                  <eigenDecomposition name="Ad">$A</eigenDecomposition>
                  <eigenDecomposition name="Bd">$B</eigenDecomposition>
                  <round name="a1" numDecimals="12">$Ad.eigenvalues[1]</round>
                  <round name="a2" numDecimals="12">$Ad.eigenvalues[2]</round>
                  <math name="b2">$Bd.eigenvalues[2]</math>"#;
        expect {
            "a1.value" = -1,
            "a2.value" = 3,
            "Ad.numEigenvectors" = 2,
            "Bd.eigenvalues" = "1 + 2 i, 1 - 2 i",
            "b2.expr" = "1 - 2 i",
            "Bd.numEigenvectors" = 2
        }
    }

    case "a defective matrix has fewer eigenvectors" {
        doenet r#"<matrix name="A"><row>2 1</row><row>0 2</row></matrix>
                  <eigenDecomposition name="d">$A</eigenDecomposition>"#;
        expect { "d.eigenvalues" = "2, 2", "d.eigenvectors" = "(1, 0)", "d.numEigenvectors" = 1 }
    }

    case "no square matrix of numbers has none" {
        doenet r#"<matrix name="A"><row>1 2 3</row><row>4 5 6</row></matrix>
                  <matrix name="S"><row>a 0</row><row>0 1</row></matrix>
                  <eigenDecomposition name="d">$A</eigenDecomposition>
                  <eigenDecomposition name="s">$S</eigenDecomposition>
                  <eigenDecomposition name="x">x</eigenDecomposition>"#;
        expect { "d.numEigenvectors" = 0, "s.numEigenvectors" = 0, "x.numEigenvectors" = 0, "x.eigenvalues" = "" }
    }

    case "a matrix that follows a value" {
        doenet r#"<numberInput name="n" value="0"/>
                  <matrix name="M"><row>$n 0</row><row>0 -1</row></matrix>
                  <eigenDecomposition name="d">$M</eigenDecomposition>"#;
        expect { "d.eigenvalues" = "0, -1", "d.numEigenvectors" = 2 }
        request { "n.value" = 3 }
        expect { "d.eigenvalues" = "-1, 3", "d.eigenvectors" = "(0, 1), (1, 0)" }
    }

    // An eigenvector's coordinates by name, as the current core's
    // `indexAliases` give them, and an eigenvector as a vector's head
    // (CORE-REQUESTS row 161).
    case "an eigenvector's coordinates by name" {
        doenet r#"<matrix name="A"><row>3 1</row><row>0 2</row></matrix>
                  <eigenDecomposition name="eig">$A</eigenDecomposition>
                  <math name="x1">$eig.eigenvectors[1][1]</math>
                  <math name="vx">$eig.eigenvectors[1].x</math>
                  <math name="vy">$eig.eigenvectors[2].y</math>
                  <graph><vector name="V" tail="(0,0)" head="$eig.eigenvectors[2]"/></graph>"#;
        expect {
            "x1.expr" = "0.7071067811865475",
            "vx.expr" = "0.7071067811865475",
            "vy.expr" = "0",
            "V.x" = 1
        }
        diagnostics []
    }

    case "no other name of an eigenvector's coordinate" {
        doenet r#"<matrix name="A"><row>3 1</row><row>0 2</row></matrix>
                  <eigenDecomposition name="eig">$A</eigenDecomposition>
                  <p>$eig.eigenvectors[1].w</p><p>$eig.eigenvalues[1].x</p>"#;
        diagnostics ["cells-path-too-deep", "cells-path-too-deep"]
    }

    // The reference page's examples (reference/eigenDecomposition.mdx).
    case "the reference page's eigenvector coordinates" {
        doenet r#"<math name="A" format="latex">\begin{pmatrix} 2 &amp; 0\\ 0 &amp; 5 \end{pmatrix}</math>
                  <eigenDecomposition name="eig">$A</eigenDecomposition>
                  <p><math name="v">$eig.eigenvectors[1]</math> <math name="x">$eig.eigenvectors[1].x</math></p>"#;
        expect { "v.expr" = "(1, 0)", "x.expr" = "1" }
        diagnostics []
    }

    // Its numbers show by its own settings or the default, 3 digits, never
    // a sole child's: a matrix input's 10 don't reach it, as the current
    // core's `EigenDecomposition.js` (no `childGroupsIfSingleMatch`).
    case "it shows 3 digits by default, whatever its child shows" {
        doenet r#"<matrixInput name="A" numRows="2" numColumns="2" prefill="\begin{matrix}2 & 1\\ 1 & 2\end{matrix}" format="latex"/>
                  <eigenDecomposition name="e">$A</eigenDecomposition>
                  <eigenDecomposition name="f" displayDigits="5">$A</eigenDecomposition>
                  <text name="t">$e.eigenvectors[1]</text>
                  <text name="u">$f.eigenvectors[1]</text>"#;
        expect { "t.value" = "(0.707, -0.707)", "u.value" = "(0.70711, -0.70711)" }
    }
}
