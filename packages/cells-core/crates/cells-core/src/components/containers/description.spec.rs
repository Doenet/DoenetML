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

    // One written where nothing takes it, in a `<p>`, a `<div>` or
    // directly in the document, isn't drawn, with a warning at that
    // parent (DIAGNOSTICS-2.1, #4128); one in a `<setup>` is silent.
    case "a description in a paragraph or the document is a warning at it" {
        doenet r#"<document><title>T</title><description>A desc</description><p>And <description>B</description> here.</p></document>"#;
        diagnostics["doenet-w0107", "doenet-w0107"]
    }
}
