# Properties

What `$x.prop` gives: a value, read and changed through the property.

Part of the [DoenetML principles](README.md). `PROPERTIES-1.n` are Tier 1, author guarantees;
`PROPERTIES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### PROPERTIES-1.1: `$x.prop` is a new value, not the component
`$x` stands for x itself. `$x.prop` is a new component that holds x's `prop`.
- **Its type** is the one the prop declares (`createComponentOfType`). An array prop
  (`$P.xs`) becomes one list.
- **What it takes from x:** x's number formatting.
- **What it does not take:** x's `hide`, label or style.

| Written in a `<p>`, with `t` hidden | Shows |
|---|---|
| `$t` | nothing: it is t, and t is hidden |
| `$t.value` | the value |

Evidence:
- `T/copying/drawn_value_references.test.ts:183` "a reference is shown as its referent is:
  hidden with it, in its style and typesetting";
- `T/graphical/labels.test.ts:1159` "props do not shadow label" (#260): `$line.point1` has no
  label;
- `T/copying/extend_references.test.ts:299-374` `check_copy_props` ("hide attribute is not
  copied").

Exception, principled: the implicit prop of a same-type referent (`$n` for a number) is
treated as the referent itself (`copiesReferent`, `W/utils/valueReference.ts:225`).

Which attributes a property carries is declared per state variable by two separate mechanisms:
- `attributesToShadow`;
- `addAttributeComponentsShadowingStateVariables`, in about 40 component files.

A third mechanism, `propagateToProps`, was used only by `modifyIndirectly`, and was removed with
it in #2339.

The author-visible rule, "a value keeps its number formatting and nothing else", should be the
data-driven default. See D20.

### PROPERTIES-1.2: a property reference is two-way
A value written to `$x.prop` (typed into an input bound to it, or dragged) is written back to x
through the prop's inverse.
- **[probe]** `<mathInput bindValueTo="$c.diameter"/>` set to 10 sets the radius to 5.
- `<mathInput bindValueTo="$P.x"/>` moves P.

What stops the write:
- x being `fixed`;
- `fixLocation`, for location props;
- an index past the end;
- a formula that cannot be run backward (see [interaction.md](interaction.md),
  INTERACTION-1.3).

Evidence:
- `T/copying/value_references.test.ts`:
  - `:75` "follows the referent, and a write through it lands on the referent";
  - `:961`, `:1819`;
  - `:226`, `:1121`, `:1848`, `:509` (each kind of refusal).
- `T/copying/extend_references.test.ts:511`.
