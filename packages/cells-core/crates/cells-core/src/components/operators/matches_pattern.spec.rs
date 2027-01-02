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
        diagnostics["doenet-i0054"]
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

    case "parameters written empty: no placeholders, its blanks matched as written (#5246)" {
        doenet r#"<matchesPattern name="e" pattern="3x+()" parameters="">3x+5</matchesPattern>
                  <matchesPattern name="n" pattern="3x+()">3x+5</matchesPattern>
                  <matchesPattern name="s" pattern="3x+5" parameters="">3x+5</matchesPattern>"#;
        expect { "e.value" = 0, "n.value" = 1, "s.value" = 1, "s.numMatches" = 0 }
    }

    case "no pattern, a math with a blank" {
        doenet r#"<matchesPattern name="none">hello</matchesPattern>
                  <matchesPattern name="b" pattern="()^2">x^2 + ()</matchesPattern>
                  <matchesPattern name="w" pattern="x^2 + ()" matchExpressionWithBlanks>x^2 + ()</matchesPattern>
                  <matchesPattern name="s" pattern="()^()">e^(x+2)</matchesPattern>"#;
        expect { "none.value" = 0, "b.value" = 0, "w.value" = 1, "s.patternMatches" = "e, x + 2" }
    }

    case "the most excluded matches, and one more" {
        doenet r#"<matchesPattern name="m" pattern="x+()" excludeMatches="1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64">x+65</matchesPattern>
                  <matchesPattern name="n" pattern="x+()" excludeMatches="1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64 65">x+65</matchesPattern>"#;
        expect { "m.value" = 1 }
        diagnostics["cells-unsupported"]
    }

    // An equation, whichever side is written first, unless the order counts
    // (#5113).
    case "an equation matches either way round" {
        doenet r#"<mathInput name="e" prefill="x^2+3x+1=y"/>
                  <matchesPattern name="m" pattern="y = () + () + ()">$e</matchesPattern>
                  <matchesPattern name="o" pattern="y = () + () + ()" allowPermutations="false">$e</matchesPattern>"#;
        expect { "m.value" = 1, "m.patternMatches" = "x^2, 3 x, 1", "o.value" = 0 }
        request { "e.expr" = "y=x^2+3x+1" }
        expect { "m.value" = 1, "o.value" = 1 }
        request { "e.expr" = "x^2+3x+1<y" }
        expect { "m.value" = 0 }
    }

    // The matches it excludes, as written, one list: empty when none is.
    // The compare attributes it takes as a `<boolean>` compare nothing.
    case "its excludeMatches reads back, and the compare attributes change nothing" {
        doenet r#"<matchesPattern name="m" pattern="()^2" excludeMatches="x y">z^2</matchesPattern>
                  <matchesPattern name="n" pattern="()^2" symbolicEquality allowedErrorInNumbers="0.1" matchBlanks>z^2</matchesPattern>
                  <text name="p">[$m.excludeMatches] [$n.excludeMatches] $m.excludeMatches[2] $n</text>"#;
        expect { "p.value" = "[x, y] [] y true" }
    }
}
