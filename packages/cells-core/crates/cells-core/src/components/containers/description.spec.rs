//! `<description>`: the long description of a graph, a figure or an
//! input, a block whose content computes as anywhere else.

use crate::spec;

spec! {
    description;

    case "a graph's description holds values that follow their sources" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <graph>
                    <shortDescription>A graph</shortDescription>
                    <description><p>Twice k is <number name="d">2$k</number>.</p></description>
                  </graph>"#;
        expect { "d.value" = 4 }
        request { "k.value" = 3 }
        expect { "d.value" = 6 }
    }

    case "an input's description, beside its label" {
        doenet r#"<mathInput name="m" prefill="x"><label>m</label><description>Type <m>x</m>.</description></mathInput>
                  <figure><description><p><number name="n">1</number></p></description><image source="a.png"/></figure>"#;
        expect { "n.value" = 1 }
    }
}
