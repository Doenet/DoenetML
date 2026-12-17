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

    case "the whole diagram is written at once, and one not spelled out changes nothing" {
        doenet r#"<orbitalDiagramInput name="o" prefill="(u) (d)"><label>o</label></orbitalDiagramInput>"#;
        act("o", "selectRow", [2])
        act("o", "selectBox", [1])
        // One row of two boxes: up and down, then empty.
        act("o", "setDiagram", [1.0, f64::NAN, 2.0, 7.0, 0.0])
        expect {
            "o.value" = r#"[{"orbitalText":"","boxes":["UD",""]}]"#,
            "o.numRows" = 1, "o.selectedRowIndex" = 0, "o.selectedBoxIndex" = 0,
        }
        act("o", "setDiagram", [2.0, f64::NAN, 1.0])
        act("o", "setDiagram", [0])
        act("o", "setDiagram", [1.0, f64::NAN, 1.0, 27.0])
        expect { "o.value" = r#"[{"orbitalText":"","boxes":["UD",""]}]"#, "o.numRows" = 1 }
    }
}
