//! `<chart>`: the data scenarios of the current core's
//! `test/prefigure/chart.test.ts` and `chart-pie.test.ts`.

use crate::spec;

spec! {
    chart;

    case "its values are its children, whatever its type" {
        doenet r#"<chart name="c" type="bar">4 9 2</chart>
                  <chart name="p" type=" Pie "><number>4</number>0<math>3+3</math></chart>
                  <numberInput name="n" value="5"><label>n</label></numberInput>
                  <chart name="r" type="line">1 $n</chart>"#;
        expect { "c.values" = [4, 9, 2], "c.numValues" = 3, "c.numSeries" = 1, "c.type" = "bar",
                 "p.values" = [4, 0, 6], "p.type" = "pie", "r.values" = [1, 5] }
        request { "n.value" = 7 }
        expect { "r.values" = [1, 7] }
    }

    case "no type, or one it does not know, is none" {
        doenet r#"<chart name="c" categories="A B C"><number>4</number><number>9</number><number>2</number></chart>
                  <chart name="d" type="donut"><number>4</number></chart>"#;
        diagnostics["cells-chart-no-type", "cells-chart-no-type"]
        expect { "c.values" = [4, 9, 2], "d.values" = 4, "d.numValues" = 1, "c.type" = "", "d.type" = "" }
    }
}
