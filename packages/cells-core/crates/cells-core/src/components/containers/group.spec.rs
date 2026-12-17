//! `<group>`: its children, rendered where it is, named through it
//! (`$g.k`); with `rendered`, a conditional content of one case.

use crate::spec;

spec! {
    group;

    case "its children are named through it" {
        doenet r#"<group name="g"><number name="k">7</number><point name="P" x="1" y="2"/></group>
                  <number name="m">$g.k + 1</number>"#;
        expect { "g.k.value" = 7, "m.value" = 8, "g.P.x" = 1 }
    }

    case "rendered is a condition: the children while it holds" {
        doenet r#"<booleanInput name="b"/>
                  <group name="g" rendered="$b"><number name="k">7</number></group>"#;
        expect { "g.choice" = 0 }
        request { "b.value" = 1 }
        expect { "g.choice" = 1, "g.k.value" = 7 }
        request { "b.value" = 0 }
        expect { "g.choice" = 0 }
    }

    // `displayWithCommas` was `asList`, still read with a deprecation
    // warning, and ignored beside the new name (LISTS-1.1, #2957).
    case "asList is displayWithCommas, deprecated" {
        doenet r#"<p><group asList><text>a</text><text>b</text></group></p>"#;
        diagnostics["doenet-w0108"]
    }

    case "asList beside displayWithCommas is ignored" {
        doenet r#"<p><group displayWithCommas asList="false"><text>a</text><text>b</text></group></p>"#;
        diagnostics["doenet-w0109"]
    }
}
