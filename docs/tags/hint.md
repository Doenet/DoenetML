# `<hint>`

What a `<hint>` does: it is drawn closed, headed by its title or else "Hint", and shows its content
once the reader opens it; the reader may close it again; a reload keeps what the reader opened. This
is a tag spec ([README](README.md)): each statement has an id from what it says, `hint.open`, and
under it the cases that check it, run on the JavaScript core and the cells core.

What a hint shares with other tags is stated by the principles, and checked there; a statement here
names the principle:

- the last of several `<title>`s is the title (REFERENCES-1.7);
- a reload restores what the reader saw (SAVING-2.1).

A result reads as the principle cases do: `shows` is what the document shows, where a closed hint
shows its `<title>` only, if it has one, and an open one its title and content. What a hint draws is read with
`renders`: its `heading` and whether it is `open`. A step `open` or `close` is a reader's click on
its heading.

## Opening

### hint.open: a hint starts closed, headed by its title, and opens and closes when the reader clicks it

**Statement.** A `<hint>` is drawn closed, with its title as its heading, or "Hint" when it has
none, its content not shown. A reader's click opens it and shows its content; another click closes
it. Each hint opens and closes on its own. A reload keeps it open or closed as the reader left it
(SAVING-2.1). `$h.open` is whether it is
open, and `$h.title` its title: "Hint" for a hint with none.

```yaml case
name: a hint is headed by its title, else Hint
doenetML: <hint name="h"><title>Try this</title><p>Look</p></hint><hint name="g"><p>Other</p></hint><p>[$h.title] [$g.title]</p>
expect:
    shows: "Try this [Try this] [Hint]"
    renders:
        h: { heading: Try this, open: false }
        g: { heading: Hint, open: false }
expectedFailures:
    cells:
        ref: "#4116"
        reason: "an untitled hint has no title property: an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$g.title"'
```

```yaml case
name: a hint opens and closes, and a reload keeps it open
doenetML: <hint name="h"><title>Try this</title><p>Look</p></hint><hint name="g"><p>Other</p></hint>
expect: { shows: Try this }
steps:
    - { do: open, name: h, expect: { shows: Try this Look, renders: { h: { open: true }, g: { open: false } } } }
    - { do: reload, expect: { shows: Try this Look, renders: { h: { open: true } } } }
    - { do: open, name: g, expect: { shows: Try this Look Other, renders: { h: { open: true }, g: { open: true } } } }
    - { do: close, name: h, expect: { shows: Try this Other, renders: { h: { open: false }, g: { open: true } } } }
    - { do: close, name: g, expect: { shows: Try this, renders: { h: { open: false }, g: { open: false } } } }
```

```yaml case
name: the open property says whether it is open
doenetML: <hint name="h"><p>x</p></hint><p>[$h.open]</p>
expect: { shows: "[false]" }
steps:
    - { do: open, name: h, expect: { shows: "x [true]" } }
expectedFailures:
    cells:
        ref: "#4085"
        reason: "the open property shows as 0 or 1"
        fails:
            - "after the load: shows"
            - "after step 1 (open): shows"
```

## Extending

### hint.extend: a hint made by `extend` opens and closes on its own, and shows the same content

**Statement.** A `<hint>` made by `extend` shows its source's content again, but is opened and
closed on its own: opening it doesn't open its source, nor the other way, and a reload keeps each as
the reader left it (REFERENCES-1.9, SAVING-2.2). So does a hint shown again inside an extended
container. A title written in the extend replaces the source's for it (REFERENCES-1.7).

```yaml case
name: opening an extended hint leaves its source closed, and a reload keeps each
doenetML: <hint name="h"><title>A</title><p>x</p></hint><hint name="g" extend="$h"><title>B</title></hint>
expect:
    shows: A B
    renders:
        h: { heading: A, open: false }
        g: { heading: B, open: false }
steps:
    - { do: open, name: g, expect: { shows: A B x, renders: { h: { open: false }, g: { open: true } } } }
    - { do: reload, expect: { shows: A B x, renders: { h: { open: false }, g: { open: true } } } }
    - { do: close, name: g, expect: { shows: A B, renders: { h: { open: false }, g: { open: false } } } }
    - { do: open, name: h, expect: { shows: A x B, renders: { h: { open: true }, g: { open: false } } } }
    - { do: open, name: g, expect: { shows: A x B x, renders: { h: { open: true }, g: { open: true } } } }
    - { do: close, name: h, expect: { shows: A B x, renders: { h: { open: false }, g: { open: true } } } }
expectedFailures:
    cells:
        ref: "#4133"
        reason: "the extend shares its source's open: opening g opens h"
        fails:
            - "after step 1 (open): shows"
            - "after step 1 (open): renders h: open"
            - "after step 2 (reload): shows"
            - "after step 2 (reload): renders h: open"
            - "after step 4 (open): shows"
            - "after step 4 (open): renders g: open"
            - "after step 5 (open): Error: can't open \"g\": it is open already, and a click would close it"
```

```yaml case
name: an extended hint's title property is the title written in it
doenetML: <hint name="h"><title>A</title><p>x</p></hint><hint name="g" extend="$h"><title>B</title><p>y</p></hint><p>[$h.title] [$g.title]</p>
expect: { shows: "A B [A] [B]" }
```
