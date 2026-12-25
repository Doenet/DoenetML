//! `<displayDoenetML>`: the DoenetML of its children, as text
//! (`displayDoenetML.test.ts`).

use crate::spec;

spec! {
    display_doenetml;

    case "its children's source, the indent their lines share taken off" {
        doenet r#"<pre><displayDoenetML name="d">
                    <p>A graph of a point</p>

                    <graph>
                      <point name="P">(3,4)</point>
                    </graph>

                    A string by itself! $f
                  </displayDoenetML></pre>"#;
        expect { "d.value" = "<p>A graph of a point</p>\n\n<graph>\n  <point name=\"P\">(3,4)</point>\n</graph>\n\nA string by itself! $f" }
    }

    case "a line of its own is the line" {
        doenet r#"<p><displayDoenetML name="d"><text>hi</text></displayDoenetML></p>
                  <p><displayDoenetML name="e">String with no space.</displayDoenetML></p>
                  <p><displayDoenetML name="f">$f</displayDoenetML></p>"#;
        expect { "d.value" = "<text>hi</text>", "e.value" = "String with no space.", "f.value" = "$f" }
    }

    case "it is the source as written: quotes, spaces, comments and an entity" {
        doenet r#"<p><displayDoenetML name="d"><p  a='1'>x &lt; y</p ><!-- why --><graph></graph> é𝑥<point/></displayDoenetML></p>
                  <displayDoenetML name="e" extend="$d"/>"#;
        expect {
            "d.value" = "<p  a='1'>x &lt; y</p ><!-- why --><graph></graph> é𝑥<point/>",
            "e.value" = "<p  a='1'>x &lt; y</p ><!-- why --><graph></graph> é𝑥<point/>",
        }
    }

    case "invalid markup in it is shown as written, with no error" {
        doenet r#"<p><displayDoenetML name="d"><p>mismatched</div></displayDoenetML>
                  <displayDoenetML name="e">a &amp; b <c</displayDoenetML></p>"#;
        expect { "d.value" = "<p>mismatched</div>", "e.value" = "a &amp; b <c" }
        diagnostics[]
    }

    case "what it shows is never made: no lint, no unread attribute" {
        doenet r#"<p><displayDoenetML name="d"><graph><point name="P" foo="bar"/></graph><mathInput/></displayDoenetML></p>"#;
        expect { "d.value" = "<graph><point name=\"P\" foo=\"bar\"/></graph><mathInput/>" }
    }

    case "an extend shows the same" {
        doenet r#"<p><displayDoenetML name="d"><em>x</em></displayDoenetML></p>
                  <p><displayDoenetML name="e" extend="$d"/></p>
                  <text name="t">$d</text>"#;
        expect { "e.value" = "<em>x</em>", "t.value" = "<em>x</em>" }
    }
}
