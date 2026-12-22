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

A sequence's own values are `<sequence>`'s spec. A step taken while it runs can't be checked by a
case yet: it needs the `animation` format feature (#3291).

## Its values

### animateFromSequence.sequence: its values are a sequence's, and `value` is the one at `selectedIndex`

**Statement.** Its values are those a `<sequence>` with the same `from`, `to`, `step`, `length`,
`exclude` and `type` has. `selectedIndex` is the place of the value it is at, from 1, and
`value` that value: a number, or for `type="letters"` a text. Before it first runs it is at its
first value, whatever its target holds.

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
then, so a reader's change to the target while it runs is kept. No case checks a step yet: it
needs the `animation` format feature (#3291).

## Its settings

### animateFromSequence.properties: `animationOn`, `animationMode` and `animationInterval` are reported as written, with their defaults

**Statement.** `$a.animationOn`, `$a.animationMode` and `$a.animationInterval` report what is
written, or the defaults: off, `increase` and 1000; `$a.currentAnimationDirection` is `increase`
until it runs in a decreasing direction.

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
