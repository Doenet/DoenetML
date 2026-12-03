//! `<collect>`: copies of the components of `componentType` found in
//! `from`, in document order, and `count` how many.

use crate::spec;

spec! {
    collect;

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
}
