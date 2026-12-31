//! `<sort>` and `<shuffle>`: their operands in increasing order, or in an
//! order drawn at load (`sort.test.ts`, `shuffle.test.ts`). What the
//! entries show as text is checked in `tests/text_in_tick.rs`.

use crate::spec;

spec! {
    sort;

    case "numbers in increasing order" {
        doenet r#"<sort name="s" type="number">101 542 817 527 51 234 801</sort>"#;
        expect {
            "s.values" = [51, 101, 234, 527, 542, 801, 817],
            "s.numComponents" = 7, "s.value1" = 51,
        }
    }

    case "an operand from an input moves in the order" {
        doenet r#"<numberInput name="a" value="4"><label>a</label></numberInput>
                  <sort name="s">5 3 $a 1</sort>
                  <number name="first">$s[1]</number>"#;
        expect { "s.values" = [1, 3, 4, 5], "first.value" = 1, "s.componentOrder" = [4, 2, 3, 1] }
        request { "a.value" = 0 }
        expect { "s.values" = [0, 1, 3, 5], "first.value" = 0, "s.componentOrder" = [3, 4, 2, 1] }
    }

    // LISTS-1.2: a write through a sorted entry lands on the operand it
    // shows, and the sort sorts again (ADR 0053 decision 8, amended).
    case "a write to a sorted entry lands on its operand, and the sort sorts again" {
        doenet r#"<number name="b">1</number>
                  <sort name="s">$b 3 5</sort>
                  <mathInput name="n" bindValueTo="$s[1]"><label>n</label></mathInput>"#;
        expect { "s.values" = [1, 3, 5] }
        request { "n.value" = 7 }
        expect { "b.value" = 7, "s.values" = [3, 5, 7], "n.value" = 3 }
    }

    // With a math among them, the operands are maths: a number's entry
    // is the number as math, and a write through it writes the number.
    case "a write to a sorted number among maths lands on the number" {
        doenet r#"<number name="b">1</number><list name="nl">3 8</list>
                  <sort name="s">$b $nl</sort>
                  <mathInput name="n" bindValueTo="$s[1]"><label>n</label></mathInput>"#;
        expect { "s.numComponents" = 3 }
        request { "n.expr" = "9" }
        expect { "b.value" = 9, "n.expr" = "3" }
    }

    case "a write to a shuffled entry lands on the operand it shows" {
        doenet r#"<shuffle name="s">5 3 1</shuffle>
                  <sort name="back">$s[1] $s[2] $s[3]</sort>
                  <mathInput name="n" bindValueTo="$s[1]"><label>n</label></mathInput>"#;
        expect { "back.values" = [1, 3, 5] }
        request { "n.value" = 7 }
        expect { "back.values" = [1, 3, 7] }
    }

    case "a shuffle holds every operand once, in the order the seed drew" {
        doenet r#"<shuffle name="s">1 2 3 4 5</shuffle>
                  <sort name="back">$s[1] $s[2] $s[3] $s[4] $s[5]</sort>"#;
        expect {
            "s.values" = [1, 3, 2, 4, 5], "s.numComponents" = 5,
            "s.componentOrder" = [1, 3, 2, 4, 5],
            "back.values" = [1, 2, 3, 4, 5],
        }
    }

    case "a shuffled value follows its operand, in the place drawn" {
        doenet r#"<numberInput name="a" value="7"><label>a</label></numberInput>
                  <shuffle name="s">$a 8 9</shuffle>
                  <sort name="back">$s[1] $s[2] $s[3]</sort>"#;
        expect { "back.values" = [7, 8, 9] }
        request { "a.value" = 10 }
        expect { "back.values" = [8, 9, 10] }
    }

    // LISTS-2.5, #4392: as an entry of a list of the type is.
    case "a type written converts an item of another type" {
        doenet r#"<sort name="n" type="number">3 2 <text>5</text> <math>1/2</math></sort>
                  <sort name="m" type="math">x <text>5</text> <number>3</number></sort>
                  <sort name="t" type="text"><number>9</number> <number>10</number></sort>"#;
        expect {
            "n.value1" = 0.5, "n.value2" = 2, "n.value3" = 3, "n.value4" = 5,
            "m.value1" = "3", "m.value2" = "5", "m.value3" = "x",
            "t.value1" = "10", "t.value2" = "9",
        }
    }

    case "an invalid type is reported and dropped" {
        doenet r#"<sort name="s" type="bad">3 1 2</sort>"#;
        expect { "s.values" = [1, 2, 3] }
        diagnostics["cells-bad-keyword"]
    }

    // A sorted point is read-only: the operand it shows decides its place,
    // so a drag of its row is dropped. A drag through such a value is
    // ordinary, so the load reports nothing (#3178).
    case "points sort by their first coordinate, each entry a point" {
        doenet r#"<graph><point name="A">(0,1)</point><point name="B">(-2,1)</point>
                  <point name="C">(7,1)</point></graph>
                  <sort name="s">$A$B$C</sort>"#;
        expect {
            "s.values" = [-2, 1, 0, 1, 7, 1], "s.numComponents" = 3,
            "s.math2" = (0, 1), "s.componentOrder" = [2, 1, 3],
            "s[1].x" = -2, "s[3].y" = 1,
        }
        request { "A.coords" = (9, 5) }
        expect { "s.values" = [-2, 1, 7, 1, 9, 5], "s.componentOrder" = [2, 3, 1] }
    }

    case "points sort by the coordinate sortByComponent names" {
        doenet r#"<graph><point name="A">(0,5)</point><point name="B">(-2,6)</point>
                  <point name="C">(7,-3)</point></graph>
                  <sort name="s" sortByComponent="2">$A $B $C</sort>"#;
        expect { "s.values" = [7, -3, 0, 5, -2, 6] }
    }

    // An error at the attribute (DIAGNOSTICS-2.8, #5823).
    case "points keep their order by a coordinate they do not have" {
        doenet r#"<graph><point name="A">(0,5)</point><point name="B">(-2,6)</point></graph>
                  <sort name="s" sortByComponent="3">$A $B</sort>"#;
        expect { "s.values" = [0, 5, -2, 6] }
        diagnostics["cells-sort-by-no-coordinate"]
    }

    case "vectors sort by their displacement" {
        doenet r#"<graph><vector name="A" displacement="(0,5)" tail="(5,2)" />
                  <vector name="B" displacement="(-2,6)" tail="(3,7)" /></graph>
                  <sort name="d">$A $B</sort>"#;
        expect { "d.values" = [-2, 6, 0, 5] }
    }

    case "vectors sort by their tail, by the coordinate sortByComponent names" {
        doenet r#"<graph><vector name="A" displacement="(0,5)" tail="(5,2)" />
                  <vector name="B" displacement="(-2,6)" tail="(3,7)" />
                  <vector name="C" displacement="(7,-3)" tail="(-4,5)" /></graph>
                  <sort name="t2" sortVectorsBy="tail" sortByComponent="2">$A $B $C</sort>"#;
        expect { "t2.values" = [0, 5, 7, -3, -2, 6] }
    }

    // The tail of the vector written for each entry, which the list's
    // entry, a displacement, doesn't keep (#5315).
    case "a list of vectors sorts by the tails of the vectors written in it" {
        doenet r#"<list name="vl" type="vector"><vector tail="(5,6)" head="(7,9)"/><vector tail="(1,1)" head="(2,0)"/><vector tail="(3,0)" head="(3,5)"/></list>
                  <sort name="t" sortVectorsBy="tail">$vl</sort>
                  <sort name="u" sortVectorsBy="tail" sortByComponent="2">$vl</sort>"#;
        expect { "t.values" = [1, -1, 0, 5, 2, 3], "u.values" = [0, 5, 1, -1, 2, 3] }
    }

    case "points sort by a prop they have, any spelling" {
        doenet r#"<graph><point name="A">(0,5)</point><point name="B">(-2,6)</point>
                  <point name="C">(7,-3)</point></graph>
                  <sort name="s" sortByProp="Y">$A $B $C</sort>"#;
        // Applied, with a warning that names are case-sensitive (#5344).
        diagnostics["doenet-w0197"]
        expect { "s.values" = [7, -3, 0, 5, -2, 6] }
    }

    case "a drag of a shuffled point lands on the point it shows" {
        doenet r#"<graph><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
                  <graph><shuffle name="s">$A $B</shuffle></graph>"#;
        expect { "s.componentOrder" = [1, 2], "s[2].coords" = (3, 4) }
        request { "s[2].coords" = (-3, -4) }
        expect { "B.coords" = (-3, -4), "s.values" = [1, 2, -3, -4] }
    }

    case "a drag of a sorted point moves the point it shows, and the sort sorts again" {
        doenet r#"<graph><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
                  <graph><sort name="s">$A $B</sort></graph>"#;
        request { "s[1].coords" = (5, 0) }
        expect { "A.coords" = (5, 0), "s.values" = [3, 4, 5, 0] }
    }

    case "booleans sort false before true, each entry a boolean" {
        doenet r#"<boolean name="b">true</boolean>
                  <sort name="s" type="boolean">true false $b false</sort>
                  <shuffle name="h" type="boolean">true false</shuffle>"#;
        expect {
            "s.values" = [0, 0, 1, 1], "s.componentOrder" = [2, 4, 1, 3],
            "s[1].value" = 0, "h.numComponents" = 2,
        }
    }

    // A number beside a point is a point of one coordinate (LISTS-2.5,
    // #5763); a text is no point.
    case "a point among texts is refused" {
        doenet r#"<point name="A">(1,2)</point><text name="t">x</text><sort name="s">$A $t</sort>"#;
        diagnostics["doenet-e0076"]
    }

    // LISTS-2.5: a sort of components holds them themselves, in its
    // order; `$s[k]` is the one it shows `k`-th.
    case "components sort by the prop sortByProp names" {
        doenet r#"<graph><sort name="s" sortByProp="slope">
                    <line name="steep" through="(0,0) (1,3)"/><line name="flat" through="(0,0) (1,1)"/>
                  </sort></graph>
                  <number name="first">$s[1].slope</number><number name="second">$s[2].slope</number>"#;
        expect { "first.value" = 1, "second.value" = 3, "s.numItems" = 2 }
    }

    // LISTS-2.5: a list of components given so, its items.
    case "components given by reference, and a list of them, sort as written ones do" {
        doenet r#"<graph><line name="steep" through="(0,0) (1,3)"/><line name="flat" through="(0,0) (1,1)"/>
                    <sort name="s" sortByProp="slope">$steep $flat</sort>
                    <list name="l"><line through="(0,0) (1,5)"/><line through="(0,0) (1,2)"/></list>
                    <sort name="sl" sortByProp="slope">$l</sort></graph>
                  <number name="s1">$s[1].slope</number><number name="sl1">$sl[1].slope</number>"#;
        expect { "s1.value" = 1, "sl1.value" = 2, "sl.numItems" = 2 }
    }

    // LISTS-2.5: a derived prop (a paragraph's `text`, ADR 0127) is
    // planned for the sort that names it, read nowhere else.
    case "a sort of content by its text" {
        doenet r#"<sort name="s" sortByProp="text"><p>b</p><p>a</p><p>c</p></sort>"#;
        expect { "s.componentOrder" = [2, 1, 3] }
    }

    // LISTS-2.3 (#4313): an index into a sort of points is the point, two
    // cells; a coordinate after it is that point's; a point extending it
    // moves the point it is.
    case "an index into a sort of points is the point" {
        doenet r#"<point name="A">(5,0)</point><point name="B">(2,0)</point>
                  <sort name="s">$A $B</sort>
                  <point name="P" extend="$s[1]"/><number name="x2">$s[2].x</number>"#;
        expect { "P.x" = 2, "P.y" = 0, "x2.value" = 5 }
        request { "P.coords" = (3, 4) }
        expect { "B.x" = 3, "B.y" = 4, "P.x" = 3, "x2.value" = 5 }
    }

    case "a sort of components must name sortByProp" {
        doenet r#"<sort name="s"><p>a</p><p>b</p></sort>"#;
        diagnostics["cells-unsupported"]
    }

    // #4185: the entries of a sort or shuffle are of its operands' kind,
    // which a sort of it reads.
    case "a sort of a shuffle or a sort reads its entries as what they are" {
        doenet r#"<shuffle name="a">(1,2) (3,4)</shuffle><sort name="sa">$a</sort>
                  <shuffle name="b">10 9 x</shuffle><sort name="sb">$b</sort>
                  <shuffle name="c" type="text">banana apple</shuffle><sort name="sc" type="text">$c</sort>
                  <shuffle name="d"><text>b</text><text>a</text></shuffle><sort name="sd">$d</sort>
                  <sort name="e" type="text">b a</sort><sort name="se">$e</sort>
                  <text name="p">$sa | $sb | $sc | $sd | $se</text>"#;
        expect { "p.value" = "(1, 2), (3, 4) | 9, 10, x | apple, banana | a, b | a, b" }
        diagnostics[]
    }

    // #4405: a pair written beside a point is a point, one beside a vector
    // a vector from the origin.
    case "pairs written beside points and vectors" {
        doenet r#"<sort name="a"><point>(3,4)</point> ⟨1,2⟩ (1,1)+(1,2)</sort>
                  <sort name="b" sortByComponent="2"><point>(3,4)</point> (1,7) <point>(1,5)</point></sort>
                  <sort name="c" sortVectorsBy="tail"><vector tail="(5,5)">(3,4)</vector> (6,2)</sort>
                  <sortIndices name="d"><point>(3,4)</point> (1,7)</sortIndices>
                  <text name="e">$a[1] $a[2] $a[3]</text><text name="f">$b[1] $b[2] $b[3]</text>
                  <text name="g">$c[1] $c[2]</text><text name="h">$d</text>"#;
        expect {
            "e.value" = "(1, 2) (2, 3) (3, 4)", "f.value" = "(3, 4) (1, 5) (1, 7)",
            "g.value" = "(6, 2) (3, 4)", "h.value" = "2, 1"
        }
    }

    // #4389: a list of points takes angle brackets and arithmetic.
    case "a list of points written in angle brackets and as a sum" {
        doenet r#"<text name="a"><list type="point">(1,2)+(1,1) ⟨5,6⟩</list></text>
                  <text name="b"><list><point>(3,4)</point> ⟨1,2⟩</list></text>"#;
        expect { "a.value" = "(2, 3), (5, 6)", "b.value" = "(3, 4), (1, 2)" }
    }

    // Its points read in a text, by an index, and by a sort of the sort.
    case "a sort of points read in a text" {
        doenet r#"<text name="a"><sort><point>(3,4)</point><point>(1,2)</point></sort></text>
                  <sort name="s"><point>(3,4)</point><point>(1,2)</point></sort><text name="b">$s</text>"#;
        expect { "a.value" = "(1, 2), (3, 4)", "b.value" = "(1, 2), (3, 4)" }
    }

    // The outer waits for what the inner orders. A write through both
    // reaches the point an entry is (LISTS-1.2, #5140).
    case "a sort of a sort of points and a pair" {
        doenet r#"<sort name="s"><point>(3,4)</point><point>(1,2)</point></sort>
                  <sort name="u">$s (0,0)</sort><text name="c">$u; $u[1]</text>"#;
        diagnostics[]
        expect { "c.value" = "(0, 0), (1, 2), (3, 4); (0, 0)" }
        request { "u[2].x" = 9 }
        expect { "c.value" = "(0, 0), (3, 4), (9, 2); (0, 0)" }
    }

    case "a sort of points of three coordinates, one by an index" {
        doenet r#"<sort name="s"><point>(3,4,1)</point><point>(1,2,7)</point></sort>
                  <text name="a">$s</text><text name="b">$s[1]</text>"#;
        expect { "a.value" = "(1, 2, 7), (3, 4, 1)", "b.value" = "(1, 2, 7)" }
    }

    // A group of one component that is no value is kept as a component
    // (#3767), in the shuffle and in what extends it.
    case "a shuffle of components, one in a group of its own" {
        doenet r#"<shuffle name="s"><p>A</p><group><p><text name="q">B</text></p></group></shuffle>
                  <shuffle name="u" extend="$s"/><text name="t">$q</text>"#;
        expect { "t.value" = "B" }
    }
}
