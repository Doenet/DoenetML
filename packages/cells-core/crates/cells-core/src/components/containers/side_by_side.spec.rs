//! `<sideBySide>`: its children in columns. Its `width`, `widths`,
//! `margins`, `valign` and `valigns` are presentation (ADR 0089): the
//! renderer resolves them from the attributes as written, so a reference
//! in one is refused, and a size in absolute units is an error.

use crate::program::MISSING as M;
use crate::spec;

spec! {
    side_by_side;

    case "its layout attributes are presentation" {
        doenet r#"<sideBySide width="40%" widths="30% 60%" margins="5%" vAlign="bottom" vAligns="top middle">
                    <p><numberInput name="k" value="2"><label>k</label></numberInput></p>
                    <p><number name="d">2$k</number></p>
                  </sideBySide>"#;
        // `width` and `vAlign` do nothing beside the plural ones (#5984).
        diagnostics["cells-attribute-ignored", "cells-attribute-ignored"]
        expect { "d.value" = 4 }
        request { "k.value" = 5 }
        expect { "d.value" = 10 }
    }

    // Text beside blocks is a panel of its own (sideBySide.panels, #4359).
    case "loose text is a panel" {
        doenet r#"<sbsGroup widths="10% 20% 30%"><sideBySide name="s"><p>a</p>loose words <p>b</p></sideBySide></sbsGroup>"#;
        expect { "s.widths" = [10, 20, 30] }
        diagnostics["cells-side-by-side-not-a-block"]
    }

    // An em is a length, a multiple of the font size (#4020).
    case "a size in em is a length, so an error" {
        doenet r#"<sideBySide name="s" widths="20em 10em" margins="1em"><p>a</p><p>b</p></sideBySide>"#;
        expect { "s.widths" = [50, 50], "s.margins" = [0, 0] }
        diagnostics["cells-bad-size", "cells-bad-size"]
    }

    // Its sizes are percentages: a length is an error at it, read as not
    // written (`sideBySide.widths`, #5284).
    case "absolute sizes are errors, read as not written" {
        doenet r#"<sideBySide name="s" width="100px" margins="1px"><p>a</p><p>b</p></sideBySide>"#;
        expect { "s.widths" = [50, 50], "s.margins" = [0, 0] }
        diagnostics["cells-bad-size", "cells-bad-size"]
    }

    case "a width with no unit is absolute" {
        doenet r#"<sideBySide name="s" widths="30 70"><p>a</p><p>b</p></sideBySide>"#;
        expect { "s.widths" = [50, 50] }
        diagnostics["cells-bad-size"]
    }

    // Written with a reference, its layout follows it (ATTRIBUTES-1.3,
    // #3010), its own over its group's; one that can't be read is read as
    // not written, whole, and a reader's change to it is refused.
    case "its layout written with a reference follows it" {
        doenet r#"<mathInput name="w1" prefill="20"/><mathInput name="m" prefill="10"/><textInput name="v" prefill="middle"/>
                  <sideBySide name="s" widths="$(w1)% 10%" margins="$(m)%" vAligns="$v bottom"><p>l</p><p>r</p></sideBySide>
                  <sbsGroup margins="7%"><sideBySide name="g" widths="$(w1)%"><p>a</p><p>b</p></sideBySide></sbsGroup>
                  <number name="sw">$s.widths[1]</number><number name="sm">$s.margins[1]</number><number name="sg">$s.gapWidth</number>
                  <text name="sv">$s.vAligns[1]</text><text name="sv2">$s.vAligns[2]</text>
                  <number name="gw">$g.widths[2]</number><number name="gm">$g.margins[1]</number>
                  <textInput name="b" bindValueTo="$s.vAligns[1]"/>"#;
        expect {
            "sw.value" = 20, "sm.value" = 10, "sg.value" = 30, "sv.value" = "middle", "sv2.value" = "bottom",
            "gw.value" = 52, "gm.value" = 7,
        }
        diagnostics ["cells-setting-default", "cells-setting-default", "cells-setting-default", "cells-setting-default"]
        request { "w1.value" = 30 }
        expect { "sw.value" = 30, "sg.value" = 20, "gw.value" = 42 }
        request { "v.value" = "up" }
        expect { "sv.value" = "top", "sv2.value" = "top" }
        request { "b.value" = "middle" }
        dropped(1)
        expect { "sv.value" = "top" }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<sideBySide gap="5%"><p>a</p></sideBySide><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["doenet-e0004"]
    }

    case "no reference names a layout attribute" {
        doenet r#"<sideBySide name="s" widths="30% 70%"><p>a</p><p>b</p></sideBySide>
                  <number name="n">$s.width1</number>"#;
        expect { "n.value" = M }
        diagnostics["doenet-e0106"]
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

    // A `<setup>` directly in it is drawn as nothing, so it is no panel
    // of the layout it plans (#5540). In a group, a module or a repeat,
    // the view counts them: see tests/view.rs.
    case "a setup in it is no panel" {
        doenet r#"<sideBySide name="a"><setup><number>1</number></setup><graph/><graph/></sideBySide>"#;
        expect { "a.widths" = [50, 50] }
    }

    // The widths and alignments read have an entry for each panel a group, a
    // module or a repeat gives, as those drawn do (PROPERTIES-1.1, #5553).
    case "the layout read counts the panels in a group, a module, a repeat and a copy" {
        doenet r#"<module name="m"><setup><number>1</number></setup><p>a</p><p>b</p></module>
                  <sideBySide name="g"><group><p>c</p></group><p>d</p></sideBySide>
                  <sideBySide name="r"><repeat for="1 2" valueName="v"><setup><number>1</number></setup><p>$v</p></repeat></sideBySide>
                  <sideBySide name="c" widths="10% 20% 30%"><module copy="$m"/>$m</sideBySide>
                  <sideBySide name="f"><p>e</p><feedback condition="false"><p>f</p></feedback></sideBySide>
                  <text name="t">$g.widths | $g.vAligns | $r.widths | $c.widths | $f.widths</text>"#;
        expect { "t.value" = "50, 50 | top, top | 50, 50 | 10, 20, 30, 40 | 50, 50" }
    }

    // Where it stands decides its group, in an extend, a copy and what is
    // copied whole (INHERITANCE-1.7), a reference in either's attribute too
    // (ATTRIBUTES-1.3, #5752).
    case "one made from another follows the reference its source or the group it is in writes" {
        doenet r#"<slider name="n" from="0" to="50" initialValue="30"/><slider name="m" from="0" to="50" initialValue="10"/>
                  <sbsGroup name="g" width="$n%"><sideBySide name="s"><p>a</p><p>b</p></sideBySide><sideBySide name="u" margins="$m%"><p>c</p><p>d</p></sideBySide></sbsGroup>
                  <sideBySide name="e" extend="$g.u"/><sideBySide name="c" copy="$g.u"/>
                  <sbsGroup name="h" extend="$g" margins="$(m)% 2%"/><sbsGroup name="k" copy="$g" vAlign="bottom"/>
                  <section name="x"><sbsGroup width="$m%"><sideBySide name="s" extend="$g.s"/></sbsGroup></section><section name="y" copy="$x"/><section name="z" extend="$x"/>
                  <text name="t">$e.widths, $e.margins | $c.widths, $c.margins</text>
                  <text name="th">$h.widths, $h.margins | $h.s.widths, $h.s.margins | $h.u.widths, $h.u.margins</text>
                  <text name="tk">$k.widths, $k.vAligns | $k.s.widths, $k.s.vAligns | $k.u.margins</text>
                  <text name="tx">$x.s.widths | $y.s.widths | $z.s.widths</text>"#;
        expect {
            "t.value" = "30, 30, 10, 10 | 30, 30, 10, 10",
            "th.value" = "30, 30, 10, 2 | 30, 30, 10, 2 | 30, 30, 10, 10",
            "tk.value" = "30, 30, bottom, bottom | 30, 30, bottom, bottom | 10, 10",
            "tx.value" = "10, 10 | 10, 10 | 10, 10"
        }
        request { "n.value" = 20, "m.value" = 5 }
        expect {
            "t.value" = "40, 40, 5, 5 | 40, 40, 5, 5",
            "th.value" = "20, 20, 5, 2 | 20, 20, 5, 2 | 20, 20, 5, 5",
            "tk.value" = "20, 20, bottom, bottom | 20, 20, bottom, bottom | 5, 5",
            "tx.value" = "5, 5 | 5, 5 | 5, 5"
        }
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
