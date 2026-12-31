//! `<electronConfiguration>`: a math written as an electron
//! configuration, as the current core's `ElectronConfiguration.js`.

use crate::spec;

spec! {
    electron_configuration;

    // It is ordered, as the current core's.
    case "its unordered" {
        doenet r#"<electronConfiguration name="e">1s^2</electronConfiguration><text name="o">$e.unordered</text>"#;
        expect { "o.value" = "false" }
    }

    case "its text and its LaTeX" {
        doenet r#"<electronConfiguration name="e">1s^2 2s^2 2p^3</electronConfiguration>"#;
        expect {
            "e.text" = "1s² 2s² 2p³",
            "e.latex" = "1 s^{2} ~ 2 s^{2} ~ 2 p^{3}",
        }
    }

    case "an atom's follows the atom" {
        doenet r#"<mathInput name="n" prefill="1"><label>n</label></mathInput>
                  <atom name="a" atomicNumber="$n"/>
                  <electronConfiguration name="e" extend="$a.electronConfiguration"/>"#;
        diagnostics["cells-setting-default"]
        expect { "e.text" = "1s¹" }
        request { "n.value" = 3 }
        expect { "e.text" = "1s² 2s¹" }
    }

    // Whether it is a number, and its shape, as a math's (#2866).
    case "a configuration's isNumber and shape read back as a math's" {
        doenet r#"<electronConfiguration name="e">1s^2 2s^2</electronConfiguration>
                  <text name="a">$e.isNumber|$e.numDimensions|$e.numRows</text>"#;
        expect { "a.value" = "false|1|1" }
        diagnostics []
    }

    // Where it is drawn in a graph, as a `<math>` is (#2866): its anchor,
    // whether it can be dragged and where it sits against its anchor.
    case "its anchor, draggable and positionFromAnchor read back" {
        doenet r#"<graph decorative><electronConfiguration name="e" anchor="(1,2)" draggable="false" positionFromAnchor="left">1s^2 2s^2</electronConfiguration></graph>
                  <electronConfiguration name="f">1s^2</electronConfiguration>
                  <text name="t">$e.anchor $e.draggable $e.positionFromAnchor|$f.draggable $f.positionFromAnchor</text>"#;
        expect { "t.value" = "(1, 2) false left|true center" }
        diagnostics []
    }

    case "a math's settings that change no configuration are read back" {
        doenet r#"<electronConfiguration name="e" createVectors createIntervals unordered assumptions="x>0">1s^2 2s^2</electronConfiguration>
                  <text name="t">$e.createVectors $e.unordered $e.assumptions</text>"#;
        expect { "t.value" = "true true x > 0" }
    }
}
