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
}
