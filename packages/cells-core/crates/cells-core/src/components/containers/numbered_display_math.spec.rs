//! `<mdn>`: aligned equations, one line per `<mrow>`, each row numbered
//! among the document's equations unless its own `number` says not (ADR
//! 0044, amended).

use crate::spec;

spec! {
    numbered_display_math;

    case "its rows are numbered, an <md>'s are not" {
        doenet r#"<md><mrow name="a">q = \sin(x)</mrow><mrow name="b">\cos(x) = z</mrow></md>
                  <mdn><mrow name="c">q = \sin(x)</mrow><mrow name="d">\cos(x) = z</mrow></mdn>
                  <men name="e">y</men>"#;
        expect {
            "a.numbered" = 0, "a.equationTag" = crate::program::MISSING, "a.equationNumber" = f64::NAN,
            "c.numbered" = 1, "c.equationTag" = "1", "d.equationTag" = "2",
            "e.equationTag" = "3",
        }
    }

    case "rows in a repeat inside it are numbered" {
        doenet r#"<numberInput name="n" value="2"><label>n</label></numberInput>
                  <setup><sequence name="s" length="$n"/></setup>
                  <mdn><repeat for="$s" name="r" valueName="v"><mrow name="eq">x = $v</mrow></repeat></mdn>
                  <men name="z">z</men>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "r[2].eq.equationTag" = "2", "z.equationTag" = "3" }
        request { "n.value" = 3 }
        expect { "r[3].eq.equationTag" = "3", "z.equationTag" = "4" }
    }

    case "its latex tags each numbered row, and its text gives each row's number (#4266)" {
        doenet r#"<men name="e">y</men><mdn name="d"><mrow>a</mrow><mrow number="false">b</mrow></mdn>
                  <p>$e.latex $e.text $d.latex $d.text</p>"#;
        expect {
            "e.latex" = "y",
            "e.text" = "y",
            "d.latex" = "\\tag{2}a\\\\\\notag b",
            "d.text" = "a (2)\\\\\nb",
        }
    }
}
