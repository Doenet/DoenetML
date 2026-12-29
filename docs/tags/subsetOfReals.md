# `<subsetOfReals>`

What a `<subsetOfReals>` does: how a subset of the real numbers is written, how it is shown, what it
gives as properties and how a reader changes it. This is a tag spec ([README](README.md)): each
statement has an id from what it says, `subsetOfReals.intervals`, and under it the cases that check it,
run on the JavaScript core and the cells core.

What it shares with other tags is stated by the principles; a statement here names the principle:

- a bare reference to it is the subset, and one compared or in another math is a set
  (REFERENCES-1.3, boolean.intervals); what another math reads of one shown as inequalities isn't stated
  (see Open items).

How a subset of ℝⁿ is written is a question of its own (#4757); nothing here is about one.

## Writing one

### subsetOfReals.intervals: an interval, a set of numbers, `R` or `emptyset`

**Statement.** `(4,5)` is the numbers between 4 and 5, a square bracket adding that end. An interval
whose first end is more than its second is empty, and so is one between equal ends, except `[5,5]`,
which is `{5}`. An end at `infinity` or `-infinity` is no end, whichever its bracket, and with both the
interval is all the real numbers, `R`. `{1, 3}` is a set of numbers, a number alone is the set of it,
and `R` and `emptyset` are all the real numbers and none. Whatever isn't a subset of the real numbers
that can be worked out, as one with a letter for an end, is a blank, and so is one with nothing written.
Content that isn't one has a warning at the `<subsetOfReals>`, as content that can't be read has
(DIAGNOSTICS-2.1), or an info there, at load, where the content reads a value a reader enters
(DIAGNOSTICS-2.9).

```yaml case
name: intervals, open and closed
doenetML: |
    <p><subsetOfReals>(4,5)</subsetOfReals> | <subsetOfReals>[4,5]</subsetOfReals> | <subsetOfReals>(4,5]</subsetOfReals> | <subsetOfReals>[4,5)</subsetOfReals></p>
    <p><subsetOfReals>(5,4)</subsetOfReals> | <subsetOfReals>[5,4]</subsetOfReals> | <subsetOfReals>(5,5)</subsetOfReals> | <subsetOfReals>[5,5]</subsetOfReals> | <subsetOfReals>(5,5]</subsetOfReals> | <subsetOfReals>[5,5)</subsetOfReals></p>
expect:
    shows: |-
        (4,5) | [4,5] | (4,5] | [4,5)
        \varnothing | \varnothing | \varnothing | \{ 5 \} | \varnothing | \varnothing
```

```yaml case
name: intervals to infinity, whichever the bracket
doenetML: |
    <p><subsetOfReals>(4,infinity)</subsetOfReals> | <subsetOfReals>[4,infinity]</subsetOfReals> | <subsetOfReals>(-infinity,5)</subsetOfReals> | <subsetOfReals>[-infinity,5]</subsetOfReals></p>
    <p><subsetOfReals>(4,-infinity)</subsetOfReals> | <subsetOfReals>[infinity,5]</subsetOfReals> | <subsetOfReals>(-infinity,infinity)</subsetOfReals> | <subsetOfReals>[-infinity,infinity]</subsetOfReals></p>
expect:
    shows: |-
        (4,\infty) | [4,\infty) | (-\infty,5) | (-\infty,5]
        \varnothing | \varnothing | R | R
```

```yaml case
name: numbers, R and the empty set, and what is a blank
doenetML: |
    <p><subsetOfReals>{5}</subsetOfReals> | <subsetOfReals>5</subsetOfReals> | <subsetOfReals>{1,3}</subsetOfReals> | <subsetOfReals>R</subsetOfReals> | <subsetOfReals>emptyset</subsetOfReals></p>
    <p><subsetOfReals>(a,b)</subsetOfReals> | <subsetOfReals>{a}</subsetOfReals> | <subsetOfReals>x</subsetOfReals></p>
expect:
    shows: |-
        \{ 5 \} | \{ 5 \} | \{ 1 \} \cup \{ 3 \} | R | \varnothing
        ＿ | ＿ | ＿
    diagnostics:
        - { level: warning, marks: '<subsetOfReals>(a,b)</subsetOfReals>' }
        - { level: warning, marks: '<subsetOfReals>{a}</subsetOfReals>' }
        - { level: warning, marks: '<subsetOfReals>x</subsetOfReals>' }
expectedFailures:
    js:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals>(a,b)</subsetOfReals>"'
            - 'after the load: no warning at "<subsetOfReals>{a}</subsetOfReals>"'
            - 'after the load: no warning at "<subsetOfReals>x</subsetOfReals>"'
    cells:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals>(a,b)</subsetOfReals>"'
            - 'after the load: no warning at "<subsetOfReals>{a}</subsetOfReals>"'
            - 'after the load: no warning at "<subsetOfReals>x</subsetOfReals>"'
```

```yaml case
name: one from an input is a blank while the input holds no subset, with an info at it at load
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="i" prefill="(1,2)"/><mathInput name="n" prefill="1"/>
    <p name="p"><subsetOfReals>$i</subsetOfReals> | <subsetOfReals>($n,5)</subsetOfReals></p>
expect:
    showsOf: [{ name: p, shows: "(1,2) | (1,5)" }]
    diagnostics:
        - { level: info, marks: '<subsetOfReals>$i</subsetOfReals>' }
        - { level: info, marks: '<subsetOfReals>($n,5)</subsetOfReals>' }
steps:
    - { do: typeMath, name: i, value: "(a,b)", expect: { showsOf: [{ name: p, shows: "＿ | (1,5)" }] } }
    - { do: typeMath, name: n, value: "a", expect: { showsOf: [{ name: p, shows: "＿ | ＿" }] } }
    - { do: typeMath, name: i, value: "[3,4]", expect: { showsOf: [{ name: p, shows: "[3,4] | ＿" }] } }
expectedFailures:
    js:
        ref: "#5543"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<subsetOfReals>$i</subsetOfReals>"'
            - 'no info at "<subsetOfReals>($n,5)</subsetOfReals>"'
    cells:
        ref: "#5543"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<subsetOfReals>$i</subsetOfReals>"'
            - 'no info at "<subsetOfReals>($n,5)</subsetOfReals>"'
```

```yaml case
name: one with nothing written is a blank
doenetML: <p>[<subsetOfReals name="s"/>] [$s]</p>
expect: { shows: "[＿] [＿]" }
```

### subsetOfReals.operations: a union, an intersection or a complement of them

**Statement.** `union` (or `or`) and `intersect` combine subsets, and a power `c` or `C` is the complement
in the real numbers. The result is simplified: intervals that overlap are one, and so are two that meet
at a number one of them has (`(4,5] union (5,6]`, but not `(4,5) union (5,6)`); a number inside an
interval is part of it, and one at its open end closes it. The same may be written in LaTeX, with
`format="latex"`. A number in a union is the set of it, a reference to a number too.

```yaml case
name: unions and intersections, simplified
doenetML: |
    <p><subsetOfReals>(4,5) union (6,7)</subsetOfReals> | <subsetOfReals>(4,5) union (5,6)</subsetOfReals> | <subsetOfReals>(4,5] union (5,6]</subsetOfReals> | <subsetOfReals>(4,8) union (5,7)</subsetOfReals></p>
    <p><subsetOfReals>(4,6) union {4}</subsetOfReals> | <subsetOfReals>(4,6) union {5}</subsetOfReals> | <subsetOfReals>(4,6) union {7}</subsetOfReals> | <subsetOfReals>(4,5) union (5,6) union {5}</subsetOfReals> | <subsetOfReals>(-infinity,5) union (2,infinity)</subsetOfReals></p>
    <p><subsetOfReals>(4,5) intersect (6,7)</subsetOfReals> | <subsetOfReals>(4,5] intersect [5,6]</subsetOfReals> | <subsetOfReals>(4,6) intersect (5,7)</subsetOfReals> | <subsetOfReals>(4,6) intersect {5}</subsetOfReals> | <subsetOfReals>(4,6) intersect {4}</subsetOfReals> | <subsetOfReals>(-infinity,5] intersect [2,infinity)</subsetOfReals></p>
expect:
    shows: |-
        (4,5) \cup (6,7) | (4,5) \cup (5,6) | (4,6] | (4,8)
        [4,6) | (4,6) | (4,6) \cup \{ 7 \} | (4,6) | R
        \varnothing | \{ 5 \} | (5,6) | \{ 5 \} | \varnothing | [2,5]
```

```yaml case
name: unions and intersections in LaTeX
doenetML: |
    <p><subsetOfReals format="latex">(4,5) \cup (6,7)</subsetOfReals> | <subsetOfReals format="latex">(4,5) \cup (5,6)</subsetOfReals> | <subsetOfReals format="latex">(4,5] \cup (5,6]</subsetOfReals> | <subsetOfReals format="latex">(4,8) \cup (5,7)</subsetOfReals></p>
    <p><subsetOfReals format="latex">(4,6) \cup {4}</subsetOfReals> | <subsetOfReals format="latex">(4,6) \cup {5}</subsetOfReals> | <subsetOfReals format="latex">(4,6) \cup {7}</subsetOfReals> | <subsetOfReals format="latex">(4,5) \cup (5,6) \cup {5}</subsetOfReals> | <subsetOfReals format="latex">(-\infty,5) \cup (2,\infty)</subsetOfReals></p>
    <p><subsetOfReals format="latex">(4,5) \cap (6,7)</subsetOfReals> | <subsetOfReals format="latex">(4,5] \cap [5,6]</subsetOfReals> | <subsetOfReals format="latex">(4,6) \cap (5,7)</subsetOfReals> | <subsetOfReals format="latex">(4,6) \cap {5}</subsetOfReals> | <subsetOfReals format="latex">(4,6) \cap {4}</subsetOfReals> | <subsetOfReals format="latex">(-\infty,5] \cap [2,\infty)</subsetOfReals></p>
expect:
    shows: |-
        (4,5) \cup (6,7) | (4,5) \cup (5,6) | (4,6] | (4,8)
        [4,6) | (4,6) | (4,6) \cup \{ 7 \} | (4,6) | R
        \varnothing | \{ 5 \} | (5,6) | \{ 5 \} | \varnothing | [2,5]
```

```yaml case
name: complements
doenetML: |
    <p><subsetOfReals>(4,5)^c</subsetOfReals> | <subsetOfReals>(4,5)^C</subsetOfReals> | <subsetOfReals>(4,5]^c</subsetOfReals> | <subsetOfReals>[4,5]^c</subsetOfReals> | <subsetOfReals>{4}^c</subsetOfReals></p>
    <p><subsetOfReals>((4,5) union (5,6))^c</subsetOfReals> | <subsetOfReals>(4,6)^c or (5,7)^c</subsetOfReals> | <subsetOfReals>R^c</subsetOfReals> | <subsetOfReals>emptyset^c</subsetOfReals></p>
expect:
    shows: |-
        (-\infty,4] \cup [5,\infty) | (-\infty,4] \cup [5,\infty) | (-\infty,4] \cup (5,\infty) | (-\infty,4) \cup (5,\infty) | (-\infty,4) \cup (4,\infty)
        (-\infty,4] \cup \{ 5 \} \cup [6,\infty) | (-\infty,5] \cup [6,\infty) | \varnothing | R
```

```yaml case
name: one made from numbers and another subset by reference
doenetML: |
    <number name="a">-9</number> <number name="b">-6</number>
    <p name="p"><subsetOfReals name="S">($a,$b) union (-1,8)</subsetOfReals> | <subsetOfReals>$S union $a union $b union 8</subsetOfReals></p>
expect: { showsOf: [{ name: p, shows: "(-9,-6) \\cup (-1,8) | [-9,-6] \\cup (-1,8]" }] }
```

### subsetOfReals.inequalities: an inequality in its variable is the numbers it holds for

**Statement.** An inequality, an equation or `!=` between the variable itself and numbers or infinities is
the set of the numbers it holds for, and so is a membership of the variable: `x elementof (4,5)`, `(4,5) containselement x` and their
negations. `and` and `or` combine them. `variable` names the variable, `x` when it isn't written; one
in another variable is a blank. A `variable` that isn't a symbol is an error at it, read as not
written, and an empty one is read as not written with a warning (DIAGNOSTICS-2.8); one a reader enters,
which may not be a symbol, has an info at it, at load (DIAGNOSTICS-2.9). Set notation names its own
variable: `{t | t > 4}`.

```yaml case
name: inequalities and equations
doenetML: |
    <p><subsetOfReals>4 &lt; x &lt; 5</subsetOfReals> | <subsetOfReals>4 &lt;= x &lt;= 5</subsetOfReals> | <subsetOfReals>4 &lt; x &lt;= 5</subsetOfReals> | <subsetOfReals>x &gt; 4</subsetOfReals> | <subsetOfReals>x &gt;= 4</subsetOfReals> | <subsetOfReals>x &lt; 5</subsetOfReals> | <subsetOfReals>5 &gt; x</subsetOfReals></p>
    <p><subsetOfReals>infinity &gt; x &gt; 4</subsetOfReals> | <subsetOfReals>-infinity &lt;= x &lt;= 5</subsetOfReals> | <subsetOfReals>x &lt; -infinity</subsetOfReals> | <subsetOfReals>x &gt; infinity</subsetOfReals> | <subsetOfReals>-infinity &lt; x &lt; infinity</subsetOfReals></p>
    <p><subsetOfReals>5 &lt; x &lt; 4</subsetOfReals> | <subsetOfReals>5 &lt;= x &lt;= 5</subsetOfReals> | <subsetOfReals>5 &lt;= x &lt; 5</subsetOfReals></p>
    <p><subsetOfReals>x != 6</subsetOfReals> | <subsetOfReals>6 != x</subsetOfReals> | <subsetOfReals>x != infinity</subsetOfReals> | <subsetOfReals>x = 5</subsetOfReals> | <subsetOfReals>x = infinity</subsetOfReals> | <subsetOfReals>x &lt; a</subsetOfReals> | <subsetOfReals>x = a</subsetOfReals></p>
expect:
    shows: |-
        (4,5) | [4,5] | (4,5] | (4,\infty) | [4,\infty) | (-\infty,5) | (-\infty,5)
        (4,\infty) | (-\infty,5] | \varnothing | \varnothing | R
        \varnothing | \{ 5 \} | \varnothing
        (-\infty,6) \cup (6,\infty) | (-\infty,6) \cup (6,\infty) | R | \{ 5 \} | \varnothing | ＿ | ＿
    diagnostics:
        - { level: warning, marks: '<subsetOfReals>x &lt; a</subsetOfReals>' }
        - { level: warning, marks: '<subsetOfReals>x = a</subsetOfReals>' }
expectedFailures:
    js:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals>x &lt; a</subsetOfReals>"'
            - 'after the load: no warning at "<subsetOfReals>x = a</subsetOfReals>"'
    cells:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals>x &lt; a</subsetOfReals>"'
            - 'after the load: no warning at "<subsetOfReals>x = a</subsetOfReals>"'
```

```yaml case
name: in another variable, which it has to be written in
doenetML: |
    <p><subsetOfReals variable="q">4 &lt; q &lt; 5</subsetOfReals> | <subsetOfReals variable="q">q &gt;= 4</subsetOfReals> | <subsetOfReals variable="q">q != 6</subsetOfReals> | <subsetOfReals variable="q">q = 5</subsetOfReals> | <subsetOfReals variable="q">x &gt; 4</subsetOfReals> | <subsetOfReals variable="q">q elementof (4,5)</subsetOfReals> | <subsetOfReals variable="q">x elementof (4,5)</subsetOfReals></p>
expect:
    shows: |-
        (4,5) | [4,\infty) | (-\infty,6) \cup (6,\infty) | \{ 5 \} | ＿ | (4,5) | ＿
    diagnostics:
        - { level: warning, marks: '<subsetOfReals variable="q">x &gt; 4</subsetOfReals>' }
        - { level: warning, marks: '<subsetOfReals variable="q">x elementof (4,5)</subsetOfReals>' }
expectedFailures:
    js:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals variable=\"q\">x &gt; 4</subsetOfReals>"'
            - 'after the load: no warning at "<subsetOfReals variable=\"q\">x elementof (4,5)</subsetOfReals>"'
    cells:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals variable=\"q\">x &gt; 4</subsetOfReals>"'
            - 'after the load: no warning at "<subsetOfReals variable=\"q\">x elementof (4,5)</subsetOfReals>"'
```

```yaml case
name: in set notation, by its own variable
doenetML: |
    <p><subsetOfReals>{q | 4 &lt; q &lt; 5}</subsetOfReals> | <subsetOfReals>{q | q &gt;= 4}</subsetOfReals> | <subsetOfReals>{q | q != 6}</subsetOfReals> | <subsetOfReals>{q | q = 5}</subsetOfReals> | <subsetOfReals>{q | x &gt; 4}</subsetOfReals> | <subsetOfReals>{x | 5 &lt; x &lt; 4}</subsetOfReals></p>
expect:
    shows: |-
        (4,5) | [4,\infty) | (-\infty,6) \cup (6,\infty) | \{ 5 \} | ＿ | \varnothing
    diagnostics: [{ level: warning, marks: '<subsetOfReals>{q | x &gt; 4}</subsetOfReals>' }]
expectedFailures:
    js:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals>{q | x &gt; 4}</subsetOfReals>"'
    cells:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals>{q | x &gt; 4}</subsetOfReals>"'
```

```yaml case
name: and and or
doenetML: |
    <p><subsetOfReals>(4 &lt; x &lt; 5) or (6 &lt; x &lt; 7)</subsetOfReals> | <subsetOfReals>(4 &lt; x &lt; 5) or (5 &lt; x &lt; 6)</subsetOfReals> | <subsetOfReals>(4 &lt; x &lt; 6) or (x = 4)</subsetOfReals> | <subsetOfReals>(x &lt; 5) or (x &gt; 2)</subsetOfReals> | <subsetOfReals>(x != 5) or (4 &lt; x &lt; 10)</subsetOfReals></p>
    <p><subsetOfReals>(4 &lt; x &lt; 5) and (6 &lt; x &lt; 7)</subsetOfReals> | <subsetOfReals>(4 &lt; x &lt;= 5) and (5 &lt;= x &lt;= 6)</subsetOfReals> | <subsetOfReals>(x &lt; 5) and (x &gt;= 2)</subsetOfReals> | <subsetOfReals>(x != 5) and (4 &lt; x &lt; 10)</subsetOfReals></p>
expect:
    shows: |-
        (4,5) \cup (6,7) | (4,5) \cup (5,6) | [4,6) | R | R
        \varnothing | \{ 5 \} | [2,5) | (4,5) \cup (5,10)
```

```yaml case
name: as the set the variable is in, or isn't in
doenetML: |
    <p><subsetOfReals>x elementof (4,5) union (6,7)</subsetOfReals> | <subsetOfReals>x elementof (4,6) union {4}</subsetOfReals> | <subsetOfReals>(4,5) union (6,7) containselement x</subsetOfReals> | <subsetOfReals>(4,6) intersect {5} containselement x</subsetOfReals> | <subsetOfReals>x notelementof (4,5)</subsetOfReals></p>
expect:
    shows: |-
        (4,5) \cup (6,7) | [4,6) | (4,5) \cup (6,7) | \{ 5 \} | (-\infty,4] \cup [5,\infty)
```

```yaml case
name: as the set the variable is in, in LaTeX
doenetML: |
    <p><subsetOfReals format="latex">x \in (4,5) \cup (6,7)</subsetOfReals> | <subsetOfReals format="latex">(4,5] \cup (5,6] \ni x</subsetOfReals> | <subsetOfReals format="latex">x \notin [9,\infty)</subsetOfReals> | <subsetOfReals format="latex">(-\infty,-2) \not\ni x</subsetOfReals> | <subsetOfReals format="latex">\{1\}^c \cap \{v \mid v \ge 1\}</subsetOfReals></p>
expect:
    shows: |-
        (4,5) \cup (6,7) | (4,6] | (-\infty,9) | [-2,\infty) | (1,\infty)
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a variable that isn't a symbol, or is empty, is read as not written, with an error or a warning at it
doenetML: <p name="p"><subsetOfReals variable="3">x &gt; 1</subsetOfReals> | <subsetOfReals variable="">x &gt; 1</subsetOfReals></p>
expect:
    showsOf: [{ name: p, shows: "(1,\\infty) ⟦⟧ | (1,\\infty)" }]
    diagnostics:
        - { level: error, marks: 'variable="3"' }
        - { level: warning, marks: 'variable=""' }
expectedFailures:
    js:
        ref: "#5478, #2825"
        reason: "a blank for each, with a warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "variable=\"3\""'
            - 'after the load: unexpected warning doenet-w0017 at "variable=\"3\""'
    cells:
        ref: "#5478"
        reason: "a blank for the number, with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "variable=\"3\""'
```

## Showing it

### subsetOfReals.display-mode: shown as intervals, or as inequalities in its variable

**Statement.** `displayMode` is `intervals`, the default, or `inequalities`, which shows the subset as
what its variable satisfies: an interval as an inequality, with `or` between two, all the real numbers as
`x ∈ R`, and the empty set as `x ∈ ∅`. It may be a reference, which it follows (ATTRIBUTES-1.2). Another
value is an error at the attribute, read as not written (DIAGNOSTICS-2.8). Its `points` and
its `intervals` are the same either way, and so is a subset written from it in the same `variable`. A
comparison reads the set, whatever the `displayMode` and the `variable`: with `$s` the set `(4,5)`,
`4.5 elementof $s` is true, and `$s` equals `(4,5)`. An inequality in the subset's variable is the set it
holds for there too: `$s = (4 < x < 5)` is true.

```yaml case
name: intervals as inequalities
doenetML: |
    <p><subsetOfReals displayMode="inequalities">(4,5)</subsetOfReals> | <subsetOfReals displayMode="inequalities">[4,5]</subsetOfReals> | <subsetOfReals displayMode="inequalities">(4,5]</subsetOfReals> | <subsetOfReals displayMode="inequalities">[4,infinity)</subsetOfReals> | <subsetOfReals displayMode="inequalities">(-infinity,5)</subsetOfReals></p>
    <p><subsetOfReals displayMode="inequalities">(5,4)</subsetOfReals> | <subsetOfReals displayMode="inequalities">(-infinity,infinity)</subsetOfReals> | <subsetOfReals displayMode="inequalities">(1,3) union (6,infinity)</subsetOfReals> | <subsetOfReals displayMode="inequalities">(a,b)</subsetOfReals></p>
expect:
    shows: |-
        4 < x < 5 | 4 \le x \le 5 | 4 < x \le 5 | x \ge 4 | x < 5
        x \in \varnothing | x \in R | (1 < x < 3) \lor (x > 6) | ＿
    diagnostics:
        - { level: warning, marks: '<subsetOfReals displayMode="inequalities">(a,b)</subsetOfReals>' }
expectedFailures:
    js:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals displayMode=\"inequalities\">(a,b)</subsetOfReals>"'
    cells:
        ref: "#5543"
        reason: "no warning at content that isn't a subset"
        fails:
            - 'after the load: no warning at "<subsetOfReals displayMode=\"inequalities\">(a,b)</subsetOfReals>"'
```

```yaml case
name: as inequalities in the variable it names
doenetML: |
    <p><subsetOfReals displayMode="inequalities" variable="v">(4,5)</subsetOfReals> | <subsetOfReals displayMode="inequalities" variable="v">[5,5]</subsetOfReals> | <subsetOfReals displayMode="inequalities" variable="v">(5,4)</subsetOfReals> | <subsetOfReals displayMode="inequalities" variable="v">(-infinity,infinity)</subsetOfReals></p>
expect:
    shows: |-
        4 < v < 5 | v = 5 | v \in \varnothing | v \in R
```

```yaml case
name: one shown as inequalities has the points and the intervals it has otherwise, and so does one written from it
doenetML: <p><subsetOfReals name="s" displayMode="inequalities">(4,5)</subsetOfReals> | $s.points | $s.intervals | <subsetOfReals>$s</subsetOfReals></p>
expect: { shows: "4 < x < 5 | 4, 5 | (4,5) | (4,5)" }
```

```yaml case
name: one shown as inequalities is the set in a comparison, whatever its variable
doenetML: |
    <setup><subsetOfReals name="s" displayMode="inequalities">(4,5)</subsetOfReals><subsetOfReals name="t">(4,5)</subsetOfReals><subsetOfReals name="z" displayMode="inequalities" variable="q">(4,5)</subsetOfReals></setup>
    <p><boolean>4.5 elementof $s</boolean> <boolean>5 elementof $s</boolean> <boolean>5 notelementof $s</boolean> <boolean>4.5 notelementof $s</boolean></p>
    <p><boolean>$s = $t</boolean> <boolean>$s = (4,5)</boolean> <boolean>$s != $t</boolean> <boolean>$z = $s</boolean> <boolean>4.5 elementof $z</boolean></p>
expect:
    shows: |-
        true false true false
        true true false true true
expectedFailures:
    js:
        ref: "#5542"
        reason: "a comparison reads the inequality"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5542"
        reason: "a comparison reads the inequality"
        fails:
            - "after the load: shows"
```

```yaml case
name: one shown as inequalities equals the inequality in its variable that holds for it, and no other
doenetML: |
    <setup><subsetOfReals name="s" displayMode="inequalities">(4,5)</subsetOfReals><subsetOfReals name="q" displayMode="inequalities" variable="q">(4,5)</subsetOfReals></setup>
    <p><boolean>$s = (4 &lt; x &lt; 5)</boolean> <boolean>$s != (4 &lt; x &lt; 5)</boolean> <boolean>$s = (4 &lt; x &lt; 6)</boolean> <boolean>$s = (4 &lt;= x &lt; 5)</boolean> <boolean>$q = (4 &lt; q &lt; 5)</boolean></p>
expect: { shows: "true false false false true" }
```

```yaml case
name: the inequality in its variable is the set, however it is written, and whether it is shown as intervals or as inequalities
doenetML: |
    <setup><subsetOfReals name="s" displayMode="inequalities">(4,5)</subsetOfReals><subsetOfReals name="t">(4,5)</subsetOfReals></setup>
    <p><boolean>$s = (5 &gt; x &gt; 4)</boolean> <boolean>$t = (4 &lt; x &lt; 5)</boolean> <boolean>$t = (4 &lt; x &lt; 6)</boolean></p>
expect: { shows: "true true false" }
expectedFailures:
    js:
        ref: "#5542"
        reason: "the inequality is compared as it is written, not as the set"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5542"
        reason: "the inequality is compared as it is written, not as the set"
        fails:
            - "after the load: shows"
```

```yaml case
name: a display mode that isn't one is an error at it, and it is shown as intervals
principle: DIAGNOSTICS-2.8
doenetML: <p><subsetOfReals displayMode="bad">(1,2)</subsetOfReals></p>
expect: { shows: "(1,2) ⟦⟧", diagnostics: [{ level: error, marks: 'displayMode="bad"' }] }
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "an info at the tag, not an error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "displayMode=\"bad\""'
            - 'after the load: unexpected info doenet-i0048 at "<subsetOfReals displayMode=\"bad\">(1,2)</subsetOfReals>"'
```

```yaml case
principle: [ATTRIBUTES-1.2, DIAGNOSTICS-2.9]
name: the variable, the subset and the display mode from inputs
doenetML: |
    <mathInput name="v" prefill="x"/><mathInput name="i" prefill="x > 1"/>
    <choiceInput name="m" preselectChoice="1"><choice>intervals</choice><choice>inequalities</choice></choiceInput>
    <p name="p"><subsetOfReals name="r" variable="$v" displayMode="$m">$i</subsetOfReals></p>
expect: { showsOf: [{ name: p, shows: "(1,\\infty)" }], diagnostics: [{ level: info, marks: 'variable="$v"' }, { level: info, marks: '<subsetOfReals name="r" variable="$v" displayMode="$m">$i</subsetOfReals>' }] }
steps:
    - { do: choose, name: m, index: 2, expect: { showsOf: [{ name: p, shows: "x > 1" }] } }
    - { do: typeMath, name: v, value: "y", expect: { showsOf: [{ name: p, shows: ＿ }] } }
    - { do: typeMath, name: i, value: "y>1", expect: { showsOf: [{ name: p, shows: "y > 1" }] } }
    - { do: choose, name: m, index: 1, expect: { showsOf: [{ name: p, shows: "(1,\\infty)" }] } }
    - { do: typeMath, name: i, value: "y \\ne 1", expect: { showsOf: [{ name: p, shows: "(-\\infty,1) \\cup (1,\\infty)" }] } }
    - { do: typeMath, name: i, value: "(y>1)\\land(y<3)\\lor(y>6)", expect: { showsOf: [{ name: p, shows: "(1,3) \\cup (6,\\infty)" }] } }
    - { do: choose, name: m, index: 2, expect: { showsOf: [{ name: p, shows: "(1 < y < 3) \\lor (y > 6)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(1 < y < 3) \\lor (y > 6)" }] } }
expectedFailures:
    js:
        ref: "#5543, #3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "variable=\"$v\""'
            - 'no info at "<subsetOfReals name=\"r\" variable=\"$v\" displayMode=\"$m\">$i</subsetOfReals>"'
    cells:
        ref: "#5469, #5543, #5180"
        reason: "the display mode isn't followed, with a warning, and no info at load where a reader could cause it"
        fails:
            - 'no info at "variable=\"$v\""'
            - 'no info at "<subsetOfReals name=\"r\" variable=\"$v\" displayMode=\"$m\">$i</subsetOfReals>"'
            - 'unexpected warning cells-unsupported-attribute at "<subsetOfReals name=\"r\" variable=\"$v\" displayMode=\"$m\">$i</subsetOfReals>"'
            - "after step 1 (choose): p shows"
            - "after step 3 (typeMath): p shows"
            - "after step 7 (choose): p shows"
            - "after step 8 (reload): p shows"
```

### subsetOfReals.one-point: as inequalities, a set of one point is the variable equal to it

**Statement.** With `displayMode="inequalities"`, a set of one point is shown with the variable
first: `{2}` is `x = 2`.

```yaml case
name: a set of one point as an inequality
doenetML: <p name="p"><subsetOfReals displayMode="inequalities">{2}</subsetOfReals></p>
expect: { showsOf: [{ name: p, shows: "x = 2" }] }
```

## Properties

### subsetOfReals.properties: its intervals, its isolated points and the points where it ends

**Statement.** `points` lists, in order, the numbers where the subset begins, ends or has a gap, and
its isolated points; `pointsClosed` says of each whether it is in the subset. `intervals` lists the
intervals it is made of, and `isolatedPoints` the numbers in it that are in no interval of it. Each is
an empty list where there is none (PROPERTIES-1.1).

```yaml case
name: the points and intervals of the empty set, an interval, one with an isolated point, one with a gap, and R
doenetML: |
    <setup><subsetOfReals name="e">emptyset</subsetOfReals><subsetOfReals name="i">[-1,2)</subsetOfReals><subsetOfReals name="s">(-1,2] union {-5}</subsetOfReals><subsetOfReals name="g">(-infinity,3) union (3,infinity)</subsetOfReals><subsetOfReals name="r">R</subsetOfReals></setup>
    <p>[$e.points] [$e.pointsClosed] [$e.intervals] [$e.isolatedPoints]</p>
    <p>[$i.points] [$i.pointsClosed] [$i.intervals] [$i.isolatedPoints]</p>
    <p>[$s.points] [$s.pointsClosed] [$s.intervals] [$s.isolatedPoints]</p>
    <p>[$g.points] [$g.pointsClosed] [$g.intervals] [$g.isolatedPoints]</p>
    <p>[$r.points] [$r.pointsClosed] [$r.intervals] [$r.isolatedPoints]</p>
expect:
    shows: |-
        [] [] [] []
        [-1, 2] [true, false] [[-1,2)] []
        [-5, -1, 2] [true, false, true] [(-1,2]] [-5]
        [3] [false] [(-\infty,3), (3,\infty)] []
        [] [] [(-\infty,\infty)] []
expectedFailures:
    cells:
        ref: "#5470"
        reason: "the booleans of pointsClosed show as maths"
        fails:
            - "after the load: shows"
```

## Changing it

### subsetOfReals.change: a subset typed for it goes to what it is written from

**Statement.** An input bound to a subset, to its `value`, or to one that holds either alone or
extends either changes what the first is written from (INTERACTION-1.2). One worked out from
another, as `$a union {9}`, takes no change (INTERACTION-2.2). What is typed may be in any form a
subset is written in, and becomes the subset it is: `x ≥ 3` typed is `[3,∞)` in every other input
bound to it. An input cleared makes it a blank. What isn't a subset, as `x`, typed for one written
in place, is refused: the subset stays, and the input shows it again, as for a point
(INTERACTION-1.1). One written in place has no info at load for an input bound to it, though
clearing the input makes it a blank, as a point written in place has none. A change is kept through
a reload (SAVING-2.1).

```yaml case
name: a subset written in place, or with a number in it, takes the subset typed or written by a button
principle: INTERACTION-1.2
doenetML: |
    <mathInput name="m" prefill="1"/>
    <p name="p"><subsetOfReals name="a">(0,1)</subsetOfReals> | <subsetOfReals name="b">($m,5)</subsetOfReals> | $m</p>
    <mathInput name="ia" bindValueTo="$a"/><mathInput name="ib" bindValueTo="$b"/><updateValue name="u" target="$a" newValue="(6,7)"/>
expect: { showsOf: [{ name: p, shows: "(0,1) | (1,5) | 1" }], diagnostics: [{ level: info, marks: '<subsetOfReals name="b">($m,5)</subsetOfReals>' }] }
steps:
    - { do: typeMath, name: ia, value: "(2,3)", expect: { showsOf: [{ name: p, shows: "(2,3) | (1,5) | 1" }] } }
    - { do: typeMath, name: ib, value: "(3,5)", expect: { showsOf: [{ name: p, shows: "(2,3) | (3,5) | 3" }] } }
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "(6,7) | (3,5) | 3" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(6,7) | (3,5) | 3" }] } }
expectedFailures:
    js:
        ref: "#5543"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<subsetOfReals name=\"b\">($m,5)</subsetOfReals>"'
    cells:
        ref: "#5493, #5543"
        reason: "the change is refused, with an info at the button once it is clicked, and no info at load where a reader could cause it"
        fails:
            - 'no info at "<subsetOfReals name=\"b\">($m,5)</subsetOfReals>"'
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (click): p shows"
            - 'after step 3 (click): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$a\" newValue=\"(6,7)\"/>"'
            - "after step 4 (reload): p shows"
```

```yaml case
name: one written in place, with an input bound to it, has no diagnostic
doenetML: |
    <p name="p"><subsetOfReals name="a">(0,1)</subsetOfReals></p><mathInput name="i" bindValueTo="$a"/>
expect: { showsOf: [{ name: p, shows: "(0,1)" }], diagnostics: [] }
steps:
    - { do: typeMath, name: i, value: "(4,5)", expect: { showsOf: [{ name: p, shows: "(4,5)" }], diagnostics: [] } }
expectedFailures:
    cells:
        ref: "#5493"
        reason: "the change is refused"
        fails:
            - "after step 1 (typeMath): p shows"
```

```yaml case
principle: INTERACTION-1.1
name: what isn't a subset, typed for one written in place, is refused, and an input cleared makes it a blank
doenetML: |
    <p name="p"><subsetOfReals name="a">(0,1)</subsetOfReals></p><mathInput name="i" bindValueTo="$a"/><mathInput name="j" bindValueTo="$a.value"/>
expect: { showsOf: [{ name: p, shows: "(0,1)" }], diagnostics: [] }
steps:
    - { do: typeMath, name: i, value: "x", expect: { showsOf: [{ name: p, shows: "(0,1)" }, { name: i, shows: "[(0,1)]" }] } }
    - { do: typeMath, name: i, value: "(2,3)", expect: { showsOf: [{ name: p, shows: "(2,3)" }] } }
    - { do: typeMath, name: j, value: "q+1", expect: { showsOf: [{ name: p, shows: "(2,3)" }, { name: j, shows: "[(2,3)]" }] } }
    - { do: typeMath, name: i, value: "", expect: { showsOf: [{ name: p, shows: "＿" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "＿" }] } }
expectedFailures:
    js:
        ref: "#5593"
        reason: "what isn't a subset makes it a blank"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): i shows"
            - "after step 3 (typeMath): p shows"
            - "after step 3 (typeMath): j shows"
    cells:
        ref: "#5493"
        reason: "the change is refused"
        fails:
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
            - "after step 3 (typeMath): j shows"
            - "after step 4 (typeMath): p shows"
            - "after step 5 (reload): p shows"
```

```yaml case
name: a subset typed in any form, for it, an extend of it, of its value, or one written from it
doenetML: |
    <mathInput name="i0" prefill="(0,1)"/>
    <p name="p"><subsetOfReals name="a">$i0</subsetOfReals> | <subsetOfReals extend="$a" name="b"/> | <subsetOfReals extend="$a.value" name="c"/> | <subsetOfReals name="d">$a</subsetOfReals></p>
    <mathInput name="i1" bindValueTo="$a"/><mathInput name="i2" bindValueTo="$b"/><mathInput name="i3" bindValueTo="$c"/><mathInput name="i4" bindValueTo="$d"/>
expect: { showsOf: [{ name: p, shows: "(0,1) | (0,1) | (0,1) | (0,1)" }], diagnostics: [{ level: info, marks: '<subsetOfReals name="a">$i0</subsetOfReals>' }, { level: info, marks: '<subsetOfReals name="d">$a</subsetOfReals>' }] }
steps:
    - do: typeMath
      name: i0
      value: "x \\ge 3"
      expect: { showsOf: [{ name: p, shows: "[3,\\infty) | [3,\\infty) | [3,\\infty) | [3,\\infty)" }, { name: i0, shows: "[x \\ge 3]" }, { name: i1, shows: "[[3,\\infty)]" }, { name: i4, shows: "[[3,\\infty)]" }] }
    - do: typeMath
      name: i1
      value: "\\{q\\mid q=5\\}"
      expect: { showsOf: [{ name: p, shows: "\\{ 5 \\} | \\{ 5 \\} | \\{ 5 \\} | \\{ 5 \\}" }, { name: i0, shows: "[\\{ 5 \\}]" }] }
    - do: typeMath
      name: i2
      value: "[-\\infty, 3)"
      expect: { showsOf: [{ name: p, shows: "(-\\infty,3) | (-\\infty,3) | (-\\infty,3) | (-\\infty,3)" }] }
    - do: typeMath
      name: i3
      value: "x\\in \\emptyset"
      expect: { showsOf: [{ name: p, shows: "\\varnothing | \\varnothing | \\varnothing | \\varnothing" }] }
    - do: typeMath
      name: i4
      value: "x \\ne -6"
      expect: { showsOf: [{ name: p, shows: "(-\\infty,-6) \\cup (-6,\\infty) | (-\\infty,-6) \\cup (-6,\\infty) | (-\\infty,-6) \\cup (-6,\\infty) | (-\\infty,-6) \\cup (-6,\\infty)" }] }
    - do: typeMath
      name: i1
      value: ""
      expect: { showsOf: [{ name: p, shows: "＿ | ＿ | ＿ | ＿" }] }
    - do: reload
      expect: { showsOf: [{ name: p, shows: "＿ | ＿ | ＿ | ＿" }] }
expectedFailures:
    js:
        ref: "#5543"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<subsetOfReals name=\"a\">$i0</subsetOfReals>"'
            - 'no info at "<subsetOfReals name=\"d\">$a</subsetOfReals>"'
    cells:
        ref: "#5543"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<subsetOfReals name=\"a\">$i0</subsetOfReals>"'
            - 'no info at "<subsetOfReals name=\"d\">$a</subsetOfReals>"'
```

### subsetOfReals.from-input: one extending a `<subsetOfRealsInput>` is what the input holds, in its variable

**Statement.** A `<subsetOfReals>` extending a `<subsetOfRealsInput>` is the subset the input holds,
with the input's `variable`, and follows it. An input bound to the `<subsetOfRealsInput>`, or to its
`subsetValue`, changes it.

```yaml case
name: the subset and the variable of an input
doenetML: |
    <subsetOfRealsInput name="S" variable="t" prefill="t > 0"/>
    <p name="p"><subsetOfReals extend="$S"/> | <subsetOfReals extend="$S" displayMode="inequalities"/> | $S</p>
expect: { showsOf: [{ name: p, shows: "(0,\\infty) | t > 0 | (0,\\infty)" }] }
```

```yaml case
name: a subset typed for the input, or for its subsetValue
doenetML: |
    <subsetOfRealsInput name="S"/>
    <p name="p"><subsetOfReals extend="$S"/></p>
    <mathInput name="a" bindValueTo="$S.subsetValue"/><mathInput name="b" bindValueTo="$S"/>
expect: { showsOf: [{ name: p, shows: "\\varnothing" }, { name: a, shows: "[\\varnothing]" }, { name: b, shows: "[\\varnothing]" }] }
steps:
    - do: typeMath
      name: a
      value: "\\{3\\}"
      expect: { showsOf: [{ name: p, shows: "\\{ 3 \\}" }, { name: a, shows: "[\\{ 3 \\}]" }, { name: b, shows: "[\\{ 3 \\}]" }] }
    - do: typeMath
      name: b
      value: "(0,1)"
      expect: { showsOf: [{ name: p, shows: "(0,1)" }, { name: a, shows: "[(0,1)]" }, { name: b, shows: "[(0,1)]" }] }
```

## Open items

- **What else a `<subsetOfReals>` does**: not stated yet, as what an end typed as `π` becomes in another
  input bound to it, an inequality that has to be solved (`2x < 4`, `x + 1 = 5`) and `not (x > 4)`, which both
  cores make a blank, a subset in another variable written from one shown as inequalities, a blank on both
  too, and what another math or a text reads of one shown as inequalities: on both cores it is the inequality,
  so with `displayMode="inequalities"` on `s`, `(4,5)`, `<math>$s</math>` is `4 < x < 5`.
