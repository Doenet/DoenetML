//! `<functionIterates>`: `numIterates` applications of `function` to
//! `initialValue`, a collection (LISTS-1.3): its iterates are its
//! iterations, read as lists (`iterates`, `allIteratesWithInitial`), by
//! index, or through a `<repeat for>` over either list.

use crate::spec;

spec! {
    function_iterates;

    case "the initial value, then each value the function of the one before" {
        doenet r#"<number name="r">2.5</number>
                  <function name="f" variables="u">$r u (1 - u)</function>
                  <numberInput name="n" value="4"/>
                  <functionIterates name="fi" function="$f" initialValue="0.5" numIterates="$n"/>
                  <repeat name="rp" for="$fi.allIteratesWithInitial" valueName="x" indexName="i">
                    <number name="v">$x[1]</number>
                    <number name="t">$i - 1</number>
                  </repeat>"#;
        // A count a reader enters is an info at load (#5180).
        diagnostics ["cells-setting-default"]
        expect {
            "fi.numItems" = 4, "fi.numItemsWithInitial" = 5, "rp.count" = 5,
            "rp[1].v.value" = 0.5, "rp[2].v.value" = 0.625, "rp[3].v.value" = 0.5859375,
            "rp[4].v.value" = 0.606536865234375, "rp[5].v.value" = 0.5966247408650815,
            "rp[1].t.value" = 0, "rp[5].t.value" = 4,
        }
        request { "n.value" = 6 }
        expect {
            "fi.numItemsWithInitial" = 7, "rp.count" = 7,
            "rp[7].v.value" = 0.5991635437485985,
        }
    }

    case "iterates leave out the initial value" {
        doenet r#"<number name="r">2.5</number>
                  <function name="f" variables="u">$r u (1 - u)</function>
                  <functionIterates name="fi" function="$f" initialValue="0.5" numIterates="4"/>
                  <repeat name="rp" for="$fi.iterates" valueName="x"><number name="v">$x[1]</number></repeat>"#;
        expect { "rp.count" = 4, "rp[1].v.value" = 0.625, "rp[4].v.value" = 0.5966247408650815 }
    }

    // Rounded; one below 0 an error at it, none an error at the tag, each
    // with no iterates (#4299).
    case "numIterates is rounded and at least zero" {
        doenet r#"<function name="f" variables="u">u + 1</function>
                  <functionIterates name="a" function="$f" initialValue="0" numIterates="2.7"/>
                  <functionIterates name="b" function="$f" initialValue="0" numIterates="-1"/>
                  <functionIterates name="c" function="$f" initialValue="0"/>"#;
        diagnostics ["doenet-i0051", "cells-iterates-cannot"]
        expect {
            "a.numItems" = 3, "a.numItemsWithInitial" = 4,
            "b.numItems" = 0, "b.numItemsWithInitial" = 1,
            "c.numItems" = 0, "c.numItemsWithInitial" = 1,
        }
    }

    case "a function of several variables iterates a tuple" {
        doenet r#"<function name="f" variables="a b">(b, a + b)</function>
                  <functionIterates name="fi" function="$f" initialValue="(0, 1)" numIterates="5"/>
                  <repeat name="r" for="$fi.iterates" valueName="x">
                    <number name="a">$x[1]</number><number name="b">$x[2]</number>
                  </repeat>"#;
        expect {
            "r.count" = 5, "r[1].a.value" = 1, "r[1].b.value" = 1,
            "r[4].a.value" = 3, "r[5].a.value" = 5, "r[5].b.value" = 8,
        }
    }

    case "its lists are the iterates' values, with the initial value first in one" {
        doenet r#"<function name="f">2x</function>
                  <numberInput name="n" value="3"/>
                  <functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/>"#;
        diagnostics ["cells-setting-default"]
        expect {
            "fi.iterates" = "2, 4, 8",
            "fi.allIteratesWithInitial" = "1, 2, 4, 8",
            "fi.initialValue" = "1",
            "fi.finalIterate" = "8",
        }
        request { "n.value" = 1 }
        expect { "fi.iterates" = "2", "fi.allIteratesWithInitial" = "1, 2", "fi.finalIterate" = "2" }
        request { "n.value" = 0 }
        expect { "fi.allIteratesWithInitial" = "1", "fi.finalIterate" = "1" }
    }

    case "the iterates of a function of several variables are tuples" {
        doenet r#"<function name="g" variables="u v">(u+1, v*2)</function>
                  <functionIterates name="gi" function="$g" initialValue="(1,1)" numIterates="2"/>"#;
        expect {
            "gi.iterates" = "(2, 2), (3, 4)",
            "gi.allIteratesWithInitial" = "(1, 1), (2, 2), (3, 4)",
            "gi.initialValue" = "(1, 1)",
            "gi.finalIterate" = "(3, 4)",
        }
    }

    case "an index picks an iterate, and a sum of them is a number" {
        doenet r#"<function name="f">2x</function>
                  <functionIterates name="fi" function="$f" initialValue="1" numIterates="3"/>
                  <numberInput name="k" value="2"/>
                  <math name="third">$fi.iterates[3]</math>
                  <math name="kth">$fi.iterates[$k]</math>
                  <math name="second">$fi[2]</math>
                  <math name="first">$fi.allIteratesWithInitial[1]</math>
                  <sum name="s">$fi.iterates</sum>
                  <product name="p">$fi.iterates</product>"#;
        // An index from an input can name nothing: a permanent info (#3949).
        diagnostics["doenet-i0054"]
        expect {
            "third.value" = 8, "kth.value" = 4, "second.value" = 4, "first.value" = 1,
            "s.value" = 14, "p.value" = 64,
        }
        request { "k.value" = 1 }
        expect { "kth.value" = 2 }
    }

    // A pair read by a point that takes as many coordinates as it is
    // given failed the whole load (#4287).
    case "a point of an iterate, in its content, its coords or its extend" {
        doenet r#"<function name="f" variables="u v">(v, u+v)</function>
                  <functionIterates name="fi" function="$f" initialValue="(1,1)" numIterates="2"/>
                  <function name="g" variables="u v w">(v, u+v, w)</function>
                  <functionIterates name="gi" function="$g" initialValue="(1,1,4)" numIterates="2"/>
                  <point name="P">$fi[1]</point><point name="Q" extend="$fi[2]"/>
                  <point name="R" coords="$fi[2]"/><point name="S" extend="$gi[1]"/>
                  <text name="t">$P $Q $R $S</text>"#;
        expect {
            "t.value" = "(1, 2) (2, 3) (2, 3) (1, 2, 4)",
            "P.numDimensions" = 2, "S.numDimensions" = 3,
        }
    }

    case "a typed list of its iterates has one entry per iterate" {
        doenet r#"<function name="f">2x</function>
                  <functionIterates name="fi" function="$f" initialValue="1" numIterates="3"/>
                  <list type="number" name="L">$fi.iterates</list>
                  <list type="number" name="A">$fi.allIteratesWithInitial</list>
                  <list type="math" name="B">$fi</list>"#;
        expect {
            "L.numItems" = 3, "L.text" = "2, 4, 8", "A.numItems" = 4,
            "A.text" = "1, 2, 4, 8", "B.text" = "2, 4, 8",
        }
    }

    // Its iterates are numbers as they always are here, so forceNumeric
    // changes nothing (#2866).
    case "forceNumeric is accepted" {
        doenet r#"<function name="f">2x</function>
                  <functionIterates name="i" function="$f" initialValue="1" numIterates="3" forceNumeric/>
                  <text name="p">$i.iterates</text>"#;
        expect { "p.value" = "2, 4, 8" }
    }

    case "its iterates are its allIterates too" {
        doenet r#"<function name="f">2x</function>
                  <functionIterates name="i" function="$f" initialValue="1" numIterates="3"/>
                  <text name="p">$i.allIterates | $i.allIterates[2]</text>"#;
        expect { "p.value" = "2, 4, 8 | 4" }
    }
}
