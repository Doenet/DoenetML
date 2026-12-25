//! `<boolean>`: literal content (`true`, `false`, nothing), one reference,
//! or a condition; `=` between expressions compared in the engine under
//! `symbolicEquality`, `simplifyOnCompare` and `expandOnCompare`.

use crate::spec;

spec! {
    boolean;

    case "literal content is its value, which an input bound to it writes" {
        doenet r#"<boolean name="t">true</boolean><boolean name="f">false</boolean>
                  <boolean name="mixed">trUe</boolean><boolean name="e"/>
                  <booleanInput name="fi" bindValueTo="$f"><label>f</label></booleanInput>
                  <booleanInput name="ei" bindValueTo="$e"><label>e</label></booleanInput>"#;
        expect { "t.value" = 1, "f.value" = 0, "mixed.value" = 1, "e.value" = 0 }
        request { "fi.value" = 1, "ei.value" = 1 }
        expect { "f.value" = 1, "e.value" = 1 }
    }

    case "a number is not true or false" {
        // A type mix (VALUES-1.4): false, a boolean never being blank
        // (VALUES-1.3), with a warning that says to write `true` or `false`.
        doenet r#"<boolean name="one">1</boolean><boolean name="ten">10</boolean>"#;
        diagnostics["doenet-w0203", "doenet-w0203"]
        expect { "one.value" = 0, "ten.value" = 0 }
    }

    // A list is not one value, whatever its count (LISTS-1.7, LISTS-2.8,
    // #4458): false, with a warning at the reference.
    case "a list of one or of none is not true or false" {
        doenet r#"<list name="one" type="boolean">true</list><list name="none" type="number"/>
                  <boolean name="a">$one</boolean><boolean name="b">$none</boolean>
                  <boolean name="entry">$one[1]</boolean>"#;
        diagnostics["doenet-w0203", "doenet-w0203"]
        expect { "a.value" = 0, "b.value" = 0, "entry.value" = 1 }
    }

    // Two numbers compare within an allowed error, relative to the
    // larger or absolute (#3535).
    case "allowedErrorInNumbers between numbers" {
        doenet r#"<boolean name="none">1.005 = 1</boolean>
                  <boolean name="rel" allowedErrorInNumbers="0.01">1.005 = 1</boolean>
                  <boolean name="far" allowedErrorInNumbers="0.01">1.02 = 1</boolean>
                  <boolean name="big" allowedErrorInNumbers="0.01">100.5 = 100</boolean>
                  <boolean name="abs" allowedErrorInNumbers="0.01" allowedErrorIsAbsolute>100.5 = 100</boolean>
                  <boolean name="abs1" allowedErrorInNumbers="1" allowedErrorIsAbsolute>100.5 = 100</boolean>
                  <boolean name="ne" allowedErrorInNumbers="0.01">1.005 != 1</boolean>"#;
        expect {
            "none.value" = 0, "rel.value" = 1, "far.value" = 0, "big.value" = 1,
            "abs.value" = 0, "abs1.value" = 1, "ne.value" = 0,
        }
    }

    // Along a chain of extends each link's own comparison setting wins,
    // and one it doesn't write is its referent's (#3535).
    case "a chain of extends takes the settings it doesn't write from its referents" {
        doenet r#"<boolean name="b">x+x = 2x</boolean>
                  <boolean name="b1" extend="$b" symbolicEquality/>
                  <boolean name="b2" extend="$b1" symbolicEquality="false"/>
                  <boolean name="b4" extend="$b1" simplifyOnCompare/>
                  <boolean name="b5" extend="$b4" simplifyOnCompare="false"/>
                  <boolean name="b6" extend="$b5" simplifyOnCompare="true"/>"#;
        expect {
            "b.value" = 1, "b1.value" = 0, "b2.value" = 1,
            "b4.value" = 1, "b5.value" = 0, "b6.value" = 1,
        }
    }

    // CORE-REQUESTS row 11.
    case "a chain of comparisons holds when each link does" {
        doenet r#"<number name="a">2</number>
                  <boolean name="in">-1 <= $a <= 4</boolean>
                  <boolean name="out">-1 < $a < 1</boolean>
                  <boolean name="down">5 > $a >= 2</boolean>
                  <boolean name="three">1 < $a < 3 < 4</boolean>
                  <boolean name="eq">2 = $a = 2</boolean>
                  <boolean name="lit">1 < 2 < 3</boolean>"#;
        expect {
            "in.value" = 1, "out.value" = 0, "down.value" = 1,
            "three.value" = 1, "eq.value" = 1, "lit.value" = 1,
        }
    }

    case "conditions over numbers" {
        doenet r#"<numberInput name="n" value="2"><label>n</label></numberInput>
                  <booleanInput name="a"><label>a</label></booleanInput>
                  <booleanInput name="c"><label>c</label></booleanInput>
                  <boolean name="gt">$n > 3</boolean>
                  <boolean name="le">$n <= 2</boolean>
                  <boolean name="eq">$n + 1 = 3</boolean>
                  <boolean name="ne">$n != 2</boolean>
                  <boolean name="logic">$a and not $c</boolean>
                  <boolean name="t">not(not true or false)</boolean>
                  <boolean name="f">true and not true</boolean>
                  <boolean name="notx">not x</boolean>"#;
        // A free symbol alone is a type mix (VALUES-1.4), not truthy.
        diagnostics["doenet-w0203"]
        expect {
            "gt.value" = 0, "le.value" = 1, "eq.value" = 1, "ne.value" = 0, "logic.value" = 0,
            "t.value" = 1, "f.value" = 0, "notx.value" = 1,
        }
        request { "n.value" = 5 }
        expect { "gt.value" = 1, "le.value" = 0, "eq.value" = 0, "ne.value" = 1 }
        request { "a.value" = 1 }
        expect { "logic.value" = 1 }
        request { "c.value" = 1 }
        expect { "logic.value" = 0 }
    }

    case "functions the lowering does not know are evaluated by the engine" {
        doenet r#"<numberInput name="i" value="1"><label>i</label></numberInput>
                  <boolean name="small">abs(cos(pi*$i/2)) < 10^(-12)</boolean>
                  <boolean name="sq">sqrt($i) = 1</boolean>"#;
        expect { "small.value" = 1, "sq.value" = 1 }
        request { "i.value" = 2 }
        expect { "small.value" = 0, "sq.value" = 0 }
        request { "i.value" = 3 }
        expect { "small.value" = 1 }
    }

    case "a condition over a function compares its value, symbolically as written" {
        doenet r#"<number name="t">1</number>
                  <boolean name="b">sin($t) > 0.5</boolean>
                  <boolean name="c">cos(pi) < -0.5</boolean>
                  <boolean name="s" symbolicEquality>log10(10^3) = 3</boolean>
                  <boolean name="n">log10(10^3) = 3</boolean>"#;
        expect { "b.value" = 1, "c.value" = 1, "s.value" = 0, "n.value" = 1 }
    }

    case "a condition comparing calls over a math input" {
        doenet r#"<mathInput prefill="1" name="i"><label>i</label></mathInput>
                  <boolean name="b">floor(($i+1)/2) = ceil(($i-1)/2)</boolean>
                  <boolean name="c">abs(cos(pi*$i/2)) < 10^(-12)</boolean>"#;
        expect { "b.value" = 0, "c.value" = 1 }
    }

    case "equality of expressions under the compare attributes" {
        doenet r#"<boolean name="n1">sin^(-1)(x) = arcsin(x)</boolean>
                  <boolean name="s1" symbolicEquality>sin^(-1)(x) = arcsin(x)</boolean>
                  <boolean name="n2">sin^(-1)(1) = pi/2</boolean>
                  <boolean name="s2" symbolicEquality>sin^(-1)(1) = pi/2</boolean>
                  <boolean name="ss2" symbolicEquality simplifyOnCompare>sin^(-1)(1) = pi/2</boolean>
                  <boolean name="sse2" symbolicEquality simplifyOnCompare expandOnCompare>sin^(-1)(1) = pi/2</boolean>
                  <boolean name="n3">(x+1)^2 = x^2 + 2x + 1</boolean>
                  <boolean name="s3" symbolicEquality>(x+1)^2 = x^2 + 2x + 1</boolean>
                  <boolean name="ss3" symbolicEquality simplifyOnCompare>(x+1)^2 = x^2 + 2x + 1</boolean>
                  <boolean name="sse3" symbolicEquality simplifyOnCompare expandOnCompare>(x+1)^2 = x^2 + 2x + 1</boolean>
                  <boolean name="ne">x + 1 != x + 2</boolean>
                  <boolean name="xy">xy = x*y</boolean>
                  <boolean name="diff">x = y</boolean>
                  <boolean name="tuple">(a, b) = (a, b)</boolean>
                  <boolean name="pct">50% = 0.5</boolean>"#;
        expect {
            "n1.value" = 1, "s1.value" = 1, "n2.value" = 1, "s2.value" = 0, "ss2.value" = 1,
            "sse2.value" = 1, "n3.value" = 1, "s3.value" = 0, "ss3.value" = 0, "sse3.value" = 1,
            "ne.value" = 1, "xy.value" = 1, "diff.value" = 0, "tuple.value" = 1, "pct.value" = 1,
        }
    }

    case "equality with a math input follows what is typed" {
        doenet r#"<mathInput name="m"><label>m</label></mathInput>
                  <boolean name="b">$m = x</boolean>
                  <boolean name="s" symbolicEquality>$m = 2x</boolean>"#;
        expect { "b.value" = 0 }
        request { "m.expr" = "x" }
        expect { "b.value" = 1, "s.value" = 0 }
        request { "m.expr" = "x+x" }
        expect { "b.value" = 0, "s.value" = 0 }
        request { "m.expr" = "2x" }
        expect { "s.value" = 1 }
    }

    case "texts compare as text" {
        doenet r#"<textInput name="ti" prefill="rain"><label>t</label></textInput>
                  <text name="t">snow</text>
                  <boolean name="b1">$ti = rain</boolean>
                  <boolean name="b2">snow != $ti</boolean>
                  <boolean name="b3">$ti.value = $t</boolean>"#;
        expect { "b1.value" = 1, "b2.value" = 1, "b3.value" = 0 }
        request { "ti.value" = "snow" }
        expect { "b1.value" = 0, "b2.value" = 0, "b3.value" = 1 }
    }

    case "a lone reference is its referent, and a write through a copy writes the input" {
        doenet r#"<booleanInput name="bi"/>
                  <boolean name="b1">$bi</boolean>
                  <boolean name="b2" extend="$bi"/>
                  <boolean name="b3" extend="$b2"/>"#;
        expect { "b1.value" = 0, "b3.value" = 0 }
        request { "b3.value" = 1 }
        expect { "bi.value" = 1, "b1.value" = 1, "b2.value" = 1 }
    }

    // A text reading a list is its entries joined (ADR 0053).
    case "equal joined texts compare equal" {
        doenet r#"<textInput name="ti" prefill="b"><label>t</label></textInput>
                  <list type="text" name="l1">a $ti</list>
                  <list type="text" name="l2">a b</list>
                  <text name="t1">$l1</text>
                  <text name="t2">$l2</text>
                  <boolean name="same">$t1 = $t2</boolean>"#;
        expect { "same.value" = 1 }
        request { "ti.value" = "c" }
        expect { "same.value" = 0 }
    }

    // Ordered, a text can never hold (VALUES-1.4): missing, with a warning.
    case "a text never compares as a number" {
        doenet r#"<textInput name="ti"/><boolean name="b">$ti < 3</boolean>"#;
        expect { "b.value" = 0 }
        diagnostics["doenet-w0204"]
    }

    // VALUES-1.3: logic over a blank is two-valued. A comparison with a
    // blank operand is false, `!=` its negation; a blank operand of `not`,
    // `and`, `or` does not hold; a boolean is never blank.
    case "logic over a blank is two-valued (VALUES-1.3)" {
        doenet r#"<mathInput name="mi"><label>m</label></mathInput>
                  <boolean name="eq">$mi = 1</boolean>
                  <boolean name="ne">$mi != 1</boolean>
                  <boolean name="lt">$mi < 1</boolean>
                  <boolean name="notlt">not ($mi < 1)</boolean>
                  <boolean name="and">$mi and true</boolean>
                  <boolean name="or">$mi or true</boolean>
                  <boolean name="not">not $mi</boolean>
                  <boolean name="lone">$mi</boolean>"#;
        diagnostics["doenet-w0203", "doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect {
            "eq.value" = 0, "ne.value" = 1, "lt.value" = 0, "notlt.value" = 1,
            "and.value" = 0, "or.value" = 1, "not.value" = 1, "lone.value" = 0,
        }
    }

    // ANSWERS-1.6 (amended) and VALUES-1.3: membership and containment compare
    // elements as sets do; a lone value where a set is needed is false;
    // a negated relation is the negation of its relation, so true with a
    // blank operand.
    case "set relations (ANSWERS-1.6)" {
        doenet r#"<mathInput name="mi"><label>m</label></mathInput>
                  <boolean name="in">2 elementof {1, 2}</boolean>
                  <boolean name="sym">2 ∈ {1, 2}</boolean>
                  <boolean name="notin">3 notelementof {1, 2}</boolean>
                  <boolean name="lone">x elementof x</boolean>
                  <boolean name="nested">1 elementof {{1}, 2}</boolean>
                  <boolean name="sub">{1} subset {1, 2}</boolean>
                  <boolean name="nosub">x subset x</boolean>
                  <boolean name="sup">{1, 2} ⊇ {2}</boolean>
                  <boolean name="blank">$mi elementof {1, 2}</boolean>
                  <boolean name="notblank">$mi ∉ {1, 2}</boolean>"#;
        expect {
            "in.value" = 1, "sym.value" = 1, "notin.value" = 1, "lone.value" = 0,
            "nested.value" = 0, "sub.value" = 1, "nosub.value" = 0, "sup.value" = 1,
            "blank.value" = 0, "notblank.value" = 1,
        }
    }

    // VALUES-2.5: `isblank()` is true for a value that is wholly
    // blank, false for one holding a blank part, and never blank itself.
    case "isblank (VALUES-2.5)" {
        doenet r#"<mathInput name="mi"><label>m</label></mathInput>
                  <list type="number" name="l">1 2</list>
                  <boolean name="b">isblank($mi)</boolean>
                  <boolean name="n">isblank(2)</boolean>
                  <boolean name="past">isblank($l[5])</boolean>
                  <boolean name="not">not isblank($mi)</boolean>"#;
        diagnostics["cells-bad-index"]
        expect { "b.value" = 1, "n.value" = 0, "past.value" = 1, "not.value" = 0 }
        request { "mi.expr" = "x+" }
        expect { "b.value" = 0, "not.value" = 1 }
    }

    // VALUES-2.4: for a text, `isblank()` is also true of an empty text.
    case "isblank of a text (VALUES-2.5)" {
        doenet r#"<textInput name="ti"><label>t</label></textInput>
                  <text name="e"></text><text name="w">hi</text>
                  <boolean name="b">isblank($ti)</boolean>
                  <boolean name="be">isblank($e)</boolean>
                  <boolean name="bw">isBlank($w)</boolean>
                  <boolean name="nb">not isblank($ti) and true</boolean>"#;
        expect { "b.value" = 1, "be.value" = 1, "bw.value" = 0, "nb.value" = 0 }
        request { "ti.value" = "snow" }
        expect { "b.value" = 0, "nb.value" = 1 }
        request { "ti.value" = "" }
        expect { "b.value" = 1 }
    }

    // VALUES-2.9: `isnumber()` and `isinteger()` read the expression as
    // written, a free symbol no number; VALUES-1.6: the tests and the
    // operator words are read in any case.
    case "isnumber and isinteger (VALUES-2.9)" {
        doenet r#"<mathInput name="mi"><label>m</label></mathInput>
                  <boolean name="a">isNumber(3)</boolean>
                  <boolean name="b">IsInteger(3)</boolean>
                  <boolean name="c">isnumber(x-x)</boolean>
                  <boolean name="d">isnumber(2+3)</boolean>
                  <boolean name="e">isinteger(5/2)</boolean>
                  <boolean name="f">isnumber($mi)</boolean>
                  <boolean name="g">true AND true</boolean>
                  <boolean name="h">NOT false Or false</boolean>"#;
        expect {
            "a.value" = 1, "b.value" = 1, "c.value" = 0, "d.value" = 1,
            "e.value" = 0, "f.value" = 0, "g.value" = 1, "h.value" = 1
        }
        request { "mi.expr" = "7" }
        expect { "f.value" = 1 }
    }

    // boolean.lists (#3536): a `<list>` written in a boolean compares as a
    // reference to it does, entry by entry.
    case "a list written in it compares entry by entry (#3536)" {
        doenet r#"<boolean name="a"><list>1 2</list> = <list>1, 2</list></boolean>
                  <boolean name="b"><list>1 2</list> = <list>2 1</list></boolean>
                  <boolean name="c">1 elementof <list>1 2</list></boolean>
                  <list name="l">1 2</list><boolean name="d">1 elementof $l</boolean>
                  <boolean name="e"><list>1 2</list> superset <list>1</list></boolean>
                  <boolean name="f">$l superset <list>1</list></boolean>
                  <boolean name="g">1 elementof <list>1, 2</list></boolean>
                  <boolean name="h">(1 elementof <list>1 2</list>)</boolean>
                  <boolean name="i"><list>1 2</list> = $l</boolean>
                  <list name="one">5</list><boolean name="j">$one elementof {2, 5}</boolean>"#;
        expect { "a.value" = 1, "b.value" = 0, "c.value" = 1, "d.value" = 1, "e.value" = 1, "f.value" = 1, "g.value" = 1, "h.value" = 1, "i.value" = 1, "j.value" = 1 }
    }

    // boolean.sets (#3542): an interval is the set of the reals in it.
    case "an interval is the set of the reals in it (#3542)" {
        doenet r#"<boolean name="a">1 elementof [1,2)</boolean>
                  <boolean name="b">1 elementof (1,2)</boolean>
                  <boolean name="c">1.5 elementof (1,2)</boolean>
                  <boolean name="d">3 elementof (1,4) intersect (2,5)</boolean>
                  <boolean name="e">{1.5} subset (1,2)</boolean>
                  <boolean name="f">[1,2] subset (1,2)</boolean>
                  <boolean name="g">[0,3] superset (1,2)</boolean>
                  <boolean name="h">x elementof (1,2)</boolean>
                  <boolean name="i">R elementof {a, R}</boolean>"#;
        expect {
            "a.value" = 1, "b.value" = 0, "c.value" = 1, "d.value" = 1,
            "e.value" = 1, "f.value" = 0, "g.value" = 1, "h.value" = 0, "i.value" = 1
        }
    }

    // VALUES-1.4: a word, a symbol or a number written as an expression
    // is no boolean: a type mix, false; its negation true (#3540, #3553).
    case "a word or an expression alone is a type mix (#3540, #3553)" {
        doenet r#"<boolean name="a">hello</boolean>
                  <boolean name="b">not x</boolean>
                  <boolean name="c">abs(-2) and true</boolean>
                  <boolean name="d">x = x</boolean>"#;
        diagnostics["doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "a.value" = 0, "b.value" = 1, "c.value" = 0, "d.value" = 1 }
    }

    // A `<select type="text">` is the text it picks: compared as a text is.
    case "a select of texts compares as a text" {
        doenet r#"<select name="set" type="text">A B</select>
                  <boolean name="a">$set=A</boolean>
                  <boolean name="b">$set = A or $set = B</boolean>"#;
        expect { "b.value" = 1 }
    }

    // VALUES-1.1: two points compare by their coordinates, a point written
    // in the condition too, and follow them.
    case "two points compare by their coordinates" {
        doenet r#"<graph><point name="P">(1,2)</point><point name="Q">(3,4)</point></graph>
                  <boolean name="b">$P = $Q</boolean>
                  <boolean name="c">$P = <point>(1,2)</point></boolean>"#;
        expect { "b.value" = 0, "c.value" = 1 }
        request { "P.x" = 3, "P.y" = 4 }
        expect { "b.value" = 1, "c.value" = 0 }
    }

    // VALUES-1.4: a text where a boolean is wanted is a type mix, and false.
    case "a text element alone is a type mix" {
        doenet r#"<boolean name="b"><text>true</text></boolean>"#;
        diagnostics["doenet-w0203"]
        expect { "b.value" = 0 }
    }

    // `hide` may be a condition (as in `hide="not $selected"`).
    case "hide as a condition" {
        doenet r#"<booleanInput name="s"><label>s</label></booleanInput>
                  <text name="t" hide="not $s">shown when s</text>"#;
        expect { "t.hide" = 1 }
        request { "s.value" = 1 }
        expect { "t.hide" = 0 }
    }

    // A line or an m, which has no value, is not true or false: false, with
    // a warning, in a boolean or a list of them (VALUES-1.4, #3163).
    case "a line or an m read as a boolean is false with a warning" {
        doenet r#"<setup><line name="k" through="(0,0) (1,1)"/><m name="mm">x</m></setup>
                  <boolean name="b">$k</boolean>
                  <list name="l" type="boolean">$k $mm true</list>"#;
        diagnostics["doenet-w0203", "doenet-w0203", "doenet-w0203"]
        expect { "b.value" = 0, "l.numItems" = 3, "l.text" = "false, false, true" }
    }

    // The compare attributes: a literal compares nothing by them, so they
    // are taken, changing nothing, as in the current core; a comparison
    // reads them: numSignErrorsMatched forgives that many sign errors,
    // exactly (`x = x` is no match with one), and is refused as written
    // (`symbolicEquality`), where the current core matches nothing (#2818).
    case "a literal takes the compare attributes; a comparison reads them" {
        doenet r#"<boolean name="a" symbolicEquality numSignErrorsMatched="1">true</boolean>
                  <boolean name="c" symbolicEquality expandOnCompare>(x+1)^2=x^2+2x+1</boolean>
                  <boolean name="e" numSignErrorsMatched="1">x=-x</boolean>
                  <boolean name="f" numSignErrorsMatched="1">x=x</boolean>
                  <boolean name="g" numSignErrorsMatched="2">x-y=y-x</boolean>
                  <boolean name="h" symbolicEquality numSignErrorsMatched="1">x=-x</boolean>"#;
        diagnostics ["cells-unsupported"]
        expect { "a.value" = 1, "c.value" = 1, "e.value" = 1, "f.value" = 0, "g.value" = 1 }
    }

    case "a relation in brackets is compared as the math it writes" {
        doenet r#"<mathInput name="i" prefill="1"><label>i</label></mathInput><math name="c">0 &lt; $i &lt;= 5</math><math name="d">x >= 2</math><math name="n">x != 2</math>
                  <boolean name="a">$c = (0 &lt; 1 &lt;= 5)</boolean><boolean name="b">$d = (x >= 2)</boolean>
                  <boolean name="e">$n = (x != 2)</boolean><boolean name="f">$d = (x > 2)</boolean>"#;
        expect { "a.value" = 1, "b.value" = 1, "e.value" = 1, "f.value" = 0 }
        request { "i.expr" = "y" }
        expect { "a.value" = 0 }
    }
}
