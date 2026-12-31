//! `<group>`: its children, rendered where it is, named through it
//! (`$g.k`); with `rendered`, a conditional content of one case.

use crate::spec;

spec! {
    group;

    case "its children are named through it" {
        doenet r#"<group name="g"><number name="k">7</number><point name="P" x="1" y="2"/></group>
                  <number name="m">$g.k + 1</number>"#;
        expect { "g.k.value" = 7, "m.value" = 8, "g.P.x" = 1 }
    }

    case "rendered is a condition: the children while it holds" {
        doenet r#"<booleanInput name="b"/>
                  <group name="g" rendered="$b"><number name="k">7</number></group>"#;
        expect { "g.choice" = 0 }
        request { "b.value" = 1 }
        expect { "g.choice" = 1, "g.k.value" = 7 }
        request { "b.value" = 0 }
        expect { "g.choice" = 0 }
    }

    // `displayWithCommas` was `asList`, still read with a deprecation
    // warning, and ignored beside the new name (LISTS-1.1, #2957).
    case "asList is displayWithCommas, deprecated" {
        doenet r#"<p><group asList><text>a</text><text>b</text></group></p>"#;
        diagnostics["doenet-w0108"]
    }

    case "asList beside displayWithCommas is ignored" {
        doenet r#"<p><group displayWithCommas asList="false"><text>a</text><text>b</text></group></p>"#;
        diagnostics["doenet-w0109"]
    }

    // A group holding only a reference stands for what it names
    // (LISTS-2.4, #3853): its count, an index and a name inside it read
    // there; a setting of the group's own stays its own.
    case "a group holding one reference stands for what it names" {
        doenet r#"<graph name="gp" decorative><point>(1,2)</point><point>(3,4)</point></graph>
                  <collect name="c" from="$gp" componentType="point"/>
                  <sort name="so"><number>3</number><number>1</number><number>2</number></sort>
                  <list name="pl"><point name="P">(1,2)</point><point>(3,4)</point></list>
                  <group name="gc">$c</group>
                  <group name="gs">$so</group>
                  <group name="g">$pl</group>
                  <text name="t">$gc.numItems $gs.numItems $gs[1] $g.P.x $gs.fixed</text>"#;
        expect { "t.value" = "2 3 1 1 false" }
        diagnostics[]
    }

    // A group extending an iteration by a literal index copies its
    // content, and reads its value and index and the names inside it
    // (REFERENCES-1.10, #3811); by an index a reader changes it is
    // refused, as a whole component is not read through a cell.
    case "a group extending an iteration copies it and reads its value and index" {
        doenet r#"<repeatForSequence from="5" to="7" valueName="v" indexName="i" name="r"><number name="n">$v+$i</number></repeatForSequence>
                  <p name="p"><group extend="$r[3]" name="g"/></p>
                  <text name="t">$g.v $g.i $g.n</text>"#;
        expect { "t.value" = "7 3 10" }
        diagnostics[]
    }

    case "a group extending an iteration by an index a reader changes follows it" {
        doenet r#"<mathInput name="k" prefill="2" labelIsName/><repeatForSequence from="5" to="7" valueName="v" name="r"><number>$v</number></repeatForSequence>
                  <group extend="$r[$k]" name="h"/>"#;
        diagnostics["doenet-i0054"]
    }

    // It stands for the reference it holds (LISTS-2.4, #3714).
    case "a value made from a group of one reference is made from what that names" {
        doenet r#"<setup><point name="P">(3,4)</point><group name="g">$P.x</group><group name="h">$g</group></setup>
                  <math name="m" extend="$g"/>
                  <section><number name="n" extend="$h"/></section>
                  <text name="t">$m</text>"#;
        diagnostics[]
        expect { "t.value" = "3", "n.value" = 3 }
        request { "P.x" = 5 }
        expect { "t.value" = "5", "n.value" = 5 }
    }
}
