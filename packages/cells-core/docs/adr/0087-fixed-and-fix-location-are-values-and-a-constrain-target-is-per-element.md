# `fixed` and `fixLocation` are values, and a constrain target may be decided per element

Status: proposed 2026-11-25. Amended by ADR 0122: a third flag,
`disabled`, planned the same way, which holds nothing. Amends ADR 0022 (what holds an element) and
ADR 0080's `constrain_target` declarations; leaves ADR 0070 (what a drag
may move) as it is.

## Context

ADR 0022 made `fixed` and `fixLocation` a hold: a fact beside an
element's plans, read from the attributes on the element and the
containers around it, that refuses every request on the element's cells.
Nothing could read them. The current core has both as public state
variables of every component (`BaseComponent.js`), which a document reads
(`$P.fixed`) and binds (`<booleanInput bindValueTo="$P.fixed"/>`) to fix
and release an element while it runs; its tests read them on points,
maths, numbers, groups, graphs and paragraphs, and read the two apart.

ADR 0080's constrain targets are declared per type. A `<curve>` is three
things by what its author wrote (a function's graph, a parametric curve, a
Bézier spline), so no one declaration fits it, and `<constrainTo>$c</constrainTo>`
was refused for every curve.

## Decision

1. **Every type ends its table with two 0/1 props, `fixed` and
   `fixLocation`** (`HOLD_PROPS`, `PropFrom::Hold`), which the
   `component!` macro appends; no planner writes them (`Props`,
   `Planned` and `into_vec` leave them absent). The error box of a refused element (`_error`)
   has none (`flags: [bare]`).
2. **The compile plans each, after the planner, for every element**
   (`plan_hold`, `compile/stages/plan/fix.rs`), in this order:
   - the element's own attribute: a literal is the constant 0 or 1, a
     reference is the value it names (planned where it is written);
   - else the nearest container's, as ADR 0022 finds it, or the
     referent's of a copy (`extend`; of an entry, an item or a pick,
     what holds it: a list's entries take the list's); given by both, the container's,
     unless it is a literal false (the referent's then), and the larger of
     the two when the container's is a reference, as the current core's
     `contextAttribute.js` takes either; for a component inside a copied
     one (a clone), the container's whenever it gives one, as the current
     core's `sourceOnlyIfUnset`;
   - else a value of its own, 0 to start, which a request may set (a
     `Given` leaf, essential when ADR 0018's walk finds a writer) when the
     source names the flag in some reference (`$x.fixed`), and a constant
     0 when it names it nowhere (`Dast::mentions_part`).

   A reference to a flag itself (`<booleanInput extend="$P.fixed"/>`) is
   no copy of its holder: the input's own flags are its own. A referent's
   flag the source decides (literals all the way, `static_flag`) is that
   constant, not a read of it.
3. **The hold reads the flags** (`Hold`, a list of `HoldBy`): a flag that
   is the constant 1 holds always, the constant 0 not at all, a reference
   while what it names is set, as before (`HoldFlag::Ref`, resolved as
   any reference is), and a value of the element's own (a `Given` leaf,
   the larger of two) while its own port is set (`HoldFlag::Own`). `fixed` holds
   every cell of the element but its own `fixed` (the current core's
   `ignoreFixed`), so what fixed it can release it; `fixLocation` holds a
   located type's cells but its 0/1 props, its settings beside its
   location (`draggable`, `hide`, the flags; `holds_a_boolean`), as the
   current core's `isLocation` leaves them free. On a type that is not
   located `fixLocation` is a value that holds nothing, which a container
   may still give to what is inside. `fixAxes` stays an own-only
   attribute and a hold by its reference, as before.
4. **A copy whose referent's flag the source decides takes that
   constant**, not a reference to it (`static_flag`), so a copy of an
   unheld element is unheld and shares its cells, as before. Where the
   referent is reached through an index, the copy reads the flag, and is
   held by the reference, whose cells a held copy copies (ADR 0022's rule).
5. **A constrain target may be decided per element**
   (`constrain_target { by_element: f }`, `ConstrainTarget::ByElement`):
   `f` reads the target element's record and returns the target it is,
   or why it is none. A `<curve>` (and an `<equilibriumCurve>`) whose
   record gives one coordinate is its function's graph: it exposes the
   function as a function's own props (`functionExpr`, `variable`, the
   domain, ADR 0049) and a point constrained to it rides it, as it rides
   a function. A curve with through points (a spline) or two coordinates
   (a parametric curve) is refused when the point is planned, with a
   diagnostic on the point. Only a `<constrainTo>`'s reading changes: an
   `<evaluate>` of a curve or a `<curve>$c</curve>` still reads only a
   type that declares a function target.

## Considered options

- **The flags beside the plan, read through a pseudo-prop.** Rejected:
  `$P.fixed` would need a lookup no other prop has, and a write through a
  binding would need a cell no plan gives.
- **One essential cell per element for each flag, always.** Rejected: a
  hold by a cell a request may set makes every alias of the element a
  copy (ADR 0022's rule for a held slot), on every element of every
  document. Only a document that names a flag in a reference pays for it.
- **Refining "names the flag" to the elements a reference can reach.**
  Deferred: a reference through a copy writes its referent's flag, so the
  set would need the copies' closure; the coarse test costs only
  documents that bind a flag.
- **Combining a container's reference with a referent's flag by the
  current core's rule exactly** (an OR that a write passes to the
  source). Partly: the larger of the two is that OR as a value, but a
  write to it is not passed on.
- **A parametric curve as a target**, the nearest point of its samples.
  Deferred, per the user's decision: refused at plan time.

## Consequences

- Every element has two more slots. A flag the source decides is a
  document constant, pooled (ADR 0028), so no document that names no flag
  in a reference gains a cell or a hold; the cost snapshots do not
  change. A choice's interface stand-in chooses among its cases' flags as
  among every port: the census counts 6 more instructions, all dead, in
  `choices.doenet`.
- The bridge and the viewer read neither flag yet (they are not
  `rendered`); the parity adapter reads them on every type.
- `fixLocation` holding the 0/1 props apart is the per-prop location mark
  ADR 0022 deferred, told by the props' author type rather than a new
  mark.

## Migration

- Done: steps 1 to 5, with tests in `tests/hold_flags.rs` and
  `compile/stages/plan/fix.rs`. A made case, a made list point and an
  interface stand-in have the flags too: a case's and a point's are 0, a
  stand-in's chooses among its members'.
- Not done: the current core's rules for an unlinked copy (`copy=`,
  deferred) and for a container's flag written while the document runs
  (a container's own value is not read by what is inside: inheritance
  stays static, as ADR 0022 has it).
