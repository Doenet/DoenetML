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

    // A title, a description or a label is no value; `<series>` children
    // are its series, its values theirs one after another, and values
    // beside them are not drawn (CORE-REQUESTS row 199).
    case "a title is no value, and series are series" {
        doenet r#"<chart name="c" type="bar" categories="a b c" decorative><title>x</title><label>l</label>3 5 2</chart>
                  <chart name="s" type="bar" decorative><series>3 5 2</series><series>1 2 3</series></chart>
                  <chart name="w" type="bar" decorative><series>3 5</series>7</chart>"#;
        diagnostics ["doenet-w0147"]
        expect { "c.values" = [3, 5, 2], "c.numValues" = 3, "c.value1" = 3, "c.numSeries" = 1,
                 "s.values" = [3, 5, 2, 1, 2, 3], "s.numValues" = 6, "s.numSeries" = 2,
                 "w.values" = [3, 5], "w.numSeries" = 1 }
    }

    case "no type, or one it does not know, is none" {
        doenet r#"<chart name="c" categories="A B C"><number>4</number><number>9</number><number>2</number></chart>
                  <chart name="d" type="donut"><number>4</number></chart>"#;
        diagnostics["cells-chart-no-type", "cells-chart-no-type"]
        expect { "c.values" = [4, 9, 2], "d.values" = 4, "d.numValues" = 1, "c.type" = "", "d.type" = "" }
    }

    // The aspect ratio, the bars' width and the title it is drawn with: as
    // written where the drawing can use it, else the defaults (#2866).
    case "a chart's aspectRatio, barWidth and title" {
        doenet r#"<chart name="a" type="bar" barWidth="0.5" aspectRatio="2"><shortDescription>d</shortDescription><title>Sales</title>4 9 2</chart>
                  <chart name="b" type="bar" barWidth="5" aspectRatio="-1"><shortDescription>d</shortDescription>4</chart>
                  <number name="w">0.3</number><chart name="d" type="bar" barWidth="$w"><shortDescription>d</shortDescription>4</chart>
                  <text name="t">$a.barWidth $a.aspectRatio [$a.title]|$b.barWidth $b.aspectRatio [$b.title]|$d.barWidth</text>"#;
        expect { "t.value" = "0.5 2 [Sales]|0.8 1.5 []|0.3" }
        diagnostics ["doenet-w0143"]
    }

    // Its size and width as a graph's, its short description, and the
    // drawing's settings read back as written (#2866).
    case "a chart's size, width and short description read back" {
        doenet r#"<chart name="c" type="bar" width="300px" showBorder="false" horizontalAlign="left"><shortDescription>sales</shortDescription>1 2</chart>
                  <chart name="d" type="bar" decorative>1 2</chart>
                  <text name="t">$c.size $c.width $c.shortDescription $c.showBorder $c.horizontalAlign</text>
                  <text name="u">$d.size $d.width [$d.shortDescription]</text>"#;
        expect { "t.value" = "small 255 sales false left", "u.value" = "medium 425 []" }
        diagnostics []
    }

    // Its categories, as the current core's: those written, then each
    // position's number, as many as its values; none on a histogram. Its
    // bins and axis extents are read by the drawing alone (#2866).
    case "a chart's categories" {
        doenet r#"<chart name="a" type="bar" categories="North South" yMax="20"><shortDescription>d</shortDescription>4 9 2</chart>
                  <chart name="b" type="pie" decorative>1 2</chart>
                  <chart name="h" type="histogram" bins="3" xMin="0" xMax="9" yMin="0" decorative>1 2 5 8</chart>
                  <text name="t">$a.categories|$b.categories|[$h.categories]</text>"#;
        expect { "t.value" = "North, South, 3|1, 2|[]" }
        diagnostics []
    }
}
