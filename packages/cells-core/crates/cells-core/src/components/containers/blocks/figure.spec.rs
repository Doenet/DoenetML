//! `<figure>`: its content and caption. It takes no place among the
//! divisions (`sectioning.test.ts`, "figures and tables are numbered in
//! their own sequence"); its own number, shared with the tables, is counted
//! when read (ADR 0044, `tests/counters.rs`), unless `number` is off.

use crate::spec;

spec! {
    figure;

    case "a figure takes no place among the divisions" {
        doenet r#"<section name="a"/>
                  <figure><caption>A graph</caption><graph name="g" xMin="-2"/></figure>
                  <section name="b"/>"#;
        expect { "a.number" = 1, "b.number" = 2, "g.xmin" = -2 }
    }

    case "a figure with no caption" {
        doenet r#"<figure suppressFigureNameInCaption><p><number name="n">7</number></p></figure>"#;
        expect { "n.value" = 7 }
    }

    case "number is a flag, on unless given" {
        doenet r#"<figure name="a"/><figure name="b" number="false"/>"#;
        expect { "a.numbered" = 1, "b.numbered" = 0 }
    }

    case "its number and its name count the figures and tables before it, apart from the unnumbered" {
        doenet r#"<figure name="a"/><table name="t"/><figure name="b" number="false"/><figure name="c"/>
                  <p>$a.figureName $t.tableName $b.figureName $c.figureEnumeration</p>"#;
        expect {
            "a.figureName" = "Figure 1", "a.figureEnumeration" = "1",
            "t.tableName" = "Table 2", "t.tableEnumeration" = "2",
            "b.figureName" = "Figure",
            "c.figureName" = "Figure 3", "c.figureEnumeration" = "3",
        }
    }

    case "number is an attribute, no property" {
        doenet r#"<figure name="f"/><p>$f.number</p>"#;
        diagnostics["cells-unknown-prop"]
    }

    // An extend of a figure is a figure of its own in the count (#3001).
    case "an extend of a figure takes a number of its own" {
        doenet r#"<figure name="f"><p>x</p></figure><figure name="g" extend="$f"/>
                  <text name="a">$f.figureName|$g.figureName</text>"#;
        expect { "a.value" = "Figure 1|Figure 2" }
    }

    // Its caption's text, read back; blank with none.
    case "a figure's caption is its caption's text" {
        doenet r#"<figure name="a"><caption>Two <em>cats</em></caption></figure><figure name="b"/>
                  <text name="x">[$a.caption|$b.caption]</text>"#;
        expect { "x.value" = "[Two cats|]" }
        diagnostics []
    }
}
