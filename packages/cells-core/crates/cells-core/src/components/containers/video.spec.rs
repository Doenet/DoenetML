//! `<video>`: its size and width (`video.test.ts`).

use crate::spec;

spec! {
    video;

    case "full by default, else its preset or the nearest to its width" {
        doenet r#"<video name="v"><shortDescription>v</shortDescription></video>
                  <video name="small" size="small"><shortDescription>v</shortDescription></video>
                  <video name="w200" width="200"><shortDescription>v</shortDescription></video>"#;
        expect { "v.width" = 850, "small.width" = 255, "w200.width" = 255 }
    }

    // ADR 0078: the text of its size, settled from its literal attributes.
    case "its size is full by default, else the nearest to its width" {
        doenet r#"<video name="v"><shortDescription>v</shortDescription></video>
                  <video name="w100" width="100px"><shortDescription>v</shortDescription></video>"#;
        expect { "v.size" = "full", "w100.size" = "tiny" }
    }

    case "a width that is no size is its default, with a warning" {
        doenet r#"<video name="v" width="wide"><shortDescription>v</shortDescription></video>"#;
        expect { "v.size" = "full", "v.width" = 850 }
        diagnostics["cells-invalid-attribute-value"]
    }
}
