# Placement: content sits where its tag is written

Content a tag produces appears where the tag is written, and the tags that are mostly that rule:
`<group>`, `<module>`, `<setup>` and `<solution>`. Lists, repeats and choices have their own
documents: [lists.md](lists.md), [repeats.md](repeats.md), [choices.md](choices.md).

Part of the [DoenetML principles](README.md). `PLACEMENT-1.n` are Tier 1, author guarantees;
`PLACEMENT-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript
core and the cells core. A result reads "shows" for what the rendered document shows, `[…]` for an
input's value and `＿` for a blank. A diagnostic is given by its level and
the text it marks; its code is today's, and a maintainer may change it (DIAGNOSTICS, Tier 3).

These principles are stated tag by tag, by what each tag shows ("a repeat shows its content once
per item, where the repeat is written"), so that each can be taught with its own tag. No author
needs a word for the tags that show content made from what is written in them.

---

### PLACEMENT-1.1: content a tag produces appears where the tag is written

**Rule.** What a `<group>`, `<module>`, `<repeat>`, `<select>`, `<conditionalContent>`, `<collect>`
or `<sort>` shows appears where the tag is written, in the order written, and the tag around it
reads it as if it had been written there: a `<p>` shows it, a `<math>` reads it as part of its
expression, a `<list>` as its items. That holds whatever the tag holds and wherever it is, also
inside a tag that reads its content as one value. An attribute that sets how a tag shows its
content (`asList`, to be named `displayWithCommas`) never changes that value: a `<group>`'s value
is its content, with or without commas.

**Examples.**
| Written | Result |
|---|---|
| `<p>a<group><text>b</text> <math>x</math></group>c</p>` | shows `ab xc` |
| `<math>1 + <group>2 3</group></math>` | shows `1 + 2 3`: the product `2 * 3`, added to 1 |
| `<math>1 + <select><option><math>2</math></option></select></math>` | shows `1 + 2` |
| `<math>(<repeat for="1 2 3" valueName="v">$v</repeat>)</math>` | shows `(1, 2, 3)` |
| `<list type="number"><repeat for="1 2" valueName="v"><number>$v</number></repeat> 5</list>` | shows `1, 2, 5` |
| `<booleanInput name="b"/><p>a<conditionalContent><case condition="$b"><text>b</text></case></conditionalContent>c</p>` | shows `[false] ac`; checking `b` shows `[true] abc` |
| `<math>(<group asList><math>x</math><math>t</math></group>)</math>` | shows `x t`, the product, as without `asList` |

**Exceptions.**
- Several items that a tag repeats, picks or gathers are a list: they show with commas, and in a
  `<math>` outside brackets a list is a blank: LISTS-1.1.
- In a `<list>`, a `<sort>`, a `<shuffle>` or any tag that computes over a list, a `<group>` of
  several components is one item, not its components: LISTS-2.5.
- A `<group>` of several where one value is read other than in the content of a `<math>`, a
  `<number>`, an `<integer>`, a `<text>` or a `<boolean>` is a type mismatch: REFERENCES-1.3.
- A `<setup>` shows nothing, wherever it is written: PLACEMENT-1.4.
- Which names inside such a tag can be reached from outside it: NAMES-1.4, CHOICES-1.5.

**Related.** PLACEMENT-1.2, PLACEMENT-1.4, LISTS-1.1, LISTS-2.4, LISTS-2.5, VALUES-1.1.

**Status.** Known violations: #2747 (`asList` makes a `<group>` in a `<math>` a list), #5318 (the
cells core: a `<module>` in a `<math>` is a blank).

**Cases.**

```yaml case
name: what a group holds shows in its place
doenetML: <p>a<group><text>b</text> <math>x</math></group>c</p>
expect: { shows: ab xc }
```

```yaml case
name: a group in a math is read as part of its expression
doenetML: <math>1 + <group>2 3</group></math>
expect: { shows: 1 + 2 3 }
```

```yaml case
name: a pick in a math is read as part of its expression
doenetML: <math>1 + <select><option><math>2</math></option></select></math>
expect: { shows: 1 + 2 }
```

```yaml case
name: a repeat in brackets in a math is its items
doenetML: <math>(<repeat for="1 2 3" valueName="v">$v</repeat>)</math>
expect: { shows: "(1, 2, 3)" }
```

```yaml case
name: a repeat in a list is its items
doenetML: <list type="number"><repeat for="1 2" valueName="v"><number>$v</number></repeat> 5</list>
expect: { shows: "1, 2, 5" }
```

```yaml case
name: the case shown appears where the conditionalContent is written
doenetML: <booleanInput name="b"/><p>a<conditionalContent><case condition="$b"><text>b</text></case></conditionalContent>c</p>
expect: { shows: "[false] ac" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] abc" }
```

```yaml case
name: asList does not change a group's value in a math
doenetML: <math>(<group asList><math>x</math><math>t</math></group>)</math>
expect:
    shows: x t
    diagnostics: [{ level: warning, marks: asList }]
expectedFailures:
    js:
        ref: "#2747, #2845"
        reason: "the group is the list x, t: shows (x, t); and asList is read with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList"'
```

```yaml case
principle: PLACEMENT-1.4
name: a setup in a math adds nothing to it
doenetML: <math>1+<setup><number name="n">5</number></setup>2</math>
expect: { shows: 1 + 2 }
```

```yaml case
principle: ANSWERS-1.3
name: an award a group, a select, a repeat or a case holds in an answer is the answer's award
doenetML: |
    <answer name="a1"><group><award><math>1</math></award></group></answer>
    <answer name="a2"><select numToSelect="1"><option><award><math>1</math></award></option></select></answer>
    <answer name="a3"><repeat for="1 2" valueName="v"><award>$v</award></repeat></answer>
    <answer name="a4"><conditionalContent condition="true"><award><math>1</math></award></conditionalContent></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: submit, name: a1, expect: { shows: "[answer] [answer] [answer] [answer] 1 0 0 0" } }
    - { do: typeMath, name: a2, value: "1", expect: {} }
    - { do: submit, name: a2, expect: { shows: "[answer] [answer] [answer] [answer] 1 1 0 0" } }
    - { do: typeMath, name: a3, value: "2", expect: {} }
    - { do: submit, name: a3, expect: { shows: "[answer] [answer] [answer] [answer] 1 1 1 0" } }
    - { do: typeMath, name: a4, value: "1", expect: {} }
    - { do: submit, name: a4, expect: { shows: "[answer] [answer] [answer] [answer] 1 1 1 1" } }
```

```yaml case
principle: ANSWERS-1.3
name: an award a group holds in a text answer reads its text as text
doenetML: <answer name="a"><textInput/><group><award>hello</award></group></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeText, name: a, value: hello, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

```yaml case
name: a repeat of rows in a matrix makes its rows, each read with the row's splitSymbols
doenetML: |
    <p name="p"><matrix name="B"><repeat for="1 2" valueName="v"><row splitSymbols="false">$v xy</row></repeat></matrix></p>
expect: { showsOf: [{ name: p, shows: '\begin{bmatrix} 1 & \operatorname{xy} \ 2 & \operatorname{xy} \end{bmatrix}' }] }
expectedFailures:
    cells:
        ref: "#5093"
        reason: "the matrix is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-no-default-prop at "<matrix name=\"B\"><repeat for=\"1 2\" valueName=\"v\"><row splitSymbols=\"false\">$v xy</row></repeat></matrix>"'
```

```yaml case
name: a module in a math is what it holds, written there or by reference
doenetML: <setup><module name="m"><math>1</math></module></setup><p name="p"><math><module><math>1</math></module> + 2</math> <math>$m + 3</math></p>
expect: { showsOf: [{ name: p, shows: "1 + 2 1 + 3" }] }
expectedFailures:
    cells:
        ref: "#5318"
        reason: "a module is a blank in a math, with a warning"
        fails:
            - "after the load: p shows"
            - 'unexpected warning doenet-w0203 at "<module><math>1</math></module>"'
            - 'unexpected warning doenet-w0203 at "$m"'
```

```yaml case
principle: PLACEMENT-1.4
name: in a list, a setup adds nothing, and a sort, a shuffle or a repeat its items
doenetML: <p name="q"><list type="number"><setup><number name="m">3</number></setup>1 2</list> | <list type="number"><sort>3 1 2</sort> 5</list> | <list type="number"><shuffle>4 4 4</shuffle> 6</list> | <list type="number"><repeat for="1 2" valueName="v">$v</repeat> 7</list></p>
expect: { showsOf: [{ name: q, shows: "1, 2 | 1, 2, 3, 5 | 4, 4, 4, 6 | 1, 2, 7" }] }
```

```yaml case
name: the points of an intersection are drawn in the graph it is written in, and a split's pieces are texts in the paragraph
doenetML: <graph><line name="l1">y=x</line><line name="l2">y=-x</line><intersection name="i">$l1 $l2</intersection></graph><p name="p"><split name="s">a b</split></p><p name="q">$i[1] $s[1]</p>
expect: { shows: "[graph: line, line, point] a, , b (0, 0) a" }
```

### PLACEMENT-1.2: a `<group>` is its children

**Rule.** A `<group>` shows what is written in it, in its place, and adds nothing of its own:
no box, no line, no value but its content. An `extend` of a group shows the same children again,
and children written inside the extend come after them. Neither a `<group>` nor a `<module>` has an
attribute that says when its children are there: `rendered` on one is an attribute the tag doesn't
have (DIAGNOSTICS-2.8). Write its content in a `<conditionalContent>`, or write `hide` on it.

**Examples.**
| Written | Result |
|---|---|
| `<group name="g"><text>a</text></group><group extend="$g"><text>b</text></group>` | shows `a a b` |
| `<booleanInput name="r"/><group rendered="$r"><p>a</p></group><p>b</p>` | shows `[false] a`, an error box, then `b`: an error at `rendered="$r"` |
| `<booleanInput name="r" prefill="true"/><group name="g"><conditionalContent condition="$r"><mathInput name="mi"/></conditionalContent></group><group extend="$g"/>` | shows `[true] [] []`; typing `5` into the first shows `[true] [5] [5]`; unchecking `r` shows `[false]`; checking it again shows `[true] [5] [5]` |

**Exceptions.**
- A group holding one component stands for it; an empty group shows nothing, bare or by
  reference; a group made from a component that isn't a group is an error: LISTS-2.4.
- Commas between a group's items: LISTS-1.1.
- What an extend of another tag may add: REFERENCES-1.6, REFERENCES-1.9.

**Related.** PLACEMENT-1.1, PLACEMENT-1.3, LISTS-2.4, REFERENCES-1.6, SAVING-1.1.

**Status.** Known violation: #5406 (`rendered` is still read: by both cores on a `<group>`, and by
the JavaScript core on a `<module>`).

**Cases.**

```yaml case
name: an extend of a group adds its children after the group's
doenetML: <group name="g"><text>a</text></group><group extend="$g"><text>b</text></group>
expect: { shows: a a b }
```

```yaml case
name: rendered on a group is an attribute it doesn't have, an error at it, and the group shows its content whatever it holds
principle: DIAGNOSTICS-2.8
doenetML: <booleanInput name="r"/><group rendered="$r"><p>a</p></group><p>b</p><group rendered="false"><p>c</p></group><p>d</p>
expect: { shows: "[false] a ⟦⟧ b c ⟦⟧ d", diagnostics: [{ level: error, marks: 'rendered="$r"' }, { level: error, marks: 'rendered="false"' }] }
steps:
    - { do: setBoolean, name: r, value: true, expect: { shows: "[true] a ⟦⟧ b c ⟦⟧ d" } }
expectedFailures:
    js:
        ref: "#5406"
        reason: "rendered is read, with no error"
        fails:
            - "after the load: shows"
            - 'no error at "rendered=\"$r\""'
            - 'no error at "rendered=\"false\""'
            - "after step 1 (setBoolean): shows"
    cells:
        ref: "#5406"
        reason: "rendered is read, with no error"
        fails:
            - "after the load: shows"
            - 'no error at "rendered=\"$r\""'
            - 'no error at "rendered=\"false\""'
            - "after step 1 (setBoolean): shows"
```

```yaml case
principle: SAVING-1.1
name: a group and its extend holding a conditional show its content while it is shown, and what was typed in it comes back
doenetML: |
    <booleanInput name="r" prefill="true"/>
    <group name="g"><conditionalContent condition="$r"><mathInput name="mi"/></conditionalContent></group>
    <group extend="$g" name="e"/>
    <p>end</p>
expect: { shows: "[true] [] [] end" }
steps:
    - { do: typeMath, name: e.mi, value: "5", expect: { shows: "[true] [5] [5] end" } }
    - { do: setBoolean, name: r, value: false, expect: { shows: "[false] end" } }
    - { do: setBoolean, name: r, value: true, expect: { shows: "[true] [5] [5] end" } }
```

```yaml case
principle: REFERENCES-1.9
name: an extend of a group, and an extend of that, show its repeat's items as their number changes, from none
doenetML: |
    <setup><sequence name="s" from="$from" to="$to" length="$n"/></setup>
    <mathInput name="from" prefill="1"/><mathInput name="to" prefill="2"/><mathInput name="n" prefill="0"/>
    <p>|<group name="g1"><repeat for="$s" valueName="x"><math simplify>$x^2</math></repeat></group>|</p>
    <p>|<group extend="$g1" name="g2"/>|</p>
    <p>|<group extend="$g2"/>|</p>
expect: { shows: "[1] [2] [0] || || ||", diagnostics: [{ level: info, marks: 'from="$from"' }, { level: info, marks: 'to="$to"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] [2] [1] |1| |1| |1|" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[1] [2] [0] || || ||" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[1] [2] [2] |1, 4| |1, 4| |1, 4|" } }
    - { do: typeMath, name: from, value: "3", expect: { shows: "[3] [2] [2] |9, 4| |9, 4| |9, 4|" } }
    - { do: typeMath, name: to, value: "5", expect: { shows: "[3] [5] [2] |9, 25| |9, 25| |9, 25|" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[3] [5] [0] || || ||" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] [5] [3] |9, 16, 25| |9, 16, 25| |9, 16, 25|" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$n\""'
```

```yaml case
principle: NAMES-1.2
name: a group adds no wall around names, so two groups can each read what the other holds
doenetML: |
    <mathInput name="var1" prefill="x"/><mathInput name="var2" prefill="y"/>
    <p name="p1"><group name="g1"><math simplify><math name="x">$var1</math> + $y</math></group>, <group name="g2"><math simplify><math name="y">$var2</math> + $x</math></group></p>
    <p>$g1, $g2</p>
    <p extend="$p1"/>
expect: { shows: "[x] [y] x + y, x + y x + y, x + y x + y, x + y" }
steps:
    - { do: typeMath, name: var1, value: u, expect: { shows: "[u] [y] u + y, u + y u + y, u + y u + y, u + y" } }
    - { do: typeMath, name: var2, value: v, expect: { shows: "[u] [v] u + v, u + v u + v, u + v u + v, u + v" } }
```

```yaml case
principle: REFERENCES-1.9
name: an extend of a paragraph holding a group of a repeat, and extends of that, show its items as their number and values change, from none
doenetML: |
    <setup><sequence name="s" from="$from" to="$to" length="$n"/></setup>
    <mathInput name="from" prefill="1"/><mathInput name="to" prefill="2"/><mathInput name="n" prefill="0"/>
    <p name="p1">|<group name="g1"><repeat for="$s" valueName="x"><math simplify>$x^2</math></repeat></group>|</p>
    <p name="p2" extend="$p1"/>
    <p extend="$p2"/>
expect: { shows: "[1] [2] [0] || || ||", diagnostics: [{ level: info, marks: 'from="$from"' }, { level: info, marks: 'to="$to"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] [2] [1] |1| |1| |1|" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[1] [2] [0] || || ||" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[1] [2] [2] |1, 4| |1, 4| |1, 4|" } }
    - { do: typeMath, name: from, value: "3", expect: { shows: "[3] [2] [2] |9, 4| |9, 4| |9, 4|" } }
    - { do: typeMath, name: to, value: "5", expect: { shows: "[3] [5] [2] |9, 25| |9, 25| |9, 25|" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[3] [5] [0] || || ||" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] [5] [3] |9, 16, 25| |9, 16, 25| |9, 16, 25|" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$n\""'
```

```yaml case
principle: CHOICES-1.3
name: a group and its extend holding a conditional not shown at load show its content once it is shown, and not when it no longer is
doenetML: |
    <booleanInput name="r"/>
    <group name="g"><conditionalContent condition="$r"><p>Hello</p></conditionalContent></group>
    <group extend="$g" name="e"/>
    <p>end</p>
expect: { shows: "[false] end" }
steps:
    - { do: setBoolean, name: r, value: true, expect: { shows: "[true] Hello Hello end" } }
    - { do: setBoolean, name: r, value: false, expect: { shows: "[false] end" } }
```

```yaml case
name: an extend of a group or a module may be given children, which come after what it holds, a repeat's items among it
principle: [PLACEMENT-1.3, REFERENCES-1.9]
doenetML: |
    <group name="g"><repeat for="1 2" valueName="v"><text>a$v</text></repeat></group> <module name="m"><text>c</text></module>
    <p name="p"><group extend="$g"/>|<group extend="$g"><text>b</text></group>|<module extend="$m"><text>d</text></module></p>
expect: { showsOf: [{ name: p, shows: "a1, a2|a1, a2b|cd" }] }
```

```yaml case
name: a when in a group, referenced in an award, is the award's condition, with no diagnostic where the group is written
principle: REFERENCES-1.3
doenetML: |
    <group name="g"><when>$mj=x</when></group><answer name="b"><mathInput name="mj"/><award>$g</award></answer>
    <p name="p">$b.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: typeMath, name: mj, value: x, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "1" }] } }
expectedFailures:
    cells:
        ref: "#5091"
        reason: "the award gives no credit"
        fails:
            - 'after step 2 (submit): p shows'
```

```yaml case
name: rendered on an extend or a copy of a group, or on a module, its copy or its extend, is an error at it, and all is shown
principle: [DIAGNOSTICS-2.8, PLACEMENT-1.3]
doenetML: |
    <group name="g"><text>a</text></group><module name="m" rendered="false"><text>c</text></module>
    <p name="p">[<group extend="$g" rendered="false"><text>x</text></group>] [<group copy="$g" rendered="false"/>] [<module copy="$m" rendered="true"/>] [<module extend="$m" rendered/>]</p>
expect:
    shows: "a c⟦⟧ [ax⟦⟧] [a⟦⟧] [c⟦⟧] [c⟦⟧]"
    diagnostics:
        - { level: error, marks: 'rendered="false"' }
        - { level: error, marks: 'rendered="false"' }
        - { level: error, marks: 'rendered="false"' }
        - { level: error, marks: 'rendered="true"' }
        - { level: error, marks: rendered }
expectedFailures:
    js:
        ref: "#5406"
        reason: "rendered is read, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "rendered=\"false\""'
            - 'after the load: no error at "rendered=\"true\""'
            - 'after the load: no error at "rendered"'
    cells:
        ref: "#5406"
        reason: "on an extend or a copy of a group, the group is refused; on a module it is an error, as it should be"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "rendered=\"false\""'
            - 'after the load: unexpected error cells-banned at "<group extend=\"$g\" rendered=\"false\"><text>x</text></group>"'
            - 'after the load: unexpected error cells-banned at "<group copy=\"$g\" rendered=\"false\"/>"'
```

```yaml case
name: a module that declares an attribute rendered has it, as any it declares, and a copy sets it
principle: PLACEMENT-1.3
doenetML: <module name="m"><moduleAttributes><boolean name="rendered">false</boolean></moduleAttributes><p>[$rendered]</p></module><module copy="$m" rendered="true"/>
expect: { shows: "[false] [true]" }
expectedFailures:
    js:
        ref: "#5406"
        reason: "rendered is taken for an attribute every module has, so the one declared is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0075 at "<boolean name=\"rendered\">false</boolean>"'
    cells:
        ref: "#5406"
        reason: "rendered is taken for an attribute every module has, so the one declared is refused, and the copy's is an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0075 at "<boolean name=\"rendered\">false</boolean>"'
            - 'after the load: unexpected error doenet-e0004 at "rendered=\"true\""'
```

### PLACEMENT-1.3: a `<module>`'s attributes are parameters, set by a copy and not by an extend

**Rule.** A `<module>` is a group whose `<moduleAttributes>` declare its parameters: each
component written there is a default, and its name is an attribute of the module.
- **A copy sets them.** `<module copy="$m" item="banana"/>` makes the module again with `item`
  banana. A value supplied replaces the default's whole value, as content written in a copy
  replaces its source's: the default's other attributes (`displayDigits`) stay. A reference in a
  supplied value means what it means where the copy is written (NAMES-1.5).
- **A declared attribute reads as a built-in attribute of its type:** a boolean written with no
  value (`b`) is `true`; one written empty (`b=""`), or a number written empty (`n=""`), is read as
  not written, with a warning at the attribute, so the default is used (DIAGNOSTICS-2.8).
- **An extend can't set them.** It is the same module again, linked to its source, so a declared
  attribute written on it is an error, located on the extend, which shows the error box in place of its
  content. Like a group's extend, it can add children, a name or `hide`.
- **To use a module several times, define it in a `<setup>` and copy it.** Each copy is written
  again: it has its own random choices. `copyWithState` repeats the source's choices and reader
  state; a declared attribute on it that reaches a choice inside gives a warning, and the source's
  choices stay.

**Examples.**
| Written | Result |
|---|---|
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module copy="$m" item="banana"/>` | shows `I like apple. I like banana.` |
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>$item</p></module><text name="fruit">pear</text><module copy="$m" item="$fruit"/>` | shows `apple pear pear` |
| `<module name="m"><moduleAttributes><point name="P" xs="1 2" displayDigits="2"/></moduleAttributes><p>$P</p></module><module copy="$m" P="(3.14159,4)"/>` | shows `(1, 2) (3.1, 4)` |
| `<module name="m"><moduleAttributes><boolean name="b">false</boolean></moduleAttributes><p>$b</p></module><module copy="$m" b/>` | shows `false true` |
| `<module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>$n</p></module><module copy="$m" n=""/>` | shows `1 1`; a warning at `n=""` |
| `<module name="m"><moduleAttributes><boolean name="b">true</boolean></moduleAttributes><p>$b</p></module><module copy="$m" b=""/>` | shows `true true`; a warning at `b=""` |
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m" item="banana"/>` | error at the extend (`e0060`): shows `I like apple.`, then an error box |
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m"><p>Me too.</p></module>` | shows `I like apple. I like apple. Me too.` |
| `<setup><module name="m"><moduleAttributes><number name="k">2</number></moduleAttributes><p><selectFromSequence from="1" to="$k" numToSelect="$k" sort/></p></module></setup><module copy="$m" k="4"/><module copyWithState="$m" k="4"/>` | shows `1, 2, 3, 4 1, 2`; a warning at the `copyWithState` (`w0186`), and an info at the `<selectFromSequence>` (`i0023`, its unique variants can't be counted) |

**Exceptions.**
- What a copy may change that an extend can't: COPIES-1.12, REFERENCES-1.9.
- An attribute the module doesn't declare is an error at the attribute: DIAGNOSTICS-2.8.
- A copy's own random choices, and `copyWithState`'s: COPIES-1.1, COPIES-1.3.

**Related.** PLACEMENT-1.2, PLACEMENT-1.4, COPIES-1.12, REFERENCES-1.9, NAMES-1.5, ATTRIBUTES-1.1.

**Status.** Known violations: #2013 (a declared boolean written with no value or empty is `false`,
and an empty number is `NaN`, with no diagnostic), #5065 (a declared number or text written with no
value is read as one written empty: on the JavaScript core `NaN` or an empty text, with no
diagnostic; on the cells core an error at the whole tag).

**Cases.**

```yaml case
name: a copy sets a module's attribute
doenetML: <module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module copy="$m" item="banana"/>
expect: { shows: I like apple. I like banana. }
```

```yaml case
name: a reference in a supplied attribute resolves where the copy is written
doenetML: <module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>$item</p></module><text name="fruit">pear</text><module copy="$m" item="$fruit"/>
expect: { shows: apple pear pear }
```

```yaml case
name: a supplied value replaces the default's whole value, keeping its other attributes
doenetML: <module name="m"><moduleAttributes><point name="P" xs="1 2" displayDigits="2"/></moduleAttributes><p>$P</p></module><module copy="$m" P="(3.14159,4)"/>
expect: { shows: "(1, 2) (3.1, 4)" }
```

```yaml case
name: a supplied value replaces a default's value however it is written, with a warning only for the default's own unused content
doenetML: <module name="m"><moduleAttributes><point name="B" x="1" y="2"/><point name="C" coords="(1,2)"/><point name="D" x="1">(5,6)</point><point name="E" xs="1 2" displayDigits="1">(5,6)</point><vector name="F" displacement="(1,2)"/><vector name="G" xs="1 2"/><vector name="H" x="1" y="2"/></moduleAttributes><p>$B $C $D $E $F $G $H</p></module><module copy="$m" B="(3,4)" C="(3,4)" D="(3,4)" E="(3.14,4)" F="(3,4)" G="(3,4)" H="(3,4)"/>
expect:
    shows: "(1, 2) (1, 2) (1, 6) (1, 2) (1, 2) (1, 2) (1, 2) (3, 4) (3, 4) (3, 4) (3, 4) (3, 4) (3, 4) (3, 4)"
    diagnostics:
        - { level: warning, marks: "<point name=\"E\" xs=\"1 2\" displayDigits=\"1\">(5,6)</point>", code: doenet-w0202 }
```

```yaml case
name: a supplied value replaces a default whose content is a reference or a tag
doenetML: <point name="A">(5,6)</point><module name="m"><moduleAttributes><point name="P">$A</point><point name="Q"><math>(1,2)</math></point><vector name="W">$A</vector></moduleAttributes><p>$P $Q $W</p></module><module copy="$m" P="(3,4)" Q="(3,4)" W="(3,4)"/>
expect: { shows: "(5, 6) (5, 6) (1, 2) (5, 6) (3, 4) (3, 4) (3, 4)" }
```

```yaml case
name: a declared boolean written with no value is true
doenetML: <module name="m"><moduleAttributes><boolean name="b">false</boolean></moduleAttributes><p>$b</p></module><module copy="$m" b/>
expect: { shows: false true }
expectedFailures:
    js:
        ref: "#2013"
        reason: "the bare boolean is false"
        fails:
            - "after the load: shows"
```

```yaml case
name: a declared number or text written with no value is an error at it, and the default holds
principle: [ATTRIBUTES-1.1, DIAGNOSTICS-2.8]
doenetML: <module name="m"><moduleAttributes><number name="n">1</number><text name="t">a</text></moduleAttributes><p>$n $t</p></module><module copy="$m" n t/>
expect:
    shows: 1 a 1 a ⟦⟧ ⟦⟧
    diagnostics: [{ level: error, marks: n }, { level: error, marks: t }]
expectedFailures:
    js:
        ref: "#5065"
        reason: "read as written empty: the number is NaN and the text empty, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "n"'
            - 'after the load: no error at "t"'
    cells:
        ref: "#5065"
        reason: "read as written empty: a warning at the number, and nothing at the text, which is empty"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "t"'
```

```yaml case
name: a declared boolean written empty is read as not written, with a warning, so its default holds
principle: DIAGNOSTICS-2.8
doenetML: <module name="m"><moduleAttributes><boolean name="b">false</boolean><boolean name="c">true</boolean></moduleAttributes><p>$b $c</p></module><module copy="$m" b="" c=""/>
expect:
    shows: false true false true
    diagnostics: [{ level: warning, marks: b="" }, { level: warning, marks: c="" }]
expectedFailures:
    js:
        ref: "#2013"
        reason: "a boolean written empty is false, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "b=\"\""'
            - 'after the load: no warning at "c=\"\""'
```

```yaml case
name: a declared number left empty is read as not written, with a warning
doenetML: <module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>$n</p></module><module copy="$m" n=""/>
expect:
    shows: 1 1
    diagnostics:
        - { level: warning, marks: n="" }
expectedFailures:
    js:
        ref: "#2013"
        reason: "the empty number is NaN, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "n=\"\""'
```

```yaml case
principle: REFERENCES-1.9
name: a declared attribute on an extend is an error
doenetML: <module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m" item="banana"/>
expect:
    shows: I like apple. ⟦e0060⟧
    diagnostics:
        - { level: error, marks: <module extend="$m" item="banana"/>, code: doenet-e0060 }
```

```yaml case
principle: REFERENCES-1.6
name: an extend of a module adds children after the module's
doenetML: <module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m"><p>Me too.</p></module>
expect: { shows: I like apple. I like apple. Me too. }
```

```yaml case
principle: COPIES-1.3
name: "a module in a setup: a copy chooses again, copyWithState keeps the choices"
doenetML: <setup><module name="m"><moduleAttributes><number name="k">2</number></moduleAttributes><p><selectFromSequence from="1" to="$k" numToSelect="$k" sort/></p></module></setup><module copy="$m" k="4"/><module copyWithState="$m" k="4"/>
expect:
    shows: 1, 2, 3, 4 1, 2
    diagnostics:
        - { level: warning, marks: <module copyWithState="$m" k="4"/>, code: doenet-w0186 }
        - level: info
          marks: <selectFromSequence from="1" to="$k" numToSelect="$k" sort/>
          code: doenet-i0023
```

```yaml case
name: an answer reads an entry of a list given to a module's copy, alone and inside a math
principle: ANSWERS-2.1
doenetML: |
    <setup><module name="mod"><moduleAttributes><list type="number" name="values"/></moduleAttributes></module></setup>
    <module copy="$mod" name="mc" values="1 2"/><mathInput name="mi"/>
    <answer name="d"><award><when>$mc.values[1] = $mi</when></award></answer>
    <answer name="e"><award><when><math>$mc.values[2]+1</math> = 3 and $mi = 1</when></award></answer>
    <p name="p">$d.creditAchieved $e.creditAchieved</p><p name="q">$d.numSubmittedResponses $e.numSubmittedResponses</p><p name="m">$d.submittedResponses.mi $e.submittedResponses.mi</p>
expect: { showsOf: [{ name: p, shows: "0 0" }, { name: q, shows: "0 0" }] }
steps:
    - { do: typeMath, name: mi, value: "1", expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: p, shows: "1 1" }, { name: q, shows: "2 2" }, { name: m, shows: "1 1" }] } }
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: p, shows: "0 0" }, { name: q, shows: "2 2" }, { name: m, shows: "2 2" }] } }
```

```yaml case
name: an entry of a list given to a module's copy is a number response, alone and inside a math
principle: [TYPES-2.2, ANSWERS-2.1]
doenetML: |
    <setup><module name="mod"><moduleAttributes><list type="number" name="values"/></moduleAttributes></module></setup><module copy="$mod" name="mc" values="1 2"/>
    <answer name="d"><award><when>$mc.values[1] = 1</when></award></answer><answer name="e"><award><when><math>$mc.values[2]+1</math> = 3</when></award></answer>
    <p name="p">$d.submittedResponse|$e.submittedResponse</p><p name="c">$d.creditAchieved $e.creditAchieved</p>
expect: { showsOf: [{ name: c, shows: "0 0" }] }
steps:
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: p, shows: "1|2" }, { name: c, shows: "1 1" }] } }
expectedFailures:
    js:
        ref: "#2646"
        reason: "the type of a response reached through an index is taken as undecided, so a reference to it is an error"
        fails:
            - 'after the load: unexpected error doenet-e0091 at "$d.submittedResponse"'
            - 'after the load: unexpected error doenet-e0091 at "$e.submittedResponse"'
            - 'after step 1 (submit): unexpected error doenet-e0091 at "$d.submittedResponse"'
            - 'after step 1 (submit): unexpected error doenet-e0091 at "$e.submittedResponse"'
            - "after step 2 (submit): p shows"
            - 'after step 2 (submit): unexpected error doenet-e0091 at "$d.submittedResponse"'
            - 'after step 2 (submit): unexpected error doenet-e0091 at "$e.submittedResponse"'
```

```yaml case
name: an extend of a module that sets nothing, or an attribute the module doesn't have, shows its content; one that sets a declared attribute, in any letter case, is an error in its place
principle: [REFERENCES-1.9, DIAGNOSTICS-2.8]
doenetML: |
    <module name="m"><moduleAttributes><text name="item">a</text></moduleAttributes><p name="p">$item</p></module>
    <section name="se"><module extend="$m" name="e"/></section>
    <section name="sf"><module extend="$m" name="f" item="b"/></section>
    <section name="sg"><module extend="$m" name="g" Item="c"/></section>
    <section name="sh"><module extend="$m" name="h" displayDigits="3"/></section>
    <p name="q">$e.p.text|$h.p.text|after</p>
expect:
    showsOf:
        - { name: se, shows: "a" }
        - { name: sf, shows: "⟦⟧" }
        - { name: sg, shows: "⟦⟧" }
        - { name: sh, shows: "a ⟦⟧" }
        - { name: q, shows: "a|a|after" }
    diagnostics:
        - { level: error, marks: '<module extend="$m" name="f" item="b"/>', quotes: [item, "$m"], code: doenet-e0060 }
        - { level: error, marks: '<module extend="$m" name="g" Item="c"/>', quotes: ["$m"], code: doenet-e0060 }
        - { level: error, marks: displayDigits="3", code: doenet-e0004 }
expectedFailures:
    cells:
        ref: "#4991, #4730"
        reason: "the attribute in another letter case is undeclared, the undeclared one is no error, and the message has the name without its $"
        fails:
            - 'after the load: sg shows'
            - 'after the load: no error at "<module extend=\"$m\" name=\"f\" item=\"b\"/>"'
            - 'after the load: no error at "<module extend=\"$m\" name=\"g\" Item=\"c\"/>"'
            - 'after the load: unexpected error doenet-e0060 at "<module extend=\"$m\" name=\"f\" item=\"b\"/>"'
            - 'after the load: unexpected error doenet-e0004 at "Item=\"c\""'
    js:
        ref: "#2825"
        reason: "an undeclared attribute has no error box"
        fails:
            - 'after the load: sh shows'
```

```yaml case
name: a module's attribute named like a number's display setting is its own, set by a copy, and an error on an extend
principle: REFERENCES-1.9
doenetML: |
    <setup><module name="m"><moduleAttributes><text name="displayDigits">hi</text></moduleAttributes><text>$displayDigits</text></module></setup>
    <p name="p">[<module extend="$m" displayDigits="bye"/>]</p><p name="q">[<module copy="$m" displayDigits="bye"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[bye]" }]
    diagnostics:
        - { level: error, marks: '<module extend="$m" displayDigits="bye"/>', quotes: ['displayDigits'] }
```

### PLACEMENT-1.4: `<setup>` content exists and can be referenced, but is never shown

**Rule.** What is written in a `<setup>` is made, and a reference reaches it as it reaches
anything written, but the `<setup>` shows nothing where it is written, and adds nothing to the
tag around it.

**Examples.**
| Written | Result |
|---|---|
| `<setup><number name="n">5</number></setup><p>$n</p>` | shows `5` |
| `<p>a<setup><text>b</text></setup>c</p>` | shows `ac` |
| `<math>1+<setup><number name="n">5</number></setup>2</math>` | shows `1 + 2` |

**Exceptions.** An error inside a `<setup>` shows its error box at the `<setup>`'s place: DIAGNOSTICS-1.2.

**Related.** PLACEMENT-1.1, PLACEMENT-1.3, DIAGNOSTICS-1.2.

**Status.** Holds.

**Cases.**

```yaml case
name: setup content can be referenced
doenetML: <setup><number name="n">5</number></setup><p>$n</p>
expect: { shows: "5" }
```

```yaml case
name: a setup beside an award in an answer adds no award
doenetML: <answer name="a"><setup><number name="n">1</number></setup><award>$n</award></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: a, value: "2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

```yaml case
name: content on both sides of a setup in an answer is one award
doenetML: <answer name="a">x <setup><math name="m">y</math></setup> + $m</answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: a, value: x+y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

```yaml case
name: setup content is not shown
doenetML: <p>a<setup><text>b</text></setup>c</p>
expect: { shows: ac }
```

### PLACEMENT-1.5: a `<solution>`'s content is not sent to the reader until revealed

**Rule.** Until a reader opens a `<solution>` (or the host shows it), what it holds is not sent to
the reader's page at all: it is not drawn, and it can't be found in the page.

**Examples.**
| Written | Result |
|---|---|
| `<solution><p>secret</p></solution><p>after</p>` | shows `after` |

**Exceptions.** How a host lets a reader open a solution (`solutionDisplayMode`) is the host's.

**Related.** SAVING-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a solution's content is not sent until revealed
doenetML: <solution><p>secret</p></solution><p>after</p>
expect: { shows: after }
```

---

## Tier 3

- **That a `<group>`'s or a `<solution>`'s content is not created** until it is first shown,
  rather than created and withheld. What an author sees is PLACEMENT-1.2's and PLACEMENT-1.5's.
- **A typed list tag reads a `<group>`'s components as its items:**
  `<numberList><group><number>1</number><number>2</number></group> 5</numberList>` is `1, 2, 5`.
  A `<list>` doesn't: there a group of several is one item (LISTS-2.5), and
  `<list type="number">` with the same content is an error (LISTS-2.11). The typed list tags are being phased
  out.
- **How the JavaScript core builds these tags.** It splices what a tag produces into the tag's
  parent, and turns a `collect`, `sort`, `shuffle` or a repeat of single values into one list
  component when the result looks the same. The cells core does neither: it stamps what a repeat
  holds per scope, rebuilds on a count change (ADR 0004), and splits choices by timing (ADR 0009).
  Neither is something an author can tell apart (LISTS-2.2).

## Left for other families: `extend` of repeats, choices and gathering tags

These notes belong to REFERENCES, INHERITANCE, LISTS and REPEATS, and stay here until those
families are folded. A `<group>`'s and a `<module>`'s rows are PLACEMENT-1.2's and PLACEMENT-1.3's.
What a `copy` of these tags does is COPIES': its content attributes apply (COPIES-1.12), children
written inside it come after the source's (COPIES-1.10; inside a copy of a repeat, to every iteration).

| | `extend` |
|---|---|
| Content | the same as the source (REFERENCES-1.9) |
| Content attributes (`for`, `to`, `numToSelect`, `condition`) | ignored, with warning w0168 |
| Children written inside | dropped, with warning w0169, except group and module, which append |
| `hide` on the source | an `extend` of a hidden list or collect is hidden |

INHERITANCE-2.4 states that a component's own `hide` carries to every reference to it.

Evidence:
- `T/diagnostics/warningsInfos.test.ts:1144-1406`;
- `repeatIterationValues.test.ts:234`;
- `select.test.ts:2493`;
- `conditionalcontent.test.ts:1213`;
- `listcomponentcollections.test.ts:816`.

---

## Coverage gaps (extends of repeats and gathering tags)

- The extend warnings for collect, sort and shuffle.
