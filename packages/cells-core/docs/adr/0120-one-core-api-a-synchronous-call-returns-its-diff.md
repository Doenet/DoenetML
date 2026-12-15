# One core API: a synchronous call that returns its diff

Status: proposed 2026-12-15. Nothing is implemented yet. It concerns every
consumer of a DoenetML core; the API it defines is the cells core's, and the
JavaScript core is left on its current paths until it is retired (Decision
6). It lives here because this is the repository's only ADR folder.

## Context

Every program that runs a DoenetML document talks to a core: the viewers,
the headless grader, the tests, PreTeXt export, printing and the language
server. Today they do it through four different interfaces, and none of
those consumers uses only the shared one.

1. `DoenetCoreWorker` (`doenetml-worker/src/coreWorkerInterface.ts`), the
   asynchronous interface a viewer reaches over Comlink. The prototype viewer
   uses it. `CoreWorker` (the Rust and JavaScript cores) and
   `CellsCoreWorker` implement it.
2. The JavaScript-only methods of `CoreWorker` that are outside that
   interface. The main viewer types its worker as `Remote<CoreWorker>`, not
   `DoenetCoreWorker`, and calls `setFlags`, `setLocaleData`,
   `initializeJavascriptCore`, `generateJavascriptDast` and
   `dispatchActionJavascript`. PreTeXt export and the language server also
   call methods outside the interface (`setFlags`,
   `returnNormalizedDastRoot`).
3. `HeadlessCore` (`utils/src/headless/types.ts`), an in-process, pull-based
   interface. `@doenet/doenetml-headless`, the principle cases and the cells
   run of the docs examples use it.
4. Direct access to internals: `PublicDoenetMLCore` and `core.core.*` in the
   JavaScript core's tests, the private fields of `CellsBridge` in the bridge
   tests, and the Rust `Document` in the cells core's own tests.

### The duplication

`HeadlessCore` and `DoenetCoreWorker` share no code, and neither is built on
the other. Each core implements both, and each implementation loads the
document its own way. There are four load paths:

- **Cells worker:** `CellsCoreWorker` → `CellsSession` (`cells/session.ts`) →
  `loadCellsDocument` (`cells/loadCellsCore.ts`) → `CellsBridge`.
- **Cells headless:** `cells/headless.ts` parses the source itself and calls
  `new Core(...)` and `new CellsBridge(...)` directly. It shares the bridge
  and the action table (`cells/actions.ts`) with the worker, but not the
  load, the flags, the state restore, the variant handling or the
  diagnostics.
- **JavaScript worker:** `CoreWorker` over the JavaScript
  `PublicDoenetMLCore`, with the Rust core as its name resolver.
- **JavaScript headless:** `javascriptHeadlessCore.ts` creates its own
  `PublicDoenetMLCore` and its own Rust resolver core, and converts with
  `flatDastFromJS`. Its comment at lines 329–343 describes what `CoreWorker`
  does and the one difference it knows of.

Measured by the jobs both sides of a core do (load, flags, state restore and
save, variant, diagnostics, credit, flat DAST, actions, path resolution,
termination), the headless implementations re-implement about 180 lines of
the cells worker path's 590 and about 350 lines of the JavaScript worker's
600. The call to the JavaScript core's `initializeWorker`, with its nine
resolver callbacks, is written out three times: twice in `CoreWorker`
(lines 566 and 826) and once in the headless core. These counts are
approximate; the behaviours below are not.

### Drift found

Each item was checked against the code on main.

**Cells core**, headless path against worker path:

1. **Grading.** The headless core's `getAnswers` and `getDocumentCredit`
   always reject, and `capabilities.grading` is `false` (`headless.ts`
   16–18, 359–369). The worker reports `score` and `answerCredits` from
   `bridge.credits()` (`worker.ts` 484–489). The stored credit is
   available; only the credit an answer would get if submitted now is not.
2. **Flags.** The headless core ignores `options.flags` (`headless.ts` 22).
   Its comment says the core takes none, but the core takes `maxNumAttempts`
   and `autoSubmit` (`loadCellsCore.ts` 129–140), and the bridge applies the
   display flags (`bridge.ts` 127–253). The worker reads `readOnly`,
   `autoSubmit`, `maxNumAttempts`, the save and load permissions and the
   display flags (`worker.ts` 138–186).
3. **Seed.** The headless core always loads a variant (default 1) with the
   seed undefined (`headless.ts` 150). The worker loads at seed 0 when no
   variant is asked for (`session.ts` 102–106, `loadCellsCore.ts` 109). A
   default headless load and a default viewer load can draw different random
   numbers.
4. **Saved-state format.** The headless core writes
   `{data_format_version: "cells-<release>", coreState, coreInfo: {variantIndex}, cid, attemptNumber}`
   (`headless.ts` 379–394). The worker writes
   `{data_format_version: "cells-<state version>", coreKind, release, state, activityId, docId, attemptNumber, onSubmission}`
   (`stateReport.ts` 75–84). Neither reads the other's, and
   `@doenet/doenetml-headless`'s `checkSavedState` reads neither: it wants
   the JavaScript core's `coreInfo.generatedVariantString`
   (`gradeState.ts` 239).
5. **A state that cannot be restored.** The headless core throws. The worker
   loads fresh and records why (`session.ts` 167–187).
6. **Refused changes.** The headless core always resolves with
   `refusedChanges: []`; the worker has no way to report them.
7. **Diagnostics.** The headless core converts them with its own `toRecord`
   (`headless.ts` 257–267): no message arguments, no narrowing of an
   accessibility position, no document order. It also collects each tick's
   `last_warnings()`, which the worker never reads.
8. **A failed rebuild.** The headless core's `dispatchAction` throws
   (`headless.ts` 295–300). The worker shows it as an error box and a
   diagnostic at the input (`bridge.ts` 564–576).
9. **Strictness.** The headless core dispatches with `strict: true`. The
   worker uses `import.meta.env.DEV`, so in production an unknown action
   only warns.
10. **Smaller differences.** The headless core computes every prop
    (`prune` false) where the worker prunes; it sends the DAST as JSON where
    the worker sends the binary encoding (ADR 0002); it passes no `words`,
    so it is English only; its `resolvePath` has no origin.
11. **Worker only.** Trap recovery, superseding of drag moves, the
    solution-view permission, events, debounced state reports and local
    IndexedDB state have no headless counterpart. Most of these belong to a
    viewer running in a worker (Decision 4); events and trap recovery are
    open (Open questions 5 and 6).

**JavaScript core**, headless path against `CoreWorker`:

12. **Flags and locale.** The headless core merges its own
    `HEADLESS_DEFAULT_FLAGS` and never calls `set_flags` on the resolver
    core. `CoreWorker` passes the caller's flags as given and calls both. The
    headless core has no locale.
13. **Saved state.** The headless core restores `coreState`, the variant,
    `initializeCounters` and the attempt. `CoreWorker`'s flat path ignores
    `initialState` (`coreWorkerInterface.ts` 44–47).
14. **Identity and error mode.** `cid`, activity id and core id differ, and
    `errorsAfterLoad` is `"warn"` in headless but the core's default
    (`"assert"` under test) in the worker.
15. **Panics.** `CoreWorker` reads the core's panic message and marks a
    document-build error; the headless core has none of this.
16. **Action names.** `CoreWorker` translates prototype and Rust action names
    to JavaScript ones (`translateJsCoreActionName`); the headless core does
    not, so its callers pass `movePoint`, and the principle cases keep a
    per-core table of action names (`cases.test.ts` 170–239).
17. **Updates outside an action.** `CoreWorker`'s flat path drops renderer
    updates that arrive with no action in flight, such as an animation's
    (`CoreWorker.ts` 993–1017). The headless core flushes them before a
    snapshot.
18. **Path resolution.** The headless core expands composites and reports
    `notUnique`. `CoreWorker.resolvePath` is the Rust resolver with no
    expansion, and `resolvePathJavascript` returns -1 for anything
    unresolved.
19. **Grading and diagnostics** exist only in the headless core; the
    JavaScript `CoreWorker` reports neither.

The pattern is the same in both cores: every behaviour written twice has
drifted at least once, and a consumer gets different answers depending on
which door it uses.

### What each consumer needs

| Consumer | Needs |
| --- | --- |
| Main viewer (`packages/doenetml`) | Load with flags, locale, attempt, variant and saved state. An update stream that the core can push into without an action in flight (animations, deferred batches with back-pressure, a document stopped by a cycle, late diagnostics). Actions with an id. Host services: animation frames, clipboard, events, solution-view permission (a request that needs an answer). State reports, `flushState`, `saveImmediately`, visibility. Many cores per worker, and a way to kill a wedged one. |
| Prototype viewer | Load, then a flat DAST; actions that return element updates; the variant and document structure; state reports, events, solution-view permission. |
| Headless grading (`doenetml-headless`) | Create from source, variant, flags and saved state. Resolve a path from the root with `notFound` and `notUnique`. Children, public properties, the flat DAST. Answers with credit now and credit if submitted. Document credit, diagnostics, serialized state. Refused changes from an action. Runs in Node. |
| Principle cases and docs examples | The headless needs, on every core, plus a reload from serialized state. |
| PreTeXt export and printing | Load with flags and a variant, return one complete evaluated flat DAST, and report errors. No actions. Runs in a worker in a browser and under Deno. Printing goes only through PreTeXt export. |
| Language server | Load source without evaluating it. Resolve a path with indices from an origin, with `notFound`, `notUnique` and the unresolved rest of the path. Positions for every source element, including those that failed. Names reachable under a node. Ideally diagnostics without running the document. Cheap to redo on every edit, in a browser worker. It never reads a value. |
| JavaScript core tests | Mostly internals: `returnAllStateVariables` (3888 calls in 308 files) and `core.core.*`. |
| Cells core Rust tests | The synchronous Rust `Document`: `resolve_path`, `value`, `cell`, `request`, `submit`, `save_state`. |


Three points stand out. Many of the main viewer's needs (many cores per
worker, killing a wedged one, debounced saves, visibility, the permission
round trip) are needs of running in a web worker, not of running a document:
headless grading, PreTeXt export, the language server and the tests have none
of them. The language server's needs are a different shape from everyone
else's: it wants analysis of source, not a running document. And the tests
that reach into internals need something no public API should offer.

## Decision

### 1. One synchronous, in-process document API

The core API is a plain object in the consumer's own thread. Every call is
synchronous. The only asynchronous step is getting the core at all, which
instantiates its WebAssembly once per thread:

```ts
const core: DoenetCore = await loadCellsCore();
const doc: DoenetDocument = core.createDocument({ render: true });
const first: CallResult = doc.load({ dast, source, flags, variantIndex, locale, attempt, savedState });
```

`load` is the first call, and its result is the whole flat DAST as a diff
from an empty document. Every later change is another call, and its result is
that change.

The invariant is: **nothing in a document changes except in response to a
call.** The core runs no timers and pushes nothing. A call is one tick (with
its follow-up ticks, ADR 0042), and when it returns, the document is settled.
The cells core already works this way: a tick is a request or an action
carried out at once (ADR 0004, ADR 0040), and since ADR 0116 an animation's
clock is its host's, which calls `advanceAnimation` as an action.

### 2. Every change is a call, and every call returns a `CallResult`

The calls that change a document:

```ts
interface DoenetDocument {
    load(input: LoadInput): CallResult;
    act(action: DocumentAction): CallResult; // a renderer action, including advanceAnimation
    submitAllAnswers(): CallResult;
    setFlags(flags: Partial<DoenetMLFlags>): CallResult;
    setLocale(locale: LocaleData): CallResult;
    setVariant(variantIndex: number): CallResult; // a reload at another variant
    loadState(savedState: SavedState): CallResult;
    grantSolutionView(componentIdx: ComponentIdx): CallResult;
    // ...the reads in section 3, and free()
}
```

Changes made by the host are calls like any other, so a consumer has one way
to learn what changed. A changed flag that hides or shows content, a new
locale, a restored state and a different variant each return the diff they
caused.

One value carries everything a call produced:

```ts
interface CallResult {
    ok: boolean; // false: the action was refused or failed; see diagnostics
    diff?: FlatDastDiff; // absent when the document was created with render: false
    events: DocumentEvent[]; // interacted, submitted, ...
    requests: HostRequest[]; // e.g. permission to show a solution
    stateChanged: boolean; // the saved state is now out of date
    credit?: { score: number; answerCredits: number[] }; // when it changed
    diagnostics?: DiagnosticRecord[]; // the whole list, when it changed
    refusedChanges: RefusedChange[]; // writes refused by fixed or fixLocation
}

interface FlatDastDiff {
    root?: FlatDastRoot["children"]; // the root's children, when they changed
    elements: Record<ComponentIdx, FlatDastElementUpdate>; // changedState, newChildren, newFlatDastElement
}
```

A consumer that does not render (headless grading, the language server, a
test that reads values) creates its document with `render: false`, and the
core skips building the flat DAST and its diff. It can still ask for the
whole tree with `getFlatDast()`.

A request that needs the host's answer, such as permission to show a
solution under `buttonRequirePermission`, is returned in `requests`. The
consumer asks the host however it likes, as slowly as it likes, and answers
with another call (`grantSolutionView`). The core never waits.

`stateChanged` tells the consumer that `saveState()` would now give
something new. When to save, and how often, is the consumer's choice.

A failure is also a result, never a later event. A refused action, a failed
rebuild and a document that cannot go on (a cycle found after load, which
the JavaScript core reports today as `documentStopped`) are each the
`ok: false` result of the call that met them, with the diagnostics that say
why. After a fatal result, every later call returns the same result until
the document is loaded again.

### 3. Reads are pure

```ts
interface DoenetDocument {
    readonly variant: { index: number; count: number; name?: string };
    getFlatDast(): FlatDastRoot;
    resolvePath(path: string | FlatPath, origin?: ComponentIdx): PathResolution; // resolved | notFound | notUnique
    getChildren(componentIdx: ComponentIdx): DocumentComponent[];
    readProperties(componentIdx: ComponentIdx, names: string[]): Record<string, unknown>;
    getAnswers(): DocumentAnswer[];
    getDocumentCredit(): DocumentCredit;
    getDiagnostics(): DiagnosticRecord[];
    getDocumentStructure(): DocumentStructure;
    saveState(): SavedState;
    free(): void;
}
```

A read changes nothing, so the invariant holds. The headless grader, the
principle cases and the docs examples use these reads now, through
`HeadlessCore`; here they lose their promises. `readProperties` reads the
schema's public properties and nothing else.

The saved state is one envelope:
`{data_format_version, coreKind, release, attempt, variantIndex, state}`,
where `state` is opaque to everyone but the core. `loadState` refuses a state
from another core or release, with a diagnostic saying why, and leaves the
document as it was (`savedStateMismatch`, as the cells worker does now).

### 4. A web worker is the consumer's business

The core API has no worker concepts: no ports, no hosted cores, no
visibility, no save scheduling, no event transport. Headless grading,
PreTeXt export, the language server and the tests call the API directly, in
their own thread.

A browser viewer that wants the core off its main thread wraps the API in a
worker of its own. That wrapper is part of the viewer, and it owns
everything that exists only because there is a worker or a host:

- message passing, and many documents per worker (today's
  `createCore`/`destroyCore`);
- killing a wedged worker;
- the animation clock: calling `advanceAnimation` every `animationInterval`
  while `animationOn` holds (ADR 0116);
- superseding rapid drag moves, so a drag does not queue without bound;
- save scheduling (the 1-second debounce, immediate on submission), local
  IndexedDB state, and `flushState`;
- sending events to the host, and visibility tracking;
- the solution-view permission round trip.

These are the parts of today's `CellsCoreWorker` and `CellsSession` that are
not document logic. `DoenetCoreWorker` becomes that wrapper's private
message protocol, which the viewer may shape as it likes, and stops being a
core API.

### 5. Analysis for the language server

The language server needs name resolution in source that changes on every
keystroke, without evaluating anything. It gets a second, smaller entry on
the same core, also synchronous:

```ts
interface DoenetCore {
    createDocument(options?: { render?: boolean }): DoenetDocument;
    analyze(dast: DastRoot): DocumentAnalysis;
}

interface DocumentAnalysis {
    resolvePath(path: FlatPath, origin: SourceNodeIdx, options?: { skipParentSearch?: boolean }): AnalysisResolution;
    namesUnder(node: SourceNodeIdx): string[];
    positions(): Map<SourceNodeIdx, Position>;
    diagnostics(): DiagnosticRecord[];
    free(): void;
}
```

`AnalysisResolution` is what the language server's adapter needs: resolved,
`notFound`, `notUnique` or `indeterminate`, with the unresolved rest of the
path. It is the same resolver a document uses, so the language server
resolves names as the core does (#2951, #3047). The cells core already has
whole-document functions with no TypeScript caller that cover part of this
(`diagnose_json`, `dast_positions_json`). The language server already runs in
its own web worker, so the synchronous calls never block an editor.

### 6. The JavaScript core is not put behind this API

The JavaScript core cannot keep the invariant. It pushes renderer updates
asynchronously, runs its own timers (animations through
`requestAnimationFrame`, deferred off-screen batches) and is asynchronous
inside. A thin adapter would have to buffer its pushes and pretend a call is
settled when it is not. `CoreWorker`'s flat path is that adapter today, and
it drops every update that arrives with no action in flight (drift 17).
Shaping the API to allow that would cost every other consumer the invariant.

The JavaScript core is being retired, so it gets no adapter. Its current
paths (`CoreWorker`, `javascriptHeadlessCore.ts`, `createTestCore`) stay as
they are and are frozen: drift 12–19 is recorded, not fixed. The comparison
tests (principle cases, docs examples) keep `HeadlessCore` as their
comparison interface until the JavaScript core goes. Its cells side becomes
a thin wrapper over the new API, so that it is no longer a second load path.

### 7. What is core-specific

These stay outside the API, in the cells core's own test utilities:

- debug dumps (`stateVariables`, timings) and internals;
- reading a prop no renderer reads, beyond the schema's public properties;
- the cells core's synchronous Rust `Document`, which tests the core, not
  the API.

### 8. Where it lives and how a consumer picks a core

- The types (`DoenetCore`, `DoenetDocument`, `CallResult`, `FlatDastDiff`,
  `DocumentAnalysis`, the saved-state envelope) live in `@doenet/utils`.
  `DoenetMLFlags` and the viewer's `defaultFlags` move there from
  `packages/doenetml/src/flags.ts`, so the core's defaults are the viewer's.
- The cells implementation is today's bridge and the document parts of
  `CellsSession` and `loadCellsDocument`, joined. It moves out of
  `@doenet/doenetml-worker`, since it is not a worker (Open question 9).
- The cells worker wrapper stays where the viewer can use it, built on the
  API like any other consumer.
- A consumer picks a core by which module it imports. With the JavaScript
  core outside the API, only the comparison tests choose between cores, and
  they do it through `HeadlessCore` until the JavaScript core goes.

```mermaid
flowchart LR
    subgraph consumers [Consumers, each in its own thread]
        V[Browser viewer: its own worker wrapper]
        H[doenetml-headless]
        T[Tests]
        P[PreTeXt export, printing]
        L[Language server]
    end
    API[Cells core API: synchronous calls, each returning a CallResult]
    V --> API
    H --> API
    T --> API
    P --> API
    L -- analyze --> API
```

### Behaviour that changes on purpose

Following the current behaviour would mean keeping two of everything, so
these change:

- An action returns its diff and everything else it produced. There is no
  callback and no subscription.
- Host changes (flags, locale, variant, a loaded state, a solution
  permission) are calls that return diffs, not options that take effect at
  the next load.
- The display flags are applied by the core, as the cells bridge does now,
  and the main viewer's main-thread overrides (`forceRendererState`) are
  `setFlags` calls.
- Every consumer gets the same defaults (seed, flags, pruning, strictness).
  A headless load of some options is the same load as a viewer's, so tests
  that relied on the headless defaults may see different random numbers.
- One saved-state envelope. Old cells states are not read, since the cells
  core has not shipped (ADR 0020).
- A failed rebuild is reported the same way everywhere: `ok: false`, an
  error box in the diff, and a diagnostic.

## Considered options

**An asynchronous session with an update subscription, the worker as its
transport.** This was the first draft of this ADR. A subscription lets
changes arrive outside any call, which is what the invariant forbids, and it
exists mostly to serve the JavaScript core's pushes. Putting the transport in
the core's package also makes the worker a core concept, which headless use
and PreTeXt export do not need.

**Make `DoenetCoreWorker` the one API.** It is a load-and-diff protocol for
one viewer over a message port. It has no children, properties, answers or
credit; its `setSource`, `initialize` and `returnDast` order is easy to get
wrong; and its host plumbing is worker plumbing.

**Grow `HeadlessCore` into the one API.** Its reads are the right ones and it
is core-neutral. But it is asynchronous everywhere, so a consumer can never
rely on a call being settled, and its actions return no diff, so a viewer
cannot use it. The decision keeps its reads, made synchronous, and gives its
actions a result.

**A thin adapter for the JavaScript core.** See Decision 6: it would have to
break the invariant or hide the core's pushes, as the flat path does now.

**Keep both interfaces and share code underneath.** It would end the
duplication but not the drift: two interfaces would still make different
choices of defaults, errors and what is reported.

## Consequences

- The cells core has one load path. `headless.ts`'s own load goes, and with
  it drift 1–11.
- A call's result is the whole truth about what it did, so a consumer never
  races the core and never needs to poll.
- Headless grading, PreTeXt export and the language server can run the
  cells core in their own thread with no worker. PreTeXt export can run
  under Deno without its inlined worker.
- The worker shrinks to what is worker-specific, and it is visibly the
  viewer's.
- The JavaScript core keeps its drift until it is retired. A consumer that
  must stay on the JavaScript core (the 0.7 viewer, PreTeXt export until
  #2952) does not benefit.
- The browser viewer must run the animation clock and save scheduling
  itself. The cells worker does both now, so this is a move, not new work.

## Migration

Each step is one PR and leaves every consumer working.

1. **Types.** Add the API types and the saved-state envelope to
   `@doenet/utils`, and move `DoenetMLFlags` there.
2. **Cells document.** Join the bridge with the document parts of
   `CellsSession` and `loadCellsDocument` into one object implementing
   `DoenetDocument`, with `CallResult` and `render: false`. The cells worker
   calls it and keeps its behaviour.
3. **Cells worker as a consumer.** Move the worker-only parts (animation
   clock, superseded moves, save scheduling, IndexedDB, events, visibility,
   the permission round trip) into the worker wrapper, which now uses only
   the public API.
4. **Cells headless.** Make `headless.ts` a thin `HeadlessCore` wrapper over
   the API, for the comparison tests. This fixes drift 1–11.
5. **Headless grading.** Let `doenetml-headless` call the cells API
   directly when it runs the cells core, and make `checkSavedState` read
   the envelope.
6. **Prototype viewer.** Move it to the wrapper's protocol, in which an
   action's reply is its `CallResult`.
7. **PreTeXt export and printing.** Call the cells API in process when the
   cells core's props meet the PreTeXt renderers' contract (#2952).
8. **Language server.** Add `analyze` to the cells core, check it against
   the JavaScript core's resolver on the #3047 corpus, then switch the
   language server's adapter to it. This retires its Rust core worker,
   `returnNormalizedDastRoot` and the adapter's own `ResolverCore`.
9. **When the JavaScript core is retired.** Remove `CoreWorker`,
   `javascriptHeadlessCore.ts`, `HeadlessCore` and `DoenetCoreWorker`.

## Open questions

1. **Action vocabulary.** The cores name the same action differently
   (`movePoint` against `move`; `updateRawValue` and `updateValue` against
   `updateValue` with text). With the JavaScript core outside the API, the
   API takes the cells core's renderer action names. Should consumers such
   as `doenetml-headless`'s `setValue` get a neutral layer above them?
2. **Who parses.** The API takes a normalized DAST. Expanding external
   references is asynchronous (the host fetches them), so it stays with the
   consumer. Should the API also accept source alone, and parse it when no
   external references need fetching?
3. **Credit if submitted.** Can the cells core compute an answer's credit
   without submitting it? `doenetml-headless`'s `gradeState` needs it; the
   stored credit is available now.
4. **Analysis cost.** The cells core resolves names during its compile. Can
   that resolution run without the later stages, fast enough for every
   keystroke?
5. **A WebAssembly trap.** The cells worker recovers by reinstantiating the
   module and reloading. Is that the API's job, done synchronously inside
   the call that trapped, or does the call report a fatal result and the
   consumer recreate the document from its last saved state?
6. **Which events are the core's.** `submitted` and `interacted` follow from
   a call and belong in `CallResult.events`. Is `viewed`, which follows from
   visibility, the wrapper's alone, or should the core take visibility as a
   call?
7. **The diff when `render` is false.** Is `render` fixed per document, or a
   per-call option, so a consumer can stop rendering after load?
8. **A rebuild's diff.** A rebuild comes back today as a diff of every
   element (`bridge.ts` 564–616). Should the diff say "replace the tree"
   instead?
9. **Where the cells implementation lives.** In a new package, or in
   `@doenet/cells-core` beside its WebAssembly, so the API ships with the
   core?
10. **The JavaScript core in comparison tests.** Is keeping `HeadlessCore`
    for the comparison tests enough, or should they stop comparing cores
    before the JavaScript core is retired?
11. **Names.** `DoenetDocument`, `CallResult` and `DocumentAnalysis` are
    working names.
