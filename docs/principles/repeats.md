# Repeats

`<repeat>` and `<repeatForSequence>`: content written once per item.

Part of the [DoenetML principles](README.md). `REPEATS-1.n` are Tier 1, author guarantees;
`REPEATS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core
and the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a
blank. A diagnostic is given by its level and the text it marks; its
code is today's (DIAGNOSTICS' Tier 3 note).

---

### REPEATS-1.1: a repeat writes its content once per item; `valueName` and `indexName` are per iteration

**Rule.** What is written inside a repeat is shown once for each item of its `for` (or each
number of a `<repeatForSequence>`), in order. In the k-th iteration, `$v`, the repeat's
`valueName`, is item k, and `$i`, its `indexName`, is k. Spaces at the ends of a `valueName` or an
`indexName` are ignored. Any other reference written inside keeps
the meaning it has where it is written. That holds for references inside the items the repeat
goes over, too: when an item holds a reference with the same name as the `valueName`, the
reference keeps its own meaning, and the repeat doesn't take it over. So a copy of an item
changes what its original changes. A `valueName` and an `indexName` of one name are one error, at
the `indexName`: the repeat is made as if the `indexName` weren't written (DIAGNOSTICS-2.8), so
`$v` is the value.

**Examples.**
| Written | Result |
|---|---|
| `<repeat for="x y z" valueName="v" indexName="i"><p>$i: $v</p></repeat>` | shows `1: x`, `2: y`, `3: z` |
| `<text name="a">hi</text><repeat for="1 2" valueName="v"><p>$a $v</p></repeat>` | shows `hi`, `hi 1`, `hi 2` |
| `<list name="m">11 22 33 44</list><repeatForSequence from="2" to="3" valueName="i" name="rounded"><math>$m[$i]</math></repeatForSequence><p><repeat for="$rounded" valueName="i">$i</repeat></p>` | the `<p>` shows `22, 33`: each item's `$i` is still `rounded`'s index, 2 then 3 |
| `<repeatForSequence from="1" to="2" valueName="v" indexName="v"><p>$v</p></repeatForSequence>` | one error, at `indexName="v"`: shows `1`, `2`, then an error box |

**Exceptions.** Names written inside an iteration are reached from outside only through the
repeat: NAMES-1.4. A `valueName` written on a copy of a repeat: NAMES-1.5.

**Why.** Read as the outer repeat's `i`, the `$i` inside an item would mean the item it sits
inside, which is circular.

**Related.** REPEATS-1.2, NAMES-1.4, NAMES-1.5, LISTS-1.1, DIAGNOSTICS-2.8.

**Status.** Known violations: #3189 (a `valueName` and an `indexName` of one name are a warning at
the repeat and an error at each `$v`), #5252 (the JavaScript core keeps the spaces at the ends of a
`valueName` or an `indexName`).

**Cases.**

```yaml case
name: the content is written once per item, with its value and index
doenetML: '<repeat for="x y z" valueName="v" indexName="i"><p>$i: $v</p></repeat>'
expect: { shows: "1: x 2: y 3: z" }
```

```yaml case
name: a reference written inside keeps the referent it had where it was written
doenetML: <text name="a">hi</text><repeat for="1 2" valueName="v"><p>$a $v</p></repeat>
expect: { shows: hi hi 1 hi 2 }
```

```yaml case
name: a reference inside an item keeps its meaning, though it shares the value's name
doenetML: <list name="m">11 22 33 44</list><repeatForSequence from="2" to="3" valueName="i" name="rounded"><math>$m[$i]</math></repeatForSequence><p name="p"><repeat for="$rounded" valueName="i">$i</repeat></p>
expect: { shows: "11, 22, 33, 44 22, 33 22, 33" }
```

```yaml case
name: a value and an index of one name are one error at the attribute
doenetML: <repeatForSequence from="1" to="2" valueName="v" indexName="v"><p>$v</p></repeatForSequence>
expect:
    shows: 1 2 ⟦⟧
    diagnostics:
        - { level: error, marks: indexName="v" }
expectedFailures:
    js:
        ref: "#3189"
        reason: "a warning at the repeat, then an error at each `$v`, with a box in each iteration"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "indexName=\"v\""'
            - 'after the load: unexpected error doenet-e0105 at "$v"'
            - 'after the load: unexpected warning doenet-w0189 at "<repeatForSequence from=\"1\" to=\"2\"'
```

```yaml case
name: an index from indexName picks from lists outside the repeat
doenetML: |
    <setup><sequence name="s1" from="1" to="5"/><sequence name="s3" from="-5" to="-21" step="-3"/></setup>
    <p><repeat for="21 22 23" valueName="v" indexName="i"><math>($s1[$i], $v, $s3[$i])</math></repeat></p>
expect: { shows: "(1,21,-5), (2,22,-8), (3,23,-11)" }
```

```yaml case
name: an inner repeat's items can come from the outer value, through a setup in the template
doenetML: <p><repeat for="1 2 3" valueName="b"><setup><sequence name="s2" from="1" to="$b" /></setup><repeat for="$s2" valueName="a"><math>($a, $b)</math></repeat></repeat></p>
expect: { shows: "(1,1), (1,2), (2,2), (1,3), (2,3), (3,3)" }
```

```yaml case
name: a name written in the template means the iteration's own
doenetML: |
    <p><repeat name="r" for="3 4" valueName="n"><math simplify><math name="q">z</math> + $q + $n + $a</math></repeat></p>
    <math name="a">x</math>
    <p>$r[2].q</p>
expect: { shows: "x + 2z + 3, x + 2z + 4 x z" }
```

```yaml case
name: a repeat over a sequence whose end is an input that starts empty has no iterations, beside one over a sequence of two
principle: DIAGNOSTICS-2.2
doenetML: |
    <mathInput name="n"/><setup><sequence name="s" from="1" to="$n"/><sequence name="t" from="1" to="2"/></setup>
    <graph><repeat for="$s" valueName="i"><point>($i,2)</point></repeat></graph><graph><repeat for="$t" valueName="i"><point>($i,2)</point></repeat></graph>
expect: { shows: "[] [graph:] [graph: point, point]", diagnostics: [{ level: info, marks: to="$n" }] }
expectedFailures:
    js:
        ref: "#3797"
        reason: "the info marks the whole tag"
        fails:
            - 'after the load: no info at "to=\"$n\""'
            - 'after the load: unexpected info doenet-i0014 at "<sequence name=\"s\" from=\"1\" to=\"$n\"/>"'
```

```yaml case
name: a copy of an item changes what its original changes
doenetML: |
    <list name="m">11 22 33 44</list>
    <repeatForSequence from="2" to="3" valueName="i" name="items"><updateValue target="$m[$i]" newValue="99" type="number"><label>b$i</label></updateValue></repeatForSequence>
    <p>$m</p>
    <repeat for="$items" valueName="v" name="r">$v</repeat>
expect: { shows: "11, 22, 33, 44 b2, b3 11, 22, 33, 44 b2, b3" }
steps:
    - { do: click, name: "r[1].v", expect: { shows: "11, 99, 33, 44 b2, b3 11, 99, 33, 44 b2, b3" } }
    - { do: click, name: "r[2].v", expect: { shows: "11, 99, 99, 44 b2, b3 11, 99, 99, 44 b2, b3" } }
```

```yaml case
name: a copy of an item changes what its original changes, though the value shares the item's index name
doenetML: |
    <list name="m">11 22 33 44</list>
    <repeatForSequence from="2" to="3" valueName="i" name="items"><updateValue target="$m[$i]" newValue="99" type="number"><label>b$i</label></updateValue></repeatForSequence>
    <p>$m</p>
    <repeat for="$items" valueName="i" name="r">$i</repeat>
expect: { shows: "11, 22, 33, 44 b2, b3 11, 22, 33, 44 b2, b3" }
steps:
    - { do: click, name: "r[1].i", expect: { shows: "11, 99, 33, 44 b2, b3 11, 99, 33, 44 b2, b3" } }
    - { do: click, name: "r[2].i", expect: { shows: "11, 99, 99, 44 b2, b3 11, 99, 99, 44 b2, b3" } }
```

```yaml case
name: the value and index read in a formula, an index, an attribute and a condition
doenetML: |
    <setup><list name="l" type="number">10 20 30</list></setup>
    <repeatForSequence from="5" to="7" valueName="v" indexName="i"><p><number>$v^2</number>|<math>$v x + $i</math>|<text>$v and $i</text>|<number>$l[$i]</number>|<number>$l[$i-1+1]</number>|<number displayDigits="$i">pi</number>|<boolean>$i = $v - 4</boolean></p></repeatForSequence>
expect: { shows: "25|5x+1|5 and 1|10|10|3|true 36|6x+2|6 and 2|20|20|3.1|true 49|7x+3|7 and 3|30|30|3.14|true" }
```

```yaml case
name: the index follows a list whose length changes
doenetML: |
    <mathInput name="n" prefill="3"/>
    <setup><sequence name="l" type="letters" length="$n"/></setup>
    <p><repeat for="$l" valueName="v" indexName="i"><text>$i$v</text></repeat></p>
expect: { shows: "[3] 1a, 2b, 3c", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1a" }
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 1a, 2b, 3c, 4d" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a repeat over another repeat's iterations numbers them with its own index
doenetML: '<repeatForSequence from="2" to="3" valueName="v" name="items"><text>v$v</text></repeatForSequence><p><repeat for="$items" valueName="w" indexName="j">$j: $w</repeat></p>'
expect: { shows: "v2, v3 1: v2, 2: v3" }
```

```yaml case
name: an inner repeat reads the outer value in its attributes, and each its own index
doenetML: <p><repeatForSequence from="1" to="2" valueName="a" indexName="i"><repeatForSequence from="$a" to="$a+1" valueName="b" indexName="j"><number>100$i+10$j+$b</number></repeatForSequence></repeatForSequence></p>
expect: { shows: "111, 122, 212, 223" }
```

```yaml case
name: attributes written on the template are every iteration's
doenetML: |
    <graph><repeatForSequence name="r" from="1" to="2" valueName="k"><point name="P" markerStyle="square" markerSize="4" labelPosition="left" draggable="false">($k, 0)</point></repeatForSequence></graph>
expect:
    shows: "[graph]"
    renders:
        r[1].P: { coords: [1, 0], labelPosition: left, movable: false, style: { markerStyle: square, markerSize: 4 } }
        r[2].P: { coords: [2, 0], labelPosition: left, movable: false, style: { markerStyle: square, markerSize: 4 } }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - "after the load: renders r[1].P: it does not resolve"
            - "after the load: renders r[2].P: it does not resolve"
```

```yaml case
name: a template that reads neither value nor index is written once per item, of any type
doenetML: <setup><list name="tl" type="text">a b c</list></setup><p><repeat for="$tl"><number>7</number></repeat></p><p><repeat for="$tl" indexName="i"><number>$i^2</number></repeat></p><p><repeatForSequence type="letters" length="3"><number>7</number></repeatForSequence></p>
expect: { shows: "7, 7, 7 1, 4, 9 7, 7, 7" }
```

```yaml case
name: names written in an iteration are its own, and a reference to outside keeps its referent
doenetML: |
    <p><repeatForSequence name="r" from="3" to="4" valueName="n"><math simplify><number extend="$n" name="b" /> + $b + $a</math></repeatForSequence></p>
    <math name="a">x</math>
expect:
    shows: "x + 6, x + 8 x"
    references:
        - { ref: "$r[2].b", value: 4 }
```

```yaml case
name: an inner repeat's range may read the outer repeat's value
doenetML: <p><repeatForSequence from="1" to="3" valueName="b"><repeatForSequence from="1" to="$b" valueName="a"><math>($a, $b)</math></repeatForSequence></repeatForSequence></p>
expect: { shows: "(1, 1), (1, 2), (2, 2), (1, 3), (2, 3), (3, 3)" }
```

```yaml case
name: an iteration referenced elsewhere keeps the value it was written with
doenetML: |
    <p><repeatForSequence from="1" to="5" valueName="i" name="r"><number>$i</number></repeatForSequence></p>
    <p><m name="m1">x_3 = $r[3]</m></p>
    <p>$m1</p>
expect: { shows: "1, 2, 3, 4, 5 x_3 = 3 x_3 = 3" }
```

```yaml case
name: an index that is another list's entry at the iteration's index picks from a list, and two lists' entries at the index are read in one math
principle: NAMES-1.3
doenetML: |
    <setup><list name="l" type="number">10 20 30</list><list name="m">a b c</list><list name="o" type="number">3 1 2</list></setup>
    <p name="p"><repeatForSequence from="1" to="3" indexName="i"><number>$l[$o[$i]]</number></repeatForSequence></p><p name="q"><repeatForSequence from="1" to="3" indexName="i"><math>$m[$i] + $l[$i]</math></repeatForSequence></p>
expect: { showsOf: [{ name: p, shows: "30, 10, 20" }, { name: q, shows: "a+10, b+20, c+30" }] }
```

```yaml case
name: spaces at the ends of a valueName or an indexName are ignored
doenetML: <p><repeat for="1 2" valueName=" v " indexName=" i "><math>$v+$i</math></repeat></p>
expect: { shows: "1 + 1, 2 + 2" }
expectedFailures:
    js:
        ref: "#5252"
        reason: "the spaces are kept, so $v and $i name nothing"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0104 at "$v"'
            - 'after the load: unexpected error doenet-e0104 at "$i"'
```

```yaml case
name: a repeat's value and index of one name are an error at the attribute, in a case never shown too, and names that differ in letter case are two
principle: [DIAGNOSTICS-1.1, NAMES-1.1]
doenetML: |
    <p name="p"><repeat for="a b" valueName="v" indexName="v"><text>$v</text></repeat></p>
    <conditionalContent condition="false"><repeatForSequence length="2" valueName="j" indexName="j"><number>$j</number></repeatForSequence></conditionalContent>
    <p name="q"><repeatForSequence from="5" to="6" valueName="Q" indexName="q"><number>$q</number></repeatForSequence></p>
expect:
    showsOf: [{ name: p, shows: "a, b ⟦⟧" }, { name: q, shows: "1, 2" }]
    diagnostics:
        - { level: error, marks: 'indexName="v"' }
        - { level: error, marks: 'indexName="j"' }
expectedFailures:
    js:
        ref: "#3189"
        reason: "a warning at the repeat, then an error at each reference to the name"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "indexName=\"v\""'
            - 'after the load: no error at "indexName=\"j\""'
            - 'after the load: unexpected error doenet-e0105 at "$v"'
            - 'after the load: unexpected error doenet-e0105 at "$j"'
            - 'after the load: unexpected warning doenet-w0189 at "<repeat for=\"a b\" valueName=\"v\" indexName=\"v\"><text>$v</text></repeat>"'
            - 'after the load: unexpected warning doenet-w0189 at "<repeatForSequence length=\"2\" valueName=\"j\" indexName=\"j\"><number>$j</number></repeatForSequence>"'
```

### REPEATS-1.2: `$r[k]` is iteration k, and `$r[k].x` is the `x` inside it

**Rule.** An index after a repeat selects an iteration, and a name after that reaches what is
written inside it. The index can come from a value (`$r[$n]`). Repeats nest, with one index per
level: `$a[2].b[3].c` is the `c` in iteration 3 of the repeat `b` in iteration 2 of `a`. An
iteration that holds just one repeat passes the next index to it, so `$r[2][1]` is iteration 1 of
the repeat inside iteration 2 of `r`. An index never selects a component among those an iteration
holds: name it instead.

**Examples.**
| Written | Result |
|---|---|
| `<repeat name="r" for="a b c" valueName="v"><text name="t">$v!</text></repeat><p>$r[2].t</p>` | the `<p>` shows `b!` |
| the same `r`, then `<mathInput name="n" prefill="2"/><p>$r[$n].t</p>` | the `<p>` shows `b!`; typing `3` shows `c!` |
| `<repeat name="r" for="1 2" valueName="i"><repeat name="s" for="x y" valueName="j"><math name="m">$i $j</math></repeat></repeat><p>$r[2].s[1].m</p><p>$r[2][1]</p>` | both `<p>`s show `2 x` |

**Exceptions.** An index past the last iteration: DIAGNOSTICS-2.2. An index after a component
that holds several: NAMES-1.3.

**Related.** REPEATS-1.1, NAMES-1.3, NAMES-1.4.

**Status.** Holds.

**Cases.**

```yaml case
name: an index selects an iteration, and a name after it what is inside
doenetML: <repeat name="r" for="a b c" valueName="v"><text name="t">$v!</text></repeat><p>$r[2].t</p>
expect: { shows: "a!, b!, c! b!" }
```

```yaml case
name: the index can come from a value
doenetML: <repeat name="r" for="a b c" valueName="v"><text name="t">$v!</text></repeat><mathInput name="n" prefill="2"/><p>$r[$n].t</p>
expect: { shows: "a!, b!, c! [2] b!", diagnostics: [{ level: info, marks: '$r[$n].t' }] }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "a!, b!, c! [3] c!" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$r[$n].t"'
```

```yaml case
name: nested repeats take one index per level
doenetML: <repeat name="r" for="1 2" valueName="i"><repeat name="s" for="x y" valueName="j"><math name="m">$i $j</math></repeat></repeat><p>$r[2].s[1].m</p><p>$r[2][1]</p>
expect: { shows: "1x, 1y, 2x, 2y 2x 2x" }
```

```yaml case
name: a name in a later repeat's iteration is read from an earlier repeat
doenetML: |
    <repeat for="1 2 3" valueName="n"><math>($n, $r2[3].n2)</math></repeat>
    <repeat name="r2" for="4 5 6" valueName="n"><number name="n2">$n</number></repeat>
expect: { shows: "(1,6), (2,6), (3,6) 4, 5, 6" }
```

```yaml case
name: an iteration's value and index are named from outside through the repeat
doenetML: <repeatForSequence from="5" to="7" valueName="v" indexName="i" name="r"><number>$v+$i</number></repeatForSequence><p>$r[2].v $r[3].i <number extend="$r[2].v"/></p>
expect: { shows: "6, 8, 10 6 3 6" }
```

```yaml case
principle: REFERENCES-1.10
name: an extend of an iteration reaches its value and index, and follows a changed index
doenetML: |
    <mathInput name="k" prefill="2"/>
    <repeatForSequence from="5" to="7" valueName="v" indexName="i" name="r"><number>$v+$i</number></repeatForSequence>
    <setup><group extend="$r[3]" name="g"/><group extend="$r[$k]" name="h"/></setup>
    <p>$g.v $g.i, $h.v $h.i</p>
expect: { shows: "[2] 6, 8, 10 7 3, 6 2", diagnostics: [{ level: info, marks: '<group extend="$r[$k]" name="h"/>' }] }
steps:
    - do: typeMath
      name: k
      value: "1"
      expect: { shows: "[1] 6, 8, 10 7 3, 5 1" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<group extend=\"$r[$k]\" name=\"h\"/>"'
    cells:
        ref: "#3949"
        reason: "an info also at each value read through the tag that may be missing, beside the one at the tag"
        fails:
            - 'unexpected info doenet-i0054 at "$h.v"'
            - 'unexpected info doenet-i0054 at "$h.i"'
```

```yaml case
principle: REPEATS-1.3
name: an extend of an iteration is blank while it is withheld, and follows it back
doenetML: '<mathInput name="n" prefill="3"/><repeatForSequence name="r" from="1" to="$n" valueName="v"><group name="m"><text>$v!</text></group></repeatForSequence><p>[<group extend="$r[2]"/>][<group extend="$r[2].m"/>]</p>'
expect: { shows: "[3] 1!, 2!, 3! [2!][2!]", diagnostics: [{ level: info, marks: '<group extend="$r[2]"/>' }, { level: info, marks: '<group extend="$r[2].m"/>' }, { level: info, marks: 'to="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] [][]"
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] 1!, 2! [2!][2!]" }
expectedFailures:
    js:
        ref: "#3395, #3949"
        reason: "no info at the extend of a name inside the withheld iteration ($r[2].m), only at $r[2]; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<group extend=\"$r[2]\"/>"'
            - 'no info at "<group extend=\"$r[2].m\"/>"'
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
name: a repeat of each kind of template is indexed and named by iteration
doenetML: |
    <setup><list name="l" type="number">10 20 30</list></setup>
    <repeatForSequence from="1" to="3" indexName="i" name="rn"><number name="n">2 $l[$i] + $i</number></repeatForSequence>
    <repeatForSequence type="letters" from="a" to="c" valueName="v" indexName="i" name="rt"><text name="t">$v$i</text></repeatForSequence>
    <repeatForSequence from="1" to="3" indexName="i" name="rp"><point name="P">($i, $l[$i]/10)</point></repeatForSequence>
    <p>$rn[2].n $rt[2].t $rp[2].P | $rn[2] $rt[2] $rp[2] | $rp[2].P.x</p>
    <repeatForSequence from="1" to="3" indexName="j"><number>$rn[$j] + $rp[$j].P.y</number></repeatForSequence>
expect: { shows: "21, 42, 63 a1, b2, c3 (1,1), (2,2), (3,3) 42 b2 (2,2) | 42 b2 (2,2) | 2 22, 44, 66" }
```

```yaml case
name: an iteration may read a name in a repeat written after it
doenetML: |
    <repeatForSequence name="r1" from="1" to="3" valueName="n"><math>($n, $r2[3].n2)</math></repeatForSequence>
    <repeatForSequence name="r2" from="4" to="6" valueName="n"><number extend="$n" name="n2" /></repeatForSequence>
expect: { shows: "(1, 6), (2, 6), (3, 6) 4, 5, 6" }
```

```yaml case
name: an extend or a reference reaches into nested repeats inside a paragraph, by name or by index
doenetML: |
    <p><repeatForSequence from="1" to="3" valueName="i" name="a"><repeatForSequence from="1" to="3" valueName="j" name="b"><number name="c">$i + 3$j</number></repeatForSequence></repeatForSequence></p>
    <number extend="$a[2].b[3]" />
    <number extend="$a[2].b[3].c" />
    <number extend="$a[2][3]" />
    <number extend="$a[2][3].c" />
    <number>$a[2][3]</number>
    <number>$a[2].b[3].c</number>
    <p>$a[2].b[3] $a[2][3].c</p>
expect: { shows: "4, 7, 10, 5, 8, 11, 6, 9, 12 11 11 11 11 11 11 11 11" }
```

```yaml case
name: extends of and references to points three repeats deep in graphs
doenetML: |
    <repeatForSequence from="-10" to="5" step="15" name="r1" valueName="n"><graph><repeatForSequence from="-5" to="5" step="10" name="r2" valueName="m"><repeatForSequence from="1" to="2" name="r3" valueName="l"><point name="A">($l+$n, $m)</point></repeatForSequence></repeatForSequence></graph></repeatForSequence>
    <graph><point extend="$r1[1].r2[1].r3[1].A" name="c1"/><point extend="$r1[2].r2[2].r3[1].A" name="c7"/></graph>
    <p>$r1[1].r2[2].r3[2].A $r1[2].r2[1].r3[2].A</p>
expect:
    shows: "[graph: point, point, point, point] [graph: point, point, point, point] [graph: point, point] (-8, 5) (7, -5)"
    references:
        - { ref: "$c1", value: "(-9,-5)" }
        - { ref: "$c7", value: "(6,5)" }
```

```yaml case
name: an iteration taken by an index from an input is shown in an m, and follows the input
doenetML: |
    <mathInput name="n" prefill="3" />
    <p><repeatForSequence from="1" to="5" valueName="i" name="r"><number>$i</number></repeatForSequence></p>
    <p><m>x = $r[$n]</m></p>
expect: { shows: "[3] 1, 2, 3, 4, 5 x = 3", diagnostics: [{ level: info, marks: '$r[$n]' }] }
steps:
    - do: typeMath
      name: n
      value: "5"
      expect: { shows: "[5] 1, 2, 3, 4, 5 x = 5" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$r[$n]"'
```

```yaml case
name: each iteration may read the one before it
doenetML: |
    <list name="vals">1 2 3 4 5 6 7 8 9 10 11 12</list>
    <p><repeatForSequence from="1" to="12" valueName="i" name="cumSums"><number><conditionalContent><case condition="$i=1">$vals[1]</case><else>$cumSums[$i-1] + $vals[$i]</else></conditionalContent></number></repeatForSequence></p>
expect: { shows: "1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12 1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 66, 78" }
```

```yaml case
principle: [NAMES-1.3, DIAGNOSTICS-2.7]
name: 'nested repeats take one index per level, three deep too, and an index after the one number an iteration holds is an index into the number'
doenetML: |
    <repeatForSequence name="r" length="3" valueName="i">
      <repeatForSequence length="3" valueName="j">
        <number>10$i+$j</number>
      </repeatForSequence>
    </repeatForSequence>
    <p name="p">[$r[1][1]] [$r[1][3]] [$r[2][2]] [$r[3][1]]</p>
expect:
    showsOf:
        - { name: p, shows: "[11] [13] [22] [31]" }
steps:
    - do: load
      doenetML: |
          <repeatForSequence name="r" length="2" valueName="i">
            <repeat for="a b" valueName="j">
              <repeatForSequence length="3" valueName="k">
                <text>$i$j$k</text>
              </repeatForSequence>
            </repeat>
          </repeatForSequence>
          <p name="p">[$r[1][1][1]] [$r[2][1][2]] [$r[2][2][1]] [$r[1][2][3]]</p>
          <p name="p2">[$r[2][2]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[1a1] [2a2] [2b1] [1b3]" }
              - { name: p2, shows: "[2b1, 2b2, 2b3]" }
    - do: load
      doenetML: |
          <repeatForSequence from="1" to="3" valueName="i" name="a">
            <repeatForSequence from="1" to="3" valueName="j" name="b">
              <number name="c">$i + 3$j</number>
            </repeatForSequence>
          </repeatForSequence>
          <p name="p">[$a[2][3]] [$a[2][3].c] [$a[2][1][3]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[11] [11] [⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$a[2][1][3]', code: doenet-w0100 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, or nothing, with a blank, where the DoenetML proves the reference names nothing: not an error"
        fails:
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): no error at "$a[2][1][3]"'
            - 'after step 2 (load): unexpected warning doenet-w0100 at "$a[2][1][3]": Cannot reference index `$a[2][1][3]`'
```

```yaml case
principle: [CHOICES-1.8, DIAGNOSTICS-2.7]
name: 'an extend or a copy of an iteration holding one repeat, or a group made from a one-pick select of a list, is indexed as what it is made from; past a fixed end, an error'
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><repeat for="7 8 9" valueName="w"><math>$v $w</math></repeat></repeat>
    <group name="g2" extend="$r[2]" />
    <group name="g3" copy="$r[1]" />
    <select name="s"><option><list type="math">1 2 3</list></option></select>
    <group name="gs" extend="$s" />
    <p name="p">[$r[2][2]] [$g2[2]] [$g2[1]] [$g3[3]] [$gs[2]] [$g2[4]] [$gs[4]]</p>
expect:
    showsOf:
        - { name: p, shows: "[2 8] [2 8] [2 7] [1 9] [2] [⟦⟧] [⟦⟧]" }
    diagnostics:
        - { level: error, marks: '$g2[4]', quotes: ['$g2[4]', '<repeat>'], code: doenet-w0181 }
        - { level: error, marks: '$gs[4]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, or nothing, with a blank, where the DoenetML proves the reference names nothing: not an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g2[4]" quoting ["$g2[4]","<repeat>"]'
            - 'after the load: no error at "$gs[4]"'
            - 'after the load: unexpected warning doenet-w0181 at "$g2[4]": `$g2[4]`: the `<repeat>` made only 3 iterations.'
```

```yaml case
name: a name in an iteration, a property after it and a collect follow the repeat as its length changes, through a reload
principle: REPEATS-1.3
doenetML: |
    <mathInput name="n" prefill="3"/><repeatForSequence length="$n" name="r" valueName="v"><group name="g"><p name="q">$v</p><math name="m">$v^2</math></group></repeatForSequence>
    <setup><collect name="c" componentType="math" from="$r"/></setup><p name="p">$r[3].g.m|$r[1].g.q.text|$c.numItems</p>
expect:
    showsOf: [{ name: p, shows: "3^{2}|1|3" }]
    diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: "$r[3].g.m" }, { level: info, marks: "$r[1].g.q.text" }]
steps:
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "3^{2}|1|4" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "＿|1|2" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "＿|＿|0" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "3^{2}|1|3" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "3^{2}|1|3" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "$r[3].g.m"'
            - 'no info at "$r[1].g.q.text"'
    cells:
        ref: "#3798"
        reason: "no info at load at the length a reader enters"
        fails:
            - 'no info at "length=\"$n\""'
```

### REPEATS-1.3: a shorter repeat hides iterations; a longer one brings them back as they were

**Rule.** When a repeat has fewer items, its extra iterations are withheld, not destroyed. When it
has more again, they come back with what the reader did in them: what was typed, answered,
dragged, and what a selection inside picked. That holds through a reload while they are withheld,
and when the repeat goes to no items and back.

The reader's work in an iteration stays with its position. When the items change, rather than
their number, nothing follows an item to its new position: iteration k keeps the work done in
iteration k. A change that rebuilds every iteration (a changed `exclude`, a component in the `for`
replaced by another) may lose the reader's work in all of them, and that is accepted.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="2"/><repeatForSequence name="r" from="1" to="$n" valueName="v"><mathInput name="mi"/></repeatForSequence>` | two empty inputs. Type `x` in the second (`$r[2].mi`), then `n` = 1: one input. `n` = 2: the second shows `x` again. `n` = 0, a reload, then `n` = 2: the second still shows `x` |
| `<mathInput name="a" prefill="1"/><repeat name="r" for="$a 5" valueName="v"><p>$v: <mathInput name="mi"/></p></repeat>` | shows `[1] 1: [] 5: []`. Type `x` in the first (`$r[1].mi`), then `a` = 7: shows `[7] 7: [x] 5: []`, the `x` staying with the first iteration |

**Related.** SAVING-1.1, CHOICES-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a shorter repeat hides iterations, and a longer one brings them back as they were
doenetML: <mathInput name="n" prefill="2"/><repeatForSequence name="r" from="1" to="$n" valueName="v"><mathInput name="mi"/></repeatForSequence>
expect: { shows: "[2] [], []", diagnostics: [{ level: info, marks: 'to="$n"' }] }
steps:
    - do: typeMath
      name: r[2].mi
      value: x
      expect: { shows: "[2] [], [x]" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] []" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [], [x]" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0]" }
    - do: reload
      expect: { shows: "[0]" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [], [x]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
name: the reader's work stays with an iteration's position when the items change
doenetML: '<mathInput name="a" prefill="1"/><repeat name="r" for="$a 5" valueName="v"><p>$v: <mathInput name="mi"/></p></repeat>'
expect: { shows: "[1] 1: [] 5: []" }
steps:
    - do: typeMath
      name: r[1].mi
      value: x
      expect: { shows: "[1] 1: [x] 5: []" }
    - do: typeMath
      name: a
      value: "7"
      expect: { shows: "[7] 7: [x] 5: []" }
    - do: reload
      expect: { shows: "[7] 7: [x] 5: []" }
```

```yaml case
principle: SAVING-1.1
name: an answer in an iteration withheld at a reload keeps its submissions
doenetML: |
    <mathInput name="n" prefill="0" />
    <setup><sequence name="s" length="$n" /></setup>
    <repeat for="$s" valueName="v" name="r"><p>$v + $v = <answer name="ans">2$v</answer></p></repeat>
expect: { shows: "[0]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]" } }
    - { do: typeMath, name: "r[1].ans", value: "2", expect: {} }
    - do: submit
      name: r[1].ans
      expect:
          references:
              - { ref: "$r[1].ans.creditAchieved", value: 1 }
              - { ref: "$r[2].ans.creditAchieved", value: 0 }
    - { do: typeMath, name: "r[2].ans", value: "5", expect: {} }
    - do: submit
      name: r[2].ans
      expect:
          references:
              - { ref: "$r[1].ans.creditAchieved", value: 1 }
              - { ref: "$r[2].ans.creditAchieved", value: 0 }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1 + 1 = [answer]" } }
    - { do: reload, expect: { shows: "[1] 1 + 1 = [answer]" } }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]"
          references:
              - { ref: "$r[1].ans.creditAchieved", value: 1 }
              - { ref: "$r[2].ans.creditAchieved", value: 0 }
              - { ref: "$r[2].ans.numSubmissions", value: 1 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
principle: SAVING-1.1
name: answers in iterations keep their credit through a shrink, a regrow and a reload
doenetML: <mathInput name="n" prefill="2"/><repeatForSequence from="3" length="$n" valueName="v" indexName="i" name="r"><answer name="ans"><mathInput name="mi"/><award>$v + $i</award></answer></repeatForSequence>
expect: { shows: "[2] [answer], [answer]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: r[1].mi
      value: "4"
      expect: { shows: "[2] [answer], [answer]" }
    - do: submit
      name: r[1].ans
      expect:
          references:
              - { ref: "$r[1].ans.creditAchieved", value: 1 }
              - { ref: "$r[1].ans.justSubmitted", value: true }
    - do: typeMath
      name: r[2].mi
      value: "6"
      expect: { shows: "[2] [answer], [answer]" }
    - do: submit
      name: r[2].ans
      expect:
          references:
              - { ref: "$r[2].ans.creditAchieved", value: 1 }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] [answer]" }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] [answer], [answer]"
          references:
              - { ref: "$r[2].ans.creditAchieved", value: 1 }
              - { ref: "$r[2].ans.justSubmitted", value: true }
    - do: reload
      expect:
          shows: "[2] [answer], [answer]"
          references:
              - { ref: "$r[1].ans.creditAchieved", value: 1 }
              - { ref: "$r[2].ans.creditAchieved", value: 1 }
              - { ref: "$r[2].ans.justSubmitted", value: true }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0]" }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] [answer], [answer]"
          references:
              - { ref: "$r[1].ans.creditAchieved", value: 1 }
              - { ref: "$r[1].ans.justSubmitted", value: true }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: an answer in a withheld iteration comes back submitted, through a reload
doenetML: |
    <mathInput name="n" prefill="2" />
    <repeatForSequence valueName="v" length="$n" name="r"><p>$v + $v = <answer name="ans">2$v</answer></p></repeatForSequence>
expect: { shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: r[2].ans
      value: "4"
      expect: { shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]" }
    - do: submit
      name: r[2].ans
      expect:
          shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]"
          references:
              - { ref: "$r[2].ans.creditAchieved", value: 1 }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1 + 1 = [answer]" }
    - do: reload
      expect: { shows: "[1] 1 + 1 = [answer]" }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]"
          references:
              - { ref: "$r[2].ans.creditAchieved", value: 1 }
              - { ref: "$r[2].ans.submittedResponse", value: 4 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: two repeats of answers taken to none, and brought back in the other order after a reload, keep their own answers
doenetML: |
    <section name="s1"><mathInput name="n" prefill="2"/><repeatForSequence valueName="v" length="$n" name="r"><answer name="ans">2$v</answer></repeatForSequence></section>
    <section name="s2"><mathInput name="n" prefill="2"/><repeatForSequence valueName="v" length="$n" name="r"><answer name="ans">3$v</answer></repeatForSequence></section>
expect: { shows: "[2] [answer], [answer] [2] [answer], [answer]", diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: "s1.r[1].ans", value: "2", expect: {} }
    - { do: submit, name: "s1.r[1].ans", expect: {} }
    - { do: typeMath, name: "s1.r[2].ans", value: "4", expect: {} }
    - { do: submit, name: "s1.r[2].ans", expect: {} }
    - { do: typeMath, name: "s2.r[1].ans", value: "3", expect: {} }
    - { do: submit, name: "s2.r[1].ans", expect: {} }
    - { do: typeMath, name: "s2.r[2].ans", value: "6", expect: {} }
    - { do: submit, name: "s2.r[2].ans", expect: {} }
    - { do: typeMath, name: s1.n, value: "0", expect: {} }
    - { do: typeMath, name: s2.n, value: "0", expect: { shows: "[0] [0]" } }
    - { do: reload, expect: { shows: "[0] [0]" } }
    - { do: typeMath, name: s2.n, value: "2", expect: {} }
    - do: typeMath
      name: s1.n
      value: "2"
      expect:
          shows: "[2] [answer], [answer] [2] [answer], [answer]"
          references:
              - { ref: "$s1.r[1].ans.creditAchieved", value: 1 }
              - { ref: "$s1.r[2].ans.creditAchieved", value: 1 }
              - { ref: "$s2.r[1].ans.creditAchieved", value: 1 }
              - { ref: "$s2.r[2].ans.creditAchieved", value: 1 }
              - { ref: "$s1.r[2].ans.submittedResponse", value: 4 }
              - { ref: "$s2.r[2].ans.submittedResponse", value: 6 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: answers in nested repeats keep their credit through a reload
doenetML: |
    <mathInput name="n1" prefill="1"/><mathInput name="n2" prefill="1"/>
    <repeatForSequence valueName="v1" length="$n1" name="r1"><repeatForSequence valueName="v2" length="$n2" name="r2"><answer name="ans">$v1+10$v2</answer></repeatForSequence></repeatForSequence>
expect: { shows: "[1] [1] [answer]", diagnostics: [{ level: info, marks: 'length="$n1"' }, { level: info, marks: 'length="$n2"' }] }
steps:
    - { do: typeMath, name: "r1[1].r2[1].ans", value: "11", expect: {} }
    - { do: submit, name: "r1[1].r2[1].ans", expect: {} }
    - { do: typeMath, name: n1, value: "2", expect: {} }
    - { do: typeMath, name: "r1[2].r2[1].ans", value: "12", expect: {} }
    - { do: submit, name: "r1[2].r2[1].ans", expect: {} }
    - { do: typeMath, name: n2, value: "2", expect: {} }
    - { do: typeMath, name: "r1[1].r2[2].ans", value: "21", expect: {} }
    - { do: submit, name: "r1[1].r2[2].ans", expect: {} }
    - { do: typeMath, name: "r1[2].r2[2].ans", value: "22", expect: {} }
    - { do: submit, name: "r1[2].r2[2].ans", expect: {} }
    - do: reload
      expect:
          shows: "[2] [2] [answer], [answer], [answer], [answer]"
          references:
              - { ref: "$r1[1].r2[1].ans.creditAchieved", value: 1 }
              - { ref: "$r1[2].r2[1].ans.creditAchieved", value: 1 }
              - { ref: "$r1[1].r2[2].ans.creditAchieved", value: 1 }
              - { ref: "$r1[2].r2[2].ans.creditAchieved", value: 1 }
              - { ref: "$r1[1].r2[2].ans.submittedResponse", value: 21 }
              - { ref: "$r1[2].r2[1].ans.submittedResponse", value: 12 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n1\""'
            - 'no info at "length=\"$n2\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n1\""'
            - 'no info at "length=\"$n2\""'
```

```yaml case
principle: CHOICES-1.1
name: a sampler in a withheld iteration comes back with its draws
doenetML: <mathInput name="n" prefill="3"/><p><repeatForSequence to="$n">|<samplePrimeNumbers to="1000"/></repeatForSequence></p>
expect: { shows: "[3] |«a», |«b», |«c»", diagnostics: [{ level: info, marks: 'to="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] |«a»" }
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] |«a», |«b», |«c»" }
    - do: reload
      expect: { shows: "[3] |«a», |«b», |«c»" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
name: a math made from a point of an iteration, in an m, is blank while the iteration is withheld, and comes back where the point was dragged
doenetML: |
    <mathInput name="n" prefill="0"/>
    <graph><repeatForSequence name="r" from="1" to="$n" valueName="i"><point name="A">(<number copy="$i"/>,1)</point></repeatForSequence></graph>
    <p name="p"><m>A_1 = <math extend="$r[1].A" displayDigits="3"/></m>|<m>A_2 = <math extend="$r[2].A" displayDigits="3"/></m></p>
expect: { showsOf: [{ name: p, shows: "A_1 = ＿|A_2 = ＿" }], diagnostics: [{ level: info, marks: '<math extend="$r[1].A" displayDigits="3"/>' }, { level: info, marks: '<math extend="$r[2].A" displayDigits="3"/>' }, { level: info, marks: 'to="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "A_1 = (1, 1)|A_2 = ＿" }] } }
    - { do: drag, name: "r[1].A", to: [-3, 7], expect: { showsOf: [{ name: p, shows: "A_1 = (-3, 7)|A_2 = ＿" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "A_1 = ＿|A_2 = ＿" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "A_1 = (-3, 7)|A_2 = ＿" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "A_1 = (-3, 7)|A_2 = (2, 1)" }] } }
    - { do: drag, name: "r[2].A", to: [5, 9], expect: { showsOf: [{ name: p, shows: "A_1 = (-3, 7)|A_2 = (5, 9)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "to=\"$n\""'
            - 'no info at "<math extend=\"$r[1].A\" displayDigits=\"3\"/>"'
            - 'no info at "<math extend=\"$r[2].A\" displayDigits=\"3\"/>"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
name: two iterations withheld together, each with a point made into a math in an m, both come back where their points were dragged
doenetML: |
    <mathInput name="n" prefill="2"/>
    <graph><repeatForSequence name="r" from="1" to="$n" valueName="i"><point name="A">(<number copy="$i"/>,1)</point></repeatForSequence></graph>
    <p name="p"><m>A_1 = <math extend="$r[1].A" displayDigits="3"/></m>|<m>A_2 = <math extend="$r[2].A" displayDigits="3"/></m></p>
expect: { showsOf: [{ name: p, shows: "A_1 = (1, 1)|A_2 = (2, 1)" }], diagnostics: [{ level: info, marks: '<math extend="$r[1].A" displayDigits="3"/>' }, { level: info, marks: '<math extend="$r[2].A" displayDigits="3"/>' }, { level: info, marks: 'to="$n"' }] }
steps:
    - { do: drag, name: "r[1].A", to: [-3, 7], expect: { showsOf: [{ name: p, shows: "A_1 = (-3, 7)|A_2 = (2, 1)" }] } }
    - { do: drag, name: "r[2].A", to: [5, -4], expect: { showsOf: [{ name: p, shows: "A_1 = (-3, 7)|A_2 = (5, -4)" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "A_1 = ＿|A_2 = ＿" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "A_1 = (-3, 7)|A_2 = (5, -4)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<math extend=\"$r[1].A\" displayDigits=\"3\"/>"'
            - 'no info at "<math extend=\"$r[2].A\" displayDigits=\"3\"/>"'
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
name: a value or index an iteration was dragged to comes back with the iteration, through a reload
doenetML: |
    <mathInput name="b" prefill="3"/>
    <graph>
      <repeatForSequence name="r1" from="1" to="$b" valueName="v" fixed="false"><point name="P">($v,1)</point></repeatForSequence>
      <repeatForSequence name="r2" from="1" to="$b" indexName="i" fixed="false"><point name="P">($i,1)</point></repeatForSequence>
      <group fixed="false"><repeatForSequence name="r3" from="1" to="$b" valueName="v"><point name="P">($v,1)</point></repeatForSequence></group>
      <group fixed="false"><repeatForSequence name="r4" from="1" to="$b" indexName="i"><point name="P">($i,1)</point></repeatForSequence></group>
    </graph>
    <setup><collect from="$r1" componentType="point"/><collect from="$r2" componentType="point"/><collect from="$r3" componentType="point"/><collect from="$r4" componentType="point"/></setup>
    <p name="p">$r1 | $r2 | $r3 | $r4</p>
expect:
    showsOf:
        - { name: p, shows: "(1, 1), (2, 1), (3, 1) | (1, 1), (2, 1), (3, 1) | (1, 1), (2, 1), (3, 1) | (1, 1), (2, 1), (3, 1)" }
    diagnostics:
        - { level: info, marks: 'to="$b"' }
        - { level: info, marks: 'to="$b"' }
        - { level: info, marks: 'to="$b"' }
        - { level: info, marks: 'to="$b"' }
steps:
    - do: drag
      name: r1[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "(1, 1), (7, 8), (3, 1) | (1, 1), (2, 1), (3, 1) | (1, 1), (2, 1), (3, 1) | (1, 1), (2, 1), (3, 1)" }
    - do: drag
      name: r2[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "(1, 1), (7, 8), (3, 1) | (1, 1), (7, 8), (3, 1) | (1, 1), (2, 1), (3, 1) | (1, 1), (2, 1), (3, 1)" }
    - do: drag
      name: r3[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "(1, 1), (7, 8), (3, 1) | (1, 1), (7, 8), (3, 1) | (1, 1), (7, 8), (3, 1) | (1, 1), (2, 1), (3, 1)" }
    - do: drag
      name: r4[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "(1, 1), (7, 8), (3, 1) | (1, 1), (7, 8), (3, 1) | (1, 1), (7, 8), (3, 1) | (1, 1), (7, 8), (3, 1)" }
    - do: typeMath
      name: b
      value: "1"
      expect:
          showsOf:
              - { name: p, shows: "(1, 1) | (1, 1) | (1, 1) | (1, 1)" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "(1, 1) | (1, 1) | (1, 1) | (1, 1)" }
    - do: typeMath
      name: b
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "(1, 1), (7, 8), (3, 1) | (1, 1), (7, 8), (3, 1) | (1, 1), (7, 8), (3, 1) | (1, 1), (7, 8), (3, 1)" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$b\""'
    cells:
        ref: "#4847, #3798"
        reason: "fixed=\"false\" is ignored: the value or index takes no change; no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$b\""'
```

```yaml case
name: points written from copies of a repeat's value, and from a copy of a number that reads it, take a drag except where the copied number reads the value, and come back as they were
principle: [INHERITANCE-2.3, COPIES-1.6, COPIES-1.5]
doenetML: |
    <setup><number name="n">0</number><sequence name="s" from="1" to="$n"/></setup><updateValue name="to0" target="$n" newValue="0"/><updateValue name="to1" target="$n" newValue="1"/><updateValue name="to2" target="$n" newValue="2"/><graph name="gr"><point>(8,8)</point><repeat name="r" for="$s" valueName="i">
        <setup><number name="i2" copy="$i"/><number name="iv" copy="$i.value"/><number name="k">$i+4</number></setup>
        <point name="A" x="$i2" y="$iv+1"/><point name="B">(<number copy="$i"/>+2, <number copy="$i.value"/>+3)</point><point name="C">(<number copy="$k"/>, <number copy="$k.value"/>+1)</point>
    </repeat></graph>
    <p name="p"><collect componentType="point" from="$gr"/></p>
expect: { showsOf: [{ name: p, shows: "(8,8)" }] }
steps:
    - { do: click, name: to1, expect: { showsOf: [{ name: p, shows: "(8,8), (1,2), (3,4), (5,6)" }] } }
    - { do: drag, name: "r[1].A", to: [9, 0], expect: { showsOf: [{ name: p, shows: "(8,8), (9,0), (3,4), (5,6)" }] } }
    - { do: drag, name: "r[1].B", to: [1, 8], expect: { showsOf: [{ name: p, shows: "(8,8), (9,0), (1,8), (5,6)" }] } }
    - { do: drag, name: "r[1].C", to: [7, 2], expect: { showsOf: [{ name: p, shows: "(8,8), (9,0), (1,8), (5,2)" }] } }
    - { do: click, name: to2, expect: { showsOf: [{ name: p, shows: "(8,8), (9,0), (1,8), (5,2), (2,3), (4,5), (6,7)" }] } }
    - { do: drag, name: "r[2].A", to: [0, 10], expect: { showsOf: [{ name: p, shows: "(8,8), (9,0), (1,8), (5,2), (0,10), (4,5), (6,7)" }] } }
    - { do: drag, name: "r[2].B", to: [9, 1], expect: { showsOf: [{ name: p, shows: "(8,8), (9,0), (1,8), (5,2), (0,10), (9,1), (6,7)" }] } }
    - { do: drag, name: "r[2].C", to: [2, 8], expect: { showsOf: [{ name: p, shows: "(8,8), (9,0), (1,8), (5,2), (0,10), (9,1), (6,8)" }] } }
    - { do: click, name: to0, expect: { showsOf: [{ name: p, shows: "(8,8)" }] } }
    - { do: click, name: to2, expect: { showsOf: [{ name: p, shows: "(8,8), (9,0), (1,8), (5,2), (0,10), (9,1), (6,8)" }] } }
```

```yaml case
name: the only answer of a repeat, submitted, comes back submitted after a reload with no iteration, and just submitted
principle: SAVING-2.1
doenetML: |
    <setup><number name="n">1</number></setup><updateValue name="to0" target="$n" newValue="0"/><updateValue name="to1" target="$n" newValue="1"/><p name="c">$n</p>
    <section name="s"><repeatForSequence valueName="v" length="$n" name="r"><p>$v + $v = <answer name="ans">2$v</answer></p></repeatForSequence></section>
expect: { showsOf: [{ name: c, shows: "1" }, { name: s, shows: "1 + 1 = [answer]" }] }
steps:
    - { do: typeMath, name: "r[1].ans", value: "2", expect: { references: [{ ref: "$r[1].ans.creditAchieved", value: 0 }, { ref: "$r[1].ans.justSubmitted", value: false }] } }
    - { do: submit, name: "r[1].ans", expect: { references: &done [{ ref: "$r[1].ans.creditAchieved", value: 1 }, { ref: "$r[1].ans.justSubmitted", value: true }] } }
    - { do: reload, expect: { showsOf: [{ name: c, shows: "1" }, { name: s, shows: "1 + 1 = [answer]" }], references: *done } }
    - { do: click, name: to0, expect: { showsOf: [{ name: c, shows: "0" }, { name: s, shows: "" }] } }
    - { do: reload, expect: { showsOf: [{ name: c, shows: "0" }, { name: s, shows: "" }] } }
    - { do: click, name: to1, expect: { showsOf: [{ name: c, shows: "1" }, { name: s, shows: "1 + 1 = [answer]" }], references: *done } }
```

```yaml case
name: a point dragged in a graph changes how many iterations a repeat has, in the graph and below it, through a reload
doenetML: |
    <graph><point name="P">(3,0)</point><repeat name="r" for="$s" valueName="v"><point name="Q">($v, 1)</point></repeat></graph>
    <setup><sequence name="s" from="1" to="$P.x"/></setup><repeat for="$s" valueName="v"><p>Item <number>$v</number></p></repeat>
expect: { shows: "[graph: point, point, point, point] Item 1 Item 2 Item 3" }
steps:
    - { do: drag, name: P, to: [2, 0], expect: { shows: "[graph: point, point, point] Item 1 Item 2" } }
    - { do: drag, name: P, to: [5, 0], expect: { shows: "[graph: point, point, point, point, point, point] Item 1 Item 2 Item 3 Item 4 Item 5" } }
    - { do: reload, expect: { shows: "[graph: point, point, point, point, point, point] Item 1 Item 2 Item 3 Item 4 Item 5" } }
```

```yaml case
name: an index a drag wrote stays with its iteration as the repeat's from and step change and change back
doenetML: |
    <mathInput name="a" prefill="1"/><mathInput name="s" prefill="1"/>
    <graph><repeatForSequence name="r" from="$a" length="3" step="$s" indexName="i" fixed="false"><point name="P">($i,1)</point></repeatForSequence></graph>
expect:
    renders: { "r[1].P": { coords: [1, 1] }, "r[2].P": { coords: [2, 1] }, "r[3].P": { coords: [3, 1] } }
    diagnostics: [{ level: info, marks: 'from="$a"' }, { level: info, marks: 'step="$s"' }]
steps:
    - { do: drag, name: "r[2].P", to: [7, 1], expect: { renders: { "r[2].P": { coords: [7, 1] } } } }
    - { do: typeMath, name: a, value: "2", expect: { renders: { "r[1].P": { coords: [1, 1] }, "r[2].P": { coords: [7, 1] }, "r[3].P": { coords: [3, 1] } } } }
    - { do: typeMath, name: a, value: "1", expect: { renders: { "r[2].P": { coords: [7, 1] } } } }
    - { do: typeMath, name: s, value: "2", expect: { renders: { "r[2].P": { coords: [7, 1] } } } }
    - { do: typeMath, name: s, value: "1", expect: { renders: { "r[2].P": { coords: [7, 1] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load, where a reader could leave something missing or unusable"
        fails:
            - 'no info at "from=\"$a\""'
            - 'no info at "step=\"$s\""'
    cells:
        ref: "#5180"
        reason: "no info at load, where a reader could leave something missing or unusable"
        fails:
            - 'no info at "from=\"$a\""'
            - 'no info at "step=\"$s\""'
```

### REPEATS-2.1: a repeat's `for` holds one type, decided at load

**Rule.** The items of a `for` are found as a `<sort>`'s are (LISTS-2.5): literal text is cut into
items (LISTS-1.6), a list or a collection is its items, a `<group>` or iteration holding one
component stands for that component, one holding several is one item, and what holds nothing is no
item (VALUES-1.7). The items have one
type, found from the DoenetML (TYPES-1.1); with no `type` written, items of more than one type are
an error at load, at the `for`, shown in place of the iterations. So is `for=""`, which gives no
items; a `for` that refers to a list that is empty isn't, and makes no iterations.
- Integer, number and math count as one type, and `$v` is the widest present.
- Several components held together are content, so they share a `for` with `<p>`s.
- `type` types the literals, and when written it converts every item of another value type, as on
  a `<list>` (LISTS-2.5, LISTS-2.8): `<text name="t">5</text><repeat type="number" for="1 $t"
  valueName="v">…</repeat>` runs over 1 and 5.
- So `$v` has one type in every iteration, and what is written inside is checked at load like any
  other reference.
- A name after `$v`, when the items each hold several components, follows CHOICES-1.5: `$v.P`
  names the `P` of each item when every item names one, with one type. When an item names none,
  `$v.P` is an error at load in every iteration; two types are an error too. A repeat's
  iterations name the same components, so a repeat over another repeat goes over records.

**Examples.**
| Written | Result |
|---|---|
| `<text name="t">hi</text><repeat for="2 $t" valueName="v"><p>$v</p></repeat>` | an error at `for="2 $t"` (today `e0081`): shows `hi`, then an error box |
| the same, with `type="text"` on the repeat | shows `hi`, `2`, `hi` |
| `<text name="t">5</text><repeat type="number" for="1 $t" valueName="v"><number>$v+1</number></repeat>` | shows `5`, `2`, `6` |
| `<number name="n">3</number><repeat for="$n x" valueName="v"><math>$v + 1</math></repeat>` | shows `3`, `3 + 1`, `x + 1` |
| `<group name="g"><text>a</text><text>b</text></group><repeat for="$g" valueName="v"><p>item: $v</p></repeat>` | one iteration: shows `ab`, `item: ab` |
| `<repeat name="data" for="1 2" valueName="k"><number name="P">$k^2</number><text name="L">P$k</text></repeat><repeat for="$data" valueName="d"><p>$d.P is labelled $d.L.</p></repeat>` | the second repeat shows `1 is labelled P1.` and `4 is labelled P2.` |
| `<group name="g1"><math name="P">1</math><text>a</text></group><group name="g2"><math>2</math><text>b</text></group><repeat for="$g1 $g2" valueName="d"><p>$d.P</p></repeat>` | an error at `$d.P` (today `e0093`): an error box in each iteration |

**Exceptions.** Graphical objects whose tags have no common tag an author can write (a point and
a line) are not one type: write a repeat for each. Objects of tags built on one common tag are of
the nearest such tag (LISTS-2.5): a `<rectangle>` and a `<triangle>` are polygons. A property after a collection is the collection's own, not each item's, so
every item's property is read with a repeat over it or by index (`$r[2].P`); a slice for every
item (`$r[:].P`) is not available: LISTS-2.3.

**Related.** LISTS-2.5, LISTS-2.8, LISTS-1.6, TYPES-1.1, REFERENCES-2.2, CHOICES-1.5.

**Status.** Known violations: #2569 (`$r[2].d.P`, a name after the value from outside the iteration,
names nothing, and its suggestion names nothing either; a property after a repeat in error adds a
warning), #4391 (the JavaScript core: a `type` written on a repeat doesn't convert an item of
another type, `e0081`), #3826 (the cells core: an item of `for` that isn't of the `type` written is
no error), #5234 (the JavaScript core: a warning, or nothing, where the diagnostic is an error at
the attribute).

**Cases.**

```yaml case
name: items of more than one type are an error at load
doenetML: <text name="t">hi</text><repeat for="2 $t" valueName="v"><p>$v</p></repeat>
expect:
    shows: hi ⟦e0081⟧
    diagnostics:
        - { level: error, marks: for="2 $t", code: doenet-e0081 }
```

```yaml case
name: type types the literals and every item
doenetML: <text name="t">hi</text><repeat for="2 $t" type="text" valueName="v"><p>$v</p></repeat>
expect: { shows: hi 2 hi }
```

```yaml case
name: a written type converts an item of another type, as on a list
doenetML: <setup><text name="t">5</text></setup><p><repeat type="number" for="1 $t" valueName="v"><number>$v+1</number></repeat></p>
expect:
    shows: "2, 6"
    diagnostics: []
expectedFailures:
    js:
        ref: "#4391"
        reason: "e0081 at the for"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0081 at "for=\"1 $t\""'
```

```yaml case
name: a number and a math are one type, and the value is a math
doenetML: <number name="n">3</number><repeat for="$n x" valueName="v"><math>$v + 1</math></repeat>
expect: { shows: "3 3+1, x+1" }
```

```yaml case
name: a group of several is one item
doenetML: '<group name="g"><text>a</text><text>b</text></group><repeat for="$g" valueName="v"><p>item: $v</p></repeat>'
expect: { shows: "ab item: ab" }
expectedFailures:
    cells:
        ref: "#5160"
        reason: "a group of several is its children, not one item"
        fails:
            - "after the load: shows"
```

```yaml case
name: a repeat over another repeat goes over records
doenetML: <repeat name="data" for="1 2" valueName="k"><number name="P">$k^2</number><text name="L">P$k</text></repeat><repeat for="$data" valueName="d"><p>$d.P is labelled $d.L.</p></repeat>
expect: { shows: "1 P1, 4 P2 1 is labelled P1. 4 is labelled P2." }
```

```yaml case
name: a name after the value that an item lacks is an error at load
doenetML: <group name="g1"><math name="P">1</math><text>a</text></group><group name="g2"><math>2</math><text>b</text></group><repeat for="$g1 $g2" valueName="d"><p>$d.P</p></repeat>
expect:
    shows: 1a 2b ⟦e0093⟧ ⟦e0093⟧
    diagnostics:
        - { level: error, marks: $d.P, code: doenet-e0093 }
```

```yaml case
name: "an index into a shuffle in a for is one of its items, of their type"
doenetML: <shuffle name="sh"><boolean>true</boolean><boolean>true</boolean></shuffle><repeat for="$sh[2] $sh[1]" valueName="v"><p><list>$v</list></p></repeat>
expect:
  shows: "true, true true true"
```

```yaml case
name: "an index beside a text in a for is an error, as the whole collection is"
doenetML: <text name="t">hi</text><sort name="so">3 1 2</sort><repeat for="$so[2] $t" valueName="v"><p>$v</p></repeat>
expect:
  shows: "hi 1, 2, 3 ⟦e0081⟧"
  diagnostics:
    - { level: error, marks: 'for="$so[2] $t"', code: doenet-e0081 }
```

```yaml case
name: "an index into a sort of maths in a for of type text is read as a text"
doenetML: <sort name="so">3 1 2</sort><repeat type="text" for="$so[2]" valueName="v"><p>$v</p></repeat>
expect:
  shows: "1, 2, 3 2"
  diagnostics: []
expectedFailures:
    js:
        ref: "#4391"
        reason: "e0081 at the for"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0081 at "for=\"$so[2]\""'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a property after the value, when each item holds several components, is an error at load
doenetML: |
    <repeatForSequence from="1" to="2" valueName="v" name="Ps"><number>$v</number><point name="P">($v,0)</point></repeatForSequence>
    <p><repeat for="$Ps" valueName="w">$w.x</repeat></p>
expect:
    shows: "1 (1,0), 2 (2,0) ⟦⟧, ⟦⟧"
    diagnostics:
        - { level: error, marks: $w.x }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning (w0193) and a blank in each iteration, not an error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$w.x"'
            - 'after the load: unexpected warning doenet-w0193 at "$w.x"'
```

```yaml case
name: an integer, a number, a literal and a math are one type
doenetML: <setup><integer name="k">2</integer><number name="n">3</number><math name="m">x</math></setup><p><repeat for="$k $n 5 $m" valueName="v">$v</repeat></p>
expect: { shows: "2, 3, 5, x" }
```

```yaml case
name: points are one type, and a property after the value is each point's
doenetML: <setup><point name="A">(1,2)</point><point name="B">(3,4)</point></setup><p><repeat for="$A $B" valueName="v">$v.x</repeat></p>
expect: { shows: "1, 3" }
```

```yaml case
name: a paragraph and a group of paragraphs are content, one type
doenetML: <setup><p name="a">one</p><group name="g"><p>two</p><p>three</p></group></setup><repeat for="$a $g" valueName="v"><div>$v</div></repeat>
expect: { shows: "one two three" }
```

```yaml case
name: a group holding one list stands for the list
doenetML: <setup><list name="l">1 2 3</list><group name="one">$l</group></setup><p><repeat for="$one" valueName="v">[$v]</repeat></p>
expect: { shows: "[1], [2], [3]" }
```

```yaml case
principle: CHOICES-1.5
name: a property after a name after the value
doenetML: <repeat name="data" for="1 2" valueName="k"><point name="P">($k, 0)</point><text name="L">P$k</text></repeat><p><repeat for="$data" valueName="d">$d.P.x</repeat></p>
expect: { shows: "(1,0) P1, (2,0) P2 1, 2" }
```

```yaml case
principle: CHOICES-1.5
name: a name after the value that items declare with two tags is an error at load
doenetML: <setup><group name="a"><point name="P">(1,2)</point><text>x</text></group><group name="b"><text name="P">y</text><text>z</text></group></setup><repeat for="$a $b" valueName="d"><p>$d.P</p></repeat>
expect:
    shows: "⟦e0094⟧ ⟦e0094⟧"
    diagnostics:
        - { level: error, marks: $d.P, code: doenet-e0094 }
```

```yaml case
principle: CHOICES-1.5
name: a name after the value that an option of a select lacks is an error at load
doenetML: <setup><select name="s"><option><point name="P">(1,2)</point><text>x</text></option><option><point name="Q">(3,4)</point><text>y</text></option></select></setup><repeat for="$s" valueName="d"><p>$d.P</p></repeat>
expect:
    shows: "⟦e0093⟧"
    diagnostics:
        - { level: error, marks: $d.P, code: doenet-e0093 }
```

```yaml case
principle: CHOICES-1.5
name: a name after the value that a later item lacks is an error after a repeat's iterations too
doenetML: <setup><repeat name="t" for="1 2" valueName="k"><point name="P">($k,0)</point><text>z</text></repeat><group name="b"><text name="Q">y</text><text>z</text></group></setup><repeat for="$t $b" valueName="d"><p>$d.P</p></repeat>
expect:
    shows: "⟦e0093⟧ ⟦e0093⟧ ⟦e0093⟧"
    diagnostics:
        - { level: error, marks: $d.P, code: doenet-e0093 }
```

```yaml case
name: an empty group in for is no item, nor is a group whose composites hold nothing
doenetML: <setup><group name="e"/><group name="none"><conditionalContent><case condition="false"><point name="P">(1,0)</point></case></conditionalContent><conditionalContent><case condition="false"><text>a</text></case></conditionalContent></group><group name="g"><point name="P">(1,0)</point><text>z</text></group></setup><p><repeat name="r" for="$e $g" valueName="d">[$d.P]</repeat></p><p>$r.numItems</p><p><repeat name="r2" for="$none $g" valueName="d">[$d.P]</repeat></p><p>$r2.numItems</p>
expect: { shows: "[(1,0)] 1 [(1,0)] 1" }
```

```yaml case
principle: REFERENCES-2.2
name: the value is typed, so a tag made from it is checked at load
doenetML: <setup><text name="t">hi</text><number name="n">3</number></setup><p><repeat for="$t" valueName="v"><point extend="$v"/></repeat></p><p><repeat for="$n" valueName="v"><number extend="$v"/></repeat></p><p><repeat for="$n" valueName="v"><sort>$v <text>hi</text></sort></repeat></p>
expect:
    shows: "⟦e0065⟧ 3 ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <point extend="$v"/>, code: doenet-e0065 }
        - { level: error, marks: <sort>$v <text>hi</text></sort>, code: doenet-e0076 }
```

```yaml case
principle: REFERENCES-1.6
name: an item that extends a group and adds a child holds it
doenetML: |
    <setup><group name="g"><text name="P">a</text><text name="Q">b</text></group><group name="h" extend="$g"><text name="R">c</text></group><group name="k"><text name="R">x</text><text>y</text></group></setup>
    <p><repeat for="$h" valueName="d" name="r">[$d]</repeat></p>
    <p><repeat for="$h $k" valueName="d">[$d.R]</repeat></p>
    <p>$r[1].d</p>
expect: { shows: "[abc] [c], [x] abc" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a group of several values in for is iterated child by child ([a], [b], [c]; parked on #4057)"
        fails:
            - "after the load: shows"
```

```yaml case
name: a group of one that an extend adds to holds several, so it is content
doenetML: <setup><group name="g"><math>1</math></group><group name="h" extend="$g"><text>x</text></group></setup><p><repeat for="$h 5" valueName="d">[$d]</repeat></p>
expect:
    shows: "⟦e0081⟧"
    diagnostics:
        - { level: error, marks: for="$h 5", code: doenet-e0081 }
```

```yaml case
principle: CHOICES-1.5
name: a name after the value keeps naming its component while a case in the item shows nothing
doenetML: |
    <booleanInput name="b"/>
    <setup><group name="g"><math name="P">1</math><conditionalContent><case condition="$b"><math>9</math></case></conditionalContent></group></setup>
    <p><repeat for="$g" valueName="d">[$d.P]</repeat></p>
expect: { shows: "[false] [1]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [1]" }
expectedFailures:
    js:
        ref: "#3827"
        reason: "while the case shows nothing, $d.P is a blank: the item is taken as its one shown math"
        fails:
            - "after the load: shows"
```

```yaml case
principle: CHOICES-1.5
name: a name after the value that an item of a shuffle lacks is an error at load
doenetML: <setup><shuffle name="sh"><group><point name="P">(1,0)</point><text>z</text></group><group><text name="Q">y</text><text>z</text></group></shuffle></setup><repeat for="$sh" valueName="d"><p>$d.P</p></repeat>
expect:
    shows: "⟦e0093⟧ ⟦e0093⟧"
    diagnostics:
        - { level: error, marks: $d.P, code: doenet-e0093 }
```

```yaml case
principle: CHOICES-1.5
name: a name after the value that a later item lacks is an error after the iterations of a repeat of one group too
doenetML: <setup><repeat name="t" for="1 2" valueName="k"><group><point name="P">($k,0)</point><text>z</text></group></repeat><group name="b"><text name="Q">y</text><text>z</text></group></setup><repeat for="$t $b" valueName="d"><p>$d.P</p></repeat>
expect:
    shows: "⟦e0093⟧ ⟦e0093⟧ ⟦e0093⟧"
    diagnostics:
        - { level: error, marks: $d.P, code: doenet-e0093 }
```

```yaml case
name: a group of components of different types, and a group holding a group, are each one item
doenetML: |
    <setup><group name="h"><point>(1,2)</point><number>3</number></group><group name="nested"><group><math>1</math><math>2</math></group><math>5</math></group></setup>
    <p><repeat for="$h" valueName="v" indexName="i">[$i: $v]</repeat></p>
    <p><repeat for="$nested" valueName="v">[$v]</repeat></p>
expect: { shows: "[1: (1,2)3] [125]" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a group holding a group, of values, is iterated child by child ([1], [2], [5]; parked on #4057)"
        fails:
            - "after the load: shows"
```

```yaml case
name: a name after a repeat's value, in a list, reports nothing more when the repeat's for is the error, and with a type written is an error of its own
principle: DIAGNOSTICS-2.4
doenetML: |
    <text name="t">a</text><list name="l">1 a</list>
    <p><repeat for="1 $t" valueName="d"><list>$d.P</list></repeat></p>
    <p><repeat for="$l" type="text" valueName="e"><list>$e.P</list></repeat></p>
expect:
    diagnostics:
        - { level: error, marks: for="1 $t", code: doenet-e0081 }
        - { level: error, marks: $e.P, quotes: [$e.P], code: doenet-e0106 }
expectedFailures:
    js:
        ref: "#4391"
        reason: "a type written on a repeat doesn't convert: e0081 at its for, and nothing at `$e.P`"
        fails:
            - 'after the load: no error at "$e.P" quoting ["$e.P"]'
            - 'after the load: unexpected error doenet-e0081 at "for=\"$l\""'
```

```yaml case
name: a type written on a repeat converts an empty list of another type, which makes no iterations
principle: LISTS-1.8
doenetML: |
    <list name="tl" type="text"/><list name="ml" type="math"/><list name="e"/>
    <p>[<repeat for="$tl" type="math" valueName="v"><point extend="$v"/></repeat>]</p>
    <p>[<repeat for="$ml" type="text" valueName="w"><point extend="$w"/></repeat>]</p>
    <p>[<repeat for="$e" type="text" valueName="u"><point extend="$u"/></repeat>]</p>
expect: { shows: "[] [] []" }
expectedFailures:
    js:
        ref: "#4391"
        reason: "a type written on a repeat doesn't convert: e0081 at each for"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0081 at "for=\"$tl\""'
            - 'after the load: unexpected error doenet-e0081 at "for=\"$ml\""'
            - 'after the load: unexpected error doenet-e0081 at "for=\"$e\""'
```

```yaml case
name: a repeat's for holding a reference that names nothing gives only the reference's error, whatever type says
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.7]
doenetML: |
    <list name="e"/>
    <group name="g">$nothing</group>
    <repeat for="$nothing" type="text" valueName="v"><point extend="$v"/></repeat>
    <repeat for="$g" type="text" valueName="x"><point extend="$x"/></repeat>
    <repeat for="$e $nothing" type="text" valueName="w"><point extend="$w"/></repeat>
expect:
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
        - { level: error, marks: $nothing, code: doenet-e0104 }
        - { level: error, marks: $nothing, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#4391"
        reason: "a type written on a repeat doesn't convert: e0081 at the for of the empty list and the blank"
        fails:
            - 'after the load: unexpected error doenet-e0081 at "for=\"$e $nothing\""'
```

```yaml case
name: a repeat of texts written with type math runs over maths
principle: repeat.type
doenetML: <setup><list name="tl" type="text">a b</list></setup><p><repeat type="math" for="$tl" valueName="v"><math>$v + 1</math></repeat></p>
expect: { shows: "a + 1, b + 1", diagnostics: [] }
expectedFailures:
    js:
        ref: "#4391"
        reason: "e0081 at the for"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0081 at "for=\"$tl\""'
```

```yaml case
name: a repeat's for written empty is an error at it, and one that refers to an empty list isn't
principle: ATTRIBUTES-1.1
doenetML: |
    <setup><list name="l" type="math"/></setup><p name="p">[<repeat for="" valueName="v">$v</repeat>]</p><p name="q">[<repeat for="$l" valueName="v">$v</repeat>]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[]" }], diagnostics: [{ level: error, marks: 'for=""' }] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "the error is at the whole repeat"
        fails:
            - 'after the load: no error at "for=\"\""'
            - 'after the load: unexpected error doenet-e0072 at "<repeat for=\"\" valueName=\"v\">$v</repeat>"'
```

---

## Tier 3

- **`fixed="false"` on a repeat** lets a reader drag its value and index (#2229). The reference
  pages don't document it.
- **Whether the JavaScript core reuses or rebuilds an iteration** when the `for` changes, and
  whether it builds a repeat of single values as one list component, are not something an author
  can tell apart (PLACEMENT's Tier 3, LISTS-2.2). Its tests of a repeat that once rebuilt without
  end (#2319), and of documents that once crashed it, pin how it is built.
- **The typed list tags** (`<mathList>`, `<numberList>`, …) in a `for` are lists like `<list>`, and
  are being phased out.
