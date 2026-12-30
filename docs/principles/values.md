# Values

What a reference becomes where a value is read (in a `<math>`, a `<text>`, a condition, an
attribute), what a blank `＿` is and how it travels, and how values of different types meet.

Part of the [DoenetML principles](README.md). `VALUES-1.n` are Tier 1, author guarantees;
`VALUES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core and
the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a blank;
an input shows its value in brackets, `[x]`, and an answer shows as `[answer]`. "Type `x` in `mi`"
is a reader entering `x` in the input `mi`.

---

## A reference where a value is read

### VALUES-1.1: a reference where a value is read acts as that value written there

**Rule.** A reference inside a `<math>`, `<number>`, `<text>` or `<boolean>`, an operator or an
attribute acts as the referent's current value written at that place, read as the type the place
wants. In a `<p>` it shows the value. A value that has no reading as that type is what that type
makes of it: a math with no numeric value is `NaN` in a `<number>`. A point in a `<text>` is its
coordinates, and a vector its displacement, shown as a tuple.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">5</number><text>$n</text><math>$n + x</math>` | shows `5 5 5 + x` |
| `<number name="n">5</number><p>$n</p>` | shows `5 5` |
| `<math name="q">x</math><number>$q</number>` | shows `x NaN` |
| `<point name="P">(1,2)</point><boolean>$P = (1,2)</boolean>` | shows `(1, 2) true` |
| `<point name="P">(1,2)</point><text>$P</text>` | shows `(1, 2) (1, 2)` |
| `<vector name="v" tail="(1,1)" head="(2,4)"/><text>$v</text>` | shows `(1, 3) (1, 3)`: its displacement |
| `<number name="n">2</number><sequence length="$n"/>` | shows `2 1, 2` |
| `<number name="n">3</number><p><math>$n+1</math></p>` | shows `3 3 + 1` |
| `<point name="P">(1,2)</point><p><math simplify>2$P</math> <math>$P + 1</math></p>` | shows `(1, 2) (2, 4) (1, 2) + 1` |

**Exceptions.** A value of a type the place can't read (a boolean in a math, a text in a boolean)
is a type mix: VALUES-1.4. A text's notation, read as math: VALUES-2.7. How it is displayed:
VALUES-2.1. A reference to an input is its value: REFERENCES-1.3. What a `<collect>` finds of a
reference written inside a value component: VALUES-1.5.

**Related.** VALUES-1.4, VALUES-1.5, VALUES-2.1, VALUES-2.2, VALUES-2.7, REFERENCES-1.2,
REFERENCES-1.3, ATTRIBUTES-1.2.

**Status.** Known violations: #3254 (the JavaScript core leaves a vector out of a `<text>`, with a
warning).

**Cases.**

```yaml case
name: a number reference in a text and a math is the number's value
doenetML: <number name="n">5</number><text>$n</text><math>$n + x</math>
expect: { shows: 5 5 5 + x }
```

```yaml case
name: a reference in a p shows the value
doenetML: <number name="n">5</number><p>$n</p>
expect: { shows: 5 5 }
```

```yaml case
name: a math with no numeric value is NaN in a number
doenetML: <math name="q">x</math><number>$q</number>
expect: { shows: x NaN }
```

```yaml case
name: a point reference in a comparison compares its coordinates
doenetML: <point name="P">(1,2)</point><boolean>$P = (1,2)</boolean>
expect: { shows: "(1, 2) true" }
```

```yaml case
name: a reference in an attribute is the value
doenetML: <number name="n">2</number><sequence length="$n"/>
expect: { shows: "2 1, 2" }
```

```yaml case
name: a point in a text is its coordinates
doenetML: <point name="P">(1,2)</point><text>$P</text>
expect: { shows: "(1, 2) (1, 2)" }
```

```yaml case
name: a vector in a text is its displacement, shown as a tuple
doenetML: <vector name="v" tail="(1,1)" head="(2,4)"/><text>$v</text>
expect: { shows: "(1, 3) (1, 3)" }
expectedFailures:
    js:
        ref: "#3254"
        reason: "the `<text>` leaves the vector out (`w0107`)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0107 at "<text>$v</text>"'
```

```yaml case
name: a point in a math is its coordinates
doenetML: <point name="P">(1,2)</point><p><math simplify>2$P</math>|<math>$P + 1</math></p>
expect: { shows: "( 1, 2 ) ( 2, 4 )|( 1, 2 ) + 1" }
```

```yaml case
name: a number reference in a math is one operand, not added up
doenetML: <number name="n">3</number><p><math>$n+1</math></p>
expect: { shows: "3 3 + 1" }
```

```yaml case
name: a point read as its coordinates in a comparison and a math follows a drag, and an entry through the math moves the point
principle: INTERACTION-1.2
doenetML: <graph><point name="P">(1,2)</point></graph><boolean>$P = (3,4)</boolean><math name="m">$P</math><mathInput name="mi" bindValueTo="$m"/>
expect: { shows: "[graph] false (1,2) [(1,2)]" }
steps:
    - { do: drag, name: P, to: [3, 4], expect: { shows: "[graph] true (3,4) [(3,4)]" } }
    - { do: typeMath, name: mi, value: "(7,8)", expect: { shows: "[graph] false (7,8) [(7,8)]", renders: { P: { coords: [7, 8] } } } }
```

```yaml case
name: a drag reaches what reads the point, in another graph, in the graph around its own and in a paragraph
principle: INTERACTION-1.2
doenetML: |
    <graph><point name="A">(1,2)</point></graph><graph><point name="B">($A.x, -$A.y)</point></graph>
    <graph><point name="R">($C.x, 5)</point><graph><point name="C">(1,2)</point></graph></graph><p name="p">$A.x $B.y $C.x $R.x</p>
expect: { showsOf: [{ name: p, shows: "1 -2 1 1" }] }
steps:
    - { do: drag, name: A, to: [5, 3], expect: { renders: { A: { coords: [5, 3] }, B: { coords: [5, -3] } }, showsOf: [{ name: p, shows: "5 -3 1 1" }] } }
    - { do: drag, name: C, to: [4, 2], expect: { renders: { C: { coords: [4, 2] }, R: { coords: [4, 5] } }, showsOf: [{ name: p, shows: "5 -3 4 4" }] } }
```

```yaml case
name: points stacked by the rank of their x stack again as one is dragged, and the mean of them follows
principle: INTERACTION-1.2
doenetML: |
    <graph><repeatForSequence name="Ps" from="1" to="3" indexName="i"><group><point name="P">($xs[$i], <number fixed>$rank[$i]</number>)</point></group></repeatForSequence></graph>
    <setup><list name="xs" type="number">3 1 2</list><list name="values" type="number">$Ps[1].P.x $Ps[2].P.x $Ps[3].P.x</list><sequence name="places" from="1" to="3"/><sortIndices name="order">$values</sortIndices><indexOf name="rank" target="$places">$order</indexOf></setup>
    <p name="p"><mean>$values</mean></p>
expect:
    renders: { "Ps[1].P": { coords: [3, 3] }, "Ps[2].P": { coords: [1, 1] }, "Ps[3].P": { coords: [2, 2] } }
    showsOf: [{ name: p, shows: "2" }]
steps:
    - do: drag
      name: Ps[1].P
      to: [0, 3]
      expect:
          renders: { "Ps[1].P": { coords: [0, 1] }, "Ps[2].P": { coords: [1, 2] }, "Ps[3].P": { coords: [2, 3] } }
          showsOf: [{ name: p, shows: "1" }]
```

### VALUES-1.5: what is written inside a value component is part of its value

**Rule.** What is written inside a `<math>`, `<number>`, `<integer>`, `<text>` or `<boolean>`
becomes part of its value and is not a component on the page, so a `<collect>` doesn't find it.
The same holds for a display wrapper (`<m>`, `<me>`, `<label>`), whose content becomes what it
shows, and for an object made from its content: in `<point>(<number>1</number>, 2)</point>` the
number is a coordinate. A `<list>` doesn't absorb: its entries are what a collect finds. Nor does a
list operator, but what a collect finds in one is its results, not what is written in it: the totals
of a `<cumulativeSum>`, the positions of a `<sortIndices>`, not the `<math>`s it orders. The results
of a `<sort>` or a `<shuffle>` are the components written in it, so those are found. Collecting from
a value component finds nothing. A name written inside still works. A collect never looks into an
attribute.

A reference follows the same rule, with nothing of its own: `$n` is `<number extend="$n"/>`
(REFERENCES-1.2), so in a `<p>` it is a number on the page and is collected, and inside
`<math>$n + x</math>` it is part of the math, just as `<number>5</number>` would be.

**Examples.**
| Written | Result |
|---|---|
| `<section name="s"><math><number>3</number>+1</math><p><number>4</number>+1</p><number><number>6</number>+1</number></section><p><collect from="$s" componentType="number"/></p>` | shows `3 + 1 4 + 1 7 4, 7` |
| `<section name="s"><math><number>3</number>+1</math><p><number>4</number>+1</p><number><number>6</number>+1</number></section><p><collect from="$s" componentType="math"/></p>` | shows `3 + 1 4 + 1 7 3 + 1` |
| `<number name="n">5</number><section name="s"><p>$n</p><math>$n + x</math></section><p><collect from="$s" componentType="number"/></p>` | shows `5 5 5 + x 5` |
| `<number name="n">2</number><section name="s"><math displayDigits="$n">x</math></section><p><collect from="$s" componentType="number"/></p>` | shows `2 x` |
| `<math name="m"><number>3</number>+1</math><p><collect from="$m" componentType="number"/></p>` | shows `3 + 1` |
| `<math><number name="k">3</number>+1</math><p>$k</p>` | shows `3 + 1 3` |
| `<section name="s"><point>(<number>1</number>,2)</point></section><p><collect from="$s" componentType="number"/></p>` | shows `(1, 2)` |
| `<section name="s"><list><number>1</number><number>2</number></list></section><p><collect from="$s" componentType="number"/></p>` | shows `1, 2 1, 2` |

**Exceptions.** What a reference written inside a value component reads: VALUES-1.1. How what a
collect finds is shown: LISTS-1.1.

**Why.** A number written inside a math is part of what the math says, not a number of its own on
the page; what a collect finds then doesn't depend on the type it collects, and `$n`,
`<number extend="$n"/>` and `<number>5</number>` act the same wherever they are written.

**Related.** VALUES-1.1, REFERENCES-1.2, LISTS-1.1, PLACEMENT-1.1.

**Status.** Known violations: #3219 (a collect walks into a `<math>`, and into a `<number>` for a
type other than number, and collecting from a `<math>` finds what is written inside it).

**Cases.**

```yaml case
name: numbers written inside a math or a number are part of its value; a collect finds only the numbers on the page
doenetML: <section name="s"><math><number>3</number>+1</math><p><number>4</number>+1</p><number><number>6</number>+1</number></section><p><collect from="$s" componentType="number"/></p>
expect: { shows: "3 + 1 4 + 1 7 4, 7" }
expectedFailures:
    js:
        ref: "#3219"
        reason: "the collect walks into the <math> and finds 3 4 7"
        fails:
            - "after the load: shows"
```

```yaml case
name: a collect of maths finds the outer math, not one inside a number
doenetML: <section name="s"><math><number>3</number>+1</math><p><number>4</number>+1</p><number><number>6</number>+1</number></section><p><collect from="$s" componentType="math"/></p>
expect: { shows: 3 + 1 4 + 1 7 3 + 1 }
expectedFailures:
    js:
        ref: "#3219"
        reason: "the collect also finds a math inside the <number>, 6 + 1"
        fails:
            - "after the load: shows"
```

```yaml case
name: a reference is collected in a p and not inside a math, a text or a boolean, as the number it stands for would be
doenetML: |
    <number name="n">5</number>
    <section name="s"><p>$n</p><math>$n + x</math><text>$n</text><boolean>$n > 3</boolean></section>
    <p><collect from="$s" componentType="number"/>|<collect from="$s" componentType="math"/></p>
expect: { shows: "5 5 5 + x 5 true 5|5 + x" }
```

```yaml case
name: a collect doesn't look into attributes
doenetML: <number name="n">2</number><section name="s"><math displayDigits="$n">x</math></section><p><collect from="$s" componentType="number"/></p>
expect: { shows: 2 x }
```

```yaml case
name: collecting from a value component finds nothing
doenetML: <math name="m"><number>3</number>+1</math><p><collect from="$m" componentType="number"/></p>
expect: { shows: 3 + 1 }
expectedFailures:
    js:
        ref: "#3219"
        reason: "the collect finds the number 3 inside the <math>"
        fails:
            - "after the load: shows"
```

```yaml case
name: a name inside a value component still works
doenetML: <math><number name="k">3</number>+1</math><p>$k</p>
expect: { shows: 3 + 1 3 }
```

```yaml case
name: a number inside a point is a coordinate, not collected
doenetML: <section name="s"><point>(<number>1</number>,2)</point></section><p><collect from="$s" componentType="number"/></p>
expect: { shows: "(1, 2)" }
```

```yaml case
name: "a list doesn't absorb: its entries are collected"
doenetML: <section name="s"><list><number>1</number><number>2</number></list></section><p><collect from="$s" componentType="number"/></p>
expect: { shows: "1, 2 1, 2" }
```

```yaml case
principle: LISTS-2.5
name: what a collect finds in a list operator, or from it, is its results, which for a sort or a shuffle are the components written in it, and never the operator itself
doenetML: |
    <list name="nl">3 1 2</list>
    <section name="sCum"><cumulativeSum name="cum">$nl</cumulativeSum><number>9</number></section>
    <section name="sSi"><sortIndices name="si"><math>30</math><math>10</math><math>20</math></sortIndices></section>
    <section name="sSt"><sort name="st"><math>30</math><math>10</math></sort></section>
    <section name="sSh"><shuffle name="sh"><math>5</math></shuffle></section>
    <p>A <collect componentType="math" from="$sCum"/>|B <collect componentType="number" from="$sCum"/>|C <collect componentType="math" from="$sSi"/>|D <collect componentType="number" from="$sSi"/>|E <collect componentType="math" from="$sSt"/>|F <collect componentType="math" from="$sSh"/></p>
    <p>G <collect componentType="math" from="$cum"/>|H <collect componentType="number" from="$cum"/>|I <collect componentType="number" from="$si"/>|J <collect componentType="math" from="$st"/></p>
    <p>K <collect componentType="cumulativeSum" from="$cum"/>|L <collect componentType="sortIndices" from="$si"/>|M <collect componentType="sort" from="$st"/>|N <collect componentType="shuffle" from="$sh"/></p>
expect:
    shows: "3, 1, 2 3, 4, 6 9 2, 3, 1 10, 30 5 A 3, 4, 6|B 9|C |D 2, 3, 1|E 10, 30|F 5 G 3, 4, 6|H |I 2, 3, 1|J 10, 30 K |L |M |N"
```

```yaml case
name: a number made from a point's coordinate inside a math can be referenced by name, and follows the point
principle: REFERENCES-1.4
doenetML: <graph><point name="P">(1,2)</point></graph><math simplify><number extend="$P.x" name="px"/>+1</math><p>$px|$px.value|<math simplify>$px+1</math></p>
expect: { shows: "[graph] 2 1|1|2" }
steps:
    - { do: drag, name: P, to: [7, 4], expect: { shows: "[graph] 8 7|7|8" } }
```

```yaml case
name: a number referenced among the words of a paragraph is the one a collect finds there, with its digits and its whole value, and it counts in a math
doenetML: |
    <setup><number name="n" displayDigits="2">3.14159</number></setup><p name="p">The value is $n.</p><collect name="c" componentType="number" from="$p"/>
    <p name="q">$c|$c.numItems</p><p name="r">$c[1]|<number extend="$c[1]" displayDigits="6"/></p><p name="s"><math simplify displayDigits="6">($c) + 1</math></p>
expect:
    showsOf: [{ name: p, shows: "The value is 3.1." }, { name: q, shows: "3.1|1" }, { name: r, shows: "3.1|3.14159" }, { name: s, shows: "4.14159" }]
```

```yaml case
name: a list's entry, by an index written or followed, a point's coordinate and a value in an iteration, each referenced in a paragraph, are what a collect finds there
principle: REFERENCES-1.2
doenetML: |
    <setup><list name="l" type="number">7 8</list><number name="i">2</number><point name="P">(1,2)</point><repeatForSequence name="r" to="2" valueName="v"><number name="k">$v</number></repeatForSequence></setup>
    <p name="p">[$l[$i]]</p><p name="p2">$l[2]</p><p name="p3">$P.x</p><p name="p4">$r[1].k</p><updateValue name="u" target="$i" newValue="1"/>
    <p name="q">[<collect componentType="number" from="$p"/>]</p><p name="q2"><collect componentType="number" from="$p2"/></p><p name="q3"><collect componentType="math" from="$p3"/></p><p name="q4"><collect componentType="number" from="$p4"/></p>
expect: { showsOf: [{ name: p, shows: "[8]" }, { name: q, shows: "[8]" }, { name: q2, shows: "8" }, { name: q3, shows: "1" }, { name: q4, shows: "1" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "[7]" }, { name: q, shows: "[7]" }] } }
expectedFailures:
    cells:
        ref: "#5039"
        reason: "a collect leaves out a reference to an entry, a coordinate or a value in an iteration"
        fails:
            - 'after the load: q shows'
            - 'after the load: q2 shows'
            - 'after the load: q3 shows'
            - 'after the load: q4 shows'
            - 'after step 1 (click): q shows'
```

### VALUES-2.1: display settings follow a reference or a value component that is the whole content, not one inside an expression

**Rule.** A reference, or a value component written there, that is the whole content of a
`<math>`, `<number>` or `<text>`, or that stands alone in a `<p>`, shows the referent's display
settings (`displayDigits`, `displayDecimals`, `padZeros`, …), unless the place writes its own. So a
`<text>` whose whole content is such a value holds the text the value draws:
`<text><math displayDigits="2">3.14159</math></text>` is `3.1`. A `<math>` whose whole content is such a value also keeps its `unordered`, unless it writes
its own. A reference that is an operand of an expression (`$n + 1`, `($n, 1)`) is shown with the
settings of the component that holds the expression.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n" displayDigits="5">5.123456</number><math>$n</math><math>($n,1)</math><math displayDigits="2">$n</math>` | shows `5.1235 5.1235 (5.12, 1) 5.1` |
| `<number name="n" displayDigits="5">5.123456</number><number>$n</number><text>$n</text><p>$n</p><math>$n + x</math>` | shows `5.1235 5.1235 5.1235 5.1235 5.12 + x` |
| `<math><math displayDigits="5">8.5203845251</math></math><math><number displayDigits="5">8.5203845251</number></math><math displayDigits="2"><math displayDigits="5">8.5203845251</math></math>` | shows `8.5204 8.5204 8.5` |
| `<math name="u"><math unordered>(2,3)</math></math><math name="o" unordered="false"><math unordered>(2,3)</math></math><p><boolean>$u = (3,2)</boolean> <boolean>$o = (3,2)</boolean></p>` | shows `(2, 3) (2, 3) true false` |
| `<math name="u" unordered>(2,3)</math><math name="r">$u</math><math name="o" unordered="false">$u</math><p><boolean>$r = (3,2)</boolean> <boolean>$o = (3,2)</boolean></p>` | shows `(2, 3) (2, 3) (2, 3) true false` |
| `<math name="m" displayDigits="2">3.14159</math><text><math displayDigits="2">3.14159</math></text><text>$m</text>` | shows `3.1 3.1 3.1`: each text is `3.1` |
| `<number><number displayDigits="3" padZeros>8</number></number><number><math displayDigits="3" padZeros>8</math>2</number><number padZeros="false"><math displayDigits="3" padZeros>8</math></number>` | shows `8.00 16 8`: an operand takes the outer number's settings, and the outer's own wins |

**Exceptions.** A property keeps its source's display settings: PROPERTIES-1.1.

**Why.** A reference, or a value component written there, that is the whole content is that value
shown again, so it is shown as its source shows it; an operand is part of a new value, which has its own settings.

**Related.** PROPERTIES-1.1, INHERITANCE-1.8.

**Status.** Known violation: #4456 (the JavaScript core: a sum takes an item's digits beside a
missing list entry).

**Cases.**

```yaml case
name: a math that is a reference shows the referent's digits; an operand takes the math's; the math's own setting wins
doenetML: <number name="n" displayDigits="5">5.123456</number><math>$n</math><math>($n,1)</math><math displayDigits="2">$n</math>
expect: { shows: "5.1235 5.1235 (5.12, 1) 5.1" }
```

```yaml case
name: a whole-content reference in a number, a text and a p keeps the digits; an expression doesn't
doenetML: <number name="n" displayDigits="5">5.123456</number><number>$n</number><text>$n</text><p>$n</p><math>$n + x</math>
expect: { shows: 5.1235 5.1235 5.1235 5.1235 5.12 + x }
```

```yaml case
name: a whole-content reference to a number in a number, a math and an m keeps its padding and small-as-zero
doenetML: <number name="n" displayDigits="4" padZeros>22</number><p><number>$n</number>|<math>$n</math>|<m>$n</m>|<number name="s" displaySmallAsZero="false">0.000000000000005</number>|<number>$s</number>|<math>$s</math></p>
expect: { shows: "22.00 22.00|22.00|22.00|5 * 10^(-15)|5 * 10^(-15)|5 10^{-15}" }
```

```yaml case
name: a value component written as the whole content shows its display settings; the outer's own wins
doenetML: |
    <p><math><math displayDigits="5">8.5203845251</math></math>|<math><number displayDigits="5">8.5203845251</number></math>|<math displayDigits="2"><math displayDigits="5">8.5203845251</math></math>|<number><number displayDigits="5">8.5203845251</number></number>|<number><math displayDigits="5">8.5203845251</math></number>|<text><number displayDigits="5">8.5203845251</number></text></p>
expect: { shows: "8.5204|8.5204|8.5|8.5204|8.5204|8.5204" }
```

```yaml case
name: a text whose whole content is a math holds the text the math draws
doenetML: |
    <math name="m" displayDigits="2">3.14159</math>
    <p><text name="a"><math displayDigits="2">3.14159</math></text> <text name="b">$m</text></p>
expect:
    shows: "3.1 3.1 3.1"
    references:
        - { ref: $a, value: "3.1" }
        - { ref: $b, value: "3.1" }
```

```yaml case
name: a math whose whole content is one written math keeps its unordered, unless it writes its own
doenetML: |
    <math name="u1"><math unordered>(2,3)</math></math>
    <math name="o1" unordered="false"><math unordered>(2,3)</math></math>
    <math name="o2"><math>(2,3)</math></math>
    <math name="u2" unordered><math>(2,3)</math></math>
    <p><boolean>$u1 = (3,2)</boolean>|<boolean>$o1 = (3,2)</boolean>|<boolean>$o2 = (3,2)</boolean>|<boolean>$u2 = (3,2)</boolean></p>
expect: { shows: "( 2, 3 ) ( 2, 3 ) ( 2, 3 ) ( 2, 3 ) true|false|false|true" }
```

```yaml case
name: a math whose whole content is a reference keeps its unordered, unless it writes its own
doenetML: |
    <math name="u" unordered>(2,3)</math>
    <math name="r">$u</math>
    <math name="s">$r</math>
    <math name="o" unordered="false">$u</math>
    <p><boolean>$u = (3,2)</boolean>|<boolean>$r = (3,2)</boolean>|<boolean>$s = (3,2)</boolean>|<boolean>$o = (3,2)</boolean>|<boolean>(2,3) = (3,2)</boolean></p>
expect: { shows: "( 2, 3 ) ( 2, 3 ) ( 2, 3 ) ( 2, 3 ) true|true|true|false|false" }
```

```yaml case
name: a number whose whole content is one math or number takes its rounding, small-as-zero and padding; an operand doesn't, and the number's own wins
doenetML: |
    <p><number><math displaySmallAsZero="false">0.000000000000000015382487</math></number>|<number><number displayDigits="3" padZeros>8</number></number>|<number><math displayDigits="3" padZeros>8</math>2</number>|<number padZeros="false"><math displayDigits="3" padZeros>8</math></number>|<number displayDecimals="8"><math displayDigits="2">8.5203845251</math></number>|<number displaySmallAsZero="false"><math displaySmallAsZero>0.000000000000000015382487</math></number></p>
expect: { shows: "1.54 * 10^(-17)|8.00|16|8|8.52038453|1.54 * 10^(-17)" }
```

```yaml case
name: a repeat's value shows with its list's display settings, unless the template writes its own
principle: LISTS-1.5
doenetML: <setup><list name="l" type="number" displayDigits="2">0.12345 1.2345</list></setup><p><repeat for="$l" valueName="x"><number>$x</number></repeat></p><p><repeat for="$l" valueName="x"><number>$x + 1</number></repeat></p><p><repeat for="$l" valueName="x"><number displayDigits="4">$x</number></repeat></p>
expect: { shows: "0.12, 1.2 1.12, 2.23 0.1235, 1.235" }
```

```yaml case
name: each list entry's own display settings follow it through a repeat's value and an index
principle: LISTS-1.4
doenetML: <list name="l"><math displayDigits="2">1.23456</math><math displayDigits="5">1.23456</math></list><p><repeat name="r" for="$l" valueName="x"><math>$x</math></repeat></p><p><repeatForSequence from="1" to="2" indexName="i"><math>$l[$i]</math></repeatForSequence></p><p><repeat for="$l" valueName="x"><math displayDecimals="1">$x</math></repeat></p><p>$r[1] $r[2]</p>
expect: { shows: "1.2, 1.2346 1.2, 1.2346 1.2, 1.2346 1.2, 1.2 1.2 1.2346" }
```

```yaml case
name: an index into a list entry, through a repeat's value, keeps the entry's display settings
principle: [LISTS-1.4, PROPERTIES-1.1]
doenetML: <setup><list name="lv"><math displayDecimals="1">(1.23456, 2.34567)</math><math>(1.23456, 2.34567)</math></list></setup><p><repeat for="$lv" valueName="x"><math>$x[2]</math></repeat></p>
expect: { shows: "2.3, 2.35" }
```

```yaml case
name: a list of two repeats keeps each iteration's display settings
principle: LISTS-1.4
doenetML: <setup><list name="l"><math displayDigits="2">1.23456</math><math displayDigits="5">1.23456</math>1.23456</list><repeat name="r" for="$l" valueName="x"><math>$x</math></repeat><repeat name="r4" for="$l" valueName="x"><math displayDigits="4">$x</math></repeat></setup><p><list>$r $r4</list></p>
expect: { shows: "1.2, 1.2346, 1.23, 1.235, 1.235, 1.235" }
```

```yaml case
name: a math or number written as a math's whole content gives it its rounding, padding and small-as-zero settings; a math beside others, none
doenetML: |
    <p><math name="a"><math displayDigits="5">8.5203845251</math></math>|<math extend="$a.value"/>|<math><number displayDigits="5" padZeros>8</number></math>|<math><math displaySmallAsZero="false">0.000000000000000015382487</math></math>|<math><math displayDecimals="4">8.5203845251</math></math></p>
    <p><math><math displayDigits="5">8.5203845251</math>x+1</math>|<math padZeros="false"><math displayDigits="5" padZeros>8</math></math>|<math displayDecimals="4"><math displayDigits="8">8.5203845251+582342.423835237238</math></math></p>
expect: { shows: "8.5204|8.5204|8.0000|1.54 10^{-17}|8.5204 8.52 x + 1|8|8.5204 + 582342.4238" }
```

```yaml case
name: a math or number beside others in a math gives it no rounding, padding or small-as-zero setting, and the outer math's setting wins over that of the one math written in it
doenetML: |
    <p><math><math displayDigits="5" padZeros>8</math>x+1</math>|<math><number displayDigits="5" padZeros>8</number>x+1</math>|<math><math displaySmallAsZero="false">0.000000000000000015382487</math>x+1</math>|<math><number displaySmallAsZero="false">0.000000000000000015382487</number>x+1</math>|<math><number displayDigits="5">8.5203845251</number>x+1</math>|<math displaySmallAsZero="true"><math displaySmallAsZero="false">0.000000000000000015382487</math></math>|<math displayDigits="8"><math displayDecimals="4">8.5203845251+582342.423835237238</math></math>|<math><math avoidScientificNotation>0.000000000007</math></math></p>
expect: { shows: "8 x + 1|8 x + 1|0 x + 1|0 x + 1|8.52 x + 1|0|8.5203845 + 582342.42|0.000000000007" }
```

```yaml case
name: a number that is a reference, and an extend of it, show the source's digits, and an entry through the extend keeps every digit in the source; the number's own displayDecimals wins, and an operand takes none
principle: REFERENCES-1.4
doenetML: |
    <number name="n" displayDigits="5">5.123456</number> <number name="m">$n</number> <number extend="$m" name="m2"/> <mathInput name="mi" bindValueTo="$m2"/>
    <p><number displayDecimals="1">$n</number>|<number>$n+1</number>|<number>2$n</number>|<number displayDigits="2">$n</number></p>
expect: { shows: "5.1235 5.1235 5.1235 [5.123456] 5.1|6.12|10.25|5.1" }
steps:
    - do: typeMath
      name: mi
      value: "7.654321"
      expect:
          shows: "7.6543 7.6543 7.6543 [7.654321] 7.7|8.65|15.31|7.7"
          references: [{ ref: $n, value: 7.654321 }]
```

```yaml case
name: a number among a sum's items is shown with the sum's digits beside a blank, whatever made the blank
principle: VALUES-1.2
doenetML: |
    <setup><list name="l">1 2 3</list><number name="n" displayDigits="6">3.14159265</number></setup><mathInput name="x"/>
    <p name="p"><sum>$x $n</sum></p><p name="q"><repeatForSequence from="2" to="4" step="2" valueName="v"><math><sum>$l[$v] $n</sum></math></repeatForSequence></p>
expect: { showsOf: [{ name: p, shows: "＿+3.14" }, { name: q, shows: "5.14, ＿+3.14" }] }
expectedFailures:
    js:
        ref: "#4456"
        reason: "beside a blank from an index past the end, the sum takes the number's digits"
        fails:
            - "after the load: q shows"
```

### VALUES-2.2: `hide` and `fixed` don't pass through where a value is read

**Rule.** `hide` applies to what is drawn. A value read inside a `<math>`, `<text>`, `<number>`, an
operator or a list read as a value is not drawn on its own, so a hidden referent, or a hidden child
written there, still takes part. Only drawn content, such as a `<p>`, leaves a hidden item out. A
`fixed` component doesn't fix the referents it reads.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n" hide>5</number><text>[$n]</text><math>$n + x</math><p>[$n]</p>` | shows `[5] 5 + x []` |
| `<p><text hide>a</text>b</p><text><text hide>a</text>b</text><math><number hide>5</number> + x</math>` | shows `b ab 5 + x` |
| `<list name="l"><number hide>1</number><number>2</number></list><text>$l</text>` | shows `2 1, 2` |
| `<number name="n">1</number><math fixed>$n + x</math><mathInput name="mi">$n</mathInput>` | shows `1 1 + x [1]`. Type `3` in `mi`: `3 3 + x [3]` |

**Exceptions.** A reference shown on its own carries its source's `hide`: INHERITANCE-2.4. A list
entry hidden in a drawn list: LISTS-1.5.

**Related.** INHERITANCE-2.4, LISTS-1.5, INHERITANCE-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a hidden referent takes part in a text and a math, and is hidden in a p
doenetML: <number name="n" hide>5</number><text>[$n]</text><math>$n + x</math><p>[$n]</p>
expect: { shows: "[5] 5 + x []" }
```

```yaml case
name: a hidden child takes part in a value and is left out of a p
doenetML: <p><text hide>a</text>b</p><text><text hide>a</text>b</text><math><number hide>5</number> + x</math>
expect: { shows: b ab 5 + x }
```

```yaml case
name: a list read as a text includes its hidden entry
doenetML: <list name="l"><number hide>1</number><number>2</number></list><text>$l</text>
expect: { shows: "2 1, 2" }
```

```yaml case
name: a fixed math doesn't fix the number it reads
doenetML: <number name="n">1</number><math fixed>$n + x</math><mathInput name="mi">$n</mathInput>
expect: { shows: "1 1 + x [1]" }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "3 3 + x [3]" }
```

### VALUES-2.7: a text read as math keeps its own notation, or else takes the reader's; in an `<m>`, `<me>` or `<md>` it is LaTeX as written

**Rule.** A text read as math is parsed in its own notation when that is known: `isLatex`
written on the `<text>` (true or false), or a value that is LaTeX by where it comes from, such as
a `.latex` property. Otherwise it is just characters, read as if written at that place: inside
`<math format="latex">`, as LaTeX. Only a written `format` or `isLatex` counts, not a default.
It is read with the `splitSymbols` and `functionSymbols` of the math that
reads it, its own or passed down to it (INHERITANCE-1.8). One text reference is one operand: in
`<math>2$tt</math>` the text is parsed on its own. A write through the reference is stored in the
notation it is read in.

An `<m>`, `<me>` or `<md>` shows LaTeX and parses nothing, so a text there goes into its LaTeX as
its characters, raw, with nothing escaped: a text `x^2` shows as x squared, and `\text{$t}` shows
the text's words upright.

**Examples.**
| Written | Result |
|---|---|
| `<text name="tl" isLatex>\frac{x+1}{2}</text><math format="text">$tl</math>` | the math is `(x + 1)/2` |
| `<text name="t">\frac{x}{2}</text><math format="latex">$t</math>` | the math is `x/2` |
| `<math name="mm">y/3</math><math>$mm.latex</math>` | the math is `y/3` |
| `<text name="tt">x+1</text><math>2$tt</math>` | the math is `2 (x + 1)` |
| `<textInput name="ti"/><math>$ti</math>` | type `a/b` in `ti`: the math is `a/b`. Type `\frac{a}{b}`: `＿` |
| `<text name="t">abc</text><math splitSymbols="false">$t</math>` | the math is the one symbol `abc` |
| `<text name="t">h(x)</text><math functionSymbols="h">$t</math>` | the math is `h` applied to `x`, `h(x)` |
| `<text name="t">x^2</text><m>$t</m>` | the LaTeX is `x^2`: shows x squared |
| `<text name="t">two words</text><m>\text{$t}</m>` | shows the words upright |

**Why.** Notation decides the value itself, unlike a display setting; keeping the source's
notation means a value read and written back through the reference round-trips.

**Related.** VALUES-1.1, ATTRIBUTES-2.4, INHERITANCE-1.8, LISTS-1.1.

**Status.** Known violations: #2408 (`<math format="latex">` parses a text of unknown notation as
plain text); #4049 (the JavaScript core doesn't apply a math's `splitSymbols` and `functionSymbols` to a text
it reads), #4524 (the JavaScript core
ignores `isLatex` on a text in a number).

**Cases.**

```yaml case
name: a text with isLatex is read as LaTeX in a math of format text
doenetML: <text name="tl" isLatex>\frac{x+1}{2}</text><math format="text">$tl</math>
expect: { shows: "\\frac{x+1}{2} \\frac{x + 1}{2}" }
```

```yaml case
name: a text of unknown notation is read as LaTeX in a math of format latex
doenetML: <text name="t">\frac{x}{2}</text><math format="latex">$t</math>
expect: { shows: "\\frac{x}{2} \\frac{x}{2}" }
expectedFailures:
    js:
        ref: "#2408"
        reason: "the text is parsed as plain text: ＿"
        fails:
            - "after the load: shows"
```

```yaml case
name: a .latex property is read as LaTeX
doenetML: <math name="mm">y/3</math><math>$mm.latex</math>
expect: { shows: "\\frac{y}{3} \\frac{y}{3}" }
```

```yaml case
name: what a reader types in a text input has no notation of its own, so a math reads it as text notation, not LaTeX
doenetML: <textInput name="ti"/><p name="p"><math name="m">$ti</math></p>
expect: { shows: "[] ＿" }
steps:
    - do: typeText
      name: ti
      value: a/b
      expect:
          shows: "[a/b] \\frac{a}{b}"
          references:
              - { ref: $m, value: a/b }
    - do: typeText
      name: ti
      value: \frac{a}{b}
      expect: { shows: "[\\frac{a}{b}] ＿" }
```

```yaml case
name: one text reference is one operand
doenetML: <text name="tt">x+1</text><math>2$tt</math>
expect: { shows: x+1 2 (x + 1) }
```

```yaml case
name: a math with splitSymbols="false" reads a text as one symbol
doenetML: <setup><text name="t">abc</text></setup><p><math name="m" splitSymbols="false">$t</math> <math simplify>$m/a</math></p>
expect: { shows: "\\operatorname{abc} \\frac{\\operatorname{abc}}{a}" }
expectedFailures:
    js:
        ref: "#4049"
        reason: "the text is split into the symbols a, b and c: a b c, and $m/a is b c"
        fails:
            - "after the load: shows"
```

```yaml case
name: a math's functionSymbols apply to a text it reads
doenetML: <setup><text name="t">h(x)</text></setup><p><math name="m" functionSymbols="h">$t</math></p>
expect: { shows: h(x) }
expectedFailures:
    js:
        ref: "#4049"
        reason: "h is read as a variable, not a function: h x"
        fails:
            - "after the load: shows"
```

```yaml case
name: a text in an m goes into its LaTeX raw
doenetML: <setup><text name="t">x^2</text></setup><p><m>$t</m></p>
expect: { shows: x^2 }
```

```yaml case
name: a text of letters in an m is not wrapped as words
doenetML: <setup><text name="t">abc</text></setup><p><m>$t</m></p>
expect: { shows: abc }
```

```yaml case
name: a text in an me goes into its LaTeX raw
doenetML: <setup><text name="t">x^2</text></setup><me>$t + 1</me>
expect: { shows: x^2 + 1 }
```

```yaml case
name: a text read in a math inside one with splitSymbols="false" is one symbol
principle: INHERITANCE-1.8
doenetML: <setup><text name="t">abc</text></setup><p><math splitSymbols="false"><math>$t</math></math></p>
expect: { shows: "\\operatorname{abc}" }
expectedFailures:
    js:
        ref: "#4049"
        reason: "the text is split into the symbols a, b and c: a b c"
        fails:
            - "after the load: shows"
```

```yaml case
name: a text in an md goes into its LaTeX raw
doenetML: <setup><text name="t">x^2</text></setup><md><mrow>$t</mrow></md>
expect: { shows: "\\notag x^2" }
```

```yaml case
name: a text in an m is not escaped
doenetML: <setup><text name="t">\frac{1}{2}</text></setup><p><m>$t</m></p>
expect: { shows: "\\frac{1}{2}" }
```

```yaml case
name: a text read in a math inside one with functionSymbols="h" is a function of h
principle: INHERITANCE-1.8
doenetML: <setup><text name="t">h(x)</text></setup><p><math functionSymbols="h"><math>$t</math></math></p>
expect: { shows: h(x) }
expectedFailures:
    js:
        ref: "#4049"
        reason: "h is read as a variable, not a function: h x"
        fails:
            - "after the load: shows"
```

```yaml case
name: a text written in \text{} in an m shows as words
doenetML: <setup><text name="t">two words</text></setup><p><m>\text{$t}</m></p>
expect: { shows: "\\text{two words}" }
```

---

## Blanks

### VALUES-1.2: a reference to one thing that isn't there is a blank, `＿`

**Rule.** A reference to one thing (a name, an index, a property, an iteration or a pick) gives
that thing, or, when there is nothing there now, a blank: an index past the end of a list that can
change, `$a.submittedResponse` before a submission, a component shown as an error. A blank shows as
`＿` inline and isn't drawn in a graph, so a blank point can't be dragged. A tag made from a blank
is a blank, and `hide` still hides it. `＿` is one value, "no usable value", whatever produced it:
a reference that names nothing now, a math that doesn't parse, an empty math input, a response not
yet given. A reference to what holds nothing (an empty
list, a `<group>` or a case with nothing in it, a repeat with no iterations, a
`<conditionalContent>` with no case shown) shows nothing instead, as where it is written
(VALUES-1.7). It is the same in a repeat or a group as anywhere else.

**Examples.**
| Written | Result |
|---|---|
| `<list name="l">1 2 3</list><mathInput name="i" prefill="1"/><p>[$l[$i]]</p>` | shows `1, 2, 3 [1] [1]`, with an info at `$l[$i]` (DIAGNOSTICS-2.9). Type `0` in `i`: `1, 2, 3 [0] [＿]` |
| `<answer name="a"><mathInput/><award>x</award></answer><p>You answered $a.submittedResponse.</p>` | shows `[answer] You answered ＿.` |
| `<math>@</math><p>end</p>` | shows `＿ end`, a warning at the `<math>` |
| `<math name="m"><bogus/></math><p>[$m]</p>` | shows `＿ [＿]` with an error box for the error, an error at `<bogus/>` |
| `<list name="l">1 2 3</list><mathInput name="i" prefill="0"/><math extend="$l[$i]" hide/><p>end</p>` | shows `1, 2, 3 [0] end`, an info at the `<math>` |
| `<group name="g"></group><p>[$g]</p>` | shows `[]` |
| `<group name="g"></group><math extend="$g"/><p>end</p>` | shows `＿ end`, an info at the `<math>` |
| `<boolean name="b">false</boolean><conditionalContent name="cc"><case condition="$b">hi</case></conditionalContent><p>[$cc]</p>` | shows `false []` |

**Exceptions.** A reference the DoenetML proves can never name anything (a typo, a property the
component doesn't have) is an error, not a blank: DIAGNOSTICS-2.7. What a blank does to the value
holding it: VALUES-2.3. The cause of a blank is reported, not stored: a math the author wrote that
doesn't parse is a warning, a blank a value decides (an index past the end) is an info:
DIAGNOSTICS-2.2.

**Why.** A reference that always shows something surprises an author less than one that shows
nothing and appears later; a blank shows where something is expected.

**Related.** VALUES-1.7, VALUES-1.3, VALUES-2.3, DIAGNOSTICS-2.7, DIAGNOSTICS-2.9, REFERENCES-1.1,
LISTS-2.4, ANSWERS-1.2.

**Status.** Known violations: #2581 (a `<math>` the author wrote that doesn't parse has no
diagnostic), #5767 (the
cells core: a math made from an `<m>` whose LaTeX isn't math has no diagnostic).

**Cases.**

```yaml case
name: an index from an input that names nothing is a blank
doenetML: <list name="l">1 2 3</list><mathInput name="i" prefill="1"/><p>[$l[$i]]</p>
expect: { shows: "1, 2, 3 [1] [1]", diagnostics: [{ level: info, marks: "$l[$i]", code: doenet-w0104 }] }
steps:
    - do: typeMath
      name: i
      value: "0"
      expect:
          shows: 1, 2, 3 [0] [＿]
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: no info at "$l[$i]"'
```

```yaml case
name: a response before a submission is a blank
doenetML: <answer name="a"><mathInput/><award>x</award></answer><p>You answered $a.submittedResponse.</p>
expect: { shows: "[answer] You answered ＿." }
```

```yaml case
name: a math the author wrote that doesn't parse is a blank, with a warning
doenetML: <math>@</math><p>end</p>
expect:
    shows: ＿ end
    diagnostics:
        - { level: warning, marks: <math>@</math> }
expectedFailures:
    js:
        ref: "#2581"
        reason: "no diagnostic for a math that doesn't parse"
        fails:
            - 'after the load: no warning at "<math>@</math>"'
```

```yaml case
name: a reference to a component shown as an error is a blank
doenetML: <math name="m"><bogus/></math><p>[$m]</p>
expect:
    shows: ＿ ⟦e0002⟧ [＿]
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "an unknown tag inside a math makes the whole math the error: no ＿ for it"
        fails:
            - "after the load: shows"
```

```yaml case
name: hide still hides a tag made from a blank
doenetML: <list name="l">1 2 3</list><mathInput name="i" prefill="0"/><math extend="$l[$i]" hide/><p>end</p>
expect:
    shows: 1, 2, 3 [0] end
    diagnostics:
        - { level: info, marks: '<math extend="$l[$i]" hide/>', code: doenet-i0054 }
```

```yaml case
name: an empty group shows nothing by reference
doenetML: <group name="g"></group><p>[$g]</p>
expect: { shows: "[]" }
```

```yaml case
name: a tag made from an empty group is a blank
doenetML: <group name="g"></group><math extend="$g"/><p>end</p>
expect:
    shows: ＿ end
    diagnostics:
        - { level: info, marks: <math extend="$g"/>, code: doenet-i0055 }
```

```yaml case
name: a conditionalContent with no case shown shows nothing by reference
doenetML: <boolean name="b">false</boolean><conditionalContent name="cc"><case condition="$b">hi</case></conditionalContent><p>[$cc]</p>
expect: { shows: "false []" }
```

```yaml case
name: an empty math input makes a point written from it a blank
doenetML: <mathInput name="mi"/><point name="P">$mi</point>
expect: { shows: "[] ＿", diagnostics: [{ level: info, marks: '<point name="P">$mi</point>' }] }
steps:
    - do: typeMath
      name: mi
      value: (1,2)
      expect: { shows: "[(1,2)] (1,2)" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<point name=\"P\">$mi</point>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<point name=\"P\">$mi</point>"'
```

```yaml case
name: a coordinate an iteration's point can't have is an error at the reference
principle: DIAGNOSTICS-2.7
doenetML: |
    <graph><repeatForSequence name="r" from="1" to="3" indexName="i"><point name="P">($i)</point></repeatForSequence></graph>
    <graph><repeatForSequence name="r2" from="1" to="3" indexName="i"><point name="Q">($i, 2)</point></repeatForSequence></graph>
    <p name="a"><repeat for="$r" valueName="ev">$ev.x</repeat></p>
    <p><repeat for="$r" valueName="ev">$ev.y</repeat></p>
    <p name="b">$r[2].P.y</p>
    <p><repeat for="$r2" valueName="ev">$ev.z</repeat></p>
    <p name="c">$r2[2].Q.z</p>
expect:
    showsOf: [{ name: a, shows: "1, 2, 3" }, { name: b, shows: "⟦⟧" }, { name: c, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: $ev.y }
        - { level: error, marks: "$r[2].P.y" }
        - { level: error, marks: $ev.z }
        - { level: error, marks: "$r2[2].Q.z" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a blank with no error"
        fails:
            - 'after the load: b shows'
            - 'after the load: c shows'
            - 'after the load: no error at "$ev.y"'
            - 'after the load: no error at "$r[2].P.y"'
            - 'after the load: no error at "$ev.z"'
            - 'after the load: no error at "$r2[2].Q.z"'
    cells:
        ref: "#2674"
        reason: "a blank with no error"
        fails:
            - 'after the load: b shows'
            - 'after the load: c shows'
            - 'after the load: no error at "$ev.y"'
            - 'after the load: no error at "$r[2].P.y"'
            - 'after the load: no error at "$ev.z"'
            - 'after the load: no error at "$r2[2].Q.z"'
```

```yaml case
name: in a repeat, an index past the end of a list that shrinks is a blank until it grows back
principle: VALUES-2.3
doenetML: <mathInput name="m" prefill="3"/><sequence name="l" from="10" step="10" length="$m"/><p><repeatForSequence from="1" to="3" indexName="i"><number>$l[$i] + 1</number></repeatForSequence></p>
expect: { shows: "[3] 10, 20, 30 11, 21, 31", diagnostics: [{ level: info, marks: "$l[$i]" }, { level: info, marks: 'length="$m"' }] }
steps:
    - do: typeMath
      name: m
      value: "2"
      expect:
          shows: "[2] 10, 20 11, 21, ＿"
    - do: typeMath
      name: m
      value: "3"
      expect: { shows: "[3] 10, 20, 30 11, 21, 31" }
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "an index past an end that can change has no info; no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[$i]"'
            - 'no info at "length=\"$m\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$m\""'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a polygon's or a polyline's vertex that names nothing is a blank, not drawn and still counted
doenetML: |
    <graph>
      <polygon name="pg" vertices="$P (1,2) (3,0)"/>
      <polyline name="c" vertices="(1,2) $P (3,0)"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[null, null], [1, 2], [3, 0]] }
        c: { vertices: [[1, 2], [null, null], [3, 0]] }
    references:
        - { ref: $pg.numVertices, value: 3 }
        - { ref: $c.numVertices, value: 3 }
    diagnostics:
        - { level: error, marks: $P }
        - { level: error, marks: $P }
expectedFailures:
    js:
        ref: "#4064"
        reason: "the vertex is drawn at (0, 0), and numVertices is NaN"
        fails:
            - "after the load: renders pg: vertices"
            - "after the load: renders c: vertices"
            - "after the load: $pg.numVertices is"
            - "after the load: $c.numVertices is"
```

```yaml case
name: the value of a choice input whose chosen choice is no longer shown is a blank, which equals nothing
principle: [VALUES-1.3, VALUES-2.3]
doenetML: |
    <booleanInput name="b" prefill="true"/> <textInput name="ti"/>
    <choiceInput name="ci"><choice><math>1</math></choice><conditionalContent condition="$b"><choice><math>2</math></choice></conditionalContent></choiceInput>
    <choiceInput name="ct"><choice>one</choice><conditionalContent condition="$b"><choice>two</choice></conditionalContent></choiceInput>
    <choiceInput name="cu"><choice>one</choice><conditionalContent condition="$b"><choice>two</choice></conditionalContent></choiceInput>
    <p name="p">$ci.selectedValue|<math>$ci.selectedValue + 1</math>|<boolean>$ci.selectedValue = 2</boolean>|<sum>$ci.selectedValue x</sum>|<count>$ci.selectedValue x</count></p>
    <p name="n"><number>$ci.selectedValue</number></p>
    <p name="t"><text>$ct.selectedValue</text>|<boolean>$ct.selectedValue = $cu.selectedValue</boolean>|<boolean>$ct.selectedValue = $ti</boolean></p>
expect: {}
steps:
    - { do: choose, name: ci, index: 2, expect: {} }
    - { do: choose, name: cu, index: 2, expect: {} }
    - { do: choose, name: ct, index: 2, expect: { showsOf: [{ name: p, shows: "2|2+1|true|2+x|2" }, { name: n, shows: "2" }, { name: t, shows: "two|true|false" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "＿|＿+1|false|＿+x|2" }, { name: n, shows: "＿" }, { name: t, shows: "＿|false|false" }] } }
    - { do: choose, name: ci, index: 1, expect: {} }
    - { do: choose, name: ct, index: 1, expect: { showsOf: [{ name: p, shows: "1|1+1|false|1+x|2" }, { name: n, shows: "1" }, { name: t, shows: "one|false|false" }] } }
expectedFailures:
    js:
        ref: "#4448, #3210"
        reason: "the value of the choice no longer shown is an empty text, not a blank, so two of them, and one and an empty text input, are equal; a number of a missing math is NaN"
        fails:
            - "after step 4 (setBoolean): n shows"
            - "after step 4 (setBoolean): t shows"
```

```yaml case
name: in a group in an iteration, an entry a list doesn't have is a blank, as it is outside a group
principle: [VALUES-1.3, VALUES-2.3]
doenetML: |
    <setup><list name="l" type="number">5 6</list><list name="t" type="text">a b</list><list name="b" type="boolean">true true</list></setup><textInput name="ti"/>
    <repeatForSequence name="r" from="2" to="4" step="2" valueName="v"><group name="g"><p name="p"><boolean>$l[$v] = $l[$v]</boolean>|<boolean>$l[$v] != $l[$v]</boolean>|<sum>$l[$v] 5</sum>|<and>$b[$v] true</and></p><p name="q"><boolean>$t[$v] = $ti</boolean>|<boolean>$t[$v] != $ti</boolean></p></group></repeatForSequence>
expect:
    showsOf:
        - { name: "r[1].g.p", shows: "true|false|11|true" }
        - { name: "r[1].g.q", shows: "false|true" }
        - { name: "r[2].g.p", shows: "false|true|＿|false" }
        - { name: "r[2].g.q", shows: "false|true" }
```

```yaml case
name: a list's entry at an index that is blank for now is a blank between what is written before and after it, until the index names one
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup><mathInput name="i"/>
    <p name="a">$l[$i] tail</p>
    <p name="b">[$l[$i]]</p>
    <p name="c">head $l[$i] tail</p>
    <p name="d">after</p>
expect:
    showsOf:
        - { name: a, shows: "＿ tail" }
        - { name: b, shows: "[＿]" }
        - { name: c, shows: "head ＿ tail" }
        - { name: d, shows: "after" }
    diagnostics:
        - { level: info, marks: "$l[$i]" }
        - { level: info, marks: "$l[$i]" }
        - { level: info, marks: "$l[$i]" }
steps:
    - do: typeMath
      name: i
      value: "3"
      expect:
          showsOf:
              - { name: a, shows: "200 tail" }
              - { name: b, shows: "[200]" }
              - { name: c, shows: "head 200 tail" }
              - { name: d, shows: "after" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "$l[$i]"'
```

```yaml case
principle: [VALUES-1.2, DIAGNOSTICS-2.2, DIAGNOSTICS-2.9]
name: a math made from an m whose LaTeX isn't math is a blank, with a warning at the m, or an info where an input gives the LaTeX, which stays
doenetML: |
    <setup><m name="mm">\text{hi}</m></setup><textInput name="t" prefill="\text{a}"/>
    <p name="p"><math><m>\text{ho}</m></math>|<math>$mm</math>|<m>\text{shown}</m>|<math><m></m></math>|<math><m>$t</m></math></p>
expect:
    showsOf: [{ name: p, shows: '＿|＿|\text{shown}|＿|＿' }]
    diagnostics:
        - { level: warning, marks: '<m>\text{ho}</m>' }
        - { level: warning, marks: '<m name="mm">\text{hi}</m>' }
        - { level: info, marks: <m>$t</m> }
steps:
    - { do: typeText, name: t, value: x^2, expect: { showsOf: [{ name: p, shows: '＿|＿|\text{shown}|＿|x^{2}' }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "the info goes once the LaTeX is math"
        fails:
            - 'after step 1 (typeText): no info at "<m>$t</m>"'
    cells:
        ref: "#5767"
        reason: "no diagnostic"
        fails:
            - 'no warning at "<m>\\text{ho}</m>"'
            - 'no warning at "<m name=\"mm\">\\text{hi}</m>"'
            - 'no info at "<m>$t</m>"'
```

### VALUES-1.7: something that holds nothing acts as if nothing were written there

**Rule.** An empty `<group>`, an empty list, a repeat with no iterations and a
`<conditionalContent>` with no case shown hold nothing, and act as if nothing were written where
they are. In a paragraph they show nothing. In a list, or in a repeat's `for`, they are no entry,
not a blank one either. Among what a `<group>` holds, they aren't counted: a group holding an empty
group and a `<math>` holds one component, the math, and stands for it (LISTS-2.4).

A blank is the opposite: it is one thing that is missing (VALUES-1.2), so it shows as `＿` and keeps
its place, as an entry of a list, an item of a `for`, and a component of a group.

A tag made from a `<group>` or a `<conditionalContent>` that holds nothing is a blank, with an info,
since a tag needs one component.

An attribute that takes one value, given a reference to a `<group>` or a `<conditionalContent>` that
holds nothing as the whole of it (`xMin="$e"`), is as if it were written empty: read as not written,
with a warning at the attribute (DIAGNOSTICS-2.8), or, where it may hold something later, an info
there, at load (DIAGNOSTICS-2.2). It is so for every such attribute but the `replacement` of a text
`<substitute>`, which is an empty text when it is written empty (DIAGNOSTICS-2.8).

Whether a `<group>` or a case holds one component is decided at load, so a `<conditionalContent>`
that could show something counts there also while it shows nothing.

**Examples.**
| Written | Result |
|---|---|
| `<group name="e"/><mathInput name="mi"/><p><list>1 $e $mi 2</list></p>` | shows `[] 1, ＿, 2`: the empty group is no entry, and the empty input is a blank |
| `<group name="e"/><p><repeat for="1 $e 2" valueName="v">[$v]</repeat></p>` | shows `[1], [2]` |
| `<setup><group name="g"><group/><math>7</math></group></setup><math extend="$g"/>` | shows `7` |
| `<setup><group name="h"><group/><group/></group></setup><math extend="$h"/>` | shows `＿`, with an info at the `<math>` |
| `<group name="e"/><number displayDigits="$e">1.23456</number>` | shows `1.23`, a warning at `displayDigits="$e"` |
| `<booleanInput name="b"/><setup><group name="g"><conditionalContent><case condition="$b"><math>5</math></case></conditionalContent><math>7</math></group></setup><math extend="$g"/>` | an error at the `<math>`, whatever `b` is: the group holds two components |

**Exceptions.** A tag of one component made from a list or a repeat is an error at load, however
many items it has (LISTS-1.3, REFERENCES-2.2). In brackets, an empty list adds no items, and in
an interval it leaves a blank (LISTS-2.9). An empty list in a `<considerAsResponses>` is one response,
as a list with entries is, so the count of responses doesn't change as the list fills
(answer.consider-as-responses).

**Why.** Nothing has no place to keep. A blank stands for a value the author or a reader still has
to give, so what comes after it must not move when it is given.

**Related.** VALUES-1.2, LISTS-2.4, LISTS-2.5, REPEATS-2.1, PLACEMENT-1.2, ATTRIBUTES-1.4,
DIAGNOSTICS-2.8.

**Status.** Known violations: #5009 (both cores: what holds nothing, or is in error, is counted among
what a group holds), #5253 (the cells core: a `<conditionalContent>` with no case shown is a blank
item of a `for`), #5663 (the JavaScript core: an empty list in a `<considerAsResponses>` is no
response), #5716 (both cores: an attribute that refers to an empty `<group>`), #5822 (the cells
core: a point a conditional doesn't show, in a line's `through` or a shape's `vertices`).

**Cases.**

```yaml case
name: what holds nothing shows nothing, and is no entry of a list and no item of a for
doenetML: |
    <booleanInput name="b"/><setup><group name="e"/><list name="l0" type="math"/><repeat name="r0" for="$l0" valueName="v"><math>$v</math></repeat><conditionalContent name="cc"><case condition="$b"><math>5</math></case></conditionalContent><math name="m">()</math></setup>
    <p name="p">[$e][$l0][$r0][$cc]</p>
    <p name="q"><list name="l">1 $e $l0 $r0 $cc 2</list></p><p name="n">$l.numItems</p>
    <p name="f"><repeat for="1 $e $l0 $r0 $cc 2" valueName="v">[$v]</repeat></p>
expect:
    showsOf: [{ name: p, shows: "[][][][]" }, { name: q, shows: "1, 2" }, { name: n, shows: "2" }, { name: f, shows: "[1], [2]" }]
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[][][][5]" }, { name: q, shows: "1, 5, 2" }, { name: n, shows: "3" }, { name: f, shows: "[1], [5], [2]" }] } }
expectedFailures:
    cells:
        ref: "#5253"
        reason: "a conditional with no case shown is a blank item of a for"
        fails:
            - "after the load: f shows"
```

```yaml case
name: a blank keeps its place in a list and in a for
doenetML: |
    <mathInput name="mi"/><p name="q"><list name="l">1 $mi 2</list></p><p name="n">$l.numItems</p><p name="f"><repeat for="1 $mi 2" valueName="v">[$v]</repeat></p>
expect:
    showsOf: [{ name: q, shows: "1, ＿, 2" }, { name: n, shows: "3" }, { name: f, shows: "[1], [＿], [2]" }]
```

```yaml case
name: what holds nothing isn't counted among what a group holds, so a tag is made from the one component beside it, and is a blank with an info when there is none
doenetML: |
    <setup><group name="g"><group/><math>7</math></group><group name="h"><group/><group/></group><group name="k"><list/><math>8</math></group><list name="l0" type="math"/><group name="r"><repeat for="$l0" valueName="v"><math>$v</math></repeat><math>9</math></group><group name="c"><conditionalContent><case condition="false"><text>a</text></case></conditionalContent><math>6</math></group></setup>
    <p name="p"><math extend="$g"/>|<math extend="$h"/>|<math extend="$k"/>|<math extend="$r"/>|<math extend="$c"/></p>
expect: { showsOf: [{ name: p, shows: "7|＿|8|9|6" }], diagnostics: [{ level: info, marks: '<math extend="$h"/>' }] }
expectedFailures:
    js:
        ref: "#5009"
        reason: "what holds nothing is counted: a math from such a group is a blank or an error"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0064 at "<math extend=\"$r\"/>"'
            - 'after the load: unexpected error doenet-e0064 at "<math extend=\"$c\"/>"'
    cells:
        ref: "#5009"
        reason: "what holds nothing is counted: a math from such a group is a blank or an error"
        fails:
            - "after the load: p shows"
            - 'after the load: no info at "<math extend=\"$h\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$g\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$h\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$k\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$r\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$c\"/>"'
```

```yaml case
name: a conditional that could show something counts among what a group holds while it shows nothing
doenetML: |
    <booleanInput name="b"/><setup><group name="g"><conditionalContent><case condition="$b"><math>5</math></case></conditionalContent><math>7</math></group></setup>
    <p name="p"><math extend="$g"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: '<math extend="$g"/>' }] }
```

### VALUES-1.3: a blank equals nothing, and logic over it is true or false

**Rule.** A blank never equals anything: a value, another blank, or itself. A comparison with a
blank operand is `false` (`=`, `<`, `>`, `≤`, `≥`, `∈`, `⊂`, `⊃`), and each negated relation is the
negation of its relation, so `≠` with a blank is `true`. A blank operand of `not`, `and` or `or` is
not true. A boolean is true or false, never blank, and a condition holding a blank doesn't hold.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi"/><mathInput name="mj"/><boolean>$mi = $mj</boolean><boolean>$mi = $mi</boolean><boolean>$mi < 2</boolean><boolean>$mi != 1</boolean><boolean>not ($mi = 1)</boolean>` | shows `[] [] false false false true true`. Type `1` in `mi`: `[1] [] false true true false false` |
| `<mathInput name="mi"/><conditionalContent><case condition="$mi < 2">small</case><else>other</else></conditionalContent>` | shows `[] other`. Type `1` in `mi`: `[1] small` |

**Exceptions.** An answer with nothing entered earns no credit, whatever its awards say:
ANSWERS-1.9. `matchBlanks` lets a blank match a blank, in an answer (ANSWERS-1.9) or a `<boolean>`
([its spec](../tags/boolean.md)). An empty text is not a blank: VALUES-2.4. A boolean response not
yet submitted is missing, so it is `＿`: ANSWERS-1.2.

**Why.** Every comparison with a blank in it could be meant either way; a blank never matching
anything keeps a reader's unanswered question from earning credit or satisfying a condition, and a
two-valued boolean keeps every "not answered yet" condition simple.

**Related.** VALUES-1.2, VALUES-2.4, VALUES-2.5, ANSWERS-1.2, ANSWERS-1.9.

**Status.** Known violations: #5864 (the JavaScript core: a boolean made from an entry that isn't there takes a
change),
#2830 (`∋`, `⊆`, `⊇` and their negations aren't evaluated), #3509 (the JavaScript core gives no
warning at a math that doesn't parse).

**Cases.**

```yaml case
name: a blank equals nothing, itself included, and a negated relation is true
doenetML: <mathInput name="mi"/><mathInput name="mj"/><boolean>$mi = $mj</boolean><boolean>$mi = $mi</boolean><boolean>$mi < 2</boolean><boolean>$mi != 1</boolean><boolean>not ($mi = 1)</boolean>
expect: { shows: "[] [] false false false true true" }
steps:
    - do: typeMath
      name: mi
      value: "1"
      expect: { shows: "[1] [] false true true false false" }
```

```yaml case
name: a condition holding a blank doesn't hold
doenetML: <mathInput name="mi"/><conditionalContent><case condition="$mi < 2">small</case><else>other</else></conditionalContent>
expect: { shows: "[] other" }
steps:
    - do: typeMath
      name: mi
      value: "1"
      expect: { shows: "[1] small" }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: an empty math, or one that doesn't parse, equals nothing
doenetML: <p><boolean><math></math> = <math></math></boolean>|<boolean><math></math> != <math></math></boolean>|<boolean><math>/</math> = <math>-</math></boolean>|<boolean><math>/</math> != <math>-</math></boolean></p>
expect:
    shows: "false|true|false|true"
    diagnostics:
        - { level: warning, marks: <math>/</math> }
        - { level: warning, marks: <math>-</math> }
        - { level: warning, marks: <math>/</math> }
        - { level: warning, marks: <math>-</math> }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning at a math written that doesn't parse"
        fails:
            - 'after the load: no warning at "<math>/</math>"'
            - 'after the load: no warning at "<math>-</math>"'
```

```yaml case
principle: VALUES-1.4
name: every relation and logic over a blank
doenetML: <mathInput name="mi"/><p><boolean>$mi != $mi</boolean>|<boolean>$mi elementof {1,2}</boolean>|<boolean>$mi notelementof {1,2}</boolean>|<boolean>$mi >= 2</boolean>|<boolean>$mi &lt;= 2</boolean>|<boolean>not $mi</boolean>|<boolean>$mi and true</boolean>|<boolean>$mi or true</boolean></p>
expect:
    shows: "[] true|false|true|false|false|true ⟦⟧|false ⟦⟧|true ⟦⟧"
    diagnostics:
        - { level: error, marks: $mi }
        - { level: error, marks: $mi }
        - { level: error, marks: $mi }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole <boolean>"
        fails:
            - 'after the load: shows'
            - 'no error at "$mi"'
            - 'unexpected warning doenet-w0203 at "<boolean>not $mi</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$mi and true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$mi or true</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$mi"'
            - 'unexpected warning doenet-w0203 at "$mi"'
```

```yaml case
name: a comparison with a blank is false and its negation true, whatever the blank comes from, until it has a value
principle: ANSWERS-1.2
doenetML: |
    <mathInput name="mi"/>
    <answer name="a"><mathInput name="ai"/>1</answer>
    <setup><math name="bad">@</math></setup>
    <p name="pi"><boolean>$mi = 1</boolean>|<boolean>$mi != 1</boolean>|<boolean>$mi + 1 = 2</boolean>|<boolean>$mi + 1 != 2</boolean>|<boolean>not ($mi != 1)</boolean></p>
    <p name="pb"><boolean>$bad = 1</boolean>|<boolean>$bad != 1</boolean>|<boolean>$bad = $mi</boolean></p>
    <p name="ps"><boolean>$a.submittedResponse = 1</boolean>|<boolean>$a.submittedResponse != 1</boolean>|<boolean>$a.submittedResponses.ai = 1</boolean></p>
    <p name="pa"><boolean>$a = 1</boolean>|<boolean>$a != 1</boolean></p>
expect:
    showsOf:
        - { name: pi, shows: "false|true|false|true|false" }
        - { name: pb, shows: "false|true|false" }
        - { name: ps, shows: "false|true|false" }
        - { name: pa, shows: "false|true" }
    diagnostics: [{ level: warning, marks: <math name="bad">@</math> }]
steps:
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: pi, shows: "true|false|true|false|true" }], diagnostics: [{ level: warning, marks: <math name="bad">@</math> }] } }
    - { do: typeMath, name: ai, value: "1", expect: { showsOf: [{ name: ps, shows: "false|true|false" }], diagnostics: [{ level: warning, marks: <math name="bad">@</math> }] } }
    - do: submit
      name: a
      expect:
          showsOf:
              - { name: ps, shows: "true|false|true" }
              - { name: pa, shows: "true|false" }
          diagnostics: [{ level: warning, marks: <math name="bad">@</math> }]
    - { do: typeMath, name: ai, value: "", expect: { diagnostics: [{ level: warning, marks: <math name="bad">@</math> }] } }
    - do: submit
      name: a
      expect:
          showsOf:
              - { name: ps, shows: "false|true|false" }
              - { name: pa, shows: "false|true" }
          diagnostics: [{ level: warning, marks: <math name="bad">@</math> }]
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning at a math written that doesn't parse"
        fails:
            - 'after the load: no warning at "<math name=\"bad\">@</math>"'
            - 'after step 1 (typeMath): no warning at "<math name=\"bad\">@</math>"'
            - 'after step 2 (typeMath): no warning at "<math name=\"bad\">@</math>"'
            - 'after step 3 (submit): no warning at "<math name=\"bad\">@</math>"'
            - 'after step 4 (typeMath): no warning at "<math name=\"bad\">@</math>"'
            - 'after step 5 (submit): no warning at "<math name=\"bad\">@</math>"'
```

```yaml case
name: each relation of sets over a blank is false, and its negation true, until the blank has a value; with matchBlanks a blank equals one written in the boolean
doenetML: |
    <mathInput name="mx"/><mathInput name="ms"/>
    <p name="p"><boolean>$mx ∈ {1,2}</boolean>|<boolean>$mx ∉ {1,2}</boolean>|<boolean>$ms ⊂ {1,2}</boolean>|<boolean>$ms ⊄ {1,2}</boolean>|<boolean>$ms notsubset {1,2}</boolean>|<boolean>{1,2} ⊃ $ms</boolean>|<boolean>{1,2} ⊅ $ms</boolean>|<boolean>{1,2} notsuperset $ms</boolean></p>
    <p name="m"><boolean matchBlanks>$mx ∉ {1,2}</boolean>|<boolean matchBlanks>$mx = ＿</boolean>|<boolean matchBlanks>$mx != ＿</boolean></p>
expect: { showsOf: [{ name: p, shows: "false|true|false|true|true|false|true|true" }, { name: m, shows: "true|true|false" }] }
steps:
    - { do: typeMath, name: mx, value: "1", expect: { showsOf: [{ name: m, shows: "false|false|true" }] } }
    - { do: typeMath, name: ms, value: "\\{1\\}", expect: { showsOf: [{ name: p, shows: "true|false|true|false|false|true|false|false" }] } }
    - { do: typeMath, name: mx, value: "3", expect: {} }
    - { do: typeMath, name: ms, value: "\\{3\\}", expect: { showsOf: [{ name: p, shows: "false|true|false|true|true|false|true|true" }] } }
```

```yaml case
name: a blank under not, and, or or xor isn't true, written with the words or as tags
doenetML: |
    <answer name="a"><booleanInput name="bi"/>true</answer>
    <p name="w"><boolean>not $a.submittedResponse</boolean>|<boolean>$a.submittedResponse and true</boolean>|<boolean>$a.submittedResponse or true</boolean>|<boolean>$a.submittedResponse or false</boolean></p>
    <p name="t"><not>$a.submittedResponse</not>|<and>$a.submittedResponse true</and>|<or>$a.submittedResponse true</or>|<or>$a.submittedResponse false</or>|<xor>$a.submittedResponse true</xor></p>
expect: { showsOf: [{ name: w, shows: "true|false|true|false" }, { name: t, shows: "true|false|true|false|true" }] }
steps:
    - { do: setBoolean, name: bi, value: true, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: w, shows: "false|true|true|true" }, { name: t, shows: "false|true|true|true|false" }] } }
```

```yaml case
name: logic over a blank in a hide, a condition and a credit is as in a boolean
doenetML: |
    <mathInput name="mi"/>
    <p hide="$mi = 1">a</p><p hide="$mi != 1">b</p><p hide="not ($mi = 1)">c</p>
    <conditionalContent><case condition="not ($mi = 1)">A</case><else>B</else></conditionalContent>
    <answer name="ans"><award credit="not ($mi = 1)"><when>true</when></award></answer>
    <p>$ans.creditAchieved</p>
expect: { shows: "[] a A [answer] 0" }
steps:
    - { do: submit, name: ans, expect: { shows: "[] a A [answer] 1" } }
    - { do: typeMath, name: mi, value: "1", expect: { shows: "[1] b c B [answer] 1" } }
    - { do: submit, name: ans, expect: { shows: "[1] b c B [answer] 0" } }
```

```yaml case
name: a test of a blank is false, never a blank
doenetML: |
    <mathInput name="mi"/>
    <p name="p"><isNumber>$mi</isNumber>|<isInteger>$mi</isInteger>|<isBetween limits="0 2">$mi</isBetween></p>
    <p name="q"><matchesPattern pattern="()^2">$mi</matchesPattern>|<hasSameFactoring><math>$mi (x+1)</math><math>(x+2)(x+1)</math></hasSameFactoring></p>
expect: { showsOf: [{ name: p, shows: "false|false|false" }, { name: q, shows: "false|false" }] }
steps:
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: p, shows: "true|true|true" }] } }
    - { do: typeMath, name: mi, value: "x^2", expect: { showsOf: [{ name: p, shows: "false|false|false" }, { name: q, shows: "true|false" }] } }
    - { do: typeMath, name: mi, value: "x+2", expect: { showsOf: [{ name: q, shows: "false|true" }] } }
```

```yaml case
name: a math holding a blank part is compared by its value, in which the blank equals nothing
principle: [VALUES-2.5, boolean.match-blanks]
doenetML: |
    <mathInput name="mi"/>
    <setup><math name="m">$mi</math><math name="v" valueOnBlank="0">$mi</math></setup>
    <p name="s">$m|$v</p>
    <p name="p"><isBlank>$m</isBlank>|<boolean>$m != 1</boolean>|<boolean>$m = x + ＿</boolean>|<boolean>$m = $m</boolean>|<boolean matchBlanks>$m = x + ＿</boolean></p>
expect: { showsOf: [{ name: s, shows: "＿|0" }, { name: p, shows: "true|true|false|false|false" }] }
steps:
    - { do: typeMath, name: mi, value: "x+{}", expect: { showsOf: [{ name: s, shows: "x + ＿|x + ＿" }, { name: p, shows: "false|true|false|false|true" }] } }
```

```yaml case
name: a tuple, interval or matrix with a blank entry doesn't equal itself, except with matchBlanks
principle: boolean.match-blanks
doenetML: |
    <setup><mathInput name="a" prefill="1"/><mathInput name="b"/>
      <math name="iv" createIntervals>($a, $b]</math>
      <matrix name="mx"><row><math>$a</math><math>$b</math></row></matrix>
      <matrix name="m12"><row><math>1</math><math>2</math></row></matrix></setup>
    <mathInput name="bb" bindValueTo="$b"/>
    <p name="t"><boolean>($a, $b) = (1, 2)</boolean>|<boolean>($a, $b) != (1, 2)</boolean>|<boolean>($a, $b) = ($a, $b)</boolean>|<boolean matchBlanks>($a, $b) = ($a, $b)</boolean></p>
    <p name="i"><boolean>$iv = (1, 2]</boolean>|<boolean>$iv = $iv</boolean>|<boolean>$iv != $iv</boolean>|<boolean matchBlanks>$iv = $iv</boolean></p>
    <p name="m"><boolean>$mx = $m12</boolean>|<boolean>$mx != $m12</boolean>|<boolean>$mx = $mx</boolean>|<boolean>$mx != $mx</boolean>|<boolean matchBlanks>$mx = $mx</boolean></p>
expect:
    showsOf:
        - { name: t, shows: "false|true|false|true" }
        - { name: i, shows: "false|false|true|true" }
        - { name: m, shows: "false|true|false|true|true" }
steps:
    - do: typeMath
      name: bb
      value: "2"
      expect:
          showsOf:
              - { name: t, shows: "true|false|true|true" }
              - { name: i, shows: "true|true|false|true" }
              - { name: m, shows: "true|false|true|false|true" }
```

```yaml case
name: in a repeat, an entry a list of numbers, texts or booleans doesn't have equals nothing, not an empty text or false, and matchBlanks matches it with a blank
principle: [VALUES-1.2, VALUES-2.4]
doenetML: |
    <setup><list name="l" type="number">1 2 2</list><list name="t" type="text">a b b</list><list name="b" type="boolean">true false false</list></setup>
    <mathInput name="blank"/><textInput name="ti"/><booleanInput name="bi"/>
    <p name="n"><repeatForSequence from="2" to="4" step="2" valueName="v"><text><boolean>$l[$v] = $l[$v]</boolean>|<boolean>$l[$v] != $l[$v]</boolean>|<boolean>$l[$v] = <number>0/0</number></boolean>|<boolean matchBlanks>$l[$v] = $blank</boolean></text></repeatForSequence></p>
    <p name="t2"><repeatForSequence from="2" to="4" step="2" valueName="v"><text><boolean>$t[$v] = $t[$v]</boolean>|<boolean>$t[$v] != $t[$v]</boolean>|<boolean>$t[$v] != <text>a</text></boolean>|<boolean>$t[$v] = <text/></boolean>|<boolean>$t[$v] = $ti</boolean></text></repeatForSequence></p>
    <p name="b2"><repeatForSequence from="2" to="4" step="2" valueName="v"><text><boolean>$b[$v] = $b[$v]</boolean>|<boolean>not ($b[$v] = $b[$v])</boolean>|<boolean>$b[$v] = false</boolean>|<boolean>$b[$v] = $bi</boolean></text></repeatForSequence></p>
    <p name="v"><repeatForSequence from="2" to="4" step="2" valueName="v"><text>$t[$v]</text></repeatForSequence>|<repeatForSequence from="2" to="4" step="2" valueName="v"><boolean>$b[$v]</boolean></repeatForSequence></p>
expect:
    showsOf:
        - { name: n, shows: "true|false|false|false, false|true|false|true" }
        - { name: t2, shows: "true|false|true|false|false, false|true|true|false|false" }
        - { name: b2, shows: "true|false|true|true, false|true|false|false" }
        - { name: v, shows: "b, ＿|false, false" }
```

```yaml case
name: the places chosen in two choice inputs aren't equal while neither has a choice made, and are once the same one is
principle: ANSWERS-1.9
doenetML: |
    <choiceInput name="c1"><choice>a</choice><choice>b</choice></choiceInput><choiceInput name="c2"><choice>a</choice><choice>b</choice></choiceInput>
    <answer name="ans"><award><when>$c1.selectedIndex = $c2.selectedIndex</when></award></answer>
    <p name="p"><boolean>$c1.selectedIndex = $c2.selectedIndex</boolean>|<boolean>$c1.selectedIndex != $c2.selectedIndex</boolean>|$ans.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "false|true|0" }] }
steps:
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "false|true|0" }] } }
    - { do: choose, name: c1, index: 2, expect: { showsOf: [{ name: p, shows: "false|true|0" }] } }
    - { do: choose, name: c2, index: 2, expect: { showsOf: [{ name: p, shows: "true|false|0" }] } }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "true|false|1" }] } }
```

```yaml case
name: in a repeat, an award comparing a response with an entry a list doesn't have isn't earned, an unchecked box with a missing boolean included
principle: [ANSWERS-1.9, VALUES-1.2]
doenetML: |
    <setup><list name="l" type="number">1 2 3</list><list name="t" type="text">a b c</list><list name="b" type="boolean">true false false</list></setup>
    <repeatForSequence name="r" from="2" to="4" step="2" valueName="v">
      <answer name="a"><mathInput name="mi" prefill="2"/><award><when>$mi = 2 and $l[$v] = $l[$v]</when></award></answer><answer name="n"><mathInput prefill="2"/><award>$l[$v]</award></answer>
      <answer name="bw"><booleanInput name="bi"/><award><when>$b[$v] = $bi</when></award></answer><answer name="ba"><booleanInput/><award>$b[$v]</award></answer>
      <answer name="tw"><textInput name="ti"/><award><when>$t[$v] = $ti</when></award></answer><answer name="ta"><textInput/><award>$t[$v]</award></answer><answer name="tt" type="text"><award>$t[$v]</award></answer>
    </repeatForSequence>
    <p name="p1">$r[1].a.creditAchieved $r[1].n.creditAchieved $r[1].ba.creditAchieved|$r[2].a.creditAchieved $r[2].n.creditAchieved $r[2].ba.creditAchieved</p>
    <p name="p2">$r[1].bw.creditAchieved|$r[2].bw.creditAchieved</p>
    <p name="p3">$r[1].tw.creditAchieved|$r[2].tw.creditAchieved</p>
    <p name="p4">$r[1].ta.creditAchieved $r[1].tt.creditAchieved|$r[2].ta.creditAchieved $r[2].tt.creditAchieved</p>
expect: { showsOf: [{ name: p1, shows: "0 0 0|0 0 0" }] }
steps:
    - { do: submit, name: "r[1].a", expect: {} }
    - { do: submit, name: "r[2].a", expect: {} }
    - { do: submit, name: "r[1].n", expect: {} }
    - { do: submit, name: "r[2].n", expect: {} }
    - { do: submit, name: "r[1].ba", expect: {} }
    - { do: submit, name: "r[2].ba", expect: { showsOf: [{ name: p1, shows: "1 1 1|0 0 0" }] } }
    - { do: typeText, name: "r[1].ta", value: b, expect: {} }
    - { do: submit, name: "r[1].ta", expect: {} }
    - { do: submit, name: "r[2].ta", expect: {} }
    - { do: typeText, name: "r[1].tt", value: b, expect: {} }
    - { do: submit, name: "r[1].tt", expect: {} }
    - { do: submit, name: "r[2].tt", expect: { showsOf: [{ name: p4, shows: "1 1|0 0" }] } }
    - { do: submit, name: "r[1].bw", expect: {} }
    - { do: submit, name: "r[2].bw", expect: { showsOf: [{ name: p2, shows: "1|0" }] } }
    - { do: typeText, name: "r[1].ti", value: b, expect: {} }
    - { do: submit, name: "r[1].tw", expect: {} }
    - { do: submit, name: "r[2].tw", expect: { showsOf: [{ name: p3, shows: "1|0" }] } }
```

```yaml case
name: in a repeat, a boolean operator reads an entry a list doesn't have as not true, and is never blank
principle: VALUES-1.2
doenetML: |
    <setup><list name="b" type="boolean">true false</list></setup>
    <p><repeatForSequence from="1" to="3" valueName="v"><text><and>$b[$v] true</and>|<and>$b[$v]</and>|<and>$b[$v] $b[$v]</and>|<or>$b[$v] true</or>|<not>$b[$v]</not>|<iff>$b[$v] true</iff>|<implies>$b[$v] true</implies>|<implies>true $b[$v]</implies></text></repeatForSequence></p>
expect: { shows: "true|true|true|true|false|true|true|true, false|false|false|true|true|false|true|false, false|false|false|true|true|false|true|false" }
```

```yaml case
name: a boolean made from an entry an index doesn't name is false, so its not is true in a hide and a condition, follows the index, and takes no change while there is none
principle: [VALUES-1.3, VALUES-2.3, INTERACTION-1.1]
doenetML: |
    <setup><list name="l" type="boolean">true false</list></setup><mathInput name="i" prefill="5"/><booleanInput name="b" bindValueTo="$e"/>
    <p name="p"><boolean name="e" extend="$l[$i]"/> <text hide="$e">t</text><text hide="not $e">u</text> <conditionalContent><case condition="not $e">A</case><else>B</else></conditionalContent></p>
expect: { showsOf: [{ name: p, shows: "false t A" }], diagnostics: &d [{ level: info, marks: '<boolean name="e" extend="$l[$i]"/>' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "false t A" }], diagnostics: *d } }
    - { do: typeMath, name: i, value: "1", expect: { showsOf: [{ name: p, shows: "true u B" }], diagnostics: *d } }
    - { do: typeMath, name: i, value: "7", expect: { showsOf: [{ name: p, shows: "false t A" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#5864, #3949"
        reason: "a change to the boolean is taken while there is no entry; an info comes and goes with the value"
        fails:
            - "after step 1 (setBoolean): p shows"
            - 'after step 2 (typeMath): no info at "<boolean name=\"e\" extend=\"$l[$i]\"/>"'
```

```yaml case
name: an answer that compares two functions' minimums where neither has one records two blanks, and earns nothing
principle: [VALUES-1.3, function.global-extrema]
doenetML: |
    <setup><function name="f">x</function><function name="g">-x^2</function></setup>
    <answer name="a"><award><when>$f.globalMinimumLocation = $g.globalMinimumLocation</when></award></answer><p name="p">$a.numResponses $a.creditAchieved</p><p name="q">[$a.submittedResponses]</p>
expect: { showsOf: [{ name: p, shows: "2 0" }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "2 0" }, { name: q, shows: "[＿, ＿]" }] } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "the responses are NaN"
        fails:
            - "after step 1 (submit): q shows"
    cells:
        ref: "#5269"
        reason: "a function has no globalMinimumLocation"
        fails:
            - "after the load: p shows"
            - 'unexpected error doenet-e0106 at "$f.globalMinimumLocation"'
            - 'unexpected error doenet-e0106 at "$g.globalMinimumLocation"'
            - "after step 1 (submit): p shows"
            - "after step 1 (submit): q shows"
```

### VALUES-2.3: what is computed from a blank: the result's type decides

**Rule.** A math or a text holds a blank as a part, and is shown with it: `＿ + 1`, `x ＿ y`. A
number or an integer computed from a blank is a blank, not `NaN`: a `<number>` of one, an
expression, a number operator such as `<sum>` or `<mean>` over one, a numeric function evaluated at
one. `NaN` is kept for a computation on present values that has no value, such as `0/0`. A
component made from its content (a point, a function, a shape) is a blank when a child it reads is
one, and a shape made from a blank point is a blank. A list holds a blank as a blank entry. A
property with no value now is a blank, never an empty or `null` value: `$P.z` of a point in the
plane whose dimension could become 3. Where the DoenetML fixes the dimension, `$P.z` can never give
anything, and is an error (DIAGNOSTICS-2.7). An `<angle>` whose measure nothing gives is a
blank.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi"/><math>$mi + 1</math><number>$mi + 1</number><number>$mi</number><text>x $mi y</text>` | shows `[] ＿ + 1 ＿ ＿ x ＿ y`. Type `2` in `mi`: `[2] 2 + 1 3 2 x 2 y` |
| `<mathInput name="mi"/><list name="m" type="number">1 $mi 3</list><p><sum>$m</sum></p>` | shows `[] 1, ＿, 3 ＿` |
| `<mathInput name="mi"/><list name="m" type="math">1 $mi 3</list><p><sum>$m</sum></p>` | shows `[] 1, ＿, 3 1 + ＿ + 3` |
| `<number>0/0</number>` | shows `NaN` |
| `<mathInput name="mi" prefill="(1,2)"/><point name="P" coords="$mi"/><p>[$P.z]</p>` | shows `[(1, 2)] (1, 2) [＿]`, with an info at `$P.z` (DIAGNOSTICS-2.9). Type `(1,2,3)` in `mi`: `[(1, 2, 3)] (1, 2, 3) [3]` |
| `<angle/><p>end</p>` | shows `＿ end` |

**Exceptions.** A boolean is never blank: VALUES-1.3. A point's coordinates: VALUES-2.6.
`valueOnBlank` gives a value in place of a blank: VALUES-2.5.

**Why.** A blank is almost never what the author meant, or it is a state that lasts until a reader
enters something. So a result computed from one shows that a blank was involved, rather than
hiding it behind a value: `0 × ＿` is `＿`. A math can hold the blank as a part; a number can't.

**Related.** VALUES-1.2, VALUES-2.5, VALUES-2.6, LISTS-1.2.

**Status.** Known violations: #5868 (both cores: a point whose content is a tuple plus a blank), #5871 (the cells
core: the vertex of a parabola with `a` 0),
#3210 (the JavaScript core shows `NaN` for a number computed from a
blank input or entry, for a number list's blank entry and `<sum>`, and for `<number
extend="$P.z"/>`), #3949 and #5180 (no info at load at `$P.z` of a point whose dimension can
change), #4448 (the JavaScript core gives an empty text for the value of a text choice no longer
shown), #3235 (the JavaScript core's flat document shows a missing tag as the tag written empty),
#3202 (both cores: clearing an input bound to a number property makes it a blank).

**Cases.**

```yaml case
name: a math and a text hold a blank; a number computed from one is a blank
doenetML: <mathInput name="mi"/><math>$mi + 1</math><number>$mi + 1</number><number>$mi</number><text>x $mi y</text>
expect: { shows: "[] ＿ + 1 ＿ ＿ x ＿ y" }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[2] 2 + 1 3 2 x 2 y" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a number computed from a blank input is NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: a number list holds a blank entry, and its sum is a blank
doenetML: <mathInput name="mi"/><list name="m" type="number">1 $mi 3</list><p><sum>$m</sum></p>
expect: { shows: "[] 1, ＿, 3 ＿" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "the entry and the sum are NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: a math list holds a blank entry, and its sum holds the blank
doenetML: <mathInput name="mi"/><list name="m" type="math">1 $mi 3</list><p><sum>$m</sum></p>
expect: { shows: "[] 1, ＿, 3 1 + ＿ + 3" }
```

```yaml case
name: NaN is kept for a computation on present values with no value
doenetML: <number>0/0</number>
expect: { shows: NaN }
```

```yaml case
name: a computation with no one value, 0/0, 0^0, and with infinities one over another, less another, times 0 or as a power, is NaN, and so is what is computed from it
doenetML: |
    <p><number>-0/0</number> <number>0^0</number> <number>Infinity/Infinity</number> <number>Infinity-Infinity</number> <number>0*Infinity</number> <number>Infinity^0</number> <number>1^Infinity</number> <number><math>0/0</math></number> <number><number>0^0</number>^0</number></p>
expect: { shows: NaN NaN NaN NaN NaN NaN NaN NaN NaN }
expectedFailures:
    cells:
        ref: "#5840"
        reason: "NaN to the power 0 is 1"
        fails:
            - "after the load: shows"
```

```yaml case
name: an angle whose measure nothing gives is a blank
doenetML: <angle/><p>end</p>
expect: { shows: ＿ end }
```

```yaml case
name: in a repeat, a number from an index past a fixed end is a blank in that iteration only
principle: VALUES-1.3
# Pinning: as decided on #3792, a blank there with no diagnostic, since the reference names something in the other iterations; both cores agree.
doenetML: <setup><list name="l" type="number">10 20</list></setup><p><repeatForSequence name="r" from="1" to="3" indexName="i"><number>$l[$i] + 1</number></repeatForSequence></p><p>[$r[3]][<boolean>$r[3] = $r[3]</boolean>]</p><p><repeatForSequence from="1" to="3" indexName="i"><number>$l[$i]</number></repeatForSequence></p>
expect: { shows: "11, 21, ＿ [＿][false] 10, 20, ＿" }
```

```yaml case
name: in a repeat, a number computed from a blank outside is a blank in every iteration
doenetML: <mathInput name="mi"/><setup><number name="c">$mi</number></setup><p><repeatForSequence name="r" from="1" to="2" indexName="i"><number>$i + $c</number></repeatForSequence></p><p>[$r[2]]</p>
expect: { shows: "[] ＿, ＿ [＿]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 6, 7 [7]" }
expectedFailures:
    js:
        ref: "#3828"
        reason: "the iterations stay blank when the value in the setup changes, though $r[2] shows 7"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a number whose content is a blank is a blank, by name, as its value, in a tag made from it, whole or in an expression, until it has a value
principle: [VALUES-1.2, VALUES-1.3]
doenetML: |
    <mathInput name="mi"/><setup><number name="n">$mi</number></setup>
    <p name="p">$n|$n.value|<number extend="$n"/>|<number extend="$n.value"/>|<math extend="$n"/>|<text extend="$n"/>|<math>$n</math>|<math simplify>$n + 1</math>|<integer>$mi</integer>|<number><math>＿</math> + 1</number></p><p name="q"><boolean>$n = $n</boolean></p>
    <p name="f"><math><math extend="$n"/></math>|<math><number>$n</number></math></p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿|＿|＿|＿|＿+1|＿|＿" }, { name: q, shows: "false" }, { name: f, shows: "＿|＿" }] }
steps:
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: p, shows: "2|2|2|2|2|2|2|3|2|＿" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: mi, value: "", expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿|＿|＿|＿|＿+1|＿|＿" }, { name: q, shows: "false" }] } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "an integer of a blank, and a number computed from a blank written in it, are NaN"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: a label and a text hold a missing math, number or text as a blank, hidden or not, and a missing boolean as false
principle: VALUES-1.3
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><math name="m">1</math><number name="n">2</number><text name="t">a</text><boolean name="B">true</boolean><point name="P">(3,4)</point></case></conditionalContent></setup>
    <graph><point name="P5"><label>A $cc.P B</label></point><point name="P1"><label>A $cc.m B</label></point><point name="P2"><label>A <number extend="$cc.n"/> B</label></point><point name="P3"><label>A <text extend="$cc.t"/> B</label></point><point name="P4"><label>A <boolean extend="$cc.B"/> B</label></point><label name="L">A $cc.m B</label></graph><mathInput name="mi"><label>A <text extend="$cc.t"/> B</label></mathInput>
    <p name="p"><text>x $cc.t y</text>|<text>x <text extend="$cc.t" hide/></text>|<text>x <text extend="$cc.t"/></text>|<text>x <text hide>y</text></text></p>
expect: { showsOf: [{ name: p, shows: "x ＿ y|x ＿|x ＿|x y" }], renders: { L: { text: "A ＿ B" }, P2: { label: "A ＿ B" }, P3: { label: "A ＿ B" }, P4: { label: "A false B" }, P5: { label: "A ＿ B" }, mi: { label: "A ＿ B" } }, diagnostics: [{ level: info, marks: '<number extend="$cc.n"/>' }, { level: info, marks: '<text extend="$cc.t"/>' }, { level: info, marks: '<boolean extend="$cc.B"/>' }, { level: info, marks: '<text extend="$cc.t"/>' }, { level: info, marks: '<text extend="$cc.t" hide/>' }, { level: info, marks: '<text extend="$cc.t"/>' }, { level: info, marks: '$cc.P' }, { level: info, marks: '$cc.m' }, { level: info, marks: '$cc.m' }, { level: info, marks: '$cc.t' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "x a y|x a|x a|x y" }], renders: { L: { text: "A 1 B" }, P1: { label: 'A \(1\) B' }, P2: { label: "A 2 B" }, P3: { label: "A a B" }, P4: { label: "A true B" }, mi: { label: "A a B" } } } }
expectedFailures:
    js:
        ref: "#3235, #3949"
        reason: "a tag made from a name in a case not shown has no info; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<number extend=\"$cc.n\"/>"'
            - 'no info at "<text extend=\"$cc.t\"/>"'
            - 'no info at "<boolean extend=\"$cc.B\"/>"'
            - 'no info at "<text extend=\"$cc.t\" hide/>"'
            - 'no info at "$cc.P"'
            - 'no info at "$cc.m"'
            - 'no info at "$cc.t"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.P"'
            - 'no info at "$cc.m"'
            - 'no info at "$cc.t"'
```

```yaml case
name: a point, a vector and a shape made from a blank entry of a list are blanks, and so are the shape's measures, until it has a value
doenetML: |
    <mathInput name="mi"/><setup><list name="l">$mi (3,4)</list><point name="M">$l[1]</point></setup>
    <graph name="g"><polygon name="pg" vertices="(1,0) (0,0) $M"/><point name="Q">$l[1]</point><vector name="w">$l[1]</vector></graph><p name="p">$M|$Q|$w|$pg.area</p><p name="q"><boolean>$M = $M</boolean></p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿" }, { name: q, shows: "false" }], diagnostics: [{ level: info, marks: 'vertices="(1,0) (0,0) $M"' }, { level: info, marks: '<point name="M">$l[1]</point>' }, { level: info, marks: '<point name="Q">$l[1]</point>' }, { level: info, marks: '<vector name="w">$l[1]</vector>' }] }
steps:
    - { do: typeMath, name: mi, value: "(5,1)", expect: { showsOf: [{ name: p, shows: "(5,1)|(5,1)|(5,1)|0.5" }, { name: q, shows: "true" }] } }
expectedFailures:
    js:
        ref: "#3210, #3949"
        reason: "the area of a polygon with a blank vertex is NaN; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - "after the load: p shows"
            - 'no info at "vertices=\"(1,0) (0,0) $M\""'
            - 'no info at "<point name=\"M\">$l[1]</point>"'
            - 'no info at "<point name=\"Q\">$l[1]</point>"'
            - 'no info at "<vector name=\"w\">$l[1]</vector>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "vertices=\"(1,0) (0,0) $M\""'
            - 'no info at "<point name=\"M\">$l[1]</point>"'
            - 'no info at "<point name=\"Q\">$l[1]</point>"'
            - 'no info at "<vector name=\"w\">$l[1]</vector>"'
```

```yaml case
name: in a repeat, a function through a point a list doesn't have, and a line of best fit of one, are blanks
principle: REPEATS-1.1
doenetML: |
    <setup><list name="l" type="point">(1,2) (3,4)</list></setup><repeatForSequence name="r" from="2" to="3" valueName="v"><setup><function name="f" through="(1,1) $l[$v] (5,1)"/><bestFitLine name="b" data="(0,1) $l[$v] (5,7)"/></setup><p name="p">$$f(1)|$$f(3)|$b.slope</p></repeatForSequence>
expect: { showsOf: [{ name: "r[1].p", shows: "1|4|1.18" }, { name: "r[2].p", shows: "＿|＿|＿" }] }
```

```yaml case
name: a list of points holds a missing point as a blank entry, read by index, by a repeat and by a collect, and the entries after it keep their places
principle: LISTS-1.2
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><point name="P">(3,4)</point></case></conditionalContent></setup>
    <graph name="g"><list type="point" name="q">$cc.P <point name="Q">(5,6)</point> (7,1)</list></graph><graph name="k"><collect name="c" from="$g" componentType="point"/></graph>
    <p name="p">$q|$q[1]|$q[1].x|$q[2]|$c[1]</p><p name="r"><repeat for="$q" valueName="e">$e.y</repeat></p>
expect: { showsOf: [{ name: p, shows: "＿, (5, 6), (7, 1)|＿|＿|(5, 6)|＿" }, { name: r, shows: "＿, 6, 1" }], diagnostics: [{ level: info, marks: '$cc.P' }] }
steps:
    - { do: drag, name: Q, to: [-1, -2], expect: { showsOf: [{ name: p, shows: "＿, (-1, -2), (7, 1)|＿|＿|(-1, -2)|＿" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "(3, 4), (-1, -2), (7, 1)|(3, 4)|3|(-1, -2)|(3, 4)" }, { name: r, shows: "4, -2, 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$cc.P"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.P"'
```

```yaml case
name: a blank entry of a list of points takes no drag, and the entries after it, there and in a collect, are dragged as themselves; once it names a point it is dragged as that
principle: [VALUES-1.2, LISTS-1.4]
doenetML: |
    <list name="s" type="point">(1,2) (3,4)</list><mathInput name="i" prefill="3"/>
    <graph name="g"><list name="l" type="point">(1,2) $s[$i] (5,6) <point>(7,8)</point></list></graph><graph name="h"><collect componentType="point" from="$l"/></graph><p name="p">$l|$s</p>
expect: { showsOf: [{ name: p, shows: "(1,2), ＿, (5,6), (7,8)|(1,2), (3,4)" }], diagnostics: &i [{ level: info, marks: "$s[$i]" }] }
steps:
    - { do: drag, name: "h/point[4]", to: [-3, -4], expect: { showsOf: [{ name: p, shows: "(1,2), ＿, (5,6), (-3,-4)|(1,2), (3,4)" }], diagnostics: *i } }
    - { do: drag, name: "g/point[3]", to: [-1, -2], expect: { showsOf: [{ name: p, shows: "(1,2), ＿, (-1,-2), (-3,-4)|(1,2), (3,4)" }], diagnostics: *i } }
    - { do: drag, name: "g/point[2]", to: [9, 9], expect: { showsOf: [{ name: p, shows: "(1,2), ＿, (-1,-2), (-3,-4)|(1,2), (3,4)" }], diagnostics: *i } }
    - { do: typeMath, name: i, value: "2", expect: { showsOf: [{ name: p, shows: "(1,2), (3,4), (-1,-2), (-3,-4)|(1,2), (3,4)" }], diagnostics: *i } }
    - { do: drag, name: "g/point[2]", to: [9, 9], expect: { showsOf: [{ name: p, shows: "(1,2), (9,9), (-1,-2), (-3,-4)|(1,2), (9,9)" }], diagnostics: *i } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info where a reader could leave something missing"
        fails:
            - 'after the load: no info at "$s[$i]"'
            - 'after step 1 (drag): no info at "$s[$i]"'
            - 'after step 2 (drag): no info at "$s[$i]"'
            - 'after step 3 (drag): no info at "$s[$i]"'
            - 'after step 4 (typeMath): no info at "$s[$i]"'
            - 'after step 5 (drag): no info at "$s[$i]"'
```

```yaml case
name: a list of vectors holds a missing vector as a blank entry
principle: LISTS-1.2
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><vector name="V">(3,4)</vector></case></conditionalContent></setup>
    <graph name="g"><list type="vector" name="q">(1,2) $cc.V</list><vector name="v" extend="$q[2]"/></graph>
    <p name="p">$q|$q[2]</p><p name="s">$v</p>
expect: { showsOf: [{ name: p, shows: "(1,2), ＿|＿" }, { name: s, shows: "＿" }], diagnostics: [{ level: info, marks: '$cc.V' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "(1,2), (3,4)|(3,4)" }, { name: s, shows: "(3,4)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$cc.V"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.V"'
```

```yaml case
name: a list's blank entry is a blank wherever it is read, makes the list equal to nothing, and is kept by a copy of it
principle: [LISTS-1.2, VALUES-1.3, COPIES-1.5]
doenetML: |
    <mathInput name="mi"/><mathInput name="w" bindValueTo="$a[1]"/><setup><list name="a" type="number">$mi 2</list><list name="l">$mi 2</list><list name="t" type="text">a $mi</list></setup>
    <p name="p">$a|$a.numItems|$a[1]|<number>$a[1]</number>|<math extend="$a[1]"/>|<number extend="$a[1]"/>|<list extend="$a"/></p><p name="q"><boolean>$a = $a</boolean></p><p name="r">$l|$t|<math>$l[1]</math>|<list>$l[1] 2</list></p><p name="x">$l[2].latex|$l[1].latex|$a[1].text</p><p name="s"><text>$a</text></p>
    <p name="u"><repeat for="$a" valueName="e">$e</repeat></p><p name="c"><number copy="$a[1]"/>|<number copy="$a[2]"/></p>
expect: { showsOf: [{ name: p, shows: "＿, 2|2|＿|＿|＿|＿|＿, 2" }, { name: q, shows: "false" }, { name: r, shows: "＿, 2|a, ＿|＿|＿, 2" }, { name: x, shows: "2|＿|＿" }, { name: s, shows: "＿, 2" }, { name: u, shows: "＿, 2" }, { name: c, shows: "＿|2" }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "5, 2|2|5|5|5|5|5, 2" }, { name: q, shows: "true" }, { name: c, shows: "＿|2" }] } }
    - { do: reload, expect: { showsOf: [{ name: c, shows: "＿|2" }] } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a blank entry of a list of numbers is NaN, and the list equals itself"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: x shows"
            - "after the load: s shows"
            - "after the load: u shows"
            - "after the load: c shows"
            - "after step 1 (typeMath): c shows"
            - "after step 2 (reload): c shows"
```

```yaml case
name: a symbolic function at a blank holds it, and a numeric one is a blank; an operator that would give NaN from a blank is a blank, and from other values NaN
doenetML: |
    <mathInput name="mi"/><setup><function variables="u" name="f">1+u</function><function variables="u" name="fn" symbolic="false">1+u</function></setup>
    <p name="p">$$f($mi)|<evaluate function="$f" input="$mi"/></p><p name="pn">$$fn($mi)|<evaluate function="$fn" input="$mi"/>|<evaluate function="$f" input="$mi" forceNumeric/>|<evaluate function="$fn" input="2"/></p>
    <p name="q"><median>$mi</median>|<clampNumber>$mi</clampNumber>|<wrapNumberPeriodic>$mi</wrapNumberPeriodic></p><p name="q2"><median>1 2 x</median>|<clampNumber>x</clampNumber></p>
    <p name="r"><sum forceSymbolic>1 <number>$mi</number> 3</sum>|<sum>$mi x</sum></p>
expect: { showsOf: [{ name: p, shows: "1+＿|1+＿" }, { name: pn, shows: "＿|＿|＿|3" }, { name: q, shows: "＿|＿|＿" }, { name: q2, shows: "NaN|NaN" }, { name: r, shows: "1+＿+3|＿+x" }] }
```

```yaml case
name: in a repeat, a numeric function at an entry a list doesn't have is a blank, and a symbolic one holds the blank
principle: REPEATS-1.1
doenetML: |
    <setup><function variables="u" name="f">1+u</function><function variables="u" name="fn" symbolic="false">1+u</function><list name="l">1 2</list></setup>
    <p name="s"><repeatForSequence from="1" to="3" indexName="i"><evaluate function="$fn" input="$l[$i]"/></repeatForSequence>|<repeatForSequence from="1" to="3" indexName="i"><math>$$fn($l[$i])</math></repeatForSequence>|<repeatForSequence from="1" to="3" indexName="i"><evaluate function="$f" input="$l[$i]" forceNumeric/></repeatForSequence></p><p name="t"><repeatForSequence from="1" to="3" indexName="i"><evaluate function="$f" input="$l[$i]"/></repeatForSequence></p>
expect: { showsOf: [{ name: s, shows: "2, 3, ＿|2, 3, ＿|2, 3, ＿" }, { name: t, shows: "2, 3, 1+＿" }] }
```

```yaml case
name: an image's aspectRatio not written is a blank, takes a value from an input bound to it, and keeps it when the input is cleared; a copy made before keeps the blank, through a reload
principle: [INTERACTION-1.1, INTERACTION-1.2, COPIES-1.5, SAVING-2.1]
doenetML: |
    <graph name="gr"><image source="a.png" name="im" decorative/><image source="b.png" name="ib" aspectRatio="2" decorative/></graph><mathInput name="mi" bindValueTo="$im.aspectRatio"/><collect name="c" componentType="image" from="$gr"/>
    <p name="p">$im.aspectRatio|<number extend="$im.aspectRatio"/>|<math extend="$im.aspectRatio"/>|<text>$im.aspectRatio</text>|<number>$im.aspectRatio + 1</number>|$c[1].aspectRatio|<math simplify>$im.aspectRatio + 1</math></p><p name="b"><boolean>$im.aspectRatio = 0.5</boolean>|<boolean>$ib.aspectRatio = 2</boolean></p><p name="q"><number copy="$im.aspectRatio"/>|<repeat for="$c" valueName="e"><math copy="$e.aspectRatio"/></repeat></p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿|＿|＿|＿+1" }, { name: b, shows: "false|true" }, { name: q, shows: "＿|＿, 2" }] }
steps:
    - { do: typeMath, name: mi, value: "1/2", expect: { showsOf: [{ name: p, shows: "0.5|0.5|0.5|0.5|1.5|0.5|1.5" }, { name: b, shows: "true|true" }, { name: q, shows: "＿|＿, 2" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "0.5|0.5|0.5|0.5|1.5|0.5|1.5" }, { name: b, shows: "true|true" }, { name: q, shows: "＿|＿, 2" }] } }
    - { do: typeMath, name: mi, value: "", expect: { showsOf: [{ name: p, shows: "0.5|0.5|0.5|0.5|1.5|0.5|1.5" }, { name: b, shows: "true|true" }, { name: q, shows: "＿|＿, 2" }, { name: mi, shows: "[0.5]" }] } }
expectedFailures:
    js:
        ref: "#3210, #3202"
        reason: "a number computed from the blank, and a copy of it, are NaN; a cleared input makes the aspectRatio blank"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after step 1 (typeMath): q shows"
            - "after step 2 (reload): q shows"
            - "after step 3 (typeMath): p shows"
            - "after step 3 (typeMath): b shows"
            - "after step 3 (typeMath): q shows"
            - "after step 3 (typeMath): mi shows"
    cells:
        ref: "#3202"
        reason: "clearing the input makes the property a blank"
        fails:
            - "after step 3 (typeMath): p shows"
            - "after step 3 (typeMath): b shows"
            - "after step 3 (typeMath): mi shows"
```

```yaml case
name: a latex holds a blank, and in a repeat a math of each iteration
principle: REPEATS-1.1
doenetML: |
    <setup><list name="m">x y</list></setup><mathInput name="mi"/><p name="p"><repeatForSequence from="1" to="3" valueName="v"><latex>a $m[$v] b</latex></repeatForSequence></p><p name="q"><latex>a $mi b</latex></p>
expect: { showsOf: [{ name: p, shows: "a x b, a y b, a ＿ b" }, { name: q, shows: "a ＿ b" }] }
```

```yaml case
name: a function whose content is a blank is a blank, one that holds a blank keeps it, and a boolean of a blank is false
principle: VALUES-1.3
doenetML: |
    <mathInput name="mi"/><booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><boolean name="B">true</boolean></case></conditionalContent><boolean name="k">$cc.B</boolean></setup>
    <p name="p"><function>$mi</function>|<function>$mi + 1</function></p><p name="q">$k|<boolean>$k = $k</boolean>|<boolean>not $k</boolean></p>
expect: { showsOf: [{ name: p, shows: "＿|＿+1" }, { name: q, shows: "false|true|true" }], diagnostics: [{ level: info, marks: '$cc.B' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "true|true|false" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$cc.B"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.B"'
```

```yaml case
name: a number operator over a list with a blank entry is a blank, and a count counts the entry
doenetML: |
    <mathInput name="mi"/><setup><list name="a" type="number">1 $mi 3</list></setup><p name="p"><mean>$a</mean>|<product>$a</product>|<max>$a</max>|<sum>$a</sum></p><p name="q"><count>$a</count></p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿" }, { name: q, shows: "3" }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "3|15|5|9" }, { name: q, shows: "3" }] } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a blank entry of a list of numbers is NaN, and so is what is computed from it"
        fails:
            - "after the load: p shows"
```

```yaml case
name: an award's feedbackText not written is a blank, by name, on a tag and in a text
doenetML: |
    <setup><answer><mathInput/><award name="w">1</award></answer></setup><p>$w.feedbackText|<text extend="$w.feedbackText"/>|<text>$w.feedbackText</text></p>
expect: { shows: "＿|＿|＿" }
```

```yaml case
name: a blank math in a list of booleans is false, with an error
principle: VALUES-1.4
doenetML: |
    <mathInput name="mi"/><setup><list name="B" type="boolean">true $mi</list></setup><p name="p">$B</p>
expect: { showsOf: [{ name: p, shows: "true, false" }], diagnostics: [{ level: error, marks: $mi }] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$mi"'
            - 'unexpected warning doenet-w0203 at "$mi"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$mi"'
            - 'unexpected warning doenet-w0203 at "$mi"'
```

```yaml case
name: a vector whose head or tail is a blank point is a blank, unless its other attributes give it, and so are a point, a vector and a circle placed by one
principle: VALUES-2.6
doenetML: |
    <mathInput name="mi"/><setup><list name="l">$mi 2</list><point name="M">$l[1]</point></setup>
    <graph><vector name="A" tail="$M" head="(5,5)"/><vector name="B" head="$M"/><vector name="C" tail="$M" displacement="(1,1)"/><vector name="D" head="$M" tail="(0,0)" displacement="(1,1)"/><point name="E" coords="$M"/><vector name="F" displacement="$M"/><circle name="c" center="$M"/><circle name="d" center="$c.center"/></graph>
    <p name="p">$A|$B|$C|$E|$F</p><p name="q">$D</p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿|＿" }, { name: q, shows: "(1,1)" }], renders: { c: { center: [null, null] }, d: { center: [null, null] } }, diagnostics: [{ level: warning, marks: 'head="$M"' }, { level: info, marks: 'tail="$M"' }, { level: info, marks: 'tail="$M"' }, { level: info, marks: 'head="$M"' }, { level: info, marks: 'coords="$M"' }, { level: info, marks: 'displacement="$M"' }, { level: info, marks: 'center="$M"' }, { level: info, marks: 'center="$c.center"' }, { level: info, marks: '<point name="M">$l[1]</point>' }] }
steps:
    - { do: typeMath, name: mi, value: "(3,4)", expect: { showsOf: [{ name: p, shows: "(2,1)|(3,4)|(1,1)|(3,4)|(3,4)" }, { name: q, shows: "(1,1)" }], renders: { c: { center: [3, 4] }, d: { center: [3, 4] } } } }
expectedFailures:
    js:
        ref: "#3210, #3949"
        reason: "a point made from a blank has one coordinate, so an info says that two of the vectors have no value, and one shows its displacement; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected info doenet-w0008 at "<vector name=\"A\"'
            - 'after the load: unexpected info doenet-w0008 at "<vector name=\"C\"'
            - 'no info at "tail=\"$M\""'
            - 'no info at "head=\"$M\""'
            - 'no info at "coords=\"$M\""'
            - 'no info at "displacement=\"$M\""'
            - 'no info at "center=\"$M\""'
            - 'no info at "center=\"$c.center\""'
            - 'no info at "<point name=\"M\">$l[1]</point>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "tail=\"$M\""'
            - 'no info at "head=\"$M\""'
            - 'no info at "coords=\"$M\""'
            - 'no info at "displacement=\"$M\""'
            - 'no info at "center=\"$M\""'
            - 'no info at "center=\"$c.center\""'
            - 'no info at "<point name=\"M\">$l[1]</point>"'
```

```yaml case
name: in a repeat, a point or a vector whose content is an entry a list doesn't have is a blank, and one with a blank as a coordinate holds it
principle: REPEATS-1.1
doenetML: |
    <mathInput name="mi"/><setup><list name="l">(1,2) (3,4)</list></setup>
    <repeatForSequence name="r" from="2" to="3" valueName="v"><setup><point name="P">$l[$v]</point><vector name="w">$l[$v]</vector><point name="Q" x="$v">$l[$v]</point><point name="S">($v, $mi)</point></setup><p name="p">$P|$w</p><p name="q">$Q</p><p name="t">$S</p></repeatForSequence>
expect: { showsOf: [{ name: "r[1].p", shows: "(3,4)|(3,4)" }, { name: "r[1].q", shows: "(2,4)" }, { name: "r[1].t", shows: "(2,＿)" }, { name: "r[2].p", shows: "＿|＿" }, { name: "r[2].q", shows: "＿" }, { name: "r[2].t", shows: "(3,＿)" }], diagnostics: [{ level: info, marks: '<point name="S">($v, $mi)</point>' }] }
expectedFailures:
    js:
        ref: "#3210, #3949"
        reason: "a point beside a blank it uses has only the coordinates written; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - "after the load: r[2].q shows"
            - 'after the load: no info at "<point name=\"S\">($v, $mi)</point>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "<point name=\"S\">($v, $mi)</point>"'
```

```yaml case
name: in a repeat, a boolean of an entry a list doesn't have is false, and an input bound to it changes nothing
principle: [VALUES-1.3, INTERACTION-1.1]
doenetML: |
    <setup><list name="B" type="boolean">true true</list></setup>
    <repeatForSequence name="r" from="2" to="3" valueName="v"><p name="p"><boolean name="b">$B[$v]</boolean>|<boolean>$B[$v] or true</boolean></p><booleanInput name="bi" bindValueTo="$b"/></repeatForSequence>
expect: { showsOf: [{ name: "r[1].p", shows: "true|true" }, { name: "r[2].p", shows: "false|true" }] }
steps:
    - { do: setBoolean, name: "r[2].bi", value: true, expect: { showsOf: [{ name: "r[2].p", shows: "false|true" }] } }
    - { do: setBoolean, name: "r[1].bi", value: false, expect: { showsOf: [{ name: "r[1].p", shows: "false|true" }] } }
```

```yaml case
name: an image's aspectRatio keeps its value when an input bound to it is cleared, and takes the next number typed; a copy made before keeps its value
principle: [INTERACTION-1.1, INTERACTION-1.2, COPIES-1.5]
doenetML: |
    <graph><image source="a.png" name="im" aspectRatio="2" decorative/></graph><mathInput name="mi" bindValueTo="$im.aspectRatio"/><setup><math name="m" extend="$im.aspectRatio"/></setup>
    <p name="p">$im.aspectRatio|<number extend="$im.aspectRatio"/>|<text>$im.aspectRatio</text>|<number>$im.aspectRatio + 1</number></p><p name="q">$m|<math extend="$m"/></p><p name="c"><number copy="$im.aspectRatio"/></p>
expect: { shows: "[graph: image] [2] 2|2|2|3 2|2 2" }
steps:
    - { do: typeMath, name: mi, value: "", expect: { shows: "[graph: image] [2] 2|2|2|3 2|2 2" } }
    - { do: typeMath, name: mi, value: "3", expect: { shows: "[graph: image] [3] 3|3|3|4 3|3 2" } }
expectedFailures:
    js:
        ref: "#3202"
        reason: "a cleared input makes the aspectRatio blank"
        fails:
            - "after step 1 (typeMath): shows"
    cells:
        ref: "#3202"
        reason: "a cleared input makes the aspectRatio blank"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a list tag made from a blank entry holds that one blank, until the entry has a value
doenetML: |
    <mathInput name="mi"/><setup><list name="n" type="number">$mi 2</list><list name="l">$mi 2</list></setup><p name="p"><list name="a" extend="$n[1]"/>|<list name="b" extend="$l[1]"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "3|3" }] } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "the blank entry of a list of numbers is NaN"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a blank entry of a list in a repeat is a blank by its path from outside, in a number and on a tag, and equals nothing
principle: [LISTS-1.2, VALUES-1.3]
doenetML: |
    <mathInput name="mi"/><setup><repeat name="r" for="1"><list name="a" type="number">$mi 2</list><list name="t" type="text">$mi x</list></repeat></setup>
    <p name="p">$r[1].a[1]|$r[1].t[1]|$r[1].a</p><p name="q"><number>$r[1].a[1]</number>|<number extend="$r[1].a[1]"/></p><p name="s"><boolean>$r[1].a[1] = $r[1].a[1]</boolean></p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿, 2" }, { name: q, shows: "＿|＿" }, { name: s, shows: "false" }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "3|3|3, 2" }, { name: q, shows: "3|3" }, { name: s, shows: "true" }] } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a blank entry of a list of numbers is NaN, and equals itself"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: s shows"
```

```yaml case
name: in a repeat, a math computed from a blank outside holds it in every iteration
principle: REPEATS-1.1
doenetML: |
    <mathInput name="mi"/><p name="p"><repeatForSequence from="1" to="2" indexName="i"><math>$i + $mi</math></repeatForSequence></p>
expect: { showsOf: [{ name: p, shows: "1+＿, 2+＿" }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "1+5, 2+5" }] } }
```

```yaml case
name: a missing point, and a vector and shapes placed by one, aren't drawn, and no diagnostic says a shape's dimensions disagree, until the point is there
principle: VALUES-1.2
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><point name="P">(5,1)</point></case></conditionalContent></setup>
    <graph><point name="Q" extend="$cc.P"/><vector name="v" displacement="$cc.P"/><polygon name="pg" vertices="(1,0) (0,0) $cc.P"/><lineSegment name="s" endpoints="(0,0) $cc.P"/><line name="l" through="(0,0) $cc.P"/><ray name="E" endpoint="(0,0)" through="$cc.P"/><ray name="F" direction="$cc.P" through="(1,1)"/><circle name="c" center="$cc.P"/><circle name="d" center="$c.center"/><circle name="e" through="(1,0) $cc.P (0,1)"/><angle name="A" through="(1,0) (0,0) $cc.P"/></graph><p name="p">$A.degrees</p>
expect:
    showsOf: [{ name: p, shows: "＿" }]
    renders: { Q: { coords: [null, null] }, v: { head: [null, null] }, pg: { vertices: [[1, 0], [0, 0], [null, null]] }, s: { endpoints: [[0, 0], [null, null]] }, l: { points: [[0, 0], [null, null]] }, E: { through: [null, null] }, F: { endpoint: [null, null] }, c: { center: [null, null] }, d: { center: [null, null] }, e: { center: [null, null] } }
    diagnostics: [{ level: info, marks: '<point name="Q" extend="$cc.P"/>' }, { level: info, marks: '$cc.P' }, { level: info, marks: '$cc.P' }, { level: info, marks: '$cc.P' }, { level: info, marks: '$cc.P' }, { level: info, marks: '$cc.P' }, { level: info, marks: '$cc.P' }, { level: info, marks: '$cc.P' }, { level: info, marks: '$cc.P' }, { level: info, marks: '$cc.P' }]
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: "11.31" }]
          renders: { Q: { coords: [5, 1] }, v: { head: [5, 1] }, pg: { vertices: [[1, 0], [0, 0], [5, 1]] }, s: { endpoints: [[0, 0], [5, 1]] }, l: { points: [[0, 0], [5, 1]] }, E: { through: [5, 1] }, F: { endpoint: [-4, 0] }, c: { center: [5, 1] }, d: { center: [5, 1] }, e: { center: [2.5, 2.5] } }
expectedFailures:
    js:
        ref: "#3235, #3949"
        reason: "the flat document gives a missing point the coordinates (0, 0), and a missing vector or ray none, and a tag made from a name in a case not shown has no info; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - "after the load: renders Q: coords"
            - "after the load: renders v: head"
            - "after the load: renders pg: vertices"
            - "after the load: renders s: endpoints"
            - "after the load: renders l: points"
            - "after the load: renders E: through"
            - "after the load: renders F: endpoint"
            - "after the load: renders e: center"
            - 'no info at "<point name=\"Q\" extend=\"$cc.P\"/>"'
            - 'no info at "$cc.P"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.P"'
```

```yaml case
name: a curve of a function whose content is a blank isn't drawn, until it has a formula
doenetML: |
    <mathInput name="mi"/><graph><curve name="c"><function>$mi</function></curve></graph>
expect: { renders: { c: { passesThrough: [[0, null], [2, null]] } } }
steps:
    - { do: typeMath, name: mi, value: "x", expect: { renders: { c: { passesThrough: [[0, 0], [2, 2]] } } } }
```

```yaml case
principle: [DIAGNOSTICS-2.7, DIAGNOSTICS-2.9]
name: a reference past a list's end among a list's items is a blank entry, counted, which becomes the entry as the list grows or the index changes
doenetML: |
    <list name="l" type="number" maxNumber="$max">1 2 3</list>
    <mathInput name="max" prefill="2"/><mathInput name="k" prefill="3"/>
    <list name="m" type="math"/>
    <list name="t" type="text">a b</list>
    <sequence name="s" length="2"/>
    <p name="p1"><list name="r" type="number">7 $l[$k] 9</list> $r.numItems</p>
    <p name="p2"><list name="r2" type="math">$m[1] x $m[2]</list> <list name="r2t" type="text">$t[3] c</list></p>
    <p name="p3"><list name="r3" type="number">$s[4] 5 $s[2]</list></p>
expect:
    showsOf: [ { name: p1, shows: "7, ＿, 9 3" } ]
    diagnostics:
        - { level: error, marks: "$m[1]" }
        - { level: error, marks: "$m[2]" }
        - { level: error, marks: "$t[3]" }
        - { level: error, marks: "$s[4]" }
        - { level: info, marks: "$l[$k]" }
        - { level: info, marks: 'maxNumber="$max"' }
    references:
        - { ref: $r.numItems, value: 3 }
        - { ref: $r2.numItems, value: 3 }
        - { ref: "$r2[2]", value: x }
        - { ref: $r2t.numItems, value: 2 }
        - { ref: "$r2t[2]", value: c }
        - { ref: $r3.numItems, value: 3 }
        - { ref: "$r3[2]", value: 5 }
        - { ref: "$r3[3]", value: 2 }
steps:
    - do: typeMath
      name: max
      value: "3"
      expect:
          showsOf: [ { name: p1, shows: "7, 3, 9 3" } ]
    - do: typeMath
      name: k
      value: "4"
      expect:
          showsOf: [ { name: p1, shows: "7, ＿, 9 3" } ]
    - do: typeMath
      name: k
      value: "1"
      expect:
          showsOf: [ { name: p1, shows: "7, 1, 9 3" } ]
expectedFailures:
    js:
        ref: "#2674, #4466, #4306"
        reason: "an index past an end the DoenetML fixes is a silent ＿, and an index from an input past the end a maxNumber leaves reports no info; no info at load where a reader could cause it"
        fails:
            - 'no error at "$m[1]"'
            - 'no error at "$m[2]"'
            - 'no error at "$t[3]"'
            - 'no error at "$s[4]"'
            - 'no info at "$l[$k]"'
            - 'no info at "maxNumber=\"$max\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "maxNumber=\"$max\""'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a reference past a repeat's end among a list's items is a blank entry, counted, which keeps no value typed into it
doenetML: |
    <repeatForSequence name="r" length="2" valueName="v"><number name="x">10$v</number></repeatForSequence>
    <p name="p1"><list name="a" type="number">0 $r[3].x 9</list> $a.numItems</p>
    <p name="p2"><list name="b" type="math">0 $r[3].x <math>y</math></list> <list name="c" type="text">a $r[3].x b</list></p>
    <p name="pi"><mathInput name="mi" bindValueTo="$a[2]"/><mathInput name="m1" bindValueTo="$a[1]"/></p>
    <p name="pe">$b[1] $b[3] $c[1] $c[3]</p>
expect:
    showsOf: [ { name: pi, shows: "[][0]" }, { name: pe, shows: "0 y a b" } ]
    diagnostics:
        - { level: error, marks: "$r[3].x" }
        - { level: error, marks: "$r[3].x" }
        - { level: error, marks: "$r[3].x" }
    references:
        - { ref: $a.numItems, value: 3 }
        - { ref: "$a[3]", value: 9 }
        - { ref: $b.numItems, value: 3 }
        - { ref: $c.numItems, value: 3 }
steps:
    - do: typeMath
      name: mi
      value: "8"
      expect:
          showsOf: [ { name: pi, shows: "[][0]" } ]
          diagnostics:
              - { level: error, marks: "$r[3].x" }
              - { level: error, marks: "$r[3].x" }
              - { level: error, marks: "$r[3].x" }
          references:
              - { ref: "$a[1]", value: 0 }
              - { ref: $a.numItems, value: 3 }
    - do: typeMath
      name: m1
      value: "4"
      expect:
          showsOf: [ { name: pi, shows: "[][4]" } ]
          diagnostics:
              - { level: error, marks: "$r[3].x" }
              - { level: error, marks: "$r[3].x" }
              - { level: error, marks: "$r[3].x" }
          references:
              - { ref: "$a[1]", value: 4 }
              - { ref: $a.numItems, value: 3 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a reference past a repeat's fixed end is a silent ＿"
        fails:
            - 'after the load: no error at "$r[3].x"'
            - 'after step 1 (typeMath): no error at "$r[3].x"'
            - 'after step 2 (typeMath): no error at "$r[3].x"'
```
```yaml case
name: in a repeat, an operator over numbers one of which a list doesn't have is a blank, one over maths holds the blank, and a count counts it
principle: VALUES-1.2
doenetML: |
    <setup><list name="l" type="number">1 2 3</list><list name="m">x y z</list><list name="t" type="text">a b c</list></setup>
    <p name="p"><repeatForSequence from="2" to="4" step="2" valueName="v"><text><sum>$l[$v] 5</sum>|<product>$l[$v] 5</product>|<min>$l[$v] 5</min>|<max>$l[$v] 5</max>|<mean>$l[$v] 5</mean>|<median>$l[$v] 5 7</median>|<variance>$l[$v] 4 6</variance>|<gcd>$l[$v] 6 4</gcd>|<mod>$l[$v] 3</mod>|<mean>$l[$v] $l[$v]</mean></text></repeatForSequence></p>
    <p name="q"><repeatForSequence from="2" to="4" step="2" valueName="v"><math><sum>$m[$v] 5</sum></math></repeatForSequence>|<repeatForSequence from="2" to="4" step="2" valueName="v"><math><mean>$m[$v] 1 2</mean></math></repeatForSequence>|<repeatForSequence from="2" to="4" step="2" valueName="v"><count>$l[$v] 5</count></repeatForSequence></p>
    <p name="x"><repeatForSequence from="2" to="4" step="2" valueName="v"><math><sum>$t[$v] 5</sum></math></repeatForSequence></p>
    <p name="u"><repeatForSequence from="2" to="4" step="2" valueName="v"><boolean><sum><math unordered>(1,2)</math> $m[$v]</sum> = (2,1)</boolean></repeatForSequence></p>
expect:
    showsOf:
        - { name: p, shows: "7|10|2|5|3.5|5|4|2|2|2, ＿|＿|＿|＿|＿|＿|＿|＿|＿|＿" }
        - { name: q, shows: "y+5, ＿+5|\\frac{y+1+2}{3}, \\frac{＿+1+2}{3}|2, 2" }
        - { name: x, shows: "b+5, ＿+5" }
        - { name: u, shows: "false, false" }
```

```yaml case
name: an award's feedbackText and an image's aspectRatio not written are blanks, which equal nothing and make a sum of numbers a blank
principle: [VALUES-1.3, VALUES-1.2]
doenetML: |
    <setup><answer><mathInput/><award name="w1">1</award><award name="w2" feedbackText="hello">2</award></answer></setup><textInput name="ti"/>
    <graph><image name="im" source="a.png" decorative/><image name="im2" source="a.png" decorative aspectRatio="2"/></graph>
    <p name="p">$w1.feedbackText|<boolean>$w1.feedbackText = $w1.feedbackText</boolean>|<boolean>$w1.feedbackText = $ti</boolean>|<boolean>$w2.feedbackText = $w2.feedbackText</boolean></p>
    <p name="q"><sum>$im.aspectRatio 5</sum>|<sum>$im2.aspectRatio 5</sum></p>
expect: { showsOf: [{ name: p, shows: "＿|false|false|true" }, { name: q, shows: "＿|7" }] }
```

```yaml case
name: a coordinate a point in the plane doesn't have is an error at the reference, by name or by index
principle: DIAGNOSTICS-2.7
doenetML: |
    <point name="P">(1,2)</point><p name="p">[$P.z] [$P[3]] [$P.xs[3]] [<number extend="$P.z"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }]
    diagnostics:
        - { level: error, marks: $P.z }
        - { level: error, marks: "$P[3]" }
        - { level: error, marks: "$P.xs[3]" }
        - { level: error, marks: $P.z }
expectedFailures:
    js:
        ref: "#2674, #3210"
        reason: "a blank with no error, and the number made from $P.z is NaN"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$P.z"'
            - 'after the load: no error at "$P[3]"'
            - 'after the load: no error at "$P.xs[3]"'
    cells:
        ref: "#2674"
        reason: "a blank with no error for $P.z"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$P.z"'
```

```yaml case
name: a property with no value now is a blank, with an info at load, which stays once it has one
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="mi" prefill="(1,2)"/><point name="P" coords="$mi"/><p name="p">[$P.z] [$P[3]] [$P.xs[3]] [<number extend="$P.z"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[＿] [＿] [＿] [＿]" }]
    diagnostics:
        - { level: info, marks: $P.z }
        - { level: info, marks: "$P[3]" }
        - { level: info, marks: "$P.xs[3]" }
        - { level: info, marks: '<number extend="$P.z"/>' }
        - { level: info, marks: 'coords="$mi"' }
steps:
    - { do: typeMath, name: mi, value: "(3,4,5)", expect: { showsOf: [{ name: p, shows: "[5] [5] [5] [5]" }] } }
expectedFailures:
    js:
        ref: "#3210, #3949"
        reason: "no info at load, and the number made from $P.z is NaN"
        fails:
            - "after the load: p shows"
            - 'no info at "$P.z"'
            - 'no info at "$P[3]"'
            - 'no info at "$P.xs[3]"'
            - 'no info at "<number extend=\"$P.z\"/>"'
            - 'no info at "coords=\"$mi\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$P.z"'
            - 'no info at "$P[3]"'
            - 'no info at "$P.xs[3]"'
            - 'no info at "<number extend=\"$P.z\"/>"'
            - 'no info at "coords=\"$mi\""'
```

```yaml case
name: an entry of a function's minima is a blank while there is none, alone, in a text, a math and a boolean, and on a tag, and the value once there is one
principle: [VALUES-2.3, VALUES-1.2, VALUES-1.3]
doenetML: |
    <mathInput name="a" prefill="-1"/><setup><function name="f">$a x^2+1</function></setup>
    <p name="p">[$f.minima]|$f.minima[1]|$f.minimumValues[1]|<text>x $f.minimumValues[1] y</text>|<math>$f.minimumValues[1]+1</math>|<boolean>$f.minimumValues[1]=$f.minimumValues[1]</boolean></p>
    <p name="q"><number extend="$f.minimumValues[1]"/>|<point extend="$f.minima[1]"/></p>
expect:
    showsOf: [{ name: p, shows: "[]|＿|＿|x ＿ y|＿ + 1|false" }, { name: q, shows: "＿|＿" }]
    diagnostics: &d
        - { level: info, marks: "$f.minima[1]" }
        - { level: info, marks: "$f.minimumValues[1]" }
        - { level: info, marks: "$f.minimumValues[1]" }
        - { level: info, marks: "$f.minimumValues[1]" }
        - { level: info, marks: "$f.minimumValues[1]" }
        - { level: info, marks: "$f.minimumValues[1]" }
        - { level: info, marks: '<number extend="$f.minimumValues[1]"/>' }
        - { level: info, marks: '<point extend="$f.minima[1]"/>' }
steps:
    - { do: typeMath, name: a, value: "2", expect: { showsOf: [{ name: p, shows: "[(0, 1)]|(0, 1)|1|x 1 y|1 + 1|true" }, { name: q, shows: "1|(0, 1)" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3949, #3235"
        reason: "no info: a reader could leave something missing, and nothing says so at load; the flat document gives a missing point the coordinates (0, 0)"
        fails:
            - "after the load: q shows"
            - 'no info at "$f.minima[1]"'
            - 'no info at "$f.minimumValues[1]"'
            - 'no info at "<number extend=\"$f.minimumValues[1]\"/>"'
            - 'after step 1 (typeMath): no info at "<point extend=\"$f.minima[1]\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$f.minima[1]"'
            - 'no info at "$f.minimumValues[1]"'
            - 'no info at "<number extend=\"$f.minimumValues[1]\"/>"'
            - 'no info at "<point extend=\"$f.minima[1]\"/>"'
```

```yaml case
name: the matrix size of an entry that isn't there is a blank, with an info at load, and of one that is, its size
doenetML: |
    <setup><list name="l" type="math">1 (2,3)</list></setup><mathInput name="i" prefill="5"/><p name="p">$l[$i].matrixSize</p>
expect: { showsOf: [{ name: p, shows: "＿" }], diagnostics: &d [{ level: info, marks: "$l[$i].matrixSize" }] }
steps:
    - { do: typeMath, name: i, value: "2", expect: { showsOf: [{ name: p, shows: "2, 1" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[$i].matrixSize"'
    cells:
        ref: "#4378, #5180"
        reason: "a property after an index is refused"
        fails:
            - "after the load: p shows"
            - 'no info at "$l[$i].matrixSize"'
            - 'unexpected error cells-path-too-deep at "$l[$i].matrixSize"'
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: a point whose content is a tuple plus a blank is a blank, and the sum once there is a tuple there
doenetML: |
    <mathInput name="i"/><p name="p">[<point name="P">(1,2)+$i</point>]</p>
expect: { showsOf: [{ name: p, shows: "[＿]" }], diagnostics: &d [{ level: info, marks: '<point name="P">(1,2)+$i</point>' }] }
steps:
    - { do: typeMath, name: i, value: "(3,4)", expect: { showsOf: [{ name: p, shows: "[(4, 6)]" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#5868, #3949"
        reason: "the sum with a blank in it, and no info"
        fails:
            - "after the load: p shows"
            - 'no info at "<point name=\"P\">(1,2)+$i</point>"'
    cells:
        ref: "#5868"
        reason: "an error"
        fails:
            - "after the load: p shows"
            - 'no info at "<point name=\"P\">(1,2)+$i</point>"'
            - 'unexpected error cells-bad-math at "<point name=\"P\">(1,2)+$i</point>"'
            - "after step 1 (typeMath): p shows"
```

### VALUES-2.4: an empty text is the empty string, not a blank

**Rule.** A math has no empty value: nothing written is no expression, so it is `＿`. A text has
one. An empty `<textInput>`, `<text/>` and `""` are the empty string: shown as nothing, equal to
themselves, and joining others as nothing. A text is `＿` only when it has no usable value: a
reference that names nothing now, a type mix, a text made from a blank math. What shows as nothing
equals itself; what shows as `＿` equals nothing.

**Examples.**
| Written | Result |
|---|---|
| `<text name="e"/><textInput name="ti"/><boolean>$e = $e</boolean><boolean>$ti = $e</boolean><boolean>$ti != hello</boolean>` | shows `[] true true true` |

**Exceptions.** `<isBlank>` and `valueOnBlank` count an empty text as blank: VALUES-2.5.

**Related.** VALUES-1.3, VALUES-2.5.

**Status.** Holds.

**Cases.**

```yaml case
name: an empty text equals itself and an empty text input
doenetML: <text name="e"/><textInput name="ti"/><boolean>$e = $e</boolean><boolean>$ti = $e</boolean><boolean>$ti != hello</boolean>
expect: { shows: "[] true true true" }
```

```yaml case
name: a text of a reference that names nothing now is a blank, which doesn't equal the empty text
doenetML: |
    <list type="text" name="l">dog</list><mathInput name="i" prefill="5"/>
    <p><text name="x">$l[$i]</text>|<boolean>$x = <text></text></boolean>|<boolean>$x != <text></text></boolean>|<boolean><text></text> = <text/></boolean></p>
expect:
    shows: "dog [5] ＿|false|true|true"
    diagnostics:
        - { level: info, marks: "$l[$i]" }
steps:
    - do: typeMath
      name: i
      value: "1"
      expect: { shows: "dog [1] dog|false|true|true" }
expectedFailures:
    js:
        ref: "#1499"
        reason: "an index past an end that can change has no info"
        fails:
            - 'no info at "$l[$i]"'
```

```yaml case
name: an empty text shows as nothing and joins others as nothing, and a text that shows a blank equals nothing, itself included
principle: boolean.match-blanks
doenetML: |
    <textInput name="ti"/><mathInput name="mi"/>
    <setup><text name="e"/><text name="k">$mi</text><text name="h">x $mi y</text></setup>
    <p name="s">[$ti] [$e] [$mi] [<text>a$ti b</text>] [$k] [$h]</p>
    <p name="eq"><boolean>$ti = <text></text></boolean>|<boolean>$ti = <text/></boolean>|<boolean><text></text> = <text></text></boolean>|<boolean>$ti != hello</boolean></p>
    <p name="bk"><boolean>$k = $k</boolean>|<boolean>$k != $k</boolean>|<boolean>$k = $e</boolean></p>
    <p name="bh"><boolean>$h = $h</boolean>|<boolean>$h != $h</boolean>|<boolean>$h = hello</boolean>|<boolean>$h != hello</boolean>|<boolean matchBlanks>$h = $h</boolean></p>
expect:
    showsOf:
        - { name: s, shows: "[] [] [＿] [a b] [＿] [x ＿ y]" }
        - { name: eq, shows: "true|true|true|true" }
        - { name: bk, shows: "false|true|false" }
        - { name: bh, shows: "false|true|false|true|true" }
steps:
    - { do: typeText, name: ti, value: hello, expect: { showsOf: [{ name: s, shows: "[hello] [] [＿] [ahello b] [＿] [x ＿ y]" }, { name: eq, shows: "false|false|true|false" }] } }
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: s, shows: "[hello] [] [2] [ahello b] [2] [x 2 y]" }, { name: bk, shows: "true|false|false" }, { name: bh, shows: "true|false|false|true|true" }] } }
```

```yaml case
name: a text response is a blank before the first submission, and the empty text once submitted empty
principle: [ANSWERS-1.2, VALUES-2.5]
doenetML: |
    <answer name="a"><textInput name="ti"/><award>hello</award></answer>
    <p name="p">[$a.submittedResponse]|<boolean>isblank($a.submittedResponse)</boolean></p>
    <p name="q"><boolean>$a.submittedResponse = <text/></boolean></p>
expect: { showsOf: [{ name: p, shows: "[＿]|true" }, { name: q, shows: "false" }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "[]|true" }, { name: q, shows: "true" }] } }
    - { do: typeText, name: ti, value: hi, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "[hi]|false" }, { name: q, shows: "false" }] } }
```

### VALUES-2.5: `<isBlank>` and `valueOnBlank` act on a value that is wholly blank

**Rule.** `<isBlank>` and `isblank()` are `true` for a value that is `＿`, or an empty text, and
`false` otherwise; they are never blank. `valueOnBlank` on a `<math>`, `<number>`, `<integer>` or
`<text>` is the value the tag takes, read as its type, when its value would be `＿` or an empty
text; from then on it is an ordinary value. Both act on the whole value: a math or a text holding a
blank part (`x + ＿`) is not blank, since the reader gave something.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi"/><boolean>isblank($mi)</boolean><number valueOnBlank="0">$mi</number>` | shows `[] true 0`. Type `3` in `mi`: `[3] false 3` |
| `<textInput name="ti"/><text valueOnBlank="(no answer)">$ti</text>` | shows `[] (no answer)`. Type `hi` in `ti`: `[hi] hi` |
| `<mathInput name="mi"/><math valueOnBlank="0">$mi + x</math><boolean>isblank($mi + x)</boolean>` | shows `[] ＿ + x false` |

**Exceptions.** On a `<number>`, `valueOnNaN` covers any `NaN`; with both written, a blank takes
`valueOnBlank`.

**Related.** VALUES-1.3, VALUES-2.3, VALUES-2.4.

**Status.** Known violations: #4493 (the JavaScript core uses `valueOnBlank` for a `NaN`),
#3210 (it shows `NaN` for a number computed from a blank), #3509 (it gives no warning at a math that
doesn't parse).

**Cases.**

```yaml case
name: isblank and valueOnBlank of an empty math input
doenetML: <mathInput name="mi"/><boolean>isblank($mi)</boolean><number valueOnBlank="0">$mi</number>
expect: { shows: "[] true 0" }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "[3] false 3" }
```

```yaml case
name: a number showing its valueOnBlank is an ordinary number, and an input bound to it changes what it reads
doenetML: <mathInput name="mi"/><number name="n" valueOnBlank="0">$mi</number><boolean>isblank($n)</boolean><mathInput name="b">$n</mathInput>
expect: { shows: "[] 0 false [0]" }
steps:
    - do: typeMath
      name: b
      value: "3"
      expect: { shows: "[3] 3 false [3]" }
    - do: typeMath
      name: mi
      value: ""
      expect: { shows: "[] 0 false [0]" }
```

```yaml case
name: valueOnBlank of an empty text input
doenetML: <textInput name="ti"/><text valueOnBlank="(no answer)">$ti</text>
expect: { shows: "[] (no answer)" }
steps:
    - do: typeText
      name: ti
      value: hi
      expect: { shows: "[hi] hi" }
```

```yaml case
name: a math holding a blank part is not blank
doenetML: <mathInput name="mi"/><math valueOnBlank="0">$mi + x</math><boolean>isblank($mi + x)</boolean>
expect: { shows: "[] ＿ + x false" }
```

```yaml case
name: isBlank and isblank() are true for a value wholly blank or an empty text, whatever it comes from, and false for any other
principle: ANSWERS-1.2
doenetML: |
    <mathInput name="mi"/><textInput name="ti"/><answer name="a"><mathInput name="ai"/>1</answer>
    <setup><math name="bad">@</math><math name="m">$mi</math><number name="n">$mi + 1</number><number name="nan">0/0</number><boolean name="b">$mi = 1</boolean><text name="e"/><text name="k">$mi</text><text name="h">x $mi y</text><isBlank name="ib">$mi</isBlank></setup>
    <p name="t"><isBlank>$mi</isBlank>|<isBlank>$ti</isBlank>|<isBlank>$e</isBlank>|<isBlank>$bad</isBlank>|<isBlank>$m</isBlank>|<isBlank>$n</isBlank>|<isBlank>$k</isBlank>|<isBlank>$a.submittedResponse</isBlank></p>
    <p name="w"><isBlank>＿</isBlank>|<isBlank>()</isBlank></p>
    <p name="f"><isBlank>$nan</isBlank>|<isBlank>$b</isBlank>|<isBlank>$mi + 1</isBlank>|<isBlank>$ib</isBlank>|<isBlank>$h</isBlank></p>
    <p name="g"><boolean>isblank($mi)</boolean>|<boolean>isblank($ti) and isblank($a.submittedResponse)</boolean>|<boolean>not isblank($mi)</boolean>|<boolean>isblank($nan) or isblank($b)</boolean></p>
    <p name="hid">[<text hide="not isblank($mi)">Enter something</text>]</p>
expect:
    showsOf:
        - { name: t, shows: "true|true|true|true|true|true|true|true" }
        - { name: w, shows: "true|true" }
        - { name: f, shows: "false|false|false|false|false" }
        - { name: g, shows: "true|true|false|false" }
        - { name: hid, shows: "[Enter something]" }
    diagnostics: [{ level: warning, marks: <math name="bad">@</math> }]
steps:
    - { do: typeText, name: ti, value: hello, expect: { showsOf: [{ name: g, shows: "true|false|false|false" }], diagnostics: [{ level: warning, marks: <math name="bad">@</math> }] } }
    - do: typeMath
      name: mi
      value: x
      expect:
          showsOf:
              - { name: t, shows: "false|false|true|true|false|false|false|true" }
              - { name: f, shows: "false|false|false|false|false" }
              - { name: g, shows: "false|false|true|false" }
              - { name: hid, shows: "[]" }
          diagnostics: [{ level: warning, marks: <math name="bad">@</math> }]
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning at a math written that doesn't parse"
        fails:
            - 'after the load: no warning at "<math name=\"bad\">@</math>"'
            - 'after step 1 (typeText): no warning at "<math name=\"bad\">@</math>"'
            - 'after step 2 (typeMath): no warning at "<math name=\"bad\">@</math>"'
```

```yaml case
name: a math, number, integer or text takes its valueOnBlank for each kind of blank, and its value once there is one
doenetML: |
    <mathInput name="mi"/><textInput name="ti"/>
    <answer name="a"><mathInput name="ai"/>1</answer><answer name="at"><textInput name="ati"/>hello</answer>
    <p name="m"><math valueOnBlank="z">$mi</math>|<math valueOnBlank="z">$a.submittedResponse</math>|<math valueOnBlank="z"><math>$mi</math></math></p>
    <p name="n"><number valueOnBlank="7">$mi</number>|<number valueOnBlank="7">$a.submittedResponse</number>|<number valueOnBlank="7">$mi + 1</number>|<number valueOnBlank="7">0/0</number></p>
    <p name="g"><integer valueOnBlank="2.4">$mi</integer>|<integer valueOnBlank="2.4">$a.submittedResponse</integer>|<integer valueOnBlank="2.4">$mi + 1</integer></p>
    <p name="t"><text valueOnBlank="none">$ti</text>|<text valueOnBlank="none">$mi</text>|<text valueOnBlank="none">$at.submittedResponse</text>|<text valueOnBlank="none"><text>$mi</text></text>|<text valueOnBlank="none">x $mi y</text></p>
expect:
    showsOf:
        - { name: m, shows: "z|z|z" }
        - { name: n, shows: "7|7|7|NaN" }
        - { name: g, shows: "2|2|2" }
        - { name: t, shows: "none|none|none|none|x ＿ y" }
steps:
    - { do: typeText, name: ti, value: hi, expect: {} }
    - do: typeMath
      name: mi
      value: "3"
      expect:
          showsOf:
              - { name: m, shows: "3|z|3" }
              - { name: n, shows: "3|7|4|NaN" }
              - { name: g, shows: "3|2|4" }
              - { name: t, shows: "hi|3|none|3|x 3 y" }
```

```yaml case
name: valueOnBlank replaces a blank an author wrote, and not a text that isn't a number, which is NaN
principle: VALUES-2.8
doenetML: |
    <setup><text name="word">hello</text></setup>
    <p name="p"><math valueOnBlank="z">@</math>|<text valueOnBlank="none"><math>@</math></text></p>
    <p name="q"><number name="n">x + ＿</number>|<number name="v" valueOnBlank="0">x + ＿</number>|<isBlank>$n</isBlank>|<isBlank>$v</isBlank></p>
    <p name="r"><number valueOnBlank="7">$word</number>|<integer valueOnBlank="2.4">$word</integer></p>
expect:
    showsOf: [{ name: p, shows: "z|none" }, { name: q, shows: "＿|0|true|false" }, { name: r, shows: "NaN|NaN" }]
    diagnostics:
        - { level: warning, marks: <math valueOnBlank="z">@</math> }
        - { level: warning, marks: <math>@</math> }
        - { level: warning, marks: <number name="n">x + ＿</number> }
        - { level: warning, marks: <number name="v" valueOnBlank="0">x + ＿</number> }
expectedFailures:
    js:
        ref: "#3509, #3210, #4493"
        reason: "no warnings, a number computed from a blank is NaN, and a text that isn't a number takes the valueOnBlank"
        fails:
            - "after the load: q shows"
            - "after the load: r shows"
            - 'after the load: no warning at "<math valueOnBlank=\"z\">@</math>"'
            - 'after the load: no warning at "<math>@</math>"'
            - 'after the load: no warning at "<number name=\"n\">x + ＿</number>"'
            - 'after the load: no warning at "<number name=\"v\" valueOnBlank=\"0\">x + ＿</number>"'
```

```yaml case
name: a tag showing its valueOnBlank isn't blank, compares as that value, and an input bound to it changes what it reads
principle: INTERACTION-1.1
doenetML: |
    <mathInput name="mi"/>
    <math name="m" valueOnBlank="0">$mi</math> <integer name="g" valueOnBlank="0">$mi</integer> <text name="t" valueOnBlank="none">$mi</text>
    <mathInput name="bm" bindValueTo="$m"/>
    <p name="p"><isBlank>$m</isBlank>|<isBlank>$g</isBlank>|<isBlank>$t</isBlank>|<boolean>$m = 0</boolean>|<boolean>$g = 0</boolean>|<boolean>$t = none</boolean></p>
expect: { shows: "[] 0 0 none [0] false|false|false|true|true|true" }
steps:
    - { do: typeMath, name: bm, value: "5", expect: { shows: "[5] 5 5 5 [5] false|false|false|false|false|false" } }
    - { do: typeMath, name: mi, value: "", expect: { shows: "[] 0 0 none [0] false|false|false|true|true|true" } }
```

```yaml case
name: a text with no content shows its valueOnBlank, takes what is typed into an input bound to it, and shows it again once cleared, through reloads
principle: [INTERACTION-1.1, SAVING-2.1]
doenetML: |
    <p name="p"><text name="t" valueOnBlank="none"/>|<text valueOnBlank="none"></text>|<text extend="$t"/>|<isBlank>$t</isBlank>|<boolean>$t = none</boolean></p>
    <textInput name="ti" bindValueTo="$t"/>
expect: { shows: "none|none|none|false|true [none]" }
steps:
    - { do: typeText, name: ti, value: hi, expect: { shows: "hi|none|hi|false|false [hi]" } }
    - { do: reload, expect: { shows: "hi|none|hi|false|false [hi]" } }
    - { do: typeText, name: ti, value: "", expect: { shows: "none|none|none|false|true [none]" } }
    - { do: reload, expect: { shows: "none|none|none|false|true [none]" } }
```

```yaml case
name: valueOnBlank on a tag made from an input, its value or a response applies while it is blank, through reloads
principle: [SAVING-2.1, REFERENCES-2.2]
doenetML: |
    <textInput name="ti"/><mathInput name="mi"/><answer name="a"><mathInput name="ai"/>1</answer>
    <p name="t"><text name="et" extend="$ti" valueOnBlank="none"/>|<text extend="$ti.value" valueOnBlank="none"/>|<text extend="$ti"/></p>
    <p name="m"><math name="em" extend="$mi" valueOnBlank="0"/>|<math extend="$mi.value" valueOnBlank="0"/></p>
    <p name="n"><number extend="$mi" valueOnBlank="3"/>|<number extend="$mi.value" valueOnBlank="3"/>|<integer extend="$mi" valueOnBlank="4"/>|<integer extend="$mi.value" valueOnBlank="4"/></p>
    <p name="r"><math valueOnBlank="0">$a.submittedResponse</math>|<number valueOnBlank="0">$a.submittedResponse</number></p>
    <p name="b"><math valueOnBlank="0">$a</math>|<number valueOnBlank="0">$a</number></p>
    <p name="k"><isBlank>$et</isBlank>|<isBlank>$em</isBlank></p>
expect: { showsOf: [{ name: t, shows: "none|none|" }, { name: m, shows: "0|0" }, { name: n, shows: "3|3|4|4" }, { name: r, shows: "0|0" }, { name: b, shows: "0|0" }, { name: k, shows: "false|false" }] }
steps:
    - { do: reload, expect: { showsOf: [{ name: t, shows: "none|none|" }, { name: m, shows: "0|0" }, { name: n, shows: "3|3|4|4" }, { name: r, shows: "0|0" }, { name: b, shows: "0|0" }, { name: k, shows: "false|false" }] } }
    - { do: typeText, name: ti, value: hi, expect: {} }
    - { do: typeMath, name: mi, value: "7", expect: {} }
    - { do: typeMath, name: ai, value: "2", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: t, shows: "hi|hi|hi" }, { name: m, shows: "7|7" }, { name: n, shows: "7|7|7|7" }, { name: r, shows: "2|2" }, { name: b, shows: "2|2" }] } }
    - { do: reload, expect: { showsOf: [{ name: t, shows: "hi|hi|hi" }, { name: m, shows: "7|7" }, { name: n, shows: "7|7|7|7" }, { name: r, shows: "2|2" }, { name: b, shows: "2|2" }] } }
    - { do: typeText, name: ti, value: "", expect: {} }
    - { do: typeMath, name: mi, value: "", expect: { showsOf: [{ name: t, shows: "none|none|" }, { name: m, shows: "0|0" }, { name: n, shows: "3|3|4|4" }] } }
    - { do: reload, expect: { showsOf: [{ name: t, shows: "none|none|" }, { name: m, shows: "0|0" }, { name: n, shows: "3|3|4|4" }] } }
```

### VALUES-2.6: a point takes each coordinate from its attributes first, and is blank only when a coordinate it uses is

**Rule.** A point takes each coordinate from `x`, `y` and `z` first, then from `coords` (or `xs`),
then from its content, coordinate by coordinate. Content those override entirely isn't used, with a
warning, or an info when a value decides it; nor is a `coords` or an `xs` that `x`, `y` and `z`
override entirely, with the warning at it (point.attribute-order), nor an `xs` beside `coords`, with a
warning at `xs`. Content whose size a value
decides gives as many coordinates as its value has; a number never fills `y`. The point is a blank
only when a coordinate it uses is one. A vector takes the same order, with `displacement` in place
of `coords`; `x`, `y` or `z` written alone give it at least two coordinates, the rest `0`.

**Examples.**
| Written | Result |
|---|---|
| `<point x="3">(5,6)</point>` | shows `(3, 6)` |
| `<point x="3" y="4">(5,6)</point>` | shows `(3, 4)`, a warning at the `<point>` |
| `<point coords="(3,4)">(5,6)</point>` | shows `(3, 4)`, a warning at the `<point>` |
| `<list name="l" type="math">(1,2) (5,6)</list><mathInput name="i" prefill="2"/><point x="3">$l[$i]</point>` | shows `(1, 2), (5, 6) [2] (3, 6)`, with an info at `$l[$i]`. Type `0` in `i`: `(1, 2), (5, 6) [0] ＿` |
| `<vector x="3">(5,6)</vector><vector x="3"/>` | shows `(3, 6) (3, 0)` |

**Exceptions.** An array given as coordinates (`<point>[5,6]</point>`) is a blank coordinate with a
warning, suggesting a tuple, or an error where an attribute is written so (DIAGNOSTICS-2.8):
DIAGNOSTICS-2.2 says when it is an info.

**Related.** VALUES-2.3, INTERACTION-1.4.

**Status.** Known violations: #3210 (a point whose content is a blank list entry, beside `x`, is
one-dimensional in the JavaScript core), #4569 (the JavaScript core: a vector's attributes are lost
beside an invalid tag in its content), #4071 (both cores: no warning at a point's `xs` that `coords`
overrides, or at a vector's that `displacement` does), #5234 (both cores: a warning, or nothing, where the
diagnostic is an error at the attribute),
#5844 (both cores: no diagnostic at a shape's attribute that a fixed math gives an array).

**Cases.**

```yaml case
name: x comes before the content, coordinate by coordinate
doenetML: <point x="3">(5,6)</point>
expect: { shows: "(3, 6)" }
```

```yaml case
name: content x and y override entirely is unused, with a warning
doenetML: <point x="3" y="4">(5,6)</point>
expect:
    shows: (3, 4)
    diagnostics:
        - { level: warning, marks: '<point x="3" y="4">(5,6)</point>', code: doenet-w0202 }
```

```yaml case
name: content coords overrides entirely is unused, with a warning
doenetML: <point coords="(3,4)">(5,6)</point>
expect:
    shows: (3, 4)
    diagnostics:
        - { level: warning, marks: '<point coords="(3,4)">(5,6)</point>', code: doenet-w0202 }
```

```yaml case
name: a point whose content is a blank entry it uses is a blank
doenetML: <list name="l" type="math">(1,2) (5,6)</list><mathInput name="i" prefill="2"/><point x="3">$l[$i]</point>
expect: { shows: "(1, 2), (5, 6) [2] (3, 6)", diagnostics: [{ level: info, marks: "$l[$i]", code: doenet-w0104 }] }
steps:
    - do: typeMath
      name: i
      value: "0"
      expect:
          shows: (1, 2), (5, 6) [0] ＿
expectedFailures:
    js:
        ref: "#3210, #3949"
        reason: "with the entry blank the point is 3, one-dimensional; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): shows'
            - 'after the load: no info at "$l[$i]"'
```

```yaml case
name: a vector takes the point's order, and x alone gives two coordinates
doenetML: <vector x="3">(5,6)</vector><vector x="3"/>
expect: { shows: "(3, 6) (3, 0)" }
```

```yaml case
name: y or z alone gives at least two coordinates, content and a displacement of one value give one, and x alone drags in the plane
doenetML: |
    <graph>
      <vector name="vx" x="3"/>
      <vector name="vy" y="3"/>
      <vector name="vz" z="3"/>
      <vector name="c1">(7)</vector>
      <vector name="d1" displacement="3"/>
    </graph>
    <p name="p">$vx $vy $vz $c1 $d1</p>
    <vector name="xt" x="3" tail="(1,2)"/>
    <vector name="xh" x="3" head="5"/>
    <p name="q">$xt; $xt.head</p>
expect:
    showsOf:
        - { name: p, shows: "(3,0) (0,3) (0,0,3) 7 3" }
        - { name: q, shows: "(3,0); (4,2)" }
    references:
        - { ref: $vx.numDimensions, value: 2 }
        - { ref: $c1.numDimensions, value: 1 }
        - { ref: $d1.numDimensions, value: 1 }
    diagnostics:
        - { level: error, marks: '<vector name="xh" x="3" head="5"/>' }
steps:
    - do: drag
      name: vx
      to: [4, 6]
      expect:
          showsOf:
              - { name: p, shows: "(4,6) (0,3) (0,0,3) 7 3" }
          diagnostics:
              - { level: error, marks: '<vector name="xh" x="3" head="5"/>' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the vector, with no error box"
        fails:
            - 'no error at "<vector name=\"xh\" x=\"3\" head=\"5\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector name=\"xh\" x=\"3\" head=\"5\"/>"'
    cells:
        ref: "#5234"
        reason: "a warning at the vector, with no error box"
        fails:
            - 'no error at "<vector name=\"xh\" x=\"3\" head=\"5\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector name=\"xh\" x=\"3\" head=\"5\"/>"'
```

```yaml case
name: a point whose attributes give every coordinate it has uses no blank content, and one short of a coordinate is a blank
doenetML: |
    <mathInput name="mi"/><setup><list name="l">$mi 2</list></setup><graph name="g"><point name="A" x="3" y="4">$l[1]</point><point name="B" x="3">$l[1]</point><point name="C" x="3" z="5">$l[1]</point><point name="D" x="3" y="4" z="5">$l[1]</point><point name="E" coords="$l[1]" x="3" y="4"/><point name="F" coords="(3,4)">$l[1]</point><point name="G" xs="3 4">$l[1]</point></graph>
    <p name="p">$A|$E|$F|$G</p><p name="q">$B</p><p name="r">$C|$D</p>
expect: { diagnostics: [{ level: warning, marks: '<point name="F" coords="(3,4)">$l[1]</point>' }, { level: warning, marks: '<point name="G" xs="3 4">$l[1]</point>' }, { level: info, marks: '<point name="A" x="3" y="4">$l[1]</point>' }, { level: info, marks: '<point name="D" x="3" y="4" z="5">$l[1]</point>' }, { level: info, marks: '<point name="B" x="3">$l[1]</point>' }, { level: info, marks: '<point name="C" x="3" z="5">$l[1]</point>' }], showsOf: [{ name: p, shows: "(3,4)|(3,4)|(3,4)|(3,4)" }, { name: q, shows: "＿" }, { name: r, shows: "＿|(3,4,5)" }] }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a point beside a blank it uses has only the coordinates written"
        fails:
            - "after the load: q shows"
            - "after the load: r shows"
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<point name=\"B\" x=\"3\">$l[1]</point>"'
            - 'no info at "<point name=\"C\" x=\"3\" z=\"5\">$l[1]</point>"'
```

```yaml case
name: a vector whose attributes give every component uses no blank content; its content is used beside a head and a tail
doenetML: |
    <mathInput name="mi"/><setup><list name="l">$mi 2</list></setup><graph name="g"><vector name="A" x="3" y="4">$l[1]</vector><vector name="B" x="3">$l[1]</vector><vector name="C" x="3" z="5">$l[1]</vector><vector name="D" x="3" y="4" z="5">$l[1]</vector><vector name="E" displacement="$l[1]" x="3" y="4"/><vector name="F" displacement="(3,4)">$l[1]</vector><vector name="G" xs="3 4">$l[1]</vector><vector name="H" head="(1,2)" tail="(3,4)">$l[1]</vector></graph>
    <p name="p">$A|$E|$F|$G</p><p name="q">$B|$H</p><p name="r">$C|$D</p>
expect: { diagnostics: [{ level: warning, marks: '<vector name="F" displacement="(3,4)">$l[1]</vector>' }, { level: warning, marks: '<vector name="G" xs="3 4">$l[1]</vector>' }, { level: info, marks: '<vector name="A" x="3" y="4">$l[1]</vector>' }, { level: info, marks: '<vector name="D" x="3" y="4" z="5">$l[1]</vector>' }, { level: info, marks: 'displacement="$l[1]"' }, { level: warning, marks: 'head="(1,2)"' }, { level: info, marks: '<vector name="B" x="3">$l[1]</vector>' }, { level: info, marks: '<vector name="C" x="3" z="5">$l[1]</vector>' }, { level: info, marks: '<vector name="H" head="(1,2)" tail="(3,4)">$l[1]</vector>' }], showsOf: [{ name: p, shows: "(3,4)|(3,4)|(3,4)|(3,4)" }, { name: q, shows: "＿|＿" }, { name: r, shows: "＿|(3,4,5)" }] }
expectedFailures:
    js:
        ref: "#3210, #4071"
        reason: "a vector beside a blank it uses has only the components written, and no info at a displacement that x and y override"
        fails:
            - 'no info at "displacement=\"$l[1]\""'
            - "after the load: q shows"
            - "after the load: r shows"
    cells:
        ref: "#5180, #4071"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<vector name=\"B\" x=\"3\">$l[1]</vector>"'
            - 'no info at "<vector name=\"C\" x=\"3\" z=\"5\">$l[1]</vector>"'
            - 'no info at "<vector name=\"H\" head=\"(1,2)\" tail=\"(3,4)\">$l[1]</vector>"'
            - 'no info at "displacement=\"$l[1]\""'
```

```yaml case
name: a blank in one coordinate stays in it, written as content, coords or displacement, and the point is not a blank
principle: VALUES-2.3
doenetML: |
    <mathInput name="mi"/><graph><point name="C">($mi, 2)</point><point name="D">(1, $mi + 2)</point><point name="E" coords="($mi, 2)"/><vector name="F" displacement="(1, $mi)"/></graph><p name="p">$C|$D|$E|$F</p>
expect: { showsOf: [{ name: p, shows: "(＿,2)|(1,＿+2)|(＿,2)|(1,＿)" }], diagnostics: [{ level: info, marks: 'coords="($mi, 2)"' }, { level: info, marks: 'displacement="(1, $mi)"' }, { level: info, marks: '<point name="C">($mi, 2)</point>' }, { level: info, marks: '<point name="D">(1, $mi + 2)</point>' }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'after the load: no info at "coords=\"($mi, 2)\""'
            - 'after the load: no info at "displacement=\"(1, $mi)\""'
            - 'after the load: no info at "<point name=\"C\">($mi, 2)</point>"'
            - 'after the load: no info at "<point name=\"D\">(1, $mi + 2)</point>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "coords=\"($mi, 2)\""'
            - 'after the load: no info at "displacement=\"(1, $mi)\""'
            - 'after the load: no info at "<point name=\"C\">($mi, 2)</point>"'
            - 'after the load: no info at "<point name=\"D\">(1, $mi + 2)</point>"'
```

```yaml case
name: content the attributes override entirely is a warning, whatever its form or its number of coordinates
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph><point name="a" x="3" y="4" z="5">(5,6)</point><point name="b" x="3">(5)</point><point name="c" coords="(3,4)"><point>(5,6)</point></point><point name="d" xs="3 4">(5,6)</point><point name="e" x="1">5</point><point name="f" x="1" y="2">2x</point><point name="g" x="1"><math>5</math></point><point name="h" x="1" y="2">⟨5,6⟩</point><point name="i" coords="(1,2)" xs="3 4">(5,6)</point><vector name="k" xs="3 4">(5,6)</vector><vector name="l" x="3" y="4">(5,6)</vector><vector name="n" x="1" y="2">⟨5,6⟩</vector><vector name="o" displacement="(1,2)" xs="3 4">(5,6)</vector></graph>
    <p name="p">$a|$b|$c|$d|$e|$f|$g|$h|$i</p><p name="q">$k|$l|$n|$o</p>
expect:
    showsOf: [{ name: p, shows: "(3,4,5)|3|(3,4)|(3,4)|1|(1,2)|1|(1,2)|(1,2)" }, { name: q, shows: "(3,4)|(3,4)|(1,2)|(1,2)" }]
    diagnostics:
        - { level: warning, marks: '<point name="a" x="3" y="4" z="5">(5,6)</point>' }
        - { level: warning, marks: '<point name="b" x="3">(5)</point>' }
        - { level: warning, marks: '<point name="c" coords="(3,4)"><point>(5,6)</point></point>' }
        - { level: warning, marks: '<point name="d" xs="3 4">(5,6)</point>' }
        - { level: warning, marks: '<point name="e" x="1">5</point>' }
        - { level: warning, marks: '<point name="f" x="1" y="2">2x</point>' }
        - { level: warning, marks: '<point name="g" x="1"><math>5</math></point>' }
        - { level: warning, marks: '<point name="h" x="1" y="2">⟨5,6⟩</point>' }
        - { level: warning, marks: '<point name="i" coords="(1,2)" xs="3 4">(5,6)</point>' }
        - { level: warning, marks: 'xs="3 4"' }
        - { level: warning, marks: '<vector name="k" xs="3 4">(5,6)</vector>' }
        - { level: warning, marks: '<vector name="l" x="3" y="4">(5,6)</vector>' }
        - { level: warning, marks: '<vector name="n" x="1" y="2">⟨5,6⟩</vector>' }
        - { level: warning, marks: '<vector name="o" displacement="(1,2)" xs="3 4">(5,6)</vector>' }
        - { level: warning, marks: 'xs="3 4"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "no warning at the xs that a point's coords or a vector's displacement overrides"
        fails:
            - 'after the load: no warning at "xs=\"3 4\""'
    cells:
        ref: "#4071"
        reason: "no warning at the xs that a point's coords or a vector's displacement overrides"
        fails:
            - 'after the load: no warning at "xs=\"3 4\""'
```

```yaml case
name: content that gives a coordinate the attributes don't is used, with no warning, whatever its form
doenetML: |
    <graph><point name="a" x="3" y="4">(5,6,7)</point><point name="b" x="3" z="5">(5,6,7)</point><point name="c" coords="(5,6)" x="3"/><point name="d" x="3" y="4"><point>(5,6,7)</point></point><point name="e" x="1">(1,2)+(3,4)</point><point name="f" x="1"><math>(5,6)</math></point><point name="g" x="1">⟨5,6⟩</point><point name="h" y="1">5</point><point name="i" xs="3 4" x="5"/><vector name="j" y="1">5</vector></graph>
    <p name="p">$a|$b|$c|$d|$e|$f|$g|$h|$i|$j</p>
expect: { showsOf: [{ name: p, shows: "(3,4,7)|(3,6,5)|(3,6)|(3,4,7)|(1,6)|(1,6)|(1,6)|(5,1)|(5,4)|(5,1)" }] }
```

```yaml case
name: a drag of a vector or a point changes the attribute that gives a coordinate, and the content or the vector inside for the rest
principle: INTERACTION-1.2
doenetML: |
    <graph><vector name="A" x="3" y="4">(5,6)</vector><vector name="B" x="3">(5,6)</vector><vector name="C" x="3" displacement="(5,6)"/><vector name="D" y="4" xs="5 6"/><vector name="U">(1,2)</vector><vector name="V">(1,2)</vector><vector name="E" x="3">$U</vector><point name="F" x="3">$V</point></graph><p name="p">$A|$B|$C|$D|$U|$V|$E|$F</p>
expect: { showsOf: [{ name: p, shows: "(3,4)|(3,6)|(3,6)|(5,4)|(1,2)|(1,2)|(3,2)|(3,2)" }], diagnostics: [{ level: warning, marks: '<vector name="A" x="3" y="4">(5,6)</vector>' }] }
steps:
    - { do: drag, name: A, to: [7, 8], expect: { diagnostics: [{ level: warning, marks: '<vector name="A" x="3" y="4">(5,6)</vector>' }] } }
    - { do: drag, name: B, to: [7, 8], expect: { diagnostics: [{ level: warning, marks: '<vector name="A" x="3" y="4">(5,6)</vector>' }] } }
    - { do: drag, name: C, to: [7, 8], expect: { diagnostics: [{ level: warning, marks: '<vector name="A" x="3" y="4">(5,6)</vector>' }] } }
    - { do: drag, name: D, to: [7, 8], expect: { diagnostics: [{ level: warning, marks: '<vector name="A" x="3" y="4">(5,6)</vector>' }] } }
    - { do: drag, name: E, to: [5, 7], expect: { diagnostics: [{ level: warning, marks: '<vector name="A" x="3" y="4">(5,6)</vector>' }] } }
    - { do: drag, name: F, to: [5, 7], expect: { showsOf: [{ name: p, shows: "(7,8)|(7,8)|(7,8)|(7,8)|(1,7)|(1,7)|(5,7)|(5,7)" }], diagnostics: [{ level: warning, marks: '<vector name="A" x="3" y="4">(5,6)</vector>' }] } }
```

```yaml case
name: a vector or a point whose attributes give every coordinate keeps them beside an invalid tag in its content
principle: [DIAGNOSTICS-2.5]
doenetML: |
    <graph><vector name="b" displacement="(3,4)"><bogusA/></vector><vector name="e" x="3" y="4"><bogusB/></vector><point name="P" x="3" y="4"><bogusC/></point></graph><p name="p">$b $e $P</p>
expect:
    showsOf: [{ name: p, shows: "(3, 4) (3, 4) (3, 4)" }]
    diagnostics: [{ level: error, marks: <bogusA/> }, { level: error, marks: <bogusB/> }, { level: error, marks: <bogusC/> }]
expectedFailures:
    js:
        ref: "#4569"
        reason: "the vectors are blanks"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a point or a vector whose tag isn't closed, with nothing in it, has the one error, and no warning that its content isn't used
principle: [VALUES-2.6, DIAGNOSTICS-2.4]
doenetML: "<graph name=\"g\"><point name=\"P\" coords=\"(4,5)\"\n</graph><p name=\"p\">b</p>"
expect: { showsOf: [{ name: p, shows: b }], diagnostics: [{ level: error, marks: "<point" }] }
```

```yaml case
name: content of a vector that is a point or a vector isn't used where x and y give every component, with a warning, and a drag changes x and y
doenetML: |
    <graph><vector name="a" x="3" y="4"><point>(5,6)</point></vector><vector name="b" x="3" y="4" tail="(1,1)"><vector>(5,6)</vector></vector></graph>
expect:
    renders: { a: { tail: [0, 0], head: [3, 4] }, b: { tail: [1, 1], head: [4, 5] } }
    diagnostics: &c1
        - { level: warning, marks: '<vector name="a" x="3" y="4"><point>(5,6)</point></vector>' }
        - { level: warning, marks: '<vector name="b" x="3" y="4" tail="(1,1)"><vector>(5,6)</vector></vector>' }
steps:
    - { do: drag, name: a, part: head, to: [1, 2], expect: { renders: { a: { tail: [0, 0], head: [1, 2] } }, references: [{ ref: $a.x, value: 1 }, { ref: $a.y, value: 2 }], diagnostics: *c1 } }
expectedFailures:
    js:
        ref: "#4386"
        reason: "no warning"
        fails:
            - 'no warning at "<vector name=\"a\" x=\"3\" y=\"4\"><point>(5,6)</point></vector>"'
            - 'no warning at "<vector name=\"b\" x=\"3\" y=\"4\" tail=\"(1,1)\"><vector>(5,6)</vector></vector>"'
```

```yaml case
principle: [VALUES-2.6, INTERACTION-1.4]
name: an array a math gives as a point of a segment or a polygon is a blank point, with a warning at the attribute where nothing can change the math, and the shape doesn't move whole
doenetML: |
    <math name="a">[3,4]</math><graph><lineSegment name="s" endpoints="$a (1,2)"/><polygon name="q" vertices="$a (1,2) (3,4)"/></graph><p name="p">$s.endpoints[1].x $s.endpoints[2] $q.vertices[1].x $q.vertices[3]</p>
expect:
    showsOf: [{ name: p, shows: "＿ (1, 2) ＿ (3, 4)" }]
    diagnostics: &w
        - { level: warning, marks: 'endpoints="$a (1,2)"' }
        - { level: warning, marks: 'vertices="$a (1,2) (3,4)"' }
steps:
    - { do: drag, name: s, to: [[1, 1], [2, 4]], expect: { showsOf: [{ name: p, shows: "＿ (1, 2) ＿ (3, 4)" }, { name: a, shows: "[3, 4]" }], diagnostics: *w } }
expectedFailures:
    js:
        ref: "#5844"
        reason: "no diagnostic"
        fails:
            - 'no warning at "endpoints=\"$a (1,2)\""'
            - 'no warning at "vertices=\"$a (1,2) (3,4)\""'
    cells:
        ref: "#5844"
        reason: "no diagnostic"
        fails:
            - 'no warning at "endpoints=\"$a (1,2)\""'
            - 'no warning at "vertices=\"$a (1,2) (3,4)\""'
```

---

```yaml case
name: a vector's displacement or xs comes before its content, and x, y and z before both
doenetML: |
    <vector name="a" displacement="(9,10)"><point>(-4,2)</point></vector>
    <vector name="b" xs="9 10"><vector>(-4,2)</vector></vector>
    <vector name="c" displacement="(9,10)" xs="-4 2"/>
    <vector name="d" x="9" y="10">(-4,2)</vector>
    <vector name="e" x="9">(-4,10)</vector>
    <vector name="f" y="10" displacement="(-4,2)"/>
    <vector name="g" z="7" xs="-4 2"/>
    <vector name="a2" displacement="(9,10)"><vector>(-4,2)</vector></vector>
    <vector name="b2" xs="9 10"><point>(-4,2)</point></vector>
    <vector name="b3" xs="9 10">(-4,2)</vector>
    <vector name="h" x="9" y="10" xs="-4 2"/>
expect:
    references:
        - { ref: $a.displacement, value: "(9,10)" }
        - { ref: $b.displacement, value: "(9,10)" }
        - { ref: $c.displacement, value: "(9,10)" }
        - { ref: $d.displacement, value: "(9,10)" }
        - { ref: $e.displacement, value: "(9,10)" }
        - { ref: $f.displacement, value: "(-4,10)" }
        - { ref: $g.displacement, value: "(-4,2,7)" }
        - { ref: $a2.displacement, value: "(9,10)" }
        - { ref: $b2.displacement, value: "(9,10)" }
        - { ref: $b3.displacement, value: "(9,10)" }
        - { ref: $h.displacement, value: "(9,10)" }
    diagnostics: &warnings
        - { level: warning, marks: '<vector name="a" displacement="(9,10)"><point>(-4,2)</point></vector>', code: doenet-w0202 }
        - { level: warning, marks: '<vector name="b" xs="9 10"><vector>(-4,2)</vector></vector>', code: doenet-w0202 }
        - { level: warning, marks: 'xs="-4 2"' }
        - { level: warning, marks: 'xs="-4 2"' }
        - { level: warning, marks: '<vector name="d" x="9" y="10">(-4,2)</vector>', code: doenet-w0202 }
        - { level: warning, marks: '<vector name="a2" displacement="(9,10)"><vector>(-4,2)</vector></vector>', code: doenet-w0202 }
        - { level: warning, marks: '<vector name="b2" xs="9 10"><point>(-4,2)</point></vector>', code: doenet-w0202 }
        - { level: warning, marks: '<vector name="b3" xs="9 10">(-4,2)</vector>', code: doenet-w0202 }
steps:
    - do: drag
      name: a
      to: [1, -2]
      expect:
          references:
              - { ref: $a.displacement, value: "(1,-2)" }
          diagnostics: *warnings
    - do: drag
      name: b
      to: [2, -3]
      expect:
          references:
              - { ref: $b.displacement, value: "(2,-3)" }
          diagnostics: *warnings
    - do: drag
      name: c
      to: [3, -4]
      expect:
          references:
              - { ref: $c.displacement, value: "(3,-4)" }
          diagnostics: *warnings
    - do: drag
      name: d
      to: [4, -5]
      expect:
          references:
              - { ref: $d.displacement, value: "(4,-5)" }
          diagnostics: *warnings
    - do: drag
      name: e
      to: [5, -6]
      expect:
          references:
              - { ref: $e.displacement, value: "(5,-6)" }
          diagnostics: *warnings
    - do: drag
      name: f
      to: [6, -7]
      expect:
          references:
              - { ref: $f.displacement, value: "(6,-7)" }
          diagnostics: *warnings
    - do: drag
      name: a2
      to: [7, -8]
      expect:
          references:
              - { ref: $a2.displacement, value: "(7,-8)" }
          diagnostics: *warnings
    - do: drag
      name: b2
      to: [8, -9]
      expect:
          references:
              - { ref: $b2.displacement, value: "(8,-9)" }
          diagnostics: *warnings
    - do: drag
      name: b3
      to: [9, -10]
      expect:
          references:
              - { ref: $b3.displacement, value: "(9,-10)" }
          diagnostics: *warnings
    - do: drag
      name: h
      to: [10, -11]
      expect:
          references:
              - { ref: $h.displacement, value: "(10,-11)" }
          diagnostics: *warnings
expectedFailures:
    js:
        ref: "#4071"
        reason: "no warning at the xs that displacement, or x and y, override"
        fails:
            - 'no warning at "xs=\"-4 2\""'
    cells:
        ref: "#4071"
        reason: "no warning at the xs that displacement, or x and y, override"
        fails:
            - 'no warning at "xs=\"-4 2\""'
```

```yaml case
name: "a point's content whose value may have one coordinate is an info at load: x overrides it then, and it gives y when it has two"
doenetML: |
    <setup><list name="ml" type="math">5 (4,5)</list></setup>
    <mathInput name="i" prefill="1"/>
    <graph><point name="P" x="3">$ml[$i]</point><point name="Z" x="3" z="7">$ml[$i]</point></graph>
    <p name="p">[$P] [$Z]</p>
expect:
    showsOf:
        - { name: p, shows: "[3] [(3, 0, 7)]" }
    diagnostics:
        - { level: info, marks: '<point name="P" x="3">$ml[$i]</point>' }
        - { level: info, marks: '<point name="Z" x="3" z="7">$ml[$i]</point>' }
        - { level: info, marks: '$ml[$i]' }
        - { level: info, marks: '$ml[$i]' }
steps:
    - do: typeMath
      name: i
      value: "2"
      expect:
          showsOf:
              - { name: p, shows: "[(3, 5)] [(3, 5, 7)]" }
    - do: typeMath
      name: i
      value: "1"
      expect:
          showsOf:
              - { name: p, shows: "[3] [(3, 0, 7)]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "$ml[$i]"'
            - 'after step 1 (typeMath): no info at "<point name=\"P\" x=\"3\">$ml[$i]</point>"'
            - 'after step 1 (typeMath): no info at "<point name=\"Z\" x=\"3\" z=\"7\">$ml[$i]</point>"'
    cells:
        ref: "#4608"
        reason: "no info at load for a list's entry an input picks, which may be one coordinate"
        fails:
            - "after the load: no info at \"<point name=\\\"P\\\" x=\\\"3\\\">$ml[$i]</point>\""
            - "after the load: no info at \"<point name=\\\"Z\\\" x=\\\"3\\\" z=\\\"7\\\">$ml[$i]</point>\""
            - "after step 1 (typeMath): no info at \"<point name=\\\"P\\\" x=\\\"3\\\">$ml[$i]</point>\""
            - "after step 1 (typeMath): no info at \"<point name=\\\"Z\\\" x=\\\"3\\\" z=\\\"7\\\">$ml[$i]</point>\""
            - "after step 2 (typeMath): no info at \"<point name=\\\"P\\\" x=\\\"3\\\">$ml[$i]</point>\""
            - "after step 2 (typeMath): no info at \"<point name=\\\"Z\\\" x=\\\"3\\\" z=\\\"7\\\">$ml[$i]</point>\""
```

```yaml case
name: a point's content from an input is an info at load beside an x, which overrides it when it has one coordinate; of two, it gives y
doenetML: |
    <mathInput name="m" prefill="5"/>
    <graph><point name="P" x="3">$m</point><point name="Z" x="3" z="7">$m</point></graph>
    <p name="p">[$P] [$Z]</p>
expect:
    showsOf:
        - { name: p, shows: "[3] [(3, 0, 7)]" }
    diagnostics:
        - { level: info, marks: '<point name="P" x="3">$m</point>' }
        - { level: info, marks: '<point name="Z" x="3" z="7">$m</point>' }
steps:
    - do: typeMath
      name: m
      value: "(4,5)"
      expect:
          showsOf:
              - { name: p, shows: "[(3, 5)] [(3, 5, 7)]" }
    - do: typeMath
      name: m
      value: "6"
      expect:
          showsOf:
              - { name: p, shows: "[3] [(3, 0, 7)]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "<point name=\"P\" x=\"3\">$m</point>"'
            - 'after step 1 (typeMath): no info at "<point name=\"Z\" x=\"3\" z=\"7\">$m</point>"'
```

```yaml case
name: "a vector's content whose value may have one coordinate is an info at load: x overrides it then, and it gives y when it has two"
doenetML: |
    <setup><list name="ml" type="math">5 (4,5)</list></setup>
    <mathInput name="i" prefill="1"/>
    <graph><vector name="P" x="3">$ml[$i]</vector><vector name="Z" x="3" z="7">$ml[$i]</vector></graph>
    <p name="p">[$P] [$Z]</p>
expect:
    showsOf:
        - { name: p, shows: "[3] [(3, 0, 7)]" }
    diagnostics:
        - { level: info, marks: '<vector name="P" x="3">$ml[$i]</vector>' }
        - { level: info, marks: '<vector name="Z" x="3" z="7">$ml[$i]</vector>' }
        - { level: info, marks: '$ml[$i]' }
        - { level: info, marks: '$ml[$i]' }
steps:
    - do: typeMath
      name: i
      value: "2"
      expect:
          showsOf:
              - { name: p, shows: "[(3, 5)] [(3, 5, 7)]" }
    - do: typeMath
      name: i
      value: "1"
      expect:
          showsOf:
              - { name: p, shows: "[3] [(3, 0, 7)]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "$ml[$i]"'
            - 'after step 1 (typeMath): no info at "<vector name=\"P\" x=\"3\">$ml[$i]</vector>"'
            - 'after step 1 (typeMath): no info at "<vector name=\"Z\" x=\"3\" z=\"7\">$ml[$i]</vector>"'
    cells:
        ref: "#4608"
        reason: "no info at load for a list's entry an input picks, which may be one coordinate"
        fails:
            - "after the load: no info at \"<vector name=\\\"P\\\" x=\\\"3\\\">$ml[$i]</vector>\""
            - "after the load: no info at \"<vector name=\\\"Z\\\" x=\\\"3\\\" z=\\\"7\\\">$ml[$i]</vector>\""
            - "after step 1 (typeMath): no info at \"<vector name=\\\"P\\\" x=\\\"3\\\">$ml[$i]</vector>\""
            - "after step 1 (typeMath): no info at \"<vector name=\\\"Z\\\" x=\\\"3\\\" z=\\\"7\\\">$ml[$i]</vector>\""
            - "after step 2 (typeMath): no info at \"<vector name=\\\"P\\\" x=\\\"3\\\">$ml[$i]</vector>\""
            - "after step 2 (typeMath): no info at \"<vector name=\\\"Z\\\" x=\\\"3\\\" z=\\\"7\\\">$ml[$i]</vector>\""
```

```yaml case
name: a vector's content from an input is an info at load beside an x, which overrides it when it has one coordinate; of two, it gives y
doenetML: |
    <mathInput name="m" prefill="5"/>
    <graph><vector name="P" x="3">$m</vector><vector name="Z" x="3" z="7">$m</vector></graph>
    <p name="p">[$P] [$Z]</p>
expect:
    showsOf:
        - { name: p, shows: "[3] [(3, 0, 7)]" }
    diagnostics:
        - { level: info, marks: '<vector name="P" x="3">$m</vector>' }
        - { level: info, marks: '<vector name="Z" x="3" z="7">$m</vector>' }
steps:
    - do: typeMath
      name: m
      value: "(4,5)"
      expect:
          showsOf:
              - { name: p, shows: "[(3, 5)] [(3, 5, 7)]" }
    - do: typeMath
      name: m
      value: "6"
      expect:
          showsOf:
              - { name: p, shows: "[3] [(3, 0, 7)]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "<vector name=\"P\" x=\"3\">$m</vector>"'
            - 'after step 1 (typeMath): no info at "<vector name=\"Z\" x=\"3\" z=\"7\">$m</vector>"'
    cells:
        ref: "#4608"
        reason: "a vector with x written reads a math input as two components, so it shows a blank y, not one component"
        fails:
            - "after the load: p shows \"[( 3, ＿ )] [( 3, 0, 7 )]\", expected \"[3] [(3, 0, 7)]\""
            - "after step 2 (typeMath): p shows \"[( 3, ＿ )] [( 3, 0, 7 )]\", expected \"[3] [(3, 0, 7)]\""
```

```yaml case
name: content of a point or a vector its attributes give every coordinate of is a warning naming them, whatever its form; content that gives another is used
doenetML: |
    <graph>
      <point name="a1" x="3">5</point>
      <point name="a2" x="3"><math>5</math></point>
      <point name="a3" x="3">⟨5⟩</point>
      <point name="a4" x="3"><math>(4,5)</math></point>
      <point name="a5" x="1" y="2">⟨5,6⟩</point>
      <point name="a6" x="1">⟨5,6⟩</point>
      <point name="a7" x="3" z="7">5</point>
      <vector name="a8" x="3">5</vector>
      <vector name="a9" x="3"><math>5</math></vector>
      <vector name="a10" x="3">⟨5⟩</vector>
      <vector name="a11" x="3"><math>(4,5)</math></vector>
      <vector name="a12" x="1" y="2">⟨5,6⟩</vector>
      <vector name="a13" x="1">⟨5,6⟩</vector>
      <vector name="a14" x="3" z="7">5</vector>
    </graph>
    <p name="p">$a1 | $a2 | $a3 | $a4 | $a5 | $a6 | $a7 | $a8 | $a9 | $a10 | $a11 | $a12 | $a13 | $a14</p>
expect:
    showsOf:
        - { name: p, shows: "3 | 3 | 3 | (3, 5) | (1, 2) | (1, 6) | (3, 0, 7) | 3 | 3 | 3 | (3, 5) | (1, 2) | (1, 6) | (3, 0, 7)" }
    diagnostics:
        - { level: warning, marks: '<point name="a1" x="3">5</point>', quotes: ["`x`"] }
        - { level: warning, marks: '<point name="a2" x="3"><math>5</math></point>', quotes: ["`x`"] }
        - { level: warning, marks: '<point name="a3" x="3">⟨5⟩</point>', quotes: ["`x`"] }
        - { level: warning, marks: '<point name="a5" x="1" y="2">⟨5,6⟩</point>', quotes: ["`x`", "`y`"] }
        - { level: warning, marks: '<point name="a7" x="3" z="7">5</point>', quotes: ["`x`", "`z`"] }
        - { level: warning, marks: '<vector name="a8" x="3">5</vector>', quotes: ["`x`"] }
        - { level: warning, marks: '<vector name="a9" x="3"><math>5</math></vector>', quotes: ["`x`"] }
        - { level: warning, marks: '<vector name="a10" x="3">⟨5⟩</vector>', quotes: ["`x`"] }
        - { level: warning, marks: '<vector name="a12" x="1" y="2">⟨5,6⟩</vector>', quotes: ["`x`", "`y`"] }
        - { level: warning, marks: '<vector name="a14" x="3" z="7">5</vector>', quotes: ["`x`", "`z`"] }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "3 | 3 | 3 | (3, 5) | (1, 2) | (1, 6) | (3, 0, 7) | 3 | 3 | 3 | (3, 5) | (1, 2) | (1, 6) | (3, 0, 7)" }
          diagnostics:
              - { level: warning, marks: '<point name="a1" x="3">5</point>', quotes: ["`x`"] }
              - { level: warning, marks: '<point name="a2" x="3"><math>5</math></point>', quotes: ["`x`"] }
              - { level: warning, marks: '<point name="a3" x="3">⟨5⟩</point>', quotes: ["`x`"] }
              - { level: warning, marks: '<point name="a5" x="1" y="2">⟨5,6⟩</point>', quotes: ["`x`", "`y`"] }
              - { level: warning, marks: '<point name="a7" x="3" z="7">5</point>', quotes: ["`x`", "`z`"] }
              - { level: warning, marks: '<vector name="a8" x="3">5</vector>', quotes: ["`x`"] }
              - { level: warning, marks: '<vector name="a9" x="3"><math>5</math></vector>', quotes: ["`x`"] }
              - { level: warning, marks: '<vector name="a10" x="3">⟨5⟩</vector>', quotes: ["`x`"] }
              - { level: warning, marks: '<vector name="a12" x="1" y="2">⟨5,6⟩</vector>', quotes: ["`x`", "`y`"] }
              - { level: warning, marks: '<vector name="a14" x="3" z="7">5</vector>', quotes: ["`x`", "`z`"] }
```

## Values of different types

### VALUES-1.4: booleans, numbers and texts don't turn into each other where a value is read

**Rule.** A boolean is not a number, and a number, a math, a text, a point or a vector is not a
boolean. Nor is a point, a vector or an interval a number, or an interval a point or a vector. Where
one is read as the other (in a tag's content, an operator, an attribute), it is a type mix. So is
comparing a boolean with a number or a math (`$b = 1`, `$n = true`). Other values of different types
compared, such as a point with a number, are only not equal: `=` is `false` and `!=` is `true`, with
no diagnostic.

**A type mix, or type mismatch, is an error.** It is a value of one type where another is read that
isn't made from it, here or by another principle, as a list in a math is (LISTS-1.7). What is made
from what is REFERENCES-2.2's, and a text is read as math in a number or a math. The error is at
load, at what is mismatched. Its message says how to ask for what was meant:

- **In a tag's content or an operator,** the tag is made with a blank in that place, so a `<boolean>`
  holding only the mismatch is `false`.
- **In an attribute that takes one value,** the attribute is read as not written (DIAGNOSTICS-2.8,
  which says what a `condition` and a `credit` do instead). In a list attribute, only the entry is bad:
  each tag says what it makes of one (ATTRIBUTES-1.1). An argument in an `<evaluate>`'s `input` is a
  blank, as in a function call (LISTS-1.7). A literal (`hide="1"`, `condition="not 1"`) is marked at the
  attribute, and a reference at itself.
- **The error box** goes where DIAGNOSTICS-1.2 and DIAGNOSTICS-2.5 put it: after the outermost tag
  that can't show an error inside it.

**It is the type that is mismatched, not the value.** The DoenetML decides every type (TYPES-1.1),
so a mismatch is known at load, and is an error, also where the value can change: in
`<boolean>$a.creditAchieved</boolean>` the credit changes as the reader works, but it is a number
whatever they do. What has the right type, and only a value could make unusable, is no mismatch:
`[5,6]` typed in a math input that a point reads leaves the point undrawn, and is an info, at load
(DIAGNOSTICS-2.9).

**What can never work, whatever the values, is an error too** (DIAGNOSTICS-2.1). A type mix is one
case of it. These are others, each an error at load at what can't work, with the blank, the `false` or
the attribute read as not written that a type mix has:

- **a component with no value,** such as a circle or a polyline, read where a value is: in a value
  tag, a side of a comparison among them, or a label, or as a function's argument (among the items of
  a list or an operator: LISTS-2.5 and LISTS-2.8). It is marked at the reference, or at the component
  written there. A container, such as a `<p>`, is a type mismatch (REFERENCES-1.3);
- **a word or a symbol that isn't `true` or `false`, read as a boolean:** in a `<boolean>`, a `<when>`,
  a logic tag such as `<and>` or an entry of a list of booleans, alone or in an expression (`hello`,
  `not x`, `x + 1`). It isn't true, so `hello` is `false` and `not x` is `true`. It is marked at the
  tag. An expression of numbers alone (`2*3`) is a number, a type mix;
- **ordering a text against a number or a math** (`<`, `>`, `≤`, `≥`), marked at the text;
- **award content of another type than its input,** which can never earn credit: ANSWERS-1.3;
- **one value compared with, or ordered against, a list of several:** LISTS-1.7.

Content that can't be read stays a warning where it leaves a blank, as `<math>@</math>` does: the
blank shows that something is missing. A word in a `<boolean>` leaves no blank. It shows `false`, as
if it worked. Content that doesn't parse in a `<boolean>` or a `<when>` (`(true`, `true or`) is `false`
with a warning (boolean.content); whether it should be an error is open (#3540).
A blank in a side of a comparison (`2+ = 3`), or in the math an award holds (`x^`), is a math's, and
follows the `<math>` rule: a warning (boolean.written-blanks, answer.compare). Unbalanced brackets
among the operands of a logic tag, or the entries of a list of booleans, are ignored, a warning
(LISTS-1.6).

`<number convertBoolean>` counts every boolean in its expression as `1` or `0`, and a comparison
(`$n != 0`, `$t = true`) decides a boolean. `true` and `false` written in a boolean or a boolean
attribute are keywords, in any case. A boolean shows as the word `true` or `false` in a text.
`credit` on an `<award>` or a `<choice>` asks for the count: `true` is full credit and `false` none.

**Examples.**
| Written | Result |
|---|---|
| `<boolean name="b">true</boolean><math>$b + 1</math>` | shows `true ＿ + 1`, then an error box; an error at `$b` |
| `<boolean name="b">true</boolean><number>$b</number>` | shows `true ＿`, then an error box; an error at `$b` |
| `<boolean name="b">true</boolean><number convertBoolean>$b + 1</number>` | shows `true 2` |
| `<number name="n">1</number><boolean>$n</boolean>` | shows `1 false`, then an error box; an error at `$n` |
| `<answer name="a"><mathInput name="mi"/>x</answer><p><boolean>$a.creditAchieved</boolean></p>` | shows `[answer] false`, then an error box, before and after a submission; an error at `$a.creditAchieved`, which suggests `$a.creditAchieved = 1` |
| `<boolean>1</boolean>` | shows `false`, then an error box; an error at the `<boolean>` |
| `<boolean>hello</boolean>` | shows `false`, then an error box; an error at the `<boolean>` |
| `<setup><circle name="c"/></setup><p><math>$c + 1</math></p>` | shows `＿ + 1`, then an error box; an error at `$c` |
| `<p hide="1">hi</p>` | shows `hi`, then an error box; an error at `hide="1"` |
| `<point name="P">(1,2)</point><boolean>$P</boolean>` | shows `(1, 2) false`, then an error box; an error at `$P` |
| `<text name="t">true</text><boolean>$t</boolean><boolean>$t = true</boolean>` | shows `true false`, an error box, then `true`; an error at the first `$t` |
| `<text name="t">true</text><p hide="$t">hi</p>` | shows `true hi`, then an error box; an error at `$t` |
| `<number name="n">1</number><booleanInput>$n</booleanInput>` | shows `1 [false]`, then an error box; an error at `$n` |
| `<text name="t">3</text><boolean>$t > 2</boolean>` | shows `3 false`, then an error box; an error at `$t` |
| `<p hide="TRUE">hi</p><p>shown</p>` | shows `shown` |
| `<boolean name="b">true</boolean><text>$b</text>` | shows `true true` |
| `<answer name="a"><mathInput name="mi"/><award credit="$mi > 2"><when>$mi > 0</when></award></answer><p>$a.creditAchieved</p>` | shows `[answer] 0`. Type `3` in `mi`, submit `a`: `[answer] 1` |

**Exceptions.** A different tag made from a reference (`<math extend="$b"/>`,
`<boolean extend="$t"/>`) is an error: REFERENCES-2.2. A `newValue` its target can't hold is an
error at the `<updateValue>`: ACTIONS-1.3.

**Why.** Reading `true` as `1`, a nonzero number as `true`, or the word "true" as the boolean are
conversions the author didn't ask for and is unlikely to expect; `<math>$b+1</math>` meaning `2` is
programming notation, not math.

A value of the wrong type can't be honored as written, whatever it is, so it is an error as any such
DoenetML is (DIAGNOSTICS-2.1). A warning would leave a blank, a `false` or a hidden part that only the
author's list of diagnostics explains.

**Related.** VALUES-1.1, VALUES-2.3, REFERENCES-1.3, REFERENCES-2.2, LISTS-1.7, DIAGNOSTICS-1.2,
DIAGNOSTICS-2.1, DIAGNOSTICS-2.2, DIAGNOSTICS-2.5, DIAGNOSTICS-2.8, DIAGNOSTICS-2.9, TYPES-1.1.

**Status.** Known violations: #3311 (both cores: a type mismatch, and what else can never work, is a
warning, with no error box);
#3210 (the JavaScript core marks the whole `<boolean>` or attribute,
not the reference, and shows `NaN` for `<number>$b</number>`); #2854 (some mixes aren't reported:
`$b $c`, a group reached by reference); #3540 (the JavaScript core: a word or a symbol written in a `<boolean>` has no diagnostic); #3553 (the JavaScript core reads a number written as an expression in a `<boolean>`, such
as `abs(-2)`, as `true` when it isn't zero, with no warning), #4513 (the cells core: some components
a value tag can't read are an error at the whole tag, not at the reference, have no diagnostic, or
give `NaN`, not a blank), #5734 (the cells core refuses an `<and>` or an `<or>` holding a word beside
a boolean, and says nothing of a word in a list of booleans), #5234 (both cores: a warning, or nothing, where
the diagnostic is an error at the attribute), #5596 (the cells core reads a number written in an
`<and>`, a `<not>` or another logical tag as `true`, with no warning). Open: which orderings of other
types (two texts, a point, two lists of several) can never work (#3250).

**Cases.**

```yaml case
name: a boolean in a math is a type mix
doenetML: <boolean name="b">true</boolean><math>$b + 1</math>
expect:
    shows: "true ＿ + 1 ⟦⟧"
    diagnostics:
        - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
name: a boolean input bound to a number or a text is bound to a type mix, an error, and checking it snaps back
principle: INTERACTION-1.1
doenetML: <number name="n">1</number><booleanInput name="bi">$n</booleanInput><text name="t">true</text><booleanInput name="bt">$t</booleanInput><booleanInput name="free"/>
expect:
    shows: "1 [false] ⟦⟧ true [false] ⟦⟧ [false]"
    diagnostics:
        - { level: error, marks: $n }
        - { level: error, marks: $t }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          shows: "1 [false] ⟦⟧ true [false] ⟦⟧ [false]"
          diagnostics:
              - { level: error, marks: $n }
              - { level: error, marks: $t }
    - do: setBoolean
      name: free
      value: true
      expect:
          shows: "1 [false] ⟦⟧ true [false] ⟦⟧ [true]"
          diagnostics:
              - { level: error, marks: $n }
              - { level: error, marks: $t }
    - do: setBoolean
      name: bt
      value: true
      expect:
          shows: "1 [false] ⟦⟧ true [false] ⟦⟧ [true]"
          diagnostics:
              - { level: error, marks: $n }
              - { level: error, marks: $t }
expectedFailures:
    js:
        ref: "#3311, #3633"
        reason: "a warning, with no error box; the input keeps the check, though the number or the text is unchanged"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0203 at "$n"'
            - 'unexpected warning doenet-w0203 at "$t"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (setBoolean): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0203 at "$n"'
            - 'unexpected warning doenet-w0203 at "$t"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (setBoolean): shows'
```

```yaml case
name: a boolean input bound to a math is bound to a type mix, an error, and checking it snaps back
principle: INTERACTION-1.1
doenetML: <math name="m">x</math><booleanInput name="bi">$m</booleanInput><booleanInput name="free"/>
expect:
    shows: "x [false] ⟦⟧ [false]"
    diagnostics:
        - { level: error, marks: $m }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          shows: "x [false] ⟦⟧ [false]"
          diagnostics:
              - { level: error, marks: $m }
    - do: setBoolean
      name: free
      value: true
      expect:
          shows: "x [false] ⟦⟧ [true]"
          diagnostics:
              - { level: error, marks: $m }
expectedFailures:
    js:
        ref: "#3311, #3633"
        reason: "a warning, with no error box; the input keeps the check, though the math is unchanged"
        fails:
            - 'after the load: shows'
            - 'no error at "$m"'
            - 'unexpected warning doenet-w0203 at "$m"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (setBoolean): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$m"'
            - 'unexpected warning doenet-w0203 at "$m"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (setBoolean): shows'
```

```yaml case
name: a boolean in a number is a type mix
doenetML: <boolean name="b">true</boolean><number>$b</number>
expect:
    shows: "true ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the number is NaN"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
name: convertBoolean counts a boolean as 1 or 0
doenetML: <boolean name="b">true</boolean><number convertBoolean>$b + 1</number>
expect: { shows: true 2 }
```

```yaml case
name: convertBoolean counts a comparison written in the number as 1 or 0
doenetML: <p><number convertBoolean>2 = 1 + 1</number>|<number convertBoolean>1 + 1 = 1</number>|<number convertBoolean>(2 = 1 + 1) + 3</number></p>
expect: { shows: "1|0|4" }
```

```yaml case
name: a number in a boolean is a type mix
doenetML: <number name="n">1</number><boolean>$n</boolean>
expect:
    shows: "1 false ⟦⟧"
    diagnostics:
        - { level: error, marks: $n }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole <boolean>"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "<boolean>$n</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$n"'
```

```yaml case
name: values of other types compared are only not equal, with no diagnostic, and a word in an expression is read as a letter, which is no boolean
doenetML: |
    <setup><point name="P">(1,2)</point><text name="t">hi</text><mathInput name="mi"/></setup>
    <p name="p"><boolean>$P = 3</boolean>|<boolean>$t = 2</boolean>|<boolean>$P = $mi</boolean>|<boolean>x + 1</boolean></p>
expect:
    showsOf: [{ name: p, shows: "false|false|false|false ⟦⟧" }]
    diagnostics: [{ level: error, marks: <boolean>x + 1</boolean> }]
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "<boolean>x + 1</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>x + 1</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "<boolean>x + 1</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>x + 1</boolean>"'
```

```yaml case
name: a value that can change is a type mix by its type, not its value, before and after it changes
doenetML: |
    <answer name="a"><mathInput name="mi"/>x</answer><booleanInput name="bi"/>
    <p name="p"><boolean>$a.creditAchieved</boolean>|<boolean>$a.creditAchieved = 1</boolean>|<math>$bi + 1</math></p>
expect:
    showsOf: [{ name: p, shows: "false ⟦⟧|false|＿ + 1 ⟦⟧" }]
    diagnostics:
        - { level: error, marks: $a.creditAchieved, quotes: [$a.creditAchieved] }
        - { level: error, marks: $bi }
steps:
    - { do: typeMath, name: mi, value: "x", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "false ⟦⟧|true|＿ + 1 ⟦⟧" }] } }
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: p, shows: "false ⟦⟧|true|＿ + 1 ⟦⟧" }] } }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$a.creditAchieved"'
            - 'no error at "$bi"'
            - 'unexpected warning doenet-w0203 at "<boolean>$a.creditAchieved</boolean>"'
            - 'unexpected warning doenet-w0203 at "$bi"'
            - 'after step 2 (submit): p shows'
            - 'after step 3 (setBoolean): p shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$a.creditAchieved"'
            - 'no error at "$bi"'
            - 'unexpected warning doenet-w0203 at "$a.creditAchieved"'
            - 'unexpected warning doenet-w0203 at "$bi"'
            - 'after step 2 (submit): p shows'
            - 'after step 3 (setBoolean): p shows'
```

```yaml case
name: a type mix is an error where a value that a reader makes unusable is an info
principle: DIAGNOSTICS-2.9
doenetML: |
    <setup><boolean name="b">true</boolean></setup><mathInput name="mi" prefill="(1,2)"/>
    <graph><point name="P" coords="$mi"/><point name="Q" coords="$b"/></graph><p name="p">end</p>
expect:
    renders: { P: { coords: [1, 2] }, Q: { coords: [0, 0] } }
    showsOf: [{ name: p, shows: end }]
    diagnostics:
        - { level: info, marks: coords="$mi" }
        - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311, #3949"
        reason: "the mix is a warning, with no error box, and the attribute is read as a blank, not as not written; there is no info at the other"
        fails:
            - 'after the load: renders Q: coords'
            - 'no info at "coords=\"$mi\""'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
    cells:
        ref: "#3311, #3949"
        reason: "the point is refused for its count of coordinates, with no error at the reference; there is no info at the other"
        fails:
            - 'after the load: renders Q: it'
            - 'no info at "coords=\"$mi\""'
            - 'no error at "$b"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"Q\" coords=\"$b\"/>"'
```

```yaml case
name: a point in a boolean is a type mix
doenetML: <point name="P">(1,2)</point><boolean>$P</boolean>
expect:
    shows: "(1, 2) false ⟦⟧"
    diagnostics:
        - { level: error, marks: $P }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$P"'
            - 'unexpected warning doenet-w0203 at "$P"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$P"'
            - 'unexpected warning doenet-w0203 at "$P"'
```

```yaml case
name: a vector in a boolean is a type mix
doenetML: <vector name="v" tail="(1,1)" head="(2,4)"/><boolean>$v</boolean>
expect:
    shows: "(1, 3) false ⟦⟧"
    diagnostics:
        - { level: error, marks: $v }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$v"'
            - 'unexpected warning doenet-w0203 at "$v"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$v"'
            - 'unexpected warning doenet-w0203 at "$v"'
```

```yaml case
name: a literal number in a boolean is a type mix
doenetML: <boolean>1</boolean>
expect:
    shows: "false ⟦⟧"
    diagnostics:
        - { level: error, marks: <boolean>1</boolean> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>1</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>1</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>1</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>1</boolean>"'
```

```yaml case
name: a component with no value read as one is an error in each value tag, by reference or written there, and stays one whatever a reader does
doenetML: |
    <graph><circle name="c" radius="1" center="(0,0)"/><polyline name="pl" vertices="(0,0) (1,1)"/></graph>
    <p name="p"><math>$c + 1</math>|<number>$c</number>|<boolean>$c</boolean>|<text>a $pl</text>|<point>$c</point>|<math><circle/> + 1</math>|<math>$c.radius + 1</math>|<boolean>$c = 1</boolean></p>
expect:
    showsOf: [{ name: p, shows: "＿ + 1 ⟦⟧|＿ ⟦⟧|false ⟦⟧|a ＿ ⟦⟧|＿ ⟦⟧|＿ + 1 ⟦⟧|1 + 1|false ⟦⟧" }]
    diagnostics:
        - { level: error, marks: $c, quotes: [$c] }
        - { level: error, marks: $c }
        - { level: error, marks: $c }
        - { level: error, marks: $c }
        - { level: error, marks: $c }
        - { level: error, marks: $pl }
        - { level: error, marks: <circle/> }
steps:
    - { do: drag, name: c, to: [3, 4], expect: { showsOf: [{ name: p, shows: "＿ + 1 ⟦⟧|＿ ⟦⟧|false ⟦⟧|a ＿ ⟦⟧|＿ ⟦⟧|＿ + 1 ⟦⟧|1 + 1|false ⟦⟧" }] } }
expectedFailures:
    js:
        ref: "#3311, #5187"
        reason: "a warning, with no error box; each warning is at the tag that reads the component, not at it; nothing is shown in a text"
        fails:
            - 'after the load: p shows'
            - 'no error at "$c"'
            - 'no error at "$pl"'
            - 'no error at "<circle/>"'
            - 'unexpected warning doenet-w0107 at "<math>$c + 1</math>"'
            - 'unexpected warning doenet-w0107 at "<number>$c</number>"'
            - 'unexpected warning doenet-w0107 at "<boolean>$c</boolean>"'
            - 'unexpected warning doenet-w0107 at "<text>a $pl</text>"'
            - 'unexpected warning doenet-w0107 at "<math><circle/> + 1</math>"'
            - 'unexpected warning doenet-w0107 at "<boolean>$c = 1</boolean>"'
            - 'unexpected warning doenet-w0107 at "$c"'
            - 'after step 1 (drag): p shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$c"'
            - 'no error at "$pl"'
            - 'no error at "<circle/>"'
            - 'unexpected warning doenet-w0203 at "$c"'
            - 'unexpected warning doenet-w0203 at "$pl"'
            - 'unexpected warning doenet-w0203 at "<circle/>"'
            - 'after step 1 (drag): p shows'
```

```yaml case
name: a math that can't be read is a warning, as its blank shows, and a word in a boolean or a when is an error
principle: DIAGNOSTICS-2.1
doenetML: |
    <p name="p"><math>@</math>|<boolean>hello</boolean></p>
    <answer name="a"><award><when>hello</when></award></answer>
expect:
    shows: "＿|false ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: warning, marks: <math>@</math> }
        - { level: error, marks: <boolean>hello</boolean> }
        - { level: error, marks: <when>hello</when> }
expectedFailures:
    js:
        ref: "#3311, #3540, #2581"
        reason: "no error, and no error box: the content is read as a math, with no diagnostic; nor a warning at the math"
        fails:
            - 'after the load: shows'
            - 'no warning at "<math>@</math>"'
            - 'no error at "<boolean>hello</boolean>"'
            - 'no error at "<when>hello</when>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>hello</boolean>"'
            - 'no error at "<when>hello</when>"'
            - 'unexpected warning doenet-w0203 at "<boolean>hello</boolean>"'
            - 'unexpected warning doenet-w0203 at "<when>hello</when>"'
```

```yaml case
name: a word or a symbol in a boolean can't be read, so it isn't true, with an error
doenetML: <p><boolean>hello</boolean>|<boolean>x</boolean>|<boolean>ture</boolean>|<boolean>not x</boolean>|<boolean>x and true</boolean>|<boolean>true</boolean>|<boolean>x = x</boolean></p>
expect:
    shows: "false ⟦⟧|false ⟦⟧|false ⟦⟧|true ⟦⟧|false ⟦⟧|true|true"
    diagnostics:
        - { level: error, marks: <boolean>hello</boolean> }
        - { level: error, marks: <boolean>x</boolean> }
        - { level: error, marks: <boolean>ture</boolean> }
        - { level: error, marks: <boolean>not x</boolean> }
        - { level: error, marks: <boolean>x and true</boolean> }
expectedFailures:
    js:
        ref: "#3311, #3540"
        reason: "no error, and no error box: the content is read as a math, with no diagnostic"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>hello</boolean>"'
            - 'no error at "<boolean>x</boolean>"'
            - 'no error at "<boolean>ture</boolean>"'
            - 'no error at "<boolean>not x</boolean>"'
            - 'no error at "<boolean>x and true</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>hello</boolean>"'
            - 'no error at "<boolean>x</boolean>"'
            - 'no error at "<boolean>ture</boolean>"'
            - 'no error at "<boolean>not x</boolean>"'
            - 'no error at "<boolean>x and true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>hello</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>x</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>ture</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>not x</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>x and true</boolean>"'
```

```yaml case
name: a word in a logic tag or a list of booleans can't be read, so it isn't true, with an error at the tag
principle: LISTS-2.8
doenetML: <boolean name="b">true</boolean> <p><and>hello $b</and>|<not>hello</not>|<or>hello $b</or>|<list type="boolean">hello true</list></p>
expect:
    shows: "true false ⟦⟧|true ⟦⟧|true ⟦⟧|false, true ⟦⟧"
    diagnostics:
        - { level: error, marks: <and>hello $b</and> }
        - { level: error, marks: <not>hello</not> }
        - { level: error, marks: <or>hello $b</or> }
        - { level: error, marks: <list type="boolean">hello true</list> }
expectedFailures:
    js:
        ref: "#3311, #3540"
        reason: "no error, and no error box: the content is read as a math, with no diagnostic"
        fails:
            - 'after the load: shows'
            - 'no error at "<and>hello $b</and>"'
            - 'no error at "<not>hello</not>"'
            - 'no error at "<or>hello $b</or>"'
            - 'no error at "<list type=\"boolean\">hello true</list>"'
    cells:
        ref: "#3311, #5734"
        reason: "a warning, or nothing in a list, with no error box; an `<and>` or an `<or>` holding a word beside a boolean is refused, so it shows no value"
        fails:
            - 'after the load: shows'
            - 'no error at "<not>hello</not>"'
            - 'no error at "<list type=\"boolean\">hello true</list>"'
            - 'unexpected warning doenet-w0203 at "<not>hello</not>"'
```

```yaml case
principle: INTERACTION-2.2
name: a word beside texts in a boolean can't be read, so it is false, with an error, and an input bound to it snaps back
doenetML: <boolean name="b1">can't <text>update</text> <text>me</text></boolean><booleanInput name="bi" bindValueTo="$b1"/>
expect:
    shows: "false ⟦⟧ [false]"
    diagnostics:
        - { level: error, marks: <boolean name="b1">can't <text>update</text> <text>me</text></boolean> }
        - { level: warning, marks: '<booleanInput name="bi" bindValueTo="$b1"/>' }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          shows: "false ⟦⟧ [false]"
          diagnostics:
              - { level: error, marks: <boolean name="b1">can't <text>update</text> <text>me</text></boolean> }
              - { level: warning, marks: '<booleanInput name="bi" bindValueTo="$b1"/>' }
expectedFailures:
    js:
        ref: "#3311, #3540, #3178"
        reason: "no error, and no error box: the content is read as a math, with no diagnostic; nor a warning at the binding"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean name=\"b1\">can''t <text>update</text> <text>me</text></boolean>"'
            - 'no warning at "<booleanInput name=\"bi\" bindValueTo=\"$b1\"/>"'
            - 'after step 1 (setBoolean): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean name=\"b1\">can''t <text>update</text> <text>me</text></boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean name=\"b1\">can''t <text>update</text> <text>me</text></boolean>"'
            - 'after step 1 (setBoolean): shows'
```

```yaml case
name: a number written as an expression in a boolean is a type mix
doenetML: <p><boolean>abs(-2)</boolean>|<boolean>sqrt(4)</boolean>|<boolean>2*3</boolean>|<boolean>not abs(-2)</boolean>|<boolean>abs(-2) and true</boolean></p>
expect:
    shows: "false ⟦⟧|false ⟦⟧|false ⟦⟧|true ⟦⟧|false ⟦⟧"
    diagnostics:
        - { level: error, marks: <boolean>abs(-2)</boolean> }
        - { level: error, marks: <boolean>sqrt(4)</boolean> }
        - { level: error, marks: <boolean>2*3</boolean> }
        - { level: error, marks: <boolean>not abs(-2)</boolean> }
        - { level: error, marks: <boolean>abs(-2) and true</boolean> }
expectedFailures:
    js:
        ref: "#3311, #3553"
        reason: "a warning at a product, with no error box; a number made by a function is true when it isn't zero, with no warning: true|true|false|false|true"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>abs(-2)</boolean>"'
            - 'no error at "<boolean>sqrt(4)</boolean>"'
            - 'no error at "<boolean>2*3</boolean>"'
            - 'no error at "<boolean>not abs(-2)</boolean>"'
            - 'no error at "<boolean>abs(-2) and true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>2*3</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>abs(-2)</boolean>"'
            - 'no error at "<boolean>sqrt(4)</boolean>"'
            - 'no error at "<boolean>2*3</boolean>"'
            - 'no error at "<boolean>not abs(-2)</boolean>"'
            - 'no error at "<boolean>abs(-2) and true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>abs(-2)</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>sqrt(4)</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>2*3</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>not abs(-2)</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>abs(-2) and true</boolean>"'
```

```yaml case
name: a text in a boolean is a type mix; a comparison decides one
doenetML: <text name="t">true</text><boolean>$t</boolean><boolean>$t = true</boolean>
expect:
    shows: "true false ⟦⟧ true"
    diagnostics:
        - { level: error, marks: $t }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole <boolean>"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0203 at "<boolean>$t</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0203 at "$t"'
```

```yaml case
name: a text in a boolean attribute is a type mix
doenetML: <text name="t">true</text><p hide="$t">hi</p>
expect:
    shows: "true hi ⟦⟧"
    diagnostics:
        - { level: error, marks: $t }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole attribute"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0203 at "hide=\"$t\""'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0203 at "$t"'
```

```yaml case
name: a number in a boolean attribute is a type mix
doenetML: <number name="n">1</number><p hide="$n">hi</p>
expect:
    shows: "1 hi ⟦⟧"
    diagnostics:
        - { level: error, marks: $n }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole attribute"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "hide=\"$n\""'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$n"'
```

```yaml case
name: ordering a text against a math, on either side, and in an attribute or a when, is an error at the text
principle: DIAGNOSTICS-2.8
doenetML: |
    <text name="t">3</text> <mathInput name="mi" prefill="5"/>
    <p name="p"><boolean>$t &lt; $mi</boolean>|<boolean>2 &lt; $t</boolean>|<boolean>$mi >= $t</boolean></p>
    <p hide="$t > 2">a</p>
    <answer name="a"><award><when>$t &lt; $mi</when></award></answer>
expect:
    shows: "3 [5] false ⟦⟧|false ⟦⟧|false ⟦⟧ a ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: $t }
        - { level: error, marks: $t }
        - { level: error, marks: $t }
        - { level: error, marks: $t }
        - { level: error, marks: $t }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole tag or attribute"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0204 at "<boolean>$t &lt; $mi</boolean>"'
            - 'unexpected warning doenet-w0204 at "<boolean>2 &lt; $t</boolean>"'
            - 'unexpected warning doenet-w0204 at "<boolean>$mi >= $t</boolean>"'
            - 'unexpected warning doenet-w0204 at "hide=\"$t > 2\""'
            - 'unexpected warning doenet-w0204 at "<when>$t &lt; $mi</when>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0204 at "$t"'
```

```yaml case
name: a component with no value read in an attribute or a when is an error at it, and the attribute is read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <setup><circle name="c"/></setup>
    <p hide="$c">a</p><p><math displayDigits="$c">1.234</math></p>
    <answer name="a"><award><when>$c</when></award></answer>
expect:
    shows: "a ⟦⟧ 1.234 ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: $c }
        - { level: error, marks: $c }
        - { level: error, marks: $c }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box; each warning is at the tag or the attribute that reads the component"
        fails:
            - 'after the load: shows'
            - 'no error at "$c"'
            - 'unexpected warning doenet-w0107 at "<when>$c</when>"'
            - 'unexpected warning doenet-w0106 at "hide=\"$c\""'
            - 'unexpected warning doenet-w0106 at "displayDigits=\"$c\""'
    cells:
        ref: "#3311, #4513"
        reason: "for `hide` and a `<when>`, an error at the whole tag, not at the reference; for a number attribute, a warning with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$c"'
            - 'unexpected error cells-no-default-prop at "<p hide=\"$c\">a</p>"'
            - 'unexpected warning doenet-w0203 at "$c"'
            - 'unexpected error cells-no-default-prop at "<when>$c</when>"'
```

```yaml case
name: ordering a text against a number never holds
doenetML: <text name="t">3</text><boolean>$t > 2</boolean>
expect:
    shows: "3 false ⟦⟧"
    diagnostics:
        - { level: error, marks: $t }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole <boolean>"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0204 at "<boolean>$t > 2</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0204 at "$t"'
```

```yaml case
name: true in a boolean attribute is a keyword, in any case
doenetML: <p hide="TRUE">hi</p><p>shown</p>
expect: { shows: shown }
```

```yaml case
name: a boolean shows as a word in a text
doenetML: <boolean name="b">true</boolean><text>$b</text>
expect: { shows: true true }
```

```yaml case
name: credit takes a boolean
doenetML: <answer name="a"><mathInput name="mi"/><award credit="$mi > 2"><when>$mi > 0</when></award></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "[answer] 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1" }
```

```yaml case
name: a math in a boolean is a type mix; a comparison decides one
doenetML: <mathInput name="mi" prefill="0"/><boolean>$mi</boolean><boolean>$mi != 0</boolean>
expect:
    shows: "[0] false ⟦⟧ false"
    diagnostics:
        - { level: error, marks: $mi }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect:
          shows: "[3] false ⟦⟧ true"
          diagnostics:
              - { level: error, marks: $mi }
    - do: typeMath
      name: mi
      value: "2x"
      expect:
          shows: "[2x] false ⟦⟧ true"
          diagnostics:
              - { level: error, marks: $mi }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole <boolean>"
        fails:
            - 'after the load: shows'
            - 'no error at "$mi"'
            - 'unexpected warning doenet-w0203 at "<boolean>$mi</boolean>"'
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$mi"'
            - 'unexpected warning doenet-w0203 at "$mi"'
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
```

```yaml case
name: a boolean compared with a number or a math is a type mix
doenetML: <boolean name="b">true</boolean><number name="n">1</number><math name="m">x</math><p><boolean>$b = 1</boolean>|<boolean>$n = true</boolean>|<boolean>$m + 1 = true</boolean>|<boolean>$b = true</boolean>|<boolean>$n = 1</boolean></p>
expect:
    shows: "true 1 x false ⟦⟧|false ⟦⟧|false ⟦⟧|true|true"
    diagnostics:
        - { level: error, marks: $b }
        - { level: error, marks: $n }
        - { level: error, marks: $m }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole <boolean>"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "$n"'
            - 'no error at "$m"'
            - 'unexpected warning doenet-w0203 at "<boolean>$b = 1</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$n = true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$m + 1 = true</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "$n"'
            - 'no error at "$m"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "$n"'
            - 'unexpected warning doenet-w0203 at "$m"'
```

```yaml case
principle: VALUES-1.3
name: a boolean answer whose award holds a type mix compares the blank in its place
doenetML: |
    <boolean name="b">true</boolean><number name="n">2</number>
    <answer name="a1"><booleanInput name="bi1"/><award>$b = 1</award></answer>
    <answer name="a2"><booleanInput name="bi2"/><award>$n + 0</award></answer>
    <answer name="a3"><booleanInput name="bi3"/><award><boolean>$n + 0</boolean></award></answer>
    <answer name="a5"><booleanInput name="bi5"/><award>$b = true</award></answer>
    <answer name="a6"><award><when>not ($b = 1)</when></award></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a5.creditAchieved $a6.creditAchieved</p>
expect:
    shows: "true 2 [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] [answer] ⟦⟧ 0 0 0 0 0"
    diagnostics:
        - { level: error, marks: $b }
        - { level: error, marks: $n }
        - { level: error, marks: $n }
        - { level: error, marks: $b }
steps:
    - { do: setBoolean, name: bi1, value: true, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: setBoolean, name: bi2, value: true, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: setBoolean, name: bi3, value: true, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: setBoolean, name: bi5, value: true, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: submit, name: a1, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: submit, name: a2, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: submit, name: a3, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: submit, name: a5, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - do: submit
      name: a6
      expect:
          shows: "true 2 [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] [answer] ⟦⟧ 0 0 0 1 1"
          diagnostics:
              - { level: error, marks: $b }
              - { level: error, marks: $n }
              - { level: error, marks: $n }
              - { level: error, marks: $b }
    - { do: setBoolean, name: bi1, value: false, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: setBoolean, name: bi2, value: false, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: setBoolean, name: bi3, value: false, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: setBoolean, name: bi5, value: false, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: submit, name: a1, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: submit, name: a2, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - { do: submit, name: a3, expect: { diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }, { level: error, marks: $n }, { level: error, marks: $b }] } }
    - do: submit
      name: a5
      expect:
          shows: "true 2 [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] [answer] ⟦⟧ 1 1 1 0 1"
          diagnostics:
              - { level: error, marks: $b }
              - { level: error, marks: $n }
              - { level: error, marks: $n }
              - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole award, <boolean> or <when>"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "<award>$b = 1</award>"'
            - 'unexpected warning doenet-w0203 at "<award>$n + 0</award>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$n + 0</boolean>"'
            - 'unexpected warning doenet-w0203 at "<when>not ($b = 1)</when>"'
            - 'after step 9 (submit): shows'
            - 'after step 17 (submit): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "$n"'
            - 'after step 9 (submit): shows'
            - 'after step 17 (submit): shows'
```

```yaml case
principle: VALUES-1.3
name: a boolean input compared with a negated comparison that holds a type mix
doenetML: |
    <boolean name="b">true</boolean>
    <answer name="a"><booleanInput name="bi"/><award><when>$bi = not ($b = 1)</when></award></answer>
    <p>$a.creditAchieved</p>
expect:
    shows: "true [answer] ⟦⟧ 0"
    diagnostics:
        - { level: error, marks: $b }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { diagnostics: [{ level: error, marks: $b }] } }
    - do: submit
      name: a
      expect:
          shows: "true [answer] ⟦⟧ 1"
          diagnostics:
              - { level: error, marks: $b }
    - { do: setBoolean, name: bi, value: false, expect: { diagnostics: [{ level: error, marks: $b }] } }
    - do: submit
      name: a
      expect:
          shows: "true [answer] ⟦⟧ 0"
          diagnostics:
              - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311, #3565"
        reason: "a warning, with no error box; a boolean compared with logic in brackets is never equal; the warning marks the whole <when> (#3210)"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "<when>$bi = not ($b = 1)</when>"'
            - 'after step 2 (submit): shows'
            - 'after step 4 (submit): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'after step 2 (submit): shows'
            - 'after step 4 (submit): shows'
```

```yaml case
name: a boolean in a number test, a count, an operator, an interval, a matrix or a function is a type mix
doenetML: |
    <setup><boolean name="b">true</boolean><boolean name="f">false</boolean><function name="fn">$b x</function></setup>
    <p><isNumber>$b</isNumber>|<count>$b $f</count>|<max>$b 3</max>|<mean>$b 3</mean>|<interval>($f, $b)</interval>|<matrix><row>$b $f</row></matrix>|$fn.formula</p>
expect:
    shows: '⟦⟧ false ⟦⟧|2 ⟦⟧ ⟦⟧|\operatorname{max}(＿, 3) ⟦⟧|\frac{＿ + 3}{2} ⟦⟧|(＿, ＿) ⟦⟧ ⟦⟧|\begin{bmatrix} ＿ & ＿ \end{bmatrix} ⟦⟧ ⟦⟧|＿ x'
    diagnostics:
        - { level: error, marks: $b }
        - { level: error, marks: $b }
        - { level: error, marks: $b }
        - { level: error, marks: $b }
        - { level: error, marks: $b }
        - { level: error, marks: $b }
        - { level: error, marks: $b }
        - { level: error, marks: $f }
        - { level: error, marks: $f }
        - { level: error, marks: $f }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "$f"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "$f"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "$f"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "$f"'
```

```yaml case
name: an entry of a list of booleans in a math is a type mix, and a math input bound to one changes nothing
principle: INTERACTION-1.1
doenetML: <p name="q"><list name="bl" type="boolean">true false true</list></p><p name="p"><math>$bl[1]</math></p><mathInput name="i" bindValueTo="$bl[1]"/><mathInput name="free"/>
expect:
    showsOf: [{ name: q, shows: "true, false, true" }, { name: p, shows: "＿ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: "$bl[1]" }
        - { level: error, marks: "$bl[1]" }
steps:
    - do: typeMath
      name: i
      value: "0"
      expect:
          showsOf: [{ name: q, shows: "true, false, true" }]
          diagnostics:
              - { level: error, marks: "$bl[1]" }
              - { level: error, marks: "$bl[1]" }
    - do: typeMath
      name: free
      value: "5"
      expect:
          references: [{ ref: $free, value: 5 }]
          showsOf: [{ name: q, shows: "true, false, true" }]
          diagnostics:
              - { level: error, marks: "$bl[1]" }
              - { level: error, marks: "$bl[1]" }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$bl[1]"'
            - 'unexpected warning doenet-w0203 at "$bl[1]"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$bl[1]"'
            - 'unexpected warning doenet-w0203 at "$bl[1]"'
```

```yaml case
name: logic over a type mix has a blank in its place in a boolean; a hide holding one is read as not written, and a case whose condition holds one isn't shown
principle: VALUES-1.3
doenetML: |
    <setup><boolean name="b">true</boolean><number name="n">2</number></setup>
    <p><boolean>not ($b = 1)</boolean>|<boolean>not $n</boolean></p>
    <p hide="not ($b = 1)">x1</p><p hide="$b = 1">x2</p><p hide="not $n">x3</p><p hide="$n">x4</p>
    <conditionalContent><case condition="not ($b = 1)">A</case><else>B</else></conditionalContent>
expect:
    shows: "true ⟦⟧|true ⟦⟧ x1 ⟦⟧ x2 ⟦⟧ x3 ⟦⟧ x4 ⟦⟧ B ⟦⟧"
    diagnostics:
        - { level: error, marks: $b }
        - { level: error, marks: $n }
        - { level: error, marks: $b }
        - { level: error, marks: $b }
        - { level: error, marks: $n }
        - { level: error, marks: $n }
        - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole <boolean> or attribute"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "<boolean>not ($b = 1)</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>not $n</boolean>"'
            - 'unexpected warning doenet-w0203 at "hide=\"not ($b = 1)\""'
            - 'unexpected warning doenet-w0203 at "hide=\"$b = 1\""'
            - 'unexpected warning doenet-w0203 at "hide=\"not $n\""'
            - 'unexpected warning doenet-w0203 at "hide=\"$n\""'
            - 'unexpected warning doenet-w0203 at "condition=\"not ($b = 1)\""'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "$n"'
```

```yaml case
name: a number written where logic is wanted is a type mix, in a boolean, an attribute and a condition
doenetML: |
    <p><boolean>not 1</boolean>|<boolean>not 0</boolean>|<boolean>1 or true</boolean>|<boolean>1 and true</boolean>|<boolean>2</boolean></p>
    <p hide="not 1">x1</p><p hide="1">x2</p>
    <conditionalContent><case condition="1">A</case><else>B</else></conditionalContent>
    <answer name="a"><award><when>not 1</when></award></answer><p name="c">$a.creditAchieved</p>
expect:
    shows: "true ⟦⟧|true ⟦⟧|true ⟦⟧|false ⟦⟧|false ⟦⟧ x1 ⟦⟧ x2 ⟦⟧ B ⟦⟧ [answer] ⟦⟧ 0"
    diagnostics:
        - { level: error, marks: <boolean>not 1</boolean> }
        - { level: error, marks: <boolean>not 0</boolean> }
        - { level: error, marks: <boolean>1 or true</boolean> }
        - { level: error, marks: <boolean>1 and true</boolean> }
        - { level: error, marks: <boolean>2</boolean> }
        - { level: error, marks: 'hide="not 1"' }
        - { level: error, marks: 'hide="1"' }
        - { level: error, marks: 'condition="1"' }
        - { level: error, marks: <when>not 1</when> }
steps:
    - do: submit
      name: a
      expect:
          showsOf: [{ name: c, shows: "1" }]
          diagnostics:
              - { level: error, marks: <boolean>not 1</boolean> }
              - { level: error, marks: <boolean>not 0</boolean> }
              - { level: error, marks: <boolean>1 or true</boolean> }
              - { level: error, marks: <boolean>1 and true</boolean> }
              - { level: error, marks: <boolean>2</boolean> }
              - { level: error, marks: 'hide="not 1"' }
              - { level: error, marks: 'hide="1"' }
              - { level: error, marks: 'condition="1"' }
              - { level: error, marks: <when>not 1</when> }
expectedFailures:
    js:
        ref: "#3311, #5234"
        reason: "a warning, with no error box; a warning at hide and condition, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>not 1</boolean>"'
            - 'no error at "<boolean>not 0</boolean>"'
            - 'no error at "<boolean>1 or true</boolean>"'
            - 'no error at "<boolean>1 and true</boolean>"'
            - 'no error at "<boolean>2</boolean>"'
            - 'no error at "hide=\"not 1\""'
            - 'no error at "hide=\"1\""'
            - 'no error at "condition=\"1\""'
            - 'no error at "<when>not 1</when>"'
            - 'unexpected warning doenet-w0203 at "<boolean>not 1</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>not 0</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>1 or true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>1 and true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>2</boolean>"'
            - 'unexpected warning doenet-w0203 at "hide=\"not 1\""'
            - 'unexpected warning doenet-w0203 at "hide=\"1\""'
            - 'unexpected warning doenet-w0203 at "condition=\"1\""'
            - 'unexpected warning doenet-w0203 at "<when>not 1</when>"'
    cells:
        ref: "#3311, #5234"
        reason: "a warning, with no error box; a warning at hide and condition, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>not 1</boolean>"'
            - 'no error at "<boolean>not 0</boolean>"'
            - 'no error at "<boolean>1 or true</boolean>"'
            - 'no error at "<boolean>1 and true</boolean>"'
            - 'no error at "<boolean>2</boolean>"'
            - 'no error at "hide=\"not 1\""'
            - 'no error at "hide=\"1\""'
            - 'no error at "condition=\"1\""'
            - 'no error at "<when>not 1</when>"'
            - 'unexpected warning doenet-w0203 at "<boolean>not 1</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>not 0</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>1 or true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>1 and true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>2</boolean>"'
            - 'unexpected warning doenet-w0203 at "hide=\"not 1\""'
            - 'unexpected warning doenet-w0203 at "hide=\"1\""'
            - 'unexpected warning doenet-w0203 at "condition=\"1\""'
            - 'unexpected warning doenet-w0203 at "<when>not 1</when>"'
```

```yaml case
name: convertBoolean counts logic over a blank as 1 or 0, and a sum with the blank itself is a blank
principle: [VALUES-1.3, VALUES-2.3]
doenetML: |
    <mathInput name="mi"/><setup><boolean name="b">true</boolean></setup>
    <p><number convertBoolean>not ($mi = 1)</number>|<number convertBoolean>($mi = 1) + 1</number>|<number convertBoolean>($mi != 1) + $b</number>|<number convertBoolean>$mi + $b</number></p>
expect: { shows: "[] 1|1|2|＿" }
steps:
    - { do: typeMath, name: mi, value: "1", expect: { shows: "[1] 0|2|1|2" } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "the sum with a blank is NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: a boolean input is compared with a boolean that is false because of a type mix
principle: VALUES-1.3
doenetML: |
    <setup><boolean name="b">true</boolean><boolean name="c">$b = 1</boolean></setup>
    <answer name="a"><booleanInput name="bi"/><award><when>$bi = $c</when></award></answer>
    <p name="p">$a.creditAchieved</p>
expect:
    showsOf: [{ name: p, shows: "0" }]
    diagnostics: [{ level: error, marks: $b }]
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1" }], diagnostics: [{ level: error, marks: $b }] } }
    - { do: setBoolean, name: bi, value: true, expect: { diagnostics: [{ level: error, marks: $b }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0" }], diagnostics: [{ level: error, marks: $b }] } }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole <boolean>"
        fails:
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "<boolean name=\"c\">$b = 1</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
name: a text, a label or a text input is a type mix in a boolean, written there or by reference, and under logic
doenetML: |
    <setup><text name="t">true</text><label name="lb">true</label></setup><textInput name="ti" prefill="true"/>
    <p name="p"><boolean>$t and true</boolean>|<boolean><text>true</text></boolean>|<boolean>$ti</boolean>|<boolean>$lb</boolean>|<boolean>not ($t = true)</boolean></p>
expect:
    showsOf: [{ name: p, shows: "false ⟦⟧|false ⟦⟧|false ⟦⟧|false ⟦⟧|false" }]
    diagnostics:
        - { level: error, marks: $t }
        - { level: error, marks: <text>true</text> }
        - { level: error, marks: $ti }
        - { level: error, marks: $lb }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole <boolean>"
        fails:
            - 'after the load: p shows'
            - 'no error at "$t"'
            - 'no error at "<text>true</text>"'
            - 'no error at "$ti"'
            - 'no error at "$lb"'
            - 'unexpected warning doenet-w0203 at "<boolean>$t and true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean><text>true</text></boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$ti</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$lb</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$t"'
            - 'no error at "<text>true</text>"'
            - 'no error at "$ti"'
            - 'no error at "$lb"'
            - 'unexpected warning doenet-w0203 at "$t"'
            - 'unexpected warning doenet-w0203 at "<text>true</text>"'
            - 'unexpected warning doenet-w0203 at "$ti"'
            - 'unexpected warning doenet-w0203 at "$lb"'
```

```yaml case
name: a text in a when is a type mix, and earns nothing
doenetML: |
    <setup><text name="t">true</text></setup>
    <answer name="a"><mathInput name="mi"/><award><when>$t</when></award></answer>
    <answer name="b"><mathInput name="mj"/><award><when>$t = true</when></award></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved</p>
expect:
    showsOf: [{ name: p, shows: "0 0" }]
    diagnostics: [{ level: error, marks: $t }]
steps:
    - { do: typeMath, name: mi, value: "1", expect: { diagnostics: [{ level: error, marks: $t }] } }
    - { do: typeMath, name: mj, value: "1", expect: { diagnostics: [{ level: error, marks: $t }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: error, marks: $t }] } }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "0 1" }], diagnostics: [{ level: error, marks: $t }] } }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole <when>"
        fails:
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0203 at "<when>$t</when>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0203 at "$t"'
```

```yaml case
name: a comparison of a text input with a number, counted by convertBoolean, follows the input
doenetML: <textInput name="ti" prefill="7"/><p name="p"><number convertBoolean>$ti = 7</number></p>
expect: { showsOf: [{ name: p, shows: "1" }] }
steps:
    - { do: typeText, name: ti, value: "8", expect: { showsOf: [{ name: p, shows: "0" }] } }
```

```yaml case
name: a boolean input bound to a text or a number by bindValueTo is a type mix, an error, and is bound to nothing, so it keeps what is checked
principle: INTERACTION-1.1
doenetML: <setup><text name="t">true</text><number name="n">1</number></setup><booleanInput name="a" bindValueTo="$t"/><booleanInput name="b" bindValueTo="$n"/><booleanInput name="free"/><p>$t $n</p>
expect: { shows: "[false] ⟦⟧ [false] ⟦⟧ [false] true 1", diagnostics: [{ level: error, marks: $t }, { level: error, marks: $n }] }
steps:
    - { do: setBoolean, name: free, value: true, expect: { shows: "[false] ⟦⟧ [false] ⟦⟧ [true] true 1", diagnostics: [{ level: error, marks: $t }, { level: error, marks: $n }] } }
    - { do: setBoolean, name: a, value: true, expect: { shows: "[true] ⟦⟧ [false] ⟦⟧ [true] true 1", diagnostics: [{ level: error, marks: $t }, { level: error, marks: $n }] } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] ⟦⟧ [true] ⟦⟧ [true] true 1", diagnostics: [{ level: error, marks: $t }, { level: error, marks: $n }] } }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole attribute"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "bindValueTo=\"$t\""'
            - 'unexpected warning doenet-w0203 at "bindValueTo=\"$n\""'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (setBoolean): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$t"'
            - 'unexpected warning doenet-w0203 at "$n"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (setBoolean): shows'
```

```yaml case
name: a boolean in an expression of a number, an integer, a sum, a list of numbers or the maths of a repeat is a type mix, and so is a list of booleans in a math
doenetML: |
    <setup><boolean name="b">true</boolean><boolean name="f">false</boolean><list name="bl" type="boolean">true false</list></setup>
    <p name="p"><number>$b + 1</number>|<integer>$b + 5</integer>|<sum>$b 2</sum>|<list type="number">$f 3</list>|<math>$bl</math>|<isInteger>$b</isInteger></p>
    <p name="r"><repeat for="$bl" valueName="v"><math>$v + 1</math></repeat></p>
expect:
    showsOf:
        - { name: p, shows: '＿ ⟦⟧|＿ ⟦⟧|＿ + 2 ⟦⟧|＿, 3 ⟦⟧|＿ ⟦⟧|false ⟦⟧' }
        - { name: r, shows: '＿ + 1 ⟦⟧, ＿ + 1 ⟦⟧' }
    diagnostics:
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$f' }
        - { level: error, marks: '$bl' }
        - { level: error, marks: '$v' }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; a number computed from a blank is NaN"
        fails:
            - 'after the load: p shows'
            - 'after the load: r shows'
            - 'no error at "$b"'
            - 'no error at "$f"'
            - 'no error at "$bl"'
            - 'no error at "$v"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "$f"'
            - 'unexpected warning doenet-w0203 at "$bl"'
            - 'unexpected warning doenet-w0203 at "$v"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: r shows'
            - 'no error at "$b"'
            - 'no error at "$f"'
            - 'no error at "$bl"'
            - 'no error at "$v"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "$f"'
            - 'unexpected warning doenet-w0203 at "$bl"'
            - 'unexpected warning doenet-w0203 at "$v"'
```

```yaml case
name: a boolean in a point's coordinate, in its content, an attribute, a list of points or a polygon's vertices, is a type mix
doenetML: |
    <setup><boolean name="b">true</boolean></setup>
    <graph><point name="P">($b, 2)</point><point name="Q" x="$b" y="3"/><polygon name="pg" vertices="(1,2) ($b,1) (3,4)"/></graph>
    <p name="p"><point>$b</point>|<list type="point">(1,2) ($b, 1)</list>|<list type="point">(1,2) $b</list>|$pg.vertices[2]</p>
expect:
    showsOf:
        - { name: p, shows: '＿ ⟦⟧|(1,2), (＿,1) ⟦⟧|(1,2), ＿ ⟦⟧|(＿,1)' }
    renders: { P: { coords: [null, 2] }, Q: { coords: [0, 3] } }
    diagnostics:
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box; an attribute that is one is read as a blank, not as not written"
        fails:
            - 'after the load: p shows'
            - 'after the load: renders Q: coords'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box; an attribute that is one is read as a blank, not as not written"
        fails:
            - 'after the load: p shows'
            - 'after the load: renders Q: coords'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
name: a number in an `<and>`, an `<or>` or a `<not>`, or beside a boolean, is a type mix
doenetML: |
    <setup><boolean name="b">true</boolean><number name="n">2</number></setup>
    <p><and>$n $b</and>|<or>$n $b</or>|<not>$n</not>|<boolean>$b and $n</boolean>|<boolean>$b and $n = 2</boolean>|<boolean><text>true</text> = true</boolean></p>
expect:
    shows: 'false ⟦⟧|true ⟦⟧|true ⟦⟧|false ⟦⟧|true|true'
    diagnostics:
        - { level: error, marks: '$n' }
        - { level: error, marks: '$n' }
        - { level: error, marks: '$n' }
        - { level: error, marks: '$n' }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole tag or attribute"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$n"'
            - 'unexpected warning doenet-w0203 at "<not>$n</not>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$b and $n</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$n"'
```

```yaml case
name: a comparison of a boolean with a number, written there or by reference, is false, with an error at what is mixed, and what the message suggests works
principle: VALUES-1.3
doenetML: |
    <setup><boolean name="b">true</boolean><number name="n">1</number><boolean name="c">$b = 1</boolean><number name="nb" convertBoolean>$b</number></setup>
    <p name="p"><boolean>1 = true</boolean>|<boolean>$b + 1 = 2</boolean>|<boolean><number>1</number> = false</boolean>|<boolean><boolean>true</boolean> = 1</boolean>|<boolean>$b = 1 or true</boolean></p>
    <p name="c1">$c|<boolean extend="$c"/>|<boolean copy="$c"/>|<boolean>$c</boolean>|<boolean>not $c</boolean></p>
    <p name="q"><boolean><number convertBoolean>$b</number> = 1</boolean>|<boolean><number convertBoolean><boolean>true</boolean></number> = 1</boolean></p><p hide="$nb = 1">hidden</p>
expect:
    showsOf:
        - { name: p, shows: 'false ⟦⟧|false ⟦⟧|false ⟦⟧|false ⟦⟧|true ⟦⟧' }
        - { name: c1, shows: 'false|false|false|false|true' }
        - { name: q, shows: 'true|true' }
    diagnostics:
        - { level: error, marks: '$b' }
        - { level: error, marks: '<boolean>1 = true</boolean>' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '<number>1</number>' }
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '$b' }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole tag or attribute"
        fails:
            - 'after the load: p shows'
            - 'no error at "$b"'
            - 'no error at "<boolean>1 = true</boolean>"'
            - 'no error at "<number>1</number>"'
            - 'no error at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean name=\"c\">$b = 1</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>1 = true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$b + 1 = 2</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean><number>1</number> = false</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean><boolean>true</boolean> = 1</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$b = 1 or true</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$b"'
            - 'no error at "<boolean>1 = true</boolean>"'
            - 'no error at "<number>1</number>"'
            - 'no error at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "<boolean>1 = true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<number>1</number>"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
```

```yaml case
name: a tag written where it is a type mix is a blank there, in a group too, and keeps its value where a reference reads it
doenetML: |
    <p name="p"><math><boolean name="q">true</boolean> + 1</math>|<boolean><math name="w">3</math></boolean>|<boolean><number name="z">2</number> = true</boolean></p>
    <p name="g"><math><group><boolean name="h">true</boolean> <math>x</math></group></math>|<math><group><group><boolean>false</boolean> <math>y</math></group></group> + 1</math></p>
    <p name="r"><boolean>$q</boolean>|<math>$w</math>|<number>$z</number>|<boolean>$h</boolean></p>
    <p name="s"><math><number convertBoolean><boolean>true</boolean></number> + 1</math>|<boolean><math>3</math> != 0</boolean></p>
expect:
    showsOf:
        - { name: p, shows: '＿ + 1 ⟦⟧|false ⟦⟧|false ⟦⟧' }
        - { name: g, shows: '＿ x ⟦⟧|＿ y + 1 ⟦⟧' }
        - { name: r, shows: 'true|3|2|true' }
        - { name: s, shows: '1 + 1|true' }
    diagnostics:
        - { level: error, marks: '<boolean name="q">true</boolean>' }
        - { level: error, marks: '<math name="w">3</math>' }
        - { level: error, marks: '<number name="z">2</number>' }
        - { level: error, marks: '<boolean name="h">true</boolean>' }
        - { level: error, marks: '<boolean>false</boolean>' }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole tag or attribute"
        fails:
            - 'after the load: p shows'
            - 'after the load: g shows'
            - 'no error at "<boolean name=\"q\">true</boolean>"'
            - 'no error at "<math name=\"w\">3</math>"'
            - 'no error at "<number name=\"z\">2</number>"'
            - 'no error at "<boolean name=\"h\">true</boolean>"'
            - 'no error at "<boolean>false</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean name=\"q\">true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean><math name=\"w\">3</math></boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean><number name=\"z\">2</number> = true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean name=\"h\">true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>false</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: g shows'
            - 'no error at "<boolean name=\"q\">true</boolean>"'
            - 'no error at "<math name=\"w\">3</math>"'
            - 'no error at "<number name=\"z\">2</number>"'
            - 'no error at "<boolean name=\"h\">true</boolean>"'
            - 'no error at "<boolean>false</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean name=\"q\">true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<math name=\"w\">3</math>"'
            - 'unexpected warning doenet-w0203 at "<number name=\"z\">2</number>"'
            - 'unexpected warning doenet-w0203 at "<boolean name=\"h\">true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>false</boolean>"'
```

```yaml case
name: a list of booleans in a list of maths, and a list of maths, points or vectors in a boolean, are type mixes; an entry counted or compared, and two lists compared, are not
doenetML: |
    <setup><list name="bl" type="boolean">true false</list><list name="ml">1 0</list><list name="pl" type="point">(1,2) (3,4)</list><list name="pm" type="point">(1,2) (3,4)</list><list name="vl" type="vector">(1,2)</list></setup>
    <p name="p"><list type="math">$bl</list>|<boolean>$ml</boolean>|<boolean>$pl</boolean>|<boolean>$vl</boolean></p>
    <p name="q"><number convertBoolean>$bl[1]</number>|<boolean>$ml[1] != 0</boolean>|<boolean>$pl = $pm</boolean></p>
expect:
    showsOf:
        - { name: p, shows: '＿, ＿ ⟦⟧|false ⟦⟧|false ⟦⟧|false ⟦⟧' }
        - { name: q, shows: '1|true|true' }
    diagnostics:
        - { level: error, marks: '$bl' }
        - { level: error, marks: '$ml' }
        - { level: error, marks: '$pl' }
        - { level: error, marks: '$vl' }
expectedFailures:
    js:
        ref: "#3311, #3210, #4509"
        reason: "a warning, with no error box; a warning marks the whole boolean, and a list of booleans among the items is one blank entry"
        fails:
            - 'after the load: p shows'
            - 'no error at "$bl"'
            - 'no error at "$ml"'
            - 'no error at "$pl"'
            - 'no error at "$vl"'
            - 'unexpected warning doenet-w0203 at "$bl"'
            - 'unexpected warning doenet-w0203 at "<boolean>$ml</boolean>"'
            - 'unexpected warning doenet-w0203 at "$pl"'
            - 'unexpected warning doenet-w0203 at "$vl"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$bl"'
            - 'no error at "$ml"'
            - 'no error at "$pl"'
            - 'no error at "$vl"'
            - 'unexpected warning doenet-w0203 at "$bl"'
            - 'unexpected warning doenet-w0203 at "$ml"'
            - 'unexpected warning doenet-w0203 at "$pl"'
            - 'unexpected warning doenet-w0203 at "$vl"'
```

```yaml case
name: a math reached through conditionals and a group nested by reference is a type mix in a boolean, whichever case is shown
principle: REFERENCES-1.3
doenetML: |
    <booleanInput name="bi"/><setup><group name="g2"><math>x</math></group>
    <conditionalContent name="g1"><case condition="$bi">$g2</case><else>$g2</else></conditionalContent>
    <conditionalContent name="g0"><case condition="$bi">$g1</case><else>$g1</else></conditionalContent></setup>
    <p name="p"><boolean>$g0</boolean>|<math>$g0 + 1</math></p>
expect:
    showsOf:
        - { name: p, shows: 'false ⟦⟧|x + 1' }
    diagnostics: &d
        - { level: error, marks: '$g0' }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: p, shows: 'false ⟦⟧|x + 1' }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole tag or attribute"
        fails:
            - 'after the load: p shows'
            - 'no error at "$g0"'
            - 'unexpected warning doenet-w0203 at "<boolean>$g0</boolean>"'
            - 'after step 1 (setBoolean): p shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$g0"'
            - 'unexpected warning doenet-w0203 at "$g0"'
            - 'after step 1 (setBoolean): p shows'
```

```yaml case
name: a text ordered between two numbers never holds, and a text that is a number equals it
doenetML: |
    <setup><text name="t">2</text></setup><section name="s"/>
    <p name="p"><boolean>1 &lt; $t &lt;= 3</boolean>|<boolean>$s.sectionNumber = 1</boolean></p>
expect:
    showsOf:
        - { name: p, shows: 'false ⟦⟧|true' }
    diagnostics:
        - { level: error, marks: '$t' }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; a warning for each of the two relations, at the whole boolean"
        fails:
            - 'after the load: p shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0204 at "<boolean>1 &lt; $t &lt;= 3</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0204 at "$t"'
```

```yaml case
name: convertBoolean counts each boolean in the expression, a reference, a comparison, logic or a word, and follows an input
doenetML: |
    <booleanInput name="bi" prefill="true"/><setup><boolean name="b">$bi</boolean><number name="n">2</number></setup>
    <p name="p"><number convertBoolean>($n > 1) + $b</number>|<number convertBoolean>2$b</number>|<number convertBoolean>$b and not $b</number>|<number convertBoolean>($b and true) + 1</number>|<number convertBoolean>$b + 1 = 2</number>|<number convertBoolean>$b = true</number></p>
    <p name="q"><number convertBoolean>(1 &lt; 2) + 1</number>|<number convertBoolean>false + 2</number>|<number convertBoolean>$b + True</number>|<number convertBoolean>$b + t r u e</number></p>
expect: { showsOf: [{ name: p, shows: '2|2|0|2|1|1' }, { name: q, shows: '2|2|2|NaN' }] }
steps:
    - { do: setBoolean, name: bi, value: false, expect: { showsOf: [{ name: p, shows: '1|0|0|1|0|0' }, { name: q, shows: '2|2|1|NaN' }] } }
```

```yaml case
name: what is written on an extend or a copy is read as on the tag, a type mix or counted by a convertBoolean that is written there or copied
principle: [REFERENCES-1.5, COPIES-1.10]
doenetML: |
    <setup><boolean name="b">true</boolean><boolean name="f">false</boolean><number name="n">2</number><boolean name="c"/><number name="e"/><number name="k" convertBoolean/></setup>
    <p name="p">hello</p><p extend="$p" hide="$n"/><p extend="$p" hide="$b = 1"/><p extend="$p" hide="$n > 1"/>
    <graph><point name="P">(1,2)</point><point name="Q" copy="$P" x="$b"/><point name="R" extend="$P" x="$n + 1"/></graph>
    <p name="q"><boolean copy="$c">$n</boolean>|<boolean copy="$c">$n > 1</boolean></p>
    <p name="r"><number copy="$k">$b</number>|<number copy="$k">$f</number>|<number copy="$e" convertBoolean>$b</number>|<number copy="$e" convertBoolean="TRUE">$f</number>|<number copy="$e">$b</number>|<number copy="$k" convertBoolean="false">$b</number></p>
expect:
    shows: 'hello hello ⟦⟧ hello ⟦⟧ [graph] ⟦⟧ false ⟦⟧|true 1|0|1|0|＿ ⟦⟧|＿ ⟦⟧'
    renders: { Q: { coords: [1, 2] }, R: { coords: [3, 2] } }
    diagnostics:
        - { level: error, marks: '$n' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$n' }
        - { level: error, marks: '$b' }
        - { level: error, marks: '$b' }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box, at the whole tag or attribute; an attribute that is one is read as a blank, not as not written, and a number of a blank is NaN"
        fails:
            - 'after the load: shows'
            - 'after the load: renders Q: coords'
            - 'no error at "$n"'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "hide=\"$n\""'
            - 'unexpected warning doenet-w0203 at "hide=\"$b = 1\""'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "<boolean copy=\"$c\">$n</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box; an attribute that is one is read as a blank, not as not written"
        fails:
            - 'after the load: shows'
            - 'after the load: renders Q: coords'
            - 'no error at "$n"'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$n"'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
name: convertBoolean counts a membership, by its words or its symbol, as 1 or 0
doenetML: <setup><boolean name="b">true</boolean><number name="k">3</number></setup><p><number convertBoolean>$b elementof {1,2}</number>|<number convertBoolean>$b notelementof {1,2}</number>|<number convertBoolean>($k elementof {1,2}) + 1</number>|<number convertBoolean>($k ∉ {1,2}) + 1</number>|<number convertBoolean>$k ∈ {2,3}</number></p>
expect: { shows: "1|0|1|2|1" }
```

```yaml case
name: a number holding a boolean is a blank, in a paragraph, a text and a math that read it, and in its text
principle: [VALUES-1.2, VALUES-2.3]
doenetML: <setup><number name="n"><boolean>true</boolean></number></setup><p>$n|$n.text|<text>$n</text>|<math>$n</math></p>
expect: { shows: "⟦⟧ ＿|＿|＿|＿", diagnostics: [{ level: error, marks: <boolean>true</boolean> }] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
```

```yaml case
name: a literal number in an and, an or, a not, an xor, an iff or an implies is an error, with a blank there
principle: VALUES-1.3
doenetML: |
    <setup><boolean name="t">true</boolean><boolean name="n">false</boolean></setup>
    <p><and>1 $t</and>|<or>1 $n</or>|<not>1</not>|<xor>1 $t</xor>|<iff>1 $t</iff>|<implies>$t 1</implies></p>
expect:
    shows: "false ⟦⟧|false ⟦⟧|true ⟦⟧|true ⟦⟧|false ⟦⟧|false ⟦⟧"
    diagnostics:
        - { level: error, marks: <and>1 $t</and> }
        - { level: error, marks: <or>1 $n</or> }
        - { level: error, marks: <not>1</not> }
        - { level: error, marks: <xor>1 $t</xor> }
        - { level: error, marks: <iff>1 $t</iff> }
        - { level: error, marks: <implies>$t 1</implies> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<and>1 $t</and>"'
            - 'no error at "<or>1 $n</or>"'
            - 'no error at "<not>1</not>"'
            - 'no error at "<xor>1 $t</xor>"'
            - 'no error at "<iff>1 $t</iff>"'
            - 'no error at "<implies>$t 1</implies>"'
            - 'unexpected warning doenet-w0203 at "<and>1 $t</and>"'
            - 'unexpected warning doenet-w0203 at "<or>1 $n</or>"'
            - 'unexpected warning doenet-w0203 at "<not>1</not>"'
            - 'unexpected warning doenet-w0203 at "<xor>1 $t</xor>"'
            - 'unexpected warning doenet-w0203 at "<iff>1 $t</iff>"'
            - 'unexpected warning doenet-w0203 at "<implies>$t 1</implies>"'
    cells:
        ref: "#3311, #5596"
        reason: "no error, and no error box; a number counts as true, with no warning"
        fails:
            - 'after the load: shows'
            - 'no error at "<and>1 $t</and>"'
            - 'no error at "<or>1 $n</or>"'
            - 'no error at "<not>1</not>"'
            - 'no error at "<xor>1 $t</xor>"'
            - 'no error at "<iff>1 $t</iff>"'
            - 'no error at "<implies>$t 1</implies>"'
```

---

## What a value tag reads from what is written

### VALUES-1.6: the operator words and tests in a `<boolean>` are keywords, in any case

**Rule.** In a `<boolean>`, the operator words (`and`, `or`, `not`, …) and the tests
`isblank()`, `isnumber()` and `isinteger()` are keywords, as `true` and `false` are (VALUES-1.4):
they are read in any case. `true AND true` is
`true`, and `isBlank($x)`, spelled as the tag `<isBlank>` is, is `isblank($x)`.

**Examples.**
| Written | Result |
|---|---|
| `<p><boolean>true AND true</boolean> <boolean>true Or false</boolean> <boolean>NOT false</boolean></p>` | shows `true true true` |
| `<mathInput name="x"/><p><boolean>isBlank($x)</boolean></p>` | shows `[] true` |
| `<p><boolean>isNumber(3)</boolean> <boolean>IsInteger(3)</boolean></p>` | shows `true true` |

**Exceptions.** A name (a tag, an attribute, a property, a component's `name`) is matched exactly:
NAMES-1.1.

**Why.** Authors write these words as English; a keyword that worked only in lower case would fail
silently, since `AND` would be read as a product of symbols.

**Related.** VALUES-1.4, NAMES-1.1, ATTRIBUTES-1.1.

**Status.** Known violations: #1326 (an operator word or a test written in another case is read
as a product of symbols: `true AND true` is `false`, silently, and `isBlank($x)` is `false`, with
a warning that misreads it).

**Cases.**

```yaml case
name: the operator words are read in any case
doenetML: <p><boolean>true AND true</boolean> <boolean>true Or false</boolean> <boolean>NOT false</boolean></p>
expect: { shows: true true true }
expectedFailures:
    js:
        ref: "#1326"
        reason: "all three are false, silently"
        fails:
            - "after the load: shows"
```

```yaml case
name: isBlank() is isblank()
doenetML: <mathInput name="x"/><p><boolean>isBlank($x)</boolean></p>
expect: { shows: "[] true" }
expectedFailures:
    js:
        ref: "#1326"
        reason: "false, with a warning (w0203) that reads it as a product"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0203 at "<boolean>isBlank($x)</boolean>"'
```

```yaml case
name: isNumber() and IsInteger() are the tests
doenetML: <p><boolean>isNumber(3)</boolean> <boolean>IsInteger(3)</boolean></p>
expect: { shows: true true }
expectedFailures:
    js:
        ref: "#1326"
        reason: "both false, with warnings (w0203) that read them as products"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0203 at "<boolean>isNumber(3)</boolean>"'
            - 'after the load: unexpected warning doenet-w0203 at "<boolean>IsInteger(3)</boolean>"'
```

### VALUES-2.8: a `<number>` reads text as a `<math>` does

**Rule.** A `<number>` reads what is written in it, and a text it reads, as a `<math>` reads it,
and takes the numeric value: `1/2` is 0.5 and `pi` is π. There are no other number spellings:
`0x10` and `0b101` aren't numbers, and `1E3` is a number only with `parseScientificNotation`, as
in a `<math>`. A value that isn't a number is `NaN` (VALUES-1.1), with no diagnostic, whether it
is written in the `<number>` or is a text it reads, as `<number>$t</number>` reads a text or a text
input `t` holding `xy`.

**Examples.**
| Written | Result |
|---|---|
| `<p><number>1/2</number> <number>pi</number></p>` | shows `0.5 3.14` |
| `<p><number>0x10</number> <number>0b101</number> <number>1E3</number></p>` | shows `NaN NaN NaN` |
| `<p><number parseScientificNotation>1E3</number></p>` | shows `1000` |
| `<text name="t">hello</text><p><number>$t</number> <number><text>xy</text></number></p>` | shows `hello NaN NaN`, with no diagnostic |

**Why.** One type, one reading: what a `<number>` holds is the number the same text would be in a
`<math>`.

**Exceptions.** A `<number>` made from a text by `extend`: REFERENCES-2.2.

**Related.** VALUES-1.1, TYPES-1.1, ATTRIBUTES-1.1.

**Status.** Known violations: #1849 (`<number>` reads JavaScript number literals, so `0x10` is 16
and `1E3` is 1000, and takes no `parseScientificNotation`); #4365 (the JavaScript core gives an info
at a `<number>` reading a text that isn't a number).

**Cases.**

```yaml case
name: a number reads text as math does
doenetML: <p><number>1/2</number> <number>pi</number></p>
expect: { shows: 0.5 3.14 }
```

```yaml case
name: a number reads a text, written in it or a reference, as math does
doenetML: <text name="t">1/2</text><p><number><text>4/2</text></number> <number>$t</number> <number><text>pi</text></number></p>
expect: { shows: 1/2 2 0.5 3.14 }
```

```yaml case
name: a number reading a text that isn't a number is NaN, with no diagnostic
doenetML: <text name="t">hello</text><p><number>$t</number> <number><text>xy</text></number></p>
expect: { shows: hello NaN NaN }
expectedFailures:
    js:
        ref: "#4365"
        reason: "NaN, with an info i0053 at each <number>"
        fails:
            - 'after the load: unexpected info doenet-i0053 at "<number>$t</number>"'
            - 'after the load: unexpected info doenet-i0053 at "<number><text>xy</text></number>"'
```

```yaml case
name: a number has no JavaScript literals
doenetML: <p><number>0x10</number> <number>0b101</number> <number>1E3</number></p>
expect: { shows: NaN NaN NaN }
expectedFailures:
    js:
        ref: "#1849"
        reason: "shows 16 5 1000"
        fails:
            - "after the load: shows"
```

```yaml case
name: a number reads scientific notation only when asked
doenetML: <p><number parseScientificNotation>1E3</number></p>
expect: { shows: "1000" }
expectedFailures:
    js:
        ref: "#1849"
        reason: "parseScientificNotation is an invalid attribute on <number> (e0004)"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "parseScientificNotation"'
```

```yaml case
name: a number follows a text input it reads, NaN while that is no number, beside other content too, with no diagnostic
doenetML: <textInput name="ti" prefill="hello"/><p name="p"><number>$ti</number>|<number>$ti + 1</number>|<number><text>5</text></number></p>
expect: { showsOf: [{ name: p, shows: "NaN|NaN|5" }] }
steps:
    - { do: typeText, name: ti, value: "7", expect: { showsOf: [{ name: p, shows: "7|8|5" }] } }
expectedFailures:
    js:
        ref: "#4365"
        reason: "an info at the number that reads the text alone"
        fails:
            - 'after the load: unexpected info doenet-i0053 at "<number>$ti</number>"'
```

### VALUES-2.9: `<isNumber>` and `isnumber()` read the expression as written

**Rule.** `<isNumber>` and the test `isnumber()` say whether the expression, as written, is a
number; neither simplifies it first. `x - x` is not a number; `2 + 3` is.

**Examples.**
| Written | Result |
|---|---|
| `<isNumber name="a">x-x</isNumber><isNumber name="b">2+3</isNumber><p>$a.value $b.value</p>` | shows `false true false true` |
| `<p><boolean>isnumber(x-x)</boolean> <boolean>isnumber(2+3)</boolean></p>` | shows `false true` |

**Why.** The tag and the test are two spellings of one question, so they must agree.

**Related.** VALUES-1.6, VALUES-2.5.

**Status.** Known violations: #1797 (`isnumber()` simplifies first, so `isnumber(x-x)` is `true`).

**Cases.**

```yaml case
name: isNumber reads the expression as written
doenetML: <isNumber name="a">x-x</isNumber><isNumber name="b">2+3</isNumber><p>$a.value $b.value</p>
expect: { shows: false true false true }
```

```yaml case
name: isnumber() reads the expression as written
doenetML: <p><boolean>isnumber(x-x)</boolean> <boolean>isnumber(2+3)</boolean></p>
expect: { shows: false true }
expectedFailures:
    js:
        ref: "#1797"
        reason: "isnumber(x-x) is true: it simplifies first"
        fails:
            - "after the load: shows"
```

### VALUES-2.10: a text's runs of spaces are one space, at its ends too

**Rule.** The value of a `<text>` is what it shows: each run of spaces and line breaks written in it
is one space, a run at its start or its end included, where the space is part of the value. A text
written with no space at an end has none there. Its properties and a reference to it read that
value. Spaces that meet where a text holds another are one space too: with
`<text name="t">hello </text>`, `<text>$t there</text>` is `hello there`. Comparing two texts ignores
the spaces at their ends.

**Examples.**

| Written | Result |
|---|---|
| `<text name="t">  a   b  </text><p>$t.numCharacters</p>` | shows ` a b 5` |
| `<text name="t">Total:   </text><number name="n">3</number><p>$t$n</p>` | the paragraph shows `Total: 3` |
| `<text name="t">  a   b  </text><text name="u">a b</text><p><boolean>$t = $u</boolean></p>` | shows ` a b a b true` |

A text of only spaces is one space, a text in a list keeps its end spaces as one each, and so do an
input's `prefill` and what a `<textInput>` bound to a `<text>` holds. An attribute that takes one word
from a text (`labelPosition="$t"`) ignores the spaces at the text's ends.

**Exceptions.** This is of what an author writes: the spaces a reader types into a `<textInput>` are
kept in its value, since they are what was typed (#3624). The entries of a list written as text are
split, and the spaces around them dropped, by LISTS-1.6, and those of `$t.list` by `text.list`.

**Why.** A reader sees one space where the layout of the DoenetML put several, and one between
`Total: ` and the number after it; the value agrees with both. Whether two texts are the same words
doesn't depend on the spaces around them.

**Related.** VALUES-2.4, VALUES-1.1, LISTS-1.6.

**Status.** Known violations: #21 (a text keeps every space written, in its value on both cores: on
the JavaScript core `$t.numCharacters` is 9, and on the cells core a comparison reads the spaces).

**Cases.**

```yaml case
name: a text's value has one space for each run of them, at its ends too
doenetML: <text name="t">  a   b  </text><p>$t.numCharacters</p>
expect:
    shows: a b 5
    references:
        - { ref: $t, value: " a b " }
expectedFailures:
    js:
        ref: "#21"
        reason: "the value keeps every space, so numCharacters is 9"
        fails:
            - "after the load: shows"
            - "after the load: $t is"
    cells:
        ref: "#21"
        reason: "the value keeps every space, and numCharacters is 3, that of the trimmed text"
        fails:
            - "after the load: shows"
            - "after the load: $t is"
```

```yaml case
name: the space at the end of a text stays between it and the number written after it
doenetML: |
    <text name="t">Total:   </text><number name="n">3</number><p name="p">$t$n</p>
expect:
    showsOf: [{ name: p, shows: "Total: 3" }]
    references: [{ ref: $t, value: "Total: " }]
expectedFailures:
    js:
        ref: "#21"
        reason: "the value keeps every space written"
        fails:
            - "after the load: $t is"
    cells:
        ref: "#21"
        reason: "the value keeps every space written"
        fails:
            - "after the load: $t is"
```

```yaml case
name: a comparison of two texts ignores the spaces at their ends
doenetML: <text name="t">  a   b  </text><text name="u">a b</text><p><boolean>$t = $u</boolean></p>
expect: { shows: a b a b true }
```

```yaml case
name: a text's runs of spaces and line breaks are one space, one kept at an end that has any and none added at one that has none
doenetML: |
    <text name="t">a   b
       c  </text>
expect:
    shows: a b c
    references:
        - { ref: $t, value: "a b c " }
expectedFailures:
    js:
        ref: "#21"
        reason: "the value keeps every space and line break written"
        fails:
            - "after the load: $t is"
    cells:
        ref: "#21"
        reason: "the value keeps every space and line break written"
        fails:
            - "after the load: $t is"
```

```yaml case
name: spaces that meet where a text holds another are one space
doenetML: |
    <p name="p">[<text name="t">hello </text>][<text name="u">$t there</text>][<text><text>a </text> <text> b</text></text>][<text> $t </text>]</p>
expect: { references: [{ ref: $u, value: "hello there" }] }
expectedFailures:
    js:
        ref: "#21"
        reason: "both spaces are kept"
        fails:
            - 'after the load: $u is'
    cells:
        ref: "#21"
        reason: "both spaces are kept"
        fails:
            - 'after the load: $u is'
```

```yaml case
name: a text of only spaces, a text in a list, a prefill and a text input bound to a text keep one space at an end that has any
doenetML: |
    <text name="s">   </text><list name="l" type="text"><text>  a  </text><text>b</text></list><textInput name="ti" prefill="  a  b "/><text name="t">  c  </text><textInput name="tj" bindValueTo="$t"/>
    <p name="p">[$s][$l[1]][$ti][$tj]</p>
expect: { references: [{ ref: $s, value: " " }, { ref: "$l[1]", value: " a " }, { ref: $ti, value: " a b " }, { ref: $tj, value: " c " }] }
expectedFailures:
    js:
        ref: "#21"
        reason: "every space is kept"
        fails:
            - 'after the load: $s is'
            - 'after the load: $l[1] is'
            - 'after the load: $ti is'
            - 'after the load: $tj is'
    cells:
        ref: "#21"
        reason: "every space is kept, and a text of only spaces is empty"
        fails:
            - 'after the load: $s is'
            - 'after the load: $l[1] is'
            - 'after the load: $ti is'
            - 'after the load: $tj is'
```

```yaml case
name: an attribute that takes one word from a text ignores the spaces at its ends
doenetML: |
    <text name="t"> upperLeft </text><graph><point name="P" labelPosition="$t">(1,2)<label>a</label></point></graph>
expect: { renders: { P: { labelPosition: upperleft } } }
expectedFailures:
    cells:
        ref: "#21"
        reason: "the spaces are part of the word, so the position isn't read"
        fails:
            - 'after the load: renders P: labelPosition'
```

## Math operators

### VALUES-2.11: a math operator is a number or an expression, as `forceSymbolic`, `simplify` and `forceNumeric` say

**Rule.** A `<sum>`, `<product>`, `<mean>`, `<variance>`, `<standardDeviation>`, `<min>`, `<max>`
or `<mod>` of numbers is a number. An item with no numerical value makes it an expression of its
items, as written: `x x+y` sums to `x + x + y`, and a variance or standard deviation is its formula
over the items. So does an exact item (`6/2`), except in a `<min>` or `<max>`, which compare exact
values (min.value, max.value): the sum of `6/2 17 1` is `6/2 + 17 + 1`, its mean `(6/2 + 17 + 1)/3`.
Three attributes change that, and `isNumber` follows the result (math.number):

- `forceSymbolic` keeps the result an expression of the items, unsimplified, even when they are
  numbers: `3 + 17 + 1`, `min(3, 17, 1)`, `mod(17, 3)`.
- `simplify` simplifies the result as a `<math>`'s `simplify` does: the items `x x+y x+y+z` sum to
  `3 x + 2 y + z`; exact items give the value as that leaves it (`forceSymbolic simplify` too),
  `21` for a sum but `152/3` for a population variance and `2 sqrt(19)` for a standard deviation;
  and what a math can't simplify stays (`min(x, x + y, x + y + z)`).
- `forceNumeric` gives a number: exact items are evaluated, and an item with no numerical value
  makes it `NaN`.

A `<count>` is a number whatever these say: it counts its items (count.items).

**Examples.**
| Written | Result |
|---|---|
| `<p><sum forceSymbolic>3 17 1</sum> <min forceSymbolic>3 17 1</min> <sum forceSymbolic simplify>3 17 1</sum></p>` | shows `3 + 17 + 1 \operatorname{min}( 3, 17, 1 ) 21` |
| `<p><sum simplify>x x+y x+y+z</sum> <mean simplify><math>6/2</math> 17 1</mean></p>` | shows `3 x + 2 y + z 7` |
| `<p><sum forceNumeric>x 1</sum> <mean forceNumeric><math>6/2</math> 17 1</mean></p>` | shows `NaN 7` |
| `<p><mean><math>6/2</math> 17 1</mean> <count forceSymbolic>3 17 1</count></p>` | shows `\frac{\frac{6}{2} + 17 + 1}{3} 3` |

**Exceptions.** A `<min>` or `<max>` of exact values: min.value, max.value. A blank among the
items: VALUES-2.3. A `<median>`, `<gcd>` and `<lcm>` take these attributes too, and aren't stated
here.

**Why.** The operators are one family to an author: each attribute means the same on each of
them as on a `<math>`.

**Related.** VALUES-2.3, LISTS-2.5.

**Status.** Holds. Known violations: #4236 (a `<min>` or `<max>` of exact values is left
unevaluated).

**Cases.**

```yaml case
name: the examples
doenetML: |
    <p name="a"><sum forceSymbolic>3 17 1</sum> <min forceSymbolic>3 17 1</min> <sum forceSymbolic simplify>3 17 1</sum></p>
    <p name="b"><sum simplify>x x+y x+y+z</sum> <mean simplify><math>6/2</math> 17 1</mean></p>
    <p name="c"><sum forceNumeric>x 1</sum> <mean forceNumeric><math>6/2</math> 17 1</mean></p>
    <p name="d"><mean><math>6/2</math> 17 1</mean> <count forceSymbolic>3 17 1</count></p>
expect:
    showsOf:
        - { name: a, shows: "3 + 17 + 1 \\operatorname{min}( 3, 17, 1 ) 21" }
        - { name: b, shows: "3 x + 2 y + z 7" }
        - { name: c, shows: "NaN 7" }
        - { name: d, shows: "\\frac{\\frac{6}{2} + 17 + 1}{3} 3" }
```

```yaml case
name: forceSymbolic keeps the result an expression of the items, and a count a number
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number><math name="m">3</math><math name="q">6/2</math><number name="s">17</number><number name="t">3</number><math name="u">3</math><math name="w">6/2</math></setup>
    <p name="psum"><sum name="fsum" forceSymbolic>3 17 1</sum>|<sum forceSymbolic><math>3</math><number>17</number><number>5-4</number></sum>|<sum forceSymbolic>$a $b $c</sum>|<sum forceSymbolic>$m $b $c</sum>|<sum name="gsum" forceSymbolic simplify>3 17 1</sum>|<sum forceSymbolic simplify>$m $b $c</sum>|<sum name="nsum">$m $b $c</sum>|<sum forceSymbolic><list type="number">3 17 5-4</list></sum>|<sum forceSymbolic simplify><math>3</math><list type="number">17 5-4</list></sum></p>
    <p name="pproduct"><product name="fproduct" forceSymbolic>3 17 1</product>|<product forceSymbolic><math>3</math><number>17</number><number>5-4</number></product>|<product forceSymbolic>$a $b $c</product>|<product forceSymbolic>$m $b $c</product>|<product name="gproduct" forceSymbolic simplify>3 17 1</product>|<product forceSymbolic simplify>$m $b $c</product>|<product name="nproduct">$m $b $c</product>|<product forceSymbolic><list type="number">3 17 5-4</list></product>|<product forceSymbolic simplify><math>3</math><list type="number">17 5-4</list></product></p>
    <p name="pmean"><mean name="fmean" forceSymbolic>3 17 1</mean>|<mean forceSymbolic><math>3</math><number>17</number><number>5-4</number></mean>|<mean forceSymbolic>$a $b $c</mean>|<mean forceSymbolic>$m $b $c</mean>|<mean name="gmean" forceSymbolic simplify>3 17 1</mean>|<mean forceSymbolic simplify>$m $b $c</mean>|<mean name="nmean">$m $b $c</mean></p>
    <p name="pvariance"><variance name="fvariance" forceSymbolic>3 17 1</variance>|<variance forceSymbolic><math>3</math><number>17</number><number>5-4</number></variance>|<variance forceSymbolic>$a $b $c</variance>|<variance forceSymbolic>$m $b $c</variance>|<variance name="gvariance" forceSymbolic simplify>3 17 1</variance>|<variance forceSymbolic simplify>$m $b $c</variance>|<variance name="nvariance">$m $b $c</variance></p>
    <p name="pvariancep"><variance population name="fvariancep" forceSymbolic>3 17 1</variance>|<variance population forceSymbolic><math>3</math><number>17</number><number>5-4</number></variance>|<variance population forceSymbolic>$a $b $c</variance>|<variance population forceSymbolic>$m $b $c</variance>|<variance population name="gvariancep" forceSymbolic simplify>3 17 1</variance>|<variance population forceSymbolic simplify>$m $b $c</variance>|<variance population name="nvariancep">$m $b $c</variance>|<variance population name="hvariancep" forceSymbolic simplify>4 16 1</variance></p>
    <p name="psd"><standardDeviation name="fsd" forceSymbolic>3 17 1</standardDeviation>|<standardDeviation forceSymbolic><math>3</math><number>17</number><number>5-4</number></standardDeviation>|<standardDeviation forceSymbolic>$a $b $c</standardDeviation>|<standardDeviation forceSymbolic>$m $b $c</standardDeviation>|<standardDeviation name="gsd" forceSymbolic simplify>3 17 1</standardDeviation>|<standardDeviation forceSymbolic simplify>$m $b $c</standardDeviation>|<standardDeviation name="nsd">$m $b $c</standardDeviation></p>
    <p name="psdp"><standardDeviation population name="fsdp" forceSymbolic>3 17 1</standardDeviation>|<standardDeviation population forceSymbolic><math>3</math><number>17</number><number>5-4</number></standardDeviation>|<standardDeviation population forceSymbolic>$a $b $c</standardDeviation>|<standardDeviation population forceSymbolic>$m $b $c</standardDeviation>|<standardDeviation population name="gsdp" forceSymbolic simplify>3 17 1</standardDeviation>|<standardDeviation population forceSymbolic simplify>$m $b $c</standardDeviation>|<standardDeviation population name="nsdp">$m $b $c</standardDeviation></p>
    <p name="pmin"><min name="fmin" forceSymbolic>3 17 1</min>|<min forceSymbolic><math>3</math><number>17</number><number>5-4</number></min>|<min forceSymbolic>$a $b $c</min>|<min forceSymbolic>$m $b $c</min>|<min name="gmin" forceSymbolic simplify>3 17 1</min>|<min forceSymbolic simplify>$m $b $c</min>|<min name="nmin">$m $b $c</min></p>
    <p name="pmax"><max name="fmax" forceSymbolic>3 17 1</max>|<max forceSymbolic><math>3</math><number>17</number><number>5-4</number></max>|<max forceSymbolic>$a $b $c</max>|<max forceSymbolic>$m $b $c</max>|<max name="gmax" forceSymbolic simplify>3 17 1</max>|<max forceSymbolic simplify>$m $b $c</max>|<max name="nmax">$m $b $c</max></p>
    <p name="pmod"><mod name="fmod" forceSymbolic>17 3</mod>|<mod forceSymbolic><number>17</number><math>3</math></mod>|<mod forceSymbolic>$s $t</mod>|<mod forceSymbolic>$s $u</mod>|<mod name="gmod" forceSymbolic simplify>17 3</mod>|<mod forceSymbolic simplify>$s $u</mod>|<mod name="nmod">$s $u</mod></p>
    <p name="pcount"><count name="fcount" forceSymbolic>3 17 1</count>|<count name="gcount" forceSymbolic simplify>x x+y x+y+z</count></p>
expect:
    showsOf:
        - { name: psum, shows: "3 + 17 + 1|3 + 17 + 1|3 + 17 + 1|3 + 17 + 1|21|21|21|3 + 17 + 1|21" }
        - { name: pproduct, shows: "3 17 1|3 17 1|3 17 1|3 17 1|51|51|51|3 17 1|51" }
        - { name: pmean, shows: "\\frac{3 + 17 + 1}{3}|\\frac{3 + 17 + 1}{3}|\\frac{3 + 17 + 1}{3}|\\frac{3 + 17 + 1}{3}|7|7|7" }
        - { name: pvariance, shows: "\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{2}|\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{2}|\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{2}|\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{2}|76|76|76" }
        - { name: pvariancep, shows: "\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{3}|\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{3}|\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{3}|\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{3}|\\frac{152}{3}|\\frac{152}{3}|50.67|42" }
        - { name: psd, shows: "\\sqrt{\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{2}}|\\sqrt{\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{2}}|\\sqrt{\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{2}}|\\sqrt{\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{2}}|2 \\sqrt{19}|2 \\sqrt{19}|8.72" }
        - { name: psdp, shows: "\\sqrt{\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{3}}|\\sqrt{\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{3}}|\\sqrt{\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{3}}|\\sqrt{\\frac{3^{2} + 17^{2} + 1^{2} - \\frac{(3 + 17 + 1)^{2}}{3}}{3}}|2 \\sqrt{\\frac{38}{3}}|2 \\sqrt{\\frac{38}{3}}|7.12" }
        - { name: pmin, shows: "\\operatorname{min}( 3, 17, 1 )|\\operatorname{min}( 3, 17, 1 )|\\operatorname{min}( 3, 17, 1 )|\\operatorname{min}( 3, 17, 1 )|1|1|1" }
        - { name: pmax, shows: "\\operatorname{max}( 3, 17, 1 )|\\operatorname{max}( 3, 17, 1 )|\\operatorname{max}( 3, 17, 1 )|\\operatorname{max}( 3, 17, 1 )|17|17|17" }
        - { name: pmod, shows: "\\operatorname{mod}( 17, 3 )|\\operatorname{mod}( 17, 3 )|\\operatorname{mod}( 17, 3 )|\\operatorname{mod}( 17, 3 )|2|2|2" }
        - { name: pcount, shows: "3|3" }
    references:
        - { ref: $fsum.isNumber, value: false }
        - { ref: $gsum.isNumber, value: true }
        - { ref: $nsum.isNumber, value: true }
        - { ref: $fproduct.isNumber, value: false }
        - { ref: $gproduct.isNumber, value: true }
        - { ref: $nproduct.isNumber, value: true }
        - { ref: $fmean.isNumber, value: false }
        - { ref: $gmean.isNumber, value: true }
        - { ref: $nmean.isNumber, value: true }
        - { ref: $fvariance.isNumber, value: false }
        - { ref: $gvariance.isNumber, value: true }
        - { ref: $nvariance.isNumber, value: true }
        - { ref: $fvariancep.isNumber, value: false }
        - { ref: $gvariancep.isNumber, value: false }
        - { ref: $nvariancep.isNumber, value: true }
        - { ref: $fsd.isNumber, value: false }
        - { ref: $gsd.isNumber, value: false }
        - { ref: $nsd.isNumber, value: true }
        - { ref: $fsdp.isNumber, value: false }
        - { ref: $gsdp.isNumber, value: false }
        - { ref: $nsdp.isNumber, value: true }
        - { ref: $fmin.isNumber, value: false }
        - { ref: $gmin.isNumber, value: true }
        - { ref: $nmin.isNumber, value: true }
        - { ref: $fmax.isNumber, value: false }
        - { ref: $gmax.isNumber, value: true }
        - { ref: $nmax.isNumber, value: true }
        - { ref: $fmod.isNumber, value: false }
        - { ref: $gmod.isNumber, value: true }
        - { ref: $nmod.isNumber, value: true }
        - { ref: $hvariancep.isNumber, value: true }
        - { ref: $fcount.isNumber, value: true }
        - { ref: $gcount.isNumber, value: true }
```

```yaml case
name: simplify simplifies the result as a math's simplify does, and a count stays a number
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number><math name="m">3</math><math name="q">6/2</math><number name="s">17</number><number name="t">3</number><math name="u">3</math><math name="w">6/2</math></setup>
    <p name="psum"><sum name="ssum" simplify>x x+y x+y+z</sum>|<sum simplify><math>x</math><math>x+y</math><math>x+y+z</math></sum>|<sum name="tsum" simplify><math>6/2</math><number>17</number><number>5-4</number></sum>|<sum simplify>6/2 17 5-4</sum>|<sum simplify>$q $b $c</sum>|<sum simplify><list type="math">x x+y x+y+z</list></sum>|<sum simplify><math>6/2</math><list type="number">17 5-4</list></sum></p>
    <p name="pproduct"><product name="sproduct" simplify>x x+y x+y+z</product>|<product simplify><math>x</math><math>x+y</math><math>x+y+z</math></product>|<product name="tproduct" simplify><math>6/2</math><number>17</number><number>5-4</number></product>|<product simplify>6/2 17 5-4</product>|<product simplify>$q $b $c</product>|<product simplify><list type="math">x x+y x+y+z</list></product>|<product simplify><math>6/2</math><list type="number">17 5-4</list></product></p>
    <p name="pmean"><mean name="smean" simplify>x x+y x+y+z</mean>|<mean simplify><math>x</math><math>x+y</math><math>x+y+z</math></mean>|<mean name="tmean" simplify><math>6/2</math><number>17</number><number>5-4</number></mean>|<mean simplify>6/2 17 5-4</mean>|<mean simplify>$q $b $c</mean></p>
    <p name="pvariance"><variance name="svariance" simplify>x x+y x+y+z</variance>|<variance simplify><math>x</math><math>x+y</math><math>x+y+z</math></variance>|<variance name="tvariance" simplify><math>6/2</math><number>17</number><number>5-4</number></variance>|<variance simplify>6/2 17 5-4</variance>|<variance simplify>$q $b $c</variance></p>
    <p name="pvariancep"><variance population name="svariancep" simplify>x x+y x+y+z</variance>|<variance population simplify><math>x</math><math>x+y</math><math>x+y+z</math></variance>|<variance population name="tvariancep" simplify><math>6/2</math><number>17</number><number>5-4</number></variance>|<variance population simplify>6/2 17 5-4</variance>|<variance population simplify>$q $b $c</variance>|<variance population name="rvariancep" simplify><math>8/2</math><number>16</number><number>5-4</number></variance></p>
    <p name="psd"><standardDeviation name="ssd" simplify>x x+y x+y+z</standardDeviation>|<standardDeviation simplify><math>x</math><math>x+y</math><math>x+y+z</math></standardDeviation>|<standardDeviation name="tsd" simplify><math>6/2</math><number>17</number><number>5-4</number></standardDeviation>|<standardDeviation simplify>6/2 17 5-4</standardDeviation>|<standardDeviation simplify>$q $b $c</standardDeviation></p>
    <p name="psdp"><standardDeviation population name="ssdp" simplify>x x+y x+y+z</standardDeviation>|<standardDeviation population simplify><math>x</math><math>x+y</math><math>x+y+z</math></standardDeviation>|<standardDeviation population name="tsdp" simplify><math>6/2</math><number>17</number><number>5-4</number></standardDeviation>|<standardDeviation population simplify>6/2 17 5-4</standardDeviation>|<standardDeviation population simplify>$q $b $c</standardDeviation></p>
    <p name="pmin"><min name="smin" simplify>x x+y x+y+z</min>|<min simplify><math>x</math><math>x+y</math><math>x+y+z</math></min>|<min name="tmin" simplify><math>6/2</math><number>17</number><number>5-4</number></min>|<min simplify>6/2 17 5-4</min>|<min simplify>$q $b $c</min></p>
    <p name="pmax"><max name="smax" simplify>x x+y x+y+z</max>|<max simplify><math>x</math><math>x+y</math><math>x+y+z</math></max>|<max name="tmax" simplify><math>6/2</math><number>17</number><number>5-4</number></max>|<max simplify>6/2 17 5-4</max>|<max simplify>$q $b $c</max></p>
    <p name="pmod"><mod name="tmod" simplify><number>17</number><math>6/2</math></mod>|<mod simplify>17 6/2</mod>|<mod simplify>$s $w</mod>|<mod name="smod" simplify>x 3</mod></p>
    <p name="pcount"><count name="scount" simplify>x x+y x+y+z</count></p>
    <p name="pmath"><math simplify>x + (x+y) + (x+y+z)</math></p>
expect:
    showsOf:
        - { name: psum, shows: "3 x + 2 y + z|3 x + 2 y + z|21|21|21|3 x + 2 y + z|21" }
        - { name: pproduct, shows: "x (x + y) (x + y + z)|x (x + y) (x + y + z)|51|51|51|x (x + y) (x + y + z)|51" }
        - { name: pmean, shows: "\\frac{3 x + 2 y + z}{3}|\\frac{3 x + 2 y + z}{3}|7|7|7" }
        - { name: pvariance, shows: "\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(3 x + 2 y + z)^{2}}{3}}{2}|\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(3 x + 2 y + z)^{2}}{3}}{2}|76|76|76" }
        - { name: pvariancep, shows: "\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(3 x + 2 y + z)^{2}}{3}}{3}|\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(3 x + 2 y + z)^{2}}{3}}{3}|\\frac{152}{3}|\\frac{152}{3}|\\frac{152}{3}|42" }
        - { name: psd, shows: "\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(3 x + 2 y + z)^{2}}{3}}{2}}|\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(3 x + 2 y + z)^{2}}{3}}{2}}|2 \\sqrt{19}|2 \\sqrt{19}|2 \\sqrt{19}" }
        - { name: psdp, shows: "\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(3 x + 2 y + z)^{2}}{3}}{3}}|\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(3 x + 2 y + z)^{2}}{3}}{3}}|2 \\sqrt{\\frac{38}{3}}|2 \\sqrt{\\frac{38}{3}}|2 \\sqrt{\\frac{38}{3}}" }
        - { name: pmin, shows: "\\operatorname{min}( x, x + y, x + y + z )|\\operatorname{min}( x, x + y, x + y + z )|1|1|1" }
        - { name: pmax, shows: "\\operatorname{max}( x, x + y, x + y + z )|\\operatorname{max}( x, x + y, x + y + z )|17|17|17" }
        - { name: pmod, shows: "2|2|2|\\operatorname{mod}( x, 3 )" }
        - { name: pcount, shows: "3" }
        - { name: pmath, shows: "3 x + 2 y + z" }
    references:
        - { ref: $ssum.isNumber, value: false }
        - { ref: $tsum.isNumber, value: true }
        - { ref: $sproduct.isNumber, value: false }
        - { ref: $tproduct.isNumber, value: true }
        - { ref: $smean.isNumber, value: false }
        - { ref: $tmean.isNumber, value: true }
        - { ref: $svariance.isNumber, value: false }
        - { ref: $tvariance.isNumber, value: true }
        - { ref: $svariancep.isNumber, value: false }
        - { ref: $tvariancep.isNumber, value: false }
        - { ref: $ssd.isNumber, value: false }
        - { ref: $tsd.isNumber, value: false }
        - { ref: $ssdp.isNumber, value: false }
        - { ref: $tsdp.isNumber, value: false }
        - { ref: $smin.isNumber, value: false }
        - { ref: $tmin.isNumber, value: true }
        - { ref: $smax.isNumber, value: false }
        - { ref: $tmax.isNumber, value: true }
        - { ref: $tmod.isNumber, value: true }
        - { ref: $smod.isNumber, value: false }
        - { ref: $rvariancep.isNumber, value: true }
        - { ref: $scount.isNumber, value: true }
```

```yaml case
name: forceNumeric gives a number, NaN when an item has no numerical value, and a count stays a count
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number><math name="m">3</math><math name="q">6/2</math><number name="s">17</number><number name="t">3</number><math name="u">3</math><math name="w">6/2</math></setup>
    <p name="psum"><sum name="usum" forceNumeric>x x+y x+y+z</sum>|<sum forceNumeric><math>x</math><math>x+y</math><math>x+y+z</math></sum>|<sum name="wsum" forceNumeric><math>6/2</math><number>17</number><number>5-4</number></sum>|<sum forceNumeric>6/2 17 5-4</sum>|<sum forceNumeric>$q $b $c</sum>|<sum forceNumeric><list type="math">x x+y x+y+z</list></sum>|<sum forceNumeric><math>6/2</math><list type="number">17 5-4</list></sum></p>
    <p name="pproduct"><product name="uproduct" forceNumeric>x x+y x+y+z</product>|<product forceNumeric><math>x</math><math>x+y</math><math>x+y+z</math></product>|<product name="wproduct" forceNumeric><math>6/2</math><number>17</number><number>5-4</number></product>|<product forceNumeric>6/2 17 5-4</product>|<product forceNumeric>$q $b $c</product>|<product forceNumeric><list type="math">x x+y x+y+z</list></product>|<product forceNumeric><math>6/2</math><list type="number">17 5-4</list></product></p>
    <p name="pmean"><mean name="umean" forceNumeric>x x+y x+y+z</mean>|<mean forceNumeric><math>x</math><math>x+y</math><math>x+y+z</math></mean>|<mean name="wmean" forceNumeric><math>6/2</math><number>17</number><number>5-4</number></mean>|<mean forceNumeric>6/2 17 5-4</mean>|<mean forceNumeric>$q $b $c</mean></p>
    <p name="pvariance"><variance name="uvariance" forceNumeric>x x+y x+y+z</variance>|<variance forceNumeric><math>x</math><math>x+y</math><math>x+y+z</math></variance>|<variance name="wvariance" forceNumeric><math>6/2</math><number>17</number><number>5-4</number></variance>|<variance forceNumeric>6/2 17 5-4</variance>|<variance forceNumeric>$q $b $c</variance></p>
    <p name="pvariancep"><variance population name="uvariancep" forceNumeric>x x+y x+y+z</variance>|<variance population forceNumeric><math>x</math><math>x+y</math><math>x+y+z</math></variance>|<variance population name="wvariancep" forceNumeric><math>6/2</math><number>17</number><number>5-4</number></variance>|<variance population forceNumeric>6/2 17 5-4</variance>|<variance population forceNumeric>$q $b $c</variance></p>
    <p name="psd"><standardDeviation name="usd" forceNumeric>x x+y x+y+z</standardDeviation>|<standardDeviation forceNumeric><math>x</math><math>x+y</math><math>x+y+z</math></standardDeviation>|<standardDeviation name="wsd" forceNumeric><math>6/2</math><number>17</number><number>5-4</number></standardDeviation>|<standardDeviation forceNumeric>6/2 17 5-4</standardDeviation>|<standardDeviation forceNumeric>$q $b $c</standardDeviation></p>
    <p name="psdp"><standardDeviation population name="usdp" forceNumeric>x x+y x+y+z</standardDeviation>|<standardDeviation population forceNumeric><math>x</math><math>x+y</math><math>x+y+z</math></standardDeviation>|<standardDeviation population name="wsdp" forceNumeric><math>6/2</math><number>17</number><number>5-4</number></standardDeviation>|<standardDeviation population forceNumeric>6/2 17 5-4</standardDeviation>|<standardDeviation population forceNumeric>$q $b $c</standardDeviation></p>
    <p name="pmin"><min name="umin" forceNumeric>x x+y x+y+z</min>|<min forceNumeric><math>x</math><math>x+y</math><math>x+y+z</math></min>|<min name="wmin" forceNumeric><math>6/2</math><number>17</number><number>5-4</number></min>|<min forceNumeric>6/2 17 5-4</min>|<min forceNumeric>$q $b $c</min></p>
    <p name="pmax"><max name="umax" forceNumeric>x x+y x+y+z</max>|<max forceNumeric><math>x</math><math>x+y</math><math>x+y+z</math></max>|<max name="wmax" forceNumeric><math>6/2</math><number>17</number><number>5-4</number></max>|<max forceNumeric>6/2 17 5-4</max>|<max forceNumeric>$q $b $c</max></p>
    <p name="pmod"><mod name="umod" forceNumeric>x 3</mod>|<mod name="wmod" forceNumeric><number>17</number><math>6/2</math></mod>|<mod forceNumeric>17 6/2</mod>|<mod forceNumeric>$s $w</mod></p>
    <p name="pcount"><count name="ucount" forceNumeric>x x+y x+y+z</count></p>
expect:
    showsOf:
        - { name: psum, shows: "NaN|NaN|21|21|21|NaN|21" }
        - { name: pproduct, shows: "NaN|NaN|51|51|51|NaN|51" }
        - { name: pmean, shows: "NaN|NaN|7|7|7" }
        - { name: pvariance, shows: "NaN|NaN|76|76|76" }
        - { name: pvariancep, shows: "NaN|NaN|50.67|50.67|50.67" }
        - { name: psd, shows: "NaN|NaN|8.72|8.72|8.72" }
        - { name: psdp, shows: "NaN|NaN|7.12|7.12|7.12" }
        - { name: pmin, shows: "NaN|NaN|1|1|1" }
        - { name: pmax, shows: "NaN|NaN|17|17|17" }
        - { name: pmod, shows: "NaN|2|2|2" }
        - { name: pcount, shows: "3" }
    references:
        - { ref: $usum.isNumber, value: false }
        - { ref: $wsum.isNumber, value: true }
        - { ref: $uproduct.isNumber, value: false }
        - { ref: $wproduct.isNumber, value: true }
        - { ref: $umean.isNumber, value: false }
        - { ref: $wmean.isNumber, value: true }
        - { ref: $uvariance.isNumber, value: false }
        - { ref: $wvariance.isNumber, value: true }
        - { ref: $uvariancep.isNumber, value: false }
        - { ref: $wvariancep.isNumber, value: true }
        - { ref: $usd.isNumber, value: false }
        - { ref: $wsd.isNumber, value: true }
        - { ref: $usdp.isNumber, value: false }
        - { ref: $wsdp.isNumber, value: true }
        - { ref: $umin.isNumber, value: false }
        - { ref: $wmin.isNumber, value: true }
        - { ref: $umax.isNumber, value: false }
        - { ref: $wmax.isNumber, value: true }
        - { ref: $umod.isNumber, value: false }
        - { ref: $wmod.isNumber, value: true }
        - { ref: $ucount.isNumber, value: true }
```

```yaml case
name: an exact item or one with no numerical value gives an expression
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number><math name="m">3</math><math name="q">6/2</math><number name="s">17</number><number name="t">3</number><math name="u">3</math><math name="w">6/2</math></setup>
    <p name="psum"><sum name="esum"><math>6/2</math><number>17</number><number>5-4</number></sum>|<sum>6/2 17 5-4</sum>|<sum>$q $b $c</sum>|<sum name="vsum"><math>x</math><math>x+y</math><math>x+y+z</math></sum>|<sum>x x+y x+y+z</sum>|<sum name="xsum" extend="$vsum"/>|<sum><math>6/2</math><list type="number">17 5-4</list></sum>|<sum><list type="math">x x+y x+y+z</list></sum></p>
    <p name="pproduct"><product name="eproduct"><math>6/2</math><number>17</number><number>5-4</number></product>|<product>6/2 17 5-4</product>|<product>$q $b $c</product>|<product name="vproduct"><math>x</math><math>x+y</math><math>x+y+z</math></product>|<product>x x+y x+y+z</product>|<product name="xproduct" extend="$vproduct"/>|<product><math>6/2</math><list type="number">17 5-4</list></product>|<product><list type="math">x x+y x+y+z</list></product></p>
    <p name="pmean"><mean name="emean"><math>6/2</math><number>17</number><number>5-4</number></mean>|<mean>6/2 17 5-4</mean>|<mean>$q $b $c</mean>|<mean name="vmean"><math>x</math><math>x+y</math><math>x+y+z</math></mean>|<mean>x x+y x+y+z</mean>|<mean name="xmean" extend="$vmean"/></p>
    <p name="pvariance"><variance name="evariance"><math>6/2</math><number>17</number><number>5-4</number></variance>|<variance>6/2 17 5-4</variance>|<variance>$q $b $c</variance>|<variance name="vvariance"><math>x</math><math>x+y</math><math>x+y+z</math></variance>|<variance>x x+y x+y+z</variance>|<variance name="xvariance" extend="$vvariance"/></p>
    <p name="pvariancep"><variance population name="evariancep"><math>6/2</math><number>17</number><number>5-4</number></variance>|<variance population>6/2 17 5-4</variance>|<variance population>$q $b $c</variance>|<variance population name="vvariancep"><math>x</math><math>x+y</math><math>x+y+z</math></variance>|<variance population>x x+y x+y+z</variance>|<variance name="xvariancep" extend="$vvariancep"/></p>
    <p name="psd"><standardDeviation name="esd"><math>6/2</math><number>17</number><number>5-4</number></standardDeviation>|<standardDeviation>6/2 17 5-4</standardDeviation>|<standardDeviation>$q $b $c</standardDeviation>|<standardDeviation name="vsd"><math>x</math><math>x+y</math><math>x+y+z</math></standardDeviation>|<standardDeviation>x x+y x+y+z</standardDeviation>|<standardDeviation name="xsd" extend="$vsd"/></p>
    <p name="psdp"><standardDeviation population name="esdp"><math>6/2</math><number>17</number><number>5-4</number></standardDeviation>|<standardDeviation population>6/2 17 5-4</standardDeviation>|<standardDeviation population>$q $b $c</standardDeviation>|<standardDeviation population name="vsdp"><math>x</math><math>x+y</math><math>x+y+z</math></standardDeviation>|<standardDeviation population>x x+y x+y+z</standardDeviation>|<standardDeviation name="xsdp" extend="$vsdp"/></p>
    <p name="pmin"><min name="vmin"><math>x</math><math>x+y</math><math>x+y+z</math></min>|<min>x x+y x+y+z</min>|<min name="xmin" extend="$vmin"/></p>
    <p name="pmax"><max name="vmax"><math>x</math><math>x+y</math><math>x+y+z</math></max>|<max>x x+y x+y+z</max>|<max name="xmax" extend="$vmax"/></p>
    <p name="pmod"><mod name="emod"><number>17</number><math>6/2</math></mod>|<mod>17 6/2</mod>|<mod>$s $w</mod>|<mod name="vmod">x 3</mod>|<mod name="xmod" extend="$vmod"/></p>
expect:
    showsOf:
        - { name: psum, shows: "\\frac{6}{2} + 17 + 1|\\frac{6}{2} + 17 + 5 - 4|\\frac{6}{2} + 17 + 1|x + x + y + x + y + z|x + x + y + x + y + z|x + x + y + x + y + z|\\frac{6}{2} + 17 + 1|x + x + y + x + y + z" }
        - { name: pproduct, shows: "\\frac{6}{2} 17 1|\\frac{6}{2} 17 (5 - 4)|\\frac{6}{2} 17 1|x (x + y) (x + y + z)|x (x + y) (x + y + z)|x (x + y) (x + y + z)|\\frac{6}{2} 17 1|x (x + y) (x + y + z)" }
        - { name: pmean, shows: "\\frac{\\frac{6}{2} + 17 + 1}{3}|\\frac{\\frac{6}{2} + 17 + 5 - 4}{3}|\\frac{\\frac{6}{2} + 17 + 1}{3}|\\frac{x + x + y + x + y + z}{3}|\\frac{x + x + y + x + y + z}{3}|\\frac{x + x + y + x + y + z}{3}" }
        - { name: pvariance, shows: "\\frac{\\frac{6}{2}^{2} + 17^{2} + 1^{2} - \\frac{(\\frac{6}{2} + 17 + 1)^{2}}{3}}{2}|\\frac{\\frac{6}{2}^{2} + 17^{2} + (5 - 4)^{2} - \\frac{(\\frac{6}{2} + 17 + 5 - 4)^{2}}{3}}{2}|\\frac{\\frac{6}{2}^{2} + 17^{2} + 1^{2} - \\frac{(\\frac{6}{2} + 17 + 1)^{2}}{3}}{2}|\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{2}|\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{2}|\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{2}" }
        - { name: pvariancep, shows: "\\frac{\\frac{6}{2}^{2} + 17^{2} + 1^{2} - \\frac{(\\frac{6}{2} + 17 + 1)^{2}}{3}}{3}|\\frac{\\frac{6}{2}^{2} + 17^{2} + (5 - 4)^{2} - \\frac{(\\frac{6}{2} + 17 + 5 - 4)^{2}}{3}}{3}|\\frac{\\frac{6}{2}^{2} + 17^{2} + 1^{2} - \\frac{(\\frac{6}{2} + 17 + 1)^{2}}{3}}{3}|\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{3}|\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{3}|\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{3}" }
        - { name: psd, shows: "\\sqrt{\\frac{\\frac{6}{2}^{2} + 17^{2} + 1^{2} - \\frac{(\\frac{6}{2} + 17 + 1)^{2}}{3}}{2}}|\\sqrt{\\frac{\\frac{6}{2}^{2} + 17^{2} + (5 - 4)^{2} - \\frac{(\\frac{6}{2} + 17 + 5 - 4)^{2}}{3}}{2}}|\\sqrt{\\frac{\\frac{6}{2}^{2} + 17^{2} + 1^{2} - \\frac{(\\frac{6}{2} + 17 + 1)^{2}}{3}}{2}}|\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{2}}|\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{2}}|\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{2}}" }
        - { name: psdp, shows: "\\sqrt{\\frac{\\frac{6}{2}^{2} + 17^{2} + 1^{2} - \\frac{(\\frac{6}{2} + 17 + 1)^{2}}{3}}{3}}|\\sqrt{\\frac{\\frac{6}{2}^{2} + 17^{2} + (5 - 4)^{2} - \\frac{(\\frac{6}{2} + 17 + 5 - 4)^{2}}{3}}{3}}|\\sqrt{\\frac{\\frac{6}{2}^{2} + 17^{2} + 1^{2} - \\frac{(\\frac{6}{2} + 17 + 1)^{2}}{3}}{3}}|\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{3}}|\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{3}}|\\sqrt{\\frac{x^{2} + (x + y)^{2} + (x + y + z)^{2} - \\frac{(x + x + y + x + y + z)^{2}}{3}}{3}}" }
        - { name: pmin, shows: "\\operatorname{min}( x, x + y, x + y + z )|\\operatorname{min}( x, x + y, x + y + z )|\\operatorname{min}( x, x + y, x + y + z )" }
        - { name: pmax, shows: "\\operatorname{max}( x, x + y, x + y + z )|\\operatorname{max}( x, x + y, x + y + z )|\\operatorname{max}( x, x + y, x + y + z )" }
        - { name: pmod, shows: "\\operatorname{mod}( 17, \\frac{6}{2} )|\\operatorname{mod}( 17, \\frac{6}{2} )|\\operatorname{mod}( 17, \\frac{6}{2} )|\\operatorname{mod}( x, 3 )|\\operatorname{mod}( x, 3 )" }
    references:
        - { ref: $esum.isNumber, value: false }
        - { ref: $vsum.isNumber, value: false }
        - { ref: $xsum.isNumber, value: false }
        - { ref: $eproduct.isNumber, value: false }
        - { ref: $vproduct.isNumber, value: false }
        - { ref: $xproduct.isNumber, value: false }
        - { ref: $emean.isNumber, value: false }
        - { ref: $vmean.isNumber, value: false }
        - { ref: $xmean.isNumber, value: false }
        - { ref: $evariance.isNumber, value: false }
        - { ref: $vvariance.isNumber, value: false }
        - { ref: $xvariance.isNumber, value: false }
        - { ref: $evariancep.isNumber, value: false }
        - { ref: $vvariancep.isNumber, value: false }
        - { ref: $xvariancep.isNumber, value: false }
        - { ref: $esd.isNumber, value: false }
        - { ref: $vsd.isNumber, value: false }
        - { ref: $xsd.isNumber, value: false }
        - { ref: $esdp.isNumber, value: false }
        - { ref: $vsdp.isNumber, value: false }
        - { ref: $xsdp.isNumber, value: false }
        - { ref: $vmin.isNumber, value: false }
        - { ref: $xmin.isNumber, value: false }
        - { ref: $vmax.isNumber, value: false }
        - { ref: $xmax.isNumber, value: false }
        - { ref: $emod.isNumber, value: false }
        - { ref: $vmod.isNumber, value: false }
        - { ref: $xmod.isNumber, value: false }
```

---

## Tier 3

- **Whether a text operator keeps its input's known notation** (a `<substitute type="text">` of a
  `.latex` property) is not settled. Without that, a `<math>` with the default `format` reads such
  a substitute as plain text.
- **Migration.** In 0.8 a `<math>` with `splitSymbols` or `functionSymbols`, written or passed
  down, reads a text with them (VALUES-2.7, #4049); through 0.7 it read the text with the defaults,
  so a text `abc` in `<math splitSymbols="false">` was three symbols and is one in 0.8. The
  `v07-to-v08` converter (#2457, item 2) reports each such math and rewrites nothing.
- **Census and structure assertions.** `copying/value_references.test.ts` (its census and
  `valueRefs(core)` assertions, `referentInfo`, `presentedComponentType`) and
  `copying/attribute_values.test.ts` (`componentType === "_ref"`, `isDrawn`, "what each attribute
  construct creates") pin how the JavaScript core builds a value reference. Keep the value
  assertions and drop the structure.
- **`tagSpecific/expressionAttributes.test.ts`:** the both-ways harness and the `held` lists
  (ATTRIBUTES-1.3).
- **`utils/valueFunctions.test.ts`:** unit tests of internal functions. Their semantics are covered
  by PROPERTIES-1.2 and INTERACTION-1.3.
- **Exact diagnostic texts** in `value_references.test.ts` (`Could not find prop xs[$i] …`), and
  `circularReferences.test.ts` asserting that a message names no `<_copy>`.
- **A function's global extremum treated as a blank** in `value_references.test.ts`: an artifact of
  how `Function.js` stores empty arrays.
- **`compositeCommas.test.tsx`:** where implicit multiplication lands around a list in a math.

## Coverage gaps

- **Deep property chains:** about 20 assertions are commented out
  (`extend_references.test.ts`). PROPERTIES-1.3 says what they should give.
- **Display settings:** carried by about 40 hand declarations, but tested only for point, polygon
  vertex, mathInput, number, list entries and `$P.xs`. A grid like `context_attributes.test.ts`
  would make the coverage uniform.
- **Drawn versus not drawn:** tested for `<p>`, `<label>`, `<cell>`, section and document only, not
  `<li>`, `<title>`, `<caption>` or `<em>`.
- **Writes through attributes:** only `hide` and `xMin` are tested.
- **Chains of references:** only two levels are tested.
