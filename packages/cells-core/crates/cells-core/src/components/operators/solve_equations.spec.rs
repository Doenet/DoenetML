//! `<solveEquations>` (`solveequations.test.ts`): the numerical solutions
//! of one equation in one variable.

use crate::spec;

spec! {
    solve_equations;

    case "the solutions in a variable that follows a value, and their number" {
        doenet r#"<mathInput name="var" prefill="x"/>
                  <mathInput name="equation" prefill="x^2-1=0"/>
                  <solveEquations name="s" variables="$var">$equation</solveEquations>
                  <number extend="$s.numSolutions" name="num"/>
                  <math name="first">$s.solutions[1]</math>
                  <round name="r" numDecimals="4">$s.solutions[1]</round>"#;
        diagnostics ["doenet-w0057"]
        expect { "s.solutions" = "-1, 1", "num.value" = 2, "first.value" = -1 }
        request { "equation.expr" = "exp(-a) a^2 = e^(-a) a" }
        expect { "num.value" = 0 }
        request { "var.expr" = "a" }
        expect { "s.solutions" = "0, 1", "num.value" = 2 }
        request { "equation.expr" = "b^2 + 0.1 b = 0", "var.expr" = "b" }
        expect { "num.value" = 2, "r.value" = -0.1 }
    }

    case "a subscripted variable" {
        doenet r#"<solveEquations name="s" variables="x_1">x_1 - 0.1 exp(x_1) = 0</solveEquations>"#;
        expect { "s.numSolutions" = 2 }
    }

    case "the range it searches" {
        doenet r#"<solveEquations name="all">sin(10 b) = b^3</solveEquations>
                  <solveEquations name="s" variables="b">sin(10 b) = b^3</solveEquations>
                  <solveEquations name="r" variables="b" minVar="0" maxVar="0.5">sin(10 b) = b^3</solveEquations>"#;
        expect { "all.numSolutions" = 0, "s.numSolutions" = 7, "r.numSolutions" = 2 }
    }

    case "no equation has no solutions" {
        doenet r#"<solveEquations name="s">x^2</solveEquations>
                  <solveEquations name="e"></solveEquations>"#;
        diagnostics["cells-content-needed"]
        expect { "s.numSolutions" = 0, "e.numSolutions" = 0 }
    }

    // A solver is indexed through its solutions: an index on it names
    // nothing, a warning (NAMES-1.3, `doenet-w0182`).
    case "an index on a solver" {
        doenet r#"<solveEquations name="s">x^2=1</solveEquations>
                  <text name="t">$s[1]</text><math name="u">$s.solutions[2]</math>"#;
        expect { "t.value" = "＿", "u.value" = 1 }
        diagnostics ["doenet-w0182"]
    }

    case "its variable as a list" {
        doenet r#"<solveEquations name="s" variables="y">y^2=4</solveEquations><solveEquations name="d">x=1</solveEquations>
                  <text name="t">[$s.variables] [$d.variables]</text>"#;
        expect { "t.value" = "[y] [x]" }
    }
}
