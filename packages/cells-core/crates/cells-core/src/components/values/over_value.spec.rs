//! A list over a math value (ADR 0063): its count follows the value, a
//! change of it a rebuild, and each entry is entry `k` of the value read as
//! a list's (`mathlist.test.ts`, `functionTag.test.ts`). A math, and a math
//! input, is one value and one entry, whatever it holds (LISTS-1.7).

use crate::spec;

spec! {
    over_value;

    case "a math input in a list is one entry" {
        doenet r#"<mathInput name="mi" prefill="(1, x, 3)"/>
                  <list name="l">$mi</list>
                  <list name="l2">$mi.value</list>"#;
        expect { "l.numComponents" = 1, "l2.numComponents" = 1 }
    }

    case "a math in a list is one entry" {
        doenet r#"<math name="lm">(1, 2, 3)</math>
                  <list name="one">$lm</list>"#;
        expect { "one.numComponents" = 1 }
    }

    case "a point list over a function's minima" {
        doenet r#"<function name="f">x^4-8x^2+8</function>
                  <list type="point" name="mn" extend="$f.minima"/>
                  <list type="point" name="gmin" extend="$f.globalMinimum"/>
                  <list type="point" name="gmax" extend="$f.globalMaximum"/>
                  <number name="x2" extend="$mn[2].x"/>"#;
        expect {
            "mn.numComponents" = 2, "x2.value" = 2,
            // No greatest value is one blank (VALUES-2.3, #5198).
            "gmin.numComponents" = 1, "gmax.numComponents" = 1,
        }
    }

    case "a list over another list stays a static list" {
        doenet r#"<list name="ml2">1 2 3</list>
                  <list name="l">$ml2</list>"#;
        expect { "l.numComponents" = 3 }
    }

    // ACTIONS-1.4: a list target is set as a whole, each entry through its own
    // inverse when the counts agree (to what an entry reads, too), none
    // when they don't; one entry is one target. A list of its own pieces
    // so set is a list over its value, any count (item 2).
    case "an updateValue sets a list as a whole" {
        doenet r#"<number name="a">1</number>
                  <list name="l" type="number">$a 2 3</list>
                  <list name="m">x, y</list>
                  <list name="src">u+1 v</list>
                  <updateValue name="u1" target="$l" newValue="4 5 6"/>
                  <updateValue name="u2" target="$l" newValue="7 8"/>
                  <updateValue name="u3" target="$m" newValue="$src"/>
                  <updateValue name="u4" target="$l[2]" newValue="9"/>"#;
        diagnostics["cells-action-never-acts"]
        act("u1", "trigger")
        expect { "l.numbers" = [4, 5, 6], "a.value" = 4 }
        act("u3", "trigger")
        expect { "m.expr" = "u + 1, v", "m.numItems" = 2 }
        act("u4", "trigger")
        expect { "l.numbers" = [4, 9, 6] }
    }

    // ACTIONS-1.4: one whose entries come from elsewhere keeps its
    // count.
    case "a list of its own pieces set as a whole takes any count" {
        doenet r#"<list name="l" type="number">1 2 3</list>
                  <updateValue name="u" target="$l" newValue="4 5"/>
                  <number name="a">1</number><list name="fromA" type="number">$a 2</list>
                  <updateValue name="ua" target="$fromA" newValue="7 8 9"/>"#;
        diagnostics["cells-action-never-acts"]
        expect { "l.expr" = "1, 2, 3", "l.numItems" = 3, "l[2].value" = 2 }
        act("u", "trigger")
        expect { "l.expr" = "4, 5", "l.numItems" = 2, "l[2].value" = 5 }
        expect { "a.value" = 1, "fromA.numbers" = [1, 2] }
    }

    // LISTS-1.7.
    case "a list takes the items of a list math input" {
        doenet r#"<mathInput name="src" list prefill="1, x, 3"><label>s</label></mathInput>
                  <list name="ov">$src</list>
                  <math name="second">$src[2]</math>
                  <updateValue name="uo" target="$ov" newValue="c d"/>"#;
        diagnostics["doenet-i0054"]
        expect { "ov.numItems" = 3, "ov.expr" = "1, x, 3", "second.expr" = "x" }
        act("uo", "trigger")
        expect { "ov.numItems" = 2, "ov.expr" = "c, d" }
    }

    // ACTIONS-1.4: written with more pieces, it shows `maxNumber` of them.
    case "a whole write past maxNumber snaps back" {
        doenet r#"<list name="l" type="number" maxNumber="3">1 2 3 4</list>
                  <updateValue name="two" target="$l" newValue="5 6"/>
                  <updateValue name="four" target="$l" newValue="7 8 9 10"/>"#;
        diagnostics["cells-action-never-acts"]
        expect { "l.expr" = "1, 2, 3", "l.numItems" = 3 }
        act("two", "trigger")
        expect { "l.expr" = "5, 6", "l.numItems" = 2 }
    }

    // An extend of a prop, planned before the list settled over the value,
    // reads the prop of the list it settled as: no stop of the core.
    case "an extend of a prop of a list over a value reads the settled list" {
        doenet r#"<mathInput name="mi" prefill="(1,2)"/>
                  <list name="w">$mi.list</list>
                  <number name="n" extend="$w.numItems"/>"#;
        expect { "n.value" = 2 }
        request { "mi.expr" = "(1,2,3)" }
        expect { "n.value" = 3 }
    }
}
