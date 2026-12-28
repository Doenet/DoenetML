# `<subsetOfReals>`

What a `<subsetOfReals>` does, so far only what is decided. This is a tag spec ([README](README.md)): each statement has an id from
what it says, and under it the cases that check it, run on the JavaScript core and the cells core.

## Display

### subsetOfReals.one-point: as inequalities, a set of one point is the variable equal to it

**Statement.** With `displayMode="inequalities"`, a set of one point is shown with the variable
first: `{2}` is `x = 2`.

```yaml case
name: a set of one point as an inequality
doenetML: <p name="p"><subsetOfReals displayMode="inequalities">{2}</subsetOfReals></p>
expect: { showsOf: [{ name: p, shows: "x = 2" }] }
```

## Open items

- **What else a `<subsetOfReals>` does**: not stated yet.
