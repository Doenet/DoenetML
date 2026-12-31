//! `<graph>`: its visible ranges, as given or ±10, which pan and zoom
//! request; its scales, whose request keeps the midpoint; its aspect
//! ratio, and with `identicalAxisScales` the ranges not given that follow
//! from it (ADR 0084, as the current core's `graph.test.ts` reads them); a
//! graph inside a graph; `fixAxes`, which holds the ranges; and its
//! layout and what it shows.

use crate::spec;

spec! {
    graph;

    case "no attributes: from -10 to 10 both ways" {
        doenet r#"<graph name="g"/>"#;
        expect { "g.xmin" = -10, "g.xmax" = 10, "g.ymin" = -10, "g.ymax" = 10,
                 "g.xScale" = 20, "g.yScale" = 20, "g.aspectRatio" = 1 }
        // Pan and zoom ask for all four.
        request { "g.xmin" = -4, "g.xmax" = 6, "g.ymin" = 0, "g.ymax" = 5 }
        expect { "g.xmin" = -4, "g.xmax" = 6, "g.ymin" = 0, "g.ymax" = 5,
                 "g.xScale" = 10, "g.yScale" = 5 }
    }

    case "the ranges given, and the current core's names for them" {
        doenet r#"<graph name="g" xMin="2" xMax="8" yMin="-3" aspectRatio="2"/>"#;
        expect { "g.xMin" = 2, "g.xMax" = 8, "g.yMin" = -3, "g.yMax" = 10, "g.aspectRatio" = 2 }
    }

    case "a scale request keeps the midpoint; one not positive is refused" {
        doenet r#"<graph name="g" xMin="2" xMax="8" yMin="-3" yMax="7" />
                  <mathInput name="xs" bindValueTo="$g.xScale" />"#;
        expect { "g.xScale" = 6, "g.yScale" = 10 }
        request { "xs.value" = 4 }
        expect { "g.xmin" = 3, "g.xmax" = 7, "g.ymin" = -3, "g.ymax" = 7 }
        request { "xs.value" = -2 }
        dropped(1)
        expect { "g.xmin" = 3, "g.xmax" = 7, "g.ymin" = -3, "g.ymax" = 7 }
    }

    case "identical scales: no range given" {
        doenet r#"<mathInput name="ar" prefill="2" />
                  <graph name="g" identicalAxisScales aspectRatio="$ar" />"#;
        // A setting a reader can make unusable is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "g.xmin" = -10, "g.xmax" = 10, "g.ymin" = -5, "g.ymax" = 5 }
    }

    case "identical scales: xmin given" {
        doenet r#"<mathInput name="ar" prefill="2" />
                  <graph name="g" identicalAxisScales aspectRatio="$ar" xMin="-5" />"#;
        // A setting a reader can make unusable is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "g.xmin" = -5, "g.xmax" = 15, "g.ymin" = -5, "g.ymax" = 5 }
    }

    case "identical scales: the x range follows from the y range given" {
        doenet r#"<mathInput name="ar" prefill="2" />
                  <graph name="g" identicalAxisScales aspectRatio="$ar" yMin="-20" yMax="40" />"#;
        // A setting a reader can make unusable is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "g.xmin" = -60, "g.xmax" = 60, "g.ymin" = -20, "g.ymax" = 40 }
        // It follows a new ratio while nothing has written it.
        request { "ar.expr" = "1" }
        expect { "g.xmin" = -30, "g.xmax" = 30 }
        // A pan writes the x range's own values, which hold.
        request { "g.xmin" = -40, "g.xmax" = 20, "g.ymin" = -10, "g.ymax" = 50 }
        expect { "g.xmin" = -40, "g.xmax" = 20, "g.ymin" = -10, "g.ymax" = 50 }
        // A new ratio no longer reaches a range written: the current core
        // counts it as given then, and the larger scale wins (ADR 0084).
        request { "ar.expr" = "2" }
        expect { "g.xmin" = -40, "g.xmax" = 20, "g.ymin" = -10, "g.ymax" = 50 }
    }

    case "identical scales: xmin follows from xmax and the y range given" {
        doenet r#"<mathInput name="ar" prefill="2" />
                  <graph name="g" identicalAxisScales aspectRatio="$ar" xMax="30" yMin="-20" yMax="40" />"#;
        // A setting a reader can make unusable is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "g.xmin" = -90, "g.xmax" = 30, "g.ymin" = -20, "g.ymax" = 40 }
        request { "g.xmin" = -80, "g.xmax" = 40, "g.ymin" = -10, "g.ymax" = 50 }
        expect { "g.xmin" = -80, "g.xmax" = 40, "g.ymin" = -10, "g.ymax" = 50 }
    }

    case "identical scales: every range given, the larger scale wins" {
        doenet r#"<mathInput name="ar" prefill="2" />
                  <graph name="g" identicalAxisScales aspectRatio="$ar" xMin="-50" xMax="30" yMin="-20" yMax="40" />"#;
        // A setting a reader can make unusable is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "g.xmin" = -50, "g.xmax" = 70, "g.ymin" = -20, "g.ymax" = 40 }
        // A pan moves all four and keeps the scales.
        request { "g.xmin" = -40, "g.xmax" = 80, "g.ymin" = -15, "g.ymax" = 45 }
        expect { "g.xmin" = -40, "g.xmax" = 80, "g.ymin" = -15, "g.ymax" = 45 }
        // The ranges panned to are given now: a new ratio's larger scale
        // wins over them.
        request { "ar.expr" = "1" }
        expect { "g.xmin" = -40, "g.xmax" = 80, "g.ymin" = -15, "g.ymax" = 105 }
        // A range asked short of what the other scale gives is that scale's.
        request { "g.xmax" = 10 }
        expect { "g.xmin" = -40, "g.xmax" = 20 }
    }

    case "identical scales: the ratio follows the scales, and a range is written as given" {
        doenet r#"<graph name="g" identicalAxisScales />
                  <mathInput name="xm" bindValueTo="$g.xMin" />"#;
        request { "xm.value" = -5 }
        expect { "g.xmin" = -5, "g.xmax" = 10, "g.ymin" = -10, "g.ymax" = 10, "g.aspectRatio" = 0.75 }
    }

    case "identical scales without an aspect ratio: the ratio follows the scales" {
        doenet r#"<graph name="g" identicalAxisScales xMin="-5" />"#;
        expect { "g.aspectRatio" = 0.75 }
    }

    case "a graph inside a graph has its parent's ranges" {
        doenet r#"<graph name="p" xMin="1" xMax="7" yMin="-5" yMax="3"><graph name="g" /></graph>
                  <mathInput name="xs" bindValueTo="$g.xScale" />"#;
        expect { "g.xmin" = 1, "g.xmax" = 7, "g.ymin" = -5, "g.ymax" = 3 }
        request { "xs.value" = 10 }
        expect { "g.xmin" = -1, "g.xmax" = 9, "p.xmin" = -1, "p.xmax" = 9 }
    }

    case "fixAxes given by a reference holds the ranges while it is set" {
        doenet r#"<booleanInput name="fa" prefill="true"/>
                  <booleanInput name="f" prefill="false"/>
                  <graph name="g" xMin="-5" fixAxes="$fa" fixed="$f"/>"#;
        request { "g.xmin" = -3 }
        dropped(1)
        request { "g.ymax" = 3 }
        dropped(1)
        expect { "g.xmin" = -5, "g.ymax" = 10 }
        request { "fa.value" = 0 }
        request { "g.xmin" = -3 }
        expect { "g.xmin" = -3 }
        // `fixed` holds them too.
        request { "f.value" = 1 }
        request { "g.xmin" = -1 }
        dropped(1)
        expect { "g.xmin" = -3 }
    }

    case "a literal fixAxes holds the ranges" {
        doenet r#"<graph name="g" fixAxes/>"#;
        request { "g.xmin" = -3 }
        dropped(1)
        expect { "g.xmin" = -10 }
    }

    case "it is laid out as an image, its axes shown unless not" {
        doenet r#"<graph name="g" />
                  <graph name="h" size="small" displayXAxis="false" showNavigation="false" />"#;
        expect {
            "g.width" = "425px", "h.width" = "255px",
            "g.displayXAxis" = 1, "h.displayXAxis" = 0, "h.displayYAxis" = 1,
            "g.showNavigation" = 1, "h.showNavigation" = 0, "g.showBorder" = 1,
        }
    }

    case "a width a reference gives that is no size is the default" {
        doenet r#"<mathInput name="i" prefill="x"/><number name="n">0/0</number><number name="z">0</number>
                  <number name="m">-5</number><number name="ok">300</number>
                  <graph name="a" width="$i"/><graph name="b" width="$n"/><graph name="c" width="$z"/>
                  <graph name="d" width="$m"/><graph name="e" width="$ok"/>"#;
        // A setting a reader can make unusable is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-setting-default"]
        expect { "a.width" = "425px", "b.width" = "425px", "c.width" = "425px", "d.width" = "425px", "e.width" = "255px" }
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

    case "its size, alignment and display mode, as given or by default" {
        doenet r#"<graph name="g" />
                  <graph name="s" size="small" horizontalAlign="left" displayMode="inline" />"#;
        expect {
            "g.size" = "medium", "g.horizontalAlign" = "center", "g.displayMode" = "block",
            "s.size" = "small", "s.horizontalAlign" = "left", "s.displayMode" = "inline",
        }
    }

    case "a grid of two positive numbers is its two spacings (ADR 0100)" {
        doenet r#"<graph name="g" grid="1 pi/2"/><graph name="h" grid="  2   3  "/>
                  <graph name="k" grid="2/3 3/4"/><graph name="m" grid="MEDIUM"/>"#;
        expect { "g.xGridSpacing" = 1, "g.yGridSpacing" = std::f64::consts::FRAC_PI_2, "g.grid" = "",
                 "h.xGridSpacing" = 2, "h.yGridSpacing" = 3,
                 "k.xGridSpacing" = 2.0 / 3.0, "k.yGridSpacing" = 0.75,
                 "m.grid" = "medium", "m.xGridSpacing" = f64::NAN }
    }

    case "a grid it cannot read is none, with the current core's warning" {
        doenet r#"<graph name="g" grid="1 -2"/>"#;
        diagnostics["doenet-w0119"]
        expect { "g.grid" = "none", "g.xGridSpacing" = f64::NAN }
    }

    // #3072: a point is no grid; the graph is made as if it weren't written.
    case "a grid from a reference to a point is an error at it, and none" {
        doenet r#"<point name="P"/><graph name="g" grid="$P"/>"#;
        expect { "g.grid" = "none" }
        diagnostics["doenet-w0203"]
    }

    case "a grid of references follows them, none while one is not positive" {
        doenet r#"<mathInput name="gx"/><mathInput name="gy" prefill="1.5"/>
                  <graph name="g" grid="$gx $gy"/><graph name="h" grid="2$gx 3$gy"/>"#;
        expect { "g.grid" = "none", "g.xGridSpacing" = crate::program::MISSING }
        request { "gx.value" = 3 }
        expect { "g.grid" = "", "g.xGridSpacing" = 3, "g.yGridSpacing" = 1.5,
                 "h.xGridSpacing" = 6, "h.yGridSpacing" = 4.5 }
        request { "gx.value" = -1 }
        expect { "g.grid" = "none", "g.xGridSpacing" = crate::program::MISSING,
                 "g.yGridSpacing" = crate::program::MISSING }
        diagnostics["cells-setting-default", "cells-setting-default"]
    }
}
