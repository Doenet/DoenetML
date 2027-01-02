//! `<_parts>`: what an option or a case holds as written, beside the one
//! value the normalizer writes of it.

use crate::spec;

spec! {
    parts;

    case "the value reads the whole, and a collect gathers what is written" {
        doenet r#"<number name="n">4</number>
                  <section name="s"><conditionalContent name="c"><case condition="$n = 4">3+<number>$n</number></case><else>0</else></conditionalContent></section>
                  <number name="k">$c</number>
                  <sum name="t"><collect componentType="number" from="$s"/></sum>"#;
        expect { "k.value" = 7, "t.value" = 4 }
    }
}
