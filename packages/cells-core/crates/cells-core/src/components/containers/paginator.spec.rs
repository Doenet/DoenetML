//! `<paginator>` and `<paginatorControls>`: one page shown at a time, its
//! state turned only by `setPage`.

use crate::spec;

spec! {
    paginator;

    // The current core's paginator test, "Multiple sections in paginator":
    // every page's answers count, whichever page shows.
    case "turns its pages, and every page's answers count" {
        doenet r#"<document name="doc"><paginatorControls paginator="$pgn" name="pcontrols" />
                  <paginator name="pgn">
                    <section name="section1">
                      <title name="title1">Page 1</title>
                      <p>What is 1+1? <mathInput name="mi1"/><answer name="answer1" response="$mi1">2</answer></p>
                    </section>
                    <section name="section2">
                      <p>What is your name? <textInput name="name"><label>n</label></textInput></p>
                    </section>
                    <section name="section3">
                      <p>What is x+x? <mathInput name="mi2"/><answer name="answer2" response="$mi2">2x</answer></p>
                    </section>
                  </paginator>
                  <p>Page <number extend="$pgn.currentPage" name="pageNum" />
                  of <number extend="$pgn.numPages" name="numPages" /></p>
                  <p>What is 2+2? <mathInput name="mi4"/><answer name="answer4" response="$mi4">4</answer></p>
                  <number extend="$doc.creditAchieved" name="ca" /></document>"#;
        expect {
            "pgn.numPages" = 3, "pgn.currentPage" = 1,
            "pcontrols.numPages" = 3, "pcontrols.currentPage" = 1,
            "pageNum.value" = 1, "numPages.value" = 3, "ca.value" = 0,
        }
        request { "mi4.expr" = "4" }
        act("answer4", "submitAnswer")
        expect { "ca.value" = 1.0 / 3.0 }
        act("pgn", "setPage", [2])
        expect { "pgn.currentPage" = 2, "pcontrols.currentPage" = 2, "pageNum.value" = 2 }
        // An answer on a page not shown is submitted and counts.
        request { "mi1.expr" = "2" }
        act("answer1", "submitAnswer")
        expect { "ca.value" = 2.0 / 3.0 }
        // The controls turn the paginator's page.
        act("pcontrols", "setPage", [3])
        expect { "pgn.currentPage" = 3, "pcontrols.currentPage" = 3 }
        act("pgn", "setPage", [1])
        expect { "pgn.currentPage" = 1 }
    }

    case "a page past either end is the last or the first, and no whole number none" {
        doenet r#"<paginator name="pgn"><p>one</p><p>two</p><p>three</p></paginator>"#;
        act("pgn", "setPage", [9])
        expect { "pgn.currentPage" = 3 }
        act("pgn", "setPage", [-2])
        expect { "pgn.currentPage" = 1 }
        act("pgn", "setPage", [2.5])
        expect { "pgn.currentPage" = 1 }
        act("pgn", "setPage")
        expect { "pgn.currentPage" = 1 }
    }

    case "the first page is initialPage, held to its pages" {
        doenet r#"<paginator name="a" initialPage="2"><p>one</p><p>two</p></paginator>
                  <paginator name="b" initialPage="7"><p>one</p><p>two</p></paginator>
                  <paginator name="c" initialPage="0"><p>one</p><p>two</p></paginator>
                  <paginator name="d" initialPage="1.5"><p>one</p><p>two</p></paginator>"#;
        expect {
            "a.currentPage" = 2, "b.currentPage" = 2, "c.currentPage" = 1, "d.currentPage" = 1,
        }
    }

    // Deviation: the current core takes a change of `currentPage` from
    // `setPage` alone; here an input bound to it turns the page too, held
    // to the pages as `setPage` holds it (`tests/inverse_context.rs`).
    case "an input bound to the page turns it, held to the pages" {
        doenet r#"<paginator name="pgn"><p>one</p><p>two</p></paginator>
                  <mathInput name="mi" bindValueTo="$pgn.currentPage"/>"#;
        request { "mi.value" = 2 }
        expect { "pgn.currentPage" = 2 }
        request { "mi.value" = 5 }
        expect { "pgn.currentPage" = 2 }
        request { "mi.value" = -1 }
        expect { "pgn.currentPage" = 1 }
    }

    case "a button calls setPage with its number" {
        doenet r#"<paginator name="pgn"><p>one</p><p>two</p><p>three</p></paginator>
                  <number name="pageNum" extend="$pgn.currentPage"/>
                  <callAction name="next" actionName="setPage" target="$pgn" number="$pageNum + 1"><label>next</label></callAction>
                  <callAction name="prev" actionName="setPage" target="$pgn" number="$pageNum - 1"><label>prev</label></callAction>"#;
        act("next", "trigger")
        expect { "pgn.currentPage" = 2 }
        act("next", "trigger")
        act("next", "trigger")
        expect { "pgn.currentPage" = 3 }
        act("prev", "trigger")
        expect { "pgn.currentPage" = 2 }
    }

    // The current core's "Paginator controls can handle bad paginator
    // attribute".
    // Naming something else is an error at the attribute (DIAGNOSTICS-2.8,
    // #5557), and they turn one page of one.
    case "controls naming no paginator show one page of one" {
        doenet r#"<paginatorControls paginator="$section1" name="pcontrols" />
                  <section name="section1"><p>hi</p></section>"#;
        diagnostics["cells-bad-attribute-value"]
        expect { "pcontrols.currentPage" = 1, "pcontrols.numPages" = 1 }
        act("pcontrols", "setPage", [2])
        expect { "pcontrols.currentPage" = 1 }
    }

    case "refused: a repeat among its pages" {
        doenet r#"<paginator name="pgn"><repeatForSequence from="1" to="2"><p>p</p></repeatForSequence></paginator>"#;
        diagnostics["cells-unsupported"]
    }

    // Its labels as written, else the current core's words, and whether
    // its own `disabled` disables it (#2866).
    case "its labels and disabledDirectly" {
        doenet r#"<paginator name="pg"><p>a</p><p>b</p></paginator>
                  <paginatorControls name="c" paginator="$pg" nextLabel="Onward" disabled/><paginatorControls name="d" paginator="$pg"/>
                  <text name="t">$c.previousLabel|$c.nextLabel|$c.pageLabel|$c.disabledDirectly|$d.disabledDirectly</text>"#;
        expect { "t.value" = "Previous|Onward|Page|true|false" }
        diagnostics []
    }
}
