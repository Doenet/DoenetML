//! `<matchesPattern>` (`matchespattern.test.ts`): whether a math matches a
//! pattern, and what its placeholders matched.

use crate::spec;

spec! {
    matches_pattern;

    case "a linear pattern of blanks, by each setting" {
        doenet r#"<math name="pattern">()x+()</math>
                  <mathInput name="expr" prefill="x"/>
                  <matchesPattern name="d" pattern="$pattern">$expr</matchesPattern>
                  <matchesPattern name="np" pattern="$pattern" allowPermutations="false">$expr</matchesPattern>
                  <matchesPattern name="ii" pattern="$pattern" allowImplicitIdentities>$expr</matchesPattern>
                  <matchesPattern name="rn" pattern="$pattern" requireNumericMatches>$expr</matchesPattern>
                  <matchesPattern name="rv" pattern="$pattern" requireVariableMatches>$expr</matchesPattern>
                  <matchesPattern name="ex" pattern="$pattern" excludeMatches="x" requireVariableMatches>$expr</matchesPattern>
                  <math name="ii1">$ii.patternMatches[1]</math>"#;
        expect {
            "d.value" = 0, "np.value" = 0, "ii.value" = 1, "rn.value" = 0, "rv.value" = 0, "ex.value" = 0,
            "ii.patternMatches" = "1, 0", "ii.numMatches" = 2, "d.numMatches" = 0, "ii1.value" = 1
        }
        request { "expr.expr" = "y+2x" }
        expect {
            "d.value" = 1, "np.value" = 0, "ii.value" = 1, "rn.value" = 0, "rv.value" = 0, "ex.value" = 0,
            "d.patternMatches" = "2, y"
        }
        request { "expr.expr" = "pi x + sqrt(3)" }
        expect { "rn.value" = 1, "rv.value" = 0, "rn.patternMatches" = "π, sqrt(3)" }
        request { "expr.expr" = "a x + b" }
        expect { "rv.value" = 1, "ex.value" = 1, "rn.value" = 0, "ex.patternMatches" = "a, b" }
        request { "expr.expr" = "a x + x" }
        expect { "rv.value" = 1, "ex.value" = 0 }
    }

    case "named parameters" {
        doenet r#"<mathInput name="expr" prefill="sin(3t)^2+cos(3t)^2"/>
                  <matchesPattern name="m" pattern="sin(a)^2+cos(a)^2" parameters="a">$expr</matchesPattern>
                  <matchesPattern name="two" pattern="sin(xz)+exp(xa)+y" parameters="x y">sin(q z)+exp(q a)+9</matchesPattern>"#;
        expect { "m.value" = 1, "m.patternMatches" = "3 t", "two.patternMatches" = "q, 9" }
        request { "expr.expr" = "sin(x)^2+cos(y)^2" }
        expect { "m.value" = 0, "m.numMatches" = 0 }
    }

    case "no pattern, a math with a blank" {
        doenet r#"<matchesPattern name="none">hello</matchesPattern>
                  <matchesPattern name="b" pattern="()^2">x^2 + ()</matchesPattern>
                  <matchesPattern name="w" pattern="x^2 + ()" matchExpressionWithBlanks>x^2 + ()</matchesPattern>
                  <matchesPattern name="s" pattern="()^()">e^(x+2)</matchesPattern>"#;
        expect { "none.value" = 0, "b.value" = 0, "w.value" = 1, "s.patternMatches" = "e, x + 2" }
    }
}
