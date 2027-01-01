# The prototype viewer is the product viewer

Status: **accepted** 2026-12-29 by the maintainer (#2916, part of
#2868). It writes down the decision of 2026-12-10 to replace
`DoenetViewer` with the prototype viewer, and points at where each
consequence is already decided or tracked. The questions left open in the
draft were decided on acceptance (see
[Decided on acceptance](#decided-on-acceptance)). It amends ADR 0020 (see
[Amendment to ADR 0020](#amendment-to-adr-0020)).

**Done** in December 2026: the prototype is `packages/doenetml`, published
as `@doenet/doenetml`, and the 0.7 viewer is the private
`packages/doenetml-legacy`. Below, `packages/doenetml-prototype` is the
directory's name at the time.

## Context

- **The decision.** On 2026-12-10 the maintainer decided that the
  prototype viewer (`packages/doenetml-prototype`, on the cells core)
  replaces `DoenetViewer` in 0.8, under the same package name,
  `@doenet/doenetml`. No ADR records it, and ADR 0020 still describes the
  cells core as kept out of the shipped packages ("nothing it ships runs a
  cells core").
- **The contract is already decided elsewhere.** ADR 0120 (one core API,
  amended and accepted for implementation 2026-12-28) defines what a
  consumer holds and what a call returns. Its migration step 9 moves the
  prototype viewer onto that protocol. ADR 0146 (accepted 2026-12-28)
  defines the element vocabulary a renderer draws, and supersedes ADR
  0020's "a component's props are whatever its prototype renderer
  declares".
- **The switch is planned.** `packages/doenetml-prototype/docs/switch-plan.md`
  lists what is ready, the API parity of every prop, callback and export,
  the package at the switch, and the edits that flip each consumer.
- **Where the prototype stands.** It runs only on the cells core
  (`src/state/core-worker-pool.ts`): a host port, a shared worker or a
  worker of its own, as `DoenetViewer` gets its JavaScript core. It no
  longer reaches the JavaScript core. `flatDastFromJS`
  (`packages/doenetml-worker-javascript/src/flatDast/`) now serves only the
  JavaScript core's own paths: `CoreWorker` for `DoenetViewer`, and the
  JavaScript headless core that the parity and principle runners compare
  against.
- **Exit criteria.** Criterion 3 in [exit-criteria.md](../exit-criteria.md)
  counts the viewer among the consumers that must run on the cells core
  through the core API.

## Decision

1. **In 0.8 the product viewer is the prototype viewer on the cells
   core.** `@doenet/doenetml` exports it under the names, props and
   callbacks it exports today (`DoenetViewer`, `DoenetEditor` and the
   rest, per switch-plan §2). Until the switch, nothing user-facing changes.
2. **The JavaScript core serves 0.7 only**, through the current
   `DoenetViewer`, unchanged, until it is retired (ADR 0120, Decision 8).
   0.8 drops `DoenetViewer` on the JavaScript core, with no opt-in: no 0.8
   consumer reaches the JavaScript core, and none is added.
3. **The core↔renderer contract is the flat DAST as ADR 0120 (amended)
   and ADR 0146 define it:** elements by stable id; element updates as a
   call's diff; named actions and verbs, with what is writable said in the
   tree; diagnostics and error boxes in the tree. The renderers depend on
   that contract alone, not on the core's internals. This ADR adds no
   rule to it.
4. **The contract is written down as a versioned spec** before the
   switch: one page, `packages/cells-core/docs/renderer-protocol.md`, a
   hybrid: its tables (element types, props by vocabulary type, actions)
   generated from the Rust view and the core's exported types
   (`cells_wasm.d.ts`), with prose written around them. It is versioned by the
   document format's `dataFormatVersion` (`cells-<release id>`,
   `doenetml-worker/src/cells/headless.ts`), and a change a renderer must
   follow bumps it. It has these sections:
   - the tree: element, text, error, and the root with its diagnostics;
   - element ids: stability across calls, `htmlId`, annotation;
   - an element's data: props by vocabulary type (ADR 0146),
     writability, actions;
   - a call's diff: element updates, removals, new elements;
   - actions and verbs: names, arguments, transient vs committed, replies;
   - host-facing reports: state, answers, credit, variants, structure;
   - what a renderer may assume, and what it must refuse loudly (an
     unknown type or prop).
   `docs/guide/renderer.md`, which the issue names as a start, is not in
   the tree at HEAD; the spec starts from ADR 0120's amendment.
5. **What the prototype must add before the switch** is tracked in #2868's
   sub-issues and switch-plan §6, not in this ADR. On 2026-12-29 the
   renderer and viewer audits (#2920–#2925, #2927–#2930, #2934) are met,
   apart from what the parity rows in
   [CORE-REQUESTS.md](../../../test-cypress/parity/CORE-REQUESTS.md) still
   list as open.

## Consequences

- The cells core ships in `@doenet/doenetml` from 0.8. The
  `dist-cells/` split that keeps it out of `dist/` (ADR 0020, Revised)
  ends at the switch, which is one of the switch plan's edits.
- A renderer bug is fixed once, in the prototype. `DoenetViewer`'s
  renderers take only 0.7 fixes until it is retired.
- Every other renderer of the vocabulary (PreTeXt, print, a native
  viewer) reads the same spec, not the prototype's code.
- Parity work keeps comparing against the JavaScript core through
  `flatDastFromJS` until the JavaScript core is retired. That comparison
  is a test oracle, not a product path.
- Until the spec exists, the contract is ADR 0120 plus ADR 0146 plus the
  generated types. A drift between them and the prototype shows up as a
  type error or a failing prototype test, not silently.

## Amendment to ADR 0020

Added under ADR 0020's "Revised" (2026-12-29): ADR 0147 supersedes it in
part. The `dist-cells/` split holds only until the switch, from which
`@doenet/doenetml` ships the cells core.

## Decided on acceptance

The draft left these for the maintainer, who decided them on 2026-12-29:

- **The switch is as soon as possible**: when switch-plan §6 is done,
  not on a calendar date.
- **0.8 drops `DoenetViewer` on the JavaScript core**, with no opt-in for
  a release (Decision 2).
- **The spec is a hybrid**: its tables generated from the Rust view, the
  prose around them written by hand (Decision 4).
