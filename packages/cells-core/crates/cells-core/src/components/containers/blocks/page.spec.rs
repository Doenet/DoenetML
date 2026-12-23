//! `<page>`: both numbering sequences pass through it (`page.test.ts`).

use crate::spec;

spec! {
    page;

    case "sections on pages are numbered as if written beside each other" {
        doenet r#"<page><section name="a"><p>a</p></section></page>
                  <page><section name="b"><p>b</p></section></page>
                  <section name="c"><subsection name="d"/><page><subsection name="e"/></page></section>"#;
        expect {
            "a.number" = 1, "b.number" = 2, "c.number" = 3,
            "a.sectionNumber" = "1", "b.sectionNumber" = "2", "c.sectionNumber" = "3",
            "d.sectionNumber" = "3.1", "e.sectionNumber" = "3.2",
        }
    }

    case "the parts of a problem are numbered through a page" {
        doenet r#"<problem name="p"><part name="a"/><page><part name="b"/></page><part name="c"/></problem>"#;
        expect {
            "a.number" = 1, "b.number" = 2, "c.number" = 3,
            "a.sectionNumber" = "1", "b.sectionNumber" = "2", "c.sectionNumber" = "3",
            "b.title" = "Part 2",
        }
    }

    case "an answer on a page counts toward its problem" {
        doenet r#"<problem name="p"><page><p>Type x: <answer>x</answer></p></page></problem>"#;
        expect { "p.aggregateScores" = 1, "p.creditAchieved" = 0 }
    }

    case "problems each on a page in a problems are its list items" {
        doenet r#"<problems name="ps">
                    <page name="p1"><problem name="a"><p>a</p></problem></page>
                    <page name="p2"><problem name="b"><p>b</p></problem></page>
                    <page name="p3"><problem name="c"><p>c</p></problem></page>
                  </problems>"#;
        expect { "a.sectionNumber" = "1", "b.sectionNumber" = "2", "c.sectionNumber" = "3" }
    }

    case "problems beside a page continue its numbering" {
        doenet r#"<problems>
                    <problem name="a"><p>a</p></problem>
                    <page>
                      <problem name="b"><p>b</p></problem>
                      <problem name="c"><p>c</p></problem>
                    </page>
                    <problem name="d"><p>d</p></problem>
                  </problems>"#;
        expect {
            "a.sectionNumber" = "1", "b.sectionNumber" = "2",
            "c.sectionNumber" = "3", "d.sectionNumber" = "4",
        }
    }

    case "a page outside a list does not make its problems list items" {
        doenet r#"<section name="s"><page name="p"><problem name="a"><p>a</p></problem></page></section>"#;
        expect { "a.sectionNumber" = "1" }
    }

    case "a section is scored on the answers inside a page" {
        doenet r#"<mathInput name="m1"/><mathInput name="m2"/>
                  <problems name="ps" aggregateScores>
                    <page><problem name="a"><p><answer name="ans1" response="$m1">1</answer></p></problem></page>
                    <page><problem name="b"><p><answer name="ans2" response="$m2">2</answer></p></problem></page>
                  </problems>"#;
        request { "m1.expr" = "1" }
        act("ans1", "submitAnswer")
        expect { "ps.creditAchieved" = 0.5 }
    }

    // Its asList is its parent's, else false, as the current core's.
    case "a page's asList is its parent's" {
        doenet r#"<problems><page name="a"><problem/></page></problems><section><page name="b"/></section>
                  <page name="c"/><text name="t">$a.asList $b.asList $c.asList</text>"#;
        expect { "t.value" = "true false false" }
    }
}
