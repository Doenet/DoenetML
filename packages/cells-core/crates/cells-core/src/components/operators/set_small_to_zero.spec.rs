//! `<setSmallToZero>`: a magnitude below the threshold is 0.

use crate::spec;

spec! {
    set_small_to_zero;

    case "below the default threshold, and above it" {
        doenet r#"<setSmallToZero name="a">0.000000000000001</setSmallToZero>
                  <setSmallToZero name="b">0.0000000000001</setSmallToZero>
                  <setSmallToZero name="c">-3</setSmallToZero>"#;
        expect { "a.value" = 0, "b.value" = 1e-13, "c.value" = -3, "a.threshold" = 1e-14 }
    }

    case "a threshold of its own" {
        doenet r#"<setSmallToZero name="a" threshold="0.1">-0.05</setSmallToZero>
                  <setSmallToZero name="b" threshold="0.1">0.2</setSmallToZero>"#;
        expect { "a.value" = 0, "b.value" = 0.2 }
    }

    case "a request writes the asked value, a small one as 0" {
        doenet r#"<number name="n">5</number>
                  <setSmallToZero name="s" threshold="0.01">$n</setSmallToZero>
                  <mathInput name="mi" bindValueTo="$s"><label>m</label></mathInput>"#;
        request { "mi.value" = 2 }
        expect { "n.value" = 2, "s.value" = 2 }
        request { "mi.value" = 0.001 }
        expect { "n.value" = 0, "s.value" = 0 }
    }

    // A term that becomes 0 is dropped (`setSmallToZero.threshold`, #5248).
    case "over math: each number in it so treated" {
        doenet r#"<setSmallToZero name="a">0.0000000000000001 x + y</setSmallToZero>
                  <setSmallToZero name="b" threshold="0.01">0.001 x + 2</setSmallToZero>
                  <setSmallToZero name="c" threshold="0.1">x - 0.05 y/3 + 3</setSmallToZero>
                  <setSmallToZero name="d" threshold="0.1">0.05 x</setSmallToZero>
                  <setSmallToZero name="e" threshold="0.1">(0.05 x, 2(0.05 x + 0.05) + y)</setSmallToZero>"#;
        expect {
            "a.expr" = "y", "b.expr" = "2", "c.expr" = "x + 3", "d.expr" = "0",
            "e.expr" = "(0, y)",
        }
    }
}
