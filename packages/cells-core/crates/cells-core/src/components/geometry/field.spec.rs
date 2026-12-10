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
        expect {
            "sf.haveFunction" = 1, "sf.numInputs" = 2,
            "sF.haveFunction" = 0, "vF.haveFunction" = 1,
        }
    }

    case "nothing to draw" {
        doenet r#"<graph><slopeField name="sf"/><vectorField name="vf"/></graph>"#;
        expect { "sf.haveFunction" = 0, "vf.haveFunction" = 0 }
    }

    case "a function child of one input, with its domain" {
        doenet r#"<graph><slopeField name="sf"><function domain="(-2,2)">x/2</function></slopeField></graph>"#;
        expect { "sf.haveFunction" = 1, "sf.numInputs" = 1, "sf.domainMin" = -2, "sf.domainMax" = 2 }
    }
}
