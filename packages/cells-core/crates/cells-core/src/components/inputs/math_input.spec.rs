//! `<mathInput>`: an expression a student types, starting at its
//! `prefill`; bound by `bindValueTo` or a reference child to what it
//! names, an expression where that holds one and a number where it is a
//! number.

use crate::spec;

spec! {
    math_input;

    case "unbound: what is typed, its value the number it is" {
        doenet r#"<mathInput name="mi" prefill="x+1"><label>m</label></mathInput>
                  <math name="m" simplify>$mi + $mi</math>"#;
        expect { "mi.expr" = "x + 1", "m.expr" = "2 x + 2" }
        request { "mi.expr" = "y" }
        expect { "m.expr" = "2 y", "mi.value" = f64::NAN }
        // A number asked of its value is a constant expression.
        request { "mi.value" = 5 }
        expect { "mi.expr" = "5", "mi.value" = 5, "m.value" = 10 }
        // Emptied: no expression.
        request { "mi.value" = f64::NAN }
        expect { "mi.expr" = "" }
    }

    case "a numeric prefill is its value" {
        doenet r#"<mathInput name="mi" prefill="1/4"><label>m</label></mathInput>"#;
        expect { "mi.value" = 0.25 }
        request { "mi.expr" = "2^3" }
        expect { "mi.value" = 8 }
    }

    case "a prefill reference seeds it without binding it" {
        doenet r#"<number name="d">0.1</number>
                  <mathInput name="a" prefill="$d"><label>a</label></mathInput>
                  <triggerSet name="reset"><label>Reset</label><updateValue target="$a" newValue="$d"/></triggerSet>"#;
        expect { "a.value" = 0.1, "a.expr" = "0.1" }
        request { "a.expr" = "0.3" }
        expect { "a.value" = 0.3, "d.value" = 0.1 }
        act("reset", "trigger")
        expect { "a.value" = 0.1 }
    }

    case "bound to a number it stays numeric" {
        doenet r#"<number name="n">3</number>
                  <mathInput name="mi" bindValueTo="$n"><label>m</label></mathInput>
                  <numberInput name="a" value="2"><label>a</label></numberInput>
                  <mathInput name="ma" bindValueTo="$a"><label>m</label></mathInput>"#;
        expect { "mi.value" = 3, "mi.expr" = "", "ma.value" = 2 }
        request { "mi.value" = 7 }
        expect { "n.value" = 7 }
        request { "ma.value" = 7 }
        expect { "a.value" = 7 }
    }

    case "a reference child binds it as bindValueTo does" {
        doenet r#"<number name="n">3</number>
                  <mathInput name="mi">$n<label>m</label></mathInput>"#;
        expect { "mi.value" = 3 }
        request { "mi.value" = 4 }
        expect { "n.value" = 4 }
    }

    case "bound to a math list's entry, typing writes an expression there" {
        doenet r#"<mathList name="ml">x y+1</mathList>
                  <mathInput name="mi" bindValueTo="$ml[1]"><label>m</label></mathInput>
                  <mathInput name="mj">$ml[2]<label>m</label></mathInput>"#;
        expect { "mi.expr" = "x", "mj.expr" = "y + 1" }
        request { "mi.expr" = "z^2" }
        expect { "mi.expr" = "z^2", "ml.text" = "z^2, y + 1" }
        // A number typed is an expression too.
        request { "mj.expr" = "5" }
        expect { "mj.expr" = "5", "ml.text" = "z^2, 5" }
    }

    case "bound to a symbolic math, it shows and writes its expression" {
        doenet r#"<mathInput name="mi0" prefill="(0,1)"><label>m</label></mathInput>
                  <math name="a">$mi0</math>
                  <mathInput name="mi" bindValueTo="$a"><label>m</label></mathInput>
                  <math name="c">x+1</math>
                  <mathInput name="mc" bindValueTo="$c"><label>m</label></mathInput>"#;
        expect { "mi.expr" = "(0, 1)", "mc.expr" = "x + 1" }
        request { "mi.expr" = "z^2" }
        expect { "a.expr" = "z^2", "mi0.expr" = "z^2" }
    }
}
