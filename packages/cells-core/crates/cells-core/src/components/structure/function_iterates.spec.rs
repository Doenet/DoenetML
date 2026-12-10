//! `<functionIterates>`: the initial value and `numIterates` applications
//! of `function`, read through a `<repeat for>` over its
//! `allIteratesWithInitial` or its `iterates`.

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
        expect {
            "fi.iterates" = 4, "fi.allIteratesWithInitial" = 5, "rp.count" = 5,
            "rp[1].v.value" = 0.5, "rp[2].v.value" = 0.625, "rp[3].v.value" = 0.5859375,
            "rp[4].v.value" = 0.606536865234375, "rp[5].v.value" = 0.5966247408650815,
            "rp[1].t.value" = 0, "rp[5].t.value" = 4,
        }
        request { "n.value" = 6 }
        expect {
            "fi.allIteratesWithInitial" = 7, "rp.count" = 7,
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

    case "numIterates is floored and at least zero" {
        doenet r#"<function name="f" variables="u">u + 1</function>
                  <functionIterates name="a" function="$f" initialValue="0" numIterates="2.7"/>
                  <functionIterates name="b" function="$f" initialValue="0" numIterates="-1"/>
                  <functionIterates name="c" function="$f" initialValue="0"/>"#;
        expect {
            "a.iterates" = 2, "a.allIteratesWithInitial" = 3,
            "b.iterates" = 0, "b.allIteratesWithInitial" = 1,
            "c.iterates" = 0, "c.allIteratesWithInitial" = 1,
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
}
