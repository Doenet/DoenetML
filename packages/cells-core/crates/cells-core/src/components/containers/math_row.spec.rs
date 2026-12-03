//! `<mrow>`: one line of an `<md>`, LaTeX as an `<m>` is. It has no props:
//! a case checks that a value it holds computes as anywhere else, and what
//! it refuses.

use crate::spec;

spec! {
    math_row;

    case "a value in a row follows its source" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <md><mrow>k = <number name="n">$k</number></mrow><mrow>2k = <number name="d">2$k</number></mrow></md>"#;
        expect { "n.value" = 2, "d.value" = 4 }
        request { "k.value" = 3 }
        expect { "n.value" = 3, "d.value" = 6 }
    }

    case "an attribute nothing reads is refused" {
        doenet r#"<md><mrow number>x</mrow></md><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
