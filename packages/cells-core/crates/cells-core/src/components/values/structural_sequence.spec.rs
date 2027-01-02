//! A `<sequence>` whose count follows a value (ADR 0041, a structural
//! sequence): its numbers are counted when the document is built, and a
//! change of the count is a rebuild (`sequence.test.ts`).

use crate::spec;

spec! {
    structural_sequence;

    // A math sequence whose length follows a value (CORE-REQUESTS row 96).
    case "a math sequence's length follows a number input" {
        doenet r#"<numberInput name="n" value="3"/>
                  <sequence name="s" type="math" from="x" step="y" length="$n"/>
                  <math name="third">$s[3]</math>"#;
        diagnostics["doenet-i0054"]
        expect { "s.numComponents" = 3, "third.expr" = "x + 2 y" }
        request { "n.value" = 2 }
        expect { "s.numComponents" = 2 }
    }

    case "to follows a number input" {
        doenet r#"<numberInput name="n" value="3"/>
                  <sequence name="s" from="2" to="$n"/>
                  <number name="second">$s[2]</number>"#;
        // An index into a sequence whose length is read from an input can
        // name nothing: a permanent info (#3949).
        diagnostics["cells-parameter-may-empty", "doenet-i0054"]
        expect { "s.numComponents" = 2, "second.value" = 3 }
        request { "n.value" = 5 }
        expect { "s.numComponents" = 4, "second.value" = 3 }
        request { "n.value" = 1 }
        expect { "s.numComponents" = 0 }
    }

    case "length, step and from follow inputs" {
        doenet r#"<numberInput name="f" value="1"/><numberInput name="st" value="2"/>
                  <numberInput name="l" value="3"/>
                  <sequence name="s" from="$f" step="$st" length="$l"/>
                  <number name="third">$s[3]</number>"#;
        // An index into a sequence whose length is read from an input can
        // name nothing: a permanent info (#3949).
        diagnostics["cells-parameter-may-empty", "cells-parameter-may-empty", "cells-parameter-may-empty", "doenet-i0054"]
        expect { "s.numComponents" = 3, "third.value" = 5 }
        request { "st.value" = 3 }
        expect { "third.value" = 7 }
        request { "f.value" = 0 }
        expect { "third.value" = 6 }
    }

    case "a length of one from from to to is from" {
        doenet r#"<numberInput name="l" value="2"/>
                  <sequence name="s" from="1" to="2" length="$l"/>
                  <number name="first">$s[1]</number>"#;
        // An index into a sequence whose length is read from an input can
        // name nothing: a permanent info (#3949).
        diagnostics["cells-parameter-may-empty", "doenet-i0054"]
        expect { "s.numComponents" = 2, "first.value" = 1 }
        // Its step is `(to - from) / 0`, which no second value reads
        // (#3868).
        request { "l.value" = 1 }
        expect { "s.numComponents" = 1, "first.value" = 1 }
        request { "l.value" = 0 }
        expect { "s.numComponents" = 0 }
    }

    case "excludes that are references" {
        doenet r#"<numberInput name="x" value="2"/>
                  <sequence name="s" from="1" to="5" exclude="$x 4"/>
                  <number name="first">$s[1]</number><number name="second">$s[2]</number>"#;
        // An index into a sequence whose length is read from an input can
        // name nothing: a permanent info (#3949). So has an `exclude` a
        // reader decides (#5973).
        diagnostics["cells-setting-default", "doenet-i0054", "doenet-i0054"]
        expect { "s.numComponents" = 3, "first.value" = 1, "second.value" = 3 }
        request { "x.value" = 1 }
        expect { "s.numComponents" = 3, "first.value" = 2, "second.value" = 3 }
    }

    case "math in a parameter" {
        doenet r#"<sequence name="s" from="1" to="2+3"/>"#;
        expect { "s.numComponents" = 5 }
    }

    // #3802.
    case "with all four given, length is ignored, with a warning" {
        doenet r#"<numberInput name="n" value="5"/>
                  <sequence name="s" from="1" to="$n" step="2" length="4"/>"#;
        diagnostics["cells-attribute-ignored", "cells-parameter-may-empty"]
        expect { "s.numComponents" = 3, "s[3].value" = 5 }
    }

    case "letters whose excludes follow a text (ADR 0074)" {
        doenet r#"<textInput name="e" prefill="b"><label>e</label></textInput>
                  <sequence name="s" type="letters" from="a" to="e" exclude="$e c"/>"#;
        diagnostics["cells-setting-default"]
        expect { "s.numComponents" = 3 }
    }

    case "letters whose excludes follow a text, as it changes (ADR 0074)" {
        doenet r#"<sequence name="p" type="letters" length="10" exclude="$e  b f"/>
                  <textInput name="e"><label>e</label></textInput>
                  <sequence name="u" type="letters" from="C" to="F" exclude="$e"/>"#;
        diagnostics["cells-setting-default", "cells-setting-default"]
        expect {
            "p.numComponents" = 8, "p[2].value" = "c", "p[5].value" = "g", "p[8].value" = "j",
            "u.numComponents" = 4,
        }
        request { "e.value" = "i" }
        expect { "p.numComponents" = 7, "p[7].value" = "j" }
        request { "e.value" = "d" }
        expect {
            "p.numComponents" = 7, "p[3].value" = "e", "p[7].value" = "j",
            "u.numComponents" = 3, "u[2].value" = "E",
        }
    }

    // ADR 0104 (amending ADR 0074 decision 5): letters to `zz` are
    // interned when compiled, the count follows the value, and an entry
    // past `zz` is missing.
    case "letters whose parameters follow a value" {
        doenet r#"<numberInput name="n" value="3"><label>n</label></numberInput>
                  <textInput name="f" prefill="X"><label>f</label></textInput>
                  <sequence name="p" type="letters" from="b" length="$n"/>
                  <sequence name="q" type="letters" from="$f" length="$n"/>
                  <sequence name="r" type="letters" from="zy" length="$n"/>"#;
        diagnostics["cells-parameter-may-empty", "cells-parameter-may-empty", "cells-parameter-may-empty", "cells-parameter-may-empty"]
        expect {
            "p.numComponents" = 3, "p[3].value" = "d", "q[1].value" = "X", "q[3].value" = "Z",
            "r[2].value" = "zz", "r[3].value" = "＿",
        }
        request { "n.value" = 5 }
        expect { "p.numComponents" = 5, "p[5].value" = "f" }
        request { "f.value" = "g" }
        expect { "q[1].value" = "g", "q[5].value" = "k" }
    }

    case "math whose count follows a value through a `to` is refused (ADR 0074)" {
        doenet r#"<mathInput name="e"><label>e</label></mathInput>
                  <sequence name="s" type="math" from="x" to="$e"/>"#;
        diagnostics["cells-unsupported"]
    }
}
