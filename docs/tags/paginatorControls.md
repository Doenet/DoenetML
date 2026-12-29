# `<paginatorControls>`

What a `<paginatorControls>` does: it draws the buttons that turn a paginator's pages, and the page
shown. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`paginatorControls.labels`, and under it the cases that check it, run on the JavaScript core and the
cells core. What a paginator does is in [paginator.md](paginator.md).

## The controls

### paginatorControls.paginator: `paginator` names the paginator its buttons turn

**Statement.** The buttons run `setPage` on the `<paginator>` that `paginator` names, and between
them is that paginator's page and how many it has. Controls that name no paginator turn nothing: they
show one page of one, and the document renders.

```yaml case
name: controls before or after their paginator leave it as it is, and controls that name no paginator, or something else, let the document render
doenetML: |
    <paginatorControls paginator="$p"/><paginator name="p"><p>a</p><p>b</p></paginator><paginatorControls paginator="$p"/>
    <paginatorControls paginator="$s"/><paginatorControls/><section name="s"><title>T</title><p>c</p></section>
    <p>$p.currentPage of $p.numPages</p>
expect: { shows: a T c 1 of 2 }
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

## Open items

- **What the controls draw, and a click on them**: no `renders` field describes them, and no step
  clicks them. A case turns pages with a `<callAction>`.
- **The words in another language**: no case checks the labels not written of a `<document lang="es">` yet.
