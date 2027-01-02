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
  with the count, which records which adder made each addition. Each
  iteration holds one gate per adder, an `_addedChildren` holding that
  adder's children, whose count is 1 where the log's entry at the
  iteration's place is that adder's and 0 elsewhere. An adder knows its
  digit (`addedDigit`). `deleteChildren` cuts the log down to the additions
  left. With one adder there is no log and no gate.
- (Amended 2027-01-02, #6021.) The log is a text, one character for each
  addition. It was a number in base the number of adders, read with the
  author's `mod`, which takes a value within rounding of a multiple for
  one: from about 2^40 an entry read as another's, so what the first adder
  had added was gone or lost its values. A text has no such length, and no
  addition is refused for it.
  What an earlier alpha saved is translated as it is restored
  (`document/older_log.rs`, ADR 0148): the number to the text, and for a
  target that had one adder and has more now, a log of that one and the
  keys of what it added, now in a gate. The adders an earlier alpha knew
  come first among the gates, so their keys stay.
- In an extend or a copy of the target, or of what holds it (amended
  2026-12-25), the `_addedChildren` is cloned with a body outlined again
  from the adder's children (`Outlining::clone_added_body`). An extend's
  has its original's count, and each iteration extends the original's; a
  copy's has a count of its own, which a button copied with it writes. A
  copy or an extend of the button alone acts on its source's target.
- (Amended 2027-01-02, #6016.) A copy of the button without its target,
  as in a copied module that adds to a graph outside it, is one more adder
  of that target, with a gate of its own, since what it adds reads what the
  copy holds (COPIES-1.4). An extend of the button shares its source's. The
  names written in what is added are looked up from the button, not from
  the target.
- (Amended 2027-01-02.) The target may be in an iteration (`$r[2].t`,
  `$r[$k].t`) or be the element of its name in each case of a conditional:
  each such element has an `_addedChildren`, and so a count and a log, of
  its own, and the button finds the one of its target as it is pressed, as
  `deleteChildren` does. Each adder has one digit in the whole document, the
  same in every log. The button may be in an iteration or a case with its
  target outside, where everything its children name can be read from the
  target. Where they name a component of the button's own iteration, case or
  copy, which has no path from the target, the button does nothing, with a
  warning, and never adds another's values. What is outlined again (a
  repeat or a conditional in a copied container) has the additions of its
  source's elements outlined again too (`Outlining::add_additions_again`).
- (Amended 2027-01-02.) In a copy with state, an addition its source has
  too starts from the source's state (COPIES-1.3); one made after the copy
  has no counterpart, and starts as written (`ScopeConst::SeedOr`).
- `addChildren` with a `value` (#2690) is not done; it keeps the warning.
