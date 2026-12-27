# `<callAction>`

What a `<callAction>` does on its own: what one of its actions does to its target, where no other
tag's spec states it. This is a tag spec ([README](README.md)): each statement has an id from what
it says, `callAction.add-children`, and under it the cases that check it, run on the JavaScript
core and the cells core.

What every action does, and what a `<callAction>` runs, is stated by the principles, and checked
by their cases; a statement here names the principle:

- it acts when clicked or triggered (`triggerWhen`, `triggerWith`, `triggerWhenObjectsClicked`,
  `triggerWhenObjectsFocused`), and not when it is `disabled` or in content that isn't shown; a
  target that isn't shown gives an info, and what is chained to it still runs (ACTIONS-1.1);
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
reload keeps them, with where a reader dragged them. `actionName="deleteChildren"` with
`number="n"` removes the last `n` children that `addChildren` added, the last added first; it
never removes a child written in the target, so with none added it does nothing. A child removed
and added again comes back as the `<callAction>` writes it, not where it was dragged before. The
targets that take them include a `<graph>`, a `<stickyGroup>`, a `<tabular>` and the sectioning
tags. What children added to a `fixed` container get: INTERACTION-1.5.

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
expectedFailures:
    cells:
        ref: "#3013"
        reason: "an extend of the target is refused: the added children, made by outlining, have no DoenetML to be rebuilt from in a copy (cells-uncopyable-type)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "<graph name=\"g2\" extend=\"$g\"/>"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected error cells-uncopyable-type at "<graph name=\"g2\" extend=\"$g\"/>"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): unexpected error cells-uncopyable-type at "<graph name=\"g2\" extend=\"$g\"/>"'
            - "after step 3 (reload): shows"
            - 'after step 3 (reload): unexpected error cells-uncopyable-type at "<graph name=\"g2\" extend=\"$g\"/>"'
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
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, as its iterations would have to start from the source's state, which a linked rebuild links instead of seeding (ADR 0128, Consequences), so the copy isn't shown"
        fails:
            - 'after the load: unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"/>"'
            - 'after step 1 (drag): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"/>"'
            - 'after step 2 (drag): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"/>"'
            - 'after step 3 (click): t1 shows'
            - 'after step 3 (click): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"/>"'
            - 'after step 4 (drag): t1 shows'
            - 'after step 4 (drag): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"/>"'
            - 'after step 5 (drag): t1 shows'
            - 'after step 5 (drag): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"/>"'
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
expectedFailures:
    cells:
        ref: "#4433"
        reason: "in a copyWithState of a group, the repeat starts from its source as written, not from what the reader did"
        fails:
            - 'after step 3 (click): t1 shows'
            - 'after step 4 (drag): t1 shows'
            - 'after step 5 (drag): t1 shows'
```
