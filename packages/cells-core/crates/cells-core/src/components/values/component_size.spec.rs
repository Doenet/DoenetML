//! `<componentSize>`: a size as text, a module's attribute a graph's width
//! reads (CORE-REQUESTS row 212, `ComponentSize.js`).

use crate::spec;

spec! {
    component_size;

    // Its number the size, NaN for no size; shown as nothing.
    case "its value is the size its text writes" {
        doenet r#"<p name="p">A: <componentSize name="a">300px</componentSize> <componentSize name="b">20%</componentSize> <componentSize name="c">banana</componentSize></p>
                  <number name="na">$a</number><number name="nb">$b</number><number name="nc">$c</number>
                  <number name="n">$a.number</number>"#;
        expect {
            "na.value" = 300, "nb.value" = 20, "nc.value" = f64::NAN, "a.isAbsolute" = 1, "b.isAbsolute" = 0,
            "n.value" = 300,
        }
    }

    // A module's attribute of the type, and a copy of the module writing
    // it, size the module's graph as a width written there would.
    case "a module's componentSize attribute sizes its graph, and a copy's replaces it" {
        doenet r#"<module name="m"><moduleAttributes><componentSize name="width">300px</componentSize></moduleAttributes><graph name="g" width="$width"/></module>
                  <module copy="$m" name="m2" width="600px"/>
                  <module copy="$m" name="m3" width="banana"/><module copy="$m" name="m4" width="20%"/>
                  <text name="s">$m.g.size</text><text name="n">$m.g.width</text>
                  <text name="s2">$m2.g.size</text><text name="n2">$m2.g.width</text>
                  <text name="s3">$m3.g.size</text><text name="s4">$m4.g.size</text>"#;
        expect {
            "s.value" = "small", "n.value" = "255px", "s2.value" = "large", "n2.value" = "595px",
            "s3.value" = "medium", "s4.value" = "small",
        }
    }

    case "a width from a text follows it, a percent of the full width" {
        doenet r#"<textInput name="w" prefill="100%"/><graph name="g" width="$w"/>
                  <text name="s">$g.size</text>"#;
        // A setting a reader can make unusable is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "s.value" = "full" }
        request { "w.value" = "20%" }
        expect { "s.value" = "small" }
        request { "w.value" = "" }
        expect { "s.value" = "medium" }
    }
}
