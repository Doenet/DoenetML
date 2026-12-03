//! `<graph>`: its layout and what it shows (`graph.test.ts`).

use crate::spec;

spec! {
    graph;

    case "it is laid out as an image, its axes shown unless not" {
        doenet r#"<graph name="g" />
                  <graph name="h" size="small" displayXAxis="false" showNavigation="false" />"#;
        expect {
            "g.width" = 425, "h.width" = 255,
            "g.displayXAxis" = 1, "h.displayXAxis" = 0, "h.displayYAxis" = 1,
            "g.showNavigation" = 1, "h.showNavigation" = 0, "g.showBorder" = 1,
        }
    }

    case "a tick label shows as its ticks unless given" {
        doenet r#"<booleanInput name="b"><label>b</label></booleanInput>
                  <graph name="g" displayXAxisTicks="$b" displayYAxisTickLabels="true" displayYAxisTicks="false" />"#;
        expect {
            "g.displayXAxisTickLabels" = 0, "g.displayYAxisTickLabels" = 1,
            "g.displayYAxisTicks" = 0,
        }
        request { "b.value" = 1 }
        expect { "g.displayXAxisTicks" = 1, "g.displayXAxisTickLabels" = 1 }
    }

    case "its axes are fixed when it is" {
        doenet r#"<graph name="g" /><graph name="h" fixAxes />
                  <graph name="k" fixed />"#;
        expect { "g.fixAxes" = 0, "h.fixAxes" = 1, "k.fixAxes" = 1 }
    }
}
