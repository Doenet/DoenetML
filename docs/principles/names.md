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
`sortByProp=" x "` isn't trimmed), #5343 (the cells core: the error for a tag or a
property in another case suggests no name), #5344 (the cells core: some names in another case are
read with no warning, or taken for another name).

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
```

```yaml case
name: a tag that names no component, written with extend or copy in a graph, is an error in its place, and the rest is made
doenetML: |
    <graph><point name="p">(3,4)</point></graph>
    <graph><invalidName extend="$p"/><anotherInvalidName copy="$p"/></graph><p name="q">$p</p>
expect:
    shows: "[graph: point] [graph:] ⟦e0002⟧⟦e0002⟧ (3, 4)"
    diagnostics:
        - { level: error, marks: '<invalidName extend="$p"/>', code: doenet-e0002 }
        - { level: error, marks: '<anotherInvalidName copy="$p"/>', code: doenet-e0002 }
```

```yaml case
name: a NAME beside a name is another attribute, one the tag doesn't have, an error at it that suggests name, and the tag keeps its name
principle: DIAGNOSTICS-2.8
doenetML: <p name="a" NAME="b">Hello</p><p name="q">$a.text</p>
expect:
    showsOf: [{ name: a, shows: Hello }, { name: q, shows: Hello }]
    diagnostics:
        - { level: error, marks: NAME="b", quotes: [NAME, name], code: doenet-e0004 }
expectedFailures:
    cells:
        ref: "#5094"
        reason: "the error is at name=\"a\""
        fails:
            - 'after the load: no error at "NAME=\"b\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "name=\"a\""'
```

```yaml case
name: a tag in another case written with copy, extend or copyWithState, and a typed list tag, are unknown tags, each with a suggestion
doenetML: |
    <math name="m">x</math><list name="l">1 2</list><p name="p"><Math name="a" copy="$m"/> <maTh copyWithState="$m"/> a</p><p name="q"><mathlist/> <PointList/> <numberlist extend="$l"/> b</p><p name="r">[$a]</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧ ⟦⟧ a" }, { name: q, shows: "⟦⟧ ⟦⟧ ⟦⟧ b" }, { name: r, shows: "[＿]" }]
    diagnostics:
        - { level: error, marks: '<Math name="a" copy="$m"/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<maTh copyWithState="$m"/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<mathlist/>', quotes: ['`<list type="math">`'] }
        - { level: error, marks: '<PointList/>', quotes: ['`<list type="point">`'] }
        - { level: error, marks: '<numberlist extend="$l"/>', quotes: ["`<list>`"] }
expectedFailures:
    cells:
        ref: "#5343"
        reason: "the errors suggest no name"
        fails:
            - 'after the load: no error at "<Math name=\"a\" copy=\"$m\"/>"'
            - 'after the load: no error at "<maTh copyWithState=\"$m\"/>"'
            - 'after the load: no error at "<mathlist/>"'
            - 'after the load: no error at "<PointList/>"'
            - 'after the load: no error at "<numberlist extend=\"$l\"/>"'
            - 'after the load: unexpected error doenet-e0002 at "<Math name=\"a\" copy=\"$m\"/>"'
            - 'after the load: unexpected error doenet-e0002 at "<maTh copyWithState=\"$m\"/>"'
            - 'after the load: unexpected error doenet-e0002 at "<mathlist/>"'
            - 'after the load: unexpected error doenet-e0002 at "<PointList/>"'
            - 'after the load: unexpected error doenet-e0002 at "<numberlist extend=\"$l\"/>"'
```

```yaml case
name: a Label in another case in an answer is an unknown tag, not the answer's label nor an award
doenetML: |
    <setup><label name="l">hi</label></setup><p><answer><Label copy="$l"/><award><math>x</math></award></answer></p>
expect:
    accessibility: [{ level: 1, marks: "<answer" }]
    diagnostics:
        - { level: error, marks: '<Label copy="$l"/>' }
```

```yaml case
name: a tag that is no component is the same error written alone, or with extend or copy
doenetML: |
    <math name="m">x</math><p name="p"><foo/> <foo extend="$m"/> <foo copy="$m"/> <foo Extend="$m"/> a</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ a" }]
    diagnostics:
        - { level: error, marks: '<foo/>', quotes: ["`<foo>`"] }
        - { level: error, marks: '<foo extend="$m"/>', quotes: ["`<foo>`"] }
        - { level: error, marks: '<foo copy="$m"/>', quotes: ["`<foo>`"] }
        - { level: error, marks: '<foo Extend="$m"/>', quotes: ["`<foo>`"] }
expectedFailures:
    cells:
        ref: "#5344"
        reason: "a warning at `Extend`, beside the unknown tag's error"
        fails:
            - 'after the load: unexpected warning doenet-w0197 at "Extend=\"$m\""'
```

```yaml case
name: a name, a link, a repeat's names and a condition in another case are applied, with a warning at each
doenetML: |
    <math Name="m">x+x</math><p name="p"><math Extend="$m" Simplify/> <math COPY="$m"/> <math CopyWithState="$m"/></p><p name="q"><repeat For="1 2" ValueName="v" IndexName="i">$v+$i</repeat></p><p name="r"><conditionalContent Condition="true">yes</conditionalContent></p><division type="section" Name="s"><title>T</title></division><p name="t">$s.title</p>
expect:
    showsOf: [{ name: p, shows: "2x x+x x+x" }, { name: q, shows: "1+1, 2+2" }, { name: r, shows: "yes" }, { name: t, shows: "T" }]
    diagnostics:
        - { level: warning, marks: 'Name="m"', quotes: ["`name`"] }
        - { level: warning, marks: 'Extend="$m"', quotes: ["`extend`"] }
        - { level: warning, marks: 'Simplify', quotes: ["`simplify`"] }
        - { level: warning, marks: 'COPY="$m"', quotes: ["`copy`"] }
        - { level: warning, marks: 'CopyWithState="$m"', quotes: ["`copyWithState`"] }
        - { level: warning, marks: 'For="1 2"', quotes: ["`for`"] }
        - { level: warning, marks: 'ValueName="v"', quotes: ["`valueName`"] }
        - { level: warning, marks: 'IndexName="i"', quotes: ["`indexName`"] }
        - { level: warning, marks: 'Condition="true"', quotes: ["`condition`"] }
        - { level: warning, marks: 'Name="s"', quotes: ["`name`"] }
```

```yaml case
name: attributes of a graph, an input, a select, a text and the document in another case are applied, with a warning at each that quotes both spellings
doenetML: |
    <document Name="d"><graph name="g" XMAX="7"/><mathInput Prefill="3"/><p name="q"><select NumToSelect="2" withReplacement><option><text>a</text></option></select></p><p name="r"><text Hide>a</text>b</p><p name="p">$g.xMax</p></document>
expect:
    shows: "[graph] [3] a, a b 7"
    diagnostics:
        - { level: warning, marks: 'Name="d"', quotes: ["`Name`", "`name`"] }
        - { level: warning, marks: 'XMAX="7"', quotes: ["`XMAX`", "`xMax`"] }
        - { level: warning, marks: 'Prefill="3"', quotes: ["`Prefill`", "`prefill`"] }
        - { level: warning, marks: 'NumToSelect="2"', quotes: ["`NumToSelect`", "`numToSelect`"] }
        - { level: warning, marks: 'Hide', quotes: ["`Hide`", "`hide`"] }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: one attribute written in two cases is an error at the one in another case, whichever comes first, and that one isn't read
doenetML: |
    <graph name="g" xMin="1" xmin="-3"/><graph name="h" xmin="-3" xMin="1"/><math name="m">x</math><p name="p">$g.xMin $h.xMin <math copy="$m" Copy="$g.xMin"/></p>
expect:
    showsOf: [{ name: p, shows: "1 1 x" }]
    diagnostics:
        - { level: error, marks: 'xmin="-3"', quotes: ["xMin"] }
        - { level: error, marks: 'xmin="-3"', quotes: ["xMin"] }
        - { level: error, marks: 'Copy="$g.xMin"', quotes: ["copy"] }
expectedFailures:
    cells:
        ref: "#5344, #5094"
        reason: "the value in another case is read where it comes first, the error is at the one that is read and names the other, and a copy written twice is an error at the whole tag"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "xmin=\"-3\""'
            - 'after the load: no error at "Copy=\"$g.xMin\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "xMin=\"1\""'
            - 'after the load: unexpected error cells-banned at "<math copy=\"$m\" Copy=\"$g.xMin\"/>"'
```

```yaml case
name: a property in another case after a point, a graph, a repeat and a tag made from it names nothing, with a suggestion, and in its own case is read
doenetML: |
    <graph name="g"><point name="P">(1,2)</point></graph><setup><repeat name="r" for="1 2"><text>a</text></repeat><group name="h"><repeat for="1 2"><text>a</text></repeat></group></setup><p name="p">$P.X, $g.Fixed, $r.numitems, <math extend="$P.X"/></p><p name="s">$h.numitems, $h.numItems</p><p name="q">$P.x, $g.fixed, $r.numItems, <math extend="$P.x"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧, ⟦⟧, ⟦⟧, ＿ ⟦⟧" }, { name: q, shows: "1, false, 2, 1" }, { name: s, shows: "⟦⟧, 2" }]
    diagnostics:
        - { level: error, marks: $P.X, quotes: ["`$P.x`"] }
        - { level: error, marks: $g.Fixed, quotes: ["`$g.fixed`"] }
        - { level: error, marks: $r.numitems, quotes: ["`$r.numItems`"] }
        - { level: error, marks: $h.numitems }
        - { level: error, marks: $P.X, quotes: ["`$P.x`"] }
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "a warning, with no box, after the repeat and the group holding one, and the error of the tag made from it is at the tag"
        fails:
            - 'after the load: p shows'
            - 'after the load: s shows'
            - 'after the load: no error at "$h.numitems"'
            - 'after the load: unexpected warning doenet-w0104 at "$h.numitems"'
            - 'after the load: no error at "$r.numitems"'
            - 'after the load: no error at "$P.X"'
            - 'after the load: unexpected error doenet-e0106 at "<math extend=\"$P.X\"/>"'
            - 'after the load: unexpected warning doenet-w0104 at "$r.numitems"'
    cells:
        ref: "#5343"
        reason: "the errors suggest no name"
        fails:
            - 'after the load: no error at "$P.X"'
            - 'after the load: no error at "$g.Fixed"'
            - 'after the load: unexpected error doenet-e0106 at "$P.X"'
            - 'after the load: unexpected error doenet-e0106 at "$g.Fixed"'
```

```yaml case
name: a module that declares one name in two cases takes each as written, and an extend can't be given a declared attribute in another case
doenetML: |
    <setup><module name="mod"><moduleAttributes><math name="a">1</math><math name="A">2</math></moduleAttributes><math name="q">$a</math><math name="r">$A</math></module><module name="one"><moduleAttributes><math name="b">1</math></moduleAttributes><math name="qq">$b</math></module></setup>
    <p name="p"><module copy="$mod" A="5" name="m2"/></p><p name="out"><module extend="$one" B="5"/></p>
expect:
    showsOf: [{ name: p, shows: "15" }, { name: out, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: '<module extend="$one" B="5"/>' }
expectedFailures:
    cells:
        ref: "#5344, #4991"
        reason: "`A` sets `a`, with a warning, and the extend's attribute is one the module doesn't have, with the content beside it"
        fails:
            - 'after the load: p shows'
            - 'after the load: out shows'
            - 'after the load: no error at "<module extend=\"$one\" B=\"5\"/>"'
            - 'after the load: unexpected warning doenet-w0197 at "A=\"5\""'
            - 'after the load: unexpected error doenet-e0004 at "B=\"5\""'
```

```yaml case
name: a module's own attributes in another case are applied, with a warning at each
doenetML: |
    <setup><module name="mod"><moduleAttributes><math name="a">1</math></moduleAttributes><math name="q">$a</math></module></setup>
    <p name="p"><module Copy="$mod" a="5" Name="m2"/>, $m2.q, <module copy="$mod" Hide/>b</p>
expect:
    showsOf: [{ name: p, shows: "5, 5, b" }]
    diagnostics:
        - { level: warning, marks: 'Copy="$mod"', quotes: ["`copy`"] }
        - { level: warning, marks: 'Name="m2"', quotes: ["`name`"] }
        - { level: warning, marks: 'Hide', quotes: ["`hide`"] }
```

```yaml case
name: an attribute a collect passes on, in another case, is applied, with a warning
doenetML: |
    <setup><group name="g"><math>1.2345</math></group></setup><p name="p"><collect componentType="Math" DisplayDigits="2" from="$g"/></p><p name="q">a<collect componentType="math" Hide from="$g"/></p>
expect:
    showsOf: [{ name: p, shows: "1.2" }, { name: q, shows: "a" }]
    diagnostics:
        - { level: warning, marks: 'componentType="Math"', quotes: ['componentType="math"'] }
        - { level: warning, marks: 'DisplayDigits="2"', quotes: ["`displayDigits`"] }
        - { level: warning, marks: 'Hide', quotes: ["`hide`"] }
expectedFailures:
    cells:
        ref: "#5344"
        reason: "applied, with no warning"
        fails:
            - 'after the load: no warning at "DisplayDigits=\"2\""'
            - 'after the load: no warning at "Hide"'
```

```yaml case
name: the bounds and the label of a subset of the reals input, in another case, are applied, with a warning at each
principle: NAMES-2.2
doenetML: |
    <subsetOfRealsInput name="s" xmin="-3" XMAX="7" xlabel="t"/><p name="p">$s.xMin, $s.xMax, $s.xLabel</p>
expect:
    showsOf: [{ name: p, shows: "-3, 7, t" }]
    diagnostics:
        - { level: warning, marks: 'xmin="-3"', quotes: ["`xMin`"] }
        - { level: warning, marks: 'XMAX="7"', quotes: ["`xMax`"] }
        - { level: warning, marks: 'xlabel="t"', quotes: ["`xLabel`"] }
expectedFailures:
    cells:
        ref: "#5344"
        reason: "the bounds are applied with no warning, and the label isn't read"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "xmin=\"-3\""'
            - 'after the load: no warning at "XMAX=\"7\""'
            - 'after the load: no warning at "xlabel=\"t\""'
            - 'after the load: unexpected error doenet-e0106 at "$s.xLabel"'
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

**Status.** Holds. Known violations: #5343 and #5344 (the cells core: the error for an all-lowercase
property suggests no name, and some are read).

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

```yaml case
name: camelCase attributes set what the tag's camelCase properties read, on tabulars, side by sides, graphical objects, constraints and functions
doenetML: |
    <graph><regularPolygon name="rp" numVertices="4" circumRadius="3"/><regularPolygon name="rq" numVertices="4" inRadius="2"/><pegboard name="pb" xOffset="0.5"/><slopeField name="sf" yOffset="0.5">x</slopeField><point><constrainToGrid name="c" zOffset="0.5"/></point><point><attractToGrid name="a" xThreshold="0.1" yThreshold="0.2" zThreshold="0.3" yOffset="0.4"/></point></graph>
    <tabular name="t" hAlign="end"><column name="co" hAlign="center"/><row name="r" vAlign="top"><cell name="ce" hAlign="start">a</cell></row></tabular><sideBySide name="s" vAligns="top bottom"><p>a</p><p>b</p></sideBySide><sideBySide name="s2" vAlign="bottom"><p>a</p><p>b</p></sideBySide>
    <setup><function name="f" xScale="4">x^2</function><derivative name="d" yScale="5">x^2</derivative><line name="l">y = 2x + 2</line><odeSystem name="o"><rightHandSide>x</rightHandSide></odeSystem></setup>
    <p name="p">$rp.circumRadius, $rq.inRadius, $pb.xOffset, $sf.yOffset, $c.zOffset, $a.xThreshold, $a.yThreshold, $a.zThreshold, $a.yOffset</p><p name="q">$t.hAlign, $co.hAlign, $r.vAlign, $ce.hAlign, $s.vAligns, $s2.vAligns</p><p name="u">$f.xScale, $d.yScale, $l.coeffVar1, $l.coeffVar2, $l.xIntercept, $l.yIntercept, $o.rightHandSide, $o.rightHandSides</p>
expect:
    showsOf: [{ name: p, shows: "3, 2, 0.5, 0.5, 0.5, 0.1, 0.2, 0.3, 0.4" }, { name: q, shows: "end, center, top, start, top, bottom, bottom, bottom" }, { name: u, shows: "4, 5, -2, 1, -1, 2, x, x" }]
```

```yaml case
name: an all-lowercase spelling of a compound attribute is applied, with a warning at each, for one release
doenetML: |
    <graph><regularPolygon name="rp" numVertices="4" circumradius="3"/><regularPolygon name="rq" numVertices="4" inradius="2"/><pegboard name="pb" xoffset="0.5"/><slopeField name="sf" yoffset="0.5">x</slopeField><point><constrainToGrid name="c" zoffset="0.5"/></point><point><attractToGrid name="a" xthreshold="0.1" ythreshold="0.2" zthreshold="0.3"/></point></graph>
    <tabular name="t" halign="end"><column name="co" halign="center"/><row name="r" valign="top"><cell name="ce" halign="start">a</cell></row></tabular><sideBySide name="s" valigns="top bottom"><p>a</p><p>b</p></sideBySide><sideBySide name="s2" valign="bottom"><p>a</p><p>b</p></sideBySide>
    <setup><function name="f" xscale="4">x^2</function><derivative name="d" yscale="5">x^2</derivative></setup>
    <p name="p">$rp.circumRadius, $rq.inRadius, $pb.xOffset, $sf.yOffset, $c.zOffset, $a.xThreshold, $a.yThreshold, $a.zThreshold</p><p name="q">$t.hAlign, $co.hAlign, $r.vAlign, $ce.hAlign, $s.vAligns, $s2.vAligns</p><p name="u">$f.xScale, $d.yScale</p>
expect:
    showsOf: [{ name: p, shows: "3, 2, 0.5, 0.5, 0.5, 0.1, 0.2, 0.3" }, { name: q, shows: "end, center, top, start, top, bottom, bottom, bottom" }, { name: u, shows: "4, 5" }]
    diagnostics:
        - { level: warning, marks: 'circumradius="3"', quotes: ["`circumRadius`"] }
        - { level: warning, marks: 'inradius="2"', quotes: ["`inRadius`"] }
        - { level: warning, marks: 'xoffset="0.5"', quotes: ["`xOffset`"] }
        - { level: warning, marks: 'yoffset="0.5"', quotes: ["`yOffset`"] }
        - { level: warning, marks: 'zoffset="0.5"', quotes: ["`zOffset`"] }
        - { level: warning, marks: 'xthreshold="0.1"', quotes: ["`xThreshold`"] }
        - { level: warning, marks: 'ythreshold="0.2"', quotes: ["`yThreshold`"] }
        - { level: warning, marks: 'zthreshold="0.3"', quotes: ["`zThreshold`"] }
        - { level: warning, marks: 'halign="end"', quotes: ["`hAlign`"] }
        - { level: warning, marks: 'halign="center"', quotes: ["`hAlign`"] }
        - { level: warning, marks: 'valign="top"', quotes: ["`vAlign`"] }
        - { level: warning, marks: 'halign="start"', quotes: ["`hAlign`"] }
        - { level: warning, marks: 'valigns="top bottom"', quotes: ["`vAligns`"] }
        - { level: warning, marks: 'valign="bottom"', quotes: ["`vAlign`"] }
        - { level: warning, marks: 'xscale="4"', quotes: ["`xScale`"] }
        - { level: warning, marks: 'yscale="5"', quotes: ["`yScale`"] }
```

```yaml case
name: an all-lowercase spelling of a compound property, or of an entry's name, is an error that suggests the camelCase one
doenetML: |
    <graph><regularPolygon name="rp" numVertices="4" circumRadius="3"/><pegboard name="pb"/><point><attractToGrid name="a"/></point></graph><tabular><row name="r"><cell name="ce">a</cell></row></tabular><sideBySide name="s"><p>a</p><p>b</p></sideBySide><setup><function name="f">x^2</function><line name="l">y = 2x + 1</line><odeSystem name="o"><rightHandSide>x</rightHandSide></odeSystem></setup>
    <p name="p">$rp.circumradius $rp.inradius $pb.xoffset $a.ythreshold $r.valign $ce.halign $s.valigns $s.valign2 $f.xscale $l.xintercept $l.coeffvar1 $o.righthandside $o.righthandside1 $o.RHS1</p><p name="q">$o.rightHandSides[1] $o.rhss[1]</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }, { name: q, shows: "x x" }]
    diagnostics:
        - { level: error, marks: $rp.circumradius, quotes: ["`$rp.circumRadius`"] }
        - { level: error, marks: $rp.inradius, quotes: ["`$rp.inRadius`"] }
        - { level: error, marks: $pb.xoffset, quotes: ["`$pb.xOffset`"] }
        - { level: error, marks: $a.ythreshold, quotes: ["`$a.yThreshold`"] }
        - { level: error, marks: $r.valign, quotes: ["`$r.vAlign`"] }
        - { level: error, marks: $ce.halign, quotes: ["`$ce.hAlign`"] }
        - { level: error, marks: $s.valigns, quotes: ["`$s.vAligns`"] }
        - { level: error, marks: $s.valign2, quotes: ["`$s.vAligns[2]`"] }
        - { level: error, marks: $f.xscale, quotes: ["`$f.xScale`"] }
        - { level: error, marks: $l.xintercept, quotes: ["`$l.xIntercept`"] }
        - { level: error, marks: $l.coeffvar1, quotes: ["`$l.coeffVar1`"] }
        - { level: error, marks: $o.righthandside, quotes: ["`$o.rightHandSide`"] }
        - { level: error, marks: $o.righthandside1, quotes: ["`$o.rightHandSides[1]`"] }
        - { level: error, marks: $o.RHS1, quotes: ["`$o.rhss[1]`"] }
expectedFailures:
    cells:
        ref: "#5343, #5344"
        reason: "the errors suggest no name, and three of the spellings are read"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$rp.circumradius"'
            - 'after the load: no error at "$rp.inradius"'
            - 'after the load: no error at "$pb.xoffset"'
            - 'after the load: no error at "$a.ythreshold"'
            - 'after the load: no error at "$r.valign"'
            - 'after the load: no error at "$ce.halign"'
            - 'after the load: no error at "$s.valigns"'
            - 'after the load: no error at "$s.valign2"'
            - 'after the load: no error at "$f.xscale"'
            - 'after the load: no error at "$l.xintercept"'
            - 'after the load: no error at "$l.coeffvar1"'
            - 'after the load: no error at "$o.righthandside"'
            - 'after the load: no error at "$o.righthandside1"'
            - 'after the load: no error at "$o.RHS1"'
            - 'after the load: unexpected error doenet-e0106 at "$pb.xoffset"'
            - 'after the load: unexpected error doenet-e0106 at "$a.ythreshold"'
            - 'after the load: unexpected error doenet-e0106 at "$r.valign"'
            - 'after the load: unexpected error doenet-e0106 at "$ce.halign"'
            - 'after the load: unexpected error doenet-e0106 at "$s.valigns"'
            - 'after the load: unexpected error doenet-e0106 at "$s.valign2"'
            - 'after the load: unexpected error doenet-e0106 at "$f.xscale"'
            - 'after the load: unexpected error doenet-e0106 at "$l.xintercept"'
            - 'after the load: unexpected error doenet-e0106 at "$o.righthandside"'
            - 'after the load: unexpected error doenet-e0106 at "$o.righthandside1"'
            - 'after the load: unexpected error doenet-e0106 at "$o.RHS1"'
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
- Only a name the author gave names a component. One made up from a tag and a number, `$_mrow1` for
  the first `<mrow>`, names nothing, and is an error as any unknown name is (DIAGNOSTICS-2.7): give
  the component a `name`.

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

**Status.** Known violations: #4816 (both cores: a name made up from a tag and a number, such as
`$_number1`, names a component).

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

```yaml case
name: a name made up from a tag and a number names nothing
principle: DIAGNOSTICS-2.7
doenetML: <number>1</number><p>$_number1</p>
expect:
    shows: "1 ⟦⟧"
    diagnostics: [{ level: error, marks: $_number1 }]
expectedFailures:
    js:
        ref: "#4816"
        reason: "a name made up from a tag and a number names the component"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$_number1"'
    cells:
        ref: "#4816"
        reason: "a name made up from a tag and a number names the component"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$_number1"'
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

```yaml case
name: hide naming its own tag's name reads a boolean of that name inside the tag, on a section and on a copy
doenetML: |
    <section name="S">o</section><booleanInput name="b"/>
    <section name="h" hide="$h">A <boolean name="h">$b</boolean></section>
    <section name="h2" copy="$S" hide="$h2">B <boolean name="h2">$b</boolean></section>
expect: { shows: "o [false] A false o B false" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "o [true]" }
```

```yaml case
name: hide naming its own tag's name, which another tag has too, reads what its own tag holds, on sections and on copies
doenetML: |
    <section name="S">o</section>
    <section name="a" hide="$a.h"><boolean name="h">true</boolean> A</section>
    <section name="a" hide="$a.h"><boolean name="h">false</boolean> B</section>
    <section name="b" copy="$S" hide="$b.h"><boolean name="h">true</boolean> C</section>
    <section name="b" copy="$S" hide="$b.h"><boolean name="h">false</boolean> D</section>
expect: { shows: "o false B o false D" }
expectedFailures:
    cells:
        ref: "#4914"
        reason: "the name is ambiguous there, an error at each, and nothing is hidden"
        fails:
            - 'after the load: shows'
            - "after the load: unexpected error doenet-e0105 at \"$a.h\""
            - "after the load: unexpected error doenet-e0105 at \"$b.h\""
```

```yaml case
name: a reference in a section or a copy finds a text of the section's name inside it first, then the section itself before another of its name
doenetML: |
    <section name="S">o</section>
    <section name="k"><text name="k">inner</text> $k;</section>
    <section name="k2" copy="$S"><text name="k2">inner</text> $k2;</section>
    <section name="m"><text name="v">first</text> $m.v;</section>
    <section name="m"><text name="v">second</text> $m.v;</section>
    <section name="n" copy="$S"><text name="v">first</text> $n.v;</section>
    <section name="n" copy="$S"><text name="v">second</text> $n.v;</section>
expect: { shows: "o inner inner; o inner inner; first first; second second; o first first; o second second;" }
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

A name after a dot, or an index in brackets, goes on a reference's path. The reference ends where
neither follows, and the rest is text: `$P.` is P then a period, and `$P.1` is P then `.1`.
Parentheses mark where a reference ends: `$(P.x)` is `$P.x`, and `$(P).x` is P then `.x`. They
hold a path alone: `$(P.)` isn't one, and is text as written, and `$(P.1)` names nothing, an error.
A tag in brackets right after `$(…)` is text too, with a warning that says to write the index inside
the parentheses.

`$$` is only for evaluating a function: `$$f(2)` (function.evaluate). `$$s` that isn't a function
being evaluated, with no arguments in parentheses after it (`$$s`, `$$s[1]`), is an error at the
reference, shown as an error box; it is never read as `$s`. So are `$$n(2)`, where `n` is a number or
anything else that isn't a function, and `$$$t`. `$$5`, and a `$` alone, are text: no name starts
with a digit. In `copy="$$s"` and `extend="$$s"` it
is an error at the reference too (DIAGNOSTICS-2.4).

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
| `<point name="P">(3,4)</point><p>$P.; $(P).x; $(P.x)</p>` | shows `(3, 4) (3, 4).; (3, 4).x; 3` |
| `<list name="pl"><point>(1,2)</point><point>(3,4)</point></list><p>$pl[2].coords[1]</p>` | shows `(1, 2), (3, 4) 3` |
| `<number name="n">5</number><p>$n[1]</p>` | an error at `$n[1]` |
| `<point name="P">(3,4)</point><p>$P.x[2]</p>` | an error at `$P.x[2]` |
| `<p name="q"><math>1</math><math>2</math></p><p>$q[1]</p>` | an error at `$q[1]`, saying to name the child |
| `<math name="s">x+1</math><p>$$s</p>` | shows `x + 1`, then an error box; an error at `$$s` |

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
action's target with an index after a property, an index then a property, a vector's value), #2854
(a property after a pick that may hold nothing is a silent blank), #3241 (a row of a matrix is a 1×n
matrix, not a vector), #4895 (a child whose name is also a property's isn't found by a bare
reference through an extend or a copy), #5117 (the JavaScript core reads `$$s` that evaluates
nothing as `$s`), #5118 (the cells core makes it a blank with no diagnostic, or an error that
doesn't quote it), #5252 and #5253 (`$$n(2)` of a number in the JavaScript core, and `$$$t` in both,
are read as something else, not an error).

**Cases.**

```yaml case
name: a path walks down through names
doenetML: <p name="p">a <math name="m">x</math></p><p>$p.m</p>
expect: { shows: a x x }
```

```yaml case
name: $$ before what isn't a function being evaluated is an error at the reference, not read as $
doenetML: |
    <math name="s">x+1</math><function name="f">x^2</function><text name="t">hi</text>
    <p name="a">$$s</p><p name="b">$$f</p><p name="c">$$t</p>
    <p name="g">$$f(3)</p>
expect:
    showsOf:
        - { name: a, shows: "⟦⟧" }
        - { name: b, shows: "⟦⟧" }
        - { name: c, shows: "⟦⟧" }
        - { name: g, shows: "9" }
    diagnostics:
        - { level: error, marks: $$s, quotes: [$$s] }
        - { level: error, marks: $$f, quotes: [$$f] }
        - { level: error, marks: $$t, quotes: [$$t] }
expectedFailures:
    js:
        ref: "#5117"
        reason: "each is read with one $ ($$s as $s), with no diagnostic"
        fails:
            - "after the load: a shows"
            - "after the load: b shows"
            - "after the load: c shows"
            - 'after the load: no error at "$$s" quoting ["$$s"]'
            - 'after the load: no error at "$$f" quoting ["$$f"]'
            - 'after the load: no error at "$$t" quoting ["$$t"]'
```

```yaml case
name: a function call left unclosed evaluates nothing, so its $$ is an error, and the closed call inside it is evaluated
doenetML: |
    <function name="f" variables="x">x^2</function>
    <function name="g" variables="a b">a+b</function>
    <p name="p">$$g($$f(<math>3</math>)</p>
    <p name="q">$$g($$f(<math>3</math>), 2)</p>
expect:
    showsOf:
        - { name: p, shows: "⟦⟧(9" }
        - { name: q, shows: "11" }
    diagnostics:
        - { level: error, marks: $$g, quotes: [$$g] }
expectedFailures:
    js:
        ref: "#5117"
        reason: "$$g is read as $g, with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$$g" quoting ["$$g"]'
```

```yaml case
name: an index is read live, and rounded
doenetML: <list name="l">10 20 30</list><mathInput name="i" prefill="1"/><p>$l[$i]</p>
expect: { shows: "10, 20, 30 [1] 10", diagnostics: [{ level: info, marks: '$l[$i]' }] }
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
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[$i]"'
```

```yaml case
name: an index that is an expression is read as a number as the document runs, and rounded
doenetML: <list name="l">10 20 30 40 50</list><mathInput name="s" prefill="0"/><p>$l[round($s+3)] $l[2*$s+1]</p>
expect: { shows: "10, 20, 30, 40, 50 [0] 30 10", diagnostics: [{ level: info, marks: '$l[round($s+3)]' }, { level: info, marks: '$l[2*$s+1]' }] }
steps:
    - do: typeMath
      name: s
      value: "1"
      expect: { shows: "10, 20, 30, 40, 50 [1] 40 30" }
    - do: typeMath
      name: s
      value: "0.6"
      expect: { shows: "10, 20, 30, 40, 50 [0.6] 40 20" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[round($s+3)]"'
            - 'no info at "$l[2*$s+1]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[round($s+3)]"'
            - 'no info at "$l[2*$s+1]"'
```

```yaml case
name: an index selects the entries of a value
doenetML: <point name="P">(3,4)</point><math name="m">((1,2),(3,4))</math><p>$P[2] $m[2][1]</p>
expect: { shows: "(3, 4) ((1,2),(3,4)) 4 3" }
```

```yaml case
name: an index on an input is an index on its value
doenetML: <mathInput name="mi" prefill="(5,6)"/><p>$mi[2] $mi.value[2]</p>
expect: { shows: "[(5, 6)] 6 6", diagnostics: [{ level: info, marks: '$mi[2]' }, { level: info, marks: '$mi.value[2]' }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'after the load: no info at "$mi[2]"'
            - 'after the load: no info at "$mi.value[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$mi[2]"'
            - 'after the load: no info at "$mi.value[2]"'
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
name: a child whose name is also a property's is what its name reaches, in the paragraph, its extend and its copy, bare as on a tag
doenetML: |
    <p name="a"><text name="hidden">one</text> <text name="fixed">two</text></p><p name="b" extend="$a"/><p name="c" copy="$a"/>
    <p name="q">$a.hidden $a.fixed|$b.hidden $b.fixed|$c.hidden $c.fixed</p>
    <p name="r"><text extend="$a.hidden"/>|<text extend="$b.hidden"/>|<text extend="$c.hidden"/></p>
expect: { showsOf: [{ name: q, shows: "one two|one two|one two" }, { name: r, shows: "one|one|one" }] }
expectedFailures:
    js:
        ref: "#4895"
        reason: "through an extend or a copy, a bare reference reads a child's name that is also a property's as naming nothing"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: a point extending the entry of a collect an input picks, and an extend of its graph, move the collected point the input picks
doenetML: |
    <mathInput name="n" prefill="1"/>
    <graph name="g1"><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
    <graph><collect name="col" componentType="point" from="$g1"/></graph>
    <graph name="g2"><point name="C" extend="$col[$n]"/></graph>
    <graph name="g3" extend="$g2"/>
    <p name="p"><group name="x"><math extend="$col[$n].x"/></group>|<group extend="$x"/></p>
expect: { showsOf: [{ name: p, shows: "1|1" }], renders: { g2.C: { coords: [1, 2] }, g3.C: { coords: [1, 2] } }, diagnostics: [{ level: info, marks: '<point name="C" extend="$col[$n]"/>' }, { level: info, marks: '<math extend="$col[$n].x"/>' }] }
steps:
    - { do: drag, name: g2.C, to: [9, -5], expect: { showsOf: [{ name: p, shows: "9|9" }], renders: { A: { coords: [9, -5] }, B: { coords: [3, 4] }, g3.C: { coords: [9, -5] } } } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "3|3" }], renders: { g2.C: { coords: [3, 4] }, g3.C: { coords: [3, 4] } } } }
    - { do: drag, name: g3.C, to: [0, 8], expect: { showsOf: [{ name: p, shows: "0|0" }], renders: { A: { coords: [9, -5] }, B: { coords: [0, 8] }, g2.C: { coords: [0, 8] } } } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "＿|＿" }], renders: { A: { coords: [9, -5] }, B: { coords: [0, 8] } } } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "9|9" }], renders: { g2.C: { coords: [9, -5] }, g3.C: { coords: [9, -5] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<point name=\"C\" extend=\"$col[$n]\"/>"'
            - 'no info at "<math extend=\"$col[$n].x\"/>"'
```

```yaml case
name: a coordinate of the entry of a collect an input picks is a blank while the input is empty, in a group and in its extend
doenetML: |
    <mathInput name="n"/>
    <graph name="g1"><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
    <setup><collect name="col" componentType="point" from="$g1"/></setup>
    <p name="p"><group name="x"><math extend="$col[$n].x"/></group>|<group extend="$x"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }], diagnostics: [{ level: info, marks: '<math extend="$col[$n].x"/>' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "3|3" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "<math extend=\"$col[$n].x\"/>"'
```

```yaml case
name: two indices from inputs, into a collect and into the coordinates of the point picked, are followed by a tag in a group and by the group's extend
doenetML: |
    <mathInput name="m" prefill="1"/><mathInput name="n" prefill="1"/>
    <graph name="g1"><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
    <setup><collect name="col" componentType="point" from="$g1"/></setup>
    <p name="p"><group name="x"><math extend="$col[$m].xs[$n]"/></group>|<group extend="$x"/></p>
expect: { showsOf: [{ name: p, shows: "1|1" }], diagnostics: [{ level: info, marks: '<math extend="$col[$m].xs[$n]"/>' }] }
steps:
    - { do: drag, name: A, to: [9, -5], expect: { showsOf: [{ name: p, shows: "9|9" }] } }
    - { do: typeMath, name: m, value: "2", expect: { showsOf: [{ name: p, shows: "3|3" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "4|4" }] } }
    - { do: drag, name: B, to: [0, 8], expect: { showsOf: [{ name: p, shows: "8|8" }] } }
    - { do: typeMath, name: m, value: "3", expect: { showsOf: [{ name: p, shows: "＿|＿" }] } }
    - { do: typeMath, name: m, value: "1", expect: { showsOf: [{ name: p, shows: "-5|-5" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "＿|＿" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "9|9" }] } }
    - { do: typeMath, name: n, value: "", expect: { showsOf: [{ name: p, shows: "＿|＿" }] } }
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "an index past a point's coordinates has no info; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<math extend=\"$col[$m].xs[$n]\"/>"'
```

```yaml case
name: two indices from inputs, into a collect and into a point's coordinates, are a blank until both inputs hold an index, and follow both again after one was past the end
doenetML: |
    <mathInput name="m"/><mathInput name="n"/>
    <graph name="g1"><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
    <setup><collect name="col" componentType="point" from="$g1"/></setup>
    <p name="p"><group name="x"><math extend="$col[$m].xs[$n]"/></group>|<group extend="$x"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }], diagnostics: [{ level: info, marks: '<math extend="$col[$m].xs[$n]"/>' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "＿|＿" }] } }
    - { do: drag, name: A, to: [9, -5], expect: { showsOf: [{ name: p, shows: "＿|＿" }] } }
    - { do: typeMath, name: m, value: "1", expect: { showsOf: [{ name: p, shows: "9|9" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "＿|＿" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "9|9" }] } }
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "an index past a point's coordinates has no info; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<math extend=\"$col[$m].xs[$n]\"/>"'
```

```yaml case
name: a reference ends where what follows can't go on its path, and parentheses mark where it ends
doenetML: |
    <point name="P">(2,3)</point>
    <p name="p">$P.|$P.1|$(P)|$(P).x|$(P).1|$(P.)|$(P.x)|$(P.xs[1])|$(P[2])</p>
    <p name="q">$(P.1)</p>
expect:
    showsOf: [{ name: p, shows: "(2, 3).|(2, 3).1|(2, 3)|(2, 3).x|(2, 3).1|$(P.)|2|2|3" }, { name: q, shows: "⟦⟧" }]
    diagnostics: [{ level: error, marks: "$(P.1)" }]
```

```yaml case
name: braces after a reference are text, and a path with braces in it is not one, so parentheses holding it are text
doenetML: |
    <graph><line name="l" through="(1.23456,2) (3,4)"/></graph>
    <p name="p">$l.points[1].x{displayDecimals="4"}|$l{displayDecimals="4"}.points[1].x|$l.points{asList="false"}|$(l.points[1].x{displayDecimals="4"})</p>
expect: { showsOf: [{ name: p, shows: '1.23{displayDecimals="4"}|0 = -2 x + 1.77 y - 1.06{displayDecimals="4"}.points[1].x|(1.23, 2), (3, 4){asList="false"}|$(l.points[1].x{displayDecimals="4"})'  }] }
```

```yaml case
name: three indices from inputs, into a collect of lines, a line's points and a point's coordinates, are followed by a reference and by a tag, and are a blank while one names nothing
doenetML: |
    <mathInput name="ln" prefill="1"/><mathInput name="pn" prefill="1"/><mathInput name="cn" prefill="1"/>
    <graph name="g"><line through="(1,2) (3,4)"/><line through="(5,7) (9,6)"/></graph>
    <setup><collect name="col" componentType="line" from="$g"/></setup>
    <p name="p">$col[$ln].points[$pn][$cn]|$col[$ln].points[$pn].xs[$cn]</p>
    <p name="q"><math extend="$col[$ln].points[$pn][$cn]"/>|<math extend="$col[$ln].points[$pn].xs[$cn]"/></p>
expect: { showsOf: [{ name: p, shows: "1|1" }, { name: q, shows: "1|1" }], diagnostics: [{ level: info, marks: '$col[$ln].points[$pn][$cn]' }, { level: info, marks: '$col[$ln].points[$pn].xs[$cn]' }, { level: info, marks: '<math extend="$col[$ln].points[$pn][$cn]"/>' }, { level: info, marks: '<math extend="$col[$ln].points[$pn].xs[$cn]"/>' }] }
steps:
    - { do: typeMath, name: ln, value: "", expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: q, shows: "＿|＿" }] } }
    - { do: typeMath, name: ln, value: "2", expect: { showsOf: [{ name: p, shows: "5|5" }, { name: q, shows: "5|5" }] } }
    - { do: typeMath, name: pn, value: "0", expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: q, shows: "＿|＿" }] } }
    - { do: typeMath, name: pn, value: "2", expect: { showsOf: [{ name: p, shows: "9|9" }, { name: q, shows: "9|9" }] } }
    - { do: typeMath, name: cn, value: "", expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: q, shows: "＿|＿" }] } }
    - { do: typeMath, name: cn, value: "2", expect: { showsOf: [{ name: p, shows: "6|6" }, { name: q, shows: "6|6" }] } }
expectedFailures:
    js:
        ref: "#2852, #3949"
        reason: "an empty index has a second info at a tag, and an info that the property isn't found stays after the index names something; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 5 (typeMath): unexpected info doenet-i0054 at "<math extend=\"$col[$ln].points[$pn][$cn]\"/>"'
            - 'no info at "$col[$ln].points[$pn][$cn]"'
            - 'no info at "$col[$ln].points[$pn].xs[$cn]"'
            - 'no info at "<math extend=\"$col[$ln].points[$pn][$cn]\"/>"'
            - 'no info at "<math extend=\"$col[$ln].points[$pn].xs[$cn]\"/>"'
```

```yaml case
name: names in the iteration an input picks, and a point and a coordinate of its line that inputs pick, follow the inputs and the iterations as they come and go
doenetML: |
    <mathInput name="n" prefill="2"/><mathInput name="tn" prefill="1"/><mathInput name="pn" prefill="1"/><mathInput name="cn" prefill="1"/>
    <repeatForSequence name="r" from="1" to="$n" valueName="v"><p><m>P=<point name="P">($v+1,$v+2)</point></m> and <m>Q=<point name="Q">($v+4,$v-1)</point></m>: <line name="l" through="$P $Q"/></p></repeatForSequence>
    <p name="p">$r[$tn].P|$r[$tn].Q|$r[$tn].l.points[$pn]|$r[$tn].l.points[$pn].xs[$cn]</p>
expect: { showsOf: [{ name: p, shows: "(2, 3)|(5, 0)|(2, 3)|2" }], diagnostics: [{ level: info, marks: '$r[$tn].P' }, { level: info, marks: '$r[$tn].Q' }, { level: info, marks: '$r[$tn].l.points[$pn]' }, { level: info, marks: '$r[$tn].l.points[$pn].xs[$cn]' }, { level: info, marks: 'to="$n"' }] }
steps:
    - { do: typeMath, name: tn, value: "2", expect: { showsOf: [{ name: p, shows: "(3, 4)|(6, 1)|(3, 4)|3" }] } }
    - { do: typeMath, name: tn, value: "3", expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿" }] } }
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "(4, 5)|(7, 2)|(4, 5)|4" }] } }
    - { do: typeMath, name: pn, value: "3", expect: { showsOf: [{ name: p, shows: "(4, 5)|(7, 2)|＿|＿" }] } }
    - { do: typeMath, name: pn, value: "2", expect: { showsOf: [{ name: p, shows: "(4, 5)|(7, 2)|(7, 2)|7" }] } }
    - { do: typeMath, name: cn, value: "3", expect: { showsOf: [{ name: p, shows: "(4, 5)|(7, 2)|(7, 2)|＿" }] } }
    - { do: typeMath, name: cn, value: "2", expect: { showsOf: [{ name: p, shows: "(4, 5)|(7, 2)|(7, 2)|2" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "(4, 5)|(7, 2)|(7, 2)|2" }, { name: n, shows: "[3]" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿" }] } }
    - { do: typeMath, name: tn, value: "1", expect: { showsOf: [{ name: p, shows: "(2, 3)|(5, 0)|(5, 0)|0" }] } }
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "an index past the end, decided by a value, has no info; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "$r[$tn].P"'
            - 'no info at "$r[$tn].Q"'
            - 'no info at "$r[$tn].l.points[$pn]"'
            - 'no info at "$r[$tn].l.points[$pn].xs[$cn]"'
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#4592, #3798"
        reason: "a point of the line in an iteration that isn't there is a point of two blanks; no info at load where a reader could cause it"
        fails:
            - 'after step 2 (typeMath): p shows'
            - 'after step 9 (typeMath): p shows'
            - 'no info at "to=\"$n\""'
```

```yaml case
name: a path walks through a group of several into each thing named in it, a property of one, and a name in its paragraph
doenetML: |
    <group name="g"><math name="ma">x</math> and <text name="te">hello</text> and <point name="po">(4,5)</point><line name="li" through="(10,9) (9,8)"/><p name="pa">A <math name="m">y</math> and a <text name="t">word</text>.</p></group>
    <p name="p">$g.ma|$g.te|$g.po|$g.po.x|$g.li|$g.li.points[1]|$g.li.points[2].y|$g.pa.m|$g.pa.t</p>
expect: { showsOf: [{ name: p, shows: "x|hello|(4, 5)|4|0 = x - y - 1|(10, 9)|8|y|word" }] }
```

```yaml case
name: a name with a hyphen is reached in parentheses; without them the reference ends at the hyphen
doenetML: |
    <math name="the-base">x</math>
    <p name="p">$(the-base)|<math>$(the-base)+y</math>|<math copy="$(the-base)">$(the-base) y</math>|<math extend="$(the-base)"/></p><p name="q">$the-base</p>
expect:
    showsOf: [{ name: p, shows: "x|x + y|x y|x" }, { name: q, shows: "⟦⟧-base" }]
    diagnostics: [{ level: error, marks: $the }]
```

```yaml case
name: an index after an iteration that is one reference to a sequence selects its term, bare and through an extend, as terms are added and all taken away
doenetML: |
    <mathInput name="n" prefill="1"/><setup><sequence name="s" length="$n"/></setup>
    <p><repeatForSequence name="r" length="1">$s</repeatForSequence></p><p name="v">$r[1][2]</p><p name="w" extend="$v"/>
expect: { showsOf: [{ name: v, shows: "＿" }, { name: w, shows: "＿" }], diagnostics: [{ level: info, marks: "$r[1][2]" }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: v, shows: "2" }, { name: w, shows: "2" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: v, shows: "＿" }, { name: w, shows: "＿" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: v, shows: "2" }, { name: w, shows: "2" }] } }
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "no info: an index past an end that can change is silent; no info at load where a reader could cause it"
        fails:
            - 'no info at "$r[1][2]"'
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#4642, #5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$r[1][2]"'
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a tag written between the brackets is the index, and isn't shown where it is written
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list><argMin name="am">$l</argMin><number name="w">300</number><number name="i">2</number></setup>
    <p name="a">$l[<number>2</number>]|$l[$i]|$l[<indexOf target="100">$l</indexOf>]</p>
    <p name="b">$l[<argMin>$l</argMin>]|$l[$am]</p>
    <p name="c">before $l[<indexOf target="200">$l</indexOf>] after|$l[<indexOf target="$w">$l</indexOf>]</p>
    <p name="d">$l[<!-- the second one --><number>2</number>]|$l[<indexOf target="200">
        $l
    </indexOf>]</p>
expect:
    showsOf:
        - { name: a, shows: "300|300|100" }
        - { name: b, shows: "50|50" }
        - { name: c, shows: "before 200 after|300" }
        - { name: d, shows: "300|200" }
```

```yaml case
name: a tag between the brackets made from a conditional is the index the case shown gives, through a reload
principle: REFERENCES-2.2
doenetML: |
    <booleanInput name="b"/><setup><list name="l" type="math">7 8</list><conditionalContent name="cc"><case condition="$b"><integer>1</integer></case><else><integer>2</integer></else></conditionalContent></setup>
    <p name="p">[$l[<integer extend="$cc"/>]]</p>
expect: { showsOf: [{ name: p, shows: "[8]" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[7]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[7]" }] } }
```

```yaml case
name: a tag between the brackets made from a conditional with no case shown is missing, with an info, and so is the entry, with no error
principle: [REFERENCES-1.1, VALUES-1.2]
doenetML: |
    <booleanInput name="b"/><setup><list name="l" type="math">1 2</list><conditionalContent name="cc"><case condition="$b"><integer>1</integer></case></conditionalContent></setup>
    <p name="p">[$l[<integer extend="$cc"/>]]</p>
expect: { showsOf: [{ name: p, shows: "[＿]" }], diagnostics: [{ level: info, marks: '<integer extend="$cc"/>' }, { level: info, marks: '$l[<integer extend="$cc"/>]' }] }
expectedFailures:
    cells:
        ref: "#4187"
        reason: "a tag between the brackets is refused as an index"
        fails:
            - 'after the load: no info at "$l[<integer extend=\"$cc\"/>]"'
```

```yaml case
name: a number the DoenetML fixes, written as a tag between the brackets, past the end is a blank and a warning
principle: [DIAGNOSTICS-2.2]
doenetML: |
    <setup><list name="l" type="number">10 20 30</list></setup>
    <p name="p">$l[<number>10</number>]|$l[<number>3</number>]</p>
expect:
    showsOf: [{ name: p, shows: "＿|30" }]
    diagnostics: [{ level: warning, marks: "$l[<number>10</number>]" }]
expectedFailures:
    js:
        ref: "#1499"
        reason: "no warning: an index past the end, decided by a value, is silent"
        fails:
            - 'after the load: no warning at "$l[<number>10</number>]"'
```

```yaml case
name: a number written between the brackets follows the input it holds, and an index past the end is a blank until the input names an entry
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup><mathInput name="i" prefill="10"/>
    <p name="p">$l[<number>$i</number>]</p>
expect:
    showsOf: [{ name: p, shows: "＿" }]
    diagnostics: [{ level: info, marks: "$l[<number>$i</number>]" }]
steps:
    - do: typeMath
      name: i
      value: "3"
      expect: { showsOf: [{ name: p, shows: "200" }] }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info where an input makes the index past the end"
        fails:
            - 'no info at "$l[<number>$i</number>]"'
    cells:
        ref: "#4187, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[<number>$i</number>]"'
```

```yaml case
name: an index into a repeat of functions, a number, a reference or a tag, chooses the function called
doenetML: |
    <setup><repeat name="fs" for="2 3" valueName="k"><function variables="x">x^$k</function></repeat><list name="powers" type="number">2 3</list><number name="i">2</number></setup>
    <p name="a">$$fs[1](3)|$$fs[2](3)|$$fs[$i](3)</p>
    <p name="b">$$fs[<number>2</number>](3)|$$fs[<indexOf target="3">$powers</indexOf>](3)</p>
expect:
    showsOf:
        - { name: a, shows: "9|27|27" }
        - { name: b, shows: "27|27" }
```

```yaml case
name: a path goes on past a tag between index brackets, to a property and an index of it
doenetML: |
    <setup><list name="pts" type="point">(1,2) (3,4)</list><number name="i">2</number><point name="pt">(1,2)</point></setup>
    <p>$pts[<number>2</number>].x|$pts[$i].x|$pts[<number>2</number>].xs[1]|$pt.xs[<number>2</number>]</p>
expect: { shows: "3|3|3|2" }
```

```yaml case
name: brackets that hold a closing tag with no opening tag are text after the reference, with one error at the closing tag
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup>
    <p>$l[<number>2</number> </badclose>]</p>
expect:
    shows: "100, 300, 200, 50[2 ⟦⟧]"
    diagnostics: [{ level: error, marks: "</badclose>", quotes: ["</badclose>"] }]
```

```yaml case
name: an index into one function is an error at the call, whether the index is a number, a reference or an expression, one or two
doenetML: |
    <setup><function name="f">x^2</function><number name="k">1</number></setup>
    <p name="a">$$f[1](3)</p>
    <p name="b">$$f[$k](3)</p>
    <p name="c">$$f[$k+0](3)</p>
    <p name="d">$$f[$k][1](3)</p>
    <p name="e">$$f(3)</p>
expect:
    showsOf:
        - { name: a, shows: "⟦⟧" }
        - { name: b, shows: "⟦⟧" }
        - { name: c, shows: "⟦⟧" }
        - { name: d, shows: "⟦⟧" }
        - { name: e, shows: "9" }
    diagnostics:
        - { level: error, marks: "$$f[1](3)" }
        - { level: error, marks: "$$f[$k](3)" }
        - { level: error, marks: "$$f[$k+0](3)" }
        - { level: error, marks: "$$f[$k][1](3)" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning and a blank, not an error"
        fails:
            - 'after the load: a shows'
            - 'after the load: b shows'
            - 'after the load: c shows'
            - 'after the load: d shows'
            - 'after the load: no error at "$$f[1](3)"'
            - 'after the load: no error at "$$f[$k](3)"'
            - 'after the load: no error at "$$f[$k+0](3)"'
            - 'after the load: no error at "$$f[$k][1](3)"'
            - 'after the load: unexpected warning doenet-w0180 at "$$f[1](3)"'
            - 'after the load: unexpected warning doenet-w0180 at "$$f[$k](3)"'
            - 'after the load: unexpected warning doenet-w0180 at "$$f[$k+0](3)"'
            - 'after the load: unexpected warning doenet-w0180 at "$$f[$k][1](3)"'
```

```yaml case
name: an index read from what a reader hasn't chosen yet is a blank, and the entry once the choice is made
doenetML: |
    <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
    <setup><list name="l" type="number">10 20 30</list></setup>
    <p name="a">$l[$ci.selectedIndex]</p>
    <p name="b">$l[$ci.selectedIndices[1]]</p>
expect:
    showsOf: [{ name: a, shows: "＿" }, { name: b, shows: "＿" }]
    diagnostics:
        - { level: info, marks: "$l[$ci.selectedIndex]" }
        - { level: info, marks: "$l[$ci.selectedIndices[1]]" }
steps:
    - do: choose
      name: ci
      text: b
      expect: { showsOf: [{ name: a, shows: "20" }, { name: b, shows: "20" }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (choose): no info at "$l[$ci.selectedIndex]"'
            - 'after step 1 (choose): no info at "$l[$ci.selectedIndices[1]]"'
    cells:
        ref: "#4923, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[$ci.selectedIndices[1]]"'
```

```yaml case
name: a tag made from an integer, and from a coordinate that is there, has its value, beside a list's entry
doenetML: |
    <setup><integer name="i">7</integer><list name="l" type="number">10 20 30</list></setup><graph><point name="P">(1,2)</point></graph>
    <p name="p"><integer extend="$i"/> $l[2] <number extend="$P.xs[2]"/></p>
expect: { showsOf: [{ name: p, shows: "7 20 2" }] }
```

```yaml case
name: a tag in brackets after a reference in parentheses is text, with a warning
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup>
    <p>$(l)[<number>2</number>]</p>
expect:
    shows: "100, 300, 200, 50[2]"
    diagnostics: [{ level: warning, marks: "$(l)[" }]
```

```yaml case
name: a tag in brackets after a reference in parentheses, inside an index, is a warning, and the name that is nothing an error
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup>
    <p>$l[$(x)[<number>1</number>]]</p><p name="q">after</p>
expect:
    showsOf: [{ name: q, shows: after }]
    diagnostics: [{ level: error, marks: $(x), code: doenet-e0104 }, { level: warning, marks: "$(x)[" }]
expectedFailures:
    js:
        ref: "#2857"
        reason: "the outer reference, whose index is in error, has an info of its own for the same mistake"
        fails:
            - 'after the load: unexpected info doenet-w0104 at "$l[$(x)[<number>1</number>]]"'
```

```yaml case
name: an index after a copy of a group of one reference to a sequence selects its term, as after the group, as the sequence's terms change
doenetML: |
    <setup><number name="n">1</number></setup><updateValue name="uv" target="$n" newValue="5"/><p name="ps"><sequence name="s" from="$n" length="2"/></p>
    <setup><group name="g">$s</group><group name="c" copy="$g"/></setup>
    <p name="p">$g[1]|$g[2]|$g</p><p name="q">$c[1]|$c[2]|$c</p>
expect: { showsOf: [{ name: ps, shows: "1, 2" }, { name: p, shows: "1|2|1, 2" }, { name: q, shows: "1|2|1, 2" }] }
steps:
    - { do: click, name: uv, expect: { showsOf: [{ name: ps, shows: "5, 6" }, { name: p, shows: "5|6|5, 6" }, { name: q, shows: "5|6|5, 6" }] } }
```

```yaml case
name: a tag written between the brackets of a reference in a math is the index there too
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup><p name="p"><math>$l[<indexOf target="300">$l</indexOf>]</math>|<math simplify>$l[<indexOf target="300">$l</indexOf>] + 1</math></p>
expect: { showsOf: [{ name: p, shows: "300|301" }] }
```

```yaml case
# Pinning: as decided on #3792, an index in a template that names nothing in some iterations only is a
# blank there with no diagnostic, since the reference names something in the others; both cores agree.
name: in a repeat, an index into a scalar value is a blank in that iteration
principle: VALUES-2.3
doenetML: <setup><list name="l">(1,2) 5 (3,4,7)</list></setup><p><repeat for="$l" valueName="x"><math>$x[1]</math></repeat></p><p><repeat for="$l" valueName="x"><number>$x[3]</number></repeat></p><p><repeat for="$l" valueName="x"><math>$x[2] + 1</math></repeat></p>
expect: { shows: "1, ＿, 3 ＿, ＿, 7 2+1, ＿+1, 4+1" }
```

```yaml case
name: an index into a scalar entry of a list the DoenetML fixes is an error, and a point it writes is blank and takes no drag
principle: point.coordinates
doenetML: |
    <list name="l">(1,2) 3</list>
    <graph><point name="Q">($l[2][2], $l[2][1])</point><point name="free">(0, 0)</point></graph>
expect:
    shows: "(1, 2), 3 [graph] ⟦⟧ ⟦⟧"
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
          shows: "(1, 2), 3 [graph] ⟦⟧ ⟦⟧"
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
        reason: "no diagnostic in a point's coordinates (in a <p>, a warning w0100), not an error, so no box"
        fails:
            - 'after the load: shows'
            - 'after step 1 (drag): shows'
            - 'no error at "$l[2][2]"'
            - 'no error at "$l[2][1]"'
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
```

```yaml case
name: an index selects a coordinate of a point, a vector or coords, and an entry of a tuple or a vector in a math or an input, after value too
doenetML: |
    <setup><point name="P">(3,4)</point><vector name="v">(5,6)</vector><coords name="c">(1,2)</coords><math name="mt">(8,9)</math><math name="mv">⟨8,9⟩</math></setup><mathInput name="x" prefill="(1,2)"/>
    <p name="p">$P[1]|$v[2]|$c[1]|$mt[2]|$mv[1]|$x[1]</p><p name="q">$P.value[2]|$mt.value[1]|$x.value[2]</p>
expect: { showsOf: [{ name: p, shows: '3|6|1|9|8|1' }, { name: q, shows: '4|8|2' }], diagnostics: [{ level: info, marks: '$x[1]' }, { level: info, marks: '$x.value[2]' }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'after the load: no info at "$x[1]"'
            - 'after the load: no info at "$x.value[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$x[1]"'
            - 'after the load: no info at "$x.value[2]"'
```

```yaml case
name: two indices select an entry of a matrix, in a `<matrix>`, a math, a math input or a matrix input, after value and matrix too
principle: math.entries
doenetML: |
    <setup><matrix name="M"><row>1 2</row><row>3 4</row></matrix><math name="mm" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math></setup>
    <mathInput name="xm" prefillLatex="\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}"/><matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
    <p name="p">$M[1][2]|$mm[2][1]|$xm[2][1]|$mi[2][1]</p><p name="q">$M.value[1][2]|$xm.value[2][1]|$mi.value[2][1]|$xm.immediateValue[2][1]</p><p name="r">$M.matrix[2][1]|$mi.matrix[2][1]</p>
expect: { showsOf: [{ name: p, shows: '2|3|3|3' }, { name: q, shows: '2|3|3|3' }, { name: r, shows: '3|3' }], diagnostics: [{ level: info, marks: '$xm[2][1]' }, { level: info, marks: '$mi[2][1]' }, { level: info, marks: '$xm.value[2][1]' }, { level: info, marks: '$mi.value[2][1]' }, { level: info, marks: '$xm.immediateValue[2][1]' }, { level: info, marks: '$mi.matrix[2][1]' }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'after the load: no info at "$xm[2][1]"'
            - 'after the load: no info at "$mi[2][1]"'
            - 'after the load: no info at "$xm.value[2][1]"'
            - 'after the load: no info at "$mi.value[2][1]"'
            - 'after the load: no info at "$xm.immediateValue[2][1]"'
            - 'after the load: no info at "$mi.matrix[2][1]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$xm[2][1]"'
            - 'after the load: no info at "$mi[2][1]"'
            - 'after the load: no info at "$xm.value[2][1]"'
            - 'after the load: no info at "$mi.value[2][1]"'
            - 'after the load: no info at "$xm.immediateValue[2][1]"'
            - 'after the load: no info at "$mi.matrix[2][1]"'
```

```yaml case
name: one index selects a row of a matrix as a vector, in a `<matrix>`, a math, a math input or a matrix input, after value and matrix too
principle: math.entries
doenetML: |
    <setup><matrix name="M"><row>1 2</row><row>3 4</row></matrix><math name="mm" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math></setup>
    <mathInput name="xm" prefillLatex="\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}"/><matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
    <p name="p"><boolean>$M[1] = ⟨1,2⟩</boolean>|<boolean>$mm[1] = ⟨1,2⟩</boolean>|<boolean>$xm[2] = ⟨3,4⟩</boolean>|<boolean>$mi[1] = ⟨1,2⟩</boolean></p><p name="q"><boolean>$mi.value[1] = ⟨1,2⟩</boolean>|<boolean>$M.matrix[1] = ⟨1,2⟩</boolean>|<boolean>$xm.immediateValue[2] = ⟨3,4⟩</boolean></p>
expect: { showsOf: [{ name: p, shows: 'true|true|true|true' }, { name: q, shows: 'true|true|true' }], diagnostics: [{ level: info, marks: '$xm[2]' }, { level: info, marks: '$xm.immediateValue[2]' }] }
expectedFailures:
    js:
        ref: "#3241, #3949"
        reason: "a row is a 1×n matrix, equal to no vector; no info at load where a reader could cause it"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no info at "$xm[2]"'
            - 'after the load: no info at "$xm.immediateValue[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$xm[2]"'
            - 'after the load: no info at "$xm.immediateValue[2]"'
```

```yaml case
name: an index after an index goes on into the entry, as deep as the value has entries
doenetML: |
    <setup><math name="tt">((1,2),(3,4))</math><math name="t3">(((1,2),(3,4)),5)</math><math name="t5">(((((1,2),3),4),5),6)</math><math name="tm" format="latex">(\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}, 5)</math></setup>
    <p name="p">$tt[1]|$tt[1][2]|$tt.value[2][1]|$t3[1][2]|$t3[1][2][1]|$t5[1][1][1][1][2]|$t5[1][1][1][2]</p><p name="q">$tm[1][2][1]|$tm[2]</p>
expect: { showsOf: [{ name: p, shows: '(1, 2)|2|3|(3, 4)|3|2|3' }, { name: q, shows: '3|5' }] }
```

```yaml case
name: an index after an entry of a list indexes the entry's value, after value too, and may be read from a number
principle: LISTS-2.3
doenetML: |
    <setup><number name="one">1</number><number name="two">2</number><matrix name="M"><row>1 2</row><row>3 4</row></matrix>
    <list name="pl" type="point">(3,4) (1,2)</list><list name="vl" type="vector">(1) (2)</list><list name="pk" type="point">(1) (2)</list>
    <list name="tl" type="math">(1,2) (3,4)</list><list name="tm" type="math">((1,2),(3,4)) 5</list><list name="ml" type="math">$M.value 5</list>
    <repeatForSequence name="r" length="3" valueName="v"><point>($v, 10$v)</point></repeatForSequence></setup>
    <p name="p">$pl[2][1]|$pl[2].value[2]|$pl[$two].value[$two]|$r[2][2]</p><p name="k">$vl[2][1]|$vl[2].value[1]|$pk[1][1]</p>
    <p name="m">$tl[2][1]|$tl[2].value[1]|$tl[2].value[$one]|$tm[1][2]|$tm[1][2][1]|$tm[1].value[2][1]|$ml[1][1][2]|$ml[1][2][1]</p>
expect: { showsOf: [{ name: p, shows: '1|2|2|20' }, { name: k, shows: '2|2|1' }, { name: m, shows: '3|3|3|(3, 4)|3|3|2|3' }] }
```

```yaml case
name: an index after a vector's head, tail or displacement, a math's vector, a minimum, or the coords of a line's point or of an extend, before and after a reload
principle: PROPERTIES-1.3
doenetML: |
    <setup><point name="P">(3,4)</point><point name="Q" extend="$P"/><vector name="v" tail="(1,1)" head="(4,3)"/><list name="pl" type="point">(1,2) (5,6)</list><line name="l" through="(7,8) (9,10)"/><math name="m">(8,9)</math><function name="f">x^2-2x</function></setup>
    <p name="p">$P.coords[2]|$Q.coords[1]|$pl[2].coords[2]|$m.vector[1]</p><p name="q">$v.head[2]|$v.tail[1]|$v.displacement[1]</p><p name="r">$l.points[1].coords[2]</p><p name="s">$f.minima[1][2]</p>
expect: { showsOf: [{ name: p, shows: '4|3|6|8' }, { name: q, shows: '3|1|3' }, { name: r, shows: '8' }, { name: s, shows: '-1' }] }
steps:
    - { do: reload, expect: { showsOf: [{ name: p, shows: '4|3|6|8' }, { name: q, shows: '3|1|3' }, { name: r, shows: '8' }, { name: s, shows: '-1' }] } }
```

```yaml case
name: an index after a property is read in an award, a case and a repeat, and is a blank in an iteration past the end
principle: REPEATS-1.1
doenetML: |
    <setup><point name="P">(3,4)</point><list name="pl" type="point">(1,2) (5,6)</list></setup><booleanInput name="bi"/>
    <answer name="a"><mathInput name="mi"/><award><when>$mi = $P.coords[1]</when></award></answer>
    <answer name="b"><mathInput name="mj"/><award>$pl[2].coords[1]</award></answer>
    <p name="c">$a.creditAchieved $b.creditAchieved</p><p name="d"><conditionalContent condition="$bi">$P.coords[1] $pl[2].coords[2]</conditionalContent></p>
    <p name="r"><repeat for="$pl" valueName="q">$q.coords[2]</repeat></p><p name="s"><repeat for="1 2 3" valueName="i">$P.coords[$i]</repeat></p>
expect: { showsOf: [{ name: c, shows: '0 0' }, { name: d, shows: '' }, { name: r, shows: '2, 6' }, { name: s, shows: '3, 4, ＿' }] }
steps:
    - { do: typeMath, name: mi, value: '3', expect: {} }
    - { do: typeMath, name: mj, value: '5', expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: c, shows: '1 1' }] } }
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: d, shows: '3 6' }] } }
```

```yaml case
name: an index from an input after a property follows the index, and the point as it is dragged
principle: PROPERTIES-1.1
doenetML: |
    <graph><point name="P">(3,4)</point></graph><mathInput name="i" prefill="1"/>
    <p name="p">$P.coords[$i]|<math extend="$P.coords[2]"/></p>
expect: { showsOf: [{ name: p, shows: '3|4' }], diagnostics: [{ level: info, marks: '$P.coords[$i]' }] }
steps:
    - { do: typeMath, name: i, value: '2', expect: { showsOf: [{ name: p, shows: '4|4' }] } }
    - { do: drag, name: P, to: [-1, -2], expect: { showsOf: [{ name: p, shows: '-2|-2' }] } }
    - { do: typeMath, name: i, value: '1', expect: { showsOf: [{ name: p, shows: '-1|-2' }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$P.coords[$i]"'
```

```yaml case
name: a value typed into an input bound to an index after a property changes that coordinate, through an extend and a list's entry too, and is kept through a reload
principle: INTERACTION-1.2
doenetML: |
    <setup><point name="P">(3,4)</point><point name="Q" extend="$P"/><list name="pl" type="point">(1,2) (5,6)</list></setup>
    <mathInput name="wP" bindValueTo="$P.coords[1]"/><mathInput name="wQ" bindValueTo="$Q.coords[2]"/><mathInput name="wl" bindValueTo="$pl[2].coords[2]"/>
    <p name="p">$P|$pl</p>
expect: { showsOf: [{ name: p, shows: '(3,4)|(1,2), (5,6)' }] }
steps:
    - { do: typeMath, name: wP, value: '7', expect: { showsOf: [{ name: p, shows: '(7,4)|(1,2), (5,6)' }] } }
    - { do: typeMath, name: wQ, value: '8', expect: { showsOf: [{ name: p, shows: '(7,8)|(1,2), (5,6)' }] } }
    - { do: typeMath, name: wl, value: '9', expect: { showsOf: [{ name: p, shows: '(7,8)|(1,2), (5,9)' }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: '(7,8)|(1,2), (5,9)' }] } }
```

```yaml case
name: a value typed into an input bound to an entry of a tuple, a matrix or a matrix input changes that entry, at any depth
principle: INTERACTION-1.2
doenetML: |
    <setup><math name="mt">(8,9)</math><math name="tt">((1,2),(3,4))</math><matrix name="M"><row>1 2</row><row>3 4</row></matrix><math name="mm" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math></setup>
    <matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
    <mathInput name="w1" bindValueTo="$mt[1]"/><mathInput name="w2" bindValueTo="$tt[1][2]"/><mathInput name="w3" bindValueTo="$M[1][2]"/><mathInput name="w4" bindValueTo="$mm[2][2]"/><mathInput name="w5" bindValueTo="$mi[2][1]"/>
    <p name="p">$mt|$tt</p><p name="q">$M[1][1] $M[1][2] $M[2][1] $M[2][2]|$mm[1][1] $mm[1][2] $mm[2][1] $mm[2][2]|$mi[1][1] $mi[1][2] $mi[2][1] $mi[2][2]</p>
expect: { showsOf: [{ name: p, shows: '(8, 9)|((1, 2), (3, 4))' }, { name: q, shows: '1 2 3 4|1 2 3 4|1 2 3 4' }], diagnostics: [{ level: info, marks: '$mi[2][1]' }, { level: info, marks: '$mi[1][2]' }, { level: info, marks: '$mi[2][1]' }, { level: info, marks: '$mi[2][2]' }] }
steps:
    - { do: typeMath, name: w1, value: '6', expect: {} }
    - { do: typeMath, name: w2, value: '9', expect: { showsOf: [{ name: p, shows: '(6, 9)|((1, 9), (3, 4))' }] } }
    - { do: typeMath, name: w3, value: '7', expect: {} }
    - { do: typeMath, name: w4, value: 'x', expect: {} }
    - { do: typeMath, name: w5, value: '5', expect: { showsOf: [{ name: q, shows: '1 7 3 4|1 2 3 x|1 2 5 4' }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$mi[2][1]"'
            - 'no info at "$mi[1][2]"'
            - 'no info at "$mi[2][2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$mi[2][1]"'
            - 'no info at "$mi[1][2]"'
            - 'no info at "$mi[2][2]"'
```

```yaml case
name: a drag of a point written from two entries three indices deep, or an entry and a coordinate of a list's entry, changes both
principle: INTERACTION-1.2
doenetML: |
    <setup><math name="t">(((1,2),3),4)</math><list name="a" type="math">(1,2) 3</list><list name="b" type="math">(1,2) 3</list></setup>
    <graph><point name="P">($t[1][1][1], $t[1][1][2])</point><point name="Q">($a[1][1], $a[1][2])</point><point name="R">($b[1].x, $b[1][2])</point></graph>
    <p name="p">$t|$a|$b</p>
expect: { showsOf: [{ name: p, shows: '(((1, 2), 3), 4)|(1, 2), 3|(1, 2), 3' }] }
steps:
    - { do: drag, name: P, to: [5, 6], expect: {} }
    - { do: drag, name: Q, to: [5, 6], expect: {} }
    - { do: drag, name: R, to: [7, 8], expect: { showsOf: [{ name: p, shows: '(((5, 6), 3), 4)|(5, 6), 3|(7, 8), 3' }] } }
```

```yaml case
name: a row of a matrix takes a row of its length from an input, in a math, a math input and a list's entry
principle: [math.entries, INTERACTION-1.2]
doenetML: |
    <setup><math name="mm" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><list name="l"><math format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math> 5</list></setup><mathInput name="xm" prefillLatex="\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}"/>
    <mathInput name="w1" bindValueTo="$mm[1]"/><mathInput name="w2" bindValueTo="$xm[2]"/><mathInput name="w3" bindValueTo="$l[1][2]"/>
    <p name="p">$mm[1][1] $mm[1][2] $mm[2][1] $mm[2][2]|$xm[1][1] $xm[1][2] $xm[2][1] $xm[2][2]|$l[1][1][1] $l[1][1][2] $l[1][2][1] $l[1][2][2]</p>
expect: { showsOf: [{ name: p, shows: '1 2 3 4|1 2 3 4|1 2 3 4' }], diagnostics: [{ level: info, marks: '$xm[2]' }, { level: info, marks: '$xm[1][1]' }, { level: info, marks: '$xm[1][2]' }, { level: info, marks: '$xm[2][1]' }, { level: info, marks: '$xm[2][2]' }] }
steps:
    - { do: typeMath, name: w1, value: '(7,8)', expect: {} }
    - { do: typeMath, name: w2, value: '(5,6)', expect: {} }
    - { do: typeMath, name: w3, value: '(7,8)', expect: { showsOf: [{ name: p, shows: '7 8 3 4|1 2 5 6|1 2 7 8' }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$xm[2]"'
            - 'no info at "$xm[1][1]"'
            - 'no info at "$xm[1][2]"'
            - 'no info at "$xm[2][1]"'
            - 'no info at "$xm[2][2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$xm[2]"'
            - 'no info at "$xm[1][1]"'
            - 'no info at "$xm[1][2]"'
            - 'no info at "$xm[2][1]"'
            - 'no info at "$xm[2][2]"'
```

```yaml case
name: a value typed into an input bound to an index into a list's entry changes that part of the entry, after value too
principle: INTERACTION-1.2
doenetML: |
    <setup><number name="one">1</number><list name="tl" type="math">(1,2) (3,4)</list><list name="tm" type="math">((1,2),(3,4)) 5</list><list name="pl" type="point">(1,2) (3,4)</list></setup>
    <mathInput name="w1" bindValueTo="$tl[1][2]"/><mathInput name="w2" bindValueTo="$tl[2].value[1]"/><mathInput name="w3" bindValueTo="$tm[1].value[2][1]"/><mathInput name="w4" bindValueTo="$pl[2].value[$one]"/>
    <p name="p">$tl|$tm|$pl</p>
expect: { showsOf: [{ name: p, shows: '(1, 2), (3, 4)|((1, 2), (3, 4)), 5|(1,2), (3,4)' }] }
steps:
    - { do: typeMath, name: w1, value: '9', expect: {} }
    - { do: typeMath, name: w2, value: '8', expect: {} }
    - { do: typeMath, name: w3, value: '6', expect: {} }
    - { do: typeMath, name: w4, value: '8', expect: { showsOf: [{ name: p, shows: '(1, 9), (8, 4)|((1, 2), (6, 4)), 5|(1,2), (8,4)' }] } }
```

```yaml case
name: an index into one number, text or coordinate, or one more than a value has, is an error, after value or another property too
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><math name="ms">5</math><number name="n">5</number><text name="t">hi</text><point name="P">(3,4)</point><vector name="v">(5,6)</vector><coords name="c">(1,2)</coords><math name="mt">(8,9)</math><math name="tt">((1,2),(3,4))</math><matrix name="M"><row>1 2</row><row>3 4</row></matrix><math name="mm" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math></setup>
    <p name="p1">$ms[1]|$ms.value[1]|$n.value[1]|$t[1]</p><p name="p2">$P[1][1]|$P.xs[1][1]|$P.coords[2][1]|$P.x[1]|$P.y[1]|$v[1][1]|$v.displacement[1][1]|$v.x[2]|$c[2][1]</p><p name="p3">$mt[1][1]|$tt[1][2][1]|$M[1][2][3]|$M.matrix[1][2][3]|$mm[1][2][1]</p>
expect:
    showsOf:
        - { name: p1, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
        - { name: p2, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
        - { name: p3, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
    diagnostics:
        - { level: error, marks: '$ms[1]' }
        - { level: error, marks: '$ms.value[1]' }
        - { level: error, marks: '$n.value[1]' }
        - { level: error, marks: '$t[1]' }
        - { level: error, marks: '$P[1][1]' }
        - { level: error, marks: '$P.xs[1][1]' }
        - { level: error, marks: '$P.coords[2][1]' }
        - { level: error, marks: '$P.x[1]' }
        - { level: error, marks: '$P.y[1]' }
        - { level: error, marks: '$v[1][1]' }
        - { level: error, marks: '$v.displacement[1][1]' }
        - { level: error, marks: '$v.x[2]' }
        - { level: error, marks: '$c[2][1]' }
        - { level: error, marks: '$mt[1][1]' }
        - { level: error, marks: '$tt[1][2][1]' }
        - { level: error, marks: '$M[1][2][3]' }
        - { level: error, marks: '$M.matrix[1][2][3]' }
        - { level: error, marks: '$mm[1][2][1]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - "after the load: p3 shows"
            - 'after the load: no error at "$ms[1]"'
            - 'after the load: no error at "$ms.value[1]"'
            - 'after the load: no error at "$n.value[1]"'
            - 'after the load: no error at "$t[1]"'
            - 'after the load: no error at "$P[1][1]"'
            - 'after the load: no error at "$P.xs[1][1]"'
            - 'after the load: no error at "$P.coords[2][1]"'
            - 'after the load: no error at "$P.x[1]"'
            - 'after the load: no error at "$P.y[1]"'
            - 'after the load: no error at "$v[1][1]"'
            - 'after the load: no error at "$v.displacement[1][1]"'
            - 'after the load: no error at "$v.x[2]"'
            - 'after the load: no error at "$c[2][1]"'
            - 'after the load: no error at "$mt[1][1]"'
            - 'after the load: no error at "$tt[1][2][1]"'
            - 'after the load: no error at "$M[1][2][3]"'
            - 'after the load: no error at "$M.matrix[1][2][3]"'
            - 'after the load: no error at "$mm[1][2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$ms[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$ms.value[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$n.value[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$t[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$P[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$P.xs[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$P.coords[2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$P.x[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$P.y[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$v[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$v.displacement[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$v.x[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$c[2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$mt[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$tt[1][2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$M[1][2][3]"'
            - 'after the load: unexpected warning doenet-w0100 at "$M.matrix[1][2][3]"'
            - 'after the load: unexpected warning doenet-w0100 at "$mm[1][2][1]"'
```

```yaml case
name: an index into one coordinate of a vertex, a line's point or a maximum, or into a cell's text, is an error, as is one after a property the component doesn't have
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><polygon name="g" vertices="(1,2) (3,4) (5,1)"/><line name="l" through="(1,2) (3,4)"/><function name="f">x^3-x</function><spreadsheet name="s"><cell>a</cell><cell>b</cell></spreadsheet><math name="m">(8,9)</math></setup>
    <p name="p1">$g.vertices[1][2][1]|$l.points[1][2][1]|$f.maxima[1][2][1]</p><p name="p2">$s.cells[1][1][1]</p><p name="p3">$l.coords[1]|$m.tuple[1]</p>
expect:
    showsOf:
        - { name: p1, shows: '⟦⟧|⟦⟧|⟦⟧' }
        - { name: p2, shows: '⟦⟧' }
        - { name: p3, shows: '⟦⟧|⟦⟧' }
    diagnostics:
        - { level: error, marks: '$g.vertices[1][2][1]' }
        - { level: error, marks: '$l.points[1][2][1]' }
        - { level: error, marks: '$f.maxima[1][2][1]' }
        - { level: error, marks: '$s.cells[1][1][1]' }
        - { level: error, marks: '$l.coords[1]' }
        - { level: error, marks: '$m.tuple[1]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - 'after the load: no error at "$g.vertices[1][2][1]"'
            - 'after the load: no error at "$l.points[1][2][1]"'
            - 'after the load: no error at "$f.maxima[1][2][1]"'
            - 'after the load: no error at "$s.cells[1][1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$g.vertices[1][2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$l.points[1][2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$f.maxima[1][2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s.cells[1][1][1]"'
```

```yaml case
name: an index into one number, text, boolean or coordinate of a list's entry is an error, as on the item alone
principle: [DIAGNOSTICS-2.7, LISTS-2.3]
doenetML: |
    <setup><list name="nl" type="number">4 5 6</list><list name="tl" type="text">a b c</list><list name="bl" type="boolean">true false</list><list name="ml" type="math">1 (1,2)</list><list name="pl" type="point">(1,2) (3,4)</list></setup>
    <p name="p1">$nl[2][1]|$tl[2][1]|$bl[1][1]|$ml[1][1]|$ml[2][2][1]</p><p name="p2">$nl[1].value[1]|$pl[1][1][1]|$pl[2].value[1][1]|$pl[2].xs[1][1]|$pl[2].coords[1][1]</p><p name="ok">$nl[2]|$tl[2]|$bl[2]</p>
expect:
    showsOf:
        - { name: p1, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
        - { name: p2, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
        - { name: ok, shows: '5|b|false' }
    diagnostics:
        - { level: error, marks: '$nl[2][1]' }
        - { level: error, marks: '$tl[2][1]' }
        - { level: error, marks: '$bl[1][1]' }
        - { level: error, marks: '$ml[1][1]' }
        - { level: error, marks: '$ml[2][2][1]' }
        - { level: error, marks: '$nl[1].value[1]' }
        - { level: error, marks: '$pl[1][1][1]' }
        - { level: error, marks: '$pl[2].value[1][1]' }
        - { level: error, marks: '$pl[2].xs[1][1]' }
        - { level: error, marks: '$pl[2].coords[1][1]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - 'after the load: no error at "$nl[2][1]"'
            - 'after the load: no error at "$tl[2][1]"'
            - 'after the load: no error at "$bl[1][1]"'
            - 'after the load: no error at "$ml[1][1]"'
            - 'after the load: no error at "$ml[2][2][1]"'
            - 'after the load: no error at "$nl[1].value[1]"'
            - 'after the load: no error at "$pl[1][1][1]"'
            - 'after the load: no error at "$pl[2].value[1][1]"'
            - 'after the load: no error at "$pl[2].xs[1][1]"'
            - 'after the load: no error at "$pl[2].coords[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$pl[2].coords[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$nl[2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$tl[2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$bl[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$ml[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$ml[2][2][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$nl[1].value[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$pl[1][1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$pl[2].value[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$pl[2].xs[1][1]"'
```

```yaml case
name: a literal index past the last entry of a value, at any depth and after a property, is an error
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><point name="P">(3,4)</point><math name="mt">(8,9)</math><math name="tt">((1,2),(3,4))</math><matrix name="M"><row>1 2</row><row>3 4</row></matrix><list name="tl" type="math">(1,2) (3,4)</list><list name="pl" type="point">(1,2) (3,4)</list></setup>
    <p name="p1">$P[3]|$P.coords[3]|$mt[3]|$tt[1][3]|$M[3]|$M[1][3]</p><p name="p2">$tl[2][3]|$pl[2].xs[3]|$pl[3].coords[1]</p>
expect:
    showsOf:
        - { name: p1, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
        - { name: p2, shows: '⟦⟧|⟦⟧|⟦⟧' }
    diagnostics:
        - { level: error, marks: '$P[3]' }
        - { level: error, marks: '$P.coords[3]' }
        - { level: error, marks: '$mt[3]' }
        - { level: error, marks: '$tt[1][3]' }
        - { level: error, marks: '$M[3]' }
        - { level: error, marks: '$M[1][3]' }
        - { level: error, marks: '$tl[2][3]' }
        - { level: error, marks: '$pl[2].xs[3]' }
        - { level: error, marks: '$pl[3].coords[1]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - 'after the load: no error at "$P[3]"'
            - 'after the load: no error at "$P.coords[3]"'
            - 'after the load: no error at "$mt[3]"'
            - 'after the load: no error at "$tt[1][3]"'
            - 'after the load: no error at "$M[3]"'
            - 'after the load: no error at "$M[1][3]"'
            - 'after the load: no error at "$tl[2][3]"'
            - 'after the load: no error at "$pl[2].xs[3]"'
            - 'after the load: no error at "$pl[3].coords[1]"'
```

```yaml case
name: a literal index below 1 is an error, into a value, a row, a property or a list's entry
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><point name="P">(3,4)</point><math name="mt">(8,9)</math><number name="n">5</number><text name="t">hi</text><matrix name="M"><row>1 2</row><row>3 4</row></matrix><list name="tl" type="math">(1,2) (3,4)</list><list name="pl" type="point">(1,2) (3,4)</list></setup>
    <p name="p1">$mt[0]|$n[0]|$t[0]|$M[0]|$M[1][0]|$P.coords[0]</p><p name="p2">$tl[1][0]|$tl[1].value[0]|$pl[1].xs[0]</p>
expect:
    showsOf:
        - { name: p1, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
        - { name: p2, shows: '⟦⟧|⟦⟧|⟦⟧' }
    diagnostics:
        - { level: error, marks: '$mt[0]' }
        - { level: error, marks: '$n[0]' }
        - { level: error, marks: '$t[0]' }
        - { level: error, marks: '$M[0]' }
        - { level: error, marks: '$M[1][0]' }
        - { level: error, marks: '$P.coords[0]' }
        - { level: error, marks: '$tl[1][0]' }
        - { level: error, marks: '$tl[1].value[0]' }
        - { level: error, marks: '$pl[1].xs[0]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - 'after the load: no error at "$M[1][0]"'
            - 'after the load: no error at "$P.coords[0]"'
            - 'after the load: no error at "$tl[1][0]"'
            - 'after the load: no error at "$tl[1].value[0]"'
            - 'after the load: no error at "$pl[1].xs[0]"'
            - 'after the load: unexpected warning doenet-w0104 at "$P.coords[0]"'
            - 'after the load: unexpected warning doenet-w0104 at "$pl[1].xs[0]"'
            - 'after the load: unexpected warning doenet-w0104 at "$M[1][0]"'
            - 'after the load: unexpected warning doenet-w0104 at "$tl[1][0]"'
            - 'after the load: unexpected warning doenet-w0104 at "$tl[1].value[0]"'
```

```yaml case
name: a set of real numbers has no entries, so an index into one, or into an input's, is an error
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><subsetOfReals name="s">(0,1)</subsetOfReals></setup><subsetOfRealsInput name="i" prefill="(0,1)"/>
    <p name="p1">$s[1]</p><p name="p2">$i.subsetValue[1]</p>
expect:
    showsOf:
        - { name: p1, shows: '⟦⟧' }
        - { name: p2, shows: '⟦⟧' }
    diagnostics:
        - { level: error, marks: '$s[1]' }
        - { level: error, marks: '$i.subsetValue[1]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - 'after the load: no error at "$s[1]"'
            - 'after the load: no error at "$i.subsetValue[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s[1]"'
            - 'after the load: unexpected info doenet-w0100 at "$i.subsetValue[1]"'
```

```yaml case
name: an input bound to an index that names nothing in a value is an error at the reference, and an entry in it changes nothing
principle: [INTERACTION-1.1, DIAGNOSTICS-2.7]
doenetML: |
    <setup><math name="tt">((1,2),(3,4))</math><point name="P">(3,4)</point><line name="l" through="(1,2) (3,4)"/><list name="nl" type="number">4 5 6</list><list name="tl" type="text">a b c</list><list name="ml" type="math">(1,2) 5</list></setup>
    <mathInput name="w1" bindValueTo="$tt[1][3]"/><mathInput name="w2" bindValueTo="$P[1][1]"/><mathInput name="w3" bindValueTo="$P.x[1]"/><mathInput name="w4" bindValueTo="$l.points[1][2][1]"/><mathInput name="w5" bindValueTo="$nl[2][1]"/><textInput name="w6" bindValueTo="$tl[2][1]"/><mathInput name="w7" bindValueTo="$ml[1][3]"/><mathInput name="free" bindValueTo="$tt[1][2]"/>
    <p name="p">$tt|$P|$l.points[1]|$nl|$tl|$ml</p>
expect:
    showsOf:
        - { name: p, shows: '((1, 2), (3, 4))|(3,4)|(1,2)|4, 5, 6|a, b, c|(1, 2), 5' }
        - { name: w4, shows: '[]' }
        - { name: free, shows: '[2]' }
    diagnostics: &d
        - { level: error, marks: '$tt[1][3]' }
        - { level: error, marks: '$P[1][1]' }
        - { level: error, marks: '$P.x[1]' }
        - { level: error, marks: '$l.points[1][2][1]' }
        - { level: error, marks: '$nl[2][1]' }
        - { level: error, marks: '$tl[2][1]' }
        - { level: error, marks: '$ml[1][3]' }
steps:
    - { do: typeMath, name: w1, value: '7', expect: { diagnostics: *d } }
    - { do: typeMath, name: w2, value: '7', expect: { diagnostics: *d } }
    - { do: typeMath, name: w3, value: '7', expect: { diagnostics: *d } }
    - { do: typeMath, name: w4, value: '7', expect: { diagnostics: *d } }
    - { do: typeMath, name: w5, value: '7', expect: { diagnostics: *d } }
    - { do: typeText, name: w6, value: z, expect: { diagnostics: *d } }
    - { do: typeMath, name: w7, value: '7', expect: { showsOf: [{ name: p, shows: '((1, 2), (3, 4))|(3,4)|(1,2)|4, 5, 6|a, b, c|(1, 2), 5' }], diagnostics: *d } }
    - { do: typeMath, name: free, value: '9', expect: { showsOf: [{ name: p, shows: '((1, 9), (3, 4))|(3,4)|(1,2)|4, 5, 6|a, b, c|(1, 2), 5' }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - 'no error at "$tt[1][3]"'
            - 'no error at "$P[1][1]"'
            - 'no error at "$P.x[1]"'
            - 'no error at "$l.points[1][2][1]"'
            - 'no error at "$nl[2][1]"'
            - 'no error at "$tl[2][1]"'
            - 'no error at "$ml[1][3]"'
            - 'unexpected warning doenet-w0100 at "$P[1][1]"'
            - 'unexpected info doenet-w0100 at "$P.x[1]"'
            - 'unexpected warning doenet-w0100 at "$l.points[1][2][1]"'
            - 'unexpected warning doenet-w0100 at "$tl[2][1]"'
```

```yaml case
name: an index follows an input's value as its entries change, by the input and by a math that reads it
doenetML: |
    <mathInput name="a" prefill="(1,2)"/><setup><math name="m">$a</math></setup><p name="p">$m[2]|$a[2]</p>
expect: { showsOf: [{ name: p, shows: '2|2' }], diagnostics: [{ level: info, marks: '$m[2]' }, { level: info, marks: '$a[2]' }] }
steps:
    - { do: typeMath, name: a, value: '(3,4,5)', expect: { showsOf: [{ name: p, shows: '4|4' }] } }
    - { do: typeMath, name: a, value: '((1,2),(3,4))', expect: { showsOf: [{ name: p, shows: '(3, 4)|(3, 4)' }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$m[2]"'
            - 'no info at "$a[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$m[2]"'
            - 'no info at "$a[2]"'
```

```yaml case
name: two indices on a spreadsheet name nothing, with a warning that says to use its cells, and one after $$ is an error
doenetML: |
    <spreadsheet name="s" minNumRows="1" minNumColumns="2"><row><cell>a</cell><cell>b</cell></row></spreadsheet>
    <p name="p">$s[1][2]|$$s[1]</p><p name="q">$s.cells[1][2]</p>
expect:
    showsOf:
        - { name: p, shows: '＿|⟦⟧' }
        - { name: q, shows: 'b' }
    diagnostics:
        - { level: warning, marks: '$s[1][2]' }
        - { level: error, marks: '$$s[1]' }
expectedFailures:
    js:
        ref: "#5117"
        reason: "$$s[1] is read as $s[1]: a blank, with its warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$$s[1]"'
            - 'after the load: unexpected warning doenet-w0182 at "$$s[1]"'
```

```yaml case
name: an index after a property that is a list selects its entry, of a math or of a list's entry
doenetML: |
    <setup><math name="m" format="latex">\begin{bmatrix}1 & 2 & 3\\4 & 5 & 6\end{bmatrix}</math><list name="ml">x y</list></setup><p>$m.matrixSize[2]|$ml[1].functionSymbols[1]</p>
expect: { shows: '3|f' }
```

```yaml case
name: an index after a choice input's value selects an entry of the math chosen, and one after a text chosen is an error
principle: TYPES-2.1
doenetML: |
    <choiceInput name="ci" preselectChoice="1"><choice><math>(7,8)</math></choice><choice><math>(5,6)</math></choice></choiceInput><choiceInput name="ct" preselectChoice="1"><choice>a</choice><choice>b</choice></choiceInput>
    <p name="p">$ci.selectedValue[1]|$ci.selectedValue[2]|<math extend="$ci.selectedValue[2]"/></p><p name="q">$ct.selectedValue[1]</p>
expect:
    showsOf:
        - { name: p, shows: '7|8|8' }
        - { name: q, shows: '⟦⟧' }
    diagnostics: &d
        - { level: error, marks: '$ct.selectedValue[1]' }
steps:
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: p, shows: '5|6|6' }], diagnostics: *d } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: '5|6|6' }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$ct.selectedValue[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$ct.selectedValue[1]"'
            - 'after step 1 (choose): no error at "$ct.selectedValue[1]"'
            - 'after step 1 (choose): unexpected warning doenet-w0100 at "$ct.selectedValue[1]"'
            - 'after step 2 (reload): no error at "$ct.selectedValue[1]"'
            - 'after step 2 (reload): unexpected warning doenet-w0100 at "$ct.selectedValue[1]"'
```

```yaml case
name: a callAction's target through an extend or a copy names the component in it, with no diagnostic
doenetML: |
    <number name="n">0</number>
    <p name="p0"><point name="Q">(1,2)</point><updateValue name="w" target="$n" newValue="$n+10"><label>W</label></updateValue></p>
    <p name="p1" extend="$p0"/>
    <section name="s"><p name="p2" copy="$p0"/></section>
    <p name="btn"><callAction name="ca1" target="$p1.Q" actionName="movePoint"><label>A</label></callAction> <callAction name="ca2" target="$s.p2.Q" actionName="movePoint"><label>B</label></callAction> <callAction name="cw1" target="$p1.w" actionName="updateValue"><label>C</label></callAction> <callAction name="cw2" target="$s.p2.w" actionName="updateValue"><label>D</label></callAction></p>
expect: { showsOf: [{ name: btn, shows: "A B C D" }] }
steps:
    - { do: click, name: cw1, expect: { shows: "10 (1, 2) W (1, 2) W (1, 2) W A B C D" } }
    - { do: click, name: cw2, expect: { shows: "20 (1, 2) W (1, 2) W (1, 2) W A B C D" } }
```
```yaml case
name: an index from an input picks a list's entry in a number and a math, directly or through a formula, rounded
doenetML: |
    <setup><list name="l" type="number">10 20 30 40</list></setup><mathInput name="mi" prefill="2.6"/><number name="i">$mi</number>
    <p name="p"><number>$l[$mi]</number>|<number>$l[$i]</number></p><p name="q"><math>$l[$i-1]</math></p>
expect: { showsOf: [{ name: p, shows: "30|30" }, { name: q, shows: "20" }], diagnostics: [{ level: info, marks: '$l[$mi]' }, { level: info, marks: '$l[$i]' }, { level: info, marks: '$l[$i-1]' }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "30|30" }, { name: q, shows: "20" }] } }
    - { do: typeMath, name: mi, value: "1.5", expect: { showsOf: [{ name: p, shows: "20|20" }, { name: q, shows: "10" }] } }
    - { do: typeMath, name: mi, value: "4.4", expect: { showsOf: [{ name: p, shows: "40|40" }, { name: q, shows: "30" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[$mi]"'
            - 'no info at "$l[$i]"'
            - 'no info at "$l[$i-1]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[$i]"'
            - 'no info at "$l[$i-1]"'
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
```

```yaml case
name: an index from an input picks a point's coordinate
principle: PROPERTIES-1.5
doenetML: <graph><point name="P">(3,4)</point></graph><mathInput name="i" prefill="1"/><p><math>$P.xs[$i]</math></p>
expect: { shows: "[graph] [1] 3", diagnostics: [{ level: info, marks: '$P.xs[$i]' }] }
steps:
    - { do: typeMath, name: i, value: "2", expect: { shows: "[graph] [2] 4" } }
    - { do: typeMath, name: i, value: "1", expect: { shows: "[graph] [1] 3" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$P.xs[$i]"'
```

```yaml case
name: a row of a matrix refuses a number, or a row of another length, typed into an input bound to it (pinned; no principle states it)
principle: [math.entries, INTERACTION-1.2]
doenetML: |
    <setup><math name="mm" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><list name="l"><math format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math> 5</list></setup><mathInput name="w1" bindValueTo="$mm[1]"/><mathInput name="w2" bindValueTo="$mm[2]"/><mathInput name="w3" bindValueTo="$l[1][1]"/>
    <p name="p">$mm[1][1] $mm[1][2] $mm[2][1] $mm[2][2]|$l[1][1][1] $l[1][1][2] $l[1][2][1] $l[1][2][2]</p><p name="q"><boolean>$w1 = $mm[1]</boolean> <boolean>$w2 = $mm[2]</boolean> <boolean>$w3 = $l[1][1]</boolean></p>
expect: { showsOf: [{ name: p, shows: '1 2 3 4|1 2 3 4' }, { name: q, shows: 'true true true' }] }
steps:
    - { do: typeMath, name: w1, value: '(7,8,9)', expect: { showsOf: [{ name: p, shows: '1 2 3 4|1 2 3 4' }, { name: q, shows: 'true true true' }] } }
    - { do: typeMath, name: w2, value: '5', expect: { showsOf: [{ name: p, shows: '1 2 3 4|1 2 3 4' }, { name: q, shows: 'true true true' }] } }
    - { do: typeMath, name: w3, value: '9', expect: { showsOf: [{ name: p, shows: '1 2 3 4|1 2 3 4' }, { name: q, shows: 'true true true' }] } }
    - { do: typeMath, name: w3, value: '(1,2,3)', expect: { showsOf: [{ name: p, shows: '1 2 3 4|1 2 3 4' }, { name: q, shows: 'true true true' }] } }
    - { do: typeMath, name: w2, value: '(5,6)', expect: { showsOf: [{ name: p, shows: '1 2 5 6|1 2 3 4' }, { name: q, shows: 'true true true' }] } }
```

```yaml case
name: $$s that isn't a function being evaluated, in a copy or an extend, is an error at the reference
principle: DIAGNOSTICS-2.4
doenetML: |
    <math name="s">x+1</math><p name="a">[<math copy="$$s"/>]</p><p name="b">[<math extend="$$s"/>]</p>
expect:
    showsOf: [{ name: a, shows: "[＿⟦⟧]" }, { name: b, shows: "[＿⟦⟧]" }]
    diagnostics: [{ level: error, marks: $$s }, { level: error, marks: $$s }]
expectedFailures:
    js:
        ref: "#5117"
        reason: "each is read with one $, with no diagnostic"
        fails:
            - "after the load: a shows"
            - "after the load: b shows"
            - 'after the load: no error at "$$s"'
    cells:
        ref: "#5118"
        reason: "an error of another kind, at the attribute or the tag, and its box in place of the tag"
        fails:
            - 'after the load: a shows'
            - 'after the load: b shows'
            - 'after the load: unexpected error cells-bad-attribute-value at "<math copy=\"$$s\"/>"'
            - 'after the load: unexpected error cells-bad-attribute-value at "extend=\"$$s\""'
```

```yaml case
name: a function reference to a number, and three dollar signs, are errors at the reference, and before a digit or alone a dollar sign is text
doenetML: |
    <setup><number name="n">3</number><text name="t">a</text></setup><p name="p">[$$n(2)] [$$$t] [$$5] [$] [$5]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [$$5] [$] [$5]" }], diagnostics: [{ level: error, marks: "$$n(2)" }, { level: error, marks: "$$$t" }] }
expectedFailures:
    js:
        ref: "#5252"
        reason: "$$n(2) is read as the number, and $$$t as $ and the text"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$$n(2)"'
            - 'after the load: no error at "$$$t"'
    cells:
        ref: "#5253"
        reason: "$$$t is read as $ and $$t"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$$$t"'
            - 'after the load: unexpected error cells-evaluates-nothing at "$$t"'
```

```yaml case
name: braces written after a reference in text are text
doenetML: <math name="m">x</math><point name="P">(1,2)</point><p name="p">$m{displayDigits="1"}|$P.coords[1]{a}</p>
expect: { showsOf: [{ name: p, shows: 'x{displayDigits="1"}|1{a}' }] }
```

---

```yaml case
principle: [DIAGNOSTICS-2.7, LISTS-1.2]
name: a second index reads a coordinate of a tuple entry and takes a value typed through it, and one into a scalar entry is an error
doenetML: |
    <list name="tl" type="math">(1, 2, 3) (4, 5, 6)</list>
    <list name="ml" type="math">(a, b) c</list>
    <mathInput name="k" prefill="1"/>
    <p name="p1">$tl[1][2] $tl[2][3] $ml[1][1] $ml[2][1]</p>
    <p name="p2"><math>$ml[1][2]+1</math> <number>$tl[2][3]</number> $tl[2][$k]</p>
    <p name="p3"><list type="number">$tl[1][3] $tl[2][3]</list> <math extend="$tl[1][2]"/></p>
    <p name="p4"><mathInput name="mi" bindValueTo="$tl[2][2]"/> $tl</p>
expect:
    showsOf:
        - { name: p1, shows: "2 6 a ⟦⟧" }
        - { name: p2, shows: "b + 1 6 4" }
        - { name: p3, shows: "3, 6 2" }
        - { name: p4, shows: "[5] (1, 2, 3), (4, 5, 6)" }
    diagnostics:
        - { level: error, marks: "$ml[2][1]" }
        - { level: info, marks: '$tl[2][$k]' }
steps:
    - do: typeMath
      name: k
      value: "3"
      expect:
          showsOf:
              - { name: p1, shows: "2 6 a ⟦⟧" }
              - { name: p2, shows: "b + 1 6 6" }
              - { name: p3, shows: "3, 6 2" }
              - { name: p4, shows: "[5] (1, 2, 3), (4, 5, 6)" }
    - do: typeMath
      name: mi
      value: "9"
      expect:
          showsOf:
              - { name: p1, shows: "2 6 a ⟦⟧" }
              - { name: p2, shows: "b + 1 6 6" }
              - { name: p3, shows: "3, 6 2" }
              - { name: p4, shows: "[9] (1, 2, 3), (4, 9, 6)" }
expectedFailures:
    js:
        ref: "#2674, #3949"
        reason: "an index into the scalar entry is a warning with no box: ＿ in its place; no info at load where a reader could cause it"
        fails:
            - 'after the load: p1 shows'
            - 'after step 1 (typeMath): p1 shows'
            - 'after step 2 (typeMath): p1 shows'
            - 'no error at "$ml[2][1]"'
            - 'no info at "$tl[2][$k]"'
            - 'unexpected warning doenet-w0100 at "$ml[2][1]"'
```

```yaml case
principle: [CHOICES-1.8, DIAGNOSTICS-2.7]
name: 'an index after a one-pick select or a conditional reaches into the scalar it shows: an error where every branch is a scalar'
doenetML: |
    <group name="g"><math>5</math></group><select name="s"><option>$g</option></select>
    <p name="p">[$s[1]]</p>
expect:
    shows: "5 5 [⟦⟧]"
    diagnostics:
        - { level: error, marks: '$s[1]', code: doenet-w0100 }
steps:
    - do: load
      doenetML: |
          <math name="m">5</math><select name="s"><option>$m</option></select>
          <p name="p">[$s[1]]</p>
      expect:
          shows: "5 5 [⟦⟧]"
          diagnostics:
              - { level: error, marks: '$s[1]', code: doenet-w0100 }
    - do: load
      doenetML: |
          <setup><math name="m">x</math></setup><select name="s"><option>$m</option></select><p name="p">[$s[1]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[1]', code: doenet-w0100 }
    - do: load
      doenetML: |
          <setup><group name="g"><math>y</math></group></setup><select name="s"><option>$g</option></select><p name="p">[$s[1]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[1]', code: doenet-w0100 }
    - do: load
      doenetML: |
          <setup><group name="g"><math>y</math><math>z</math></group></setup><select name="s"><option>$g</option></select><p name="p">[$s[1]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[1]', quotes: ['$s[1]', 'option 1', $g], code: doenet-e0095 }
    - do: load
      doenetML: |
          <conditionalContent name="cc" condition="true"><math>5</math></conditionalContent>
          <p name="p">[$cc[1]]</p>
      expect:
          shows: "5 [⟦⟧]"
          diagnostics:
              - { level: error, marks: '$cc[1]', code: doenet-w0100 }
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="false"><math>5</math></case><else><math>7</math></else></conditionalContent>
          <p name="p">[$cc[1]]</p>
      expect:
          shows: "7 [⟦⟧]"
          diagnostics:
              - { level: error, marks: '$cc[1]', code: doenet-w0100 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, or nothing, with a blank, where the DoenetML proves the reference names nothing: not an error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$s[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s[1]": Cannot reference index `$s[1]`'
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$s[1]"'
            - 'after step 1 (load): unexpected warning doenet-w0100 at "$s[1]": Cannot reference index `$s[1]`'
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): no error at "$s[1]"'
            - 'after step 2 (load): unexpected warning doenet-w0100 at "$s[1]": Cannot reference index `$s[1]`'
            - 'after step 3 (load): p shows'
            - 'after step 3 (load): no error at "$s[1]"'
            - 'after step 3 (load): unexpected warning doenet-w0100 at "$s[1]": Cannot reference index `$s[1]`'
            - 'after step 5 (load): shows'
            - 'after step 5 (load): no error at "$cc[1]"'
            - 'after step 5 (load): unexpected warning doenet-w0100 at "$cc[1]": Cannot reference index `$cc[1]`'
            - 'after step 6 (load): shows'
            - 'after step 6 (load): no error at "$cc[1]"'
            - 'after step 6 (load): unexpected warning doenet-w0100 at "$cc[1]": Cannot reference index `$cc[1]`'
```

```yaml case
principle: [DIAGNOSTICS-2.7, DIAGNOSTICS-2.3]
name: 'an index after a section, a paragraph or an option, which make nothing to select, is an error that says so'
doenetML: |
    <section name="sec"><math>a</math><math>b</math></section><p name="p">[$sec[2]]</p>
expect:
    showsOf:
        - { name: p, shows: "[⟦⟧]" }
    diagnostics:
        - { level: error, marks: '$sec[2]', quotes: ['$sec[2]', '<section>'], code: doenet-w0180 }
steps:
    - do: load
      doenetML: |
          <p name="q"><math>a</math></p><p name="p">[$q[1]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$q[1]', quotes: ['$q[1]', '<p>'], code: doenet-w0180 }
    - do: load
      doenetML: |
          <select name="s"><option name="o"><math>a</math></option></select><p name="p">[$o[1]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$o[1]', quotes: ['$o[1]', '<option>'], code: doenet-w0180 }
    - do: load
      doenetML: |
          <section name="sec"><math>a</math></section><p name="p">[$sec[1]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$sec[1]', quotes: ['$sec[1]', '<section>'], code: doenet-w0180 }
    - do: load
      doenetML: |
          <setup name="st"><number>1</number><number>2</number></setup><p name="p">[$st[2]] [$st]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧] []" }
          diagnostics:
              - { level: error, marks: '$st[2]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, or nothing, with a blank, where the DoenetML proves the reference names nothing: not an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$sec[2]"'
            - 'after the load: unexpected warning doenet-w0180 at "$sec[2]": `$sec[2]`: an index cannot select anything in this `<section>`. An index selects among what a component makes, such as the entries of a list or the iterations of a repeat, not among the children of a component. To refer to a child, give it a name and write that name after a `.`.'
            - 'after step 1 (load): p shows'
            - 'after step 1 (load): no error at "$q[1]"'
            - 'after step 1 (load): unexpected warning doenet-w0180 at "$q[1]": `$q[1]`: an index cannot select anything in this `<p>`. An index selects among what a component makes, such as the entries of a list or the iterations of a repeat, not among the children of a component. To refer to a child, give it a name and write that name after a `.`.'
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): no error at "$o[1]"'
            - 'after step 2 (load): unexpected warning doenet-w0180 at "$o[1]": `$o[1]`: an index cannot select anything in this `<option>`. An index selects among what a component makes, such as the entries of a list or the iterations of a repeat, not among the children of a component. To refer to a child, give it a name and write that name after a `.`.'
            - 'after step 3 (load): p shows'
            - 'after step 3 (load): no error at "$sec[1]" quoting ["$sec[1]","<section>"]'
            - 'after step 3 (load): unexpected warning doenet-w0180 at "$sec[1]": `$sec[1]`: an index cannot select anything in this `<section>`. An index selects among what a component makes, such as the entries of a list or the iterations of a repeat, not among the children of a component. To refer to a child, give it a name and write that name after a `.`.'
            - 'after step 4 (load): p shows'
            - 'after step 4 (load): no error at "$st[2]"'
            - 'after step 4 (load): unexpected warning doenet-w0104 at "$st[2]": No referent found for reference: `$st[2]`'
```

```yaml case
principle: [CHOICES-1.8, DIAGNOSTICS-2.7]
name: 'an index after a one-pick select of text, or after a text, is an index into a text, an error'
doenetML: |
    <select name="s"><option>hello</option></select>
    <text name="t">hello</text>
    <p name="p">[$s[1]] [$t[1]]</p>
expect:
    showsOf:
        - { name: p, shows: "[⟦⟧] [⟦⟧]" }
    diagnostics:
        - { level: error, marks: '$s[1]', code: doenet-w0100 }
        - { level: error, marks: '$t[1]', code: doenet-w0100 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, or nothing, with a blank, where the DoenetML proves the reference names nothing: not an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$s[1]"'
            - 'after the load: no error at "$t[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s[1]": Cannot reference index `$s[1]`'
            - 'after the load: unexpected warning doenet-w0100 at "$t[1]": Cannot reference index `$t[1]`'
```

```yaml case
principle: SAVING-2.1
name: 'an index into a math made from an iteration holding a name the branches declare follows the case each time it changes, and after a reload'
doenetML: |
    <booleanInput name="bi"/>
    <conditionalContent name="cc"><case condition="$bi"><math name="x">(1,2,3)</math></case><else><math name="x">(4,5)</math></else></conditionalContent>
    <repeat name="r" for="1" valueName="v">$cc.x</repeat>
    <math name="e2" extend="$r[1]"/>
    <p name="p">$e2 $e2[2]</p>
expect:
    showsOf:
        - { name: p, shows: "(4, 5) 5" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3) 2" }
    - do: setBoolean
      name: bi
      value: false
      expect:
          showsOf:
              - { name: p, shows: "(4, 5) 5" }
    - do: setBoolean
      name: bi
      value: true
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3) 2" }
    - do: setBoolean
      name: bi
      value: false
      expect:
          showsOf:
              - { name: p, shows: "(4, 5) 5" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "(4, 5) 5" }
```

```yaml case
name: in a function call, an index after a group of one function, into a group of two, and past a repeat's iterations is an error at the call, and one that names an iteration's function calls it
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><group name="g1"><function>x^2</function></group><group name="g2"><function>x^2</function><function>x^3</function></group><repeat name="r" for="1 2" valueName="v"><function>x^$v</function></repeat></setup>
    <p name="p">[$$g1[2](2)]</p>
    <p name="q">[$$g2[1](2)] [$$r[3](2)] [$$r[2](3)]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[⟦⟧] [⟦⟧] [9]" }]
    diagnostics:
        - { level: error, marks: "$$g1[2](2)", quotes: ["$$g1[2](2)"], code: doenet-w0180 }
        - { level: error, marks: "$$g2[1](2)", quotes: ["$$g2[1](2)"], code: doenet-w0188 }
        - { level: error, marks: "$$r[3](2)", quotes: ["$$r[3](2)"], code: doenet-w0181 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "each is a warning, and shows a blank"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no error at "$$g1[2](2)"'
            - 'after the load: no error at "$$g2[1](2)"'
            - 'after the load: no error at "$$r[3](2)"'
            - 'after the load: unexpected warning doenet-w0180 at "$$g1[2](2)"'
            - 'after the load: unexpected warning doenet-w0188 at "$$g2[1](2)"'
            - 'after the load: unexpected warning doenet-w0181 at "$$r[3](2)"'
```

```yaml case
name: an index into a math that is one number is an error where the DoenetML fixes the math, bare or on a tag, and an info at load where an input gives it, a blank while it is one number
principle: [DIAGNOSTICS-2.2, DIAGNOSTICS-2.7, DIAGNOSTICS-2.9, REFERENCES-1.1]
doenetML: |
    <mathInput name="a" prefill="5"/><setup><math name="m">5</math><math name="k">$a</math></setup>
    <p name="p">[$m[2]]</p><p name="q">[<math extend="$m[2]"/>]</p><p name="r">[$k[2]]</p><p name="s">[<math extend="$k[2]"/>|<math extend="$a[2]"/>]</p>
expect:
    showsOf:
        - { name: p, shows: "[⟦⟧]" }
        - { name: q, shows: "[＿ ⟦⟧]" }
        - { name: r, shows: "[＿]" }
        - { name: s, shows: "[＿|＿]" }
    diagnostics:
        - { level: error, marks: '$m[2]' }
        - { level: error, marks: '$m[2]' }
        - { level: info, marks: '$k[2]' }
        - { level: info, marks: '<math extend="$k[2]"/>' }
        - { level: info, marks: '<math extend="$a[2]"/>' }
steps:
    - { do: typeMath, name: a, value: "(1,2)", expect: { showsOf: [{ name: r, shows: "[2]" }, { name: s, shows: "[2|2]" }] } }
    - { do: typeMath, name: a, value: "7", expect: { showsOf: [{ name: r, shows: "[＿]" }, { name: s, shows: "[＿|＿]" }] } }
    - { do: reload, expect: { showsOf: [{ name: r, shows: "[＿]" }, { name: s, shows: "[＿|＿]" }] } }
expectedFailures:
    js:
        ref: "#2674, #3886, #3949"
        reason: "a warning, or on a tag one at the tag, with no box, where the DoenetML fixes the math, and an info that comes and goes with the value where an input gives it"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'no error at "$m[2]"'
            - 'unexpected warning doenet-w0100 at "$m[2]"'
            - 'unexpected warning doenet-w0100 at "<math extend=\"$m[2]\"/>"'
            - 'after step 1 (typeMath): no info at "$k[2]"'
            - 'after step 1 (typeMath): no info at "<math extend=\"$k[2]\"/>"'
            - 'after step 1 (typeMath): no info at "<math extend=\"$a[2]\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$k[2]"'
            - 'no info at "<math extend=\"$k[2]\"/>"'
            - 'no info at "<math extend=\"$a[2]\"/>"'
```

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

```yaml case
principle: [COPIES-1.13, COPIES-1.4]
name: names in a copy of a list, of a copy and of an extend are reached through its name
doenetML: |
    <mathInput name="mi" prefill="x"/>
    <p>$c2.h $q3.h</p>
    <list name="q" type="math"><math name="h">$mi</math></list><list name="q2" copy="$q"/><list name="q3" copy="$q2"/>
    <list name="l" type="math">$mi <math name="h" displayDigits="5">3.14159265</math></list>
    <list name="c" copy="$l"/>
    <list name="c2" copy="$c"/>
    <list name="e" extend="$l"/>
    <list name="ce" copy="$e"/>
    <list name="nl" type="number">1 <number name="n">$mi+1</number></list>
    <list name="nc" copy="$nl"/>
    <list name="tl" type="text">a <text name="t">$mi</text></list>
    <list name="tc" copy="$tl"/>
    <list name="pl" type="point"><point name="A">(1,2)</point></list>
    <list name="pc" copy="$pl"/>
    <list name="cce" copy="$ce"/>
    <list name="pcc" copy="$pc"/>
    <repeat name="rr" for="1 2" valueName="v"><math>$v</math></repeat>
    <list name="er" extend="$rr"/>
    <list name="cer" copy="$er"/>
    <p>$c.h $ce.h $nc.n $tc.t $pc.A $cce.h $pcc.A</p>
    <repeatForSequence name="r" length="2"><list name="d" copy="$c"/><math name="m">$d.h</math></repeatForSequence>
    <p>$r[1].m $r[2].d.h</p>
    <p name="P"><math name="h">x</math></p>
    <repeatForSequence name="rp" length="2"><p name="d" copy="$P"/></repeatForSequence>
    <p>$rp[1].d.h $rp[2].d.h</p>
expect:
    shows: "[x] 3.1416 x x x x x, 3.1416 x, 3.1416 x, 3.1416 x, 3.1416 x, 3.1416 1, NaN 1, NaN a, x a, x (1, 2) (1, 2) x, 3.1416 (1, 2) 1, 2 1, 2 1, 2 3.1416 3.1416 NaN x (1, 2) 3.1416 (1, 2) x, 3.1416 3.1416, x, 3.1416 3.1416 3.1416 3.1416 x x x x x"
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect:
          shows: "[2] 3.1416 2 2 2 2 2, 3.1416 2, 3.1416 2, 3.1416 2, 3.1416 2, 3.1416 1, 3 1, 3 a, 2 a, 2 (1, 2) (1, 2) 2, 3.1416 (1, 2) 1, 2 1, 2 1, 2 3.1416 3.1416 3 2 (1, 2) 3.1416 (1, 2) 2, 3.1416 3.1416, 2, 3.1416 3.1416 3.1416 3.1416 x x x x x"
```

```yaml case
principle: LISTS-2.3
name: the name of the list a copy or an extend copies is not in it
doenetML: |
    <list name="l" type="math"><math name="h">x</math> 2</list>
    <list name="c" copy="$l"/><list name="c2" copy="$c"/><list name="e" extend="$l"/><list name="e2" extend="$e"/><list name="ce" copy="$e"/><list name="cce" copy="$ce"/>
    <list name="pl" type="point"><point name="A">(1,2)</point></list><list name="pc" copy="$pl"/><list name="pcc" copy="$pc"/><list name="pe" extend="$pl"/>
    <repeat name="rr" for="1 2" valueName="v"><math>$v</math></repeat><list name="er" extend="$rr"/><list name="cer" copy="$er"/>
    <p>$c.l $c2.c $c2.l $e.l $e2.e $e2.l $ce.e $ce.l $cce.ce $pc.pl $pcc.pc $pe.pl $cer.er $cer.rr</p>
expect:
    shows: "x, 2 x, 2 x, 2 x, 2 x, 2 x, 2 x, 2 (1, 2) (1, 2) (1, 2) (1, 2) 1, 2 1, 2 1, 2 ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $c.l, code: doenet-w0200 }
        - { level: error, marks: $c2.c, code: doenet-w0200 }
        - { level: error, marks: $c2.l, code: doenet-w0200 }
        - { level: error, marks: $e.l, code: doenet-w0200 }
        - { level: error, marks: $e2.e, code: doenet-w0200 }
        - { level: error, marks: $e2.l, code: doenet-w0200 }
        - { level: error, marks: $ce.e, code: doenet-w0200 }
        - { level: error, marks: $ce.l, code: doenet-w0200 }
        - { level: error, marks: $cce.ce, code: doenet-w0200 }
        - { level: error, marks: $pc.pl, code: doenet-w0200 }
        - { level: error, marks: $pcc.pc, code: doenet-w0200 }
        - { level: error, marks: $pe.pl, code: doenet-w0200 }
        - { level: error, marks: $cer.er, code: doenet-w0200 }
        - { level: error, marks: $cer.rr, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the errors show no box: ＿ in their place"
        fails:
            - "after the load: shows"
```

```yaml case
principle: CHOICES-1.5
name: a name in a copy of a list or of a p in a conditionalContent's case is reached through the conditionalContent while the case shows
doenetML: |
    <booleanInput name="b"/>
    <list name="l" type="math"><math name="h">x</math> 2</list>
    <p name="P"><math name="h">x</math></p>
    <conditionalContent name="cc" condition="$b">
      <list name="d" copy="$l"/>
      <p name="e" copy="$P"/>
    </conditionalContent>
    <p>$cc.d.h | $cc.e.h</p>
expect: { shows: "[false] x, 2 x ＿ | ＿", diagnostics: [{ level: info, marks: '$cc.d.h' }, { level: info, marks: '$cc.e.h' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] x, 2 x x, 2 x x | x" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] x, 2 x ＿ | ＿" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$cc.d.h"'
            - 'no info at "$cc.e.h"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.d.h"'
            - 'no info at "$cc.e.h"'
```

```yaml case
principle: DIAGNOSTICS-2.9
name: names in copies of copies in iterations a repeat makes after the load are reached from outside it, through a reload
doenetML: |
    <mathInput name="n" prefill="2"/><mathInput name="mi" prefill="x"/>
    <list name="l" type="math"><math name="h">$mi</math> 2</list>
    <list name="c1" copy="$l"/>
    <repeatForSequence name="r" length="$n">
      <list name="d" copy="$c1"/><math name="m">$d.h</math>
      <list name="dd" copy="$d"/><math name="m2">$dd.h</math>
    </repeatForSequence>
    <p>$r[3].d.h $r[3].dd.h</p>
    <p name="L"><math name="h">$mi</math> 2</p>
    <p name="c2" copy="$L"/>
    <repeatForSequence name="s" length="$n">
      <p name="d" copy="$c2"/><math name="m">$d.h</math>
      <p name="dd" copy="$d"/><math name="m2">$dd.h</math>
    </repeatForSequence>
    <p>$s[3].d.h $s[3].dd.h</p>
expect:
    shows: "[2][x] x, 2 x, 2 x, 2x x, 2x, x, 2x x, 2x ＿ ＿ x 2 x 2 x 2x x 2xx 2x x 2x ＿ ＿"
    diagnostics:
        - { level: info, marks: "$r[3].d.h", code: doenet-w0181 }
        - { level: info, marks: "$r[3].dd.h", code: doenet-w0181 }
        - { level: info, marks: "$s[3].d.h", code: doenet-w0181 }
        - { level: info, marks: "$s[3].dd.h", code: doenet-w0181 }
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0][x] x, 2 x, 2 ＿ ＿ x 2 x 2 ＿ ＿"
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3][x] x, 2 x, 2 x, 2x x, 2x, x, 2x x, 2x, x, 2x x, 2x x x x 2 x 2 x 2x x 2xx 2x x 2xx 2x x 2x x x" } }
    - { do: typeMath, name: mi, value: "y", expect: { shows: "[3][y] y, 2 y, 2 y, 2y y, 2y, y, 2y y, 2y, y, 2y y, 2y y y y 2 y 2 y 2y y 2yy 2y y 2yy 2y y 2y y y" } }
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1][y] y, 2 y, 2 y, 2y y, 2y ＿ ＿ y 2 y 2 y 2y y 2y ＿ ＿"
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3][y] y, 2 y, 2 y, 2y y, 2y, y, 2y y, 2y, y, 2y y, 2y y y y 2 y 2 y 2y y 2yy 2y y 2yy 2y y 2y y y" } }
    - { do: reload, expect: { shows: "[3][y] y, 2 y, 2 y, 2y y, 2y, y, 2y y, 2y, y, 2y y, 2y y y y 2 y 2 y 2y y 2yy 2y y 2yy 2y y 2y y y" } }
expectedFailures:
    js:
        ref: "#3395, #3949"
        reason: "after the repeat shrinks to one iteration, a reference past it reports no info; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "$r[3].d.h"'
            - 'no info at "$r[3].dd.h"'
            - 'no info at "$s[3].d.h"'
            - 'no info at "$s[3].dd.h"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
principle: COPIES-1.1
name: a value typed into a name inside a copy in an iteration, from outside the repeat, stays with that copy, through a reload
doenetML: |
    <list name="l" type="math"><number name="h">5</number> 2</list>
    <list name="c" copy="$l"/>
    <repeatForSequence name="r" length="2"><list name="d" copy="$c"/><list name="dd" copy="$d"/></repeatForSequence>
    <mathInput name="i" bindValueTo="$r[2].d.h"/><mathInput name="k" bindValueTo="$r[1].dd.h"/>
    <p>$l | $c | $r[1].d.h $r[1].dd.h $r[2].d.h $r[2].dd.h</p>
expect: { shows: "5, 2 5, 2 5, 25, 2, 5, 25, 2 [5][5] 5, 2 | 5, 2 | 5 5 5 5" }
steps:
    - { do: typeMath, name: i, value: "9", expect: { shows: "5, 2 5, 2 5, 25, 2, 9, 25, 2 [9][5] 5, 2 | 5, 2 | 5 5 9 5" } }
    - { do: typeMath, name: k, value: "8", expect: { shows: "5, 2 5, 2 5, 28, 2, 9, 25, 2 [9][8] 5, 2 | 5, 2 | 5 8 9 5" } }
    - { do: reload, expect: { shows: "5, 2 5, 2 5, 28, 2, 9, 25, 2 [9][8] 5, 2 | 5, 2 | 5 8 9 5" } }
```

```yaml case
name: names in a copy of a copy of a copy of a list, of a copy of a copy of its extend, and of a copy in a repeat are reached, before the copies or after, and follow what they read
doenetML: |
    <mathInput name="mi" prefill="x"/>
    <p name="before">$c1.h $c2.h $c3.h $cce.h $pcc.A</p>
    <setup><list name="l" type="math"><math name="h">$mi</math> 2</list><list name="c1" copy="$l"/><list name="c2" copy="$c1"/><list name="c3" copy="$c2"/><list name="e" extend="$l"/><list name="ce" copy="$e"/><list name="cce" copy="$ce"/><list name="pl" type="point"><point name="A">(1,2)</point></list><list name="pc" copy="$pl"/><list name="pcc" copy="$pc"/><repeatForSequence name="r" length="2"><list name="d" copy="$c1"/><math name="m">$d.h</math></repeatForSequence></setup>
    <p name="after">$c1.h $c2.h $c3.h $cce.h $pcc.A</p>
    <p name="inRepeat">$r[1].m $r[2].m</p>
expect:
    showsOf:
        - { name: before, shows: "x x x x (1, 2)" }
        - { name: after, shows: "x x x x (1, 2)" }
        - { name: inRepeat, shows: "x x" }
steps:
    - do: typeMath
      name: mi
      value: "y"
      expect:
          showsOf:
              - { name: before, shows: "y y y y (1, 2)" }
              - { name: after, shows: "y y y y (1, 2)" }
              - { name: inRepeat, shows: "y y" }
```

```yaml case
principle: [NAMES-1.3, DIAGNOSTICS-2.7]
name: 'an index never reaches the setup a repeat adds for its value, in an iteration, in a copy of the repeat or of an iteration, or after a reload'
doenetML: |
    <sequence name="seq" length="2" />
    <repeat name="r" for="$seq" valueName="v"><text>$v</text></repeat>
    <repeat name="r2" copy="$r" />
    <p name="p">[$r[2]] [$r[2][2].v] [$r2[1][2].v]</p>
expect:
    showsOf:
        - { name: p, shows: "[2] [⟦⟧] [⟦⟧]" }
    diagnostics:
        - { level: error, marks: '$r[2][2].v', code: doenet-w0100 }
        - { level: error, marks: '$r2[1][2].v', code: doenet-w0100 }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "[2] [⟦⟧] [⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$r[2][2].v', code: doenet-w0100 }
              - { level: error, marks: '$r2[1][2].v', code: doenet-w0100 }
    - do: load
      doenetML: |
          <sequence name="seq" length="2" />
          <repeat name="r" for="$seq" valueName="v"><text>$v</text></repeat>
          <group name="g" copy="$r[1]" />
          <p name="p">[$g[2].v]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$g[2].v', code: doenet-w0100 }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$g[2].v', code: doenet-w0100 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, or nothing, with a blank, where the DoenetML proves the reference names nothing: not an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$r[2][2].v"'
            - 'after the load: no error at "$r2[1][2].v"'
            - 'after the load: unexpected warning doenet-w0100 at "$r[2][2].v": Cannot reference index `$r[2][2].v`'
            - 'after the load: unexpected warning doenet-w0100 at "$r2[1][2].v": Cannot reference index `$r2[1][2].v`'
            - 'after step 1 (reload): p shows'
            - 'after step 1 (reload): no error at "$r[2][2].v"'
            - 'after step 1 (reload): no error at "$r2[1][2].v"'
            - 'after step 1 (reload): unexpected warning doenet-w0100 at "$r[2][2].v": Cannot reference index `$r[2][2].v`'
            - 'after step 1 (reload): unexpected warning doenet-w0100 at "$r2[1][2].v": Cannot reference index `$r2[1][2].v`'
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): no error at "$g[2].v"'
            - 'after step 2 (load): unexpected warning doenet-w0100 at "$g[2].v": Cannot reference index `$g[2].v`'
            - 'after step 3 (reload): p shows'
            - 'after step 3 (reload): no error at "$g[2].v"'
            - 'after step 3 (reload): unexpected warning doenet-w0100 at "$g[2].v": Cannot reference index `$g[2].v`'
```

```yaml case
name: a name written on a tag between index brackets is found from its own paragraph, before and after it, and from another
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup>
    <p name="a">$v $l[<number name="u">2</number>] $u</p>
    <p name="b">$v.value $u.value</p>
    <p name="c">$l[<number name="v">1</number>]</p>
expect:
    showsOf:
        - { name: a, shows: "1 300 2" }
        - { name: b, shows: "1 2" }
        - { name: c, shows: "100" }
```

```yaml case
name: in a section, the names in a copy are reached through the name of the copy, and not at all when it has none; those in a copy of a copy are its own
principle: [COPIES-1.13, NAMES-1.5]
doenetML: |
    <p name="P"><mathInput name="h" prefill="x"/></p><section name="R"><p copy="$P"/></section><section name="R2"><p name="P2" copy="$P"/></section><p name="Q1" copy="$P"/><p name="Q2" copy="$Q1"/>
    <p name="p">$h $P.h|$R2.P2.h $Q1.h $Q2.h</p>
expect: { showsOf: [{ name: p, shows: "x x|x x x" }] }
steps:
    - { do: typeMath, name: P.h, value: "a", expect: { showsOf: [{ name: p, shows: "a a|x x x" }] } }
    - { do: typeMath, name: R2.P2.h, value: "b", expect: { showsOf: [{ name: p, shows: "a a|b x x" }] } }
    - { do: typeMath, name: Q1.h, value: "c", expect: { showsOf: [{ name: p, shows: "a a|b c x" }] } }
    - { do: typeMath, name: Q2.h, value: "d", expect: { showsOf: [{ name: p, shows: "a a|b c d" }] } }
```

```yaml case
name: a name in a copy that a section holds is not one of the section, whether or not the copy has a name
principle: COPIES-1.13
doenetML: |
    <p name="P"><math name="h">x</math></p><section name="R"><p copy="$P"/></section><section name="R2"><p name="P2" copy="$P"/></section>
    <p name="p">[$R.h]</p><p name="q">[$R2.h]</p><p name="r">[$h] [$R2.P2.h]</p>
expect: { showsOf: [{ name: p, shows: "[⟦e0106⟧]" }, { name: q, shows: "[⟦e0106⟧]" }, { name: r, shows: "[x] [x]" }], diagnostics: [{ level: error, marks: $R.h }, { level: error, marks: $R2.h }] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a name in a copy, read through the section holding the copy, is a blank with no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no error at "$R.h"'
            - 'after the load: no error at "$R2.h"'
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
```

```yaml case
name: a child written inside a copy of a repeat doesn't see the source's valueName
doenetML: <p><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat></p><p><repeat copy="$r"><number>2$v</number></repeat></p>
expect:
    diagnostics:
        - { level: error, marks: $v, code: doenet-e0104 }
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
```

```yaml case
name: an attribute on a module's definition that names its own attribute is an error
doenetML: <module name="g" xmin="$xmin"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><p>a</p>
expect:
    shows: "1 ⟦⟧ a"
    diagnostics:
        - { level: error, marks: $xmin, code: doenet-e0055 }
expectedFailures:
    js:
        ref: "#3233"
        reason: "the error marks the `<moduleAttributes>`, not the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$xmin"'
            - 'after the load: unexpected error doenet-e0055 at "<moduleAttributes><number name=\"xmin\">1</number></moduleAttributes>"'
```

```yaml case
name: an attribute on a module's definition that names its own attribute is an error, though one is written beside it
doenetML: <setup><number name="xmin">-3</number></setup><module name="g" xmin="$xmin"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><p>a</p>
expect:
    shows: "1 ⟦⟧ a"
    diagnostics:
        - { level: error, marks: $xmin, code: doenet-e0055 }
expectedFailures:
    js:
        ref: "#3233"
        reason: "the error marks the `<moduleAttributes>`, not the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$xmin"'
            - 'after the load: unexpected error doenet-e0055 at "<moduleAttributes><number name=\"xmin\">1</number></moduleAttributes>"'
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

```yaml case
name: hide on a copy or an extend of a section reads the input beside it, not the boolean of that name inside, which its own name reaches
doenetML: |
    <section name="S"><boolean name="h">false</boolean> x</section>
    <section name="T"><booleanInput name="h" prefill="true"/>
    <section name="S2" copy="$S" hide="$h">c</section>
    <section name="S3" extend="$S" hide="$h">e</section>
    <section name="S4" copy="$S" hide="$S4.h">c4</section>
    <section name="S5" extend="$S" hide="$S5.h">e5</section></section>
expect: { shows: "false x [true] false x c4 false x e5" }
steps:
    - do: setBoolean
      name: T.h
      value: false
      expect: { shows: "false x [false] false x c false x e false x c4 false x e5" }
```

```yaml case
name: hide on a copy or an extend of a group or a module reads the input beside it, not the boolean of that name inside
doenetML: |
    <group name="G"><boolean name="h">false</boolean><p>g</p></group>
    <module name="M"><boolean name="h">false</boolean><p>m</p></module>
    <section name="T"><booleanInput name="h" prefill="true"/><group copy="$G" hide="$h"/><module copy="$M" hide="$h"/><group extend="$G" hide="$h"/><module extend="$M" hide="$h"/></section>
expect: { shows: "false g false m [true]" }
steps:
    - do: setBoolean
      name: T.h
      value: false
      expect: { shows: "false g false m [false] false g false m false g false m" }
```

```yaml case
name: xMin on a copy of a graph reads the number beside the copy, not the point of that name inside, and a copy of that copy keeps it, with another number of that name beside it
doenetML: |
    <graph name="G"><point name="n">(1,2)</point></graph>
    <section name="T"><setup><number name="n">-3</number></setup><graph name="G2" copy="$G" xMin="$n"/></section>
    <section name="U"><setup><number name="n">-5</number></setup><graph name="G3" copy="$T.G2"/></section>
    <p name="p">$G.xMin $T.G2.xMin $U.G3.xMin</p>
expect: { showsOf: [{ name: p, shows: "-10 -3 -3" }] }
```

```yaml case
name: hide on a copy naming an input only its source holds reads the source's input, not the copy of it
doenetML: |
    <section name="S"><booleanInput name="h"/> x</section>
    <section name="T"><section name="S2" copy="$S" hide="$h"/></section>
expect: { shows: "[false] x [false] x" }
steps:
    - do: setBoolean
      name: T.S2.h
      value: true
      expect: { shows: "[false] x [true] x" }
    - do: setBoolean
      name: S.h
      value: true
      expect: { shows: "[true] x" }
```

```yaml case
name: hide on a copy in a repeat reads the repeat's valueName, not the number of that name inside the copy
doenetML: |
    <p name="P"><number name="v">100</number></p>
    <repeatForSequence from="1" to="2" valueName="v"><p>$v:</p><p copy="$P" hide="$v > 1"/></repeatForSequence>
expect: { shows: "100 1: 100 2:" }
```

```yaml case
name: hide on a copy of a list reads the input beside it, not the entry of that name
doenetML: |
    <list name="L" type="math"><math name="h">1</math><math>2</math></list>
    <section name="T"><booleanInput name="h" prefill="true"/> [<list copy="$L" hide="$h"/>]</section>
expect: { shows: "1, 2 [true] []" }
steps:
    - do: setBoolean
      name: T.h
      value: false
      expect: { shows: "1, 2 [false] [1, 2]" }
```

```yaml case
name: hide on a copy or an extend of a section, a copy of a module, or a section, reads the boolean written inside the tag before one outside
doenetML: |
    <section name="S">o</section><module name="m">x</module>
    <boolean name="h">false</boolean><booleanInput name="b"/>
    <section copy="$S" hide="$h">c <boolean name="h">$b</boolean></section>
    <section extend="$S" hide="$h">e <boolean name="h">$b</boolean></section>
    <module copy="$m" hide="$h">mc <boolean name="h">$b</boolean></module>
    <section hide="$h">w <boolean name="h">$b</boolean></section>
expect: { shows: "o x false [false] o c false o e false x mc false w false" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "o x false [true]" }
```

```yaml case
name: a module attribute given a reference to its own name reads the number written inside the copy, or beside it, not the module's
doenetML: |
    <setup><module name="g"><moduleAttributes><number name="xmin">-10</number><number name="xmax">10</number></moduleAttributes><p name="p">$xmin, $xmax</p></module></setup>
    <section name="T"><module name="m2" copy="$g" xmin="$xmin"><number name="xmin">7</number></module></section>
    <section name="U"><setup><number name="xmin">-3</number></setup><module name="m3" copy="$g" xmin="$xmin"/></section>
expect: { shows: "7, 10 7 -3, 10", showsOf: [{ name: T.m2.p, shows: "7, 10" }, { name: U.m3.p, shows: "-3, 10" }] }
```

```yaml case
name: a paragraph added inside a copy or an extend of a section finds a text beside the section, and the section's own by its name
doenetML: |
    <section name="S"><text name="h">inner</text></section>
    <section name="T"><text name="h">outer</text>
    <section name="S2" copy="$S"><p>$h $S2.h</p></section>
    <section name="S3" extend="$S"><p>$h $S3.h</p></section>
    <section copy="$S"><p>$h</p></section></section>
expect: { shows: "inner outer inner outer inner inner outer inner inner outer" }
```

```yaml case
name: a name in a paragraph added inside a copy that both the source and a text beside it have is ambiguous, an error at the reference
principle: [DIAGNOSTICS-2.7]
doenetML: |
    <section name="S"><text name="h">inner</text></section>
    <text name="h">outer</text>
    <section name="S2" copy="$S"><p>$h</p><p>$S2.h</p></section>
expect:
    shows: "inner outer inner ⟦⟧ inner"
    diagnostics: [{ level: error, marks: "$h" }]
```

```yaml case
name: a name in a paragraph added inside a copy that only the source has is the source's input, as the reader types in it
doenetML: |
    <section name="S"><textInput name="h" prefill="original"/></section>
    <section name="S2" copy="$S"><p name="q">$h|$S2.h</p></section>
expect: { showsOf: [{ name: S2.q, shows: "original|original" }] }
steps:
    - do: typeText
      name: S.h
      value: changed
      expect: { showsOf: [{ name: S2.q, shows: "changed|original" }] }
```

```yaml case
name: a name in what is added inside a copy of a paragraph or a list finds the math beside the copy, and the paragraph's own by its name
doenetML: |
    <p name="L"><math name="h">1</math> <math>2</math></p><list name="ML" type="math"><math name="h">1</math><math>2</math></list>
    <section name="T"><setup><math name="h">5</math></setup>
    <p name="L2" copy="$L">|$h|$L2.h</p><p>[<list name="ML2" copy="$ML"><math name="q">$h</math></list>] $ML2.q</p></section>
expect: { shows: "1 2 1, 2 1 2|5|1 [1, 2, 5] 5" }
```

```yaml case
name: a name in the arguments of a function reference that names nothing is found through an enclosing name and by an extend, and is found first beside the reference
doenetML: |
    <section name="g"><p name="p">[$$f(<math name="m">x</math>)] [$g.m] [<math extend="$m"/>]</p></section>
    <section><math name="n">y</math><p name="q">[$$f(<math name="n">z</math>)] [$n]</p></section>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [x] [x]" }, { name: q, shows: "[⟦⟧] [z]" }]
    diagnostics:
        - { level: error, marks: '$$f(<math name="m">x</math>)', quotes: ['$$f(<math name="m">x</math>)'], code: doenet-e0104 }
        - { level: error, marks: '$$f(<math name="n">z</math>)', quotes: ['$$f(<math name="n">z</math>)'], code: doenet-e0104 }
```

```yaml case
name: a name in the arguments of a function reference that names nothing makes the same name ambiguous beside it and from further out, as one in a setup there does
doenetML: |
    <section><math name="m">y</math><p>[$$f(<math name="m">x</math>)]</p><p name="p">[$m]</p></section>
    <section><math name="n">y</math><p>[<setup><math name="n">x</math></setup>]</p><p name="q">[$n]</p></section>
    <p name="r"><math name="k">y</math>[$$f(<math name="k">z</math>)] [$k]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[⟦⟧]" }, { name: r, shows: "y[⟦⟧] [⟦⟧]" }]
    diagnostics:
        - { level: error, marks: '$$f(<math name="m">x</math>)', code: doenet-e0104 }
        - { level: error, marks: $m, quotes: [$m], code: doenet-e0105 }
        - { level: error, marks: $n, quotes: [$n], code: doenet-e0105 }
        - { level: error, marks: '$$f(<math name="k">z</math>)', code: doenet-e0104 }
        - { level: error, marks: $k, quotes: [$k], code: doenet-e0105 }
```

```yaml case
name: a group, and a name in it or in a case, in the arguments of a function reference that names nothing are named from beside it
doenetML: |
    <p>[$$f(<group name="k"><math name="m">2</math></group>)] [$k] [$k.m]</p>
    <p>[$$f(<conditionalContent><case condition="true"><math name="w">3</math></case></conditionalContent>)] [$w]</p>
expect:
    shows: "[⟦⟧] [2] [2] [⟦⟧] [3]"
    diagnostics:
        - { level: error, marks: '$$f(<group name="k"><math name="m">2</math></group>)', code: doenet-e0104 }
        - { level: error, marks: '$$f(<conditionalContent><case condition="true"><math name="w">3</math></case></conditionalContent>)', code: doenet-e0104 }
```

```yaml case
name: an attribute on a copy of a module names what is written beside the copy, not what the module holds under those names, through an index and a function too, and follows an input
doenetML: |
    <setup><module name="g"><moduleAttributes><number name="xmin">-10</number><number name="xmax">10</number></moduleAttributes><setup><number name="w">100</number><number name="i">1</number><function name="f">x+100</function></setup><p name="p">$xmin, $xmax</p></module></setup>
    <section name="A"><setup><math name="xmax">4</math><number name="w">-5</number></setup><mathInput name="mi" bindValueTo="$xmax"/><module name="m" copy="$g" xmin="$w" xmax="$xmax"/><module name="m2" copy="$g" xmin="-$xmax" xmax="$w+20"/></section>
    <section name="B"><setup><list type="number" name="xmin">7 8 9</list><number name="i">3</number><function name="f">x^2</function></setup><module name="m" copy="$g" xmin="$xmin[$i]" xmax="$$f(3)"/></section>
expect: { showsOf: [{ name: A.m.p, shows: "-5, 4" }, { name: A.m2.p, shows: "-4, 15" }, { name: B.m.p, shows: "9, 9" }] }
steps:
    - do: typeMath
      name: A.mi
      value: "7"
      expect: { showsOf: [{ name: A.m.p, shows: "-5, 7" }, { name: A.m2.p, shows: "-7, 15" }, { name: B.m.p, shows: "9, 9" }] }
expectedFailures:
    cells:
        ref: "#5761"
        reason: "an expression reads the names the module holds, so what follows it is wrong"
        fails:
            - "after the load: A.m2.p shows"
            - "after the load: B.m.p shows"
            - "after step 1 (typeMath): A.m2.p shows"
            - "after step 1 (typeMath): B.m.p shows"
```

```yaml case
name: a module attribute given a reference to its own name reads a repeat's value, the attribute of the module around it, or a group beside it
doenetML: |
    <setup><module name="g"><moduleAttributes><number name="xmin">-10</number></moduleAttributes><p name="p">$xmin</p></module>
    <module name="n"><moduleAttributes><number name="xmin">-1</number></moduleAttributes><module name="m" copy="$g" xmin="$xmin"/></module></setup>
    <repeatForSequence name="r" from="1" to="2" valueName="xmin"><module name="m" copy="$g" xmin="$xmin"/></repeatForSequence>
    <section name="N"><module name="n1" copy="$n"/><module name="n2" copy="$n" xmin="-2"/></section>
    <section name="A"><setup><group name="xmin"><number>-3</number></group></setup><module name="m" copy="$g" xmin="$xmin"/></section>
expect:
    showsOf:
        - { name: "r[1].m.p", shows: "1" }
        - { name: "r[2].m.p", shows: "2" }
        - { name: N.n1.m.p, shows: "-1" }
        - { name: N.n2.m.p, shows: "-2" }
        - { name: A.m.p, shows: "-3" }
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
- a property reads what it is made from, so `$n.hide` in the content of `n` reads `n`'s `hide`, not
  its content, and is no cycle, nor is a display setting there (`$x.displayDigits`); and an input
  reads its starting value (`prefill`, `bindValueTo`);
- a tag's `hide`, `fixed` or `fixLocation` reads what it names, and what is inside the tag takes the
  tag's, so one that reads the same setting of something inside its tag is a cycle;
- an index into a list reads the entry it names, and, to find its place, the children before it
  whose count of entries can vary (a sequence, a list, a repeat); a child that is one entry whatever
  its value (a value tag, a reference to a property of one value or to an entry, an index from a
  value, a math input) isn't read for that. So an entry may read another entry of its own list,
  before or after it;
- a point's coordinate reads what it is written with, not the point's other coordinates, so `$P.x`
  written as the second coordinate of `P` is no cycle, also where a constraint moves each coordinate
  on its own (`<constrainToGraph/>`);
- a section's number reads what decides how many sections come before it.

An object's own label is not its content, nor part of its value. So a label may read its object, bare
or inside a child the label takes, such as an `<em>`: a point shows its coordinates there, a line its
equation, and a circle, which has no value to show there, is an error, with a blank (VALUES-1.4). It
may also read an extend of the object, a group that holds the object alone, which stands for it
(LISTS-2.4), and a paragraph or another container that shows an extend. Inside a
child the label doesn't take, such as a `<section>`, a reference to the object is an error; whether as
a cycle or as another error is not specified. A child a tag doesn't take is no part of it either: a
math written in an `<evaluate>` that reads the `<evaluate>` is only the warning about the misplaced
child (DIAGNOSTICS-2.1). A reference to a container written inside it is an error, a `<setup>`'s too,
and so is one there to what shows the container again: a group, an iteration, an extend or a collect
that holds it. That holds in the label of an object the container holds too. Only what the author writes in the
container counts, so a copy, in the label, of a text or a math that reads the container is no cycle: it
shows what a reference to that text or math shows there. For a container with no value a text can read,
such as a `<p>` or a `<div>`, that is a blank, with the one error at the text's own reference, a type
mismatch (REFERENCES-1.3).
A reference inside one branch reads only that branch's names.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">$m+1</math><p>a</p>` | an error at `$m` (`e0005`), and `a` shows |
| `<math name="z" extend="$z"/><p>a</p>` | an error at `$z` |
| `<number name="n">$n.value</number><p>a</p>` | an error at `$n.value` |
| `<number name="n" convertBoolean>$n.hide</number>` | shows `0`: `hide` isn't made from the content |
| `<graph><point name="P">(1, $P.x)<constrainToGraph/></point></graph>` | no error: `P` is at (1, 1) |
| `<list name="L"><number>3</number><number>$L[1]+1</number></list>` | shows `3, 4` |
| `<list name="l">1 2 $l.numItems</list>` | shows `1, 2, 3`: `$l.numItems` is one entry whatever its value |
| `<list name="L"><number>$L[2]</number><number>$L[1]</number></list><p>a</p>` | an error at `$L[2]` and at `$L[1]` |
| `<graph><point name="P">(1,2)<label>$P</label></point></graph><p>$P</p>` | shows `[graph] (1, 2)` |
| `<number name="x">1 + $x.displayDigits</number>` | shows `4` |
| `<setup name="s"><math>$s</math></setup><p>a</p>` | an error at `$s`, and `a` shows |
| `<repeatForSequence to="$s.sectionNumber"><section/></repeatForSequence><section name="s"/>` | an error at `$s.sectionNumber` |
| `<module name="g" xmin="$p"><moduleAttributes><number name="xmin">1</number></moduleAttributes><number name="p">$xmin</number></module><p>a</p>` | an error at `$p` |
| `<module name="g"><moduleAttributes><number name="xmin">1</number></moduleAttributes><p>$xmin</p></module><module copy="$g" name="m4" xmin="$m4.xmin"/><p>a</p>` | an error at `$m4.xmin` |

**Exceptions.** Which component a cycle the load can't find is blamed on, and how it is reported:
DIAGNOSTICS-2.5. A choice reading another: CHOICES-2.7.

**Why.** A cycle has no value to show; finding it at load, at the references the author wrote,
keeps one mistake from stopping the document.

**Related.** DIAGNOSTICS-2.5, NAMES-1.5, CHOICES-2.7, LISTS-1.2.

**Status.** Known violations: #5850 (the JavaScript core: an index from an input that can reach what holds it is an
error only once it does), #3311 (the cells core: a circle read in its own label is a warning),
#3071 (a cycle that appears only after an update, or a sixth
independent one at load, stops the document), #2854 (`disabled` and `styleNumber` cycles report one
of two; an index into an extend of a `<module>`, and a copy of a `<callAction>` with its label, run
away), #2699 (a property reference leading back to a list is found only as the document runs), #3233
(`xmin="$m4.xmin"` on a copy of a module stops the document), #4623 (the JavaScript core:
`$l.numItems` written in `l` is a cycle), #5075 (the JavaScript core reports cycles that aren't: a
section's number read by what makes no section, where a reference to what reads it comes before the
section, not in a `<p>`; the title of a section in a case or an iteration, read before it, not in a
`<p>`; a section's title in the condition of a `<conditionalContent>` inside it; and a section's
number as the text of a paragraph whose `hide` reads that text), #5098 (the JavaScript core marks a
cycle through another attribute of an extend or a copy at the tag, not at the reference), #5145 (the
JavaScript core: an entry read by the index of another entry of its list, or that an input starts
from beside a sequence, is a cycle), #5146 (the JavaScript core: a second error, at a group or a
module made with `extend` or `copy` that holds a reference to itself), #5147 (the JavaScript core:
one error of two for a point held to a line through it), #5129, #5130, #5132, #5134, #5137 and #5149
(the cells core: another error, a warning, an error at the tag or none, for some cycles), #5131 and
#5136 (the cells core: false cycles, through a name in another branch and an index from a fixed
number), #4793 (the JavaScript core: a component's `hide`, `fixed` or `styleNumber` or a display
setting read in its own content is a cycle), #5186 (the JavaScript core: a label that reads its
object in an `<em>`, or a paragraph that shows an extend of the object, is a cycle), #5188 (both
cores: a reference to a `<setup>` in it, a `<controlVectors>`'s `hide` and an index into a
`<collect>` in what it gathers from aren't one error at the reference), #5189 (the cells core: a
math in an `<evaluate>` that reads it is a cycle), #5233 (both cores: a cycle through an `extend` or
a copy is marked at the tag, not at the reference), #5414 (the cells core: a repeat made from a name
in a copy that is a cycle is a second error), #4815 (the JavaScript core: a cycle through a collect is
marked at the collect, not at its `from`), #5517 (the cells core: false cycles in a point's
label, through a group of the point alone, and a sort or a module's extend that is in error), #5516
(the JavaScript core: a sort by `text` of a text that holds the container is a cycle), #5512, #5515
and #5627 (the cells core: a collect in a label and an `<em>` in a text are type mixes, and a `<p>`
named in an option of a select is refused), #5546 (the JavaScript core: nothing at a group, an extend
or an inner collect that a cycle through a collect passes), #5511 (the JavaScript core: a copy, in
a label, of a text that reads the container is a cycle), #479 (the JavaScript core: lines through each
other's points, and a vertex that is another of its polyline's, are cycles), #5775 (the JavaScript core:
so is a line's point that reads `.x` of the line's other point).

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
        - { level: error, marks: $z, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$z"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"z\" extend=\"$z\"/>"'
    cells:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$z"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"z\" extend=\"$z\"/>"'
```

```yaml case
name: a list that copies itself is an error at the reference, and the rest renders
doenetML: |
    <list name="l">1 2</list>
    <list name="c" copy="$c"/>
    <p>$l</p>
expect: { shows: "1, 2 ⟦⟧ 1, 2", diagnostics: [{ level: error, marks: $c }] }
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference"
        fails:
            - 'after the load: no error at "$c"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"c\" copy=\"$c\"/>"'
```

```yaml case
name: a list extending itself, and two lists extending or copying each other, are an error at each reference, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: <list name="a" extend="$a"/><list name="b" extend="$c"/><list name="c" extend="$b"/><list name="d" copy="$e"/><list name="e" copy="$d"/><p>rest</p>
expect:
    shows: "⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧rest"
    diagnostics: [{ level: error, marks: $a }, { level: error, marks: $c }, { level: error, marks: $b }, { level: error, marks: $e }, { level: error, marks: $d }]
expectedFailures:
    js:
        ref: "#5233"
        reason: "each error is at the tag, not at the reference"
        fails:
            - 'after the load: no error at "$a"'
            - 'after the load: no error at "$c"'
            - 'after the load: no error at "$b"'
            - 'after the load: no error at "$e"'
            - 'after the load: no error at "$d"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"a\" extend=\"$a\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"b\" extend=\"$c\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"c\" extend=\"$b\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"d\" copy=\"$e\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"e\" copy=\"$d\"/>"'
    cells:
        ref: "#5233"
        reason: "each error is at the tag, not at the reference"
        fails:
            - 'after the load: no error at "$a"'
            - 'after the load: no error at "$c"'
            - 'after the load: no error at "$b"'
            - 'after the load: no error at "$e"'
            - 'after the load: no error at "$d"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"a\" extend=\"$a\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"b\" extend=\"$c\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"c\" extend=\"$b\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"d\" copy=\"$e\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list name=\"e\" copy=\"$d\"/>"'
```

```yaml case
name: a math written with copyWithState of itself or of a math reading it, or made from the group it is in, is an error at each reference, and the rest renders
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
doenetML: |
    <math name="z" copyWithState="$z"/><math name="a" copyWithState="$b"/><math name="b">$a</math>
    <group name="g"><math copy="$g"/></group><group name="h"><math copyWithState="$h"/></group><group name="k"><math extend="$k"/></group>
    <p name="p">rest</p>
expect:
    showsOf: [{ name: p, shows: rest }]
    diagnostics: [{ level: error, marks: $z }, { level: error, marks: $b }, { level: error, marks: $a }, { level: error, marks: $g }, { level: error, marks: $h }, { level: error, marks: $k }]
expectedFailures:
    js:
        ref: "#5233"
        reason: "each error is at the tag, not at the reference, but the one at a bare reference"
        fails:
            - 'after the load: no error at "$z"'
            - 'after the load: no error at "$b"'
            - 'after the load: no error at "$g"'
            - 'after the load: no error at "$h"'
            - 'after the load: no error at "$k"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"z\" copyWithState=\"$z\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"a\" copyWithState=\"$b\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math copy=\"$g\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math copyWithState=\"$h\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k\"/>"'
    cells:
        ref: "#5233"
        reason: "each error is at the tag, not at the reference, and the math that reads the copy is a blank with none"
        fails:
            - 'after the load: no error at "$z"'
            - 'after the load: no error at "$b"'
            - 'after the load: no error at "$a"'
            - 'after the load: no error at "$g"'
            - 'after the load: no error at "$h"'
            - 'after the load: no error at "$k"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"z\" copyWithState=\"$z\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"a\" copyWithState=\"$b\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math copy=\"$g\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math copyWithState=\"$h\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k\"/>"'
```

```yaml case
name: a section holding a copy of itself is one error at the copy's reference, and a repeat made from a name reached through the copy reports nothing more
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
doenetML: |
    <section name="S"><text>t</text><repeat name="r" for="1 2" valueName="v"><text>a$v</text></repeat><section name="T" copy="$S"/></section>
    <repeat extend="$T.r"/><p name="p">rest</p>
expect:
    showsOf: [{ name: p, shows: rest }]
    diagnostics: [{ level: error, marks: $S }]
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference"
        fails:
            - 'after the load: no error at "$S"'
            - 'after the load: unexpected error doenet-e0005 at "<section name=\"T\" copy=\"$S\"/>"'
    cells:
        ref: "#5233, #5414"
        reason: "the error is at the tag, not at the reference; the repeat is a second error"
        fails:
            - 'after the load: no error at "$S"'
            - 'after the load: unexpected error doenet-e0005 at "<section name=\"T\" copy=\"$S\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$T.r\"/>"'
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
doenetML: <list name="L"><number>$L[2]</number><number>$L[1]</number></list><list name="M"><math>$M[2]+1</math><math>$M[1]</math></list><p>a</p>
expect:
    diagnostics:
        - { level: error, marks: "$L[2]", code: doenet-e0005 }
        - { level: error, marks: "$L[1]", code: doenet-e0005 }
        - { level: error, marks: "$M[2]", code: doenet-e0005 }
        - { level: error, marks: "$M[1]", code: doenet-e0005 }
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
```

```yaml case
name: a reference to a point inside a boolean, a number or a point in its own label is no cycle; the boolean and the number are errors, as for any point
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
        - { level: error, marks: $viaBoolean }
        - { level: error, marks: $viaNumber }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning for the boolean, with no error box, and nothing for the number"
        fails:
            - 'no error at "$viaBoolean"'
            - 'no error at "$viaNumber"'
            - 'unexpected warning doenet-w0203 at "$viaBoolean"'
    cells:
        ref: "#3311"
        reason: "a warning for the boolean, with no error box, and nothing for the number"
        fails:
            - 'no error at "$viaBoolean"'
            - 'no error at "$viaNumber"'
            - 'unexpected warning doenet-w0203 at "$viaBoolean"'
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
```


```yaml case
name: a sequence's exclude that reads its own entry is an error at the reference
doenetML: <p><sequence name="a" hide from="1" to="5" exclude="$a[1]"/></p><p>x</p>
expect:
    shows: "⟦e0005⟧ x"
    diagnostics:
        - { level: error, marks: "$a[1]", code: doenet-e0005 }
```

```yaml case
name: a selection's parameters that read its own picks are an error at each reference
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p>a<selectFromSequence name="s" numToSelect="2" exclude="$s[2]" to="$s[1]"/>b</p><p>c</p>
    <p>d<selectFromSequence name="t" from="1" to="10" numToSelect="2" exclude="2$t[1]"/>e</p>
expect:
    shows: "a⟦⟧⟦⟧b c d⟦⟧e"
    diagnostics:
        - { level: error, marks: "$s[2]", code: doenet-e0005 }
        - { level: error, marks: "$s[1]", code: doenet-e0005 }
        - { level: error, marks: "$t[1]", code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "one error box for the two errors of a tag that isn't made"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3075"
        reason: "one error box for the two errors of a tag that isn't made"
        fails:
            - "after the load: shows"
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
        reason: "a collect of sections is refused"
        fails:
            - 'after the load: no error at "$s.sectionNumber"'
            - "after the load: unexpected error doenet-w0073 at \"componentType=\\\"section\\\"\""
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
        ref: "ADR 0012 (amended 2026-12-23)"
        reason: "accepted divergence: the repeat's count is two whatever the number is, so no loop is reported; only a count that reads a number it decides is a cycle (ADR 0012, amendment of 2026-12-23)"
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
```

```yaml case
name: a point's second coordinate reading its first is no cycle where a constraint moves each coordinate on its own
principle: point.constraints
doenetML: <graph><point name="P">(1, $P.x)<constrainToGraph/></point></graph><p>end</p>
expect:
    shows: "[graph: point] end"
    renders: { P: { coords: [1, 1] } }
steps:
    - { do: drag, name: P, to: [3, 7], expect: { renders: { P: { coords: [3, 3] } } } }
```

```yaml case
name: a component's hide, fixed or styleNumber read in its own content is no cycle
doenetML: <p name="p"><number name="n" convertBoolean>$n.hide</number>|<number name="m" convertBoolean fixed>$m.fixed</number>|<number name="k" styleNumber="3">$k.styleNumber</number></p>
expect: { showsOf: [{ name: p, shows: "0|1|3" }] }
expectedFailures:
    js:
        ref: "#4793"
        reason: "reading a component's own hide, fixed or styleNumber in its content is an error, a cycle"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0005 at "$n.hide"'
            - 'after the load: unexpected error doenet-e0005 at "$m.fixed"'
            - 'after the load: unexpected error doenet-e0005 at "$k.styleNumber"'
```

```yaml case
name: a property of a conditional or a repeat after a section, and an item of a repeat, which read its number but don't decide how many sections come before it, are no cycle before it
principle: PROPERTIES-2.2
doenetML: |
    $cc.hidden $r.numItems $q[1]
    <section name="s"><p>hi $s.sectionNumber</p></section><conditionalContent name="cc" condition="$s.sectionNumber = 2"><p>a</p></conditionalContent><repeatForSequence name="r" to="$s.sectionNumber"><p>b</p></repeatForSequence><repeatForSequence name="q" to="1"><section><title>T</title></section><conditionalContent condition="$s.sectionNumber = 2"><p>c</p></conditionalContent></repeatForSequence>
expect: { shows: "false 2 T c hi 2 a b b T c" }
expectedFailures:
    js:
        ref: "#5075"
        reason: "an error at each reference to the number, and blanks for what reads it"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0005 at "$s.sectionNumber"'
```

```yaml case
name: a section's number that decides how many sections come before it is an error, through a condition in a group
principle: DIAGNOSTICS-2.5
doenetML: |
    <group><conditionalContent condition="$s.sectionNumber = 2"><section/></conditionalContent></group><section name="s"><p name="p">hi</p></section>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics:
        - { level: error, marks: $s.sectionNumber, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#5785"
        reason: "no error"
        fails:
            - 'after the load: no error at "$s.sectionNumber"'
```

```yaml case
name: a text, a conditional, a select and repeats that make no section read the number and the title of a section after them, and follow it as one is added before it
principle: PROPERTIES-2.2
doenetML: |
    <booleanInput name="b"/><section/>
    <text name="t" extend="$s.sectionNumber"/><conditionalContent name="cc"><case condition="$s.sectionNumber = 3"><text>third</text></case><else><text>not third</text></else></conditionalContent>
    <select name="sel"><option><text>$s.title</text></option></select><repeatForSequence name="r" to="$s.ownNumber" valueName="v"><text>$v</text></repeatForSequence>
    <repeat name="q" for="7 8" valueName="w"><conditionalContent condition="$s.sectionNumber = 3">$w</conditionalContent></repeat>
    <conditionalContent condition="$b"><section/></conditionalContent><section name="s"/>
    <p name="p">$t, $cc, $sel|$r|$q</p>
expect: { showsOf: [{ name: p, shows: "2, not third, Section 2|1, 2|" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "3, third, Section 3|1, 2, 3|7, 8" }] } }
```

```yaml case
name: sections made before a section by a repeat, a group, a conditional, a select, a reference or an extend may show its number and title
principle: PROPERTIES-2.2
doenetML: |
    <repeat for="1 2" valueName="v"><section><title>Part $v of $s.title</title></section></repeat><group><section><p>g $s.sectionNumber</p></section></group>
    <conditionalContent condition="true"><section><p>c $s.title</p></section></conditionalContent><select><option><section><title>Before $s.title</title></section></option></select>
    $h<div extend="$d"/><section name="s"><title>Summary</title></section><group name="h"><section><p>h $s.sectionNumber</p></section></group><div name="d"><section><p>d $s.sectionNumber</p></section></div>
expect: { shows: "Part 1 of Summary Part 2 of Summary g 8 c Summary Before Summary h 8 d 8 Summary h 8 d 8" }
```

```yaml case
name: an extend of a section picked by the number of the section after it is one section, whichever it picks
principle: PROPERTIES-2.2
doenetML: |
    <setup><repeatForSequence name="r" length="3" valueName="v"><section><title>Item $v</title></section></repeatForSequence></setup>
    <section name="c" extend="$r[$s.ownNumber]"/><section name="s"/><section name="t"/><p name="p">$c.title|$c.sectionNumber $s.sectionNumber $t.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "Item 2|1 2 3" }] }
expectedFailures:
    cells:
        ref: "#5788"
        reason: "its title reads as the automatic one"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a reference before a section to an item of a repeat, a select or a name in a branch after it, which show its number, is no cycle
principle: PROPERTIES-2.2
doenetML: |
    <section/>$r[1]$r[2].q$sel$cc.x$so.y
    <section name="s"/><repeatForSequence name="r" to="2" valueName="v"><p name="q">item $v of $s.sectionNumber</p></repeatForSequence><select name="sel"><option><section><p>see $s.title</p></section></option></select>
    <conditionalContent name="cc"><case condition="true"><p name="x">x $s.sectionNumber</p></case><else><p name="x">no $s.sectionNumber</p></else></conditionalContent><select name="so"><option><text name="y">y $s.title</text></option></select>
expect: { shows: "item 1 of 3 item 2 of 3 see Section 3 x 3 y Section 3 item 1 of 3 item 2 of 3 see Section 3 x 3 y Section 3" }
expectedFailures:
    js:
        ref: "#5075"
        reason: "an error at the title that a text in the option reads, and a blank before the section"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0005 at "$s.title"'
```

```yaml case
name: a collect of paragraphs, and a polygon's vertices, before the section whose number they read are no cycle
principle: PROPERTIES-2.2
doenetML: |
    <section/><collect from="$r" componentType="p"/>$pg.vertices $pg.vertices[2].x
    <section name="s"/><repeatForSequence name="r" to="$s.ownNumber" valueName="v"><section><p>item $v</p></section></repeatForSequence><graph><polygon name="pg" vertices="(1,2) ($s.ownNumber,3)"/></graph>
expect: { shows: "item 1 item 2 (1, 2), (2, 3) 2 item 1 item 2 [graph]" }
```

```yaml case
name: a sequence and a selection after a section, a part or a problem in a list read its number
principle: PROPERTIES-2.2
doenetML: |
    <section/><section name="s"/><sequence name="a" to="$s.ownNumber"/><selectRandomNumbers name="b" type="discreteUniform" from="$s.ownNumber" to="$s.ownNumber"/><section name="t"/>
    <problem><part/><part name="pt"/><sequence name="c" to="$pt.ownNumber"/><part name="pu"/></problem>
    <problems><problem/><problem name="pr"/></problems><sequence name="d" to="$pr.ownNumber"/>
    <p name="p">$a|$b|$t.sectionNumber|$c|$pu.sectionNumber|$d</p>
expect: { showsOf: [{ name: p, shows: "1, 2|2|3|1, 2|3|1, 2" }] }
```

```yaml case
name: an option's selectWeight reads a number, the number of a section before the select, and, for a select's one option, the number of a section after it
principle: [CHOICES-2.1, CHOICES-2.10, PROPERTIES-2.2]
variants: [1, 2, 3]
doenetML: |
    <setup><number name="z">0</number></setup><section/><section name="s"/>
    <p name="p"><select><option selectWeight="$z"><text>a</text></option><option selectWeight="$s.ownNumber"><text>b</text></option></select></p>
    <group><select><option selectWeight="$t.ownNumber"><section/></option></select></group><section name="t"/><p name="q">$t.ownNumber</p>
expect:
    showsOf: [{ name: p, shows: b }, { name: q, shows: "4" }]
    diagnostics:
        - { level: info, marks: <select><option selectWeight="$z"><text>a</text></option><option selectWeight="$s.ownNumber"><text>b</text></option></select> }
        - { level: info, marks: <select><option selectWeight="$t.ownNumber"><section/></option></select> }
expectedFailures:
    js:
        ref: "#3929"
        reason: "the info is given once per document: the second select has none"
        fails:
            - 'no info at "<select><option selectWeight=\"$t.ownNumber\"><section/></option></select>"'
    cells:
        ref: "#5805"
        reason: "a selectWeight by reference is an error at the select, which selects nothing"
        fails:
            - "p shows"
            - "q shows"
            - 'no info at "<select><option selectWeight=\"$z\"><text>a</text></option><option selectWeight=\"$s.ownNumber\"><text>b</text></option></select>"'
            - 'no info at "<select><option selectWeight=\"$t.ownNumber\"><section/></option></select>"'
            - 'unexpected error cells-banned at "<select><option selectWeight=\"$z\"><text>a</text></option><option selectWeight=\"$s.ownNumber\"><text>b</text></option></select>"'
            - 'unexpected error cells-banned at "<select><option selectWeight=\"$t.ownNumber\"><section/></option></select>"'
```

```yaml case
name: an index from an input into a repeat in its own template, which could reach the paragraph that holds it, is an error at the reference at load, in a copy too
principle: [NAMES-1.7, DIAGNOSTICS-1.1]
doenetML: |
    <mathInput name="n" prefill="1"/>
    <group name="g"><repeat name="r" for="1 2" valueName="v"><conditionalContent><case condition="$v=1"><text>one</text></case><else><p>hi [$r[$n]]</p></else></conditionalContent></repeat></group><group copy="$g"/>
    <p name="end">end</p>
expect: &e { showsOf: [{ name: end, shows: end }], diagnostics: [{ level: error, marks: "$r[$n]" }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: *e }
expectedFailures:
    js:
        ref: "#5850"
        reason: "no error at load, and a warning once the index names the paragraph"
        fails:
            - 'no error at "$r[$n]"'
            - 'after step 1 (typeMath): unexpected warning doenet-e0005 at "$r[$n]"'
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.3]
name: a triangle's first vertex may read its second, written or filled in by default, and a drag of either runs back through it
doenetML: |
    <graph><triangle name="t" vertices="($t.vertices[2].y,$t.vertices[2].x) (3,5) (-5,2)"/><triangle name="u" vertices="($u.vertices[2].y,$u.vertices[2].x)"/></graph>
expect:
    renders: { t: { vertices: [[5, 3], [3, 5], [-5, 2]] }, u: { vertices: [[0, 1], [1, 0], [0, 0]] } }
steps:
    - { do: drag, name: t, part: 1, to: [4, 1], expect: { renders: { t: { vertices: [[4, 1], [1, 4], [-5, 2]] } } } }
    - { do: drag, name: t, part: 2, to: [0, 2], expect: { renders: { t: { vertices: [[2, 0], [0, 2], [-5, 2]] } } } }
    - { do: drag, name: u, part: 1, to: [4, 1], expect: { renders: { u: { vertices: [[4, 1], [1, 4], [0, 0]] } } } }
expectedFailures:
    js:
        ref: "#479"
        reason: "a cycle"
        fails:
            - "after the load: renders t: it is drawn"
            - "after the load: renders u: it is drawn"
            - 'after the load: unexpected error doenet-e0005 at "$t.vertices[2].y"'
            - 'after the load: unexpected error doenet-e0005 at "$u.vertices[2].y"'
            - "after step 1 (drag): Error: a <_error> has no part 1 to drag"
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.2]
name: three line segments, each with an endpoint that is a point extending the next one's other endpoint, are no cycle, and a drag moves both segments an endpoint is on
doenetML: |
    <graph>
      <lineSegment name="l1" endpoints="$p2 (1,0)"/><lineSegment name="l2" endpoints="$p3 (3,2)"/><lineSegment name="l3" endpoints="$p1 (-1,4)"/>
      <point name="p1" extend="$l1.endpoints[2]"/><point name="p2" extend="$l2.endpoints[2]"/><point name="p3" extend="$l3.endpoints[2]"/>
    </graph>
expect:
    renders: { l1: { endpoints: [[3, 2], [1, 0]] }, l2: { endpoints: [[-1, 4], [3, 2]] }, l3: { endpoints: [[1, 0], [-1, 4]] } }
steps:
    - { do: drag, name: p1, to: [2, 2], expect: { renders: { l1: { endpoints: [[3, 2], [2, 2]] }, l3: { endpoints: [[2, 2], [-1, 4]] } } } }
    - { do: drag, name: l1, part: 1, to: [5, 5], expect: { renders: { l1: { endpoints: [[5, 5], [2, 2]] }, l2: { endpoints: [[-1, 4], [5, 5]] } } } }
    - { do: drag, name: l3, to: [[3, 3], [0, 5]], expect: { renders: { l1: { endpoints: [[5, 5], [3, 3]] }, l2: { endpoints: [[0, 5], [5, 5]] }, l3: { endpoints: [[3, 3], [0, 5]] } } } }
expectedFailures:
    js:
        ref: "#479"
        reason: "a cycle"
        fails:
            - "after the load: renders l1: it is drawn"
            - "after the load: renders l3: endpoints"
            - 'after the load: unexpected error doenet-e0005 at "$p2"'
            - "after step 1 (drag): renders l1: it is drawn"
            - 'after step 1 (drag): unexpected error doenet-e0005 at "$p2"'
            - "after step 2 (drag): Error: a <_error> has no part 1 to drag"
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.3]
name: a segment's second endpoint may be its first's coordinates swapped, and a point that reads one coordinate of either passes its drag back to the first
doenetML: |
    <graph>
      <lineSegment name="l" endpoints="(1,2) ($l.endpoints[1][2],$l.endpoints[1][1])"/>
      <point name="a" x="$l.endpoints[1][1]" y="3"/><point name="b">($l.endpoints[2].x,4)</point><point name="c">(4,$l.endpoints[2].y)</point>
    </graph>
expect: { renders: { l: { endpoints: [[1, 2], [2, 1]] }, a: { coords: [1, 3] }, b: { coords: [2, 4] }, c: { coords: [4, 1] } } }
steps:
    - { do: drag, name: a, to: [5, 3], expect: { renders: { l: { endpoints: [[5, 2], [2, 5]] } } } }
    - { do: drag, name: b, to: [7, 4], expect: { renders: { l: { endpoints: [[5, 7], [7, 5]] } } } }
    - { do: drag, name: c, to: [4, -1], expect: { renders: { l: { endpoints: [[-1, 7], [7, -1]] } } } }
```

---

```yaml case
name: entries reading earlier entries follow a value typed into the first
doenetML: |
    <list name="L"><number>3</number><number>$L[1]+1</number><number>$L[1]+$L[2]</number></list>
    <mathInput name="mi" bindValueTo="$L[1]"/><p>$L[3]</p>
expect: { shows: "3, 4, 7 [3] 7" }
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect: { shows: "7, 8, 15 [7] 15" }
```

```yaml case
name: a reference written as a piece may read another entry of its list, in a list of each type
doenetML: <p><list name="m">1 $m[1]</list> <list name="n" type="number">$n[2] 5</list> <list name="t" type="text">a $t[1]</list> <list name="b" type="boolean">true $b[1]</list></p>
expect: { shows: "1, 1 5, 5 a, a true, true" }
```

```yaml case
name: a math is one entry, so it may read an entry before it or after it
doenetML: <p><list name="l"><math>3</math><math simplify>$l[1]+1</math><math>$l[1]+1</math></list> <list name="n" type="number"><number>3</number><math>$n[1]+1</math> 7</list> <list name="k"><math simplify>$k[2]+1</math><math>5</math></list> <list name="j" type="number"><math>$j[2]+1</math><number>5</number></list></p>
expect: { shows: "3, 4, 3 + 1 3, 4, 7 6, 5 6, 5" }
```

```yaml case
name: two lists, each reading an entry of the other
doenetML: <p><list name="a" type="number">1 $b[1]</list>; <list name="b" type="number">2 $a[1]</list></p>
expect: { shows: "1, 2; 2, 1" }
```

```yaml case
name: an entry after a sequence, a nested list or a repeat may read an entry before them, as the sequence changes its count
doenetML: |
    <mathInput name="k" prefill="2"/>
    <p><list name="s" type="number"><number>1</number><sequence length="$k"/><number>$s[1]+5</number></list></p>
    <p><list name="t" type="text"><text>z</text><sequence type="letters" length="$k"/> <text>$t[1]</text></list></p>
    <p><list name="m"><math>1</math><list><math>2</math><math>3</math></list><math simplify>$m[1]+7</math></list></p>
    <p><list name="r" type="number"><number>1</number><repeat for="1 2" valueName="v"><number>$v</number></repeat><number>$r[1]+5</number></list></p>
    <p>$s[4] $t[4] $m[4] $r[4]</p>
expect: { shows: "[2] 1, 1, 2, 6 z, a, b, z 1, 2, 3, 8 1, 1, 2, 6 6 z 8 6", diagnostics: [{ level: info, marks: "$s[4]" }, { level: info, marks: "$t[4]" }, { level: info, marks: 'length="$k"' }, { level: info, marks: 'length="$k"' }] }
steps:
    - do: typeMath
      name: k
      value: "3"
      expect: { shows: "[3] 1, 1, 2, 3, 6 z, a, b, c, z 1, 2, 3, 8 1, 1, 2, 6 3 c 8 6" }
    - do: typeMath
      name: k
      value: "0"
      expect:
          shows: "[0] 1, 6 z, z 1, 2, 3, 8 1, 1, 2, 6 ＿ ＿ 8 6"
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "an index past the end, decided by a value, has no info; no info at load where a reader could cause it"
        fails:
            - 'no info at "$s[4]"'
            - 'no info at "$t[4]"'
            - 'no info at "length=\"$k\""'
    cells:
        ref: "#5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$s[4]"'
            - 'no info at "$t[4]"'
            - 'no info at "length=\"$k\""'
```

```yaml case
name: an entry before a sequence may read an earlier entry, and one the sequence after it gives, a blank while it is empty
doenetML: |
    <mathInput name="k" prefill="0"/>
    <p><list name="l" type="number">1 <number>$l[1]+1</number> <number>$l[4]</number> <sequence length="$k"/></list></p>
    <p><list name="t" type="text">a <text>$t[1]</text> <text>$t[4]</text> <sequence type="letters" length="$k"/></list></p>
expect:
    shows: "[0] 1, 2, ＿ a, a, ＿"
    diagnostics:
        - { level: info, marks: "$l[4]" }
        - { level: info, marks: "$t[4]" }
        - { level: info, marks: 'length="$k"' }
        - { level: info, marks: 'length="$k"' }
steps:
    - do: typeMath
      name: k
      value: "2"
      expect: { shows: "[2] 1, 2, 1, 1, 2 a, a, a, a, b" }
    - do: typeMath
      name: k
      value: "0"
      expect:
          shows: "[0] 1, 2, ＿ a, a, ＿"
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "an index past the end, decided by a value, has no info; no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[4]"'
            - 'no info at "$t[4]"'
            - 'no info at "length=\"$k\""'
    cells:
        ref: "#5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[4]"'
            - 'no info at "$t[4]"'
            - 'no info at "length=\"$k\""'
```

```yaml case
name: a reference to a property of one value is one entry, so an entry after it may read it
doenetML: |
    <mathInput name="mi" prefill="3"/><point name="P">($mi, 4)</point><text name="s">hi</text>
    <p><list name="L" type="number">$P.x <number>$L[1]+1</number></list> <list name="T" type="text">$s.value <text>$T[1]</text></list></p>
expect: { shows: "[3] (3, 4) hi 3, 4 hi, hi", diagnostics: [{ level: info, marks: '<point name="P">($mi, 4)</point>' }] }
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect: { shows: "[7] (7, 4) hi 7, 8 hi, hi" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<point name=\"P\">($mi, 4)</point>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<point name=\"P\">($mi, 4)</point>"'
```

```yaml case
name: an index from a value is one entry, so an entry after it may read it
doenetML: |
    <mathInput name="mi" prefill="1"/><p><list name="o" type="number">5 6</list></p>
    <p><list name="L" type="number">$o[$mi] <number>$L[1]+1</number></list></p>
expect: { shows: "[1] 5, 6 5, 6", diagnostics: [{ level: info, marks: "$o[$mi]" }] }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[2] 5, 6 6, 7" }
    - do: typeMath
      name: mi
      value: "5"
      expect:
          shows: "[5] 5, 6 ＿, ＿"
    - do: typeMath
      name: mi
      value: "1"
      expect: { shows: "[1] 5, 6 5, 6" }
expectedFailures:
    js:
        ref: "#1499"
        reason: "an index past the end, decided by a value, has no info"
        fails:
            - 'no info at "$o[$mi]"'
```

```yaml case
principle: LISTS-1.7
name: a math whose value is a list is one entry, so an entry after it may read one before it
doenetML: |
    <convertSetToList name="m">{2, 3}</convertSetToList>
    <p><list name="l"><math>1</math>$m<math simplify>$l[1]+5</math></list>|$l[3]|$l[2]|$l.numItems</p>
expect: { shows: "2, 3 1, 2, 3, 6|6|2, 3|3" }
```

```yaml case
principle: LISTS-1.7
name: a math input in a list is one entry, and may start from an entry of that list
doenetML: |
    <p><list name="l"><math>1</math>$mi<math simplify>$l[1]+5</math></list>|$l[3]|$l.numItems</p>
    <mathInput name="mi" prefill="$l[1]"/>
expect: { shows: "1, 1, 6|6|3 [1]" }
steps:
    - do: typeMath
      name: mi
      value: "7,8"
      expect:
          shows: "1, ＿, 6|6|3 [7,8]"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes when a list is typed into a plain input"
        fails:
            - 'after step 1 (typeMath): unexpected info doenet-i0066 at "<mathInput name=\"mi\" prefill=\"$l[1]\"/>"'
```

```yaml case
name: a point or a vector in a list may read a coordinate of an entry before it, and follows it
doenetML: |
    <p name="pp"><list name="pl" type="point"><point>(1,2)</point><point>(<math>$pl[1].x</math>, 5)</point><point>($pl[2].y, $pl[1].y)</point></list></p>
    <p name="pv"><list name="vl" type="vector"><vector>(1,2)</vector><vector>(<math>$vl[1].x</math>, 5)</vector></list></p>
    <mathInput name="a" bindValueTo="$pl[1].x"/><mathInput name="b" bindValueTo="$vl[1].x"/>
expect:
    shows: "(1, 2), (1, 5), (5, 2) (1, 2), (1, 5) [1][1]"
    showsOf: [ { name: pp, shows: "(1, 2), (1, 5), (5, 2)" } ]
steps:
    - do: typeMath
      name: a
      value: "4"
      expect:
          shows: "(4, 2), (4, 5), (5, 2) (1, 2), (1, 5) [4][1]"
          showsOf: [ { name: pp, shows: "(4, 2), (4, 5), (5, 2)" } ]
    - do: typeMath
      name: b
      value: "4"
      expect:
          shows: "(4, 2), (4, 5), (5, 2) (4, 2), (4, 5) [4][4]"
          showsOf: [ { name: pp, shows: "(4, 2), (4, 5), (5, 2)" } ]
```

```yaml case
name: a point in a list reading its own coordinate is a cycle
doenetML: <list name="pl" type="point"><point>(<math>$pl[1].y</math>, 5)</point></list><p>a</p>
expect:
    diagnostics:
        - { level: error, marks: "$pl[1].y", code: doenet-e0005 }
```

```yaml case
principle: DIAGNOSTICS-1.1
name: an entry may read an entry that a nested list, a sequence, a repeat or a reference to a list before it gives, its place found from the counts the DoenetML writes
doenetML: |
    <list name="k">7 8</list>
    <p><list name="l0">1 <list>5 6</list> <math simplify>$l0[3]+10</math></list></p>
    <p><list name="n0" type="number">1 <list type="number">5 6</list> <number>$n0[3]+10</number></list></p>
    <p><list name="l1">1 <sequence length="2"/> <math simplify>$l1[3]+10</math></list></p>
    <p><list name="l2">1 <sequence from="4" to="6"/> <math simplify>$l2[4]+10</math></list></p>
    <p><list name="l3">1 <repeat for="3 4" valueName="v"><math simplify>$v+1</math></repeat> <math simplify>$l3[3]+10</math></list></p>
    <p><list name="l4">1 $k <math simplify>$l4[3]+10</math></list></p>
    <p><list name="l5">1 <repeat for="$k" valueName="v"><math>$v</math></repeat> <math simplify>$l5[3]+10</math></list></p>
    <p><list name="l6">1 <list>5 <math simplify>$l6[1]+1</math></list> <math simplify>$l6[3]+10</math></list></p>
    <p><list name="ls"><sequence length="2"/><math>3</math><math simplify>$ls[3]+1</math></list></p>
expect: { shows: "7, 8 1, 5, 6, 16 1, 5, 6, 16 1, 1, 2, 12 1, 4, 5, 6, 16 1, 4, 5, 15 1, 7, 8, 18 1, 7, 8, 18 1, 5, 2, 12 1, 2, 3, 4" }
```

```yaml case
name: a sequence's length or a repeat's for that reads the list holding it is a cycle, and the rest renders
doenetML: |
    <list name="a">1 <sequence length="$a[1]"/></list>
    <list name="b"><sequence length="$b[3]"/> 1 2 3</list>
    <list name="c">1 <repeat for="$c" valueName="v"><math>$v</math></repeat></list>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: "$a[1]", code: doenet-e0005 }
        - { level: error, marks: "$b[3]", code: doenet-e0005 }
        - { level: error, marks: $c, code: doenet-e0005 }
```

```yaml case
name: a list made from the list it is an item of, or from one made from that, is a cycle, and one item of a list may read another
doenetML: |
    <list name="a">1 <list extend="$a"/></list>
    <list name="b">1 <list extend="$c"/></list>
    <list name="c">2 <list extend="$b"/></list>
    <p name="end"><list name="d">1 <repeat name="r" for="1 2" valueName="v"><math>$v+1</math></repeat> <repeat for="$d.r" valueName="w"><math>$w</math></repeat></list></p>
expect:
    showsOf: [{ name: end, shows: "1, 1 + 1, 2 + 1, 1 + 1, 2 + 1" }]
    diagnostics:
        - { level: error, marks: $a, code: doenet-e0005 }
        - { level: error, marks: $c, code: doenet-e0005 }
        - { level: error, marks: $b, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$a"'
            - 'after the load: no error at "$c"'
            - 'after the load: no error at "$b"'
            - 'after the load: unexpected error doenet-e0005 at "<list extend=\"$a\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list extend=\"$c\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list extend=\"$b\"/>"'
    cells:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$a"'
            - 'after the load: no error at "$c"'
            - 'after the load: no error at "$b"'
            - 'after the load: unexpected error doenet-e0005 at "<list extend=\"$a\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list extend=\"$c\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<list extend=\"$b\"/>"'
```

```yaml case
principle: [LISTS-1.2, list.typed-tags]
name: a list's own numItems written in it is one entry, in a typed list too, and two lists reading each other are a cycle at each reference
doenetML: |
    <p name="p1"><list name="l">1 2 $l.numItems</list></p>
    <p name="p2"><mathList name="m">1 $m.numItems</mathList></p>
    <list name="a">$b</list><list name="b">$a</list>
    <p name="end">end</p>
expect:
    showsOf:
        - { name: p1, shows: "1, 2, 3" }
        - { name: p2, shows: "1, 2" }
        - { name: end, shows: "end" }
    diagnostics:
        - { level: warning, marks: <mathList name="m">1 $m.numItems</mathList>, code: doenet-w0267 }
        - { level: error, marks: $b, code: doenet-e0005 }
        - { level: error, marks: $a, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#4623"
        reason: "a list's own numItems written in it is a cycle"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: unexpected error doenet-e0005 at "$l.numItems"'
            - 'after the load: unexpected error doenet-e0005 at "$m.numItems"'
```

```yaml case
name: an entry written in a copy of a list reads an earlier entry of the copy, one of the source's or one written there
doenetML: |
    <setup><list name="n" type="number">1 2</list><list name="m" type="math">1 2</list><list name="t" type="text">a b</list></setup>
    <p><list name="n2" type="number" copy="$n">5 <number>$n2[3]+1</number></list>|<list name="n3" type="number" copy="$n"><number>$n3[4]+1</number> 5</list>|<list name="n4" type="number" copy="$n"><number>$n4[2]+1</number></list></p>
    <p><list name="m2" type="math" copy="$m">5 <math>$m2[3]+1</math></list>|<list name="t2" type="text" copy="$t">c <text>$t2[3]d</text></list></p>
expect: { shows: "1, 2, 5, 6|1, 2, 6, 5|1, 2, 3 1, 2, 5, 5 + 1|a, b, c, cd" }
```

```yaml case
name: an entry written in a copy of a list that reads itself is an error
doenetML: |
    <setup><list name="l" type="number">1 2</list></setup>
    <p><list name="c" type="number" copy="$l"><number>$c[3]+1</number></list></p><p name="p">$l</p>
expect:
    showsOf: [{ name: p, shows: "1, 2" }]
    diagnostics: [{ level: error, marks: "$c[3]" }]
```

```yaml case
name: a point in a conditional in a group extending the group is a cycle, an error at the extend's reference, and the rest is shown
principle: DIAGNOSTICS-2.5
doenetML: |
    <p name="p"><group name="h"><conditionalContent><case condition="true"><point extend="$h"/></case></conditionalContent></group></p><p name="q">after</p>
expect: { showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: after }], diagnostics: [{ level: error, marks: $h, code: doenet-e0005 }] }
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$h"'
            - 'after the load: unexpected error doenet-e0005 at "<point extend=\"$h\"/>"'
    cells:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$h"'
            - 'after the load: unexpected error doenet-e0005 at "<point extend=\"$h\"/>"'
```

```yaml case
name: maths in two groups, each extending the other's group, are a cycle, an error at each extend's reference, and the rest is shown
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
doenetML: |
    <p name="p"><group name="k"><math extend="$l"/></group><group name="l"><math extend="$k"/></group></p><p name="q">after</p>
expect: { showsOf: [{ name: p, shows: "⟦⟧⟦⟧" }, { name: q, shows: after }], diagnostics: [{ level: error, marks: $l, code: doenet-e0005 }, { level: error, marks: $k, code: doenet-e0005 }] }
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$l"'
            - 'after the load: no error at "$k"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$l\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k\"/>"'
    cells:
        ref: "#5013, #5233"
        reason: "one error of several, at a tag, not one at each reference"
        fails:
            - 'after the load: no error at "$l"'
            - 'after the load: no error at "$k"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$l\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k\"/>"'
```

```yaml case
name: a math in a select's option extending the select is a cycle, an error at the extend's reference, and the rest is shown
principle: DIAGNOSTICS-2.5
doenetML: |
    <p name="p"><select name="s"><option><math extend="$s"/></option></select></p><p name="q">after</p>
expect: { showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: after }], diagnostics: [{ level: error, marks: $s, code: doenet-e0005 }] }
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$s"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$s\"/>"'
    cells:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$s"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$s\"/>"'
```

```yaml case
name: a math in a group of two extending the group is an error at it, once, and the rest is shown
principle: [REFERENCES-2.2, DIAGNOSTICS-2.5]
doenetML: |
    <p name="p"><group name="g"><text>a</text><math extend="$g"/></group></p><p name="q">after</p>
expect: { showsOf: [{ name: p, shows: "a⟦⟧" }, { name: q, shows: after }], diagnostics: [{ level: error, marks: '<math extend="$g"/>' }] }
```

```yaml case
name: a math in a repeat extending the repeat is an error at it, once, and the rest is shown
principle: [REFERENCES-2.2, DIAGNOSTICS-2.5]
doenetML: |
    <p name="p"><repeat name="r" for="1 2"><math extend="$r"/></repeat></p><p name="q">after</p>
expect: { showsOf: [{ name: p, shows: "⟦⟧, ⟦⟧" }, { name: q, shows: after }], diagnostics: [{ level: error, marks: '<math extend="$r"/>' }] }
expectedFailures:
    js:
        ref: "#3303"
        reason: "no comma between the iterations in error"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a sampler in a group that takes its count from the same sampler in a copy or a copyWithState of the group is a cycle, an error at the reference, and the rest renders
doenetML: |
    <group name="g"><sampleRandomNumbers name="s" numSamples="$g2.s.numItems"/></group>
    <group name="g2" copyWithState="$g"/>
    <p name="a">a</p>
expect:
    showsOf: [{ name: a, shows: "a" }]
    diagnostics:
        - { level: error, marks: $g2.s.numItems, code: doenet-e0005 }
steps:
    - do: load
      doenetML: |
          <group name="g"><sampleRandomNumbers name="s" numSamples="$g2.s.numItems"/></group>
          <group name="g2" copy="$g"/>
          <p name="a">a</p>
      expect:
          showsOf: [{ name: a, shows: "a" }]
          diagnostics:
              - { level: error, marks: $g2.s.numItems, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the cycle through a copyWithState of the group is an error at that tag, not at the reference"
        fails:
            - 'after the load: no error at "$g2.s.numItems"'
            - 'after the load: unexpected error doenet-e0005 at "<group name=\"g2\" copyWithState=\"$g\"/>"'
```

```yaml case
name: a math extending a conditional whose case names a second one, whose case names the math, is a cycle, an error at each reference on it; the rest is shown, and a text from a third one, of the second or a math, is its own error
principle: [REFERENCES-2.2, DIAGNOSTICS-2.5]
# the text is written first, so that what the second one holds is read before the cycle is
doenetML: |
    <booleanInput name="b"/>
    <p name="w"><conditionalContent name="W"><case condition="$b">$X</case><else><math>3</math></else></conditionalContent></p><p name="q">[<text extend="$W"/>]</p>
    <p name="x"><conditionalContent name="X"><case condition="$b">$c</case><else><text>t</text></else></conditionalContent></p>
    <p name="y"><conditionalContent name="Y"><case condition="$b">$X</case><else><math>2</math></else></conditionalContent></p>
    <p name="p">[<math name="c" extend="$Y"/>]</p>
expect: { showsOf: [{ name: x, shows: "⟦⟧t" }, { name: y, shows: "⟦⟧2" }, { name: w, shows: "3" }, { name: p, shows: "[⟦⟧]" }, { name: q, shows: "[⟦⟧]" }], diagnostics: [{ level: error, marks: $c }, { level: error, marks: $X }, { level: error, marks: $Y }, { level: error, marks: $W }] }
expectedFailures:
    js:
        ref: "#2825, #5233"
        reason: "no box at the place of the branch not shown, and the errors are at the tags, not at the references"
        fails:
            - "after the load: x shows"
            - "after the load: y shows"
            - 'after the load: no error at "$Y"'
            - 'after the load: no error at "$W"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"c\" extend=\"$Y\"/>"'
            - 'after the load: unexpected error doenet-e0066 at "<text extend=\"$W\"/>"'
    cells:
        ref: "#5013, #5233"
        reason: "another error, or one of several, at a tag or a conditional, not at each reference"
        fails:
            - 'after the load: no error at "$Y"'
            - 'after the load: no error at "$W"'
            - 'after the load: unexpected error doenet-e0065 at "<text extend=\"$W\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"c\" extend=\"$Y\"/>"'
```

```yaml case
name: a math extending a conditional whose case names a second one, whose case names the math, with nothing else made from either, is a cycle, an error at each reference on it
principle: DIAGNOSTICS-2.5
doenetML: |
    <booleanInput name="b"/>
    <p name="x"><conditionalContent name="X"><case condition="$b">$c</case><else><text>t</text></else></conditionalContent></p>
    <p name="y"><conditionalContent name="Y"><case condition="$b">$X</case><else><math>2</math></else></conditionalContent></p>
    <p name="p">[<math name="c" extend="$Y"/>]</p>
expect: { showsOf: [{ name: x, shows: "⟦⟧t" }, { name: y, shows: "⟦⟧2" }, { name: p, shows: "[⟦⟧]" }], diagnostics: [{ level: error, marks: $c }, { level: error, marks: $X }, { level: error, marks: $Y }] }
expectedFailures:
    js:
        ref: "#2825, #5233"
        reason: "no box at the place of the branch not shown, and the errors are at the tags, not at the references"
        fails:
            - "after the load: x shows"
            - "after the load: y shows"
            - 'after the load: no error at "$Y"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"c\" extend=\"$Y\"/>"'
    cells:
        ref: "#5013, #5233"
        reason: "another error, or one of several, at a tag or a conditional, not at each reference"
        fails:
            - 'after the load: no error at "$Y"'
            - 'after the load: unexpected error doenet-e0005 at "<math name=\"c\" extend=\"$Y\"/>"'
```

```yaml case
name: a repeat holding an index into itself is a cycle, one error at the reference, and the rest is shown
principle: DIAGNOSTICS-2.4
doenetML: |
    <repeat name="r1" for="1 2" valueName="v">$r1[1]</repeat><p name="q">after</p>
expect: { showsOf: [{ name: q, shows: "after" }], diagnostics: [{ level: error, marks: '$r1[1]' }] }
```

```yaml case
name: maths in the cases of two conditionals, each extending the other conditional, are a cycle, an error at each extend's reference at load, and the else of each is shown
principle: DIAGNOSTICS-1.1
doenetML: |
    <booleanInput name="b"/><p name="p2">[<conditionalContent name="c1"><case condition="$b"><math extend="$c2"/></case><else><math>1</math></else></conditionalContent>|<conditionalContent name="c2"><case condition="$b"><math extend="$c1"/></case><else><math>2</math></else></conditionalContent>]</p>
expect: { showsOf: [{ name: p2, shows: "[⟦⟧1|⟦⟧2]" }], diagnostics: &d8 [{ level: error, marks: $c2 }, { level: error, marks: $c1 }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p2, shows: "[⟦⟧|⟦⟧]" }], diagnostics: *d8 } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p2, shows: "[⟦⟧1|⟦⟧2]" }], diagnostics: *d8 } }
expectedFailures:
    js:
        ref: "#2825, #5233"
        reason: "no box at the place of the branch not shown, and the errors are at the tags, not at the references"
        fails:
            - "after the load: p2 shows"
            - "after step 2 (setBoolean): p2 shows"
            - 'no error at "$c2"'
            - 'no error at "$c1"'
            - 'unexpected error doenet-e0005 at "<math extend=\"$c2\"/>"'
            - 'unexpected error doenet-e0005 at "<math extend=\"$c1\"/>"'
    cells:
        ref: "#5013, #5233"
        reason: "another error, or one of several, at a tag or a conditional, not at each reference"
        fails:
            - 'no error at "$c2"'
            - 'no error at "$c1"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$c2\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$c1\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "<math extend=\"$c2\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "<math extend=\"$c1\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0005 at "<math extend=\"$c2\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0005 at "<math extend=\"$c1\"/>"'
```

```yaml case
name: maths in three groups, each extending the next group, are a cycle, an error at each extend's reference
doenetML: |
    <p name="p3">[<group name="k1"><math extend="$k2"/></group>|<group name="k2"><math extend="$k3"/></group>|<group name="k3"><math extend="$k1"/></group>]</p>
expect: { showsOf: [{ name: p3, shows: "[⟦⟧|⟦⟧|⟦⟧]" }], diagnostics: [{ level: error, marks: $k2 }, { level: error, marks: $k3 }, { level: error, marks: $k1 }] }
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$k2"'
            - 'after the load: no error at "$k3"'
            - 'after the load: no error at "$k1"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k2\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k3\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k1\"/>"'
    cells:
        ref: "#5013, #5233"
        reason: "one error of several, at a tag, not one at each reference"
        fails:
            - 'after the load: no error at "$k2"'
            - 'after the load: no error at "$k3"'
            - 'after the load: no error at "$k1"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k2\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k3\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$k1\"/>"'
```

```yaml case
name: a math extending itself, and two, three and four extending each other in a ring, are an error at each extend's reference, while a chain from a name that names nothing is one error and blanks
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
doenetML: |
    <math extend="$a1" name="a1" />
    <math extend="$b1" name="b2" />
    <math extend="$b2" name="b1" />
    <math extend="$c1" name="c2" />
    <math extend="$c2" name="c3" />
    <math extend="$c3" name="c1" />
    <math extend="$d1" name="d2" />
    <math extend="$d2" name="d3" />
    <math extend="$d3" name="d4" />
    <math extend="$d4" name="d1" />
    <math extend="$e1" name="e2" />
    <math extend="$e2" name="e3" />
    <math extend="$e3" name="e4" />
    <p name="p">$e2 $e3 $e4</p>
expect:
    showsOf: [{ name: p, shows: "＿ ＿ ＿" }]
    diagnostics:
        - { level: error, marks: $a1, code: doenet-e0005 }
        - { level: error, marks: $b1, code: doenet-e0005 }
        - { level: error, marks: $b2, code: doenet-e0005 }
        - { level: error, marks: $c1, code: doenet-e0005 }
        - { level: error, marks: $c2, code: doenet-e0005 }
        - { level: error, marks: $c3, code: doenet-e0005 }
        - { level: error, marks: $d1, code: doenet-e0005 }
        - { level: error, marks: $d2, code: doenet-e0005 }
        - { level: error, marks: $d3, code: doenet-e0005 }
        - { level: error, marks: $d4, code: doenet-e0005 }
        - { level: error, marks: $e1, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$a1"'
            - 'after the load: no error at "$b1"'
            - 'after the load: no error at "$b2"'
            - 'after the load: no error at "$c1"'
            - 'after the load: no error at "$c2"'
            - 'after the load: no error at "$c3"'
            - 'after the load: no error at "$d1"'
            - 'after the load: no error at "$d2"'
            - 'after the load: no error at "$d3"'
            - 'after the load: no error at "$d4"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$a1\" name=\"a1\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$b1\" name=\"b2\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$b2\" name=\"b1\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$c1\" name=\"c2\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$c2\" name=\"c3\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$c3\" name=\"c1\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$d1\" name=\"d2\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$d2\" name=\"d3\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$d3\" name=\"d4\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$d4\" name=\"d1\" />"'
    cells:
        ref: "#5013, #5233"
        reason: "one error of several, at a tag, not one at each reference"
        fails:
            - 'after the load: no error at "$a1"'
            - 'after the load: no error at "$b1"'
            - 'after the load: no error at "$b2"'
            - 'after the load: no error at "$c1"'
            - 'after the load: no error at "$c2"'
            - 'after the load: no error at "$c3"'
            - 'after the load: no error at "$d1"'
            - 'after the load: no error at "$d2"'
            - 'after the load: no error at "$d3"'
            - 'after the load: no error at "$d4"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$a1\" name=\"a1\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$b1\" name=\"b2\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$c1\" name=\"c2\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$d1\" name=\"d2\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$b2\" name=\"b1\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$c2\" name=\"c3\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$c3\" name=\"c1\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$d2\" name=\"d3\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$d3\" name=\"d4\" />"'
            - 'after the load: unexpected error doenet-e0005 at "<math extend=\"$d4\" name=\"d1\" />"'
```

```yaml case
name: a text holding a reference to itself, and three texts holding references to each other in a ring, are an error at each reference
principle: DIAGNOSTICS-2.5
doenetML: |
    <p name="p1"><text name="t1">$t1</text></p>
    <p name="p2"><text name="u1">$u2</text><text name="u2">$u3</text><text name="u3">$u1</text></p>
    <p>c</p>
expect:
    shows: "⟦⟧ ⟦⟧⟦⟧⟦⟧ c"
    diagnostics:
        - { level: error, marks: $t1, code: doenet-e0005 }
        - { level: error, marks: $u2, code: doenet-e0005 }
        - { level: error, marks: $u3, code: doenet-e0005 }
        - { level: error, marks: $u1, code: doenet-e0005 }
```

```yaml case
name: a text holding a text that extends it, and two or three texts holding extends of each other in a ring, are an error at each extend's reference
principle: DIAGNOSTICS-2.5
doenetML: |
    <text name="v1"><text extend="$v1"/></text>
    <text name="w1"><text extend="$w2"/></text><text name="w2"><text extend="$w1"/></text>
    <text name="x1"><text extend="$x2"/></text><text name="x2"><text extend="$x3"/></text><text name="x3"><text extend="$x1"/></text>
    <p name="p">c</p>
expect:
    showsOf: [{ name: p, shows: "c" }]
    diagnostics:
        - { level: error, marks: $v1, code: doenet-e0005 }
        - { level: error, marks: $w2, code: doenet-e0005 }
        - { level: error, marks: $w1, code: doenet-e0005 }
        - { level: error, marks: $x2, code: doenet-e0005 }
        - { level: error, marks: $x3, code: doenet-e0005 }
        - { level: error, marks: $x1, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error is at the tag, not at the reference in its extend"
        fails:
            - 'after the load: no error at "$v1"'
            - 'after the load: no error at "$w2"'
            - 'after the load: no error at "$w1"'
            - 'after the load: no error at "$x2"'
            - 'after the load: no error at "$x3"'
            - 'after the load: no error at "$x1"'
            - 'after the load: unexpected error doenet-e0005 at "<text extend=\"$v1\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<text extend=\"$w2\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<text extend=\"$w1\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<text extend=\"$x2\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<text extend=\"$x3\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<text extend=\"$x1\"/>"'
    cells:
        ref: "#5233"
        reason: "the cycle's error is at the tag that extends, not at the reference in its extend"
        fails:
            - 'no error at "$v1"'
            - 'no error at "$w2"'
            - 'no error at "$w1"'
            - 'no error at "$x2"'
            - 'no error at "$x3"'
            - 'no error at "$x1"'
            - 'unexpected error doenet-e0005 at "<text extend='
```

```yaml case
name: a section's number read by what makes no section is no cycle, though a reference to a coordinate or a property that reads it is written before the section
principle: PROPERTIES-2.2
doenetML: |
    $r[1].x $cc.q.x $sel.q.x $c2.hidden $c3.hidden
    <repeatForSequence name="r" to="1"><point>($s.ownNumber,1)</point></repeatForSequence>
    <conditionalContent name="cc"><case condition="true"><point name="q">($s.ownNumber,2)</point></case></conditionalContent>
    <select name="sel"><option><point name="q">($s.ownNumber,3)</point></option></select>
    <conditionalContent name="c2" hide="$s.ownNumber=1"><p>a</p></conditionalContent>
    <conditionalContent name="c3" hide="$s.sectionNumber=1"><p>b</p></conditionalContent>
    <section name="s"><p>hi</p></section>
expect: { shows: "1 1 1 true true (1,1) (1,2) (1,3) hi" }
expectedFailures:
    js:
        ref: "#5075"
        reason: "a false cycle: an error at each reference to the number, and blanks for what reads it"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0005 at "$s.ownNumber"'
            - 'after the load: unexpected error doenet-e0005 at "$s.sectionNumber"'
```

```yaml case
name: a name in a conditional in a case, and an index, that read a section's number are no cycle, though a reference to each is written before the section
principle: PROPERTIES-2.2
doenetML: |
    $cc.q
    <conditionalContent name="cc"><case condition="true"><conditionalContent condition="$s.ownNumber=1"><text name="q">a</text></conditionalContent></case></conditionalContent>
    <list name="l">1 2 3</list>
    $c2.hidden
    <conditionalContent name="c2" hide="$l[$s.ownNumber] > 1"><p>b</p></conditionalContent>
    <section name="s"><p>hi</p></section>
expect: { shows: "a a 1, 2, 3 false b hi" }
expectedFailures:
    js:
        ref: "#5075"
        reason: "a false cycle: an error at each reference to the number, and blanks for what reads it"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0005 at "$s.ownNumber"'
```

```yaml case
name: a reference to a group holding a section, and a paragraph shown by the number of a section after it, is no cycle
principle: PROPERTIES-2.2
doenetML: |
    $g
    <group name="g"><section/><conditionalContent condition="$s.ownNumber=3"><p>c</p></conditionalContent></group>
    <section name="s"><p>hi</p></section>
expect: { shows: "c c hi" }
expectedFailures:
    js:
        ref: "#5075"
        reason: "a false cycle: an error at the reference to the number, and blanks for what reads it"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0005 at "$s.ownNumber"'
```

```yaml case
name: a paragraph whose hide reads its own text, where the text is a section's number, is no cycle, in a repeat too
principle: PROPERTIES-2.2
doenetML: |
    <section name="t"/>
    <p>hi</p>
    <p name="q" hide="$q.text='2'">$t.sectionNumber</p>
    <repeatForSequence to="1"><p name="r" hide="$r.text='2'">$t.sectionNumber</p></repeatForSequence>
expect: { shows: "hi 1 1" }
expectedFailures:
    js:
        ref: "#5075"
        reason: "a false cycle: an error at the reference to the number, and in the repeat at the reference to the text"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0005 at "$t.sectionNumber"'
            - 'after the load: unexpected error doenet-e0005 at "$r.text"'
```

```yaml case
name: a section's title read in a condition inside the section, and one of a section in a case or an iteration read before it, are no cycle
principle: PROPERTIES-2.2
doenetML: |
    $cc.q.title
    $r[1].q.title
    <section name="s"><p>hi</p><conditionalContent condition="$s.title='x'"><p>a</p></conditionalContent></section>
    <conditionalContent name="cc"><case condition="true"><section name="q"/></case></conditionalContent>
    <repeatForSequence name="r" to="1"><section name="q"/></repeatForSequence>
expect: { shows: "Section 2 Section 3 hi" }
expectedFailures:
    js:
        ref: "#5075"
        reason: "a false cycle: an error at the reference in the condition and at each title"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0005 at "$cc.q.title"'
            - 'after the load: unexpected error doenet-e0005 at "$r[1].q.title"'
            - 'after the load: unexpected error doenet-e0005 at "$s.title"'
```

```yaml case
name: a hide that reads itself through two numbers, and through a section and a number, is an error at each reference on the cycle, and not at one beside it
principle: DIAGNOSTICS-2.4
doenetML: |
    <p name="p">hi</p>
    <number name="a" hide="$b.hide">1</number><number name="b" hide="$a.hide">2</number>
    <section name="s" hide="$n.hide"/><number name="n" hide="$s.hide and $t.hide">1</number><text name="t">x</text>
expect:
    showsOf: [{ name: p, shows: "hi" }]
    diagnostics:
        - { level: error, marks: $b.hide, code: doenet-e0005 }
        - { level: error, marks: $a.hide, code: doenet-e0005 }
        - { level: error, marks: $n.hide, code: doenet-e0005 }
        - { level: error, marks: $s.hide, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#2854"
        reason: "one reference of each cycle is the error, and the other has none"
        fails:
            - 'after the load: no error at "$a.hide"'
            - 'after the load: no error at "$s.hide"'
```

```yaml case
name: a point reading its own coordinate, a line reading its own slope and a number reading its own hide are an error at the reference, and the rest renders, after a reload too
principle: [DIAGNOSTICS-2.5, DIAGNOSTICS-2.6]
doenetML: |
    <p name="p">hi</p>
    <graph><point name="P">($P.x+1, 2)</point><line name="l" through="(0,0) ($l.slope+1,3)"/></graph>
    <number name="n" hide="$n.hide">1</number>
expect: &e
    showsOf: [{ name: p, shows: "hi" }]
    diagnostics:
        - { level: error, marks: $P.x, code: doenet-e0005 }
        - { level: error, marks: $l.slope, code: doenet-e0005 }
        - { level: error, marks: $n.hide, code: doenet-e0005 }
steps:
    - { do: reload, expect: *e }
```

```yaml case
name: two points made from each other's coordinates are an error at each of the four references
principle: DIAGNOSTICS-2.4
doenetML: |
    <p name="p">hi</p>
    <point name="P1">($P2.y, $P2.x)</point>
    <point name="P2">($P1.y, $P1.x)</point>
expect:
    showsOf: [{ name: p, shows: "hi" }]
    diagnostics:
        - { level: error, marks: $P2.y, code: doenet-e0005 }
        - { level: error, marks: $P2.x, code: doenet-e0005 }
        - { level: error, marks: $P1.y, code: doenet-e0005 }
        - { level: error, marks: $P1.x, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#2854"
        reason: "only the first reference is an error"
        fails:
            - 'after the load: no error at "$P2.x"'
            - 'after the load: no error at "$P1.y"'
            - 'after the load: no error at "$P1.x"'
```

```yaml case
name: in a repeat or an option, a point or a line reading itself is an error at that reference, and one read beside it is a blank with no error
principle: DIAGNOSTICS-2.4
doenetML: |
    <repeatForSequence to="2"><p>$P.y</p><point name="P">($P.x+1, 2)</point></repeatForSequence>
    <select><option><p>$l.slope</p><line name="l" through="(0,0) ($l.slope+1,3)"/></option></select>
    <p name="p">hi</p>
expect:
    shows: "＿ ⟦⟧ ＿ ⟦⟧ ＿ ⟦⟧ hi"
    diagnostics:
        - { level: error, marks: $P.x, code: doenet-e0005 }
        - { level: error, marks: $l.slope, code: doenet-e0005 }
```

```yaml case
name: in a chain of extends or copies of a number, a hide that reads its own is an error at it, where it is written, and at none of the others
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><number name="k">1</number></setup>
    <p name="p"><number extend="$k" name="j"/> <number extend="$j" name="n"/></p>
    <p name="q"><number copy="$k" name="j2"/> <number copy="$j2" name="n2"/></p>
    <number extend="$n" name="m" hide="$m.hide"/>
    <number copy="$n2" name="m2" hide="$m2.hide"/>
expect:
    showsOf: [{ name: p, shows: "1 1" }, { name: q, shows: "1 1" }]
    diagnostics:
        - { level: error, marks: $m.hide, code: doenet-e0005 }
        - { level: error, marks: $m2.hide, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#5098"
        reason: "each error is at the tag, not at the reference"
        fails:
            - 'after the load: no error at "$m.hide"'
            - 'after the load: no error at "$m2.hide"'
            - 'after the load: unexpected error doenet-e0005 at "<number extend=\"$n\" name=\"m\" hide=\"$m.hide\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<number copy=\"$n2\" name=\"m2\" hide=\"$m2.hide\"/>"'
```

```yaml case
name: six numbers, each reading its own hide, are an error at each, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: |
    <p name="p">hi</p>
    <number name="a" hide="$a.hide">1</number> <number name="b" hide="$b.hide">2</number> <number name="c" hide="$c.hide">3</number>
    <number name="d" hide="$d.hide">4</number> <number name="e" hide="$e.hide">5</number> <number name="f" hide="$f.hide">6</number>
expect:
    showsOf: [{ name: p, shows: "hi" }]
    diagnostics:
        - { level: error, marks: $a.hide, code: doenet-e0005 }
        - { level: error, marks: $b.hide, code: doenet-e0005 }
        - { level: error, marks: $c.hide, code: doenet-e0005 }
        - { level: error, marks: $d.hide, code: doenet-e0005 }
        - { level: error, marks: $e.hide, code: doenet-e0005 }
        - { level: error, marks: $f.hide, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#3071"
        reason: "a sixth cycle stops the document from loading"
        fails:
            - 'does not load: Error: Circular dependency involving these components: <number> (line 3).'
```

```yaml case
name: a name an iteration makes is reached by its index in a document that has a cycle elsewhere
principle: [NAMES-1.3, DIAGNOSTICS-2.5]
doenetML: |
    <point name="P">($P.x+1, 2)</point>
    <repeatForSequence name="r2" to="2" valueName="v"><p name="q">$v</p></repeatForSequence>
    <p name="p">[$r2[2].q.text]</p>
expect:
    showsOf: [{ name: p, shows: "[2]" }]
    diagnostics: [{ level: error, marks: $P.x, code: doenet-e0005 }]
```

```yaml case
name: an attribute that decides what a selection, a sequence, a sampler or a conditional makes, reading what the tag makes, is an error at the reference, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: |
    <variantControl uniqueVariants="false"/>
    <selectFromSequence name="a" from="$a[1]" to="10" numToSelect="2"/>
    <selectFromSequence name="b" from="1" to="10" numToSelect="$b[1]"/>
    <selectFromSequence name="c" from="1" to="10" exclude="4 $c"/>
    <sequence name="d" from="1" to="10" step="$d[1]"/>
    <sequence name="e" from="1" length="$e[1]"/>
    <sampleRandomNumbers name="f" numSamples="$f[1]"/>
    <conditionalContent name="g" condition="$g[1] > 0"><number>1</number></conditionalContent>
    <conditionalContent name="h"><case condition="$h[1] > 0"><number>1</number></case></conditionalContent>
    <conditionalContent name="i"><case condition="$i.x=1"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: "$a[1]" }
        - { level: error, marks: "$b[1]" }
        - { level: error, marks: $c }
        - { level: error, marks: "$d[1]" }
        - { level: error, marks: "$e[1]" }
        - { level: error, marks: "$f[1]" }
        - { level: error, marks: "$g[1]" }
        - { level: error, marks: "$h[1]" }
        - { level: error, marks: $i.x }
```

```yaml case
name: a select's numToSelect, an option's selectWeight, a selectRandomNumbers' bound and a repeat's for, reading what the tag makes, are an error at the reference, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: |
    <variantControl uniqueVariants="false"/>
    <select name="a" numToSelect="$a[1]"><option><math>1</math></option><option><math>2</math></option></select>
    <select name="b"><option selectWeight="$b.x"><math name="x">1</math></option><option><math name="x">2</math></option></select>
    <selectRandomNumbers name="c" from="1" to="$c[1]"/>
    <repeat name="d" valueName="v" for="$d[1]"><number>$v</number></repeat>
    <repeat name="e" valueName="v" for="$e[1].v"><math>$v</math></repeat>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: "$a[1]" }
        - { level: error, marks: $b.x }
        - { level: error, marks: "$c[1]" }
        - { level: error, marks: "$d[1]" }
        - { level: error, marks: "$e[1].v" }
expectedFailures:
    cells:
        ref: "#5129"
        reason: "all but the selectRandomNumbers' bound are another error, at the attribute or the whole tag"
        fails:
            - 'after the load: no error at "$a[1]"'
            - 'after the load: no error at "$b.x"'
            - 'after the load: no error at "$d[1]"'
            - 'after the load: no error at "$e[1].v"'
            - 'after the load: unexpected error cells-banned at "<select name=\"b\"><option selectWeight=\"$b.x\"><math name=\"x\">1</math></option><option><math name=\"x\">2</math></option></select>"'
            - 'after the load: unexpected error cells-unsupported at "<repeat name=\"d\" valueName=\"v\" for=\"$d[1]\"><number>$v</number></repeat>"'
            - 'after the load: unexpected error cells-unsupported at "<repeat name=\"e\" valueName=\"v\" for=\"$e[1].v\"><math>$v</math></repeat>"'
            - 'after the load: unexpected error doenet-e0005 at "$v"'
```

```yaml case
name: an attribute that only shows or styles a tag may read what the tag is, with no cycle
doenetML: |
    <p name="p"><sequence name="a" from="1" to="5" displayDigits="$a[1]"/>|<repeat name="r" for="1 2" valueName="v" hide="$r[1]"><boolean>$v=3</boolean></repeat>|<number name="n" displayDigits="$n">2</number>|<math name="m" hide="$m=1">1</math>|</p>
expect: { showsOf: [{ name: p, shows: "1, 2, 3, 4, 5|false, false|2||" }] }
```

```yaml case
name: a point's draggable that reads the point is no cycle
doenetML: |
    <graph><point name="P" draggable="$P=(1,2)">(1,2)</point></graph>
expect: { shows: "[graph: point]", renders: { P: { coords: [1, 2], movable: true } } }
steps:
    - { do: drag, name: P, to: [3, 4], expect: { renders: { P: { coords: [3, 4], movable: false } } } }
```

```yaml case
name: an input whose starting value reads the input, as a whole, by a property or through a math, is an error at each reference, and the rest renders
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
doenetML: |
    <mathInput name="a" prefill="$a.value"/><mathInput name="b" prefill="$b.latex"/><mathInput name="c" bindValueTo="$c"/>
    <textInput name="d" prefill="$d.text"/><textInput name="e" bindValueTo="$e"/>
    <booleanInput name="f" prefill="$f"/><booleanInput name="l" bindValueTo="$l"/><matrixInput name="g" bindValueTo="$g"/>
    <choiceInput name="h" bindValueTo="$h"><choice>a</choice><choice>b</choice></choiceInput>
    <slider name="i" initialValue="$i.value"/><slider name="j" bindValueTo="$j"/>
    <mathInput name="k" prefill="$x"/><math name="x">$k.value+1</math>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $a.value }
        - { level: error, marks: $b.latex }
        - { level: error, marks: $c }
        - { level: error, marks: $d.text }
        - { level: error, marks: $e }
        - { level: error, marks: $f }
        - { level: error, marks: $l }
        - { level: error, marks: $g }
        - { level: error, marks: $h }
        - { level: error, marks: $i.value }
        - { level: error, marks: $j }
        - { level: error, marks: $x }
        - { level: error, marks: $k.value }
```

```yaml case
name: a math input's prefillLatex, a matrix input's prefill and a choice input's preselectChoice that read the input are an error at the reference, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: |
    <mathInput name="a" prefillLatex="$a.latex"/>
    <matrixInput name="b" prefill="$b"/>
    <choiceInput name="c" preselectChoice="$c.selectedIndices"><choice>a</choice><choice>b</choice></choiceInput>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $a.latex }
        - { level: error, marks: $b }
        - { level: error, marks: $c.selectedIndices }
expectedFailures:
    cells:
        ref: "#5129, #4936"
        reason: "each is another error, at the whole tag"
        fails:
            - 'after the load: no error at "$a.latex"'
            - 'after the load: no error at "$c.selectedIndices"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput name=\"a\" prefillLatex=\"$a.latex\"/>"'
            - 'after the load: unexpected warning doenet-w0203 at "$c.selectedIndices"'
```

```yaml case
name: a chain of numbers, and a number reached along two paths, are no cycle
doenetML: |
    <number name="a">1</number> <number name="b">$a+1</number> <number name="c">$a+2</number> <number name="d">$b+$c</number> <number name="e">$d+$a</number> <number name="f">$e+$d+$b</number>
expect: { shows: "1 2 3 5 6 13" }
```

```yaml case
name: a math reading its own entry, a math, a text and a boolean whose index reads them, a label in a label or an m that names it, and two maths in a setup, are an error at each reference; a reference to one of them reports nothing more
principle: DIAGNOSTICS-2.4
doenetML: |
    <math name="a">(1, $a[2])</math>
    <setup><math name="t">(1,2)</math><list name="l">1 2 3</list><list name="k" type="boolean">true false</list></setup>
    <math name="b">$t[$b]</math> <text name="c">$l[$c]</text> <boolean name="h">$k[$h]</boolean>
    <label name="d"><label>$d</label></label> <m name="e"><label>$e</label></m>
    <setup><math name="f">$g</math><math name="g">$f</math></setup>
    <p name="p">[$f] [<math>$g</math>]</p>
expect:
    showsOf: [{ name: p, shows: "[＿] [＿]" }]
    diagnostics:
        - { level: error, marks: "$a[2]" }
        - { level: error, marks: "$t[$b]" }
        - { level: error, marks: $b }
        - { level: error, marks: "$l[$c]" }
        - { level: error, marks: $c }
        - { level: error, marks: "$k[$h]" }
        - { level: error, marks: $h }
        - { level: error, marks: $d }
        - { level: error, marks: $e }
        - { level: error, marks: $g }
        - { level: error, marks: $f }
```

```yaml case
name: a boolean whose index into a list of numbers reads the boolean is an error at each reference
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><list name="l" type="number">1 2 3</list></setup><p><boolean name="i">$l[$i]</boolean></p><p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: "$l[$i]" }, { level: error, marks: $i }]
expectedFailures:
    cells:
        ref: "#5149"
        reason: "a warning that a number is not a boolean, and no cycle"
        fails:
            - 'after the load: no error at "$l[$i]"'
            - 'after the load: no error at "$i"'
            - 'after the load: unexpected warning doenet-w0203 at "$l[$i]"'
```

```yaml case
name: a tag holding a reference to itself, or a value reading its own, in a case not shown yet, is an error at the reference at load, and nothing more once the case is shown
principle: [DIAGNOSTICS-1.1, DIAGNOSTICS-2.5]
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent condition="$b">
      <p name="p1">a $p1</p><div name="d1">a $d1</div><ol><li name="l1">a $l1</li></ol>
      <section name="s1"><p>a $s1</p></section><section name="s2"><title>a $s2</title></section>
      <p name="p2">a $p3</p><p name="p3">$p2</p>
      <text name="t1">$t1.value</text><text name="t2">$t3</text><text name="t3">$t2</text>
    </conditionalContent>
    <p name="end">end</p>
expect: &e
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $p1 }
        - { level: error, marks: $d1 }
        - { level: error, marks: $l1 }
        - { level: error, marks: $s1 }
        - { level: error, marks: $s2 }
        - { level: error, marks: $p3 }
        - { level: error, marks: $p2 }
        - { level: error, marks: $t1.value }
        - { level: error, marks: $t3 }
        - { level: error, marks: $t2 }
steps:
    - { do: setBoolean, name: b, value: true, expect: *e }
```

```yaml case
name: a text holding a reference to itself in an em, in a case not shown yet, is an error at the reference at load, and nothing more once the case is shown
principle: DIAGNOSTICS-1.1
doenetML: |
    <booleanInput name="b"/><conditionalContent condition="$b"><text name="t"><em>$t</em></text></conditionalContent><p name="end">end</p>
expect: &e
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $t }]
steps:
    - { do: setBoolean, name: b, value: true, expect: *e }
expectedFailures:
    cells:
        ref: "#5130"
        reason: "the error is at the text, not at the reference"
        fails:
            - 'after the load: no error at "$t"'
            - 'after the load: unexpected error doenet-e0005 at "<text name=\"t\"><em>$t</em></text>"'
            - 'after step 1 (setBoolean): no error at "$t"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "<text name=\"t\"><em>$t</em></text>"'
```

```yaml case
name: two maths in a repeat's template that read each other are one error at each reference, at load, with no iteration yet, and nothing more once there are some
principle: [DIAGNOSTICS-1.1, DIAGNOSTICS-2.4]
doenetML: |
    <mathInput name="n" prefill="0"/>
    <repeatForSequence length="$n"><math name="a">$b</math><math name="b">$a</math></repeatForSequence>
    <p name="end">end</p>
expect: &e
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $b }
        - { level: error, marks: $a }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: typeMath, name: n, value: "2", expect: *e }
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
name: a number whose second case reads the number is an error at the reference at load, whichever case is shown
principle: DIAGNOSTICS-1.1
doenetML: |
    <mathInput name="i" prefill="1"/>
    <number name="n"><conditionalContent condition="$i=1">1</conditionalContent><conditionalContent condition="$i=2">$n+1</conditionalContent></number>
    <p name="end">end</p>
expect: &e
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $n }]
steps:
    - { do: typeMath, name: i, value: "2", expect: *e }
expectedFailures:
    cells:
        ref: "#3796"
        reason: "a conditional inside a number is refused"
        fails:
            - 'after the load: no error at "$n"'
            - 'after step 1 (typeMath): no error at "$n"'
            - 'after the load: unexpected error cells-no-default-prop at "<number name=\"n\"><conditionalContent condition=\"$i=1\">1</conditionalContent><conditionalContent condition=\"$i=2\">$n+1</conditionalContent></number>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<number name=\"n\"><conditionalContent condition=\"$i=1\">1</conditionalContent><conditionalContent condition=\"$i=2\">$n+1</conditionalContent></number>"'
```

```yaml case
name: a property made from what a tag holds, read in the tag, is an error at the reference
principle: DIAGNOSTICS-2.5
doenetML: |
    <math name="a">1 + $a.value</math> <math name="b">1 + $b.latex</math> <math name="c">1 + $c.numRows</math>
    <number name="d">1 + $d.math</number> <integer name="e">1 + $e.valuePreRound</integer>
    <text name="f">a $f.text</text> <text name="g">a $g.numWords</text> <boolean name="h">not $h.value</boolean>
    <label name="i">a $i.hasLatex</label> <m name="j">1 $j.text</m> <md name="k">1 $k.latex</md>
    <em name="l">a $l.text</em> <p name="m">a $m.text</p> <ol><li name="n">a $n.text</li></ol> <footnote name="o">a $o.text</footnote>
    <section><title name="q">a $q.text</title></section>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $a.value }
        - { level: error, marks: $b.latex }
        - { level: error, marks: $c.numRows }
        - { level: error, marks: $d.math }
        - { level: error, marks: $e.valuePreRound }
        - { level: error, marks: $f.text }
        - { level: error, marks: $g.numWords }
        - { level: error, marks: $h.value }
        - { level: error, marks: $i.hasLatex }
        - { level: error, marks: $j.text }
        - { level: error, marks: $k.latex }
        - { level: error, marks: $l.text }
        - { level: error, marks: $m.text }
        - { level: error, marks: $n.text }
        - { level: error, marks: $o.text }
        - { level: error, marks: $q.text }
```

```yaml case
name: a name every case declares, read by what one case's reads, bare or by a property, is an error at each reference at load, and nothing more as the case shown changes
principle: [CHOICES-1.5, DIAGNOSTICS-1.1]
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math name="x">$y</math></case><else><math name="x">1</math></else></conditionalContent><math name="y">$cc.x</math>
    <conditionalContent><case condition="$b"><text name="s">$t.value</text></case><else><text name="s">a</text></else></conditionalContent><text name="t">$s.value</text>
    <p name="end">end</p>
expect: &e
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $y }
        - { level: error, marks: $cc.x }
        - { level: error, marks: $t.value }
        - { level: error, marks: $s.value }
steps:
    - { do: setBoolean, name: b, value: true, expect: *e }
    - { do: setBoolean, name: b, value: false, expect: *e }
```

```yaml case
name: a name every option of a select declares, read by what one option's reads, is an error at each reference in every variant
principle: [CHOICES-1.5, DIAGNOSTICS-1.1]
variants: [1, 2]
doenetML: |
    <select><option><math name="x">$y</math></option><option><math name="x">1</math></option></select><math name="y">$x</math><p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $y }, { level: error, marks: $x }]
```

```yaml case
name: in a case or an option, a name read through the conditional or the select is that branch's own, so what another branch's reads makes no cycle, in an attribute too
principle: CHOICES-1.5
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math name="x">$cc.y</math><math name="y">1</math></case><else><math name="x">2</math><math name="y">$cc.x</math></else></conditionalContent>
    <p name="p">$cc.x, $cc.y</p>
    <select name="s"><option><math name="z">$s.w</math><math name="w">7</math></option><option><math name="z">7</math><math name="w">$s.z</math></option></select>
    <p name="q">$s.z, $s.w</p>
    <conditionalContent name="dd"><case condition="$b"><p><mathInput name="u" prefill="$dd.v"/><mathInput name="v" prefill="3"/></p></case><else><p><mathInput name="u" prefill="4"/><mathInput name="v" prefill="$dd.u"/></p></else></conditionalContent>
    <p name="r">$dd.u, $dd.v</p>
expect: { showsOf: [{ name: p, shows: "2, 2" }, { name: q, shows: "7, 7" }, { name: r, shows: "4, 4" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1, 1" }, { name: r, shows: "3, 3" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "2, 2" }, { name: r, shows: "4, 4" }] } }
expectedFailures:
    cells:
        ref: "#5131"
        reason: "a name read through the conditional or the select reads the other branch's too, a false cycle"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: unexpected error doenet-e0094 at "$cc.x"'
            - 'after the load: unexpected error doenet-e0094 at "$cc.y"'
            - 'after the load: unexpected error doenet-e0094 at "$s.z"'
            - 'after the load: unexpected error doenet-e0094 at "$s.w"'
            - 'after the load: unexpected error doenet-e0094 at "$dd.u"'
            - 'after the load: unexpected error doenet-e0094 at "$dd.v"'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 1 (setBoolean): r shows'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$cc.x"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$cc.y"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$s.z"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$s.w"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$dd.u"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$dd.v"'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 2 (setBoolean): r shows'
            - 'after step 2 (setBoolean): unexpected error doenet-e0094 at "$cc.x"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0094 at "$cc.y"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0094 at "$s.z"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0094 at "$s.w"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0094 at "$dd.u"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0094 at "$dd.v"'
            - 'after the load: unexpected error doenet-e0005 at "$cc.y"'
            - 'after the load: unexpected error doenet-e0005 at "$cc.x"'
            - 'after the load: unexpected error doenet-e0005 at "$s.w"'
            - 'after the load: unexpected error doenet-e0005 at "$s.z"'
            - 'after the load: unexpected error doenet-e0005 at "$dd.v"'
            - 'after the load: unexpected error doenet-e0005 at "$dd.u"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "$cc.y"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "$cc.x"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "$s.w"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "$s.z"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "$dd.v"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "$dd.u"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0005 at "$cc.y"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0005 at "$cc.x"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0005 at "$s.w"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0005 at "$s.z"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0005 at "$dd.v"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0005 at "$dd.u"'
```

```yaml case
name: in a case not shown, a name read through the conditional that reads itself there, or by an input there, is an error at each reference
principle: DIAGNOSTICS-1.1
doenetML: |
    <conditionalContent name="cc"><case condition="false"><math name="x">$cc.x+1</math></case><else><math name="x">1</math></else></conditionalContent>
    <conditionalContent name="dd"><case condition="false"><mathInput name="x" prefill="$dd.y"/><math name="y">$dd.x</math></case><else><mathInput name="x"/><math name="y">1</math></else></conditionalContent>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $cc.x }
        - { level: error, marks: $dd.y }
        - { level: error, marks: $dd.x }
```

```yaml case
name: an index into a repeat in its own template, alone or then a name, in a case too, that reaches the reference is one error at it, and the rest renders
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
doenetML: |
    <repeat name="r1" for="1 2" valueName="v"><math>$v+$r1[1]</math></repeat>
    <repeat name="r2" for="1 2" valueName="v"><math name="m">$v</math><math>$r2[2]</math></repeat>
    <repeat name="r3" for="1 2" valueName="v"><math name="m">$v+$r3[1].m</math></repeat>
    <repeat name="r4" for="1 2" indexName="i"><conditionalContent><case condition="$i>1"><math name="m">$r4[1].m+1</math></case><else><math name="m">1</math></else></conditionalContent></repeat>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: "$r1[1]" }
        - { level: error, marks: "$r2[2]" }
        - { level: error, marks: "$r3[1].m" }
        - { level: error, marks: "$r4[1].m" }
expectedFailures:
    cells:
        ref: "#5130"
        reason: "the error is at the math that holds the reference, not at the reference; for an iteration of two maths it is another error, there too"
        fails:
            - 'after the load: no error at "$r2[2]"'
            - 'after the load: unexpected error cells-bad-math at "<math>$r2[2]</math>"'
```

```yaml case
name: an index into a repeat in its own template, and an answer's current response in its award, in a conditional not shown yet, are an error at the reference at load, and nothing more once it is shown
principle: DIAGNOSTICS-1.1
doenetML: |
    <booleanInput name="b"/><conditionalContent condition="$b"><repeat name="r" for="1 2" valueName="v"><math>$v+$r[1]</math></repeat><answer name="a"><mathInput/><award><math>$a.currentResponse</math></award></answer></conditionalContent>
    <p name="end">end</p>
expect: &e
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: "$r[1]" }, { level: error, marks: $a.currentResponse }]
steps:
    - { do: setBoolean, name: b, value: true, expect: *e }
expectedFailures:
    cells:
        ref: "#5130"
        reason: "the error is at the math that holds the reference, not at the reference"
        fails:
            - 'after the load: no error at "$r[1]"'
            - 'after the load: unexpected error doenet-e0005 at "<math>$v+$r[1]</math>"'
            - 'after step 1 (setBoolean): no error at "$r[1]"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0005 at "<math>$v+$r[1]</math>"'
```

```yaml case
name: a reference to a point inside a section or a paragraph in its own label, in a conditional not shown yet, is an error at load, and nothing more once it is shown
principle: DIAGNOSTICS-1.1
doenetML: |
    <booleanInput name="b"/><conditionalContent condition="$b"><point name="P">(1,2)<label><section>$P</section></label></point><point name="Q">(1,2)<label><p>$Q</p></label></point></conditionalContent>
    <p name="end">end</p>
expect: &e
    # Which error it is, and so where it is marked, is not specified: these are where today's is.
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $P }, { level: error, marks: $Q }]
steps:
    - { do: setBoolean, name: b, value: true, expect: *e }
```

```yaml case
name: in a repeat's template, a name after an index that another component there has, or the repeat's value after it, is no cycle
doenetML: |
    <p name="p"><repeat name="r" for="3 4" valueName="v"><math name="m">$v</math><math>$r[1].m</math></repeat></p>
    <p name="q"><repeat name="s" for="1 2" valueName="v"><math>$v</math><sequence to="$s[2].v"/></repeat></p>
expect: { showsOf: [{ name: p, shows: "33, 43" }, { name: q, shows: "11, 2, 21, 2" }] }
```

```yaml case
name: a math input started from, or bound to, the entry of a list that is the input is an error at each reference
principle: DIAGNOSTICS-2.4
doenetML: |
    <list name="l">1 $mi</list><mathInput name="mi" prefill="$l[2]"/>
    <list name="k">1 $mj</list><mathInput name="mj" bindValueTo="$k[2]"/>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $mi }
        - { level: error, marks: "$l[2]" }
        - { level: error, marks: $mj }
        - { level: error, marks: "$k[2]" }
```

```yaml case
name: an index into a sort or a shuffle in what it orders is an error at the reference, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: |
    <p><sort name="s"><math>1</math><math>$s[1]</math></sort></p><p><shuffle name="t"><math>1</math><math>$t[1]</math></shuffle></p>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: "$s[1]" }, { level: error, marks: "$t[1]" }]
```

```yaml case
name: an index into a select in an option, or into a conditional in its case, is an error at the reference, in every variant
principle: [DIAGNOSTICS-1.1, DIAGNOSTICS-2.5]
variants: [1, 2]
doenetML: |
    <select name="s"><option><math>1</math></option><option><math>$s[1]</math></option></select>
    <conditionalContent name="c"><case condition="true"><math>$c[1]</math></case></conditionalContent>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: "$s[1]" }, { level: error, marks: "$c[1]" }]
expectedFailures:
    cells:
        ref: "#5132"
        reason: "a blank, with no error"
        fails:
            - 'after the load (variant 1): no error at "$s[1]"'
            - 'after the load (variant 1): no error at "$c[1]"'
            - 'after the load (variant 2): no error at "$s[1]"'
            - 'after the load (variant 2): no error at "$c[1]"'
```

```yaml case
name: an answer's current response read by a math in its award, or by its own input's prefill, is an error at the reference
principle: answer.own-response
doenetML: |
    <answer name="a"><award><math>$a.currentResponse</math></award></answer>
    <answer name="b"><mathInput prefill="$b.currentResponse"/><award><when>true</when></award></answer>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $a.currentResponse }, { level: error, marks: $b.currentResponse }]
```

```yaml case
name: an answer's label that reads its current response is no cycle, and follows it
doenetML: |
    <answer name="a"><label>Answer $a.currentResponse</label><mathInput name="mi"/><award><when>true</when></award></answer><p name="p">$a.label</p>
expect: { showsOf: [{ name: p, shows: "Answer ＿" }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "Answer 5" }] } }
```

```yaml case
name: a fixed or fixLocation that reads its own, a group's hide that reads whether it is hidden, and two tags whose fixed or hide read each other's, are an error at each reference, and the rest renders
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
doenetML: |
    <number name="a" fixed="$a.fixed">1</number>
    <graph><point name="b" fixed="$c.fixed">(1,2)</point><point name="c" fixed="$b.fixed">(3,4)</point><point name="d" fixLocation="$d.fixLocation">(1,2)</point></graph>
    <group name="e" hide="$e.hidden"><number>1</number></group>
    <number name="f" hide="$g.hidden">1</number><number name="g" hide="$f.hidden">1</number>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $a.fixed }
        - { level: error, marks: $c.fixed }
        - { level: error, marks: $b.fixed }
        - { level: error, marks: $d.fixLocation }
        - { level: error, marks: $e.hidden }
        - { level: error, marks: $g.hidden }
        - { level: error, marks: $f.hidden }
```

```yaml case
name: a container whose fixed, fixLocation or hide reads that of what is in it, which takes the container's, is an error at the reference, and so is each of a container's and its content's that reads its own
principle: [INHERITANCE-1.5, DIAGNOSTICS-2.4]
doenetML: |
    <p name="a" fixed="$b.fixed"><number name="b">1</number></p>
    <graph name="c" fixLocation="$d.fixLocation"><point name="d">(1,2)</point></graph>
    <group name="e" hide="$f.hidden"><number name="f">1</number></group>
    <group name="g" fixed="$g.fixed"><number name="h" fixed="$h.fixed">1</number></group>
    <group name="i" hide="$i.hidden"><number name="j" hide="$j.hidden">1</number></group>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $b.fixed }
        - { level: error, marks: $d.fixLocation }
        - { level: error, marks: $f.hidden }
        - { level: error, marks: $g.fixed }
        - { level: error, marks: $h.fixed }
        - { level: error, marks: $i.hidden }
        - { level: error, marks: $j.hidden }
expectedFailures:
    cells:
        ref: "#5130"
        reason: "the error is at a tag, not at the reference, and one that reads its own in a container that does has none"
        fails:
            - 'after the load: no error at "$b.fixed"'
            - 'after the load: no error at "$d.fixLocation"'
            - 'after the load: no error at "$f.hidden"'
            - 'after the load: no error at "$h.fixed"'
            - 'after the load: no error at "$j.hidden"'
            - 'after the load: unexpected error doenet-e0005 at "<number name=\"b\">1</number>"'
            - 'after the load: unexpected error doenet-e0005 at "<point name=\"d\">(1,2)</point>"'
            - 'after the load: unexpected error doenet-e0005 at "<group name=\"e\" hide=\"$f.hidden\"><number name=\"f\">1</number></group>"'
```

```yaml case
name: a fixed that reads the tag's value, its container's or another's fixed, and a hide that reads another's hidden, are no cycle
doenetML: |
    <boolean name="t">true</boolean>
    <p name="p"><number name="a" fixed="$a.value > 0">1</number>|$a.fixed</p>
    <p name="q" fixed><number name="b" fixed="$q.fixed">2</number>|$b.fixed</p>
    <p name="r"><number name="c" fixed="$d.fixed">3</number><number name="d" fixed>4</number>|$c.fixed</p>
    <p name="s"><group hide="$t"><number name="e">5</number></group><boolean>$e.hidden</boolean>|<text hide="$c.hidden">x</text></p>
expect: { showsOf: [{ name: p, shows: "1|true" }, { name: q, shows: "2|true" }, { name: r, shows: "34|true" }, { name: s, shows: "true|x" }] }
```

```yaml case
name: a reference to a container written in it is an error at it, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: |
    <hint name="a"><p>$a</p></hint><solution name="b"><p>$b</p></solution><givenAnswer name="c"><p>$c</p></givenAnswer>
    <table name="d"><p>$d</p></table><stack name="e"><p>$e</p></stack><figure name="f"><p>$f</p></figure>
    <tabular><row><cell name="g">$g</cell></row></tabular><figure><caption name="h">$h</caption></figure>
    <sideBySide name="i"><p>$i</p></sideBySide>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $a }
        - { level: error, marks: $b }
        - { level: error, marks: $c }
        - { level: error, marks: $d }
        - { level: error, marks: $e }
        - { level: error, marks: $f }
        - { level: error, marks: $g }
        - { level: error, marks: $h }
        - { level: error, marks: $i }
```

```yaml case
name: a reference to a feedback, a description, a ref or a graph written in it is an error at it, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: |
    <feedback name="a" condition="true"><p>$a</p></feedback>
    <mathInput><description name="b"><p>$b</p></description></mathInput>
    <ref name="c" to="https://doenet.org">a $c</ref>
    <graph name="d"><text>$d</text></graph>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $a }
        - { level: error, marks: $b }
        - { level: error, marks: $c }
        - { level: error, marks: $d }
expectedFailures:
    cells:
        ref: "#5134"
        reason: "a ref and a graph written in themselves are a warning, and the description has a warning beside its error"
        fails:
            - 'after the load: no error at "$c"'
            - 'after the load: no error at "$d"'
            - 'after the load: unexpected warning doenet-w0107 at "$b"'
            - 'after the load: unexpected warning doenet-w0203 at "$c"'
            - 'after the load: unexpected warning doenet-w0203 at "$d"'
```

```yaml case
name: a point's label that reads a copy, a copyWithState or an extend of the point shows its coordinates, and follows it
principle: [VALUES-1.1, REFERENCES-1.4, COPIES-1.1]
doenetML: |
    <graph><point name="a">(1,2)<label>$b</label></point><point name="b" copy="$a"/>
    <point name="c">(3,4)<label>at <text>$d</text></label></point><point name="d" extend="$c"/>
    <point name="e">(5,6)<label>$f</label></point><point name="f" copyWithState="$e"/></graph>
expect:
    renders: { a: { label: "\\(\\left( 1, 2 \\right)\\)" }, b: { label: "\\(\\left( 1, 2 \\right)\\)" }, c: { label: "at (3, 4)" }, d: { label: "at (3, 4)" }, e: { label: "\\(\\left( 5, 6 \\right)\\)" } }
steps:
    - do: drag
      name: b
      to: [5, 6]
      expect: { renders: { a: { coords: [1, 2], label: "\\(\\left( 5, 6 \\right)\\)" }, b: { label: "\\(\\left( 5, 6 \\right)\\)" } } }
    - do: drag
      name: a
      to: [7, 8]
      expect: { renders: { a: { coords: [7, 8], label: "\\(\\left( 5, 6 \\right)\\)" }, b: { coords: [5, 6] } } }
    - do: drag
      name: c
      to: [7, 8]
      expect: { renders: { c: { label: "at (7, 8)" }, d: { coords: [7, 8], label: "at (7, 8)" } } }
```

```yaml case
name: a point's label that holds the point, in a copy of the point, shows the copy's coordinates, and follows the copy
principle: COPIES-1.4
doenetML: |
    <graph><point name="P">(0,0)<label>a $P</label></point><point name="P2" copy="$P"/></graph>
expect: { renders: { P: { label: "a \\(\\left( 0, 0 \\right)\\)" }, P2: { label: "a \\(\\left( 0, 0 \\right)\\)" } } }
steps:
    - { do: drag, name: P2, to: [3, 4], expect: { renders: { P: { label: "a \\(\\left( 0, 0 \\right)\\)" }, P2: { label: "a \\(\\left( 3, 4 \\right)\\)" } } } }
    - { do: drag, name: P, to: [-1, 2], expect: { renders: { P: { label: "a \\(\\left( -1, 2 \\right)\\)" }, P2: { label: "a \\(\\left( 3, 4 \\right)\\)" } } } }
```

```yaml case
name: an award that reads a point made from another whose label shows the award is no cycle, whatever holds the point
doenetML: |
    <answer><mathInput/><award name="w"><when>$b=1 or $c=1 or $d=1 or $e=1</when></award></answer>
    <graph><point name="a">(1,2)<label>$w</label></point><point name="b" extend="$a"/></graph>
    <p name="p"><point name="c" extend="$a"/></p><stack><p name="q"><point name="d" copy="$a"/></p></stack>
    <table><p name="r"><point name="e" extend="$a"/></p></table>
expect: { showsOf: [{ name: p, shows: "(1,2)" }, { name: q, shows: "(1,2)" }, { name: r, shows: "(1,2)" }] }
```

```yaml case
name: a section holding a reference to itself is one error, and a copy of it, a copy of that and an extend show its box again and report nothing more
principle: DIAGNOSTICS-2.4
doenetML: |
    <section name="S"><title>T</title><p name="q">hi [$S]</p></section>
    <section name="S2" copy="$S"/>
    <section name="S3" copy="$S2"/>
    <section name="S4" extend="$S"/>
    <p>after</p>
expect:
    shows: "T hi [⟦⟧] T hi [⟦⟧] T hi [⟦⟧] T hi [⟦⟧] after"
    diagnostics: [{ level: error, marks: $S }]
```

```yaml case
name: a section whose title holds the section is one error at the reference, with a copy of the section too
principle: DIAGNOSTICS-2.4
doenetML: |
    <section name="S"><title>T $S</title><p name="p">hi</p></section>
    <section name="S2" copy="$S"/>
expect:
    showsOf: [{ name: S.p, shows: hi }, { name: S2.p, shows: hi }]
    diagnostics: [{ level: error, marks: $S }]
```

```yaml case
name: a group or a module made with extend or copy, holding a reference to itself, is an error at that reference alone
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><group name="s"><p>1</p></group><module name="m"><p>1</p></module></setup>
    <group name="g" extend="$s"><p>$g</p></group>
    <group name="h" copy="$s"><p>$h</p></group>
    <module name="n" extend="$m"><p>$n</p></module>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $g }, { level: error, marks: $h }, { level: error, marks: $n }]
expectedFailures:
    js:
        ref: "#5146"
        reason: "another error, at the tag"
        fails:
            - 'after the load: unexpected error doenet-e0005 at "<group name=\"g\" extend=\"$s\"><p>$g</p></group>"'
            - 'after the load: unexpected error doenet-e0005 at "<group name=\"h\" copy=\"$s\"><p>$h</p></group>"'
            - 'after the load: unexpected error doenet-e0005 at "<module name=\"n\" extend=\"$m\"><p>$n</p></module>"'
```

```yaml case
name: an entry of a list that reads itself, before a reference to another list, is an error at the reference
doenetML: |
    <list name="b" type="boolean">true <boolean>$b[2]</boolean> $o</list><list name="o" type="boolean">false</list><p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: "$b[2]" }]
```

```yaml case
name: an index read from another entry of its list, or from a number read from that list, is no cycle
doenetML: |
    <setup><list name="o" type="number">5 6</list><list name="t" type="text">a b</list><number name="n">$k[2]</number></setup>
    <p name="p"><list name="l" type="number">$o[$l[2]] 2</list></p>
    <p name="q"><list name="k" type="text">$t[$n] 2</list></p>
expect: { showsOf: [{ name: p, shows: "6, 2" }, { name: q, shows: "b, 2" }] }
expectedFailures:
    js:
        ref: "#5145"
        reason: "false cycles: an error at the index in each list, and at the reference in the number"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: unexpected error doenet-e0005 at "$k[2]"'
            - 'after the load: unexpected error doenet-e0005 at "$l[2]"'
            - 'after the load: unexpected error doenet-e0005 at "$n"'
```

```yaml case
name: an index from a number the DoenetML fixes, to an entry that doesn't read the reference, is no cycle, though another entry does, or that entry reads the one after the reference
doenetML: |
    <setup><number name="n">2</number><number name="k">1</number></setup>
    <p name="p"><list name="t" type="text"><text>$x</text> b</list> <text name="x">$t[$n]</text></p>
    <p name="q"><list name="b" type="boolean"><boolean>$y</boolean> true</list> <boolean name="y">$b[$n] and true</boolean></p>
    <p name="r"><list name="s" type="text">a <text>$s[$k]</text></list></p>
    <p name="u"><list name="c" type="number">$d[$k] 2</list> <list name="d" type="number"><number>$c[2]</number></list></p>
expect: { showsOf: [{ name: p, shows: "b, b b" }, { name: q, shows: "true, true true" }, { name: r, shows: "a, a" }, { name: u, shows: "2, 2 2" }] }
expectedFailures:
    cells:
        ref: "#5136"
        reason: "in all but the last, a false cycle: an error at each reference on it"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: unexpected error doenet-e0005 at "$x"'
            - 'after the load: unexpected error doenet-e0005 at "$t[$n]"'
            - 'after the load: unexpected error doenet-e0005 at "$y"'
            - 'after the load: unexpected error doenet-e0005 at "$b[$n]"'
            - 'after the load: unexpected error doenet-e0005 at "$s[$k]"'
```

```yaml case
name: a math input started from a list's entry that a sequence gives is no cycle, though the entry before the sequence reads the input
doenetML: |
    <p name="p"><list name="t" type="text"><text>$mi</text> <sequence type="letters" length="2"/></list></p><mathInput name="mi" prefill="$t[2]"/>
expect: { shows: "a, a, b [a]" }
expectedFailures:
    js:
        ref: "#5145"
        reason: "a false cycle: an error at the reference to the input"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0005 at "$mi"'
```

```yaml case
name: a point held to a line, or drawn to a polygon, that goes through the point is an error at each reference, and so is an angle through a point that reads the angle
principle: DIAGNOSTICS-2.5
doenetML: |
    <point name="P"><constrainTo>$l</constrainTo>(1,2)</point><line name="l" through="$P (3,4)"/>
    <point name="Q"><attractTo>$g</attractTo>(1,2)</point><polygon name="g" vertices="$Q (3,4) (5,1)"/>
    <angle name="a" through="(1,0) (0,0) ($a.radians,1)"/>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $l }
        - { level: error, marks: $P }
        - { level: error, marks: $g }
        - { level: error, marks: $Q }
        - { level: error, marks: $a.radians }
expectedFailures:
    js:
        ref: "#5147"
        reason: "only one reference of each cycle is an error"
        fails:
            - 'after the load: no error at "$P"'
            - 'after the load: no error at "$Q"'
    cells:
        ref: "#5137"
        reason: "another error, at the constrainTo and the attractTo, not at the reference in them"
        fails:
            - 'after the load: no error at "$l"'
            - 'after the load: no error at "$g"'
            - 'after the load: unexpected error cells-boxed-referent at "<constrainTo>$l</constrainTo>"'
            - 'after the load: unexpected error cells-boxed-referent at "<attractTo>$g</attractTo>"'
```

```yaml case
name: a point held to a line through other points is no cycle
doenetML: |
    <graph><point name="P"><constrainTo>$l</constrainTo>(1,5)</point><line name="l" through="(3,1) (3,4)"/></graph>
expect: { renders: { P: { coords: [3, 5] } } }
```

```yaml case
name: a value reading itself through a function, a call of one, or an attribute it is computed by, is an error at the reference
principle: DIAGNOSTICS-2.5
doenetML: |
    <setup><function name="f">x</function></setup>
    <number name="n">$$f($n)</number> <evaluate name="e" function="$f" input="$e"/> <evaluate name="g" function="$g" input="1"/>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $n }, { level: error, marks: $e }, { level: error, marks: $g }]
```

```yaml case
name: a math's simplify, how a boolean compares and a list's maxNumber, reading the tag's own value, are an error at the reference
principle: DIAGNOSTICS-2.5
doenetML: |
    <math name="m" simplify="$m">1</math> <boolean name="b" symbolicEquality="$b">x = y</boolean> <list name="l" maxNumber="$l[1]">1 2</list>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $m }, { level: error, marks: $b }, { level: error, marks: "$l[1]" }]
expectedFailures:
    cells:
        ref: "#3010, #3535"
        reason: "simplify from a reference is refused, and symbolicEquality isn't read"
        fails:
            - 'after the load: no error at "$b"'
```

```yaml case
name: an input whose label reads the input is no cycle, and a math may read its own format
doenetML: |
    <mathInput name="mi" prefill="2"><label>now $mi</label></mathInput><mathInput name="mj" prefill="3"><label>$mk</label></mathInput><mathInput name="mk" extend="$mj"/>
    <math name="x">1 $x.format</math>
expect: { shows: "[2] [3] [3] 1 t e x t", renders: { mi: { label: "now \\(2\\)" } } }
```

```yaml case
name: a point's or a line's label may read a paragraph that shows an extend of the object
principle: VALUES-1.4
doenetML: |
    <graph><point name="a">(1,2)<label>$p.text</label></point><point name="c">(3,4)<label>at $q</label></point><line name="l" through="(0,0) (1,1)"><label>$r</label></line></graph>
    <p name="p"><point name="b" extend="$a"/></p><p name="q"><point name="d" extend="$c"/></p><p name="r"><line extend="$l"/></p>
expect:
    showsOf: [{ name: p, shows: "(1, 2)" }, { name: q, shows: "(3, 4)" }, { name: r, shows: "0 = -x + y" }]
    renders: { a: { label: "(1, 2)" }, c: { label: "at (3, 4)" } }
steps:
    - { do: drag, name: a, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(5, 6)" }], renders: { a: { label: "(5, 6)" } } } }
expectedFailures:
    js:
        ref: "#5186"
        reason: "a label that reads a paragraph showing an extend of its object is a cycle"
        fails:
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: renders c: label'
            - 'unexpected error doenet-e0005 at "$q"'
            - 'unexpected error doenet-e0005 at "$r"'
            - 'unexpected error doenet-e0005 at "<point name=\"d\" extend=\"$c\"/>"'
            - 'unexpected error doenet-e0005 at "<line extend=\"$l\"/>"'
    cells:
        ref: "#5187"
        reason: "the text of a paragraph that shows a line isn't known in a label"
        fails:
            - 'unexpected warning cells-unsupported at "<p name=\"r\"><line extend=\"$l\"/></p>"'
```

```yaml case
name: a point in an em in its own label shows the point, and follows it
doenetML: <graph><point name="P">(1,2)<label><em>$P</em></label></point><point name="Q">(3,4)<label>at <em>$Q</em></label></point></graph>
expect: { renders: { P: { label: "(1, 2)" }, Q: { label: "at (3, 4)" } } }
steps:
    - { do: drag, name: P, to: [5, 6], expect: { renders: { P: { label: "(5, 6)" } } } }
expectedFailures:
    js:
        ref: "#5186"
        reason: "it is a cycle, and the label is empty"
        fails:
            - 'after the load: renders P: label'
            - 'after step 1 (drag): renders P: label'
            - 'after the load: renders Q: label'
            - 'unexpected error doenet-e0005 at "$P"'
            - 'unexpected error doenet-e0005 at "$Q"'
```

```yaml case
name: a line in its own label, bare, in an em or by an extend, is its equation, and follows it; a circle there is an error, with a blank
principle: [VALUES-1.4, REFERENCES-2.2]
doenetML: |
    <graph>
      <line name="l" through="(0,0) (1,1)"><label>$l</label></line>
      <line name="m" through="(0,1) (1,1)"><label><em>$m</em></label></line>
      <line name="n" through="(0,0) (1,2)"><label>$n2</label></line>
      <circle name="c"><label>$c</label></circle>
      <circle name="d"><label>a $d2</label></circle>
    </graph>
    <setup><line name="n2" extend="$n"/><circle name="d2" extend="$d"/></setup>
expect:
    renders:
        l: { label: "\\(0 = -x + y\\)" }
        m: { label: "0 = y - 1" }
        n: { label: "\\(0 = -2 x + y\\)" }
        c: { label: "＿" }
        d: { label: "a ＿" }
    diagnostics: [{ level: error, marks: $c }, { level: error, marks: $d2 }]
expectedFailures:
    js:
        ref: "#5186, #5187"
        reason: "each line and circle in its own label is a cycle, and the label is empty"
        fails:
            - 'after the load: renders l: label'
            - 'after the load: renders m: it'
            - 'after the load: renders n: it'
            - 'after the load: renders c: label'
            - 'after the load: renders d: it'
            - 'unexpected error doenet-e0005 at "$m"'
            - 'unexpected error doenet-e0005 at "$n2"'
            - 'unexpected error doenet-e0005 at "$l"'
    cells:
        ref: "#3311, #5187"
        reason: "a warning, with no error box; a line in a label is a blank with a warning, not its equation"
        fails:
            - 'after the load: renders l: label'
            - 'after the load: renders m: label'
            - 'after the load: renders n: label'
            - 'after the load: renders c: label'
            - 'after the load: renders d: label'
            - 'no error at "$c"'
            - 'no error at "$d2"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected warning doenet-w0203 at "$m"'
            - 'unexpected warning doenet-w0203 at "$n2"'
            - 'unexpected warning doenet-w0203 at "$c"'
            - 'unexpected warning doenet-w0203 at "$d2"'
```

```yaml case
name: a display setting read in the tag's own content is no cycle
doenetML: <p name="p"><number name="x">1 + $x.displayDigits</number>|<number name="y" displayDecimals="2">1 + $y.displayDecimals</number>|<math name="z" displayDigits="5">x + $z.displayDigits</math></p>
expect: { showsOf: [{ name: p, shows: "4|3|x + 5" }] }
expectedFailures:
    js:
        ref: "#4793"
        reason: "a display setting read in the tag's own content is a cycle"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0005 at "$x.displayDigits"'
            - 'after the load: unexpected error doenet-e0005 at "$y.displayDecimals"'
            - 'after the load: unexpected error doenet-e0005 at "$z.displayDigits"'
```

```yaml case
name: a math written in an evaluate that reads the evaluate is only the warning about the misplaced child
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><function name="f">x+1</function></setup><p name="p"><evaluate name="e" function="$f" input="1"><math>$e</math></evaluate></p>
expect:
    showsOf: [{ name: p, shows: "2" }]
    diagnostics: [{ level: warning, marks: <math>$e</math> }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<math>$e</math>"'
            - 'after the load: unexpected warning doenet-w0107 at "<evaluate name=\"e\" function=\"$f\" input=\"1\"><math>$e</math></evaluate>"'
    cells:
        ref: "#5189"
        reason: "the math is a cycle, with an error box, and there is no warning about the child"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "<math>$e</math>"'
            - 'after the load: unexpected error doenet-e0005 at "$e"'
```

```yaml case
name: a reference to a setup written in it is an error at it, bare or in a math, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: |
    <setup name="s"><math>$s</math></setup><setup name="t"><p>a $t</p></setup>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $s }, { level: error, marks: $t }]
expectedFailures:
    js:
        ref: "#5188"
        reason: "no error at a reference to a setup in the setup"
        fails:
            - 'after the load: no error at "$s"'
            - 'after the load: no error at "$t"'
    cells:
        ref: "#5188"
        reason: "in a math, a type warning, not an error"
        fails:
            - 'after the load: no error at "$s"'
            - 'after the load: unexpected warning doenet-w0203 at "$s"'
```

```yaml case
name: a hide that reads whether what is inside the tag is hidden is an error at the reference, also where the tag never shows anything
principle: INHERITANCE-1.5
doenetML: |
    <graph><curve through="(1,2) (3,4)"><bezierControls><controlVectors hide="$v.hidden"><vector name="v">(1,0)</vector></controlVectors></bezierControls></curve></graph>
    <setup hide="$n.hidden"><number name="n">1</number></setup>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $v.hidden }, { level: error, marks: $n.hidden }]
expectedFailures:
    js:
        ref: "#5188"
        reason: "no error for the controlVectors"
        fails:
            - 'after the load: no error at "$v.hidden"'
    cells:
        ref: "#5188, #5130"
        reason: "the vector's name is refused, and the setup's cycle is marked at the whole tag"
        fails:
            - 'after the load: no error at "$n.hidden"'
            - 'after the load: unexpected error cells-unsupported-attribute at "name=\"v\""'
            - 'after the load: unexpected error doenet-e0005 at "<setup hide=\"$n.hidden\"><number name=\"n\">1</number></setup>"'
```

```yaml case
name: an index into a collect, written inside what the collect gathers from, is an error at the reference, and the rest renders
principle: DIAGNOSTICS-2.5
doenetML: |
    <section name="s"><p name="q"><math>1</math> <math>$ps[1]</math></p></section>
    <p name="p"><collect name="ps" from="$s" componentType="math"/></p>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: "$ps[1]" }]
expectedFailures:
    js:
        ref: "#5188"
        reason: "a second error, at the collect's from"
        fails:
            - 'after the load: unexpected error doenet-e0005 at "$s"'
    cells:
        ref: "#5188"
        reason: "no error, and the reference shows a math"
        fails:
            - 'after the load: no error at "$ps[1]"'
```

```yaml case
name: a reference in an iteration to an iteration an input picks, which may be its own, is an error at the reference, and the rest renders
doenetML: |
    <mathInput name="n" prefill="2"/><repeatForSequence name="r" length="2" valueName="v"><conditionalContent><case condition="$v=1"><text>one</text></case><else><p name="q">hi [$r[$n]]</p></else></conditionalContent></repeatForSequence><p name="p">after</p>
expect:
    showsOf: [{ name: p, shows: "after" }]
    diagnostics:
        - { level: error, marks: '$r[$n]' }
```

```yaml case
name: a reference to a container in the label of a point the container holds is an error at the reference, in a paragraph, a graph or a caption and in a text or a math in the label, and through its text it is no cycle
principle: DIAGNOSTICS-2.5
doenetML: |
    <p name="p"><point>(1,2)<label>$p</label></point></p><graph name="g"><point>(1,2)<label>$g</label></point></graph>
    <figure><caption name="c"><point>(1,2)<label>$c</label></point></caption></figure>
    <p name="t"><point>(1,2)<label><text>$t</text></label></point></p><p name="u"><point>(1,2)<label>$u.text</label></point></p>
    <p name="v"><point>(1,2)<label><math>$v</math></label></point></p>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $p }
        - { level: error, marks: $g }
        - { level: error, marks: $c }
        - { level: error, marks: $t }
        - { level: error, marks: $v }
expectedFailures:
    cells:
        ref: "#5134"
        reason: "in a text or a math in the label, a type warning, not a cycle"
        fails:
            - 'no error at "$t"'
            - 'no error at "$v"'
            - 'unexpected warning doenet-w0203 at "$v"'
            - 'unexpected warning doenet-w0203 at "$t"'
```

```yaml case
name: a reference to a container in the label of a point it holds, in a case not shown yet, is an error at load, and nothing more once it is shown
principle: DIAGNOSTICS-1.1
doenetML: <booleanInput name="b"/><conditionalContent condition="$b"><p name="q">Q <point>(1,2)<label>$q</label></point></p></conditionalContent><p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $q }]
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "Q (1,2)" }, { name: end, shows: end }] } }
```

```yaml case
name: a reference in the label of a point to what shows the container of the point again, a group, an iteration, or an extend of a tag or a module, is an error at each reference on the way
principle: DIAGNOSTICS-2.5
doenetML: |
    <div name="q1">Q<point>(1,2)<label>$g</label></point></div><group name="g">$q1</group>
    <div name="q2">Q<point>(1,2)<label>$r[1]</label></point></div><repeat name="r" for="1 2"><div>$q2</div></repeat>
    <div name="q3">Q<point>(1,2)<label>$s[1].w</label></point></div><repeat name="s" for="1 2"><div name="w">$q3</div></repeat>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $g }
        - { level: error, marks: $q1 }
        - { level: error, marks: "$r[1]" }
        - { level: error, marks: $q2 }
        - { level: error, marks: "$s[1].w" }
        - { level: error, marks: $q3 }
steps:
    - do: load
      doenetML: |
          <div name="q1">Q<point>(1,2)<label><group extend="$g"/></label></point></div><group name="g">$q1</group>
          <div name="q2">Q<point>(1,2)<label>$v</label></point></div><div name="w">$q2</div><div name="v" extend="$w"/>
          <div name="q3">Q<point>(1,2)<label>$n</label></point></div><module name="m"><moduleAttributes><text name="t">x</text></moduleAttributes><div>$q3 $t</div></module><module name="l" extend="$m"/><module name="n" extend="$l"/>
          <div name="q4">Q<point>(1,2)<label>$h[1]</label></point></div><repeat name="k" for="1 2"><div>$q4</div></repeat><repeat name="h" extend="$k"/>
          <p name="end">end</p>
      expect:
          showsOf: [{ name: end, shows: end }]
          diagnostics:
              - { level: error, marks: $g }
              - { level: error, marks: $q1 }
              - { level: error, marks: $v }
              - { level: error, marks: $q2 }
              - { level: error, marks: $w }
              - { level: error, marks: $n }
              - { level: error, marks: $q3 }
              - { level: error, marks: $m }
              - { level: error, marks: $l }
              - { level: error, marks: "$h[1]" }
              - { level: error, marks: $q4 }
expectedFailures:
    js:
        ref: "#5233"
        reason: "a cycle through an extend is marked at the tag"
        fails:
            - 'after step 1 (load): no error at "$g"'
            - 'after step 1 (load): no error at "$w"'
            - 'after step 1 (load): no error at "$m"'
            - 'after step 1 (load): no error at "$l"'
            - 'after step 1 (load): unexpected error doenet-e0005 at "<group extend=\"$g\"/>"'
            - 'after step 1 (load): unexpected error doenet-e0005 at "<div name=\"v\" extend=\"$w\"/>"'
            - 'after step 1 (load): unexpected error doenet-e0005 at "<module name=\"l\" extend=\"$m\"/>"'
            - 'after step 1 (load): unexpected error doenet-e0005 at "<module name=\"n\" extend=\"$l\"/>"'
    cells:
        ref: "#5233"
        reason: "a cycle through an extend is marked at the tag"
        fails:
            - 'after step 1 (load): no error at "$g"'
            - 'after step 1 (load): no error at "$w"'
            - 'after step 1 (load): no error at "$m"'
            - 'after step 1 (load): no error at "$l"'
            - 'after step 1 (load): unexpected error doenet-e0005 at "<group extend=\"$g\"/>"'
            - 'after step 1 (load): unexpected error doenet-e0005 at "<div name=\"v\" extend=\"$w\"/>"'
            - 'after step 1 (load): unexpected error doenet-e0005 at "<module name=\"l\" extend=\"$m\"/>"'
            - 'after step 1 (load): unexpected error doenet-e0005 at "<module name=\"n\" extend=\"$l\"/>"'
```

```yaml case
name: a name an option declares, whose point's label shows it through a tag outside the select, is an error at each reference
principle: DIAGNOSTICS-2.5
doenetML: <select><option><div name="q">Q<point>(1,2)<label>$w</label></point></div></option></select><div name="w">$q</div><p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: $w }, { level: error, marks: $q }]
expectedFailures:
    cells:
        ref: "#5627"
        reason: "a reference to a div named in an option is refused"
        fails:
            - 'no error at "$w"'
            - 'unexpected error cells-unsupported at "<label>$w</label>"'
```

```yaml case
name: a collect of what shows the container of a point, in the point's label, and two collects each of a paragraph holding the other, are an error at each reference
principle: [DIAGNOSTICS-2.5, collect.inside-source]
doenetML: |
    <div name="q">Q<point>(1,2)<label>$c</label></point></div><collect name="c" from="$w" componentType="div"/><section name="w"><div>$q</div></section>
    <section name="w1"><p>A<collect from="$w2" componentType="p"/></p></section><section name="w2"><p>B<collect from="$w1" componentType="p"/></p></section>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $c }
        - { level: error, marks: $w }
        - { level: error, marks: $q }
        - { level: error, marks: $w2 }
        - { level: error, marks: $w1 }
expectedFailures:
    js:
        ref: "#4815"
        reason: "marked at the whole collect"
        fails:
            - 'no error at "$w"'
            - 'no error at "$w2"'
            - 'no error at "$w1"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c\" from=\"$w\" componentType=\"div\"/>"'
            - 'unexpected error doenet-e0005 at "<collect from=\"$w2\" componentType=\"p\"/>"'
            - 'unexpected error doenet-e0005 at "<collect from=\"$w1\" componentType=\"p\"/>"'
    cells:
        ref: "#5130"
        reason: "one error for each cycle, at a collect"
        fails:
            - 'no error at "$c"'
            - 'no error at "$w"'
            - 'no error at "$q"'
            - 'no error at "$w2"'
            - 'no error at "$w1"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c\" from=\"$w\" componentType=\"div\"/>"'
            - 'unexpected error doenet-e0005 at "<collect from=\"$w2\" componentType=\"p\"/>"'
```

```yaml case
name: a collect from an iteration, or from a name a case declares, of what shows the container of a point, in the point's label, is an error at each reference
principle: DIAGNOSTICS-2.5
doenetML: |
    <div name="q1">Q<point>(1,2)<label>$c1</label></point></div><repeat name="r" for="1 2"><div>$q1</div></repeat><collect name="c1" from="$r[1]" componentType="div"/>
    <div name="q2">Q<point>(1,2)<label>$c2</label></point></div><conditionalContent><case condition="true"><section name="w"><div>$q2</div></section></case></conditionalContent><collect name="c2" from="$w" componentType="div"/>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: $c1 }
        - { level: error, marks: "$r[1]" }
        - { level: error, marks: $q1 }
        - { level: error, marks: $c2 }
        - { level: error, marks: $w }
        - { level: error, marks: $q2 }
expectedFailures:
    js:
        ref: "#4815"
        reason: "marked at the whole collect"
        fails:
            - 'no error at "$r[1]"'
            - 'no error at "$w"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c1\" from=\"$r[1]\" componentType=\"div\"/>"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c2\" from=\"$w\" componentType=\"div\"/>"'
    cells:
        ref: "#5130"
        reason: "one error for each cycle, at a collect"
        fails:
            - 'no error at "$c1"'
            - 'no error at "$r[1]"'
            - 'no error at "$q1"'
            - 'no error at "$c2"'
            - 'no error at "$w"'
            - 'no error at "$q2"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c1\" from=\"$r[1]\" componentType=\"div\"/>"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c2\" from=\"$w\" componentType=\"div\"/>"'
```

```yaml case
name: a collect from an extend, from a section showing a group or another collect, or read by an index into it or its extend, in the label of a point it shows, is an error at each reference
principle: DIAGNOSTICS-2.5
doenetML: |
    <div name="q1">Q<point>(1,2)<label>$c1[1]</label></point></div><collect name="c1" from="$w1" componentType="div"/><section name="w1"><div>$q1</div></section>
    <div name="q2">Q<point>(1,2)<label>$c2</label></point></div><section name="v2"><div>$q2</div></section><section name="w2" extend="$v2"/><collect name="c2" from="$w2" componentType="div"/>
    <div name="q3">Q<point>(1,2)<label>$c3</label></point></div><group name="g3"><div>$q3</div></group><section name="w3">$g3</section><collect name="c3" from="$w3" componentType="div"/>
    <div name="q4">Q<point>(1,2)<label>$c4</label></point></div><section name="v4"><div>$q4</div></section><section name="w4"><collect from="$v4" componentType="div"/></section><collect name="c4" from="$w4" componentType="div"/>
    <div name="q5">Q<point>(1,2)<label>$d5[1]</label></point></div><section name="w5"><div>$q5</div></section><collect name="c5" from="$w5" componentType="div"/><collect name="d5" extend="$c5"/>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: "$c1[1]" }
        - { level: error, marks: $w1 }
        - { level: error, marks: $q1 }
        - { level: error, marks: $c2 }
        - { level: error, marks: $w2 }
        - { level: error, marks: $v2 }
        - { level: error, marks: $q2 }
        - { level: error, marks: $c3 }
        - { level: error, marks: $w3 }
        - { level: error, marks: $g3 }
        - { level: error, marks: $q3 }
        - { level: error, marks: $c4 }
        - { level: error, marks: $w4 }
        - { level: error, marks: $v4 }
        - { level: error, marks: $q4 }
        - { level: error, marks: "$d5[1]" }
        - { level: error, marks: $c5 }
        - { level: error, marks: $w5 }
        - { level: error, marks: $q5 }
expectedFailures:
    js:
        ref: "#5546, #4815, #5233"
        reason: "marked at the whole collect, and nothing at the group, the extend or the inner collect on the way"
        fails:
            - 'no error at "$w1"'
            - 'no error at "$w2"'
            - 'no error at "$v2"'
            - 'no error at "$w3"'
            - 'no error at "$g3"'
            - 'no error at "$w4"'
            - 'no error at "$v4"'
            - 'no error at "$c5"'
            - 'no error at "$w5"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c1\" from=\"$w1\" componentType=\"div\"/>"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c2\" from=\"$w2\" componentType=\"div\"/>"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c3\" from=\"$w3\" componentType=\"div\"/>"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c4\" from=\"$w4\" componentType=\"div\"/>"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c5\" from=\"$w5\" componentType=\"div\"/>"'
    cells:
        ref: "#5130, #5547, #5512"
        reason: "one error for each cycle, at a collect, a refused index, or a type warning"
        fails:
            - 'no error at "$w1"'
            - 'no error at "$q1"'
            - 'no error at "$c2"'
            - 'no error at "$w2"'
            - 'no error at "$v2"'
            - 'no error at "$q2"'
            - 'no error at "$c3"'
            - 'no error at "$w3"'
            - 'no error at "$g3"'
            - 'no error at "$q3"'
            - 'no error at "$c4"'
            - 'no error at "$w4"'
            - 'no error at "$v4"'
            - 'no error at "$q4"'
            - 'no error at "$c5"'
            - 'no error at "$w5"'
            - 'no error at "$q5"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c2\" from=\"$w2\" componentType=\"div\"/>"'
            - 'unexpected error doenet-e0005 at "<collect name=\"c3\" from=\"$w3\" componentType=\"div\"/>"'
            - 'unexpected warning doenet-w0203 at "$c4"'
```

```yaml case
name: a point's label may read a paragraph that shows an extend of the point in a group, and one that shows it is a blank in a text there
principle: VALUES-1.4
doenetML: |
    <graph><point name="a">(1,2)<label>$p</label></point><point name="c">(3,4)<label><text>$q</text></label></point></graph>
    <p name="p">B: <group><point extend="$a"/></group></p><p name="q">C: <point extend="$c"/></p>
expect:
    showsOf: [{ name: p, shows: "B: (1, 2)" }, { name: q, shows: "C: (3, 4)" }]
    renders: { a: { label: "B: (1, 2)" }, c: { label: ＿ } }
    diagnostics: [{ level: error, marks: $q }]
steps:
    - { do: drag, name: a, to: [5, 6], expect: { showsOf: [{ name: p, shows: "B: (5, 6)" }], renders: { a: { label: "B: (5, 6)" } } } }
expectedFailures:
    js:
        ref: "#3311, #5186"
        reason: "no error, and no error box; a label that reads a paragraph showing an extend of its object is a cycle"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: renders a: label'
            - 'after the load: renders c: label'
            - 'unexpected error doenet-e0005 at "$p"'
            - 'unexpected error doenet-e0005 at "<point extend=\"$a\"/>"'
            - 'unexpected error doenet-e0005 at "<point extend=\"$c\"/>"'
            - 'after step 1 (drag): p shows'
            - 'after step 1 (drag): renders a: label'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$q"'
            - 'unexpected warning doenet-w0203 at "$q"'
```

```yaml case
name: a point's label may read a list, a sort or an extend of one that holds an extend of the point
principle: LISTS-1.1
doenetML: |
    <graph><point name="a">(1,2)<label>$l</label></point><point name="b">(3,4)<label>$s</label></point><point name="c">(5,6)<label>$t2</label></point><point name="d">(7,8)<label>$u</label></point></graph>
    <setup><list name="l"><point extend="$a"/><point>(0,0)</point></list><sort name="s" sortByProp="x"><point extend="$b"/><point>(0,0)</point></sort><sort name="t" sortByProp="x"><point extend="$c"/><point>(0,0)</point></sort><sort name="t2" extend="$t"/>
    <repeat name="r" for="1"><point extend="$d"/></repeat><sort name="u" sortByProp="x">$r[1]<point>(0,0)</point></sort></setup>
expect: { renders: { a: { label: "\\(\\left( 1, 2 \\right)\\), \\(\\left( 0, 0 \\right)\\)" }, b: { label: "\\(\\left( 0, 0 \\right)\\), \\(\\left( 3, 4 \\right)\\)" }, c: { label: "\\(\\left( 0, 0 \\right)\\), \\(\\left( 5, 6 \\right)\\)" }, d: { label: "\\(\\left( 0, 0 \\right)\\), \\(\\left( 7, 8 \\right)\\)" } } }
steps:
    - { do: drag, name: a, to: [9, 9], expect: { renders: { a: { label: "\\(\\left( 9, 9 \\right)\\), \\(\\left( 0, 0 \\right)\\)" } } } }
expectedFailures:
    cells:
        ref: "#5512"
        reason: "the points in the label are plain text"
        fails:
            - 'after the load: renders a: label'
            - 'after the load: renders b: label'
            - 'after the load: renders c: label'
            - 'after the load: renders d: label'
            - 'after step 1 (drag): renders a: label'
```

```yaml case
name: a point's label may read the group that holds the point alone, as it may the point
principle: NAMES-1.3
doenetML: <graph><group name="g"><point name="a">(1,2)<label>$g</label></point></group></graph>
expect: { renders: { a: { label: "\\(\\left( 1, 2 \\right)\\)" } } }
steps:
    - { do: drag, name: a, to: [3, 4], expect: { renders: { a: { label: "\\(\\left( 3, 4 \\right)\\)" } } } }
expectedFailures:
    cells:
        ref: "#5517"
        reason: "a cycle"
        fails:
            - 'after the load: renders a: label'
            - 'unexpected error doenet-e0005 at "$g"'
            - 'after step 1 (drag): renders a: label'
```

```yaml case
name: a point's label may read a collect that gathers the point, an extend or a copy of it, or what an extend or a copy of its graph holds
principle: collect.follows
doenetML: |
    <graph name="g"><point name="a">(1,2)<label>$c</label></point></graph><graph name="h"><point name="b">(3,4)<label>$d</label></point></graph><graph name="i"><point name="e">(5,6)<label>$f</label></point></graph><graph name="j"><point name="k">(7,8)<label>$m</label></point></graph>
    <graph name="h2"><point extend="$b"/></graph><graph name="i2" extend="$i"/><graph name="j2" copy="$j"/>
    <setup><collect name="c" from="$g" componentType="point"/><collect name="d" from="$h2" componentType="point"/><collect name="f" from="$i2" componentType="point"/><collect name="m" from="$j2" componentType="point"/></setup>
expect: { renders: { a: { label: "\\(\\left( 1, 2 \\right)\\)" }, b: { label: "\\(\\left( 3, 4 \\right)\\)" }, e: { label: "\\(\\left( 5, 6 \\right)\\)" }, k: { label: "\\(\\left( 7, 8 \\right)\\)" } } }
expectedFailures:
    js:
        ref: "#5186"
        reason: "a label that reads a collect gathering an extend of its object is a cycle"
        fails:
            - 'after the load: renders b: label'
            - 'after the load: renders e: label'
            - 'unexpected error doenet-e0005 at "$d"'
            - 'unexpected error doenet-e0005 at "$f"'
            - 'unexpected error doenet-e0005 at "<point extend=\"$b\"/>"'
            - 'unexpected error doenet-e0005 at "<collect name=\"d\" from=\"$h2\" componentType=\"point\"/>"'
            - 'unexpected error doenet-e0005 at "<collect name=\"f\" from=\"$i2\" componentType=\"point\"/>"'
    cells:
        ref: "#5512"
        reason: "a type warning at the collect, and the points in the label are plain text"
        fails:
            - 'after the load: renders a: label'
            - 'after the load: renders b: label'
            - 'after the load: renders e: label'
            - 'after the load: renders k: label'
            - 'unexpected warning doenet-w0203 at "$c"'
            - 'unexpected warning doenet-w0203 at "$d"'
            - 'unexpected warning doenet-w0203 at "$f"'
            - 'unexpected warning doenet-w0203 at "$m"'
```

```yaml case
name: a text, a math or a boolean holding a container is a type mix, so it is no cycle in the label of a point the container holds, in a sort or a collect there, or in the container
principle: VALUES-1.4
doenetML: |
    <div name="q">Q<point>(1,2)<label>$t $m $b</label></point></div><setup><text name="t">$q</text><math name="m">$q</math><boolean name="b">$q = 1</boolean></setup>
    <div name="r">R<point>(1,2)<label>$s</label></point></div><setup><text name="u">$r</text><sort name="s" sortByProp="text">$u<text>b</text></sort></setup>
    <div name="v">V<point>(1,2)<label>$c</label></point></div><setup name="w"><text>$v</text></setup><setup><collect name="c" from="$w" componentType="text"/></setup>
    <p name="p">P<text name="x">$y</text></p><p name="z"><text name="y">$p</text>|$t|$m|$b</p>
expect:
    showsOf: [{ name: p, shows: P＿ }, { name: z, shows: "＿ ⟦⟧|＿|＿|false" }]
    diagnostics:
        - { level: error, marks: $q }
        - { level: error, marks: $q }
        - { level: error, marks: $q }
        - { level: error, marks: $r }
        - { level: error, marks: $v }
        - { level: error, marks: $p }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning at the whole tag, with no error box, and a text shows nothing, not a blank"
        fails:
            - 'after the load: p shows'
            - 'after the load: z shows'
            - 'no error at "$q"'
            - 'no error at "$r"'
            - 'no error at "$v"'
            - 'no error at "$p"'
            - 'unexpected warning doenet-w0107 at "<text name=\"t\">$q</text>"'
            - 'unexpected warning doenet-w0107 at "<math name=\"m\">$q</math>"'
            - 'unexpected warning doenet-w0107 at "<boolean name=\"b\">$q = 1</boolean>"'
            - 'unexpected warning doenet-w0107 at "<text name=\"u\">$r</text>"'
            - 'unexpected warning doenet-w0107 at "<text>$v</text>"'
            - 'unexpected warning doenet-w0107 at "<text name=\"y\">$p</text>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: z shows'
            - 'no error at "$q"'
            - 'no error at "$r"'
            - 'no error at "$v"'
            - 'no error at "$p"'
            - 'unexpected warning doenet-w0203 at "$q"'
            - 'unexpected warning doenet-w0203 at "$r"'
            - 'unexpected warning doenet-w0203 at "$v"'
            - 'unexpected warning doenet-w0203 at "$p"'
```

```yaml case
name: a copy, in the label of a point, of a text or a math that reads the container of the point is a blank, as a reference to it is, with one error at the text's reference
principle: VALUES-1.4
doenetML: |
    <div name="q">Q<graph><point name="A">(1,2)<label>a <text copy="$t"/></label></point><point name="B">(3,4)<label>b $t</label></point></graph></div><setup><text name="t">$q</text></setup>
    <div name="r">R<graph><point name="C">(1,2)<label>c <math copy="$m"/></label></point></graph></div><setup><math name="m">$r</math></setup>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    renders: { A: { label: "a ＿" }, B: { label: "b ＿" }, C: { label: "c \\(＿\\)" } }
    diagnostics: [{ level: error, marks: $q }, { level: error, marks: $r }]
expectedFailures:
    js:
        ref: "#3311, #5511"
        reason: "no error, and no error box; the copy is a cycle"
        fails:
            - 'after the load: renders A: label'
            - 'after the load: renders C: label'
            - 'unexpected error doenet-e0005 at "<text copy=\"$t\"/>"'
            - 'unexpected error doenet-e0005 at "<math copy=\"$m\"/>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$q"'
            - 'no error at "$r"'
            - 'unexpected warning doenet-w0203 at "$q"'
            - 'unexpected warning doenet-w0203 at "$r"'
```

```yaml case
name: a text holding a container, written in a sort that compares texts, or read by a sort and a collect together, is no cycle in the label of a point the container holds
principle: VALUES-1.4
doenetML: <div name="q">Q<point>(1,2)<label>$s</label></point></div><setup><sort name="s" sortByProp="text"><text>$q</text><text>b</text></sort></setup><p name="end">end</p>
expect: { showsOf: [{ name: end, shows: end }], diagnostics: [{ level: error, marks: $q }] }
steps:
    - { do: load, doenetML: '<div name="r">R<point>(1,2)<label>$s $c</label></point></div><setup name="w"><text name="u">$r</text></setup><setup><sort name="s">$u<text>b</text></sort><collect name="c" from="$w" componentType="text"/></setup><p name="end">end</p>', expect: { showsOf: [{ name: end, shows: end }], diagnostics: [{ level: error, marks: $r }] } }
expectedFailures:
    js:
        ref: "#3311, #5516"
        reason: "no error, and no error box; a cycle in the first, and the second doesn't load"
        fails:
            - 'unexpected error doenet-e0005 at "$s"'
            - 'after step 1 (load): Error: Circular dependency involving 5.'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$q"'
            - 'unexpected warning doenet-w0203 at "$q"'
            - 'no error at "$r"'
            - 'unexpected warning doenet-w0203 at "$r"'
```

```yaml case
name: a text reads the text of an em, labels aside, so a point in the em may show that text in its label, and a text in the em that reads it is an error at each reference
principle: [VALUES-1.1, text.markup]
doenetML: |
    <em name="e">E<point name="a">(1,2)<label>$t</label></point></em><em name="f">F<point extend="$b"/></em><graph><point name="b">(3,4)<label>$u</label></point></graph>
    <p name="p"><text name="t">$e</text>|<text name="u">$f</text></p>
    <em name="h">H<point copy="$d"/></em><em name="i">I $k</em><graph><point name="d">(5,6)<label>$w</label></point><point name="k">(7,8)<label>$y</label></point></graph><p name="q"><text name="w">$h</text>|<text name="y">$i</text></p>
    <em name="g"><text>$v</text></em><text name="v">$g</text><p name="end">end</p>
expect:
    showsOf: [{ name: p, shows: "E(1, 2)|F(3, 4)" }, { name: q, shows: "H(5, 6)|I (7, 8)" }, { name: end, shows: end }]
    renders: { b: { label: "F(3, 4)" }, d: { label: "H(5, 6)" }, k: { label: "I (7, 8)" } }
    diagnostics: [{ level: error, marks: $v }, { level: error, marks: $g }]
expectedFailures:
    cells:
        ref: "#5515"
        reason: "a reference to an em in a text is a type warning and a blank"
        fails:
            - 'after the load: p shows'
            - 'after the load: renders b: label'
            - 'after the load: q shows'
            - 'after the load: renders d: label'
            - 'after the load: renders k: label'
            - 'unexpected warning doenet-w0203 at "$h"'
            - 'unexpected warning doenet-w0203 at "$i"'
            - 'no error at "$v"'
            - 'no error at "$g"'
            - 'unexpected warning doenet-w0203 at "$e"'
            - 'unexpected warning doenet-w0203 at "$f"'
            - 'unexpected warning doenet-w0203 at "$g"'
```

```yaml case
name: in the label of a point, a reference to a sort or a module's extend that is in error, or to a collect from such a sort, reports nothing more, though it holds the container of the point
principle: [DIAGNOSTICS-2.4, LISTS-2.5, PLACEMENT-1.3]
doenetML: |
    <div name="q">Q<point>(1,2)<label>$n</label></point></div><module name="m"><moduleAttributes><text name="t">x</text></moduleAttributes><div>$q $t</div></module><module name="n" extend="$m" t="y"/>
    <div name="r">R<point>(1,2)<label>$s</label></point></div><sort name="s"><div>$r</div><div>b</div></sort>
    <div name="u">U<point>(1,2)<label>$c</label></point></div><sort name="w"><div>$u</div><div>b</div></sort><collect name="c" from="$w" componentType="div"/>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: '<module name="n" extend="$m" t="y"/>' }
        - { level: error, marks: '<sort name="s"><div>$r</div><div>b</div></sort>' }
        - { level: error, marks: '<sort name="w"><div>$u</div><div>b</div></sort>' }
expectedFailures:
    cells:
        ref: "#5517, #5512"
        reason: "a cycle beside the error of the module's extend and of the sort, and a type warning at the collect"
        fails:
            - 'unexpected error doenet-e0005 at "$n"'
            - 'unexpected error doenet-e0005 at "$q"'
            - 'unexpected error doenet-e0060 at "<module name=\"n\" extend=\"$m\" t=\"y\"/>"'
            - 'unexpected error doenet-e0005 at "$s"'
            - 'unexpected error doenet-e0005 at "$r"'
            - 'unexpected warning doenet-w0203 at "$c"'
```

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
