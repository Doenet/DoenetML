# One core API: a document session per core, with the worker as its transport

Status: proposed 2026-12-15. Nothing is implemented yet. It concerns the
cells core and the JavaScript core alike; it lives here because this is the
repository's only ADR folder.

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
    IndexedDB state have no headless counterpart. Some of these belong only
    in a viewer; trap recovery and superseded moves do not.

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

Two points stand out. The language server's needs are a different shape from
everyone else's: it wants analysis of source, not a running document. And the
tests that reach into internals need something no public API should offer.

## Decision

### 1. One document session per core, in process

Each core provides one in-process object, the **document session**, that
loads a document and keeps it running. It is the only place that core's
load, flags, variant, saved state, actions, credit and diagnostics are
handled. Headless use, tests, PreTeXt export and the viewers all go through
it. For the cells core it is `CellsSession` grown; for the JavaScript core it
is the part of `CoreWorker` that drives `PublicDoenetMLCore`, moved out of
the worker.

A session is made by a core's **factory**:

```ts
interface CoreFactory {
    readonly coreKind: string; // "javascript", "cells"
    readonly dataFormatVersion: string;
    create(options: SessionOptions): Promise<DocumentSession>;
}

interface SessionOptions {
    source: string;
    dast?: DastRoot; // normalized, externals expanded; parsed from source if absent
    flags?: Partial<DoenetMLFlags>;
    locale?: LocaleData;
    attempt?: { activityId?: string; docId?: string; attemptNumber?: number };
    variantIndex?: number;
    savedState?: SavedState;
    host?: SessionHost; // services only a viewer has
}
```

`create` both sets up and loads; there is no separate `setSource`,
`initialize` and `returnDast` sequence to get out of order. The defaults are
the viewer's defaults, so a headless load and a viewer load of the same
options are the same load. That settles drift 2, 3, 12 and 14 by having no
second set of defaults.

### 2. Reads are pulled, changes are pushed

```ts
interface DocumentSession {
    readonly capabilities: SessionCapabilities;
    readonly variant: { index: number; count: number; name?: string };

    // Act
    dispatchAction(action: SessionAction): Promise<ActionOutcome>;
    submitAllAnswers(): Promise<ActionOutcome>;

    // Push: the renderers' update stream, and everything else that happens
    subscribe(listener: SessionListener): Unsubscribe;

    // Pull
    getFlatDast(): Promise<FlatDastRoot>;
    resolvePath(path: string | FlatPath, from?: ComponentIdx): Promise<PathResolution>;
    getChildren(componentIdx: ComponentIdx): Promise<SessionComponent[]>;
    readProperties(componentIdx: ComponentIdx, names: string[]): Promise<Record<string, unknown>>;
    getAnswers(): Promise<SessionAnswer[]>;
    getDocumentCredit(): Promise<DocumentCredit>;
    getDiagnostics(): Promise<DiagnosticRecord[]>;
    getDocumentStructure(): Promise<DocumentStructure>;

    // State
    serializeState(): Promise<SavedState>;
    flushState(): Promise<boolean>;
    setVisible(visible: boolean): void;

    terminate(): Promise<void>;
}
```

The listener receives events:

```ts
type SessionEvent =
    | { type: "elements"; updates: Record<ComponentIdx, FlatDastElementUpdate>; actionId?: string; deferred?: boolean }
    | { type: "diagnostics"; diagnostics: DiagnosticRecord[] }
    | { type: "state"; report: StateReport; pending: boolean }
    | { type: "event"; event: DoenetEvent }
    | { type: "stopped"; reason: string };

type SessionListener = (event: SessionEvent) => void | Promise<void>;
```

The reasons:

- **One update stream, not two.** Today the JavaScript core pushes renderer
  updates and the flat-DAST path pulls them as an action's return value,
  which is why updates with no action in flight are dropped (drift 17). With
  every element update on the subscription, an action's own updates and an
  animation's arrive the same way. `dispatchAction` resolves with the
  outcome (success, refused changes, the action id) once its updates have
  been emitted. A viewer that wants the old pull shape collects the events
  tagged with its action id.
- **Back-pressure is the listener's promise.** A deferred batch is held until
  the listener's promise settles, as the main viewer's paint promise works
  now. A listener that returns nothing applies no back-pressure.
- **Reads stay pulled.** The headless grader and tests ask questions at
  moments of their choosing; a snapshot on demand (`getFlatDast`) is what
  they use now, and it costs nothing when no one asks.
- **State reports and events are pushed** because the core decides when they
  happen. The session debounces them; `flushState` sends anything pending.

### 3. Async at the boundary, sync underneath where a core can

Every session method returns a promise. The JavaScript core is asynchronous
inside, and a session reached through a worker must be. A core that is
synchronous inside, as the cells core is, pays one microtask per call. The
cells core's Rust tests keep the synchronous `Document`: they test the core,
not the API, and they are not consumers of this decision.

### 4. The worker is a transport

The worker becomes a thin layer that exposes a session over a message port.
One generic pair, `exposeSession(factory, port)` and
`connectSession(port)`, carries any core's session: the remote side gets an
object of the same `DocumentSession` type. The worker keeps what only a
worker has: hosting many sessions over transferred ports (today's
`createCore`/`destroyCore`), serializing calls, and being killable. It keeps
no document logic. Recovery from a WebAssembly trap, superseded drag moves
and the 1-second state-report debounce move into the session, so headless
use gets them too.

Host services the core calls back into (animation frames, the clipboard,
solution-view permission, which needs an answer) are a `SessionHost` object
given at `create`. Over the transport its functions are proxied; in process
they are plain functions or absent. A session without a host allows solution
views, has no clipboard and runs animations on a timer.

### 5. A separate, smaller interface for analysis

The language server does not need a running document. It needs to resolve
names in source that changes on every keystroke. Forcing it through a
session would make it pay for evaluation, which is what it pays today: it
runs a full Rust-core `return_dast` on every edit only to make the resolver
ready.

Each core therefore also provides a **document analysis**:

```ts
interface DocumentAnalysis {
    resolvePath(path: FlatPath, origin: SourceNodeIdx, options?: { skipParentSearch?: boolean }): Promise<AnalysisResolution>;
    namesUnder(node: SourceNodeIdx): Promise<string[]>;
    positions(): Promise<Map<SourceNodeIdx, Position>>;
    diagnostics(): Promise<DiagnosticRecord[]>;
}
```

It is made from source by `factory.analyze(source, dast)` and holds no
evaluated state. `AnalysisResolution` is the one the language server's
adapter needs: resolved, `notFound`, `notUnique`, or `indeterminate`, with the
unresolved rest of the path. A session's `resolvePath` is the same resolution
with composites expanded, so the two are one resolver used two ways. For the
cells core this is the load-time resolution (`compile/read/refs.rs`), which
is what #2951 and #3047 ask for.

### 6. What is core-specific

These stay outside the API, in each core's own test utilities:

- debug dumps (`returnAllStateVariables`, `cellsTimings`) and internals;
- reading a prop no renderer reads, beyond the schema's public properties;
- the cells core's synchronous Rust `Document`.

`capabilities` covers real differences between cores and nothing else. Today
that is `gradingIfSubmitted`: the cells core keeps an answer's credit as last
submitted, so `getAnswers` gives the stored credit and leaves
`creditAchievedIfSubmit` out unless the core can compute it. A capability is
not a way to leave an implementation unfinished: `loadState` goes, because a
consumer can create a new session from saved state, and no core implements
it.

The saved state is one envelope for every core:
`{data_format_version, coreKind, release, attempt, variantIndex, state}`,
where `state` is opaque to everyone but its core. A session refuses a state
from another core or release with a reason, as the cells worker does now
(`savedStateMismatch`), and loads fresh.

### 7. Where it lives and how a consumer picks a core

- The types (`CoreFactory`, `DocumentSession`, `DocumentAnalysis`, the event
  and state types) live in `@doenet/utils`, replacing
  `utils/src/headless/types.ts`, so no core package depends on another.
  `DoenetMLFlags` and the viewer's `defaultFlags` move there from
  `packages/doenetml/src/flags.ts`, since every session's defaults are the
  viewer's.
- Each core's factory lives with that core: the JavaScript one in
  `@doenet/doenetml-worker-javascript`, the cells one in
  `@doenet/doenetml-worker` beside the bridge.
- The transport lives in `@doenet/doenetml-worker`, with one worker bundle
  per core, as there already is for the cells core (`cells-worker.js`).
  `setCoreType` goes: a worker runs the core it was built with.
- A consumer picks a core by which factory it holds. In process it imports
  one (`createCellsCoreFactory()`); across a worker it calls
  `connectWorkerFactory(workerUrl)`, which returns a factory whose sessions
  are remote. A consumer that takes a `CoreFactory` parameter (as
  `doenetml-headless` already does) runs on any core with no other change.

```mermaid
flowchart LR
    subgraph consumers [Consumers]
        V[Viewers]
        H[doenetml-headless]
        T[Principle cases, docs examples]
        P[PreTeXt export, printing]
        L[Language server]
    end
    subgraph worker [Worker transport]
        X[exposeSession / connectSession]
    end
    subgraph cores [One factory per core]
        JS[JavaScript factory]
        C[Cells factory]
    end
    V --> X --> JS & C
    P --> X
    L -- analyze --> X
    H --> JS & C
    T --> JS & C
```

### Behaviour that changes on purpose

Following the current behaviour would mean keeping two of everything, so
these change:

- Renderer updates come only through the subscription. `dispatchAction` no
  longer returns element updates.
- The display flags are applied by the session for every core, as the cells
  bridge does now, not by the main viewer mutating renderer state
  (`forceRendererState`).
- A headless load uses the viewer's defaults (seed, flags, pruning, error
  mode). Tests that relied on the headless defaults may see different random
  numbers.
- One saved-state envelope. Old JavaScript-core states are still read
  through a converter, since real student data is stored in that form; old
  cells states are not, since the cells core has not shipped (ADR 0020).
- A failed rebuild is reported the same way everywhere: as an error box and
  a diagnostic, with the action's outcome saying it failed.

## Considered options

**Make `DoenetCoreWorker` the one API and run headless consumers through an
in-process worker.** The worker interface is the one viewers use, and it is
already implemented by every core. But its shape is a load-and-diff protocol
for one viewer: it has no children, properties, answers or credit; its
`setSource`/`initialize`/`returnDast` order is easy to get wrong; and its
`resolvePath` is the language server's raw resolver. The headless consumers
would need all of `HeadlessCore` added to it, at which point it is the
proposed session with a transport mixed in.

**Grow `HeadlessCore` into the one API, unchanged in style.** This is close
to the decision: `HeadlessCore` already has the right reads, is core-neutral
and is used on both cores. What it lacks is a way for the core to push, so a
viewer cannot use it. The decision is this option plus the subscription and
the host services, with the name changed because it is no longer headless.

**Keep both interfaces and share code underneath.** Factoring the shared
code (load, diagnostics, state) into helpers both call would end the
duplication without changing any consumer. It would not end the drift: the
two interfaces would still make different choices (defaults, errors, what is
reported), and every new behaviour would still be added in two places.

**Put analysis in the session.** A session could load without evaluating
and answer the language server's questions. But its lifetime is wrong for
the language server (one per edit, thrown away), and every session method
except `resolvePath` would have to refuse in that mode.

## Consequences

- Each core has one load path. The cells core's `headless.ts` and the
  JavaScript core's `javascriptHeadlessCore.ts` go, and with them the drift
  listed above.
- `@doenet/doenetml-headless` and the principle cases run on any core with
  the same results the viewer would show, including grading on the cells
  core (stored credit at least).
- The worker files shrink to transport. `CoreWorker`'s JavaScript-only
  methods, `DoenetCoreWorker` and `setCoreType` are retired.
- The language server resolves names as the core it is paired with does,
  which closes #2951 once the cells analysis exists.
- PreTeXt export takes a factory instead of hard-coding the JavaScript core,
  which is most of #2952.
- The JavaScript core gains diagnostics and grading through its worker, and
  stops dropping animation updates in the flat path.
- Cost: the main viewer, the largest consumer, has to move from its
  callback-push protocol to the subscription. That is the last and largest
  step of the migration.

## Migration

Each step is one PR and leaves every consumer working.

1. **Types.** Add the session, factory, analysis, event and state types to
   `@doenet/utils`. `HeadlessCore` stays, as a deprecated subset.
2. **Cells session.** Grow `CellsSession` into a `DocumentSession`. Make the
   cells worker expose it and make `headless.ts` a thin wrapper over it, so
   the cells core has one load path. This is the step that fixes drift 1–11
   and proves the shape on the core with the least to move.
3. **Headless consumers.** Move `doenetml-headless`, the principle cases and
   the docs examples to `CoreFactory`. Make `checkSavedState` read the
   envelope.
4. **Prototype viewer.** Move it to `connectWorkerFactory` and the
   subscription. Retire `DoenetCoreWorker` from the cells worker.
5. **JavaScript session.** Move the document logic out of `CoreWorker` into a
   JavaScript `DocumentSession`, with one call to `initializeWorker`. Make
   `javascriptHeadlessCore.ts` a wrapper over it, then remove it. This fixes
   drift 12–19.
6. **PreTeXt export and printing.** Take a `CoreFactory`; keep the JavaScript
   core as the default until the cells core's props meet the PreTeXt
   renderers' contract (#2952).
7. **Language server.** Add `DocumentAnalysis` for the cells core, run the
   conformance corpus of #3047 against the JavaScript core's resolver, then
   switch the language server's adapter to it. This retires the language
   server's use of the Rust core worker, `returnNormalizedDastRoot` and the
   adapter's own `ResolverCore` interface.
8. **Main viewer.** Move `DocViewer` to the subscription and the host
   services. Retire `generateJavascriptDast`, `dispatchActionJavascript`,
   `initializeJavascriptCore` and the rest of `CoreWorker`'s
   JavaScript-only methods.
9. **Remove `HeadlessCore`.**

The JavaScript core's internal tests (`createTestCore`) are not part of this
migration. They test the core's internals, and they keep doing so.

## Open questions

1. **Action vocabulary.** The cores name the same action differently
   (`movePoint` against `move`; `updateRawValue` and `updateValue` against
   `updateValue` with text). Should the session take one core-neutral
   vocabulary and translate inside each core, or take each core's renderer
   action names and leave translation to consumers such as
   `doenetml-headless`'s `setValue`? The decision above assumes renderer
   names, with a neutral vocabulary as a later step.
2. **Who parses.** The main viewer parses and expands external references on
   the main thread, with the host's fetcher. Should `create` always take a
   prepared DAST, with a shared `prepareDocument(source, fetchExternal)`
   helper, or parse when it is not given one, as headless does now?
3. **Credit if submitted, on the cells core.** Can the cells core compute an
   answer's credit without submitting it, or does `gradingIfSubmitted` stay
   `false` there for good? `doenetml-headless`'s `gradeState` depends on it.
4. **Is analysis cheap on the cells core?** The cells core resolves names
   during its compile. Can that resolution run without the later stages, fast
   enough for every keystroke, or does the language server need a
   resolution-only entry into the compile?
5. **The JavaScript resolver.** The JavaScript core resolves names with the
   Rust core's `ref_resolve`. If the language server moves to the cells
   resolver, does the JavaScript core's analysis keep the Rust resolver until
   the JavaScript core is retired, or does it adopt the cells one?
6. **Old JavaScript saved states.** Is a converter into the envelope enough,
   or must a session also write the old form for hosts that read it?
7. **Display-flag policy.** Moving `forceDisable`, `forceShowCorrectness`
   and similar from the main viewer into the session changes where a host
   override is applied. Is there a host that sets them after load and
   expects no reload?
8. **Visibility.** The cells and Rust cores ignore `handleVisibilityChange`.
   Should `setVisible` be required, or a capability?
9. **Many sessions per worker.** Should the transport keep today's
   `createCore`/`destroyCore` hosting as is, or should a worker always host
   sessions by id, with a single-session worker just the case of one?
10. **Name.** "Document session" is used here. `CellsSession` already exists
    and would become one; is there a better name for the interface?
