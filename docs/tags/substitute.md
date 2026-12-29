# `<substitute>`

What a `<substitute>` makes: a math, or a text, with every place one thing is in it replaced by
another. This is a tag spec ([README](README.md)): each statement has an id from what it says, and
under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with other tags is the principles': `$s` is the math or the text it makes, and a tag
made from it is that one (REFERENCES-2.2); an extend of it is the same one again, and can't write
what decides it, its content, `type`, `match`, `replacement` and the rest (REFERENCES-1.9); a copy
is its DoenetML written again, with what the copy writes in place of the source's (COPIES-1.1,
COPIES-1.10); `simplify` is a math's (math.simplify).

## The value

### substitute.math: every place a symbol is in a math holds the replacement

**Statement.** A substitute reads its content as a math, and its value is that math with
`replacement` in every place the symbol `match` is. The replacement is put in as one piece, so in
`x^2` a sum is squared whole, `(y + 1)^2`. A symbol with a subscript is a symbol of its own: `x`
isn't replaced in `x_1`, and `x_1` is replaced by a match of `x_1`. A function's name is a symbol
too. `match` is one symbol, with or without a subscript. Anything else written there, a number, a
power, a product or a sum, is an error at `match` (DIAGNOSTICS-2.8), with an error box in the
substitute's place; where a reader could make it something else, there is an info at load
(DIAGNOSTICS-2.9), and while it isn't one symbol the substitute shows its content unchanged. The result isn't simplified unless `simplify` says so (substitute.display). A
substitute in a substitute replaces in what the inner one makes. Content written as a tag, a
`<math>` or a `<text>`, is read as a math the same way.

```yaml case
name: every place of a symbol, in text, in a math and in a substitute
doenetML: |
    <p name="p"><substitute name="s" match="x" replacement="b">alpha+x^2</substitute>|<substitute type="math" match="x" replacement="b"><substitute match="alpha" replacement="d"><math>x^2+alpha+x/alpha</math></substitute></substitute>|<substitute match="x" replacement="y"><text>x+1</text></substitute></p>
    <p name="q">$s|$s.value</p>
expect: { showsOf: [{ name: p, shows: "\\alpha + b^{2}|b^{2} + d + \\frac{b}{d}|y + 1" }, { name: q, shows: "\\alpha + b^{2}|\\alpha + b^{2}" }] }
```

```yaml case
name: a replacement of several terms is one piece, and a symbol with a subscript is its own
doenetML: |
    <p><substitute match="x" replacement="y+1">x^2+2x</substitute>|<substitute match="x" replacement="y_3">x_1+x</substitute>|<substitute match="x_1" replacement="y">x_1+x+x_2</substitute>|<substitute match="f" replacement="g">f(x)+f</substitute></p>
expect: { shows: "(y + 1)^{2} + 2 (y + 1)|x_{1} + y_{3}|y + x + x_{2}|g(x) + g" }
```

```yaml case
name: a match that isn't one symbol is an error at it, a number, a power, a product, a sum or a reference to one
principle: DIAGNOSTICS-2.8
doenetML: |
    <setup><math name="sq">x^2</math></setup>
    <p name="p">[<substitute match="1" replacement="2">x+1</substitute>|<substitute match="x^2" replacement="y">x^2+x</substitute>|<substitute match="xy" replacement="z">xy+x</substitute>|<substitute match="x+1" replacement="z">x+1</substitute>|<substitute match="$sq" replacement="y">x^2+x</substitute>|<substitute match="x" replacement="y">x^2+x</substitute>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|y^{2} + y]" }]
    diagnostics:
        - { level: error, marks: 'match="1"' }
        - { level: error, marks: 'match="x^2"' }
        - { level: error, marks: 'match="xy"' }
        - { level: error, marks: 'match="x+1"' }
        - { level: error, marks: 'match="$sq"' }
expectedFailures:
    js:
        ref: "#5420"
        reason: "nothing is replaced, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "match=\"1\""'
            - 'after the load: no error at "match=\"x^2\""'
            - 'after the load: no error at "match=\"xy\""'
            - 'after the load: no error at "match=\"x+1\""'
            - 'after the load: no error at "match=\"$sq\""'
    cells:
        ref: "#5420"
        reason: "nothing is replaced, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "match=\"1\""'
            - 'after the load: no error at "match=\"x^2\""'
            - 'after the load: no error at "match=\"xy\""'
            - 'after the load: no error at "match=\"x+1\""'
            - 'after the load: no error at "match=\"$sq\""'
```

```yaml case
name: a match from an input is an info at load, as a reader could make it more than one symbol
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="mi" prefill="x"/><p name="p"><substitute match="$mi" replacement="z">x+y+x_1</substitute></p>
expect: { showsOf: [{ name: p, shows: "z + y + x_{1}" }], diagnostics: [{ level: info, marks: 'match="$mi"' }] }
steps:
    - { do: typeMath, name: mi, value: "x_1", expect: { showsOf: [{ name: p, shows: "x + y + z" }] } }
    - { do: typeMath, name: mi, value: "x+y", expect: { showsOf: [{ name: p, shows: "x + y + x_{1}" }] } }
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "x + y + x_{1}" }] } }
    - { do: typeMath, name: mi, value: "", expect: { showsOf: [{ name: p, shows: "x + y + x_{1}" }] } }
    - { do: typeMath, name: mi, value: "y", expect: { showsOf: [{ name: p, shows: "x + z + x_{1}" }] } }
expectedFailures:
    js:
        ref: "#5420"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$mi\""'
    cells:
        ref: "#5420"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$mi\""'
```

### substitute.text: with `type="text"`, every place a text is in a text holds the replacement

**Statement.** With `type="text"` a substitute reads its content, `match` and `replacement` as
texts, and its value is the text with `replacement` in every place `match` is, inside a word too,
in whatever case it is written there. A space in `match` or `replacement` is part of it. An empty
`replacement` is an empty text, so each match is deleted. Content
written as a math is read as its text.

```yaml case
name: every place of a text, in any case and inside a word, a space counted
doenetML: |
    <p>[<substitute name="s" type="text" match="Be" replacement="cHe"> Big banana BerAtes brown bErry. </substitute>]|<substitute type="text" match="Be" replacement="cHe"><substitute type="text" match=" berateS " replacement=" chideS"><text>Big banana BerAtes brown bErry.</text></substitute></substitute>|<substitute type="text" match="b" replacement="c">Big babana</substitute>|<substitute type="text" match="x" replacement="y"><math>x+1</math></substitute></p>
    <p>[$s]</p>
expect: { shows: "[ Big banana cHerAtes brown cHerry. ]|Big banana chideSbrown cHerry.|cig cacana|y + 1 [ Big banana cHerAtes brown cHerry. ]" }
```

```yaml case
name: an empty replacement deletes each match, with no diagnostic
doenetML: |
    <p>[<substitute type="text" match="a" replacement="">banana</substitute>]|[<substitute type="text" match=" " replacement="">a b c</substitute>]</p>
expect: { shows: "[bnn]|[abc]" }
```

```yaml case
name: a dollar sign in the replacement is itself
doenetML: |
    <p><substitute type="text" match="x" replacement="$$">axb</substitute>|<substitute type="text" match="x" replacement="[$&amp;]">axb</substitute>|<substitute type="text" match="x" replacement="US$">axb</substitute></p>
expect: { shows: "a$$b|a[$&]b|aUS$b" }
expectedFailures:
    js:
        ref: "#5370"
        reason: "$$ and $& are read as patterns"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5370"
        reason: "$$ and $& are read as patterns"
        fails:
            - "after the load: shows"
```

### substitute.whole-word: with `matchWholeWord`, only a match that begins and ends at the edge of a word is replaced

**Statement.** With `matchWholeWord` a match in a text is replaced only where it begins and ends at
the edge of a word, a place between a letter, a digit or `_` and anything else. So `Be` isn't
replaced in `BerAtes`, and a match that begins or ends with a space must have a word on the space's
other side: `" berateS "` is replaced between two words, with its spaces.

```yaml case
name: a match inside a word isn't replaced, and one with spaces is where words are beside them
doenetML: |
    <p><substitute matchWholeWord type="text" match="Be" replacement="cHe">Big banana BerAtes brown bErry.</substitute>|<substitute matchWholeWord type="text" match="berateS" replacement="chideS">Big banana BerAtes brown bErry.</substitute>|<substitute matchWholeWord type="text" match=" Be" replacement="cHe">Big banana BerAtes brown bErry.</substitute>|<substitute matchWholeWord type="text" match=" berateS " replacement="chideS">Big banana BerAtes brown bErry.</substitute></p>
expect: { shows: "Big banana BerAtes brown bErry.|Big banana chideS brown bErry.|Big banana BerAtes brown bErry.|Big bananachideSbrown bErry." }
```

```yaml case
name: an accented letter is a letter, not the edge of a word
doenetML: |
    <p><substitute matchWholeWord type="text" match="caf" replacement="Z">café caf</substitute></p>
expect: { shows: "café Z" }
expectedFailures:
    js:
        ref: "#5371"
        reason: "an accented letter is the edge of a word"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5371"
        reason: "an accented letter is the edge of a word"
        fails:
            - "after the load: shows"
```

### substitute.case: `matchCase` replaces only a match in the case written, and `preserveCase` gives the replacement the match's case

**Statement.** With `matchCase` a match in a text is replaced only where it is in the case `match`
is written in. With `preserveCase` the replacement takes the case of each match it replaces: all
lower case for a match in lower case, all capitals for one in capitals, and otherwise its first
letter takes the case of the match's first letter, and the rest are as `replacement` writes them.

```yaml case
name: matchCase replaces only the case written
doenetML: |
    <p><substitute matchCase type="text" match="Be" replacement="cHe">Big banana BerAtes brown bErry.</substitute>|<substitute matchCase type="text" match="bE" replacement="cHe">Big banana BerAtes brown bErry.</substitute></p>
expect: { shows: "Big banana cHerAtes brown bErry.|Big banana BerAtes brown cHerry." }
```

```yaml case
name: preserveCase gives the replacement the case of what it replaces
doenetML: |
    <p><substitute preserveCase type="text" match="word" replacement="new">A word WORD Word wOrD WoRd.</substitute>|<substitute preserveCase type="text" match="word" replacement="NEW">A word WORD Word wOrD WoRd.</substitute>|<substitute preserveCase type="text" match="word" replacement="NeW">A word WORD Word wOrD WoRd.</substitute></p>
expect: { shows: "A new NEW New new New.|A new NEW NEW nEW NEW.|A new NEW NeW neW NeW." }
```

### substitute.follows: it follows its content, what it matches and what it puts in

**Statement.** A substitute whose content, `match`, `replacement` or another attribute comes from a
value follows it (VALUES-1.1). A `match` that isn't in the content replaces nothing, with no
diagnostic. There is an info at a `match` or a `replacement` a reader can clear (DIAGNOSTICS-2.9).

```yaml case
name: a math follows its content, match, replacement and simplify
doenetML: |
    <mathInput name="o" prefill="y+x^2"/><mathInput name="m" prefill="x"/><mathInput name="r" prefill="b"/><textInput name="t" prefill="none"/>
    <p name="p"><substitute match="$m" replacement="$r">$o</substitute></p><p name="q"><substitute match="x" replacement="y" simplify="$t">x+y</substitute></p>
expect: { showsOf: [{ name: p, shows: "y + b^{2}" }, { name: q, shows: "y + y" }], diagnostics: [{ level: info, marks: 'match="$m"' }, { level: info, marks: 'replacement="$r"' }, { level: info, marks: 'simplify="$t"' }] }
steps:
    - { do: typeMath, name: o, value: "q/x", expect: { showsOf: [{ name: p, shows: "\\frac{q}{b}" }] } }
    - { do: typeMath, name: m, value: "c", expect: { showsOf: [{ name: p, shows: "\\frac{q}{x}" }] } }
    - { do: typeMath, name: m, value: "q", expect: { showsOf: [{ name: p, shows: "\\frac{b}{x}" }] } }
    - { do: typeMath, name: r, value: "m^2", expect: { showsOf: [{ name: p, shows: "\\frac{m^{2}}{x}" }] } }
    - { do: typeText, name: t, value: "full", expect: { showsOf: [{ name: q, shows: "2 y" }] } }
    - { do: typeText, name: t, value: "false", expect: { showsOf: [{ name: q, shows: "y + y" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "match=\"$m\""'
            - 'no info at "replacement=\"$r\""'
            - 'no info at "simplify=\"$t\""'
            - 'unexpected info doenet-i0048 at "<substitute match=\"x\" replacement=\"y\" simplify=\"$t\">x+y</substitute>"'
    cells:
        ref: "#5362, #5180"
        reason: "simplify can't be written with a reference; no info at load where a reader could cause it"
        fails:
            - "after the load: q shows"
            - 'no info at "match=\"$m\""'
            - 'no info at "replacement=\"$r\""'
            - 'no info at "simplify=\"$t\""'
            - 'unexpected error doenet-e0090 at "simplify=\"$t\""'
            - "after step 5 (typeText): q shows"
            - "after step 6 (typeText): q shows"
```

```yaml case
name: a text follows its content, match and replacement
doenetML: |
    <textInput name="o" prefill="Big banana BerAtes brown bErry."/><textInput name="m" prefill="Be"/><textInput name="r" prefill="cHe"/>
    <p name="p"><substitute type="text" match="$m" replacement="$r"><text>$o</text></substitute></p>
expect: { showsOf: [{ name: p, shows: "Big banana cHerAtes brown cHerry." }], diagnostics: [{ level: info, marks: 'match="$m"' }, { level: info, marks: 'replacement="$r"' }] }
steps:
    - { do: typeText, name: o, value: "The bicycle belongs to me.", expect: { showsOf: [{ name: p, shows: "The bicycle cHelongs to me." }] } }
    - { do: typeText, name: m, value: "bike", expect: { showsOf: [{ name: p, shows: "The bicycle belongs to me." }] } }
    - { do: typeText, name: m, value: "e b", expect: { showsOf: [{ name: p, shows: "ThcHeicyclcHeelongs to me." }] } }
    - { do: typeText, name: m, value: "bicycle", expect: {} }
    - { do: typeText, name: r, value: "scooter", expect: { showsOf: [{ name: p, shows: "The scooter belongs to me." }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$m\""'
            - 'no info at "replacement=\"$r\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$m\""'
            - 'no info at "replacement=\"$r\""'
```

### substitute.display: a math is simplified as `simplify` says, and rounded as its content is unless it says otherwise

**Statement.** `simplify` on a substitute simplifies the math it makes, as on a `<math>`
(math.simplify), and nothing is simplified without it. The math is rounded for display as the math
in the substitute is, by `displayDigits`, `displayDecimals` and `padZeros`, each the content's
unless written on the substitute. A `<math>` made from the substitute may write its own
(INHERITANCE-1.8). A `displayDigits` or a `displayDecimals` written on either replaces the other.

```yaml case
name: simplify is none unless written, and full with no value
principle: math.simplify
doenetML: |
    <p><substitute match="x" replacement="y">x+y</substitute>|<substitute match="x" replacement="y" simplify>x+y</substitute>|<substitute match="x" replacement="y" simplify="full">x+y</substitute>|<substitute match="x" replacement="2" simplify="numbers">x+3+z+z</substitute></p>
expect: { shows: "y + y|2 y|2 y|z + z + 5" }
```

```yaml case
name: it rounds as its content does unless it writes its own, and a math made from it may write its own
principle: INHERITANCE-1.8
doenetML: |
    <setup><math name="o">ax+847.29418392+5y</math><math name="g" displayDigits="3">$o</math><math name="d" displayDecimals="3">$o</math><math name="z" padZeros>$o</math></setup>
    <p name="p1"><substitute match="a" replacement="0.07394918">$o</substitute>|<substitute match="a" replacement="0.07394918" name="k" displayDigits="4">$o</substitute>|<substitute match="a" replacement="0.07394918" name="c" displayDecimals="4">$o</substitute>|<substitute match="a" replacement="0.07394918" padZeros>$o</substitute></p>
    <p name="p2"><substitute match="a" replacement="0.07394918">$g</substitute>|<substitute match="a" replacement="0.07394918" displayDigits="4">$g</substitute>|<substitute match="a" replacement="0.07394918" displayDecimals="4">$g</substitute>|<substitute match="a" replacement="0.07394918" padZeros>$g</substitute></p>
    <p name="p3"><substitute match="a" replacement="0.07394918">$d</substitute>|<substitute match="a" replacement="0.07394918" displayDigits="4">$d</substitute>|<substitute match="a" replacement="0.07394918" displayDecimals="4">$d</substitute>|<substitute match="a" replacement="0.07394918" padZeros>$d</substitute></p>
    <p name="p4"><substitute match="a" replacement="0.07394918">$z</substitute>|<substitute match="a" replacement="0.07394918" name="zk" displayDigits="4">$z</substitute>|<substitute match="a" replacement="0.07394918" name="zc" displayDecimals="4">$z</substitute>|<substitute match="a" replacement="0.07394918" padZeros="false">$z</substitute></p>
    <p name="p5"><math extend="$c" displayDigits="4"/>|<math extend="$k" displayDecimals="4"/>|<math extend="$zk" displayDecimals="4"/>|<math extend="$zc" displayDigits="4"/></p>
expect:
    showsOf:
        - { name: p1, shows: "0.0739 x + 847.29 + 5 y|0.07395 x + 847.3 + 5 y|0.0739 x + 847.2942 + 5 y|0.0739 x + 847.29 + 5.00 y" }
        - { name: p2, shows: "0.0739 x + 847 + 5 y|0.07395 x + 847.3 + 5 y|0.0739 x + 847.2942 + 5 y|0.0739 x + 847 + 5.00 y" }
        - { name: p3, shows: "0.074 x + 847.294 + 5 y|0.07395 x + 847.3 + 5 y|0.0739 x + 847.2942 + 5 y|0.074 x + 847.294 + 5.000 y" }
        - { name: p4, shows: "0.0739 x + 847.29 + 5.00 y|0.07395 x + 847.3 + 5.000 y|0.0739 x + 847.2942 + 5.0000 y|0.0739 x + 847.29 + 5 y" }
        - { name: p5, shows: "0.07395 x + 847.3 + 5 y|0.0739 x + 847.2942 + 5 y|0.0739 x + 847.2942 + 5.0000 y|0.07395 x + 847.3 + 5.000 y" }
```

## Changing it

### substitute.change: a change to what it makes goes back to its content, with the match in place of the replacement

**Statement.** A change to the math or the text a substitute makes, by an input bound to it, goes to
its content (INTERACTION-1.2), which becomes the new value with `match`, as it is written, in every
place `replacement` is. It is made only where what was replaced can be told from what wasn't. In a
math, `match` and `replacement` must each be one symbol, with or without a subscript. In a math or a
text,
the replacement must not be in the content already, since a place that held it before the
substitution couldn't be told from one that was replaced; and the new value must not hold the
match, which the substitute would replace. Otherwise the change isn't made. What counts as a match
or a replacement here is what `matchCase`, `matchWholeWord` and `preserveCase` make of them
(substitute.case, substitute.whole-word).

```yaml case
name: a value typed into an input bound to a math substitute goes to its content, unless the replacement was there already, isn't one symbol, or the value holds the match
principle: INTERACTION-1.2
doenetML: |
    <mathInput name="o" prefill="x^2+2x+3y"/><setup><math name="o2">$o</math></setup><mathInput name="m" prefill="x"/><mathInput name="r" prefill="b"/>
    <setup><substitute name="s" match="$m" replacement="$r">$o2</substitute></setup><mathInput name="i" bindValueTo="$s"/>
    <p name="p">$o2|$s</p>
expect: { showsOf: [{ name: p, shows: "x^{2} + 2 x + 3 y|b^{2} + 2 b + 3 y" }], diagnostics: [{ level: info, marks: 'match="$m"' }, { level: info, marks: 'replacement="$r"' }] }
steps:
    - { do: typeMath, name: i, value: "b^2+2b+3v/b", expect: { showsOf: [{ name: p, shows: "x^{2} + 2 x + \\frac{3 v}{x}|b^{2} + 2 b + \\frac{3 v}{b}" }] } }
    - { do: typeMath, name: r, value: "v", expect: { showsOf: [{ name: p, shows: "x^{2} + 2 x + \\frac{3 v}{x}|v^{2} + 2 v + \\frac{3 v}{v}" }] } }
    - { do: typeMath, name: i, value: "v^2+7", expect: { showsOf: [{ name: p, shows: "x^{2} + 2 x + \\frac{3 v}{x}|v^{2} + 2 v + \\frac{3 v}{v}" }] } }
    - { do: typeMath, name: o, value: "x^2+3u/x", expect: { showsOf: [{ name: p, shows: "x^{2} + \\frac{3 u}{x}|v^{2} + \\frac{3 u}{v}" }] } }
    - { do: typeMath, name: i, value: "v^5+3u/v", expect: { showsOf: [{ name: p, shows: "x^{5} + \\frac{3 u}{x}|v^{5} + \\frac{3 u}{v}" }] } }
    - { do: typeMath, name: r, value: "v+1", expect: { showsOf: [{ name: p, shows: "x^{5} + \\frac{3 u}{x}|(v + 1)^{5} + \\frac{3 u}{v + 1}" }] } }
    - { do: typeMath, name: i, value: "7(v+1)^5", expect: { showsOf: [{ name: p, shows: "x^{5} + \\frac{3 u}{x}|(v + 1)^{5} + \\frac{3 u}{v + 1}" }] } }
    - { do: typeMath, name: r, value: "v_3", expect: { showsOf: [{ name: p, shows: "x^{5} + \\frac{3 u}{x}|v_{3}^{5} + \\frac{3 u}{v_{3}}" }] } }
    - { do: typeMath, name: i, value: "v_9^5+3u/v_3", expect: { showsOf: [{ name: p, shows: "v_{9}^{5} + \\frac{3 u}{x}|v_{9}^{5} + \\frac{3 u}{v_{3}}" }] } }
    - { do: typeMath, name: m, value: "v_9", expect: { showsOf: [{ name: p, shows: "v_{9}^{5} + \\frac{3 u}{x}|v_{3}^{5} + \\frac{3 u}{x}" }] } }
    - { do: typeMath, name: i, value: "v_3^5+3u/v_3", expect: { showsOf: [{ name: p, shows: "v_{9}^{5} + \\frac{3 u}{v_{9}}|v_{3}^{5} + \\frac{3 u}{v_{3}}" }] } }
    - { do: typeMath, name: i, value: "v_3^5+v_9", expect: { showsOf: [{ name: p, shows: "v_{9}^{5} + \\frac{3 u}{v_{9}}|v_{3}^{5} + \\frac{3 u}{v_{3}}" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$m\""'
            - 'no info at "replacement=\"$r\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$m\""'
            - 'no info at "replacement=\"$r\""'
```

```yaml case
name: a function's name is a symbol, so a value holding the match as one, and a change to a content holding the replacement as one, are refused
principle: INTERACTION-1.2
doenetML: |
    <setup><math name="o">f(x)+f</math><substitute name="s" match="f" replacement="g">$o</substitute><math name="q">g(x)+f</math><substitute name="t" match="f" replacement="g">$q</substitute></setup>
    <mathInput name="i" bindValueTo="$s"/><mathInput name="j" bindValueTo="$t"/><p name="p">$o|$s|$q|$t</p>
expect: { showsOf: [{ name: p, shows: "f(x) + f|g(x) + g|g(x) + f|g(x) + g" }] }
steps:
    - { do: typeMath, name: i, value: "g(x)+f(2)", expect: { showsOf: [{ name: p, shows: "f(x) + f|g(x) + g|g(x) + f|g(x) + g" }] } }
    - { do: typeMath, name: j, value: "g(x)+2g", expect: { showsOf: [{ name: p, shows: "f(x) + f|g(x) + g|g(x) + f|g(x) + g" }] } }
    - { do: typeMath, name: i, value: "g(x)+2", expect: { showsOf: [{ name: p, shows: "f(x) + 2|g(x) + 2|g(x) + f|g(x) + g" }] } }
expectedFailures:
    js:
        ref: "#5372"
        reason: "each change is made"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
    cells:
        ref: "#5372"
        reason: "each change is made"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
```

```yaml case
name: a value typed into an input bound to a text substitute goes to its content, unless the replacement was there already or the value holds the match
principle: INTERACTION-1.2
doenetML: |
    <textInput name="o" prefill="hello thereHello"/><setup><text name="o2">$o</text></setup><textInput name="m" prefill="hello"/><textInput name="r" prefill="bye"/>
    <setup><substitute type="text" name="s" match="$m" replacement="$r">$o2</substitute></setup><textInput name="i" bindValueTo="$s"/>
    <p name="p">$o2|$s</p>
expect: { showsOf: [{ name: p, shows: "hello thereHello|bye therebye" }], diagnostics: [{ level: info, marks: 'match="$m"' }, { level: info, marks: 'replacement="$r"' }] }
steps:
    - { do: typeText, name: i, value: "bye therebyeBye", expect: { showsOf: [{ name: p, shows: "hello therehellohello|bye therebyebye" }] } }
    - { do: typeText, name: r, value: "There", expect: { showsOf: [{ name: p, shows: "hello therehellohello|There thereThereThere" }] } }
    - { do: typeText, name: i, value: "There thereThereThere extra", expect: { showsOf: [{ name: p, shows: "hello therehellohello|There thereThereThere" }] } }
    - { do: typeText, name: o, value: "hello thenhellohello", expect: { showsOf: [{ name: p, shows: "hello thenhellohello|There thenThereThere" }] } }
    - { do: typeText, name: i, value: "There thenThereThe", expect: { showsOf: [{ name: p, shows: "hello thenhelloThe|There thenThereThe" }] } }
    - { do: typeText, name: i, value: "There thenThereTheHELLO", expect: { showsOf: [{ name: p, shows: "hello thenhelloThe|There thenThereThe" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$m\""'
            - 'no info at "replacement=\"$r\""'
    cells:
        ref: "#5360, #5180"
        reason: "a change to a text substitute isn't made; no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$m\""'
            - 'no info at "replacement=\"$r\""'
            - "after step 1 (typeText): p shows"
            - "after step 2 (typeText): p shows"
            - "after step 3 (typeText): p shows"
            - "after step 5 (typeText): p shows"
            - "after step 6 (typeText): p shows"
```

```yaml case
name: with matchWholeWord, matchCase and preserveCase, a change goes back only where each still tells the match and the replacement apart
principle: INTERACTION-1.2
doenetML: |
    <textInput name="o" prefill="hello thenhelloThe"/><setup><text name="o2">$o</text></setup><textInput name="m" prefill="hello"/><booleanInput name="c"/><booleanInput name="k"/>
    <setup><substitute type="text" name="s" match="$m" replacement="Then" matchWholeWord matchCase="$c" preserveCase="$k">$o2</substitute></setup><textInput name="i" bindValueTo="$s"/>
    <p name="p">$o2|$s</p>
expect: { showsOf: [{ name: p, shows: "hello thenhelloThe|Then thenhelloThe" }], diagnostics: [{ level: info, marks: 'match="$m"' }] }
steps:
    - { do: typeText, name: i, value: "Then thenhelloThere", expect: { showsOf: [{ name: p, shows: "hello thenhelloThere|Then thenhelloThere" }] } }
    - { do: typeText, name: i, value: "Then then hello There", expect: { showsOf: [{ name: p, shows: "hello thenhelloThere|Then thenhelloThere" }] } }
    - { do: typeText, name: o, value: "hello then helloThere", expect: { showsOf: [{ name: p, shows: "hello then helloThere|Then then helloThere" }] } }
    - { do: typeText, name: i, value: "Then then helloTherenothing", expect: { showsOf: [{ name: p, shows: "hello then helloThere|Then then helloThere" }] } }
    - { do: setBoolean, name: c, value: true, expect: { showsOf: [{ name: p, shows: "hello then helloThere|Then then helloThere" }] } }
    - { do: typeText, name: i, value: "Then then helloThere Hello", expect: { showsOf: [{ name: p, shows: "hello then helloThere Hello|Then then helloThere Hello" }] } }
    - { do: typeText, name: i, value: "Then then helloThere Hello hello", expect: { showsOf: [{ name: p, shows: "hello then helloThere Hello|Then then helloThere Hello" }] } }
    - { do: typeText, name: i, value: "then Then helloThere Hello", expect: { showsOf: [{ name: p, shows: "then hello helloThere Hello|then Then helloThere Hello" }] } }
    - { do: setBoolean, name: k, value: true, expect: { showsOf: [{ name: p, shows: "then hello helloThere Hello|then then helloThere Hello" }] } }
    - { do: typeText, name: i, value: "then then helloThere Hello more", expect: { showsOf: [{ name: p, shows: "then hello helloThere Hello|then then helloThere Hello" }] } }
    - { do: typeText, name: m, value: "Hello", expect: { showsOf: [{ name: p, shows: "then hello helloThere Hello|then hello helloThere Then" }] } }
    - { do: typeText, name: i, value: "Then HELLO THEN helloThere Then", expect: { showsOf: [{ name: p, shows: "Hello HELLO THEN helloThere Hello|Then HELLO THEN helloThere Then" }] } }
    - { do: typeText, name: m, value: "HELLO", expect: { showsOf: [{ name: p, shows: "Hello HELLO THEN helloThere Hello|Hello THEN THEN helloThere Hello" }] } }
    - { do: typeText, name: i, value: "Hello THEN more", expect: { showsOf: [{ name: p, shows: "Hello HELLO THEN helloThere Hello|Hello THEN THEN helloThere Hello" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$m\""'
    cells:
        ref: "#5360, #5180"
        reason: "a change to a text substitute isn't made; no info at load where a reader could cause it"
        fails:
            - 'no info at "match=\"$m\""'
            - "after step 1 (typeText): p shows"
            - "after step 2 (typeText): p shows"
            - "after step 6 (typeText): p shows"
            - "after step 7 (typeText): p shows"
            - "after step 8 (typeText): p shows"
            - "after step 9 (setBoolean): p shows"
            - "after step 10 (typeText): p shows"
            - "after step 11 (typeText): p shows"
            - "after step 12 (typeText): p shows"
            - "after step 13 (typeText): p shows"
            - "after step 14 (typeText): p shows"
```

## Diagnostics

### substitute.type: its type is math or text, in any letter case, and any other is an error

**Statement.** `type` is `math`, the default, or `text`, read without regard to case or to spaces
around it. Any other is an error at the attribute, and the substitute is made as a math, as if `type`
weren't written, with an error box after it; an empty one is a warning at it, and is read as not
written (DIAGNOSTICS-2.8). The type is `match`'s and `replacement`'s too, so nothing more is reported.

```yaml case
name: a type in another case or with spaces around it is that type
doenetML: |
    <p><substitute type="TEXT" match="x" replacement="y">xz</substitute>|<substitute type=" text " match="x" replacement="y">xz</substitute>|<substitute type="MATH" match="x" replacement="y">x+z</substitute>|<substitute type=" math " match="x" replacement="y">x+z</substitute></p>
expect: { shows: "yz|yz|y + z|y + z" }
```

```yaml case
name: an empty type is one warning at type, one that is neither is one error, and the substitute is a math
principle: [DIAGNOSTICS-2.8, DIAGNOSTICS-2.4]
doenetML: |
    <p><substitute type="" match="x" replacement="y">x+z</substitute>|<substitute type="BANANA" match="x" replacement="y"><text>x+1</text></substitute></p>
expect: { shows: "y + z|y + 1⟦⟧", diagnostics: [{ level: warning, marks: 'type=""' }, { level: error, marks: 'type="BANANA"' }] }
expectedFailures:
    js:
        ref: "#5376, #3072"
        reason: "a warning at the tag for each, with no error box"
        fails:
            - "after the load: shows"
            - 'no warning at "type=\"\""'
            - 'no error at "type=\"BANANA\""'
            - 'unexpected warning doenet-i0048 at "<substitute type=\"\" match=\"x\" replacement=\"y\">x+z</substitute>"'
            - 'unexpected warning doenet-i0048 at "<substitute type=\"BANANA\" match=\"x\" replacement=\"y\"><text>x+1</text></substitute>"'
    cells:
        ref: "#5376"
        reason: "an error at the empty type"
        fails:
            - "after the load: shows"
            - 'no warning at "type=\"\""'
            - 'unexpected error cells-bad-keyword at "type=\"\""'
```

### substitute.missing: with no `match` or no `replacement`, it is an error

**Statement.** A substitute can't work without both `match` and `replacement`: one that leaves out
either is an error at the substitute, with an error box in its place (DIAGNOSTICS-2.1). An empty
`replacement` of a text is written (substitute.text).

```yaml case
name: a substitute with no match, no replacement or neither is an error at it, of a math or a text
principle: DIAGNOSTICS-2.1
doenetML: |
    <p>[<substitute>x+1</substitute>|<substitute match="x">x+1</substitute>|<substitute type="text" replacement="bye">hello</substitute>|<substitute match="x" replacement="y">x+1</substitute>]</p>
expect:
    shows: "[⟦⟧|⟦⟧|⟦⟧|y + 1]"
    diagnostics:
        - { level: error, marks: "<substitute>x+1</substitute>" }
        - { level: error, marks: '<substitute match="x">x+1</substitute>' }
        - { level: error, marks: '<substitute type="text" replacement="bye">hello</substitute>' }
expectedFailures:
    js:
        ref: "#5361"
        reason: "no error, and its content is shown"
        fails:
            - "after the load: shows"
            - 'no error at "<substitute>x+1</substitute>"'
            - 'no error at "<substitute match=\"x\">x+1</substitute>"'
            - 'no error at "<substitute type=\"text\" replacement=\"bye\">hello</substitute>"'
    cells:
        ref: "#5361"
        reason: "no error, and its content is shown"
        fails:
            - "after the load: shows"
            - 'no error at "<substitute>x+1</substitute>"'
            - 'no error at "<substitute match=\"x\">x+1</substitute>"'
            - 'no error at "<substitute type=\"text\" replacement=\"bye\">hello</substitute>"'
```

## Open items

- **What a substitute shows while the value its `match` reads isn't one symbol**: not stated. Both cores
  show its content, with nothing replaced.
- **A substitute with nothing in it** (`<substitute match="x" replacement="y"/>`): not stated. Both cores
  show a blank, with no diagnostic.
- **An index after a reference to a substitute** (`$s[1]`): not stated. The JavaScript core shows what the
  substitute makes, the cells core a blank, neither with a diagnostic.
- **An empty `match`, or an empty `replacement` in a math**: not stated. By DIAGNOSTICS-2.8 each is read
  as not written, with a warning, and a substitute without either is an error (substitute.missing).
  Neither core gives a diagnostic: an empty `match` puts the replacement between the letters of a text,
  and an empty `replacement` in a math is a blank.
- **Settings of the other type** (`matchCase`, `matchWholeWord` or `preserveCase` on a math, `simplify` on a
  text): not stated here; by DIAGNOSTICS-2.8 each is ignored with a warning. Neither core gives one, and
  the cells core refuses `simplify` on a text.
- **The case of a replacement for a match with no letter** (`preserveCase` with `match="1"`): not stated. Both
  cores put the replacement in capitals.
