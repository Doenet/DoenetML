//! `<legend>` of a graph: one `<label>` per curve, in the order the
//! graph's curves appear. Its one prop is its label (`tests/legend.rs`); a case checks that it loads
//! with no diagnostic and that what its labels hold computes as anywhere
//! else; the renderer draws it from the labels.

use crate::spec;

spec! {
    legend;

    case "a label per curve, loading with nothing to say" {
        doenet r#"<graph>
                    <curve name="c"><function>x^2</function></curve>
                    <line name="l" through="(0,0) (1,1)" styleNumber="2"/>
                    <legend><label>parabola</label><label>line</label></legend>
                  </graph>"#;
    }

    case "a label's value computes" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <graph>
                    <line name="l" through="(0,0) (1,$k)"/>
                    <legend><label>slope <number name="s">$k</number></label></legend>
                  </graph>"#;
        // A position read from what a reader enters (DIAGNOSTICS-2.9).
        diagnostics ["cells-position-from-input"]
        expect { "s.value" = 2 }
        request { "k.value" = 3 }
        expect { "s.value" = 3 }
    }
}
