//! `<setup>`: content computed and named, never rendered.

use crate::spec;

spec! {
    setup;

    case "what it holds is computed and named" {
        doenet r#"<setup><number name="n">5</number><math name="m">x + $n</math></setup>
                  <number name="k">$n + 1</number>"#;
        expect { "n.value" = 5, "m.expr" = "x + 5", "k.value" = 6 }
    }

    case "what it holds follows an input outside it" {
        doenet r#"<setup><number name="sq">$a^2</number></setup>
                  <numberInput name="a" value="2"/>
                  <number name="out">$sq</number>"#;
        expect { "out.value" = 4 }
        request { "a.value" = 3 }
        expect { "out.value" = 9 }
    }

    case "a sequence in it gives a repeat its list" {
        doenet r#"<setup><sequence name="s" from="1" to="3"/></setup>
                  <repeat name="r" for="$s" valueName="v"><number name="k">2$v</number></repeat>"#;
        expect { "r.count" = 3, "r[3].k.value" = 6 }
    }
}
