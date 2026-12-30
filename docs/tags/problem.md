# `<problem>`

What a `<problem>` does, with an `<exercise>` and an `<example>`, the titled blocks a document's
work is written in: its number, its title, the credit it holds, and the `<part>`s and `<task>`s it
is divided into. This is a tag spec ([README](README.md)): each statement has an id from what it
says, `problem.credit`, and under it the cases that check it, run on the JavaScript core and the
cells core. An `<exercise>` and an `<example>` are numbered and titled as a problem is, and so are an `<activity>`, a
`<question>` and a `<note>`, so their statements are here.

What problems share with other tags is stated by the principles, and checked there; a statement
here names the principle:

- titled blocks (a problem, an exercise, an example, a theorem, …) share one counter within their
  section, apart from the sections (PROPERTIES-2.2); `sectionNumber` is the number shown
  (PROPERTIES-1.4);
- a problem's credit is the weighted mean of what it holds, and a part with nothing to weigh
  carries no weight (ANSWERS-1.5); its check work is the `<answer>` spec's;
- a section's heading, depth, box and collapsing are the `<section>` spec's
  ([section.md](section.md)), and hold for a problem too.

A result reads as the principle cases do: `shows` is what the document shows, where an answer shows
as `[answer]`. A step that types into an answer's input names the input.

## Number and title

### problem.number: problems, exercises and examples share one counter

**Statement.** The problems, exercises and examples of a section are numbered on one counter, 1,
2, 3, … in the order shown, with the other titled blocks and apart from the sections, which have
their own (PROPERTIES-2.2). A problem in a `<problems>` is numbered among the problems there.

```yaml case
name: problems, exercises and examples share a counter, apart from sections
doenetML: |
    <problem name="a"><p>q</p></problem><exercise name="b"><p>e</p></exercise><example name="c"><p>x</p></example>
    <section name="s"><p>s</p></section><problem name="d"><p>q2</p></problem>
    <p>$a.sectionNumber $b.sectionNumber $c.sectionNumber $s.sectionNumber $d.sectionNumber</p>
expect: { shows: q e x s q2 1 2 3 1 4 }
```

```yaml case
name: problems in a problems are numbered among themselves
doenetML: <example><p>e</p></example><problems><problem name="a"><p>a</p></problem><problem name="b"><p>b</p></problem></problems><p>$a.sectionNumber $b.sectionNumber</p>
expect: { shows: e a b 1 2 }
```

### problem.title: a problem's title is its `<title>`, else its kind and number

**Statement.** As a section's title is (`section.title`): the text of its `<title>`, else the word
for its kind and its number, "Problem 1", "Exercise 2", "Example 3", "Activity 4". `$p.title` is the title.

```yaml case
name: a problem is headed as a section is, by its title or its kind and number
doenetML: <problem name="a"><title>X</title><p>q</p></problem><exercise name="b"><p>e</p></exercise>
expect:
    shows: X q e
    renders:
        a: { division: problem, heading: X, depth: 1 }
        b: { division: exercise, heading: Exercise 2, depth: 1 }
```

```yaml case
name: an untitled problem, exercise and example are titled by their kind and number
doenetML: |
    <problem name="a"><title>X</title><p>q</p></problem><exercise name="b"><p>e</p></exercise><example name="c"><p>x</p></example>
    <p>[$a.title] [$b.title] [$c.title]</p>
expect: { shows: "X q e x [X] [Exercise 2] [Example 3]" }
```

```yaml case
name: an activity, a question and a note are numbered with the problems, and titled by their kind and number
principle: PROPERTIES-2.2
doenetML: |
    <activity name="a"><p>a</p></activity><question name="b"><p>b</p></question><problem name="c"><p>c</p></problem><note name="d"><p>d</p></note><question name="e"><title>X</title><p>e</p></question>
    <p name="p">$a.title, $b.title, $c.title, $d.title, $e.title $e.sectionNumber</p>
expect:
    showsOf: [{ name: p, shows: "Activity 1, Question 2, Problem 3, Note 4, X 5" }]
    renders:
        a: { heading: Activity 1, depth: 1 }
        b: { heading: Question 2, depth: 1 }
        d: { heading: Note 4, depth: 1 }
        e: { heading: X, depth: 1 }
```

## Credit

### problem.credit: a problem holds the weighted credit of the answers in it, and counts as one part of the score around it

**Statement.** A problem's `creditAchieved` is the weighted mean of the credit of the answers in it,
each weighted by its `weight` (1 by default), as last submitted (ANSWERS-1.1, ANSWERS-1.5), and its
`percentCreditAchieved` that credit times 100, as a section's and a document's is. A
problem aggregates its scores: it counts as one part of the score around it, with a `weight` of its
own. So do an `<exercise>`, an `<activity>` and a `<question>`. A `<section>`, an `<example>` or a `<note>` counts as a part
only when it aggregates (`aggregateScores` or `sectionWideCheckWork`); otherwise its answers count individually
(ANSWERS-1.5, which checks it for a section).

```yaml case
name: a problem's credit is the weighted mean of its answers' credit
doenetML: |
    <problem name="pr">
        <answer name="a"><mathInput name="mi"/><award>x</award></answer>
        <answer name="b" weight="3"><mathInput name="mj"/><award>y</award></answer>
    </problem>
    <p>[$pr.creditAchieved]</p>
expect: { shows: "[answer] [answer] [0]" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "[answer] [answer] [0]" } }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] [0.25]" } }
    - { do: typeMath, name: mj, value: y, expect: { shows: "[answer] [answer] [0.25]" } }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] [1]" } }
```

```yaml case
name: a problem counts as one part of the document's score, with its weight
doenetML: |
    <document name="d">
    <problem name="p"><answer name="a"><mathInput name="mi"/><award>x</award></answer><answer name="b"><mathInput name="mj"/><award>y</award></answer></problem>
    <problem name="q" weight="3"><answer name="c"><mathInput name="mk"/><award>z</award></answer></problem>
    <p>[$p.creditAchieved] [$d.creditAchieved]</p>
    </document>
expect: { shows: "[answer] [answer] [answer] [0] [0]" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "[answer] [answer] [answer] [0] [0]" } }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] [answer] [0.5] [0.125]" } }
    - { do: typeMath, name: mk, value: z, expect: { shows: "[answer] [answer] [answer] [0.5] [0.125]" } }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] [0.5] [0.875]" } }
```

```yaml case
name: a section with aggregateScores counts as one part of the section or document it is in, by its weight, and the answers of one without count there on their own
principle: ANSWERS-1.5
doenetML: |
    <document name="d"><p><answer name="a1">1</answer></p>
    <section name="s" aggregateScores><answer name="a2">2</answer><answer name="a3" weight="2">3</answer></section>
    <section name="t" aggregateScores weight="2"><answer name="a4">4</answer>
    <subsection name="u" aggregateScores weight="3"><answer name="a5" weight="0.5">5</answer><answer name="a6">6</answer></subsection>
    <subsection><answer name="a7">7</answer><subsubsection name="w" aggregateScores><answer name="a8">8</answer></subsubsection></subsection></section>
    <p name="p">$d.percentCreditAchieved|$s.creditAchieved $t.creditAchieved $u.creditAchieved $w.creditAchieved</p></document>
expect: { showsOf: [{ name: p, shows: "0|0 0 0 0" }] }
steps:
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: submit, name: a3, expect: { showsOf: [{ name: p, shows: "16.7|0.667 0 0 0" }] } }
    - { do: typeMath, name: a6, value: "6", expect: {} }
    - { do: submit, name: a6, expect: { showsOf: [{ name: p, shows: "33.3|0.667 0.333 0.667 0" }] } }
    - { do: typeMath, name: a7, value: "7", expect: {} }
    - { do: submit, name: a7, expect: { showsOf: [{ name: p, shows: "41.7|0.667 0.5 0.667 0" }] } }
    - { do: typeMath, name: a8, value: "8", expect: {} }
    - { do: submit, name: a8, expect: { showsOf: [{ name: p, shows: "50|0.667 0.667 0.667 1" }] } }
```

```yaml case
name: an activity and a question each count as one part of the score, and a note doesn't
principle: ANSWERS-1.5
doenetML: |
    <document name="d">
    <activity name="a"><answer name="a1"><mathInput name="i1"/><award>x</award></answer><answer><mathInput/><award>y</award></answer></activity>
    <question name="b"><answer name="b1"><mathInput name="i2"/><award>x</award></answer></question>
    <note name="n"><answer name="n1"><mathInput name="i3"/><award>x</award></answer><answer><mathInput/><award>y</award></answer></note>
    <p name="p">$a.creditAchieved $b.creditAchieved $d.creditAchieved</p>
    </document>
expect: { showsOf: [{ name: p, shows: "0 0 0" }] }
steps:
    - { do: typeMath, name: i1, value: x, expect: {} }
    - { do: submit, name: a1, expect: { showsOf: [{ name: p, shows: "0.5 0 0.125" }] } }
    - { do: typeMath, name: i2, value: x, expect: {} }
    - { do: submit, name: b1, expect: { showsOf: [{ name: p, shows: "0.5 1 0.375" }] } }
    - { do: typeMath, name: i3, value: x, expect: {} }
    - { do: submit, name: n1, expect: { showsOf: [{ name: p, shows: "0.5 1 0.625" }] } }
```

```yaml case
name: an exercise counts as one part of the score, and an example or a note only when it aggregates
principle: ANSWERS-1.5
doenetML: |
    <exercise name="x"><answer>a</answer></exercise><example name="e"><answer>a</answer></example><note name="n"><answer>a</answer></note>
    <example name="f" aggregateScores><answer>a</answer></example><note name="o" sectionWideCheckWork><answer>a</answer></note>
    <p name="p">$x.weight $e.weight $n.weight $f.weight $o.weight</p>
expect: { showsOf: [{ name: p, shows: "1 0 0 1 1" }] }
```

```yaml case
name: problems nested in problems each weigh in the one around it, and percentCreditAchieved is the credit as a percent
doenetML: |
    <document name="d"><answer name="a">1</answer>
    <problem name="p1" weight="0.5"><answer name="b">1</answer><answer name="c" weight="2">1</answer></problem>
    <problem name="p2" weight="2"><answer name="e">1</answer>
    <problem name="p21"><answer name="f" weight="0.5">1</answer><answer name="g">1</answer></problem>
    <problem name="p22" weight="3"><answer name="h">1</answer><problem name="p221" weight="4"><answer name="i" weight="3">1</answer></problem></problem></problem>
    <p name="p">$d.creditAchieved $p1.creditAchieved $p2.creditAchieved $p21.creditAchieved $p22.creditAchieved $p221.creditAchieved</p>
    <p name="q">$d.percentCreditAchieved $p1.percentCreditAchieved $p2.percentCreditAchieved $p21.percentCreditAchieved $p22.percentCreditAchieved $p221.percentCreditAchieved</p></document>
expect: { showsOf: [{ name: p, shows: "0 0 0 0 0 0" }, { name: q, shows: "0 0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: c, value: "1", expect: {} }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "0.0952 0.667 0 0 0 0" }, { name: q, shows: "9.52 66.7 0 0 0 0" }] } }
    - { do: typeMath, name: g, value: "1", expect: {} }
    - { do: submit, name: g, expect: { showsOf: [{ name: p, shows: "0.171 0.667 0.133 0.667 0 0" }, { name: q, shows: "17.1 66.7 13.3 66.7 0 0" }] } }
    - { do: typeMath, name: i, value: "1", expect: {} }
    - { do: submit, name: i, expect: { showsOf: [{ name: p, shows: "0.446 0.667 0.613 0.667 0.8 1" }, { name: q, shows: "44.6 66.7 61.3 66.7 80 100" }] } }
```

## Parts

### problem.parts: a problem's `<part>`s and `<task>`s are numbered from 1 within it

**Statement.** The `<part>`s and `<task>`s of a problem are numbered 1, 2, 3, … within it, on one
counter, starting again in each problem. Each is an item of a numbered list: drawn with its number as its marker, "1.", then its
title if it has one. A part's automatic title, `$pa.title`, is "Part" and its number, a task's
"Task" and its number; `$pa.sectionNumber` is its number within the problem.

```yaml case
name: a part is a numbered item, its marker and then its title
doenetML: <problem><part name="pa"><p>a</p></part><part name="pb"><title>Second</title><p>b</p></part></problem><problem><task name="ta"><p>t</p></task></problem>
expect:
    shows: a Second b t
    renders:
        pa: { division: part, heading: "1." }
        pb: { division: part, heading: 2. Second }
        ta: { division: task, heading: "1." }
expectedFailures:
    cells:
        ref: "#4091"
        reason: "a part is a division headed Part 1. and Part 2. Second"
        fails:
            - "after the load: renders pa: heading"
            - "after the load: renders pb: heading"
            - "after the load: renders ta: heading"
```

```yaml case
name: parts and tasks are numbered within their problem
doenetML: |
    <problem name="p"><part name="pa"><p>a</p></part><part name="pb"><p>b</p></part></problem>
    <problem name="q"><task name="ta"><p>t</p></task><part name="pc"><p>c</p></part></problem>
    <p>[$p.title] [$pa.title] [$pa.sectionNumber] [$pb.sectionNumber] [$ta.title] [$pc.sectionNumber]</p>
expect: { shows: "a b t c [Problem 1] [Part 1] [1] [2] [Task 1] [2]" }
```
