//! `<shortDescription>`: the accessible description of its parent (a
//! graph, an input), not rendered in place. What it holds is built as
//! anywhere else.

use crate::spec;

spec! {
    short_description;

    case "a value in a graph's description follows its source" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <graph name="g" xMin="-4">
                    <shortDescription>A point at x = <number name="d">2$k</number></shortDescription>
                    <point name="P" x="$d" y="0"/>
                  </graph>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input"]
        expect { "d.value" = 4, "P.x" = 4, "g.xmin" = -4 }
        request { "k.value" = 3 }
        expect { "d.value" = 6, "P.x" = 6 }
    }

    case "an input's description" {
        doenet r#"<mathInput name="m" prefill="y"><shortDescription>the answer</shortDescription></mathInput>"#;
        expect { "m.expr" = "y" }
        request { "m.expr" = "z" }
        expect { "m.expr" = "z" }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<graph><shortDescription bold>points</shortDescription></graph><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }

    case "a graph or an image with no short description reads the empty text" {
        doenet r#"<graph name="g"/><image name="i" source="a.png"/><text name="t">[$g.shortDescription][$i.shortDescription]</text>"#;
        expect { "t.value" = "[][]" }
    }

    case "its text by the name text" {
        doenet r#"<graph><shortDescription name="s">a plot</shortDescription></graph><text name="t">$s.text</text>"#;
        expect { "t.value" = "a plot" }
    }
}
