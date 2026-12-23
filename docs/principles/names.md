# Names

How a name in a reference finds what it names: matched exactly, the nearest wins, paths through
names and indices, names that are private, and cycles.

Part of the [DoenetML principles](README.md). `NAMES-1.n` are Tier 1, author guarantees;
`NAMES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core and the
cells core, except NAMES-1.6's (Coverage gaps). A result reads "shows" for what the rendered
document shows, and `＿` for a blank; an input shows its value in
brackets, `[x]`, and a graph shows as `[graph]`. "Type `x` in `mi`" is a reader entering `x` in
the input `mi`. `«a»` is a value drawn at random, the same wherever `«a»` appears. A diagnostic is
given by its level and the text it marks; its code and words are today's (DIAGNOSTICS' Tier 3
note).

---

## Spelling

### NAMES-1.1: every name is matched exactly, as written

**Rule.** A tag, an attribute, a property and the `name` given to a component are each matched with
their case as written: `<math>`, `simplify`, `$P.x` and `$Mm` (of `name="Mm"`) work; `<MATH>`,
`SIMPLIFY`, `$P.X` and `$mm` don't. A name written in another case is an unknown name, with the
error a misspelling gets and a suggestion of the name it differs from only in case. This holds for
a tag written alone or with `copy` or `extend`, and for every attribute (`name`, `for` and
`valueName` included).

A value that names a tag or a property (`componentType="point"`, `sortByProp="x"`, `type="math"`)
is a name too, matched exactly (TYPES-2.5).

For one release, while course content is converted, an attribute, or a value naming a tag or a
property, written in another case is applied, with a warning at it that names the right spelling
and says it will be an error. A tag and a property have no such fallback.

**Examples.**
| Written | Result |
|---|---|
| `<p><MATH/> a</p>` | an error at `<MATH/>` (`e0002`, "did you mean `<math>`?"): shows an error box, then `a` |
| `<math name="m">x</math><MATH extend="$m"/><p>a</p>` | an error at `<MATH extend="$m"/>`: shows `x`, an error box, then `a` |
| `<point name="P">(1,2)</point><p>$P.X</p>` | an error at `$P.X` (`e0106`, "did you mean `$P.x`?") |
| `<math name="Mm">x</math><p>$mm $Mm</p>` | an error at `$mm` (`e0104`) |
| `<math SIMPLIFY="full">x+x</math>` | shows `2x`, with a warning at `SIMPLIFY="full"` (`w0197`) |
| `<graph name="g" xmin="-5"/><p>$g.xMin</p>` | shows `[graph] -5`, with a warning at `xmin="-5"` |
| `<group name="g"><point>(1,2)</point><text>a</text></group><p><collect componentType="Point" from="$g"/></p>` | shows `(1, 2) a (1, 2)`, with a warning at `componentType="Point"` |

**Exceptions.** A keyword in an attribute's value (`simplify="FULL"`, `hide="True"`) is read
without case: ATTRIBUTES-1.1. An attribute written twice: DIAGNOSTICS-2.8.

**Why.** Names can't be matched without case (`$Mm` and `$mm` are different), so tags, attributes
and properties follow them: an author learns one rule for everything they type. A suggestion gives
the forgiveness without hiding the mistake.

**Related.** NAMES-2.2, ATTRIBUTES-1.1, TYPES-2.5, DIAGNOSTICS-2.7, DIAGNOSTICS-2.8, EDITOR-2.1.

**Status.** Holds; the fallback becomes an error in a later release (#2627). Known violations:
#2647 (`<collect componentType="$t">` is matched only as the document runs, `<select type="Math">`
isn't given its spelling, a `<collect>`'s passed-on attribute that no tag has is ignored silently,
`sortByProp=" x "` isn't trimmed).

**Cases.**

```yaml case
name: a tag in another case is an unknown tag
doenetML: <p><MATH/> a</p>
expect:
    shows: ⟦e0002⟧ a
    diagnostics:
        - { level: error, marks: <MATH/>, code: doenet-e0002 }
```

```yaml case
name: a tag written with extend in another case is an unknown tag
doenetML: <math name="m">x</math><MATH extend="$m"/><p>a</p>
expect:
    shows: x ⟦e0002⟧ a
    diagnostics:
        - { level: error, marks: <MATH extend="$m"/>, code: doenet-e0002 }
```

```yaml case
name: an attribute in another case is applied with a warning, for one release
doenetML: <math SIMPLIFY="full">x+x</math>
expect:
    shows: 2x
    diagnostics:
        - { level: warning, marks: SIMPLIFY="full", code: doenet-w0197 }
```

```yaml case
name: isResponse written in another case is applied, with a warning
doenetML: |
    <mathInput name="mi" prefill="1" />
    <graph><point name="P">(0,0)</point></graph>
    <answer name="a"><award><when>$mi < <math extend="$P.x" isresPoNse /></when></award></answer>
    <p>$a.submittedResponse $a.creditAchieved</p>
expect:
    shows: "[1] [graph] [answer] ＿ 0"
    diagnostics: [{ level: warning, marks: isresPoNse, code: doenet-w0197 }]
steps:
    - { do: drag, name: P, to: [3, -3], expect: { diagnostics: [{ level: warning, marks: isresPoNse }] } }
    - { do: submit, name: a, expect: { shows: "[1] [graph] [answer] 3 1", diagnostics: [{ level: warning, marks: isresPoNse }] } }
    - { do: typeMath, name: mi, value: "4", expect: { diagnostics: [{ level: warning, marks: isresPoNse }] } }
    - { do: submit, name: a, expect: { shows: "[4] [graph] [answer] 3 0", diagnostics: [{ level: warning, marks: isresPoNse }] } }
    - { do: drag, name: P, to: [8, 9], expect: { diagnostics: [{ level: warning, marks: isresPoNse }] } }
    - { do: submit, name: a, expect: { shows: "[4] [graph] [answer] 8 1", diagnostics: [{ level: warning, marks: isresPoNse }] } }
```

```yaml case
name: an old spelling of a camelCase attribute is applied with a warning, for one release
doenetML: <graph name="g" xmin="-5"/><p>$g.xMin</p>
expect:
    shows: "[graph] -5"
    diagnostics:
        - { level: warning, marks: xmin="-5", code: doenet-w0197 }
```

```yaml case
name: a property in another case names nothing
doenetML: <point name="P">(1,2)</point><p>$P.X</p>
expect:
    diagnostics:
        - { level: error, marks: $P.X, code: doenet-e0106 }
```

```yaml case
name: a name in another case names nothing
doenetML: <math name="Mm">x</math><p>$mm $Mm</p>
expect:
    diagnostics:
        - { level: error, marks: $mm, code: doenet-e0104 }
```

```yaml case
name: "a value naming a tag is a name: another case is applied with a warning, for one release"
doenetML: <group name="g"><point>(1,2)</point><text>a</text></group><p><collect componentType="Point" from="$g"/></p>
expect:
    shows: (1, 2) a (1, 2)
    diagnostics:
        - { level: warning, marks: componentType="Point", code: doenet-w0197 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an error at the `<collect>` (`cells-bad-collect-type`), not the tag applied with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "componentType=\"Point\""'
            - 'after the load: unexpected error cells-bad-collect-type at "componentType=\"Point\""'
```

```yaml case
name: a module copy's declared attribute in another case is applied with a warning, for one release
doenetML: <setup><module name="m"><moduleAttributes><number name="goalx">1</number></moduleAttributes><p>[$goalx]</p></module></setup><module copy="$m" goalX="3"/>
expect:
    shows: "[3]"
    diagnostics:
        - { level: warning, marks: goalX="3", code: doenet-w0197 }
expectedFailures:
    js:
        ref: "#4461"
        reason: "the warning marks the `<moduleAttributes>`, not the attribute"
        fails:
            - 'after the load: no warning at "goalX=\"3\""'
            - 'after the load: unexpected warning doenet-w0197 at "<moduleAttributes>'
    cells:
        ref: "#4462"
        reason: "the attribute is refused, an error at the tag, and the default kept"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "goalX=\"3\""'
            - 'after the load: unexpected error doenet-e0004 at "<module copy=\"$m\" goalX=\"3\"/>"'
```

### NAMES-2.2: a name made of several words is camelCase

**Rule.** Every tag, attribute and property name made of several words is written in camelCase, as
`xMin`, `numItems`, `yIntercept`, `hAlign` and `circumRadius` are. An all-lowercase spelling of
such a name is another case of it (NAMES-1.1): as an attribute it is applied with the warning, for
the fallback release; as a property it names nothing, with a suggestion. A single word
(`endpoints`, `eigenvalues`) is one word.

**Examples.**
| Written | Result |
|---|---|
| `<setup><line name="l" through="(0,1) (1,2)"/></setup><p>$l.yIntercept</p>` | shows `1` |
| `<line name="l" through="(0,1) (1,2)"/><p>$l.yintercept</p>` | an error at `$l.yintercept`, suggesting `$l.yIntercept` |

**Why.** With names matched exactly, two conventions would make an author remember which one each
name follows.

**Related.** NAMES-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a compound property name is camelCase
doenetML: <setup><line name="l" through="(0,1) (1,2)"/></setup><p>$l.yIntercept</p>
expect: { shows: "1" }
```

```yaml case
name: an all-lowercase spelling of a compound property names nothing
doenetML: <line name="l" through="(0,1) (1,2)"/><p>$l.yintercept</p>
expect:
    diagnostics:
        - { level: error, marks: $l.yintercept, code: doenet-e0106 }
```

---

## Finding a name

### NAMES-1.2: the nearest match wins; a tie is an error, not a guess

**Rule.** `$x` means the `x` in the nearest scope around where the reference is written that holds
one: the reference's own component and what is written in it first, then its parent's, and so on
outward. If that scope holds two, the reference is ambiguous: an error at the reference.
- A reference can always name a component it is inside, even where the name is ambiguous
  elsewhere.
- From outside, a component named inside a component of the same name is behind it: `$y` names
  the outer one.
- What a repeat or a selection of several makes is reached only through it: `$r[2].x`, `$s[1].x`.
  Each iteration or pick holds its own `x`, so a bare `$x` names none of them.

**Examples.**
| Written | Result |
|---|---|
| `<div><number name="n">10</number><p>$n</p></div><div><number name="n">20</number></div><p>$n</p>` | shows `10 10 20`, then an error box; an error at the last `$n` (`e0105`) |
| `<p name="x">a $x.hidden</p><p name="x">b</p>` | shows `a false b` |
| `<group name="y"><math name="y">1</math><math>2</math></group><p>$y</p>` | shows `1 2 1 2` |
| `<repeat name="r" for="1 2" valueName="v"><math name="x">$v</math></repeat><p>$r[2].x</p><p>$x</p>` | shows `1, 2 2`, then an error box; an error at `$x` |
| `<select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p>$s[1].x</p><p>$x</p>` | shows `«a», «b» «a»`, then an error box; an error at `$x` |

**Exceptions.**
- Names in a `<conditionalContent>`'s cases, or in the options of a selection that picks one, are
  visible when every branch declares them with one type, and two branches don't make a name
  ambiguous: CHOICES-1.5.
- Names inside a copy or an extend: NAMES-1.4. Content from another document: NAMES-1.6.
- A name or property after a collection: LISTS-2.3.

**Why.** An author can tell where a reference lands by reading the DoenetML around it. Picking one
of two would be a guess that changes silently when content moves.

**Related.** NAMES-1.3, NAMES-2.1, CHOICES-1.5, DIAGNOSTICS-2.7, REPEATS-1.2.

**Status.** Holds.

**Cases.**

```yaml case
name: the nearest match wins; two in the nearest scope is an error
doenetML: <div><number name="n">10</number><p>$n</p></div><div><number name="n">20</number></div><p>$n</p>
expect:
    shows: 10 10 20 ⟦e0105⟧
    diagnostics:
        - { level: error, marks: $n, code: doenet-e0105 }
```

```yaml case
name: a reference can name its own ancestor, though the name is ambiguous elsewhere
doenetML: <p name="x">a $x.hidden</p><p name="x">b</p>
expect: { shows: a false b }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "two components named alike are an error (`cells-duplicate-name`)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-duplicate-name at "<p name=\"x\">b</p>"'
```

```yaml case
name: from outside, a name inside a component of the same name is behind it
doenetML: <group name="y"><math name="y">1</math><math>2</math></group><p>$y</p>
expect: { shows: 1 2 1 2 }
```

```yaml case
name: what a repeat makes is reached only through the repeat
doenetML: <repeat name="r" for="1 2" valueName="v"><math name="x">$v</math></repeat><p>$r[2].x</p><p>$x</p>
expect:
    shows: 1, 2 2 ⟦e0104⟧
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0104 }
```

```yaml case
name: what a select that picks several makes is reached only through the select
doenetML: <select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p>$s[1].x</p><p>$x</p>
expect:
    shows: «a», «b» «a» ⟦e0104⟧
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0104 }
```

### NAMES-2.1: an attribute resolves as if it were written in a child of its tag

**Rule.** A reference in an attribute finds names in the same order as a reference written inside
the tag: what is written inside the tag first, then the tag's own name, ahead of a same-named
sibling, then outward (NAMES-1.2). So a component's own child shadows the component's name, in its
attributes and in its content alike.

**Examples.**
| Written | Result |
|---|---|
| `<p hide="$h">a<boolean name="h">true</boolean></p><boolean name="h">false</boolean>` | shows `false`: `$h` is the `<p>`'s own `h` |
| `<p name="P">a <number name="P">3</number> $P</p>` | shows `a 3 3` |

**Exceptions.** On a copy or an extend, what the copy brings is not written there: NAMES-1.5.

**Related.** NAMES-1.2, NAMES-1.5.

**Status.** Holds.

**Cases.**

```yaml case
name: an attribute sees its tag's children first
doenetML: <p hide="$h">a<boolean name="h">true</boolean></p><boolean name="h">false</boolean>
expect: { shows: "false" }
```

```yaml case
name: inside a component, a same-named child comes before the component
doenetML: <p name="P">a <number name="P">3</number> $P</p>
expect: { shows: a 3 3 }
```

### NAMES-1.3: a path walks down through names and indices

**Rule.** `$a.b` is the `b` inside `a`, `$a[2]` is the second item `a` makes, and the two chain:
`$a[2].b[3]`. A part of the path that names nothing inside is read as a property (PROPERTIES-1.1,
PROPERTIES-1.3).

An index selects:
- **what a tag makes:** the entries of a list, the iterations of a repeat, and the picks of a
  selection, `<shuffle>`, `<sort>` or `<collect>`;
- **the entries of a value:** the coordinates of a point or vector, the entries of a tuple, and the
  rows (each a vector) and entries of a matrix. An input's value is indexed the same way, so
  `$mi[2]` is `$mi.value[2]`. An index after any property selects the entries of the property's
  value: `$P.coords[1]` is P's first coordinate, and `$P.x[2]` names nothing, since one coordinate
  has no entries. A change through such an index changes that entry;
- **never a container's children.** `$q[1]` of a `<p>` names nothing; name the child and write
  `$q.m`.

A scalar has no entries. An index is read as the document runs and rounded to an integer, so
`$l[$i]` follows `i`. An index may be any expression that is a number (`$l[2*$k]`,
`$l[round($s+3)]`). An index that names nothing gives a blank; it is an error when the DoenetML
proves it can never name anything (a scalar, a container, an index below 1, past an end the
DoenetML fixes), and an info where it may name something later (DIAGNOSTICS-2.7). `.x`, `.y` and
`.z` follow the same rule: coordinates exist only on a tuple or vector (LISTS-1.3).

**Examples.**
| Written | Result |
|---|---|
| `<p name="p">a <math name="m">x</math></p><p>$p.m</p>` | shows `a x x` |
| `<list name="l">10 20 30</list><mathInput name="i" prefill="1"/><p>$l[$i]</p>` | shows `10, 20, 30 [1] 10`. Type `2.6` in `i`: `… [2.6] 30`; then `1.5`: `… [1.5] 20` |
| `<repeat name="r" for="1 2" valueName="v"><point name="P">($v,0)</point></repeat><p>$r[2].P[1]</p>` | shows `(1, 0), (2, 0) 2` |
| `<point name="P">(3,4)</point><math name="m">((1,2),(3,4))</math><p>$P[2] $m[2][1]</p>` | shows `(3, 4) ((1, 2), (3, 4)) 4 3` |
| `<mathInput name="mi" prefill="(5,6)"/><p>$mi[2] $mi.value[2]</p>` | shows `[(5, 6)] 6 6` |
| `<point name="P">(3,4)</point><p>$P.coords[1]</p>` | shows `(3, 4) 3` |
| `<point name="P">(3,4)</point><mathInput name="mi" bindValueTo="$P.coords[1]"/>` | shows `(3, 4) [3]`. Type `5` in `mi`: `(5, 4) [5]` |
| `<list name="pl"><point>(1,2)</point><point>(3,4)</point></list><p>$pl[2].coords[1]</p>` | shows `(1, 2), (3, 4) 3` |
| `<number name="n">5</number><p>$n[1]</p>` | an error at `$n[1]` |
| `<point name="P">(3,4)</point><p>$P.x[2]</p>` | an error at `$P.x[2]` |
| `<p name="q"><math>1</math><math>2</math></p><p>$q[1]</p>` | an error at `$q[1]`, saying to name the child |

**Exceptions.**
- An index after a `<group>`, an iteration, a pick or a shown case holding one component passes to
  that component; after one holding several it is an error at load: LISTS-2.4, CHOICES-1.8.
- An index after a repeat, and nested repeats: REPEATS-1.2. An index or a name after a collection:
  LISTS-2.3.
- A property after a property: PROPERTIES-1.3.
- An answer's responses are reached by name, not by index: ANSWERS-1.2.
- A `<spreadsheet>` is indexed through `.cells` (`$ss.cells[1][2]`); `$ss[1]` names nothing, with a
  warning that says so.

**Why.** An index means one thing however the current core builds a tag, and adding a child to an
option or a template never shifts what an index reaches.

**Related.** NAMES-1.2, PROPERTIES-1.3, PROPERTIES-1.5, LISTS-2.3, LISTS-2.4, REPEATS-1.2,
CHOICES-1.8, DIAGNOSTICS-2.7.

**Status.** Known violations: #2674 (an index that can never name anything is a warning, not an
error), #1499 (an index past the end of a list whose length can change is silent), #2853 (an
action's target with an index after a property, an index then a property, a vector's value),
#2854 (a property after a pick that may hold nothing is a silent blank), #3241 (a row of a matrix
is a 1×n matrix, not a vector).

**Cases.**

```yaml case
name: a path walks down through names
doenetML: <p name="p">a <math name="m">x</math></p><p>$p.m</p>
expect: { shows: a x x }
```

```yaml case
name: an index is read live, and rounded
doenetML: <list name="l">10 20 30</list><mathInput name="i" prefill="1"/><p>$l[$i]</p>
expect: { shows: "10, 20, 30 [1] 10" }
steps:
    - do: typeMath
      name: i
      value: "2.6"
      expect: { shows: "10, 20, 30 [2.6] 30" }
    - do: typeMath
      name: i
      value: "1.5"
      expect: { shows: "10, 20, 30 [1.5] 20" }
expectedFailures:
    cells:
        ref: "#3949"
        reason: "the info at an index from an input, decided at compile and kept"
        fails:
            - 'after the load: unexpected info doenet-i0054 at "$l[$i]'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$l[$i]'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$l[$i]'
```

```yaml case
name: an index that is an expression is read as a number as the document runs, and rounded
doenetML: <list name="l">10 20 30 40 50</list><mathInput name="s" prefill="0"/><p>$l[round($s+3)] $l[2*$s+1]</p>
expect: { shows: "10, 20, 30, 40, 50 [0] 30 10" }
steps:
    - do: typeMath
      name: s
      value: "1"
      expect: { shows: "10, 20, 30, 40, 50 [1] 40 30" }
    - do: typeMath
      name: s
      value: "0.6"
      expect: { shows: "10, 20, 30, 40, 50 [0.6] 40 20" }
```

```yaml case
name: an index selects the entries of a value
doenetML: <point name="P">(3,4)</point><math name="m">((1,2),(3,4))</math><p>$P[2] $m[2][1]</p>
expect: { shows: "(3, 4) ((1,2),(3,4)) 4 3" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a math holding a tuple of tuples can't be indexed twice (`cells-not-indexable`)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-not-indexable at "$m[2][1]"'
```

```yaml case
name: an index on an input is an index on its value
doenetML: <mathInput name="mi" prefill="(5,6)"/><p>$mi[2] $mi.value[2]</p>
expect: { shows: "[(5, 6)] 6 6" }
```

```yaml case
name: an index after a property selects the entries of its value
doenetML: <point name="P">(3,4)</point><p>$P.coords[1]</p>
expect: { shows: "(3, 4) 3" }
```

```yaml case
name: a change through an index after a property changes that entry
doenetML: <point name="P">(3,4)</point><mathInput name="mi" bindValueTo="$P.coords[1]"/>
expect: { shows: "(3, 4) [3]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "(5, 4) [5]" }
```

```yaml case
name: an index after an entry of a list and a property
doenetML: <list name="pl"><point>(1,2)</point><point>(3,4)</point></list><p>$pl[2].coords[1]</p>
expect: { shows: "(1, 2), (3, 4) 3" }
```

```yaml case
name: a scalar has no entries
doenetML: <number name="n">5</number><p>$n[1]</p>
expect:
    diagnostics:
        - { level: error, marks: "$n[1]", code: doenet-w0100 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning (`w0100`), not an error"
        fails:
            - 'after the load: no error at "$n[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$n[1]"'
```

```yaml case
name: an index after one coordinate reads that coordinate's value, which has no entries
doenetML: <point name="P">(3,4)</point><p>$P.x[2]</p>
expect:
    diagnostics:
        - { level: error, marks: "$P.x[2]", code: doenet-w0100 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning (`w0100`), not an error"
        fails:
            - 'after the load: no error at "$P.x[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$P.x[2]"'
```

```yaml case
name: an index never selects a container's children
doenetML: <p name="q"><math>1</math><math>2</math></p><p>$q[1]</p>
expect:
    diagnostics:
        - { level: error, marks: "$q[1]", code: doenet-w0180 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning (`w0180`), not an error"
        fails:
            - 'after the load: no error at "$q[1]"'
            - 'after the load: unexpected warning doenet-w0180 at "$q[1]"'
```

```yaml case
name: an index and a name chain
doenetML: <repeat name="r" for="1 2" valueName="v"><point name="P">($v,0)</point></repeat><p>$r[2].P[1]</p>
expect: { shows: "(1, 0), (2, 0) 2" }
```

```yaml case
# Pinning: as decided on #3792, an index in a template that names nothing in some iterations only is a
# blank there with no diagnostic, since the reference names something in the others; both cores agree.
name: in a repeat, an index into a scalar value is a blank in that iteration
principle: VALUES-2.3
doenetML: <setup><list name="l">(1,2) 5 (3,4,7)</list></setup><p><repeat for="$l" valueName="x"><math>$x[1]</math></repeat></p><p><repeat for="$l" valueName="x"><number>$x[3]</number></repeat></p><p><repeat for="$l" valueName="x"><math>$x[2] + 1</math></repeat></p>
expect: { shows: "1, ＿, 3 ＿, ＿, 7 2+1, ＿+1, 4+1" }
expectedFailures:
    cells:
        ref: "#3816"
        reason: "$x[1] of a scalar item is the scalar itself: 1, 5, 3"
        fails:
            - "after the load: shows"
```

```yaml case
name: an index into a scalar entry of a list the DoenetML fixes is an error, and a point it writes is blank and takes no drag
principle: point.coordinates
doenetML: |
    <list name="l">(1,2) 3</list>
    <graph><point name="Q">($l[2][2], $l[2][1])</point><point name="free">(0, 0)</point></graph>
expect:
    shows: "(1, 2), 3 [graph]"
    renders:
        Q: { coords: [null, null] }
    diagnostics:
        - { level: error, marks: "$l[2][2]", code: doenet-w0100 }
        - { level: error, marks: "$l[2][1]", code: doenet-w0100 }
steps:
    - do: drag
      name: Q
      to: [7, 8]
      expect:
          shows: "(1, 2), 3 [graph]"
          renders:
              Q: { coords: [null, null] }
    - do: drag
      name: free
      to: [7, 8]
      expect:
          renders:
              free: { coords: [7, 8] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "no diagnostic in a point's coordinates (in a <p>, a warning w0100), not an error"
        fails:
            - 'after the load: no error at "$l[2][2]"'
            - 'after the load: no error at "$l[2][1]"'
    cells:
        ref: "#3815"
        reason: "the point reads (＿, 1) with no diagnostic, and a drag writes over the item, 3 becoming 8"
        fails:
            - "after the load: renders Q: coords"
            - 'after the load: no error at "$l[2][2]"'
            - 'after the load: no error at "$l[2][1]"'
            - "after step 1 (drag): shows"
            - "after step 1 (drag): renders Q: coords"
            - "after a save and reload: <graph>"
```

```yaml case
name: a path walks through a group into a repeat's iteration
principle: REPEATS-1.2
doenetML: <group name="g"><repeatForSequence name="r" from="1" to="3" valueName="v"><number name="n">$v^2</number></repeatForSequence></group><p>$g.r[2].n</p>
expect: { shows: "1, 4, 9 4" }
```

```yaml case
name: a spreadsheet is indexed through its cells, and an index on it names nothing, with a warning
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell>a</cell></spreadsheet>
    <p>|$s[1]|<text>$s.cells[1][1]</text>|</p>
expect:
    shows: "|＿|a|"
    diagnostics:
        - { level: warning, marks: "$s[1]", code: doenet-w0182 }
expectedFailures:
    cells:
        ref: "#4138, #3367"
        reason: "an index on a spreadsheet is an error (cells-not-indexable)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$s[1]"'
            - 'after the load: unexpected error cells-not-indexable at "$s[1]"'
```

```yaml case
name: an index from an input picks a list's entry in a number and a math, directly or through a formula, rounded
doenetML: |
    <setup><list name="l" type="number">10 20 30 40</list></setup><mathInput name="mi" prefill="2.6"/><number name="i">$mi</number>
    <p name="p"><number>$l[$mi]</number>|<number>$l[$i]</number></p><p name="q"><math>$l[$i-1]</math></p>
expect: { showsOf: [{ name: p, shows: "30|30" }, { name: q, shows: "20" }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "30|30" }, { name: q, shows: "20" }] } }
    - { do: typeMath, name: mi, value: "1.5", expect: { showsOf: [{ name: p, shows: "20|20" }, { name: q, shows: "10" }] } }
    - { do: typeMath, name: mi, value: "4.4", expect: { showsOf: [{ name: p, shows: "40|40" }, { name: q, shows: "30" }] } }
expectedFailures:
    cells:
        ref: "#3949 (decided 2026-12-21; ADR 0013)"
        reason: "the info at an index from an input is decided at compile and kept; the case expects none"
        fails:
            - 'after the load: unexpected info doenet-i0054 at "$l[$mi]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$l[$mi]"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$l[$mi]"'
            - 'after step 3 (typeMath): unexpected info doenet-i0054 at "$l[$mi]"'
```

```yaml case
name: a value typed into an input bound to a list's entry changes that entry, and is refused by a fixed list
principle: INTERACTION-1.1
doenetML: |
    <list name="l" type="number">1 2 3</list> <list name="f" type="number" fixed>1 2 3</list>
    <mathInput name="mf" bindValueTo="$f[2]"/><mathInput name="mi" bindValueTo="$l[2]"/>
expect:
    shows: "1, 2, 3 1, 2, 3 [2] [2]"
    diagnostics: &d [{ level: warning, marks: '<mathInput name="mf" bindValueTo="$f[2]"/>' }]
steps:
    - { do: typeMath, name: mf, value: "7", expect: { shows: "1, 2, 3 1, 2, 3 [2] [2]", diagnostics: *d } }
    - { do: typeMath, name: mi, value: "7", expect: { shows: "1, 7, 3 1, 2, 3 [2] [7]", diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at a binding to a fixed value"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mf\" bindValueTo=\"$f[2]\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mf\" bindValueTo=\"$f[2]\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mf\" bindValueTo=\"$f[2]\"/>"'
    cells:
        ref: "#3462"
        reason: "the changed entry is lost on a reload"
        fails:
            - "after a save and reload: it saves"
            - 'after a save and reload: <span> (<document> (the document''s child 1)''s child 1)''s child 3 is {"element":"number","props":{"clickTarget":false,"text":"2"},"children":[]}, was {"element":"number","props":{"clickTarget":false,"text":"7"},"children":[]}'
```

```yaml case
name: an index from an input picks a point's coordinate
principle: PROPERTIES-1.5
doenetML: <graph><point name="P">(3,4)</point></graph><mathInput name="i" prefill="1"/><p><math>$P.xs[$i]</math></p>
expect: { shows: "[graph] [1] 3" }
steps:
    - { do: typeMath, name: i, value: "2", expect: { shows: "[graph] [2] 4" } }
    - { do: typeMath, name: i, value: "1", expect: { shows: "[graph] [1] 3" } }
expectedFailures:
    cells:
        ref: "#3949 (decided 2026-12-21; ADR 0013)"
        reason: "the info at an index from an input is decided at compile and kept; the case expects none"
        fails:
            - 'after the load: unexpected info doenet-i0054 at "$P.xs[$i]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$P.xs[$i]"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$P.xs[$i]"'
```

---

## Names in copies and other documents

### NAMES-1.4: names inside a copy, an extend or an iteration are reached through its name

**Rule.** A copy, an extend and an iteration hold components with the same names as their source,
but those names exist only beneath the holder's own name. A bare `$h` still names the source's
`h`, and the copy makes nothing ambiguous; the copy's `h` is `$S2.h`, and a change to it is the
copy's.

**Examples.**
| Written | Result |
|---|---|
| `<p name="S"><mathInput name="h" prefill="x"/></p><p copy="$S" name="S2"/><p>$h $S2.h</p>` | shows `[x] [x] x x`. Type `y` in `S2.h`: `[x] [y] x y` |
| `<p name="S"><math name="h">x</math></p><p extend="$S" name="S2"/><p>$h</p>` | shows `x x x` |

**Exceptions.** An iteration's names: REPEATS-1.2. What the copy's names hold: COPIES-1.13,
REFERENCES-1.10.

**Related.** NAMES-1.2, NAMES-1.5, COPIES-1.13, REFERENCES-1.10.

**Status.** Holds.

**Cases.**

```yaml case
name: names in a copy are reached through the copy's name; a bare name stays the source's
doenetML: <p name="S"><mathInput name="h" prefill="x"/></p><p copy="$S" name="S2"/><p>$h $S2.h</p>
expect: { shows: "[x] [x] x x" }
steps:
    - do: typeMath
      name: S2.h
      value: y
      expect: { shows: "[x] [y] x y" }
```

```yaml case
name: names in an extend make nothing ambiguous
doenetML: <p name="S"><math name="h">x</math></p><p extend="$S" name="S2"/><p>$h</p>
expect: { shows: x x x }
```

```yaml case
name: a name written in a repeat's template is reached only through an iteration
doenetML: <p><repeat name="r" for="1 2" valueName="v"><math name="m">$v</math></repeat></p><p>$m [$r[2].m]</p>
expect:
    shows: "1, 2 ⟦e0104⟧ [2]"
    diagnostics:
        - { level: error, marks: $m }
```

### NAMES-1.5: a reference resolves where it is written, among what is written

**Rule.** A reference's first name finds only components written in the DoenetML. Content a copy,
an extend, an iteration or another document makes is reached through the name of what made it.
This holds wherever the reference is written:
- **beside a copy:** a bare name means the source's (NAMES-1.4);
- **in an attribute on a copy, an extend or a `<module copy>`:** the attribute sees the children
  written inside the tag (NAMES-2.1), but not the copied content, which isn't written there;
- **in a child written inside a copy:** it doesn't see the copied content either, so `$h` there is
  the `h` outside, and `$S3.h` reaches the copied one. An unnamed copy's content can't be reached
  from inside it: name the copy. That includes the names a tag binds for its content: a child
  written in a copy of a repeat doesn't see the source's `valueName`; the copy writes its own.

An attribute on a `<module>`'s own definition sees what is written inside the module. One naming
the module's own attribute (`xmin="$xmin"`) would depend on itself: an error at the attribute, and
the module attribute keeps its own value. One that reaches itself another way is a cycle
(NAMES-1.7).

The components named in the arguments of a function reference that names nothing are still made,
as if written in a `<setup>` at the reference's place: `$m` names them, and a second `m` there
makes it ambiguous.

**Examples.**
| Written | Result |
|---|---|
| `<boolean name="h">false</boolean><p name="orig">hi</p><p copy="$orig" hide="$h"><boolean name="h">true</boolean></p>` | shows `false`: the copy is hidden by its own `h` |
| `<p name="S"><mathInput name="h" prefill="x"/></p><p copy="$S" name="S3"><math>$h+1</math></p>` | shows `[x] [x] x + 1`. Type `y` in `h`: `[y] [x] y + 1` |
| `<p><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat></p><p><repeat copy="$r"><number>2$v</number></repeat></p>` | an error at `$v` in the copy |
| `<p><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat></p><p><repeat copy="$r" valueName="v"><number>2$v</number></repeat></p>` | shows `1, 2 1 2, 2 4` |
| `<module name="g" xmin="$xmin"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><p>a</p>` | shows `1 a`; an error at `$xmin` in the attribute |
| `<p>$$f(<math name="m">x</math>)</p><p>$m</p>` | shows an error box, then `x`; an error at the function reference |

**Exceptions.** References inside the copied content keep their meaning in the copy:
COPIES-1.4, COPIES-1.6, REFERENCES-1.8. Content from another document: NAMES-1.6.

**Why.** How a reference resolves can be seen from the DoenetML where it is written, with no logic
about what a copy brings.

**Related.** NAMES-1.4, NAMES-2.1, NAMES-1.7, COPIES-1.12, REPEATS-1.1.

**Status.** Known violations: #3233 (the error for a module attribute naming itself marks the
`<moduleAttributes>`, not the attribute; `xmin="$m4.xmin"` on `<module copy="$g" name="m4">` stops
the document).

**Cases.**

```yaml case
name: an attribute on a copy sees the children written inside it
doenetML: <boolean name="h">false</boolean><p name="orig">hi</p><p copy="$orig" hide="$h"><boolean name="h">true</boolean></p>
expect: { shows: false hi }
```

```yaml case
name: a child written inside a copy doesn't see the copied content
doenetML: <p name="S"><mathInput name="h" prefill="x"/></p><p copy="$S" name="S3"><math>$h+1</math></p>
expect: { shows: "[x] [x] x + 1" }
steps:
    - do: typeMath
      name: h
      value: y
      expect: { shows: "[y] [x] y + 1" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a child written inside a copy finds the copied content"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a child written inside a copy of a repeat doesn't see the source's valueName
doenetML: <p><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat></p><p><repeat copy="$r"><number>2$v</number></repeat></p>
expect:
    diagnostics:
        - { level: error, marks: $v, code: doenet-e0104 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a child written inside a copy of a repeat sees the source's valueName: the copy's body is rebuilt as one template"
        fails:
            - 'after the load: no error at "$v"'
```

```yaml case
name: a copy of a repeat writes its own valueName
doenetML: <p><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat></p><p><repeat copy="$r" valueName="v"><number>2$v</number></repeat></p>
expect: { shows: "1, 2 12, 24" }
```

```yaml case
name: names in the arguments of a function reference that names nothing are made
doenetML: <p>$$f(<math name="m">x</math>)</p><p>$m</p>
expect:
    shows: ⟦e0104⟧ x
    diagnostics:
        - { level: error, marks: $$f(<math name="m">x</math>), code: doenet-e0104 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a component in a function reference's arguments is unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "$$f(<math name=\"m\">x</math>)"'
            - 'after the load: unexpected error doenet-w0104 at "$m"'
```

```yaml case
name: an attribute on a module's definition that names its own attribute is an error
doenetML: <module name="g" xmin="$xmin"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><p>a</p>
expect:
    shows: 1 a
    diagnostics:
        - { level: error, marks: $xmin, code: doenet-e0055 }
expectedFailures:
    js:
        ref: "#3233"
        reason: "the error marks the `<moduleAttributes>`, not the attribute"
        fails:
            - 'after the load: no error at "$xmin"'
            - 'after the load: unexpected error doenet-e0055 at "<moduleAttributes><number'
    cells:
        ref: "ADR 0021, #3075"
        reason: "the error is marked at the module, not at `$xmin`, so a box follows it"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$xmin"'
            - 'after the load: unexpected error doenet-e0055 at "<module name=\"g\"'
```

```yaml case
name: an attribute on a module's definition that names its own attribute is an error, though one is written beside it
doenetML: <setup><number name="xmin">-3</number></setup><module name="g" xmin="$xmin"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><p>a</p>
expect:
    shows: 1 a
    diagnostics:
        - { level: error, marks: $xmin, code: doenet-e0055 }
expectedFailures:
    js:
        ref: "#3233"
        reason: "the error marks the `<moduleAttributes>`, not the attribute"
        fails:
            - 'after the load: no error at "$xmin"'
            - 'after the load: unexpected error doenet-e0055 at "<moduleAttributes><number'
    cells:
        ref: "#4463"
        reason: "the module attribute is blank, not its own value"
        fails:
            - "after the load: shows"
```

```yaml case
name: an attribute on a module's definition sees what is written inside the module first
doenetML: <number name="a">1</number><module name="g" xmin="$a"><moduleAttributes><number name="xmin">-10</number></moduleAttributes><number name="a">5</number><p>[$xmin]</p></module>
expect: { shows: "1 5 [5]" }
```

```yaml case
name: a copy of a module copy resolves each copy's attributes where that copy is written
doenetML: <setup><module name="g"><moduleAttributes><number name="xmin">-10</number><number name="xmax">10</number></moduleAttributes><p>[$xmin, $xmax]</p></module></setup><problem><setup><number name="xmin">-3</number><number name="xmax">5</number></setup><module copy="$g" xmin="$xmin" name="m2"/><module copy="$m2" xmax="$xmax"/><module copy="$m2" xmin="$xmax"/></problem>
expect: { shows: "[-3, 10] [-3, 5] [5, 10]" }
```

```yaml case
principle: REFERENCES-1.8
name: an extend of a copy's attribute keeps the value its reference found where the copy is written
doenetML: <setup><module name="g"><moduleAttributes><number name="xmin">-10</number></moduleAttributes><p>[$xmin]</p></module></setup><problem name="prob"><setup><number name="xmin">-6</number></setup><module copy="$g" xmin="$xmin" name="m2"/></problem><section><setup><number name="xmin">99</number></setup><number extend="$prob.m2.xmin"/></section>
expect: { shows: "[-6] -6" }
```

```yaml case
principle: NAMES-1.2
name: a copy's attribute naming a name both the module's definition and a component beside it have is ambiguous
doenetML: <setup><number name="xmin">-3</number></setup><module name="g"><moduleAttributes><number name="xmin">-10</number></moduleAttributes><p>[$xmin]</p></module><module copy="$g" xmin="$xmin"/><p>$xmin</p>
expect:
    shows: "[-10] [＿] ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $xmin, code: doenet-e0105 }
        - { level: error, marks: $xmin, code: doenet-e0105 }
```

```yaml case
principle: NAMES-1.2
name: a copy's attribute naming a name both the module's definition and a group, a sequence or a list beside it have is ambiguous
doenetML: |
    <section><setup><group name="xmin"><number>-3</number></group></setup><module name="g"><moduleAttributes><number name="xmin">-10</number></moduleAttributes><p>[$xmin]</p></module><module copy="$g" xmin="$xmin"/><p>$xmin</p></section>
    <section><setup><sequence name="xmin" from="-3" to="-3"/></setup><module name="g"><moduleAttributes><number name="xmin">-10</number></moduleAttributes><p>[$xmin]</p></module><module copy="$g" xmin="$xmin"/><p>$xmin</p></section>
    <section><setup><list type="math" name="xmin">-3</list></setup><module name="g"><moduleAttributes><number name="xmin">-10</number></moduleAttributes><p>[$xmin]</p></module><module copy="$g" xmin="$xmin"/><p>$xmin</p></section>
expect:
    shows: "[-10] [＿] ⟦⟧ ⟦⟧ [-10] [＿] ⟦⟧ ⟦⟧ [-10] [＿] ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $xmin, code: doenet-e0105 }
        - { level: error, marks: $xmin, code: doenet-e0105 }
        - { level: error, marks: $xmin, code: doenet-e0105 }
        - { level: error, marks: $xmin, code: doenet-e0105 }
        - { level: error, marks: $xmin, code: doenet-e0105 }
        - { level: error, marks: $xmin, code: doenet-e0105 }
```

### NAMES-1.6: content from another document is sealed

**Rule.** Names inside content loaded with `copy="doenet:…"` are invisible to the document, and the
document's names are invisible to it. Reach in by naming each document's root in turn,
`$s.s1.s2.p3`; each part of the path crosses at most one document's edge. A local name beats an
external one.

**Why.** Shared content is a scope of its own: pasting it in must not change what either side's
references mean.

**Related.** NAMES-1.5, COPIES-1.2.

**Status.** Holds.

---

## Cycles

### NAMES-1.7: a reference that reads itself is an error there, and the rest renders

**Rule.** A reference that, through what it reads, comes back to itself is a cycle: an error at
each reference on it, decided at load over every branch and variant, and the rest of the document
renders (DIAGNOSTICS-2.5). What a reference reads:
- a component's value reads its content, and a container reads its children;
- a property reads what it is made from, and an input reads its starting value (`prefill`,
  `bindValueTo`);
- an index into a list reads the entry it names, and the entries before it that decide its place,
  so an entry may read an earlier entry of its own list;
- a section's number reads what decides how many sections come before it.

A point's own label is not its content: a reference to the point there shows the point's value.
Inside a child the label doesn't take, such as a `<section>`, it is an error; whether as a cycle or
as another error is not specified. A reference inside one branch reads only that branch's names.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">$m+1</math><p>a</p>` | an error at `$m` (`e0005`), and `a` shows |
| `<math name="z" extend="$z"/><p>a</p>` | an error at the tag |
| `<number name="n">$n.value</number><p>a</p>` | an error at `$n.value` |
| `<list name="L"><number>3</number><number>$L[1]+1</number></list>` | shows `3, 4` |
| `<list name="L"><number>$L[2]</number><number>$L[1]</number></list><p>a</p>` | an error at `$L[2]` and at `$L[1]` |
| `<graph><point name="P">(1,2)<label>$P</label></point></graph><p>$P</p>` | shows `[graph] (1, 2)` |
| `<repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence><section name="s"/>` | an error at `$s.sectionNumber` |
| `<module name="g" xmin="$p"><moduleAttributes><number name="xmin">1</number></moduleAttributes><number name="p">$xmin</number></module><p>a</p>` | an error at `$p` |
| `<module name="g"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><module copy="$g" name="m4" xmin="$m4.xmin"/><p>a</p>` | an error at `$m4.xmin` |

**Exceptions.** Which component a cycle the load can't find is blamed on, and how it is reported:
DIAGNOSTICS-2.5. A choice reading another: CHOICES-2.7.

**Why.** A cycle has no value to show; finding it at load, at the references the author wrote,
keeps one mistake from stopping the document.

**Related.** DIAGNOSTICS-2.5, NAMES-1.5, CHOICES-2.7, LISTS-1.2.

**Status.** Known violations: #3071 (a cycle that appears only after an update, or a sixth
independent one at load, stops the document), #2854 (`disabled` and `styleNumber` cycles report one
of two; an index into an extend of a `<module>`, and a copy of a `<callAction>` with its label, run
away), #2699 (a property reference leading back to a list is found only as the document runs),
#3233 (`xmin="$m4.xmin"` on a copy of a module stops the document).

**Cases.**

```yaml case
name: a module attribute reading itself through another component is a cycle, and the rest renders
doenetML: <module name="g" xmin="$p"><moduleAttributes><number name="xmin">1</number></moduleAttributes><number name="p">$xmin</number></module><p>a</p>
expect:
    diagnostics:
        - { level: error, marks: $p, code: doenet-e0005 }
```

```yaml case
name: an attribute on a copy of a module reading the copy's own attribute is a cycle, and the rest renders
doenetML: <module name="g"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><module copy="$g" name="m4" xmin="$m4.xmin"/><p>a</p>
expect:
    diagnostics:
        - { level: error, marks: $m4.xmin, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#3233"
        reason: "a circular dependency stops the document"
        fails:
            - "does not load: Error: Circular dependency involving these"
```

```yaml case
name: a math reading itself is an error there, and the rest renders
doenetML: <math name="m">$m+1</math><p>a</p>
expect:
    diagnostics:
        - { level: error, marks: $m, code: doenet-e0005 }
```

```yaml case
name: an extend of itself
doenetML: <math name="z" extend="$z"/><p>a</p>
expect:
    diagnostics:
        - { level: error, marks: <math name="z" extend="$z"/>, code: doenet-e0005 }
```

```yaml case
name: a property made from itself
doenetML: <number name="n">$n.value</number><p>a</p>
expect:
    diagnostics:
        - { level: error, marks: $n.value, code: doenet-e0005 }
```

```yaml case
name: a list entry may read an earlier entry of its own list
doenetML: <list name="L"><number>3</number><number>$L[1]+1</number></list>
expect: { shows: "3, 4" }
```

```yaml case
name: two list entries reading each other are a cycle
doenetML: <list name="L"><number>$L[2]</number><number>$L[1]</number></list><p>a</p>
expect:
    diagnostics:
        - { level: error, marks: "$L[2]", code: doenet-e0005 }
        - { level: error, marks: "$L[1]", code: doenet-e0005 }
```

```yaml case
name: a point's label may show the point
doenetML: <graph><point name="P">(1,2)<label>$P</label></point></graph><p>$P</p>
expect: { shows: "[graph] (1, 2)" }
```

```yaml case
name: a section number that decides what makes sections is a cycle
doenetML: <repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence><section name="s"/>
expect:
    diagnostics:
        - { level: error, marks: $s.sectionNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a section number, a text, given whole to a number is not converted, so the repeat is refused"
        fails:
            - 'after the load: no error at "$s.sectionNumber"'
            - "after the load: unexpected error cells-value-does-not-fit"
```

```yaml case
name: a reference to a point inside an m or a math in its own label shows the point
doenetML: |
    <graph>
      <point name="viaM">(2,3)<label><m>$viaM</m></label></point>
      <point name="viaMath">(2,3)<label><math>$viaMath</math></label></point>
      <point name="ref">(2,3)<label>$ref.coords</label></point>
    </graph>
expect:
    renders:
        viaM: { label: "\\(\\left( 2, 3 \\right)\\)" }
        viaMath: { label: "\\(\\left( 2, 3 \\right)\\)" }
        ref: { label: "\\(\\left( 2, 3 \\right)\\)" }
expectedFailures:
    cells:
        ref: "#3320, #3372"
        reason: "a label with the point in an <m> is empty, and a label written from coords shows (2, 3) as text, not as math"
        fails:
            - "after the load: renders viaM: label"
```

```yaml case
name: a reference to a point inside a boolean, a number or a point in its own label is no cycle; the boolean warns, as for any point
doenetML: |
    <graph>
      <point name="viaBoolean">(2,3)<label><boolean>$viaBoolean</boolean></label></point>
      <point name="viaNumber">(2,3)<label><number>$viaNumber</number></label></point>
      <point name="viaInnerPoint">(2,3)<label><point>$viaInnerPoint</point></label></point>
    </graph>
expect:
    renders:
        viaBoolean: { coords: [2, 3] }
        viaNumber: { coords: [2, 3] }
        viaInnerPoint: { coords: [2, 3] }
    diagnostics:
        - { level: warning, marks: $viaBoolean }
expectedFailures:
    cells:
        ref: "#3372"
        reason: "a point read inside a number in a label is an arity error"
        fails:
            - 'after the load: unexpected error cells-arity-mismatch at "<number>$viaNumber</number>"'
```

```yaml case
name: a reference to a point inside a section in its own label is an error
doenetML: <point name="a">(2,3)<label><section>$a</section></label></point><p>b</p>
expect:
    # NAMES-1.7 leaves which error open, and so where it is marked. A `diagnostics` check
    # names its marks, so this one names where today's error, a cycle, is: at `$a`. That
    # place is incidental; another error the principle allows, such as one at the
    # `<section>` a `<label>` doesn't take, would satisfy it too, and this check would change.
    diagnostics:
        - { level: error, marks: $a }
expectedFailures:
    cells:
        ref: "#3334"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "$a"'
```


```yaml case
name: a sequence's exclude that reads its own entry is an error at the reference
doenetML: <p><sequence name="a" hide from="1" to="5" exclude="$a[1]"/></p><p>x</p>
expect:
    shows: "⟦e0005⟧ x"
    diagnostics:
        - { level: error, marks: "$a[1]", code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "ADR 0021, #3075"
        reason: "the error is marked at the sequence, not at $a[1]"
        fails:
            - 'after the load: no error at "$a[1]"'
            - 'after the load: unexpected error doenet-e0005 at "<sequence name=\"a\" hide'
```

```yaml case
name: a selection's parameters that read its own picks are an error at each reference
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p>a<selectFromSequence name="s" numToSelect="2" exclude="$s[2]" to="$s[1]"/>b</p><p>c</p>
expect:
    shows: "a⟦⟧b c"
    diagnostics:
        - { level: error, marks: "$s[2]", code: doenet-e0005 }
        - { level: error, marks: "$s[1]", code: doenet-e0005 }
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through the condition of a case before a section
principle: DIAGNOSTICS-2.5
doenetML: |
    <conditionalContent condition="$s.sectionNumber = 2"><section/></conditionalContent>
    <section name="s"><p name="p">hi</p></section>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: error, marks: $s.sectionNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#4346"
        reason: "the error is at the section, which is not shown"
        fails:
            - "after the load: showsOf p:"
            - 'after the load: no error at "$s.sectionNumber"'
            - 'after the load: unexpected error doenet-e0005 at "<section name=\"s\"'
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a selection's count, in a group in a div
principle: DIAGNOSTICS-2.5
doenetML: |
    <div><group><select numToSelect="$s.sectionNumber"><option><section/></option><option><p/></option></select></group></div>
    <div><section name="s"><p name="p">hi</p></section></div>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: info, marks: '<select numToSelect="$s.sectionNumber"><option><section/></option><option><p/></option></select>', code: doenet-i0023 }
        - { level: error, marks: $s.sectionNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#4346"
        reason: "the selection is refused for a count that is not fixed at load"
        fails:
            - 'after the load: no info at "<select numToSelect=\"$s.sectionNumber\"><option><section/></option><option><p/></option></select>"'
            - 'after the load: no error at "$s.sectionNumber"'
            - "after the load: unexpected error cells-value-does-not-fit at \"<select numToSelect=\\\"$s.sectionNumber\\\"><option><section/"
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a subsection's number, which holds its section's
principle: DIAGNOSTICS-2.5
doenetML: |
    <conditionalContent condition="$sub.sectionNumber = 1.1"><section/></conditionalContent>
    <section name="s" includeAutoNumber><section name="sub" includeParentNumber><p name="p">hi</p></section></section>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: error, marks: $sub.sectionNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#4346"
        reason: "the error is at the section, which is not shown"
        fails:
            - "after the load: showsOf p:"
            - 'after the load: no error at "$sub.sectionNumber"'
            - 'after the load: unexpected error doenet-e0005 at "<section name=\"s\"'
            - 'after the load: unexpected error doenet-w0104 at ""'
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a repeat whose value is a section
principle: DIAGNOSTICS-2.5
doenetML: |
    <section/><repeat for="$a" valueName="v"><repeatForSequence to="$s.sectionNumber">$v</repeatForSequence></repeat><section name="a"/>
    <section name="s"><p name="p">hi</p></section>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: error, marks: $s.sectionNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#4346"
        reason: "a repeat over a section is refused"
        fails:
            - 'after the load: no error at "$s.sectionNumber"'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$a\" valueName=\"v\">'
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a group written after the section and shown before it
principle: DIAGNOSTICS-2.5
doenetML: |
    $g<section name="s"><p name="p">hi</p></section><group name="g"><conditionalContent condition="$s.sectionNumber = 2"><section/></conditionalContent></group>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: error, marks: $s.sectionNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#3015, #4346"
        reason: "a reference to a group is refused"
        fails:
            - 'after the load: no error at "$s.sectionNumber"'
            - "after the load: showsOf p: it does not resolve (notFound)"
            - "after the load: unexpected error doenet-e0005 at \"<section name=\\\"s\\\"><p name=\\\"p\\\">hi</p></section>\""
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a section's title, made from its number
principle: DIAGNOSTICS-2.5
doenetML: |
    <conditionalContent condition="$s.title = 'Section 1'"><section/></conditionalContent>
    <section name="s"><p name="p">hi</p></section>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: error, marks: $s.title, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#4346"
        reason: "the condition is refused, and the error is at the section, which is not shown"
        fails:
            - "after the load: showsOf p:"
            - 'after the load: no error at "$s.title"'
            - 'after the load: unexpected error cells-bad-math at "<conditionalContent condition=\"$s.title = ''Section 1''\">'
            - 'after the load: unexpected error doenet-e0005 at "<section name=\"s\"'
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a collect of what is made after the section
principle: DIAGNOSTICS-2.5
doenetML: |
    <collect from="$r" componentType="section"/>
    <section name="s"><p name="p">hi</p></section><repeatForSequence name="r" to="$s.sectionNumber"><section/></repeatForSequence>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: error, marks: $s.sectionNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#4346"
        reason: "a collect of sections is refused, and so is a repeat's count that is a section's number, a text"
        fails:
            - 'after the load: no error at "$s.sectionNumber"'
            - 'after the load: unexpected error cells-value-does-not-fit at "<repeatForSequence name=\"r\"'
            - "after the load: unexpected error cells-bad-collect-type at \"componentType=\\\"section\\\"\""
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a problem's number among problems
principle: DIAGNOSTICS-2.5
doenetML: |
    <problems><repeatForSequence to="$b.sectionNumber"><problem/></repeatForSequence><problem name="b"><p name="p">hi</p></problem></problems>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: error, marks: $b.sectionNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#4346"
        reason: "a repeat's count that is a problem's number, a text, is refused"
        fails:
            - 'after the load: no error at "$b.sectionNumber"'
            - 'after the load: unexpected error cells-value-does-not-fit at "<repeatForSequence to=\"$b.sectionNumber\">'
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a section's own number
principle: DIAGNOSTICS-2.5
doenetML: |
    <select numToSelect="$s.ownNumber"><option><section/></option><option><section/></option></select>
    <section name="s"><p name="p">hi</p></section>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: info, marks: '<select numToSelect="$s.ownNumber"><option><section/></option><option><section/></option></select>', code: doenet-i0023 }
        - { level: error, marks: $s.ownNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#4346"
        reason: "the selection is refused for a count that is not fixed at load"
        fails:
            - 'after the load: no info at "<select numToSelect=\"$s.ownNumber\"><option><section/></option><option><section/></option></select>"'
            - 'after the load: no error at "$s.ownNumber"'
            - 'after the load: unexpected error cells-choice-domain at "<select numToSelect=\"$s.ownNumber\">'
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a section's own number, twice
principle: DIAGNOSTICS-2.5
doenetML: |
    <repeat for="$s.ownNumber $s.ownNumber" valueName="v"><section/></repeat>
    <section name="s"><p name="p">hi</p></section>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: error, marks: $s.ownNumber, code: doenet-e0005 }
        - { level: error, marks: $s.ownNumber, code: doenet-e0005 }
expectedFailures:
    cells:
        ref: "#4346"
        reason: "a repeat over two references is refused"
        fails:
            - 'after the load: no error at "$s.ownNumber"'
```

```yaml case
name: an index that reads the number holding the reference is a cycle, an error at the reference and at the index
doenetML: |
    <setup><list name="l" type="number">1 2 3</list><group name="g"><number>1</number><number>2</number></group></setup>
    <p><number name="i">$l[$i]</number></p><p><number name="j">$g[$j]</number></p><p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: "$l[$i]" }
        - { level: error, marks: $i }
        - { level: error, marks: "$g[$j]" }
        - { level: error, marks: $j }
expectedFailures:
    cells:
        ref: "#3075"
        reason: "the cycle is one error, at the first number, and the index after a group of several is an error of its own"
        fails:
            - 'after the load: no error at "$l[$i]"'
            - 'after the load: no error at "$i"'
            - 'after the load: no error at "$j"'
            - 'after the load: unexpected error doenet-e0005 at "<number name=\"i\">$l[$i]</number>"'
```

---

## Tier 3

- **An entry of a property also has a name of its own today** (`$a.currentResponse2`,
  `$t.category1`, `$line.point1`). The cells core may not keep them. Docs, examples, messages and
  new tests use the index form (`$line.points[1]`).
- **The typed list tags** (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`,
  `<pointList>`, …), being phased out, have index behavior of their own: `$nl[2][1]` of an entry of
  a `<numberList>`, `<textList>` or `<booleanList>` is `w0100`, and past the end `$nl[4][1]` is
  `w0100` (the entry type decides) while `$ml[4][1]` of a `<mathList>` is silent; `$l.value[2]` of
  a `<mathList>` is `$l[2]`. Under `<list>`, LISTS-1.2 applies.
- **Root names and renderer ids.** A component's id follows where the DoenetML places it: an
  unnamed component in an iteration is `r:1:2`, and a pass-through gives the name its place
  gives it (`g:1`). The id is also the `rootName` an answer's `submitted` event reports.
- **Cost.** `$m[i]` of a `<math>` is a copy, one more component per reference.
- **How the JavaScript core resolves.** The Rust resolver (`resolve.rs`, `search_parents`) finds
  the first name; names that reach copied content (`copied_names`) are skipped there, so they are
  reached only through the copy's name; `Ref::Branches` merges a name every branch declares; and
  `IndexKind::of_node` (`index_resolutions.rs`) decides at load what an index after a group means.
  The worker finishes the path after composites expand (`refResolutionDependencies.ts`,
  `referenceContentOf` in `indexInstances.ts`). The load's cycle check is
  `utils/dast/referenceCycles.ts`, with tables of what each tag reads (`PROPERTIES_READ`,
  `INPUTS`, `MADE_FROM_ATTRIBUTES`, `CONTENT_FROM_CHILDREN`, `branchReads`). The arguments of a
  function reference that names nothing are kept in a `<setup>` (`ref_expand.rs`), which takes a
  position among its parent's children, so a stateful sibling after it gets a new `stateId`, and a
  choice in them counts toward the document's variants.
- **Migration.** The `v07-to-v08` converter (#2457) rewrites what changed meaning: `[1]` after a
  group or instance holding one component is dropped (`$s[1][1]` → `$s[1]`), nested repeats take
  one index per level (`$a[2][1][3]` → `$a[2][3]`), and an index after an alias of an array's entry
  goes on the array (`$P.x[2]` → `$P.xs[2]`). A v0.6 document holding a cycle in a case not shown
  keeps its `<copy>` tags.
- **Wrong-case names** are applied before anything reads them (`@doenet/parser/attribute-name-case`,
  with a backstop in the core). An all-lowercase compound is listed by a test, so a new one fails
  it.
- **A section whose title is on a cycle** shows its default title.
- **Diagnostic codes** today: `e0002` (unknown tag), `e0104`–`e0106` (no referent, ambiguous, no
  such property), `w0197` (another case, for one release), `w0100` (an index into what has no
  entries), `w0180` (an index into a container), `w0181` (past the end of what a tag picks),
  `w0182` (`$ss[1]`), `w0188` and `w0191` (an index after a wrapper), `e0055` (a module attribute
  naming itself), `e0005` (a cycle).

## Coverage gaps

- NAMES-1.6 is not a case: the runner loads no URI. `T/copying/external_references.test.ts` checks
  it.
