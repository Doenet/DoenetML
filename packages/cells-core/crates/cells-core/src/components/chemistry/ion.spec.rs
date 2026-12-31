//! `<ion>`: an element with a charge, as the current core's `ion.test.ts`.

use crate::spec;

spec! {
    ion;

    case "names and charges, by symbol, atomic number or atom" {
        doenet r#"<atom symbol="H" name="hAtom"/>
                  <ion symbol="H" name="h"/>
                  <ion charge="-1" name="hMinus">$hAtom</ion>
                  <ion charge="10" name="hCrazy" atomicNumber="1"/>
                  <ion symbol="Cl" name="cl"/>
                  <ion symbol="Cl" charge="1" name="clPlus"/>
                  <text name="hName" extend="$h"/>
                  <text name="hMinusName" extend="$hMinus"/>"#;
        expect {
            "h.latex" = r"\text{H}^+", "h.text" = "H^+", "h.charge" = 1, "hName.value" = "Hydrogen",
            "hMinus.latex" = r"\text{H}^-", "hMinus.text" = "H^-", "hMinusName.value" = "Hydride",
            "hMinus.atomicNumber" = 1,
            "hCrazy.latex" = r"\text{H}^{10+}", "hCrazy.text" = "H^(10+)", "hCrazy.name" = "Hydrogen",
            "hCrazy.charge" = 10,
            "cl.latex" = r"\text{Cl}^-", "cl.text" = "Cl^-", "cl.name" = "Chloride", "cl.charge" = -1,
            "clPlus.latex" = r"\text{Cl}^+", "clPlus.name" = "Chlorine",
        }
    }

    case "a transition metal is named by its charge" {
        doenet r#"<atom symbol="Fe" name="feAtom"/>
                  <ion symbol="Fe" name="fe"/>
                  <ion charge="1" name="fe1">$feAtom</ion>
                  <ion charge="2" name="fe2" atomicNumber="26"/>
                  <ion charge="3" name="fe3" symbol="Fe"/>
                  <ion charge="8" name="fe8" symbol="Fe"/>
                  <ion charge="-1" name="feMinus" symbol="Fe"/>
                  <ion charge="2" name="ca" symbol="Ca"/>"#;
        expect {
            "fe.latex" = r"\text{Fe}", "fe.text" = "Fe", "fe.name" = "Iron", "fe.charge" = 0,
            "fe1.latex" = r"\text{Fe}^+", "fe1.name" = "Iron (I)",
            "fe2.latex" = r"\text{Fe}^{2+}", "fe2.text" = "Fe^(2+)", "fe2.name" = "Iron (II)",
            "fe3.name" = "Iron (III)", "fe8.name" = "Iron (VIII)",
            "feMinus.latex" = r"\text{Fe}^-", "feMinus.name" = "Iron",
            "ca.name" = "Calcium",
        }
    }

    case "anions are named for their element" {
        doenet r#"<ion name="c" symbol="C" charge="-4"/>
                  <ion name="n" symbol="N"/>
                  <ion name="o" symbol="O"/>
                  <ion name="s" symbol="S"/>
                  <ion name="br" symbol="Br"/>"#;
        expect {
            "c.name" = "Carbide", "n.name" = "Nitride", "o.name" = "Oxide",
            "s.name" = "Sulfide", "br.name" = "Bromide", "o.latex" = r"\text{O}^{2-}",
        }
    }

    case "its math, and a charge that follows a value" {
        doenet r#"<mathInput name="q" prefill="2"><label>q</label></mathInput>
                  <ion name="mg" symbol="Mg" charge="$q"/>
                  <math name="m">$mg.math</math>
                  <math name="m2" extend="$mg.math"/>
                  <math name="m3">$mg.math + 1</math>
                  <atom name="h" symbol="H"/><math name="m4">$h.math</math>"#;
        diagnostics["cells-setting-default"]
        expect {
            "m.expr" = "Mg^(2+)", "m2.expr" = "Mg^(2+)", "m3.expr" = "Mg^(2+) + 1",
            "m4.expr" = "H", "mg.text" = "Mg^(2+)",
        }
        request { "q.value" = -1 }
        expect { "mg.text" = "Mg^-", "mg.name" = "Magnesium" }
    }

    case "made from an atom, the ion of its element" {
        doenet r#"<atom name="mg" symbol="Mg"/><atom name="s" symbol="S"/>
                  <ion name="i" extend="$mg"/>
                  <ion name="j" extend="$s" charge="-1"/>"#;
        expect { "i.text" = "Mg^(2+)", "i.name" = "Magnesium", "j.text" = "S^-" }
    }

    case "an ion of nothing" {
        doenet r#"<ion name="i"/><ion name="x" symbol="Xx" charge="1"/>"#;
        // Each an error, at the tag and at the symbol (ion.md, #5521).
        // Each tag is boxed, so it has no props to read: what reads
        // one reads a blank (ion.md's cases).
        diagnostics["cells-missing-attribute", "cells-no-element"]
    }
}
