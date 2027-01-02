//! `<subsetOfReals>`: a subset of the reals read from intervals, points,
//! set operations and inequalities, and written back merged, as the
//! JavaScript core's `subsetofreals.test.ts` pins it. What tells an open
//! interval from a tuple, and how it shows as inequalities, is checked in
//! `tests/subsets.rs`.

use crate::spec;

spec! {
    subset_of_reals;

    case "a union of intervals and points, merged" {
        doenet r#"<subsetOfReals name="s">(4,5) union (5,6) union {5}</subsetOfReals>
                  <boolean name="b">$s = (4, 6)</boolean>"#;
        expect { "b.value" = 1 }
    }

    case "an inequality in its variable" {
        doenet r#"<subsetOfReals name="s" variable="q">q >= 4</subsetOfReals>
                  <boolean name="b">$s = [4, infinity)</boolean>"#;
        expect { "b.value" = 1 }
    }

    case "unions, intersections and complements merge" {
        doenet r#"<subsetOfReals name="s0">(4,5] union [5,6]</subsetOfReals>
                  <subsetOfReals name="s1">(4,6) union {4}</subsetOfReals>
                  <subsetOfReals name="s2">(4,6) union {7}</subsetOfReals>
                  <subsetOfReals name="s3">(4,5) union (5,6) union {5}</subsetOfReals>
                  <subsetOfReals name="s4">(-infinity,5) union (9,infinity) union (4,10)</subsetOfReals>
                  <subsetOfReals name="s5">(4,5] intersect [5,6]</subsetOfReals>
                  <subsetOfReals name="s6">(4,8) intersect (5,7)</subsetOfReals>
                  <subsetOfReals name="s7">(-infinity,5] intersect [2,infinity)</subsetOfReals>
                  <subsetOfReals name="s8">[-4,-2) intersect {-4}</subsetOfReals>
                  <subsetOfReals name="s9">(4 < x <= 5) or (5 <= x <= 6)</subsetOfReals>
                  <subsetOfReals name="s10">(x != 5) and (4 < x < 10)</subsetOfReals>
                  <subsetOfReals name="s11">(4,5]^c</subsetOfReals>
                  <subsetOfReals name="s12">((4,5) union (5,6))^c</subsetOfReals>
                  <subsetOfReals name="s13">(4,6)^c or (5,7)^c</subsetOfReals>"#;
        expect {
            "s0.expr" = "(4, 6]", "s1.expr" = "[4, 6)", "s2.expr" = "(4, 6) ∪ {7}",
            "s3.expr" = "(4, 6)", "s4.expr" = "R", "s5.expr" = "{5}", "s6.expr" = "(5, 7)",
            "s7.expr" = "[2, 5]", "s8.expr" = "{-4}", "s9.expr" = "(4, 6]",
            "s10.expr" = "(4, 5) ∪ (5, 10)", "s11.expr" = "(-∞, 4] ∪ (5, ∞)",
            "s12.expr" = "(-∞, 4] ∪ {5} ∪ [6, ∞)", "s13.expr" = "(-∞, 5] ∪ [6, ∞)",
        }
    }

    case "inequalities, equations and memberships" {
        doenet r#"<subsetOfReals name="o1">4 < x < 5</subsetOfReals>
                  <subsetOfReals name="q4a" variable="q">infinity >= q >= 4</subsetOfReals>
                  <subsetOfReals name="ne">x != 6</subsetOfReals>
                  <subsetOfReals name="sb">{q | q > 2}</subsetOfReals>
                  <subsetOfReals name="in">x elementof (4,5) union (5,6]</subsetOfReals>"#;
        expect {
            "o1.expr" = "(4, 5)", "q4a.expr" = "[4, ∞)", "ne.expr" = "(-∞, 6) ∪ (6, ∞)",
            "sb.expr" = "(2, ∞)", "in.expr" = "(4, 5) ∪ (5, 6]",
        }
    }

    case "a union with numbers closes the ends" {
        doenet r#"<number name="x1">-9</number><number name="x2">-6</number>
                  <number name="x3">-1</number><number name="x4">8</number>
                  <subsetOfReals name="S">($x1,$x2) union ($x3,$x4)</subsetOfReals>
                  <subsetOfReals name="Sclosed">$S union $x1 union $x2 union $x3 union $x4</subsetOfReals>"#;
        expect { "S.expr" = "(-9, -6) ∪ (-1, 8)", "Sclosed.expr" = "[-9, -6] ∪ [-1, 8]" }
    }

    case "its points, intervals and isolated points" {
        doenet r#"<subsetOfReals name="empty">emptyset</subsetOfReals>
                  <subsetOfReals name="interval">[-1,2)</subsetOfReals>
                  <subsetOfReals name="is">(-1,2] union {-5}</subsetOfReals>
                  <subsetOfReals name="miss">(-infinity,3) union (3,infinity)</subsetOfReals>
                  <subsetOfReals name="R">R</subsetOfReals>"#;
        expect {
            "empty.points" = "", "empty.intervals" = "", "empty.isolatedPoints" = "",
            "interval.points" = "-1, 2", "interval.pointsClosed" = "true, false",
            "interval.intervals" = "[-1, 2)",
            "is.points" = "-5, -1, 2", "is.pointsClosed" = "true, false, true",
            "is.intervals" = "(-1, 2]", "is.isolatedPoints" = "-5",
            "miss.points" = "3", "miss.pointsClosed" = "false", "miss.intervals" = "(-∞, 3), (3, ∞)",
            "R.points" = "", "R.intervals" = "(-∞, ∞)",
        }
    }

    // The JavaScript core's "dynamic subsets": the subset and its variable
    // follow inputs.
    case "a subset follows its math and its variable" {
        doenet r#"<mathInput name="variable" prefill="x" />
                  <mathInput name="input" prefill="x > 1" />
                  <subsetOfReals name="result" variable="$variable">$input</subsetOfReals>"#;
        // Neither may be one a subset takes (#5543, DIAGNOSTICS-2.9).
        diagnostics["cells-setting-default", "cells-subset-may-be-none"]
        expect { "result.expr" = "(1, ∞)" }
        request { "variable.expr" = "y" }
        expect { "result.expr" = "＿" }
        request { "input.expr" = "y>1" }
        expect { "result.expr" = "(1, ∞)" }
        request { "input.expr" = "y != 1" }
        expect { "result.expr" = "(-∞, 1) ∪ (1, ∞)" }
        request { "input.expr" = "(y>1) and (y<3) or (y>6)" }
        expect { "result.expr" = "(1, 3) ∪ (6, ∞)" }
    }

    // The JavaScript core's "modifying copies of subsets": a write to any
    // copy writes the subset, merged, to the math input every copy reads.
    case "a write to any copy reaches the input" {
        doenet r#"<mathInput name="input0" prefill="(0,1)" />
                  <subsetOfReals name="s1">$input0</subsetOfReals>
                  <subsetOfReals extend="$s1" name="s2" />
                  <subsetOfReals extend="$s1.value" name="s3"/>
                  <subsetOfReals extend="$s3" name="s6" />
                  <subsetOfReals name="s8">$s1</subsetOfReals>
                  <mathInput name="input1" bindValueTo="$s1" />
                  <mathInput name="input2" bindValueTo="$s2" />
                  <mathInput name="input3" bindValueTo="$s3" />
                  <mathInput name="input6" bindValueTo="$s6" />
                  <mathInput name="input8" bindValueTo="$s8" />"#;
        // Each written from what the reader enters (#5543, DIAGNOSTICS-2.9).
        diagnostics["cells-subset-may-be-none", "cells-subset-may-be-none"]
        expect { "s1.expr" = "(0, 1)", "s8.expr" = "(0, 1)", "input3.expr" = "(0, 1)" }
        request { "input0.expr" = "x >= 3" }
        expect { "s1.expr" = "[3, ∞)", "s6.expr" = "[3, ∞)", "input0.expr" = "x ≥ 3" }
        request { "input1.expr" = "{q | q = 5}" }
        expect { "s1.expr" = "{5}", "s8.expr" = "{5}", "input0.expr" = "{5}" }
        request { "input2.expr" = "(-infinity, infinity)" }
        expect { "s2.expr" = "R", "s3.expr" = "R" }
        request { "input3.expr" = "x notelementof [9, infinity)" }
        expect { "s1.expr" = "(-∞, 9)" }
        request { "input6.expr" = "{1}^c intersect {v | v >= 1}" }
        expect { "s1.expr" = "(1, ∞)" }
        request { "input8.expr" = "x != -6" }
        expect { "s8.expr" = "(-∞, -6) ∪ (-6, ∞)", "input0.expr" = "(-∞, -6) ∪ (-6, ∞)" }
    }

    case "a math's settings are read back and change no subset" {
        doenet r#"<subsetOfReals name="s" simplify="none" expand createVectors createIntervals assumptions="x>0">(1+1,4) union (3,5)</subsetOfReals>
                  <text name="t">$s.simplify $s.expand $s.createVectors $s.assumptions</text>"#;
        expect { "s.expr" = "(2, 5)", "t.value" = "none true true x > 0" }
    }
}
