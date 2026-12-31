//! `<tally>`: how many operands equal each declared category
//! (`countoperators.test.ts`).

use crate::program::MISSING as M;
use crate::spec;

spec! {
    tally;

    case "counts declared categories, in the order declared" {
        doenet r#"<list type="number" name="which">1 4 1 2 2 2 4</list>
                  <tally name="t" categories="4 3 2 1">$which</tally>
                  <number name="second">$t[2]</number>"#;
        expect {
            "t.numbers" = [2, 0, 3, 2], "t.numComponents" = 4, "t.number3" = 3,
            "second.value" = 0,
        }
    }

    case "the result is an ordinary list" {
        doenet r#"<list type="number" name="which">1 4 1 2 2 2 4</list>
                  <tally name="t" categories="1 2 3 4">$which</tally>
                  <sum name="sum">$t</sum>
                  <list type="number" name="asNumbers">$t</list>
                  <max name="max">$t</max>"#;
        expect { "sum.value" = 7, "asNumbers.numbers" = [2, 3, 0, 2], "max.value" = 3 }
    }

    case "a category written as an expression names its number" {
        doenet r#"<list type="number" name="v">0.5 1 0.5</list>
                  <tally name="t" categories="1/2 1">$v</tally>"#;
        expect { "t.numbers" = [2, 1] }
    }

    case "texts compare as text" {
        doenet r#"<list type="text" name="fruit">apple fig apple</list>
                  <tally name="t" categories="apple fig pear">$fruit</tally>"#;
        expect { "t.numbers" = [2, 1, 0] }
    }

    case "booleans compare as true and false" {
        doenet r#"<list type="boolean" name="b">true false true</list>
                  <tally name="t" categories="true false">$b</tally>"#;
        expect { "t.numbers" = [2, 1] }
    }

    case "math compares by value when it is a number, else by its text" {
        doenet r#"<list name="m">x y x 2/2</list>
                  <tally name="t" type="math" categories="x y 1">$m</tally>"#;
        expect { "t.numbers" = [2, 1, 1] }
    }

    case "a value that is no number equals only a category NaN" {
        doenet r#"<tally name="t" categories="1 2"><number>1</number><number>x</number><number>2</number></tally>
                  <tally name="n" type="text" categories="NaN fig"><number>x</number><text>fig</text></tally>"#;
        diagnostics["doenet-i0050"]
        expect { "t.numbers" = [1, 1], "n.numbers" = [1, 1] }
    }

    case "categories given as components" {
        doenet r#"<list type="number" name="cats"><number>1/3</number><number>2/3</number></list>
                  <list type="number" name="v"><number>1/3</number><number>1/3</number><number>2/3</number></list>
                  <tally name="t" categories="$cats">$v</tally>"#;
        expect { "t.numbers" = [2, 1] }
    }

    case "recounts when a value changes" {
        doenet r#"<numberInput name="a" value="0"><label>a</label></numberInput>
                  <tally name="t" categories="0 1">$a 1 1</tally>"#;
        diagnostics["cells-tally-item-may-be-uncounted"]
        expect { "t.numbers" = [1, 2] }
        request { "a.value" = 1 }
        expect { "t.numbers" = [0, 3] }
    }

    case "a repeated category counts in each slot, with a warning" {
        doenet r#"<list type="number" name="n">1 1 2</list>
                  <tally name="t" categories="1 1 2">$n</tally>"#;
        expect { "t.numbers" = [2, 2, 1] }
        diagnostics["doenet-w0142"]
    }

    case "an empty list has nothing to count" {
        doenet r#"<list type="number" name="none" />
                  <tally name="t">$none</tally>
                  <tally name="d" categories="1 2">$none</tally>"#;
        expect { "t.numComponents" = 0, "d.numbers" = [0, 0] }
    }

    case "with no categories, the distinct values in order, a capped list" {
        doenet r#"<list type="number" name="v">1 4 1 2</list>
                  <tally name="t">$v</tally>
                  <number name="second">$t[2]</number>"#;
        expect {
            "t.numComponents" = 3, "t.numbers" = [2.0, 1.0, 1.0, M],
            "t.categories" = [1.0, 2.0, 4.0, M], "second.value" = 1,
            "t[1].hide" = 0, "t[3].hide" = 0,
        }
    }

    case "with no categories, words and booleans" {
        doenet r#"<tally name="w">apple fig apple</tally>
                  <list type="boolean" name="b">true false true true</list>
                  <tally name="t" type="boolean">$b</tally>"#;
        expect {
            "w.numComponents" = 2, "w.numbers" = [2.0, 1.0, M],
            "t.numComponents" = 2, "t.numbers" = [1.0, 3.0, M, M], "t.categories" = [0.0, 1.0, M, M],
        }
    }

    // LISTS-2.5: a number with no value is NaN, which equals nothing,
    // another NaN included, so it is no category (#4342).
    case "with no categories, the values that are no number are none" {
        doenet r#"<tally name="t"><number>x</number><number>y</number><number>1</number></tally>"#;
        expect { "t.numComponents" = 1, "t.numbers" = [1.0, M, M] }
    }

    case "with no categories, the categories follow the values" {
        doenet r#"<numberInput name="a" value="0"><label>a</label></numberInput>
                  <tally name="t">$a 1 1</tally>"#;
        expect { "t.numComponents" = 2, "t.numbers" = [1.0, 2.0, M], "t.categories" = [0.0, 1.0, M] }
        request { "a.value" = 1 }
        expect { "t.numComponents" = 1, "t.numbers" = [3.0, M, M], "t.categories" = [1.0, M, M] }
        request { "a.value" = 5 }
        expect { "t.numComponents" = 2, "t.numbers" = [2.0, 1.0, M], "t.categories" = [1.0, 5.0, M] }
    }

    // LISTS-2.5: with no `type`, its operands have one type, decided at
    // load; a number beside a text is an error at the tally.
    case "a number beside a text is an error" {
        doenet r#"<tally name="t"><number>1</number><text>a</text></tally>"#;
        diagnostics["doenet-e0076"]
    }

    // Its capped list read whole is its live entries (ADR 0041 decision 2).
    case "with no categories, read whole in parentheses it is a tuple of its counts" {
        doenet r#"<tally name="ta">1 1 2</tally><math name="m">($ta)</math>"#;
        expect { "m.expr" = "(2, 1)" }
    }

    case "a blank is no category, and categories go as a sort puts them (#4180)" {
        doenet r#"<tally name="b"><number>1</number><math/><number>1</number></tally>
                  <tally name="s">x 1 x ∞</tally>
                  <tally name="m">2x 2*x 2x</tally>"#;
        expect {
            "b.numComponents" = 1, "b.number1" = 2,
            "s.numComponents" = 3, "s.number1" = 1, "s.number2" = 1, "s.number3" = 2,
            "m.numComponents" = 1, "m.number1" = 3,
        }
    }

    case "an item written equal to no category written is an info (#4180)" {
        doenet r#"<tally name="t" categories="1 2">1 3 1</tally>"#;
        expect { "t.numbers" = [2, 0] }
        diagnostics["doenet-i0050"]
    }

    case "items that each equal a category are no info" {
        doenet r#"<tally name="t" categories="1 2 3">1 3 1</tally>"#;
        expect { "t.numbers" = [2, 0, 1] }
        diagnostics[]
    }

    case "a category written as text among maths is the math it writes (#4180)" {
        doenet r#"<tally name="a" categories="apple fig">apple fig apple</tally>
                  <tally name="b" categories="x+1 2x">x+1 2x 2x</tally>"#;
        expect { "a.numbers" = [2, 1], "b.numbers" = [1, 2] }
        diagnostics[]
    }

    case "two categories that are one math are one category named twice" {
        doenet r#"<tally name="t" categories="2x 2*x">2x 2*x</tally>
                  <tally name="u" type="text" categories="2x 2*x">2x 2*x</tally>"#;
        expect { "t.numbers" = [2, 2], "u.numbers" = [1, 1] }
        diagnostics["doenet-w0142"]
    }

    case "a math a reference names as a category is that math, read back as it is" {
        doenet r#"<math name="c">x+1</math><math name="w" splitSymbols="false">xy</math>
                  <tally name="t" categories="$c x"><math>x+1</math><math>x</math></tally>
                  <tally name="u" categories="$w"><math splitSymbols="false">xy</math><math>xy</math></tally>
                  <tally name="v" categories="$c"><math>x + 1</math></tally>
                  <text name="r">$v.categories[1]</text>"#;
        expect { "t.numbers" = [1, 1], "u.numbers" = 1, "v.numbers" = 1, "r.value" = "x + 1" }
        diagnostics["doenet-i0050"]
    }

    case "a written type converts the maths and the categories: the texts maths show" {
        doenet r#"<math name="c">x+1</math>
                  <tally name="t" type="text" categories="$c"><math>x+1</math></tally>
                  <tally name="u" type="text" categories="x+1"><math>x+1</math></tally>"#;
        expect { "t.numbers" = 1, "u.numbers" = 0 }
        diagnostics["doenet-i0050"]
    }

    case "numItems is how many counts it holds" {
        doenet r#"<tally name="t">1 4 1</tally><number name="n">$t.numItems</number>"#;
        expect { "n.value" = 2 }
    }
}
