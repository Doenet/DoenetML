//! `<ionicCompound>`: the compound two ions make, as the current core's
//! `ionicCompound.test.ts`.

use crate::spec;

spec! {
    ionic_compound;

    case "from atoms, ions of atoms and ions written in it" {
        doenet r#"<atom name="li" symbol="Li"/><atom name="o" symbol="O"/>
                  <atom name="ca" symbol="Ca"/><atom name="p" symbol="P"/>
                  <atom name="mg" symbol="Mg"/><atom name="s" symbol="S"/>
                  <atom name="sr" symbol="Sr"/><atom name="i" symbol="I"/>
                  <ionicCompound name="liO">$li$o</ionicCompound>
                  <ionicCompound name="caP">$ca<ion>$p</ion></ionicCompound>
                  <ionicCompound name="mgS"><ion>$mg</ion><ion>$s</ion></ionicCompound>
                  <ionicCompound name="srI"><ion>$sr</ion>$i</ionicCompound>
                  <ionicCompound name="feCl"><ion symbol="Fe" charge="3"/><ion symbol="Cl"/></ionicCompound>"#;
        expect {
            "liO.latex" = r"\text{Li}_{2} \text{O}", "liO.text" = "Li_2 O", "liO.math" = "Li_2 O",
            "caP.latex" = r"\text{Ca}_{3} \text{P}_{2}", "caP.text" = "Ca_3 P_2",
            "mgS.latex" = r"\text{Mg} \text{S}", "mgS.text" = "Mg S",
            "srI.latex" = r"\text{Sr} \text{I}_{2}", "srI.text" = "Sr I_2",
            "feCl.text" = "Fe Cl_3",
        }
    }

    case "other than two ions, or charges of one sign, make no compound" {
        doenet r#"<atom name="li" symbol="Li"/><atom name="o" symbol="O"/><atom name="ca" symbol="Ca"/>
                  <ionicCompound name="three">$li$o$ca</ionicCompound>
                  <ionicCompound name="same">$li$ca</ionicCompound>"#;
        expect {
            "three.text" = "[Invalid Ionic Compound]",
            "same.text" = "[Invalid Ionic Compound]",
            "same.latex" = r"[\text{Invalid Ionic Compound}]",
        }
        // Two cations are a warning too (ionicCompound.md, #5529).
        diagnostics["doenet-w0053", "cells-no-ionic-compound"]
    }

    case "it follows its ions' charges" {
        doenet r#"<mathInput name="q" prefill="2"><label>q</label></mathInput>
                  <ionicCompound name="c"><ion symbol="Fe" charge="$q"/><ion symbol="O"/></ionicCompound>"#;
        diagnostics["cells-setting-default", "cells-ionic-compound-may-be-none"]
        expect { "c.text" = "Fe O" }
        request { "q.value" = 3 }
        expect { "c.text" = "Fe_2 O_3" }
    }
}
