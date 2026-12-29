# structure-pages: an animation's clock is its host's

Status: proposed 2026-12-10. Builds on ADR 0040 (actions are named
functions beside their types) and ADR 0042 (a button pressed by the
document is a follow-up tick).

## Context

`<animateFromSequence>` steps a value through a sequence over time: while
`animationOn` holds, the current core calls its own `advanceAnimation`
every `animationInterval` milliseconds (`requestAnimationFrame` with a
delay, through `coreFunctions`), and each call sets `selectedIndex` and
writes the next value to the `target`. Turning it on (`startAnimation`,
`toggleAnimation`, or any change of `animationOn`, by
`triggerActionOnChange`) first moves to the value of the sequence nearest
the target's (`changedAnimationOn`).

The cells core has no clock. A tick is a request or an action, carried
out at once (ADR 0004, ADR 0040); a follow-up tick (ADR 0042) runs when a
tick settles, never later. Nothing in a tick may wait.

## Decision

1. **The host keeps the clock.** The core declares what it needs:
   `animationOn` (rendered, a boolean) and `animationInterval` (rendered,
   milliseconds). While `animationOn` holds, the host (the bridge, or any
   renderer) calls the component's `advanceAnimation` action every
   `animationInterval` milliseconds; each call is one tick
   (`Document::act`). A call while it is off does nothing, so a host that
   calls once too many after a stop changes nothing, which is what the
   current core's `canceledAnimationId` check gives.
2. **Each step is an action over the built document.** `startAnimation`,
   `stopAnimation`, `toggleAnimation` and `advanceAnimation` are actions
   (ADR 0040) that read the sequence's parameters and the target's value
   from their cells and return requests: `selectedIndex`, the `direction`,
   `animationOn`, and the target (an alias of its value cell, as an
   `<updateValue>`'s `target` is). The value a step writes is computed by
   the action from the same parameters the program's
   `VecOp::SequenceEntry` reads, so `value` and the target agree; letters
   are spelled from strings the compile interned (a sequence of letters
   is planned from literal parameters).
3. **`selectedIndex` wraps by operators.** It is `stored − numValues ·
   ⌊(stored − 1) / numValues⌋`, as `tests/inverse_context.rs` writes the
   current core's inverse reading `stateValues.numValues`: a step asks for
   the next index and the forward wraps it.

## Consequences

- The host is the renderer (December 2026). The bridge answers calls and
  cannot send updates unasked (ADR 0020), so a clock in the worker would
  need a channel the renderer interface does not have. The component is
  therefore rendered, though it draws nothing: its contract sends
  `animationOn` and `animationInterval` (outputs only of a rendered
  component, ADR 0019), and the prototype's renderer sends
  `advanceAnimation` every `animationInterval` ms while it is on, setting
  the next timer once the step is answered. An animation whose element is
  not on the page (on a paginator's page not shown) does not run.
- An animation runs only where a host drives it: a document loaded with
  `animationOn` shows its first value until the host's first call.
- Superseded (December 2026, CORE-REQUESTS row 86): `animationOn`'s rise,
  however it rose (an input bound to it too), runs the start, as the
  current core's `changedAnimationOn` does: it is the type's trigger
  condition (ADR 0042). One on at load starts with the first time the
  host tells it (ADR 0120).
- Departure: an input bound to `selectedIndex` is refused (its request
  reaches `stored` along two paths, `cells-request-reaches-its-source-twice`);
  the actions' requests go through.
- `animationMode` is a setting read in the tick (ADR 0089), a literal or
  a reference to a text; `currentAnimationDirection` is the text the
  current core shows, following the mode until a run turns `direction`
  (1 increasing, 0 decreasing; CORE-REQUESTS row 88).
- `type="math"` is refused (`cells-unsupported`).
