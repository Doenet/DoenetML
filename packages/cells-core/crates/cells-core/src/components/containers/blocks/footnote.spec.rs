//! `<footnote>`: a marker in the text whose content is built like any
//! other's; its document-wide number is counted when read (ADR 0044,
//! `tests/counters.rs`).

use crate::spec;

spec! {
    footnote;

    case "a value in a footnote follows its source" {
        doenet r#"<numberInput name="n" value="1"/>
                  <p>A claim.<footnote>See page <number name="page">$n + 10</number>.</footnote></p>"#;
        expect { "page.value" = 11 }
        request { "n.value" = 4 }
        expect { "page.value" = 14 }
    }

    // Its marker, its number among the document's footnotes, as text;
    // through a repeat.
    case "a footnote's footnoteTag is its number" {
        doenet r#"<p>a<footnote name="f1">one</footnote> b<footnote name="f2">two</footnote></p>
                  <repeatForSequence length="2"><footnote>x</footnote></repeatForSequence><footnote name="f3">t</footnote>
                  <text name="x">$f1.footnoteTag $f2.footnoteTag $f3.footnoteTag</text>"#;
        expect { "x.value" = "1 2 5" }
        diagnostics []
    }
}
