# `<solution>`

What a `<solution>` does: it is drawn closed, with the heading "Solution", and shows its content
once the reader opens it; the reader may close it again; a reload keeps what the reader opened. This
is a tag spec ([README](README.md)): each statement has an id from what it says,
`solution.open`, and under it the cases that check it, run on the JavaScript core and the cells
core.

What a solution shares with other tags is stated by the principles, and checked there; a statement
here names the principle:

- a solution's content is not sent to the reader until revealed (PLACEMENT-1.5);
- a reload restores what the reader saw (SAVING-2.1).

A result reads as the principle cases do: `shows` is what the document shows, where a closed
solution shows nothing and an open one its content. What a solution draws is read with `renders`:
its `heading` and whether it is `open`. A step `open` or `close` is a reader's click on its heading,
in a host that lets every solution be viewed.

## Opening

### solution.open: a solution starts closed, headed "Solution", and opens and closes when the reader clicks it

**Statement.** A `<solution>` is drawn closed, with the heading "Solution", in the document's
language (document.language), its content not shown.
A reader's click opens it and shows its content; another click closes it. A reload keeps it open or
closed as the reader left it (SAVING-2.1). `$sol.open` is whether it is open.

```yaml case
name: a solution opens and closes, and a reload keeps it open
doenetML: <problem><p>q</p><solution name="sol"><p>The answer</p></solution></problem>
expect:
    shows: q
    renders:
        sol: { heading: Solution, open: false }
steps:
    - { do: open, name: sol, expect: { shows: q The answer, renders: { sol: { open: true } } } }
    - { do: reload, expect: { shows: q The answer, renders: { sol: { open: true } } } }
    - { do: close, name: sol, expect: { shows: q, renders: { sol: { open: false } } } }
```

```yaml case
name: the open property says whether it is open
doenetML: <solution name="sol"><p>s</p></solution><p>[$sol.open]</p>
expect: { shows: "[false]" }
steps:
    - { do: open, name: sol, expect: { shows: "s [true]" } }
```

```yaml case
name: an empty solution opens and closes too
doenetML: <solution name="sol"/><p>[$sol.open]</p>
expect:
    shows: "[false]"
    renders:
        sol: { open: false }
steps:
    - { do: open, name: sol, expect: { shows: "[true]", renders: { sol: { open: true } } } }
    - { do: close, name: sol, expect: { shows: "[false]", renders: { sol: { open: false } } } }
```

```yaml case
name: the heading is in the document's language
principle: document.language
locale: es
doenetML: <solution name="sol"><p>s</p></solution>
expect: { renders: { sol: { heading: Solución } } }
```

### solution.title: a `<title>` in it is its heading

**Statement.** A `<title>` in a `<solution>` is its heading, in place of "Solution", shown while it is closed as a `<hint>`'s is
(hint.open), and isn't drawn again in its content. `$s.title` is that title, or "Solution" when it has none.

```yaml case
name: a solution is headed by its title, else Solution
doenetML: <solution name="s"><title>Why</title><p>x</p></solution><solution name="k"><p>y</p></solution><p name="p">$s.title|$k.title</p>
expect:
    showsOf: [{ name: p, shows: Why|Solution }]
    renders: { s: { heading: Why, open: false }, k: { heading: Solution, open: false } }
steps:
    - { do: open, name: s, expect: { shows: "x Why|Solution", renders: { s: { heading: Why, open: true } } } }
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

### solution.display-mode: the host's display mode opens every solution, or draws none

**Statement.** How a host lets a reader open a solution is the host's `solutionDisplayMode`
(PLACEMENT-1.5's exceptions), which a case sets in its `flags`. With `button`, the default, a
solution is as `solution.open` states. With `displayed`, every solution is drawn open from the load,
its content shown, a click
doesn't close it, and a reload keeps it so. With `none`, no solution is drawn, so a reader can't
open one, and its content is never shown. How `buttonRequirePermission` asks the host is the
host's, which a case can't give.

```yaml case
name: with the button mode, a solution opens and closes as it does by default
flags: { solutionDisplayMode: button }
doenetML: <p>q</p><solution name="sol"><p>A</p></solution>
expect: { shows: q, renders: { sol: { heading: Solution, open: false } } }
steps:
    - { do: open, name: sol, expect: { shows: q A, renders: { sol: { open: true, canBeClosed: true } } } }
    - { do: close, name: sol, expect: { shows: q, renders: { sol: { open: false } } } }
```

```yaml case
name: with the displayed mode, a solution is open from the load, its content shown
flags: { solutionDisplayMode: displayed }
doenetML: <p>q</p><solution name="sol"><p>A</p></solution>
expect:
    shows: q A
    renders: { sol: { heading: Solution, open: true, canBeClosed: false } }
    references:
        - { ref: $sol.open, value: true }
steps:
    - do: reload
      expect:
          shows: q A
          renders: { sol: { open: true } }
          references:
              - { ref: $sol.open, value: true }
```

```yaml case
name: with the none mode, a solution's content is never shown
flags: { solutionDisplayMode: none }
doenetML: <p>q</p><solution name="sol"><p>A</p></solution>
expect: { shows: q }
steps:
    - { do: reload, expect: { shows: q } }
```

## Extending

### solution.extend: a solution made by `extend` opens and closes on its own, and shows the same content

**Statement.** A `<solution>` made by `extend` shows its source's content again, but is opened and
closed on its own: opening it doesn't open its source, nor the other way, and a reload keeps each as
the reader left it (REFERENCES-1.9, SAVING-2.2). So does a solution shown again inside an extended
container, at any depth: in it, or in a container inside it.

```yaml case
name: opening an extended solution leaves its source closed, and a reload keeps each
doenetML: <solution name="s"><p>x</p></solution><solution name="t" extend="$s"/><p>end</p>
expect:
    shows: end
    renders:
        s: { open: false }
        t: { open: false }
steps:
    - { do: open, name: t, expect: { shows: x end, renders: { s: { open: false }, t: { open: true } } } }
    - { do: reload, expect: { shows: x end, renders: { s: { open: false }, t: { open: true } } } }
    - { do: close, name: t, expect: { shows: end, renders: { s: { open: false }, t: { open: false } } } }
    - { do: open, name: s, expect: { shows: x end, renders: { s: { open: true }, t: { open: false } } } }
expectedFailures:
    js:
        ref: "#4132"
        reason: "the extend shares its source's open: opening t opens s"
        fails:
            - "after step 1 (open): shows"
            - "after step 1 (open): renders s: open"
            - "after step 2 (reload): shows"
            - "after step 2 (reload): renders s: open"
            - "after step 4 (open): shows"
            - "after step 4 (open): renders t: open"
```

```yaml case
name: a solution in an extended section opens on its own
doenetML: <section name="sec"><solution name="sol"><p>x</p></solution></section><section name="sec2" extend="$sec"/><p>end</p>
expect:
    shows: end
    renders:
        sec.sol: { open: false }
        sec2.sol: { open: false }
steps:
    - { do: open, name: sec2.sol, expect: { shows: x end, renders: { sec.sol: { open: false }, sec2.sol: { open: true } } } }
    - { do: reload, expect: { shows: x end, renders: { sec.sol: { open: false }, sec2.sol: { open: true } } } }
expectedFailures:
    js:
        ref: "#4132"
        reason: "the solution in the extend shares its source's open: opening one opens both"
        fails:
            - "after step 1 (open): shows"
            - "after step 1 (open): renders sec.sol: open"
            - "after step 2 (reload): shows"
            - "after step 2 (reload): renders sec.sol: open"
```

```yaml case
name: a solution two levels inside an extended section opens on its own
doenetML: <section name="sec"><div name="dv"><solution name="sol"><p>x</p></solution></div></section><section name="sec2" extend="$sec"/><p>end</p>
expect:
    shows: end
    renders:
        sec.dv.sol: { open: false }
        sec2.dv.sol: { open: false }
steps:
    - { do: open, name: sec2.dv.sol, expect: { shows: x end, renders: { sec.dv.sol: { open: false }, sec2.dv.sol: { open: true } } } }
expectedFailures:
    js:
        ref: "#4132"
        reason: "the solution in the extend shares its source's open: opening one opens both"
        fails:
            - "after step 1 (open): shows"
            - "after step 1 (open): renders sec.dv.sol: open"
```

```yaml case
name: an extended solution shows its own paragraph after the source's, each reached through its name
doenetML: <solution name="s"><p name="p1">x</p></solution><solution name="t" extend="$s"><p name="p2">y</p></solution><p name="q1" extend="$t.p1"/><p name="q2" extend="$t.p2"/>
expect: { renders: { t: { open: false } } }
steps:
    - { do: open, name: t, expect: { showsOf: [{ name: t, shows: x y }, { name: q1, shows: x }, { name: q2, shows: y }] } }
```

```yaml case
name: a paragraph in a solution in an extended section is reached through the extend's name
doenetML: <section name="sec"><solution name="sol"><p name="p1">x</p></solution></section><section name="sec2" extend="$sec"/><p name="q" extend="$sec2.sol.p1"/>
expect: { renders: { sec2.sol: { open: false } } }
steps:
    - { do: open, name: sec2.sol, expect: { showsOf: [{ name: q, shows: x }] } }
```

```yaml case
name: a solution shown again by a bare reference opens and closes on its own
doenetML: <section><solution name="s"><p>One</p></solution></section><section>$s</section>
expect: { shows: "" }
steps:
    - { do: open, name: s, expect: { shows: One, renders: { s: { open: true } } } }
    - { do: reload, expect: { shows: One } }
expectedFailures:
    js:
        ref: "#4132"
        reason: "the reference opens with its source"
        fails:
            - "after step 1 (open): shows"
            - "after step 2 (reload): shows"
```
