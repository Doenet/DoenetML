# Added children are a repeat over a saved count

Status: implemented 2026-12-23 (#3013; design approved on the
orchestrator's #2862 thread, narrowed here as built). Builds on ADR 0004
and ADR 0041 (a structural count stamps a template that many times) and
ADR 0037 (what a load fixes).

## Context

`<callAction actionName="addChildren">` adds its own children after the
target's children each time it acts, and `deleteChildren` (`number`, 1
by default) removes the children added, the last first, never one written
in the target (ACTIONS, INTERACTION-1.5, #2690, #2693, #2701). The added
children are saved with the state, so a reload brings them back (#2762),
and a collect from the target sees them, since they are children of the
target like any other.

The cells core refused both actions (`cells-action-unsupported`): its
components are fixed when it builds, and a change of which components
exist was only a structural count's.

## Decision

At outline (`stages/outline/added.rs`), each `<callAction
actionName="addChildren">` whose `target` names an element `T` of the
callAction's own template by a path of names alone is an **adder** of `T`.
An adder whose target is no such element keeps the warning, and its
button does nothing.

Each adder gives `T` one synthetic last child, an `_addedChildren`
(`components/structure/added_children.rs`):

- A repeat whose iteration template is the adder's children (but for
  what presents the button, its `<label>`), outlined there as a written
  repeat's are. The children are not children of the `<callAction>`: they
  exist only as the iterations, and resolve references from where they
  are placed, inside `T`, as the current core places them.
- Its count, `numAdded`, is a structural count (ADR 0041) and an
  essential, saved cell, so a reload rebuilds the same iterations.
- The adder has a private prop, `added`, aliasing that count (planned
  from `Settled::added`, the reference outlining made): its `addChildren`
  writes `added + 1`.

`deleteChildren` takes `number` additions from the end of `T`'s
`_addedChildren`, the last one first (one `_addedChildren` per target
since the 2026-12-29 amendment; from each in turn, from the last, where a
copy makes more). A child written in `T` is never one of them.

Each runs as an action does, so `triggerWith`, `triggerWhen` and a
`<triggerSet>` run it as any other action's. The view looks through an
`_addedChildren` as it does a repeat.

## Consequences

- A document with no adder is unchanged: no element, no cell, so the
  perf shapes are not affected.
- (Amended 2026-12-29, #5416.) The children of several adders of one
  target keep the order of the clicks, as the approved design's single
  saved log had it: outlining makes one `_addedChildren` per target, not
  one per adder, and with several adders it also keeps `addedLog`, saved
  with the count, which records which adder made each addition: a digit
  in base `addedBase` (the number of adders), the first addition in the
  lowest place. Each iteration holds one gate per adder, an
  `_addedChildren` holding that adder's children, whose count is 1 where
  the log's digit at the iteration's place is that adder's and 0 elsewhere.
  An adder knows its digit (`addedDigit`): its `addChildren` writes the
  count plus 1 and adds its digit at the new place. `deleteChildren` cuts
  the log down to the additions left. The log is a number, exact only
  below 2^53, so an `addChildren` that would pass that (53 additions with
  two adders, 33 with three) is refused, not wrong. With one adder there
  is no log and no gate, and nothing saved changes.
- In an extend or a copy of the target, or of what holds it (amended
  2026-12-25), the `_addedChildren` is cloned with a body outlined again
  from the adder's children (`Outlining::clone_added_body`). An extend's
  has its original's count, and each iteration extends the original's; a
  copy's has a count of its own, which a button copied with it writes. A
  copy or an extend of the button alone acts on its source's target.
- `addChildren` with a `value` (#2690) and a target named through
  another template are not done; they keep the warning.
