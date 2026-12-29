# `<paginator>`

What a `<paginator>` does: it shows one of its pages at a time. This is a tag spec
([README](README.md)): each statement has an id from what it says, `paginator.pages`, and under it the
cases that check it, run on the JavaScript core and the cells core. What a reload keeps of the page
shown is SAVING-2.1's. The buttons that turn its pages are
[`<paginatorControls>`](paginatorControls.md).

## Pages

### paginator.pages: each child is a page, and one is shown at a time

**Statement.** Each component in a paginator is a page: a section, a paragraph, a figure. It shows
the first when the document loads, or the one `initialPage` numbers, held to its pages.
`$p.currentPage` is the number of the page shown, from 1, and `$p.numPages` how many there are.
What is on a page not shown is in the document all the same: a reference reads it, a reader's work on
it is kept (SAVING-1.1), and its answers count in the score (ANSWERS-1.5).

```yaml case
name: a paginator shows its first page, or the one initialPage numbers, held to its pages, and a reference reads what is on a page not shown
doenetML: |
    <paginator name="p"><p>a</p><section><title>T</title><p>b $m <math name="k">y</math></p></section></paginator><paginator name="q" initialPage="2"><p>c</p><p>d <math name="m">x</math></p></paginator>
    <paginator name="r" initialPage="7"><p>e</p><p>f</p></paginator><paginator name="s" initialPage="0"><p>g</p><p>h</p></paginator>
    <p name="n">$p.currentPage of $p.numPages|$q.currentPage|$r.currentPage|$s.currentPage|$m $k</p>
expect: { shows: a d x f g 1 of 2|2|2|1|x y }
```

```yaml case
name: the answers on every page count in the score, and the work on a page is kept as the pages are turned, through a reload
principle: [ANSWERS-1.5, SAVING-1.1]
doenetML: |
    <document name="d"><paginator name="p"><section><answer name="a1">2</answer></section><section><textInput name="t"/> hello $t</section><section><answer name="a2">x</answer></section></paginator>
    <p name="n"><callAction name="prev" disabled="$p.currentPage = 1" actionName="setPage" target="$p" number="$p.currentPage - 1"><label>prev</label></callAction> $p.currentPage of $p.numPages <callAction name="next" disabled="$p.currentPage = $p.numPages" actionName="setPage" target="$p" number="$p.currentPage + 1"><label>next</label></callAction></p>
    <p name="c">$d.creditAchieved</p></document>
expect: { shows: "[answer] prev 1 of 3 next 0" }
steps:
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "[answer] prev 1 of 3 next 0.5" } }
    - { do: click, name: prev, expect: { shows: "[answer] prev 1 of 3 next 0.5" } }
    - { do: click, name: next, expect: { shows: "[] hello prev 2 of 3 next 0.5" } }
    - { do: typeText, name: t, value: Me, expect: { shows: "[Me] hello Me prev 2 of 3 next 0.5" } }
    - { do: click, name: next, expect: { shows: "[answer] prev 3 of 3 next 0.5" } }
    - { do: click, name: next, expect: { shows: "[answer] prev 3 of 3 next 0.5" } }
    - { do: typeMath, name: a2, value: x, expect: {} }
    - { do: submit, name: a2, expect: { shows: "[answer] prev 3 of 3 next 1" } }
    - { do: click, name: prev, expect: { shows: "[Me] hello Me prev 2 of 3 next 1" } }
    - { do: reload, expect: { shows: "[Me] hello Me prev 2 of 3 next 1" } }
```

### paginator.set-page: the `setPage` action turns to a page by its number

**Statement.** `setPage`, which a `<callAction>` runs with a `number` and the controls run, turns to the page of that
number, held to the pages there are; a number that isn't whole, or no number, changes nothing.

```yaml case
name: setPage goes to the page numbered, to the last or the first past an end, and nowhere for what is no whole number
doenetML: |
    <paginator name="p"><p>a</p><p>b</p><p>c</p></paginator><mathInput name="n"/>
    <callAction name="go" target="$p" actionName="setPage" number="$n"><label>go</label></callAction>
expect: { shows: "a [] go" }
steps:
    - { do: typeMath, name: n, value: "9", expect: {} }
    - { do: click, name: go, expect: { shows: "c [9] go" } }
    - { do: typeMath, name: n, value: "2", expect: {} }
    - { do: click, name: go, expect: { shows: "b [2] go" } }
    - { do: typeMath, name: n, value: "1.5", expect: {} }
    - { do: click, name: go, expect: { shows: "b [1.5] go" } }
    - { do: typeMath, name: n, value: x, expect: {} }
    - { do: click, name: go, expect: { shows: "b [x] go" } }
    - { do: typeMath, name: n, value: "-3", expect: {} }
    - { do: click, name: go, expect: { shows: "a [-3] go" } }
```

## Export

### paginator.pretext: a PreTeXt export holds every page

**Statement.** On screen a paginator shows one page at a time. A document exported to PreTeXt has no
controls to turn a page with, so the export holds every page of the paginator, in order, not only
the one shown. No case checks it: the case format has no step that exports a document.

## Open items

- **Whether a reader can turn the pages of a read-only document**: #5504.
- **What is a page among text, or in a `<repeat>`** written in a paginator: not stated yet. The
  JavaScript core counts text written between the pages as pages, and the items of a repeat; the cells
  core shows such text on every page, and refuses a repeat.
