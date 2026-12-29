//! `<parsons>`: the blocks a student arranges into its solution column, its
//! grade, and what it ignores, as the current core's `parsons.test.ts`.

use crate::spec;

/// The missing value (ADR 0046).
const M: f64 = crate::program::MISSING;

spec! {
    parsons;

    case "selection sort: an arrangement, its correctness and its answer's credit" {
        doenet r#"<parsons name="sel" shuffle="false">
  <block indent="0">new_arr gets an empty array</block>
  <block indent="0">for i = 0,...,n-1:</block>
  <block indent="1">min_index gets the index of minimum value in arr</block>
  <anyOrder>
    <block indent="1">append arr[min_index] to new_arr</block>
    <block indent="1">remove arr[min_index] from arr</block>
  </anyOrder>
  <block indent="0">copy items in new_arr to arr</block>
  <block distractor>swap arr[min_index] and arr[i]</block>
  <block distractor>min_index gets the index of minimum value at or after i</block>
</parsons>
<answer name="ans"><award><when>$sel.correct</when></award></answer>"#;
        expect {
            "sel.numBlocks" = 8, "sel.numBlocksNeeded" = 6, "sel.indentationGraded" = 1,
            "sel.numBlocksInSolution" = 0, "sel.correct" = 0, "sel.partialCredit" = 0,
            "sel.solutionTooShort" = 1, "sel.solutionTooLong" = 0, "sel.maxIndent" = 2,
            "sel.initialOrder" = [1, 2, 3, 4, 5, 6, 7, 8],
            "sel.solutionOrder" = [M, M, M, M, M, M, M, M],
        }
        // Correct, with the `<anyOrder>` pair swapped.
        act("sel", "updateArrangement", [1, 2, 3, 5, 4, 6, 0, 0, 1, 1, 1, 0])
        expect {
            "sel.solutionOrder" = [1.0, 2.0, 3.0, 5.0, 4.0, 6.0, M, M],
            "sel.solutionIndents" = [0.0, 0.0, 1.0, 1.0, 1.0, 0.0, M, M],
            "sel.numBlocksInSolution" = 6, "sel.correct" = 1, "sel.partialCredit" = 1,
            "sel.solutionTooShort" = 0, "sel.valueChanged" = 1,
        }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 1 }
        // At a wrong indent.
        act("sel", "updateArrangement", [1, 2, 3, 5, 4, 6, 0, 0, 0, 1, 1, 0])
        expect { "sel.correct" = 0, "sel.partialCredit" = 5.5 / 6.0 }
        act("ans", "submitAnswer")
        expect { "ans.credit" = 0 }
        // A run of five in order, one out of place.
        act("sel", "updateArrangement", [2, 3, 4, 5, 6, 1, 0, 1, 1, 1, 0, 0])
        expect { "sel.partialCredit" = 5.0 / 6.0 }
        // An `<anyOrder>` split by another block.
        act("sel", "updateArrangement", [1, 2, 4, 3, 5, 6, 0, 0, 1, 1, 1, 0])
        expect { "sel.correct" = 0, "sel.partialCredit" = 5.0 / 6.0 }
        // A distractor takes a block off.
        act("sel", "updateArrangement", [1, 2, 3, 7, 4, 5, 6, 0, 0, 1, 0, 1, 1, 0])
        expect {
            "sel.correct" = 0, "sel.partialCredit" = 5.0 / 6.0,
            "sel.numBlocksInSolution" = 7, "sel.solutionTooLong" = 1,
        }
        // Reversed: an `<anyOrder>` pair counts together.
        act("sel", "updateArrangement", [6, 5, 4, 3, 2, 1, 0, 1, 1, 1, 0, 0])
        expect { "sel.partialCredit" = 2.0 / 6.0 }
        act("sel", "updateArrangement", [7, 8, 0, 0])
        expect { "sel.partialCredit" = 0 }
    }

    case "partial credit gives its answer partial credit" {
        doenet r#"<parsons name="p" shuffle="false">
  <block>a</block><block>b</block><block>c</block>
</parsons>
<answer name="ans"><award credit="$p.partialCredit"><when>true</when></award></answer>"#;
        act("p", "updateArrangement", [1, 2, 0, 0])
        act("ans", "submitAnswer")
        expect { "p.partialCredit" = 2.0 / 3.0, "ans.credit" = 2.0 / 3.0 }
        act("p", "updateArrangement", [1, 2, 3, 0, 0, 0])
        act("ans", "submitAnswer")
        expect { "ans.credit" = 1 }
    }

    case "an arrangement that is not one is ignored" {
        doenet r#"<parsons name="p" shuffle="false">
  <block indent="0">a</block><block indent="1">b</block><block>c</block>
</parsons>"#;
        act("p", "updateArrangement", [1, 2, 0, 0])
        // A block twice, one out of range, rows and indents of different
        // lengths, an indent not finite, too many rows.
        act("p", "updateArrangement", [1, 1, 0, 0])
        act("p", "updateArrangement", [1, 9, 0, 0])
        act("p", "updateArrangement", [1, 2, 0])
        act("p", "updateArrangement", [1, 2, 0, f64::INFINITY])
        act("p", "updateArrangement", [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
        expect { "p.solutionOrder" = [1.0, 2.0, M], "p.solutionIndents" = [0.0, 0.0, M] }
    }

    case "indents are rounded and held from 0 to maxIndent" {
        doenet r#"<parsons name="p" shuffle="false">
  <block indent="0">a</block><block indent="1">b</block>
</parsons>"#;
        expect { "p.maxIndent" = 2 }
        act("p", "updateArrangement", [1, 2, 10, -3])
        expect { "p.solutionIndents" = [2.0, 0.0] }
        act("p", "updateArrangement", [2, 1, 0.6, 0.4])
        expect { "p.solutionIndents" = [1.0, 0.0], "p.solutionOrder" = [2.0, 1.0] }
    }

    // Rounded, 0 for no indenting (#5244); a negative one an error, read
    // as not written: one more than the largest indent (#5234).
    case "maxIndent given is rounded, 0 is none, and a negative one is not written" {
        doenet r#"<parsons name="p" maxIndent="4" shuffle="false"><block>a</block><block>b</block></parsons>
<parsons name="q" maxIndent="0" shuffle="false"><block>a</block><block>b</block></parsons>
<parsons name="r" maxIndent="2.5" shuffle="false"><block>a</block><block>b</block></parsons>
<parsons name="s" maxIndent="-1" shuffle="false"><block>a</block><block>b</block></parsons>"#;
        diagnostics["cells-bad-attribute-value"]
        expect { "p.maxIndent" = 4, "q.maxIndent" = 0, "r.maxIndent" = 3, "s.maxIndent" = 1 }
    }

    case "an indent past maxIndent is an error at it, read as 0" {
        doenet r#"<parsons name="p" maxIndent="1" shuffle="false"><block>o</block><block name="b" indent="2">q</block></parsons>"#;
        diagnostics["doenet-w0257"]
        expect { "b.indent" = 0 }
    }

    case "order only when no block gives an indent" {
        doenet r#"<parsons name="tea" shuffle="false">
  <block>Boil water</block>
  <block>Put tea bag in cup</block>
  <block>Pour water</block>
  <block distractor>Freeze cup</block>
</parsons>"#;
        expect { "tea.indentationGraded" = 0, "tea.initialOrder" = [1, 2, 3, 4] }
        act("tea", "updateArrangement", [1, 2, 3, 0, 1, 0])
        expect { "tea.correct" = 1 }
    }

    case "empty rows are kept as gaps between rows and ignored by the grade" {
        doenet r#"<parsons name="p" shuffle="false">
  <block name="a" indent="0">a</block><block name="b" indent="1">b</block><block name="c">c</block>
</parsons>"#;
        // Trailing empty rows are dropped.
        act("p", "updateArrangement", [0, 1, 0, 0, 2, 3, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0])
        expect {
            "a.solutionRow" = 2, "b.solutionRow" = 5, "c.solutionRow" = 6,
            "b.solutionIndent" = 1,
            "p.solutionOrder" = [1, 2, 3], "p.solutionIndents" = [0, 1, 0],
            "p.numBlocksInSolution" = 3, "p.correct" = 1,
        }
        act("p", "updateArrangement", [])
        expect { "a.solutionRow" = 0, "p.numBlocksInSolution" = 0, "p.correct" = 0 }
    }

    case "horizontal: indentation is not graded" {
        doenet r#"<parsons name="h" layout="horizontal" horizontalAlign="CENTER" shuffle="false">
  <block>a</block>
  <block indent="1">b</block>
</parsons>
<parsons name="v" shuffle="false"><block>a</block><block>b</block></parsons>"#;
        diagnostics["doenet-w0260"]
        act("h", "updateArrangement", [1, 2, 0, 0])
        expect {
            "h.layout" = "horizontal", "h.horizontalAlign" = "center",
            "h.indentationGraded" = 0, "h.correct" = 1,
            "v.layout" = "vertical", "v.horizontalAlign" = "left",
        }
    }

    case "a disabled problem ignores an arrangement" {
        doenet r#"<parsons name="p" disabled shuffle="false"><block>a</block><block>b</block></parsons>"#;
        act("p", "updateArrangement", [1, 2, 0, 0])
        expect { "p.numBlocksInSolution" = 0, "p.disabled" = 1 }
    }

    case "a block's text, indent and distractor" {
        doenet r#"<parsons shuffle="false"><block name="a" indent="1.4">x = <number>3</number></block><block name="b" distractor>y</block><block>z</block></parsons>"#;
        expect {
            "a.text" = "x = 3", "a.indent" = 1, "a.distractor" = 0,
            "b.distractor" = 1, "b.indent" = 0,
        }
    }

    case "no solution block" {
        doenet r#"<parsons><block distractor>a</block></parsons>"#;
        diagnostics["doenet-w0255"]
    }

    case "a distractor in an anyOrder" {
        doenet r#"<parsons><block>a</block><anyOrder><block>b</block><block distractor>c</block></anyOrder></parsons>"#;
        diagnostics["doenet-w0256"]
    }

    case "nested anyOrder" {
        doenet r#"<parsons><block>a</block><anyOrder><block>b</block><block>e</block><anyOrder><block>c</block><block>d</block></anyOrder></anyOrder></parsons>"#;
        diagnostics["doenet-w0258"]
    }

    case "a block outside a parsons" {
        doenet r#"<p><block>a</block></p>"#;
        diagnostics["doenet-w0259"]
    }

    case "an anyOrder of one block" {
        doenet r#"<parsons><block>a</block><block>b</block><anyOrder><block>c</block></anyOrder></parsons>"#;
        diagnostics["doenet-w0262"]
    }

    case "one solution block" {
        doenet r#"<parsons><block>a</block><block distractor>b</block></parsons>"#;
        diagnostics["doenet-w0263"]
    }

    case "an empty block" {
        doenet r#"<parsons><block>a</block><block></block><block>c</block></parsons>"#;
        diagnostics["doenet-w0264"]
    }

    case "the most blocks, shuffled and their indentation graded" {
        doenet r#"<boolean name="off">false</boolean><parsons name="p" maxIndent="3" disabled="$off"><block indent="1">b1</block><block indent="0">b2</block><block indent="1">b3</block><block indent="0">b4</block><block indent="1">b5</block><block indent="0">b6</block><block indent="1">b7</block><block indent="0">b8</block><block indent="1">b9</block><block indent="0">b10</block><block indent="1">b11</block><block indent="0">b12</block><block indent="1">b13</block><block indent="0">b14</block><block indent="1">b15</block><block indent="0">b16</block><block indent="1">b17</block><block indent="0">b18</block><block indent="1">b19</block><block indent="0">b20</block><block indent="1">b21</block><block indent="0">b22</block><block indent="1">b23</block><block indent="0">b24</block><block indent="1">b25</block><block indent="0">b26</block><block indent="1">b27</block><block indent="0">b28</block><block indent="1">b29</block><block indent="0">b30</block><block indent="1">b31</block><block indent="0">b32</block></parsons>"#;
        expect { "p.numBlocks" = 32, "p.indentationGraded" = 1 }
        act("p", "updateArrangement", [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0])
        expect { "p.correct" = 1 }
    }

    case "one block more than it holds" {
        doenet r#"<parsons name="p"><block indent="1">b1</block><block indent="0">b2</block><block indent="1">b3</block><block indent="0">b4</block><block indent="1">b5</block><block indent="0">b6</block><block indent="1">b7</block><block indent="0">b8</block><block indent="1">b9</block><block indent="0">b10</block><block indent="1">b11</block><block indent="0">b12</block><block indent="1">b13</block><block indent="0">b14</block><block indent="1">b15</block><block indent="0">b16</block><block indent="1">b17</block><block indent="0">b18</block><block indent="1">b19</block><block indent="0">b20</block><block indent="1">b21</block><block indent="0">b22</block><block indent="1">b23</block><block indent="0">b24</block><block indent="1">b25</block><block indent="0">b26</block><block indent="1">b27</block><block indent="0">b28</block><block indent="1">b29</block><block indent="0">b30</block><block indent="1">b31</block><block indent="0">b32</block><block indent="1">b33</block></parsons>"#;
        diagnostics["cells-unsupported"]
    }

    // A repeat's blocks are blocks of the problem, written out as if the
    // author had, in an `<anyOrder>` too (#4925).
    case "blocks a repeat makes" {
        doenet r#"<parsons name="p" shuffle="false"><repeatForSequence from="1" to="3" valueName="v"><block>$v</block></repeatForSequence></parsons>"#;
        expect { "p.numBlocks" = 3, "p.numBlocksNeeded" = 3 }
        act("p", "updateArrangement", [1, 2, 3, 0, 0, 0])
        expect { "p.correct" = 1 }
        act("p", "updateArrangement", [2, 1, 3, 0, 0, 0])
        expect { "p.correct" = 0 }
    }

    case "blocks a repeat makes in an anyOrder" {
        doenet r#"<parsons name="p" shuffle="false"><block>a</block><anyOrder><repeat for="x y" type="text" valueName="v"><block>$v</block></repeat></anyOrder><block>z</block></parsons>"#;
        expect { "p.numBlocks" = 4, "p.numBlocksNeeded" = 4 }
        act("p", "updateArrangement", [1, 3, 2, 4, 0, 0, 0, 0])
        expect { "p.correct" = 1 }
    }
}
