//! `<label>`: its children as a group's, and its text as a value (ADR
//! 0075; `tests/label_references.rs` reads the text through `$P.label`,
//! as the specs read no strings).

use crate::spec;

spec! {
    label;

    case "a label holds its children, as a group does" {
        doenet r#"<numberInput name="n" value="3"><label>count</label></numberInput>
                  <label name="l">Q is <number name="k">$n + 1</number></label>"#;
        expect { "k.value" = 4 }
        request { "n.value" = 4 }
        expect { "k.value" = 5 }
    }

    // Its text and its LaTeX: an `<m>`'s math as text, and as written
    // (#4614).
    case "its text writes its math as text, its latex as LaTeX" {
        doenet r#"<label name="l">Hello <em>B</em> <m>x^2</m></label>
                  <text name="t">$l.text|$l.latex</text>"#;
        expect { "t.value" = "Hello B x²|Hello B x^2" }
        diagnostics []
    }

    // A label of text takes a change to its text or LaTeX as its value.
    case "a label of text takes a change to its text or latex" {
        doenet r#"<label name="l">Hello</label>
                  <textInput name="t" bindValueTo="$l.text"/><textInput name="x" bindValueTo="$l.latex"/>
                  <text name="s">$l</text>"#;
        expect { "s.value" = "Hello" }
        request { "t.value" = "B" }
        expect { "s.value" = "B" }
        request { "x.value" = "C" }
        expect { "s.value" = "C" }
        diagnostics []
    }

    // A label of one math: its text and LaTeX are the math's. A change
    // written to them does not reach the math yet (#4614).
    case "a label of one math reads its text and latex" {
        doenet r#"<label name="l"><math name="m">x^2</math></label>
                  <text name="s">$l.text|$l.latex</text>"#;
        expect { "s.value" = "x²|x^{2}" }
        diagnostics []
    }

    // Whether its text holds LaTeX, as the view draws it: a label's and
    // an axis label's (#2866).
    case "whether it holds latex" {
        doenet r#"<label name="a">Hello <m>x</m></label><label name="b">Hi</label>
                  <graph decorative><xLabel name="x">t <m>x</m></xLabel><yLabel name="y">y</yLabel></graph>
                  <text name="t">$a.hasLatex $b.hasLatex $x.hasLatex $y.hasLatex</text>"#;
        expect { "t.value" = "true false true false" }
        diagnostics []
    }

    // An axis label's text as LaTeX, as a label's (#2866).
    case "an axis label's latex" {
        doenet r#"<label name="a">t <m>x</m></label>
                  <graph decorative><xLabel name="x">t <m>x</m></xLabel><yLabel name="y">y</yLabel></graph>
                  <text name="t">$a.latex|$x.latex|$y.latex</text>"#;
        expect { "t.value" = "t x|t x|y" }
        diagnostics []
    }

    // A `for` naming what takes no label from it is a warning at the
    // label (#4128): an answer with its inputs written in it, anything
    // but an input or an answer, or more than one component; in a graph
    // it is ignored. An answer that makes its own input takes it.
    case "a label for an answer with its inputs written in it is a warning" {
        doenet r#"<p><label for="$a">Speed</label></p><answer name="a"><mathInput/><award>x</award></answer>"#;
        diagnostics["doenet-w0024"]
    }

    case "a label for what is no input or answer, or for two, is a warning" {
        doenet r#"<p name="t">Hello</p><p><label for="$t">A</label></p>
                  <textInput name="i"><shortDescription>i</shortDescription></textInput><textInput name="j"><shortDescription>j</shortDescription></textInput><p><label for="$i $j">B</label></p>"#;
        diagnostics["doenet-w0026", "doenet-w0022"]
    }

    case "a label with for in a graph is a warning" {
        doenet r#"<textInput name="i"><shortDescription>i</shortDescription></textInput><graph decorative><label for="$i">C</label><point>(1,2)<label for="$i">D</label></point></graph>"#;
        diagnostics["doenet-w0021", "doenet-w0021"]
    }

    case "a label for an answer making its input, or for an input, is no warning" {
        doenet r#"<p><label for="$a">Speed</label></p><answer name="a">x</answer><p><label for="$mi">S</label></p><mathInput name="mi"/>"#;
        diagnostics[]
    }
}
