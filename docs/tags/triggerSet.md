# `<triggerSet>`

What a `<triggerSet>` does on its own: it is one button that runs the `<updateValue>`s and
`<callAction>`s in it, and which of them run when some are disabled. This is a tag spec
([README](README.md)): each statement has an id from what it says, `triggerSet.runs-its-actions`,
and under it the cases that check it, run on the JavaScript core and the cells core.

What every action does is stated by the principles, and checked by their cases, some of them with
a `<triggerSet>`; a statement here names the principle:

- it acts when clicked or triggered (`triggerWhen`, `triggerWith`, `triggerWhenObjectsClicked`,
  `triggerWhenObjectsFocused`), and not when it is `disabled` or in content that isn't shown, and
  nothing chained to it then acts (ACTIONS-1.1);
- its actions run in the order written, each seeing what the one before changed, and what is
  chained to it runs after all of them (ACTIONS-2.1); `$ts` is the same button, and an extend or
  copy a new one with no triggers (ACTIONS-2.2);
- a `<callAction actionName="triggerActions">` runs it (ACTIONS-1.5);
- its label is its `<label>` child, or its name with `labelIsName` (INHERITANCE-1.9).

A result reads as the principle cases do: `shows` is what the document shows, which ignores spaces;
a button shows its label.

## Its actions

### triggerSet.runs-its-actions: a triggerSet is one button that runs every action in it

**Statement.** A `<triggerSet>` holds `<updateValue>`s and `<callAction>`s. Clicking it, or one of
its triggers firing, runs each of them in the order written, each seeing what the one before it
changed (ACTIONS-2.1); then what is chained to the set (`triggerWith="$ts"`) runs. The actions in
it are not buttons of their own, and their own triggers (`triggerWhen`, `triggerWith`) are
ignored: they run only with the set. A `<triggerSet>` may hold a `<triggerSet>`, whose actions run
in their place among the outer set's, with no diagnostic.

```yaml case
name: a click runs every action in it, in the order written, and its actions are not buttons of their own
doenetML: |
    <p name="v"><boolean name="b"/> <text name="hello"></text> <number name="n">1</number> <number name="m">1</number></p>
    <setup><updateValue name="uvm" target="$m" newValue="$m+$n"/></setup>
    <triggerSet name="ts">
      <label>Go</label>
      <updateValue target="$b" newValue="not $b" type="boolean"><label>Flip</label></updateValue>
      <updateValue target="$hello" newValue="$hello hello" type="text"/>
      <updateValue target="$n" newValue="$n+1"/>
      <callAction target="$uvm" actionName="updateValue"><label>Add</label></callAction>
    </triggerSet>
expect:
    shows: "false 1 1 Go"
steps:
    - do: click
      name: ts
      expect:
          shows: "true hello 2 3 Go"
    - do: click
      name: ts
      expect:
          shows: "false hello hello 3 6 Go"
expectedFailures:
    cells:
        ref: "#3014"
        reason: "the callAction reads n from before the set's earlier action: m is 2, not 3"
        fails:
            - "after step 1 (click): shows"
            - "after step 2 (click): shows"
```

```yaml case
name: the triggers of an action in it are ignored, so it runs only with the set
doenetML: |
    <booleanInput name="b"/>
    <p name="v"><number name="n">0</number> <number name="m">0</number> <number name="k">0</number> <number name="i">0</number> <number name="j">0</number></p>
    <setup><updateValue name="uvi" target="$i" newValue="$i+1"/><updateValue name="uvj" target="$j" newValue="$j+1"/></setup>
    <updateValue name="a" target="$k" newValue="$k+1"/>
    <triggerSet name="ts">
      <updateValue target="$n" newValue="$n+1" triggerWhen="$b"/>
      <updateValue target="$m" newValue="$m+1" triggerWith="$a"/>
      <callAction target="$uvi" actionName="updateValue" triggerWhen="$b"/>
      <callAction target="$uvj" actionName="updateValue" triggerWith="$a"/>
    </triggerSet>
expect:
    showsOf:
        - { name: v, shows: "0 0 0 0 0" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: v, shows: "0 0 0 0 0" }
    - do: click
      name: a
      expect:
          showsOf:
              - { name: v, shows: "0 0 1 0 0" }
    - do: click
      name: ts
      expect:
          showsOf:
              - { name: v, shows: "1 1 1 1 1" }
```

```yaml case
name: a triggerSet in a triggerSet runs its actions with the outer set's, with no diagnostic
doenetML: <p name="v"><number name="n">0</number> <number name="m">0</number></p><triggerSet name="ts"><updateValue target="$n" newValue="$n+1"/><triggerSet><updateValue target="$m" newValue="$m+10"/></triggerSet></triggerSet>
expect: { shows: "0 0" }
steps:
    - { do: click, name: ts, expect: { shows: "1 10" } }
    - { do: click, name: ts, expect: { shows: "2 20" } }
expectedFailures:
    js:
        ref: "#4121"
        reason: "a warning (w0107) at the outer set, and the inner set's action doesn't run"
        fails:
            - 'after the load: unexpected warning doenet-w0107 at "<triggerSet name=\"ts\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected warning doenet-w0107 at "<triggerSet name=\"ts\"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): unexpected warning doenet-w0107 at "<triggerSet name=\"ts\"'
```

```yaml case
principle: [callAction.add-children, sampleRandomNumbers.resample]
name: a callAction in it runs its action with each click, a resample drawing again and an addChildren adding, and isn't a button of its own (seven draws of a die compared together, so a repeat by chance is negligible)
doenetML: |
    <graph name="g"><point>(1,2)</point></graph>
    <p name="nums"><sampleRandomNumbers name="s" numSamples="7" type="discreteUniform" from="1" to="6"/></p>
    <p name="ps"><collect componentType="point" from="$g"/></p>
    <triggerSet name="ts">
      <label>Go</label>
      <callAction target="$s" actionName="resample"><label>Roll</label></callAction>
      <callAction target="$g" actionName="addChildren"><label>Add</label><point>(3,4)</point></callAction>
    </triggerSet>
expect:
    shows: "[graph: point] «a» (1, 2) Go"
steps:
    - do: click
      name: ts
      expect:
          shows: "[graph: point, point] «≠a» (1, 2), (3, 4) Go"
          showsOf:
              - { name: nums, shows: "«b»" }
    - do: click
      name: ts
      expect:
          shows: "[graph: point, point, point] «≠b» (1, 2), (3, 4), (3, 4) Go"
          showsOf:
              - { name: nums, shows: "«c»" }
    - do: click
      name: ts
      expect:
          shows: "[graph: point, point, point, point] «≠c» (1, 2), (3, 4), (3, 4), (3, 4) Go"
expectedFailures:
    cells:
        ref: "#3011, #3013"
        reason: "resample and addChildren are refused, with a warning at each callAction (cells-action-unsupported): a click draws nothing new and adds nothing"
        fails:
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction target=\"$s\"'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$s\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$s\"'
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
            - "after step 3 (click): shows"
            - 'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$s\"'
            - 'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
```

```yaml case
principle: [ACTIONS-2.1, callAction.add-children]
name: an addChildren chained to it, and a triggerSet holding one chained to it and to another action, add their children after its actions run, and only the set triggered runs
doenetML: |
    <p name="v"><number name="n">1</number> <number name="k">1</number></p>
    <graph name="g"><point>(1,2)</point></graph>
    <graph name="g2"><point>(1,2)</point></graph>
    <p name="ps"><collect componentType="point" from="$g"/></p>
    <p name="ps2"><collect componentType="point" from="$g2"/></p>
    <triggerSet name="ts"><label>Go</label><updateValue target="$n" newValue="$n+1"/></triggerSet>
    <callAction target="$g" actionName="addChildren" triggerWith="$ts"><label>Add</label><point>(3,4)</point></callAction>
    <triggerSet triggerWith="$ts $in"><label>Then</label><updateValue target="$k" newValue="$k+10"/><callAction target="$g2" actionName="addChildren"><label>Add2</label><point>(5,6)</point></callAction></triggerSet>
    <updateValue name="in" target="$k" newValue="$k+1"><label>In</label></updateValue>
expect:
    shows: "1 1 [graph: point] [graph: point] (1, 2) (1, 2) Go In"
steps:
    - do: click
      name: ts
      expect:
          shows: "2 11 [graph: point, point] [graph: point, point] (1, 2), (3, 4) (1, 2), (5, 6) Go In"
    - do: click
      name: in
      expect:
          shows: "2 22 [graph: point, point] [graph: point, point, point] (1, 2), (3, 4) (1, 2), (5, 6), (5, 6) Go In"
expectedFailures:
    cells:
        ref: "#3013"
        reason: "addChildren is refused, with a warning at each callAction (cells-action-unsupported): a click adds nothing"
        fails:
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction target=\"$g2\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$g2\"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$g2\"'
```

```yaml case
principle: [ACTIONS-1.5, ACTIONS-2.1]
name: a submitAnswer chained to it submits the answer after its actions run
doenetML: |
    <graph name="g"><point>(1,2)</point></graph>
    <p>Enter x: <answer name="ans">x</answer></p>
    <p name="c">$ans.creditAchieved $ans.justSubmitted</p>
    <triggerSet name="ts">
      <label>Go</label>
      <callAction target="$g" actionName="addChildren"><label>Add</label><point>(3,4)</point></callAction>
    </triggerSet>
    <callAction target="$ans" actionName="submitAnswer" triggerWith="$ts"><label>Sub</label></callAction>
expect:
    shows: "[graph: point] Enter x: [answer] 0 false Go"
steps:
    - do: typeMath
      name: ans
      value: x
      expect:
          shows: "[graph: point] Enter x: [answer] 0 false Go"
    - do: click
      name: ts
      expect:
          shows: "[graph: point, point] Enter x: [answer] 1 true Go"
expectedFailures:
    cells:
        ref: "#3013"
        reason: "addChildren is refused, with a warning at the callAction (cells-action-unsupported): the click adds nothing, though the answer is submitted"
        fails:
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
            - 'after step 1 (typeMath): unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction target=\"$g\"'
```

### triggerSet.disabled: a disabled set runs nothing; a disabled action in it is skipped

**Statement.** A disabled `<triggerSet>` runs none of its actions, whether clicked, triggered by
any of its triggers or run by a `<callAction actionName="triggerActions">`, and nothing chained to
it runs (ACTIONS-1.1). A disabled action inside an enabled set is skipped and the others run.
Which actions are disabled, the set included, is decided when the set is clicked or triggered,
before any of them runs: an action that disables the set or another action of it does not stop
them this time.

```yaml case
name: a disabled set runs none of its actions by a click, any trigger or a callAction, and a disabled action in it is skipped
doenetML: |
    <graph><point name="P">(1,2)</point></graph>
    <booleanInput name="dis" prefill="true"/>
    <booleanInput name="childDis"/>
    <booleanInput name="b"/>
    <p name="ns"><number name="n1">0</number> <number name="n2">0</number> <number name="n3">0</number> <number name="n4">0</number> <number name="n5">0</number> <number name="n6">0</number> <number name="n7">0</number> <number name="n8">0</number> <number name="n9">0</number></p>
    <setup><updateValue name="uv3" target="$n3" newValue="$n3+1"/><updateValue name="uv4" target="$n4" newValue="$n4+1"/></setup>
    <triggerSet name="ts" disabled="$dis">
      <updateValue target="$n1" newValue="$n1+1"/>
      <updateValue target="$n2" newValue="$n2+1" disabled="$childDis"/>
      <callAction target="$uv3" actionName="updateValue"/>
      <callAction target="$uv4" actionName="updateValue" disabled="$childDis"/>
    </triggerSet>
    <updateValue target="$n5" newValue="$n5+1" triggerWith="$ts"/>
    <triggerSet triggerWhen="$b" disabled="$dis"><updateValue target="$n6" newValue="$n6+1"/></triggerSet>
    <triggerSet triggerWhenObjectsClicked="$P" disabled="$dis"><updateValue target="$n7" newValue="$n7+1"/></triggerSet>
    <triggerSet name="ts4" disabled="$dis"><updateValue target="$n8" newValue="$n8+1"/></triggerSet>
    <callAction name="ca" target="$ts4" actionName="triggerActions"/>
    <triggerSet triggerWith="$b" disabled="$dis"><updateValue target="$n9" newValue="$n9+1"/></triggerSet>
expect:
    showsOf:
        - { name: ns, shows: "0 0 0 0 0 0 0 0 0" }
steps:
    - { do: click, name: ts, expect: { showsOf: [{ name: ns, shows: "0 0 0 0 0 0 0 0 0" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: ns, shows: "0 0 0 0 0 0 0 0 0" }] } }
    - { do: click, name: P, expect: { showsOf: [{ name: ns, shows: "0 0 0 0 0 0 0 0 0" }] } }
    - { do: click, name: ca, expect: { showsOf: [{ name: ns, shows: "0 0 0 0 0 0 0 0 0" }] } }
    - { do: setBoolean, name: dis, value: false, expect: { showsOf: [{ name: ns, shows: "0 0 0 0 0 0 0 0 0" }] } }
    - { do: setBoolean, name: childDis, value: true, expect: { showsOf: [{ name: ns, shows: "0 0 0 0 0 0 0 0 0" }] } }
    - { do: click, name: ts, expect: { showsOf: [{ name: ns, shows: "1 0 1 0 1 0 0 0 0" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: ns, shows: "1 0 1 0 1 0 0 0 1" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: ns, shows: "1 0 1 0 1 1 0 0 2" }] } }
    - { do: click, name: P, expect: { showsOf: [{ name: ns, shows: "1 0 1 0 1 1 1 0 2" }] } }
    - { do: click, name: ca, expect: { showsOf: [{ name: ns, shows: "1 0 1 0 1 1 1 1 2" }] } }
    - { do: setBoolean, name: childDis, value: false, expect: { showsOf: [{ name: ns, shows: "1 0 1 0 1 1 1 1 2" }] } }
    - { do: click, name: ts, expect: { showsOf: [{ name: ns, shows: "2 1 2 1 2 1 1 1 2" }] } }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "disabled is an unsupported attribute on a triggerSet, an updateValue and a callAction: an error box at each, and everything runs"
        fails:
            - 'after the load: unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 1 (click): ns shows"
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 2 (setBoolean): ns shows"
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 3 (click): ns shows"
            - 'after step 3 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 3 (click): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 3 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 3 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 3 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 3 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 3 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 4 (click): ns shows"
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 5 (setBoolean): ns shows"
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 6 (setBoolean): ns shows"
            - 'after step 6 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 6 (setBoolean): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 6 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 6 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 6 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 6 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 6 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 7 (click): ns shows"
            - 'after step 7 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 7 (click): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 7 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 7 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 7 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 7 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 7 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 8 (setBoolean): ns shows"
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 9 (setBoolean): ns shows"
            - 'after step 9 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 9 (setBoolean): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 9 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 9 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 9 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 9 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 9 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 10 (click): ns shows"
            - 'after step 10 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 10 (click): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 10 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 10 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 10 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 10 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 10 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 11 (click): ns shows"
            - 'after step 11 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 11 (click): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 11 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 11 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 11 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 11 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 11 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 12 (setBoolean): ns shows"
            - 'after step 12 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 12 (setBoolean): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 12 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 12 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 12 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 12 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 12 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
            - "after step 13 (click): ns shows"
            - 'after step 13 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 13 (click): unexpected error cells-unsupported-attribute at "<updateValue target=\"$n2\"'
            - 'after step 13 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - 'after step 13 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhen=\"$b\"'
            - 'after step 13 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWhenObjectsClicked=\"$P\"'
            - 'after step 13 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts4\"'
            - 'after step 13 (click): unexpected error cells-unsupported-attribute at "<triggerSet triggerWith=\"$b\"'
```

```yaml case
name: which actions are disabled is decided before any runs, so a click that disables the set or one of them still runs them all
doenetML: |
    <p name="v"><number name="n">0</number> <text name="animal">monkey</text> <number name="m">0</number> <number name="k">0</number></p>
    <triggerSet name="ts" disabled="$n = 1">
      <updateValue target="$n" newValue="1"/>
      <updateValue target="$animal" newValue="kangaroo" type="text"/>
      <updateValue target="$m" newValue="$m+1"/>
      <updateValue target="$k" newValue="$k+1" disabled="$m > 0"/>
    </triggerSet>
expect:
    showsOf:
        - { name: v, shows: "0 monkey 0 0" }
steps:
    - do: click
      name: ts
      expect:
          showsOf:
              - { name: v, shows: "1 kangaroo 1 1" }
    - do: click
      name: ts
      expect:
          showsOf:
              - { name: v, shows: "1 kangaroo 1 1" }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "disabled is an unsupported attribute on a triggerSet and an updateValue: an error box at each, and the second click runs them again"
        fails:
            - 'after the load: unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<updateValue target=\"$k\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<updateValue target=\"$k\"'
            - "after step 2 (click): v shows"
            - 'after step 2 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\"ts\"'
            - 'after step 2 (click): unexpected error cells-unsupported-attribute at "<updateValue target=\"$k\"'
```
