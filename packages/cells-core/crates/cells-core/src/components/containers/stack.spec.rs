//! `<stack>`: its children one above the other. It has no props: a case
//! checks that what it holds computes and inverts as anywhere else, and
//! what it refuses.

use crate::spec;

spec! {
    stack;

    case "a value in a stack follows its source" {
        doenet r#"<stack>
                    <p><numberInput name="k" value="2"><label>k</label></numberInput></p>
                    <p><number name="d">$k+1</number></p>
                  </stack>"#;
        expect { "d.value" = 3 }
        request { "k.value" = 7 }
        expect { "d.value" = 8 }
    }

    case "a stack in a side-by-side" {
        doenet r#"<sideBySide widths="50% 50%">
                    <stack><p><number name="a">1</number></p><p><number name="b">2</number></p></stack>
                    <p><number name="c">$a+$b</number></p>
                  </sideBySide>"#;
        expect { "c.value" = 3 }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<stack gap="2"><p>a</p></stack><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
