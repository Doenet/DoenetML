//! `<p>`: a paragraph, whose one prop is `hide`, planned as a display
//! setting is (ADR 0071).

use crate::spec;

spec! {
    p;

    case "hide is a flag, not given unless written" {
        doenet r#"<p name="a">shown</p><p name="b" hide>hidden</p><p name="c" hide="false">shown</p>"#;
        expect { "a.hide" = f64::NAN, "b.hide" = 1, "c.hide" = 0 }
    }

    case "hide given by a reference follows it" {
        doenet r#"<booleanInput name="h"><label>hide</label></booleanInput>
                  <p name="p" hide="$h">Now you see me.</p>"#;
        expect { "p.hide" = 0 }
        request { "h.value" = 1 }
        expect { "p.hide" = 1 }
        request { "h.value" = 0 }
        expect { "p.hide" = 0 }
    }

    case "a value in a paragraph follows its source" {
        doenet r#"<p><numberInput name="k" value="2"><label>k</label></numberInput></p>
                  <p name="p">Twice k is <number name="d">2$k</number>.</p>"#;
        expect { "d.value" = 4 }
        request { "k.value" = 5 }
        expect { "d.value" = 10 }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<p name="p" fixAxes><number name="b">2</number></p><number name="c">3</number>"#;
        expect { "c.value" = 3, "b.value" = 2 }
        diagnostics["cells-unsupported-attribute"]
    }

    case "its text is its content's, as it shows, a hidden child left out" {
        doenet r#"<p name="a">Hello <em>there</em>, <number>3</number><nbsp/>x</p>
                  <p name="b">a<text hide>b</text><text>c</text></p>
                  <p name="c" hide>a<text>b</text><text hide>x</text></p>
                  <p>$a.text $b.text $c.text</p>"#;
        expect { "a.text" = "Hello there, 3\u{a0}x", "b.text" = "ac", "c.text" = "ab" }
    }

    case "a group written in it shows its content, a hidden child left out" {
        doenet r#"<p name="a">x <group><number>1</number> <text hide>h</text> z</group> y</p>
                  <p name="b">x <group hide><number>1</number></group> y</p>
                  <p>$a.text $b.text</p>"#;
        expect { "a.text" = "x 1  z y", "b.text" = "x  y" }
    }

    // LISTS-1.1, PLACEMENT-1.1.
    case "a group with asList has commas, one by reference is its content" {
        doenet r#"<p name="a"><group asList><number>1</number><number>2</number></group></p>
                  <group name="g"><text>b</text><text>c</text></group><p name="b">a$g</p>
                  <p>$a.text $b.text</p>"#;
        expect { "a.text" = "1, 2", "b.text" = "abc" }
        diagnostics["doenet-w0108"]
    }

    case "a text only a build knows is not made, with a warning" {
        doenet r#"<p name="a"><repeatForSequence length="2" valueName="v"><repeatForSequence length="2" valueName="w">$v$w.</repeatForSequence></repeatForSequence></p><p>$a.text</p>"#;
        diagnostics["cells-unsupported"]
    }

    case "a group by reference is its content" {
        doenet r#"<group name="g"><text>b</text><text>c</text></group><p name="a">a$g</p><p name="t">$a.text</p>"#;
        expect { "a.text" = "abc" }
    }
}
