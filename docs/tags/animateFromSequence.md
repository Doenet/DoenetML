# `<animateFromSequence>`

What an `<animateFromSequence>` does on its own: it steps its `target` through the values of a
sequence, written as a `<sequence>` is (`from`, `to`, `step`, `length`, `exclude`, `type`
`number` or `letters`), one value each `animationInterval` milliseconds while it runs; what starts
and stops it; and the properties that report its settings. This is a tag spec
([README](README.md)): each statement has an id from what it says, `animateFromSequence.start`,
and under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with other tags is stated by the principles, and checked there; a statement here
names the principle:

- it is started, stopped and toggled by a `<callAction>` naming `startAnimation`, `stopAnimation`
  or `toggleAnimation`, which runs as any action does (ACTIONS-1.1, ACTIONS-1.5);
- its target names one component (ACTIONS-1.6), and is set as an input would set it
  (ACTIONS-1.2);
- a reload restores what was seen: whether it runs, where it is and its target's value
  (SAVING-2.1).

A sequence's own values are `<sequence>`'s spec. A case takes a running animation's steps with a
`wait` step, which moves the core's own clock.

## Its values

### animateFromSequence.sequence: its values are a sequence's, and `value` is the one at `selectedIndex`

**Statement.** Its values are those a `<sequence>` with the same `from`, `to`, `step`, `length`,
`exclude` and `type` has. `selectedIndex` is the place of the value it is at, from 1, and
`value` that value: a number, or for `type="letters"` a text. Before it first runs it is at its
first value, whatever its target holds.

```yaml case
name: its values are the sequence's with the same step, exclude and length, and value is the one at selectedIndex
doenetML: |
    <p name="o"><number name="n">7.9</number></p>
    <animateFromSequence name="a" target="$n" from="2" to="10" step="2" exclude="4" animationInterval="1000000"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
    <p name="st">$a.value $a.selectedIndex</p>
    <p name="o2"><number name="m">2.4</number></p>
    <animateFromSequence name="b" target="$m" from="1" to="3" length="5" animationInterval="1000000"/>
    <callAction name="start2" target="$b" actionName="startAnimation"/>
    <p name="st2">$b.value $b.selectedIndex</p>
expect:
    showsOf:
        - { name: o, shows: "7.9" }
        - { name: st, shows: "2 1" }
        - { name: o2, shows: "2.4" }
        - { name: st2, shows: "1 1" }
steps:
    - do: click
      name: start
      expect:
          showsOf:
              - { name: o, shows: "8" }
              - { name: st, shows: "8 3" }
    - do: click
      name: start2
      expect:
          showsOf:
              - { name: o2, shows: "2.5" }
              - { name: st2, shows: "2.5 4" }
```

## Running

### animateFromSequence.start: starting it moves the target to the nearest value of its sequence; stopping leaves it there

**Statement.** `startAnimation`, `toggleAnimation` when it is off, or `animationOn` becoming true
starts it: it moves to the value of its sequence its target holds, or, for numbers, the nearest
one, and sets the target to it; a target holding a letter its sequence has starts there. Started
at its last value, `increase once` starts again at the first, and `oscillate` turns to decrease;
started at its first value, `decrease once` starts again at the last, and `oscillate` turns to
increase. `stopAnimation`, or `toggleAnimation` when it runs, stops it where it is.
`animationOn` says whether it runs; written true (`animationOn`), it starts it at load, as
`startAnimation` would, so the target moves to the value nearest it. A reload keeps whether it
runs, where it is and its target's value.

```yaml case
name: starting sets the target to the value of the sequence nearest it, stopping leaves it there, and a reload keeps both
doenetML: |
    <p name="o"><number name="n">2.6</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="5"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
    <callAction name="stop" target="$a" actionName="stopAnimation"/>
    <p name="st">$a.animationOn $a.value $a.selectedIndex</p>
expect:
    showsOf:
        - { name: o, shows: "2.6" }
        - { name: st, shows: "false 1 1" }
steps:
    - do: click
      name: start
      expect:
          showsOf:
              - { name: o, shows: "3" }
              - { name: st, shows: "true 3 3" }
    - do: reload
      expect:
          showsOf:
              - { name: o, shows: "3" }
              - { name: st, shows: "true 3 3" }
    - do: click
      name: stop
      expect:
          showsOf:
              - { name: o, shows: "3" }
              - { name: st, shows: "false 3 3" }
    - do: reload
      expect:
          showsOf:
              - { name: o, shows: "3" }
              - { name: st, shows: "false 3 3" }
```

```yaml case
name: toggleAnimation starts it when off and stops it when on; started at its last value, increase once starts again at the first
doenetML: |
    <p name="o"><number name="m">5</number></p>
    <animateFromSequence name="b" target="$m" from="1" to="5" animationMode="increase once"/>
    <callAction name="tog" target="$b" actionName="toggleAnimation"/>
    <p name="st">$b.animationOn $b.value</p>
expect:
    showsOf:
        - { name: o, shows: "5" }
        - { name: st, shows: "false 1" }
steps:
    - do: click
      name: tog
      expect:
          showsOf:
              - { name: o, shows: "1" }
              - { name: st, shows: "true 1" }
    - do: click
      name: tog
      expect:
          showsOf:
              - { name: o, shows: "1" }
              - { name: st, shows: "false 1" }
```

```yaml case
name: started at its last value, oscillate turns to decrease, and started at its first, to increase; decrease once started at its first starts again at the last
doenetML: |
    <p name="o"><number name="m">5</number></p>
    <animateFromSequence name="b" target="$m" from="1" to="5" animationMode="oscillate" animationInterval="1000000"/>
    <callAction name="start" target="$b" actionName="startAnimation"/>
    <callAction name="stop" target="$b" actionName="stopAnimation"/>
    <updateValue name="one" target="$m" newValue="1"/>
    <p name="st">$b.value $b.currentAnimationDirection</p>
    <p name="o2"><number name="k">1</number></p>
    <animateFromSequence name="c" target="$k" from="1" to="5" animationMode="decrease once" animationInterval="1000000"/>
    <callAction name="start2" target="$c" actionName="startAnimation"/>
    <p name="st2">$c.value</p>
expect:
    showsOf:
        - { name: st, shows: "1 increase" }
        - { name: st2, shows: "1" }
steps:
    - { do: click, name: start, expect: { showsOf: [{ name: o, shows: "5" }, { name: st, shows: "5 decrease" }] } }
    - { do: click, name: stop, expect: { showsOf: [{ name: st, shows: "5 decrease" }] } }
    - { do: click, name: one, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: click, name: start, expect: { showsOf: [{ name: o, shows: "1" }, { name: st, shows: "1 increase" }] } }
    - { do: click, name: start2, expect: { showsOf: [{ name: o2, shows: "5" }, { name: st2, shows: "5" }] } }
expectedFailures:
    cells:
        ref: "#4103"
        reason: "currentAnimationDirection is no property: an error box"
        fails:
            - "after the load: st shows"
            - 'after the load: unexpected error cells-unknown-prop at "$b.currentAnimationDirection'
            - "after step 1 (click): st shows"
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$b.currentAnimationDirection'
            - "after step 2 (click): st shows"
            - 'after step 2 (click): unexpected error cells-unknown-prop at "$b.currentAnimationDirection'
            - 'after step 3 (click): unexpected error cells-unknown-prop at "$b.currentAnimationDirection'
            - "after step 4 (click): st shows"
            - 'after step 4 (click): unexpected error cells-unknown-prop at "$b.currentAnimationDirection'
            - 'after step 5 (click): unexpected error cells-unknown-prop at "$b.currentAnimationDirection'
```

```yaml case
name: animationOn becoming true starts it, moving the target to the value nearest it
doenetML: |
    <booleanInput name="on"/>
    <p name="o"><number name="n">2.6</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="5" animationOn="$on" animationInterval="1000000"/>
    <p name="st">$a.animationOn $a.value</p>
expect:
    showsOf:
        - { name: o, shows: "2.6" }
        - { name: st, shows: "false 1" }
steps:
    - do: setBoolean
      name: on
      value: true
      expect:
          showsOf:
              - { name: o, shows: "3" }
              - { name: st, shows: "true 3" }
expectedFailures:
    cells:
        ref: "#4122"
        reason: "animationOn becomes true, but the animation doesn't start: the target keeps 2.6, and value stays 1"
        fails:
            - "after step 1 (setBoolean): o shows"
            - "after step 1 (setBoolean): st shows"
```

```yaml case
name: a sequence of letters starts from the letter its target holds
doenetML: |
    <p name="o"><text name="t">c</text></p>
    <animateFromSequence name="a" target="$t" from="a" to="e" type="letters"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
    <p name="st">$a.value $a.selectedIndex</p>
expect:
    showsOf:
        - { name: st, shows: "a 1" }
steps:
    - do: click
      name: start
      expect:
          showsOf:
              - { name: o, shows: "c" }
              - { name: st, shows: "c 3" }
```

```yaml case
name: a written animationOn starts it at load, moving the target to the value nearest it
doenetML: |
    <p name="o"><number name="n">2.6</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="5" animationOn animationInterval="1000000"/>
    <callAction name="stop" target="$a" actionName="stopAnimation"/>
    <p name="st">$a.animationOn $a.value $a.selectedIndex</p>
expect:
    showsOf:
        - { name: o, shows: "3" }
        - { name: st, shows: "true 3 3" }
steps:
    - do: click
      name: stop
      expect:
          showsOf:
              - { name: o, shows: "3" }
              - { name: st, shows: "false 3 3" }
expectedFailures:
    cells:
        ref: "#4122"
        reason: "animationOn is true, but the animation hasn't started: the target keeps 2.6, and value and selectedIndex stay 1"
        fails:
            - "after the load: o shows"
            - "after the load: st shows"
            - "after step 1 (click): o shows"
            - "after step 1 (click): st shows"
```

### animateFromSequence.steps: while it runs, it takes one step each `animationInterval`

**Statement.** While it runs, every `animationInterval` milliseconds (1000 unless written) it moves
to the next value in its direction and sets its target to it. `increase` goes from the last value
back to the first, and `decrease` from the first to the last; `increase once` and `decrease once`
stop at the end; `oscillate` turns at each end. `currentAnimationDirection` is `increase` or
`decrease`. With `allowAdjustmentsWhileRunning`, each step starts from the value its target holds
then, so a reader's change to the target while it runs is kept.

```yaml case
name: while it runs it moves to the next value each interval, increase going from the last back to the first, and stopped it stays where it is
doenetML: |
    <p name="o"><number name="n">1</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="3" animationInterval="100"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
    <callAction name="stop" target="$a" actionName="stopAnimation"/>
    <p name="st">$a.value $a.selectedIndex</p>
expect:
    showsOf:
        - { name: o, shows: "1" }
steps:
    - { do: wait, ms: 500, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: click, name: start, expect: { showsOf: [{ name: o, shows: "1" }, { name: st, shows: "1 1" }] } }
    - { do: wait, ms: 99, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: wait, ms: 1, expect: { showsOf: [{ name: o, shows: "2" }, { name: st, shows: "2 2" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "3" }, { name: st, shows: "3 3" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "1" }, { name: st, shows: "1 1" }] } }
    - { do: wait, ms: 400, expect: { showsOf: [{ name: o, shows: "2" }, { name: st, shows: "2 2" }] } }
    - { do: click, name: stop, expect: { showsOf: [{ name: o, shows: "2" }] } }
    - { do: wait, ms: 1000, expect: { showsOf: [{ name: o, shows: "2" }, { name: st, shows: "2 2" }] } }
```

```yaml case
name: the interval is 1000 milliseconds unless written
doenetML: |
    <p name="o"><number name="n">1</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="3"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
expect:
    showsOf:
        - { name: o, shows: "1" }
steps:
    - { do: click, name: start, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: wait, ms: 999, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: wait, ms: 1, expect: { showsOf: [{ name: o, shows: "2" }] } }
```

```yaml case
name: decrease goes from the first value to the last, and decrease once and increase once stop at the end
doenetML: |
    <p name="o"><number name="n">2</number> <number name="m">2</number> <number name="k">2</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="3" animationMode="decrease" animationInterval="100"/>
    <animateFromSequence name="b" target="$m" from="1" to="3" animationMode="decrease once" animationInterval="100"/>
    <animateFromSequence name="c" target="$k" from="1" to="3" animationMode="increase once" animationInterval="100"/>
    <callAction name="s1" target="$a" actionName="startAnimation"/>
    <callAction name="s2" target="$b" actionName="startAnimation"/>
    <callAction name="s3" target="$c" actionName="startAnimation"/>
    <p name="on">$a.animationOn $b.animationOn $c.animationOn</p>
expect:
    showsOf:
        - { name: o, shows: "2 2 2" }
steps:
    - { do: click, name: s1, expect: { showsOf: [{ name: o, shows: "2 2 2" }] } }
    - { do: click, name: s2, expect: { showsOf: [{ name: o, shows: "2 2 2" }] } }
    - { do: click, name: s3, expect: { showsOf: [{ name: o, shows: "2 2 2" }, { name: on, shows: "true true true" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "1 1 3" }, { name: on, shows: "true false false" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "3 1 3" }] } }
    - { do: wait, ms: 300, expect: { showsOf: [{ name: o, shows: "3 1 3" }, { name: on, shows: "true false false" }] } }
```

```yaml case
name: oscillate turns at each end
doenetML: |
    <p name="o"><number name="n">1</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="3" animationMode="oscillate" animationInterval="100"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
expect:
    showsOf:
        - { name: o, shows: "1" }
steps:
    - { do: click, name: start, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: wait, ms: 200, expect: { showsOf: [{ name: o, shows: "3" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "2" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "2" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "3" }] } }
```

```yaml case
name: animations with different intervals each step at their own
doenetML: |
    <p name="o"><number name="n">1</number> <number name="m">1</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="100"/>
    <animateFromSequence name="b" target="$m" from="1" to="9" animationInterval="300"/>
    <callAction name="s1" target="$a" actionName="startAnimation"/>
    <callAction name="s2" target="$b" actionName="startAnimation"/>
expect:
    showsOf:
        - { name: o, shows: "1 1" }
steps:
    - { do: click, name: s1, expect: { showsOf: [{ name: o, shows: "1 1" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "2 1" }] } }
    - { do: click, name: s2, expect: { showsOf: [{ name: o, shows: "2 1" }] } }
    - { do: wait, ms: 300, expect: { showsOf: [{ name: o, shows: "5 2" }] } }
    - { do: wait, ms: 300, expect: { showsOf: [{ name: o, shows: "8 3" }] } }
```

```yaml case
name: with allowAdjustmentsWhileRunning a step starts from the value its target holds, and without it from its own
doenetML: |
    <p name="o"><number name="n">1</number> <number name="m">1</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="9" allowAdjustmentsWhileRunning animationInterval="100"/>
    <animateFromSequence name="b" target="$m" from="1" to="9" animationInterval="100"/>
    <callAction name="s1" target="$a" actionName="startAnimation"/>
    <callAction name="s2" target="$b" actionName="startAnimation"/>
    <updateValue name="u1" target="$n" newValue="6"/>
    <updateValue name="u2" target="$m" newValue="6"/>
expect:
    showsOf:
        - { name: o, shows: "1 1" }
steps:
    - { do: click, name: s1, expect: { showsOf: [{ name: o, shows: "1 1" }] } }
    - { do: click, name: s2, expect: { showsOf: [{ name: o, shows: "1 1" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "2 2" }] } }
    - { do: click, name: u1, expect: { showsOf: [{ name: o, shows: "6 2" }] } }
    - { do: click, name: u2, expect: { showsOf: [{ name: o, shows: "6 6" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "7 3" }] } }
```

```yaml case
name: a reload while it runs leaves it running from where it was
doenetML: |
    <p name="o"><number name="n">1</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="100"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
expect:
    showsOf:
        - { name: o, shows: "1" }
steps:
    - { do: click, name: start, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: wait, ms: 200, expect: { showsOf: [{ name: o, shows: "3" }] } }
    - { do: reload, expect: { showsOf: [{ name: o, shows: "3" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "4" }] } }
    - { do: wait, ms: 200, expect: { showsOf: [{ name: o, shows: "6" }] } }
```

```yaml case
name: turned off and on again by what animationOn is bound to, it takes no step for the time it was off
doenetML: |
    <booleanInput name="on"/>
    <p name="o"><number name="n">1</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="100" animationInterval="100" animationOn="$on"/>
expect: { showsOf: [{ name: o, shows: "1" }] }
steps:
    - { do: setBoolean, name: on, value: true, expect: {} }
    - { do: wait, ms: 200, expect: { showsOf: [{ name: o, shows: "3" }] } }
    - { do: setBoolean, name: on, value: false, expect: {} }
    - { do: wait, ms: 2000, expect: { showsOf: [{ name: o, shows: "3" }] } }
    - { do: setBoolean, name: on, value: true, expect: {} }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "4" }] } }
expectedFailures:
    cells:
        ref: "#4161"
        reason: "it takes a step for each interval it was off, all at once"
        fails:
            - "after step 6 (wait): o shows"
```

```yaml case
name: a sequence of letters steps through its letters, and oscillate's currentAnimationDirection turns at each end
doenetML: |
    <p name="o"><text name="t">a</text></p>
    <animateFromSequence name="a" target="$t" from="a" to="c" type="letters" animationMode="oscillate" animationInterval="100"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
    <p name="d">$a.currentAnimationDirection</p>
expect: { showsOf: [{ name: o, shows: "a" }] }
steps:
    - { do: click, name: start, expect: { showsOf: [{ name: o, shows: "a" }, { name: d, shows: "increase" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "b" }, { name: d, shows: "increase" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "c" }, { name: d, shows: "decrease" }] } }
    - { do: wait, ms: 200, expect: { showsOf: [{ name: o, shows: "a" }, { name: d, shows: "increase" }] } }
expectedFailures:
    cells:
        ref: "#4103"
        reason: "currentAnimationDirection is no property: an error box"
        fails:
            - 'after the load: unexpected error cells-unknown-prop at "$a.currentAnimationDirection"'
            - 'after step 1 (click): d shows'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$a.currentAnimationDirection"'
            - 'after step 2 (wait): d shows'
            - 'after step 2 (wait): unexpected error cells-unknown-prop at "$a.currentAnimationDirection"'
            - 'after step 3 (wait): d shows'
            - 'after step 3 (wait): unexpected error cells-unknown-prop at "$a.currentAnimationDirection"'
            - 'after step 4 (wait): d shows'
            - 'after step 4 (wait): unexpected error cells-unknown-prop at "$a.currentAnimationDirection"'
```

### animateFromSequence.interval: an `animationInterval` of 0 or less is read as not written, and a change of it applies from the next step

**Statement.** `animationInterval` is a number of milliseconds above 0. One of 0 or less is read as
not written, 1000: written in the DoenetML, it is an error at the attribute, and one that a value
that can change gives is an info while it does (DIAGNOSTICS-2.8). `$a.animationInterval` is then
1000 too. A change of `animationInterval` while it runs applies from the next step: the step under
way is still taken when the interval it began with has passed.

```yaml case
name: an animationInterval of 0 or less written in the DoenetML is an error at it, and is read as not written
doenetML: |
    <p name="o"><number name="n">1</number> <number name="m">1</number></p>
    <div name="dpa"><animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="0"/></div>
    <div name="dpb"><animateFromSequence name="b" target="$m" from="1" to="9" animationInterval="-100"/></div>
    <callAction name="s1" target="$a" actionName="startAnimation"/>
    <callAction name="s2" target="$b" actionName="startAnimation"/>
    <p name="i">$a.animationInterval $b.animationInterval</p>
expect:
    showsOf:
        - { name: o, shows: "1 1" }
        - { name: dpa, shows: "⟦⟧" }
        - { name: dpb, shows: "⟦⟧" }
        - { name: i, shows: "1000 1000" }
    diagnostics:
        - { level: error, marks: animationInterval="0" }
        - { level: error, marks: animationInterval="-100" }
steps:
    - { do: click, name: s1, expect: {} }
    - { do: click, name: s2, expect: {} }
    - { do: wait, ms: 999, expect: { showsOf: [{ name: o, shows: "1 1" }] } }
    - { do: wait, ms: 1, expect: { showsOf: [{ name: o, shows: "2 2" }] } }
expectedFailures:
    js:
        ref: "#4173"
        reason: "no error; the interval stays as written, and it steps every screen frame"
        fails:
            - 'after the load: dpa shows'
            - 'after the load: dpb shows'
            - 'after the load: i shows'
            - 'after the load: no error at "animationInterval=\"0\""'
            - 'after the load: no error at "animationInterval=\"-100\""'
            - 'after step 3 (wait): o shows'
            - 'after step 4 (wait): o shows'
    cells:
        ref: "#4173"
        reason: "no error; the interval stays as written, and it never steps"
        fails:
            - 'after the load: dpa shows'
            - 'after the load: dpb shows'
            - 'after the load: i shows'
            - 'after the load: no error at "animationInterval=\"0\""'
            - 'after the load: no error at "animationInterval=\"-100\""'
            - 'after step 4 (wait): o shows'
```

```yaml case
name: an animationInterval that a value gives as 0 or less is read as not written, with an info while it is
doenetML: |
    <mathInput name="mi" prefill="0"/>
    <p name="o"><number name="n">1</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="$mi"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
    <p name="i">$a.animationInterval</p>
expect:
    showsOf:
        - { name: o, shows: "1" }
        - { name: i, shows: "1000" }
    diagnostics:
        - { level: info, marks: animationInterval="$mi" }
steps:
    - { do: click, name: start, expect: {} }
    - { do: wait, ms: 999, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: wait, ms: 1, expect: { showsOf: [{ name: o, shows: "2" }] } }
    - do: typeMath
      name: mi
      value: "100"
      expect:
          showsOf:
              - { name: i, shows: "100" }
          diagnostics: []
expectedFailures:
    js:
        ref: "#4173"
        reason: "no info; the interval is 0, and it steps every screen frame"
        fails:
            - 'after the load: i shows'
            - 'after the load: no info at "animationInterval=\"$mi\""'
            - 'after step 2 (wait): o shows'
            - 'after step 3 (wait): o shows'
    cells:
        ref: "#4173"
        reason: "no info; the interval is 0, and it never steps"
        fails:
            - 'after the load: i shows'
            - 'after the load: no info at "animationInterval=\"$mi\""'
            - 'after step 3 (wait): o shows'
```

```yaml case
name: a change of animationInterval while it runs applies from the next step, not the one under way
doenetML: |
    <mathInput name="mi" prefill="1000"/>
    <p name="o"><number name="n">1</number></p>
    <animateFromSequence name="a" target="$n" from="1" to="99" animationInterval="$mi"/>
    <callAction name="start" target="$a" actionName="startAnimation"/>
expect: { showsOf: [{ name: o, shows: "1" }] }
steps:
    - { do: click, name: start, expect: {} }
    - { do: wait, ms: 500, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: typeMath, name: mi, value: "100", expect: {} }
    - { do: wait, ms: 499, expect: { showsOf: [{ name: o, shows: "1" }] } }
    - { do: wait, ms: 1, expect: { showsOf: [{ name: o, shows: "2" }] } }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "3" }] } }
    - { do: typeMath, name: mi, value: "1000", expect: {} }
    - { do: wait, ms: 100, expect: { showsOf: [{ name: o, shows: "4" }] } }
    - { do: wait, ms: 999, expect: { showsOf: [{ name: o, shows: "4" }] } }
    - { do: wait, ms: 1, expect: { showsOf: [{ name: o, shows: "5" }] } }
expectedFailures:
    cells:
        ref: "#4174"
        reason: "the change applies to the step under way: shortened, it takes several steps at once; lengthened, the step is late"
        fails:
            - 'after step 4 (wait): o shows'
            - 'after step 5 (wait): o shows'
            - 'after step 6 (wait): o shows'
            - 'after step 8 (wait): o shows'
            - 'after step 9 (wait): o shows'
            - 'after step 10 (wait): o shows'
```

## Its settings

### animateFromSequence.properties: `animationOn`, `animationMode` and `animationInterval` are reported as written, with their defaults

**Statement.** `$a.animationOn`, `$a.animationMode` and `$a.animationInterval` report what is
written, or the defaults: off, `increase` and 1000 (an interval of 0 or less:
`animateFromSequence.interval`). `$a.currentAnimationDirection` is the
direction it runs in: `increase` for the default mode until it runs in a decreasing direction.

```yaml case
name: animationOn, animationMode and animationInterval report what is written, and their defaults
doenetML: |
    <number name="n">1</number>
    <animateFromSequence name="a" target="$n" from="1" to="5"/>
    <animateFromSequence name="b" target="$n" from="1" to="5" animationOn="false" animationMode="oscillate" animationInterval="600"/>
    <p name="pa">$a.animationOn $a.animationMode $a.animationInterval $a.currentAnimationDirection</p>
    <p name="pb">$b.animationOn $b.animationMode $b.animationInterval</p>
expect:
    showsOf:
        - { name: pa, shows: "false increase 1000 increase" }
        - { name: pb, shows: "false oscillate 600" }
expectedFailures:
    cells:
        ref: "#4103"
        reason: "animationMode and currentAnimationDirection are no properties: error boxes"
        fails:
            - "after the load: pa shows"
            - "after the load: pb shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a.animationMode"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.currentAnimationDirection"'
            - 'after the load: unexpected error cells-unknown-prop at "$b.animationMode"'
```
