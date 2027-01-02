//! `<cell>` of a row: its alignment, borders and span are presentation, as
//! written (ADR 0089), its alignment and borders following a reference
//! (#4032); what it holds computes and inverts as anywhere else. Its content reads as text, math
//! and a number, its `prefill` when it holds nothing, and `inHeader` says
//! whether its row is a header.

use crate::spec;

spec! {
    cell;

    case "its layout attributes are presentation" {
        doenet r#"<tabular>
                    <row><cell hAlign="center" bottomBorder="minor" endBorder="major" colSpan="2"><number name="a">1</number></cell></row>
                    <row><cell><number name="b">$a+1</number></cell><cell><number name="c">$b+1</number></cell></row>
                  </tabular>"#;
        expect { "a.value" = 1, "b.value" = 2, "c.value" = 3 }
    }

    case "an input in a cell" {
        doenet r#"<tabular><row>
                    <cell><mathInput name="m" prefill="x"><label>m</label></mathInput></cell>
                    <cell><math name="d">2$m</math></cell>
                  </row></tabular>"#;
        expect { "d.expr" = "2 x" }
        request { "m.expr" = "y" }
        expect { "d.expr" = "2 y" }
    }

    // ATTRIBUTES-1.2, #4032: one that is no word it takes is read as not
    // written.
    case "a reference in its alignment is read, and followed" {
        doenet r#"<textInput name="a" prefill="end"><label>a</label></textInput><tabular><row><cell name="s" hAlign="$a">B</cell></row></tabular><p>$s.hAlign</p>"#;
        expect { "s.hAlign" = "end" }
        request { "a.value" = " Center " }
        expect { "s.hAlign" = "center" }
        request { "a.value" = "left" }
        expect { "s.hAlign" = "start" }
        diagnostics["cells-setting-default"]
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<tabular><row><cell rowSpan="2">B</cell></row></tabular><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["doenet-e0004"]
    }

    case "its content as text, and whether its row is a header" {
        doenet r#"<tabular>
                    <row header><cell name="c1">A</cell></row>
                    <row><cell name="c3">B</cell></row>
                  </tabular>
                  <text name="t">$c1.text</text>
                  <boolean name="h1">$c1.inHeader</boolean>
                  <boolean name="h3">$c3.inHeader</boolean>"#;
        expect { "t.value" = "A", "h1.value" = 1, "h3.value" = 0 }
    }

    case "its one element child's value as math and as a number" {
        doenet r#"<tabular><row><cell name="c1"><math>pi/4</math></cell></row></tabular>
                  <number name="n">$c1.number</number>"#;
        expect { "n.value" = std::f64::consts::FRAC_PI_4 }
    }

    case "its text read as math" {
        doenet r#"<tabular><row><cell name="c1">3/4</cell></row></tabular>
                  <number name="n">$c1.number</number>"#;
        expect { "n.value" = 0.75 }
    }

    case "an empty cell reads its prefill" {
        doenet r#"<spreadsheet><row><cell name="c1" prefill="7"/></row></spreadsheet>
                  <text name="t">$c1.text</text><number name="n">$c1.number</number>"#;
        expect { "t.value" = "7", "n.value" = 7 }
    }

    // A change to its `math` or `text` changes what it holds: its text, or
    // the math it is made of, unless it is fixed (PROPERTIES-1.2, #4026).
    case "a change to its math or its text reaches what it holds" {
        doenet r#"<tabular><row><cell name="c"><math name="m">3</math></cell><cell name="d">5</cell>
                    <cell name="e" fixed>7</cell><cell name="f">a</cell></row></tabular>
                  <mathInput name="mi" bindValueTo="$c.math"><label>a</label></mathInput>
                  <mathInput name="mj" bindValueTo="$d.math"><label>b</label></mathInput>
                  <mathInput name="mk" bindValueTo="$e.math"><label>c</label></mathInput>
                  <textInput name="ti" bindValueTo="$f.text"><label>d</label></textInput>
                  <number name="n">$d.number</number>"#;
        diagnostics["cells-request-lands-nowhere"]
        expect { "mi.expr" = "3", "mj.expr" = "5", "n.value" = 5 }
        request { "mi.expr" = "4" }
        expect { "mi.expr" = "4", "m.value" = 4 }
        request { "mj.expr" = "x+1" }
        expect { "d.text" = "x + 1", "mj.expr" = "x + 1" }
        request { "ti.value" = "b" }
        expect { "f.text" = "b" }
        request { "mk.expr" = "8" }
        dropped(1)
        expect { "mk.expr" = "7" }
    }

    // It is the math as written, until a change (#4026).
    case "a cell's math is the exact math it holds, and takes a change" {
        doenet r#"<number name="n">3</number>
                  <tabular><row><cell name="c"><math name="m">pi/4</math></cell><cell name="d">$n+1</cell></row></tabular>
                  <mathInput name="mi" bindValueTo="$c.math"><label>a</label></mathInput>
                  <mathInput name="mj" bindValueTo="$d.math"><label>b</label></mathInput>
                  <number name="k">$d.number</number>"#;
        expect { "c.math" = "π/4", "mi.expr" = "π/4", "d.math" = "3 + 1" }
        request { "mj.expr" = "8" }
        expect { "n.value" = 7, "k.value" = 8 }
        request { "mi.expr" = "2" }
        expect { "m.value" = 2, "c.math" = "2" }
    }
}
