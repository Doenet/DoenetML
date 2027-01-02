# `<callAction>`

What a `<callAction>` does on its own: what one of its actions does to its target, where no other
tag's spec states it. This is a tag spec ([README](README.md)): each statement has an id from what
it says, `callAction.add-children`, and under it the cases that check it, run on the JavaScript
core and the cells core.

What every action does, and what a `<callAction>` runs, is stated by the principles, and checked
by their cases; a statement here names the principle:

- it acts when clicked or triggered (`triggerWhen`, `triggerWith`, `triggerWhenObjectsClicked`,
  `triggerWhenObjectsFocused`), and not when it is `disabled` or in content that isn't shown; a
  target that may not be shown is an info at load, and what is chained to it still runs (ACTIONS-1.1);
- it runs its target's action, with one `value` read as that action declares; naming an action its
  target's tag doesn't have is an error at `actionName`, with an error box in its place, and
  nothing chained to it runs (ACTIONS-1.5);
- its target names one component (ACTIONS-1.6);
- chained actions run one after another, each seeing the one before (ACTIONS-2.1); `$ca` is the
  same button, and an extend or copy a new one with no triggers (ACTIONS-2.2);
- its label is its `<label>` child, or its name with `labelIsName` (INHERITANCE-1.9).

What the action it runs does is its target's spec: `resample` is `sampleRandomNumbers.resample`'s,
`submitAnswer` an answer's check work (ACTIONS-1.5), and `startAnimation`, `stopAnimation` and
`toggleAnimation` are `animateFromSequence.start`'s.

A result reads as the principle cases do: `shows` is what the document shows, which ignores spaces;
a button shows its label, and a graph is `[graph: …]`, listing what it draws.

## The action it names

### callAction.action-name: `actionName` is a keyword, read in any letter case

**Statement.** `actionName` names one of the actions its target's tag has, as a keyword is read
(ATTRIBUTES-1.1): in any letter case, so `actionName="UpDateVALUE"` and
`actionName="updatevalue"` on an `<updateValue>` run `updateValue`, with no diagnostic.

```yaml case
name: "actionName is read in any letter case: UpDateVALUE and updatevalue run updateValue"
doenetML: <number name="n">0</number><updateValue name="uv" target="$n" newValue="$n+1"/><callAction name="ca" target="$uv" actionName="UpDateVALUE"/><callAction name="cb" target="$uv" actionName="updatevalue"/>
expect: { shows: "0" }
steps:
    - { do: click, name: ca, expect: { shows: "1" } }
    - { do: click, name: cb, expect: { shows: "2" } }
```

## Adding and deleting children

### callAction.add-children: `addChildren` adds the callAction's children to its target; `deleteChildren` removes the ones it added

**Statement.** `<callAction actionName="addChildren" target="$g">` adds a copy of what is written
inside the `<callAction>` (its `<label>` aside) to the end of the target's children, each time it
acts: they are drawn as children written there are, an extend of the target shows them too, and a
reload keeps them, with where a reader dragged them. `actionName="deleteChildren"` with `number="n"`
takes back the last `n` times `addChildren` acted, the last first: it removes every child each of
those added, so `number="1"` removes both points that one click added. With no `number` it takes back
one time, as `number="1"` does. It never removes a child
written in the target, so with none added it does nothing. (Whether `number` should count the
children instead is to be discussed, #5327.) A child removed and added again
comes back as the `<callAction>` writes it, not where it was dragged before. The targets that take
them include a `<graph>`, a `<stickyGroup>`, a `<tabular>`, a `<spreadsheet>` (a cell goes to the
place it says, `spreadsheet.cell-placement`) and the sectioning tags, a closed one too, whose new
content is shown once it is opened. Children added to an extend are the extend's own, after its
source's, as children written in it are: the source doesn't have them (REFERENCES-1.9). What
children added to a `fixed` container get: INTERACTION-1.5.

A `<callAction>` written in a repeat or a case may name, in the children it adds, a component of its own iteration
or case. Each child added reads the component of the iteration its button was pressed in, and
follows it as it changes. While that iteration or case isn't there, the child shows a blank for it, as
any reference to it does (CHOICES-1.5, REPEATS-1.3), and its value again once it is back.

```yaml case
name: a copyWithState of a section whose button adds to a section in it adds to its own, and a reload keeps both
principle: COPIES-1.1
doenetML: |
    <section name="s"><section name="g"><p>a</p></section><callAction name="ca" target="$g" actionName="addChildren"><p>!</p></callAction></section><section name="t" copyWithState="$s"/>
expect: { showsOf: [{ name: s.g, shows: "a" }, { name: t.g, shows: "a" }] }
steps:
    - { do: click, name: s.ca, expect: { showsOf: [{ name: s.g, shows: "a !" }, { name: t.g, shows: "a" }] } }
    - { do: click, name: t.ca, expect: { showsOf: [{ name: s.g, shows: "a !" }, { name: t.g, shows: "a !" }] } }
    - { do: click, name: t.ca, expect: { showsOf: [{ name: s.g, shows: "a !" }, { name: t.g, shows: "a ! !" }] } }
    - { do: reload, expect: { showsOf: [{ name: s.g, shows: "a !" }, { name: t.g, shows: "a ! !" }] } }
```

```yaml case
name: children added by a button in a case read that case's component, and show a blank while the case isn't shown
principle: CHOICES-1.5
doenetML: |
    <booleanInput name="b" prefill="true"/><conditionalContent condition="$b"><number name="n">7</number><callAction name="ca" target="$q" actionName="addChildren"><p>[$n]</p></callAction></conditionalContent>
    <section name="q"><p>q</p></section>
expect: { showsOf: [{ name: q, shows: "q" }] }
steps:
    - { do: click, name: ca, expect: { showsOf: [{ name: q, shows: "q [7]" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: q, shows: "q [＿]" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "q [7]" }] } }
expectedFailures:
    cells:
        ref: "#6034"
        reason: "the button is refused, with a warning"
        fails:
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
            - 'after step 1 (click): q shows'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
            - 'after step 2 (setBoolean): q shows'
            - 'after step 2 (setBoolean): unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
            - 'after step 3 (setBoolean): q shows'
            - 'after step 3 (setBoolean): unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
```

```yaml case
name: children added by a button in an iteration read that iteration's component, follow it, and show a blank while it isn't there
principle: REPEATS-1.3
doenetML: |
    <mathInput name="k" prefill="2"/>
    <repeatForSequence name="r" length="$k" valueName="v"><mathInput name="n" prefill="$v"/><callAction name="ca" target="$q" actionName="addChildren"><p>[$n]</p></callAction></repeatForSequence>
    <section name="q"><p>q</p></section>
expect: { showsOf: [{ name: q, shows: "q" }], diagnostics: &i [{ level: info, marks: 'length="$k"' }] }
steps:
    - { do: click, name: "r[2].ca", expect: { showsOf: [{ name: q, shows: "q [2]" }], diagnostics: *i } }
    - { do: typeMath, name: "r[2].n", value: "x", expect: { showsOf: [{ name: q, shows: "q [x]" }], diagnostics: *i } }
    - { do: typeMath, name: k, value: "1", expect: { showsOf: [{ name: q, shows: "q [＿]" }], diagnostics: *i } }
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: q, shows: "q [x]" }], diagnostics: *i } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "q [x]" }], diagnostics: *i } }
expectedFailures:
    cells:
        ref: "#6034"
        reason: "the button is refused, with a warning"
        fails:
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
            - 'after step 1 (click): q shows'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
            - 'after step 2 (typeMath): q shows'
            - 'after step 2 (typeMath): unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
            - 'after step 3 (typeMath): q shows'
            - 'after step 3 (typeMath): unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
            - 'after step 4 (typeMath): q shows'
            - 'after step 4 (typeMath): unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
            - 'after step 5 (reload): q shows'
            - 'after step 5 (reload): unexpected warning cells-action-unsupported at "<callAction name=\"ca\" target=\"$q\" actionName=\"addChildren\"><p>[$n]</p></callAction>"'
    js:
        ref: "#6034"
        reason: "the child shows a blank, with a warning that its reference names nothing"
        fails:
            - 'after the load: no info at "length=\"$k\""'
            - 'after step 1 (click): q shows'
            - 'after step 1 (click): no info at "length=\"$k\""'
            - 'after step 1 (click): unexpected warning doenet-w0104 at "$n"'
            - 'after step 2 (typeMath): q shows'
            - 'after step 2 (typeMath): no info at "length=\"$k\""'
            - 'after step 2 (typeMath): unexpected warning doenet-w0104 at "$n"'
            - 'after step 3 (typeMath): no info at "length=\"$k\""'
            - 'after step 3 (typeMath): unexpected warning doenet-w0104 at "$n"'
            - 'after step 4 (typeMath): q shows'
            - 'after step 4 (typeMath): no info at "length=\"$k\""'
            - 'after step 4 (typeMath): unexpected warning doenet-w0104 at "$n"'
            - 'after step 5 (reload): q shows'
            - 'after step 5 (reload): no info at "length=\"$k\""'
            - 'after step 5 (reload): unexpected warning doenet-w0104 at "$n"'
```

```yaml case
name: with a target named by an index that changes, each click adds to the one it names then
principle: ACTIONS-1.2
doenetML: |
    <mathInput name="k" prefill="1"/><repeat name="r" for="1 2" valueName="v"><section name="g"><p>s$v</p></section></repeat>
    <callAction name="ca" target="$r[$k].g" actionName="addChildren"><p>new</p></callAction>
expect: &l { showsOf: [{ name: "r[1].g", shows: "s1" }, { name: "r[2].g", shows: "s2" }], diagnostics: &i [{ level: info, marks: "$r[$k].g" }] }
steps:
    - { do: click, name: ca, expect: { showsOf: [{ name: "r[1].g", shows: "s1 new" }, { name: "r[2].g", shows: "s2" }], diagnostics: *i } }
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: "r[1].g", shows: "s1 new" }, { name: "r[2].g", shows: "s2" }], diagnostics: *i } }
    - { do: click, name: ca, expect: { showsOf: [{ name: "r[1].g", shows: "s1 new" }, { name: "r[2].g", shows: "s2 new" }], diagnostics: *i } }
    - { do: reload, expect: { showsOf: [{ name: "r[1].g", shows: "s1 new" }, { name: "r[2].g", shows: "s2 new" }], diagnostics: *i } }
expectedFailures:
    cells:
        ref: "#6034"
        reason: "the button adds nothing"
        fails:
            - 'after step 1 (click): r[1].g shows'
            - 'after step 2 (typeMath): r[1].g shows'
            - 'after step 3 (click): r[1].g shows'
            - 'after step 3 (click): r[2].g shows'
            - 'after step 4 (reload): r[1].g shows'
            - 'after step 4 (reload): r[2].g shows'
    js:
        ref: "#6034"
        reason: "no info"
        fails:
            - 'after the load: no info at "$r[$k].g"'
            - 'after step 1 (click): no info at "$r[$k].g"'
            - 'after step 2 (typeMath): no info at "$r[$k].g"'
            - 'after step 3 (click): no info at "$r[$k].g"'
            - 'after step 4 (reload): no info at "$r[$k].g"'
```

```yaml case
name: children are added to a target in an iteration or a case, and are there when the case is shown again and after a reload
principle: REFERENCES-1.9
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><p name="l">$v</p><section name="g"><p>s$v</p></section></repeat><callAction name="ca" target="$r[2].g" actionName="addChildren"><p>new</p></callAction>
    <booleanInput name="b" prefill="true"/><div name="d"><conditionalContent condition="$b"><section name="h"><p>k</p></section></conditionalContent></div><callAction name="cb" target="$h" actionName="addChildren"><p>more</p></callAction>
expect: { showsOf: [{ name: "r[1].g", shows: "s1" }, { name: "r[2].g", shows: "s2" }, { name: d, shows: "k" }] }
steps:
    - { do: click, name: ca, expect: { showsOf: [{ name: "r[1].g", shows: "s1" }, { name: "r[2].g", shows: "s2 new" }] } }
    - { do: click, name: cb, expect: { showsOf: [{ name: d, shows: "k more" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: d, shows: "" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: d, shows: "k more" }] } }
    - { do: reload, expect: { showsOf: [{ name: "r[2].g", shows: "s2 new" }, { name: d, shows: "k more" }] } }
expectedFailures:
    cells:
        ref: "#6034"
        reason: "the button adds nothing"
        fails:
            - 'after step 1 (click): r[2].g shows'
            - 'after step 2 (click): d shows'
            - 'after step 4 (setBoolean): d shows'
            - 'after step 5 (reload): r[2].g shows'
            - 'after step 5 (reload): d shows'
```

```yaml case
name: a second addChildren with the same target keeps the forty children the first one added, and their values
doenetML: |
    <setup><number name="a">0</number></setup>
    <tabular name="q"><row><cell>k</cell></row></tabular>
    <updateValue name="c" target="$a" newValue="$a+1"/><callAction actionName="addChildren" target="$q" triggerWith="$c"><row><cell><number copyWithState="$a"/></cell></row></callAction>
    <updateValue name="d" target="$a" newValue="$a+1"/><callAction actionName="addChildren" target="$q" triggerWith="$d"><row><cell><number copyWithState="$a"/></cell></row></callAction>
expect: { showsOf: [{ name: q, shows: "k" }] }
steps:
    - &c { do: click, name: c, expect: {} }
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - *c
    - { do: click, name: d, expect: { showsOf: [{ name: q, shows: "k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41" }] } }
    - { do: click, name: d, expect: { showsOf: [{ name: q, shows: "k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42" }] } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "k 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 42" }] } }
expectedFailures:
    cells:
        ref: "#6021"
        reason: "the added children disappear, then lose their values"
        fails:
            - 'after step 41 (click): q shows'
            - 'after step 42 (click): q shows'
            - 'after step 43 (reload): q shows'
```

```yaml case
name: addChildren in a copied module adds the copy's values to a target outside it
principle: COPIES-1.4
doenetML: |
    <tabular name="q"><row><cell>k</cell></row></tabular>
    <setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><number name="k">3</number><updateValue name="c" target="$k" newValue="$k+1"/><callAction actionName="addChildren" target="$q" triggerWith="$c"><row><cell><number copyWithState="$k"/></cell><cell>$n</cell></row></callAction></module></setup>
    <module name="x" copy="$m" n="7"/>
expect: { showsOf: [{ name: q, shows: "k" }] }
steps:
    - { do: click, name: x.c, expect: { showsOf: [{ name: q, shows: "k 4 7" }] } }
    - { do: click, name: x.c, expect: { showsOf: [{ name: q, shows: "k 4 7 5 7" }] } }
expectedFailures:
    cells:
        ref: "#6016"
        reason: "the rows have the values of the module that was copied"
        fails:
            - 'after step 1 (click): q shows'
            - 'after step 2 (click): q shows'
```

```yaml case
name: a hidden child that is a copy stays hidden, added to a graph in a copied module
principle: [callAction.add-children, INHERITANCE-1.12]
doenetML: |
    <setup><module name="m"><number name="k">3</number><callAction name="ca" actionName="addChildren" target="$g"><number copyWithState="$k" hide/><point>(1,2)</point></callAction><graph name="g"/></module></setup><module name="c" copy="$m"/>
expect: { shows: "3[graph:]" }
steps:
    - { do: click, name: c.ca, expect: { shows: "3[graph: point]" } }
    - { do: click, name: c.ca, expect: { shows: "3[graph: point, point]" } }
expectedFailures:
    cells:
        ref: "#6004"
        reason: "the hidden number is drawn"
        fails:
            - "after step 1 (click): shows"
            - "after step 2 (click): shows"
```

```yaml case
name: each click adds the callAction's children after the target's own, an extend of the target shows them, and a reload keeps them
doenetML: |
    <graph name="g"><point>(1,2)</point></graph>
    <graph name="g2" extend="$g"/>
    <p name="ps"><collect componentType="point" from="$g"/></p>
    <callAction name="add" target="$g" actionName="addChildren"><label>Add</label><point>(3,4)</point></callAction>
expect:
    shows: "[graph: point] [graph: point] (1, 2) Add"
steps:
    - do: click
      name: add
      expect:
          shows: "[graph: point, point] [graph: point, point] (1, 2), (3, 4) Add"
    - do: click
      name: add
      expect:
          shows: "[graph: point, point, point] [graph: point, point, point] (1, 2), (3, 4), (3, 4) Add"
    - do: reload
      expect:
          shows: "[graph: point, point, point] [graph: point, point, point] (1, 2), (3, 4), (3, 4) Add"
```

```yaml case
name: a section, a tabular and a stickyGroup take addChildren too
doenetML: |
    <section name="sec"><title>S</title><p>a</p></section>
    <tabular name="t"><row><cell>c</cell></row></tabular>
    <graph><stickyGroup name="sg"><point>(1,2)</point></stickyGroup></graph>
    <p name="ps"><collect componentType="point" from="$sg"/></p>
    <callAction name="a1" target="$sec" actionName="addChildren"><label>A1</label><p>b</p></callAction>
    <callAction name="a2" target="$t" actionName="addChildren"><label>A2</label><row><cell>d</cell></row></callAction>
    <callAction name="a3" target="$sg" actionName="addChildren"><label>A3</label><point>(3,4)</point></callAction>
expect:
    showsOf:
        - { name: sec, shows: "S a" }
        - { name: t, shows: "c" }
        - { name: ps, shows: "(1, 2)" }
steps:
    - do: click
      name: a1
      expect:
          showsOf:
              - { name: sec, shows: "S a b" }
    - do: click
      name: a2
      expect:
          showsOf:
              - { name: t, shows: "c d" }
    - do: click
      name: a3
      expect:
          showsOf:
              - { name: ps, shows: "(1, 2), (3, 4)" }
```

```yaml case
name: deleteChildren removes the children added, the last first, and never one written in the target
doenetML: |
    <graph name="g"><point>(1,2)</point></graph>
    <p name="ps"><collect componentType="point" from="$g"/></p>
    <callAction name="add" target="$g" actionName="addChildren"><label>Add</label><point>(3,4)</point></callAction>
    <callAction name="add2" target="$g" actionName="addChildren"><label>Add2</label><point>(5,6)</point></callAction>
    <callAction name="del" target="$g" actionName="deleteChildren" number="1"><label>Del</label></callAction>
expect:
    showsOf:
        - { name: ps, shows: "(1, 2)" }
steps:
    - do: click
      name: add
      expect:
          showsOf:
              - { name: ps, shows: "(1, 2), (3, 4)" }
    - do: click
      name: add2
      expect:
          showsOf:
              - { name: ps, shows: "(1, 2), (3, 4), (5, 6)" }
    - do: click
      name: del
      expect:
          showsOf:
              - { name: ps, shows: "(1, 2), (3, 4)" }
    - do: reload
      expect:
          showsOf:
              - { name: ps, shows: "(1, 2), (3, 4)" }
    - do: click
      name: del
      expect:
          showsOf:
              - { name: ps, shows: "(1, 2)" }
    - do: click
      name: del
      expect:
          showsOf:
              - { name: ps, shows: "(1, 2)" }
```

```yaml case
name: deleteChildren with no number takes back one time addChildren acted
doenetML: |
    <graph name="g"><point>(0,0)</point></graph><p name="ps"><collect componentType="point" from="$g"/></p>
    <callAction name="add" target="$g" actionName="addChildren"><label>Add</label><point>(1,2)</point><point>(3,4)</point></callAction>
    <callAction name="add2" target="$g" actionName="addChildren"><label>Add2</label><point>(5,6)</point></callAction>
    <callAction name="del" target="$g" actionName="deleteChildren"><label>Del</label></callAction>
expect: { showsOf: [{ name: ps, shows: "(0,0)" }] }
steps:
    - { do: click, name: add, expect: { showsOf: [{ name: ps, shows: "(0,0), (1,2), (3,4)" }] } }
    - { do: click, name: add2, expect: { showsOf: [{ name: ps, shows: "(0,0), (1,2), (3,4), (5,6)" }] } }
    - { do: click, name: del, expect: { showsOf: [{ name: ps, shows: "(0,0), (1,2), (3,4)" }] } }
    - { do: click, name: del, expect: { showsOf: [{ name: ps, shows: "(0,0)" }] } }
    - { do: click, name: del, expect: { showsOf: [{ name: ps, shows: "(0,0)" }] } }
expectedFailures:
    js:
        ref: "#5476"
        reason: "nothing is removed"
        fails:
            - "after step 3 (click): ps shows"
            - "after step 4 (click): ps shows"
            - "after step 5 (click): ps shows"
```

```yaml case
name: a point added is dragged as a point written there is, in each graph that shows it, and one added after it is deleted is where the callAction writes it
principle: [REFERENCES-1.4, SAVING-2.1]
doenetML: |
    <section name="s"><title>S</title><graph name="g"><point>(1,2)</point></graph><graph name="g2" extend="$g"/></section><section name="s2" extend="$s"/>
    <callAction name="add" target="$s.g" actionName="addChildren"><point>(3,4)</point></callAction><callAction name="del" target="$s.g" actionName="deleteChildren" number="1"/><p name="ps"><collect componentType="point" from="$s.g"/></p>
expect: { renders: { "s.g/point[1]": { coords: [1, 2] } } }
steps:
    - { do: click, name: add, expect: { renders: { "s.g/point[2]": { coords: [3, 4] }, "s2.g2/point[2]": { coords: [3, 4] } } } }
    - { do: drag, name: "s.g/point[2]", to: [-2, 5], expect: { renders: { "s.g/point[1]": { coords: [1, 2] }, "s.g/point[2]": { coords: [-2, 5] }, "s.g2/point[2]": { coords: [-2, 5] }, "s2.g/point[2]": { coords: [-2, 5] } }, showsOf: [{ name: ps, shows: "(1,2), (-2,5)" }] } }
    - { do: reload, expect: { renders: { "s.g/point[2]": { coords: [-2, 5] }, "s2.g2/point[2]": { coords: [-2, 5] } } } }
    - { do: drag, name: "s2.g2/point[2]", to: [6, 7], expect: { renders: { "s.g/point[2]": { coords: [6, 7] } } } }
    - { do: click, name: add, expect: { renders: { "s.g/point[2]": { coords: [6, 7] }, "s.g/point[3]": { coords: [3, 4] } } } }
    - { do: drag, name: "s.g/point[3]", to: [0, 1], expect: { renders: { "s.g/point[2]": { coords: [6, 7] }, "s.g/point[3]": { coords: [0, 1] } } } }
    - { do: click, name: del, expect: { renders: { "s.g/point[2]": { coords: [6, 7] } } } }
    - { do: click, name: add, expect: { renders: { "s.g/point[2]": { coords: [6, 7] }, "s.g/point[3]": { coords: [3, 4] } } } }
    - { do: click, name: del, expect: { showsOf: [{ name: ps, shows: "(1,2), (6,7)" }] } }
    - { do: reload, expect: { showsOf: [{ name: ps, shows: "(1,2), (6,7)" }] } }
    - { do: click, name: add, expect: { renders: { "s.g/point[3]": { coords: [3, 4] } } } }
    - { do: reload, expect: { renders: { "s.g/point[2]": { coords: [6, 7] }, "s.g/point[3]": { coords: [3, 4] } } } }
```

```yaml case
name: a point added by a chained action, in a triggerSet or in an iteration is dragged alone, and the next one added is where the callAction writes it
doenetML: |
    <setup><number name="n">1</number></setup><graph name="g"/><graph name="h"/>
    <updateValue name="u" target="$n" newValue="2"/><callAction target="$g" actionName="addChildren" triggerWith="$u"><point>(3,4)</point></callAction>
    <triggerSet name="t"><updateValue target="$n" newValue="3"/><callAction target="$h" actionName="addChildren"><point>(5,6)</point></callAction></triggerSet>
    <repeatForSequence name="r" length="2"><graph name="k"/><updateValue name="v" target="$n" newValue="4"/><callAction target="$k" actionName="addChildren" triggerWith="$v"><point>(7,8)</point></callAction></repeatForSequence>
expect: {}
steps:
    - { do: click, name: u, expect: { renders: { "g/point[1]": { coords: [3, 4] } } } }
    - { do: drag, name: "g/point[1]", to: [1, 1], expect: { renders: { "g/point[1]": { coords: [1, 1] } } } }
    - { do: click, name: u, expect: { renders: { "g/point[1]": { coords: [1, 1] }, "g/point[2]": { coords: [3, 4] } } } }
    - { do: click, name: t, expect: { renders: { "h/point[1]": { coords: [5, 6] } } } }
    - { do: drag, name: "h/point[1]", to: [2, 2], expect: { renders: { "h/point[1]": { coords: [2, 2] }, "g/point[1]": { coords: [1, 1] } } } }
    - { do: click, name: "r[1].v", expect: { renders: { "r[1].k/point[1]": { coords: [7, 8] } } } }
    - { do: click, name: "r[2].v", expect: { renders: { "r[2].k/point[1]": { coords: [7, 8] } } } }
    - { do: drag, name: "r[2].k/point[1]", to: [0, 3], expect: { renders: { "r[1].k/point[1]": { coords: [7, 8] }, "r[2].k/point[1]": { coords: [0, 3] } } } }
```

```yaml case
name: deleteChildren's number counts the times addChildren acted, not the children, also after a reload
doenetML: |
    <graph name="g"/>
    <p name="ps"><collect componentType="point" from="$g"/></p>
    <callAction name="addA" target="$g" actionName="addChildren"><label>A</label><point>(1,2)</point></callAction>
    <callAction name="addB" target="$g" actionName="addChildren"><label>B</label><point>(3,4)</point><point>(5,6)</point></callAction>
    <callAction name="del1" target="$g" actionName="deleteChildren" number="1"><label>D1</label></callAction>
    <callAction name="del2" target="$g" actionName="deleteChildren" number="2"><label>D2</label></callAction>
expect: { showsOf: [{ name: ps, shows: "" }] }
steps:
    - { do: click, name: addB, expect: { showsOf: [{ name: ps, shows: "(3, 4), (5, 6)" }] } }
    - { do: click, name: del1, expect: { showsOf: [{ name: ps, shows: "" }] } }
    - { do: click, name: addA, expect: { showsOf: [{ name: ps, shows: "(1, 2)" }] } }
    - { do: click, name: addB, expect: { showsOf: [{ name: ps, shows: "(1, 2), (3, 4), (5, 6)" }] } }
    - { do: click, name: addA, expect: { showsOf: [{ name: ps, shows: "(1, 2), (3, 4), (5, 6), (1, 2)" }] } }
    - { do: click, name: addB, expect: { showsOf: [{ name: ps, shows: "(1, 2), (3, 4), (5, 6), (1, 2), (3, 4), (5, 6)" }] } }
    - { do: click, name: del2, expect: { showsOf: [{ name: ps, shows: "(1, 2), (3, 4), (5, 6)" }] } }
    - { do: reload, expect: { showsOf: [{ name: ps, shows: "(1, 2), (3, 4), (5, 6)" }] } }
    - { do: click, name: del1, expect: { showsOf: [{ name: ps, shows: "(1, 2)" }] } }
    - { do: click, name: addB, expect: { showsOf: [{ name: ps, shows: "(1, 2), (3, 4), (5, 6)" }] } }
    - { do: reload, expect: { showsOf: [{ name: ps, shows: "(1, 2), (3, 4), (5, 6)" }] } }
```

```yaml case
principle: [ACTIONS-1.1, ACTIONS-2.1, sampleRandomNumbers.resample]
name: an addChildren chained to a resample, to two actions, or to an action chained to the resample adds its children each time, and isn't drawn (seven draws of a die compared together, so a repeat by chance is negligible)
doenetML: |
    <p name="nums"><sampleRandomNumbers name="s" numSamples="7" type="discreteUniform" from="1" to="6"/></p>
    <p name="ok"><boolean><min>$s</min> >= 1 and <max>$s</max> <= 6</boolean> $s.numItems <boolean><sum><repeat for="$s" valueName="v">$v</repeat></sum> = <sum>$s</sum></boolean></p>
    <p name="ints"><repeat for="$s" valueName="v"><isInteger>$v</isInteger></repeat></p>
    <p name="v"><number name="n">1</number> <number name="k">1</number></p>
    <callAction name="rs" target="$s" actionName="resample"><label>Roll</label></callAction>
    <updateValue name="in" target="$k" newValue="$k+1"><label>In</label></updateValue>
    <updateValue name="addOne" target="$n" newValue="$n+1" triggerWith="$rs"/>
    <graph name="g"><point>(1,2)</point></graph>
    <graph name="g2"><point>(1,2)</point></graph>
    <p name="ps"><collect componentType="point" from="$g"/></p>
    <p name="ps2"><collect componentType="point" from="$g2"/></p>
    <callAction target="$g" actionName="addChildren" triggerWith="$rs $in"><label>Add</label><point>(3,4)</point></callAction>
    <callAction target="$g2" actionName="addChildren" triggerWith="$addOne"><label>Add2</label><point>(5,6)</point></callAction>
expect:
    shows: "«a» true 7 true true, true, true, true, true, true, true 1 1 Roll In [graph: point] [graph: point] (1, 2) (1, 2)"
steps:
    - do: click
      name: rs
      expect:
          shows: "«≠a» true 7 true true, true, true, true, true, true, true 2 1 Roll In [graph: point, point] [graph: point, point] (1, 2), (3, 4) (1, 2), (5, 6)"
          showsOf:
              - { name: nums, shows: "«b»" }
    - do: click
      name: in
      expect:
          shows: "«b» true 7 true true, true, true, true, true, true, true 2 2 Roll In [graph: point, point, point] [graph: point, point] (1, 2), (3, 4), (3, 4) (1, 2), (5, 6)"
    - do: click
      name: rs
      expect:
          shows: "«≠b» true 7 true true, true, true, true, true, true, true 3 2 Roll In [graph: point, point, point, point] [graph: point, point, point] (1, 2), (3, 4), (3, 4), (3, 4) (1, 2), (5, 6), (5, 6)"
```

```yaml case
principle: [ACTIONS-1.1, sampleRandomNumbers.resample]
name: in each iteration of a repeat, an addChildren chained to that iteration's resample adds to that iteration's graph only (seven draws of a die compared together, so a repeat by chance is negligible)
doenetML: |
    <repeat name="sets" for="1 2">
      <p name="nums"><sampleRandomNumbers name="s" numSamples="7" type="discreteUniform" from="1" to="6"/></p>
      <callAction name="rs" target="$s" actionName="resample"><label>Roll</label></callAction>
      <graph name="g"><point>(1,2)</point></graph>
      <callAction target="$g" actionName="addChildren" triggerWith="$rs"><label>Add</label><point>(3,4)</point></callAction>
    </repeat>
expect:
    shows: "«a» Roll [graph: point] «b» Roll [graph: point]"
steps:
    - do: click
      name: sets[1].rs
      expect:
          shows: "«≠a» Roll [graph: point, point] «b» Roll [graph: point]"
          showsOf:
              - { name: "sets[1].nums", shows: "«c»" }
    - do: click
      name: sets[2].rs
      expect:
          shows: "«c» Roll [graph: point, point] «≠b» Roll [graph: point, point]"
```

```yaml case
principle: [ACTIONS-1.1, ACTIONS-2.1, sampleRandomNumbers.resample]
name: an addChildren with triggerWhen adds each time it becomes true, as a point is dragged in and out of a quadrant, and a resample chained to it follows (seven draws of a die compared together, so a repeat by chance is negligible)
doenetML: |
    <graph name="g"><point name="P">(-1,2)</point></graph>
    <p name="nums"><sampleRandomNumbers name="s" numSamples="7" type="discreteUniform" from="1" to="6"/></p>
    <callAction name="addPoint" target="$g" actionName="addChildren" triggerWhen="$P.x > 0 and $P.y > 0"><label>Add</label><point>(3,4)</point></callAction>
    <callAction target="$s" actionName="resample" triggerWith="$addPoint"><label>Roll</label></callAction>
expect:
    shows: "[graph: point] «a»"
steps:
    - { do: drag, name: P, to: [-1, -7], expect: { shows: "[graph: point] «a»" } }
    - { do: drag, name: P, to: [3, -4], expect: { shows: "[graph: point] «a»" } }
    - do: drag
      name: P
      to: [1, 7]
      expect:
          shows: "[graph: point, point] «≠a»"
          showsOf:
              - { name: nums, shows: "«b»" }
    - { do: drag, name: P, to: [5, 9], expect: { shows: "[graph: point, point] «b»" } }
    - { do: drag, name: P, to: [-3, 4], expect: { shows: "[graph: point, point] «b»" } }
    - do: drag
      name: P
      to: [4, 2]
      expect:
          shows: "[graph: point, point, point] «≠b»"
          showsOf:
              - { name: nums, shows: "«c»" }
    - { do: drag, name: P, to: [9, 7], expect: { shows: "[graph: point, point, point] «c»" } }
```

```yaml case
name: a copyWithState of a group that addChildren adds to a graph holds the points where they were left when it acted, and stays there as they are dragged on, through a reload
principle: COPIES-1.2
doenetML: |
    <graph><group name="gr"><point name="P"/><point name="Q"/></group></graph><graph name="g2"/>
    <callAction name="take1" target="$g2" actionName="addChildren"><label>Take</label><group copyWithState="$gr"/></callAction>
    <p name="s1">$gr.P $gr.Q</p><p name="t1"><collect componentType="point" from="$g2"/></p>
expect: { showsOf: [{ name: s1, shows: "(0,0) (0,0)" }, { name: t1, shows: "" }] }
steps:
    - { do: drag, name: "gr.P", to: [-1, 7], expect: { showsOf: [{ name: s1, shows: "(-1,7) (0,0)" }, { name: t1, shows: "" }] } }
    - { do: drag, name: "gr.Q", to: [5, 3], expect: { showsOf: [{ name: s1, shows: "(-1,7) (5,3)" }, { name: t1, shows: "" }] } }
    - { do: click, name: take1, expect: { showsOf: [{ name: s1, shows: "(-1,7) (5,3)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
    - { do: drag, name: "gr.P", to: [2, -9], expect: { showsOf: [{ name: s1, shows: "(2,-9) (5,3)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
    - { do: drag, name: "gr.Q", to: [1, 8], expect: { showsOf: [{ name: s1, shows: "(2,-9) (1,8)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
    - { do: reload, expect: { showsOf: [{ name: s1, shows: "(2,-9) (1,8)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
```

```yaml case
name: a copyWithState of a repeatForSequence that addChildren adds to a graph holds the points where they were left when it acted, and stays there as extends of them are dragged on
principle: [COPIES-1.2, INHERITANCE-2.3]
doenetML: |
    <graph><repeatForSequence name="r" length="2" valueName="i"><point>(1, <number copyWithState="$i"/>)</point></repeatForSequence><setup><point name="P" extend="$r[1]"/><point name="Q" extend="$r[2]"/></setup></graph><graph name="g2"/>
    <callAction name="take1" target="$g2" actionName="addChildren"><label>Take</label><repeatForSequence copyWithState="$r"/></callAction>
    <p name="s1">$P $Q</p><p name="t1"><collect componentType="point" from="$g2"/></p>
expect: { showsOf: [{ name: s1, shows: "(1,1) (1,2)" }, { name: t1, shows: "" }] }
steps:
    - { do: drag, name: "P", to: [-1, 7], expect: { showsOf: [{ name: s1, shows: "(-1,7) (1,2)" }, { name: t1, shows: "" }] } }
    - { do: drag, name: "Q", to: [5, 3], expect: { showsOf: [{ name: s1, shows: "(-1,7) (5,3)" }, { name: t1, shows: "" }] } }
    - { do: click, name: take1, expect: { showsOf: [{ name: s1, shows: "(-1,7) (5,3)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
    - { do: drag, name: "P", to: [2, -9], expect: { showsOf: [{ name: s1, shows: "(2,-9) (5,3)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
    - { do: drag, name: "Q", to: [1, 8], expect: { showsOf: [{ name: s1, shows: "(2,-9) (1,8)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
```

```yaml case
name: a copyWithState of a group holding a repeat that addChildren adds to a graph holds the points where they were left when it acted, and stays there as extends of them are dragged on
principle: [COPIES-1.2, INHERITANCE-2.3]
doenetML: |
    <graph><group name="gr"><setup><sequence name="s" length="2"/></setup><repeat name="r" for="$s" valueName="i"><point>(1, <number copy="$i"/>)</point></repeat><setup><point name="P" extend="$r[1]"/><point name="Q" extend="$r[2]"/></setup></group></graph><graph name="g2"/>
    <callAction name="take1" target="$g2" actionName="addChildren"><label>Take</label><group copyWithState="$gr"/></callAction>
    <p name="s1">$gr.P $gr.Q</p><p name="t1"><collect componentType="point" from="$g2"/></p>
expect: { showsOf: [{ name: s1, shows: "(1,1) (1,2)" }, { name: t1, shows: "" }] }
steps:
    - { do: drag, name: "gr.P", to: [-1, 7], expect: { showsOf: [{ name: s1, shows: "(-1,7) (1,2)" }, { name: t1, shows: "" }] } }
    - { do: drag, name: "gr.Q", to: [5, 3], expect: { showsOf: [{ name: s1, shows: "(-1,7) (5,3)" }, { name: t1, shows: "" }] } }
    - { do: click, name: take1, expect: { showsOf: [{ name: s1, shows: "(-1,7) (5,3)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
    - { do: drag, name: "gr.P", to: [2, -9], expect: { showsOf: [{ name: s1, shows: "(2,-9) (5,3)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
    - { do: drag, name: "gr.Q", to: [1, 8], expect: { showsOf: [{ name: s1, shows: "(2,-9) (1,8)" }, { name: t1, shows: "(-1,7), (5,3)" }] } }
```

```yaml case
name: rows added to a tabular with none are its rows, and deleting more children than were added removes only those
doenetML: |
    <tabular name="t"/><p name="n">$t.numColumns</p>
    <callAction name="add" target="$t" actionName="addChildren"><label>A</label><row><cell>a</cell><cell>b</cell><cell>c</cell></row></callAction>
    <callAction name="del" target="$t" actionName="deleteChildren" number="5"><label>D</label></callAction>
expect: { showsOf: [{ name: n, shows: "0" }] }
steps:
    - { do: click, name: del, expect: { showsOf: [{ name: n, shows: "0" }] } }
    - { do: click, name: add, expect: { showsOf: [{ name: t, shows: "a b c" }, { name: n, shows: "3" }] } }
    - { do: click, name: add, expect: { showsOf: [{ name: t, shows: "a b c a b c" }, { name: n, shows: "3" }] } }
    - { do: reload, expect: { showsOf: [{ name: t, shows: "a b c a b c" }, { name: n, shows: "3" }] } }
    - { do: click, name: del, expect: { showsOf: [{ name: n, shows: "0" }] } }
```

```yaml case
name: deleteChildren removes what was added to a section, a problem and a stickyGroup, and keeps what is written there
doenetML: |
    <section name="s"><title>S</title><graph><point>(0,0)</point></graph></section><problem name="b"><title>B</title><p>a</p></problem><graph><stickyGroup name="g"><point>(1,2)</point></stickyGroup></graph>
    <p name="p"><collect componentType="point" from="$s"/> | <collect componentType="point" from="$b"/> | <collect componentType="point" from="$g"/></p>
    <callAction name="as" target="$s" actionName="addChildren"><label>1</label><graph><point>(3,4)</point></graph></callAction><callAction name="ds" target="$s" actionName="deleteChildren" number="1"><label>2</label></callAction>
    <callAction name="ab" target="$b" actionName="addChildren"><label>3</label><graph><point>(5,6)</point></graph></callAction><callAction name="db" target="$b" actionName="deleteChildren" number="1"><label>4</label></callAction>
    <callAction name="ag" target="$g" actionName="addChildren"><label>5</label><point>(7,8)</point></callAction><callAction name="dg" target="$g" actionName="deleteChildren" number="1"><label>6</label></callAction>
expect: { showsOf: [{ name: p, shows: "(0, 0) | | (1, 2)" }] }
steps:
    - { do: click, name: as, expect: { showsOf: [{ name: p, shows: "(0, 0), (3, 4) | | (1, 2)" }] } }
    - { do: click, name: ab, expect: { showsOf: [{ name: p, shows: "(0, 0), (3, 4) | (5, 6) | (1, 2)" }, { name: b, shows: "B a [graph: point]" }] } }
    - { do: click, name: ag, expect: { showsOf: [{ name: p, shows: "(0, 0), (3, 4) | (5, 6) | (1, 2), (7, 8)" }] } }
    - { do: click, name: ds, expect: { showsOf: [{ name: p, shows: "(0, 0) | (5, 6) | (1, 2), (7, 8)" }] } }
    - { do: click, name: db, expect: { showsOf: [{ name: p, shows: "(0, 0) | | (1, 2), (7, 8)" }, { name: b, shows: "B a" }] } }
    - { do: click, name: dg, expect: { showsOf: [{ name: p, shows: "(0, 0) | | (1, 2)" }] } }
```

```yaml case
principle: REFERENCES-1.9
name: rows added to an extend of a tabular come after the extend's own, and its source doesn't have them
doenetML: |
    <tabular name="t"><row><cell>a</cell></row></tabular><tabular extend="$t" name="t2"><row><cell>b</cell></row></tabular>
    <callAction name="add" target="$t2" actionName="addChildren"><label>A</label><row><cell>c</cell></row></callAction>
    <callAction name="del" target="$t2" actionName="deleteChildren" number="1"><label>D</label></callAction>
expect: { showsOf: [{ name: t, shows: "a" }, { name: t2, shows: "a b" }] }
steps:
    - { do: click, name: add, expect: { showsOf: [{ name: t, shows: "a" }, { name: t2, shows: "a b c" }] } }
    - { do: click, name: del, expect: { showsOf: [{ name: t, shows: "a" }, { name: t2, shows: "a b" }] } }
```

```yaml case
name: cells added to a spreadsheet are at the places they say, in its extend too, kept through a reload and deleted
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>a</cell></spreadsheet><spreadsheet extend="$s" name="s2"/>
    <callAction name="add" target="$s" actionName="addChildren"><label>A</label><cell rowNum="2" colNum="B">x</cell></callAction>
    <callAction name="del" target="$s" actionName="deleteChildren" number="1"><label>D</label></callAction>
expect:
    renders: { s: { kind: spreadsheet, rows: [["a", ""], ["", ""]] }, s2: { kind: spreadsheet, rows: [["a", ""], ["", ""]] } }
steps:
    - { do: click, name: add, expect: { renders: { s: { kind: spreadsheet, rows: [["a", ""], ["", "x"]] }, s2: { kind: spreadsheet, rows: [["a", ""], ["", "x"]] } } } }
    - { do: reload, expect: { renders: { s: { kind: spreadsheet, rows: [["a", ""], ["", "x"]] }, s2: { kind: spreadsheet, rows: [["a", ""], ["", "x"]] } } } }
    - { do: click, name: del, expect: { renders: { s: { kind: spreadsheet, rows: [["a", ""], ["", ""]] }, s2: { kind: spreadsheet, rows: [["a", ""], ["", ""]] } } } }
```

```yaml case
principle: [spreadsheet.extend, REFERENCES-1.9]
name: cells added to an extend of a spreadsheet are the extend's own, in an extend of that too, and the source doesn't have them
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="3"><cell>a</cell></spreadsheet><spreadsheet extend="$s" name="s2"/><spreadsheet extend="$s2" name="s3"/>
    <callAction name="add" target="$s2" actionName="addChildren"><label>A</label><cell rowNum="1" colNum="B">x</cell></callAction>
    <callAction name="add0" target="$s" actionName="addChildren"><label>B</label><cell rowNum="1" colNum="C">y</cell></callAction>
    <callAction name="del" target="$s2" actionName="deleteChildren" number="1"><label>D</label></callAction>
expect:
    renders: { s: { kind: spreadsheet, rows: [["a", "", ""]] }, s2: { kind: spreadsheet, rows: [["a", "", ""]] }, s3: { kind: spreadsheet, rows: [["a", "", ""]] } }
steps:
    - { do: click, name: add, expect: { renders: { s: { kind: spreadsheet, rows: [["a", "", ""]] }, s2: { kind: spreadsheet, rows: [["a", "x", ""]] }, s3: { kind: spreadsheet, rows: [["a", "x", ""]] } } } }
    - { do: click, name: add0, expect: { renders: { s: { kind: spreadsheet, rows: [["a", "", "y"]] }, s2: { kind: spreadsheet, rows: [["a", "x", "y"]] }, s3: { kind: spreadsheet, rows: [["a", "x", "y"]] } } } }
    - { do: click, name: del, expect: { renders: { s: { kind: spreadsheet, rows: [["a", "", "y"]] }, s2: { kind: spreadsheet, rows: [["a", "", "y"]] }, s3: { kind: spreadsheet, rows: [["a", "", "y"]] } } } }
expectedFailures:
    js:
        ref: "#5319"
        reason: "the cells are added to the source"
        fails:
            - "after step 1 (click): renders s: rows[1][2]"
            - "after step 2 (click): renders s: rows[1][2]"
            - "after step 3 (click): renders s: rows[1][2]"
            - "after step 3 (click): renders s: rows[1][3]"
            - "after step 3 (click): renders s2: rows[1][2]"
            - "after step 3 (click): renders s2: rows[1][3]"
            - "after step 3 (click): renders s3: rows[1][2]"
            - "after step 3 (click): renders s3: rows[1][3]"
```

```yaml case
principle: COPIES-1.1
name: cells added to a copy of a spreadsheet are the copy's, and its extend shows them; its source doesn't have them
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="2"><cell>a</cell></spreadsheet><spreadsheet copy="$s" name="sc"/><spreadsheet extend="$sc" name="se"/>
    <callAction name="add" target="$sc" actionName="addChildren"><label>A</label><cell rowNum="1" colNum="B">x</cell></callAction>
    <callAction name="del" target="$sc" actionName="deleteChildren" number="1"><label>D</label></callAction>
expect:
    renders: { s: { kind: spreadsheet, rows: [["a", ""]] }, sc: { kind: spreadsheet, rows: [["a", ""]] }, se: { kind: spreadsheet, rows: [["a", ""]] } }
steps:
    - { do: click, name: add, expect: { renders: { s: { kind: spreadsheet, rows: [["a", ""]] }, sc: { kind: spreadsheet, rows: [["a", "x"]] }, se: { kind: spreadsheet, rows: [["a", "x"]] } } } }
    - { do: click, name: del, expect: { renders: { s: { kind: spreadsheet, rows: [["a", ""]] }, sc: { kind: spreadsheet, rows: [["a", ""]] }, se: { kind: spreadsheet, rows: [["a", ""]] } } } }
```

```yaml case
principle: [aside.postpone, DIAGNOSTICS-2.1]
name: content added to a closed aside with postponeRendering is there to be collected before it is opened, and shown once it is
doenetML: |
    <aside name="a" postponeRendering><title>A</title></aside><callAction name="add" target="$a" actionName="addChildren"><label>1</label><p>one</p></callAction>
    <collect componentType="p" from="$a" name="c" hide/><div name="d">$c.numItems</div>
expect:
    showsOf: [{ name: a, shows: "A" }, { name: d, shows: "0" }]
    diagnostics: [{ level: warning, marks: "postponeRendering" }]
steps:
    - { do: click, name: add, expect: { showsOf: [{ name: a, shows: "A" }, { name: d, shows: "1" }] } }
    - { do: open, name: a, expect: { showsOf: [{ name: a, shows: "A one" }, { name: d, shows: "1" }] } }
expectedFailures:
    js:
        ref: "#3250 (decision of 2026-12-22), #5191"
        reason: "no warning, and what is inside isn't there until the aside is opened, which won't change"
        fails:
            - 'no warning at "postponeRendering"'
            - "after step 1 (click): d shows"
```

```yaml case
principle: proof.open
name: content added to a closed proof is there to be collected before it is opened, and shown once it is
doenetML: |
    <proof name="a"><title>A</title></proof><callAction name="add" target="$a" actionName="addChildren"><label>1</label><p>one</p></callAction>
    <collect componentType="p" from="$a" name="c" hide/><div name="d">$c.numItems</div>
expect: { showsOf: [{ name: a, shows: "A" }, { name: d, shows: "0" }] }
steps:
    - { do: click, name: add, expect: { showsOf: [{ name: a, shows: "A" }, { name: d, shows: "1" }] } }
    - { do: open, name: a, expect: { showsOf: [{ name: a, shows: "A one" }, { name: d, shows: "1" }] } }
```

```yaml case
principle: SAVING-2.1
name: children added with copyWithState of numbers a button raises hold the values they were added with, through a reload, and more come after them
doenetML: |
    <p name="p"><number name="flips">0</number> <number name="heads">0</number></p>
    <updateValue name="flip" target="$flips" newValue="$flips+1"><label>F</label></updateValue><updateValue name="head" target="$heads" newValue="$heads+1"><label>H</label></updateValue>
    <graph name="g"/><p name="q"><collect componentType="number" from="$g"/></p><p name="r"><repeat for="$cs" valueName="v">$v.endpoints[2]</repeat></p>
    <collect componentType="lineSegment" from="$g" name="cs" hide/>
    <callAction name="rec" target="$g" actionName="addChildren"><label>R</label><number name="n" copyWithState="$flips" hide/><number name="w" copyWithState="$heads" hide/><lineSegment fixed endpoints="($n-1, 0) ($n, $w)"/></callAction>
expect: { showsOf: [{ name: p, shows: "0 0" }, { name: r, shows: "" }] }
steps:
    - { do: click, name: flip, expect: {} }
    - { do: click, name: head, expect: {} }
    - { do: click, name: rec, expect: { showsOf: [{ name: r, shows: "(1, 1)" }] } }
    - { do: click, name: flip, expect: {} }
    - { do: click, name: rec, expect: { showsOf: [{ name: p, shows: "2 1" }, { name: r, shows: "(1, 1), (2, 1)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "2 1" }, { name: r, shows: "(1, 1), (2, 1)" }] } }
    - { do: click, name: flip, expect: {} }
    - { do: click, name: rec, expect: { showsOf: [{ name: r, shows: "(1, 1), (2, 1), (3, 1)" }] } }
```

```yaml case
principle: REFERENCES-1.9
name: deleteChildren on an extend removes what was added to the extend, never what was added to its source
doenetML: |
    <tabular name="t"><row><cell>a</cell></row></tabular><tabular name="t2" extend="$t"/>
    <callAction name="add" target="$t" actionName="addChildren"><label>1</label><row><cell>b</cell></row></callAction>
    <callAction name="add2" target="$t2" actionName="addChildren"><label>2</label><row><cell>c</cell></row></callAction>
    <callAction name="del2" target="$t2" actionName="deleteChildren" number="1"><label>3</label></callAction>
expect: { showsOf: [{ name: t, shows: "a" }, { name: t2, shows: "a" }] }
steps:
    - { do: click, name: add, expect: { showsOf: [{ name: t, shows: "a b" }, { name: t2, shows: "a b" }] } }
    - { do: click, name: del2, expect: { showsOf: [{ name: t, shows: "a b" }, { name: t2, shows: "a b" }] } }
    - { do: click, name: add2, expect: { showsOf: [{ name: t, shows: "a b" }, { name: t2, shows: "a b c" }] } }
    - { do: click, name: del2, expect: { showsOf: [{ name: t, shows: "a b" }, { name: t2, shows: "a b" }] } }
```

```yaml case
name: a copy of a list added to a section an extend shows keeps its values when an action changes the list
principle: [COPIES-1.2, REFERENCES-1.9]
doenetML: |
    <section name="g"><p>a</p></section>
    <section name="h" extend="$g"/>
    <list name="l" type="number">1 2</list>
    <updateValue name="u" target="$l" newValue="3 4"/>
    <callAction name="add" target="$g" actionName="addChildren">
      <label>add</label>
      <list type="number" copyWithState="$l"/>
    </callAction>
expect: {}
steps:
    - do: click
      name: add
      expect: { showsOf: [{ name: g, shows: "a 1, 2" }, { name: h, shows: "a 1, 2" }, { name: l, shows: "1, 2" }] }
    - do: click
      name: u
      expect: { showsOf: [{ name: g, shows: "a 1, 2" }, { name: h, shows: "a 1, 2" }, { name: l, shows: "3, 4" }] }
```
