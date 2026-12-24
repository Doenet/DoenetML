//! `<interval>`: a math whose tuples and arrays of two are intervals (ADR
//! 0041, decision 8). What it holds is checked in `tests/shapes.rs`.

use crate::spec;

spec! {
    interval;

    case "(a, b) is the open interval, [a, b] the closed one" {
        doenet r#"<interval name="o">(1, 2)</interval>
                  <interval name="c">[1, 2]</interval>
                  <boolean name="b1">$o = (1, 2)</boolean>
                  <boolean name="b2">$c = [1, 2]</boolean>
                  <boolean name="b3">$o = $c</boolean>"#;
        expect { "b1.value" = 1, "b2.value" = 1, "b3.value" = 0 }
    }

    case "an end may be a reference" {
        doenet r#"<number name="n">3</number>
                  <interval name="i">($n, 5]</interval>
                  <boolean name="b">$i = (3, 5]</boolean>"#;
        expect { "b.value" = 1 }
    }

    // A set's text, LaTeX, number and shape, read back as a math's
    // (#2866).
    case "a set's text, latex and shape read back as a math's" {
        doenet r#"<interval name="i">(1,2]</interval><subsetOfReals name="s">(4,5] union {7}</subsetOfReals>
                  <text name="a">$i.text|$i.latex|$i.isNumber|$i.numDimensions|$i.numRows|$i.createIntervals</text>
                  <text name="b">$s.text|$s.isNumeric</text>"#;
        expect {
            "a.value" = "(1, 2]|\\left( 1, 2 \\right]|false|1|1|true",
            "b.value" = "(4, 5] ∪ {7}|false",
        }
        diagnostics []
    }

    // How a value drawn as math is typeset, as written, else inline
    // (#2866): an interval's, a matrix's, an electron configuration's.
    case "renderMode on the values drawn as math" {
        doenet r#"<interval name="a" renderMode="display">(1,2)</interval><matrix name="m"><row>1 2</row></matrix>
                  <electronConfiguration name="e" renderMode="display">1s^2</electronConfiguration>
                  <text name="t">$a.renderMode|$m.renderMode|$e.renderMode</text>"#;
        expect { "t.value" = "display|inline|display" }
        diagnostics []
    }

    // Whether a set's value is compared in any order (#2866): as written
    // on an interval or a subset of the reals, else not given, as a
    // `<math>`'s; a matrix's never, as the current core's.
    case "unordered on an interval, a subset of the reals and a matrix" {
        doenet r#"<interval name="i" unordered>(1,2)</interval><interval name="j">(1,2)</interval>
                  <subsetOfReals name="s" unordered>(4,5]</subsetOfReals><subsetOfReals name="r">(4,5]</subsetOfReals>
                  <matrix name="m"><row>1 2</row></matrix>
                  <text name="t">$m.unordered</text>"#;
        expect {
            "i.unordered" = 1, "j.unordered" = f64::NAN,
            "s.unordered" = 1, "r.unordered" = f64::NAN,
            "t.value" = "false",
        }
        diagnostics []
    }
}
