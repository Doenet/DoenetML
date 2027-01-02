//! `<atom>`: an element and what the periodic table says of it, as the
//! current core's `atom.test.ts`.

use crate::spec;

spec! {
    atom;

    case "by symbol, in any case, and by atomic number" {
        doenet r#"<atom name="h" symbol="H"/>
                  <atom name="mg" symbol="mg"/>
                  <atom name="te" atomicNumber="52"/>
                  <atom name="both" symbol="He" atomicNumber="52"/>"#;
        // With both, the atomic number is ignored, a warning at it
        // (atom.md, #5521).
        diagnostics["cells-attribute-ignored"]
        expect {
            "h.atomicNumber" = 1, "h.symbol" = "H", "h.name" = "Hydrogen",
            "h.group" = 1, "h.atomicMass" = 1.00794, "h.phaseAtSTP" = "Gas",
            "h.chargeOfCommonIon" = 1, "h.metalCategory" = "Non Metal",
            "h.groupName" = "＿", "h.period" = 1, "h.ionizationEnergy" = 13.5984,
            "h.meltingPoint" = -259.14, "h.boilingPoint" = -252.87,
            "h.atomicRadius" = 53, "h.density" = 0.0899, "h.electronegativity" = 2.2,
            "h.latex" = r"\text{H}", "h.text" = "H", "h.math" = "H",
            "mg.atomicNumber" = 12, "mg.symbol" = "Mg", "mg.groupName" = "Alkaline Earth Metal",
            "te.symbol" = "Te", "te.name" = "Tellurium", "te.metalCategory" = "Metalloid",
            "both.symbol" = "He",
        }
    }

    case "what the table lacks is a blank" {
        doenet r#"<atom name="he" symbol="He"/>"#;
        expect {
            "he.chargeOfCommonIon" = crate::program::MISSING,
            "he.meltingPoint" = crate::program::MISSING,
            "he.electronegativity" = crate::program::MISSING, "he.boilingPoint" = -268.93,
        }
    }

    case "an electron configuration and an orbital diagram" {
        doenet r#"<atom name="mg" symbol="Mg"/>
                  <electronConfiguration name="ec" extend="$mg.electronConfiguration"/>
                  <orbitalDiagram name="od" extend="$mg.orbitalDiagram"/>"#;
        expect {
            "ec.latex" = "1 s^{2} ~ 2 s^{2} ~ 2 p^{6} ~ 3 s^{2}",
            "ec.text" = "1s² 2s² 2p⁶ 3s²",
            "od.value" = r#"[{"orbitalText":"1s","boxes":["UD"]},{"orbitalText":"2s","boxes":["UD"]},{"orbitalText":"2p","boxes":["UD","UD","UD"]},{"orbitalText":"3s","boxes":["UD"]}]"#,
        }
    }

    case "named by a value, it follows it" {
        doenet r#"<mathInput name="n" prefill="1"><label>n</label></mathInput>
                  <atom name="a" atomicNumber="$n"/>
                  <textInput name="s" prefill="o"><label>s</label></textInput>
                  <atom name="b" symbol="$s"/>"#;
        diagnostics["cells-setting-default", "cells-setting-default"]
        expect { "a.name" = "Hydrogen", "b.name" = "Oxygen" }
        request { "n.value" = 52, "s.value" = "Fe" }
        expect { "a.name" = "Tellurium", "a.group" = 16, "b.name" = "Iron", "b.atomicNumber" = 26 }
    }

    case "nothing named, or a symbol of no element" {
        doenet r#"<atom name="a"/>
                  <atom name="b" symbol="Xx"/>"#;
        // Each an error, at the tag and at the symbol (atom.md, #5521).
        // Each tag is boxed, so it has no props to read: what reads
        // one reads a blank (atom.md's cases).
        diagnostics["cells-missing-attribute", "cells-no-element"]
    }

    case "made into a text it is its name; its props as values" {
        doenet r#"<atom name="cl" symbol="Cl"/>
                  <text name="t" extend="$cl"/>
                  <number name="m" extend="$cl.atomicMass"/>
                  <text name="s">$cl.symbol</text>"#;
        expect { "t.value" = "Chlorine", "m.value" = 35.453, "s.value" = "Cl" }
    }
}
