//! `<option>` outside a `<select>`: content held for an `<option copy>`,
//! never rendered (COPIES-1.1, #3900).

use crate::spec;

spec! {
    loose_option;

    case "a select of options copied from a setup picks one of them" {
        doenet r#"<setup><option name="o1"><number>3</number></option><option name="o2"><number>3</number></option></setup>
                  <select name="s"><option copy="$o1"/><option copy="$o2"/></select>
                  <number name="n">$s</number>"#;
        expect { "n.value" = 3 }
    }

    case "a copied option keeps its selectWeight" {
        doenet r#"<setup><option name="o1" selectWeight="0"><number>1</number></option></setup>
                  <select name="s"><option copy="$o1"/><option><number>2</number></option></select>
                  <number name="n">$s</number>"#;
        // Its variants may repeat (CHOICES-2.10).
        diagnostics["doenet-i0025"]
        expect { "n.value" = 2 }
    }

    case "an option copy that names no option is refused" {
        doenet r#"<number name="x">1</number><select name="s"><option copy="$x"/></select>"#;
        diagnostics["cells-unsupported"]
    }
}
