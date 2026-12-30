//! `<orbitalDiagram>`: rows of boxes of electrons, as the current core's
//! `orbitalDiagram.test.ts`.

use crate::spec;

spec! {
    orbital_diagram;

    case "rows written as text, labeled" {
        doenet r#"<orbitalDiagram labels="a b" name="od">(u,d, e, d) (e)</orbitalDiagram>
                  <orbitalDiagram name="products">(ud, u d, uu*u, x) u</orbitalDiagram>"#;
        expect {
            "od.value" = r#"[{"orbitalText":"a","boxes":["U","D","","D"]},{"orbitalText":"b","boxes":[""]}]"#,
            "products.value" = r#"[{"orbitalText":"","boxes":["UD","UD","",""]},{"orbitalText":"","boxes":["U"]}]"#,
        }
        // `uu*u` and `x` are no box: each drawn empty, one warning at the
        // diagram (orbitalDiagram.not-a-box, #5531).
        diagnostics["cells-orbital-not-a-box"]
    }

    case "nothing written is one empty row; a reference is that diagram" {
        doenet r#"<orbitalDiagram name="e"/>
                  <orbitalDiagram name="od">(u)</orbitalDiagram>
                  <orbitalDiagram name="copy">$od</orbitalDiagram>"#;
        expect {
            "e.value" = r#"[{"orbitalText":"","boxes":[]}]"#,
            "copy.value" = r#"[{"orbitalText":"","boxes":["U"]}]"#,
        }
    }
}
