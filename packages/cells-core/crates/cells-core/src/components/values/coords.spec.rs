//! `<coords>`: a math whose tuples are vectors.

use crate::spec;

spec! {
    coords;

    case "a point's coordinates, following it" {
        doenet r#"<graph><point name="P">(-1, 2)</point></graph>
                  <coords name="c" extend="$P.coords"/>
                  <boolean name="b">$c = (-1, 2)</boolean>"#;
        expect { "b.value" = 1 }
    }

    case "written as a tuple" {
        doenet r#"<coords name="c">(-4, 2)</coords>
                  <boolean name="b">$c = (-4, 2)</boolean>"#;
        expect { "b.value" = 1 }
    }
}
