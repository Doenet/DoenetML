# A derived prop is planned only where the document reads it

Status: implemented 2026-12-22 for a math's derived props
(`PropDef::derived`, `compile::unread_derived`, `drop_unread_derived`),
and for a number's as operators a reference makes (`PropSel::Derived`,
`components::derived`). Amends ADR 0123 (a port nothing reads takes no
slot).

## Context

The value types have props that are a function of their other props and
that most documents never read: a math's `text` and `latex` (its value
written as its display settings ask), its `number`, `isNumber` and
`isNumeric`, and a number's `text`, `latex` and `math` (#2987, #3646).
Each is one operator over the element's own ports, so the obvious place
is a computed table prop.

A computed prop costs every element of its type at load, even where
nothing reads it and ADR 0123 gives it no slot: its plan's source holds
its operator and arguments, and the template graph, the check's walk and
the seal's typing visit its node. Two eight-input props on a `<math>`
raised the symbolic perf case's peak heap by 44%. The same two on a
`<number>` took `breadth-10000` to about 3,600 bytes per element and
`refs-10000` to about 5,800, past their budgets of 2,590 and 4,440.

## Decision

A prop declared `derived` (`{ derived }` in `component!`) is planned as
its type says only in a document that reads a prop of its name: some
reference written in the document, the reference checks declared at the
load among them, has a path part that is the prop's name. In any other
document, every such prop is planned as the missing value, after the
type's planner and before linking, which costs an element a constant.

The test is the prop's name across the whole document, not the elements
a reference reaches. A choice's stand-in, an extend and a collect read a
prop of the same name from each member, so whatever one of them keeps,
the others keep too; no reference reads a missing derived prop where it
would read a value.

## Consequences

- A derived prop costs nothing in a document that does not name it; the
  perf shapes name none, and their counts and budgets are unchanged.
- A document that names `text` anywhere (a text's, say) plans every
  math's `text`: the cost is per name, not per reference.
- Something that reads a prop by name at run time without a reference
  in the document (a host asking the core for `$m.text` it never
  declared) reads the missing value. The core API's references are
  declared at the load, so they count.
- A derived prop with a planner-set value (a literal math's `isNumber`)
  is dropped all the same when nothing reads it.
- A derived prop is still a port of its type: the template graph, the
  check and the seal hold a node for it, about 145 bytes per prop and
  element at the load's peak. The symbolic case's five derived props on
  a math cost it 5% of its peak; three on every `<number>` would take
  `breadth-10000` and `refs-10000` past their budgets. A number's `text`,
  `latex` and `math` are therefore not table props (below).

## A derived prop made by its reference

A number's `text`, `latex` and `math` are no ports at all. A prop name
its type does not declare, looked up in `components::derived::DERIVED`,
resolves to `PropSel::Derived { op }`: an operator and the referent's
ports it reads (a number's `text` is `MathText` over its value and its
display settings, its `math` is `NumberAsMath` over its value). Where
the reference is resolved, in the template graph's walk and in the
build's resolution, it makes that operator's node or slot over those
ports and reads it; the seal types the reference by what the operator
makes, and the build records the slot's type for its cell. An element
nobody reads such a prop of pays nothing, so the perf counts and
budgets are unchanged, and each reference that reads one pays for one
operator.

A derived prop of this kind is read only: nothing writes through it
(an extend of `$n.math` is a math of the number's value, not bound to
it). Where else a prop is named by its type's ports rather than by a
reference (a collect's or a choice stand-in's prop, say), it is not
there yet.

