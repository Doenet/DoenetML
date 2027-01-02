# Diagnostics

This document covers what errors, warnings and infos mean, what a diagnostic says, where it is
reported, and when a component a reader would meet with no name is reported.

Part of the [DoenetML principles](README.md). `DIAGNOSTICS-1.n` are Tier 1, author guarantees;
`DIAGNOSTICS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the
JavaScript core and the cells core; a case that names several principles sits under the first
(some of DIAGNOSTICS-2.9's are under DIAGNOSTICS-2.1 and DIAGNOSTICS-2.2). A result reads "shows" for what the rendered document shows,
and `＿` for a blank. A diagnostic is given by its level and the text it
marks. Its code and the words of its message are today's: they illustrate, and a maintainer may
change them without changing the rule (the Tier 3 note at the end).

---

### DIAGNOSTICS-1.1: every diagnostic is there at load, decided from the DoenetML alone

**Rule.** Every error, warning and info a document has is there when it first loads, decided from
what the author wrote, and stays. Nothing a reader does (an entry, a click, a drag), no value that
changes and no case shown adds or removes one. So an author who opens a document sees everything it
will ever report, without trying what a reader might do.

Every variant has the same diagnostics, infos and warnings too: a problem that only some variants
have is reported in each. Only what is written counts: `numToSelect="3"` decides an error, a `$n`
whose value is 3 doesn't. A problem that depends on values or the variant is not an error: the
component is missing (VALUES-1.2), with an info, or a warning when the author should write something
else (DIAGNOSTICS-2.2). An info says at load what a reader could cause, whatever the value is then
(DIAGNOSTICS-2.9).

**Examples.**

| Written                                                                                                        | Result                                                                                          |
| -------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><p>$nothing</p></case></conditionalContent>` | `e0104` at `$nothing` at load, though the case isn't shown. Checking `b` adds no error          |
| `<selectFromSequence from="1" to="2" numToSelect="3"/>`                                                        | `e0036` at the tag, in every variant                                                            |
| `<selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a" numToSelect="3"/>`         | `e0073` at the second tag, in every variant: "when `$a` = 1, it has 1 value to select 3 from"   |
| `<list name="l">1 2</list><selectFromSequence name="s" from="2" to="3"/><p>$l[$s]</p>`                          | an info at `$l[$s]` in every variant, though only the one that draws 3 shows `＿`                |
| `<list name="l">1 2 3</list><mathInput name="i"/><p>$l[$i]</p>`                                                | no error: shows `＿`, with an info `w0104` at `$l[$i]`. Typing `2` shows `2`, and the info stays |

**Exceptions.**

- An error found at load shows to readers too. The author sees it first.
- A selection that can't select in some variant is an error in every variant (CHOICES-2.5); one
  that a value decides is proven at load, as in the third example.

**Why.** An author who loads a document and sees no error must be able to trust that no reader, in
any variant, will meet one. A diagnostic that came only after some interaction wouldn't help either:
the author wouldn't know which interactions to try.

**Related.** DIAGNOSTICS-1.2, DIAGNOSTICS-2.2, DIAGNOSTICS-2.6, DIAGNOSTICS-2.9, VALUES-1.2,
CHOICES-1.2, CHOICES-2.5.

**Status.** Known violations: #2563 (selections that still error in some variants only), #3071
(errors still decided as the document runs, in content made after load), #3949 (the JavaScript core:
an info comes when a value makes its condition true, and goes when it no longer is), #5233 (both
cores: a cycle through an `extend` or a copy is marked at the tag, not at the reference), #1499 and
#5180 (the JavaScript core and the cells core: an index that names nothing in some variants has no
info).

**Cases.**

```yaml case
principle: DIAGNOSTICS-1.2
name: an error in a case not shown is decided at load, and shows its box at the case's place
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><p>$nothing</p></case></conditionalContent>
expect:
    shows: "[false] ⟦e0104⟧"
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] ⟦e0104⟧"
          diagnostics:
              - { level: error, marks: $nothing, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box at the place of a case not shown"
        fails:
            - "after the load: shows"
```

```yaml case
principle: DIAGNOSTICS-2.5
name: an error in a case not shown, among text, shows its box at the case's place, the text around it shown
doenetML: |
    <section><mathInput name="n" /> before <conditionalContent><case condition="$n = 1">nothing: $nada</case></conditionalContent> after</section>
expect:
    shows: "[] before ⟦e0104⟧ after"
    diagnostics:
        - { level: error, marks: $nada, code: doenet-e0104 }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] before nothing: ⟦e0104⟧ after"
          diagnostics:
              - { level: error, marks: $nada, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box at the place of a case not shown"
        fails:
            - "after the load: shows"
```

```yaml case
name: a selection that can never select is an error in every variant
doenetML: <selectFromSequence from="1" to="2" numToSelect="3"/>
variants: [1, 2, 3]
expect:
    diagnostics:
        - level: error
          marks: <selectFromSequence from="1" to="2" numToSelect="3"/>
          code: doenet-e0036
```

```yaml case
name: a selection a value can make impossible is an error in every variant
doenetML: <selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a" numToSelect="3"/>
variants: [1, 2, 3]
expect:
    diagnostics:
        - level: error
          marks: <selectFromSequence from="1" to="$a" numToSelect="3"/>
          code: doenet-e0073
```

```yaml case
principle: DIAGNOSTICS-2.1
name: "an index from an input is no error: an info, which stays when the index names an entry"
doenetML: <list name="l">1 2 3</list><mathInput name="i"/><p>$l[$i]</p>
expect:
    shows: 1, 2, 3 [] ＿
    diagnostics:
        - { level: info, marks: "$l[$i]", code: doenet-w0104 }
steps:
    - do: typeMath
      name: i
      value: "2"
      expect: { shows: "1, 2, 3 [2] 2" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "$l[$i]"'
```

```yaml case
name: a text in the case of a conditional and a math beside a text in its else, each extending the conditional, are an error each at load, and nothing more as the case changes
principle: REFERENCES-2.2
doenetML: |
    <booleanInput name="b"/><p name="p1">[<conditionalContent name="cc"><case condition="$b"><text extend="$cc"/></case><else><text>x</text><math extend="$cc"/></else></conditionalContent>]</p>
expect: { showsOf: [{ name: p1, shows: "[⟦⟧x⟦⟧]" }], diagnostics: &d7 [{ level: error, marks: '<text extend="$cc"/>' }, { level: error, marks: '<math extend="$cc"/>' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p1, shows: "[⟦⟧⟦⟧]" }], diagnostics: *d7 } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p1, shows: "[⟦⟧x⟦⟧]" }], diagnostics: *d7 } }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box at the place of the branch not shown"
        fails:
            - 'after the load: p1 shows'
            - 'after step 1 (setBoolean): p1 shows'
            - 'after step 2 (setBoolean): p1 shows'
```

```yaml case
name: a tag of another type made from a name in a case or in an iteration, not there yet, is an error at load, and nothing more once it is there
principle: REFERENCES-2.2
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/>
    <conditionalContent name="cc"><case condition="$b"><math name="m">x</math><point name="P">(1,2)</point></case></conditionalContent>
    <repeatForSequence name="r" length="$n" valueName="v"><math name="k">$v</math><p name="q">$v</p></repeatForSequence>
    <p name="p1">[<math extend="$r[1].q"/>] [<mathInput extend="$m"/>] [<text extend="$P"/>]</p>
    <p extend="$m"/><p extend="$cc.m"/><p extend="$r[1].k"/>
    <p name="after">c</p>
expect:
    showsOf: [{ name: p1, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }, { name: after, shows: "c" }]
    diagnostics:
        - { level: error, marks: '<math extend="$r[1].q"/>', code: doenet-e0063 }
        - { level: error, marks: '<mathInput extend="$m"/>', code: doenet-e0062 }
        - { level: error, marks: '<text extend="$P"/>', code: doenet-e0065 }
        - { level: error, marks: '<p extend="$m"/>', code: doenet-e0065 }
        - { level: error, marks: '<p extend="$cc.m"/>', code: doenet-e0065 }
        - { level: error, marks: '<p extend="$r[1].k"/>', code: doenet-e0065 }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p1, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p1, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a tag that can't be made from its source, written in a case or a template not shown yet, is an error at load, and nothing more once it is shown
principle: REFERENCES-2.2
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/>
    <setup><math name="mm">y</math><group name="gg"><math>1</math><text>a</text></group><group name="g"><text>a</text></group><module name="mod"><text>w</text></module></setup>
    <conditionalContent><case condition="$b"><p extend="$mm"/><group name="g2"><math>1</math><math>2</math></group><math extend="$g2"/><module extend="$mm"/><p name="u"><module extend="$mod"/></p></case></conditionalContent>
    <repeatForSequence length="$n" valueName="v"><p extend="$mm"/><p extend="$v"/><math extend="$gg"/><module extend="$g"/></repeatForSequence>
    <p name="after">c</p>
expect:
    showsOf: [{ name: after, shows: "c" }]
    diagnostics:
        - { level: error, marks: '<p extend="$mm"/>', code: doenet-e0065 }
        - { level: error, marks: '<math extend="$g2"/>', code: doenet-e0064 }
        - { level: error, marks: '<module extend="$mm"/>', code: doenet-e0065 }
        - { level: error, marks: '<p extend="$mm"/>', code: doenet-e0065 }
        - { level: error, marks: '<p extend="$v"/>', code: doenet-e0065 }
        - { level: error, marks: '<math extend="$gg"/>', code: doenet-e0064 }
        - { level: error, marks: '<module extend="$g"/>', code: doenet-e0065 }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: u, shows: "w" }, { name: after, shows: "c" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: after, shows: "c" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: an unknown tag, and a bare reference to a name whose type depends on the branch, in a case or a template not shown yet, are errors at load, and nothing more once shown
principle: CHOICES-1.5
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/>
    <conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent>
    <conditionalContent><case condition="$b"><p name="p">[<bogus/>] [$x]</p></case></conditionalContent>
    <p name="q">[<repeatForSequence length="$n"><foo/></repeatForSequence>]</p>
expect:
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
        - { level: error, marks: $x, code: doenet-e0094 }
        - { level: error, marks: <foo/>, code: doenet-e0002 }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: q, shows: "[⟦⟧]" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a math in a case extending the conditional that holds it is a cycle, an error at load, and nothing more once the case is shown
principle: NAMES-1.7
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><p name="p">[<math extend="$cc"/>]</p></case></conditionalContent>
expect:
    diagnostics: &e
        - { level: error, marks: $cc, code: doenet-e0005 }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: *e } }
expectedFailures:
    js:
        ref: "#5233"
        reason: "an error of another kind, at the tag, not at the reference"
        fails:
            - 'no error at "$cc"'
            - 'unexpected error doenet-e0065 at "<math extend=\"$cc\"/>"'
    cells:
        ref: "#5233"
        reason: "an error of another kind, at the tag, not at the reference"
        fails:
            - 'no error at "$cc"'
            - 'unexpected error doenet-e0063 at "<math extend=\"$cc\"/>"'
```

```yaml case
name: an extend that would change what its source makes, written in a case or a template not shown yet, is an error at load, and nothing more once it is shown
principle: REFERENCES-1.9
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/>
    <setup><repeat name="rr" for="1 2" valueName="w"><text>$w</text></repeat><conditionalContent><case name="c1" condition="true"><text>a</text></case></conditionalContent><module name="mod"><moduleAttributes><text name="title">t</text></moduleAttributes><p>$title</p></module><number name="nn">2</number></setup>
    <p><choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput></p>
    <conditionalContent><case condition="$b"><choiceInput extend="$ci" shuffleOrder/><choiceInput extend="$ci"><choice>c</choice></choiceInput><module extend="$mod" title="u"/><case extend="$c1"/><group extend="$rr"><text>z</text></group><repeat extend="$nn"/></case></conditionalContent>
    <repeatForSequence length="$n"><repeat extend="$rr"><text>z</text></repeat></repeatForSequence>
    <p name="after">c</p>
expect:
    showsOf: [{ name: after, shows: "c" }]
    diagnostics:
        - { level: error, marks: '<choiceInput extend="$ci" shuffleOrder/>', code: doenet-e0059 }
        - { level: error, marks: '<choiceInput extend="$ci"><choice>c</choice></choiceInput>', code: doenet-e0058 }
        - { level: error, marks: '<module extend="$mod" title="u"/>', code: doenet-e0060 }
        - { level: error, marks: '<case extend="$c1"/>', code: doenet-e0061 }
        - { level: error, marks: '<group extend="$rr"><text>z</text></group>', code: doenet-e0065 }
        - { level: error, marks: '<repeat extend="$nn"/>', code: doenet-e0071 }
        - { level: error, marks: '<repeat extend="$rr"><text>z</text></repeat>', code: doenet-e0057 }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: after, shows: "c" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: after, shows: "c" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: an extend that changes a sequence, one in an iteration or a select's pick, in a case or an option not shown, is an error at load, in every variant
principle: [REFERENCES-1.9, CHOICES-2.8]
doenetML: |
    <booleanInput name="b"/>
    <setup><sequence name="s" from="1" to="3"/><repeat name="rs" for="1 2" valueName="w"><sequence name="s" from="1" to="$w"/></repeat><select name="sq" numToSelect="2"><option><sequence from="1" to="3"/></option><option><sequence from="4" to="6"/></option></select></setup>
    <conditionalContent><case condition="$b"><p name="p">[<sequence extend="$s" to="5"/>] [<sequence extend="$rs[1].s" to="6"/>] [<sequence extend="$sq[2]" to="7"/>]</p></case></conditionalContent>
    <p><select><option><sequence extend="$s" to="8"/></option><option><text>other</text></option></select></p>
variants: [1, 2]
expect:
    diagnostics: &e
        - { level: error, marks: '<sequence extend="$s" to="5"/>', code: doenet-e0056 }
        - { level: error, marks: '<sequence extend="$rs[1].s" to="6"/>', code: doenet-e0056 }
        - { level: error, marks: '<sequence extend="$sq[2]" to="7"/>', code: doenet-e0056 }
        - { level: error, marks: '<sequence extend="$s" to="8"/>', code: doenet-e0056 }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }], diagnostics: *e } }
```

```yaml case
name: shuffleOrder on an extend of a choice input a select picked, in a case not shown, is an error at load
principle: REFERENCES-1.9
doenetML: |
    <booleanInput name="b"/>
    <p><select name="sp" numToSelect="2"><option><choiceInput><choice>a</choice><choice>b</choice></choiceInput></option><option><choiceInput><choice>c</choice><choice>d</choice></choiceInput></option></select></p>
    <conditionalContent><case condition="$b"><p name="p">[<choiceInput extend="$sp[1]" shuffleOrder/>]</p></case></conditionalContent>
expect:
    diagnostics: &e
        - { level: error, marks: '<choiceInput extend="$sp[1]" shuffleOrder/>', code: doenet-e0059 }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: *e } }
```

```yaml case
name: an award or a choice made with extend or copyWithState, in a case or a template not shown yet, is an error at load, and nothing more once it is shown
principle: ANSWERS-2.2
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/>
    <setup><award name="aw"><when>$b</when></award><choice name="c">a</choice></setup>
    <conditionalContent><case condition="$b"><answer><award extend="$aw"/></answer></case></conditionalContent>
    <repeatForSequence length="$n"><answer><award copyWithState="$aw"/></answer><choiceInput><choice extend="$c"/><choice>b</choice></choiceInput></repeatForSequence>
    <p name="after">c</p>
expect:
    showsOf: [{ name: after, shows: "c" }]
    diagnostics:
        - { level: error, marks: '<award extend="$aw"/>', code: doenet-e0078 }
        - { level: error, marks: '<award copyWithState="$aw"/>', code: doenet-e0078 }
        - { level: error, marks: '<choice extend="$c"/>', code: doenet-e0078 }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: after, shows: "c" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: after, shows: "c" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a select that can't make as many picks as it asks for, in a case, a template or an option not shown, is an error at load, in every variant, and nothing more once it is shown
principle: [CHOICES-2.5, CHOICES-2.8]
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/>
    <conditionalContent><case condition="$b"><p name="p">[<select numToSelect="3"><option>a</option></select>] [<select numToSelect="3" withReplacement="False"><option>c</option></select>] [<select numToSelect="3" withReplacement="true"><option>e</option></select>]</p></case></conditionalContent>
    <repeatForSequence length="$n"><select numToSelect="2" withReplacement="false"><option>g</option></select></repeatForSequence>
    <p><select><option><select numToSelect="3"><option>h</option></select></option><option>other</option></select></p>
variants: [1, 2]
expect:
    diagnostics:
        - { level: error, marks: <select numToSelect="3"><option>a</option></select>, code: doenet-e0035 }
        - { level: error, marks: '<select numToSelect="3" withReplacement="False"><option>c</option></select>', code: doenet-e0035 }
        - { level: error, marks: '<select numToSelect="2" withReplacement="false"><option>g</option></select>', code: doenet-e0035 }
        - { level: error, marks: <select numToSelect="3"><option>h</option></select>, code: doenet-e0035 }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [e, e, e]" }] } }
    - { do: typeMath, name: n, value: "2", expect: {} }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a number of picks written as a sum is read at load, so a select that can't make its picks is an error there, and one that can makes them
principle: [ATTRIBUTES-1.1, CHOICES-2.5]
doenetML: |
    <p name="p">[<select numToSelect="1+2"><option>a</option></select>]</p>
    <p name="q">[<select numToSelect="1+2" withReplacement><option>a</option></select>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[a, a, a]" }]
    diagnostics:
        - { level: error, marks: <select numToSelect="1+2"><option>a</option></select>, code: doenet-e0035 }
expectedFailures:
    js:
        ref: "#5074"
        reason: "an info beside the error, that the number of picks isn't a whole number from 0"
        fails:
            - 'after the load: unexpected info doenet-i0022 at "<select numToSelect=\"1+2\"><option>a</option></select>"'
```

```yaml case
name: an extend of an option is no option, an error at it, so a select left with too few options is an error too
principle: REFERENCES-1.9
doenetML: |
    <p name="p">[<select numToSelect="2"><option name="o1">a</option><option extend="$o1"/></select>]</p>
expect:
    diagnostics:
        - { level: error, marks: '<option extend="$o1"/>', code: doenet-e0061 }
        - { level: error, marks: '<select numToSelect="2"><option name="o1">a</option><option extend="$o1"/></select>', code: doenet-e0035 }
```

```yaml case
name: a tag of one value made from a list, of any entries, in a case, a template or an option not shown, is an error at load, in every variant, and nothing more once it is shown
principle: [REFERENCES-2.2, CHOICES-2.8]
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/>
    <setup><list name="l1" type="math">1 2</list><list name="l2" type="number"/><list name="l3" type="math">x + 1, y</list><list name="l4" type="text">a b, c</list><list name="l5" type="point">(1,2), (3,4)</list><list name="l6"><math>x</math> 2</list><list name="l7" extend="$l1"/><list name="l8" type="math">$l1</list><list name="l9" type="number" maxNumber="2.5">1 2 3</list></setup>
    <conditionalContent><case condition="$b"><p name="p">[<math extend="$l1"/>] [<math extend="$l3"/>] [<point extend="$l5"/>] [<number extend="$l9"/>]</p></case></conditionalContent>
    <p name="q">[<repeatForSequence length="$n"><number extend="$l2"/><text extend="$l4"/><math extend="$l6"/></repeatForSequence>]</p>
    <p><select><option><math extend="$l7"/></option><option><math extend="$l8"/></option></select></p>
variants: [1, 2]
expect:
    diagnostics:
        - { level: error, marks: '<math extend="$l1"/>', code: doenet-e0064 }
        - { level: error, marks: '<math extend="$l3"/>', code: doenet-e0064 }
        - { level: error, marks: '<point extend="$l5"/>', code: doenet-e0064 }
        - { level: error, marks: '<number extend="$l9"/>', code: doenet-e0064 }
        - { level: error, marks: '<number extend="$l2"/>', code: doenet-e0064 }
        - { level: error, marks: '<text extend="$l4"/>', code: doenet-e0064 }
        - { level: error, marks: '<math extend="$l6"/>', code: doenet-e0064 }
        - { level: error, marks: '<math extend="$l7"/>', code: doenet-e0064 }
        - { level: error, marks: '<math extend="$l8"/>', code: doenet-e0064 }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: q, shows: "[⟦⟧⟦⟧⟦⟧]" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a reference that can never name anything, and an attribute a tag doesn't have, are errors in an option not picked, in every variant
principle: [CHOICES-2.8, DIAGNOSTICS-2.7]
doenetML: |
    <setup><list name="l">1 2</list><math name="m1">1</math><group><math name="t">1</math><math name="t">2</math></group></setup>
    <select><option><p name="p">[$l[0]] [$nothing] [$t] [$m1.bogus]</p><p name="q"><math extend="$m1" bar="1"/></p></option><option><p>d</p></option></select>
variants: [1, 2]
expect:
    diagnostics:
        - { level: error, marks: "$l[0]", code: doenet-e0104 }
        - { level: error, marks: $nothing, code: doenet-e0104 }
        - { level: error, marks: $t, code: doenet-e0105 }
        - { level: error, marks: $m1.bogus, code: doenet-e0106 }
        - { level: error, marks: bar="1", code: doenet-e0004 }
```

```yaml case
name: a reference that can never name anything, and an attribute a tag doesn't have, in a case or a template not shown yet, are errors at load, and nothing more once shown
principle: [DIAGNOSTICS-2.7, DIAGNOSTICS-2.8]
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/>
    <setup><list name="l">1 2</list><math name="m1">1</math><group><math name="t">1</math><math name="t">2</math></group></setup>
    <conditionalContent><case condition="$b"><p name="p">[$l[0]] [$nothing] [$t] [$m1.bogus]</p><p><math extend="$m1" bar="1"/></p></case></conditionalContent>
    <p name="q">[<repeatForSequence length="$n"><text>$l[-1]</text><text>$typo</text></repeatForSequence>]</p>
    <repeatForSequence length="$n"><p><math extend="$m1" baz="1"/></p></repeatForSequence>
expect:
    diagnostics:
        - { level: error, marks: "$l[0]", code: doenet-e0104 }
        - { level: error, marks: $nothing, code: doenet-e0104 }
        - { level: error, marks: $t, code: doenet-e0105 }
        - { level: error, marks: $m1.bogus, code: doenet-e0106 }
        - { level: error, marks: bar="1", code: doenet-e0004 }
        - { level: error, marks: "$l[-1]", code: doenet-e0104 }
        - { level: error, marks: $typo, code: doenet-e0104 }
        - { level: error, marks: baz="1", code: doenet-e0004 }
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }] } }
    - { do: typeMath, name: n, value: "1", expect: {} }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a number whose attribute names nothing, in a case or a template not shown yet, is an error at the reference at load, and is made once shown, with its box after it
principle: DIAGNOSTICS-2.5
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/><setup><math name="mm">y</math></setup>
    <conditionalContent><case condition="$b"><p name="p">[<number displayDigits="$typo">5</number>] [<math>$typo2 + 1</math>]</p></case></conditionalContent>
    <p name="q">[<repeatForSequence length="$n"><number displayDigits="$mm.bogus">6</number></repeatForSequence>]</p>
expect:
    diagnostics:
        - { level: error, marks: $typo, code: doenet-e0104 }
        - { level: error, marks: $typo2, code: doenet-e0104 }
        - { level: error, marks: $mm.bogus, code: doenet-e0106 }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[5 ⟦⟧] [＿ + 1 ⟦⟧]" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: q, shows: "[6 ⟦⟧]" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: an index from a random choice that names nothing in some variants has the same info in every variant
doenetML: |
    <list name="l">1 2</list><selectFromSequence name="s" from="2" to="3"/><p name="p">$l[$s]</p><p name="q"><boolean>$s = 2</boolean></p>
expect: { diagnostics: [{ level: info, marks: "$l[$s]" }] }
steps:
    - { do: load, variant: 2, expect: { diagnostics: [{ level: info, marks: "$l[$s]" }] } }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info: an index past an end that can change is silent"
        fails:
            - 'no info at "$l[$s]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[$s]"'
```

### DIAGNOSTICS-1.2: every error shows as an error box

**Rule.** An error is meant to be obvious, so that an author fixes every error before the document
is used. Each error shows as an error box in the rendered document, where the author wrote its
cause, not only in the diagnostics list. The box says the line its error is on, or the first and the
last of several. One error is one error box, so two errors on one tag are two,
in the order written. Warnings and infos are in the
diagnostics list only.

- **A child in error** shows its error box in place of the child.
- **In a tag that can't show a child's error inside it** (a `<math>`, a list, an `<answer>`, a
  graphical object), the error box follows the tag, or is drawn below a `<graph>`.
- **A tag with an attribute in error** is made without the attribute (DIAGNOSTICS-2.8), and an error box
  follows the tag.
- **An error in content that isn't shown** (a `<setup>`, a hidden component, a case not shown, an
  option not selected) shows its error box where that content would be: the `<setup>`'s own place, the
  hidden component's, the `<conditionalContent>`'s, and, among the options of a `<select>`, where the
  option was written, before what a later option shows. DIAGNOSTICS-1.1 decides such errors at load,
  so the error box is there from the start.

**Examples.**

| Written                                                         | Result                                                                                        |
| --------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| `<p>3/7<foo/></p>`                                              | shows `3/7` and an error box in the `<p>`, `e0002` at `<foo/>`                                |
| `<graph><point>(1,2)</point><bogus/></graph><p>c</p>`           | the graph is drawn with its point, an error box below it, then `c`                            |
| `<p>before</p><setup><math>$nothing</math></setup><p>after</p>` | `before`, an error box, `after`; `e0104` at `$nothing`                                        |
| `<answer allowedErrorInNumber="0.00051">3/7</answer>`           | a working answer, then an error box; `e0004` at the attribute (it is `allowedErrorInNumbers`) |

**Exceptions.** Accessibility diagnostics (`doenet-a…`) are not errors, and show no error box.

**Why.** An error only in a list an author may not open can go unnoticed, as a misspelled attribute
does when the tag still works.

**Related.** DIAGNOSTICS-1.1, DIAGNOSTICS-2.4, DIAGNOSTICS-2.5, DIAGNOSTICS-2.8.

**Status.** Known violations: #2825. Of the examples, the answer shows no error box; so does an
error in a hidden component or a case not shown. A tag that isn't made, with several errors, shows one
box (also the cells core, #3075). #5073 (the JavaScript core shows the text inside an unknown tag
after its box).

**Cases.**

```yaml case
name: an unknown child shows its box in its place
doenetML: <p>3/7<foo/></p>
expect:
    shows: 3/7⟦e0002⟧
    diagnostics:
        - { level: error, marks: <foo/>, code: doenet-e0002 }
```

```yaml case
name: an error in a graph shows its box below the graph
doenetML: <graph><point>(1,2)</point><bogus/></graph><p>c</p>
expect:
    shows: "[graph] ⟦e0002⟧ c"
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
```

```yaml case
name: a box says the line its error is on, or the first and the last
doenetML: |
    <p>a</p>
    <foo name="f"/>
    <foo name="g">
    </foo>
    <graph><graph><foo name="h"/></graph></graph>
expect:
    renders: { f: { foundOn: [2, 2] }, g: { foundOn: [3, 4] }, h: { foundOn: [5, 5] } }
    diagnostics:
        - { level: error, code: doenet-e0002, marks: '<foo name="f"/>' }
        - { level: error, code: doenet-e0002, marks: "<foo name=\"g\">\n</foo>" }
        - { level: error, code: doenet-e0002, marks: '<foo name="h"/>' }
```

```yaml case
name: an error in a setup shows its box at the setup's place
doenetML: <p>before</p><setup><math>$nothing</math></setup><p>after</p>
expect:
    shows: before ⟦e0104⟧ after
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
```

```yaml case
name: an answer with an attribute in error works, and a box follows it
doenetML: <answer allowedErrorInNumber="0.00051">3/7</answer>
expect:
    shows: "[answer] ⟦e0004⟧"
    diagnostics:
        - {
              level: error,
              marks: allowedErrorInNumber="0.00051",
              code: doenet-e0004,
          }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: an error in a hidden component shows its box at the component's place
doenetML: <p>a</p><p hide><foo/></p><p>b</p>
expect:
    shows: a ⟦e0002⟧ b
    diagnostics:
        - { level: error, marks: <foo/>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box for an error in a hidden component"
        fails:
            - "after the load: shows"
```

```yaml case
name: the errors of a graph in a graph, and of a point in it, show their boxes below the outermost graph
doenetML: |
    <graph name="g">
      <graph name="h"><foo/><point name="P" qux="1">(1,2)</point></graph>
      <point name="Q">(4,5)</point>
    </graph>
    <p>after</p>
expect:
    shows: "[graph: graph, point] ⟦⟧ ⟦⟧ after"
    renders:
        P: { coords: [1, 2] }
        Q: { coords: [4, 5] }
    diagnostics:
        - { level: error, marks: <foo/>, code: doenet-e0002 }
        - { level: error, marks: qux="1", code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box for the attribute in error on the point"
        fails:
            - 'after the load: shows'
```

```yaml case
name: an unknown tag in a group or a repeat in a graph shows its box below the graph, once for each iteration, not beside it
doenetML: |
    <p name="before">a</p>
    <graph name="g">
      <group><foo/><point name="P">(1,2)</point></group>
      <graph name="h"><repeat for="1 2" valueName="v"><bar/></repeat></graph>
    </graph>
    <p name="after">b</p>
expect:
    shows: "a [graph: point, graph] ⟦⟧ ⟦⟧ ⟦⟧ b"
    renders: { P: { coords: [1, 2] } }
    diagnostics:
        - { level: error, marks: <foo/>, code: doenet-e0002 }
        - { level: error, marks: <bar/>, code: doenet-e0002 }
```

```yaml case
name: an unknown tag holding text shows its box in its place, and not the text
doenetML: <p>a <foo>hi</foo> b</p>
expect:
    shows: "a ⟦⟧ b"
    diagnostics:
        - { level: error, marks: <foo>hi</foo>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#5073"
        reason: "the text in the unknown tag is shown after its box"
        fails:
            - 'after the load: shows'
```

```yaml case
name: an error in a feedback not shown shows its box where the feedback would be
doenetML: |
    <p>a</p>
    <feedback condition="false"><p>b $typo</p></feedback>
    <p>c</p>
expect:
    shows: "a ⟦⟧ c"
    diagnostics:
        - { level: error, marks: $typo, code: doenet-e0104 }
```

```yaml case
name: two errors on one tag are two error boxes
principle: DIAGNOSTICS-2.8
doenetML: |
    <p name="p"><number foo="1" bar="2">3</number></p><p name="q"><number foo="1">$nothing</number></p>
expect:
    showsOf: [{ name: p, shows: "3 ⟦⟧ ⟦⟧" }, { name: q, shows: "＿ ⟦⟧ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: foo="1" }
        - { level: error, marks: bar="2" }
        - { level: error, marks: foo="1" }
        - { level: error, marks: $nothing }
expectedFailures:
    js:
        ref: "#2825, #3210"
        reason: "no box for an attribute in error, and a number made from nothing is NaN"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: an error in an option not picked shows its box where the option was written
principle: CHOICES-2.8
variants: [1, 2]
doenetML: |
    <p name="p"><select><option><bogus/>a</option><option>a<bogus2/></option></select></p><p name="q"><select><option>b<bogus/></option><option>b</option></select></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧a⟦⟧" }]
    diagnostics: [{ level: error, marks: <bogus/> }, { level: error, marks: <bogus2/> }, { level: error, marks: <bogus/> }]
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box for the error in the option not picked"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after the load (variant 2): p shows'
```

### DIAGNOSTICS-1.3: a component a reader would meet with no name is reported at load

**Rule.** A `<graph>`, an `<image>`, a `<video>`, a `<chart>` or an input (a `<textInput>`, a
`<mathInput>`, a `<booleanInput>`, a `<choiceInput>`, a `<matrixInput>`, a `<fractionInput>`, a
`<slider>`, or the input an `<answer>` makes), a `<matching>`, a `<cardSort>` or a `<parsons>`
(which a reader operates as an input) that has no short description and no label, and isn't
`decorative`, gets an accessibility diagnostic at its opening tag (`<graph`), of level 1: a reader
using a screen reader would meet it with no name. A short description or a label with no text in it
(empty or blank) is none. So is one that is a reference whose value is blank at load, and it stays
none when the reader fills it in. A `<label for>` naming the input is its label (one that is a graph
object's label, in a graph, isn't), and so is `labelIsName` on an input that has a name. A copy or
an extend that has its source's short description has one (`shortDescription.copy`). The input an
answer makes is reported at the `<answer`. A `<video>` has no label and isn't `decorative`: only a
short description names it.

An input written in an `<m>`, an `<me>` or an `<md>` (a `<mathInput>` or a `<textInput>`,
`m.inputs`, or an `inline` `<choiceInput>`, though how one is drawn there is open) is named by the
equation it is in, so it isn't reported: the equation read as text, with `blank` where the input
sits (`<m>x = <textInput/> + 3</m>` names it `x = blank + 3`, `<m>\frac{<textInput/>}{2} =
\sin(x)</m>` names it `blank/2 = sin(x)`, and an inline `<choiceInput>` in `<m>y = … x + 1</m>`
names it `y = blank x + 1`). In an `<md>`, it is the
input's row (`<mrow>`), without its alignment marker (`&` or `\amp`). With several inputs in the
equation, the blank of the one named is numbered (`blank 1 of 2 + blank = 5` names the first of
two). A short description or a label of its own (a `<label for>` too) names it instead.

It is decided at load, from what is written, so that the author finds out before a reader does. A
component hidden for now that may be shown (`hide="$b"`, a step a `<cascade>` holds back, a case of
a `<conditionalContent>` not chosen now) is reported at load too, and what the reader does adds or
removes none, nor does a reload from what was saved (DIAGNOSTICS-2.6). A component in a `<setup>`, or one that can never be shown (`hide` written as true,
inside something so hidden, a case whose condition is written `false`), isn't reported. An
accessibility diagnostic draws nothing: no error box, and the component is drawn as without it.

**Examples.**

| Written                                                                                                                                              | Result                                                                                      |
| ---------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `<graph/>`                                                                                                                                           | level 1 at `<graph`                                                                         |
| `<graph><shortDescription>A parabola</shortDescription></graph>`, `<image source="a.png" decorative/>`, `<textInput><label>Name</label></textInput>` | none                                                                                        |
| `<answer>x</answer>`                                                                                                                                 | level 1 at `<answer`: the input it makes has no name                                        |
| `<m>x = <textInput/> + 3</m>`                                                                                                                        | none: the equation names the input, `x = blank + 3`                                         |
| `<textInput name="ti"><label>$ti</label></textInput>`                                                                                                | level 1 at `<textInput` at load, as with no label; typing `x` keeps it                      |
| `<booleanInput name="b" prefill="true"><label>Hide</label></booleanInput><textInput hide="$b"/>`                                                     | level 1 at `<textInput` at load, though it is hidden; unchecking `b` shows it and adds none |
| `<setup><graph name="g"/></setup>`; `<textInput hide/>`                                                                                              | none                                                                                        |
| `<matching><match><premise>a</premise><response>1</response></match></matching>`                                                                     | level 1 at `<matching`                                                                      |

**Exceptions.**

- Which tags a short description names, and what it reads as: the `<shortDescription>` spec
  (`shortDescription.names`, `shortDescription.slider`). Math in a short description is an
  advisory of level 2 at the `<shortDescription` (`shortDescription.math`), not this rule.
- A title color with too little contrast: the `<section>` spec (`section.title-contrast`).
- A style's color with too little contrast: the `<styleDefinition>` spec
  (`styleDefinition.contrast`).

**Why.** A reader using a screen reader can't use what has no name, and a reader meets content an
author's document reveals later (a later step, a case chosen by an answer): reporting it only once it
is shown would tell the author after a reader had met it.

**Related.** DIAGNOSTICS-1.1, DIAGNOSTICS-2.4, DIAGNOSTICS-2.6, DIAGNOSTICS-2.9, ANSWERS-1.7.

**Status.** Known violations: #4244 (a component hidden for now, held back by a cascade, or in a
case not chosen is reported only once it is shown), #4248 (a `<slider>` with no name isn't
reported), #4289 (typing that blanks a label that is a reference adds one), #4381 (the JavaScript
core doesn't count a `<label for>` written after its input), #4374 (the JavaScript core gives no
warning for a `for` on the label of a graph object), #5244 (the cells core doesn't report a
`<parsons>` with no label).

**Cases.**

```yaml case
name: a graph, an image and a video with no short description, or an empty or blank one, are each reported at the opening tag
doenetML: |
    <graph name="g1"/>
    <graph name="g2"><shortDescription></shortDescription></graph>
    <graph name="g3"><shortDescription>   </shortDescription></graph>
    <graph name="g4"><shortDescription>A parabola</shortDescription></graph>
    <image name="i1" source="a.png"/>
    <image name="i2" source="a.png"><shortDescription></shortDescription></image>
    <image name="i3" source="a.png"><shortDescription>   </shortDescription></image>
    <image name="i4" source="a.png"><shortDescription>A cat</shortDescription></image>
    <video name="v1" youtube="tJ4ypc5L6uU"/>
    <video name="v2" youtube="tJ4ypc5L6uU"><shortDescription></shortDescription></video>
    <video name="v3" youtube="tJ4ypc5L6uU"><shortDescription>   </shortDescription></video>
    <video name="v4" youtube="tJ4ypc5L6uU"><shortDescription>A talk</shortDescription></video>
    <image name="i5"/>
    <video name="v5"/>
expect:
    accessibility:
        - { level: 1, marks: "<graph", code: doenet-a0001 }
        - { level: 1, marks: "<graph", code: doenet-a0001 }
        - { level: 1, marks: "<graph", code: doenet-a0001 }
        - { level: 1, marks: "<image", code: doenet-a0001 }
        - { level: 1, marks: "<image", code: doenet-a0001 }
        - { level: 1, marks: "<image", code: doenet-a0001 }
        - { level: 1, marks: "<image", code: doenet-a0001 }
        - { level: 1, marks: "<video", code: doenet-a0002 }
        - { level: 1, marks: "<video", code: doenet-a0002 }
        - { level: 1, marks: "<video", code: doenet-a0002 }
        - { level: 1, marks: "<video", code: doenet-a0002 }
```

```yaml case
name: a graph written over several lines is reported at its opening tag's name alone
doenetML: |
    <graph name="g">
      <point>(1,2)</point>
      <point>(3,4)</point>
    </graph>
expect:
    shows: "[graph: point, point]"
    accessibility:
        - { level: 1, marks: "<graph", code: doenet-a0001 }
```

```yaml case
name: an input with no short description and no label is reported; a short description, a label or labelIsName with a name names it
doenetML: |
    <textInput/>
    <textInput><shortDescription>Name</shortDescription></textInput>
    <textInput><label>Name</label></textInput>
    <textInput name="hello" labelIsName/>
    <textInput labelIsName/>
    <booleanInput/>
    <booleanInput><shortDescription>Agree</shortDescription></booleanInput>
    <booleanInput><label>Agree</label></booleanInput>
    <booleanInput name="agree" labelIsName/>
    <booleanInput labelIsName/>
    <choiceInput><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput><shortDescription>Pick</shortDescription><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput><label>Pick</label><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput name="choose" labelIsName><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput labelIsName><choice>a</choice><choice>b</choice></choiceInput>
    <matrixInput/>
    <fractionInput/>
    <mathInput/>
    <mathInput><shortDescription>Speed</shortDescription></mathInput>
    <mathInput><label><m>x</m></label></mathInput>
    <mathInput name="speed" labelIsName/>
    <mathInput labelIsName/>
expect:
    accessibility:
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
        - { level: 1, marks: "<booleanInput", code: doenet-a0003 }
        - { level: 1, marks: "<booleanInput", code: doenet-a0003 }
        - { level: 1, marks: "<choiceInput", code: doenet-a0003 }
        - { level: 1, marks: "<choiceInput", code: doenet-a0003 }
        - { level: 1, marks: "<matrixInput", code: doenet-a0003 }
        - { level: 1, marks: "<fractionInput", code: doenet-a0003 }
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
```

```yaml case
name: a short description or a label with no text in it is none
doenetML: |
    <mathInput><shortDescription></shortDescription></mathInput>
    <mathInput><shortDescription>   </shortDescription></mathInput>
    <mathInput><label></label></mathInput>
    <mathInput><label>   </label></mathInput>
    <mathInput><label><m>   </m></label></mathInput>
    <mathInput name="m" labelIsName="false"/>
expect:
    accessibility:
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
```

```yaml case
name: a label that is a reference whose value is blank at load is none
doenetML: <textInput name="ti1"><label>$ti1</label></textInput>
expect:
    accessibility:
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
```

```yaml case
name: a label that is a reference whose value isn't blank at load names the input
doenetML: <textInput name="ti2" prefill="my label"><label>$ti2</label></textInput>
expect:
    accessibility: []
```

```yaml case
name: a label that is a reference blank at load is still reported after the reader fills it in
doenetML: <textInput name="ti"><label>$ti</label></textInput>
expect:
    shows: "[]"
    accessibility:
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
steps:
    - do: typeText
      name: ti
      value: x
      expect:
          shows: "[x]"
          accessibility:
              - { level: 1, marks: "<textInput", code: doenet-a0003 }
```

```yaml case
name: a label that is a reference named at load stays a name when the reader blanks it
doenetML: <textInput name="ti" prefill="my label"><label>$ti</label></textInput>
expect:
    shows: "[my label]"
    accessibility: []
steps:
    - do: typeText
      name: ti
      value: ""
      expect:
          shows: "[]"
          accessibility: []
expectedFailures:
    js:
        ref: "#4289"
        reason: "typing that blanks the label adds the diagnostic"
        fails:
            - 'after step 1 (typeText): unexpected accessibility level 1 doenet-a0003 at "<textInput"'
```

```yaml case
name: the input an answer makes, with no short description and no label, is reported at the answer
doenetML: |
    <answer>x</answer>
    <answer type="text">hello</answer>
    <answer type="boolean">true</answer>
    <answer><choice credit="1">cat</choice><choice>dog</choice></answer>
    <answer><math>x</math></answer>
    <answer><award>x</award></answer>
    <answer><award><math>x</math></award></answer>
    <answer labelIsName>x</answer>
expect:
    accessibility:
        - { level: 1, marks: "<answer", code: doenet-a0004 }
        - { level: 1, marks: "<answer", code: doenet-a0004 }
        - { level: 1, marks: "<answer", code: doenet-a0004 }
        - { level: 1, marks: "<answer", code: doenet-a0004 }
        - { level: 1, marks: "<answer", code: doenet-a0004 }
        - { level: 1, marks: "<answer", code: doenet-a0004 }
        - { level: 1, marks: "<answer", code: doenet-a0004 }
        - { level: 1, marks: "<answer", code: doenet-a0004 }
```

```yaml case
name: an answer whose input is named by its label, its short description or labelIsName isn't reported
doenetML: |
    <answer><label>Speed</label>x</answer>
    <answer><shortDescription>Speed</shortDescription>x</answer>
    <answer name="enterX" labelIsName>x</answer>
expect:
    accessibility: []
```

```yaml case
name: an accessibility diagnostic draws nothing, as for an answer in a paragraph
doenetML: |
    <p name="p">Answer: <answer name="ans">x</answer></p>
expect:
    shows: "Answer: [answer]"
    accessibility:
        - { level: 1, marks: "<answer", code: doenet-a0004 }
```

```yaml case
name: a chart with no short description is reported, one with a short description isn't
doenetML: |
    <chart type="bar"><number>1</number></chart>
    <chart type="bar"><shortDescription>Bars</shortDescription><number>1</number></chart>
expect:
    accessibility:
        - { level: 1, marks: "<chart", code: doenet-a0001 }
```

```yaml case
name: a decorative image isn't reported, and one with decorative written false is
doenetML: |
    <image source="a.png" decorative/>
    <image source="a.png" decorative="false"/>
expect:
    accessibility:
        - { level: 1, marks: "<image", code: doenet-a0001 }
```

```yaml case
name: a decorative graph or chart isn't reported
doenetML: |
    <graph decorative/>
    <chart type="bar" decorative><number>1</number></chart>
expect:
    accessibility: []
```

```yaml case
name: a label for an input names it; one placed in a graph doesn't, with a warning
doenetML: |
    <textInput name="tiMissing"/>
    <label for="$tiLabeled">Your name</label>
    <textInput name="tiLabeled"/>
    <choiceInput name="ciMissing"><choice>A</choice><choice>B</choice></choiceInput>
    <label for="$ciLabeled">Pick one</label>
    <choiceInput name="ciLabeled"><choice>A</choice><choice>B</choice></choiceInput>
    <matrixInput name="miMissing"/>
    <label for="$miLabeled">Matrix A</label>
    <matrixInput name="miLabeled"/>
    <textInput name="tiInGraph"/>
    <graph><shortDescription>G</shortDescription><point>(1,2)<label for="$tiInGraph">A</label></point></graph>
expect:
    diagnostics:
        - { level: warning, marks: <label for="$tiInGraph">A</label>, code: doenet-w0021 }
    accessibility:
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
        - { level: 1, marks: "<choiceInput", code: doenet-a0003 }
        - { level: 1, marks: "<matrixInput", code: doenet-a0003 }
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
expectedFailures:
    js:
        ref: "#4374"
        reason: "no warning at the label"
        fails:
            - 'after the load: no warning at "<label for=\"$tiInGraph\">A</label>"'
```

```yaml case
name: a label for an answer names the input it makes
doenetML: |
    <answer name="ansMissing">2</answer>
    <label for="$ansLabeled">1+1=</label>
    <answer name="ansLabeled">2</answer>
expect:
    accessibility:
        - { level: 1, marks: "<answer", code: doenet-a0004 }
```

```yaml case
name: a label for an answer holding two written inputs names neither, with a warning
doenetML: |
    <label for="$ans">Prompt</label>
    <answer name="ans" handGraded><textInput name="first"/><textInput name="second"/></answer>
expect:
    diagnostics:
        - {
              level: warning,
              marks: '<label for="$ans">Prompt</label>',
              code: doenet-w0024,
          }
    accessibility:
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
```

```yaml case
name: an input in an m or an me is named by the equation, with a blank where it sits, and isn't reported
doenetML: |
    <m>x = <mathInput name="mi"/> + 3</m>
    <m>x = <textInput name="ti"/> + 3</m>
    <me>y = <textInput name="te"/></me>
expect:
    renders:
        mi: { shortDescription: x = blank + 3 }
        ti: { shortDescription: x = blank + 3 }
        te: { shortDescription: y = blank }
    accessibility: []
```

```yaml case
name: an inline choice input in an m is named by the equation too
doenetML: <m>y = <choiceInput inline name="ci"><choice>2</choice><choice>3</choice></choiceInput> x + 1</m>
expect:
    renders:
        ci: { shortDescription: y = blank x + 1 }
    accessibility: []
```

```yaml case
name: an input in a row of an md is named by that row, without its alignment marker
doenetML: |
    <md>
      <mrow>q \amp = \sin(x)</mrow>
      <mrow>w \amp = <textInput name="tiMacro"/></mrow>
      <mrow>z &amp;= <textInput name="tiAmpersand"/></mrow>
    </md>
expect:
    renders:
        tiMacro: { shortDescription: w = blank }
        tiAmpersand: { shortDescription: z = blank }
    accessibility: []
```

```yaml case
name: the equation that names an input is read as text, not as LaTeX
doenetML: <m>\frac{<textInput name="ti"/>}{2} = \sin(x)</m>
expect:
    renders:
        ti: { shortDescription: blank/2 = sin(x) }
    accessibility: []
```

```yaml case
name: of several inputs in an equation, the blank of the one named is numbered
doenetML: <m><textInput name="a"/> + <textInput name="b"/> = 5</m>
expect:
    renders:
        a: { shortDescription: blank 1 of 2 + blank = 5 }
        b: { shortDescription: blank + blank 2 of 2 = 5 }
    accessibility: []
```

```yaml case
name: an input's own short description or label names it, not the equation
doenetML: |
    <m>x = <textInput name="ti"><shortDescription>the derivative</shortDescription></textInput> + 3</m>
    <label for="$tl">Your favorite number</label>
    <m>x = <textInput name="tl"/> + 3</m>
expect:
    renders:
        ti: { shortDescription: the derivative }
        tl: { shortDescription: "" }
    accessibility: []
```

```yaml case
name: an extend or a copy that has its source's short description isn't reported
principle: [COPIES-1.11, REFERENCES-1.9]
doenetML: |
    <graph name="g"><shortDescription>A</shortDescription></graph>
    <graph extend="$g"/>
    <image name="i" source="a.png"><shortDescription>A</shortDescription></image>
    <image extend="$i"/>
    <textInput name="t"><shortDescription>A</shortDescription></textInput>
    <textInput extend="$t"/>
    <textInput copy="$t"/>
expect:
    accessibility: []
```

```yaml case
name: an input hidden for now by a value is reported at load, and stays reported as it is shown and hidden
doenetML: |
    <booleanInput name="b" prefill="true"><label>Hide</label></booleanInput>
    <textInput hide="$b"/>
expect:
    shows: "[true]"
    accessibility:
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
steps:
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[false] []"
          accessibility:
              - { level: 1, marks: "<textInput", code: doenet-a0003 }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true]"
          accessibility:
              - { level: 1, marks: "<textInput", code: doenet-a0003 }
expectedFailures:
    js:
        ref: "#4244"
        reason: "nothing is reported for it until it is first shown"
        fails:
            - 'after the load: no accessibility level 1 at "<textInput"'
```

```yaml case
name: what a cascade holds back is reported at load
doenetML: |
    <cascade>
      <section><answer name="q1"><mathInput name="mi"><label>q</label></mathInput><award>x</award></answer></section>
      <section><graph/><textInput/></section>
    </cascade>
expect:
    shows: "[answer]"
    accessibility:
        - { level: 1, marks: "<graph", code: doenet-a0001 }
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: {}
    - do: submit
      name: q1
      expect:
          shows: "[answer] [graph:] []"
          accessibility:
              - { level: 1, marks: "<graph", code: doenet-a0001 }
              - { level: 1, marks: "<textInput", code: doenet-a0003 }
expectedFailures:
    js:
        ref: "#4244"
        reason: "nothing is reported for what is held back until it is shown"
        fails:
            - 'after the load: no accessibility level 1 at "<graph"'
            - 'after the load: no accessibility level 1 at "<textInput"'
```

```yaml case
name: a case not chosen now is reported at load, and choosing it adds none
doenetML: |
    <booleanInput name="b"><label>Show</label></booleanInput>
    <conditionalContent><case condition="$b"><image source="a.png"/><textInput/></case></conditionalContent>
expect:
    shows: "[false]"
    accessibility:
        - { level: 1, marks: "<image", code: doenet-a0001 }
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] []"
          accessibility:
              - { level: 1, marks: "<image", code: doenet-a0001 }
              - { level: 1, marks: "<textInput", code: doenet-a0003 }
expectedFailures:
    js:
        ref: "#4244"
        reason: "nothing is reported for a case not chosen until it is chosen"
        fails:
            - 'after the load: no accessibility level 1 at "<image"'
            - 'after the load: no accessibility level 1 at "<textInput"'
```

```yaml case
name: nothing in a setup is reported
doenetML: <setup><graph name="g"/><textInput name="ti"/><image name="i" source="a.png"/></setup><p>x</p>
expect:
    shows: x
    accessibility: []
```

```yaml case
name: what can never be shown isn't reported
doenetML: |
    <textInput hide/>
    <conditionalContent><case condition="false"><textInput/></case></conditionalContent>
    <p hide><textInput/></p>
    <p>x</p>
expect:
    shows: x
    accessibility: []
```

```yaml case
name: a matching and a card sort with no short description and no label are reported; a short description or a label names them
doenetML: |
    <matching><match><premise>a</premise><response>1</response></match><match><premise>b</premise><response>2</response></match></matching>
    <matching><shortDescription>Match</shortDescription><match><premise>a</premise><response>1</response></match><match><premise>b</premise><response>2</response></match></matching>
    <matching><label>Match</label><match><premise>a</premise><response>1</response></match><match><premise>b</premise><response>2</response></match></matching>
    <cardSort><pile><card>a1</card><card>a2</card></pile><card>c</card></cardSort>
    <cardSort><shortDescription>Sort</shortDescription><pile><card>a1</card><card>a2</card></pile><card>c</card></cardSort>
    <cardSort><label>Sort</label><pile><card>a1</card><card>a2</card></pile><card>c</card></cardSort>
expect:
    accessibility:
        - { level: 1, marks: "<matching", code: doenet-a0003 }
        - { level: 1, marks: "<cardSort", code: doenet-a0003 }
```

```yaml case
name: a Parsons problem with no label and no short description is reported
doenetML: |
    <parsons><block>o</block><block>q</block></parsons><parsons><label>a</label><block>o</block><block>q</block></parsons>
expect: { accessibility: [{ level: 1, marks: "<parsons" }] }
```

---

```yaml case
name: a label for an input written after it is its label, as one written before it is
doenetML: <textInput name="a"/><label for="$a">Your name</label><label for="$b">Your age</label><mathInput name="b"/>
expect: { accessibility: [] }
expectedFailures:
    js:
        ref: "#4381"
        reason: "a label written after its input doesn't count"
        fails:
            - 'after the load: unexpected accessibility level 1 doenet-a0003 at "<textInput": For accessibility, `<textInput>` must have a short description or a label.'
```

## Levels

### DIAGNOSTICS-2.1: a diagnostic's level says what the author should do

**Rule.**

- **Error:** the DoenetML is invalid, can't be honored as written, or asks for what can never work,
  whatever the values (VALUES-1.4). The author must change it.
- **Warning:** the DoenetML is valid, but almost certainly not what was meant, or part of it does
  nothing. The author should change it.
- **Info:** the DoenetML is valid, and with values it has now, or that a reader could give it, part
  of it is missing (`＿`), degenerate or ignored. The info only explains what could be entered and
  what would then show (DIAGNOSTICS-2.9), so that the author isn't confused. Nothing needs to
  change. An info may also say that the document's variants aren't unique (some may repeat), and
  why (#3215, CHOICES-2.10).

A document with a warning has something to fix. A document waiting for its reader has none.

So a warning always has a fix: something the author can write, or take out, that does what they
meant. With none, it isn't a warning:

- How the core does its work, or how much work it does, is no diagnostic at all. The document is
  right.
- What the core can't do as written is an error, as above.
- What depends on a value a reader could give is an info (DIAGNOSTICS-2.9).

What the author wrote decides the level:

| What the author wrote                                                                           | Level                              |
| ----------------------------------------------------------------------------------------------- | ---------------------------------- |
| A tag, a name or an attribute that doesn't exist, or an attribute value the attribute can't use | error                              |
| A tag without an attribute it can't work without                                                | error, at the tag                  |
| What can never work, whatever the values, as VALUES-1.4 lists: a value of one type where another is read, a component with no value read as one, a word read as a boolean, a text ordered against a number, one value compared with a list of several, a function given more or fewer arguments than it takes, award content of another type than its input | error |
| Content inside a tag that can't be read, such as `<math>@</math>`                               | warning, with a blank there        |
| A tag without content it needs                                                                  | warning, at the tag                |
| Something valid that is ignored or does nothing, such as a fourth vertex of a triangle          | warning, at what is ignored        |
| A child that a later one of its kind always replaces, as the first of two titles (REFERENCES-1.7) | info, at the child replaced       |
| What depends on what a reader does                                                              | info, at load (DIAGNOSTICS-2.9)    |

An attribute value and content that can't be read differ because of what the author sees. Content
that can't be read leaves a blank where it is, which shows. A bad attribute leaves a tag that looks
as if it worked, so without an error box it is easy to miss. So `<point>[5,6]</point>` is a warning,
and `vertices="(1,2) [5,6] (7,8)"` on a `<polygon>` an error. What can never work is an error in
both (VALUES-1.4), and so is a word in a `<boolean>`: it shows `false`, as if it worked.

What can never work is judged by what the DoenetML fixes whatever the values are: types, what is
written as text, and the number of arguments a function is given (`$$f(1, 2)` of a function of one
input, LISTS-1.7) where no value decides it. Where another value in the same place would work, it is
a warning, or an info when the value can change (DIAGNOSTICS-2.2): an index that a `<number>` puts
past the end, two points at one place. What a tag ignores, working as it would without it, is a
warning too, and so is a binding that can never write (INTERACTION-1.1): the input still shows the
value.

A value of the right type that is out of the attribute's range is one it can't use, an error too:
`width="150%"`, `numVariants="2000"`. So is a value that the DoenetML shows to be missing, such as
a `preselectChoice="5"` with no fifth choice. A value given by a reference that nothing can change is
read as the document runs, so it is a warning (DIAGNOSTICS-2.2).

A tag placed where no parent uses it is a warning at that tag, not at what holds it, one for each,
whether it is written there or put there by a `<group>` or a `<repeat>` (a reference that puts one
there is marked itself); the editor's schema check is a hint, and the core's warning is what
decides. Loose text where none is used has no tag of its own, so its warning is at the tag it is in.
A `<cell>` outside a `<row>` and a `<row>` outside a `<tabular>` (a `<spreadsheet>` and a `<matrix>`
aside) are warnings too. So are a `<table>`, a `<tabular>` and a `<spreadsheet>` in a `<p>`: a
paragraph holds what is drawn within its lines, and a table is a block of its own (#3250). A
`<slider>` is one too (`slider.placement`). So is anything in a `<sideBySide>` but a block
component, each of which is a panel: an `<answer>`, an input, a `<math>`, a displayed equation,
loose text; the warning says to put it in a `<stack>`, which is one panel and holds anything
(`sideBySide.panels`, #3250).

Whether such a tag is still drawn depends on the tag: one that means something on its own is drawn
where it is (a `<p>` written directly in an `<ol>`, a `<section>` in a `<p>`, a `<table>`, a
`<tabular>`, a `<spreadsheet>` or a `<slider>` in a `<p>`, an `<answer>`, an input, a `<math>`, a
displayed equation or loose text in a `<sideBySide>` (each in a panel of its own), a `<label>` that
labels nothing), and one that exists only to serve its parent isn't drawn (a `<description>`, a
`<shortDescription>`, an `<xLabel>`, a `<yLabel>`, a `<constrainToGrid>`, a `<cascadeMessage>`
anywhere but directly in a cascade or directly in a division step of one). Whether a `<row>` or a
`<cell>` outside a table is drawn is open. A value tag leaving out a child it can't use is not
covered here.

Inside typeset math (an `<m>`, an `<me>`, or an `<mrow>` of an `<md>`), only what can be written in
LaTeX is drawn. A block tag there, such as a `<p>` or a `<section>`, isn't drawn, and there is a
warning at it (`m.block-tags`). An `<answer>` there isn't
drawn either, with a warning that suggests an input in the math answered with `forAnswer`
(`m.answer`).

**Examples.**

| Written                                                                                                                                                                                         | Result                                                                                                                                                                                                                                                 |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `<p>$nothing</p>`                                                                                                                                                                               | error `e0104` at `$nothing`: an error box in the `<p>`                                                                                                                                                                                                 |
| `<repeat name="r1" for="1 2" valueName="v"><math>$v</math></repeat><repeat extend="$r1" for="3 4"/>`                                                                                            | error `e0056` at the second `<repeat>`, an error box in its place                                                                                                                                                                                      |
| `<vector tail="(1,2)" head="(3,4)" displacement="(1,1)"/>`                                                                                                                                      | shows `(1, 1)`; warning `w0007` at `head="(3,4)"`: "The `head` attribute is ignored"                                                                                                                                                                   |
| `<math simplify simplify="none">x+x</math>`                                                                                                                                                     | shows `2 x`; warning `w0201` at `simplify="none"`                                                                                                                                                                                                      |
| `<section><constrainToGrid/></section><p>a</p>`                                                                                                                                                 | shows `a`; warning `w0107` at `<constrainToGrid/>`: it serves only its parent, so it does nothing there                                                                                                                                  |
| `<ol><li>a</li><p>b</p></ol>`                                                                                                                                                                   | shows `a b`; warning `w0107` at `<p>b</p>`: the `<p>` means something on its own, so it is still drawn (`ol.content`)                                                                                                                                  |
| `<p>a <tabular><row><cell>1</cell></row></tabular> b</p>`                                                                                                                                       | warning `w0107` at the `<tabular>`: a paragraph doesn't hold one                                                                                                                                                                                       |
| `<p>a <spreadsheet><cell>1</cell></spreadsheet> b</p>`                                                                                                                                          | the spreadsheet is drawn; warning `w0107` at it: a paragraph doesn't hold a spreadsheet                                                                                                                                                         |
| `<sideBySide><p>a</p><answer>x</answer></sideBySide>`                                                                                                                                           | shows `a [answer]`, in two panels; warning `w0107` at the `<answer>` that says to put the answer in a `<stack>`: a side by side holds blocks, and an answer means something on its own, so it is drawn in a panel of its own (`sideBySide.panels`) |
| `<p>a <m>x <p>y</p></m> b</p>`                                                                                                                                                                  | shows `a x b`; warning `w0107` at `<p>y</p>`: a paragraph can't be typeset inside LaTeX (`m.block-tags`)                                                                                                                                                |
| `<list name="l">1 2 3</list><mathInput name="i"/><p>$l[$i]</p>`                                                                                                                                 | shows `＿`; info `w0104` at `$l[$i]`                                                                                                                                                                                                                   |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><section name="S"><math>x</math></section></case></conditionalContent><collect from="$cc.S" componentType="math"/>` | shows nothing; info `w0072` at the `<collect>`                                                                                                                                                                                                         |
| `<graph name="g"><point>(1,2)</point></graph><p>\|<collect from="$g"/>\|</p>`                                                                                                                   | error at the `<collect>`: with no `componentType` it can't do what it is for; an error box in its place (`collect.no-component-type`)                                                                                                                  |

**Exceptions.**

- Where an error is reported and how it shows: DIAGNOSTICS-1.2, DIAGNOSTICS-2.4, DIAGNOSTICS-2.5.
- Which references are errors: DIAGNOSTICS-2.7. Which attributes: DIAGNOSTICS-2.8.
- An accessibility diagnostic (`doenet-a…`) isn't an error, a warning or an info: the cores give it
  a level of its own, 1, or 2 for an advisory, and this rule doesn't give its level. When a
  component with no name is reported is DIAGNOSTICS-1.3.
- Content a `<graph>` or a `<legend>` can't hold isn't drawn, though it means something on its
  own: a `<p>`, a `<section>` or loose text in a graph, and a `<point>` or text in a legend, each
  with a warning (`graph.children`, `legend.children`). Everything in a graph is placed by
  coordinates, and a legend holds only labels, so neither has a place for other content (decided
  on #3250).
- A shape with no text of its own (a `<polygon>`, a `<rectangle>`, a `<polyline>`, a
  `<lineSegment>`, a region between curves) outside a `<graph>` isn't drawn: at the document's top
  level it has no diagnostic, and in a `<p>` or other container that holds text it is a warning
  (`w0107`). A `<point>` or a `<line>` is shown there as its coordinates or its equation (decided on
  #3250).
- Content beside the sections and the titled blocks of a section with `asList`, such as the problems
  of a `<problems>`, isn't drawn, though it means something on its own, with a warning at it
  (`section.as-list`): the section shows those as a list, with its title, its `<introduction>` and
  its `<conclusion>` (decided on #3250).

**Why.** Some hosts refuse a document that has a warning, so a warning on a document with nothing to
fix leaves its author stuck.

**Related.** DIAGNOSTICS-2.2, DIAGNOSTICS-2.7, DIAGNOSTICS-2.8, DIAGNOSTICS-1.3.

**Status.** Known violations: #3311 (both cores: what can never work is a
warning, or gets no diagnostic), #3872 (the JavaScript core: a `<collect>` with no `componentType` is a
warning, `w0252`, with no error box), #4035 (the JavaScript core: no warning for a `<cell>` outside
a table, nor for a `<row>` at the top level), #4061 (the cells core: no warning for a `<point>` in a
shape other than a `<polygon>` or a `<polyline>`, such as a `<lineSegment>` or a `<circle>`, nor for
some shapes in a `<p>`, such as a `<lineSegment>`, a `<ray>` or a `<curve>`), #4384 (the JavaScript
core: the warning for what a `<sideBySide>` doesn't take directly doesn't say to use a `<stack>`,
and a `<slider>` in a `<sideBySide>` is warned about), #4261 (a `<slider>` whose `from` is above its
`to` is no error), #5232 (both cores: the warning for a misplaced tag is at what holds it, not at
the tag), #5234, #5235 and #5284 (both cores: values an attribute can't use, and a tag without an
attribute it can't work without, are warnings, or silent), #5290 (the cells core: no warning for a
`<p>` or a `<figure>` in a `<p>`, nor for text in a selection, a sequence or a sampler), #5351 (the
cells core: a tag a `<point>` doesn't take makes the point the error), #5558 (both cores: no warning
at content beside the sections of a section with `asList`), #4870, #4871, #4875, #5220 and #5223
(the cells core: false warnings, at every `<ref>` when a short description reads a value, at an
`<ndash/>` or a `<br/>` in a cell, at a repeat over a `<tally>`, at a comparison setting one award
uses, and at a `<=` or a `>=` in a choice's `credit`).

**Cases.**

```yaml case
name: a reference that names nothing is an error, a box in its place
doenetML: <p>$nothing</p>
expect:
    shows: ⟦e0104⟧
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
```

```yaml case
principle: DIAGNOSTICS-2.3
name: an extend of a repeat that changes for is an error that says what to write
doenetML: <repeat name="r1" for="1 2" valueName="v"><math>$v</math></repeat><repeat extend="$r1" for="3 4"/>
expect:
    shows: 1, 2 ⟦e0056⟧
    diagnostics:
        - level: error
          marks: <repeat extend="$r1" for="3 4"/>
          quotes: [<repeat>, $r1]
          code: doenet-e0056
```

```yaml case
principle: DIAGNOSTICS-2.8
name: an attribute ignored for another is a warning at it
doenetML: <vector tail="(1,2)" head="(3,4)" displacement="(1,1)"/>
expect:
    shows: (1, 1)
    diagnostics:
        - { level: warning, marks: 'head="(3,4)"', code: doenet-w0007 }
```

```yaml case
name: an attribute written twice is a warning at the one ignored
doenetML: <math simplify simplify="none">x+x</math>
expect:
    shows: 2 x
    diagnostics:
        - { level: warning, marks: simplify="none", code: doenet-w0201 }
```

```yaml case
principle: DIAGNOSTICS-2.9
name: a collect from a case a reader can show or hide is an info at load, which stays
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><section name="S"><math>x</math></section></case></conditionalContent><collect from="$cc.S" componentType="math"/>
expect:
    shows: "[false]"
    diagnostics:
        - level: info
          marks: <collect from="$cc.S" componentType="math"/>
          code: doenet-w0072
steps:
    - do: setBoolean
      name: b
      value: true
      expect: {}
    - do: setBoolean
      name: b
      value: false
      expect: {}
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (setBoolean): no info at "<collect from=\"$cc.S\" componentType=\"math\"/>"'
    cells:
        ref: "#3075, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<collect from=\"$cc.S\" componentType=\"math\"/>"'
```

```yaml case
name: a tag placed where no parent uses it is a warning
doenetML: <section><constrainToGrid/></section><p>a</p>
expect:
    shows: a
    diagnostics:
        - { level: warning, marks: <constrainToGrid/> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<constrainToGrid/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<section><constrainToGrid/></section>"'
```

```yaml case
name: a tag a group puts where no parent uses it is a warning
doenetML: <section><group><constrainToGrid/></group></section><p>a</p>
expect:
    shows: a
    diagnostics:
        - { level: warning, marks: <constrainToGrid/> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<constrainToGrid/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<section><group><constrainToGrid/></group></section>"'
```

```yaml case
name: text a spreadsheet doesn't use is a warning at the spreadsheet, and a tag one at the tag
doenetML: |
    <spreadsheet minNumRows="2" minNumColumns="2">hello <cell>a</cell><p>no</p><math>x</math></spreadsheet>
    <p>end</p>
expect:
    shows: "end"
    diagnostics:
        - { level: warning, marks: '<spreadsheet minNumRows="2" minNumColumns="2">hello <cell>a</cell><p>no</p><math>x</math></spreadsheet>' }
        - { level: warning, marks: <p>no</p> }
        - { level: warning, marks: <math>x</math> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<p>no</p>"'
            - 'after the load: no warning at "<math>x</math>"'
```

```yaml case
name: points or text written inside a polygon or a polyline do nothing, a warning at it
doenetML: |
    <graph>
      <polygon name="pg"><point>(1,2)</point><point>(3,4)</point></polygon>
      <polyline name="c">(1,2) (3,4) (5,0)</polyline>
    </graph>
    <p>$pg.numVertices $c.numVertices</p>
expect:
    shows: "[graph: polygon, polyline] 0 0"
    diagnostics:
        - { level: warning, marks: '<point>(1,2)</point>' }
        - { level: warning, marks: '<point>(3,4)</point>' }
        - {
              level: warning,
              marks: '<polyline name="c">(1,2) (3,4) (5,0)</polyline>',
              code: doenet-w0107,
          }
expectedFailures:
    js: &pgFails
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<point>(1,2)</point>"'
            - 'after the load: no warning at "<point>(3,4)</point>"'
            - 'after the load: unexpected warning doenet-w0107 at "<polygon name=\"pg\"><point>(1,2)</point><point>(3,4)</point></polygon>"'
```

```yaml case
name: a shape outside a graph draws nothing; at the top level it is silent, in a paragraph a warning
doenetML: |
    <polygon name="pg" vertices="(1,2) (3,4) (5,0)"/><rectangle name="r" width="2"/>
    <p>x <polygon vertices="(1,2) (3,4) (5,0)"/> y</p>
    <p>u <polyline vertices="(1,2) (3,4)"/> v</p>
    <p>w <rectangle/> z</p>
    <p>$r.area</p>
expect:
    shows: "x y u v w z 2"
    diagnostics:
        - { level: warning, marks: '<polygon vertices="(1,2) (3,4) (5,0)"/>' }
        - { level: warning, marks: '<polyline vertices="(1,2) (3,4)"/>' }
        - { level: warning, marks: <rectangle/> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<polygon vertices=\"(1,2) (3,4) (5,0)\"/>"'
            - 'after the load: no warning at "<polyline vertices=\"(1,2) (3,4)\"/>"'
            - 'after the load: no warning at "<rectangle/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>x <polygon vertices=\"(1,2) (3,4) (5,0)\"/> y</p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>u <polyline vertices=\"(1,2) (3,4)\"/> v</p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>w <rectangle/> z</p>"'
```

```yaml case
name: text, a cell or a sequence where a tabular or a row uses none is a warning at it
doenetML: |
    <tabular>
      <row>loose <cell>A</cell></row>
      <row><sequence from="1" to="2"/></row>
    </tabular>
    <tabular>text<row><cell>B</cell></row></tabular>
    <tabular><row><cell>B</cell></row><cell>C</cell></tabular>
expect:
    diagnostics:
        - {
              level: warning,
              marks: "<row>loose <cell>A</cell></row>",
              code: doenet-w0107,
          }
        - { level: warning, marks: '<sequence from="1" to="2"/>' }
        - {
              level: warning,
              marks: "<tabular>text<row><cell>B</cell></row></tabular>",
              code: doenet-w0107,
          }
        - { level: warning, marks: <cell>C</cell> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<sequence from=\"1\" to=\"2\"/>"'
            - 'after the load: no warning at "<cell>C</cell>"'
            - 'after the load: unexpected warning doenet-w0107 at "<row><sequence from=\"1\" to=\"2\"/></row>"'
            - 'after the load: unexpected warning doenet-w0107 at "<tabular><row><cell>B</cell></row><cell>C</cell></tabular>"'
```

```yaml case
name: a cell outside a row, or a row outside a tabular, is a warning
doenetML: <p>x <cell>A</cell> y</p><cell>B</cell><p>u <row><cell>C</cell></row> v</p><row><cell>D</cell></row>
expect:
    diagnostics:
        - { level: warning, marks: <cell>A</cell> }
        - { level: warning, marks: "<cell>B</cell>" }
        - { level: warning, marks: <row><cell>C</cell></row> }
        - { level: warning, marks: "<row><cell>D</cell></row>" }
expectedFailures:
    js:
        ref: "#5232, #4035"
        reason: "only the row in a paragraph is a warning, and it is at the paragraph"
        fails:
            - 'after the load: no warning at "<cell>A</cell>"'
            - 'after the load: no warning at "<cell>B</cell>"'
            - 'after the load: no warning at "<row><cell>C</cell></row>"'
            - 'after the load: no warning at "<row><cell>D</cell></row>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>u <row><cell>C</cell></row> v</p>"'
```

```yaml case
name: a table or a tabular in a paragraph is a warning at it
doenetML: <p>a <table><tabular><row><cell>1</cell></row></tabular></table> b</p><p>c <tabular><row><cell>2</cell></row></tabular> d</p>
expect:
    diagnostics:
        - { level: warning, marks: <table><tabular><row><cell>1</cell></row></tabular></table> }
        - { level: warning, marks: <tabular><row><cell>2</cell></row></tabular> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<table><tabular><row><cell>1</cell></row></tabular></table>"'
            - 'after the load: no warning at "<tabular><row><cell>2</cell></row></tabular>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>a <table><tabular><row><cell>1</cell></row></tabular></table> b</p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>c <tabular><row><cell>2</cell></row></tabular> d</p>"'
```

```yaml case
name: a circle, a triangle and a half plane outside a graph draw nothing; at the top level silent, in a paragraph a warning
doenetML: |
    <circle name="c" radius="2"/><triangle name="t"/><regionHalfPlane name="r"/>
    <p>x <circle radius="1"/> y</p>
    <p>u <triangle/> v</p>
    <p>w <regionHalfPlane/> z</p>
    <p>$c.radius $t.numVertices</p>
expect:
    shows: "x y u v w z 2 3"
    diagnostics:
        - { level: warning, marks: '<circle radius="1"/>' }
        - { level: warning, marks: <triangle/> }
        - { level: warning, marks: <regionHalfPlane/> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<circle radius=\"1\"/>"'
            - 'after the load: no warning at "<triangle/>"'
            - 'after the load: no warning at "<regionHalfPlane/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>x <circle radius=\"1\"/> y</p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>u <triangle/> v</p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>w <regionHalfPlane/> z</p>"'
```

```yaml case
name: a spreadsheet in a paragraph is a warning at it, and is still drawn
doenetML: <p>a <spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell>x</cell></spreadsheet> b</p>
expect:
    diagnostics:
        - { level: warning, marks: '<spreadsheet name="s" minNumRows="1" minNumColumns="1"><cell>x</cell></spreadsheet>' }
    renders:
        s: { kind: spreadsheet, numRows: 1, numColumns: 1, rows: [[x]] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<spreadsheet name=\"s\" minNumRows=\"1\" minNumColumns=\"1\"><cell>x</cell></spreadsheet>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>a <spreadsheet name=\"s\" minNumRows=\"1\" minNumColumns=\"1\"><cell>x</cell></spreadsheet> b</p>"'
```

```yaml case
name: a series in a section, written there or put there by a group or a repeat, is a warning at the series
doenetML: |
    <section><p>a</p><series>4</series></section>
    <section><p>b</p><group><series>5</series></group></section>
    <section><p>c</p><repeat for="1 2" valueName="v"><series>$v</series></repeat></section>
expect:
    shows: a b c
    diagnostics:
        - { level: warning, marks: <series>4</series>, quotes: [<series>] }
        - { level: warning, marks: <series>5</series>, quotes: [<series>] }
        - { level: warning, marks: <series>$v</series>, quotes: [<series>] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<series>4</series>" quoting ["<series>"]'
            - 'after the load: no warning at "<series>5</series>" quoting ["<series>"]'
            - 'after the load: no warning at "<series>$v</series>" quoting ["<series>"]'
            - 'after the load: unexpected warning doenet-w0107 at "<section><p>a</p><series>4</series></section>"'
            - 'after the load: unexpected warning doenet-w0107 at "<section><p>b</p><group><series>5</series></group></section>"'
            - 'after the load: unexpected warning doenet-w0107 at "<section><p>c</p><repeat for=\"1 2\" valueName=\"v\"><series>$v</series></repeat></section>"'
    cells:
        ref: "#5090"
        reason: "no warning for a series outside a chart"
        fails:
            - 'after the load: no warning at "<series>4</series>" quoting ["<series>"]'
            - 'after the load: no warning at "<series>5</series>" quoting ["<series>"]'
            - 'after the load: no warning at "<series>$v</series>" quoting ["<series>"]'
```

```yaml case
name: a series in a chart, an award in an answer and a legend in a graph, written there or put there by a group or a repeat, have no warning
doenetML: |
    <chart type="bar"><shortDescription>s</shortDescription><repeat for="1 2" valueName="v"><series>$v</series></repeat></chart>
    <chart type="bar"><shortDescription>s</shortDescription><group><series>1 2</series></group></chart>
    <chart type="bar"><shortDescription>s</shortDescription><series>1 2</series></chart>
    <answer name="a"><mathInput name="mj"/><group><award><when>$mj=x</when></award></group><award credit="0.5"><when>$mj=y</when></award></answer>
    <graph><legend/><point>(1,2)</point></graph>
    <p name="p">$a.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: typeMath, name: mj, value: x, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1" }] } }
```

```yaml case
name: a graph, a paragraph and a figure in a paragraph, written in an extend, are a warning each, and the source's own is reported once
principle: DIAGNOSTICS-2.4
doenetML: |
    <p name="p1">a<graph name="g"/></p><p name="p2">b</p><p name="p3" extend="$p2"><graph name="h"/><p>c</p></p><p name="p4" extend="$p1"><figure name="f"/></p>
expect:
    diagnostics:
        - { level: warning, marks: '<graph name="g"/>' }
        - { level: warning, marks: '<graph name="h"/>' }
        - { level: warning, marks: '<p>c</p>' }
        - { level: warning, marks: '<figure name="f"/>' }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced ones, and again at an extend"
        fails:
            - 'after the load: no warning at "<graph name=\"g\"/>"'
            - 'after the load: no warning at "<graph name=\"h\"/>"'
            - 'after the load: no warning at "<p>c</p>"'
            - 'after the load: no warning at "<figure name=\"f\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p1\">a<graph name=\"g\"/></p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p3\" extend=\"$p2\"><graph name=\"h\"/><p>c</p></p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p4\" extend=\"$p1\"><figure name=\"f\"/></p>"'
```

```yaml case
name: text in a selectFromSequence, which takes none, is a warning at it, and the selection is made
principle: DIAGNOSTICS-2.4
doenetML: <selectFromSequence from="2" to="2">string!</selectFromSequence>
expect:
    shows: "2"
    diagnostics:
        - { level: warning, marks: '<selectFromSequence from="2" to="2">string!</selectFromSequence>' }
```

```yaml case
name: a graph written in a point is a warning at it, and what is around the point shows
doenetML: |
    <p>a</p><point><graph/></point><p name="p">b</p>
expect:
    showsOf: [{ name: p, shows: "b" }]
    diagnostics:
        - { level: warning, marks: '<graph/>', quotes: ["`<graph>`"] }
expectedFailures:
    cells:
        ref: "#5351"
        reason: "the point is the error, with no warning at the graph"
        fails:
            - 'after the load: no warning at "<graph/>"'
            - 'after the load: unexpected error cells-unsupported at "<point><graph/></point>"'
```

```yaml case
name: a repeat over a tally of values from a repeat of points is no problem
doenetML: |
    <setup>
      <repeatForSequence name="r" from="1" to="3" valueName="i"><point name="P">($i,1)</point></repeatForSequence>
      <list type="number" name="v"><repeatForSequence from="1" to="3" valueName="j">$r[$j].P.x</repeatForSequence></list>
      <tally name="t">$v</tally>
    </setup>
    <p name="p"><repeat for="$t" valueName="c" indexName="i">$t.categories[$i]:$c </repeat></p>
expect:
    showsOf: [{ name: p, shows: "1:1, 2:1, 3:1" }]
```

### DIAGNOSTICS-2.2: the level follows where the condition comes from

**Rule.** The same condition can be reported at different levels, so the level is decided where
it is reported, not by its code.

- **From what the author wrote** (literals, the structure of the document), a condition is a
  mistake: a warning, or an error by DIAGNOSTICS-2.1.
- **From a value that can change**, it is an info, there at load whatever the value is then
  (DIAGNOSTICS-2.9). A value's type never changes (TYPES-1.1), so a type mismatch comes from what
  the author wrote, also where the value can change: it is an error (VALUES-1.4). Finding the
  condition only as the document runs doesn't make it an info: a `copyWithState` whose nested
  choices kept the source's is a warning, since the author should write `copy` (COPIES-1.3).

**A value can change** when it is, or reads:

- an input, an answer, a slider or a random choice;
- anything the reader can write to: what a `bindValueTo` references; an input's value child
  (`<mathInput>$a</mathInput>` writes `a`; `prefill` and a label don't); the target of
  `<updateValue>`, `<animateFromSequence>` or `<callAction>`; everything in a `<graph>` that isn't
  fixed, with what it references; a `<spreadsheet>` that isn't fixed. `fixed` (and `fixLocation`
  for a location) stops a write. A `<number>`, `<math>`, `<m>`, `<text>`, `<label>`, `<image>`,
  input or button whose only location is its `anchor` is dragged only to place it, which writes
  the `anchor`, not its value;
- state a reader sets by an action (opening a hint, a solution or a section; playing a video);
- what a composite makes, when its choice can change (a case's `condition`, a repeat's `for`).

Content written in place that an input or an action writes to is a value that can change, as
what a reference reaches is: a `<math name="m">` written inside a `<number>`, with
`<mathInput>$m</mathInput>` elsewhere, can change. Being dragged doesn't count: what is written in
place stays the author's even when a reader can drag it. Only the attributes of the value decide the level: a style,
display or rounding attribute, `hide` or `fixed` written with a changing value
(`<number displayDigits="$n">`) leaves a warning a warning.

**Examples.**

| Written                                                                              | Result                                                                                                                                                                             |
| ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `<list name="l">1 2 3</list><number name="i">0</number><p>$l[$i]</p>`                | shows `＿`; **warning** `w0104` at `$l[$i]`                                                                                                                                        |
| `<list name="l">1 2 3</list><mathInput name="i" prefill="0"/><p>$l[$i]</p>`          | shows `＿`; **info** `w0104` at `$l[$i]`                                                                                                                                           |
| `<sampleRandomNumbers type="gaussian" standardDeviation="-1"/>`                      | samples nothing, so shows `＿` (one `＿` for each of `numSamples`) and an error box; **error** at `standardDeviation="-1"`: the draw can't be honored as written (DIAGNOSTICS-2.1) |
| `<mathInput name="s"/><sampleRandomNumbers type="gaussian" standardDeviation="$s"/>` | shows `＿`; **info** `w0126` at the tag                                                                                                                                            |
| `<math name="m">8/</math><updateValue target="$m" newValue="3"/>`                    | shows `\frac{8}{＿}`; **info** at the `<math>` (math.display-blanks: a warning when nothing writes to it); click the button: `3`, and the info stays                                    |

**Exceptions.**

- **A condition the DoenetML decides can't be an info**, even inside a case, option or iteration:
  what is written there is still the author's.
  One exception: a value of a chart left out of view by a bound or by a histogram's cut points the
  author wrote (`chart.axes`, `chart.bins`). Showing only the main part of the data can be what the
  author means, and neither a warning nor an error is for what may be meant (decided on #3250).
- **When it isn't clear whether a value can change, the level leans to info.** A false info costs
  less than a false warning on a document that is fine. So a whole write target's subtree counts
  as writable, `fixed="$b"` counts as not fixed, and a reference from inside a graph that isn't
  fixed counts as writable.

**Why.** A warning asks the author to change something. A document that waits for its reader to
type has nothing to change, so its diagnostics are infos.

**Related.** DIAGNOSTICS-2.1, DIAGNOSTICS-2.9, CHOICES-2.1.

**Status.** Known violations: #2506 (an attribute component written as a literal, warnings a
component decides in content never made), #1499 (`w0181` past the end of a repeat), #3074 (a
sampler that samples nothing shows `NaN`, not `＿`), #4033 (the cells a `<conditionalContent>`
makes in a tabular's `<column>` are a warning, not an info), #4261 and #4270 (no info for a
`<slider>` whose range or step a value makes blank or impossible), #5341 (the cells core: an index into
a math that is one number is an error where a reader can change the math), #5379 (the cells core: no
warning for a circle too small for a point given by a reference).

**Cases.**

```yaml case
name: an index the DoenetML fixes out of range is a warning
doenetML: <list name="l">1 2 3</list><number name="i">0</number><p>$l[$i]</p>
expect:
    shows: 1, 2, 3 0 ＿
    diagnostics:
        - { level: warning, marks: "$l[$i]", code: doenet-w0104 }
```

```yaml case
principle: DIAGNOSTICS-2.9
name: an index from an input out of range at load is an info, which stays whatever the value is
doenetML: <list name="l">1 2 3</list><mathInput name="i" prefill="0"/><p>$l[$i]</p>
expect:
    shows: 1, 2, 3 [0] ＿
    diagnostics:
        - { level: info, marks: "$l[$i]", code: doenet-w0104 }
steps:
    - do: typeMath
      name: i
      value: "2"
      expect: { shows: "1, 2, 3 [2] 2" }
    - do: typeMath
      name: i
      value: "0"
      expect:
          shows: 1, 2, 3 [0] ＿
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "$l[$i]"'
```

```yaml case
name: an index from a blank input in an iteration lifted out by a reference is one info at the index, and follows the input
doenetML: |
    <mathInput name="n"/>
    <list name="g">7</list>
    <repeatForSequence from="1" to="5" valueName="i" name="r"><p><number>$i</number> $g[$n]</p></repeatForSequence>
    <div>$r[3]</div>
expect:
    shows: "[] 7 1 ＿ 2 ＿ 3 ＿ 4 ＿ 5 ＿ 3 ＿"
    diagnostics:
        - { level: info, marks: "$g[$n]" }
steps:
    - {
          do: typeMath,
          name: n,
          value: "1",
          expect: { shows: "[1] 7 1 7 2 7 3 7 4 7 5 7 3 7" },
      }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "$g[$n]"'
```

```yaml case
name: a sampler the DoenetML makes invalid is an error at the attribute, and its sample is a blank
doenetML: <sampleRandomNumbers type="gaussian" standardDeviation="-1"/>
expect:
    shows: ＿ ⟦⟧
    diagnostics:
        - { level: error, marks: standardDeviation="-1" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and the sample shows NaN"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "standardDeviation=\"-1\""'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers type=\"gaussian\" standardDeviation=\"-1\"/>"'
```

```yaml case
name: a sampler an input makes invalid is an info, and its sample is a blank
doenetML: <mathInput name="s"/><sampleRandomNumbers type="gaussian" standardDeviation="$s"/>
expect:
    shows: "[] ＿"
    diagnostics:
        - level: info
          marks: <sampleRandomNumbers type="gaussian" standardDeviation="$s"/>
          code: doenet-w0126
expectedFailures:
    js:
        ref: "#3074"
        reason: "shows `NaN`"
        fails:
            - "after the load: shows"
```

```yaml case
name: content written in place that an action writes to is a value that can change, so its condition is an info
doenetML: <p><math name="m">8/</math>|<math>8/</math></p><updateValue name="uv" target="$m" newValue="3"/>
expect:
    shows: '\frac{8}{＿}|\frac{8}{＿}'
    diagnostics:
        - { level: info, marks: <math name="m">8/</math> }
        - { level: warning, marks: <math>8/</math> }
steps:
    - do: click
      name: uv
      expect:
          shows: '3|\frac{8}{＿}'
expectedFailures:
    js:
        ref: "#3509"
        reason: "no diagnostic"
        fails:
            - 'no info at "<math name=\"m\">8/</math>"'
            - 'no warning at "<math>8/</math>"'
```

```yaml case
principle: ACTIONS-1.4
name: an updateValue on an entry past the end of a list that can grow is an info at load, changes nothing, and sets the entry once it is there
doenetML: |
    <list name="scores" type="number"/> | <list name="two" type="number">1 2</list>
    <updateValue name="add" target="$scores" newValue="$scores 5"/>
    <updateValue name="first" target="$scores[1]" newValue="$scores[1] + 1"/>
    <updateValue name="addTwo" target="$two" newValue="$two 3"/>
    <updateValue name="third" target="$two[3]" newValue="7"/>
expect: { shows: "| 1, 2", diagnostics: [{ level: info, marks: '<updateValue name="first" target="$scores[1]" newValue="$scores[1] + 1"/>', code: doenet-w0043 }, { level: info, marks: '<updateValue name="third" target="$two[3]" newValue="7"/>', code: doenet-w0043 }] }
steps:
    - do: click
      name: first
      expect:
          shows: "| 1, 2"
    - do: click
      name: third
      expect:
          shows: "| 1, 2"
    - do: click
      name: add
      expect:
          shows: "5 | 1, 2"
    - do: click
      name: first
      expect:
          shows: "6 | 1, 2"
    - do: click
      name: addTwo
      expect:
          shows: "6 | 1, 2, 3"
    - do: click
      name: third
      expect:
          shows: "6 | 1, 2, 7"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: no info at "<updateValue name=\"first\" target=\"$scores[1]\" newValue=\"$scores[1] + 1\"/>"'
            - 'no info at "<updateValue name=\"third\" target=\"$two[3]\" newValue=\"7\"/>"'
```

```yaml case
principle: ACTIONS-1.4
name: a list write a fixed that a value decides may refuse is an info at load, and one refused by a fixed the DoenetML writes is an error at load, whatever a value fixes around it
doenetML: |
    <booleanInput name="bi" prefill="true"/>
    <booleanInput name="bi2"/>
    <p name="v"><list name="l1" type="number" fixed="$bi">1 2</list> | <math name="a">1</math> <math name="b" fixed="$bi">2</math> | <group fixed="$bi"><list name="l3" type="number">1 2</list></group> | <list name="inner" type="number" fixed="$bi">1 2</list> | <list name="w" type="number" fixed>1 2</list> | <group fixed="$bi"><list name="w2" type="number" fixed="true">1 2</list></group> | <math name="c" fixed>1</math> <math name="d" fixed="$bi2">2</math></p>
    <graph><point name="Q" fixLocation="$bi">(1, 2)</point></graph>
    <p name="pts"><list name="l5" type="point">(3, 4) $Q</list> | <list name="w3" type="point" fixed>(3, 4) $Q</list></p>
    <list name="l2">$a $b</list>
    <list name="l4" type="number">$inner</list>
    <list name="w4">$c $d</list>
    <updateValue name="u1" target="$l1" newValue="5 6"/>
    <updateValue name="u2" target="$l2" newValue="5 6"/>
    <updateValue name="u3" target="$l3" newValue="5 6"/>
    <updateValue name="u4" target="$l4" newValue="5 6"/>
    <updateValue name="u5" target="$l5" newValue="(5, 6) (7, 8)"/>
    <p name="btn"><updateValue name="uw" target="$w" newValue="5 6"/><updateValue name="uw2" target="$w2" newValue="5 6"/><updateValue name="uw3" target="$w3" newValue="(5, 6) (7, 8)"/><updateValue name="uw4" target="$w4" newValue="5 6"/></p>
expect:
    showsOf:
        - { name: v, shows: "1, 2 | 1 2 | 1, 2 | 1, 2 | 1, 2 | 1, 2 | 1 2" }
        - { name: pts, shows: "(3, 4), (1, 2) | (3, 4), (1, 2)" }
        - { name: btn, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="uw" target="$w" newValue="5 6"/>' }
        - { level: error, marks: '<updateValue name="uw2" target="$w2" newValue="5 6"/>' }
        - { level: error, marks: '<updateValue name="uw3" target="$w3" newValue="(5, 6) (7, 8)"/>' }
        - { level: error, marks: '<updateValue name="uw4" target="$w4" newValue="5 6"/>' }
        - { level: info, marks: '<updateValue name="u1" target="$l1" newValue="5 6"/>' }
        - { level: info, marks: '<updateValue name="u2" target="$l2" newValue="5 6"/>' }
        - { level: info, marks: '<updateValue name="u3" target="$l3" newValue="5 6"/>' }
        - { level: info, marks: '<updateValue name="u4" target="$l4" newValue="5 6"/>' }
        - { level: info, marks: '<updateValue name="u5" target="$l5" newValue="(5, 6) (7, 8)"/>' }
steps:
    - do: click
      name: u1
      expect: {}
    - do: click
      name: u2
      expect: {}
    - do: click
      name: u3
      expect: {}
    - do: click
      name: u4
      expect: {}
    - do: click
      name: u5
      expect:
          showsOf:
              - {
                    name: v,
                    shows: "1, 2 | 1 2 | 1, 2 | 1, 2 | 1, 2 | 1, 2 | 1 2",
                }
              - { name: pts, shows: "(3, 4), (1, 2) | (3, 4), (1, 2)" }
    - do: setBoolean
      name: bi
      value: false
      expect:
          showsOf:
              - {
                    name: v,
                    shows: "1, 2 | 1 2 | 1, 2 | 1, 2 | 1, 2 | 1, 2 | 1 2",
                }
    - do: click
      name: u1
      expect:
          showsOf:
              - {
                    name: v,
                    shows: "5, 6 | 1 2 | 1, 2 | 1, 2 | 1, 2 | 1, 2 | 1 2",
                }
    - do: click
      name: u2
      expect:
          showsOf:
              - {
                    name: v,
                    shows: "5, 6 | 5 6 | 1, 2 | 1, 2 | 1, 2 | 1, 2 | 1 2",
                }
    - do: click
      name: u3
      expect:
          showsOf:
              - {
                    name: v,
                    shows: "5, 6 | 5 6 | 5, 6 | 1, 2 | 1, 2 | 1, 2 | 1 2",
                }
    - do: click
      name: u4
      expect:
          showsOf:
              - {
                    name: v,
                    shows: "5, 6 | 5 6 | 5, 6 | 5, 6 | 1, 2 | 1, 2 | 1 2",
                }
    - do: click
      name: u5
      expect:
          showsOf:
              - { name: pts, shows: "(5, 6), (7, 8) | (3, 4), (7, 8)" }
expectedFailures:
    js:
        ref: "#4120, #3949"
        reason: "a fixed the DoenetML writes is a warning when clicked, not an error at load; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: btn shows'
            - 'no error at "<updateValue name=\"uw\" target=\"$w\" newValue=\"5 6\"/>"'
            - 'no error at "<updateValue name=\"uw2\" target=\"$w2\" newValue=\"5 6\"/>"'
            - 'no error at "<updateValue name=\"uw3\" target=\"$w3\" newValue=\"(5, 6) (7, 8)\"/>"'
            - 'no error at "<updateValue name=\"uw4\" target=\"$w4\" newValue=\"5 6\"/>"'
            - 'after the load: no info at "<updateValue name=\"u1\" target=\"$l1\" newValue=\"5 6\"/>"'
            - 'no info at "<updateValue name=\"u2\" target=\"$l2\" newValue=\"5 6\"/>"'
            - 'no info at "<updateValue name=\"u3\" target=\"$l3\" newValue=\"5 6\"/>"'
            - 'no info at "<updateValue name=\"u4\" target=\"$l4\" newValue=\"5 6\"/>"'
            - 'no info at "<updateValue name=\"u5\" target=\"$l5\" newValue=\"(5, 6) (7, 8)\"/>"'
```

```yaml case
name: a type mix in a case not shown is an error at load, boxed where the case would be
principle: VALUES-1.4
doenetML: |
    <setup><boolean name="b">true</boolean><number name="n">2</number></setup>
    <conditionalContent><case condition="false"><math>$b + 1</math><boolean>$n</boolean></case></conditionalContent><p>end</p>
expect:
    shows: "⟦⟧ ⟦⟧ end"
    diagnostics:
        - { level: error, marks: "$b" }
        - { level: error, marks: "$n" }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warnings mark the whole tag or attribute"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "<boolean>$n</boolean>"'
```

```yaml case
name: 'an array isn''t coordinates of a point or a vector: one warning, or an info where a value that can change gives it'
doenetML: |
    <mathInput name="mi" prefill="[5,6]"/>
    <graph>
      <point name="A">[5,6]</point>
      <point name="B" x="1" y="2">[5,6]</point>
      <vector name="C">[5,6]</vector>
      <vector name="D" x="1" y="2">[5,6]</vector>
      <point name="E">$mi</point>
      <vector name="F">$mi</vector>
    </graph>
    <p name="p">$A | $B | $C | $D | $E | $F</p>
expect:
    showsOf:
        - { name: p, shows: "＿ | (1, 2) | ＿ | (1, 2) | ＿ | ＿" }
    diagnostics:
        - { level: warning, marks: '<point name="A">[5,6]</point>' }
        - { level: warning, marks: '<point name="B" x="1" y="2">[5,6]</point>' }
        - { level: warning, marks: '<vector name="C">[5,6]</vector>' }
        - { level: warning, marks: '<vector name="D" x="1" y="2">[5,6]</vector>' }
        - { level: info, marks: '<point name="E">$mi</point>' }
        - { level: info, marks: '<vector name="F">$mi</vector>' }
steps:
    - do: typeMath
      name: mi
      value: "(5,6)"
      expect:
          showsOf:
              - { name: p, shows: "＿ | (1, 2) | ＿ | (1, 2) | (5, 6) | (5, 6)" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "<point name=\"E\">$mi</point>"'
            - 'after step 1 (typeMath): no info at "<vector name=\"F\">$mi</vector>"'
```

```yaml case
name: an index below 1 from a number the DoenetML fixes is a warning, and from an input an info, into a list or after a property, quoting the reference whole
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup><list name="l">1 2 3</list><point name="P">(1,2)</point><number name="z">0</number><number name="n">-1</number></setup>
    <mathInput name="i" prefill="-1"/>
    <p name="p">[$l[$z]] [$l[$n]] [$P.xs[$z]] [$l[$i]] [$P.xs[$i]]</p>
expect:
    showsOf: [{ name: p, shows: "[＿] [＿] [＿] [＿] [＿]" }]
    diagnostics:
        - { level: warning, marks: "$l[$z]", quotes: ["$l[$z]"] }
        - { level: warning, marks: "$l[$n]", quotes: ["$l[$n]"] }
        - { level: warning, marks: "$P.xs[$z]", quotes: ["$P.xs[$z]"] }
        - { level: info, marks: "$l[$i]", quotes: ["$l[$i]"] }
        - { level: info, marks: "$P.xs[$i]", quotes: ["$P.xs[$i]"] }
expectedFailures:
    cells:
        ref: "principles-alignment.md §4.3"
        reason: "no value-driven diagnostic: an index the DoenetML fixes out of range reports nothing"
        fails:
            - 'after the load: no warning at "$P.xs[$z]" quoting ["$P.xs[$z]"]'
```

```yaml case
name: a warning about a value stays a warning where only a title, a label or a display setting beside it reads an input
principle: chart.values
doenetML: |
    <textInput name="ti" prefill="T"/><mathInput name="n" prefill="2"/>
    <chart type="bar"><shortDescription>S</shortDescription><title>$ti</title><math>4</math> <math>x</math></chart>
    <chart type="bar"><shortDescription>T</shortDescription><math>4</math> <math displayDigits="$n">y</math></chart>
    <chart type="bar"><shortDescription>U</shortDescription><series styleNumber="$n"><label>$ti</label><math>4</math> <math>z</math></series></chart>
expect:
    diagnostics:
        - { level: warning, marks: '<math>x</math>' }
        - { level: warning, marks: '<math displayDigits="$n">y</math>' }
        - { level: info, marks: 'displayDigits="$n"' }
        - { level: warning, marks: '<math>z</math>' }
        - { level: info, marks: 'styleNumber="$n"' }
expectedFailures:
    js:
        ref: "#5250, #3949"
        reason: "the warning is at the chart, and there is no info at load where a reader could cause it"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "<math displayDigits=\"$n\">y</math>"'
            - 'after the load: no info at "displayDigits=\"$n\""'
            - 'after the load: no warning at "<math>z</math>"'
            - 'after the load: no info at "styleNumber=\"$n\""'
            - 'after the load: unexpected warning doenet-w0144 at "<chart type=\"bar\"><shortDescription>S</shortDescription><title>$ti</title><math>4</math> <math>x</math></chart>"'
            - 'after the load: unexpected warning doenet-w0144 at "<chart type=\"bar\"><shortDescription>T</shortDescription><math>4</math> <math displayDigits=\"$n\">y</math></chart>"'
            - 'after the load: unexpected warning doenet-w0144 at "<chart type=\"bar\"><shortDescription>U</shortDescription><series styleNumber=\"$n\"><label>$ti</label><math>4</math> <math>z</math></series></chart>"'
    cells:
        ref: "#5250, #5180"
        reason: "no warning, and no info at load where a reader could cause it"
        fails:
            - 'after the load: no warning at "<math>z</math>"'
```

```yaml case
name: an index into a math that is one number is an info where an input, an action, a drag or a spreadsheet's cell writes the math, by itself or through what it reads
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><math name="a">5</math><math name="b">5</math><math name="c">5</math><math name="d">5</math><math name="e">5</math><math name="f">5</math><math name="g">5</math><math name="h">5</math><math name="i">5</math><math name="j">$i</math><math name="k">5</math><math name="l">$k</math></setup>
    <mathInput bindValueTo="$a"/><mathInput>$b</mathInput><mathInput><math>$c</math></mathInput><updateValue target="$d" newValue="3"/><animateFromSequence target="$e" from="1" to="3"/><point name="P">($f, 1)</point><callAction target="$P" actionName="movePoint"/><graph><point>($g, 1)</point></graph><spreadsheet><cell>$h</cell></spreadsheet><mathInput bindValueTo="$j"/><mathInput bindValueTo="$k"/>
    <p name="p">$a[2] $b[2] $c[2] $d[2] $e[2] $f[2] $g[2] $h[2] $i[2] $l[2]</p>
expect:
    showsOf: [{ name: p, shows: "＿ ＿ ＿ ＿ ＿ ＿ ＿ ＿ ＿ ＿" }]
    diagnostics:
        - { level: info, marks: '$a[2]' }
        - { level: info, marks: '$b[2]' }
        - { level: info, marks: '$c[2]' }
        - { level: info, marks: '$d[2]' }
        - { level: info, marks: '$e[2]' }
        - { level: info, marks: '$f[2]' }
        - { level: info, marks: '$g[2]' }
        - { level: info, marks: '$h[2]' }
        - { level: info, marks: '$i[2]' }
        - { level: info, marks: '$l[2]' }
expectedFailures:
    cells:
        ref: "#5341, #5378"
        reason: "an error where a reader can change the math, and no diagnostic for a math made from one"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "$a[2]"'
            - 'after the load: no info at "$b[2]"'
            - 'after the load: no info at "$c[2]"'
            - 'after the load: no info at "$d[2]"'
            - 'after the load: no info at "$e[2]"'
            - 'after the load: no info at "$f[2]"'
            - 'after the load: no info at "$g[2]"'
            - 'after the load: no info at "$h[2]"'
            - 'after the load: no info at "$i[2]"'
            - 'after the load: no info at "$l[2]"'
            - 'after the load: unexpected error cells-no-entry at "$a[2]"'
            - 'after the load: unexpected error cells-no-entry at "$b[2]"'
            - 'after the load: unexpected error cells-no-entry at "$c[2]"'
            - 'after the load: unexpected error cells-no-entry at "$d[2]"'
            - 'after the load: unexpected error cells-no-entry at "$e[2]"'
            - 'after the load: unexpected error cells-no-entry at "$f[2]"'
            - 'after the load: unexpected error cells-no-entry at "$g[2]"'
            - 'after the load: unexpected error cells-no-entry at "$h[2]"'
            - 'after the load: unexpected error cells-no-entry at "$i[2]"'
```

```yaml case
name: an index into a math that is one number is an error where only a prefill, a label, an index in a target, a fixed input or a point outside a graph reads the math
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><math name="a">5</math><math name="b">5</math><number name="c">2</number><list name="li" type="number">1 2</list><math name="d">5</math><math name="e">5</math><math name="f">5</math><math name="g">5</math></setup>
    <mathInput prefill="$a"/><mathInput><label>Enter $b</label></mathInput><mathInput bindValueTo="$li[$c]"/><updateValue target="$li[$c]" newValue="1"/><mathInput fixed>$d</mathInput><group fixed><mathInput>$e</mathInput></group><point>($f, 1)</point><mathInput fixed bindValueTo="$g"/>
    <p name="p">$a[2] $b[2] $c[2] $d[2] $e[2] $f[2] $g[2]</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: '$a[2]' }
        - { level: error, marks: '$b[2]' }
        - { level: error, marks: '$c[2]' }
        - { level: error, marks: '$d[2]' }
        - { level: error, marks: '$e[2]' }
        - { level: error, marks: '$f[2]' }
        - { level: error, marks: '$g[2]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$a[2]"'
            - 'after the load: no error at "$b[2]"'
            - 'after the load: no error at "$c[2]"'
            - 'after the load: no error at "$d[2]"'
            - 'after the load: no error at "$e[2]"'
            - 'after the load: no error at "$f[2]"'
            - 'after the load: no error at "$g[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$a[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$b[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$c[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$d[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$e[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$f[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$g[2]"'
```

```yaml case
name: in a graph, a math a point there reads can change, and one a fixed point or a point with a fixed location reads can't, nor one placed there, or one an m placed there reads, as a drag only places those
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><math name="a">5</math><math name="b">5</math><math name="c">5</math><math name="d">5</math><math name="e">5</math><math name="f">5</math><math name="g">5</math><math name="i">5</math><boolean name="t">false</boolean></setup>
    <graph><group><point>($a, 1)</point></group><point fixed>($b, 1)</point><group fixed><point>($c, 1)</point></group><point fixLocation>($d, 1)</point><math name="h">5</math><m>$e</m><point fixLocation="$t">($i, 1)</point></graph><graph fixed><point>($f, 1)</point><point fixed="false">($g, 1)</point></graph>
    <p name="p">$a[2] $b[2] $c[2] $d[2] $e[2] $f[2] $g[2] $h[2] $i[2]</p>
expect:
    showsOf: [{ name: p, shows: "＿ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ＿ ⟦⟧ ＿" }]
    diagnostics:
        - { level: info, marks: '$a[2]' }
        - { level: error, marks: '$b[2]' }
        - { level: error, marks: '$c[2]' }
        - { level: error, marks: '$d[2]' }
        - { level: error, marks: '$e[2]' }
        - { level: error, marks: '$f[2]' }
        - { level: info, marks: '$g[2]' }
        - { level: error, marks: '$h[2]' }
        - { level: info, marks: '$i[2]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$b[2]"'
            - 'after the load: no error at "$c[2]"'
            - 'after the load: no error at "$d[2]"'
            - 'after the load: no error at "$e[2]"'
            - 'after the load: no error at "$f[2]"'
            - 'after the load: no error at "$h[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$b[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$c[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$d[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$e[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$f[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$h[2]"'
    cells:
        ref: "#5341"
        reason: "an error where a reader can change the math"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "$a[2]"'
            - 'after the load: no info at "$g[2]"'
            - 'after the load: no info at "$i[2]"'
            - 'after the load: unexpected error cells-no-entry at "$a[2]"'
            - 'after the load: unexpected error cells-no-entry at "$g[2]"'
            - 'after the load: unexpected error cells-no-entry at "$i[2]"'
```

```yaml case
name: a math a spreadsheet's cell reads can change unless the spreadsheet, or the nearest of the cell, its row and its group that says so, is fixed
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><math name="a">5</math><math name="b">5</math><math name="c">5</math><math name="d">5</math><math name="e">5</math><math name="f">5</math><math name="g">5</math><math name="h">5</math><math name="i">5</math></setup>
    <spreadsheet><row><group fixed><cell>$g</cell></group></row></spreadsheet><spreadsheet><group fixed><cell fixed="false">$h</cell></group></spreadsheet><spreadsheet><row fixed><repeat for="1" valueName="v"><cell fixed="false">$i</cell></repeat></row></spreadsheet><spreadsheet fixed><cell>$a</cell></spreadsheet><spreadsheet><cell fixed>$b</cell></spreadsheet><spreadsheet><row fixed><cell>$c</cell><cell fixed="false">$d</cell></row></spreadsheet><spreadsheet fixed><row fixed="false"><cell fixed="false">$e</cell></row></spreadsheet><group fixed><spreadsheet><cell fixed="false">$f</cell></spreadsheet></group>
    <p name="p">$a[2] $b[2] $c[2] $d[2] $e[2] $f[2] $g[2] $h[2] $i[2]</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧ ⟦⟧ ⟦⟧ ＿ ⟦⟧ ⟦⟧ ⟦⟧ ＿ ＿" }]
    diagnostics:
        - { level: error, marks: '$a[2]' }
        - { level: error, marks: '$b[2]' }
        - { level: error, marks: '$c[2]' }
        - { level: info, marks: '$d[2]' }
        - { level: error, marks: '$e[2]' }
        - { level: error, marks: '$f[2]' }
        - { level: error, marks: '$g[2]' }
        - { level: info, marks: '$h[2]' }
        - { level: info, marks: '$i[2]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$a[2]"'
            - 'after the load: no error at "$b[2]"'
            - 'after the load: no error at "$c[2]"'
            - 'after the load: no error at "$e[2]"'
            - 'after the load: no error at "$f[2]"'
            - 'after the load: no error at "$g[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$a[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$b[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$c[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$e[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$f[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$g[2]"'
    cells:
        ref: "#5341"
        reason: "an error where a reader can change the math"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "$d[2]"'
            - 'after the load: no info at "$h[2]"'
            - 'after the load: no info at "$i[2]"'
            - 'after the load: unexpected error cells-no-entry at "$d[2]"'
            - 'after the load: unexpected error cells-no-entry at "$h[2]"'
            - 'after the load: unexpected error cells-no-entry at "$i[2]"'
```

```yaml case
name: a math can change through a copy or an extend of what reads it, and can't through a fixed copy or a copy of a property
principle: [DIAGNOSTICS-2.7, COPIES-1.1]
doenetML: |
    <setup><math name="a">5</math><math name="b">5</math><math name="c">5</math><math name="d">5</math><math name="e">5</math><math name="m">$a+1</math><math name="m2" copy="$m"/><math name="n" fixed>$b+1</math><math name="n1" copy="$n"/><math name="n2" copy="$n1" fixed="false"/><math name="o">$c+1</math><math name="o2" extend="$o"/><point name="Q">($d, 1)</point><point name="R">($e, 1)</point><math name="r2" copy="$R.x"/></setup>
    <mathInput bindValueTo="$m2"/><mathInput bindValueTo="$n2"/><updateValue target="$o2" newValue="7"/><graph><point copy="$Q" fixed/></graph><mathInput bindValueTo="$r2"/>
    <p name="p">$a[2] $b[2] $c[2] $d[2] $e[2]</p>
expect:
    showsOf: [{ name: p, shows: "＿ ＿ ＿ ⟦⟧ ⟦⟧" }]
    diagnostics:
        - { level: info, marks: '$a[2]' }
        - { level: info, marks: '$b[2]' }
        - { level: info, marks: '$c[2]' }
        - { level: error, marks: '$d[2]' }
        - { level: error, marks: '$e[2]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$d[2]"'
            - 'after the load: no error at "$e[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$d[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$e[2]"'
    cells:
        ref: "#5341"
        reason: "an error where a reader can change the math"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "$a[2]"'
            - 'after the load: no info at "$b[2]"'
            - 'after the load: no info at "$c[2]"'
            - 'after the load: unexpected error cells-no-entry at "$a[2]"'
            - 'after the load: unexpected error cells-no-entry at "$b[2]"'
            - 'after the load: unexpected error cells-no-entry at "$c[2]"'
```

```yaml case
name: a math in a point can change where an unlinked copy of the point is dragged, of one in a fixed graph, a group, an iteration, an option or an extend too, and can't where the copy is fixed, an extend shares a fixed point, or the copy is of a list's entry
principle: [DIAGNOSTICS-2.7, COPIES-1.1]
doenetML: |
    <setup><math name="a">5</math><math name="b">5</math><math name="c">5</math><math name="d">5</math><math name="e">5</math><math name="f">5</math><math name="g">5</math><math name="h">5</math><math name="i">5</math><math name="j">5</math><list name="pl" type="point">($h, 1)</list><repeat name="r2" for="1" valueName="v"><point>($i, 1)</point></repeat><group name="G"><point>($b, 1)</point></group><repeat name="r" for="1" valueName="v"><point name="P">($c, 1)</point></repeat><select name="s"><option><point name="P">($d, 1)</point></option></select><point name="H" fixed>($f, 1)</point></setup>
    <graph fixed><point name="Q">($a, 1)</point><point name="T">($g, 1)</point><point name="U">($j, 1)</point></graph><setup><point name="V" extend="$U"/></setup><graph><point copy="$pl[1]"/><group copy="$r2[1]"/><point copy="$V"/><point copy="$Q"/><group copy="$G"/><point copy="$r[1].P"/><point copy="$s.P"/><point name="K" fixed>($e, 1)</point><point copy="$K" fixed="false"/><point copy="$H"/><point extend="$T"/></graph>
    <p name="p">$a[2] $b[2] $c[2] $d[2] $e[2] $f[2] $g[2] $h[2] $i[2] $j[2]</p>
expect:
    showsOf: [{ name: p, shows: "＿ ＿ ＿ ＿ ＿ ⟦⟧ ⟦⟧ ⟦⟧ ＿ ＿" }]
    diagnostics:
        - { level: info, marks: '$a[2]' }
        - { level: info, marks: '$b[2]' }
        - { level: info, marks: '$c[2]' }
        - { level: info, marks: '$d[2]' }
        - { level: info, marks: '$e[2]' }
        - { level: error, marks: '$f[2]' }
        - { level: error, marks: '$g[2]' }
        - { level: error, marks: '$h[2]' }
        - { level: info, marks: '$i[2]' }
        - { level: info, marks: '$j[2]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$f[2]"'
            - 'after the load: no error at "$g[2]"'
            - 'after the load: no error at "$h[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$f[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$g[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$h[2]"'
    cells:
        ref: "#5341"
        reason: "an error where a reader can change the math"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "$a[2]"'
            - 'after the load: no info at "$b[2]"'
            - 'after the load: no info at "$c[2]"'
            - 'after the load: no info at "$d[2]"'
            - 'after the load: no info at "$e[2]"'
            - 'after the load: no info at "$i[2]"'
            - 'after the load: no info at "$j[2]"'
            - 'after the load: unexpected error cells-no-entry at "$a[2]"'
            - 'after the load: unexpected error cells-no-entry at "$b[2]"'
            - 'after the load: unexpected error cells-no-entry at "$c[2]"'
            - 'after the load: unexpected error cells-no-entry at "$d[2]"'
            - 'after the load: unexpected error cells-no-entry at "$e[2]"'
            - 'after the load: unexpected error cells-no-entry at "$i[2]"'
            - 'after the load: unexpected error cells-no-entry at "$j[2]"'
```

```yaml case
name: a math in an iteration, a case or an option can change where an input in the same iteration, in a case not shown yet, or a condition or a pick decides it, and can't where the DoenetML fixes it
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><boolean name="t">true</boolean><math name="z">5</math></setup><booleanInput name="b" prefill="true"/>
    <repeat for="1" valueName="v"><setup><math name="a">5</math></setup><mathInput bindValueTo="$a"/><p name="p1">$a[2]</p></repeat><repeat name="r" for="1" valueName="v"><setup><math name="c">5</math></setup><mathInput bindValueTo="$c"/></repeat><repeat for="1" valueName="v"><setup><math name="d">5</math></setup><p name="p2">$d[2]</p></repeat>
    <conditionalContent><case condition="$b"><p>x</p></case><else><mathInput bindValueTo="$z"/></else></conditionalContent><setup><conditionalContent><case condition="true"><math name="e">5</math></case></conditionalContent><conditionalContent name="f"><case condition="$b"><math name="h">5</math></case><else><math name="h">(1,2)</math></else></conditionalContent><select name="s"><option><math name="g">5</math></option><option><math name="g">(1,2)</math></option></select></setup>
    <p name="p">$r[1].c[2]|$z[2]|$e[2]|$f.h[2]|<boolean>true</boolean></p><p name="q">$s.g[2]</p>
variants: [1, 2]
expect:
    showsOf: [{ name: p, shows: "＿|＿|⟦⟧|＿|true" }]
    diagnostics:
        - { level: info, marks: '$a[2]' }
        - { level: error, marks: '$d[2]' }
        - { level: info, marks: '$r[1].c[2]' }
        - { level: info, marks: '$z[2]' }
        - { level: error, marks: '$e[2]' }
        - { level: info, marks: '$f.h[2]' }
        - { level: info, marks: '$s.g[2]' }
expectedFailures:
    js:
        ref: "#2674, #1499"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything, and the info is there only in the variant that picks the number"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after the load (variant 2): p shows'
            - 'no error at "$d[2]"'
            - 'no error at "$e[2]"'
            - 'after the load (variant 1): no info at "$s.g[2]"'
            - 'unexpected warning doenet-w0100 at "$e[2]"'
            - 'unexpected warning doenet-w0100 at "$d[2]"'
    cells:
        ref: "#5341, #5180"
        reason: "an error where a reader can change the math, and no info where a case or a pick decides it"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after the load (variant 2): p shows'
            - 'no info at "$a[2]"'
            - 'no info at "$r[1].c[2]"'
            - 'no info at "$z[2]"'
            - 'no info at "$f.h[2]"'
            - 'no info at "$s.g[2]"'
            - 'unexpected error cells-no-entry at "$a[2]"'
            - 'unexpected error cells-no-entry at "$r[1].c[2]"'
            - 'unexpected error cells-no-entry at "$z[2]"'
```

```yaml case
name: a diagnostic in what is extended, referenced or copied is reported once, where it is written, at the level of its source
principle: DIAGNOSTICS-2.4
doenetML: |
    <mathInput name="n" prefill="5"/><setup><math name="m">5</math><math name="i">$n</math></setup><p name="p"><text name="a">a$i[2]</text> <text name="a2" extend="$a"/> $a2 <text copy="$a"/></p><p name="q"><text name="c">c$m[2]</text> <text extend="$c"/></p>
expect:
    showsOf: [{ name: p, shows: "a＿ a＿ a＿ a＿" }]
    diagnostics:
        - { level: info, marks: '$i[2]' }
        - { level: error, marks: '$m[2]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything"
        fails:
            - 'after the load: no error at "$m[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$m[2]"'
```

```yaml case
name: a circle whose point an anchor gives has an info where a reader drags the anchor, on it, an extend of it, or a list's entry, and a warning where the anchor or the value can't change
principle: DIAGNOSTICS-2.9
doenetML: |
    <setup><number name="n0" anchor="(5,0)">3</number><math name="x" anchor="(5,0)">x</math></setup><graph><math name="m" anchor="(5,0)">x</math><list name="ml" type="math"><math anchor="(5,0)">x</math> y</list><number extend="$n0"/><math extend="$x.value"/></graph>
    <graph fixed><circle name="c1" radius="1" through="(0,0) $m.anchor"/><circle name="c2" radius="1" through="(0,0) $ml[1].anchor"/><circle name="c3" radius="1" through="(0,0) $n0.anchor"/><circle name="c4" radius="1" through="(0,0) $x.anchor"/><circle name="c5" radius="1" through="(0,0) (5,0)"/></graph><p name="p">$c5.radius</p>
expect:
    diagnostics:
        - { level: info, marks: 'through="(0,0) $m.anchor"' }
        - { level: info, marks: 'through="(0,0) $ml[1].anchor"' }
        - { level: info, marks: 'through="(0,0) $n0.anchor"' }
        - { level: warning, marks: 'through="(0,0) $x.anchor"' }
        - { level: warning, marks: 'through="(0,0) (5,0)"' }
expectedFailures:
    js:
        ref: "#4168"
        reason: "the diagnostic is at the circle, not at `through`"
        fails:
            - 'after the load: no info at "through=\"(0,0) $m.anchor\""'
            - 'after the load: no info at "through=\"(0,0) $ml[1].anchor\""'
            - 'after the load: no info at "through=\"(0,0) $n0.anchor\""'
            - 'after the load: no warning at "through=\"(0,0) $x.anchor\""'
            - 'after the load: no warning at "through=\"(0,0) (5,0)\""'
            - 'after the load: unexpected info doenet-w0031 at "<circle name=\"c1\" radius=\"1\" through=\"(0,0) $m.anchor\"/>"'
            - 'after the load: unexpected info doenet-w0031 at "<circle name=\"c2\" radius=\"1\" through=\"(0,0) $ml[1].anchor\"/>"'
            - 'after the load: unexpected info doenet-w0031 at "<circle name=\"c3\" radius=\"1\" through=\"(0,0) $n0.anchor\"/>"'
            - 'after the load: unexpected warning doenet-w0031 at "<circle name=\"c4\" radius=\"1\" through=\"(0,0) $x.anchor\"/>"'
            - 'after the load: unexpected warning doenet-w0031 at "<circle name=\"c5\" radius=\"1\" through=\"(0,0) (5,0)\"/>"'
    cells:
        ref: "#5180, #5379"
        reason: "no diagnostic where a reference to an anchor gives the point"
        fails:
            - 'after the load: no info at "through=\"(0,0) $m.anchor\""'
            - 'after the load: no info at "through=\"(0,0) $ml[1].anchor\""'
            - 'after the load: no info at "through=\"(0,0) $n0.anchor\""'
            - 'after the load: no warning at "through=\"(0,0) $x.anchor\""'
```

```yaml case
name: a circle whose point a reader moves through a copy, an extend, a list's entry or an iteration of what is in a graph has an info, and a warning where a drag only places it or moves a copy
principle: [DIAGNOSTICS-2.9, COPIES-1.1]
doenetML: |
    <setup><math name="q">(5,0)</math><number name="n0" anchor="$q">1</number><math name="q2">(5,0)</math><number name="n1" anchor="$q2">1</number><math name="a" anchor="(5,0)">x</math><point name="Q">(5,0)</point></setup><graph><number extend="$n0"/><number copy="$n1"/><list type="math">$a y</list><list name="ml" type="math"><math anchor="(5,0)">x</math> y</list><math name="b" anchor="(5,0)">x</math><point name="D" copy="$Q"/></graph><setup><list name="ml2" extend="$ml"/><list name="ml3" type="math">$b y</list></setup><repeat name="r" for="1 2"><graph><math name="m" anchor="(5,0)">(5,0)</math></graph></repeat>
    <graph fixed><circle radius="1" through="(0,0) $q"/><circle radius="1" through="(0,0) $q2"/><circle radius="1" through="(0,0) $a.anchor"/><circle radius="1" through="(0,0) $ml2[1].anchor"/><circle radius="1" through="(0,0) $ml3[1].anchor"/><circle radius="1" through="(0,0) $r[1].m.anchor"/><circle radius="1" through="(0,0) $D"/><circle radius="1" through="(0,0) $r[1].m"/><circle radius="1" through="(0,0) $Q"/></graph>
expect:
    diagnostics:
        - { level: info, marks: 'through="(0,0) $q"' }
        - { level: info, marks: 'through="(0,0) $q2"' }
        - { level: info, marks: 'through="(0,0) $a.anchor"' }
        - { level: info, marks: 'through="(0,0) $ml2[1].anchor"' }
        - { level: info, marks: 'through="(0,0) $ml3[1].anchor"' }
        - { level: info, marks: 'through="(0,0) $r[1].m.anchor"' }
        - { level: info, marks: 'through="(0,0) $D"' }
        - { level: warning, marks: 'through="(0,0) $r[1].m"' }
        - { level: warning, marks: 'through="(0,0) $Q"' }
expectedFailures:
    js:
        ref: "#4168"
        reason: "the diagnostic is at the circle, not at `through`"
        fails:
            - 'after the load: no info at "through=\"(0,0) $q\""'
            - 'after the load: unexpected info doenet-w0031 at "<circle radius=\"1\" through=\"(0,0) $q\"/>"'
            - 'after the load: no info at "through=\"(0,0) $q2\""'
            - 'after the load: unexpected info doenet-w0031 at "<circle radius=\"1\" through=\"(0,0) $q2\"/>"'
            - 'after the load: no info at "through=\"(0,0) $a.anchor\""'
            - 'after the load: unexpected info doenet-w0031 at "<circle radius=\"1\" through=\"(0,0) $a.anchor\"/>"'
            - 'after the load: no info at "through=\"(0,0) $ml2[1].anchor\""'
            - 'after the load: unexpected info doenet-w0031 at "<circle radius=\"1\" through=\"(0,0) $ml2[1].anchor\"/>"'
            - 'after the load: no info at "through=\"(0,0) $ml3[1].anchor\""'
            - 'after the load: unexpected info doenet-w0031 at "<circle radius=\"1\" through=\"(0,0) $ml3[1].anchor\"/>"'
            - 'after the load: no info at "through=\"(0,0) $r[1].m.anchor\""'
            - 'after the load: unexpected info doenet-w0031 at "<circle radius=\"1\" through=\"(0,0) $r[1].m.anchor\"/>"'
            - 'after the load: no info at "through=\"(0,0) $D\""'
            - 'after the load: unexpected info doenet-w0031 at "<circle radius=\"1\" through=\"(0,0) $D\"/>"'
            - 'after the load: no warning at "through=\"(0,0) $r[1].m\""'
            - 'after the load: unexpected warning doenet-w0031 at "<circle radius=\"1\" through=\"(0,0) $r[1].m\"/>"'
            - 'after the load: no warning at "through=\"(0,0) $Q\""'
            - 'after the load: unexpected warning doenet-w0031 at "<circle radius=\"1\" through=\"(0,0) $Q\"/>"'
    cells:
        ref: "#5180, #5379, #4378"
        reason: "no diagnostic where a reference gives the point, and an error at a property of a list's entry"
        fails:
            - 'after the load: no info at "through=\"(0,0) $q\""'
            - 'after the load: no info at "through=\"(0,0) $q2\""'
            - 'after the load: no info at "through=\"(0,0) $a.anchor\""'
            - 'after the load: no info at "through=\"(0,0) $ml2[1].anchor\""'
            - 'after the load: no info at "through=\"(0,0) $ml3[1].anchor\""'
            - 'after the load: no info at "through=\"(0,0) $r[1].m.anchor\""'
            - 'after the load: no info at "through=\"(0,0) $D\""'
            - 'after the load: no warning at "through=\"(0,0) $r[1].m\""'
            - 'after the load: no warning at "through=\"(0,0) $Q\""'
            - 'after the load: unexpected error cells-path-too-deep at "$ml2[1].anchor"'
```

```yaml case
name: what a fraction input, a text input or a boolean input holds as its child can change, and what a fixed one holds can't
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><math name="a">5</math><text name="t">5</text><math name="b">$t</math><text name="u">5</text><math name="c">$u</math><boolean name="s">false</boolean><conditionalContent name="f"><case condition="$s"><math name="d">5</math></case><else><math name="d">(1,2)</math></else></conditionalContent></setup>
    <fractionInput>$a</fractionInput><textInput><text>$t</text></textInput><textInput fixed><text>$u</text></textInput><booleanInput name="bi">$s</booleanInput>
    <p name="p">$a[2]|$b[2]|$c[2]|$f.d[2]</p>
expect:
    showsOf: [{ name: p, shows: "＿|＿|⟦⟧|2" }]
    diagnostics:
        - { level: info, marks: '$a[2]' }
        - { level: info, marks: '$b[2]' }
        - { level: error, marks: '$c[2]' }
        - { level: info, marks: '$f.d[2]' }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: p, shows: "＿|＿|⟦⟧|＿" }] } }
expectedFailures:
    js:
        ref: "#2674, #3949"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything, and no info at load where a reader could cause it"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (setBoolean): p shows'
            - 'no error at "$c[2]"'
            - 'after the load: no info at "$f.d[2]"'
            - 'unexpected warning doenet-w0100 at "$c[2]"'
    cells:
        ref: "#5341, #5378, #5180"
        reason: "an error where the fraction input can change the math, and no diagnostic where a text gives it or a case decides it"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (setBoolean): p shows'
            - 'no info at "$a[2]"'
            - 'no info at "$b[2]"'
            - 'no error at "$c[2]"'
            - 'no info at "$f.d[2]"'
            - 'unexpected error cells-no-entry at "$a[2]"'
```

```yaml case
name: an index into a math that is one number is an info where an answer's credit, a spreadsheet's cell, a selection or whether a hint is open gives it
principle: DIAGNOSTICS-2.7
doenetML: |
    <answer name="ans">x</answer><spreadsheet name="ss"><cell>5</cell></spreadsheet><hint name="h"><p>x</p></hint><setup><selectFromSequence name="sel" from="5" to="5"/><math name="a">$ans.creditAchieved</math><math name="b">$ss.cellA1</math><math name="c">$sel</math><conditionalContent name="f"><case condition="$h.open"><math name="d">5</math></case><else><math name="d">(1,2)</math></else></conditionalContent></setup>
    <p name="p">$a[2]|$b[2]|$c[2]|$f.d[2]</p>
expect:
    showsOf: [{ name: p, shows: "＿|＿|＿|2" }]
    diagnostics:
        - { level: info, marks: '$a[2]' }
        - { level: info, marks: '$b[2]' }
        - { level: info, marks: '$c[2]' }
        - { level: info, marks: '$f.d[2]' }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$f.d[2]"'
    cells:
        ref: "#5180, #5378"
        reason: "no info at load where a value could cause it: a case decides the math, or it is made from another value"
        fails:
            - 'after the load: no info at "$a[2]"'
            - 'after the load: no info at "$b[2]"'
            - 'after the load: no info at "$c[2]"'
            - 'after the load: no info at "$f.d[2]"'
```

```yaml case
name: a math can change through a point shown in a graph by a reference or a group, a circle there that goes through a point, a button's anchor, or a point in the same iteration, and can't through a fixed circle or where it is fixed itself
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><math name="a">5</math><math name="b">5</math><math name="c">5</math><math name="d">5</math><math name="e" fixed>5</math><boolean name="t">false</boolean><number name="n">1</number><math name="g">5</math><point name="P">($a,1)</point><group name="G"><point>($b,1)</point></group><point name="A">($c,1)</point><point name="B">($d,1)</point></setup>
    <graph>$P$G<circle through="$A (2,3) (4,1)"/><circle fixed through="$B (2,3) (4,1)"/><updateValue anchor="($g,1)" fixLocation="$t" target="$n" newValue="2"/></graph><mathInput bindValueTo="$e"/>
    <repeat for="1" valueName="v"><setup><math name="i">5</math></setup><graph><point>($i,1)</point></graph><p name="q">$i[2]</p></repeat>
    <p name="p">$a[2]|$b[2]|$c[2]|$d[2]|$e[2]|$g[2]</p>
expect:
    showsOf: [{ name: p, shows: "＿|＿|＿|⟦⟧|⟦⟧|＿" }]
    diagnostics:
        - { level: warning, marks: '<mathInput bindValueTo="$e"/>' }
        - { level: info, marks: '$a[2]' }
        - { level: info, marks: '$b[2]' }
        - { level: info, marks: '$c[2]' }
        - { level: error, marks: '$d[2]' }
        - { level: error, marks: '$e[2]' }
        - { level: info, marks: '$g[2]' }
        - { level: info, marks: '$i[2]' }
expectedFailures:
    js:
        ref: "#2674, #3178"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything, and no warning at an input that can never write"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$d[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$d[2]"'
            - 'after the load: no error at "$e[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$e[2]"'
            - 'after the load: no warning at "<mathInput bindValueTo=\"$e\"/>"'
    cells:
        ref: "#5341"
        reason: "an error where a reader can change the math"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "$a[2]"'
            - 'after the load: unexpected error cells-no-entry at "$a[2]"'
            - 'after the load: no info at "$b[2]"'
            - 'after the load: unexpected error cells-no-entry at "$b[2]"'
            - 'after the load: no info at "$c[2]"'
            - 'after the load: unexpected error cells-no-entry at "$c[2]"'
            - 'after the load: no info at "$g[2]"'
            - 'after the load: unexpected error cells-no-entry at "$g[2]"'
            - 'after the load: no info at "$i[2]"'
            - 'after the load: unexpected error cells-no-entry at "$i[2]"'
```

```yaml case
name: a fixLocation stops a write to where a point is, not to a math in it or to a math that has no location
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><math name="b">5</math><math name="d" fixLocation>5</math><math name="e">5</math><math name="f">5</math><math name="g" fixLocation>5</math><point name="P" fixLocation>($b,1)</point><point fixLocation>(<math name="c">5</math>,1)</point><point name="Q">($f,1)</point></setup>
    <updateValue target="$P" newValue="(3,4)"/><mathInput bindValueTo="$c"/><graph><point>($d,1)</point><point extend="$Q" fixLocation/></graph><graph fixLocation><point>($e,1)</point></graph><mathInput bindValueTo="$g"/>
    <p name="p">$b[2]|$c[2]|$d[2]|$e[2]|$f[2]|$g[2]</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|＿|＿|⟦⟧|⟦⟧|＿" }]
    diagnostics:
        - { level: error, marks: '<updateValue target="$P" newValue="(3,4)"/>' }
        - { level: info, marks: '<point fixLocation>(<math name="c">5</math>,1)</point>' }
        - { level: error, marks: '$b[2]' }
        - { level: info, marks: '$c[2]' }
        - { level: info, marks: '$d[2]' }
        - { level: error, marks: '$e[2]' }
        - { level: error, marks: '$f[2]' }
        - { level: info, marks: '$g[2]' }
expectedFailures:
    js:
        ref: "#2674, #4120, #3949"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything, no error at the action, and no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "<point fixLocation>(<math name=\"c\">5</math>,1)</point>"'
            - 'after the load: p shows'
            - 'after the load: no error at "$b[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$b[2]"'
            - 'after the load: no error at "$e[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$e[2]"'
            - 'after the load: no error at "$f[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$f[2]"'
            - 'after the load: no error at "<updateValue target=\"$P\" newValue=\"(3,4)\"/>"'
    cells:
        ref: "#5341, #5180"
        reason: "an error where a reader can change the math, and no info where a reader could leave the point with no position"
        fails:
            - 'after the load: no info at "<point fixLocation>(<math name=\"c\">5</math>,1)</point>"'
            - 'after the load: p shows'
            - 'after the load: no info at "$c[2]"'
            - 'after the load: unexpected error cells-no-entry at "$c[2]"'
            - 'after the load: no info at "$d[2]"'
            - 'after the load: unexpected error cells-no-entry at "$d[2]"'
            - 'after the load: no info at "$g[2]"'
            - 'after the load: unexpected error cells-no-entry at "$g[2]"'
```

```yaml case
name: a math can change through an unlinked copy of a point in a fixed group, of an extend of a fixed math or of a math in an iteration, and can't through a copy of an extend of a fixed point, or a fixed copy or a copied property of a point in an iteration
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><math name="d">5</math><math name="e">5</math><math name="f">5</math><math name="g">5</math><math name="h">5</math><group fixed><point name="R">($d,1)</point></group><point name="F" fixed>($e,1)</point><point name="F2" extend="$F"/><math name="m" fixed>$f+1</math><math name="m2" extend="$m"/><math name="m3" copy="$m2" fixed="false"/><repeat name="r" for="1" valueName="v"><math name="k">$g+1</math><point name="K">($h,1)</point></repeat><math name="k2" copy="$r[1].k"/><math name="k3" copy="$r[1].K.x"/></setup>
    <graph><point copy="$R"/><point copy="$F2"/><point copy="$r[1].K" fixed/></graph><mathInput bindValueTo="$m3"/><mathInput bindValueTo="$k2"/><mathInput bindValueTo="$k3"/>
    <p name="p">$d[2]|$e[2]|$f[2]|$g[2]|$h[2]</p>
expect:
    showsOf: [{ name: p, shows: "＿|⟦⟧|＿|＿|⟦⟧" }]
    diagnostics:
        - { level: info, marks: '$d[2]' }
        - { level: error, marks: '$e[2]' }
        - { level: info, marks: '$f[2]' }
        - { level: info, marks: '$g[2]' }
        - { level: error, marks: '$h[2]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank, where the DoenetML proves it never gives anything"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$e[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$e[2]"'
            - 'after the load: no error at "$h[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$h[2]"'
    cells:
        ref: "#5341"
        reason: "an error where a reader can change the math"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "$d[2]"'
            - 'after the load: unexpected error cells-no-entry at "$d[2]"'
            - 'after the load: no info at "$f[2]"'
            - 'after the load: unexpected error cells-no-entry at "$f[2]"'
            - 'after the load: no info at "$g[2]"'
            - 'after the load: unexpected error cells-no-entry at "$g[2]"'
```

---

## What a diagnostic says, and where

### DIAGNOSTICS-2.3: a diagnostic names what the author wrote

**Rule.** A diagnostic quotes a reference whole, as written, and names the author's tags and
attributes, never internal ones. An error or a warning says why, and what to write instead or to take
out: a warning always has such a fix (DIAGNOSTICS-2.1). Its message is how an author learns the rule,
so it is part of the rule.

**Examples.**

| Written                                                                                              | Result                                                                                                                                                                                                                                      |
| ---------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `<list name="l">1 2 3</list><p>$l[0]</p>`                                                            | `e0104`: "`$l[0]` names nothing: an index written as a number must be a whole number from 1."                                                                                                                                               |
| `<p>$$f(2)</p>`                                                                                      | `e0104`: "`$$f(2)` names nothing: no component named `f` can be reached from where it is written. …"                                                                                                                                        |
| `<repeat name="r1" for="1 2" valueName="v"><math>$v</math></repeat><repeat extend="$r1" for="3 4"/>` | `e0056`: "A `<repeat>` makes its content from `for`. An `extend` shows the same content as `$r1`, so it can't change `for`. To show the content of `$r1` again, remove `for`. To make a new `<repeat>` with a different `for`, use `copy`." |

**Related.** DIAGNOSTICS-2.1, DIAGNOSTICS-2.4.

**Status.** Known violations: #2854 (`w0203` says a `<mathList>` holds numbers; `w0193`'s, `e0095`'s
and `w0191`'s advice in some options), #2857 (the article in `e0106`'s and `w0200`'s messages),
#4101 (the cells core: the info of an action that changes nothing names neither its target nor why),
#5234 (both cores: a warning, or nothing, where the diagnostic is an error at the attribute),
#5899 (both cores: warnings that don't say what to write or take out).

**Cases.**

```yaml case
name: the info of an updateValue that a value keeps from changing anything names its target and why, a fixed list, a point of another dimension or a maxNumber
principle: [DIAGNOSTICS-2.2, ACTIONS-1.4]
doenetML: |
    <booleanInput name="bi" prefill="true"/><list name="f" type="number" fixed="$bi">1 2</list><point name="P">(1,2)</point><mathInput name="mi" prefill="(4,5,6)"/><list name="l" maxNumber="3">1 2 3</list>
    <updateValue name="u1" target="$f" newValue="5 6"/><updateValue name="u2" target="$P" newValue="$mi"/><updateValue name="u3" target="$l" newValue="$l 4"/>
expect:
    diagnostics:
        - &a { level: info, marks: '<updateValue name="u1" target="$f" newValue="5 6"/>', quotes: ["$f", fixed] }
        - &b { level: info, marks: '<updateValue name="u2" target="$P" newValue="$mi"/>', quotes: ["$P"] }
        - &c { level: info, marks: '<updateValue name="u3" target="$l" newValue="$l 4"/>', quotes: ["$l", maxNumber] }
steps:
    - { do: click, name: u1, expect: { diagnostics: [*a, *b, *c] } }
    - { do: click, name: u2, expect: { diagnostics: [*a, *b, *c] } }
    - { do: click, name: u3, expect: { diagnostics: [*a, *b, *c] } }
expectedFailures:
    js:
        ref: "#4139, #3949"
        reason: "the info comes when the button is clicked"
        fails:
            - 'after the load: no info at "<updateValue name=\"u1\" target=\"$f\" newValue=\"5 6\"/>" quoting ["$f","fixed"]'
            - 'after the load: no info at "<updateValue name=\"u2\" target=\"$P\" newValue=\"$mi\"/>" quoting ["$P"]'
            - 'after step 1 (click): no info at "<updateValue name=\"u2\" target=\"$P\" newValue=\"$mi\"/>" quoting ["$P"]'
            - 'after the load: no info at "<updateValue name=\"u3\" target=\"$l\" newValue=\"$l 4\"/>" quoting ["$l","maxNumber"]'
            - 'after step 1 (click): no info at "<updateValue name=\"u3\" target=\"$l\" newValue=\"$l 4\"/>" quoting ["$l","maxNumber"]'
            - 'after step 2 (click): no info at "<updateValue name=\"u3\" target=\"$l\" newValue=\"$l 4\"/>" quoting ["$l","maxNumber"]'
    cells:
        ref: "#4101, #5180"
        reason: "the info names neither, and comes when the button is clicked"
        fails:
            - 'no info at "<updateValue name=\"u1\" target=\"$f\" newValue=\"5 6\"/>" quoting ["$f","fixed"]'
            - 'no info at "<updateValue name=\"u2\" target=\"$P\" newValue=\"$mi\"/>" quoting ["$P"]'
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"u1\" target=\"$f\" newValue=\"5 6\"/>"'
            - 'after step 2 (click): unexpected info doenet-w0223 at "<updateValue name=\"u1\" target=\"$f\" newValue=\"5 6\"/>"'
            - 'after step 3 (click): unexpected info doenet-w0223 at "<updateValue name=\"u1\" target=\"$f\" newValue=\"5 6\"/>"'
            - 'after step 2 (click): unexpected info doenet-w0223 at "<updateValue name=\"u2\" target=\"$P\" newValue=\"$mi\"/>"'
            - 'after step 3 (click): unexpected info doenet-w0223 at "<updateValue name=\"u2\" target=\"$P\" newValue=\"$mi\"/>"'
            - 'after the load: unexpected info doenet-w0223 at "<updateValue name=\"u1\" target=\"$f\" newValue=\"5 6\"/>"'
            - 'after the load: unexpected info doenet-w0223 at "<updateValue name=\"u2\" target=\"$P\" newValue=\"$mi\"/>"'
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"u2\" target=\"$P\" newValue=\"$mi\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a literal index below 1 is an error that says why
doenetML: <list name="l">1 2 3</list><p>$l[0]</p>
expect:
    diagnostics:
        - level: error
          marks: $l[0]
          quotes: ["$l[0]"]
          code: doenet-e0104
```

```yaml case
name: a function reference that names nothing is quoted whole
doenetML: <p>$$f(2)</p>
expect:
    diagnostics:
        - level: error
          marks: $$f(2)
          quotes: [$$f(2)]
          code: doenet-e0104
```

```yaml case
name: 'an array among a shape''s points, in a list or as an attribute, is a warning at a list or a point, and an error at an attribute, naming the array and the tuple'
doenetML: |
    <graph>
      <lineSegment name="l" endpoints="[3, 4] (1,2)"/>
      <polygon name="g" vertices="(1,2) [5, 6] (7,8)"/>
      <list name="pl" type="point">[3, 4] (1,2)</list>
      <list name="vl" type="vector">[3, 4] (1,2)</list>
      <point name="P">[3, 4]</point>
      <ray name="r" endpoint="[3, 4]" through="(1,2)"/>
      <circle name="c" center="[3, 4]"/>
    </graph>
    <p name="p">$pl | $vl | $l.endpoints[1].x $l.endpoints[2]</p>
expect:
    showsOf:
        - { name: p, shows: "＿, (1, 2) | ＿, (1, 2) | ＿ (1, 2)" }
    diagnostics:
        - { level: error, marks: 'endpoints="[3, 4] (1,2)"', quotes: ["[3, 4]", "(3, 4)"] }
        - { level: error, marks: 'vertices="(1,2) [5, 6] (7,8)"', quotes: ["[5, 6]", "(5, 6)"] }
        - { level: warning, marks: '<list name="pl" type="point">[3, 4] (1,2)</list>', quotes: ["[3, 4]", "(3, 4)"] }
        - { level: warning, marks: '<list name="vl" type="vector">[3, 4] (1,2)</list>', quotes: ["[3, 4]", "(3, 4)"] }
        - { level: warning, marks: '<point name="P">[3, 4]</point>', quotes: ["[3, 4]", "(3, 4)"] }
        - { level: error, marks: 'center="[3, 4]"', quotes: ["[3, 4]", "(3, 4)"] }
        - { level: error, marks: 'endpoint="[3, 4]"', quotes: ["[3, 4]", "(3, 4)"] }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "＿, (1, 2) | ＿, (1, 2) | ＿ (1, 2)" }
          diagnostics:
              - { level: error, marks: 'endpoints="[3, 4] (1,2)"', quotes: ["[3, 4]", "(3, 4)"] }
              - { level: error, marks: 'vertices="(1,2) [5, 6] (7,8)"', quotes: ["[5, 6]", "(5, 6)"] }
              - { level: warning, marks: '<list name="pl" type="point">[3, 4] (1,2)</list>', quotes: ["[3, 4]", "(3, 4)"] }
              - { level: warning, marks: '<list name="vl" type="vector">[3, 4] (1,2)</list>', quotes: ["[3, 4]", "(3, 4)"] }
              - { level: warning, marks: '<point name="P">[3, 4]</point>', quotes: ["[3, 4]", "(3, 4)"] }
              - { level: error, marks: 'center="[3, 4]"', quotes: ["[3, 4]", "(3, 4)"] }
              - { level: error, marks: 'endpoint="[3, 4]"', quotes: ["[3, 4]", "(3, 4)"] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the attributes"
        fails:
            - 'no error at "endpoints=\"[3, 4] (1,2)\"" quoting ["[3, 4]","(3, 4)"]'
            - 'no error at "vertices=\"(1,2) [5, 6] (7,8)\"" quoting ["[5, 6]","(5, 6)"]'
            - 'no error at "center=\"[3, 4]\"" quoting ["[3, 4]","(3, 4)"]'
            - 'no error at "endpoint=\"[3, 4]\"" quoting ["[3, 4]","(3, 4)"]'
            - 'unexpected warning doenet-i0053 at "endpoints=\"[3, 4] (1,2)\""'
            - 'unexpected warning doenet-i0053 at "vertices=\"(1,2) [5, 6] (7,8)\""'
            - 'unexpected warning doenet-i0053 at "center=\"[3, 4]\""'
            - 'unexpected warning doenet-i0053 at "endpoint=\"[3, 4]\""'
```

### DIAGNOSTICS-2.4: a diagnostic is placed where the author wrote its cause, once

**Rule.** A diagnostic marks the text that causes it: a reference, also one inside an `extend` or
`copy` attribute (`$z` in `<math name="z" extend="$z"/>`); an attribute; or the tag. A misplaced tag
is marked itself, not what holds it (DIAGNOSTICS-2.1). A cycle is marked at each reference on it. An
error is reported once, at its cause. A reference to a component in error shows a blank
(DIAGNOSTICS-2.5), and a copy of content holding one shows the error box again; neither reports
anything more. Nor does a selection that can't be made because a parameter holds a reference in
error (CHOICES-2.5).

**Examples.**

| Written                                            | Result                                                           |
| -------------------------------------------------- | ---------------------------------------------------------------- |
| `<math extend="$nothing"/>`                        | `e0104` at `$nothing`                                            |
| `<math foo="1">x</math>`                           | `e0004` at `foo="1"`                                             |
| `<math name="a">$b</math><math name="b">$a</math>` | two `e0005`, at `$b` and at `$a`                                 |
| `<math name="m"><bogus/></math><p>$m</p>`          | one `e0002`, at `<bogus/>`; the `<p>` shows `＿`                 |
| `<p name="p">a<foo/></p>$p`                        | one `e0002`, at `<foo/>`; both `<p>`s show `a` and the error box |

**Related.** DIAGNOSTICS-2.3, DIAGNOSTICS-2.5, NAMES-1.7.

**Status.** Known violations: #3886 (the JavaScript core marks an error in a reference written in
`extend="$cc.x"` at the tag, not at the reference), #3903 (the JavaScript core: a select with no
options is no error at the select; an index into it is reported instead, bare and through groups
holding it), #4671 (the cells core reports a name a branch declares as a `<collect>` with no
`componentType` again at the reference, and shows that error's box there, not a blank), #3872 (the
JavaScript core: that collect is a warning, and a reference to it shows nothing), #5138 (the cells
core: an index after a select in error is a second error), #5354 (the cells core: no warning at a
function's `variables` that is a reference to a text that isn't a symbol), #5404 (the JavaScript
core: a copy of a selection that can't be made as written has the error again, and an extend of one
has no error box), #5398 (the cells core: a selection that reads one in error is an error too, and
the error of a reference that names nothing in a selection's parameter is at the parameter or the
tag). Open: #2857 (whether another tag than a selection, made with a blank for a reference in error,
also reports what the blank does to it).

**Cases.**

```yaml case
name: a reference in an extend is marked at the reference
doenetML: <math extend="$nothing"/>
expect:
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: an attribute the tag doesn't have is an error at the attribute; the tag is made, a box after it
doenetML: <math foo="1">x</math>
expect:
    shows: x ⟦e0004⟧
    diagnostics:
        - { level: error, marks: foo="1", code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: a cycle is marked at the components on it
doenetML: <math name="a">$b</math><math name="b">$a</math>
expect:
    diagnostics:
        - { level: error, marks: $b, code: doenet-e0005 }
        - { level: error, marks: $a, code: doenet-e0005 }
```

```yaml case
principle: DIAGNOSTICS-2.5
name: a reference to a math in error shows a blank and reports nothing more
doenetML: <math name="m"><bogus/></math><p>$m</p>
expect:
    shows: ＿ ⟦e0002⟧ ＿
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "an unknown tag inside a math makes the whole math the error"
        fails:
            - "after the load: shows"
```

```yaml case
name: a reference into a select with no options, bare or through groups, reports nothing more than the select's error
doenetML: <select name="s"/><group name="g">$s</group><group name="h">$g</group><p>|$s[1]|$g[1]|$h[1]|<math extend="$g[1]"/>|</p>
expect:
    diagnostics:
        - { level: error, marks: <select name="s"/> }
steps:
    - do: load
      doenetML: <select name="s"/><p name="p">$s[1]</p>
      expect:
          showsOf: [{ name: p, shows: "＿" }]
          diagnostics:
              - { level: error, marks: <select name="s"/> }
    - do: load
      doenetML: <select name="s"/><math name="m" extend="$s[1]"/>
      expect:
          shows: "⟦⟧ ＿"
          diagnostics:
              - { level: error, marks: <select name="s"/> }
expectedFailures:
    js:
        ref: "#3903"
        reason: "no error at the select; an index after it is an error (e0103), shown as its box, one through a group a warning (w0181), and the math made from one an info (i0054)"
        fails:
            - 'after the load: no error at "<select name=\"s\"/>"'
            - 'after the load: unexpected error doenet-e0103 at "$s[1]"'
            - 'after the load: unexpected warning doenet-w0181 at "$g[1]"'
            - 'after the load: unexpected warning doenet-w0181 at "$h[1]"'
            - 'after the load: unexpected info doenet-i0054 at "<math extend=\"$g[1]\"/>"'
            - "after step 1 (load): p shows"
            - 'after step 1 (load): no error at "<select name=\"s\"/>"'
            - 'after step 1 (load): unexpected error doenet-e0103 at "$s[1]"'
            - "after step 2 (load): shows"
            - 'after step 2 (load): no error at "<select name=\"s\"/>"'
            - 'after step 2 (load): unexpected error doenet-e0103 at "<math name=\"m\" extend=\"$s[1]\"/>"'
```

```yaml case
name: a copy of content holding an error shows the box again and reports nothing more
doenetML: <p name="p">a<foo/></p>$p
expect:
    shows: a⟦e0002⟧ a⟦e0002⟧
    diagnostics:
        - { level: error, marks: <foo/>, code: doenet-e0002 }
```

```yaml case
name: a math or number in error in an award is reported once, where it is written, with an input written or not
principle: [LISTS-1.7, ANSWERS-1.8]
doenetML: |
    <setup><math name="m">1, 2</math><number name="n">1, 2</number></setup>
    <answer><mathInput/><award><math>3, 4</math></award></answer><answer><mathInput/><award>$m</award></answer><answer name="a"><award>$n</award></answer>
expect:
    diagnostics:
        - {
              level: error,
              marks: '<math name="m">1, 2</math>',
              code: doenet-e0098,
          }
        - {
              level: error,
              marks: '<number name="n">1, 2</number>',
              code: doenet-e0098,
          }
        - { level: error, marks: "<math>3, 4</math>", code: doenet-e0098 }
steps:
    - do: typeMath
      name: a
      value: "7"
      expect:
          diagnostics:
              - {
                    level: error,
                    marks: '<math name="m">1, 2</math>',
                    code: doenet-e0098,
                }
              - {
                    level: error,
                    marks: '<number name="n">1, 2</number>',
                    code: doenet-e0098,
                }
              - { level: error, marks: "<math>3, 4</math>", code: doenet-e0098 }
    - do: submit
      name: a
      expect:
          references: [{ ref: $a.submittedResponse, value: 7 }]
          diagnostics:
              - {
                    level: error,
                    marks: '<math name="m">1, 2</math>',
                    code: doenet-e0098,
                }
              - {
                    level: error,
                    marks: '<number name="n">1, 2</number>',
                    code: doenet-e0098,
                }
              - { level: error, marks: "<math>3, 4</math>", code: doenet-e0098 }
```

```yaml case
principle: CHOICES-1.5
name: "a collect with no componentType in a branch, or read by one, is the one error: the every-branch check says nothing more"
doenetML: |
    <group name="g"><math>1</math><math>2</math></group><conditionalContent name="cc"><case condition="true"><collect name="x" from="$g"/></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
    diagnostics:
        - {
              level: error,
              marks: '<collect name="x" from="$g"/>',
              code: doenet-w0252,
          }
steps:
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><conditionalContent name="cc"><case condition="true"><collect name="x" from="$g"/></case><else><collect name="x" from="$g"/></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          showsOf:
              - { name: p, shows: "＿" }
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="x" from="$g"/>',
                    code: doenet-w0252,
                }
              - {
                    level: error,
                    marks: '<collect name="x" from="$g"/>',
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><conditionalContent name="cc"><case condition="true"><conditionalContent><case condition="true"><conditionalContent><case condition="true"><collect name="x" from="$g"/></case><else><list name="x" type="text">a</list></else></conditionalContent></case><else><list name="x" type="text">b</list></else></conditionalContent></case><else><list name="x" type="text">c</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          showsOf:
              - { name: p, shows: "＿" }
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="x" from="$g"/>',
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><conditionalContent name="cc"><case condition="true"><collect name="x" from="$g"/></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x.numItems</p>
      expect:
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="x" from="$g"/>',
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><conditionalContent name="cc"><case condition="true"><repeat name="x" for="$q" valueName="v" type="math">$v</repeat></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="q" from="$g"/>',
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><conditionalContent name="cc"><case condition="true"><group name="x">$q</group></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="q" from="$g"/>',
                    quotes: [componentType],
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><group name="gq">$q</group><conditionalContent name="cc"><case condition="true"><group name="x">$gq</group></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="q" from="$g"/>',
                    quotes: [componentType],
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><conditionalContent name="cc"><case condition="true"><repeat name="x" for="$q" valueName="v">$v</repeat></case><else><list name="x" type="text">a b</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="q" from="$g"/>',
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><conditionalContent name="cc"><case condition="true"><sort name="x">$q</sort></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="q" from="$g"/>',
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><conditionalContent name="cc"><case condition="true"><select name="x" numToSelect="2"><option>$q</option><option>$q</option></select></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="q" from="$g"/>',
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><conditionalContent name="cc"><case condition="true"><conditionalContent><case condition="true"><repeat name="x" for="$q" valueName="v">$v</repeat></case><else><list name="x" type="text">a</list></else></conditionalContent></case><else><list name="x" type="text">b</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="q" from="$g"/>',
                    code: doenet-w0252,
                }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><conditionalContent name="cc"><case condition="true"><repeat name="x" for="1 2" valueName="v">$q[1]</repeat></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          showsOf:
              - { name: p, shows: "＿, ＿" }
          diagnostics:
              - {
                    level: error,
                    marks: '<collect name="q" from="$g"/>',
                    code: doenet-w0252,
                }
expectedFailures:
    js:
        ref: "#3872, #4683"
        reason: "a collect with no componentType is a warning (w0252), not an error, with no box, and a reference to it shows nothing, not a blank; a collection reading it in a branch adds a warning that its type can't be read (w0224), with one at $q[1]"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<collect name=\"x\" from=\"$g\"/>"'
            - 'after the load: unexpected warning doenet-w0252 at "<collect name=\"x\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - "after step 1 (load): p shows"
            - 'after step 1 (load): no error at "<collect name=\"x\" from=\"$g\"/>"'
            - 'after step 1 (load): unexpected warning doenet-w0252 at "<collect name=\"x\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - "after step 2 (load): p shows"
            - 'after step 2 (load): no error at "<collect name=\"x\" from=\"$g\"/>"'
            - 'after step 2 (load): unexpected warning doenet-w0252 at "<collect name=\"x\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 3 (load): no error at "<collect name=\"x\" from=\"$g\"/>"'
            - 'after step 3 (load): unexpected warning doenet-w0252 at "<collect name=\"x\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 4 (load): no error at "<collect name=\"q\" from=\"$g\"/>"'
            - 'after step 4 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 5 (load): no error at "<collect name=\"q\" from=\"$g\"/>" quoting ["componentType"]'
            - 'after step 5 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 6 (load): no error at "<collect name=\"q\" from=\"$g\"/>" quoting ["componentType"]'
            - 'after step 6 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 7 (load): no error at "<collect name=\"q\" from=\"$g\"/>"'
            - 'after step 7 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 7 (load): unexpected warning doenet-w0224 at "$cc.x": `$cc.x`: the type of the items of `x` in case 1 of `cc` can''t be read when the document loads, so it can''t be checked to be the same in every case. Write `type` on the `<repeat>` to say which, such as `type="math"`.'
            - 'after step 8 (load): no error at "<collect name=\"q\" from=\"$g\"/>"'
            - 'after step 8 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 8 (load): unexpected warning doenet-w0224 at "$cc.x": `$cc.x`: the type of the items of `x` in case 1 of `cc` can''t be read when the document loads, so it can''t be checked to be the same in every case. Give the `<sort>` items whose type is known: write `componentType` on a `<collect>` it reads, or name components of one type.'
            - 'after step 9 (load): no error at "<collect name=\"q\" from=\"$g\"/>"'
            - 'after step 9 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 9 (load): unexpected warning doenet-w0224 at "$cc.x": `$cc.x`: the type of the items of `x` in case 1 of `cc` can''t be read when the document loads, so it can''t be checked to be the same in every case. Give the `<select>` items whose type is known: write `componentType` on a `<collect>` it reads, or name components of one type.'
            - 'after step 10 (load): no error at "<collect name=\"q\" from=\"$g\"/>"'
            - 'after step 10 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 10 (load): unexpected warning doenet-w0224 at "$cc.x": `$cc.x`: the type of the items of `x` in case 1 of `cc` can''t be read when the document loads, so it can''t be checked to be the same in every case. Write `type` on the `<repeat>` to say which, such as `type="math"`.'
            - 'after step 11 (load): no error at "<collect name=\"q\" from=\"$g\"/>"'
            - 'after step 11 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 11 (load): unexpected warning doenet-w0224 at "$cc.x": `$cc.x`: the type of the items of `x` in case 1 of `cc` can''t be read when the document loads, so it can''t be checked to be the same in every case. Give the `<repeat>` items whose type is known: write `componentType` on a `<collect>` it reads, or name components of one type.'
            - 'after step 11 (load): unexpected warning doenet-w0181 at "$q[1]": `$q[1]`: the `<collect>` has no items.'
    cells:
        ref: "#4671"
        reason: "a repeat, a group, a sort or a select in a branch that reads the collect in error is the every-branch error beside a list, the reference showing its box"
        fails:
            - 'after step 4 (load): unexpected error doenet-e0094 at "$cc.x"'
            - 'after step 5 (load): unexpected error doenet-e0094 at "$cc.x"'
            - 'after step 6 (load): unexpected error doenet-e0094 at "$cc.x"'
            - 'after step 7 (load): unexpected error doenet-e0094 at "$cc.x"'
            - 'after step 9 (load): unexpected error doenet-e0094 at "$cc.x"'
            - 'after step 10 (load): unexpected error doenet-e0094 at "$cc.x"'
            - "after step 11 (load): p shows"
            - 'after step 11 (load): unexpected error doenet-e0094 at "$cc.x"'
```

```yaml case
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
name: a reference to a collect with no componentType, outside a branch, is a blank, and the collect is the one error
doenetML: |
    <group name="g"><math>1</math><math>2</math></group><collect name="x" from="$g"/><p name="p">[$x]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿]" }
    diagnostics:
        - {
              level: error,
              marks: '<collect name="x" from="$g"/>',
              code: doenet-w0252,
          }
expectedFailures:
    js:
        ref: "#3872"
        reason: "a collect with no componentType is a warning (w0252), not an error, with no box, and a reference to it shows nothing, not a blank"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<collect name=\"x\" from=\"$g\"/>"'
            - 'after the load: unexpected warning doenet-w0252 at "<collect name=\"x\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
```

```yaml case
principle: CHOICES-1.5
name: a repeat in a branch whose for is an error has only that error
doenetML: |
    <list name="tl" type="text">a b</list><setup><boolean name="k">true</boolean></setup><conditionalContent name="cc"><case condition="true"><repeat name="x" for="$k $tl" valueName="v"><math>$v</math></repeat></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>
expect:
    diagnostics:
        - { level: error, marks: 'for="$k $tl"', code: doenet-e0081 }
expectedFailures:
    cells:
        ref: "#5158"
        reason: "a second error, at the paragraph that reads the repeat"
        fails:
            - 'after the load: unexpected error doenet-e0081 at "<p name=\"p\">$cc.x</p>"'
```

```yaml case
principle: [DIAGNOSTICS-2.8, CHOICES-1.5]
name: an attribute that can't be honored is reported beside a reference in error in another attribute of the same tag
doenetML: <select name="cc"><option><text name="x">a</text></option><option><math name="x">3</math></option></select><point name="P"/><graph grid="$P" xMin="$cc.x"/>
expect:
    diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
        - { level: error, marks: $P }
expectedFailures:
    js:
        ref: "#5712"
        reason: "a grid from a reference to a point is a warning at the attribute (w0106), not an error at the reference"
        fails:
            - 'after the load: no error at "$P"'
            - 'after the load: unexpected warning doenet-w0106 at "grid=\"$P\""'
    cells:
        ref: "#3072"
        reason: "the reference in error boxes the graph (CHOICES-1.5) before its settings are read, so the grid isn't reported"
        fails:
            - 'after the load: no error at "$P"'
            - 'after the load: unexpected error doenet-w0106 at "grid=\"$P\""'
```

```yaml case
name: a tag between index brackets whose name isn't one is the one error, and the reference it indexes is a blank
principle: [NAMES-1.3]
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup>
    <p>$l[<_weird>2</_weird>]</p>
expect:
    shows: "＿ ⟦⟧"
    diagnostics: [{ level: error, marks: "<_weird>2</_weird>", quotes: ["_weird"] }]
expectedFailures:
    js:
        ref: "#2857"
        reason: "a warning at the reference too, for the one mistake"
        fails:
            - 'after the load: unexpected warning doenet-w0104 at "$l[<_weird>2</_weird>]"'
    cells:
        ref: "#4187"
        reason: "the parser lifts the tag out of the brackets, leaving an empty index, which is an error of its own"
        fails:
            - 'after the load: shows'
            - "after the load: unexpected error doenet-w0163 at \"$l[<_weird>2</_weird>]\""
```

```yaml case
name: 'a copy of a point doesn''t report again what the point''s content gives'
doenetML: |
    <math name="m">5</math>
    <graph>
      <point name="P" x="3">$m</point>
      <point name="A">[5,6]</point>
      <point copy="$P" name="P2"/>
      <point copy="$A" name="A2"/>
    </graph>
    <p name="p">$P2 | $A2</p>
expect:
    showsOf:
        - { name: p, shows: "3 | ＿" }
    diagnostics:
        - { level: info, marks: '<point name="P" x="3">$m</point>' }
        - { level: warning, marks: '<point name="A">[5,6]</point>' }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "3 | ＿" }
          diagnostics:
              - { level: info, marks: '<point name="P" x="3">$m</point>' }
              - { level: warning, marks: '<point name="A">[5,6]</point>' }
```

```yaml case
name: 'a copy of a vector doesn''t report again what the vector''s content gives'
doenetML: |
    <math name="m">5</math>
    <graph>
      <vector name="P" x="3">$m</vector>
      <vector name="A">[5,6]</vector>
      <vector copy="$P" name="P2"/>
      <vector copy="$A" name="A2"/>
    </graph>
    <p name="p">$P2 | $A2</p>
expect:
    showsOf:
        - { name: p, shows: "3 | ＿" }
    diagnostics:
        - { level: info, marks: '<vector name="P" x="3">$m</vector>' }
        - { level: warning, marks: '<vector name="A">[5,6]</vector>' }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "3 | ＿" }
          diagnostics:
              - { level: info, marks: '<vector name="P" x="3">$m</vector>' }
              - { level: warning, marks: '<vector name="A">[5,6]</vector>' }
```

```yaml case
name: a tag made from a math in error, or from a group holding one, by extend or by copy, is a blank and reports nothing more
principle: [REFERENCES-2.2, VALUES-1.2]
doenetML: |
    <math name="bad"><bogus/></math><group name="g"><math><foo/></math></group>
    <p name="p"><math copy="$bad"/>|<math extend="$g"/></p><p name="q"><text extend="$bad"/>|<text extend="$g"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: q, shows: "＿|＿" }], diagnostics: [{ level: error, marks: <bogus/> }, { level: error, marks: <foo/> }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing <text> as an empty text, not ＿"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: a collect copied from a collect in error is a blank and reports nothing more
principle: [REFERENCES-2.2, VALUES-1.2]
doenetML: |
    <setup><boolean name="b">true</boolean></setup><p name="o"><collect name="bad" copy="$b"/></p>
    <p name="p"><collect copy="$bad"/></p>
expect: { showsOf: [{ name: o, shows: "⟦⟧" }, { name: p, shows: "＿" }], diagnostics: [{ level: error, marks: '<collect name="bad" copy="$b"/>' }] }
expectedFailures:
    cells:
        ref: "#5012"
        reason: "the collect is a box with no error of its own, not a blank"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a count copied from a count in error, and a text made from it, are blanks and report nothing more
principle: [REFERENCES-2.2, COPIES-2.2, VALUES-1.2]
doenetML: |
    <setup><boolean name="b">true</boolean></setup><p name="o"><count name="bad" extend="$b"/></p>
    <p name="p"><count copy="$bad"/></p><p name="q"><text extend="$bad"/></p>
expect: { showsOf: [{ name: o, shows: "⟦⟧" }, { name: p, shows: "＿" }, { name: q, shows: "＿" }], diagnostics: [{ level: error, marks: '<count name="bad" extend="$b"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing <text> as an empty text, not ＿"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: an unknown tag that closes itself is marked whole, whatever spaces and line breaks are in it
doenetML: |
    <abc />
      <bcd   />
    <cde
    />
        <def

    />
    <efg
     />
    <fgh
    a />
    <p>a</p>
expect:
    shows: "⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧ a"
    diagnostics:
        - { level: error, marks: <abc />, quotes: [<abc>], code: doenet-e0002 }
        - { level: error, marks: "<bcd   />", quotes: [<bcd>], code: doenet-e0002 }
        - { level: error, marks: "<cde\n/>", quotes: [<cde>], code: doenet-e0002 }
        - { level: error, marks: "<def\n\n/>", quotes: [<def>], code: doenet-e0002 }
        - { level: error, marks: "<efg\n />", quotes: [<efg>], code: doenet-e0002 }
        - { level: error, marks: "<fgh\na />", quotes: [<fgh>], code: doenet-e0002 }
```

```yaml case
name: an unknown tag with no closing tag has an error for each, both at the tag, in a document of one line
doenetML: <bad>
expect:
    shows: "⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: <bad>, quotes: [<bad>], code: doenet-e0002 }
        - { level: error, marks: <bad>, quotes: [<bad>], code: doenet-e0008 }
```

```yaml case
name: an extend of a section holding a tag with no closing tag shows the box again, and the error is reported once
doenetML: |
    <section name="sec">
      <p>u
    </section>
    <section extend="$sec" name="sec2" />
    <p>v</p>
expect:
    shows: "⟦⟧ u ⟦⟧ u v"
    diagnostics:
        - { level: error, marks: <p>, code: doenet-e0008 }
```

```yaml case
name: an attribute value written with no quotes is one error, at the value, that shows it with quotes, and what is in the tag shows
doenetML: <section name=foo><p name="p">a</p></section><p name="q">b</p>
expect:
    showsOf: [{ name: p, shows: a }, { name: q, shows: b }]
    diagnostics:
        - { level: error, marks: foo, quotes: ['name="foo"'], code: doenet-e0020 }
```

```yaml case
name: a reference to a repeat whose extend is an error, and an extend of it, are blanks and report nothing more
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><p>$v</p></repeat>
    <repeat name="r2" extend="$r" for="3 4"/>
    <p name="p1">[$r2]</p>
    <p name="p2">[<repeat extend="$r2"/>]</p>
expect:
    showsOf: [{ name: p1, shows: "[＿]" }, { name: p2, shows: "[＿]" }]
    diagnostics:
        - { level: error, marks: '<repeat name="r2" extend="$r" for="3 4"/>', code: doenet-e0056 }
```

```yaml case
name: a reference to a math whose tag can't be made from its source, an extend and a copy of it are blanks and report nothing more
principle: REFERENCES-2.2
doenetML: |
    <section name="sec"><p>hi</p></section>
    <math name="m" extend="$sec"/>
    <p name="p">$m <math name="m2" extend="$m"/> <math name="m3" copy="$m"/> $m2 $m3</p>
expect:
    shows: "hi ⟦⟧ ＿ ＿ ＿ ＿ ＿"
    diagnostics:
        - { level: error, marks: '<math name="m" extend="$sec"/>', code: doenet-e0065 }
```

```yaml case
name: a paragraph holding an unknown tag, referenced, extended and copied, shows the box each time, and the error is reported once
doenetML: |
    <p name="p1">a <foo/></p>
    <p extend="$p1"/>
    <p copy="$p1"/>
    $p1
expect:
    shows: "a ⟦⟧ a ⟦⟧ a ⟦⟧ a ⟦⟧"
    diagnostics:
        - { level: error, marks: <foo/>, code: doenet-e0002 }
```

```yaml case
name: a reference that names nothing in the arguments of a function reference that names nothing is an error too, each with its box
principle: DIAGNOSTICS-1.2
doenetML: |
    <setup><number name="z">2</number></setup>
    <p>[$$f($a)]</p>
    <p><math>$$f($b)+1</math></p>
    <p>[$$f($z)]</p>
expect:
    shows: "[⟦⟧⟦⟧] ＿ + 1 ⟦⟧⟦⟧ [⟦⟧]"
    diagnostics:
        - { level: error, marks: $$f($a), quotes: [$$f($a)], code: doenet-e0104 }
        - { level: error, marks: $a, quotes: [$a], code: doenet-e0104 }
        - { level: error, marks: $$f($b), quotes: [$$f($b)], code: doenet-e0104 }
        - { level: error, marks: $b, quotes: [$b], code: doenet-e0104 }
        - { level: error, marks: $$f($z), quotes: [$$f($z)], code: doenet-e0104 }
```

```yaml case
name: a function reference that names nothing, written in the arguments of another, and a reference in a math in the arguments, are each an error with its box
principle: DIAGNOSTICS-1.2
doenetML: |
    <p>[$$f($c, $$g($d))]</p>
    <p>[$$f(<math>$e+1</math>)]</p>
    <p>[$$g($$h(<math name="m">x</math>))] [$m]</p>
expect:
    shows: "[⟦⟧⟦⟧⟦⟧⟦⟧] [⟦⟧⟦⟧] [⟦⟧⟦⟧] [x]"
    diagnostics:
        - { level: error, marks: "$$f($c, $$g($d))", code: doenet-e0104 }
        - { level: error, marks: $c, code: doenet-e0104 }
        - { level: error, marks: $$g($d), code: doenet-e0104 }
        - { level: error, marks: $d, code: doenet-e0104 }
        - { level: error, marks: $$f(<math>$e+1</math>), code: doenet-e0104 }
        - { level: error, marks: $e, code: doenet-e0104 }
        - { level: error, marks: '$$g($$h(<math name="m">x</math>))', code: doenet-e0104 }
        - { level: error, marks: '$$h(<math name="m">x</math>)', code: doenet-e0104 }
```

```yaml case
name: an index into a group holding only a reference that names nothing is a blank and reports nothing more, after a name too
doenetML: |
    <p><group name="g1">$nothing</group></p>
    <section name="s1"><p><group name="g2">$nothing2</group></p></section>
    <p name="p">[$g1[1]] [$s1.g2[1]]</p>
expect:
    showsOf: [{ name: p, shows: "[＿] [＿]" }]
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
        - { level: error, marks: $nothing2, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "a warning at each index beside the error"
        fails:
            - 'after the load: unexpected warning doenet-w0104 at "$g1[1]"'
            - 'after the load: unexpected warning doenet-w0104 at "$s1.g2[1]"'
```

```yaml case
name: an extend and a copy of a paragraph holding a math with a reference that names nothing show its box again, and a reference to the math shows only the math
doenetML: <p name="p1"><math name="m">$typo + 1</math></p><p extend="$p1"/><p copy="$p1"/><p>$m</p>
expect:
    shows: "＿ + 1 ⟦⟧ ＿ + 1 ⟦⟧ ＿ + 1 ⟦⟧ ＿ + 1"
    diagnostics:
        - { level: error, marks: $typo, code: doenet-e0104 }
```

```yaml case
name: a math holding an unknown tag, extended, read by a property or by its index in a list, is a blank and reports nothing more
doenetML: |
    <math name="me"><bogus/></math>
    <list name="l"><math>1</math><bogus/></list>
    <p name="p">[<math extend="$me"/>] [$me.value] [$l[2]]</p>
expect:
    showsOf: [{ name: p, shows: "[＿] [＿] [＿]" }]
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
```

```yaml case
name: an index written as an indexOf over a repeat's items works, with no diagnostic about what the repeat makes
doenetML: |
    <list type="number" name="l">100 300 200 50</list><p name="p">$l[<indexOf target="2"><repeat for="1 2" valueName="v"><number>$v</number></repeat></indexOf>]</p>
expect:
    showsOf: [{ name: p, shows: "300" }]
```

```yaml case
name: a repeat in a case whose for is empty is the one error, though the case beside it has a repeat of the name
principle: CHOICES-1.5
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="" valueName="v">$v</repeat></case><else><repeat name="r" for="1 2" valueName="v">$v</repeat></else></conditionalContent>
    <p name="p">$cc.r</p>
expect: { showsOf: [{ name: p, shows: "1, 2" }], diagnostics: [{ level: error, marks: 'for=""' }] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "the error is at the whole repeat"
        fails:
            - 'no error at "for=\"\""'
            - 'unexpected error doenet-e0072 at "<repeat name=\"r\" for=\"\" valueName=\"v\">$v</repeat>"'
    cells:
        ref: "#5079"
        reason: "a reference to a repeat in error is an error of its own, at what holds the reference"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0072 at "<p name=\"p\">$cc.r</p>"'
```

```yaml case
name: a reference that names nothing in an attribute the tag doesn't have adds nothing to the attribute's error
principle: DIAGNOSTICS-2.8
doenetML: <p><math foo="$nothere">x</math></p>
expect: { shows: "x⟦⟧", diagnostics: [{ level: error, marks: 'foo="$nothere"' }] }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: a variable a reference gives that isn't a symbol is the one warning, with none about the count of arguments
principle: function.variables
doenetML: |
    <setup><text name="v">x y</text><function name="f" variables="$v">x+y</function></setup><p name="p">$$f(1, 2)</p>
expect: { showsOf: [{ name: p, shows: "＿" }], diagnostics: [{ level: warning, marks: 'variables="$v"' }] }
expectedFailures:
    cells:
        ref: "#5354"
        reason: "no diagnostic"
        fails:
            - 'no warning at "variables=\"$v\""'
```

```yaml case
name: a selection in error is reported once, whatever copies it, extends it or reads it, and the rest shows
principle: [CHOICES-2.5, CHOICES-2.6]
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" from="1" to="10"/><function name="f">x^2</function></setup>
    <p name="p">A <selectFromSequence name="s" to="$a" numToSelect="3"/> B</p>
    <p name="q"><selectFromSequence copy="$s"/>|<selectFromSequence extend="$s"/></p>
    <p name="r">C <selectFromSequence to="$s[1]" numToSelect="2"/></p>
    <p name="t">D <selectFromSequence name="g" to="$$f($a)"/> E</p>
    <p name="u">F <selectFromSequence to="$g" numToSelect="2"/></p>
variants: [1, 2]
expect:
    showsOf:
        - { name: p, shows: "A ⟦⟧ B" }
        - { name: q, shows: "⟦⟧|⟦⟧" }
        - { name: t, shows: "D ⟦⟧ E" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence name="s" to="$a" numToSelect="3"/>' }
        - { level: error, marks: 'to="$$f($a)"', quotes: ['$$f($a)'] }
expectedFailures:
    cells:
        ref: "#5397"
        reason: "the error for the function names `evaluate`"
        fails:
            - 'after the load (variant 1): no error at "to=\"$$f($a)\"" quoting ["$$f($a)"]'
            - 'after the load (variant 1): unexpected error doenet-e0074 at "to=\"$$f($a)\""'
            - 'after the load (variant 2): no error at "to=\"$$f($a)\"" quoting ["$$f($a)"]'
            - 'after the load (variant 2): unexpected error doenet-e0074 at "to=\"$$f($a)\""'
```

```yaml case
name: a selection that can never be made as written is one error, whatever copies or extends it, and each shows the error box
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p name="p"><select name="w" numToSelect="4">u v w</select>|<select copy="$w"/></p>
    <p name="q"><selectFromSequence name="x" to="2" numToSelect="3"/>|<selectFromSequence copy="$x"/></p>
    <p name="r"><selectFromSequence name="y" from="2" to="6" exclude="3 5" numToSelect="2" coprime/>|<selectFromSequence extend="$y"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }, { name: q, shows: "⟦⟧|⟦⟧" }, { name: r, shows: "⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: '<select name="w" numToSelect="4">u v w</select>' }
        - { level: error, marks: '<selectFromSequence name="x" to="2" numToSelect="3"/>' }
        - { level: error, marks: '<selectFromSequence name="y" from="2" to="6" exclude="3 5" numToSelect="2" coprime/>' }
expectedFailures:
    js:
        ref: "#5404"
        reason: "each copy has the error again, and the extend shows no box"
        fails:
            - 'after the load: r shows'
            - 'after the load: unexpected error doenet-e0035 at "<select copy=\"$w\"/>"'
            - 'after the load: unexpected error doenet-e0036 at "<selectFromSequence copy=\"$x\"/>"'
    cells:
        ref: "#5079"
        reason: "the copy of the select is refused"
        fails:
            - 'after the load: unexpected error cells-banned at "<select copy=\"$w\"/>"'
```

```yaml case
name: a selection that reads an extend in error reports nothing of its own
principle: CHOICES-2.5
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" from="5" to="6"/></setup>
    <p><selectFromSequence name="b" extend="$a" to="7"/></p><p>A <selectFromSequence to="$b"/></p>
expect:
    diagnostics:
        - { level: error, marks: '<selectFromSequence name="b" extend="$a" to="7"/>' }
```

```yaml case
name: a reference that names nothing in a parameter a selection can be made without is one error, at the reference, also beside one that reads another selection
principle: [DIAGNOSTICS-2.7, CHOICES-2.5]
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" from="1" to="3"/><repeat for="1 2"><number name="q">3</number></repeat></setup>
    <p><selectFromSequence from="1" to="5" exclude="$nothing" numToSelect="4"/></p>
    <p><selectFromSequence from="1" to="5" exclude="$a $nothing.x" numToSelect="3"/></p>
    <p><selectFromSequence from="1" to="5" exclude="$q" numToSelect="4"/></p>
    <p name="z">A</p>
variants: [1, 2]
expect:
    showsOf: [{ name: z, shows: A }]
    diagnostics:
        - { level: error, marks: '$nothing' }
        - { level: error, marks: '$nothing.x' }
        - { level: error, marks: '$q' }
```

```yaml case
name: a piece of an angle that is dropped is reported once, not again by an extend or a copy of the point
doenetML: |
    <graph><point name="P" x="1" y="3"><constrainToAngles>45 deg</constrainToAngles></point><point extend="$P" name="Q"/><point copy="$P" name="R"/></graph>
expect: { diagnostics: [{ level: warning, marks: <constrainToAngles>45 deg</constrainToAngles> }] }
expectedFailures:
    cells:
        ref: "#4612"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<constrainToAngles>45 deg</constrainToAngles>"'
```

```yaml case
name: an unknown tag in a legend is one error at it, and the rest of the legend is drawn
principle: DIAGNOSTICS-2.5
doenetML: <graph><point name="P">(1,2)</point><legend name="lg"><label forObject="$P">a</label><bogus/></legend></graph><p>c</p>
expect:
    renders: { lg: { entries: [{ swatch: marker, label: a }] } }
    diagnostics: [{ level: error, marks: <bogus/> }]
expectedFailures:
    js:
        ref: "#2857"
        reason: "the legend is the error"
        fails:
            - "after the load: renders lg:"
    cells:
        ref: "#2857"
        reason: "the legend also warns at the unknown tag"
        fails:
            - 'after the load: unexpected warning doenet-w0107 at "<bogus/>"'
```

### DIAGNOSTICS-2.5: an error doesn't stop the rest of the document

**Rule.** The component in error shows its error box in its place, or beside what it can still show
(DIAGNOSTICS-1.2). The rest of the document renders. A reference to a component in error is
missing (VALUES-1.2) and shows `＿`.

- **Inside a tag that can't show an error** (a `<math>`, a list, a list operator such as a
  `<sort>`, a `<shuffle>`, a `<tally>` or an `<indexOf>`, an `<answer>`, a `<line>`, a
  `<feedback>` or table cell holding a `<p>`), the tag is made with `＿` in the error's place (a math
  on a cycle too), and
  the error box follows the outermost such tag, in the nearest tag that can show it, or below a
  `<graph>`.
- **Content made in its parent's place** (a case, an option, a repeat's template, a `<group>`)
  shows its error box where it is made.
- **A cycle**, found at load or by the load's backstop, is `e0005` at a component on it, and the
  rest renders (NAMES-1.7).

**Examples.**

| Written                                                    | Result                                                                                                    |
| ---------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| `<p>a <bogus/> b</p><p>c</p>`                              | `a`, an error box, `b`; then `c`                                                                          |
| `<math>1 + $nothing</math><p>c</p>`                        | shows `1 + ＿`, an error box after the math, then `c`; `e0104` at `$nothing`                              |
| `<tally><bogus/> 3 1</tally><p>c</p>`                      | shows `1, 1` (the blank is in no category), an error box after the tally, then `c`; `e0002` at `<bogus/>` |
| `<math name="a">$b</math><math name="b">$a</math><p>c</p>` | two error boxes, then `c`; `e0005` at `$b` and at `$a`                                                    |
| `<answer><award credit="$typo">x</award></answer>`         | a working answer, then an error box; `e0104` at `$typo`                                                   |

**Exceptions.** What the rest of a tag does with `＿` in an attribute (the credit
`<award credit="$typo">` gives, whether `hide="$typo"` hides) is not specified: the error must be
fixed, so no test depends on it.

**Why.** One mistake shouldn't hide the rest of the document from an author who is fixing it, or
from a reader.

**Related.** DIAGNOSTICS-1.2, DIAGNOSTICS-2.4, VALUES-1.2, NAMES-1.7.

**Status.** Known violations: #5833 (the cells core: a point in error is drawn in a graph as a number),
#2857 (an error other than `e0104`–`e0106` inside a `<math>` makes the
whole tag the error: `<math>1 + <bogus/></math>` is one error box; a `<bogus/>` in a graph's
`<annotations>` or `<legend>`), #2854 (cycles the load check misses hang or overflow), #3071 (a
cycle after an update, or one where no composite can be singled out, still stops the document),
#4620 (the JavaScript core: a `<tally>` holding an item in error is the error, and shows its pieces
as text), #5072 (the JavaScript core: a reference to a name in a conditional stays a blank after the
case that has it in error is left), #5077, #5080 (the cells core: an unknown tag in a point, and a
function in error evaluated), #5190 (both cores: a `<sort>` or a `<shuffle>` holding a math on a
cycle loses its place, and on the cells core every item), #5255 (the cells core: the error box of an
unknown tag inside a list's item stands among the items, or in place of the whole list), #5380 (the
cells core: no error box after an `<indexOf>`, a `<sum>` or a `<matrix>` holding an input, nor after
a `<matrix>` holding any item in error), #5766 (the cells
core: a tag made from a list in error has an error of its own).

**Cases.**

```yaml case
name: an unknown child doesn't stop the rest of the document
doenetML: <p>a <bogus/> b</p><p>c</p>
expect:
    shows: a ⟦e0002⟧ b c
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
```

```yaml case
name: a reference in error inside a math is a blank there, a box after the math
doenetML: <math>1 + $nothing</math><p>c</p>
expect:
    shows: 1 + ＿ ⟦e0104⟧ c
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
```

```yaml case
name: a cycle boxes the components on it, and the rest renders
doenetML: <math name="a">$b</math><math name="b">$a</math><p>c</p>
expect:
    shows: ⟦e0005⟧ ⟦e0005⟧ c
    diagnostics:
        - { level: error, marks: $b, code: doenet-e0005 }
        - { level: error, marks: $a, code: doenet-e0005 }
```

```yaml case
name: "a reference in error in an award's attribute: a working answer, then a box"
doenetML: <answer><award credit="$typo">x</award></answer>
expect:
    shows: "[answer] ⟦e0104⟧"
    diagnostics:
        - { level: error, marks: $typo, code: doenet-e0104 }
```

```yaml case
name: an unknown tag inside a math is a blank there, a box after the math
doenetML: <math>1 + <bogus/></math><p>c</p>
expect:
    shows: 1 + ＿ ⟦e0002⟧ c
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "an unknown tag inside a math makes the whole math the error"
        fails:
            - "after the load: shows"
```

```yaml case
name: an error in a repeat's template is boxed in each iteration
doenetML: <repeat for="1 2" valueName="v"><p><math>$v + $nothing</math></p></repeat>
expect:
    shows: 1 + ＿ ⟦e0104⟧ 2 + ＿ ⟦e0104⟧
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
```

```yaml case
principle: VALUES-1.2
name: a rectangle whose corner names nothing is an error, and the rest of the document shows
doenetML: <graph><rectangle name="r" vertices="$P"/></graph><p>after</p>
expect:
    shows: "[graph: rectangle] ⟦⟧ after"
    diagnostics:
        - { level: error, marks: $P }
expectedFailures:
    js:
        ref: "#2688"
        reason: "the core stops: a rectangle whose vertices name nothing doesn't load"
        fails:
            - "does not load: Error: Cannot read properties of undefined"
```

```yaml case
name: a property a math doesn't have, written in a list, is an error at the reference, a blank entry and a box after the list
principle: DIAGNOSTICS-2.7
doenetML: |
    <math name="x">1</math>
    <p><list>$x.nothere 2</list></p>
    <p><mathList>$x.nothere 2</mathList></p>
expect:
    shows: "1 ＿, 2 ⟦e0106⟧ ＿, 2 ⟦e0106⟧"
    diagnostics:
        - {
              level: error,
              marks: $x.nothere,
              quotes: [$x.nothere],
              code: doenet-e0106,
          }
        - {
              level: error,
              marks: $x.nothere,
              quotes: [$x.nothere],
              code: doenet-e0106,
          }
        - {
              level: warning,
              marks: <mathList>$x.nothere 2</mathList>,
              code: doenet-w0267,
          }
```

```yaml case
name: a list holding an item in error is a list of its entries, a blank in the error's place, which a repeat over it and an index into it read
principle: LISTS-2.1
doenetML: |
    <p name="l1p"><list name="l1"><mathInput/> 3</list></p>
    <p name="l2p"><mathList name="l2"><mathInput/> 3</mathList></p>
    <p name="l3p"><list name="l3"><math>1, 2</math> 3</list></p>
    <p name="l5p"><list name="l5"><bogus/> 3</list></p>
    <p name="l6p"><list name="l6"><math><bogus/></math> 3</list></p>
    <p name="l8p"><list name="l8"><group><bogus/></group> 3</list></p>
    <p name="r1"><repeat for="$l1" valueName="v"><math>$v</math></repeat></p>
    <p name="r2"><repeat for="$l2" valueName="v"><math>$v</math></repeat></p>
    <p name="r3"><repeat for="$l3" valueName="v"><math>$v</math></repeat></p>
    <p name="i1"><repeatForSequence from="1" to="2" valueName="i"><math>$l1[$i]</math></repeatForSequence></p>
    <p name="r5"><repeat for="$l5" valueName="v"><math>$v</math></repeat></p>
    <p name="r6"><repeat for="$l6" valueName="v"><math>$v</math></repeat></p>
    <p name="r8"><repeat for="$l8" valueName="v"><math>$v</math></repeat></p>
expect:
    showsOf:
        - { name: l1p, shows: "＿, 3 ⟦e0100⟧" }
        - { name: l2p, shows: "＿, 3 ⟦e0100⟧" }
        - { name: l3p, shows: "＿, 3 ⟦e0098⟧" }
        - { name: l5p, shows: "＿, 3 ⟦e0002⟧" }
        - { name: l6p, shows: "＿, 3 ⟦e0002⟧" }
        - { name: l8p, shows: "＿, 3 ⟦e0002⟧" }
        - { name: r1, shows: "＿, 3" }
        - { name: r2, shows: "＿, 3" }
        - { name: r3, shows: "＿, 3" }
        - { name: i1, shows: "＿, 3" }
        - { name: r5, shows: "＿, 3" }
        - { name: r6, shows: "＿, 3" }
        - { name: r8, shows: "＿, 3" }
    diagnostics:
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
        - {
              level: warning,
              marks: <mathList name="l2"><mathInput/> 3</mathList>,
              code: doenet-w0267,
          }
        - { level: error, marks: "<math>1, 2</math>", code: doenet-e0098 }
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "the error box takes the item's place, and the list is the error: a repeat over it, or an index into it, reads one blank"
        fails:
            - "after the load: l1p shows"
            - "after the load: l2p shows"
            - "after the load: l3p shows"
            - "after the load: l5p shows"
            - "after the load: l6p shows"
            - "after the load: l8p shows"
            - "after the load: r1 shows"
            - "after the load: r2 shows"
            - "after the load: r3 shows"
            - "after the load: i1 shows"
            - "after the load: r5 shows"
            - "after the load: r6 shows"
            - "after the load: r8 shows"
    cells:
        ref: "#5255"
        reason: "the error box of l6's unknown tag stands among the items"
        fails:
            - "after the load: l6p shows"
```

```yaml case
principle: [LISTS-2.5, tally.counts]
name: a tally holding an item in error counts the rest, the blank in no category, with the box after it, and a repeat over it reads the counts
doenetML: |
    <p name="t"><tally name="l7"><bogus/> 3 1</tally></p>
    <p name="r">[<repeat for="$l7" valueName="v"><math>$v</math></repeat>]</p>
    <p name="c">$l7.categories</p>
expect:
    showsOf:
        - { name: t, shows: "1, 1 ⟦e0002⟧" }
        - { name: r, shows: "[1, 1]" }
        - { name: c, shows: "1, 3" }
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#4620"
        reason: "the tally is the error and shows its pieces as text, a repeat over it reads one blank, and its categories are an error"
        fails:
            - "after the load: t shows"
            - "after the load: r shows"
            - "after the load: c shows"
            - 'after the load: unexpected error doenet-e0091 at "$l7.categories"'
```

```yaml case
name: an operator over a reference in error is made with a blank there, a box after it
principle: [VALUES-1.3, VALUES-2.3]
doenetML: |
    <setup><number name="n">2</number></setup><p name="p"><sum>$nothing 3</sum></p><p name="q"><sum>$n.foo 3</sum></p><p name="r"><and>$nothing true</and></p>
expect:
    showsOf:
        [
            { name: p, shows: "＿+3 ⟦⟧" },
            { name: q, shows: "＿+3 ⟦⟧" },
            { name: r, shows: "false ⟦⟧" },
        ]
    diagnostics:
        [
            { level: error, marks: $nothing },
            { level: error, marks: $n.foo },
            { level: error, marks: $nothing },
        ]
expectedFailures:
    cells:
        ref: "#4234"
        reason: "a sum with one item in error is a blank, not a sum that holds it"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```

```yaml case
name: a reference that names nothing, in a paragraph, a text, a math and a boolean, is an error at each reference
doenetML: |
    <p name="p">a $invalid b <text>or $invisible in text</text>.</p>
    <p name="q">c <math>$bad + $nothing</math></p>
    <p name="r">d <boolean>not ($missing = x)</boolean></p>
expect:
    showsOf: [{ name: p, shows: "a ⟦e0104⟧ b or ＿ in text ⟦e0104⟧." }, { name: q, shows: "c ＿ + ＿ ⟦e0104⟧⟦e0104⟧" }, { name: r, shows: "d true ⟦e0104⟧" }]
    diagnostics:
        - { level: error, marks: $invalid, code: doenet-e0104 }
        - { level: error, marks: $invisible, code: doenet-e0104 }
        - { level: error, marks: $bad, code: doenet-e0104 }
        - { level: error, marks: $nothing, code: doenet-e0104 }
        - { level: error, marks: $missing, code: doenet-e0104 }
```

```yaml case
name: a tag between index brackets with a name that isn't one is still the index, with one error at the name
principle: [NAMES-1.3]
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup>
    <p>$l[<number name="bad name">2</number>]</p>
expect:
    shows: "300 ⟦⟧"
    diagnostics: [{ level: error, marks: 'name="bad name"' }]
```

```yaml case
name: an unknown tag in a graph, or in a line in it, leaves the rest of the graph drawn, with its box below
principle: DIAGNOSTICS-1.2
doenetML: |
    <graph name="g"><foo/><point name="P">(1,2)</point><line name="l"><bar/></line><point name="Q">(3,4)</point></graph><p>c</p>
expect:
    shows: "[graph: point, line, point] ⟦⟧ ⟦⟧ c"
    renders:
        P: { coords: [1, 2] }
        Q: { coords: [3, 4] }
    diagnostics:
        - { level: error, marks: <foo/>, code: doenet-e0002 }
        - { level: error, marks: <bar/>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "the line holding the unknown tag is the error, and isn't drawn"
        fails:
            - 'after the load: shows'
```

```yaml case
name: an unknown tag in a point leaves the point at its coordinates, and it drags freely, with a box below the graph
principle: DIAGNOSTICS-1.2
doenetML: |
    <graph><point name="P">(1.2,2)<foo/></point></graph><p>c</p>
expect:
    shows: "[graph: point] ⟦⟧ c"
    renders: { P: { coords: [1.2, 2] } }
    diagnostics: &e
        - { level: error, marks: <foo/>, code: doenet-e0002 }
steps:
    - { do: drag, name: P, to: [3.3, 4.4], expect: { renders: { P: { coords: [3.3, 4.4] } }, diagnostics: *e } }
expectedFailures:
    js:
        ref: "docs/principles/README.md, `shows`"
        reason: "the graph draws the box below it, from its list of the errors its points left out, which the runner doesn't read"
        fails:
            - 'after the load: shows'
```

```yaml case
name: a constraint inside an unknown tag in a point doesn't constrain it, and one beside an attractTo in error does
doenetML: |
    <graph>
      <point name="Q">(1.2,2)<constraints><constrainToGrid/></constraints></point>
      <point name="R">(1.2,2)<attractTo><foo/></attractTo><constrainToGrid/></point>
    </graph>
expect:
    renders:
        Q: { coords: [1.2, 2] }
        R: { coords: [1, 2] }
    diagnostics: &e
        - { level: error, marks: <constraints><constrainToGrid/></constraints>, code: doenet-e0002 }
        - { level: error, marks: <foo/>, code: doenet-e0002 }
steps:
    - { do: drag, name: Q, to: [3.3, 4.4], expect: { renders: { Q: { coords: [3.3, 4.4] } }, diagnostics: *e } }
    - { do: drag, name: R, to: [3.3, 4.4], expect: { renders: { R: { coords: [3, 4] } }, diagnostics: *e } }
```

```yaml case
name: a math closed by another tag's closing tag is an error at its opening tag and at the closing tag, and the rest of the document shows
doenetML: |
    <section>
      <p><math name="good">x+y</math></p>
      <math name="bad">a+b</number>
    </section>
    <p name="p"><math>z</math>|$bad</p>
expect:
    shows: "x + y ⟦⟧ a+b ⟦⟧ z|＿"
    diagnostics:
        - { level: error, marks: '<math name="bad">', quotes: ['<math name="bad">'], code: doenet-e0008 }
        - { level: error, marks: </number>, quotes: [</number>], code: doenet-e0022 }
```

```yaml case
name: a paragraph or a math with no closing tag is one error, at its opening tag, and what is around it shows
doenetML: |
    <section name="sec">
      <p>a
    </section>
    <p>b <math name="m1">y

    </p>
    <p name="p">c $m1</p>
expect:
    shows: "⟦⟧ a b ⟦⟧ y c ＿"
    diagnostics:
        - { level: error, marks: <p>, quotes: [<p>], code: doenet-e0008 }
        - { level: error, marks: '<math name="m1">', quotes: ['<math name="m1">'], code: doenet-e0008 }
```

```yaml case
name: a closing tag that closes nothing is an error there, and the rest shows
doenetML: |
    <p>a</p>
    </hmm>
    <p>b</p>
expect:
    shows: "a ⟦⟧ b"
    diagnostics:
        - { level: error, marks: </hmm>, quotes: [</hmm>], code: doenet-e0021 }
```

```yaml case
name: an opening tag with no > is an error at the start of the tag, and it and what follows it still show
doenetML: |
    <p>a</p>
    <section name="s" boxed

    <p>b</p>
    </section>
    <graph><point name="Q" coords="(4,5)"
    </graph>
    <p name="p">c</p>
expect:
    showsOf: [{ name: p, shows: c }]
    renders:
        s: { boxed: true }
        Q: { coords: [4, 5] }
    diagnostics:
        - { level: error, marks: <section, code: doenet-e0015 }
        - { level: error, marks: <point, code: doenet-e0015 }
```

```yaml case
name: a tag whose name starts with an underscore is an error, with its box in its place, and the rest shows
doenetML: |
    <_base/><p>a</p>
    <_inline>hello</_inline><p>b</p>
expect:
    shows: "⟦⟧ a ⟦⟧ b"
    diagnostics:
        - { level: error, marks: <_base/>, quotes: [_base], code: doenet-e0024 }
        - { level: error, marks: <_inline>hello</_inline>, quotes: [_inline], code: doenet-e0024 }
```

```yaml case
name: a reference to a name in a conditional is a blank while the case shown has it in error, and its value again after, with the one error throughout
principle: [VALUES-1.2, DIAGNOSTICS-1.1]
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math name="m"><bogus/></math></case><else><math name="m">y</math></else></conditionalContent>
    <p name="p">[<math name="m2" extend="$cc.m"/>] [$cc.m]</p>
expect:
    showsOf: [{ name: p, shows: "[y] [y]" }]
    diagnostics: &e [{ level: error, marks: <bogus/>, code: doenet-e0002 }]
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[＿] [＿]" }], diagnostics: *e } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "[y] [y]" }], diagnostics: *e } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[＿] [＿]" }], diagnostics: *e } }
expectedFailures:
    js:
        ref: "#5072"
        reason: "once the case in error is left, the extend and the reference stay blank"
        fails:
            - 'after step 2 (setBoolean): p shows'
```

```yaml case
name: a math in error is a blank as a point's coordinate, and a function in error gives a blank where it is evaluated, with nothing more reported
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><math name="m"><bogus/></math><function name="f"><foo/></function></setup>
    <point name="P" x="$m" y="2"/>
    <p name="p1">$P.x</p>
    <p name="p2">[$$f(2)]</p>
expect:
    showsOf: [{ name: p1, shows: "＿" }, { name: p2, shows: "[＿]" }]
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
        - { level: error, marks: <foo/>, code: doenet-e0002 }
```

```yaml case
name: a property of an unknown tag, bare or on a tag, is a blank and reports nothing more
principle: DIAGNOSTICS-2.4
doenetML: <foo name="x"/><p name="p">$x.bar</p><p name="q"><math extend="$x.bar"/></p>
expect:
    showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "＿" }]
    diagnostics:
        - { level: error, marks: <foo name="x"/>, code: doenet-e0002 }
```

```yaml case
name: a tag removed from the language is an unknown tag, and an attribute removed from an input is one it doesn't have; the rest renders
principle: DIAGNOSTICS-2.8
doenetML: |
    <collaborateGroups>1 2</collaborateGroups>
    <collaborateGroupSetup>1</collaborateGroupSetup>
    <randomizedTextList>a b c</randomizedTextList>
    <p name="q"><textInput name="ti" collaborateGroups="1 2" /><booleanInput name="bi" collaborateGroups="3 4" /></p>
    <p name="after">The rest renders.</p>
expect:
    showsOf: [{ name: after, shows: The rest renders. }]
    diagnostics:
        - { level: error, marks: <collaborateGroups>1 2</collaborateGroups>, code: doenet-e0002 }
        - { level: error, marks: <collaborateGroupSetup>1</collaborateGroupSetup>, code: doenet-e0002 }
        - { level: error, marks: <randomizedTextList>a b c</randomizedTextList>, code: doenet-e0002 }
        - { level: error, marks: collaborateGroups="1 2", quotes: [collaborateGroups], code: doenet-e0004 }
        - { level: error, marks: collaborateGroups="3 4", quotes: [collaborateGroups], code: doenet-e0004 }
```

```yaml case
name: h, topic, textListFromString, embed, the tags of a function's extrema and those of a polygon's constraints are unknown tags, and the rest renders
doenetML: |
    <p><h>a</h></p><p><topic>a</topic></p><p><textListFromString>a b</textListFromString></p><p><embed>a</embed></p>
    <p><extrema>(1,2)</extrema></p><p><extremum>(1,2)</extremum></p><p><maxima>(1,2)</maxima></p><p><minima>(1,2)</minima></p>
    <p><edgeConstraints>a</edgeConstraints></p><p><vertexConstraints>a</vertexConstraints></p><p><attractSegmentTo>a</attractSegmentTo></p>
    <p name="after">The rest renders.</p>
expect:
    showsOf: [{ name: after, shows: The rest renders. }]
    diagnostics:
        - { level: error, marks: <h>a</h>, code: doenet-e0002 }
        - { level: error, marks: <topic>a</topic>, code: doenet-e0002 }
        - { level: error, marks: <textListFromString>a b</textListFromString>, code: doenet-e0002 }
        - { level: error, marks: <embed>a</embed>, code: doenet-e0002 }
        - { level: error, marks: "<extrema>(1,2)</extrema>", code: doenet-e0002 }
        - { level: error, marks: "<extremum>(1,2)</extremum>", code: doenet-e0002 }
        - { level: error, marks: "<maxima>(1,2)</maxima>", code: doenet-e0002 }
        - { level: error, marks: "<minima>(1,2)</minima>", code: doenet-e0002 }
        - { level: error, marks: <edgeConstraints>a</edgeConstraints>, code: doenet-e0002 }
        - { level: error, marks: <vertexConstraints>a</vertexConstraints>, code: doenet-e0002 }
        - { level: error, marks: <attractSegmentTo>a</attractSegmentTo>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#2980"
        reason: "the tags are read still, but for the maxima, the minima and the constraints"
        fails:
            - 'after the load: no error at "<h>a</h>"'
            - 'after the load: no error at "<topic>a</topic>"'
            - 'after the load: no error at "<textListFromString>a b</textListFromString>"'
            - 'after the load: no error at "<embed>a</embed>"'
            - 'after the load: no error at "<extrema>(1,2)</extrema>"'
            - 'after the load: no error at "<extremum>(1,2)</extremum>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p><embed>a</embed></p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<embed>a</embed>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p><extrema>(1,2)</extrema></p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p><extremum>(1,2)</extremum></p>"'
```

```yaml case
name: an index that isn't math, after a name that names nothing or that two components have, doesn't stop the document
doenetML: |
    <setup><group><math name="F">x</math><math name="F">x^2</math></group></setup>
    <p>[$(f[)])]</p>
    <p>[$(F[)])]</p>
    <p name="p">c</p>
expect:
    showsOf: [{ name: p, shows: "c" }]
    diagnostics:
        - { level: error, marks: "$(f[)])", code: doenet-e0104 }
        - { level: error, marks: "$(F[)])", code: doenet-e0105 }
```

```yaml case
name: a function reference that names nothing, or a property a function doesn't have, as a point's coordinate is a blank there, and the point is made
doenetML: |
    <setup><function name="g">x</function></setup>
    <graph><point name="P" x="$$f(2)" y="3" /><point name="Q" x="1" y="$$g.bogus(2)" /></graph>
    <p name="p">$P $Q</p>
expect:
    shows: "[graph: point, point] ⟦⟧ ⟦⟧ (＿, 3) (1, ＿)"
    diagnostics:
        - { level: error, marks: $$f(2), quotes: [$$f(2)], code: doenet-e0104 }
        - { level: error, marks: $$g.bogus(2), quotes: [$$g.bogus(2)], code: doenet-e0106 }
```

```yaml case
name: a point whose styleNumber or coordinate is a reference in error, by a name nothing has, a name two components have or a property not there, is drawn where it is, with a box below the graph
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.7]
doenetML: |
    <setup><group><math name="a">1</math><math name="a">2</math></group><math name="m1">1</math></setup>
    <graph><point name="P1" styleNumber="$typo1">(1,2)</point><point name="P2" styleNumber="$a">(1,3)</point><point name="P3" styleNumber="$m1.bogus">(1,4)</point><point name="P4" x="1" y="$typo2" styleNumber="2"/></graph>
    <p name="p">$P4</p>
expect:
    shows: "[graph: point, point, point, point] ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ (1, ＿)"
    renders:
        P1: { coords: [1, 2] }
        P2: { coords: [1, 3] }
        P3: { coords: [1, 4] }
        P4: { coords: [1, null], style: { markerStyle: square } }
    diagnostics:
        - { level: error, marks: $typo1, code: doenet-e0104 }
        - { level: error, marks: $a, code: doenet-e0105 }
        - { level: error, marks: $m1.bogus, code: doenet-e0106 }
        - { level: error, marks: $typo2, code: doenet-e0104 }
```

```yaml case
name: a reference that names nothing in a case's condition, an award's credit and a hide is one error at each, and the rest renders
doenetML: |
    <conditionalContent><case condition="$typo"><p>case</p></case><else><p>else</p></else></conditionalContent>
    <answer name="ans"><mathInput name="mi"/><award credit="$typo2"><when>$mi=1</when></award></answer>
    <p hide="$typo3">shown</p>
    <p name="after">c</p>
expect:
    showsOf: [{ name: after, shows: "c" }]
    diagnostics:
        - { level: error, marks: $typo, code: doenet-e0104 }
        - { level: error, marks: $typo2, code: doenet-e0104 }
        - { level: error, marks: $typo3, code: doenet-e0104 }
```

```yaml case
name: a line and a point holding a reference that names nothing are made with a blank there, their boxes below the graph, beside a point that is drawn
doenetML: <graph><line name="l">$typo</line><point name="P">($typo2, 1)</point><point name="Q">(2,3)</point></graph><p>$l.equation $P</p>
expect:
    shows: "[graph: line, point, point] ⟦⟧ ⟦⟧ ＿ (＿, 1)"
    renders: { Q: { coords: [2, 3] } }
    diagnostics:
        - { level: error, marks: $typo, code: doenet-e0104 }
        - { level: error, marks: $typo2, code: doenet-e0104 }
```

```yaml case
name: a reference that names nothing in one award's when, in an award's content or in considerAsResponses leaves the answer working by its other award
doenetML: |
    <p name="p1"><answer name="a1"><mathInput name="m1"/><award><when>$m1 = $typo1</when></award><award credit="0.5"><when>$m1 = 2</when></award></answer></p>
    <p name="p2"><answer name="a2"><mathInput name="m2"/><award>$typo2</award><award credit="0.5">2</award></answer></p>
    <p name="p3"><answer name="a3"><mathInput name="m3"/><considerAsResponses>$typo3</considerAsResponses><award credit="0.5">2</award></answer></p>
    <p name="c">$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ 0 0 0"
    diagnostics: &e
        - { level: error, marks: $typo1, code: doenet-e0104 }
        - { level: error, marks: $typo2, code: doenet-e0104 }
        - { level: error, marks: $typo3, code: doenet-e0104 }
steps:
    - { do: typeMath, name: m1, value: "2", expect: { diagnostics: *e } }
    - { do: submit, name: a1, expect: { showsOf: [{ name: c, shows: "0.5 0 0" }], diagnostics: *e } }
    - { do: typeMath, name: m2, value: "2", expect: { diagnostics: *e } }
    - { do: submit, name: a2, expect: { showsOf: [{ name: c, shows: "0.5 0.5 0" }], diagnostics: *e } }
    - { do: typeMath, name: m3, value: "2", expect: { diagnostics: *e } }
    - { do: submit, name: a3, expect: { showsOf: [{ name: c, shows: "0.5 0.5 0.5" }], diagnostics: *e } }
```

```yaml case
name: in a list whose items a repeat makes, a reference that names nothing is a blank in each item, one error, and one box after the list
principle: DIAGNOSTICS-1.2
doenetML: <p><list><repeat for="1 2" valueName="v"><math>$typo + $v</math></repeat></list></p><p>c</p>
expect:
    shows: "＿ + 1, ＿ + 2 ⟦⟧ c"
    diagnostics:
        - { level: error, marks: $typo, code: doenet-e0104 }
```

```yaml case
name: a paragraph in a feedback or a table's cell that holds a reference that names nothing has a blank there, and the box follows the feedback or the table, with each iteration in a repeat
doenetML: |
    <feedback condition="true"><p>a <math>$typo1</math> b $typo2</p></feedback>
    <tabular><row><cell><p>d $typo3</p></cell><cell>e</cell></row></tabular>
    <p>c</p>
expect:
    shows: "a ＿ b ＿ ⟦⟧ ⟦⟧ d ＿ e ⟦⟧ c"
    diagnostics:
        - { level: error, marks: $typo1, code: doenet-e0104 }
        - { level: error, marks: $typo2, code: doenet-e0104 }
        - { level: error, marks: $typo3, code: doenet-e0104 }
steps:
    - do: load
      doenetML: <repeat for="1 2" valueName="v"><feedback condition="true"><p>$v $typo</p></feedback></repeat><p>c</p>
      expect:
          shows: "1 ＿ ⟦⟧ 2 ＿ ⟦⟧ c"
          diagnostics:
              - { level: error, marks: $typo, code: doenet-e0104 }
```

```yaml case
name: an answer whose feedback, written after it, holds a reference that names nothing works, with the box where the feedback is
doenetML: |
    <answer name="a"><mathInput name="mi"/><award name="aw">x</award></answer>
    <feedback condition="$aw"><p>good $typo</p></feedback>
    <p name="p">$a.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ 0"
    diagnostics: &e
        - { level: error, marks: $typo, code: doenet-e0104 }
steps:
    - { do: typeMath, name: mi, value: x, expect: { diagnostics: *e } }
    - { do: submit, name: a, expect: { shows: "[answer] good ＿ ⟦⟧ 1", diagnostics: *e } }
```

```yaml case
name: a reference with an index or a property into a tag in error is a blank and reports nothing more
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><p name="a">x</p><text name="t">a</text></setup><select name="s" extend="$a"/><foo name="f"/><point name="P" extend="$t"/>
    <p name="p">[$s[1].value] [$s[1]] [$f[1]] [$P[1]]</p>
expect:
    showsOf: [{ name: p, shows: "[＿] [＿] [＿] [＿]" }]
    diagnostics:
        - { level: error, marks: <select name="s" extend="$a"/> }
        - { level: error, marks: <foo name="f"/> }
        - { level: error, marks: <point name="P" extend="$t"/> }
```

```yaml case
name: a sort or a shuffle holding a math on a cycle shows a blank in its place, then the error box
doenetML: |
    <p name="p"><sort name="s"><math>1</math><math>$s[1]</math></sort></p><p name="q"><shuffle name="t"><math>$t[1]</math></shuffle></p><p name="r"><sort><math name="m">$m+1</math></sort></p>
expect:
    showsOf: [{ name: p, shows: "1, ＿ ⟦⟧" }, { name: q, shows: "＿ ⟦⟧" }, { name: r, shows: "＿ ⟦⟧" }]
    diagnostics: [{ level: error, marks: "$s[1]" }, { level: error, marks: "$t[1]" }, { level: error, marks: $m }]
expectedFailures:
    js:
        ref: "#5190"
        reason: "the math has no place in the list, only its error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
    cells:
        ref: "#5190"
        reason: "only the error box is shown, no item"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
```

```yaml case
name: a list operator or a matrix holding an input is made with a blank in its place, the box after it, and what reads it reads the rest
principle: REFERENCES-1.11
doenetML: |
    <p name="p1"><tally name="t"><mathInput/> 3</tally></p><p name="p2"><indexOf name="i" target="3"><mathInput/> 3 1</indexOf></p><p name="p3"><matrix name="M"><row><mathInput/> 2</row><row>3 4</row></matrix></p><p name="p4"><repeat for="$t" valueName="v"><math>$v</math></repeat>|<math>$i+1</math>|<list>$t 4</list></p><p name="p5"><math>$M+1</math></p>
expect:
    showsOf: [{ name: p1, shows: "1 ⟦⟧" }, { name: p2, shows: "2 ⟦⟧" }, { name: p3, shows: "\\begin{bmatrix} ＿ & 2 \\ 3 & 4 \\end{bmatrix} ⟦⟧" }, { name: p4, shows: "1|2+1|1, 4" }, { name: p5, shows: "\\begin{bmatrix} ＿ & 2 \\ 3 & 4 \\end{bmatrix} + 1" }]
    diagnostics:
        - { level: error, marks: '<mathInput/>', quotes: ["`<tally>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<indexOf>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<row>`"] }
expectedFailures:
    js:
        ref: "#2857, #4620"
        reason: "the tag is the error, with its other pieces as text, and what reads it is blank"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: p4 shows'
            - 'after the load: p5 shows'
            - 'after the load: unexpected warning doenet-w0203 at "$i"'
```

```yaml case
name: an index into, numItems of, or a tag made from a sort, a shuffle, a sortIndices or a list in error is a blank and reports nothing more
principle: [DIAGNOSTICS-2.5, DIAGNOSTICS-2.4]
doenetML: |
    <p name="p"><sort name="s"><number>3</number><text>a</text></sort>|<shuffle name="sh"><number>3</number><text>a</text></shuffle>|<sortIndices name="si"><number>3</number><text>a</text></sortIndices>|<list name="l"><math>1</math><text>a</text></list></p>
    <p name="q">$s[1] $s[3] $sh[1] $sh[3] $l[1]|$s.numItems $sh.numItems $si.numItems $l.numItems|<math>$sh.numItems</math>|<math>$si.numItems</math></p>
    <p name="r"><math extend="$s"/>|<math extend="$sh"/>|<math extend="$l"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "＿ ＿ ＿ ＿ ＿|＿ ＿ ＿ ＿|＿|＿" }, { name: r, shows: "＿|＿|＿" }]
    diagnostics:
        - { level: error, marks: <sort name="s"><number>3</number><text>a</text></sort> }
        - { level: error, marks: <shuffle name="sh"><number>3</number><text>a</text></shuffle> }
        - { level: error, marks: <sortIndices name="si"><number>3</number><text>a</text></sortIndices> }
        - { level: error, marks: <list name="l"><math>1</math><text>a</text></list> }
expectedFailures:
    cells:
        ref: "#5766"
        reason: "a math made from the sort, the shuffle or the list has an error of its own"
        fails:
            - "after the load: r shows"
            - 'after the load: unexpected error doenet-e0064 at "<math extend=\"$s\"/>"'
            - 'after the load: unexpected error doenet-e0064 at "<math extend=\"$sh\"/>"'
            - 'after the load: unexpected error doenet-e0064 at "<math extend=\"$l\"/>"'
```

```yaml case
name: a math in error in a setup is a blank where it is read, and a point or a vector in error drawn in a graph by a reference isn't drawn there
doenetML: |
    <setup><math name="m">1, 2</math><math name="n">3</math></setup><p name="p">$m $n</p>
    <p name="a"><point name="P">1, 2</point> <vector name="v">1, 2</vector></p><p name="q">$P</p><graph name="g">$P $v</graph>
expect:
    shows: "⟦⟧ ＿ 3 ⟦⟧ ⟦⟧ ＿ [graph:]"
    diagnostics:
        - { level: error, marks: '<math name="m">1, 2</math>' }
        - { level: error, marks: '<point name="P">1, 2</point>' }
        - { level: error, marks: '<vector name="v">1, 2</vector>' }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box for the math in the setup"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5833"
        reason: "the point and the vector are drawn as numbers"
        fails:
            - "after the load: shows"
```

### DIAGNOSTICS-2.6: the diagnostics are the same after a reload

**Rule.** A reload restores what the reader saw (SAVING-2.1), and that includes the diagnostics.

**Examples.**

| Written                                                                                                                          | Result                                                                                     |
| -------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| `<list name="l">1 2 3</list><mathInput name="i" prefill="1"/><p>$l[$i]</p>`, with `0` typed, then reloaded                       | info `w0104` at `$l[$i]`, before and after                                                 |
| `<mathInput name="s" prefill="1"/><sampleRandomNumbers type="gaussian" standardDeviation="$s"/>`, with `-1` typed, then reloaded | info `w0126` at the tag, before and after                                                  |
| `<booleanInput name="b"><label>Hide</label></booleanInput><textInput hide="$b"/>`, with `b` checked, then reloaded               | accessibility level 1 at `<textInput`, before and after (decided at load, DIAGNOSTICS-1.3) |
| `<textInput name="ti" prefill="my label"><label>$ti</label></textInput>`, cleared, then reloaded                                 | none, before and after (decided at load, DIAGNOSTICS-1.3)                                  |

**Related.** SAVING-2.1, DIAGNOSTICS-2.9, DIAGNOSTICS-1.3.

**Status.** Known violations: #2506 (a warning a component decides, shown and then hidden, isn't
reported after a reload with it hidden), #1499 (an index past the end of a repeat that shrank),
#3071 (a copy that made nothing can explain why with another info after a reload), #4285 (an
accessibility diagnostic decided at load is decided again at a reload, from what was saved).

**Cases.**

```yaml case
name: an info about an index from an input is the same after a reload
doenetML: <list name="l">1 2 3</list><mathInput name="i" prefill="1"/><p>$l[$i]</p>
expect: { shows: "1, 2, 3 [1] 1", diagnostics: [{ level: info, marks: "$l[$i]", code: doenet-w0104 }] }
steps:
    - do: typeMath
      name: i
      value: "0"
      expect:
          shows: 1, 2, 3 [0] ＿
    - do: reload
      expect:
          shows: 1, 2, 3 [0] ＿
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: no info at "$l[$i]"'
```

```yaml case
name: an info about a sampler an input made invalid is the same after a reload
doenetML: <mathInput name="s" prefill="1"/><sampleRandomNumbers type="gaussian" standardDeviation="$s"/>
expect: { diagnostics: [{ level: info, marks: '<sampleRandomNumbers type="gaussian" standardDeviation="$s"/>', code: doenet-w0126 }] }
steps:
    - do: typeMath
      name: s
      value: "-1"
      expect: {}
    - do: reload
      expect: {}
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: no info at "<sampleRandomNumbers type=\"gaussian\" standardDeviation=\"$s\"/>"'
```

```yaml case
name: an accessibility diagnostic decided at load is the same after the component is hidden and the page reloaded
doenetML: |
    <booleanInput name="b"><label>Hide</label></booleanInput>
    <textInput hide="$b"/>
expect:
    shows: "[false] []"
    accessibility:
        - { level: 1, marks: "<textInput", code: doenet-a0003 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true]"
          accessibility:
              - { level: 1, marks: "<textInput", code: doenet-a0003 }
    - do: reload
      expect:
          shows: "[true]"
          accessibility:
              - { level: 1, marks: "<textInput", code: doenet-a0003 }
expectedFailures:
    js:
        ref: "#4285"
        reason: "the reload decides it again with the input hidden, and reports none, as for one hidden at load (#4244)"
        fails:
            - 'after step 2 (reload): no accessibility level 1 at "<textInput"'
```

```yaml case
name: an accessibility diagnostic decided at load is the same after a label is cleared and the page reloaded
doenetML: <textInput name="ti" prefill="my label"><label>$ti</label></textInput>
expect:
    shows: "[my label]"
    accessibility: []
steps:
    - do: typeText
      name: ti
      value: ""
      expect:
          shows: "[]"
    - do: reload
      expect:
          shows: "[]"
          accessibility: []
expectedFailures:
    js:
        ref: "#4285"
        reason: "the reload decides it again from the saved value, a blank label, and reports one"
        fails:
            - 'after step 2 (reload): unexpected accessibility level 1 doenet-a0003 at "<textInput"'
```

---

## Which conditions are errors

### DIAGNOSTICS-2.7: a reference the DoenetML proves can never give anything is an error

**Rule.** A reference that, by the DoenetML alone, can never give anything is an error at the
reference, decided at load, bare or on a tag. That covers a name with no referent (a typo), an
ambiguous name, a property the component doesn't have, a literal index below 1 or past an end the
DoenetML fixes (a coordinate past the dimension of a point written in two, `$P.z`, `$P[3]` or
`$P.xs[3]`, INTERACTION-1.6; a list that is always empty has a fixed length, so any index into it is
past its end), an index into a group of several, a name or property after a collection, and a
name or index whose meaning depends on the branch shown (CHOICES-1.5). A tag made from such a
reference is made without it: a tag of one component shows `＿`, then the error box; a `<group>`
or `<list>` holds nothing, so only its error box shows, and a list's `numItems` is 0. A reference
that may give something as the document runs is missing instead, with an info or a warning
(DIAGNOSTICS-2.2): an index past the end of a list whose length can change, an index from an input,
a case or iteration not made yet.

**Examples.**

| Written                                                                                                                                                                  | Result                                                                                                                  |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------- |
| `<math name="mass">2</math><p>$mas</p>`                                                                                                                                  | `e0104` at `$mas`: "… Check its spelling, or give the component it should name that name."                              |
| `<section><math name="x">1</math></section><section><math name="x">2</math></section><p>$x</p>`                                                                          | `e0105` at `$x`: "more than one component has that name where it is written"                                            |
| `<math name="m">x</math><p>$m.foo</p>`                                                                                                                                   | `e0106` at `$m.foo`: "a `<math>` has no property `foo`"                                                                 |
| `<list name="l">1 2 3</list><p>$l[0]</p>`                                                                                                                                | `e0104` at `$l[0]`                                                                                                      |
| `<spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>a</cell></spreadsheet><p>$s.cellC1</p>`                                                                    | an error at `$s.cellC1`: an address past the edge of a grid whose size the DoenetML fixes                               |
| `<point name="P">(1,2)</point><updateValue name="pz" target="$P.xs[3]" newValue="7"/>`                                                                                   | an error at `$P.xs[3]`, an error box after the `<updateValue>`'s tag                                                    |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text>no</text></else></conditionalContent><p>$cc.x</p>` | `e0093` at `$cc.x`: "the `<else>` of `cc` has no `x`"                                                                   |
| the same, with `<text name="x">no</text>` in the `<else>`                                                                                                                | `e0094` at `$cc.x`: "`x` is a `<math>` in one case of `cc` and a `<text>` in another"                                   |
| `<math extend="$nothing"/><p>c</p>`                                                                                                                                      | the math is made without the reference and shows `＿`, then an error box, then `c`; `e0104` at `$nothing`               |
| `<p>[<list name="L" extend="$nothing"/>]</p><p>$L.numItems</p>`                                                                                                          | the list is made without the reference and holds nothing: shows `[`, an error box, `]`, then `0`; `e0104` at `$nothing` |
| `<mathInput name="n" prefill="2"/><repeatForSequence name="r" length="$n" valueName="v"><math>$v</math></repeatForSequence><p>$r[3]</p>`                                 | no error, since the length can change: shows `＿`, with an info at `$r[3]`, which stays once the index is no longer past the end, and one at `length="$n"`                     |

**Exceptions.**

- Wrong content inside a tag that is still made is not covered: an invalid child is a warning
  (`w0107`), and a reference to a value of the wrong type is an error by VALUES-1.4.
- Where the load can't tell, the reference stays a warning or an info: a false error is worse than
  a missed one.
- **A `<collect>`'s `from` may name what only some branches hold.** A collect gathers whatever is
  there, and gathering nothing while the case isn't shown is a state the document can be in: an
  info (DIAGNOSTICS-2.1), not an error.

**Why.** An error is for DoenetML that can't do anything reasonable as written. A reference that
can never give anything is such DoenetML, as much as one whose meaning changes with the branch
shown.

**Related.** DIAGNOSTICS-1.1, DIAGNOSTICS-2.1, VALUES-1.2, NAMES-1.2, NAMES-1.3, CHOICES-1.5, LISTS-1.3.

**Status.** Known violations: #5867 (the cells core: a property a math doesn't have is no error when its content is
on a cycle), #4113 (the JavaScript core: `target="$P.xs[3]"` of a point written in
two dimensions is an info when clicked), #3886 (it marks the error of a property a component doesn't
have, on a tag made from it, at the tag). #2674. `$P.z` of a point written in two dimensions is a
silent `＿`. An index into a group of several (`<group
name="g"><math>1</math><math>2</math></group><p>$g[1]</p>`) is warning `w0188`; a literal index past
a fixed end (`$l[5]` of a 3-entry list) is a silent `＿`; so are the other forms of an index or a
name after a property or collection. A tag of one component made from a reference in error (`<math
extend="$nothing"/>`) is an error box in place of the tag, not the tag as `＿` with its error box
after it, and a `<list>` made from `$nothing` has `numItems` `＿`, not 0. #3075 (the cells core: a
`<list>` made from a reference in error has `numItems` `＿`). #1499: an index past an end that can
change is a silent `＿`, with no info. #5057 (the cells core: `$vc.hide` and `$vc.hidden` of a
`<variantControl>` show `false`, with no error), #5295 (the cells core: a collect whose `from` only
one option holds is an error), #5378 (the cells core: an index into a math made from a text or a
coordinate that is one number is a silent `＿`). On the cells core an index into the categories of a
tally that is always empty is a silent `＿`.

**Cases.**

```yaml case
name: a typo is an error that says to check the spelling
doenetML: <math name="mass">2</math><p>$mas</p>
expect:
    diagnostics:
        - { level: error, marks: $mas, code: doenet-e0104 }
```

```yaml case
name: an ambiguous name is an error
doenetML: <section><math name="x">1</math></section><section><math name="x">2</math></section><p>$x</p>
expect:
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0105 }
```

```yaml case
name: a property the component doesn't have is an error
doenetML: <math name="m">x</math><p>$m.foo</p>
expect:
    diagnostics:
        - { level: error, marks: $m.foo, code: doenet-e0106 }
```

```yaml case
name: a name that starts with an underscore and that the component doesn't have is an error
principle: NAMES-1.3
doenetML: <point name="P">(2,3)</point><p name="p">$P._x|$P.x</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|2" }]
    diagnostics: [{ level: error, marks: $P._x }]
```

```yaml case
name: a name one branch lacks is an error
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text>no</text></else></conditionalContent><p>$cc.x</p>
expect:
    diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0093 }
```

```yaml case
name: a name whose type depends on the branch is an error
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">no</text></else></conditionalContent><p>$cc.x</p>
expect:
    diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
```

```yaml case
name: "a reference that names nothing on a tag: the tag is made with a blank, and its box follows it"
doenetML: <math extend="$nothing"/><p>c</p>
expect:
    shows: ＿ ⟦e0104⟧ c
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a box in place of the math, not the math as `＿` with its box after it"
        fails:
            - "after the load: shows"
```

```yaml case
name: a list made from a reference in error holds nothing, so only its error box shows, and its numItems is 0
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math></group></case><else><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></else></conditionalContent>
    <p name="p1">[<list name="L1" extend="$nothing"/>]</p><p name="n1">$L1.numItems</p>
    <p name="p2">[<list name="L2" extend="$cc.x"/>]</p><p name="n2">$L2.numItems</p>
expect:
    showsOf:
        - { name: p1, shows: "[⟦e0104⟧]" }
        - { name: n1, shows: "0" }
        - { name: p2, shows: "[⟦e0094⟧]" }
        - { name: n2, shows: "0" }
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
        - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "a list made from a name with no referent is missing, so its numItems is ＿, not 0; the error of the reference on the list is marked at the tag"
        fails:
            - "after the load: n1 shows"
            - 'after the load: no error at "$cc.x"'
            - 'after the load: unexpected error doenet-e0094 at "<list name=\"L2\" extend=\"$cc.x\"/>"'
```

```yaml case
name: an index past the end of a list whose length can change is an info, not an error
doenetML: <mathInput name="n" prefill="2"/><repeatForSequence name="r" length="$n" valueName="v"><math>$v</math></repeatForSequence><p>$r[3]</p>
expect:
    shows: "[2] 1, 2 ＿"
    diagnostics:
        - { level: info, marks: "$r[3]" }
        - { level: info, marks: 'length="$n"' }
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "no info: an index past an end that can change is silent; no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$r[3]"'
            - 'after the load: no info at "length=\"$n\""'
```

```yaml case
name: a literal index past an end the DoenetML fixes is an error
doenetML: <list name="l">1 2 3</list><p>$l[5]</p>
expect:
    diagnostics:
        - { level: error, marks: "$l[5]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a literal index past a fixed end is a silent `＿`"
        fails:
            - 'after the load: no error at "$l[5]"'
```

```yaml case
name: a list that is always empty has a fixed length, so an index into it, or into the categories of a tally of it, is an error
doenetML: |
    <setup><list name="l" type="math"/><tally name="t">$l</tally></setup><p name="p">$l[1]</p><p name="q">$t.categories[1]</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: "$l[1]" }
        - { level: error, marks: "$t.categories[1]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a literal index past a fixed end is a silent `＿`"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: no error at "$l[1]"'
            - 'after the load: no error at "$t.categories[1]"'
    cells:
        ref: "#3075"
        reason: "an index into the categories of an always empty tally is a silent `＿`"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$t.categories[1]"'
```

```yaml case
principle: NAMES-1.7
name: a list whose references are one entry each has an end the DoenetML fixes, so an index past it from inside the list is an error
doenetML: <list name="n" type="number">1 $n[1] $n[9]</list>
expect:
    diagnostics:
        - { level: error, marks: "$n[9]" }
    references:
        - { ref: $n.numItems, value: 3 }
        - { ref: "$n[2]", value: 1 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a literal index past a fixed end is a silent `＿`"
        fails:
            - 'after the load: no error at "$n[9]"'
```

```yaml case
name: an index into a group of several is an error
doenetML: <group name="g"><math>1</math><math>2</math></group><p>$g[1]</p>
expect:
    diagnostics:
        - { level: error, marks: "$g[1]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "warning `w0188`"
        fails:
            - 'after the load: no error at "$g[1]"'
            - 'after the load: unexpected warning doenet-w0188 at "$g[1]"'
```

```yaml case
name: a spreadsheet cell's address past the edge of a grid whose size the DoenetML fixes is an error
doenetML: |
    <spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>a</cell></spreadsheet>
    <p>$s.cellC1</p><p>$s.cellA3</p><p name="p">$s.cellA1.text $s.cellB2.text</p>
expect:
    showsOf:
        - { name: p, shows: a }
    diagnostics:
        - { level: error, marks: $s.cellC1 }
        - { level: error, marks: $s.cellA3 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an address past a fixed edge is a silent blank"
        fails:
            - 'after the load: no error at "$s.cellC1"'
            - 'after the load: no error at "$s.cellA3"'
```

```yaml case
name: a spreadsheet cell's address that may be past the edge of a grid whose size a value decides is an info at load, which stays
doenetML: |
    <mathInput name="n" prefill="2"/>
    <spreadsheet name="s" minNumRows="2" minNumColumns="$n"><cell>a</cell></spreadsheet>
    <p name="p">$s.cellC1</p>
expect:
    showsOf:
        - { name: p, shows: ＿ }
    diagnostics:
        - { level: info, marks: $s.cellC1 }
        - { level: info, marks: 'minNumColumns="$n"' }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "" }
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "no info: an address past an edge that can change is silent; no info at load where a reader could cause it"
        fails:
            - 'no info at "$s.cellC1"'
            - 'no info at "minNumColumns=\"$n\""'
```

```yaml case
principle: ACTIONS-1.6
name: a target naming nothing, or a property its component doesn't have, is an error at load, and the click changes nothing
doenetML: |
    <p name="p"><number name="n">1</number></p>
    <line name="l" through="(1,2) (3,4)"/>
    <repeat name="r" for="1 2" valueName="v"><number name="k">$v</number></repeat>
    <updateValue name="uv1" target="$n.invalid" newValue="5"/>
    <updateValue name="uv2" target="$l.points[1].bad" newValue="5"/>
    <updateValue name="uv3" target="$r[1].k.nope" newValue="5"/>
    <updateValue name="uv4" target="$nope" newValue="5"/>
    <updateValue name="freeClick" target="$n" newValue="$n+1"/>
expect:
    showsOf: [{ name: p, shows: "1" }]
    diagnostics:
        - { level: error, marks: $n.invalid }
        - { level: error, marks: "$l.points[1].bad" }
        - { level: error, marks: "$r[1].k.nope" }
        - { level: error, marks: $nope }
steps:
    - do: click
      name: uv1
      expect:
          showsOf: [{ name: p, shows: "1" }]
          diagnostics:
              - { level: error, marks: $n.invalid }
              - { level: error, marks: "$l.points[1].bad" }
              - { level: error, marks: "$r[1].k.nope" }
              - { level: error, marks: $nope }
    - do: click
      name: uv2
      expect:
          showsOf: [{ name: p, shows: "1" }]
          diagnostics:
              - { level: error, marks: $n.invalid }
              - { level: error, marks: "$l.points[1].bad" }
              - { level: error, marks: "$r[1].k.nope" }
              - { level: error, marks: $nope }
    - do: click
      name: uv3
      expect:
          showsOf: [{ name: p, shows: "1" }]
          references: [{ ref: "$r[1].k", value: 1 }]
          diagnostics:
              - { level: error, marks: $n.invalid }
              - { level: error, marks: "$l.points[1].bad" }
              - { level: error, marks: "$r[1].k.nope" }
              - { level: error, marks: $nope }
    - do: click
      name: freeClick
      expect:
          showsOf: [{ name: p, shows: "2" }]
          diagnostics:
              - { level: error, marks: $n.invalid }
              - { level: error, marks: "$l.points[1].bad" }
              - { level: error, marks: "$r[1].k.nope" }
              - { level: error, marks: $nope }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a property the component doesn't have is no error at load, but a warning at the click (w0044, w0043)"
        fails:
            - 'no error at "$n.invalid"'
            - 'no error at "$l.points[1].bad"'
            - 'no error at "$r[1].k.nope"'
            - "unexpected warning doenet-w0044"
            - "unexpected warning doenet-w0043"
```

```yaml case
name: a literal index past a dimension the DoenetML fixes is an error at the target's reference
doenetML: <point name="P">(1,2)</point><updateValue name="pz" target="$P.xs[3]" newValue="7"/><updateValue name="py" target="$P.xs[2]" newValue="7"/>
expect:
    shows: "(1,2) ⟦⟧"
    diagnostics:
        - { level: error, marks: "$P.xs[3]", quotes: ["$P.xs[3]"] }
steps:
    - do: click
      name: py
      expect:
          shows: "(1,7) ⟦⟧"
          diagnostics:
              - { level: error, marks: "$P.xs[3]", quotes: ["$P.xs[3]"] }
expectedFailures:
    js:
        ref: "#4113"
        reason: "no error at load: the click changes nothing, with an info (w0043)"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$P.xs[3]"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$P.xs[3]"'
```

```yaml case
name: a property the component doesn't have is an error on a tag, as it is bare
principle: REFERENCES-1.2
doenetML: <number name="n">3</number><p>$n.foo <number extend="$n.foo"/></p>
expect:
    {
        diagnostics:
            [{ level: error, marks: $n.foo }, { level: error, marks: $n.foo }],
    }
expectedFailures:
    js:
        ref: "#3886"
        reason: "on a tag, the error marks the tag, not the reference"
        fails:
            - 'after the load: no error at "$n.foo"'
            - 'after the load: unexpected error doenet-e0106 at "<number extend=\"$n.foo\"/>"'
```

```yaml case
principle: LISTS-2.3
name: a property an entry doesn't have is an error at load, as on the component written alone
doenetML: |
    <list name="g"><math>1</math><math>3</math></list><math name="w">3</math>
    <p>$g[2].xs|$g[2].Text|$g[2].nothing</p><p>$w.xs|$w.Text|$w.nothing</p>
expect:
    shows: "1, 3 3 ⟦e0106⟧|⟦e0106⟧|⟦e0106⟧ ⟦e0106⟧|⟦e0106⟧|⟦e0106⟧"
    diagnostics:
        - { level: error, marks: "$g[2].xs" }
        - { level: error, marks: "$g[2].Text" }
        - { level: error, marks: "$g[2].nothing" }
        - { level: error, marks: "$w.xs" }
        - { level: error, marks: "$w.Text" }
        - { level: error, marks: "$w.nothing" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "after an index, a warning (w0104) and a blank, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$g[2].xs"'
            - 'after the load: no error at "$g[2].Text"'
            - 'after the load: no error at "$g[2].nothing"'
            - 'after the load: unexpected warning doenet-w0104 at "$g[2].xs"'
            - 'after the load: unexpected warning doenet-w0104 at "$g[2].Text"'
            - 'after the load: unexpected warning doenet-w0104 at "$g[2].nothing"'
```

```yaml case
name: an index written as a letter names nothing in a list or a property, an error at each reference
doenetML: <graph><point name="P">(3,4)</point></graph><list name="l">1 2</list><p>$P.xs[x]</p><p>$l[x]</p><p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics:
        - { level: error, marks: "$P.xs[x]" }
        - { level: error, marks: "$l[x]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an info at a letter as an index after a property, not an error"
        fails:
            - 'after the load: no error at "$P.xs[x]"'
            - 'after the load: unexpected info doenet-i0018 at "$P.xs[x]"'
```

```yaml case
name: a binding to a written index past an end the DoenetML fixes is an error at the reference, and an entry in the input leaves the list as it was
principle: INTERACTION-1.1
doenetML: <p name="p"><list name="l" type="number">1 2 3</list></p> <mathInput name="mp" bindValueTo="$l[5]"/><mathInput name="mi" bindValueTo="$l[2]"/>
expect:
    showsOf: [{ name: p, shows: "1, 2, 3" }]
    diagnostics: &d [{ level: error, marks: "$l[5]" }]
steps:
    - {
          do: typeMath,
          name: mp,
          value: "7",
          expect: { showsOf: [{ name: p, shows: "1, 2, 3" }], diagnostics: *d },
      }
    - {
          do: typeMath,
          name: mi,
          value: "7",
          expect: { showsOf: [{ name: p, shows: "1, 7, 3" }], diagnostics: *d },
      }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a written index past a fixed end is silent"
        fails:
            - 'after the load: no error at "$l[5]"'
            - 'after step 1 (typeMath): no error at "$l[5]"'
            - 'after step 2 (typeMath): no error at "$l[5]"'
```

```yaml case
name: an index into a math, in a list, names nothing, an error at the reference and a blank entry
principle: NAMES-1.3
doenetML: <math name="x">1</math><p name="p"><list name="l">$x[3] 2</list></p><p name="q">$l.numItems $l[2]</p>
expect:
    showsOf:
        - { name: p, shows: "＿, 2 ⟦e0104⟧" }
        - { name: q, shows: "2 2" }
    diagnostics:
        - {
              level: error,
              marks: "$x[3]",
              quotes: ["$x[3]"],
              code: doenet-w0100,
          }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning (w0100), not an error, and no error box"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$x[3]" quoting ["$x[3]"]'
            - 'after the load: unexpected warning doenet-w0100 at "$x[3]"'
```

```yaml case
principle: [NAMES-1.3, DIAGNOSTICS-2.3]
name: "an index past the iterations or picks the DoenetML fixes is an error, in a repeat and through groups"
doenetML: |
    <select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select>
    <repeatForSequence from="1" to="3" indexName="i"><math>$s[$i].x</math></repeatForSequence>
expect:
    diagnostics:
        - { level: error, marks: "$s[$i].x", code: doenet-w0181 }
steps:
    - do: load
      doenetML: |
          <group name="g2"><repeat name="r" for="1 2" valueName="v"><text>$v</text><text>x</text></repeat></group><group name="g">$g2</group>
          <p name="p">[$g[3]] [$r[3]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧] [⟦⟧]" }
          diagnostics:
              - {
                    level: error,
                    marks: "$g[3]",
                    quotes: ["$g[3]", "<repeat>", "2 iterations"],
                    code: doenet-w0181,
                }
              - {
                    level: error,
                    marks: "$r[3]",
                    quotes: ["$r[3]", "<repeat>", "2 iterations"],
                    code: doenet-w0181,
                }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, or nothing, with a blank, where the DoenetML proves the reference names nothing: not an error"
        fails:
            - 'after the load: no error at "$s[$i].x"'
            - 'after the load: unexpected warning doenet-w0181 at "$s[$i].x": `$s[$i].x`: the `<select>` made only 2 picks.'
            - "after step 1 (load): p shows"
            - 'after step 1 (load): no error at "$g[3]" quoting ["$g[3]","<repeat>","2 iterations"]'
            - 'after step 1 (load): no error at "$r[3]" quoting ["$r[3]","<repeat>","2 iterations"]'
            - 'after step 1 (load): unexpected warning doenet-w0181 at "$g[3]": `$g[3]`: the `<repeat>` made only 2 iterations.'
            - 'after step 1 (load): unexpected warning doenet-w0181 at "$r[3]": `$r[3]`: the `<repeat>` made only 2 iterations.'
```

```yaml case
principle: [NAMES-1.3, DIAGNOSTICS-2.3]
name: "an index past the picks, iterations or items the DoenetML fixes is an error that says how many there are"
doenetML: |
    <select name="s" numToSelect="2"><option><math>a</math></option><option><math>b</math></option></select><p name="p">[$s[3]]</p>
expect:
    showsOf:
        - { name: p, shows: "[⟦⟧]" }
    diagnostics:
        - {
              level: error,
              marks: "$s[3]",
              quotes: ["$s[3]", "<select>", "2 picks"],
              code: doenet-w0181,
          }
steps:
    - do: load
      doenetML: |
          <repeatForSequence name="r" length="2" valueName="v"><math>$v</math><math>x</math></repeatForSequence><p name="p">[$r[3]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - {
                    level: error,
                    marks: "$r[3]",
                    quotes: ["$r[3]", "<repeatForSequence>", "2 iterations"],
                    code: doenet-w0181,
                }
    - do: load
      doenetML: |
          <repeatForSequence name="r" length="2" valueName="i"><repeatForSequence length="3" valueName="j"><math>$i+$j</math><math>x</math></repeatForSequence></repeatForSequence><p name="p">[$r[1][4]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - {
                    level: error,
                    marks: "$r[1][4]",
                    quotes: ["$r[1][4]", "<repeatForSequence>", "3 iterations"],
                    code: doenet-w0181,
                }
    - do: load
      doenetML: |
          <repeatForSequence name="r" length="0"><math>x</math><math>y</math></repeatForSequence><p name="p">[$r[1]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - {
                    level: error,
                    marks: "$r[1]",
                    quotes: ["$r[1]", "<repeatForSequence>", "no iterations"],
                    code: doenet-w0181,
                }
    - do: load
      doenetML: |
          <section name="sec"><p>a</p><p>b</p></section><collect name="c" from="$sec" componentType="p" /><p name="p">[$c[3]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - {
                    level: error,
                    marks: "$c[3]",
                    quotes: ["$c[3]", "<collect>", "2 items"],
                    code: doenet-w0181,
                }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, or nothing, with a blank, where the DoenetML proves the reference names nothing: not an error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$s[3]" quoting ["$s[3]","<select>","2 picks"]'
            - 'after the load: unexpected warning doenet-w0181 at "$s[3]": `$s[3]`: the `<select>` made only 2 picks.'
            - "after step 1 (load): p shows"
            - 'after step 1 (load): no error at "$r[3]" quoting ["$r[3]","<repeatForSequence>","2 iterations"]'
            - 'after step 1 (load): unexpected warning doenet-w0181 at "$r[3]": `$r[3]`: the `<repeatForSequence>` made only 2 iterations.'
            - "after step 2 (load): p shows"
            - 'after step 2 (load): no error at "$r[1][4]" quoting ["$r[1][4]","<repeatForSequence>","3 iterations"]'
            - 'after step 2 (load): unexpected warning doenet-w0181 at "$r[1][4]": `$r[1][4]`: the `<repeatForSequence>` made only 3 iterations.'
            - "after step 3 (load): p shows"
            - 'after step 3 (load): no error at "$r[1]" quoting ["$r[1]","<repeatForSequence>","no iterations"]'
            - 'after step 3 (load): unexpected warning doenet-w0181 at "$r[1]": `$r[1]`: the `<repeatForSequence>` made no iterations.'
            - "after step 4 (load): p shows"
            - 'after step 4 (load): no error at "$c[3]" quoting ["$c[3]","<collect>","2 items"]'
            - 'after step 4 (load): unexpected warning doenet-w0181 at "$c[3]": `$c[3]`: the `<collect>` has only 2 items.'
```

```yaml case
name: a graph made from a reference that names nothing is a blank with its box after it, whatever is written in it, and a name in it is missing
doenetML: <graph extend="$nothing"><point name="P">(1,2)</point></graph><p name="p">[<math extend="$P"/>]</p>
expect:
    shows: ＿ ⟦e0104⟧ [＿]
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the error box is alone, with no blank before it"
        fails:
            - 'after the load: shows'
```

```yaml case
name: an index into a line's points that names nothing, alone or with a name after it, and a point's property after the line's points or a list made from them, are errors, before and after the line is dragged
doenetML: |
    <graph><line name="l" through="(7,8) (9,10)"/></graph><setup><list name="pl" extend="$l.points"/></setup>
    <p name="p">$l.points[0][1]|$l.points[1][0]|$l.points[1][3]|$l.points[3][1]|$l.points[1].xs[3]|$l.points[1].xs[3].latex|$l.points[3].bad|$l.points[3].xs[1]|$l.points[1].bad.latex</p>
    <p name="q">$pl.coords|$pl.x|$pl.bad|$pl.xs[1]|$l.points.coords.latex|$l.points.x.latex|$l.points.bad.latex|$l.points.xs[1].latex</p>
    <p name="r">$l.points[1].x</p>
expect:
    showsOf: [{ name: r, shows: "7" }, { name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics: &errors
        - { level: error, marks: "$l.points[0][1]" }
        - { level: error, marks: "$l.points[1][0]" }
        - { level: error, marks: "$l.points[1][3]" }
        - { level: error, marks: "$l.points[3][1]" }
        - { level: error, marks: "$l.points[1].xs[3]" }
        - { level: error, marks: "$l.points[1].xs[3].latex" }
        - { level: error, marks: "$l.points[3].bad" }
        - { level: error, marks: "$l.points[3].xs[1]" }
        - { level: error, marks: "$l.points[1].bad.latex" }
        - { level: error, marks: "$pl.coords" }
        - { level: error, marks: "$pl.x" }
        - { level: error, marks: "$pl.bad" }
        - { level: error, marks: "$pl.xs[1]" }
        - { level: error, marks: "$l.points.coords.latex" }
        - { level: error, marks: "$l.points.x.latex" }
        - { level: error, marks: "$l.points.bad.latex" }
        - { level: error, marks: "$l.points.xs[1].latex" }
steps:
    - do: drag
      name: l
      to: [[9, 11], [11, 13]]
      expect:
          showsOf: [{ name: r, shows: "9" }, { name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
          diagnostics: *errors
expectedFailures:
    js:
        ref: "#2674, #2852"
        reason: "each is a blank with no box, and not an error but a warning, or nothing where an index is past the end; a name or an index right after the list made from the points is an error, with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no error at "$l.points[0][1]"'
            - 'after the load: no error at "$l.points[1][0]"'
            - 'after the load: no error at "$l.points[1][3]"'
            - 'after the load: no error at "$l.points[3][1]"'
            - 'after the load: no error at "$l.points[1].xs[3]"'
            - 'after the load: no error at "$l.points[1].xs[3].latex"'
            - 'after the load: no error at "$l.points[3].bad"'
            - 'after the load: no error at "$l.points[3].xs[1]"'
            - 'after the load: no error at "$l.points[1].bad.latex"'
            - 'after the load: no error at "$l.points.coords.latex"'
            - 'after the load: no error at "$l.points.x.latex"'
            - 'after the load: no error at "$l.points.bad.latex"'
            - 'after the load: no error at "$l.points.xs[1].latex"'
            - 'after the load: unexpected warning doenet-w0200 at "$l.points.coords.latex"'
            - 'after the load: unexpected warning doenet-w0200 at "$l.points.x.latex"'
            - 'after the load: unexpected warning doenet-w0200 at "$l.points.bad.latex"'
            - 'after the load: unexpected warning doenet-w0200 at "$l.points.xs[1].latex"'
            - 'after the load: unexpected warning doenet-w0104 at "$l.points[3].bad"'
            - 'after the load: unexpected warning doenet-w0104 at "$l.points[1].bad.latex"'
            - 'after the load: unexpected warning doenet-w0104 at "$l.points[0][1]"'
            - 'after the load: unexpected warning doenet-w0104 at "$l.points[1][0]"'
            - 'after step 1 (drag): p shows'
            - 'after step 1 (drag): q shows'
            - 'after step 1 (drag): no error at "$l.points[0][1]"'
            - 'after step 1 (drag): no error at "$l.points[1][0]"'
            - 'after step 1 (drag): no error at "$l.points[1][3]"'
            - 'after step 1 (drag): no error at "$l.points[3][1]"'
            - 'after step 1 (drag): no error at "$l.points[1].xs[3]"'
            - 'after step 1 (drag): no error at "$l.points[1].xs[3].latex"'
            - 'after step 1 (drag): no error at "$l.points[3].bad"'
            - 'after step 1 (drag): no error at "$l.points[3].xs[1]"'
            - 'after step 1 (drag): no error at "$l.points[1].bad.latex"'
            - 'after step 1 (drag): no error at "$l.points.coords.latex"'
            - 'after step 1 (drag): no error at "$l.points.x.latex"'
            - 'after step 1 (drag): no error at "$l.points.bad.latex"'
            - 'after step 1 (drag): no error at "$l.points.xs[1].latex"'
            - 'after step 1 (drag): unexpected warning doenet-w0200 at "$l.points.coords.latex"'
            - 'after step 1 (drag): unexpected warning doenet-w0200 at "$l.points.x.latex"'
            - 'after step 1 (drag): unexpected warning doenet-w0200 at "$l.points.bad.latex"'
            - 'after step 1 (drag): unexpected warning doenet-w0200 at "$l.points.xs[1].latex"'
            - 'after step 1 (drag): unexpected warning doenet-w0104 at "$l.points[3].bad"'
            - 'after step 1 (drag): unexpected warning doenet-w0104 at "$l.points[1].bad.latex"'
            - 'after step 1 (drag): unexpected warning doenet-w0104 at "$l.points[0][1]"'
            - 'after step 1 (drag): unexpected warning doenet-w0104 at "$l.points[1][0]"'
```

```yaml case
name: a tag made from an index into a line's points that names nothing, or from a name after one, is a blank and an error, and a list made from a point's property after the line's points is an error
doenetML: |
    <graph><line name="l" through="(1,2) (3,4)"/></graph>
    <p name="a"><number extend="$l.points[1].bad"/>|<number extend="$l.points[1].xs[3]"/>|<math extend="$l.points[3].coords"/>|<number extend="$l.points[3].x"/>|<number extend="$l.points[3].bad"/>|<number extend="$l.points[3].xs[1]"/>|<text extend="$l.points[1].bad.latex"/>|<text extend="$l.points[1].xs[3].latex"/>|<number extend="$l.points[0][1]"/>|<number extend="$l.points[1][0]"/>|<number extend="$l.points[1][3]"/>|<number extend="$l.points[3][1]"/></p>
    <p name="b"><list extend="$l.points.coords"/>|<list extend="$l.points.x"/>|<list extend="$l.points.bad"/>|<list extend="$l.points.xs[1]"/>|<list extend="$l.points.x.latex"/></p>
expect:
    showsOf: [{ name: a, shows: "＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧" }, { name: b, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: "$l.points[1].bad" }
        - { level: error, marks: "$l.points[1].xs[3]" }
        - { level: error, marks: "$l.points[3].coords" }
        - { level: error, marks: "$l.points[3].x" }
        - { level: error, marks: "$l.points[3].bad" }
        - { level: error, marks: "$l.points[3].xs[1]" }
        - { level: error, marks: "$l.points[1].bad.latex" }
        - { level: error, marks: "$l.points[1].xs[3].latex" }
        - { level: error, marks: "$l.points[0][1]" }
        - { level: error, marks: "$l.points[1][0]" }
        - { level: error, marks: "$l.points[1][3]" }
        - { level: error, marks: "$l.points[3][1]" }
        - { level: error, marks: "$l.points.coords" }
        - { level: error, marks: "$l.points.x" }
        - { level: error, marks: "$l.points.bad" }
        - { level: error, marks: "$l.points.xs[1]" }
        - { level: error, marks: "$l.points.x.latex" }
expectedFailures:
    js:
        ref: "#2674, #2852, #3235"
        reason: "each is a warning or an info at the tag, or silent, not an error, and a NaN, a blank, an empty text or an empty list with no box"
        fails:
            - 'after the load: a shows'
            - 'after the load: b shows'
            - 'after the load: no error at "$l.points[1].bad"'
            - 'after the load: no error at "$l.points[1].xs[3]"'
            - 'after the load: no error at "$l.points[3].coords"'
            - 'after the load: no error at "$l.points[3].x"'
            - 'after the load: no error at "$l.points[3].bad"'
            - 'after the load: no error at "$l.points[3].xs[1]"'
            - 'after the load: no error at "$l.points[1].bad.latex"'
            - 'after the load: no error at "$l.points[1].xs[3].latex"'
            - 'after the load: no error at "$l.points[0][1]"'
            - 'after the load: no error at "$l.points[1][0]"'
            - 'after the load: no error at "$l.points[1][3]"'
            - 'after the load: no error at "$l.points[3][1]"'
            - 'after the load: no error at "$l.points.coords"'
            - 'after the load: no error at "$l.points.x"'
            - 'after the load: no error at "$l.points.bad"'
            - 'after the load: no error at "$l.points.xs[1]"'
            - 'after the load: no error at "$l.points.x.latex"'
            - 'after the load: unexpected warning doenet-w0213 at "<list extend=\"$l.points.coords\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "<list extend=\"$l.points.x\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "<list extend=\"$l.points.bad\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "<list extend=\"$l.points.xs[1]\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "<list extend=\"$l.points.x.latex\"/>"'
            - 'after the load: unexpected warning doenet-w0200 at "<list extend=\"$l.points.coords\"/>"'
            - 'after the load: unexpected warning doenet-w0200 at "<list extend=\"$l.points.x\"/>"'
            - 'after the load: unexpected warning doenet-w0200 at "<list extend=\"$l.points.bad\"/>"'
            - 'after the load: unexpected warning doenet-w0200 at "<list extend=\"$l.points.xs[1]\"/>"'
            - 'after the load: unexpected warning doenet-w0200 at "<list extend=\"$l.points.x.latex\"/>"'
            - 'after the load: unexpected info doenet-i0054 at "<math extend=\"$l.points[3].coords\"/>"'
            - 'after the load: unexpected info doenet-i0054 at "<number extend=\"$l.points[3].x\"/>"'
            - 'after the load: unexpected warning doenet-w0104 at "<number extend=\"$l.points[3].bad\"/>"'
            - 'after the load: unexpected info doenet-i0054 at "<number extend=\"$l.points[3].xs[1]\"/>"'
            - 'after the load: unexpected warning doenet-w0104 at "<text extend=\"$l.points[1].bad.latex\"/>"'
            - 'after the load: unexpected warning doenet-w0104 at "<number extend=\"$l.points[0][1]\"/>"'
            - 'after the load: unexpected warning doenet-w0104 at "<number extend=\"$l.points[1][0]\"/>"'
            - 'after the load: unexpected info doenet-i0054 at "<number extend=\"$l.points[1][3]\"/>"'
            - 'after the load: unexpected info doenet-i0054 at "<number extend=\"$l.points[3][1]\"/>"'
```

```yaml case
name: a paragraph made from a property its source doesn't have is a blank with its box after it, whatever is written in it
doenetML: <p name="p">Hello</p><p extend="$p.badProp"> there</p>
expect:
    shows: Hello ＿ ⟦e0106⟧
    diagnostics:
        - { level: error, marks: $p.badProp, code: doenet-e0106 }
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "the error box is alone, with no blank before it, and the error marks the whole tag"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$p.badProp"'
            - 'after the load: unexpected error doenet-e0106 at "<p extend=\"$p.badProp\"> there</p>"'
```

```yaml case
name: a reference to a name two tags between index brackets share is an error at the reference, and both indices work
principle: [NAMES-1.3]
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup>
    <p name="a">$l[<number name="d">1</number>] $l[<number name="d">2</number>]</p>
    <p name="b">[$d]</p>
expect:
    showsOf:
        - { name: a, shows: "100 300" }
        - { name: b, shows: "[⟦⟧]" }
    diagnostics: [{ level: error, marks: "$d" }]
```

```yaml case
name: a number, an integer and an integer with commas made from a third coordinate of a point in two dimensions are blanks, each with its box
doenetML: |
    <graph><point name="P">(1,2)</point></graph>
    <p name="a"><integer extend="$P.xs[3]"/></p>
    <p name="b"><intComma extend="$P.xs[3]"/></p>
    <p name="c"><number extend="$P.xs[3]"/></p>
    <p name="d"><integer extend="$P.xs[2]"/> <intComma extend="$P.xs[2]"/></p>
expect:
    showsOf:
        - { name: a, shows: "＿ ⟦⟧" }
        - { name: b, shows: "＿ ⟦⟧" }
        - { name: c, shows: "＿ ⟦⟧" }
        - { name: d, shows: "2 2" }
    diagnostics:
        - { level: error, marks: "$P.xs[3]" }
        - { level: error, marks: "$P.xs[3]" }
        - { level: error, marks: "$P.xs[3]" }
expectedFailures:
    js:
        ref: "#2674, #3235"
        reason: "an info at the tag, not an error, and the tag is NaN or empty"
        fails:
            - 'after the load: a shows'
            - 'after the load: b shows'
            - 'after the load: c shows'
            - 'after the load: no error at "$P.xs[3]"'
            - 'after the load: unexpected info doenet-i0054 at "<integer extend=\"$P.xs[3]\"/>"'
            - 'after the load: unexpected info doenet-i0054 at "<intComma extend=\"$P.xs[3]\"/>"'
            - 'after the load: unexpected info doenet-i0054 at "<number extend=\"$P.xs[3]\"/>"'
```

```yaml case
name: an index that is itself past the end of a list or a point is an error at the index, and the entry it would pick is a blank
principle: [DIAGNOSTICS-2.4]
doenetML: |
    <setup><list name="l" type="number">10 20 30</list><list name="m" type="math">1 2</list></setup><graph><point name="P">(1,2)</point></graph>
    <p name="a">$l[$m[10]]</p>
    <p name="b">$l[$P.xs[3]]</p>
    <p name="c">$l[$P.xs[2]]</p>
expect:
    shows: "[graph] ＿ ⟦⟧ ＿ ⟦⟧ 20"
    diagnostics:
        - { level: error, marks: "$m[10]" }
        - { level: error, marks: "$P.xs[3]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or an info at the reference around it, not an error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$m[10]"'
            - 'after the load: no error at "$P.xs[3]"'
            - 'after the load: unexpected warning doenet-w0104 at "$l[$m[10]]"'
            - 'after the load: unexpected info doenet-w0104 at "$l[$P.xs[3]]"'
```

```yaml case
name: a text from a name two components have, or from a property a section doesn't have, is made with a blank, its box after it, and the error is at the reference
doenetML: |
    <group><text name="t">a</text><text name="t">b</text></group><section name="s"><title>A</title></section>
    <p name="p">[<text extend="$t"/>]</p><p name="q">[<text extend="$s.nothing"/>]</p>
expect: { showsOf: [{ name: p, shows: "[＿⟦⟧]" }, { name: q, shows: "[＿⟦⟧]" }], diagnostics: [{ level: error, marks: $t }, { level: error, marks: $s.nothing }] }
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "a box in place of each text, with no blank before it; the property's error is at the tag, not at the reference"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no error at "$s.nothing"'
            - 'after the load: unexpected error doenet-e0106 at "<text extend=\"$s.nothing\"/>"'
```

```yaml case
name: a text copied from what names nothing, with content of its own, shows the content, its box after it, and the error is at the reference
doenetML: |
    <p name="p">[<text copy="$nothing">x</text>]</p>
expect: { showsOf: [{ name: p, shows: "[x⟦⟧]" }], diagnostics: [{ level: error, marks: $nothing }] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a box in place of the text, not the text with its box after it"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a list from a property a number doesn't have holds nothing, so only its box shows, and the error is at the reference
principle: REFERENCES-2.2
doenetML: |
    <setup><number name="n">1</number></setup><p name="p">[<list extend="$n.nothing"/>]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: [{ level: error, marks: $n.nothing }] }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error is at the tag, not at the reference, and the list holds a blank, shown before the box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$n.nothing"'
            - 'after the load: unexpected error doenet-e0106 at "<list extend=\"$n.nothing\"/>"'
```

```yaml case
name: a reference to a variantControl or to one of its attributes gives nothing, so it is an error at the reference
doenetML: |
    <variantControl name="vc" numVariants="3"/>
    <p name="p">$vc.numVariants</p><p name="q">$vc.foo</p><p name="r">$vc</p><p><selectFromSequence to="1000"/></p>
expect:
    numVariants: 3
    showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: "⟦⟧" }, { name: r, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: $vc.numVariants, quotes: [$vc.numVariants] }
        - { level: error, marks: $vc.foo, quotes: [$vc.foo] }
        - { level: error, marks: $vc, quotes: [$vc] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the references give a warning and show a blank"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: r shows"
            - 'after the load: no error at "$vc.numVariants"'
            - 'after the load: no error at "$vc.foo"'
            - 'after the load: no error at "$vc"'
            - 'after the load: unexpected warning doenet-w0199 at "$vc.numVariants"'
            - 'after the load: unexpected warning doenet-w0199 at "$vc.foo"'
            - 'after the load: unexpected warning doenet-w0199 at "$vc"'
```

```yaml case
name: a tag made from an attribute of a variantControl is a blank with its box after it, and the error is at the reference
doenetML: <variantControl name="vc" numVariants="3"/><p name="p"><number extend="$vc.numVariants"/></p><p name="q"><text copy="$vc.seeds"/></p>
expect: { showsOf: [{ name: p, shows: "＿ ⟦⟧" }, { name: q, shows: "＿ ⟦⟧" }], diagnostics: [{ level: error, marks: $vc.numVariants, quotes: [$vc.numVariants] }, { level: error, marks: $vc.seeds, quotes: [$vc.seeds] }] }
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "the references give a warning, at the tags made from them, and the tags show NaN and nothing, with no box"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: no error at "$vc.numVariants"'
            - 'after the load: no error at "$vc.seeds"'
            - 'after the load: unexpected warning doenet-w0199 at "<number extend=\"$vc.numVariants\"/>"'
            - 'after the load: unexpected warning doenet-w0199 at "<text copy=\"$vc.seeds\"/>"'
```

```yaml case
name: a reference to hide or hidden of a variantControl is an error at the reference
doenetML: <variantControl name="vc" numVariants="3"/><p name="p">$vc.hide</p><p name="q">$vc.hidden</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: "⟦⟧" }]
    diagnostics: [{ level: error, marks: $vc.hide, quotes: [$vc.hide] }, { level: error, marks: $vc.hidden, quotes: [$vc.hidden] }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "the references give a warning and show a blank"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: no error at "$vc.hide"'
            - 'after the load: no error at "$vc.hidden"'
            - 'after the load: unexpected warning doenet-w0199 at "$vc.hide"'
            - 'after the load: unexpected warning doenet-w0199 at "$vc.hidden"'
```

```yaml case
name: a reference to a variantControl written where one can be is an error, and sets no variants
doenetML: <section><variantControl name="vc" numVariants="3"/></section><problem>$vc<p><selectFromSequence to="1000"/></p></problem>
expect: { numVariants: 100, diagnostics: [{ level: error, marks: $vc, quotes: [$vc] }] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the reference gives a warning"
        fails:
            - 'after the load: no error at "$vc"'
            - 'after the load: unexpected warning doenet-w0199 at "$vc"'
```

```yaml case
name: a function reference that names nothing, or a name two functions have, is an error that marks it whole, in a paragraph or a math, with parentheses around its name or an index in them, and quotes it without them
principle: [DIAGNOSTICS-2.3, DIAGNOSTICS-2.5]
doenetML: |
    <setup><group><function name="F">x</function><function name="F">x^2</function></group><number name="i">1</number></setup>
    <p name="p">[$$f(2)] [$$F(2)] [$$f(2, 3)]</p>
    <p name="q"><math>$$f(3)+1</math> <math>$f+1</math></p>
    <p name="r">[$$(f)(4)] [$$(F)(4)] [$(F)] [$$(F)((x), 3)]</p>
    <p name="s"><math>$$(f)(5)+1</math> [$$(f[$(i)])(2)]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }, { name: q, shows: "＿ + 1 ⟦⟧ ＿ + 1 ⟦⟧" }, { name: r, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }, { name: s, shows: "＿ + 1 ⟦⟧ [⟦⟧]" }]
    diagnostics:
        - { level: error, marks: $$f(2), quotes: [$$f(2)], code: doenet-e0104 }
        - { level: error, marks: $$F(2), quotes: [$$F(2)], code: doenet-e0105 }
        - { level: error, marks: "$$f(2, 3)", quotes: ["$$f(2, 3)"], code: doenet-e0104 }
        - { level: error, marks: $$f(3), quotes: [$$f(3)], code: doenet-e0104 }
        - { level: error, marks: $f, quotes: [$f], code: doenet-e0104 }
        - { level: error, marks: $$(f)(4), quotes: [$$f(4)], code: doenet-e0104 }
        - { level: error, marks: $$(F)(4), quotes: [$$F(4)], code: doenet-e0105 }
        - { level: error, marks: $(F), quotes: [$F], code: doenet-e0105 }
        - { level: error, marks: "$$(F)((x), 3)", quotes: ["$$F((x), 3)"], code: doenet-e0105 }
        - { level: error, marks: $$(f)(5), quotes: [$$f(5)], code: doenet-e0104 }
        - { level: error, marks: "$$(f[$(i)])(2)", quotes: ["$$f["], code: doenet-e0104 }
```

```yaml case
name: a property a math doesn't have, on a repeat's iteration, a group of one, a property's value or a repeat's value, is an error, as on the math itself
principle: PROPERTIES-1.3
doenetML: |
    <setup><repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat><group name="gp"><math>1</math></group><math name="m1">1</math></setup>
    <p>$rp[1].bogus</p>
    <p>$gp.bogus</p>
    <p>$m1.value.bogus</p>
    <repeat for="1" valueName="u"><p>$u.bogus</p></repeat>
expect:
    shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$rp[1].bogus" }
        - { level: error, marks: $gp.bogus }
        - { level: error, marks: $m1.value.bogus }
        - { level: error, marks: $u.bogus }
expectedFailures:
    js:
        ref: "#2674"
        reason: "each is a warning and a blank, not an error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$rp[1].bogus"'
            - 'after the load: no error at "$gp.bogus"'
            - 'after the load: no error at "$m1.value.bogus"'
            - 'after the load: no error at "$u.bogus"'
            - 'after the load: unexpected warning doenet-w0104 at "$rp[1].bogus"'
            - 'after the load: unexpected warning doenet-w0104 at "$gp.bogus"'
            - 'after the load: unexpected warning doenet-w0104 at "$m1.value.bogus"'
            - 'after the load: unexpected warning doenet-w0104 at "$u.bogus"'
```

```yaml case
name: a property a function doesn't have, called, is an error in its place, between the text around it
doenetML: |
    <setup><function name="f">t</function></setup><p>[$typo] [$$f.bogus(2)]</p>
expect:
    shows: "[⟦⟧] [⟦⟧]"
    diagnostics:
        - { level: error, marks: $typo, quotes: [$typo], code: doenet-e0104 }
        - { level: error, marks: $$f.bogus(2), quotes: [$$f.bogus(2)], code: doenet-e0106 }
```

```yaml case
name: an index below 1 written in parentheses, before a property or after a repeat, a property not there with an index after it, and a name nothing has with a path after it, are each one error that quotes the reference
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup><list name="l">1 2 3</list><number name="n">5</number><point name="P">(1,2)</point><repeatForSequence name="r" length="3"><text>a</text></repeatForSequence></setup>
    <p name="p">[$(l[0])] [$l[0].x] [$r[0]] [$n.bogus[1]] [$n.bogus[0]] [$P.bogus[0]] [$nothing.x[2]]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }]
    diagnostics:
        - { level: error, marks: "$(l[0])", quotes: ["$l[0]"] }
        - { level: error, marks: "$l[0].x", quotes: ["$l[0].x"] }
        - { level: error, marks: "$r[0]", quotes: ["$r[0]"] }
        - { level: error, marks: "$n.bogus[1]", quotes: ["$n.bogus[1]"] }
        - { level: error, marks: "$n.bogus[0]", quotes: ["$n.bogus[0]"] }
        - { level: error, marks: "$P.bogus[0]", quotes: ["$P.bogus[0]"] }
        - { level: error, marks: "$nothing.x[2]", quotes: ["$nothing.x[2]"] }
```

```yaml case
name: a tag made with extend or copy from an index below 1, or from a name two components have, is a blank with its box after it, an error at the reference
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><list name="l">1 2 3</list><group><text name="t">a</text><text name="t">b</text></group></setup>
    <p name="p">[<math extend="$l[0]"/>] [<math copy="$l[0]"/>] [<text extend="$t"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[＿⟦⟧] [＿⟦⟧] [＿⟦⟧]" }]
    diagnostics:
        - { level: error, marks: "$l[0]" }
        - { level: error, marks: "$l[0]" }
        - { level: error, marks: $t }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the box alone, without the blank"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a property not there after an index into a select's picks or a repeat, bare or on a tag, is an error at the reference, and one there is made
doenetML: |
    <setup><select name="s" numToSelect="2"><option><math>1</math></option><option><math>1</math></option></select><repeatForSequence name="r" length="2" valueName="v"><math>$v</math></repeatForSequence></setup>
    <p name="p">[$s[2].bogus] [<math extend="$r[1].bogus"/>] [<math extend="$r[2].value"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [＿⟦⟧] [2]" }]
    diagnostics: [{ level: error, marks: "$s[2].bogus" }, { level: error, marks: "$r[1].bogus" }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$s[2].bogus"'
            - 'after the load: no error at "$r[1].bogus"'
            - 'after the load: unexpected warning doenet-w0104 at "$s[2].bogus"'
            - 'after the load: unexpected warning doenet-w0104 at "<math extend=\"$r[1].bogus\"/>"'
```

```yaml case
name: a name that names nothing, in the index or in another attribute of a tag, is an error of its own there, beside an error at an index past an end the DoenetML fixes, or an info where an input leaves the tag missing
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><list name="l">1 2 3</list></setup><mathInput name="i" prefill="0"/>
    <p name="p">[<math extend="$l[$typo]"/>]</p><p name="q">[<math extend="$l[5]" displayDigits="$typo2"/>]</p><p name="r">[<math extend="$l[$i]" displayDigits="$typo3"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[＿⟦⟧]" }, { name: r, shows: "[＿⟦⟧]" }]
    diagnostics:
        - { level: info, marks: '<math extend="$l[$i]" displayDigits="$typo3"/>' }
        - { level: error, marks: $typo3 }
        - { level: error, marks: $typo }
        - { level: error, marks: "$l[5]" }
        - { level: error, marks: $typo2 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an index past an end the DoenetML fixes is an info at the tag"
        fails:
            - 'after the load: no error at "$l[5]"'
            - 'after the load: unexpected info doenet-i0054 at "<math extend=\"$l[5]\" displayDigits=\"$typo2\"/>"'
```

```yaml case
name: an updateValue on an index below 1 of a point's coordinates is an error at the reference, and a click changes nothing
principle: ACTIONS-1.4
doenetML: |
    <setup><point name="P">(1,2)</point></setup><p name="p">$P</p>
    <updateValue name="u" target="$P.xs[0]" newValue="9"/><updateValue name="free" target="$P.xs[2]" newValue="9"/>
expect: &e
    showsOf: [{ name: p, shows: "(1,2)" }]
    diagnostics: [{ level: error, marks: "$P.xs[0]" }]
steps:
    - { do: click, name: u, expect: *e }
    - { do: click, name: free, expect: { showsOf: [{ name: p, shows: "(1,9)" }], diagnostics: [{ level: error, marks: "$P.xs[0]" }] } }
expectedFailures:
    js:
        ref: "#2674"
        reason: "no error at load, and warnings at each click"
        fails:
            - 'after the load: no error at "$P.xs[0]"'
            - 'after step 1 (click): no error at "$P.xs[0]"'
            - 'after step 1 (click): unexpected warning doenet-w0104 at "<updateValue name=\"u\" target=\"$P.xs[0]\" newValue=\"9\"/>"'
            - 'after step 1 (click): unexpected warning doenet-w0044 at "<updateValue name=\"u\" target=\"$P.xs[0]\" newValue=\"9\"/>"'
            - 'after step 2 (click): no error at "$P.xs[0]"'
            - 'after step 2 (click): unexpected warning doenet-w0104 at "<updateValue name=\"u\" target=\"$P.xs[0]\" newValue=\"9\"/>"'
            - 'after step 2 (click): unexpected warning doenet-w0044 at "<updateValue name=\"u\" target=\"$P.xs[0]\" newValue=\"9\"/>"'
```

```yaml case
name: an index into a group of several that every case has is an error, whichever is shown, through a reload
principle: [CHOICES-1.5, LISTS-2.4]
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="x"><math>a</math><math>b</math><math>c</math></group></case><else><group name="x"><math>a</math><math>b</math></group></else></conditionalContent>
    <p name="p">[$cc.x[1]]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: '$cc.x[1]' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }] } }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an info, with a blank and no box"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 2 (reload): p shows'
            - 'no error at "$cc.x[1]"'
            - 'unexpected info doenet-w0188 at "$cc.x[1]"'
```

```yaml case
name: a text made from an index into a conditional that holds one text, in a case never shown, is a blank and an error at the reference
principle: NAMES-1.3
doenetML: |
    <conditionalContent name="cc" condition="false"><text>a</text></conditionalContent><p name="p">[<text extend="$cc[1]"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[＿ ⟦⟧]" }]
    diagnostics:
        - { level: error, marks: '$cc[1]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an info at the tag, which shows nothing"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$cc[1]"'
            - 'after the load: unexpected info doenet-i0054 at "<text extend=\"$cc[1]\"/>"'
```

```yaml case
name: a name that two components in an iteration have is an error at the reference that names it through the iteration, on a tag too
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><p><text name="z">$v</text><text name="z">$v</text></p></repeat><p name="p">$r[1].z|<text extend="$r[1].z"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|＿ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: '$r[1].z', quotes: ["$r[1].z"] }
        - { level: error, marks: '$r[1].z', quotes: ["$r[1].z"] }
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "a warning, at the tag on a tag, with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$r[1].z"'
            - 'after the load: unexpected warning doenet-w0105 at "$r[1].z"'
            - 'after the load: unexpected warning doenet-w0105 at "<text extend=\"$r[1].z\"/>"'
```

```yaml case
name: an index after a conditional that never shows its one paragraph is an error at the reference
doenetML: |
    <conditionalContent name="c" condition="false"><p>a</p></conditionalContent><p name="p">[$c[1]]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: '$c[1]', quotes: ["$c[1]"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$c[1]"'
            - 'after the load: unexpected warning doenet-w0104 at "$c[1]"'
```

```yaml case
name: an index into an empty group, or into a group that holds only one, is an error
doenetML: <group name="e"/><group name="f">$e</group><p>[$e[1]] [$f[1]]</p>
expect: { shows: "[⟦⟧] [⟦⟧]", diagnostics: [{ level: error, marks: "$e[1]" }, { level: error, marks: "$f[1]" }] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$e[1]"'
            - 'after the load: no error at "$f[1]"'
            - 'after the load: unexpected warning doenet-w0188 at "$e[1]"'
            - 'after the load: unexpected warning doenet-w0188 at "$f[1]"'
```

```yaml case
name: an index through a group of a group that holds a conditional is an info at load, which stays once a case is shown
principle: [DIAGNOSTICS-2.7, CHOICES-1.8]
doenetML: |
    <booleanInput name="b"/><conditionalContent name="c" hide><case condition="$b"><math>(1,2)</math></case></conditionalContent><group name="g" hide>$c</group><group name="h" hide>$g</group><p name="p">[$h[1]]</p>
expect: { showsOf: [{ name: p, shows: "[＿]" }], diagnostics: [{ level: info, marks: "$h[1]" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[1]" }], diagnostics: [{ level: info, marks: "$h[1]" }] } }
expectedFailures:
    js:
        ref: "#4675"
        reason: "a warning, which stays once the case is shown"
        fails:
            - 'no info at "$h[1]"'
            - 'unexpected warning doenet-w0104 at "$h[1]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$h[1]"'
```

```yaml case
name: a property a math doesn't have is a second error where only its content is on a cycle, and none where the math itself is
principle: [DIAGNOSTICS-2.7, DIAGNOSTICS-2.5]
doenetML: |
    <math name="a">$b</math><math name="b">$a</math><p>$a.bogus</p>
    <math name="c" extend="$d"/><math name="d" extend="$c"/><p>$c.bogus</p>
expect:
    diagnostics: [{ level: error, marks: $b }, { level: error, marks: $a }, { level: error, marks: $a.bogus }, { level: error, marks: $d }, { level: error, marks: $c }]
expectedFailures:
    js:
        ref: "#5233"
        reason: "the error of a cycle is at the tag, not at the reference"
        fails:
            - 'no error at "$d"'
            - 'no error at "$c"'
            - 'unexpected error doenet-e0005 at "<math name=\"c\"'
            - 'unexpected error doenet-e0005 at "<math name=\"d\"'
    cells:
        ref: "#5867"
        reason: "no error at the property"
        fails:
            - 'after the load: no error at "$a.bogus"'
```

```yaml case
principle: [DIAGNOSTICS-2.7, LISTS-2.3, LISTS-1.3]
name: an item's property after a collection, an index past its end, and an index into or numItems of an item that is one value are errors, for each kind of collection
doenetML: |
    <setup><list name="a">3 1</list><list name="n" type="number">3 1</list><list name="c" type="text">c a</list><sequence name="g" length="2"/><group name="G"><math>3</math><math>1</math></group><collect name="h" componentType="math" from="$G"/><sort name="i">3 1</sort><repeat name="j" for="3 1" valueName="v"><math>$v</math></repeat><point name="P" xs="3 1"/></setup>
    <p name="p">$a.text $n.text $c.text $g.text $h.text $i.text $j.text $P.xs.text</p><p name="q">$a[3] $n[3] $c[3] $g[3] $h[3] $i[3] $j[3] $P.xs[3]</p>
    <p name="r">$a[1][1] $n[1][1] $c[1][1] $g[1][1] $h[1][1] $i[1][1]</p><p name="s">$a[1].numItems $n[1].numItems $c[1].numItems $g[1].numItems $h[1].numItems $i[1].numItems</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }, { name: q, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }, { name: r, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }, { name: s, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: '$a.text' }
        - { level: error, marks: '$n.text' }
        - { level: error, marks: '$c.text' }
        - { level: error, marks: '$g.text' }
        - { level: error, marks: '$h.text' }
        - { level: error, marks: '$i.text' }
        - { level: error, marks: '$j.text' }
        - { level: error, marks: '$P.xs.text' }
        - { level: error, marks: '$a[3]' }
        - { level: error, marks: '$n[3]' }
        - { level: error, marks: '$c[3]' }
        - { level: error, marks: '$g[3]' }
        - { level: error, marks: '$h[3]' }
        - { level: error, marks: '$i[3]' }
        - { level: error, marks: '$j[3]' }
        - { level: error, marks: '$P.xs[3]' }
        - { level: error, marks: '$a[1][1]' }
        - { level: error, marks: '$n[1][1]' }
        - { level: error, marks: '$c[1][1]' }
        - { level: error, marks: '$g[1][1]' }
        - { level: error, marks: '$h[1][1]' }
        - { level: error, marks: '$i[1][1]' }
        - { level: error, marks: '$a[1].numItems' }
        - { level: error, marks: '$n[1].numItems' }
        - { level: error, marks: '$c[1].numItems' }
        - { level: error, marks: '$g[1].numItems' }
        - { level: error, marks: '$h[1].numItems' }
        - { level: error, marks: '$i[1].numItems' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "blanks, with warnings or nothing"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: r shows"
            - "after the load: s shows"
            - 'after the load: no error at "$g.text"'
            - 'after the load: no error at "$h.text"'
            - 'after the load: no error at "$i.text"'
            - 'after the load: no error at "$j.text"'
            - 'after the load: no error at "$P.xs.text"'
            - 'after the load: no error at "$a[3]"'
            - 'after the load: no error at "$n[3]"'
            - 'after the load: no error at "$c[3]"'
            - 'after the load: no error at "$g[3]"'
            - 'after the load: no error at "$h[3]"'
            - 'after the load: no error at "$i[3]"'
            - 'after the load: no error at "$j[3]"'
            - 'after the load: no error at "$P.xs[3]"'
            - 'after the load: no error at "$a[1][1]"'
            - 'after the load: no error at "$n[1][1]"'
            - 'after the load: no error at "$c[1][1]"'
            - 'after the load: no error at "$g[1][1]"'
            - 'after the load: no error at "$h[1][1]"'
            - 'after the load: no error at "$i[1][1]"'
            - 'after the load: no error at "$a[1].numItems"'
            - 'after the load: no error at "$n[1].numItems"'
            - 'after the load: no error at "$c[1].numItems"'
            - 'after the load: no error at "$g[1].numItems"'
            - 'after the load: no error at "$h[1].numItems"'
            - 'after the load: no error at "$i[1].numItems"'
            - 'after the load: unexpected warning doenet-w0200 at "$g.text"'
            - 'after the load: unexpected warning doenet-w0200 at "$h.text"'
            - 'after the load: unexpected warning doenet-w0200 at "$i.text"'
            - 'after the load: unexpected warning doenet-w0200 at "$j.text"'
            - 'after the load: unexpected warning doenet-w0200 at "$P.xs.text"'
            - 'after the load: unexpected warning doenet-w0181 at "$j[3]"'
            - 'after the load: unexpected warning doenet-w0104 at "$a[1].numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$n[1].numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$c[1].numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$g[1].numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$h[1].numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$i[1].numItems"'
            - 'after the load: unexpected warning doenet-w0100 at "$a[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$n[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$c[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$g[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$h[1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$i[1][1]"'
    cells:
        ref: "#2674"
        reason: "no error past the end of a point's xs, nor at an index into an entry of a sort"
        fails:
            - "after the load: q shows"
            - "after the load: r shows"
            - 'after the load: no error at "$P.xs[3]"'
            - 'after the load: no error at "$i[1][1]"'
```

### DIAGNOSTICS-2.8: an attribute that can't be honored is an error; one that is ignored is a warning

**Rule.**

- **An attribute the tag doesn't have** is error `e0004` at the attribute, whether the tag is
  written plainly or with `copy`, `copyWithState` or `extend`. The tag is made as if the attribute
  weren't written, and an error box follows it (DIAGNOSTICS-1.2). A `<module>`'s attribute it doesn't
  declare is the same.
- **An attribute value the DoenetML shows is invalid** (a keyword the attribute doesn't take, text
  where it reads a number or a boolean, a number out of its range, an array where a point goes, a
  name of something it can't use) is an error at the attribute, the same as an attribute the
  tag doesn't have: the tag is made as if it weren't written, and an error box follows it. One bad
  entry of a list attribute is an error at the attribute too; what the tag makes of the list is
  stated with the tag (ATTRIBUTES-1.1).
- **An attribute that takes one value, written empty**, is read as not written, with a warning at
  it (#3250). One that reads a number is written empty when it holds only spaces, as spaces around a
  number don't count (ATTRIBUTES-1.1); so is a boolean one, such as `isResponse=" "` (decided on
  #3250). So is one whose whole value is a reference to what holds nothing, such as an empty `<group>`
  (VALUES-1.7). One written with no value isn't empty: it is the boolean `true`, an error where the attribute
  gives `true` no meaning (ATTRIBUTES-1.1). An empty `name`, and an empty `for` on a repeat, are
  errors: a component's name and a repeat's items can't be nothing.
- **An attribute ignored in deference to another** is a warning at the ignored one: one that
  overspecifies (`w0007`, `w0202`), or one written twice (`w0201`). On a tag that doesn't exist,
  only the unknown tag is an error.
- **An attribute the tag has that does nothing as written** (a mode it doesn't apply to) is a
  warning saying which mode reads it (`w0217`), never silence.
- **An empty attribute read as a number, a math or a point** (`slope=""`) is read as not written,
  with a warning at it.
- **An attribute, or a value of one, that DoenetML still reads under an old name** (`minValue` for a
  `<selectPrimeNumbers>`'s `from`, `labelPosition="left"` for an input's `start`) is read as the new one,
  with a deprecation warning at it that says the new name. One that DoenetML still accepts but that
  no longer does anything (`modifyIndirectly`) is ignored, with a deprecation warning at it. One
  that DoenetML has dropped is an attribute the tag doesn't have.
- **An attribute an `extend` can't apply** follows REFERENCES-1.9.

**Examples.**

| Written                                                                                                                                                                                                                       | Result                                                                                                  |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| `<math foo="1">x</math>`                                                                                                                                                                                                      | shows `x`; `e0004` at `foo="1"`                                                                         |
| `<math name="m">x</math><math copy="$m" foo="1"/>`                                                                                                                                                                            | shows `x` twice; `e0004` at `foo="1"`                                                                   |
| `<module name="m"><moduleAttributes><math name="a">1</math></moduleAttributes><p>$a</p></module><module extend="$m" b="2"/>`                                                                                                  | the module is shown twice; `e0004` at `b="2"`                                                           |
| `<list type="banana">1 2</list>`                                                                                                                                                                                              | a list of maths, `1, 2`, typed from what it holds; `e0099` at `type="banana"`                           |
| `<vector tail="(1,2)" head="(3,4)" displacement="(1,1)"/>`                                                                                                                                                                    | shows `(1, 1)`; `w0007` at `head="(3,4)"`                                                               |
| `<sampleRandomNumbers type="uniform" mean="3"/>`                                                                                                                                                                              | `w0217` at `mean="3"`: "a `<sampleRandomNumbers>` reads it only when `type` is `gaussian` or `poisson`" |
| `<graph><line slope=""/></graph>`                                                                                                                                                                                             | the line written with no slope, the x-axis; warning at `slope=""`                                       |
| `<mathInput name="mi" prefill="x"/><textInput name="ti" prefill="t"/><answer name="a"><award><when><math extend="$mi" isResponse=" "/> = x and <text isResponse>$ti</text> = t</when></award></answer><p>$a.numResponses</p>` | shows `[x] [t] [answer] 1`: the math is no response; warning at `isResponse=" "`                        |

**Exceptions.** An empty `replacement` of a text `<substitute>` is an empty text, which deletes each
match, with no warning (`substitute.text`). A value of the right type that comes from a reference
that can change is judged as the document runs: while it is invalid, the attribute is read as not
written. That is an info at the attribute, at load, wherever a reader could make the value invalid
(DIAGNOSTICS-2.9): `<number displayDigits="$n">` with `n` from a math input is an info, not an
error. One of the wrong type (`hide="$n"` of a number) is an error at the reference, whatever its
value (VALUES-1.4). A selection's parameter that reads a number, and is given none, is an error, and
nothing is selected (CHOICES-2.5). A `credit` and a `condition` that can't be used are errors, but
aren't read as not written, which would give full credit, or show the case: `credit="abc"` is 0,
`credit="2"` is 1 (`answer.credit-formula`), and the case with `condition="1"` isn't shown. A
`<slider>` whose `step` is 0 or less because of a value stays at its `from` instead
(`slider.impossible`). A threshold of attraction that is blank because of a value attracts nothing
(INTERACTION-2.5).

**Why.** An attribute the tag doesn't have, or a value it can't read, can do nothing reasonable,
so it is an error: a misspelled keyword is the same mistake as a misspelled attribute, and as easy
to miss when the tag still works. Making the
tag without it keeps what can still be shown (DIAGNOSTICS-2.5).

**Related.** VALUES-1.4, DIAGNOSTICS-1.2, DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, REFERENCES-1.9, COPIES-1.9.

**Status.** Known violations: #3072 (an invalid value is error `e0099` only on `<list type>`; `<sort
type="banana">` is warning `w0145`, `<math simplify="banana">` and a sampler's or slider's `type`
are warning `i0048` at the whole tag, and `displayDigits="abc"` and `draggable="maybe"` are silent;
so are an alignment or a border a table tag doesn't take, read as the default and not as not
written), #2825 (no error box after a tag with an attribute in error), #4037 (`rowNum` and `colNum`
on a row or a cell of a `<tabular>` are ignored with no warning), #4169 (an empty `slope` or
`equation` of a `<line>` is read as a blank, with no warning), #4261 (a `<slider>`'s `step` of 0 or
less is no error), #4270 (one blank for now isn't read as not written), #4271 (the JavaScript core:
`from`, `to` and `step` on a `<slider>` holding numbers are ignored with no warning), #4229 (a style
attribute written empty on an object, or `styleNumber=""`, is read as no value or `NaN`, with no
warning), #4483 (`isResponse=" "` is read as false, with no warning), #4615 (and so is
`convertBoolean=""`), #5055 (the JavaScript core: an empty `numVariants` of a `<variantControl>` is
an error, not a warning), #5104 (the JavaScript core: `displayDigits=""` has no warning, and isn't
read as not written), #5100 (nor have `withReplacement=""` and `hide=""` a warning), #5234 (both
cores: more values that are errors now are a warning, or silent), #5253 (the cells core: an
attribute written twice on an unknown tag gives a warning beside the tag's error), #5400, #5401
(both cores: an empty number parameter of a selection is an error, and the error of one that is no
number is at the whole tag, on the cells core for some), #5226 (the JavaScript core: an entry of a
selection's `exclude` that is no number is ignored with no error), #5292 (the cells core:
`simplifyOnCompare` or `expandOnCompare` on a `<boolean>` without `symbolicEquality` has no
warning), #5293 (the cells core: a `type` that names no distribution refuses the sampler), #5344
(the cells core: a second `name` on a `<division>` whose `type` names no division gives a warning
beside the tag's error), #5898 (both cores: some attributes dropped from a tag, such as
`assumptions` from `<sum>`, are accepted with no message).

**Cases.**

```yaml case
name: an attribute a copy's tag doesn't have is an error at it
doenetML: <math name="m">x</math><math copy="$m" foo="1"/>
expect:
    shows: x x ⟦e0004⟧
    diagnostics:
        - { level: error, marks: foo="1", code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: an attribute a module doesn't declare is an error at it
doenetML: <module name="m"><moduleAttributes><math name="a">1</math></moduleAttributes><p>$a</p></module><module extend="$m" b="2"/>
expect:
    shows: 1 1 ⟦e0004⟧
    diagnostics:
        - { level: error, marks: b="2", code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: a keyword the attribute doesn't take is an error at it; the tag is made without it
doenetML: <list type="banana">1 2</list>
expect:
    shows: 1, 2 ⟦e0099⟧
    diagnostics:
        - { level: error, marks: type="banana", code: doenet-e0099 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: an attribute that does nothing in the tag's mode is a warning saying which mode reads it
doenetML: <sampleRandomNumbers type="uniform" mean="3"/>
expect:
    diagnostics:
        - { level: warning, marks: mean="3", code: doenet-w0217 }
```

```yaml case
name: a mixture's parameter on a gaussian, and a gaussian's on a mixture, do nothing, with a warning
doenetML: |
    <sampleRandomNumbers name="g" type="gaussian" mean="3" standardDeviations="2" numSamples="2"/>
    <sampleRandomNumbers name="m" type="normalMixture" means="0 10" standardDeviation="7" numSamples="2"/>
expect:
    shows: "«a» «b»"
    references:
        - { ref: $g.mean, value: 3 }
        - { ref: $g.variance, value: 1 }
        - { ref: $m.mean, value: 5 }
        - { ref: $m.variance, value: 26 }
    diagnostics:
        - { level: warning, marks: standardDeviations="2", code: doenet-w0217 }
        - { level: warning, marks: standardDeviation="7", code: doenet-w0217 }
```

```yaml case
name: an invalid keyword is an error at the attribute; the tag is made without it, a box after it
doenetML: <math simplify="banana">x+x</math>
expect:
    shows: x + x ⟦⟧
    diagnostics:
        - { level: error, marks: simplify="banana" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "info `i0048` at the whole tag"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "simplify=\"banana\""'
            - 'after the load: unexpected info doenet-i0048 at "<math simplify=\"banana\">x+x</math>"'
```

```yaml case
name: an empty attribute read as a math is as if not written, with a warning at it
doenetML: |
    <graph>
      <line name="l" slope=""/>
      <line name="m" equation=""/>
    </graph>
expect:
    shows: "[graph: line, line]"
    renders:
        l: { points: [[1, 0], [0, 0]] }
        m: { points: [[1, 0], [0, 0]] }
    references:
        - { ref: $l.slope, value: 0 }
        - { ref: $m.slope, value: 0 }
    diagnostics:
        - { level: warning, marks: 'slope=""' }
        - { level: warning, marks: 'equation=""' }
expectedFailures:
    js:
        ref: "#4169"
        reason: "an empty slope or equation is read as a blank, with no warning: the line isn't drawn"
        fails:
            - "after the load: renders l: points"
            - "after the load: renders m: points"
            - "after the load: $l.slope is"
            - "after the load: $m.slope is"
            - 'after the load: no warning at "slope=\"\""'
            - 'after the load: no warning at "equation=\"\""'
```

```yaml case
name: on an object, an opacity outside 0 to 1, or a negative width or size, is an error; the style's own is drawn
doenetML: |
    <graph>
      <point name="P" styleNumber="2" markerSize="-3">(1,2)</point>
      <line name="l" styleNumber="2" lineWidth="-1" through="(0,0) (1,1)"/>
      <circle name="c" filled fillOpacity="1.5" center="(0,0)" radius="1"/>
      <polygon name="g" filled fillOpacity="-0.5" vertices="(0,0) (3,0) (1,2)"/>
      <point name="Q" styleNumber="2" markerSize="0">(3,4)</point>
      <line name="m" lineWidth="0" through="(0,1) (1,2)"/>
      <circle name="d" filled fillOpacity="1" center="(4,0)" radius="1"/>
    </graph>
expect:
    renders:
        P: { style: { markerColor: "#D4042D", markerSize: 5 } }
        l: { style: { lineColor: "#D4042D", lineWidth: 2 } }
        c: { style: { fillOpacity: 0.3 } }
        g: { style: { fillOpacity: 0.3 } }
        Q: { style: { markerSize: 0 } }
        m: { style: { lineWidth: 0 } }
        d: { style: { fillOpacity: 1 } }
    diagnostics:
        - { level: error, marks: markerSize="-3" }
        - { level: error, marks: lineWidth="-1" }
        - { level: error, marks: fillOpacity="1.5" }
        - { level: error, marks: fillOpacity="-0.5" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent: the values are drawn as written"
        fails:
            - "after the load: renders P: style.markerSize"
            - "after the load: renders l: style.lineWidth"
            - "after the load: renders c: style.fillOpacity"
            - "after the load: renders g: style.fillOpacity"
            - 'after the load: no error at "markerSize=\"-3\""'
            - 'after the load: no error at "lineWidth=\"-1\""'
            - 'after the load: no error at "fillOpacity=\"1.5\""'
            - 'after the load: no error at "fillOpacity=\"-0.5\""'
```

```yaml case
name: on an object, a style keyword or a number it can't read is an error; the style's own is drawn
doenetML: |
    <graph>
      <point name="P" styleNumber="2" markerStyle="blob" markerSize="big">(1,2)</point>
      <line name="l" lineStyle="wavy" lineWidth="thick" through="(0,0) (1,1)"/>
      <circle name="c" filled fillOpacity="half" center="(0,0)" radius="1"/>
      <point name="Q" markerFilled="maybe">(3,4)</point>
      <point name="R" styleNumber="2" markerStyle="diamond" markerSize="8">(5,6)</point>
      <line name="n" lineStyle="dashed" lineWidth="1" through="(0,2) (1,3)"/>
      <circle name="e" filled fillOpacity="0.5" center="(4,0)" radius="1"/>
      <point name="S" markerFilled="false">(7,8)</point>
    </graph>
expect:
    renders:
        P: { style: { markerStyle: square, markerSize: 5 } }
        l: { style: { lineStyle: solid, lineWidth: 4 } }
        c: { style: { fillOpacity: 0.3 } }
        Q: { style: { filled: true } }
        R: { style: { markerStyle: diamond, markerSize: 8 } }
        n: { style: { lineStyle: dashed, lineWidth: 1 } }
        e: { style: { fillOpacity: 0.5 } }
        S: { style: { filled: false } }
    diagnostics:
        - { level: error, marks: markerStyle="blob" }
        - { level: error, marks: markerSize="big" }
        - { level: error, marks: lineStyle="wavy" }
        - { level: error, marks: lineWidth="thick" }
        - { level: error, marks: fillOpacity="half" }
        - { level: error, marks: markerFilled="maybe" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent: the shape blob, sizes of null and an open marker are drawn"
        fails:
            - "after the load: renders P: style.markerStyle"
            - "after the load: renders P: style.markerSize"
            - "after the load: renders l: style.lineWidth"
            - "after the load: renders c: style.fillOpacity"
            - "after the load: renders Q: style.filled"
            - 'after the load: no error at "markerStyle=\"blob\""'
            - 'after the load: no error at "markerSize=\"big\""'
            - 'after the load: no error at "lineStyle=\"wavy\""'
            - 'after the load: no error at "lineWidth=\"thick\""'
            - 'after the load: no error at "fillOpacity=\"half\""'
            - 'after the load: no error at "markerFilled=\"maybe\""'
```

```yaml case
name: on an object, a style attribute written empty is read as not written, with a warning
doenetML: |
    <graph>
      <point name="P" styleNumber="2" markerStyle="" markerSize="">(1,2)</point>
      <line name="l" lineStyle="" lineWidth="" through="(0,0) (1,1)"/>
      <circle name="c" filled fillOpacity="" center="(0,0)" radius="1"/>
      <point name="R" styleNumber="2" markerStyle="diamond" markerSize="8">(5,6)</point>
      <line name="n" lineStyle="dashed" lineWidth="1" through="(0,2) (1,3)"/>
      <circle name="e" filled fillOpacity="0.5" center="(4,0)" radius="1"/>
    </graph>
expect:
    renders:
        P:
            {
                style:
                    {
                        markerColor: "#D4042D",
                        markerStyle: square,
                        markerSize: 5,
                    },
            }
        l: { style: { lineStyle: solid, lineWidth: 4 } }
        c: { style: { fillOpacity: 0.3 } }
        R: { style: { markerStyle: diamond, markerSize: 8 } }
        n: { style: { lineStyle: dashed, lineWidth: 1 } }
        e: { style: { fillOpacity: 0.5 } }
    diagnostics:
        - { level: warning, marks: markerStyle="" }
        - { level: warning, marks: markerSize="" }
        - { level: warning, marks: lineStyle="" }
        - { level: warning, marks: lineWidth="" }
        - { level: warning, marks: fillOpacity="" }
expectedFailures:
    js:
        ref: "#4229"
        reason: "silent: an empty shape and sizes of null are drawn"
        fails:
            - "after the load: renders P: style.markerStyle"
            - "after the load: renders P: style.markerSize"
            - "after the load: renders l: style.lineWidth"
            - "after the load: renders c: style.fillOpacity"
            - 'after the load: no warning at "markerStyle=\"\""'
            - 'after the load: no warning at "markerSize=\"\""'
            - 'after the load: no warning at "lineStyle=\"\""'
            - 'after the load: no warning at "lineWidth=\"\""'
            - 'after the load: no warning at "fillOpacity=\"\""'
```

```yaml case
name: a style value from an input is read as not written while it is invalid, with an info at load
doenetML: |
    <mathInput name="s" prefill="8"/><textInput name="k" prefill="diamond"/>
    <graph><point name="P" markerSize="$s" markerStyle="$k">(1,2)</point></graph>
expect:
    renders:
        P: { style: { markerSize: 8, markerStyle: diamond } }
    diagnostics:
        - { level: info, marks: markerSize="$s" }
        - { level: info, marks: markerStyle="$k" }
steps:
    - do: typeMath
      name: s
      value: "-3"
      expect:
          renders:
              P: { style: { markerSize: 5, markerStyle: diamond } }
    - do: typeText
      name: k
      value: blob
      expect:
          renders:
              P: { style: { markerSize: 5, markerStyle: circle } }
    - do: typeMath
      name: s
      value: "4"
      expect:
          renders:
              P: { style: { markerSize: 4, markerStyle: circle } }
expectedFailures:
    js:
        ref: "#3072, #3949"
        reason: "silent: the invalid size and shape are drawn; no info at load where a reader could cause it"
        fails:
            - 'after step 1 (typeMath): renders P: style.markerSize'
            - 'after step 2 (typeText): renders P: style.markerSize'
            - 'after step 2 (typeText): renders P: style.markerStyle'
            - 'after step 3 (typeMath): renders P: style.markerStyle'
            - 'no info at "markerSize=\"$s\""'
            - 'no info at "markerStyle=\"$k\""'
```

```yaml case
principle: INHERITANCE-1.5
name: a styleNumber written empty is read as not written, with a warning
doenetML: |
    <graph><point name="P" styleNumber="">(1,2)</point></graph>
    <graph styleNumber="2"><point name="Q" styleNumber="">(1,2)</point></graph>
    <p styleNumber="3"><text name="t" styleNumber="">a</text></p>
expect:
    renders:
        P: { style: { markerColor: "#1f5dff" } }
        Q: { style: { markerColor: "#D4042D" } }
    references:
        - { ref: $P.styleNumber, value: 1 }
        - { ref: $Q.styleNumber, value: 2 }
        - { ref: $t.styleNumber, value: 3 }
    diagnostics:
        - { level: warning, marks: styleNumber="" }
        - { level: warning, marks: styleNumber="" }
        - { level: warning, marks: styleNumber="" }
expectedFailures:
    js:
        ref: "#4229"
        reason: 'styleNumber="" is NaN, with no warning: the point is drawn in style 1'
        fails:
            - "after the load: renders Q: style.markerColor"
            - "after the load: $P.styleNumber is"
            - "after the load: $Q.styleNumber is"
            - "after the load: $t.styleNumber is"
            - 'after the load: no warning at "styleNumber=\"\""'
```

```yaml case
principle: ATTRIBUTES-1.1
name: an attribute holding only a space is written empty, read as not written, with a warning
doenetML: |
    <mathInput name="mi" prefill="x"/> <textInput name="ti" prefill="t"/>
    <answer name="a"><award><when><math extend="$mi" isResponse=" "/> = x and <text isResponse>$ti</text> = t</when></award></answer>
    <answer name="b"><award><when><math extend="$mi" isResponse/> = x and <text isResponse>$ti</text> = t</when></award></answer>
    <p>$a.numResponses $b.numResponses</p>
expect:
    shows: "[x] [t] [answer] [answer] 1 2"
    diagnostics:
        - { level: warning, marks: 'isResponse=" "' }
expectedFailures:
    js:
        ref: "#4483"
        reason: 'isResponse=" " is read as false, with no warning'
        fails:
            - 'after the load: no warning at "isResponse=\" \""'
```

```yaml case
principle: [ATTRIBUTES-1.1, VALUES-1.4]
name: a convertBoolean written empty, on a number or on a copy, is read as not written, with a warning
doenetML: |
    <setup><boolean name="b">true</boolean><number name="k" convertBoolean/></setup>
    <p name="p"><number convertBoolean="">$b</number>|<number copy="$k" convertBoolean="">$b</number>|<number convertBoolean>$b</number></p>
expect:
    showsOf: [{ name: p, shows: "＿ ⟦⟧|1|1" }]
    diagnostics:
        [
            { level: warning, marks: 'convertBoolean=""' },
            { level: warning, marks: 'convertBoolean=""' },
            { level: error, marks: $b },
        ]
expectedFailures:
    js:
        ref: "#3311, #4615, #3210"
        reason: "a warning, with no error box; convertBoolean=\"\" is read as false, with no warning, and a number of a blank is NaN"
        fails:
            - 'after the load: p shows'
            - 'no warning at "convertBoolean=\"\""'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
principle: INHERITANCE-1.5
name: a styleNumber that isn't a number is an error, read as not written
doenetML: |
    <graph><point name="P" styleNumber="two">(1,2)</point></graph>
    <graph styleNumber="2"><point name="Q" styleNumber="two">(1,2)</point></graph>
    <p styleNumber="3"><text name="t" styleNumber="two">a</text></p>
expect:
    renders:
        P: { style: { markerColor: "#1f5dff" } }
        Q: { style: { markerColor: "#D4042D" } }
    references:
        - { ref: $P.styleNumber, value: 1 }
        - { ref: $Q.styleNumber, value: 2 }
        - { ref: $t.styleNumber, value: 3 }
    diagnostics:
        - { level: error, marks: styleNumber="two" }
        - { level: error, marks: styleNumber="two" }
        - { level: error, marks: styleNumber="two" }
expectedFailures:
    js:
        ref: "#3072"
        reason: 'styleNumber="two" is NaN, with no error: the point is drawn in style 1'
        fails:
            - "after the load: renders Q: style.markerColor"
            - "after the load: $P.styleNumber is"
            - "after the load: $Q.styleNumber is"
            - "after the load: $t.styleNumber is"
            - 'after the load: no error at "styleNumber=\"two\""'
```

```yaml case
name: renameTo on a section or a problem is an error at the attribute
doenetML: <section renameTo="L"><p>a</p></section><problem renameTo="L"><p>b</p></problem>
expect:
    diagnostics:
        - { level: error, marks: renameTo="L" }
        - { level: error, marks: renameTo="L" }
```

```yaml case
principle: LISTS-2.8
name: an attribute a list's type doesn't take is an error at it, and the list is made without it, a box after it
doenetML: |
    <p name="p1"><list name="l1" type="text" displayDigits="3">red green</list></p>
    <p name="p2"><list name="l2" type="number" splitSymbols="false">1/4 2</list></p>
    <p name="p3"><list name="l3" draggable>1 2</list></p>
    <p name="p4"><list displayDigits="3">1 2</list></p>
    <p name="r">$l1 | $l2 | $l3</p>
expect:
    showsOf:
        - { name: p1, shows: "red, green ⟦e0004⟧" }
        - { name: p2, shows: "0.25, 2 ⟦e0004⟧" }
        - { name: p3, shows: "1, 2 ⟦e0004⟧" }
        - { name: p4, shows: "1, 2" }
        - { name: r, shows: "red, green | 0.25, 2 | 1, 2" }
    diagnostics:
        - { level: error, marks: displayDigits="3", code: doenet-e0004 }
        - { level: error, marks: splitSymbols="false", code: doenet-e0004 }
        - { level: error, marks: draggable, code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attributes' errors show no box"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - "after the load: p3 shows"
```

```yaml case
name: asList on a cascade in a problems is ignored with a deprecation warning, and its problems are numbered among the list's
principle: problem.number
doenetML: <problems><cascade asList="false"><problem name="a"><p>a</p></problem><problem name="b"><p>b</p></problem></cascade><problem name="d"><p>d</p></problem></problems><p name="n">$a.sectionNumber $b.sectionNumber $d.sectionNumber</p>
expect:
    showsOf: [{ name: n, shows: "1 2 3" }]
    diagnostics:
        - { level: warning, marks: 'asList="false"' }
```

```yaml case
name: a select's type that names no type is an error at it, also when its options are written
doenetML: |
    <p name="p"><select type="banana"><option><math>x+x</math></option></select></p>
expect:
    {
        showsOf: [{ name: p, shows: "x + x ⟦⟧" }],
        diagnostics: [{ level: error, marks: type="banana" }],
    }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the type is ignored with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "type=\"banana\""'
```

```yaml case
name: a type a repeatForSequence doesn't take is an error at the attribute, and its values are numbers, as with no type
principle: [TYPES-2.5, ATTRIBUTES-1.1]
doenetML: <p name="p"><repeatForSequence from="1" to="2" type="text" valueName="v"><math>$v+x</math></repeatForSequence></p>
expect:
    showsOf: [{ name: p, shows: "1+x, 2+x ⟦⟧" }]
    diagnostics: [{ level: error, marks: type="text" }]
expectedFailures:
    js:
        ref: "#3798"
        reason: "a warning at the whole tag, not an error at the attribute, so no box"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "type=\"text\""'
            - 'after the load: unexpected warning doenet-i0048 at "<repeatForSequence from=\"1\" to=\"2\" type=\"text\" valueName=\"v\"><math>$v+x</math></repeatForSequence>"'
```

```yaml case
name: an attribute a tag between index brackets doesn't have is an error that names the tag written, and the index works
principle: [NAMES-1.3]
doenetML: |
    <setup><list name="l" type="number">100 300 200 50</list></setup>
    <p name="p">$l[<number bogusAttr="1">2</number>]</p>
expect:
    shows: "300 ⟦⟧"
    references: [{ ref: "$p.text", value: "300" }]
    diagnostics: [{ level: error, marks: 'bogusAttr="1"', quotes: ["<number>"] }]
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after an attribute in error"
        fails:
            - 'after the load: shows'
```

```yaml case
name: link and blink are attributes a point does not have, each an error at it on a point, a copy and an extend; the copy stays a copy and the extend follows
principle: [COPIES-1.1, REFERENCES-1.4]
doenetML: |
    <graph><point name="P">(1,2)</point><point name="A" link="false">(1,2)</point><point name="C" copy="$P" link="true"/><point name="E" extend="$P" link="False"/><point name="B" blink="false">(1,2)</point><point name="D" copy="$P" blink="true"/><point name="F" extend="$P" blink="False"/></graph>
    <p name="p">$C $E|$D $F</p>
expect: { showsOf: [{ name: p, shows: "(1,2) (1,2)|(1,2) (1,2)" }], diagnostics: [{ level: error, marks: link="false" }, { level: error, marks: link="true" }, { level: error, marks: link="False" }, { level: error, marks: blink="false" }, { level: error, marks: blink="true" }, { level: error, marks: blink="False" }] }
steps:
    - { do: drag, name: P, to: [3, 4], expect: { showsOf: [{ name: p, shows: "(1,2) (3,4)|(1,2) (3,4)" }], diagnostics: [{ level: error, marks: link="false" }, { level: error, marks: link="true" }, { level: error, marks: link="False" }, { level: error, marks: blink="false" }, { level: error, marks: blink="true" }, { level: error, marks: blink="False" }] } }
```

```yaml case
name: an attribute whose name starts with an underscore is an error at it on a copy, which stays a copy
principle: COPIES-1.1
doenetML: |
    <graph><point name="P">(1,2)</point><point name="C" copy="$P" _link="true"/></graph><p name="p">$P $C</p>
expect: { showsOf: [{ name: p, shows: "(1,2) (1,2)" }], diagnostics: [{ level: error, marks: _link="true" }] }
steps:
    - { do: drag, name: P, to: [3, 4], expect: { showsOf: [{ name: p, shows: "(3,4) (1,2)" }], diagnostics: [{ level: error, marks: _link="true" }] } }
```

```yaml case
name: an attribute a paragraph, a number or a point doesn't have, with a value or none, is an error at it, and the attributes the tag has still apply
doenetML: |
    <p name="p" bar>x</p>
    <p name="q"><number name="n" displayDigits="2" baz="3">1.2345</number></p>
    <graph><point name="P" qux="1" styleNumber="2">(1,2)</point></graph>
    <p name="r">$n</p>
expect:
    showsOf: [{ name: p, shows: "x" }, { name: r, shows: "1.2" }]
    renders:
        P: { coords: [1, 2], style: { markerStyle: square } }
    diagnostics:
        - { level: error, marks: bar, code: doenet-e0004 }
        - { level: error, marks: baz="3", code: doenet-e0004 }
        - { level: error, marks: qux="1", code: doenet-e0004 }
```

```yaml case
name: an attribute a module doesn't declare is an error at it on a module written plainly, a copy, a copyWithState and an extend, and the module's own attributes still apply
doenetML: |
    <module name="mod"><moduleAttributes><text name="t">a</text></moduleAttributes><p name="p">$t</p></module>
    <module name="m2" b="2" t="e"><moduleAttributes><text name="t">b</text></moduleAttributes><p name="p">$t</p></module>
    <module name="m3" copy="$mod" b="3" t="c"/>
    <module name="m4" copyWithState="$mod" b="4"/>
    <module name="m5" extend="$mod" b="5"/>
    <module name="m6" b="6"><p name="p">d</p></module>
expect:
    showsOf:
        - { name: mod.p, shows: "a" }
        - { name: m2.p, shows: "e" }
        - { name: m3.p, shows: "c" }
        - { name: m4.p, shows: "a" }
        - { name: m5.p, shows: "a" }
        - { name: m6.p, shows: "d" }
    diagnostics:
        - { level: error, marks: b="2", code: doenet-e0004 }
        - { level: error, marks: b="3", code: doenet-e0004 }
        - { level: error, marks: b="4", code: doenet-e0004 }
        - { level: error, marks: b="5", code: doenet-e0004 }
        - { level: error, marks: b="6", code: doenet-e0004 }
```

```yaml case
name: an attribute the tag doesn't have is an error at it on an extend, a copy and a copyWithState of a math, a property, a section, a group and a list, each made without it
doenetML: |
    <setup><math name="m">x</math><point name="P">(1,2)</point><section name="s"><title>hi</title></section><group name="g"><text>t</text></group><list name="l">y z</list></setup>
    <p name="p1"><math name="a" extend="$m" blink="a"/> <math name="b" copy="$m" blink="b"/> <math name="c" copyWithState="$m" blink="c"/> <math name="d" extend="$P.x" blink="d"/></p>
    <section name="s2" extend="$s" blink="e"/>
    <p name="p3"><list name="f" extend="$l" blink="f"/>|<list name="h" copy="$l" blink="g"/>|<math name="k" extend="$m" Blink="h"/>|<group name="i" extend="$g" blink="i"/></p>
    <p name="p2">$s2.title|$a|$b|$c|$d|$f|$h|$k|$i</p>
expect:
    showsOf: [{ name: p2, shows: "hi|x|x|x|1|y, z|y, z|x|t" }]
    diagnostics:
        - { level: error, marks: blink="a", quotes: [blink], code: doenet-e0004 }
        - { level: error, marks: blink="b", quotes: [blink], code: doenet-e0004 }
        - { level: error, marks: blink="c", quotes: [blink], code: doenet-e0004 }
        - { level: error, marks: blink="d", quotes: [blink], code: doenet-e0004 }
        - { level: error, marks: blink="e", quotes: [blink], code: doenet-e0004 }
        - { level: error, marks: blink="f", quotes: [blink], code: doenet-e0004 }
        - { level: error, marks: blink="g", quotes: [blink], code: doenet-e0004 }
        - { level: error, marks: Blink="h", quotes: [Blink], code: doenet-e0004 }
        - { level: error, marks: blink="i", quotes: [blink], code: doenet-e0004 }
```

```yaml case
name: an attribute the tag has, written on an extend of a math or a list, is no diagnostic
doenetML: |
    <setup><math name="m">x+x</math><list name="l">y z</list></setup>
    <p><math extend="$m" simplify="full"/>|<math extend="$m" hide/>|<list extend="$l" hide="false"/></p>
expect: { shows: "2 x||y, z" }
```

```yaml case
name: a tag made from a reference that names nothing has a second error at an attribute it doesn't have, and none at one it has
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.7]
doenetML: |
    <math name="a" extend="$no1" blink="a"/>
    <math name="b" copy="$no2" blink="b"/>
    <list name="c" extend="$no3" blink="c"/>
    <group name="d" extend="$no4" blink="d"/>
    <math name="e" extend="$no5" hide="false"/>
    <p name="p">$a $b $e</p>
expect:
    showsOf: [{ name: p, shows: "＿ ＿ ＿" }]
    diagnostics:
        - { level: error, marks: $no1, code: doenet-e0104 }
        - { level: error, marks: blink="a", code: doenet-e0004 }
        - { level: error, marks: $no2, code: doenet-e0104 }
        - { level: error, marks: blink="b", code: doenet-e0004 }
        - { level: error, marks: $no3, code: doenet-e0104 }
        - { level: error, marks: blink="c", code: doenet-e0004 }
        - { level: error, marks: $no4, code: doenet-e0104 }
        - { level: error, marks: blink="d", code: doenet-e0004 }
        - { level: error, marks: $no5, code: doenet-e0104 }
```

```yaml case
name: a name that starts with an underscore or a digit, or holds an @, is an error at the attribute, and the tag is made without it
doenetML: |
    <p name="_p">u</p>
    <p name="p@">v</p>
    <p name="4">w</p>
    <p>z</p>
expect:
    shows: "u ⟦⟧ v ⟦⟧ w ⟦⟧ z"
    diagnostics:
        - { level: error, marks: name="_p", quotes: [_p], code: doenet-e0025 }
        - { level: error, marks: name="p@", quotes: [p@], code: doenet-e0025 }
        - { level: error, marks: name="4", code: doenet-e0025 }
```

```yaml case
name: displayDigits written empty on a math is read as not written, with a warning at it, and the math and references to it show
doenetML: |
    <p name="p"><math name="n" displayDigits="">12.3456</math></p>
    <p name="q">$n <math extend="$n"/> <math copy="$n"/></p>
expect:
    showsOf: [{ name: p, shows: "12.35" }, { name: q, shows: "12.35 12.35 12.35" }]
    diagnostics:
        - { level: warning, marks: displayDigits="" }
expectedFailures:
    js:
        ref: "#5104"
        reason: "no warning, and the digits are read as no value: 12.3456"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no warning at "displayDigits=\"\""'
```

```yaml case
name: an attribute the type of a sampler or a selection doesn't read is a warning at it, with the type written, the default, or the type of what a copy is made from
doenetML: |
    <setup>
        <sampleRandomNumbers name="s1" type="uniform" mean="3" variance="2" from="1" to="2"/>
        <sampleRandomNumbers name="s2" type="gaussian" from="3" to="5" mean="1"/>
        <sampleRandomNumbers name="s3" mean="4"/>
        <selectRandomNumbers type="discreteUniform" from="1" to="5" exclude="2" variance="5"/>
        <sampleRandomNumbers copy="$s2" from="6"/>
        <sampleRandomNumbers copy="$s2" type="uniform" mean="7"/>
        <sampleRandomNumbers copy="$s3" mean="8"/>
    </setup>
    <p><boolean>$s1 >= 1 and $s1 <= 2</boolean></p>
expect:
    shows: "true"
    diagnostics:
        - { level: warning, marks: mean="3", quotes: [mean, <sampleRandomNumbers>, uniform, gaussian, poisson], code: doenet-w0217 }
        - { level: warning, marks: variance="2", quotes: [variance, uniform, gaussian], code: doenet-w0217 }
        - { level: warning, marks: from="3", quotes: [from, gaussian, uniform, discreteUniform], code: doenet-w0217 }
        - { level: warning, marks: to="5", quotes: [to, gaussian, uniform, discreteUniform], code: doenet-w0217 }
        - { level: warning, marks: mean="4", quotes: [mean, uniform, gaussian, poisson], code: doenet-w0217 }
        - { level: warning, marks: variance="5", quotes: [variance, <selectRandomNumbers>, discreteUniform, gaussian], code: doenet-w0217 }
        - { level: warning, marks: from="6", quotes: [from, gaussian, uniform, discreteUniform], code: doenet-w0217 }
        - { level: warning, marks: mean="7", quotes: [mean, uniform, gaussian, poisson], code: doenet-w0217 }
        - { level: warning, marks: mean="8", quotes: [mean, uniform, gaussian, poisson], code: doenet-w0217 }
```

```yaml case
name: the attributes the type of a sampler reads have no warning
doenetML: |
    <setup>
        <sampleRandomNumbers type="gaussian" mean="3" standardDeviation="2"/>
        <sampleRandomNumbers type="poisson" mean="3"/>
        <sampleRandomNumbers type="discreteUniform" from="1" to="5" step="2" exclude="3"/>
        <sampleRandomNumbers from="1" to="2"/>
    </setup>
    <p>a</p>
expect: { shows: a }
```

```yaml case
name: an attribute the type of a chart doesn't draw with is a warning at it, with the type written, or that of what a copy or an extend is made from
principle: chart.type
doenetML: |
    <chart name="c0" type="pie" yMin="2" bins="3" displayValues><shortDescription>s</shortDescription><series>1 2</series></chart>
    <chart name="c1" type="bar" barWidth="0.5" markers><shortDescription>s</shortDescription><series>1 2</series></chart>
    <chart name="c2" copy="$c1" type="pie" yMin="0"/>
    <chart extend="$c0" bins="4"/>
    <p>a</p>
expect:
    diagnostics:
        - { level: warning, marks: yMin="2", quotes: [yMin, pie, bar, line, scatter, box, histogram], code: doenet-w0217 }
        - { level: warning, marks: bins="3", quotes: [bins, pie, histogram], code: doenet-w0217 }
        - { level: warning, marks: markers, quotes: [markers, bar, line], code: doenet-w0217 }
        - { level: warning, marks: yMin="0", quotes: [yMin, pie, bar, line, scatter, box, histogram], code: doenet-w0217 }
        - { level: warning, marks: bins="4", quotes: [bins, pie, histogram], code: doenet-w0217 }
expectedFailures:
    cells:
        ref: "#5089"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "yMin=\"2\""'
            - 'after the load: no warning at "bins=\"3\""'
            - 'after the load: no warning at "markers"'
            - 'after the load: no warning at "yMin=\"0\""'
            - 'after the load: no warning at "bins=\"4\""'
```

```yaml case
name: includeAutoNumber and includeAutoNumberIfNoTitle are attributes a proof doesn't have, an error at each, and a proof is headed Proof with no number
doenetML: |
    <proof name="pr" includeAutoNumber><p>a</p></proof>
    <proof name="ps" includeAutoNumberIfNoTitle><p>b</p></proof>
    <proof name="pt"><p>c</p></proof>
expect:
    renders:
        pr: { heading: Proof }
        ps: { heading: Proof }
        pt: { heading: Proof }
    diagnostics:
        - { level: error, marks: includeAutoNumber, quotes: [includeAutoNumber, <proof>], code: doenet-e0004 }
        - { level: error, marks: includeAutoNumberIfNoTitle, quotes: [includeAutoNumberIfNoTitle, <proof>], code: doenet-e0004 }
```

```yaml case
name: functionSymbols is an attribute a tabular's row or column doesn't have, an error at it
doenetML: |
    <tabular><row functionSymbols="h"><cell>a</cell></row></tabular>
    <tabular><column functionSymbols="k"/><row><cell>b</cell></row></tabular>
expect:
    diagnostics:
        - { level: error, marks: functionSymbols="h", quotes: [functionSymbols], code: doenet-e0004 }
        - { level: error, marks: functionSymbols="k", quotes: [functionSymbols], code: doenet-e0004 }
```

```yaml case
name: assumptions and functionSymbols are attributes a tag that computes with maths doesn't have, errors at them, and the tag computes without them
doenetML: |
    <p name="p1"><sum assumptions="x>0">1 2</sum></p>
    <p name="p2"><sum functionSymbols="g">1 2</sum></p>
    <p name="p3"><round assumptions="x>0">1.2</round></p>
    <p name="p4"><round functionSymbols="g">1.2</round></p>
    <p name="p5"><max assumptions="x>0">1 2</max></p>
    <p name="p6"><abs functionSymbols="g">-3</abs></p>
expect:
    showsOf:
        - { name: p1, shows: "3⟦⟧" }
        - { name: p2, shows: "3⟦⟧" }
        - { name: p3, shows: "1⟦⟧" }
        - { name: p4, shows: "1⟦⟧" }
        - { name: p5, shows: "2⟦⟧" }
        - { name: p6, shows: "3⟦⟧" }
    diagnostics:
        - { level: error, marks: 'assumptions="x>0"', quotes: [assumptions, <sum>], code: doenet-e0004 }
        - { level: error, marks: 'functionSymbols="g"', quotes: [functionSymbols, <sum>], code: doenet-e0004 }
        - { level: error, marks: 'assumptions="x>0"', quotes: [assumptions, <round>], code: doenet-e0004 }
        - { level: error, marks: 'functionSymbols="g"', quotes: [functionSymbols, <round>], code: doenet-e0004 }
        - { level: error, marks: 'assumptions="x>0"', quotes: [assumptions, <max>], code: doenet-e0004 }
        - { level: error, marks: 'functionSymbols="g"', quotes: [functionSymbols, <abs>], code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#5898"
        reason: "the attributes are accepted with no message"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: p4 shows'
            - 'after the load: p5 shows'
            - 'after the load: p6 shows'
            - 'after the load: no error at "assumptions=\"x>0\"" quoting ["assumptions","<sum>"]'
            - 'after the load: no error at "functionSymbols=\"g\"" quoting ["functionSymbols","<sum>"]'
            - 'after the load: no error at "assumptions=\"x>0\"" quoting ["assumptions","<round>"]'
            - 'after the load: no error at "functionSymbols=\"g\"" quoting ["functionSymbols","<round>"]'
            - 'after the load: no error at "assumptions=\"x>0\"" quoting ["assumptions","<max>"]'
            - 'after the load: no error at "functionSymbols=\"g\"" quoting ["functionSymbols","<abs>"]'
    cells:
        ref: "#5898"
        reason: "the attributes are accepted with no message"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: p4 shows'
            - 'after the load: p5 shows'
            - 'after the load: p6 shows'
            - 'after the load: no error at "assumptions=\"x>0\"" quoting ["assumptions","<sum>"]'
            - 'after the load: no error at "functionSymbols=\"g\"" quoting ["functionSymbols","<sum>"]'
            - 'after the load: no error at "assumptions=\"x>0\"" quoting ["assumptions","<round>"]'
            - 'after the load: no error at "functionSymbols=\"g\"" quoting ["functionSymbols","<round>"]'
            - 'after the load: no error at "assumptions=\"x>0\"" quoting ["assumptions","<max>"]'
            - 'after the load: no error at "functionSymbols=\"g\"" quoting ["functionSymbols","<abs>"]'
```

```yaml case
name: format and assumptions of a wrapNumberPeriodic, throughSlopes of a piecewiseFunction and styleNumber of a case are attributes those tags don't have, errors at them
doenetML: |
    <p name="p1"><wrapNumberPeriodic format="latex" lowerValue="0" upperValue="2">3</wrapNumberPeriodic></p>
    <p name="p2"><wrapNumberPeriodic assumptions="x>0" lowerValue="0" upperValue="2">3</wrapNumberPeriodic></p>
    <graph name="g"><piecewiseFunction name="f" throughSlopes="1"><function domain="(0,1)">x</function></piecewiseFunction></graph>
    <p name="p3"><conditionalContent><case condition="true" styleNumber="2">a</case></conditionalContent></p>
expect:
    showsOf: [{ name: p1, shows: "1⟦⟧" }, { name: p2, shows: "1⟦⟧" }, { name: p3, shows: "a⟦⟧" }]
    renders: { f: { kind: curve } }
    diagnostics:
        - { level: error, marks: 'format="latex"', quotes: [format, <wrapNumberPeriodic>], code: doenet-e0004 }
        - { level: error, marks: 'assumptions="x>0"', quotes: [assumptions, <wrapNumberPeriodic>], code: doenet-e0004 }
        - { level: error, marks: 'throughSlopes="1"', quotes: [throughSlopes, <piecewiseFunction>], code: doenet-e0004 }
        - { level: error, marks: 'styleNumber="2"', quotes: [styleNumber, <case>], code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#5898"
        reason: "the attributes are accepted with no message"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: no error at "format=\"latex\"" quoting ["format","<wrapNumberPeriodic>"]'
            - 'after the load: no error at "assumptions=\"x>0\"" quoting ["assumptions","<wrapNumberPeriodic>"]'
            - 'after the load: no error at "throughSlopes=\"1\"" quoting ["throughSlopes","<piecewiseFunction>"]'
            - 'after the load: no error at "styleNumber=\"2\"" quoting ["styleNumber","<case>"]'
    cells:
        ref: "#5898"
        reason: "all but the assumptions are accepted with no message"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p3 shows'
            - 'after the load: no error at "format=\"latex\"" quoting ["format","<wrapNumberPeriodic>"]'
            - 'after the load: no error at "throughSlopes=\"1\"" quoting ["throughSlopes","<piecewiseFunction>"]'
            - 'after the load: no error at "styleNumber=\"2\"" quoting ["styleNumber","<case>"]'
```

```yaml case
name: what a math reads is no attribute of a periodicSet, an error at each, and the set is made from its offsets and its period
doenetML: |
    <setup><periodicSet name="s" offsets="1" period="5" simplify="full" expand="true" format="latex" unordered="true" createIntervals="true" createVectors="true" assumptions="x>0"/></setup>
    <p name="p">$s.period</p>
expect:
    shows: "⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧ 5"
    diagnostics:
        - { level: error, marks: 'simplify="full"', quotes: [simplify, <periodicSet>], code: doenet-e0004 }
        - { level: error, marks: 'expand="true"', quotes: [expand, <periodicSet>], code: doenet-e0004 }
        - { level: error, marks: 'format="latex"', quotes: [format, <periodicSet>], code: doenet-e0004 }
        - { level: error, marks: 'unordered="true"', quotes: [unordered, <periodicSet>], code: doenet-e0004 }
        - { level: error, marks: 'createIntervals="true"', quotes: [createIntervals, <periodicSet>], code: doenet-e0004 }
        - { level: error, marks: 'createVectors="true"', quotes: [createVectors, <periodicSet>], code: doenet-e0004 }
        - { level: error, marks: 'assumptions="x>0"', quotes: [assumptions, <periodicSet>], code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#5898"
        reason: "the attributes are accepted with no message"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "simplify=\"full\"" quoting ["simplify","<periodicSet>"]'
            - 'after the load: no error at "expand=\"true\"" quoting ["expand","<periodicSet>"]'
            - 'after the load: no error at "format=\"latex\"" quoting ["format","<periodicSet>"]'
            - 'after the load: no error at "unordered=\"true\"" quoting ["unordered","<periodicSet>"]'
            - 'after the load: no error at "createIntervals=\"true\"" quoting ["createIntervals","<periodicSet>"]'
            - 'after the load: no error at "createVectors=\"true\"" quoting ["createVectors","<periodicSet>"]'
            - 'after the load: no error at "assumptions=\"x>0\"" quoting ["assumptions","<periodicSet>"]'
    cells:
        ref: "#5898"
        reason: "all but format and unordered are accepted with no message"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "simplify=\"full\"" quoting ["simplify","<periodicSet>"]'
            - 'after the load: no error at "expand=\"true\"" quoting ["expand","<periodicSet>"]'
            - 'after the load: no error at "createIntervals=\"true\"" quoting ["createIntervals","<periodicSet>"]'
            - 'after the load: no error at "createVectors=\"true\"" quoting ["createVectors","<periodicSet>"]'
            - 'after the load: no error at "assumptions=\"x>0\"" quoting ["assumptions","<periodicSet>"]'
```

```yaml case
name: renderedName, staticName and viewerRatio are attributes a codeEditor doesn't have, and removeEmptyArrayEntries one a list doesn't, errors at them
doenetML: |
    <codeEditor name="e" renderedName="r" staticName="s" viewerRatio="0.5"/>
    <p name="p"><list removeEmptyArrayEntries>1 2</list></p>
expect:
    showsOf: [{ name: p, shows: "1, 2⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'renderedName="r"', quotes: [renderedName, <codeEditor>], code: doenet-e0004 }
        - { level: error, marks: 'staticName="s"', quotes: [staticName, <codeEditor>], code: doenet-e0004 }
        - { level: error, marks: 'viewerRatio="0.5"', quotes: [viewerRatio, <codeEditor>], code: doenet-e0004 }
        - { level: error, marks: removeEmptyArrayEntries, quotes: [removeEmptyArrayEntries, <list>], code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#5898"
        reason: "the code editor accepts its three with no message, and no box follows the list"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "renderedName=\"r\"" quoting ["renderedName","<codeEditor>"]'
            - 'after the load: no error at "staticName=\"s\"" quoting ["staticName","<codeEditor>"]'
            - 'after the load: no error at "viewerRatio=\"0.5\"" quoting ["viewerRatio","<codeEditor>"]'
    cells:
        ref: "#5898"
        reason: "the code editor accepts its three with no message"
        fails:
            - 'after the load: no error at "renderedName=\"r\"" quoting ["renderedName","<codeEditor>"]'
            - 'after the load: no error at "staticName=\"s\"" quoting ["staticName","<codeEditor>"]'
            - 'after the load: no error at "viewerRatio=\"0.5\"" quoting ["viewerRatio","<codeEditor>"]'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: how a graph is drawn is no property of it, an error at each reference to one
doenetML: |
    <graph name="g"/>
    <p name="p">$g.effectiveRenderer|$g.hasAuthorAnnotations|$g.prefigureXML</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: $g.effectiveRenderer, quotes: [effectiveRenderer], code: doenet-e0106 }
        - { level: error, marks: $g.hasAuthorAnnotations, quotes: [hasAuthorAnnotations], code: doenet-e0106 }
        - { level: error, marks: $g.prefigureXML, quotes: [prefigureXML], code: doenet-e0106 }
expectedFailures:
    js:
        ref: "#5898"
        reason: "each is a property still"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g.effectiveRenderer" quoting ["effectiveRenderer"]'
            - 'after the load: no error at "$g.hasAuthorAnnotations" quoting ["hasAuthorAnnotations"]'
            - 'after the load: no error at "$g.prefigureXML" quoting ["prefigureXML"]'
```

```yaml case
name: a matrix's row reads functionSymbols, and an attribute it doesn't have is an error at it that names the row
doenetML: |
    <matrix name="A"><row functionSymbols="h">h(x) 2</row><row>3 4</row></matrix>
    <matrix name="C"><row foo="h">1 2</row></matrix>
expect:
    showsOf: [{ name: A, shows: '\begin{bmatrix} h(x) & 2 \ 3 & 4 \end{bmatrix}' }, { name: C, shows: '\begin{bmatrix} 1 & 2 \end{bmatrix}' }]
    diagnostics:
        - { level: error, marks: foo="h", quotes: [foo, <row>], code: doenet-e0004 }
```

```yaml case
name: a withReplacement or a hide written empty is read as not written, with a warning at it, so a select that can't make its picks is an error, and the paragraph shows
doenetML: |
    <p name="p">[<select numToSelect="3" withReplacement=""><option>a</option></select>]</p>
    <p name="q" hide="">b</p>
expect:
    shows: "[⟦⟧] b"
    diagnostics:
        - { level: warning, marks: withReplacement="" }
        - { level: error, marks: '<select numToSelect="3" withReplacement=""><option>a</option></select>', code: doenet-e0035 }
        - { level: warning, marks: hide="" }
expectedFailures:
    js:
        ref: "#5100, #5106"
        reason: "no warning at either, and an info at the select"
        fails:
            - 'after the load: no warning at "withReplacement=\"\""'
            - 'after the load: no warning at "hide=\"\""'
            - 'after the load: unexpected info doenet-i0024 at "<select numToSelect=\"3\" withReplacement=\"\"><option>a</option></select>"'
```

```yaml case
name: an attribute written twice on an unknown tag gives only the unknown tag's error
doenetML: |
    <bogus a="1" a="2"/><p>b</p>
expect: { shows: "⟦⟧ b", diagnostics: [{ level: error, marks: '<bogus a="1" a="2"/>' }] }
```

```yaml case
name: a type a slider or a substitute doesn't take is an error at it, and the tag is made as with none
doenetML: |
    <slider name="s" type="banana"/><p name="p">$s</p><p name="q"><substitute type="banana" match="x" replacement="y">x+1</substitute></p>
expect:
    showsOf: [{ name: p, shows: "0" }, { name: q, shows: "y + 1 ⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'type="banana"' }
        - { level: error, marks: 'type="banana"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "a warning at the tag, with no error box"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "type=\"banana\""'
            - 'after the load: unexpected warning doenet-i0048 at "<slider name=\"s\" type=\"banana\"/>"'
            - 'after the load: unexpected warning doenet-i0048 at "<substitute type=\"banana\" match=\"x\" replacement=\"y\">x+1</substitute>"'
```

```yaml case
name: a hide that reads a boolean named hide, on a section and on what is in it, has no diagnostic
doenetML: |
    <boolean name="hide">true</boolean><section hide="$hide"><p hide="$hide">a</p></section><p>b</p>
expect:
    shows: "true b"
```

```yaml case
name: an attribute written under the name it had before is read, with a deprecation warning at it that says the new name
principle: [DIAGNOSTICS-2.3, selectPrimeNumbers.primes, selectPrimeNumbers.sample-draws]
doenetML: |
    <p name="p"><selectPrimeNumbers minValue="23" maxValue="28" sortResults="true"/> <samplePrimeNumbers minValue="29" maxValue="30"/> <selectFromSequence from="1" to="3" numToSelect="3" sortResults="true"/></p>
expect:
    showsOf: [{ name: p, shows: "23 29 1, 2, 3" }]
    diagnostics:
        - { level: warning, marks: 'minValue="23"', quotes: [minValue, from] }
        - { level: warning, marks: 'maxValue="28"', quotes: [maxValue, to] }
        - { level: warning, marks: 'sortResults="true"', quotes: [sortResults, <selectPrimeNumbers>, sort] }
        - { level: warning, marks: 'minValue="29"', quotes: [minValue, from] }
        - { level: warning, marks: 'maxValue="30"', quotes: [maxValue, to] }
        - { level: warning, marks: 'sortResults="true"', quotes: [sortResults, <selectFromSequence>, sort] }
expectedFailures:
    js:
        ref: "#3888"
        reason: "an info that sort stops the count of variants"
        fails:
            - 'after the load: unexpected info doenet-i0031 at "<selectFromSequence from=\"1\" to=\"3\" numToSelect=\"3\" sortResults=\"true\"/>"'
```

```yaml case
name: a value written under the name it had before, in any letter case, is read as its new one, with a deprecation warning at it; upperLeft on a point is no old name
principle: DIAGNOSTICS-2.3
doenetML: |
    <textInput name="ti" labelPosition="left"><label>A</label></textInput><booleanInput name="bi" labelPosition="RIGHT"><label>B</label></booleanInput>
    <codeEditor name="ce" showResults resultsLocation="left"/><p name="p">$ce.resultsLocation</p>
    <graph><point name="P" labelPosition="upperLeft">(1,2)<label>C</label></point></graph>
expect:
    showsOf: [{ name: p, shows: "start" }]
    renders: { ti: { labelPosition: start }, bi: { labelPosition: end }, P: { labelPosition: upperleft } }
    diagnostics:
        - { level: warning, marks: 'labelPosition="left"', quotes: [left, <textInput>, start] }
        - { level: warning, marks: 'labelPosition="RIGHT"', quotes: [right, <booleanInput>, end] }
        - { level: warning, marks: 'resultsLocation="left"', quotes: [left, <codeEditor>, start] }
```

```yaml case
name: the names a table's borders had before, and left and right as an alignment, are read as the new ones, with a deprecation warning at each, on one tag too
principle: DIAGNOSTICS-2.3
doenetML: |
    <tabular name="t" top="minor" left="medium" hAlign="right"><row left="major"><cell right="minor" bottom="medium">a</cell><cell hAlign="left">b</cell></row><row><cell>c</cell></row></tabular>
expect:
    renders: { t: { topBorder: minor, rows: [{ startBorder: major, cells: [{ hAlign: end, endBorder: minor, bottomBorder: medium }, { hAlign: start }] }, { startBorder: medium, cells: [{ hAlign: end }] }] } }
    diagnostics:
        - { level: warning, marks: 'top="minor"', quotes: [<tabular>, topBorder] }
        - { level: warning, marks: 'left="medium"', quotes: [<tabular>, startBorder] }
        - { level: warning, marks: 'hAlign="right"', quotes: [right, <tabular>, end] }
        - { level: warning, marks: 'left="major"', quotes: [<row>, startBorder] }
        - { level: warning, marks: 'right="minor"', quotes: [<cell>, endBorder] }
        - { level: warning, marks: 'bottom="medium"', quotes: [<cell>, bottomBorder] }
        - { level: warning, marks: 'hAlign="left"', quotes: [left, <cell>, start] }
```

```yaml case
name: modifyIndirectly and an odeSystem's renderMode, which no longer do anything, are ignored, with a deprecation warning at each
doenetML: |
    <mathInput name="mi" prefill="1" modifyIndirectly="false"/><graph><point name="P">($mi, 2)</point></graph><odeSystem renderMode="display"><rightHandSide>-x</rightHandSide></odeSystem>
expect:
    diagnostics:
        - { level: warning, marks: 'modifyIndirectly="false"', quotes: [modifyIndirectly, <mathInput>] }
        - { level: info, marks: '<point name="P">($mi, 2)</point>' }
        - { level: warning, marks: 'renderMode="display"', quotes: [renderMode, <odeSystem>] }
steps:
    - { do: drag, name: P, to: [5, 2], expect: { references: [{ ref: $mi, value: 5 }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<point name=\"P\">($mi, 2)</point>"'
```

```yaml case
name: an attribute written twice on a division is a warning at the second, but a division whose type names none is that error alone
doenetML: |
    <division name="d" type="section" type="subsection"><title>T</title></division><p name="p">$d.title</p><division name="e" name="f" type="foo"><title>U</title></division><division name="h" name="i"><title>V</title></division><division Name="j"><title>W</title></division><p name="q">after</p>
expect:
    showsOf: [{ name: p, shows: "T" }, { name: q, shows: "after" }]
    diagnostics:
        - { level: warning, marks: 'type="subsection"' }
        - { level: error, marks: '<division name="e" name="f" type="foo"><title>U</title></division>' }
        - { level: error, marks: '<division name="h" name="i"><title>V</title></division>' }
        - { level: error, marks: '<division Name="j"><title>W</title></division>' }
expectedFailures:
    cells:
        ref: "#5344"
        reason: "a warning at the second name, or at one in another case, beside the error of the tag"
        fails:
            - 'after the load: unexpected warning doenet-w0201 at "name=\"f\""'
            - 'after the load: unexpected warning doenet-w0201 at "name=\"i\""'
            - 'after the load: unexpected warning doenet-w0197 at "Name=\"j\""'
```

```yaml case
principle: CHOICES-2.5
name: a parameter of a selection whose text isn't a math is an error at it, also where it holds a reference
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="a1" from="1" to="3"/>
        <selectFromSequence name="a2" from="1" to="3"/>
        <selectFromSequence name="a3" from="1" to="3"/>
        <selectFromSequence name="a4" from="1" to="3"/>
    </setup>
    <p><selectFromSequence from="1" to="$a1*"/></p>
    <p><selectFromSequence from="1" to="($a2"/></p>
    <p><select numToSelect="$a3+"><option>x</option><option>y</option></select></p>
    <p><selectFromSequence from="1" to="4" exclude="$a4+"/></p>
    <p><selectFromSequence from="1" to="3+"/></p><p name="z">A</p>
variants: [1, 2]
expect:
    showsOf: [{ name: z, shows: A }]
    diagnostics:
        - { level: error, marks: 'to="$a1*"' }
        - { level: error, marks: 'to="($a2"' }
        - { level: error, marks: 'numToSelect="$a3+"' }
        - { level: error, marks: 'exclude="$a4+"' }
        - { level: error, marks: 'to="3+"' }
expectedFailures:
    js:
        ref: "#5401, #5226"
        reason: "the errors are at the whole tags, and there is none for the exclude"
        fails:
            - 'no error at "to=\"$a1*\""'
            - 'no error at "to=\"($a2\""'
            - 'no error at "numToSelect=\"$a3+\""'
            - 'no error at "exclude=\"$a4+\""'
            - 'no error at "to=\"3+\""'
            - 'unexpected info doenet-i0014 at "<selectFromSequence from=\"1\" to=\"3+\"/>"'
            - 'unexpected error doenet-e0036 at "<selectFromSequence from=\"1\" to=\"3+\"/>"'
            - 'unexpected error doenet-e0073 at "<selectFromSequence from=\"1\" to=\"$a1*\"/>"'
            - 'unexpected error doenet-e0073 at "<selectFromSequence from=\"1\" to=\"($a2\"/>"'
            - 'unexpected error doenet-e0073 at "<select numToSelect=\"$a3+\"><option>x</option><option>y</option></select>"'
```

```yaml case
name: a numToSelect, a to or a length of a selection written empty is read as not written, with a warning at it
doenetML: |
    <p name="p"><select numToSelect="">u u</select></p>
    <setup><selectFromSequence name="s" from="1" to="" numToSelect="10"/><selectPrimeNumbers name="q" from="2" to="20" numToSelect=""/><selectFromSequence name="t" length="" numToSelect="10"/></setup>
    <p name="r">$s.numItems, $q.numItems, $t.numItems</p>
expect:
    showsOf: [{ name: p, shows: u }, { name: r, shows: "10, 1, 10" }]
    diagnostics:
        - { level: warning, marks: 'numToSelect=""' }
        - { level: warning, marks: 'to=""' }
        - { level: warning, marks: 'numToSelect=""' }
        - { level: warning, marks: 'length=""' }
expectedFailures:
    js:
        ref: "#5400"
        reason: "errors, with no warning"
        fails:
            - 'after the load: p shows'
            - 'after the load: r shows'
            - 'after the load: no warning at "numToSelect=\"\""'
            - 'after the load: no warning at "to=\"\""'
            - 'after the load: no warning at "length=\"\""'
            - 'after the load: unexpected info doenet-i0023 at "<select numToSelect=\"\">u u</select>"'
            - 'after the load: unexpected error doenet-e0075 at "<select numToSelect=\"\">u u</select>"'
            - 'after the load: unexpected info doenet-i0014 at "<selectFromSequence name=\"s\" from=\"1\" to=\"\" numToSelect=\"10\"/>"'
            - 'after the load: unexpected error doenet-e0036 at "<selectFromSequence name=\"s\" from=\"1\" to=\"\" numToSelect=\"10\"/>"'
            - 'after the load: unexpected error doenet-e0075 at "<selectPrimeNumbers name=\"q\" from=\"2\" to=\"20\" numToSelect=\"\"/>"'
            - 'after the load: unexpected info doenet-i0012 at "<selectFromSequence name=\"t\" length=\"\" numToSelect=\"10\"/>"'
            - 'after the load: unexpected error doenet-e0036 at "<selectFromSequence name=\"t\" length=\"\" numToSelect=\"10\"/>"'
```

```yaml case
name: boxed, collapsible, weight and aggregateScores on a cascade are ignored, with a deprecation warning at each
principle: cascade.steps
doenetML: |
    <cascade name="c" boxed collapsible weight="2" aggregateScores><section><p>a</p></section><section><p>b</p></section></cascade><p>$c.numCompleted</p>
expect:
    shows: "a b 2"
    diagnostics:
        - { level: warning, marks: boxed }
        - { level: warning, marks: collapsible }
        - { level: warning, marks: weight="2" }
        - { level: warning, marks: aggregateScores }
```

```yaml case
name: a type that names no type on a sort, a sortIndices or a shuffle is an error at it, and the items are read as with none
doenetML: <p><sort type="bad">c a b</sort>|<sortIndices type="bad">c a b</sortIndices>|<shuffle type="bad">a</shuffle></p>
expect:
    shows: "a, b, c ⟦⟧|2, 3, 1 ⟦⟧|a ⟦⟧"
    diagnostics: [{ level: error, marks: type="bad" }, { level: error, marks: type="bad" }, { level: error, marks: type="bad" }]
expectedFailures:
    js:
        ref: "#3072"
        reason: "a warning at the tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "type=\"bad\""'
            - 'after the load: unexpected warning doenet-w0145 at "<sort type=\"bad\">c a b</sort>"'
            - 'after the load: unexpected warning doenet-w0145 at "<sortIndices type=\"bad\">c a b</sortIndices>"'
            - 'after the load: unexpected warning doenet-w0145 at "<shuffle type=\"bad\">a</shuffle>"'
```

```yaml case
name: an attribute a document doesn't have is an error at the attribute, and the document is made
doenetML: <document name="d" foo="bar" uniqueVariants="false"><p name="p">hi</p></document>
expect:
    showsOf: [{ name: p, shows: hi }]
    diagnostics: [{ level: error, marks: foo="bar" }, { level: error, marks: uniqueVariants="false" }]
```

---

## Diagnostics over time

### DIAGNOSTICS-2.9: an info says at load what a reader could cause

**Rule.** Where a value a reader can set could leave part of the document missing, degenerate or
ignored, there is an info at load, whatever the value is then, and it stays (DIAGNOSTICS-1.1). It is
there when the value starts out valid, and when it is never anything else. There is one of it at
each place the author wrote (DIAGNOSTICS-2.4), also for content that isn't shown: a case not chosen,
an iteration not made yet.

- **It says what a reader could enter, and what they would then see:** if a reader enters a value of
  `$i` that is too large, or isn't a whole number from 1, `$l[$i]` shows a blank.
- **There is none where the DoenetML shows that no reader can cause it:** an index from a slider that
  only takes 1, 2 or 3, into a list of three; an index only a button writes, and only to 1 or 2.
- **It is for what a reader can reach by choosing or typing a value**, not for what takes an exact
  coincidence between free drags. A reader sets a coordinate exactly when it comes from something
  typed, a slider or a button, or when the point is constrained or attracted to a grid. For a line
  through the same point twice, a function through two points with the same `x`, an angle whose
  points coincide, a division by `$P.x - $Q.x`, and the like:

    | At load                                                                  | Diagnostic |
    | ------------------------------------------------------------------------ | ---------- |
    | they coincide, and the reader can't change that                          | warning    |
    | they coincide, and the reader could separate them, by any drag           | info       |
    | they don't, and the reader can't bring them together                     | none       |
    | they don't, and the reader can set the coordinates exactly               | info       |
    | they don't, and only free drags could bring them together                | none       |

- **An entry the input itself can't take is no diagnostic:** a word typed for a `<number>`, which
  snaps back (INTERACTION-1.1), or a list typed into a plain `<mathInput>`, which is a blank
  (LISTS-1.7). An entry the input takes, but that what reads it can't use, has an info: `[5,6]`,
  where `<point coords="$mi"/>` reads the input.
- **A position read from what a reader enters has one:** a point's `coords` or `x`, a line's
  `equation`, a circle's `center`, a segment's `endpoints`, the `vertices` of a polygon or a
  polyline, a vector's `head`, `tail` or `displacement`, and a point, a vector or a line with such a
  value in its content, also where a list, a number, a point or a function between them passes it
  on. While the input is empty, or holds what isn't coordinates, the object isn't drawn.
- **An attribute a module declares has one where a reader can clear what it is given,** from an
  input (`n="$mi"`) or from a value an input is bound to (`n="$m"`): the module reads a blank then,
  whatever it does with it.
- **A setting a reader can clear has one, also where a blank has a meaning of its own.** With
  `<constrainToGrid dx="$dx"/>`, clearing `dx` leaves `x` unconstrained (point.constraints): the blank
  keeps that meaning, and there is an info at `dx="$dx"`, at load.
- **A name in a case that isn't always shown has one**, at each reference to it, as at a tag made
  from it: it is a blank until the case is shown (CHOICES-1.5).

**Examples.**

| Written | Result |
| --- | --- |
| `<list name="l">1 2 3</list><mathInput name="i" prefill="0"/><p>$l[$i]</p>` | info `w0104` at `$l[$i]`; typing `2` shows `2`, and typing `0` a blank again, and the info stays throughout |
| the same, with `prefill="2"` | the same info at load, though `2` shows |
| `<list name="l">1 2 3</list><slider name="i" from="1" to="3" step="1"/><p>$l[$i]</p>` | no diagnostic: the slider takes only 1, 2 and 3 |
| `<list name="l">1 2 3</list><slider name="i" from="1" to="4" step="1"/><p>$l[$i]</p>` | info at `$l[$i]`: a reader can slide to 4 |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><section name="S"><math>x</math></section></case></conditionalContent><collect from="$cc.S" componentType="math"/>` | info `w0072`, which stays when `b` is checked |
| `<mathInput name="mi" prefill="(1,2)"/><point coords="$mi"/>` | info at `coords="$mi"`: a reader can type `[5,6]` |
| `<graph><point name="A">(1,2)</point><point name="B">(3,4)</point><line through="$A $B"/></graph>` | no diagnostic: only free drags could bring `A` and `B` together |
| the same, with `<constrainToGrid/>` in each point | info at `through="$A $B"`: a reader can put both points at one place |

**Exceptions.** What the variant decides: DIAGNOSTICS-1.1. A component with no name:
DIAGNOSTICS-1.3.

**Why.** An author checks the infos when opening a document. One that comes only after some
interaction doesn't help them, because they wouldn't know which interactions to try.

**Related.** DIAGNOSTICS-1.1, DIAGNOSTICS-2.2, DIAGNOSTICS-2.6, DIAGNOSTICS-1.3, INTERACTION-1.1.

**Status.** Known violations: #3949 (the JavaScript core: an info comes and goes with the value), #5179,
#5180, #5181 (the cells core: no info at an action a value could make refuse, or for many of the others a
reader could cause, and one at an index from a slider that takes only the places of the entries).

**Cases.**

```yaml case
name: an index from an input that starts out naming an entry is an info at load, which stays
doenetML: <list name="l">1 2 3</list><mathInput name="i" prefill="2"/><p>$l[$i]</p>
expect:
    shows: 1, 2, 3 [2] 2
    diagnostics:
        - { level: info, marks: "$l[$i]" }
steps:
    - { do: typeMath, name: i, value: "3", expect: { shows: "1, 2, 3 [3] 3" } }
    - { do: typeMath, name: i, value: "4", expect: { shows: "1, 2, 3 [4] ＿" } }
    - { do: reload, expect: { shows: "1, 2, 3 [4] ＿" } }
    - { do: typeMath, name: i, value: "1", expect: { shows: "1, 2, 3 [1] 1" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[$i]"'
```

```yaml case
name: an index from a slider that takes only the places of the entries has no diagnostic, and from one that goes past them an info
doenetML: |
    <list name="l">10 20 30</list>
    <slider name="i" from="1" to="3" step="1"/><slider name="j" from="1" to="4" step="1"/>
    <p name="p">$l[$i]|$l[$j]</p>
expect:
    showsOf: [{ name: p, shows: "10|10" }]
    diagnostics:
        - { level: info, marks: "$l[$j]" }
steps:
    - { do: slide, name: i, to: 3, expect: { showsOf: [{ name: p, shows: "30|10" }] } }
    - { do: slide, name: j, to: 4, expect: { showsOf: [{ name: p, shows: "30|＿" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[$j]"'
    cells:
        ref: "#5181"
        reason: "an info at an index from a slider that takes only the places of the entries"
        fails:
            - 'unexpected info doenet-i0054 at "$l[$i]"'
```

```yaml case
name: an index only buttons write has no diagnostic where they write only places of entries, and an info where one can write a place past them
doenetML: |
    <list name="l">10 20 30</list>
    <p name="p"><number name="i">1</number> <number name="j">1</number> $l[$i]|$l[$j]</p>
    <updateValue name="two" target="$i" newValue="2"/><updateValue name="next" target="$j" newValue="$j+3"/>
expect:
    showsOf: [{ name: p, shows: "1 1 10|10" }]
    diagnostics:
        - { level: info, marks: "$l[$j]" }
steps:
    - { do: click, name: two, expect: { showsOf: [{ name: p, shows: "2 1 20|10" }] } }
    - { do: click, name: next, expect: { showsOf: [{ name: p, shows: "2 4 20|＿" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[$j]"'
    cells:
        ref: "#5181"
        reason: "no info at an index a button can write past the entries"
        fails:
            - 'no info at "$l[$j]"'
```

```yaml case
name: a diagnostic about content in a case not shown is there at load
doenetML: |
    <booleanInput name="b"/><list name="l">1 2 3</list><mathInput name="i" prefill="2"/>
    <p name="p">a<conditionalContent><case condition="$b">$l[$i]<math simplify simplify="none">x+x</math></case></conditionalContent></p>
expect:
    showsOf: [{ name: p, shows: "a" }]
    diagnostics:
        - { level: info, marks: "$l[$i]" }
        - { level: warning, marks: simplify="none" }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "a22x" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "a" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[$i]"'
```

```yaml case
name: an index past the iterations of a repeat in one of two cases is an info at load, and shows the iteration while the longer one is shown
principle: CHOICES-1.5
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat></case><else><repeat name="r" for="1" valueName="v"><math>$v</math></repeat></else></conditionalContent>
    <p name="p">[$cc.r[2]]</p>
expect:
    showsOf: [{ name: p, shows: "[＿]" }]
    diagnostics:
        - { level: info, marks: '$cc.r[2]' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[2]" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "[＿]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[＿]" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (setBoolean): no info at "$cc.r[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.r[2]"'
```

```yaml case
name: a point made from an input's math, in a case that may be hidden and in one not shown yet, has its info at load, which stays as the cases change, through a reload
principle: [DIAGNOSTICS-2.6, REFERENCES-2.2]
doenetML: |
    <booleanInput name="show" prefill="true"/><mathInput name="mi" prefill="x"/><setup><group name="g"><math>$mi</math></group></setup>
    <conditionalContent><case condition="$show"><p>[<point name="P" extend="$g"/>]</p></case></conditionalContent>
    <conditionalContent><case condition="$show"><p>a</p></case><else><p>{<point name="Q" extend="$g"/>}</p></else></conditionalContent>
expect:
    shows: "[true] [x] [＿] a"
    diagnostics:
        - { level: info, marks: '<point name="P" extend="$g"/>' }
        - { level: info, marks: '<point name="Q" extend="$g"/>' }
steps:
    - { do: setBoolean, name: show, value: false, expect: { shows: "[false] [x] {＿}" } }
    - { do: reload, expect: { shows: "[false] [x] {＿}" } }
    - { do: typeMath, name: mi, value: "(1,2)", expect: { shows: "[false] [(1, 2)] {(1, 2)}" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[true] [(1, 2)] [(1, 2)] a" } }
expectedFailures:
    js:
        ref: "#3235, #3949"
        reason: "a missing point shows (0, 0), and an info comes and goes with the value and the case shown"
        fails:
            - 'after the load: shows'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (reload): shows'
            - 'after the load: no info at "<point name=\"Q\" extend=\"$g\"/>"'
            - 'after step 3 (typeMath): no info at "<point name=\"Q\" extend=\"$g\"/>"'
            - 'after step 4 (setBoolean): no info at "<point name=\"Q\" extend=\"$g\"/>"'
            - 'after step 1 (setBoolean): no info at "<point name=\"P\" extend=\"$g\"/>"'
            - 'after step 2 (reload): no info at "<point name=\"P\" extend=\"$g\"/>"'
            - 'after step 3 (typeMath): no info at "<point name=\"P\" extend=\"$g\"/>"'
            - 'after step 4 (setBoolean): no info at "<point name=\"P\" extend=\"$g\"/>"'
```

```yaml case
name: an index into a conditional's tuple that another case makes a number, and into a math input with nothing entered, is an info at load, and shows what is there
principle: [DIAGNOSTICS-2.9, NAMES-1.3]
doenetML: |
    <booleanInput name="b"/><mathInput name="e"/><conditionalContent name="cc" hide><case condition="$b"><math>5</math></case><else><math>(1,2)</math></else></conditionalContent>
    <p name="p">[$cc[1]] [$e[1]]</p>
expect:
    showsOf: [{ name: p, shows: "[1] [＿]" }]
    diagnostics: [{ level: info, marks: '$cc[1]' }, { level: info, marks: '$e[1]' }]
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[＿] [＿]" }] } }
    - { do: typeMath, name: e, value: "(3,4)", expect: { showsOf: [{ name: p, shows: "[＿] [3]" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load; one comes when the index names nothing"
        fails:
            - 'after the load: no info at "$cc[1]"'
            - 'no info at "$e[1]"'
    cells:
        ref: "#5180, #5378"
        reason: "no info"
        fails:
            - 'no info at "$cc[1]"'
```

```yaml case
name: an index after a one-pick select of a list no case may show has an info at load, which stays
principle: [CHOICES-1.5, CHOICES-1.8]
doenetML: |
    <mathInput name="k" prefill="1"/>
    <conditionalContent name="cc"><case condition="$k=1"><list name="x" type="math">a b</list></case><case condition="$k=3"><list name="x" type="math">c d e</list></case></conditionalContent>
    <select name="s"><option>$cc.x</option></select>
    <p name="p">[$s[2]] [$s[3]]</p>
expect:
    showsOf: [{ name: p, shows: "[b] [＿]" }]
    diagnostics: &d
        - { level: info, marks: $cc.x }
        - { level: info, marks: "$s[2]" }
        - { level: info, marks: "$s[3]" }
steps:
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: p, shows: "[＿] [＿]" }], diagnostics: *d } }
    - { do: typeMath, name: k, value: "3", expect: { showsOf: [{ name: p, shows: "[d] [e]" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#4674, #3949"
        reason: "no info at $cc.x or $s[2]; once no case is shown, none at $s[3] either, and a warning about a missing component at each index"
        fails:
            - 'no info at "$cc.x"'
            - 'no info at "$s[2]"'
            - 'after step 1 (typeMath): no info at "$s[3]"'
            - 'after step 2 (typeMath): no info at "$s[3]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0180 at "$s[2]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0180 at "$s[2]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0180 at "$s[3]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0180 at "$s[3]"'
    cells:
        ref: "#4674"
        reason: "no info at an index after the select"
        fails:
            - 'no info at "$s[2]"'
            - 'no info at "$s[3]"'
```

```yaml case
principle: REPEATS-1.3
name: a reference past what a repeat makes, now or after it shrinks, has an info from the load
doenetML: |
    <mathInput name="n" prefill="3"/><repeatForSequence name="r" from="1" to="$n" valueName="v"><p name="q">$v</p></repeatForSequence>
    <div name="p">[$r[2].q|$r[5].q]</div>
expect:
    showsOf: [{ name: p, shows: "[2|＿]" }]
    diagnostics: [{ level: info, marks: 'to="$n"' }, { level: info, marks: "$r[2].q" }, { level: info, marks: "$r[5].q" }]
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "[＿|＿]" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "[2|＿]" }] } }
expectedFailures:
    js:
        ref: "#3395, #3949"
        reason: "no info at load at to or at $r[2].q, and none at $r[2].q once the repeat shrinks"
        fails:
            - 'no info at "to=\"$n\""'
            - 'no info at "$r[2].q"'
    cells:
        ref: "#3395, #5180"
        reason: "no info at load at either reference to a paragraph of an iteration"
        fails:
            - 'no info at "$r[2].q"'
            - 'no info at "$r[5].q"'
```

---

## Tier 3

- **Which code a condition gets, and the words of its message, are not the rule.** The examples
  give today's, and the cases record them without comparing them. What a principle fixes is
  whether there is a diagnostic, its level, the text it marks and what the document shows; and, by
  DIAGNOSTICS-2.3, that the message quotes what the author wrote. A maintainer may change a code or
  reword a message without a principle changing.
- **A code's letter is the level it was first raised at.** Each place that reports a code picks
  its level (`packages/i18n/README.md`), so `doenet-w0104` can be an info and `doenet-i0048` a
  warning. A new core may renumber, as long as each condition keeps one code.
- **A load that would stop on a cycle is rebuilt** with one more component on the cycle made
  `e0005`, up to five times, and only then stops. The cap is the JavaScript core's; the rule
  is DIAGNOSTICS-2.5.
- **An error the JavaScript core reports after load** fails a test (`errorsAfterLoad`), and in
  production is reported as a warning, with `＿` in place of the component. It is how the core
  enforces DIAGNOSTICS-1.1 on itself, not a behavior an author sees.
