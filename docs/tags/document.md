# `<document>`

What a `<document>` does, the tag around everything a document holds, written or not: its title,
and the credit it holds. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `document.title`, and under it the cases that check it, run on the JavaScript core
and the cells core.

What a document shares with other tags is stated by the principles, and checked there; a statement
here names the principle:

- the last of several `<title>`s is the title (REFERENCES-1.7);
- the document's credit is the weighted mean of what it holds, and a part with nothing to weigh
  carries no weight (ANSWERS-1.5).

A result reads as the principle cases do: `shows` is what the document shows, where an answer shows
as `[answer]`.

## Title

### document.title: a document's title is its `<title>`, shown first

**Statement.** A `<document>`'s `<title>` child is its title, shown at its top, before its content;
`$d.title` is its text. A document with no `<title>` has none.

```yaml case
name: the title shows first, and the title property reads it
doenetML: <document name="d"><title>Games of chance</title><p>[$d.title]</p></document>
expect: { shows: "Games of chance [Games of chance]" }
```

```yaml case
name: a document with no title has none
doenetML: <document name="d"><p>[$d.title]</p></document>
expect: { shows: "[]" }
expectedFailures:
    cells:
        ref: "#2994"
        reason: "a document with no title has no title property: an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$d.title"'
```

## Credit

### document.credit: a document holds the weighted credit of what is in it

**Statement.** A document's `creditAchieved` is the weighted mean of the credit of the answers and
problems in it, as last submitted (ANSWERS-1.5). A document with nothing to weigh has credit 1.

```yaml case
name: the document's credit follows its answers
doenetML: <document name="d"><answer name="a"><mathInput name="mi"/><award>x</award></answer><answer name="b"><mathInput name="mj"/><award>y</award></answer><p>[$d.creditAchieved]</p></document>
expect: { shows: "[answer] [answer] [0]" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "[answer] [answer] [0]" } }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] [0.5]" } }
```

```yaml case
name: a document with nothing to weigh has credit 1
doenetML: <document name="d"><p>[$d.creditAchieved]</p></document>
expect: { shows: "[1]" }
```

## Content

### document.short-description: a document takes no `<shortDescription>`

**Statement.** A `<shortDescription>` describes an input, a graph, an image and the like, written
in it. One written directly in a `<document>` is a child the document doesn't take: it is dropped,
with a warning at the document (DIAGNOSTICS-2.1).

```yaml case
name: a short description directly in a document is dropped, with a warning
doenetML: <document><title>T</title><shortDescription>Short</shortDescription><p>b</p></document>
expect:
    shows: T b
    diagnostics:
        - { level: warning, marks: "<document><title>T</title><shortDescription>Short</shortDescription><p>b</p></document>", code: doenet-w0107 }
expectedFailures:
    js:
        ref: "#4095"
        reason: "the warning marks the short description, not the document"
        fails:
            - 'after the load: no warning at "<document><title>T</title><shortDescription>Short</shortDescription><p>b</p></document>"'
            - 'after the load: unexpected warning doenet-w0107 at "<shortDescription>Short</shortDescription>"'
    cells:
        ref: "#4093"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<document><title>T</title><shortDescription>Short</shortDescription><p>b</p></document>"'
```
