//! `$P.xs[$z]`, `$z` a number the DoenetML fixes, past the coordinates a
//! point is written with is a warning at the load, as of a list's entries
//! (DIAGNOSTICS-2.3), and none within them.

use cells_core::testing::test_utils::load;

#[test]
fn it_is_a_warning() {
    for (z, point, warns) in [
        (0, "(1,2)", true),
        (2, "(1,2)", false),
        (3, "(1,2)", true),
        (3, "(1,2,5)", false),
    ] {
        let doc = load(&format!(
            r#"<point name="P">{point}</point><number name="z">{z}</number><p>$P.xs[$z]</p>"#
        ))
        .unwrap();
        let found = (doc.diagnostics().iter()).any(|d| d.code == "cells-no-entry");
        assert_eq!(found, warns, "{point}[{z}]: {:?}", doc.diagnostics());
    }
}
