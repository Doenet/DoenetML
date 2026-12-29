# `<paginatorControls>`

What a `<paginatorControls>` does: it draws the buttons that turn a paginator's pages, and the page
shown. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`paginatorControls.labels`, and under it the cases that check it, run on the JavaScript core and the
cells core. What a paginator does is in [paginator.md](paginator.md).

## The controls

### paginatorControls.paginator: `paginator` names the paginator its buttons turn

**Statement.** The buttons run `setPage` on the `<paginator>` that `paginator` names, and between
them is that paginator's page and how many it has. Controls that name no paginator can't turn a page,
so they are an error at the tag (DIAGNOSTICS-2.1), and a `paginator` that names something else is an
error at the attribute (DIAGNOSTICS-2.8). The rest of the document renders.

```yaml case
name: controls before or after their paginator leave it as it is
doenetML: |
    <paginatorControls paginator="$p"/><paginator name="p"><p>a</p><p>b</p></paginator><paginatorControls paginator="$p"/>
    <p>$p.currentPage of $p.numPages</p>
expect: { shows: a 1 of 2 }
```

```yaml case
name: controls that name no paginator, or something else, are an error, and the rest renders
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.8]
doenetML: <section name="s"><title>T</title><p name="p">c</p></section><paginatorControls/><paginatorControls paginator="$s"/>
expect:
    showsOf: [{ name: p, shows: c }]
    diagnostics:
        - { level: error, marks: <paginatorControls/> }
        - { level: error, marks: paginator="$s" }
expectedFailures:
    js:
        ref: "#5557"
        reason: "no diagnostic"
        fails:
            - 'no error at "<paginatorControls/>"'
            - 'no error at "paginator=\"$s\""'
    cells:
        ref: "#5557"
        reason: "no diagnostic"
        fails:
            - 'no error at "<paginatorControls/>"'
            - 'no error at "paginator=\"$s\""'
```

### paginatorControls.labels: its three labels are as written, or "Previous", "Next" and "Page"

**Statement.** `previousLabel` and `nextLabel` are the words on its buttons, and `pageLabel` the word
before the page's number. One not written is "Previous", "Next" or "Page", in the document's language.

```yaml case
name: the labels read back as written, and by default
doenetML: |
    <paginator name="p"><p>a</p><p>b</p></paginator><paginatorControls name="c" paginator="$p"/><paginatorControls name="d" paginator="$p" previousLabel="Back" nextLabel="On" pageLabel="Question"/>
    <p>$c.previousLabel|$c.nextLabel|$c.pageLabel|$d.previousLabel|$d.nextLabel|$d.pageLabel</p>
expect: { shows: a Previous|Next|Page|Back|On|Question }
```

```yaml case
name: labels not written are in the document's language, and those written stay as they are
doenetML: |
    <document lang="es"><paginator name="p"><p>a</p><p>b</p></paginator><paginatorControls name="c" paginator="$p"/><paginatorControls name="d" paginator="$p" nextLabel="Next" pageLabel="Hoja"/>
    <p name="q">$c.previousLabel|$c.nextLabel|$c.pageLabel|$d.previousLabel|$d.nextLabel|$d.pageLabel</p></document>
expect: { showsOf: [{ name: q, shows: Anterior|Siguiente|Página|Anterior|Next|Hoja }] }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "the labels not written are in English"
        fails:
            - 'q shows'
```

## Open items

- **What the controls draw, and a click on them**: no `renders` field describes them, and no step
  clicks them. A case turns pages with a `<callAction>`.
