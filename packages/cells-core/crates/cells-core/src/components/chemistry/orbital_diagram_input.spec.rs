//! `<orbitalDiagramInput>`: a diagram a student builds by its actions, as
//! the current core's `OrbitalDiagramInput.js`.

use crate::spec;

spec! {
    orbital_diagram_input;

    case "prefilled, labeled, its rows the last first" {
        doenet r#"<orbitalDiagramInput name="o" prefill="(u,d) (u)" prefillLabel="1s 2s"><label>o</label></orbitalDiagramInput>
                  <orbitalDiagram name="od" extend="$o"/>"#;
        expect {
            "o.value" = r#"[{"orbitalText":"1s","boxes":["U","D"]},{"orbitalText":"2s","boxes":["U"]}]"#,
            "o.rows" = r#"[{"orbitalText":"2s","boxes":["U"]},{"orbitalText":"1s","boxes":["U","D"]}]"#,
            "o.numRows" = 2, "o.selectedRowIndex" = 0, "o.selectedBoxIndex" = 0,
            "od.value" = r#"[{"orbitalText":"1s","boxes":["U","D"]},{"orbitalText":"2s","boxes":["U"]}]"#,
        }
    }

    case "boxes and arrows, on the top row or the one selected" {
        doenet r#"<orbitalDiagramInput name="o"><label>o</label></orbitalDiagramInput>"#;
        expect { "o.value" = r#"[{"orbitalText":"","boxes":[]}]"#, "o.numRows" = 1 }
        act("o", "addBox")
        act("o", "addUpArrow")
        act("o", "addDownArrow")
        act("o", "addUpArrow")
        act("o", "addUpArrow")
        expect { "o.value" = r#"[{"orbitalText":"","boxes":["UDU"]}]"# }
        act("o", "removeArrow")
        expect { "o.value" = r#"[{"orbitalText":"","boxes":["UD"]}]"# }
        act("o", "addRow")
        act("o", "addBox")
        expect {
            "o.value" = r#"[{"orbitalText":"","boxes":["UD"]},{"orbitalText":"","boxes":[""]}]"#,
            "o.rows" = r#"[{"orbitalText":"","boxes":[""]},{"orbitalText":"","boxes":["UD"]}]"#,
            "o.numRows" = 2,
        }
        act("o", "selectRow", [1])
        act("o", "addBox")
        act("o", "selectBox", [1])
        act("o", "addUpArrow")
        expect {
            "o.value" = r#"[{"orbitalText":"","boxes":["UDU",""]},{"orbitalText":"","boxes":[""]}]"#,
            "o.selectedRowIndex" = 1, "o.selectedBoxIndex" = 1,
        }
        act("o", "removeBox")
        expect {
            "o.value" = r#"[{"orbitalText":"","boxes":[""]},{"orbitalText":"","boxes":[""]}]"#,
            "o.selectedBoxIndex" = 0,
        }
        act("o", "removeRow")
        act("o", "removeRow")
        expect {
            "o.value" = r#"[{"orbitalText":"","boxes":[""]}]"#,
            "o.numRows" = 1, "o.selectedRowIndex" = 0,
        }
    }

    case "a selection is rounded into range" {
        doenet r#"<orbitalDiagramInput name="o" prefill="(u) (d)"><label>o</label></orbitalDiagramInput>"#;
        act("o", "selectRow", [5])
        act("o", "selectBox", [2.6])
        expect { "o.selectedRowIndex" = 2, "o.selectedBoxIndex" = 3 }
        act("o", "selectRow", [-3])
        expect { "o.selectedRowIndex" = 0 }
        act("o", "selectRow", [2])
        act("o", "addRow")
        expect { "o.selectedRowIndex" = 0, "o.selectedBoxIndex" = 0, "o.numRows" = 3 }
    }

    case "prefilled by an atom's diagram, which a student then changes" {
        doenet r#"<atom atomicNumber="5" name="boron"/><atom symbol="f" name="fluorine"/>
                  <orbitalDiagramInput name="o" prefill="$boron.orbitalDiagram"><label>o</label></orbitalDiagramInput>
                  <boolean name="same">$o = $fluorine.orbitalDiagram</boolean>"#;
        expect {
            "o.value" = r#"[{"orbitalText":"1s","boxes":["UD"]},{"orbitalText":"2s","boxes":["UD"]},{"orbitalText":"2p","boxes":["U","",""]}]"#,
            "o.numRows" = 3, "same.value" = 0,
        }
        act("o", "selectRow", [3])
        act("o", "selectBox", [2])
        act("o", "addUpArrow")
        act("o", "selectBox", [3])
        act("o", "addUpArrow")
        act("o", "selectBox", [1])
        act("o", "addDownArrow")
        act("o", "selectBox", [2])
        act("o", "addDownArrow")
        expect {
            "o.value" = r#"[{"orbitalText":"1s","boxes":["UD"]},{"orbitalText":"2s","boxes":["UD"]},{"orbitalText":"2p","boxes":["UD","UD","U"]}]"#,
            "same.value" = 1,
        }
    }

    case "prefilled by a diagram written as rows" {
        doenet r#"<orbitalDiagram name="od" labels="1s">(ud)</orbitalDiagram>
                  <orbitalDiagramInput name="o" prefill="$od"><label>o</label></orbitalDiagramInput>"#;
        expect { "o.value" = r#"[{"orbitalText":"1s","boxes":["UD"]}]"# }
    }

    // One the load does not know is followed (#3010).
    case "a prefill that is no diagram is refused" {
        doenet r#"<mathInput name="n" prefill="5"/><atom atomicNumber="$n" name="a"/>
                  <orbitalDiagramInput name="o" prefill="$a.orbitalDiagram"><label>o</label></orbitalDiagramInput>
                  <orbitalDiagramInput name="q" prefill="$n"><label>q</label></orbitalDiagramInput>"#;
        diagnostics ["cells-setting-default", "cells-unsupported"]
        expect { "o.numRows" = 3 }
    }

    case "a prefill written empty is read as not written, with a warning" {
        doenet r#"<orbitalDiagramInput name="o" prefill=""/>"#;
        diagnostics["doenet-e0072"]
        expect { "o.value" = "[{\"orbitalText\":\"\",\"boxes\":[]}]" }
    }

    // A prefill with an entry that is no box is an error at it, read as
    // not written (DIAGNOSTICS-2.8, #5234).
    case "a prefill with an entry that is no box is read as not written" {
        doenet r#"<orbitalDiagramInput name="o" prefill="(x, u) (d)"/><orbitalDiagramInput name="g" prefill="(u, ud, e) (D)"/>"#;
        diagnostics["cells-bad-attribute-value"]
        expect { "o.value" = "[{\"orbitalText\":\"\",\"boxes\":[]}]",
                 "g.value" = "[{\"orbitalText\":\"\",\"boxes\":[\"U\",\"UD\",\"\"]},{\"orbitalText\":\"\",\"boxes\":[\"D\"]}]" }
    }

    // INTERACTION-1.1, #3010: followed until a reader changes a row, which
    // keeps the rows as they were.
    case "a prefill and its labels that change are followed until a change" {
        doenet r#"<textInput name="ti" prefill="Li"/><textInput name="tl" prefill="a"/><atom name="n" symbol="$ti"/>
                  <orbitalDiagramInput name="o" prefill="$n.orbitalDiagram" prefillLabel="$tl"/>
                  <orbitalDiagramInput name="q" prefill="(u) (d)" prefillLabel="$tl"/>"#;
        diagnostics ["cells-setting-default"]
        expect {
            "o.value" = r#"[{"orbitalText":"a","boxes":["UD"]},{"orbitalText":"2s","boxes":["U"]}]"#,
            "o.numRows" = 2,
            "q.value" = r#"[{"orbitalText":"a","boxes":["U"]},{"orbitalText":"","boxes":["D"]}]"#,
        }
        request { "ti.value" = "H", "tl.value" = "b c" }
        expect {
            "o.value" = r#"[{"orbitalText":"b","boxes":["U"]}]"#, "o.numRows" = 1,
            "q.value" = r#"[{"orbitalText":"b","boxes":["U"]},{"orbitalText":"c","boxes":["D"]}]"#,
        }
        act("o", "addDownArrow")
        expect { "o.value" = r#"[{"orbitalText":"b","boxes":["UD"]}]"# }
        request { "ti.value" = "Li", "tl.value" = "d" }
        expect {
            "o.value" = r#"[{"orbitalText":"b","boxes":["UD"]}]"#, "o.numRows" = 1,
            "q.value" = r#"[{"orbitalText":"d","boxes":["U"]},{"orbitalText":"","boxes":["D"]}]"#,
        }
        act("o", "addRow")
        act("o", "addBox")
        expect { "o.value" = r#"[{"orbitalText":"b","boxes":["UD"]},{"orbitalText":"","boxes":[""]}]"#, "o.numRows" = 2 }
    }

    // #5742: labels written beside a prefill that is a diagram.
    case "labels written beside a diagram are in place of its own" {
        doenet r#"<orbitalDiagram name="d" labels="1s 2p">(ud) (u, , )</orbitalDiagram>
                  <orbitalDiagramInput name="q" prefill="$d" prefillLabel="a"/>"#;
        expect { "q.value" = r#"[{"orbitalText":"a","boxes":["UD"]},{"orbitalText":"2p","boxes":["U","",""]}]"# }
    }

    // INTERACTION-1.1 (#5984): what changes either changes both.
    case "bound to a diagram, by bindValueTo or by its child" {
        doenet r#"<setup><orbitalDiagram name="d">(ud) (u)</orbitalDiagram></setup>
                  <orbitalDiagramInput name="o" bindValueTo="$d" prefill="(u)"><label>o</label></orbitalDiagramInput>
                  <orbitalDiagramInput name="q"><label>q</label>$d</orbitalDiagramInput>"#;
        diagnostics []
        expect { "o.numRows" = 2, "q.numRows" = 2 }
        act("o", "addRow")
        act("o", "addBox")
        act("o", "addUpArrow")
        expect {
            "o.numRows" = 3, "q.numRows" = 3,
            "d.value" = r#"[{"orbitalText":"","boxes":["UD"]},{"orbitalText":"","boxes":["U"]},{"orbitalText":"","boxes":["U"]}]"#,
        }
        act("q", "removeRow")
        expect { "o.numRows" = 2, "q.numRows" = 2 }
    }

    case "bound to another input, it is that input's diagram" {
        doenet r#"<orbitalDiagramInput name="s" prefill="(ud) (u) (d)"><label>s</label></orbitalDiagramInput>
                  <orbitalDiagramInput name="r" bindValueTo="$s"><label>r</label></orbitalDiagramInput>"#;
        diagnostics []
        expect { "r.numRows" = 3 }
        act("r", "removeRow")
        expect { "s.numRows" = 2, "r.numRows" = 2 }
        act("s", "addRow")
        act("s", "addBox")
        expect { "s.numRows" = 3, "r.numRows" = 3 }
    }
}
