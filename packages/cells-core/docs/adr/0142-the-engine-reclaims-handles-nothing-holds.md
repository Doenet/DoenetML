# The engine reclaims handles nothing holds

Status: accepted 2026-12-23 (#3441). Amends ADR 0139 (a symbolic number).

## Context

Every math value is a handle into the document's engine: a math cell
holds one, and so does a symbolic number (ADR 0139). Until now the engine
only grew. It keeps one handle per distinct expression, so repeating a
value costs nothing, but each new value is a new expression. Over a drag
through 10,000 positions:

- `<math>$P.x + 1</math>`, reading the dragged point: about 200 bytes and
  one expression per position, 2.0 MB in all;
- a bound `<mathInput>` or a `<function>` reading it: the same, 1 to 3 MB;
- a vector's head from a symbolic tail (ADR 0139): about 300 bytes each,
  3.0 MB.

A drag through only numbers that no math reads costs nothing. Many drags
in a session, each with hundreds of positions, would grow without bound.

## Decision

1. **A build's handles are permanent.** When a build ends (a load, a
   rebuild), every handle so far is kept for good
   (`Engine::mark_permanent`). The program's templates and constants
   are among them. Garbage made before a rebuild is kept with them, a
   small leak per rebuild.
2. **A handle made since then lives while a root holds it.** The roots
   are every value the document keeps (`Document::reclaim_math`):
    - its cells;
    - the symbolic instructions' memo and tape stack;
    - the essential defaults;
    - the exact forms beside lowered maths (ADR 0141, `Built::exact`);
    - what the session carries over a rebuild: written values, parked
      ones, and the pool.

    The scan is conservative. A symbolic number holds its payload, and
    any whole number in range holds the handle of that index, whatever
    its cell's type. A number that only looks like a handle keeps an
    expression alive; it never frees a live one.

3. **Reclaimed at a quiet point.** When the outermost
   `tick_and_follow` ends, nothing but the document holds a handle.
   There, when the handles made since the last reclaim are more than
   twice those it kept, and at least 4096, each one no root holds is
   freed:
    - dropped from the hash-cons index and the template-leaf cache;
    - its slot reused by the next new expression.

    A drag of any length keeps the engine within a few thousand
    expressions of the build's. Over 10,000 positions it is below 1 MB at
    its peak, and it doesn't climb.

4. **What the host holds is pinned; a freed handle is refused.** A
   handle made or found outside a tick once a build has ended (the
   host's `parse_math`, whose value it then requests) is held through the
   next reclaim. By then the request has written it into a cell, or
   nothing holds it. A load pins nothing: all it makes becomes permanent.
   A request whose math handle or symbolic payload names a freed slot
   names nothing the host was given, so it is refused (`dropped`).
5. **A new place that keeps a value is a new root.** A value a root
   misses would read as another expression once its slot is reused: a
   silent wrong value. So every such place is added to
   `Document::reclaim_math`, as ADR 0141's exact-form map is. The
   stress build (`CELLS_RECLAIM_STRESS` set at compile time) checks it:
    - it reclaims at every quiet point;
    - it never reuses a slot, and leaves the freed one holding the symbol
      `reclaimed_handle`.

    A missed root then shows as that symbol wherever the value is read.
    A debug build also asserts, after each reclaim, that no math cell or
    symbolic number holds a freed handle. The cell cases (5,184), the
    native tests and the `load_and_tick` fuzz target were run under it.

6. **Conservative, not precise, roots.** A precise scan would read only
   the values typed as math. But the memo, the essential defaults and
   the session's carried values hold values of every type with no type
   beside them. The conservative scan reads the same places and treats
   any value that could be a handle as one, so it can only keep too
   much, never free a live handle. What it can miss is a place, not a
   value: decision 5's check is for that.

## Consequences

- An engine handle is valid only while a root holds it. Code that keeps
  one across ticks outside the roots must add itself to them.
- A whole number in a cell can keep one expression alive. The cost is
  bounded by the number of cells.
- The reclaim scans every root and every handle made since the build. It
  runs once per several thousand new handles, and a tick allocates
  nothing for it otherwise. The perf gate's counts are unchanged, except
  `symrepeat-10000`: its kept bytes fall from 35.5 MB to 26.8 MB, and its
  ticks allocate 40 KB more out of 480 MB, the mark vectors of the
  reclaims its ticks cross.
- Reuse follows the free list in index order, so a run is as
  deterministic as before (the wasm32 determinism test). Saved state
  writes a math's form, never its handle, so a reclaim doesn't change it.

## Considered options

- Keep numbers out of the engine. That is possible only where a math is
  made for display. Here it is the value itself, a math cell's handle,
  that every reader and inverse reads.
- Overwrite a handle in place when its cell changes. A copy of the value
  in another cell holds the same handle, so this is unsafe without the
  same scan.
- Count references. Every write to a cell would pay for it: the hot
  path.
