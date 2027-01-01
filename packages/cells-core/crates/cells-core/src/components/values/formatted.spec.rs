//! `<integer>` and `<intComma>` (`integer.test.ts`, `mathdisplay.test.ts`
//! "add commas to large integers"): an integer rounds its value, half
//! toward positive infinity, and writes a request rounded; an intComma is
//! its children's text with the number it begins with grouped, as the
//! current core's `IntComma.js`.

use crate::spec;

spec! {
    formatted;

    // Its text, LaTeX and math, as a `<number>`'s.
    case "an integer's text, latex and math" {
        doenet r#"<integer name="i">2.6</integer>
                  <p name="p">$i.text|$i.latex|$i.math</p>"#;
        expect { "p.text" = "3|3|3" }
    }

    case "an integer rounds its children, and a copy has its value" {
        doenet r#"<integer extend="$int1" name="int2"/>
                  <integer name="int1">1.2+1.1</integer>
                  <integer name="half">-6.5</integer>"#;
        expect { "int1.value" = 2, "int2.value" = 2, "half.value" = -6 }
    }

    case "an integer of something that is no number is NaN" {
        doenet r#"<integer name="int1">x+1</integer>"#;
        expect { "int1.value" = f64::NAN }
    }

    case "an integer follows what it refers to, rounded" {
        doenet r#"<numberInput name="k" value="9.5"><label>k</label></numberInput>
                  <integer name="n">$k</integer>"#;
        expect { "n.value" = 10 }
        request { "k.value" = -6.5 }
        expect { "n.value" = -6 }
    }

    case "a request on an integer writes the asked value rounded" {
        doenet r#"<integer name="n">5</integer>
                  <mathInput name="mi" bindValueTo="$n"><label>m</label></mathInput>"#;
        expect { "n.value" = 5 }
        request { "mi.value" = -6.5 }
        expect { "n.value" = -6 }
        request { "mi.value" = 9.5 }
        expect { "n.value" = 10 }
    }

    case "an intComma groups its number, literal or referred to" {
        doenet r#"<intComma name="a">25236501.35</intComma>
                  <number name="n">1234567</number>
                  <intComma name="b">$n</intComma>
                  <intComma name="c" extend="$b"/>"#;
        expect { "a.value" = "25,236,501.35", "b.value" = "1,234,567", "c.value" = "1,234,567" }
    }

    // A text: the number it begins with grouped, the rest as written, its
    // words, characters and number a `<text>`'s, as the current core's.
    case "an intComma is a text with its leading number grouped" {
        doenet r#"<intComma name="a">1234567 89</intComma><intComma name="b">not a number</intComma>
                  <intComma name="c">007</intComma>
                  <text name="o">$a.text|$b|$c|$a.numWords|$a.numCharacters|$a.numListItems|$a.number</text>"#;
        expect { "o.value" = "1,234,567 89|not a number|007|2|12|3|109876463" }
    }

    // An integer's value before rounding when it isn't a number, a
    // boolean in it 1 or 0, and its typesetting, as a `<number>`'s (#2866).
    case "an integer's valueOnNaN, convertBoolean and renderAsMath" {
        doenet r#"<integer name="a" valueOnNaN="7">0/0</integer><integer name="d" valueOnNaN="2.6">x</integer>
                  <boolean name="bb">true</boolean><integer name="e" convertBoolean>$bb</integer><integer name="c" renderAsMath>3</integer>
                  <text name="t">$a|$d|$e|$c.renderAsMath</text>"#;
        expect { "t.value" = "7|3|1|true" }
        diagnostics []
    }
}
