//! `<slopeField>` and `<vectorField>` (ADR 0092), as the current core reads
//! them (`slopeField.test.ts`): a function by reference or an expression in
//! the field's variables, and the lattice.

use crate::spec;

spec! {
    slope_field;

    case "a lattice by default, and as written" {
        doenet r#"<graph>
                    <slopeField name="a">x</slopeField>
                    <slopeField name="b" dx="0.5" dy="2" xOffset="0.25" markLength="30" maxMarks="900">x</slopeField>
                    <vectorField name="v" normalize>(y, -x)</vectorField>
                  </graph>"#;
        expect {
            "a.dx" = 1, "a.dy" = 1, "a.markLength" = 20, "a.maxMarks" = 2500,
            "a.haveFunction" = 1, "a.numInputs" = 2, "a.numOutputs" = 1,
            "b.dx" = 0.5, "b.dy" = 2, "b.xoffset" = 0.25, "b.markLength" = 30, "b.maxMarks" = 900,
            "v.markLength" = 24, "v.normalize" = 1, "v.numOutputs" = 2, "v.haveFunction" = 1,
        }
    }

    case "a function it names, whose outputs decide whether it has one" {
        doenet r#"<setup>
                    <function name="f" variables="x y">x sin(y)</function>
                    <function name="F" variables="u v">(v, -u)</function>
                  </setup>
                  <graph>
                    <slopeField name="sf">$f</slopeField>
                    <slopeField name="sF">$F</slopeField>
                    <vectorField name="vF">$F</vectorField>
                  </graph>"#;
        diagnostics["doenet-w0122"]
        expect {
            "sf.haveFunction" = 1, "sf.numInputs" = 2,
            "sF.haveFunction" = 0, "vF.haveFunction" = 1,
        }
    }

    case "nothing to draw" {
        doenet r#"<graph><slopeField name="sf"/><vectorField name="vf"/></graph>"#;
        diagnostics["cells-content-needed", "cells-content-needed"]
        expect { "sf.haveFunction" = 0, "vf.haveFunction" = 0 }
    }

    case "a function child of one input, with its domain" {
        doenet r#"<graph><slopeField name="sf"><function domain="(-2,2)">x/2</function></slopeField></graph>"#;
        expect { "sf.haveFunction" = 1, "sf.numInputs" = 1, "sf.domainMin" = -2, "sf.domainMax" = 2 }
    }

    // A spacing of 0 or no number, and a mark length that is no number,
    // are errors at them, read as not written; a reader's spacing is 1
    // while it is 0, no number or cleared (DIAGNOSTICS-2.8, #5234). A
    // change asked of a spacing writes what it reads.
    case "a spacing of 0 or no number, and a mark length that is no number, read as not written" {
        doenet r#"<graph><slopeField name="a" dx="0">x</slopeField><slopeField name="b" dy="0">x</slopeField><slopeField name="c" dx="k">x</slopeField>
                  <vectorField name="v" markLength="q">(x, y)</vectorField><slopeField name="s" markLength="q">x</slopeField></graph>"#;
        diagnostics["cells-bad-attribute-value", "cells-bad-attribute-value", "cells-bad-attribute-value", "cells-bad-attribute-value", "cells-bad-attribute-value"]
        expect { "a.dx" = 1, "b.dy" = 1, "c.dx" = 1, "v.markLength" = 24, "s.markLength" = 20 }
    }

    case "a spacing a reader makes 0, no number or nothing is 1 meanwhile" {
        doenet r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
                  <graph><vectorField name="a" dy="$n">(x, y)</vectorField></graph>
                  <updateValue name="u" target="$a.dy" newValue="3"/>"#;
        diagnostics["cells-setting-default"]
        expect { "a.dy" = 2 }
        request { "n.expr" = "0" }
        expect { "a.dy" = 1 }
        request { "n.expr" = "k" }
        expect { "a.dy" = 1 }
        request { "n.value" = f64::NAN }
        expect { "a.dy" = 1 }
        act("u", "updateValue")
        expect { "a.dy" = 3, "n.value" = 3 }
    }

    // Variables that are no symbols are an error at `variables`, which the
    // parser moves to the field's function, and they are x and y (#5234).
    case "variables that are no symbols are an error at variables" {
        doenet r#"<graph><slopeField name="a" variables="2 3">x - y</slopeField></graph>"#;
        diagnostics["doenet-w0017"]
        expect { "a.variablesExpr" = "(x, y)" }
    }
}
