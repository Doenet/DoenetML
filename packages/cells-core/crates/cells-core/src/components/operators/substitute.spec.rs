//! `<substitute>` (`substitute.test.ts`): what it holds with a match
//! replaced, in a math or a text.

use crate::spec;

spec! {
    substitute;

    case "in a math, everywhere, nested" {
        doenet r#"<substitute name="one" match="x" replacement="b">alpha+x^2</substitute>
                  <substitute name="two" type="math" match="x" replacement="b">
                    <substitute type="math" match="alpha" replacement="d"><math>x^2+alpha + x/alpha</math></substitute>
                  </substitute>"#;
        expect { "one.expr" = "α + b^2", "two.expr" = "b^2 + d + b/d" }
    }

    // What isn't one symbol is an error at it (substitute.math, #5420).
    case "a match that is a number is an error" {
        doenet r#"<substitute match="1" replacement="2">x+1</substitute>"#;
        diagnostics["cells-bad-attribute-value"]
    }

    case "simplify, and parameters that follow values" {
        doenet r#"<substitute name="s" match="x" replacement="y" simplify>x+y</substitute>
                  <substitute name="n" match="x" replacement="y">x+y</substitute>
                  <mathInput name="original" prefill="y+x^2"/>
                  <mathInput name="m" prefill="x"/>
                  <mathInput name="r" prefill="b"/>
                  <substitute name="d" match="$m" replacement="$r">$original</substitute>"#;
        diagnostics["cells-setting-default", "cells-setting-default"]
        expect { "s.expr" = "2 y", "n.expr" = "y + y", "d.expr" = "y + b^2" }
        request { "original.expr" = "q/x" }
        expect { "d.expr" = "q/b" }
        request { "m.expr" = "c" }
        expect { "d.expr" = "q/x" }
        request { "m.expr" = "q", "r.expr" = "m^2" }
        expect { "d.expr" = "m^2/x" }
    }

    // substitute.missing (#5361).
    case "without a match or a replacement, an error" {
        doenet r#"<substitute name="s" match="x" simplify>x+1+1</substitute>
                  <substitute name="t" type="text" replacement="y">x+1</substitute>
                  <substitute name="u">x+1</substitute>"#;
        diagnostics["cells-missing-attribute", "cells-missing-attribute", "cells-missing-attribute"]
    }

    // An empty input's blank is a replacement (VALUES-2.3), at load as after
    // an entry is taken back.
    case "a blank replacement takes the match's place" {
        doenet r#"<mathInput name="mi"/><substitute name="s" match="c" replacement="$mi">a+b=c</substitute>
                  <text name="t">$s</text>"#;
        diagnostics["cells-setting-default"]
        expect { "t.value" = "a + b = ＿" }
        request { "mi.expr" = "d" }
        expect { "t.value" = "a + b = d" }
        request { "mi.expr" = "" }
        expect { "t.value" = "a + b = ＿" }
    }

    case "a request writes the math back" {
        doenet r#"<mathInput name="orig" prefill="x+y"/>
                  <substitute name="s" match="x" replacement="z">$orig</substitute>
                  <mathInput name="orig2" prefill="x+y"/>
                  <substitute name="bad" match="x" replacement="y">$orig2</substitute>
                  <mathInput name="mi" bindValueTo="$s"/>
                  <mathInput name="mb" bindValueTo="$bad"/>"#;
        expect { "s.expr" = "z + y" }
        request { "mi.expr" = "2 z" }
        expect { "orig.expr" = "2 x", "s.expr" = "2 z" }
        request { "mi.expr" = "x + z" }
        dropped(1)
        expect { "orig.expr" = "2 x" }
        request { "mb.expr" = "y" }
        dropped(1)
        expect { "orig2.expr" = "x + y" }
    }

    case "in a text, by each setting" {
        doenet r#"<substitute name="one" type="text" match="Be" replacement="cHe">Big banana BerAtes brown bErry.</substitute>
                  <substitute name="mc" type="text" match="Be" replacement="cHe" matchCase>Big banana BerAtes brown bErry.</substitute>
                  <substitute name="pc" type="text" match="Be" replacement="cHe" preserveCase>Big banana BerAtes brown bErry.</substitute>
                  <substitute name="ww" type="text" match="a" replacement="the" matchWholeWord>a banana, a cat</substitute>
                  <substitute name="up" type="TEXT" match="x" replacement="y">xz</substitute>"#;
        expect {
            "one.value" = "Big banana cHerAtes brown cHerry.",
            "mc.value" = "Big banana cHerAtes brown bErry.",
            "pc.value" = "Big banana CHerAtes brown cHerry.",
            "ww.value" = "the banana, the cat",
            "up.value" = "yz"
        }
    }

    case "its settings follow what a reference names" {
        doenet r#"<booleanInput name="b"/><booleanInput name="w"/>
                  <substitute name="s" type="text" match="z" replacement="q" preserveCase="$b">Zoe z</substitute>
                  <substitute name="mc" type="text" match="z" replacement="q" matchCase="$b">Zoe z</substitute>
                  <substitute name="ww" type="text" match="z" replacement="q" matchWholeWord="$w">z zz</substitute>
                  <text name="read">$s.preserveCase $mc.matchCase $ww.matchWholeWord</text>
                  <substitute name="m" match="x" replacement="q" preserveCase="$b">x+1</substitute>"#;
        expect {
            "s.value" = "qoe q", "mc.value" = "qoe q", "ww.value" = "q qq",
            "read.value" = "false false false", "m.expr" = "q + 1"
        }
        request { "b.value" = 1 }
        expect {
            "s.value" = "Qoe q", "mc.value" = "Zoe q", "ww.value" = "q qq",
            "read.value" = "true true false"
        }
        request { "w.value" = 1 }
        expect { "ww.value" = "q zz", "s.value" = "Qoe q" }
        request { "b.value" = 0 }
        expect { "s.value" = "qoe q", "mc.value" = "qoe q" }
    }

    case "a text that follows a value" {
        doenet r#"<textInput name="ti" prefill="hello there"/>
                  <textInput name="m" prefill="e"/>
                  <substitute name="s" type="text" match="$m" replacement="a">$ti</substitute>"#;
        diagnostics["cells-setting-default"]
        expect { "s.value" = "hallo thara" }
        request { "ti.value" = "bee", "m.value" = "b" }
        expect { "s.value" = "aee" }
    }

    case "a type it does not take is math" {
        doenet r#"<substitute name="s" type="banana" match="x" replacement="y">x+1</substitute>"#;
        expect { "s.expr" = "y + 1" }
        diagnostics["cells-bad-keyword"]
    }

    // How a text substitute matches: a math one replaces the symbol as it
    // is, so they change nothing there, as in the current core.
    case "a math one takes matchCase, matchWholeWord and preserveCase and changes nothing" {
        doenet r#"<substitute name="s" match="X" replacement="b" matchCase matchWholeWord preserveCase>X+x</substitute>
                  <text name="p">$s.matchCase</text>"#;
        expect { "s.expr" = "b + x", "p.value" = "true" }
    }

    // A copy or an extend that names no type is of its referent's, through
    // another such copy too.
    case "a copy or an extend of a text one is of text" {
        doenet r#"<substitute name="s" type="text" match="a" replacement="b">cat</substitute>
                  <substitute name="e" extend="$s"/><substitute name="c" copy="$s"/>
                  <substitute name="ee" extend="$e"/>"#;
        expect { "s.value" = "cbt", "e.value" = "cbt", "c.value" = "cbt", "ee.value" = "cbt" }
    }
}
