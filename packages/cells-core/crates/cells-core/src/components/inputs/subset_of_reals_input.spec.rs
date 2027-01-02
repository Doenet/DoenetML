//! `<subsetOfRealsInput>`: its prefill read in its variable, its
//! bindings, and the number line's actions, as `SubsetOfRealsInput.js`
//! carries them out.

use crate::spec;

spec! {
    subset_of_reals_input;

    case "blank, it is the empty set" {
        doenet r#"<subsetOfRealsInput name="s"/>"#;
        expect { "s.subsetValue" = "∅" }
    }

    case "a prefill read in its variable" {
        doenet r#"<subsetOfRealsInput name="s" variable="t" prefill="t > 0"/>
                  <subsetOfReals extend="$s" name="e"/>"#;
        expect { "s.subsetValue" = "(0, ∞)", "e.expr" = "(0, ∞)" }
    }

    // A variable and a prefill given by references (#3010): the prefill is
    // followed until the reader enters a subset.
    case "a variable and a prefill from other values" {
        doenet r#"<math name="v">t</math><mathInput name="mi" prefill="0"/>
                  <setup><subsetOfReals name="r">(0,1)</subsetOfReals></setup>
                  <mathInput name="b" bindValueTo="$r"/>
                  <subsetOfRealsInput name="s" variable="$v" prefill="t > 0"/>
                  <subsetOfRealsInput name="n" prefill="$r"/>
                  <subsetOfRealsInput name="e" prefill="($mi, 5]"/>"#;
        expect { "s.subsetValue" = "(0, ∞)", "n.subsetValue" = "(0, 1)", "e.subsetValue" = "(0, 5]" }
        request { "b.expr" = "(1,3)", "mi.expr" = "2" }
        expect { "n.subsetValue" = "(1, 3)", "e.subsetValue" = "(2, 5]" }
        act("n", "movePoint", [0, 0])
        expect { "n.subsetValue" = "(0, 3)", "r.expr" = "(1, 3)" }
        request { "b.expr" = "(7,8)" }
        expect { "n.subsetValue" = "(0, 3)", "r.expr" = "(7, 8)" }
    }

    case "points added, toggled and deleted" {
        doenet r#"<subsetOfRealsInput name="s"/>"#;
        act("s", "addPoint", [2.2])
        expect { "s.subsetValue" = "{2}" }
        act("s", "addPoint", [-3])
        expect { "s.subsetValue" = "{-3} ∪ {2}" }
        act("s", "togglePoint", [1])
        expect { "s.subsetValue" = "{-3}", "s.additionalPoints" = "2" }
        act("s", "deletePoint", [1])
        expect { "s.subsetValue" = "{-3}", "s.additionalPoints" = "" }
    }

    case "intervals toggled between shown points" {
        doenet r#"<subsetOfRealsInput name="s"/>"#;
        act("s", "addPoint", [1])
        act("s", "addPoint", [4])
        // The line: (-∞, 1), 1, (1, 4), 4, (4, ∞).
        act("s", "toggleInterval", [1])
        expect { "s.subsetValue" = "[1, 4]" }
        act("s", "toggleInterval", [2])
        expect { "s.subsetValue" = "[1, ∞)" }
        act("s", "togglePoint", [0])
        expect { "s.subsetValue" = "(1, ∞)" }
        act("s", "toggleInterval", [0])
        expect { "s.subsetValue" = "(-∞, 1) ∪ (1, ∞)" }
    }

    case "a point inside an interval is additional, and splits it when toggled" {
        doenet r#"<subsetOfRealsInput name="s" prefill="(0, 5)"/>"#;
        act("s", "addPoint", [2])
        expect { "s.subsetValue" = "(0, 5)", "s.additionalPoints" = "2" }
        act("s", "togglePoint", [1])
        expect { "s.subsetValue" = "(0, 2) ∪ (2, 5)", "s.additionalPoints" = "" }
        act("s", "movePoint", [0, -1.3])
        expect { "s.subsetValue" = "(-1.5, 2) ∪ (2, 5)" }
    }

    case "cleared, and made the whole line" {
        doenet r#"<subsetOfRealsInput name="s" prefill="[1,2] union {7}"/>"#;
        act("s", "setToR")
        expect { "s.subsetValue" = "R" }
        act("s", "clear")
        expect { "s.subsetValue" = "∅" }
    }

    case "bound to another input, it writes that input" {
        doenet r#"<subsetOfRealsInput name="a" prefill="(0, 1)"/>
                  <subsetOfRealsInput name="s" bindValueTo="$a"/>"#;
        expect { "s.subsetValue" = "(0, 1)" }
        act("s", "addPoint", [3])
        expect { "a.subsetValue" = "(0, 1) ∪ {3}", "s.subsetValue" = "(0, 1) ∪ {3}" }
        act("a", "setToR")
        expect { "s.subsetValue" = "R" }
    }

    case "a math input bound to its subset edits it" {
        doenet r#"<subsetOfRealsInput name="s"/>
                  <subsetOfReals extend="$s" name="e"/>
                  <mathInput name="mi" bindValueTo="$s.subsetValue"/>"#;
        expect { "e.expr" = "∅" }
        request { "mi.expr" = "{3}" }
        expect { "s.subsetValue" = "{3}", "e.expr" = "{3}" }
    }

    case "a math input bound to it edits it too" {
        doenet r#"<subsetOfRealsInput name="s"/>
                  <mathInput name="mi" bindValueTo="$s"/>"#;
        request { "mi.expr" = "(0,1)" }
        expect { "s.subsetValue" = "(0, 1)" }
    }

    case "a LaTeX prefill, and a point held to the line and rounded to dx" {
        doenet r#"<subsetOfRealsInput name="s" format="latex" prefill="[1,2)\cup\{5\}" xMin="-2" xMax="3" dx="0.25"/>"#;
        expect { "s.subsetValue" = "[1, 2) ∪ {5}", "s.xMin" = -2, "s.dx" = 0.25 }
        act("s", "addPoint", [-7])
        expect { "s.subsetValue" = "{-2} ∪ [1, 2) ∪ {5}" }
        act("s", "addPoint", [0.4])
        expect { "s.subsetValue" = "{-2} ∪ {0.5} ∪ [1, 2) ∪ {5}" }
    }

    case "a label child" {
        doenet r#"<subsetOfRealsInput name="i"><label>Draw it</label></subsetOfRealsInput>
                  <text name="t">$i.label</text>"#;
        expect { "t.value" = "Draw it" }
    }

    // A bare reference in a math is the subset, not a missing value's 0.
    case "in a math, it is its subset" {
        doenet r#"<subsetOfRealsInput name="s"/><subsetOfRealsInput name="u" prefill="(-1,3]"/>
                  <math name="a">$s</math><math name="b">$u</math>"#;
        expect { "a.expr" = "∅", "b.expr" = "(-1, 3]" }
    }

    case "a prefill written empty is read as not written, with a warning" {
        doenet r#"<subsetOfRealsInput name="S" prefill=""/>"#;
        diagnostics["doenet-e0072"]
        expect { "S.subsetValue" = "∅" }
    }

    // A prefill that is no subset, and an end that is no number, are
    // errors at them, read as not written (DIAGNOSTICS-2.8, #5234).
    case "a prefill that is no set, and an end that is no number, read as not written" {
        doenet r#"<subsetOfRealsInput name="S" prefill="(1,2"/><subsetOfRealsInput name="T" prefill="(a,b)"/>
                  <subsetOfRealsInput name="U" prefill="t > 1"/><subsetOfRealsInput name="W" variable="t" prefill="t > 1"/>
                  <subsetOfRealsInput name="A" xMin="cat" prefill="(0,1)"/>"#;
        diagnostics["cells-bad-attribute-value", "cells-bad-attribute-value", "cells-bad-attribute-value", "cells-bad-attribute-value"]
        expect { "S.subsetValue" = "∅", "T.subsetValue" = "∅", "U.subsetValue" = "∅", "W.subsetValue" = "(1, ∞)", "A.xMin" = -10 }
    }

    // graph.crossed-bounds (#5984): reversed ends are kept as written.
    case "reversed ends, and a point held between them" {
        doenet r#"<subsetOfRealsInput name="s" xMin="5" xMax="-5"/>"#;
        diagnostics["cells-graph-bounds-cross"]
        expect { "s.xMin" = 5, "s.xMax" = -5 }
        act("s", "addPoint", [2])
        act("s", "addPoint", [-9])
        act("s", "toggleInterval", [1])
        expect { "s.subsetValue" = "[-5, 2]" }
    }

    case "ends a reader could reverse" {
        doenet r#"<mathInput name="m" prefill="3"/><subsetOfRealsInput name="s" xMin="$m" xMax="5"/>"#;
        diagnostics["cells-graph-bounds-may-cross"]
        expect { "s.xMin" = 3 }
    }
}
