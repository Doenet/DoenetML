# A port nothing reads takes no slot

Status: implemented 2026-12-16 (`compile/ir/template.rs` `Kept`,
`build/expand/mod.rs` `Slots::slot`). Amends ADR 0019 (outputs).

## Context

A build gives every component one slot per port, so every port of a
type costs every instance of that type the same, whether or not anything
reads it. Each slot is a row of the build's per-slot tables: its source
(16 bytes), its cell class, its owner and scope, its cell, and the lists
emit makes of defining slots. That is about 60–75 bytes at the build's
peak, which is the load's peak and sets the wasm memory's high water.

Most of those slots end in the one dead cell (ADR 0019). `sir.doenet`'s
main build made 45,197 slots for 4,952 components and 3,130 cells:
18,382 defining slots were dead and 10,879 were pooled constants. Two
changes made the cost visible:

- `disabled` on every container (ADR 0122) added 1,103 slots, of which
  1,085 were dead, and 3 pages to the long session.
- Four props on a table's `<cell>` added about 570 bytes per cell.

Every future prop on a type that is repeated would pay the same.

Which ports are live is already known before any build: the check's walk
of the template graph marks each port `LIVE` (`PortAttrs`), and a build
reads that record (ADR 0019's amendment of 2026-10-29).

## Decision

1. **An unread port of a value of its own is elided.** A pruned compile
   lays out each template (`Kept::lay_out`, after the check). A port is
   *elided* when it is neither `LIVE` nor `WRITABLE`, and its plan is a
   value of its own: a constant, a given value, given text, given math
   with no reference, or a scope constant. A build gives no instance of
   the element a slot for an elided port. The element's other ports take
   its slots in order.

2. **One helper turns a port into a slot.** `Slots::slot(comp, pi)` is the
   only place a port becomes a slot, and `Slots::port_of` is its inverse.
   An elided port's slot is the build's one *elided slot*, whose cell is
   the dead cell. So what reads an elided port reads what it read before,
   when it had a slot that pruning made dead. `set_source` keeps the
   elided slot's source, so nothing is wired through it. Emit refuses a
   build where a live cell reads the elided slot. The live walk names the
   elided slot, so it can only be made live by such a reader.

3. **A port planned as a flow is kept, live or not.** A build may alias a
   flow's slot into a live cell that the template graph keeps apart. For
   example, an `<interval>` child's `value` aliases its math, which a list
   entry reads through it. A reader through such a port reads that live
   cell, so the port needs its slot. Only a value of its own defines its
   own cell in both the template graph and the build, so for it the record
   is exact.

4. **What a build reads of a port's plan, it reads from the plan.** An
   aggregate reads a constant flag (`aggregateScores`, `handGraded`) while
   it builds. For an elided flag it reads the plan's constant, as the
   template graph does. A port's type is read from its template slot
   (`port_value_type`).

5. **The layout is a word per element.** An element's elided ports are a
   bit each among its first 64 (`Kept::mask`). A port's slot is its
   position less the elided ports before it, a popcount. A build keeps the
   word per component (`elided_ports`); zero means nothing is elided. A
   port past the 64th is always kept. An unpruned load (`prune` off)
   elides nothing.

6. **Nothing outside the build changes.** The document's prop table
   (`prop_cells`) still has a cell per public port, the dead cell for an
   elided one. Positions, `comp_cells`, `prop_cells` and saved state keyed
   by template slot are as they were. A pruned document refuses to read a
   prop whose cell is not live, as before.

7. **An item read by position is any of the items** (amended 2026-12-25).
   One iteration stands for every iteration, so `$c[$i]`, or the item of a
   repeat over a `<collect>`, named the first of the things gathered in the
   template graph, and only its ports were live: the others' were elided,
   and the build failed the whole document. Each value read so now has the
   others' as later definitions (`Stamp::over_items`), as a specialization
   has its other source. They are the reader's, not the first item's, so an
   item that reads another is no loop.

## Consequences

- `sir.doenet`: a fresh wasm instance's load takes 43 pages, down from 53.
  The long session after one load of sir is 84 pages, down from 90, and is
  now bounded by the symbolic drags before it. The perf gate's repeated
  symbolic shape peaks 14–16% lower; every other shape's load allocates
  0.3–1.7% less.
- A prop nothing reads, whose plan is a constant or a given value, now
  costs its plan and graph node once per template, not a slot per
  instance.
- `tests/live.rs` checks that a pruned load and an unpruned one agree on
  every live value and save the same state, and that a pruned build of a
  hundred paragraphs makes at least a slot fewer per paragraph.
- To revert: lay nothing out (`Kept::default()` in `compile/mod.rs`). Every
  mask is then zero and every port is its slot.
