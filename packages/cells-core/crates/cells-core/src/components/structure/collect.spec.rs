//! `<collect>`: copies of the components of `componentType` found in
//! `from`, in document order, and `count` how many.

use crate::spec;

spec! {
    collect;

    // An index into what a collect gathers may sum references and
    // literals (row 8 of the viewer's core requests).
    case "an index into a collect sums references and literals" {
        doenet r#"<p name="ps"><number>10</number><number>20</number><number>30</number></p>
                  <collect name="c" componentType="number" from="$ps"/>
                  <number name="j">2</number><number name="k">1</number>
                  <number name="a" extend="$c[$j - 1].value"/>
                  <number name="b" extend="$c[$k + 1].value"/>
                  <number name="d" extend="$c[$j + $k].value"/>"#;
        expect { "a.value" = 10, "b.value" = 20, "d.value" = 30 }
    }

    // A math's value copied into a graph is gathered as a math drawn at
    // the origin, whose anchor a math reads as a point (row 68 of the
    // viewer's core requests; the current core's math.cy.js).
    case "a math's value copied into a graph is gathered with an anchor at the origin" {
        doenet r#"<graph><math name="m1">x^2</math><math name="m2" anchor="(3,4)">x^3</math></graph>
                  <graph name="g3">$m1.value $m2.value</graph>
                  <collect componentType="math" from="$g3" name="col2"/>
                  <graph><math name="c" extend="$m1.value"/></graph>
                  <math name="a" extend="$col2[1].anchor"/>
                  <graph name="g2">$m1 $m2</graph>
                  <collect componentType="math" from="$g2" name="col1"/>
                  <math name="a1" extend="$col1[2].anchor"/>"#;
        expect {
            "col2.count" = 2, "col2[1].anchor" = (0, 0), "col2[2].anchor" = (0, 0),
            "c.anchor" = (0, 0), "a.expr" = "(0, 0)", "a1.expr" = "(3, 4)",
        }
    }

    case "only the components of its type" {
        doenet r#"<graph name="g"><point name="A" x="1" y="2"/><circle/><point name="B" x="3" y="4"/></graph>
                  <graph><collect name="c" componentType="point" from="$g"/></graph>"#;
        expect { "c.count" = 2, "c[1].x" = 1, "c[2].x" = 3, "c.A.y" = 2, "c.B.y" = 4 }
    }

    case "nothing of its type: none" {
        doenet r#"<graph name="g"><circle/></graph>
                  <graph><collect name="c" componentType="point" from="$g"/></graph>"#;
        expect { "c.count" = 0 }
    }

    case "through a repeat, following its growth" {
        doenet r#"<numberInput name="n" value="3"/>
                  <graph name="g">
                    <repeatForSequence name="r" length="$n" valueName="v"><point name="p" x="$v" y="1"/></repeatForSequence>
                  </graph>
                  <graph name="g2"><collect name="c" componentType="point" from="$g"/></graph>
                  <number name="second">$c[2].y</number><number name="cnt">$c.count</number>"#;
        diagnostics["cells-parameter-may-empty"]
        expect { "c.count" = 3, "cnt.value" = 3, "second.value" = 1, "c[3].x" = 3 }
        request { "n.value" = 5 }
        expect { "c.count" = 5, "cnt.value" = 5, "c[5].x" = 5 }
    }

    case "a collected copy is its original: a drag of either moves both" {
        doenet r#"<graph name="g"><point name="A" x="1" y="2"/></graph>
                  <graph><collect name="c" componentType="point" from="$g"/></graph>"#;
        request { "A.x" = 3, "A.y" = 4 }
        expect { "c[1].x" = 3, "c[1].y" = 4 }
        request { "c[1].x" = -1, "c[1].y" = 0 }
        expect { "A.x" = -1, "A.y" = 0 }
    }

    case "its count is counted, not state: a request on it is dropped" {
        doenet r#"<graph name="g"><point/><point/></graph>
                  <collect name="c" componentType="point" from="$g"/>
                  <mathInput name="mi" bindValueTo="$c.count"/>"#;
        expect { "c.count" = 2 }
        request { "mi.value" = 9 }
        dropped(1)
        expect { "c.count" = 2 }
    }

    case "an index into it reads the collected component" {
        doenet r#"<group name="g"><number>10</number><number>20</number></group>
                  <collect name="c" from="$g" componentType="number"/>
                  <number name="n">$c[2] + 1</number>"#;
        expect { "c.count" = 2, "n.value" = 21 }
    }

    // A paragraph is gathered with what it holds (CORE-REQUESTS 89, #3846):
    // each copy shows its original's text, and they are counted.
    case "paragraphs are gathered with what they hold" {
        doenet r#"<section name="sec"><p name="a">A <number>1</number></p><p name="b">B <number>2</number></p></section>
                  <collect name="ps" componentType="p" from="$sec"/>
                  <text name="t">$ps[2].text|$ps.numItems</text>"#;
        expect { "t.value" = "B 2|2" }
    }

    // An answer in a gathered paragraph is scored once, where it is
    // written: its copy is it.
    case "an answer in a gathered paragraph counts once" {
        doenet r#"<document name="d"><section name="sec"><p><mathInput name="m"/><answer name="a" response="$m">1</answer></p></section>
                  <answer name="b">2</answer><collect name="ps" componentType="p" from="$sec"/></document>"#;
        expect { "d.creditAchieved" = 0 }
        request { "m.expr" = "1" }
        act("a", "submitAnswer")
        expect { "d.creditAchieved" = 0.5 }
    }

    // A name inside a gathered paragraph is its original's of that name,
    // in whichever item the index names (CORE-REQUESTS 89).
    case "a name inside a gathered paragraph, by any index" {
        doenet r#"<group name="grp"><p name="a">A <number name="n1">1</number></p><p name="b">B <number name="n1">2</number></p></group>
                  <collect name="ps" componentType="p" from="$grp"/><mathInput name="ind" prefill="2"/>
                  <number name="x">$ps[$ind].n1</number><number name="y">$ps[1].n1.value</number><text name="z">$ps[2].n1</text>"#;
        expect { "x.value" = 2, "y.value" = 1, "z.value" = "2" }
        diagnostics["doenet-i0054"]
        request { "ind.expr" = "1" }
        expect { "x.value" = 1 }
    }

    // A name the gathered items give components of different types reads
    // as no one type: refused, not read as the first's.
    case "a name of different types in the gathered items is refused" {
        doenet r#"<group name="grp"><p name="a"><number name="n1">1</number></p><p name="b"><text name="n1">t</text></p></group>
                  <collect name="ps" componentType="p" from="$grp"/><number name="x">$ps[1].n1</number>"#;
        diagnostics["cells-unsupported"]
    }
}
