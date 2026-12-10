//! `<sideBySide>`: its children in columns. Its `width`, `widths`,
//! `margins`, `valign` and `valigns` are presentation (ADR 0089): the
//! renderer resolves them from the attributes as written, so a reference
//! in one is refused, and a size in absolute units is read as relative,
//! with the current core's warning.

use crate::program::MISSING as M;
use crate::spec;

spec! {
    side_by_side;

    case "its layout attributes are presentation" {
        doenet r#"<sideBySide width="40%" widths="30% 60%" margins="5%" vAlign="bottom" vAligns="top middle">
                    <p><numberInput name="k" value="2"><label>k</label></numberInput></p>
                    <p><number name="d">2$k</number></p>
                  </sideBySide>"#;
        expect { "d.value" = 4 }
        request { "k.value" = 5 }
        expect { "d.value" = 10 }
    }

    case "a size in em is relative" {
        doenet r#"<sideBySide widths="20em 10em" margins="1em"><p>a</p><p><number name="n">1</number></p></sideBySide>"#;
        expect { "n.value" = 1 }
    }

    case "absolute sizes are read as relative, with a warning" {
        doenet r#"<sideBySide width="100px" margins="1px"><p>a</p><p><number name="n">1</number></p></sideBySide>"#;
        expect { "n.value" = 1 }
        diagnostics["doenet-w0018", "doenet-w0019"]
    }

    case "a width with no unit is absolute" {
        doenet r#"<sideBySide widths="30 70"><p>a</p><p><number name="n">1</number></p></sideBySide>"#;
        expect { "n.value" = 1 }
        diagnostics["doenet-w0018"]
    }

    case "a reference in a layout attribute is refused" {
        doenet r#"<text name="w">40%</text><sideBySide name="s" widths="$w"><p>a</p></sideBySide>
                  <number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-banned"]
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<sideBySide gap="5%"><p>a</p></sideBySide><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }

    case "no reference names a layout attribute" {
        doenet r#"<sideBySide name="s" widths="30% 70%"><p>a</p><p>b</p></sideBySide>
                  <number name="n">$s.width1</number>"#;
        expect { "n.value" = M }
        diagnostics["cells-unknown-prop"]
    }
}
