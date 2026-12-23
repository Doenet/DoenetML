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

**Status.** Known violation: #2747 (`asList` makes a `<group>` in a `<math>` a list).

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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <select> inside a math is cells-unsupported: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math>1 + <select><option><math>2</math'
```

```yaml case
name: a repeat in brackets in a math is its items
doenetML: <math>(<repeat for="1 2 3" valueName="v">$v</repeat>)</math>
expect: { shows: "(1, 2, 3)" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <repeat> inside a math is cells-unsupported: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math>(<repeat for=\"1 2 3\"'
```

```yaml case
name: a repeat in a list is its items
doenetML: <list type="number"><repeat for="1 2" valueName="v"><number>$v</number></repeat> 5</list>
expect: { shows: "1, 2, 5" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <repeat> in a typed <list> is cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<list type=\"number\"><repeat for=\"1'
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
    cells:
        ref: "#2957"
        reason: "the warning is at the whole tag"
        fails:
            - 'after the load: no warning at "asList"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><math>x</math><math>t</math></group>"'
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
expectedFailures:
    cells:
        ref: "#3709"
        reason: "an award in a composite in an answer is cells-unsupported, and the answer is boxed"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a1\">'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a2\">'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a3\">'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a4\">'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
```

```yaml case
principle: ANSWERS-1.3
name: an award a group holds in a text answer reads its text as text
doenetML: <answer name="a"><textInput/><group><award>hello</award></group></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeText, name: a, value: hello, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
expectedFailures:
    cells:
        ref: "#3709"
        reason: "an award in a group in an answer is cells-unsupported, and the answer is boxed"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\">'
            - "after step 1 (typeText): Error: the cells bridge has no renderer action _error.updateImmediateValue"
```

### PLACEMENT-1.2: a `<group>` is its children

**Rule.** A `<group>` shows what is written in it, in its place, and adds nothing of its own:
no box, no line, no value but its content. `rendered="false"` withholds its children while it
holds; when it no longer does, they come back as they were, with what the reader entered in them.
An `extend` of a group shows the same children again, and children written inside the extend come
after them.

**Examples.**
| Written | Result |
|---|---|
| `<group name="g"><text>a</text></group><group extend="$g"><text>b</text></group>` | shows `a a b` |
| `<booleanInput name="r"/><group rendered="$r"><p>a</p></group><p>b</p>` | shows `[false] b` |
| `<booleanInput name="r" prefill="true"/><group rendered="$r"><mathInput name="mi"/></group>` | shows `[true] []`; typing `5` into `mi` shows `[true] [5]`; unchecking `r` shows `[false]`; checking it again shows `[true] [5]` |

**Exceptions.**
- A group holding one component stands for it; an empty group shows nothing, bare or by
  reference; a group made from a component that isn't a group is an error: LISTS-2.4.
- Commas between a group's items: LISTS-1.1.
- What an extend of another tag may add: REFERENCES-1.6, REFERENCES-1.9.

**Related.** PLACEMENT-1.1, PLACEMENT-1.3, LISTS-2.4, REFERENCES-1.6, SAVING-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: an extend of a group adds its children after the group's
doenetML: <group name="g"><text>a</text></group><group extend="$g"><text>b</text></group>
expect: { shows: a a b }
```

```yaml case
name: a group not rendered withholds its children
doenetML: <booleanInput name="r"/><group rendered="$r"><p>a</p></group><p>b</p>
expect: { shows: "[false] b" }
```

```yaml case
name: children withheld come back as they were
doenetML: <booleanInput name="r" prefill="true"/><group rendered="$r"><mathInput name="mi"/></group>
expect: { shows: "[true] []" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[true] [5]" }
    - do: setBoolean
      name: r
      value: false
      expect: { shows: "[false]" }
    - do: setBoolean
      name: r
      value: true
      expect: { shows: "[true] [5]" }
```

```yaml case
principle: REFERENCES-1.5
name: an extend of a group not rendered withholds its children too, and they come back as they were
doenetML: |
    <booleanInput name="r" prefill="true"/>
    <group name="g" rendered="$r"><mathInput name="mi"/></group>
    <group extend="$g" name="e"/>
    <p>end</p>
expect: { shows: "[true] [] [] end" }
steps:
    - { do: typeMath, name: e.mi, value: "5", expect: { shows: "[true] [5] [5] end" } }
    - { do: setBoolean, name: r, value: false, expect: { shows: "[false] end" } }
    - { do: setBoolean, name: r, value: true, expect: { shows: "[true] [5] [5] end" } }
expectedFailures:
    cells:
        ref: "#3868"
        reason: "a group with rendered is made as a conditionalContent, and its extend is refused (e0065)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$g\" name=\"e\"/>"'
            - "after step 1 (typeMath): Error"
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
expect: { shows: "[1] [2] [0] || || ||" }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] [2] [1] |1| |1| |1|" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[1] [2] [0] || || ||" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[1] [2] [2] |1, 4| |1, 4| |1, 4|" } }
    - { do: typeMath, name: from, value: "3", expect: { shows: "[3] [2] [2] |9, 4| |9, 4| |9, 4|" } }
    - { do: typeMath, name: to, value: "5", expect: { shows: "[3] [5] [2] |9, 25| |9, 25| |9, 25|" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[3] [5] [0] || || ||" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] [5] [3] |9, 16, 25| |9, 16, 25| |9, 16, 25|" } }
expectedFailures:
    cells:
        ref: "#3868"
        reason: "an extend of a group holding a repeat is refused (cells-uncopyable-type), and the extend of that extend is boxed"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "<group extend=\"$g1\"'
            - 'after the load: unexpected error cells-boxed-referent at "<group extend=\"$g2\"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-uncopyable-type at "<group extend=\"$g1\"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<group extend=\"$g2\"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-uncopyable-type at "<group extend=\"$g1\"'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<group extend=\"$g2\"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-uncopyable-type at "<group extend=\"$g1\"'
            - 'after step 3 (typeMath): unexpected error cells-boxed-referent at "<group extend=\"$g2\"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): unexpected error cells-uncopyable-type at "<group extend=\"$g1\"'
            - 'after step 4 (typeMath): unexpected error cells-boxed-referent at "<group extend=\"$g2\"'
            - "after step 5 (typeMath): shows"
            - 'after step 5 (typeMath): unexpected error cells-uncopyable-type at "<group extend=\"$g1\"'
            - 'after step 5 (typeMath): unexpected error cells-boxed-referent at "<group extend=\"$g2\"'
            - "after step 6 (typeMath): shows"
            - 'after step 6 (typeMath): unexpected error cells-uncopyable-type at "<group extend=\"$g1\"'
            - 'after step 6 (typeMath): unexpected error cells-boxed-referent at "<group extend=\"$g2\"'
            - "after step 7 (typeMath): shows"
            - 'after step 7 (typeMath): unexpected error cells-uncopyable-type at "<group extend=\"$g1\"'
            - 'after step 7 (typeMath): unexpected error cells-boxed-referent at "<group extend=\"$g2\"'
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
expect: { shows: "[1] [2] [0] || || ||" }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] [2] [1] |1| |1| |1|" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[1] [2] [0] || || ||" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[1] [2] [2] |1, 4| |1, 4| |1, 4|" } }
    - { do: typeMath, name: from, value: "3", expect: { shows: "[3] [2] [2] |9, 4| |9, 4| |9, 4|" } }
    - { do: typeMath, name: to, value: "5", expect: { shows: "[3] [5] [2] |9, 25| |9, 25| |9, 25|" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[3] [5] [0] || || ||" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] [5] [3] |9, 16, 25| |9, 16, 25| |9, 16, 25|" } }
expectedFailures:
    cells:
        ref: "#3868"
        reason: "an extend of a container holding a repeat is refused (cells-uncopyable-type), and the extend of that extend is boxed"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "<p name=\"p2\" extend=\"$p1\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<p extend=\"$p2\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-uncopyable-type at "<p name=\"p2\" extend=\"$p1\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<p extend=\"$p2\"/>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-uncopyable-type at "<p name=\"p2\" extend=\"$p1\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<p extend=\"$p2\"/>"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-uncopyable-type at "<p name=\"p2\" extend=\"$p1\"/>"'
            - 'after step 3 (typeMath): unexpected error cells-boxed-referent at "<p extend=\"$p2\"/>"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): unexpected error cells-uncopyable-type at "<p name=\"p2\" extend=\"$p1\"/>"'
            - 'after step 4 (typeMath): unexpected error cells-boxed-referent at "<p extend=\"$p2\"/>"'
            - "after step 5 (typeMath): shows"
            - 'after step 5 (typeMath): unexpected error cells-uncopyable-type at "<p name=\"p2\" extend=\"$p1\"/>"'
            - 'after step 5 (typeMath): unexpected error cells-boxed-referent at "<p extend=\"$p2\"/>"'
            - "after step 6 (typeMath): shows"
            - 'after step 6 (typeMath): unexpected error cells-uncopyable-type at "<p name=\"p2\" extend=\"$p1\"/>"'
            - 'after step 6 (typeMath): unexpected error cells-boxed-referent at "<p extend=\"$p2\"/>"'
            - "after step 7 (typeMath): shows"
            - 'after step 7 (typeMath): unexpected error cells-uncopyable-type at "<p name=\"p2\" extend=\"$p1\"/>"'
            - 'after step 7 (typeMath): unexpected error cells-boxed-referent at "<p extend=\"$p2\"/>"'
```

```yaml case
principle: REFERENCES-1.5
name: an extend of a group not rendered at load withholds its children until it is rendered, and again when it isn't
doenetML: |
    <booleanInput name="r"/>
    <group name="g" rendered="$r"><p>Hello</p></group>
    <group extend="$g" name="e"/>
    <p>end</p>
expect: { shows: "[false] end" }
steps:
    - { do: setBoolean, name: r, value: true, expect: { shows: "[true] Hello Hello end" } }
    - { do: setBoolean, name: r, value: false, expect: { shows: "[false] end" } }
expectedFailures:
    cells:
        ref: "#3868"
        reason: "a group with rendered is made as a conditionalContent, and its extend is refused (e0065)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$g\" name=\"e\"/>"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$g\" name=\"e\"/>"'
            - "after step 2 (setBoolean): shows"
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$g\" name=\"e\"/>"'
```

### PLACEMENT-1.3: a `<module>`'s attributes are parameters, set by a copy and not by an extend

**Rule.** A `<module>` is a group whose `<moduleAttributes>` declare its parameters: each
component written there is a default, and its name is an attribute of the module.
- **A copy sets them.** `<module copy="$m" item="banana"/>` makes the module again with `item`
  banana. A value supplied replaces the default's whole value, as content written in a copy
  replaces its source's: the default's other attributes (`displayDigits`) stay. A reference in a
  supplied value means what it means where the copy is written (NAMES-1.5).
- **A declared attribute reads as a built-in attribute of its type:** a boolean written with no
  value, or written empty (`b=""`), is `true`; a number written empty (`n=""`) is read as not
  written, with a warning at the attribute, so the default is used.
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
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m" item="banana"/>` | error at the extend (`e0060`): shows `I like apple.`, then an error box |
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m"><p>Me too.</p></module>` | shows `I like apple. I like apple. Me too.` |
| `<setup><module name="m"><moduleAttributes><number name="k">2</number></moduleAttributes><p><selectFromSequence from="1" to="$k" numToSelect="$k" sort/></p></module></setup><module copy="$m" k="4"/><module copyWithState="$m" k="4"/>` | shows `1, 2, 3, 4 1, 2`; a warning at the `copyWithState` (`w0186`), and an info at the `<selectFromSequence>` (`i0023`, its unique variants can't be counted) |

**Exceptions.**
- What a copy may change that an extend can't: COPIES-1.12, REFERENCES-1.9.
- An attribute the module doesn't declare is an error at the attribute: DIAGNOSTICS-2.8.
- A copy's own random choices, and `copyWithState`'s: COPIES-1.1, COPIES-1.3.

**Related.** PLACEMENT-1.2, PLACEMENT-1.4, COPIES-1.12, REFERENCES-1.9, NAMES-1.5, ATTRIBUTES-1.1.

**Status.** Known violations: #2013 (a declared boolean written with no value or empty is `false`,
and an empty number is `NaN`, with no diagnostic), #4214 (the cells core: an empty number is an error at
the whole tag, not a warning at the attribute).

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
name: a declared boolean written empty is true
doenetML: <module name="m"><moduleAttributes><boolean name="b">false</boolean></moduleAttributes><p>$b</p></module><module copy="$m" b=""/>
expect: { shows: false true }
expectedFailures:
    js:
        ref: "#2013"
        reason: "a boolean written empty is false"
        fails:
            - "after the load: shows"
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
    cells:
        ref: "#4214"
        reason: "an error at the whole tag, with an error box, not a warning at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "n=\"\""'
            - 'after the load: unexpected error doenet-e0072 at "<module copy=\"$m\" n=\"\"/>"'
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
expectedFailures:
    cells:
        ref: "#2991"
        reason: "numSubmittedResponses is unknown"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-unknown-prop at "$d.numSubmittedResponses"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.numSubmittedResponses"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$d.numSubmittedResponses"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$e.numSubmittedResponses"'
            - 'after step 2 (submit): unexpected error cells-unknown-prop at "$d.numSubmittedResponses"'
            - 'after step 2 (submit): unexpected error cells-unknown-prop at "$e.numSubmittedResponses"'
            - "after step 3 (submit): q shows"
            - 'after step 3 (submit): unexpected error cells-unknown-prop at "$d.numSubmittedResponses"'
            - 'after step 3 (submit): unexpected error cells-unknown-prop at "$e.numSubmittedResponses"'
            - 'after step 4 (typeMath): unexpected error cells-unknown-prop at "$d.numSubmittedResponses"'
            - 'after step 4 (typeMath): unexpected error cells-unknown-prop at "$e.numSubmittedResponses"'
            - 'after step 5 (submit): unexpected error cells-unknown-prop at "$d.numSubmittedResponses"'
            - 'after step 5 (submit): unexpected error cells-unknown-prop at "$e.numSubmittedResponses"'
            - "after step 6 (submit): q shows"
            - 'after step 6 (submit): unexpected error cells-unknown-prop at "$d.numSubmittedResponses"'
            - 'after step 6 (submit): unexpected error cells-unknown-prop at "$e.numSubmittedResponses"'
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
    cells:
        ref: "#4338, #3009"
        reason: "an entry an award reads isn't recorded as the response, and the credit is given before a submission"
        fails:
            - "after the load: c shows"
            - "after step 2 (submit): p shows"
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
