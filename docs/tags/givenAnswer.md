# `<givenAnswer>`

What a `<givenAnswer>` does: it is a `<solution>` headed "Answer", for the final answer to a problem apart from how to
find it. This is a tag spec ([README](README.md)): each statement has an id from what it says, and under it
the cases that check it, run on the JavaScript core and the cells core.

But for its heading, everything [`solution.md`](solution.md) says of a `<solution>` holds for it:
that it opens and closes when the reader clicks it, and what the host's `solutionDisplayMode` does.
In a `<pretzel>`'s problem it is read as the `<answer>`, and is deprecated there
(pretzel.arrangement). The cases here check those things for a given answer. That its content is not
sent to the reader until revealed (PLACEMENT-1.5) no case here checks: `shows` reads a closed one as
showing nothing, whatever a core sends.

### givenAnswer.open: a given answer starts closed, headed "Answer", and opens and closes when the reader clicks it

**Statement.** A `<givenAnswer>` is drawn closed, with the heading "Answer", in the document's language
(document.language), its content not shown. It opens and closes as a `<solution>` does (solution.open), and a reload keeps it as the
reader left it (SAVING-2.1). `$ga.open` is whether it is open. A given answer and a solution in one problem open and
close apart.

```yaml case
name: a given answer opens and closes, and a reload keeps it open
doenetML: <problem><p>q</p><givenAnswer name="ga"><p>The answer</p></givenAnswer></problem><p name="p">$ga.open</p>
expect:
    shows: q false
    renders: { ga: { heading: Answer, open: false } }
steps:
    - { do: open, name: ga, expect: { shows: q The answer true, renders: { ga: { open: true } } } }
    - { do: reload, expect: { shows: q The answer true, renders: { ga: { open: true } } } }
    - { do: close, name: ga, expect: { shows: q false, renders: { ga: { open: false } } } }
    - { do: reload, expect: { shows: q false, renders: { ga: { open: false } } } }
```

```yaml case
name: a given answer of plain text and math, beside a solution that opens apart from it
doenetML: <exercise><statement><p>s</p></statement><givenAnswer name="ga">It is <m>12</m>.</givenAnswer><solution name="sol"><p>Work</p></solution></exercise>
expect:
    shows: s
    renders:
        ga: { heading: Answer, open: false }
        sol: { heading: Solution, open: false }
steps:
    - { do: open, name: ga, expect: { shows: s It is 12., renders: { sol: { open: false } } } }
    - { do: open, name: sol, expect: { shows: s It is 12. Work, renders: { ga: { open: true } } } }
```

```yaml case
name: the heading is in the document's language, as a solution's is
principle: document.language
doenetML: <document lang="es"><givenAnswer name="ga"><p>a</p></givenAnswer><solution name="sol"><p>s</p></solution></document>
expect:
    renders:
        ga: { heading: Respuesta }
        sol: { heading: Solución }
```

```yaml case
name: a hidden given answer isn't drawn, and is again when it isn't hidden, as a solution
principle: [INHERITANCE-1.12, ATTRIBUTES-1.2]
doenetML: <booleanInput name="b"/><p>q</p><givenAnswer name="ga" hide="$b"><p>A</p></givenAnswer><solution name="sol" hide="$b"><p>S</p></solution>
expect:
    shows: "[false] q"
    renders:
        ga: { open: false }
        sol: { open: false }
steps:
    - { do: open, name: ga, expect: { shows: "[false] q A" } }
    - { do: open, name: sol, expect: { shows: "[false] q A S" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] q" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] q A S" } }
```

### givenAnswer.title: a `<title>` in it is its heading

**Statement.** A `<title>` in a `<givenAnswer>` is its heading, in place of "Answer", shown while it is closed as a `<hint>`'s is
(hint.open), and isn't drawn again in its content. `$s.title` is that title, or "Answer" when it has none.

```yaml case
name: a givenAnswer is headed by its title, else Answer
doenetML: <givenAnswer name="s"><title>Why</title><p>x</p></givenAnswer><givenAnswer name="k"><p>y</p></givenAnswer><p name="p">$s.title|$k.title</p>
expect:
    showsOf: [{ name: p, shows: Why|Answer }]
    renders: { s: { heading: Why, open: false }, k: { heading: Answer, open: false } }
steps:
    - { do: open, name: s, expect: { shows: "x Why|Answer", renders: { s: { heading: Why, open: true } } } }
expectedFailures:
    cells:
        ref: "#5995"
        reason: "a title is drawn in the content, and there is none when it isn't written"
        fails:
            - 'after the load: p shows'
            - 'after the load: renders s: heading'
            - 'after the load: unexpected error doenet-e0106 at "$k.title"'
            - 'after step 1 (open): shows'
            - 'after step 1 (open): renders s: heading'
            - 'after step 1 (open): unexpected error doenet-e0106 at "$k.title"'
    js:
        ref: "#5995"
        reason: "a title is drawn in the content"
        fails:
            - 'after the load: p shows'
            - 'after the load: renders s: heading'
            - 'after the load: unexpected error doenet-e0106 at "$s.title"'
            - 'after the load: unexpected error doenet-e0106 at "$k.title"'
            - 'after step 1 (open): shows'
            - 'after step 1 (open): renders s: heading'
            - 'after step 1 (open): unexpected error doenet-e0106 at "$s.title"'
            - 'after step 1 (open): unexpected error doenet-e0106 at "$k.title"'
```

### givenAnswer.display-mode: the host's display mode of solutions is a given answer's too

**Statement.** The host's `solutionDisplayMode` says how a reader opens a given answer as it does a solution
(solution.display-mode): with `displayed` it is open from the load, and with `none` it isn't drawn.

```yaml case
name: with the displayed mode, a given answer is open from the load
flags: { solutionDisplayMode: displayed }
doenetML: <p>q</p><givenAnswer name="ga"><p>A</p></givenAnswer>
expect: { shows: q A, renders: { ga: { heading: Answer, open: true } } }
```

```yaml case
name: with the none mode, a given answer's content is never shown
flags: { solutionDisplayMode: none }
doenetML: <p>q</p><givenAnswer name="ga"><p>A</p></givenAnswer>
expect: { shows: q }
```

### givenAnswer.extend: a given answer made by `extend` opens and closes on its own, and shows the same content

**Statement.** As a solution made by `extend` (solution.extend).

```yaml case
name: opening an extended given answer leaves its source closed, and a reload keeps each
principle: REFERENCES-1.9
doenetML: <givenAnswer name="g"><p>x</p></givenAnswer><givenAnswer name="h" extend="$g"/><p>end</p>
expect:
    shows: end
    renders:
        g: { heading: Answer, open: false }
        h: { heading: Answer, open: false }
steps:
    - { do: open, name: h, expect: { shows: x end, renders: { g: { open: false }, h: { open: true } } } }
    - { do: reload, expect: { shows: x end, renders: { g: { open: false }, h: { open: true } } } }
expectedFailures:
    js:
        ref: "#4132"
        reason: "the extend shares its source's open: opening h opens g"
        fails:
            - 'after step 1 (open): shows'
            - 'after step 1 (open): renders g: open is true, expected false'
            - 'after step 2 (reload): shows'
            - 'after step 2 (reload): renders g: open is true, expected false'
```
