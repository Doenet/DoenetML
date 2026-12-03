//! `<ref to="...">`: a link around its content. `to` is the renderer's,
//! not refused, whether an address or a reference to a component; what
//! it holds is computed and named as anywhere else.

use crate::spec;

spec! {
    reference;

    case "to an address, around content" {
        doenet r#"<p><ref name="r" to="https://doenet.org">Doenet <number name="n">3</number></ref></p>
                  <number name="m">$n + 1</number>"#;
        expect { "n.value" = 3, "m.value" = 4 }
    }

    case "to a component" {
        doenet r#"<section name="sec"><p>there</p></section>
                  <p><ref to="$sec">see <number name="n">2</number></ref></p>"#;
        expect { "n.value" = 2 }
    }
}
