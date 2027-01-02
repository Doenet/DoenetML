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
        // A value a reader decides is an info at load (DIAGNOSTICS-2.9).
        diagnostics ["cells-chart-value-from-input"]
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

    // A type that names no chart is an error at the attribute, and the
    // chart has none: a blank type, and a warning (chart.type).
    // No type is an error at the chart, boxing it (DIAGNOSTICS-2.1,
    // #5235); one it does not know is none.
    case "no type is an error, and one it does not know is none" {
        doenet r#"<chart name="c" categories="A B C"><number>4</number><number>9</number><number>2</number></chart>
                  <chart name="d" type="donut"><number>4</number></chart>
                  <text name="t">[$d.type]</text>"#;
        diagnostics["cells-missing-attribute", "cells-bad-keyword"]
        expect { "d.values" = 4, "d.numValues" = 1, "t.value" = "[＿]" }
    }

    // The type is written literally: one written with a reference is an
    // error at the attribute, read as not written, and the type is a blank
    // whatever the text holds (chart.type, TYPES-2.5).
    case "a type written with a reference is an error" {
        doenet r#"<textInput name="ti" prefill="bar"/>
                  <chart name="c" type="$ti" decorative>4 9</chart>
                  <text name="t">[$c.type]</text>"#;
        diagnostics ["doenet-e0090"]
        expect { "t.value" = "[＿]" }
        request { "ti.value" = " Line" }
        expect { "t.value" = "[＿]" }
    }

    // A legend is drawn for a labeled series holding values, unless
    // `legend` is false or the chart has no type (chart.legend).
    case "showLegend" {
        doenet r#"<chart type="bar" name="a" decorative><series><label>2024</label>4</series></chart>
                  <chart type="bar" name="b" decorative><series>4</series><series>9</series></chart>
                  <chart type="bar" name="c" legend="false" decorative><series><label>2024</label>4</series></chart>
                  <chart name="d" type="donut" decorative><series><label>2024</label>4</series></chart>
                  <chart type="bar" name="e" decorative><series><label>x</label></series></chart>
                  <chart type="bar" name="f" decorative>4 5</chart>
                  <chart type="bar" name="g" decorative><series><label> </label>4</series><series><label/>5</series></chart>
                  <text name="t">$a.showLegend $b.showLegend $c.showLegend $d.showLegend $e.showLegend $f.showLegend $g.showLegend</text>"#;
        diagnostics ["cells-bad-keyword"]
        expect { "t.value" = "true false false false false false false" }
    }

    // A pie's legend names its slices, and a series with nothing drawn, or
    // on a box plot, has no entry (chart.legend, #5584).
    case "showLegend says what is drawn" {
        doenet r#"<chart type="pie" name="a" decorative>1 1</chart><chart type="pie" name="b" decorative>0 0</chart>
                  <chart type="pie" name="c" legend="false" decorative>1 1</chart><chart type="pie" name="d" decorative><series>1 2</series></chart>
                  <mathInput name="i"/><chart type="bar" name="e" decorative><series><label>x</label>$i</series></chart>
                  <chart type="box" name="f" decorative><series><label>x</label>1 2 3</series></chart>
                  <chart type="line" name="g" decorative><series x="$i"><label>x</label>4</series></chart>
                  <text name="t">$a.showLegend $b.showLegend $c.showLegend $d.showLegend $e.showLegend $f.showLegend $g.showLegend</text>"#;
        diagnostics ["doenet-w0151"]
        expect { "t.value" = "true false false true false false false" }
        request { "i.value" = 5 }
        expect { "t.value" = "true false false true true false true" }
    }

    // A hidden series, or one in a hidden group, is no series of the
    // chart; a hidden chart keeps its series; a hidden title is no title
    // (chart.series, chart.title).
    case "hidden series and titles" {
        doenet r#"<chart name="c" type="bar" decorative><series name="s1">1 2</series><series name="s2" hide>4 5</series><series name="s3"/></chart>
                  <chart name="d" type="bar" hide decorative><series>4 9</series><series>6 1</series></chart>
                  <chart name="e" type="bar" decorative><series>1 2</series><series/></chart><text name="te">$e.values</text>
                  <chart name="g" type="bar" decorative><series>4 9</series><group hide><series>6 1</series></group></chart>
                  <chart name="h" type="bar" decorative><title hide>Not this</title>4</chart>
                  <chart name="k" type="bar" hide decorative><title>Kept</title>4</chart>
                  <text name="t">$c.numSeries|$c.values|$s2.values|$d.numSeries|$d.values|$g.values|$g.numSeries|[$h.title]|$k.title</text>"#;
        diagnostics []
        expect { "t.value" = "2|1, 2|4, 5|2|4, 9, 6, 1|4, 9|1|[]|Kept", "te.value" = "1, 2" }
    }

    // Its series are drawn in consecutive styles from its own, by place,
    // hidden or not, and one written is kept (chart.series-style).
    case "the series' style numbers" {
        doenet r#"<chart type="bar" name="c" styleNumber="2" decorative><series name="s1">4</series><series name="s2">6</series><series name="s3" styleNumber="6">1</series></chart>
                  <chart type="bar" name="d" decorative><series name="t1">4</series><series name="t2" hide>9</series><series name="t3">2</series></chart>
                  <series name="u">1</series>
                  <text name="t">$s1.styleNumber $s2.styleNumber $s3.styleNumber|$t1.styleNumber $t2.styleNumber $t3.styleNumber|$u.styleNumber</text>"#;
        // At `u`, in no chart (#5090).
        diagnostics["doenet-w0107"]
        expect { "t.value" = "2 3 6|1 2 3|1" }
    }

    // Its axis labels are its properties, as a graph's (chart.axis-labels).
    case "xLabel and yLabel" {
        doenet r#"<chart name="c" type="line" decorative><xLabel>trial</xLabel><yLabel>value</yLabel>1 2</chart>
                  <chart name="d" type="line" decorative>1 2</chart>
                  <text name="t">$c.xLabel|$c.yLabel|$c.values|[$d.xLabel][$d.yLabel]</text>"#;
        expect { "t.value" = "trial|value|1, 2|[][]" }
    }

    // The aspect ratio, the bars' width and the title it is drawn with: as
    // written where the drawing can use it, else the defaults (#2866).
    case "a chart's aspectRatio, barWidth and title" {
        doenet r#"<chart name="a" type="bar" barWidth="0.5" aspectRatio="2"><shortDescription>d</shortDescription><title>Sales</title>4 9 2</chart>
                  <chart name="b" type="bar" barWidth="5" aspectRatio="-1"><shortDescription>d</shortDescription>4</chart>
                  <number name="w">0.3</number><chart name="d" type="bar" barWidth="$w"><shortDescription>d</shortDescription>4</chart>
                  <text name="t">$a.barWidth $a.aspectRatio [$a.title]|$b.barWidth $b.aspectRatio [$b.title]|$d.barWidth</text>"#;
        expect { "t.value" = "0.5 2 [Sales]|0.8 1.5 []|0.3" }
        diagnostics ["cells-bad-attribute-value", "doenet-w0143"]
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

    // What its drawing chooses, as the current core's (#2960): a
    // histogram's cut points and counts, chosen from the data, divided
    // evenly or as written, and the extents of its axes.
    case "a histogram reports its bins" {
        doenet r#"<chart name="a" type="histogram" decorative>1 2 2 3 3 3 4 4 5 8</chart>
                  <chart name="f" type="histogram" bins="5" decorative>1 2 2 3 3 3 4 4 5 8</chart>
                  <chart name="c" type="histogram" bins="0 3 6 9" closed="right" decorative>1 2 2 3 3 3 4 4 5 8</chart>
                  <chart name="b" type="bar" decorative>4 9 2</chart>
                  <text name="t">$a.binEdges|$a.binCounts|$f.binEdges|$c.binEdges|$c.binCounts|[$b.binEdges]</text>
                  <number name="n"><sum>$c.binCounts[1] $c.binCounts[2]</sum></number>"#;
        expect { "t.value" = "0, 2, 4, 6, 8|1, 5, 3, 1|1, 2.4, 3.8, 5.2, 6.6, 8|0, 3, 6, 9|6, 3, 1|[]",
                 "n.value" = 9, "a.xMin" = 0, "a.xMax" = 8, "a.yMin" = 0, "a.yMax" = 6 }
        diagnostics []
    }

    case "the extents of its axes, chosen or asked for" {
        doenet r#"<chart name="b" type="bar" decorative>4 9 2</chart>
                  <chart name="t" type="bar" yMax="20" decorative>4 9 2</chart>
                  <chart name="m" type="bar" yMin="5" decorative>4 9 2</chart>
                  <chart name="s" type="scatter" decorative><series x="1 2 3">4 9 2</series></chart>
                  <chart name="w" type="scatter" xMin="-5" xMax="15" decorative><series x="1 2 3">4 9 2</series></chart>
                  <chart name="x" type="box" decorative><series>52 61 63 68 70</series><series>44 96</series></chart>
                  <chart name="p" type="pie" decorative>1 2</chart>
                  <list type="number" name="xs">1 2 3</list>
                  <chart name="r" type="line" decorative><series x="$xs">4 9 2</series></chart>
                  <chart name="l" type="line" decorative><series>4 9 2</series></chart>
                  <text name="u">[$p.yMin][$l.xMin]</text>"#;
        expect { "b.yMin" = 0, "b.yMax" = 10, "t.yMax" = 20, "m.yMin" = 5, "m.yMax" = 10,
                 "s.xMin" = 0, "s.xMax" = 4, "s.yMin" = 0, "s.yMax" = 10,
                 "w.xMin" = -5, "w.xMax" = 15, "x.yMin" = 40, "x.yMax" = 100,
                 "r.xMin" = 0, "r.xMax" = 4, "l.yMax" = 10, "u.value" = "[＿][＿]" }
        diagnostics ["cells-chart-value-past-bound"]
    }

    // A series a repeat makes gives its `x` as one written does (#2960).
    case "the extents of a line of series a repeat makes" {
        doenet r#"<chart name="r" type="scatter" decorative>
                    <repeat for="1 2" valueName="v"><series x="$v 3">4 9</series></repeat>
                  </chart>
                  <chart name="n" type="line" decorative>
                    <repeatForSequence length="2" valueName="v"><series>$v 1 2</series></repeatForSequence>
                  </chart>
                  <text name="u">[$n.xMin]</text>"#;
        expect { "r.xMin" = 0, "r.xMax" = 4, "r.yMin" = 2, "r.yMax" = 10,
                 "n.yMin" = 0, "n.yMax" = 3, "u.value" = "[＿]" }
        diagnostics []
    }
}
