# One core API: a synchronous call that returns its diff

Status: proposed 2026-12-15. Nothing is implemented yet. It concerns every
consumer of a DoenetML core; the API it defines is the cells core's, and the
JavaScript core is left on its current paths until it is retired (Decision
8). At its migration it supersedes ADR 0116's host-called `advanceAnimation`
(time becomes an input, Decision 1). It lives here because this is the
repository's only ADR folder.

Amended 2026-12-28 (accepted for implementation): the tree a consumer holds and the names of
what a call returns and what a consumer requests, from the consumer's side (see the amendment at the
end).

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
    viewer running in a worker (Decision 6), events included (Decision 3);
    a core panic is a fatal result the consumer recovers from
    (Decision 3).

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
| Main viewer (`packages/doenetml-legacy`) | Load with flags, locale, attempt, variant and saved state. An update stream that the core can push into without an action in flight (animations, deferred batches with back-pressure, a document stopped by a cycle, late diagnostics). Actions with an id. Host services: animation frames, clipboard, events, solution-view permission (a request that needs an answer). State reports, `flushState`, `saveImmediately`, visibility. Many cores per worker, and a way to kill a wedged one. |
| Prototype viewer | Load, then a flat DAST; actions that return element updates; the variant and document structure; state reports, events, solution-view permission. |
| Headless grading (`doenetml-headless`) | Create from source, variant, flags and saved state. Resolve a path from the root with `notFound` and `notUnique`. Children, public properties, the flat DAST. Answers with credit now and credit if submitted. Document credit, diagnostics, serialized state. Refused changes from an action. Runs in Node. |
| Principle cases and docs examples | The headless needs, on every core, plus a reload from serialized state. |
| PreTeXt export and printing | Load with flags and a variant, return one complete evaluated flat DAST, and report errors. No actions. Runs in a worker in a browser and under Deno. Printing goes only through PreTeXt export. |
| Language server | Load source without evaluating it. Resolve a path with indices from an origin, with `notFound`, `notUnique` and the unresolved rest of the path. Positions for every source element, including those that failed. Names reachable under a node. Ideally diagnostics without running the document. Cheap to redo on every edit, in a browser worker. Today it reads no value; hover previews or messages that show values may later need some. |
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
const core: DoenetCore = await loadCore(); // from @doenet/doenetml-core
const doc: DoenetDocument = core.createDocument({ render: true });
const first: CallResult = doc.load({ source, externals, flags, variantIndex, locale, attempt, savedState });
```

`load` is the first call, and its result is the whole flat DAST as a diff
from an empty document. Every later change is another call, and its result is
that change.

The invariant is: **nothing in a document changes except in response to a
call.** The core runs no timers and pushes nothing. A call is one tick (with
its follow-up ticks, ADR 0042), and when it returns, the document is settled.
The cells core already works this way: a tick is a request or an action
carried out at once (ADR 0004, ADR 0040).

**Time is an input.** The core keeps no clock. The host tells the document
what time it is with `setTime(now)`, in milliseconds, and each such call is
one tick like any other. Every `CallResult` may carry `nextWakeAt`, the next
time the document needs to hear from the host; the host keeps one timer for
it and calls `setTime` when it fires. Elapsed time is computed from `now`,
not from a count of steps, so it stays right across a sleeping laptop and a
reload. Tests and headless grading choose the time and get the same result
on every run. On an exam server the server wrapper supplies `now`, so a
client cannot tamper with a timed exam.

An animation (`<animateFromSequence>`) is the first user. `animationOn` is a
writable property, so starting and stopping one is a plain request; a step
happens when `now` passes the time of the next step. It keeps when it last
stepped (`lastStepAt`, saved with the state), and a started one learns the
time from the next `setTime`, so the result that starts it asks to wake at
once (the last time the host gave, else 0). Far behind (more than 1000
steps, after a sleeping laptop), it takes one step and goes on from `now`,
rather than replaying every step. This supersedes ADR
0116's actions, in which the host calls `advanceAnimation` every
`animationInterval` while the animation is rendered: with time an input,
headless use and PreTeXt export can drive an animation too (PreTeXt export
sets one fixed time).

A `<timer>` component may come later; it is named here only to check the
design. It would store when it started and ask to wake at its next
displayed second and at its expiry. What it does (whether it keeps running
while the page is closed, and what happens when it expires) is for a later
decision, and this ADR's migration implements none of it.

**The contract is the Rust API.** The API is the cells core's Rust
`Document` (`crates/cells-core/src/document`) and the serde types it takes
and returns. The TypeScript types are generated from them with
`tsify-next`, which the old Rust core already uses for its `*PropsInText`
types, so it adds no dependency. WebAssembly and a future native core are two bindings of
one API. A TypeScript definition written beside a Rust one would drift from
it, which is the problem this ADR exists to remove. Everything that crosses
the boundary is plain, serializable data: no `Map`, no class instances, no
callbacks.

**In process, and remote by wrapping.** The synchronous API runs in the
consumer's process. A core on a server, with renderers in a student's
browser (for a high-stakes exam whose answers a student must not be able to
inspect), is a server wrapper that calls the API synchronously and a client
wrapper that turns renderer actions into requests and applies the diffs it
gets back. That is mechanical, because every call is plain data in and out
and the core pushes nothing. The server wrapper may push, for example the
diffs of the `setTime` calls its clock makes; the core still does not.

### 2. The input is DoenetML source

A consumer passes DoenetML text, never a DAST. Parsing and normalization
(`lezerToDast`, `normalizeDocumentDast`, the typed-list rewrites, the
schema) happen once, behind the API: each binding parses the source before
calling the core, and only the Rust core takes a DAST. The WebAssembly
binding parses in its TypeScript layer with `@doenet/parser`'s Lezer
grammar, and passes the DAST in the binary encoding of ADR 0002. The parser
stays in TypeScript until someone wants a native core: porting the grammar is
large, gains nothing on the web, and the language server depends on Lezer
too. A native binding needs a Rust parser first.

Today every load path parses on its own: the main viewer on its main thread,
the prototype in its thunks, the cells headless core (always as JSON), the
JavaScript headless core (with a fetcher that throws), PreTeXt export (with
its own rewrites) and the language server. The drift in encoding and in
external references (items 7, 10 and 14 above) comes from that. With one
parse behind the API there is nothing left to drift.

The core does no I/O. When a load finds external references it cannot
resolve, its result says so and lists them:

```ts
interface CallResult {
    // ...as in section 3
    unresolvedExternals?: ExternalReference[]; // { uri, cid?, position }
}
```

The consumer fetches them however it likes and loads again with
`externals`, a map from each reference's URI (or cid) to its source. A
document with no external references loads in one call.

PreTeXt export takes the evaluated flat DAST from the API instead of parsing
itself. Today it rewrites the source tree before loading
(`addPrefigureRendererToGraphs` and `addCascadeRevealAll` in
`doenetml-to-pretext/src/utils/pretext/preprocess-dast.ts`): every `<graph>`
gets `renderer="prefigure"` and every `<cascade>` gets `revealAll`. A
consumer no longer edits a DAST, and the API offers no way to inject
attributes or set per-tag attribute defaults, since that would let a
consumer make the core's output differ from what the DoenetML alone says.
Instead there are two display flags beside `showSolutions`, `showFeedback`
and `solutionDisplayMode`:

- `graphRenderer`: `"prefigure"` draws every graph as PreFigure;
- `revealCascades`: `true` shows every step of every cascade.

When set, such a flag wins over the author's attribute, since PreTeXt needs
every graph as PreFigure. When unset, as in normal viewing, the authors'
attributes apply as usual. `doenetml-print` uses the same flags, and the two
rewrites go away once PreTeXt export is on the API.

**What a flag may do.** A flag may change only how a document is presented:
what is shown, hidden or revealed, and how it is drawn. It never changes a
document's values, its credit or its structure. Every flag, present and
future, is judged against this rule, and it holds with no exceptions: no
flag can change a grade. So `autoSubmit` (an answer is submitted as its
response changes, which decides when credit is recorded) and
`maxNumAttempts` (a cap the host sets on top of the author's, which decides
whether a later submission earns any) are not flags. They move into the
attempt options `load` takes, beside `attemptNumber`:

```ts
interface Attempt {
    activityId?: string;
    docId?: string;
    attemptNumber?: number;
    autoSubmit?: boolean;
    maxNumAttempts?: number | null;
}
```

The editor's Lezer syntax highlighting is not a core consumer and stays as
it is.

### 3. Every change is a call, and every call returns a `CallResult`

The calls that change a document:

```ts
interface DoenetDocument {
    load(input: LoadInput): CallResult;
    request(changes: PropChange[]): CallResult; // section 4
    submit(answer?: ComponentIdx): CallResult; // one answer, or all of them
    trigger(componentIdx: ComponentIdx): CallResult; // a button, callAction, triggerSet, a clicked point
    revealSolution(componentIdx: ComponentIdx): CallResult;
    grantSolutionView(componentIdx: ComponentIdx): CallResult;
    setFlags(flags: Partial<DoenetMLFlags>): CallResult;
    setLocale(locale: LocaleData): CallResult;
    setVariant(variantIndex: number): CallResult; // a reload at another variant
    loadState(savedState: SavedState): CallResult;
    setTime(now: number): CallResult; // milliseconds; section 1
    // ...the reads in section 5, and dispose()
}
```

Changes made by the host are calls like any other, so a consumer has one way
to learn what changed. A changed flag that hides or shows content, a new
locale, a restored state and a different variant each return the diff they
caused.

One value carries everything a call produced. Its fields are of two kinds,
and the API declares which is which. **Viewer-facing** fields are what a
renderer needs: `diff` and `requests`. **Host-only** fields are for the
program that runs the document, never for the student's browser: `answers`,
`score`, `stateChanged`, `nextWakeAt`, and (probably) `diagnostics`, together with
`saveState()` and the source. A remote wrapper forwards only the
viewer-facing part.

```ts
interface CallResult {
    ok: boolean; // false: the call was refused or failed; see diagnostics
    // viewer-facing
    diff?: FlatDastDiff; // absent when the document was created with render: false
    requests: HostRequest[]; // e.g. permission to show a solution
    // host-only
    stateChanged: boolean; // the saved state is now out of date
    nextWakeAt?: number; // when to call setTime next, in ms; absent: never
    score?: number; // the document's credit, when it changed
    answers?: AnswerChange[]; // each answer whose credit or submission changed
    diagnostics?: DiagnosticRecord[]; // the whole list, when it changed
    refusedChanges: RefusedChange[]; // requested writes the core refused, with why
    unresolvedExternals?: ExternalReference[]; // load only; section 2
}

interface AnswerChange {
    component: ComponentIdx;
    answerNumber?: number; // its place among the answers written in the source
    name?: string;
    creditAchieved: number; // as last submitted
    numSubmissions: number;
    maxNumAttempts?: number;
    numAttemptsLeft?: number;
    submitted?: {
        // present when this call submitted it
        response: unknown[];
        responseText: string[];
        componentTypes: string[];
    };
}

interface FlatDastDiff {
    root?: FlatDastRoot["children"]; // the root's children, when they changed
    elements: Record<ComponentIdx, FlatDastElementUpdate>; // changedState, newChildren, newFlatDastElement
}
```

A consumer that does not render (headless grading, the language server, a
test that reads values) creates its document with `render: false`, and the
core skips building the flat DAST and its diff. It can still ask for the
whole tree with `getFlatDast()`. `render` is fixed when the document is
created; a consumer that wants to stop rendering creates another document
from `saveState()`.

A request that needs the host's answer, such as permission to show a
solution under `buttonRequirePermission`, is returned in `requests`. The
consumer asks the host however it likes, as slowly as it likes, and answers
with another call (`grantSolutionView`). The core never waits.

`stateChanged` tells the consumer that `saveState()` would now give
something new. When to save, and how often, is the consumer's choice.

**The core produces no events.** Statements in the xAPI style (`interacted`,
`submitted`, `viewed`, and the JavaScript core's others) are built by the
consumer that wants them, from the call it made and the result it got. Only
the browser viewer's worker wrapper wants them; headless grading, PreTeXt
export, the language server and the tests never see one. That works because
every field the cells worker's events put in a statement (`cells/events.ts`)
is in a call or its result:

| Statement | Field | From |
| --- | --- | --- |
| `submitted` | `object.componentIdx`, `answerNumber`, `rootName` | `AnswerChange` `component`, `answerNumber`, `name` |
| | `result.response`, `responseText`, `componentTypes` | `AnswerChange.submitted` |
| | `result.creditAchieved`, `numSubmissions`, `maxNumAttempts`, `numAttemptsLeft` | `AnswerChange` |
| | `context.componentNumber`, `componentCreditAchieved`, `docCreditAchieved` | `AnswerChange.submitted.context` (added for #5944) |
| `interacted` (a point moved) | `object.componentIdx`, the coordinates | the `request` the consumer made, and the diff for where the point landed |
| `viewed` (a solution opened) | `object.componentIdx` | the `revealSolution` call, with `ok` true |

Which answers a call submitted is in the result: those with `submitted`.
The cells worker learns it today by comparing every answer's
`numSubmissions` before and after a tick (`submissionCounts`). Whether a
statement is sent at all (`allowSaveEvents`, a read-only document, a refused
change) is the wrapper's decision, from its flags and the result's `ok` and
`refusedChanges`.

**Element ids are stable.** An element's id follows its component's stable
identity (its DAST node and its scope) for the life of the document, across
every call, rebuild included. The API guarantees this. So a rebuild's call
returns the ordinary diff, never "replace the tree": the implementation
computes every element again, compares each with what it last returned, and
the diff holds only what differs. The bridge already works this way
(`_assignIds`, `_afterTick`, `_diff`). The cost is the computation, which is
over the whole document because the cells core rebuilds whole (ADR 0004).
The gain is a diff the size of the change, and renderers that keep their
focus and their own state across a rebuild.

An element also carries its `htmlId` beside its id (`ElementData.htmlId`):
its id in the viewer's page, which a link (`<ref>`) targets. It is the
component's root name, the shortest reference to it from the document
(`a.b:2.c` for `$a.b[2].c`), from the core's own name resolution, as the
JavaScript core's `getRendererId` gives it; `_id_<n>` with `n` its element
id when it has none, so it too is kept across a rebuild. A component whose
name or place would tell the order its author wrote it in (a matching's
items) gets an opaque id instead of an indexed name, the same for as long
as the document runs. A withheld element gets none, and does not count
when a name is unique.

JSON has no NaN, so a number prop that may be NaN is `number | null` in the
API, and a viewer reads null as NaN. If a renderer ever needs to tell a NaN
from a missing value, the transport is revisited.

A failure is also a result, never a later event. A refused call, a failed
rebuild and a document that cannot go on (a cycle found after load, which
the JavaScript core reports today as `documentStopped`) are each the
`ok: false` result of the call that met them, with the diagnostics that say
why. After a fatal result, every later call returns the same result until
the document is loaded again.

A core panic is a fatal result too: the call that hit it returns
`ok: false`, and so does every later call until a reload. Every binding
catches panics and turns them into this result: in WebAssembly a panic is a
trap, and across a native FFI boundary an uncaught panic aborts the process.
The API does not recover by itself, since reinstantiating a WebAssembly
module would discard the document. A consumer that wants to go on (the
browser viewer's wrapper) creates a new document from its last
`saveState()`, as the cells worker does inside itself today (`session.ts`
201–263).

**The flat DAST is a visibility boundary.** Under the current flags, a diff
holds only what the viewer may see. Hidden content, unrevealed solutions,
feedback while `showFeedback` is off, and anything that reveals correctness
are absent from it, not present and hidden by a renderer. This is the other
side of the rule for flags (Decision 2): a flag decides what is shown, and
what is not shown is not sent. The cells bridge already withholds content
under the display flags (`bridge.ts` 126–253), but whether its flat DAST
meets this everywhere has not been audited (#3307, migration step 3).

Only the viewer-facing part of a result crosses this boundary: `diff` and
`requests`, and `getFlatDast`, which returns the same tree. The host-only
paths are trusted and unfiltered: `readProperties`, `getAnswers`,
`getDocumentCredit` and `saveState` read hidden content and correct
responses alike, because the programs that read them (a grader, analytics,
an AI tutor, an instructor's dashboard) need both.

**The boundary is about permission, not about one renderer.** Permission
decides which elements and values may appear: never send what this viewer
may not see is the security rule. Within that, an element's props describe
what the element is, not what today's React renderer happens to read. Other
renderers (accessibility tools, PreFigure and print, a native viewer, a
text-only one) need the visible content in other forms. Today's contracts
fall short of this in places: a point in a graph is sent only its numerical
coordinates, with no `coordsLatex` (`contracts.ts` 1051), and a curve in a
graph is sent sampled, as a `polyline` (`contracts.ts` 961 and 993).
Trimming props to what one renderer uses is a separate optimisation, not
part of the contract. Because the context (in a graph or not) changes both
an element's name and its props, the schema describes props by type and by
context. The contracts are redesigned to follow this rule in migration
step 5, when the flat DAST moves into Rust.

### 4. A consumer changes values by requesting them

There are no renderer action names. The flat DAST already shows each
element's public properties, so a consumer changes a document by asking for
new values of those properties:

```ts
interface PropChange {
    component: ComponentIdx;
    prop: string; // a public property, as the flat DAST and the schema name it
    index?: number; // one item of a list property, from 1; absent: the whole value
    value: unknown; // in the encoding readProperties returns it in
}
```

**A value is in its property's writable encoding.** A request's value is
in the encoding `readProperties` returns for that property: a math as text
in DoenetML's math syntax, a text as its string, a boolean as true or
false, a number as itself, and a property of several cells (a point's
`coords`, a list) as an array of them. Display forms, such as a math's
LaTeX, are separate properties and never writable. The core parses math
text as the component parses what is typed into it (a `<mathInput>`'s
`splitSymbols`, a `<mathInput list>`), so parsing stays in the core. A value
not in the encoding, or math text that does not parse, is refused as
`invalidValue`.

**A math input takes LaTeX too.** The viewer's math editor produces LaTeX,
and parsing belongs in the core, so a `<mathInput>`'s `value` will also take
`{ latex: string }`, parsed in the core with the input's settings (the math
engine already parses LaTeX, for `format="latex"`). One property keeps one
meaning, and the text form stays the one `readProperties` returns. It is
not taken yet: the prototype's math input sends text, and the viewer's
first LaTeX request comes with the cells worker on the API (migration step
6).

Typing, dragging, sliders, choices, a Parsons arrangement, a matrix's size
and a graph's bounding box are all property requests. The changes in one
`request` are one tick, so points dragged together move together (ADR
0006): the changes on points (a point's `coords`, a vector's `head`, a
polygon's `vertices` or one of them; the core says which props are points)
are one point group, and the others plain requests, in the same tick.

**What a drag means is the core's.** Where a reader's drag moves something
other than the property it names, the core says so, and the API follows
it: a circle's `center` (the center as a reference) is written as its
numerical center, which is what a drag of the circle moves; one point of a
ray moved alone asks for the other where it is; a whole drag of a line
given by a point and a slope writes its first point. Each type declares
these beside its props (`drag { renames, anchors, rule }`, ADR 0125). No
consumer, adapter or renderer keeps such a rule (#3369).

**One item of a list.** A change with `index` writes that item of a list
property alone (`{ prop: "vertices", index: 2, value: [x, y] }`, one vertex
dragged); without it, a change writes the whole value. A whole-value write
writes every item, those it leaves where they are included, which is not
the same as dragging one: a shape whose items constrain each other answers
each differently.

**Inputs have two properties.** A typed input has `immediateValue`, written
while the student types, and `value`, the committed answer. Typing is a
request for `immediateValue`; Enter or leaving the input is a request for
`value`. Authors can use either (`$mi.immediateValue` for a live preview,
`$mi.value` for grading); half-typed math such as `x+` never reaches answers
or graphs; uncommitted text is in the saved state and survives a reload;
and no flag on the request is needed. The cells core keeps them apart in a
text input, a math input and a code editor (#3277; the code editor since
ADR 0118), and the API runs the input's own actions: a request for
`immediateValue` is its `updateImmediateValue`, which may be made when one
for `value` may; a request for a text input's or a code editor's `value`
is that edit typed and entered (`updateValue`), so an entry its value
refuses snaps back, as Enter does. A math input's `value` is a plain write
of its `expr`, as the bridge writes what is entered with its text. Which
request runs which actions is the core's (`Built::write_actions`).

**A drag is requests that name it** (amended by A20). Mid-drag, the
dragged position is the position, and each move is an ordinary request
that carries the drag's id; its end says so. Skipping saves and events
during a drag is the wrapper's job: it debounces saves on `stateChanged` and
records one event for a drag, at its end. Superseding stale moves is the
worker's (`session.ts`), not the core's. The one thing the core does with a
drag is keep a `<sort>`'s order while it is open (A20).

The core decides each requested change the way its tick already does:
carried out exactly, projected onto what is allowed (a point attracted to a
curve), left unchanged, dropped, or carried out by a rebuild. A write to a
property a consumer may not write (a computed one, a `fixed` one, a
non-draggable point's coordinates, credit) is refused and listed in
`refusedChanges` with the reason.

**Which properties are writable.** Each element of the flat DAST carries
`writable`, the list of its properties a consumer may request now, each an
entry `{ prop, items?, whole?: false }`. It replaces today's `action_names`,
and a diff updates it when it changes (a point made `fixed` loses its
coordinates). The schema says which properties of a type are ever writable,
for tools that need to know before loading. A property is writable when its
component's definition marks each of its cells interactive, no `fixed`,
`fixLocation` or `fixAxes` holds it now, and its drag flag lets it move; a
read-only document has none. The drag flag is the one the current core's
move actions read: one part moved alone (a vertex or an end written with
`index`, a vector's `head` or `tail`) its own flag (`verticesDraggable`,
`endpointsDraggable`, `headDraggable`, `tailDraggable`); more than one part
of a component in one request, or a whole prop, `draggable`. A change a
false flag forbids is refused as `notWritable`. Unlike a hold, a flag
governs only requests on its own component, so an input bound to a
non-draggable point still moves it.

An entry `{ prop }` alone means the whole prop and each of its items may
be written. Where a list's items differ, `items` lists those that may be
written alone (from 1; `[]` for none), and `whole: false` says the whole
may not be: a polygon with `verticesDraggable="false"` is
`{ prop: "vertices", items: [] }`; one with `draggable="false"
verticesDraggable` is `{ prop: "vertices", whole: false }`; one whose first
vertex is a fixed point is `{ prop: "vertices", items: [2, 3], whole:
false }` (#3369). A
solution's `open` is writable only to
close it: opening it is `revealSolution`, for its permission. A refused
change's reason is `notWritable`, `fixed`, `fixLocation`, `readOnly` or
`invalidValue`.

**The few verbs** are for events that are not values:

- `submit`, one answer or all of them: it records an attempt and computes
  credit, it is not idempotent, and it must not be forgeable as a request
  for `numSubmissions + 1`;
- `trigger`: a button, `<callAction>`, `<triggerSet>`, `<updateValue>`, and a
  point clicked or focused (which fires the triggers that wait on it), where
  there is no value to set;
- `revealSolution`, with its permission request, and `grantSolutionView`: a
  round trip through the host.

**The verb set is closed.** Values change through property requests, and
only events that are not values get verbs. A new kind of event needs a
change to this ADR, not just a new verb, so that the API does not drift
back into a vocabulary per component. Against the JavaScript core's
per-component actions, requests are discoverable through `writable`; one
generic call serves tests, fuzzing, the network and the exam server alike;
and they match how the core already resolves requests. The costs are that a
request does not say what the student meant, and that a renderer computes
whole values (a subset with one point toggled) instead of naming an edit.

**Intent is derived, not sent.** A request carries no label of intent:
the core would then hear two stories about the same change. Where analytics
need intent ("added a point"), the wrapper that builds events derives it by
comparing the value before and after, for the few widgets where it
matters.

**Widget edits become writes of the whole value.** The edits the cells
core now takes as named actions all produce a plain value, so each becomes a
request for that value:

| Today | Becomes a request of |
| --- | --- |
| `choiceInput` `updateSelectedIndices` (several selected) | `selectedIndices` |
| `subsetOfRealsInput` `addPoint`, `deletePoint`, `movePoint`, `togglePoint`, `toggleInterval`, `clear`, `setToR` | `value`, the new subset; the renderer already draws its points and intervals, so it computes the edited subset |
| `orbitalDiagramInput` `addRow`, `removeRow`, `addBox`, `removeBox`, `addUpArrow`, `addDownArrow`, `removeArrow`, `updateRowText` | `value`, the new diagram |
| `orbitalDiagramInput` `selectRow`, `selectBox` | `selectedRowIndex`, `selectedBoxIndex` |
| `codeEditor` `updateImmediateValue`, `updateValue` | `immediateValue` while typing, `value` on commit |
| `textInput`, `mathInput` and the other typed inputs: typing, then Enter or blur | `immediateValue`, then `value` (separate cells after migration) |
| `parsons` `updateArrangement` | the arrangement (order and indents) |
| `paginator` `setPage` | `currentPage` |
| `animateFromSequence` `startAnimation`, `stopAnimation`, `toggleAnimation` | `animationOn`; its steps come from `setTime` (Decision 1) |
| `hint` open and close, `solution` close | `open` (opening a solution is `revealSolution`, for its permission) |

Where the property a table row names does not exist yet under that name, the
migration adds it. No widget edit was found that cannot be written as a
value; `reset`, where it exists, is a `trigger`.

**Removed:** the bridge's renderer-action table (`cells/actions.ts`), the
JavaScript `CoreWorker`'s `translateJsCoreActionName`, the principle cases'
per-core `DRIVERS` table, and `doenetml-headless`'s hard-coded
`updateRawValue` and `movePoint`. This settles drift 16 for every consumer
of the API.

### 5. Reads are pure

```ts
interface DoenetDocument {
    readonly variant: { index: number; count: number; name?: string };
    getFlatDast(): FlatDastRoot;
    resolvePath(path: string | FlatPath, origin?: ComponentIdx): PathResolution; // resolved | notFound | notUnique
    getChildren(componentIdx: ComponentIdx): DocumentComponent[];
    readProperties(componentIdx: ComponentIdx, names: string[]): Record<string, unknown>;
    getAnswers(): DocumentAnswer[]; // each with its credit as last submitted
    getDocumentCredit(): DocumentCredit;
    getDiagnostics(): DiagnosticRecord[];
    showReference(ref: string, at?: string): ReferenceShown; // a reference the load declared
    getDocumentStructure(): DocumentStructure;
    saveState(): SavedState;
    dispose(): void;
}
```

A read changes nothing, so the invariant holds. The headless grader, the
principle cases and the docs examples use these reads now, through
`HeadlessCore`; here they lose their promises. `readProperties` reads the
schema's public properties and nothing else. It never returns a value the
core did not compute. A document that renders is pruned: it computes only
what its renderers and graders read (as the viewer's does), so a property
nothing reads is refused, naming the pruning, rather than read stale. A
document made with `render: false` computes every property, so a host that
reads properties freely uses one; computing a pruned property on demand is
a later optimisation, not part of the contract.

**A reference is shown where the document doesn't have it.**
`showReference(ref, at)` gives what a reference (`$P.x`, one reference with
literal indices) shows and is, as if written as the last child of the
component the path `at` names (the root when left out), in that component's
scope and iteration. It gives a flat DAST with element ids of its own, each
component it makes with its `value` (or its `coords`), and the diagnostics
it causes, which are none of the document's. A reference that names nothing
gives its diagnostics. A malformed reference, or an `at` that names no one
component, throws. It is the contract `HeadlessCore.showReference` has
(#3363), so principle cases and docs expectations check references
without writing them into the source.

The cells core resolves a reference when it compiles, so the references are
declared at load (`LoadInput.references`, each `{ref, at?}`). A reference
not declared throws. The core compiles the declared ones with the document
and apart from it, as reference sites:
- each is planned as a `$ref` child written last in the element its path
  names (or in a repeat's iteration) would be, and is built in each
  instance of that place;
- it is in no component's children;
- its nodes come after the document's, and the version hash and the
  whole-source scans (`mentions_part`) are the document's alone;
- what it causes is reported for it, not the document.

So declaring references changes nothing the document shows, saves or
reports, at any variant. A document that renders and declares references
computes every property (it is not pruned), since nothing the document
draws reads a site's cells.

**Credit is as last submitted.** There is no "credit if submitted now".
Grading uses the credit each answer has as last submitted. To learn what a
response would score, a consumer requests it and submits; if the real
document must not change, it does so on a second document loaded from
`saveState()`. `HeadlessCore`'s `capabilities` go with it: no core lacks
anything the API offers.

The saved state is one envelope:
`{data_format_version, coreKind, release, attempt, variantIndex, state}`,
where `state` is opaque to everyone but the core. `loadState` refuses a state
from another core or release, with a diagnostic saying why, and leaves the
document as it was (`savedStateMismatch`, as the cells worker does now).

### 6. A web worker is the consumer's business

The core API has no worker concepts: no ports, no hosted cores, no
visibility, no save scheduling, no events. Headless grading,
PreTeXt export, the language server and the tests call the API directly, in
their own thread.

A browser viewer that wants the core off its main thread wraps the API in a
worker of its own. That wrapper is part of the viewer, and it owns
everything that exists only because there is a worker or a host:

- message passing, and many documents per worker (today's
  `createCore`/`destroyCore`);
- killing a wedged worker, and recreating a document from its last saved
  state after a fatal result;
- one clock: calling `setTime` at the `nextWakeAt` of the last result
  (Decision 1);
- superseding rapid drag moves, so a drag does not queue without bound
  (shared with a network client, below);
- save scheduling (the 1-second debounce, immediate on submission), local
  IndexedDB state, and `flushState`;
- building events from its calls and their results (today's
  `cells/events.ts`), sending them to the host, and visibility tracking;
- the solution-view permission round trip.

These are the parts of today's `CellsCoreWorker` and `CellsSession` that are
not document logic. `DoenetCoreWorker` becomes that wrapper's private
message protocol, which the viewer may shape as it likes, and stops being a
core API.

A remote core (Decision 1) has the same needs on its client side as a web
worker has: coalescing a drag's moves, so that a stale move is superseded
rather than queued, is one wrapper used by both the web worker and a network
client, not the worker's alone.

### 7. Analysis for the language server

The language server needs name resolution in source that changes on every
keystroke, without evaluating anything. It gets a second, smaller entry on
the same core, also synchronous, which takes source and parses it the way a
load does:

```ts
interface DoenetCore {
    createDocument(options?: { render?: boolean }): DoenetDocument;
    analyze(source: string): DocumentAnalysis;
}

interface DocumentAnalysis {
    resolvePath(path: FlatPath, origin: SourceNodeIdx, options?: { skipParentSearch?: boolean }): AnalysisResolution;
    namesUnder(node: SourceNodeIdx): string[];
    positions(): [SourceNodeIdx, Position][];
    diagnostics(): DiagnosticRecord[];
    dispose(): void;
}
```

`AnalysisResolution` is what the language server's adapter needs: resolved,
`notFound`, `notUnique` or `indeterminate`, with the unresolved rest of the
path. It is the same resolver a document uses, so the language server
resolves names as the core does (#2951, #3047). The cells core already has a
whole-document function with no TypeScript caller that covers part of this
(`diagnose_json`). The language server already runs in
its own web worker, so the synchronous calls never block an editor.

Analysis computes no values. If the language server later needs some (a
hover preview, a message that shows a value), it creates a `render: false`
document from the same source beside its analysis.

**What analysis runs, and what it costs.** Migration step 2 measured it
(#3322). `analyze(source)` takes the whole source on every call. It runs the
compile as far as outlining, where every name is final, and then walks the
references for the name diagnostics: the walk (`compile/read/refs.rs`)
needs only the DAST, what outlining settled and the arenas, so parse, plan,
link and seal never run. It does not restart on a failure the way the
compile does when it puts an error box in place: it reports the failure and
stops.

The core's outline is 1–9% of a whole load. On typical documents a
keystroke costs about 3–6 ms end to end, under one 16 ms frame. Large
documents cost more: about 22 ms at 30 kB, 36 ms at 46 kB and 130 ms at
200 kB. Most of that is the JavaScript parse and normalization, not the
core, so a core analysis that took edits would not help; the language
server debounces large documents instead. An optional argument carrying the
previous analysis (for edits) can be added later without changing
`analyze(source)`. A later optimisation could also avoid the second parse,
since the language server already holds a Lezer tree, but the API does not
take one now: the input stays source (Decision 2).

`diagnostics()` of an analysis are the name-level ones: the lint, the
reference checks (`check_references`), outlining's errors and the walk's.
Type errors, cycles, and unknown properties and attributes need the whole
compile. The language server gets those from a `render: false` document, on
a slower debounce or on save.

### 8. The JavaScript core is not put behind this API

The JavaScript core cannot keep the invariant. It pushes renderer updates
asynchronously, runs its own timers (animations through
`requestAnimationFrame`, deferred off-screen batches) and is asynchronous
inside. A thin adapter would have to buffer its pushes and pretend a call is
settled when it is not. `CoreWorker`'s flat path is that adapter today, and
it drops every update that arrives with no action in flight (drift 17).
Shaping the API to allow that would cost every other consumer the invariant.

The JavaScript core is being retired, so it gets no adapter. Its current
paths (`CoreWorker`, `javascriptHeadlessCore.ts`, `createTestCore`) stay as
they are and are frozen: drift 12–19 is recorded, not fixed.

**The docs cases keep running on both cores.** The cases in
`docs/principles` and `docs/tags`, run by `cases.test.ts`, and the docs
examples run on the JavaScript core and the cells core until the JavaScript
core is retired. `HeadlessCore` (`@doenet/utils`) stays as their test
interface until then. Its cells implementation becomes a thin adapter over
the new API, so it is no longer a second load path; the runner, the cases
and the JavaScript adapter do not change.

Each core is checked against the cases' expectations, not against the other
core. Once the visibility boundary (Decision 3, #3307) withholds hidden
content from the flat DAST, the cells core's flat DAST will hold less than
the JavaScript core's. A case that expects withheld content to be present
is testing a quirk of the JavaScript core: the case is fixed, not the core.
When the JavaScript core is retired is outside this ADR.

### 9. What is core-specific

These stay outside the API, in the cells core's own test utilities:

- debug dumps (`stateVariables`, timings) and internals;
- reading a prop no renderer reads, beyond the schema's public properties;
- the cells core's synchronous Rust `Document`, which tests the core, not
  the API.

### 10. Where it lives and how a consumer picks a core

- **A new package, `@doenet/doenetml-core`.** The API, its types and the
  cells implementation are built in a new package beside the existing ones.
  Its name does not say "cells", because the API is meant to be the core's
  for good. `@doenet/doenetml-worker` and `@doenet/doenetml-headless` are in use,
  so they stay untouched until the API is ready, and are then moved onto it
  or retired in later migration steps.
- The types (`DoenetCore`, `DoenetDocument`, `CallResult`, `FlatDastDiff`,
  `AnswerChange`, `DocumentAnalysis`, the saved-state envelope) are declared
  in Rust, on the cells core's `Document` and its serde types, and the
  TypeScript ones are generated into the new package (Decision 1). It uses `@doenet/utils` for what is already shared there
  (`DiagnosticRecord`, `savedStateMismatch`). `DoenetMLFlags` and the
  viewer's `defaultFlags` move from `packages/doenetml-legacy/src/flags.ts` to
  `@doenet/utils`, re-exported from where they are, so the core's defaults
  are the viewer's and `packages/doenetml-legacy` does not change.
- The cells implementation is today's bridge and the document parts of
  `CellsSession` and `loadCellsDocument`, joined behind the new API.
- **The flat DAST is built in Rust.** Building the flat DAST and its diffs is
  core behaviour, not glue: it decides what a viewer sees (the visibility
  boundary, Decision 3). Left in TypeScript, the contract would not really
  be Rust, and every binding would need its own copy of the most
  security-sensitive part. So before the cut-over, `bridge.ts`'s element
  ids, its withholding under the display flags and its `_afterTick`/`_diff`
  move into the Rust core, and a binding's TypeScript layer only passes the
  flat DAST and its diffs through.
- A consumer picks a core by which module it imports. With the JavaScript
  core outside the API, only the docs cases and examples choose between
  cores, and they do it through `HeadlessCore` until the JavaScript core
  goes (Decision 8).

**While both exist.** Until the cut-over, the new package and
`@doenet/doenetml-worker` both run the cells core. Code they both need is
imported by the new package from the worker's source, never copied, as the
principle cases and the prototype's tests already import
`doenetml-worker/src/cells` today:

- the bridge and its table (`bridge.ts`, `table.ts`, `layout.ts`,
  `contracts.ts`), so flat DAST, ids and diffs are computed once, until the
  Rust core builds them (migration step 5);
- loading the WebAssembly and the DAST (`initCellsCore`,
  `loadCellsDocument` and the binary encoding);
- diagnostics (`diagnostics.ts`), words (`words.ts`) and the saved state
  (`stateReport.ts`).

What is new (the parse behind the API, `request` and the verbs, `writable`,
`AnswerChange`, fatal results) is written once, in the new package. At the
cut-over the shared files move into the new package, and the worker imports
them from there. Drift is kept out by tests, not by care: the principle cases
and the docs examples also run on the new API, through a `HeadlessCore`
adapter over it in the new package, and a parity test
loads each of their documents through the new API and through the cells
worker and requires the same flat DAST, diagnostics and credit. Once the
Rust core builds the flat DAST, the same test checks it against the
TypeScript bridge it replaces.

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

- A call returns its diff and everything else it produced. There is no
  callback and no subscription.
- There are no renderer action names and no `transient` flag (a drag's
  moves name the drag instead, A20). A consumer
  requests property values and uses three verbs, a closed set; the cells core's named widget actions become writes
  of whole values.
- A consumer passes DoenetML source, never a DAST, and fetches external
  references when a load asks for them. PreTeXt export's rewrites of the
  source tree become two display flags, `graphRenderer` and
  `revealCascades`, which win over the author's attributes when set.
- Time is an input: the host calls `setTime` when a result's `nextWakeAt`
  comes, and the core keeps no clock. ADR 0116's `advanceAnimation` every
  `animationInterval` is superseded, and an animation is started and stopped
  by writing `animationOn`.
- Flags change only presentation, never values, credit or structure.
  `autoSubmit` and `maxNumAttempts` are no longer flags: a host sets them in
  the attempt options of `load`, beside `attemptNumber`.
- The flat DAST is a visibility boundary: what a flag hides is not sent.
- A call's result has a viewer-facing part (`diff`, `requests`) and a
  host-only part; a remote wrapper forwards only the first.
- The Rust API is the contract, and the TypeScript types are generated from
  it. A core panic, in any binding, is a fatal result.
- There is no credit if submitted now. Grading uses the credit as last
  submitted.
- The core produces no events. The browser viewer's wrapper builds them
  from its calls and their results, which say which answers changed and
  what each submitted.
- Element ids are stable for the life of a document, and a rebuild returns
  only what differs.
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

**A thin adapter for the JavaScript core.** See Decision 8: it would have to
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
- A consumer needs no knowledge of a widget's actions to drive it: the flat
  DAST says what is writable, and the schema says what can ever be.
- No consumer parses DoenetML for the core, so no two consumers can parse
  it differently.
- The JavaScript core keeps its drift until it is retired. A consumer that
  must stay on the JavaScript core (the 0.7 viewer, PreTeXt export until
  #2952) does not benefit.
- The browser viewer must run its one clock (`setTime` at `nextWakeAt`) and
  save scheduling itself. The cells worker runs an animation clock and save
  scheduling now, so this is mostly a move.

## Migration

Each step is one PR and leaves every consumer working. Steps 1–5 add the new
package and the Rust flat DAST, and change no existing consumer package
(except moving `DoenetMLFlags`, with a re-export). The cut-over starts at
step 6, once the API is ready.

1. **New package and generated types.** Create `@doenet/doenetml-core`.
   Declare the API's types in Rust as serde types and generate their
   TypeScript into the package with `tsify-next`. Settle the types' names
   here; `DoenetDocument`, `CallResult`, `PropChange`, `AnswerChange` and
   `DocumentAnalysis` are working names until then. Move `DoenetMLFlags` and `defaultFlags` to `@doenet/utils`,
   re-exported from `packages/doenetml-legacy`; the API's flags leave out
   `autoSubmit` and `maxNumAttempts`, which are attempt options.
2. **Measure analysis.** Done (#3322): the compile can stop after
   outlining, which is 1–9% of a whole load, so `analyze` takes whole source
   (Decision 7).
3. **Cells document.** Implement `DoenetDocument` in the new package over
   the bridge, the loader and the diagnostics imported from
   `doenetml-worker/src/cells`: source as input (the parse behind the API),
   `CallResult` with its viewer-facing and host-only parts and
   `AnswerChange`, `render`, `request` with the three verbs, `writable` and
   the properties the widget table names (including a separate
   `immediateValue` for each typed input), and fatal results for panics.
   Audit the flat DAST as a visibility boundary (#3307). Its tests are on the new
   API alone.
4. **Parity.** Add the cells `HeadlessCore` adapter over the new API, in the
   new package, and run the docs cases and examples through it beside the
   existing cores, with the runner, the cases and the JavaScript adapter
   unchanged. Add the parity test against the cells worker.
5. **Flat DAST in Rust.** Move the building of the flat DAST and its diffs
   from `bridge.ts` into the Rust core: stable element ids, the withholding
   under the display flags and `_afterTick`/`_diff`. The new package's
   TypeScript layer passes them through. The parity test checks the Rust
   flat DAST against the TypeScript bridge, which the cells worker still
   uses, and the #3307 audit of step 3 carries over to the Rust code. The
   cells `HeadlessCore` adapter now reads the Rust-built flat DAST through
   the API, with no change of its own. Cases that expected content the
   visibility boundary withholds are fixed here (Decision 8). The contracts
   are redesigned here to describe what each element is, by type and by
   context, within what the viewer may see (Decision 3), rather than what
   today's renderer reads.
6. **Cells worker on the API.** Move the remaining shared files into the new
   package, and remove the TypeScript bridge's flat-DAST building.
   Make the cells worker a consumer: it calls the API, and its worker-only
   parts (the clock, now `setTime` at `nextWakeAt` in place of ADR 0116's
   `advanceAnimation`, save scheduling, IndexedDB, visibility, the
   permission round trip, recreating a document after a fatal result)
   become its wrapper. Drag coalescing becomes a wrapper of its own, which a
   network client can share. `cells/events.ts` moves with them, and builds
   its statements from the calls and their results instead of reading the
   bridge. It still translates renderer actions into requests, for the
   prototype, and it maps the hosts' `autoSubmit` and `maxNumAttempts`
   flags onto the attempt options, so no host changes.
7. **Cells headless.** Replace `headless.ts` with the adapter of step 4, so
   the cells `HeadlessCore` is a thin adapter over the API everywhere. This
   fixes drift 1–11. Done: the cells worker's `headless.ts` is removed, and its tests
   run on the adapter (`doenetml-core/test/headless.test.ts`). The adapter
   translates the renderer actions the API has a request or verb for; the
   rest (a point's focus, a shape's reflection, the boxes of a fraction or
   matrix input, a number line's edits) it refuses until the API has one.
8. **Headless grading.** Let `doenetml-headless` call the cells API
   directly when it runs the cells core: `setValue` becomes property
   requests, grading reads the credit as last submitted, `checkSavedState`
   reads the envelope, and the `autoSubmit` and `maxNumAttempts` it receives
   as flags are passed as attempt options.
9. **Prototype viewer.** Move it to the wrapper's protocol, in which a
   call's reply is the viewer-facing part of its `CallResult`, and its
   renderers to property requests and the verbs. Remove `cells/actions.ts`.
10. **PreTeXt export and printing.** Call the cells API in process, with
   source and the `graphRenderer` and `revealCascades` flags, when the cells
   core's props meet the PreTeXt renderers' contract (#2952). Remove
   `preprocessDastForPretext` and its two rewrites. Done 2026-12-30: only the
   test that compares the two cores' exports still has them.
11. **Language server.** Add `analyze` to the cells core: whole source,
    stopping after outlining and the reference walk (Decision 7). Done:
    `cells_core::Analysis`, the binding's `Analysis` and the API's
    `CellsAnalysis`. A path is followed through outlining's name table as
    a reference's walk follows it; a name in the branches of a choice
    with more than one branch is `indeterminate`, and the walk covers the
    `$ref` children and the references in math text and in attributes.
    Still to do: check it against the JavaScript core's resolver on the #3047
    corpus, then switch the language server's adapter to it. This retires
    its Rust core worker, `returnNormalizedDastRoot` and the adapter's own
    `ResolverCore`.
12. **When the JavaScript core is retired.** Remove `CoreWorker`,
    `javascriptHeadlessCore.ts`, `HeadlessCore` and `DoenetCoreWorker`.

## Open questions

Decided since the first draft, and no longer open: the action vocabulary
(property requests and three verbs, Decision 4), who parses (the API, from
source, Decision 2), credit if submitted (dropped, Decision 5), which events
are the core's (none, Decision 3), a rebuild's diff (the ordinary diff, over
stable ids, Decision 3), a core panic (a fatal result, Decision 3),
`render` (per document, Decision 3), where the implementation lives (a new
package, Decision 10), PreTeXt export's rewrites (two display flags,
Decision 2), the parts written in TypeScript today (the flat DAST moves
into Rust before the cut-over; the parser stays in TypeScript until a native
core is wanted; Decisions 2 and 10) and the JavaScript core in the docs
cases (both cores run them through `HeadlessCore` until it is retired,
each checked against the cases' expectations; Decision 8) and the flags
that change credit (`autoSubmit` and `maxNumAttempts` become attempt
options, Decision 2) and names (the package is `@doenet/doenetml-core`,
the generator `tsify-next`, and the types' names are settled in migration
step 1; Decisions 1 and 10) and analysis cost (whole source, stopping after
outlining, measured in #3322; Decision 7). When the JavaScript core is
retired is outside this ADR.

None remain open.

## Amendment: the tree a consumer holds, named from the consumer's side (2026-12-28)

Status: accepted 2026-12-28 for implementation, with the maintainer's
decisions on its questions (A6–A15, A17, A18; A16 is proposed). Migration
step 1 (A1–A4) is implemented, and so are A11 (`LoadInput` and the
load's update carry `seed` and `anchorSalt`), A14's names (with
`editableProperties` still a list, until A8), A17 (with step D: `Update`,
except `doc.call`, which is A13's) and A18's; the rest is not yet. It changes the
shape and the names of what Decision 3 returns (the flat DAST and its
diff) and of the property requests of Decision 4. It changes nothing the
core computes, and no call.

### Context

The API is meant to be simple to consume. Reading it as a consumer shows
four kinds of friction, each found in the code at `c3a76220`:

1. **A reference to a child carries an annotation that is always the
   same.** `ElementRef { id, annotation }` comes from the old Rust core,
   in which an `extend` put one element id at two places in the tree, and
   `"duplicate"` marked the second so a renderer would not give it an html
   id (`doenetml-worker-rust/lib-doenetml-core/src/dast/dast_structure.rs`,
   `AnnotatedElementRef`). The cells core gives every copy an element of
   its own, so the view never makes `Duplicate`: every annotation is
   `"original"`. The prototype still handles both
   (`doenetml-prototype/src/renderers/utils.ts`, `generateHtmlId`).
2. **The root is a list that never changes.** `FlatDastRoot.children` is
   always the one document element (`view/mod.rs`, `View::flat_dast`), and
   the diff's `root` is never set (`View::diff` returns `root: None`).
3. **A consumer must hold what it can no longer reach.** The view sends an
   element whole only the first time it is shown. An element that leaves
   the tree (a case of a `<conditionalContent>` that is no longer active)
   and comes back is not sent again: only its parent's new children are.
   A consumer that discards what the root no longer reaches is broken by
   the second switch. Nothing in the API says so.
4. **The names are the implementation's, not the consumer's.** "Flat
   DAST" is an internal term. `changedState` introduces "state" for what
   is everywhere else a property. `newFlatDastElement` repeats the
   container's name. `prop` abbreviates a word the rest of the API spells
   out (`readProperties`). An element's `name` is the renderer to use, and
   reads as the author's `name="P"`. `ElementData` wraps fields that
   belong to the element. `ErrorData.diagnostic` is internal and stripped
   by the API before a consumer sees it.

### Decision

#### A1. A child is text or an element's id

```ts
type Child = string | ComponentIdx;
```

`ElementRef` and `ElementRefAnnotation` are removed. The API guarantees:
**an element appears in at most one list of children.** An element a
property names (`labelElementId`, `descriptionElementId`) is in no list
of children; its renderer places it. The view checks the guarantee in
debug builds.

#### A2. The tree has one root, by id

```ts
interface Tree {
    root: ComponentIdx; // the document element, the same for the document's life
    elements: Record<ComponentIdx, Element>;
}
```

The diff's `root` is removed. The document element's children change as
any element's do.

#### A3. "Property", never "prop"

No public name or field of the API abbreviates "property":
`PropChange` is `PropertyRequest` (A14), its `prop` and the refused
request's `prop` are `property`, an element's `props` are its
`properties`, and `WritableProp` is `EditableProperty` (reshaped by A8,
named by A14). Internal Rust
names may keep `prop`.

#### A4. Names from the consumer's side

A name says what the consumer does with the thing, in words the API
already uses. An element's fields are its own, not wrapped in `data`.

```ts
type Element =
    | {
          kind: "component";
          id: ComponentIdx;
          type: string; // the renderer to use: "point", "p", "span", ...
          anchor?: string; // A6
          properties: Record<string, unknown>;
          editableProperties: Record<string, EditableProperty>; // A8
          children: Child[];
      }
    | {
          kind: "error";
          id: ComponentIdx;
          message: string;
          severity: "error" | "warning";
          position?: Position;
          children: Child[];
      };

interface EditableProperty {
    whole: boolean; // may the whole value be written
    items?: number[]; // list properties only: the items that may be written alone, from 1
}

interface TreeChanges {
    elements: Record<ComponentIdx, ElementChange>;
}

type ElementChange =
    | { element: Element } // replace it whole: new to the consumer, or of another type
    | {
          properties?: Record<string, unknown>; // only those that changed
          children?: Child[]; // the whole new list
          editableProperties?: Record<string, EditableProperty>; // the whole new set
      };
```

An `ElementChange` either replaces an element or changes parts of it,
never both, so a consumer handles one shape or the other. It is
`element`, not `newElement`, because an element the consumer has is also
sent whole when its type changes.

The renames:

| Was | Is |
| --- | --- |
| `FlatDastRoot { children, elements }` | `Tree { root, elements }` |
| `FlatDastContent`, `ElementRef`, `ElementRefAnnotation` | `Child` |
| `FlatDastElement` and `ElementData` | `Element`, its fields flattened |
| `type: "element"`, `name` | `kind: "component"`, `type` |
| `errorType` | `severity` |
| `htmlId` | `anchor` (A6) |
| `AnswerChange.rootName` | `key` (A12) |
| `node` | removed; the reads `sourcePosition` and `elementAt` (A7) |
| `writable: WritableProp[]` | `editableProperties: Record<string, EditableProperty>` (A8, A14) |
| `ErrorData.diagnostic` | removed |
| `FlatDastDiff`, `CallResult.diff` | `TreeChanges`, `CallResult.changes` |
| `FlatDastElementUpdate` | `ElementChange` |
| `newFlatDastElement` | `element` |
| `newChildren`, `changedState`, `writable` (of a change) | `children`, `properties`, `editableProperties` |
| `getFlatDast()` | `getTree()` |
| `ReferenceShown.flatDast` | `ReferenceShown.tree` |
| `PropChange { prop }` | `PropertyRequest { property }` (A14) |
| `RefusedRequest { prop }`, `CallResult.refusedRequests` | `RefusedRequest { property }`, `CallResult.refusedRequests` (A14) |
| `CallResult.stateChanged` | `snapshotChanged` (A18) |
| `notWritable` (a refusal's reason) | `notEditable` (A14) |
| `CallResult`, `.changes`, `.score` | `Update`, `.tree`, `.credit` (A17) |
| `CallResult.requests`, `HostRequest` | `questions`, `HostQuestion` (A14) |

(A4 first renamed `stateChanged` to `savedStateChanged`, keeping the word
"state" for what `saveState()` returned; A18 names that a snapshot.)

#### A5. A consumer holds the tree the root reaches

The contract is:

> What a consumer holds is the tree the root reaches. An element that
> enters the tree arrives whole in the result of the call that made it
> enter.

So a consumer may discard an element the root no longer reaches, or keep
it; both are correct, and the API needs no removal entry. The core
forgets an element when it leaves the tree (it leaves the view's `sent`)
and sends it whole if it comes back. Leaving is decided over the whole
tree, not per parent, so an element that moves from one parent to
another in one call has not left. The cost is sending again an element
that comes back, which a renderer has unmounted anyway.

#### A6. An element's readable name is its `anchor`

The value `htmlId` held is the element's readable, unique name in the
document: what a link (`<ref>`) targets, what a page uses as an
element's id, what tests select by, and what a host keys an answer's
submissions by. Nothing about it is HTML's, so it is named for what a
link points at, in HTML, PDF and PreTeXt alike: **`anchor`**.
(`AnswerChange.rootName`, the same value, was first renamed `anchor`
too; A12 replaces it with the answer's stable key.)
Its values are unchanged: `a.b:2.c` for `$a.b[2].c`, `_id_<n>` for an
element with no name, an opaque `_oid_...` where a name would tell the
authored order (#3307), and none for a withheld element.

#### A7. An element does not name its source node; two reads do

`node` was the DAST node an element was built from, for the editor's
click-to-source navigation (`doenetml-prototype/src/source-navigation.ts`),
and only the editor read it. It is removed from the element, and two
reads take its place:

```ts
sourcePosition(id: ComponentIdx): Position | null; // where the element was written
elementAt(offset: number): ComponentIdx | null; // the element written at a source offset
```

The reasons:

- It was editor-only data sent to every student, in every element.
- It leaked what #3307 hides: node indices follow the order the author
  wrote, and `dast_node_of` (`view/tree.rs`) withheld none, so the nodes
  of a matching's items or a shuffled choice input's choices told their
  authored order where their ids and anchors do not. (Found by reading
  the code; not confirmed by a test.) A read returns null where the
  position would tell what is hidden.
- Which source range a click reports is decided once, by the core: a
  copy's elements report the reference that made them (`$g`, #2934),
  with the containment correction `DocViewer` applies.
- A read is cheap: the API is synchronous, and a worker wrapper makes one
  round trip per click.

An error box keeps its `position`, which is part of what it says, not
navigation.

#### A8. What may be written is stated, not defaulted

A list property is written in two ways that DoenetML controls
separately: whole (a polygon dragged, by `draggable`) and one item alone
(a vertex dragged, by `verticesDraggable`; the `item` argument of
`Document::is_drag_refused`). Every combination occurs: both, the whole
only (`verticesDraggable="false"`), items only (`draggable="false"`),
and all items but one that a constraint or `fixed` holds. So both facts
stay. What changes is that neither is a default the consumer must know:
an element's editable properties are keyed by name, and each states
both:

```ts
editableProperties: Record<string, EditableProperty>;

interface EditableProperty {
    whole: boolean; // may the whole value be written
    items?: number[]; // list properties only: the items that may be written alone
}
```

May I write it whole? `whole`. May I write item `k`? `items.includes(k)`.
A property that may be written neither way has no entry. A list all of
whose items may be written lists them all.

#### A9. A change never adds or removes a property

> A change's `properties` only update values the element already has.
> When the set of an element's properties would change, the element is
> sent whole (`{ element }`).

So a consumer's merge of `properties` is always right, and the API has
no removal of a property. Properties do leave an element today: with
`showCorrectness` false, `creditAchieved` is removed
(`view/permission.rs`). The TypeScript layer already sends whole
elements after a change of flags (`document.ts`, `setFlags`); the view's
own diff (`View::diff`) compares only the values of the new element's
properties, and now also compares their names.

Giving every element of a type the same properties in every context,
with the absent ones `null`, was not chosen: several depend on context
(inside a graph or not), `null` already means NaN for a number, and the
rule above already spares the consumer.

#### A10. An anchor is an opaque key

The spelling stays as it is: `a.b:2.c` for `$a.b[2].c` (decided
2026-12-28). It is readable so a person debugging or writing a test can
recognise it, and it is valid as an HTML id and a URL fragment.

To a consumer an anchor is opaque: it compares anchors, uses one as an
id or a link's target, and keys records by one, but never parses one or
builds one from a path. A consumer that wants a component by its path
asks `resolvePath`. The API guarantees of an anchor only that it is
unique among the elements the document shows and the same for the
document's life. Its spelling may change between releases.

So an anchor is not what a host keys anything it keeps by. It is not
the same across sessions for every element: an `_id_<n>` follows the
order the view first met each element, so it may differ when a saved
state loads with more of a repeat than the first session started with,
and an `_oid_` differs between runs by design. What a host keeps is
keyed by a component's stable key (A12).

#### A11. Every input is an input, and the same inputs give the same results

So that a document can be recorded, sent and replayed later without
changing the API, everything that affects a document is in the load
input or a call. The API guarantees:

> The same core release, the same load input and the same calls give
> the same results.

Two inputs are not inputs today: the API's TypeScript layer draws the
load's seed (`newLoadSeed`, `Math.random()`, what a sampler without
`variantDeterminesSeed` draws from, #3011) and the salt of the opaque
anchors (`_salt`, `Math.random()`) itself, in
`packages/doenetml-core/src/cells/document.ts`. Both become optional
fields of `LoadInput` (`seed`, `anchorSalt`); a load given neither
draws them, and its result reports the values it used, so a host can
record them. A reload (a change of flags or variant, a loaded state)
keeps them, as now. The Rust core already reads no clock and no
randomness of its own: time enters only by `setTime`, and the document's
words by `LocaleData`. A test loads, calls, and replays the same input
and calls on a second document, and compares every result.

#### A12. A component has a stable key a host may keep

`ComponentIdx` and `anchor` hold for one document's life (A10), so
neither is what a host keys anything it keeps by. A component's
**key** is its stable key of ADR 0017, the one saved state names it by
and that an ordinary edit does not move: `s.a` for a named element,
`s.mathInput#2` for an unnamed one, `r[2].q` for one in a repeat's
second iteration, `sel[option#2].x` in a select's branch. It is the same
in every load of the same source and in every variant. Two host-only
reads give it:

```ts
keyOf(id: ComponentIdx): string | null;
componentByKey(key: string): ComponentIdx | null;
```

A key is never in the tree: `#2` tells an authored position, which the
tree hides (#3307).

An answer is keyed the same way: `AnswerChange` and `DocumentAnswer`
carry the answer's `key`, and a host records an answer's submissions
under it. This replaces `rootName`, which A6 had renamed `anchor`: an
answer carries no anchor. Like the rest of `answers`, the key is in the
host-only part of a result, so no student sees it.

#### A13. A call is a value, and a core names its release

Every call that changes a document is also declared as data, in Rust
with the other types:

```ts
type Call =
    | { load: LoadInput }
    | { request: PropertyRequest[] }
    | { submit: ComponentIdx | null }
    | { trigger: ComponentIdx }
    | { revealSolution: ComponentIdx }
    | { grantSolutionView: ComponentIdx }
    | { setFlags: Flags }
    | { setLocale: LocaleData }
    | { setStyleOverrides: unknown | null }
    | { setVariant: number }
    | { restore: Snapshot } // A18; was loadState
    | { setTime: number };
```

`doc.call(c: Call): CallResult` carries one out; the methods stay as
the convenient form of the same calls. A host that records, sends or
replays calls uses one shared definition. And a core names its release
(`core.release`, the release id saved state records), so anything
recorded can say which release produced it.

Not decided here, and not the API's: logs, statements built from them,
replay tools, and what a host keeps and for how long. A11–A13 are what
those need from the API: with them, a document's history is its load
input and its calls, in order, with the release.

#### A14. What a reader may change is editable; what a consumer asks is a request

Decided by the maintainer, 2026-12-28. Two names read from the core's side,
not the consumer's:

- **"Writable"** says whether the core can write a value. A renderer's
  question is what the reader may change on this element now, and the
  API's verb is `request`; a property offered may still be refused or
  moved by a constraint, so "writable" also promises more than it gives.
  An element's `writableProperties` are its **`editableProperties`**, and
  `WritableProperty` is **`EditableProperty`**: what a reader may edit,
  by typing, choosing or dragging. It is the opposite of the author's
  `fixed`.
- **"Changes"** meant two things: what the core changed in the tree
  (`CallResult.changes`, `TreeChanges`, `ElementChange`) and what a
  consumer asked for (`PropertyChange`, `refusedChanges`). The asking side
  takes its verb's name: `PropertyChange` is **`PropertyRequest`**,
  `refusedChanges` is **`refusedRequests`**, and `RefusedChange` is
  **`RefusedRequest`**. "Changes" then always means what the core sends,
  and "requests" what a consumer asks.
- **What the core asks the host** was also called a request
  (`CallResult.requests`, `HostRequest`), beside `refusedRequests`, the
  consumer's. It is a **question**: `CallResult.requests` is
  **`questions`**, `HostRequest` is **`HostQuestion`**, and a
  `solutionView` request is a `solutionView` question, answered by
  `grantSolutionView` as before.

`notWritable`, a refusal's reason, is **`notEditable`**. The internal Rust
names (`is_writable_prop`, `is_interactive`) may stay. Both renames are
mechanical and land with step 1.

#### A15. Three names for a component, and which one history uses

Decided by the maintainer, 2026-12-28. Integer ids were inherited, not
weighed: the old Rust core's flat DAST gave each element its component's
index (`id: usize`), the prototype's renderers were written against it,
and Decision 3 made the id stable for a document's life without asking
whether it should be an anchor or a key. This records why it stays an
integer, and which name a host uses for what it keeps.

**Three names, three audiences, three lifetimes.**

| Name | For | Holds for | Readable |
| --- | --- | --- | --- |
| id (`ComponentIdx`) | renderers, within one session | the document's life | no: a bare handle |
| anchor (A6, A10) | links, page ids, tests | the document's life; its spelling may change between releases | yes, but opaque |
| key (A12) | what a host keeps | every load of the same source, every variant, ordinary edits; within a release | yes; host-only |

The view keeps each component's identity (its DAST node and scope, or for
a component the compile made, its parent's identity, type and place) and
gives each identity the next integer when first seen (`view/mod.rs`,
`id_for_key`). The id is a short handle over that identity:

- **Not the anchor.** Not every element has one (a withheld element has
  none, and an unnamed one's `_id_<n>` is an integer in disguise); an
  anchor is made from the author's names, so an id that is one would need
  the salted `_oid_` treatment wherever a name tells something; a readable
  id invites parsing; and ids are in every list of children and every
  change, where a small number costs less than a name.
- **Not the key.** A key is built to outlast a session, and tells the
  document's structure and the author's positions (`#2`), so it is
  host-only and never in the tree (A12). A renderer needs only "the same
  thing as last call".

Merging two of the names would make one meet both sets of constraints:
an id that is a key would outlast a reload and tell the document's
structure in the student's browser; an id that is an anchor would give
every element a readable, hashed name. The costs of the integer: it
means nothing in a log (`keyOf` and the anchor name it); `elements`'
keys are strings in JSON; and ids follow the order components are first
seen, so they are not comparable between sessions, which is meant.

**Which name history uses.** A document's history is its load input and
its calls, in order, with the release (A13), and a recorded call names a
component by id:

| To | Use |
| --- | --- |
| Replay one session exactly | the ids in its recorded calls: the same release and inputs give the same ids (A11) |
| Group across students and attempts | keys: ids are not comparable between sessions (a student who opens a hint or grows a repeat first gets other ids for what follows) |
| Follow a component across releases, or label a report | the author's names, resolved with `resolvePath` on any release: a key's spelling is not kept across releases (ADR 0017), and an unnamed component has no name that is |

`keyOf` needs a live document, so a host that records history records the
key beside each call as it records it (as it derives intent, Decision
4), or replays the log on the same release to read keys later. The first
needs no old release kept. Authors who want something followed across
releases name it. The API adds nothing for this: logs and statements
stay the host's (A13).

#### A16 (proposed). The host side reads in references and writes as a reader

Status: proposed 2026-12-29, for the maintainer's decision; not accepted.
Nothing here is to be implemented until it is.

**Context.** The API serves two models of a document, which share one id
(`ComponentIdx`):

| | What is shown | What the author wrote |
| --- | --- | --- |
| Unit | an element of a vocabulary type (ADR 0146) | a component of an author type |
| Structure | the tree: shown children, hidden ones removed | the author's children, hidden ones and `<setup>`'s included |
| Names | id, anchor | reference (`$P.coords`), key |
| Properties | the element's (`coordinates`, a `MathValue`) | the author's public properties (`coords`, math as text) |
| Used by | renderers | graders, tests, scripts, the editor |

Ids are given to every component the author's children reach
(`bridge.ts`, `_assignIds`), so `resolvePath` can return an id that is in
no tree. Three problems follow:

1. **A host reads in one vocabulary and writes in the other.** ADR 0146
   Decision 7 has requests use the element's property names, while
   `readProperties` uses the author's: a test reads `coords` and must
   request `coordinates`. A grader loaded with `render: false` keeps no
   view, so it cannot even see the names it must request in.
2. **Nothing says which model a call belongs to.** `api.md` lists the
   tree, `readProperties`, `getChildren`, `resolvePath` and `keyOf` side by
   side.
3. **Ids may tell where hidden content is.** Ids are given in the order
   components are first seen, hidden ones included, so a gap in the ids
   of shown elements may say that something hidden sits between them. The
   core keeps ids from telling order (#3307), not from telling gaps.

What hosts use today: finding a component by its path (`resolvePath`, in
25 files), checking a value (`readProperties`, 13, mostly tests; the
principle cases check `references: { ref: $m.text, value }`), checking
what something shows (`showReference`, `showsOf`), walking children
(`getChildren`, 12, mostly tests and headless `setValue`), and writing,
which headless `setValue` already does as a student would: "what a
student enters or drags to", by type, by path.

**Proposal.**

1. **Hosts read in DoenetML's reference language.** `value(reference)`
   gives what an author's reference evaluates to (`doc.value("$P.coords")`),
   in `readProperties`' encoding. It needs no declaration at load: it
   resolves the reference and reads the property, as `resolvePath` and
   `readProperties` do. `preview(reference, { at })` is today's
   `showReference`: what a reference would show if written at `at`,
   declared at load as now (`LoadInput.references`). `value` replaces
   `readProperties`: a host reads what an author would write, in a syntax
   documented for authors and used by every principle case, not a second
   list of property names.
2. **Hosts write as a reader.** There is no write in the author's
   property names. A host finds a component's id (`find`) and requests in
   the element's names, as a renderer does, and uses the verbs. A test
   then does what a student can (editable properties, refusals,
   constraints, drag rules), and what no student can reach (a hidden
   input, a `<setup>` value) is not written: to test another start, change
   the source. This removes problem 1 with one write vocabulary for every
   consumer.
3. **One finder.** `find(reference)` gives the component a reference
   names (found, not found, not unique), replacing `resolvePath`, and
   `find({ key })` replaces `componentByKey`.
4. **The two models are explained, not split.** `api.md` describes both
   and says which calls serve which: renderers read the tree; hosts read
   references; both write as a reader. Splitting the API into two objects
   (`doc.view`, `doc.source`) or giving requests a second form for author
   names was considered and set aside: with no author-name writes, the
   split would only separate the tree from references.
5. **Names.** Reads are nouns, named for what they give; calls that change
   the document stay verbs. A read that re-reads a result's field is named
   as the field. A DoenetML `$...` string is a reference, not a path. No
   name clashes with a JavaScript built-in (so not `valueOf`).

   | Today | Proposed |
   | --- | --- |
   | `resolvePath(path)`, `componentByKey(key)` | `find(reference)`, `find({ key })` |
   | `readProperties(id, names)` | `value(reference)` |
   | `showReference(ref, at?)` | `preview(reference, { at })` |
   | `keyOf(id)` | `keyOf(id)` |
   | `sourcePosition(id)` | `positionOf(id)` |
   | `elementAt(offset)` | `elementAt(offset)` |
   | `getAnswers()`, `getDocumentCredit()` | `grades()`, giving `{ credit, answers }` |
   | `CallResult.score` | `credit` |
   | `getDiagnostics()` | `diagnostics()` |
   | `saveState()`, `SavedState`, `savedStateChanged` | `snapshot()`, `Snapshot`, `snapshotChanged` (accepted: A18) |
   | `load({ savedState })`, `loadState(s)` | `load({ snapshot })`, `restore(snapshot)` (accepted: A18) |
   | `savedStateMismatch` | `snapshotMismatch` (accepted: A18) |
   | `variant`, `getDocumentStructure()` | `variant()` |
   | `getChildren(id)` | removed, once checked |
   | `getTree()` | `tree()` |

   **`snapshot`.** What a host keeps so a student can resume is not
   saved by the core (saving is the host's) and is opaque: a value the
   host takes, stores and gives back. "Snapshot" says that, and stays
   right if it is ever made readable. "State" was rejected as the vaguest
   word of all, "progress" as suggesting a percentage, "work" as
   suggesting readable answers.
6. **Verdicts on the other reads.**
   - `keyOf` and `find({ key })` stay: keys are the only names that
     outlast a session (A12, A15).
   - `positionOf` and `elementAt` stay, for editors (A7).
   - `grades()` joins `answers()` and `credit()`. A result's `answers` lists
     only those that changed, so a grader that restores a snapshot needs
     the read; the document's credit needs the core's weights and
     sections, so a host cannot sum it; and the two are one question.
   - `diagnostics()` stays, under the rule below.
   - `snapshot()` stays: too large to send with every result.
   - `variant()` stays and takes the variant list of
     `getDocumentStructure` (`allPossibleVariants`, typed `unknown`). Its
     `baseComponentCounts`, also `unknown`, is dropped unless a reader of
     it is found, and then typed.
   - `getChildren` goes if `find` and `value` cover its uses (tests
     walking structure; `setValue` finding an answer's unnamed inputs).
   - `dispose()` stays: WebAssembly memory is not collected.
7. **What a result reports as state can be re-read; what it reports as
   an event cannot.** `grades()`, `diagnostics()`, `snapshot()`,
   `variant()` and `tree()` re-read state; `changes` (as events),
   `questions`, `refusedRequests` and `nextWakeAt` have no read.
8. **Two edges, stated in `api.md`.** `preview` needs its references
   declared at load; `value` does not. A document that renders is pruned
   (Decision 5): it computes only what its renderers and graders read, so
   `value` of a property nothing reads is refused, not read stale. A host
   that reads freely loads with `render: false`.

**To check before acceptance.**
- Requests in the element's names on a `render: false` document: the core
  maps an element's property onto the author's without keeping a tree.
- `value`'s encoding, settled with the encodings of math (text for
  `readProperties`, LaTeX in the tree, text or `{ latex }` in requests).
- Every use of `getChildren` is covered.
- Problem 3: a test that loads a document with hidden parts and checks
  the shown elements' ids for gaps.

#### A17. What a call returns is an update to what the consumer holds

Decided by the maintainer, 2026-12-29, for implementation with the
diagnostics change (step D). Implemented with step D (ADR 0013's
amendment of 2026-12-29): an update's `refusedRequests` entries carry an
optional `property` (absent for a verb's), `code`, `message` and
`position`, with the reasons `changedNothing`, `notAllowedNow` and
`tooLarge`; a failed call (`ok: false`) carries `failure` (`code`,
`message`, `position?`); `doc.call` waits for A13. It renames and reshapes `CallResult`;
everything it carries is as before unless said here.

**Context.** "CallResult" named the API's mechanics, not what a consumer
gets, and the object was neither a self-contained outcome nor a clean
delta. Some fields need the consumer to remember earlier results (the
tree's changes, the answers that changed, `score` sent only when it
changed, `diagnostics` sent only when the list changed) and some do not
(`questions`, `refusedRequests`); and an absent field meant "unchanged"
for `score` and `diagnostics` but "never" for `nextWakeAt`, in one object.
ADR 0146's rule for elements (an absent field means one stated thing)
did not hold for the object that carries them.

**Decision.**

1. **`CallResult` is `Update`**: what changed since the consumer's last
   call, plus what this call caused. `doc.call(c: Call): Update`, and
   every method returns one. "Outcome" was rejected because it reads as
   self-contained when the object is relative to what came before;
   "Response" because in DoenetML a response is a student's answer;
   "Result" as the vaguest name, and Rust's.
2. **Small state is sent whole, in every update.** Nobody has to remember
   it:
   - `credit` (was `score`): the document's credit as last submitted;
   - `nextWakeAt: number | null`: when to call `setTime` next, `null` for
     never;
   - `snapshotChanged: boolean` (A18).
3. **Large state is a delta, under one rule: absent means unchanged.**
   - `tree?: TreeChanges` (was `changes`): what changed in the tree;
     never present for a document made with `render: false`;
   - `answers?: AnswerChange[]`: the answers whose credit or submissions
     changed, each whole.
   A consumer that ignores everything but the tree loses nothing: credit
   and the wake time are on every update.
4. **Events are about this call alone**, always present, empty when
   nothing happened: `questions` (A14) and `refusedRequests` (with the
   messages a call causes, under step D).
5. **What comes only from a load** stays as step D decides: `diagnostics`
   only on a call that compiles (a load, or a call that reloads), and
   `unresolvedExternals` after a load. `ok` and the failure type of a
   fatal call are as step D gives them.

```ts
interface Update {
    ok: boolean;
    // small state, whole, every time
    credit: DocumentCredit;
    nextWakeAt: number | null;
    snapshotChanged: boolean;
    // large state, deltas: absent means unchanged
    tree?: TreeChanges;
    answers?: AnswerChange[];
    // events of this call
    questions: HostQuestion[];
    refusedRequests: RefusedRequest[];
    // from a load only (step D)
    diagnostics?: Diagnostic[];
    unresolvedExternals?: ExternalReference[];
}
```

**Renames:** `CallResult` → `Update`, `CallResult.changes` → `tree`,
`CallResult.score` → `credit`. The reads that re-read the state an update
carries are unchanged by this entry (A16 proposes their names).

#### A18. What a host keeps so a student can resume is a snapshot

Decided by the maintainer, 2026-12-29, taken from A16's proposal ahead of
the rest of it. The core does not save anything (saving is the host's),
and what it gives is opaque: a value the host takes, stores and gives
back. "Saved state" said neither. It is a **snapshot**, a copy of the
document at one point that a host restores from, which stays the right
word if it is ever made readable. "State" was rejected as the vaguest
word of all, "progress" as suggesting a percentage, "work" as suggesting
readable answers.

| Was | Is |
| --- | --- |
| `saveState()` | `snapshot()` |
| `SavedState` | `Snapshot` |
| `savedStateChanged` (A4; in `Update`, A17) | `snapshotChanged` |
| `LoadInput.savedState`, `load({ savedState })` | `snapshot`, `load({ snapshot })` |
| `loadState(s)`, `{ loadState }` in `Call` | `restore(snapshot)`, `{ restore }` |
| `savedStateMismatch` | `snapshotMismatch` |

The envelope (`dataFormatVersion`, `coreKind`, `release`, `attempt`,
`variantIndex`, around a `state` only its core reads) is unchanged; its
inner `state` is the core's own field. A mechanical rename.

A snapshot restores under any patch of the minor release that made it,
and is refused by another minor release (ADR 0148, 2026-12-30). What an
answer's submit wrote is in it; a grade is not, and is the host's to
record from the submitting call's `Update`.

#### A19 (proposed). A document is compiled once; a session runs it

Proposed 2026-12-29 for the maintainer's decision. Decided so far (the
maintainer, 2026-12-29): the name `Session`, and dropping the attempt's
ids (point 6). It builds on step D
(diagnostics only from a compile) and on A17 and A18.

**Context.** The core already works in two stages. `Document::load`
(`cells-core/src/document/load.rs`) first runs `compile(dast, options)
→ Arc<Compiled>`, which makes the diagnostics (ADR 0015) and reads the
DAST, the reference sites, `prune`, the locale's words, three display
flags and `maxNumAttempts`. It does not read the variant, the seed or a
snapshot. Then `settle_load` builds that compile for one variant, seed
and state. The API hides the split. `createDocument({ render })` makes a
document that has no document yet. `load` compiles and starts a
student's attempt in one call, and is called again for an externals
round. `setVariant`, `restore`, `setFlags` and `setLocale` each quietly
redo the whole load. Diagnostics come out of the call that also starts
an attempt. A host that grades many students compiles the same source
once per student, and cannot keep a compiled document to start later.
The load input also carries knobs a consumer has no reason to know
about:

- `anchorSalt` beside `seed`;
- `attempt.activityId`, `docId` and `attemptNumber`, which the core
  only copies into the snapshot and back (`document.ts`, `_attempt`);
- four force flags beside the flags (`forceDisable`,
  `forceShowCorrectness`, `forceShowSolution`,
  `forceUnsuppressCheckWork`, `bridge.ts` `ForceFlags`).

**Proposal.**

1. **Compile time and run time are two objects.** `core.compile(source,
   options) → Document` is what the source determines: its
   `diagnostics`, `unresolvedExternals` and `variants`. A `Document`
   starts sessions: `document.start(options) → Session`. A session is
   one reader in one variant from one point: requests, verbs, `setTime`,
   `setFlags`, `setLocale`, and the reads. Every call returns an
   `Update` (A17).
2. **One call for the common case.** `core.start(source, options)` is
   exactly `core.compile(source, options).start(options)`. The viewer,
   PreTeXt export, the docs site and tests use it and never meet the
   split. A host that caches (headless grading keeping one `Document`
   and starting a session per student, or compiling ahead and starting
   later) uses the two calls.
3. **Diagnostics live on the `Document`, and only there.** They are
   `document.diagnostics`, and from a session `session.document.diagnostics`.
   An `Update` never carries them, not even a session's first. This
   carries step D's rule ("the diagnostics type exists only in compile")
   into the API's types: `Session` and `Update` have no field that can
   hold one. It replaces step D's `diagnostics` on a load's result.
4. **Starting again replaces the reloading calls.** `setVariant` and
   `restore` are removed: another variant, or resuming from a snapshot,
   is a new session from the same document. A snapshot that does not fit
   (`snapshotMismatch`) is a refusal from `start`. `setFlags` and
   `setLocale` stay on the session, return an `Update`, and change no
   diagnostics. The core may still rebuild under them.
5. **What each step takes.**

   | Step | Options |
   | --- | --- |
   | `loadCore` (the only asynchronous step) | `wasm` |
   | `compile` | `externals` (the sources of external references; with any unresolved, compile again with them), `references` (what `showReference`, or A16's `preview`, will be asked about: the core needs them before compiling; only the editor sets it) |
   | `start` | `variant`, `snapshot`, `flags`, `locale`, `render` (default `true`), `seed`, `autoSubmit`, `maxNumAttempts` |

   The core keeps compiles keyed by the start options a compile reads
   today (the locale's words, the three display flags,
   `maxNumAttempts`, `prune` from `render`), so a consumer never learns
   which options those are.
6. **Knobs the consumer loses.**
   - `anchorSalt` is derived from `seed`. One number, reported back as
     `session.seed`, reproduces a session.
   - `attempt.activityId`, `docId` and `attemptNumber` are removed
     (decided). The core never reads them: no Rust code does, and the
     API only copies them into the snapshot and back (`document.ts`,
     `stateReport.ts`). The layers above the API that use them (the
     cells worker's event payloads and local-state key, the prototype's
     SPLICE messages, doenet.org's viewer) hold their own copy, given by
     whoever starts the document. The host stores each snapshot and each
     event under its own ids. Showing a student's attempts is the host's
     records, and showing an earlier one is a read-only session started
     from its snapshot, which keeps its variant. A snapshot is no longer
     self-describing. An opaque host `label` stored in it was set aside.
     The nested `attempt` option goes, and its two fields that change
     behavior become start options.
   - The force flags fold into `flags`. Each says "override what the
     document or another flag withholds", which can be a flag's value.
   - `createDocument` is removed. `variantIndex` is `variant`.
7. **Caching across processes is left room, not added.** A `Document`
   is a value a host may keep in memory. Saving one to bytes and opening
   it elsewhere (`document.save()`, `core.openDocument(bytes)`, opaque and
   tied to one release, like a snapshot) can be added later without
   changing the rest.

```ts
const core = await loadCore();

// most consumers
const session = core.start(source, { variant, snapshot, flags, locale });

// caching
const document = core.compile(source, { externals });
// document.diagnostics, document.unresolvedExternals, document.variants
const later = document.start({ variant, snapshot, flags, locale });
```

What a consumer learns is five nouns: **core, document, session,
update, snapshot**.

**Renames:**

| Was | Is |
| --- | --- |
| `DoenetCore.createDocument(...)` then `doc.load(input)` | `core.start(source, options)`, or `core.compile` then `document.start` |
| `DoenetDocument` (the running object) | `Session`; `Document` is now the compiled one |
| `LoadInput` | `CompileOptions` and `StartOptions` |
| `setVariant`, `restore` | `document.start({ variant })`, `document.start({ snapshot })` |
| `Update.diagnostics` (step D) | `Document.diagnostics` |
| `variantIndex`, `attempt`, `anchorSalt`, the force flags | `variant`; `autoSubmit` and `maxNumAttempts`; derived from `seed`; `flags` |

**Checks before acceptance.**
- Diagnostics do not depend on the start options a compile reads (the
  locale's words, the display flags, `maxNumAttempts`, `prune`). If one
  does, it moves out of the compile, or the diagnostic is made without
  it.
- The compiles after a load add no diagnostics. These are the compiles
  when a collection grows beyond what was compiled for (#3847, in
  `settle_load`) and those of a rebuild during a call (ADR 0004). Either
  the first compile is shown to cover them, or what they would report
  becomes a refusal or a failure of the call, as step D treats a failed
  rebuild.
- The four force flags can be flag values without changing what a host
  can express.
- The language server's `analyze` and `compile` agree on diagnostics.

### Migration

1. **Rename (mechanical). Change the types in
   `crates/cells-core/src/api.rs` (A1–A4) and everything that reads them,
   in one PR, since the TypeScript is generated: the view
   (`crates/cells-core/src/view`), the wasm binding, the API's TypeScript
   layer (`packages/doenetml-core/src/cells/document.ts`, which adds
   `editableProperties` and error positions), the cells `HeadlessCore`
   adapter (`packages/doenetml-worker/src/cells/headless.ts`), the cells
   worker and its events, and the prototype. Two complications:
   - The prototype types its renderers with the old Rust core's flat DAST
     (`FlatDastElement`, `FlatDastElementContent`,
     `FlatDastRootWithErrors`, `ElementRefAnnotation` and the
     `*PropsInText` types, re-exported by `@doenet/doenetml-worker` from
     `@doenet/doenetml-worker-rust`), not the API's types. It moves to the
     API's types in this step, and its `"duplicate"` handling goes.
   - The TypeScript bridge (`src/cells/bridge/bridge.ts`) still builds a
     flat DAST, which the parity tests compare with the Rust view. This
     step either comes after migration step 6 removes it, or renames
     both.

   As done: the bridge no longer built a flat DAST, so nothing waited.
   The prototype and the worker interface (`DoenetCoreWorker`,
   `HeadlessCore`) are shared with the JavaScript and the Rust cores, so
   they keep the flat DAST; the cells worker turns the API's tree into it
   (`packages/doenetml-worker/src/cells/flatDast.ts`). The prototype
   moving to the API's types is left to the step that retires those
   cores' flat DAST. The view keeps each error box's diagnostic index to
   itself (`View::error_diagnostic`, read by `document.ts` for the box's
   position) and sends a box whole when its diagnostic moves.
2. **The tree the root reaches (A5).** The view forgets an element that
   leaves the tree and sends it whole when it comes back. Test: a
   `<conditionalContent>` switched there and back sends the returning
   case's element whole.
3. **The decisions.** `anchor` (A6); `sourcePosition` and `elementAt` in place of `node`, with
   the prototype's source navigation moved onto them (A7); the keyed,
   explicit `editableProperties` (A8, in `document.ts`'s `_writable`); and
   the whole element when a property set changes (A9, in `View::diff`).
   Each is a PR of its own, after step 1.
4. **Inputs, keys and calls.** The seed and the anchor salt as load
   inputs, reported by the load, with the replay test (A11; this one
   does not wait for step 1, since it fixes a gap against Decision 1's
   same defaults); `keyOf`, `componentByKey` and the answers' `key` in
   place of `rootName`, with what records or looks up by `rootName` (the
   cells worker and its events, the prototype's answer-response counts)
   moved onto it (A12); the `Call`
   type, `doc.call` and `core.release` (A13).

#### A20. A drag's moves name it

Decided 2026-12-29 (P1, the orchestrator; #3346, #4314). `request` takes a
second argument, `request(changes, { drag: { id, end? } })`, the one call
path for a reader's drag: each move of one drag carries the same `id` (the
press's timestamp, say), and the release carries `end: true`, with its last
changes or with none.

- While a drag is open, every `<sort>` keeps the order it had as the drag
  opened, so a drag of a sorted point past its neighbor keeps moving the
  point it started on (`lists.md`, #4314). A `<shuffle>` is drawn at load
  and needs none, nor does a sort of literal text alone. The order is held
  in state of the sort's own: `dragPin`, a private prop, and
  `pinnedOrder`, a named sequence, which `Document::pin_sorts` sets as the
  drag opens and clears as it ends, one tick each, whose changes the
  update reports as a request's. Each such sort costs one essential cell
  and one choice per entry more.
- A new id, a request with no drag, and any verb end an open drag first.
  An `end` with no changes, of a drag that isn't open, changes nothing:
  a renderer that missed the press or sent the end twice does no harm.
- The held order is saved with the state, but a load or `restore` opens
  no drag: a state saved mid-drag comes back with every sort following
  its operands.
- Nothing else in the core depends on a drag. A host skips saves and
  events until the end, as before; the end is now named rather than
  guessed from a pause.
- The prototype's renderer actions carry the same object as `args.drag`
  (`_rendererAction`), until they become requests (migration step 9).
