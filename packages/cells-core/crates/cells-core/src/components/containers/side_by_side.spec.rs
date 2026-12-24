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

    // Its widths, margins, alignments and gap as the view resolves them:
    // its own, else its `<sbsGroup>`'s.
    case "its layout reads back, its own or its group's" {
        doenet r#"<sideBySide name="s" widths="30% 50%"><p>l</p><p>r</p></sideBySide>
                  <sbsGroup widths="20% 30%" vAligns="middle" margins="10%"><sideBySide name="g"><p>a</p><p>b</p></sideBySide></sbsGroup>
                  <number name="w">$s.widths[1]</number><number name="m">$s.margins[1]</number><text name="v">$s.vAligns[1]</text>
                  <number name="gw">$s.gapWidth</number><text name="a">$s.absoluteMeasurements</text>
                  <number name="w2">$g.widths[2]</number><number name="m2">$g.margins[2]</number><text name="v1">$g.vAligns[1]</text><number name="gg">$g.gapWidth</number>"#;
        expect {
            "w.value" = 30, "m.value" = 5, "v.value" = "top", "gw.value" = 0, "a.value" = "false",
            "w2.value" = 30, "m2.value" = 10, "v1.value" = "middle", "gg.value" = 10,
        }
        diagnostics []
    }

    // A reader's change to the layout is refused (ATTRIBUTES-2.1).
    case "a change to its layout is refused" {
        doenet r#"<sideBySide name="s" widths="30% 50%"><p>l</p><p>r</p></sideBySide>
                  <textInput name="v1" bindValueTo="$s.vAligns[1]"/><mathInput name="w1" bindValueTo="$s.widths[1]"/>
                  <text name="v">$s.vAligns[1]</text><number name="w">$s.widths[1]</number>"#;
        expect { "v.value" = "top", "w.value" = 30 }
        request { "v1.value" = "middle" }
        dropped(1)
        expect { "v.value" = "top", "w.value" = 30 }
    }

    // A value written that can't be read is an error at it, read as not
    // written, whole; `margins="auto"` is not written, with no error
    // (`sideBySide.widths`, DIAGNOSTICS-2.8, #3072).
    case "a width, widths, margins or alignment that can't be read is an error, read as not written" {
        doenet r#"<sideBySide name="s" width="banana"><p>a</p><p>b</p></sideBySide>
                  <sideBySide name="t" widths="30% 50%" margins="hello"><p>c</p><p>d</p></sideBySide>
                  <sideBySide name="u" vAlign="up"><p>e</p><p>f</p></sideBySide>
                  <sideBySide name="v" widths="30% abc 40%"><p>a</p><p>b</p><p>c</p></sideBySide>
                  <sideBySide name="w" widths="20%" margins="auto"><p>b</p><p>c</p></sideBySide>
                  <number name="sw">$s.widths[1]</number><number name="tm">$t.margins[1]</number>
                  <text name="uv">$u.vAligns[1]</text><number name="vw">$v.widths[2]</number>"#;
        expect { "sw.value" = 50, "tm.value" = 5, "uv.value" = "top", "vw.value" = 33.333333333333336 }
        diagnostics["cells-bad-size", "cells-bad-size", "cells-bad-keyword", "cells-bad-size"]
    }
}
