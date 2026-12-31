//! `<list>`: settled at load as the typed list of its entry type (LISTS-1.8);
//! what each typed list does is in its own spec. A list of objects or content
//! holds those components as its items (LISTS-2.5).
//! A list of its own pieces set as a whole is a list over a value, in its
//! own spec.

use crate::program::MISSING as M;
use crate::spec;

spec! {
    list;

    case "text alone is a list of maths, split at its commas" {
        doenet r#"<list name="l">x + 1, y, 3</list><number name="n">$l[3]</number>"#;
        expect { "l.numItems" = 3, "n.value" = 3 }
    }

    // LISTS-1.6: with commas, every comma separates two entries; split by
    // spaces, a space beside a reference decides the entries.
    case "an empty entry between commas, and a reference beside text (LISTS-1.6)" {
        doenet r#"<list name="t" type="text">a,,b</list>
                  <math name="a">2</math><list name="l">2$a 2 $a</list>
                  <number name="n">$l[1]</number>"#;
        expect { "t.numItems" = 3, "l.numItems" = 3, "n.value" = 4 }
    }

    // DIAGNOSTICS-2.1: a point's constraint written in a list of other
    // values is left out, with a warning at the list, and the list is
    // made without it. In a list of points it constrains each (#4255).
    case "a constraint written in a list of numbers is left out, with a warning" {
        doenet r#"<graph><list type="number" name="nl"><constrainToGrid/>1 2</list></graph>"#;
        diagnostics["doenet-w0107"]
        expect { "nl.numComponents" = 2 }
    }

    // A module's list attribute replaced by a copy is a list with no
    // node of its own: it reads with no splitSymbols written.
    case "a module's list attribute replaced by a copy" {
        doenet r#"<setup><module name="m"><moduleAttributes><list name="nl">1 2</list></moduleAttributes><p name="p">[$nl]</p></module></setup><module name="c" copy="$m" nl="7"/>"#;
        expect { "c.nl.numComponents" = 1 }
    }

    case "a literal type names the entry type" {
        doenet r#"<list name="l" type="number">1 2 3</list><number name="s">$l[1] + $l[3]</number>"#;
        expect { "l.numItems" = 3, "s.value" = 4 }
    }

    case "points written in it make a list of points" {
        doenet r#"<point name="P">(1,2)</point><list name="l">$P <point>(3,4)</point></list>"#;
        expect { "l.numItems" = 2, "l.x2" = 3 }
    }

    case "a property of an entry written as a component is that component's (LISTS-1.5)" {
        doenet r#"<list name="l"><math name="a" hide>x</math><math name="b">y</math></list>
                  <boolean name="h1">$l[1].hide</boolean><boolean name="h2">$l[2].hide</boolean>
                  <booleanInput name="bi" bindValueTo="$l[2].hide"/>"#;
        expect { "h1.value" = 1 }
        request { "bi.value" = 1 }
        expect { "b.hide" = 1, "h2.value" = 1 }
    }

    case "every comma separates two entries (LISTS-1.6)" {
        doenet r#"<list name="l" type="text">a,,b</list><list name="m" type="text">a, b,</list>"#;
        expect { "l.numItems" = 3, "m.numItems" = 3 }
    }

    case "a reference beside text is part of its entry; one with spaces around is its own (LISTS-1.6)" {
        doenet r#"<math name="a">2</math><list name="l">2$a 2 $a</list><number name="n">$l[1]</number>"#;
        expect { "l.numItems" = 3, "n.value" = 4 }
    }

    case "entries inside its extend come after the source's (REFERENCES-1.6)" {
        doenet r#"<list name="l">1 2</list><list name="e" extend="$l">3 4</list>
                  <number name="n">$e[4]</number>"#;
        expect { "l.numItems" = 2, "e.numItems" = 4, "n.value" = 4 }
    }

    // ADR 0041 decision 5: a string made in the tick (ADR 0053).
    case "its text is its entries joined" {
        doenet r#"<list type="text" name="tl">apple banana</list>
                  <list type="number" name="nl">1 2.5 3</list>"#;
        expect { "tl.text" = "apple, banana", "nl.text" = "1, 2.5, 3" }
    }

    case "the text of a list of a count only the run knows is its live entries" {
        doenet r#"<mathInput name="n" prefill="2"/>
                  <list type="boolean" name="b"><repeatForSequence length="$n" valueName="v"><boolean>$v > 1</boolean></repeatForSequence></list>
                  <list type="number" name="k"><repeatForSequence length="$n" valueName="v"><number>2$v</number></repeatForSequence></list>"#;
        diagnostics["cells-parameter-may-empty", "cells-parameter-may-empty"]
        expect { "b.text" = "false, true", "k.text" = "2, 4" }
    }

    case "its text and older count name name nothing there either" {
        doenet r#"<mathInput name="n" prefill="2"/>
                  <list type="number" name="k"><repeatForSequence length="$n" valueName="v"><number>2$v</number></repeatForSequence></list>
                  <text name="t">$k.text</text><number name="c">$k.numComponents</number>"#;
        // The count name an error that suggests `numItems` (#5256).
        diagnostics["cells-parameter-may-empty", "doenet-e0106", "doenet-w0200"]
    }

    // LISTS-2.3: a name after a list names its own property, and its
    // text is its entries', not its own; `numComponents` is the older
    // name of its count. Each names nothing, an error.
    case "a list's text names nothing" {
        doenet r#"<list name="l">x y</list><text name="t">$l.text</text>"#;
        diagnostics["doenet-e0106"]
    }

    case "a list's older count name names nothing" {
        doenet r#"<list name="l">1 2 3</list><number name="n">$l.numComponents</number>"#;
        expect { "n.value" = M }
        diagnostics["doenet-w0200"]
    }

    case "a type in another letter case is applied, with a warning" {
        doenet r#"<list name="l" type="Text">a, b</list><text name="t">$l[2]</text>"#;
        diagnostics["doenet-w0197"]
        expect { "l.numItems" = 2, "t.value" = "b" }
    }

    case "a type naming no list is an error, ignored" {
        doenet r#"<list name="l" type="foo">1, 2</list>"#;
        diagnostics["doenet-e0099"]
        expect { "l.numItems" = 2, "l.math2" = "2" }
    }

    case "items of more than one type are an error" {
        doenet r#"<list name="l"><point>(1,2)</point><text>b</text></list>"#;
        diagnostics["doenet-e0076"]
    }

    // LISTS-1.8: a list of maths written as text alone that reads
    // unlike it looks gets a hint, an info.
    case "words written as a list of maths get a hint" {
        doenet r#"<list name="l">red, green, blue</list>"#;
        diagnostics["doenet-i0062"]
    }

    case "symbols, and words in a list of texts, get none" {
        doenet r#"<list name="l">x, y, z</list><list name="t" type="text">red green</list>
                  <list name="p">(1,2) (3,4)</list>"#;
        expect { "l.numItems" = 3, "t.numItems" = 2 }
    }

    case "tuples written as a list of maths in a graph get a hint" {
        doenet r#"<graph><list name="l">(1,2) (3,4)</list></graph>"#;
        diagnostics["doenet-i0063"]
    }

    // LISTS-2.8: what a `<tupleList>` was.
    case "a list of tuples is a list of maths" {
        doenet r#"<list name="l">(1,2) (3,4)</list><math name="m">$l[2]</math>"#;
        expect { "l.numItems" = 2, "l.math1" = "(1, 2)", "m.expr" = "(3, 4)" }
    }

    // LISTS-2.5, the list plan, step 4.
    case "a list of components holds them as items, a group kept whole" {
        doenet r#"<graph><list name="l"><line through="(0,0) (1,1)"/><line through="(0,1) (1,3)"/></list></graph>
                  <number name="s">$l[2].slope</number>
                  <div><list name="c"><group><p>a</p><p>b</p></group><p>c</p></list></div>"#;
        expect { "s.value" = 2, "l.numItems" = 2, "c.numItems" = 2 }
    }

    case "a group kept whole is one item, so there is no third" {
        doenet r#"<list name="l"><group><p>a</p><p>b</p></group><p>c</p></list><p>$l[3]</p>"#;
        diagnostics["cells-no-entry"]
    }

    case "content beside a value is an error" {
        doenet r#"<list name="l"><p>a</p><math>b</math></list>"#;
        diagnostics["doenet-e0076"]
    }

    // LISTS-1.8: it belongs in a `<ul>` or `<ol>`.
    case "an li written in it is left out, with a warning" {
        doenet r#"<list name="l">1 <li>x</li> 2</list>"#;
        diagnostics["doenet-w0212"]
        expect { "l.numItems" = 2, "l.math2" = "2" }
    }

    case "an li in a list of components is left out" {
        doenet r#"<div><list name="c"><p>a</p><li>x</li></list></div>"#;
        diagnostics["doenet-w0212"]
        expect { "c.numItems" = 1 }
    }

    // LISTS-2.5, LISTS-2.8.
    case "a list of components takes references, nesting and an index that changes" {
        doenet r#"<graph>
                    <circle name="c1" center="(0,0)" radius="1"/><circle name="c2" center="(2,0)" radius="3"/>
                    <list name="refs">$c1 $c2</list>
                    <list name="l"><line through="(0,0) (1,1)"/>
                      <list><line through="(0,1) (1,3)"/><line through="(0,1) (1,4)"/></list></list>
                    <list name="flat"><line through="(0,0) (1,1)"/><line through="(0,1) (1,3)"/></list>
                  </graph>
                  <number name="r2">$refs[2].radius</number>
                  <number name="s3">$l[3].slope</number>
                  <numberInput name="k" value="2"><label>k</label></numberInput>
                  <number name="sk">$flat[$k].slope</number>
                  <list name="empty" type="line"/>"#;
        // An index from an input can name nothing: a permanent info (#3949).
        diagnostics["doenet-i0054"]
        expect {
            "r2.value" = 3, "refs.numItems" = 2, "s3.value" = 3, "l.numItems" = 3,
            "sk.value" = 2, "empty.numItems" = 0,
        }
        request { "k.value" = 1 }
        expect { "sk.value" = 1 }
        request { "k.value" = 5 }
        expect { "sk.value" = crate::program::MISSING }
    }

    case "a type naming no object or content is an error, ignored" {
        doenet r#"<list name="l" type="group"/>"#;
        diagnostics["doenet-e0099"]
    }

    case "items not of the type named are an error" {
        doenet r#"<list name="l" type="line"><p>a</p></list>"#;
        diagnostics["doenet-e0076"]
    }

    // LISTS-2.3: a list's `unordered` is its own property, which an
    // extend carries.
    case "a list's unordered" {
        doenet r#"<list name="l" unordered>1 2</list><list name="l2" extend="$l"/>"#;
        expect { "l.unordered" = 1, "l2.unordered" = 1 }
    }

    // A label written in a list of texts is an entry, its text, as in a
    // `<text>` (#3163).
    case "a label in a list of texts is its text" {
        doenet r#"<list name="l" type="text"><label>hi</label> x</list>"#;
        expect { "l.numItems" = 2, "l.text" = "hi, x" }
    }

    // A name inside a copy of a copy of a list is the component of that
    // name in the list the chain copies, and from an iteration, one outside
    // the repeat: the same in every iteration; through a clone of such a
    // copy in an extend of its paragraph, the same (#4437).
    case "a name inside a copy of a copy of a list, and from an iteration" {
        doenet r#"<list name="l" type="math"><number name="h">5</number> 2</list>
                  <list name="c1" copy="$l"/><list name="c2" copy="$c1"/><list name="c3" extend="$c2"/>
                  <number name="a">$c3.h</number>
                  <repeatForSequence name="r" length="2"><list name="d" copy="$c1"/><number name="m">$d.h</number></repeatForSequence>
                  <number name="b">$r[2].m</number>
                  <p name="P"><list name="Q" extend="$c1"/></p><p name="Pe" extend="$P"/>
                  <number name="e">$Pe.Q.h</number>"#;
        expect { "a.value" = 5, "b.value" = 5, "e.value" = 5 }
        diagnostics []
    }

    // After an index, a name inside an iteration's copy is that copy's own
    // component (COPIES-1.1, #4437, #4438).
    case "a name inside a copy in an iteration an index names" {
        doenet r#"<list name="l" type="math"><number name="h">5</number> 2</list>
                  <repeatForSequence name="r" length="2"><list name="d" copy="$l"/></repeatForSequence>
                  <number name="b">$r[2].d.h</number>"#;
        expect { "b.value" = 5 }
        diagnostics []
    }

    // Past the iterations the repeat makes there is no copy to name in.
    case "a name inside a copy in an iteration the repeat never makes" {
        doenet r#"<list name="l" type="math"><number name="h">5</number> 2</list>
                  <repeatForSequence name="r" length="2"><list name="d" copy="$l"/></repeatForSequence>
                  <number name="b">$r[3].d.h</number>"#;
        expect { "l.numItems" = 2 }
        diagnostics ["cells-no-entry"]
    }

    // A list of numbers or of texts takes no setting for reading maths:
    // an error at each, and the list is made without it (LISTS-2.8).
    case "only a list of maths takes the settings that read its text" {
        doenet r#"<list name="n" type="number" splitSymbols="false">1 2</list>
                  <list name="t" type="text" parseScientificNotation>2E3 ab</list>
                  <list name="m" type="math" splitSymbols="false" functionSymbols="g" parseScientificNotation>2E3 ab</list>"#;
        diagnostics["cells-unsupported-attribute", "cells-unsupported-attribute"]
    }

    // An index that is an entry of a list of maths is the number the entry
    // is, where it read another item, and values side by side in an index
    // are their product, as in math.
    case "an index that is an entry of a list, and a product" {
        doenet r#"<list name="l">2 3 1</list><list name="u" type="math">2 3</list>
                  <number name="i">3</number><number name="j">1</number>
                  <repeat name="r" for="4 5 6" valueName="v"><number name="k">$v</number></repeat>
                  <number name="a">$r[$l[2]].k</number><number name="b">$l[$l[1]]</number>
                  <number name="c">$r[$u[$j]].k</number><number name="d">$r[$i$j].k</number><number name="e">$r[2$j].k</number>"#;
        expect { "a.value" = 6, "b.value" = 3, "c.value" = 5, "d.value" = 6, "e.value" = 5 }
    }

    // How numbers show is no attribute of a list that holds none
    // (DIAGNOSTICS-2.8, #4532); one that may hold them takes it.
    case "a digits attribute on a list of no numbers is an error" {
        doenet r#"<list type="text" displayDigits="3">a b</list><list displayDigits="3"><p>a</p><p>b</p></list>
                  <list displayDigits="3">1.23456 2</list><list displayDigits="2"><group><number>1.234</number></group></list>"#;
        diagnostics["cells-unsupported-attribute", "cells-unsupported-attribute"]
    }

    // An object's tag, or `content`, is a list's type in any letter case,
    // with a warning (LISTS-2.8, TYPES-2.5; #4692).
    case "an object tag or content in another letter case" {
        doenet r#"<list name="a" type="Atom"><atom symbol="H"/></list><list name="c" type="Content"><p>one</p></list>"#;
        expect { "a.numItems" = 1, "c.numItems" = 1 }
        diagnostics["doenet-w0197", "doenet-w0197"]
    }

    // A list of content takes no value and no object (#4692), and neither
    // it nor a list of objects reads text (#4693).
    case "what a list of content or of objects doesn't take" {
        doenet r#"<list type="content"><p>one</p><math>x</math></list><list type="content"><p>a</p><atom symbol="H"/></list>
                  <list type="atom"><atom symbol="H"/> hello</list><list type="line">a b</list>"#;
        diagnostics["doenet-e0076", "doenet-e0076", "doenet-e0076", "doenet-e0076"]
    }

    // A list of objects read in another, by a reference, written in it or
    // by an extend of it, is of its type, empty too (TYPES-2.1; #4694).
    case "a list of objects read in another has its type" {
        doenet r#"<list name="l" type="polygon"><triangle/></list><list name="ea" type="atom"/><list name="ee" extend="$ea"/>
                  <list name="ok" type="polygon">$l <list type="triangle"><triangle/></list></list>
                  <list name="h">$ea <atom symbol="H"/></list>"#;
        expect { "ok.numItems" = 2, "h.numItems" = 1 }
        diagnostics []
    }

    case "a list of objects read in one of another type" {
        doenet r#"<list name="l" type="polygon"><triangle/></list><list name="ea" type="atom"/><list name="ee" extend="$ea"/>
                  <list type="triangle">$l</list><list type="triangle"><list type="polygon"><triangle/></list></list>
                  <list>$ea <p>a</p></list><list>$ee <p>a</p></list>"#;
        diagnostics["doenet-e0076", "doenet-e0076", "doenet-e0076", "doenet-e0076"]
    }

    // A repeat over a list of texts, each read in a number: the text an
    // iteration names is made, and writes no `isLatex`; the load panicked.
    case "a text of a list read as a number in a repeat over it" {
        doenet r#"<list name="r" type="text">1 ab</list>
                  <repeat name="s" for="$r" valueName="q"><number name="k">$q+1</number></repeat>
                  <repeatForSequence name="t" length="2" valueName="v"><text>$v</text></repeatForSequence>
                  <repeat name="u" for="$t" valueName="q"><number name="k">2$q</number></repeat>
                  <number name="a">$s[1].k</number><number name="b">$u[2].k</number>"#;
        expect { "a.value" = 2, "b.value" = 4 }
    }
}
