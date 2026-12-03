//! `<hint>`: a container the reader opens. `open` is its own state, 0
//! until the reader opens it; what it holds computes and inverts as
//! anywhere else.

use crate::spec;

spec! {
    hint;

    case "closed until opened" {
        doenet r#"<hint name="h"><p>try the chain rule</p></hint>"#;
        expect { "h.open" = 0 }
        request { "h.open" = 1 }
        expect { "h.open" = 1 }
        request { "h.open" = 0 }
        expect { "h.open" = 0 }
    }

    case "what it holds computes, open or not" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <hint name="h"><title>A start</title><p><number name="d">2$k</number></p></hint>"#;
        expect { "d.value" = 4, "h.open" = 0 }
        request { "k.value" = 5 }
        expect { "d.value" = 10 }
    }
}
