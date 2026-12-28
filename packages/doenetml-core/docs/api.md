# The DoenetML core API

This is how a program talks to a DoenetML core: a viewer, an editor,
headless grading, PreTeXt export, printing, the language server, a test.
It explains the API as a consumer uses it. Why it is this way is in
ADR 0120 (`packages/cells-core/docs/adr/0120-one-core-api-a-synchronous-call-returns-its-diff.md`).

> **Names.** This page uses the names of ADR 0120's amendment of
> 2026-12-28, which is accepted and not implemented yet. Until it is,
> the code uses the old names; the amendment's table maps one to the
> other (`getFlatDast` for `getTree`, `diff` for `changes`,
> `changedState` for `properties`, `htmlId` for `anchor`, and so on).

The types are declared in Rust (`packages/cells-core/crates/cells-core/src/api.rs`)
and generated into TypeScript, so the Rust declarations are the
reference for every field. The calls are declared in
`packages/doenetml-core/src/index.ts`.

## The idea in one paragraph

You get a core once, create a document, and load DoenetML source into
it. After that, **nothing in the document changes except in response to
a call you make**, and every call is synchronous and returns a
`CallResult`: what changed in the tree you render, plus everything else
the call produced (credit, diagnostics, refused requests, questions for
the host). The core runs no timers, pushes nothing, and does no I/O.

```ts
import { loadCore } from "@doenet/doenetml-core";

const core = await loadCore(); // the only asynchronous step
const doc = core.createDocument({ render: true });
const first = doc.load({ source: "<p>Hello <math>x+1</math></p>" });
// first.changes holds the whole tree, as a change from an empty document
```

## Loading

`load(input)` takes:

| Field | What it is |
| --- | --- |
| `source` | The DoenetML text. The API parses it; you never pass a DAST. |
| `externals` | The sources of external references, by URI or cid (see below). |
| `flags` | How the document is presented (see [Flags](#flags-and-attempt-options)). |
| `variantIndex` | Which variant, from 1. |
| `locale` | The document's language; English without one. |
| `attempt` | Who is taking it, and the attempt options. |
| `savedState` | A state to restore (see [Saved state](#saved-state)). |
| `references` | References that `showReference` will be asked about. |
| `seed` | The load's random seed. Left out, the load draws one. |
| `anchorSalt` | What opaque anchors are made from. Left out, the load draws one. |

The result of `load` reports the `seed` and `anchorSalt` it used. **The
same core release, the same load input and the same calls give the same
results**, so a host that keeps a load's input (with those two values)
and its calls can reproduce the document exactly.

**External references.** If the source refers to other documents that
`externals` does not hold, the result's `unresolvedExternals` lists
them. Fetch them however you like and call `load` again with them in
`externals`. A document with no external references loads in one call.

## What a call returns

Every call that changes the document returns a `CallResult`.

| Field | For | What it is |
| --- | --- | --- |
| `ok` | everyone | False when the call was refused or failed; `diagnostics` says why. |
| `changes` | the viewer | What changed in the tree. Absent for a document made with `render: false`. |
| `requests` | the viewer | Questions for the host, answered by a later call. |
| `savedStateChanged` | the host | `saveState()` would now return something new. When to save is yours. |
| `nextWakeAt` | the host | When to call `setTime` next, in ms. Absent: never. |
| `score` | the host | The document's credit, when it changed. |
| `answers` | the host | Each answer whose credit or submissions changed, and what it submitted. |
| `diagnostics` | the host | The whole list, when it changed. |
| `refusedChanges` | the host | The requests the document refused, and why. |
| `unresolvedExternals` | the host | After a load: the external references to fetch. |

The core produces no events. If you want xAPI-style statements
(`submitted`, `interacted`, `viewed`), build them from the call you made
and its result: `answers` carries every field a `submitted` statement
needs.

## The tree

What you render is a tree of elements, sent flat: a map of elements by
id, in which each element lists its children by id.

```ts
interface Tree {
    root: ComponentIdx; // the document element
    elements: Record<ComponentIdx, Element>;
}

type Child = string | ComponentIdx; // text, or an element
```

An element is a component to render, or an error box shown in a
component's place:

```ts
type Element =
    | {
          kind: "component";
          id: ComponentIdx;
          type: string; // the renderer to use
          anchor?: string;
          properties: Record<string, unknown>;
          writableProperties: Record<string, WritableProperty>;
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
```

**Rendering.** Start at `root`, look each id up in `elements`, and
recurse into its `children`. The order of `children` is the order to
render in; the order of `elements`, and of the ids themselves, means
nothing. Text children are literal text, with list commas and
whitespace already where DoenetML puts them.

**`type`** names the renderer: usually the tag (`"point"`, `"p"`), but
the core may choose another (`"span"` for a named composite, with a
`wraps` property saying what it wraps).

**`properties`** are the values the renderer reads, already computed.
A renderer runs no DoenetML logic. What the host's flags withhold (a
hidden hint, feedback, a solution, credit when `showCorrectness` is
false) is never in the tree. A number property that may be NaN is
`number | null`, and null means NaN.

**Elements named by a property.** A few properties name another element
by id: `labelElementId`, `externalLabelElementId`,
`descriptionElementId`, `forTargetElementId`. Such an element is in
`elements` but in no list of children; the renderer of the element that
names it decides where it goes. An element appears in at most one list
of children.

**`anchor`** is the element's readable, unique name in the document:
what a link (`<ref>`) targets, what a page can use as its id, and what
tests select by. It is `a.b:2.c` for `$a.b[2].c`, `_id_<n>` when it has
no name, and an opaque `_oid_...` where a name would tell the order the
author wrote things in (a matching's items). A withheld element has
none.

Treat an anchor as an opaque key: compare it, use it as an id or a
link's target, but never parse it or build one from a path (ask
`resolvePath` for a component by its path). It is unique among the
elements shown and the same for the document's life; its spelling may
change between releases. Don't key anything you keep beyond the
document's life by an anchor or an id: use a key (see
[Keys](#keys-what-a-host-keeps-things-by)).

**Where an element was written** is not in the tree. An editor asks:
`sourcePosition(id)` gives the source range to go to when an element is
clicked, and `elementAt(offset)` gives the element to scroll to from a
place in the source.

**Error boxes** stand before, after or in place of the content they are
about, and hold in `children` whatever is still shown inside them.

**Ids are stable.** An element keeps its id for the document's life,
across every call. Key renderers by id and they keep their own state
(focus, a drag in progress) across changes, including a change of the
document's structure.

## Applying changes

`load` returns the whole tree as a change from an empty document. Every
later call returns only what changed:

```ts
interface TreeChanges {
    elements: Record<ComponentIdx, ElementChange>;
}

type ElementChange =
    | { element: Element } // replace it whole
    | {
          properties?: Record<string, unknown>; // only those that changed
          children?: Child[]; // the whole new list
          writableProperties?: Record<string, WritableProperty>; // the whole new set
      };
```

Applying them:

```ts
function apply(elements: Map<ComponentIdx, Element>, changes: TreeChanges) {
    for (const [key, change] of Object.entries(changes.elements)) {
        const id = Number(key);
        if ("element" in change) {
            elements.set(id, change.element);
            continue;
        }
        const old = elements.get(id)!;
        const next = { ...old };
        if (change.children) next.children = change.children;
        if (old.kind === "component" && next.kind === "component") {
            if (change.properties) {
                next.properties = { ...old.properties, ...change.properties };
            }
            if (change.writableProperties) {
                next.writableProperties = change.writableProperties;
            }
        }
        elements.set(id, next);
    }
}
```

Some consequences, with what each looks like:

- **A value changes:** each element that shows it gets a `properties`
  change with that property alone. Nothing else is sent.
- **An element appears:** it arrives whole, as `{ element }`, and its
  parent gets its new `children`.
- **An element goes away:** its parent gets its new `children`, without
  it. There is no removal entry.
- **Elements are reordered:** their parent gets its new `children`, the
  same ids in a new order. Note that some reorderings are not this: a
  repeat's iterations and a `<sort>`'s outputs are identified by their
  place, so a reordering of what they show is a `properties` change on
  each place.

**A change never adds or removes a property.** A `properties` change
only updates values the element already has. When the set of an
element's properties would change (credit hidden by a flag, say), the
element arrives whole instead. So merging `properties` is always right.

**What you hold is the tree the root reaches.** An element that enters
the tree arrives whole in that call's result, even if you were sent it
before. So you may discard any element the root no longer reaches, or
keep it: both are correct.

A value sent in a change replaces the old value whole: there are no
changes inside a property's value or inside a list of children.

## Changing the document

### Requesting values

A consumer changes values by asking for them. `request` takes a list of
changes and carries them out together, in one call:

```ts
interface PropertyChange {
    component: ComponentIdx;
    property: string;
    index?: number; // one item of a list property, from 1
    value: unknown; // in the encoding readProperties returns
}

doc.request([{ component: inputId, property: "value", value: 3 }]);
```

An element's `writableProperties` say what you may request now, by
property name:

```ts
interface WritableProperty {
    whole: boolean; // may the whole value be written
    items?: number[]; // list properties only: the items that may be written alone
}
```

May you write it whole? `whole`. May you write item `k` alone (with
`index: k`)? `items.includes(k)`. The two are separate because DoenetML
controls them separately: a polygon may be draggable as a whole while
its vertices are not (`verticesDraggable="false"`), or the reverse. A
property with no entry may not be written. A math
value may also be given as `{ latex }`, the LaTeX a math input's editor
holds: on a `<mathInput>`'s `value` it is typed and entered, as Enter
enters it.

A request the core will not carry out is not an error: it is in the
result's `refusedChanges`, with a reason (`notWritable`, `fixed`,
`fixLocation`, `readOnly`, `invalidValue`). The tree then shows where
the value actually landed: a point dragged against a constraint is sent
where the constraint put it.

### The verbs

| Call | What it does |
| --- | --- |
| `submit(answer?)` | Submit one answer, or every answer of the document or of a container with section-wide check work. |
| `trigger(id)` | Fire a button, a `<callAction>`, a `<triggerSet>`, an `<updateValue>`, or a clicked point. |
| `revealSolution(id)` | Open a solution. If the flags require the host's permission, the result's `requests` holds a `solutionView` request instead. |
| `grantSolutionView(id)` | The host's yes to a `solutionView` request. |

The core never waits for the host: it asks in `requests`, and you
answer, as slowly as you like, with another call.

### The host's settings

`setFlags`, `setLocale`, `setVariant`, `loadState` and
`setStyleOverrides` each change the document at once and return what
changed, like any call.

### Time

The core keeps no clock. Call `setTime(now)` (milliseconds) to tell the
document the time; each result may carry `nextWakeAt`, the next time it
needs to hear from you. Keep one timer for it. Tests and headless
grading choose the time, and get the same result on every run.

## Flags and attempt options

A flag only changes how the document is presented: what is shown,
hidden or revealed, and how it is drawn (`showCorrectness`,
`showFeedback`, `showHints`, `solutionDisplayMode`, `graphRenderer`,
`revealCascades`, ...). No flag changes a value, credit or structure.
What does change credit, `autoSubmit` and `maxNumAttempts`, is part of
the `attempt` that `load` takes.

## Reading

Reads change nothing and return no `CallResult`.

| Read | What it gives |
| --- | --- |
| `getTree()` | The whole tree as it is now. |
| `keyOf(id)`, `componentByKey(key)` | A component's stable key, and back (host-only). |
| `sourcePosition(id)` | Where an element was written, for an editor; null where that would tell what is hidden. |
| `elementAt(offset)` | The element written at a source offset, for an editor. |
| `readProperties(id, names)` | The values of public properties, by name. |
| `getChildren(id)` | A component's children, in order. |
| `resolvePath(path, origin?)` | The component a path names: resolved, not found, or not unique. |
| `getAnswers()` | Each scored part, with its credit as last submitted. |
| `getDocumentCredit()` | The document's credit as last submitted. |
| `getDiagnostics()` | Every diagnostic. |
| `showReference(ref, at?)` | What a reference would show, as if written at `at`. |
| `getDocumentStructure()` | The variants and component counts a host records. |
| `variant` | The variant loaded, and how many there are. |
| `saveState()` | The state to save. |

Credit is always as last submitted; there is no "credit if submitted
now".

## Keys: what a host keeps things by

An id and an anchor hold for one document's life. To keep something
across sessions, students or versions of a document (an answer's
submissions, a record of what a student did), key it by the
component's **key**: a stable name that is the same in every load of
the same source, in every variant, and across ordinary edits of the
source (ADR 0017). `keyOf(id)` gives a component's key and
`componentByKey(key)` goes back. Each answer in `CallResult.answers` and
`getAnswers()` carries its `key`; record its submissions under it. Keys
are for the host: they are never in the tree.

## Calls as values

Every call is also a value, `Call` (`{ request: [...] }`,
`{ submit: id }`, `{ setTime: now }`, ...), and `doc.call(c)` carries one
out, as the method of the same name does. A host that records, sends or
replays calls uses this one definition. `core.release` names the core's
release, so anything recorded can say which release produced it.

## Consumers that do not render

Create the document with `render: false`. It builds no tree and returns
no `changes`, and it computes every property, so `readProperties` can
read any of them. A document that renders computes only what its
renderers and graders read, and `readProperties` refuses a property it
did not compute rather than return a stale value. `render` is fixed for
the document's life.

## Saved state

`saveState()` returns an envelope (`dataFormatVersion`, `coreKind`,
`release`, `attempt`, `variantIndex`) around a `state` that only the
core that wrote it reads. Restore it with `load({ ..., savedState })` or
`loadState(savedState)`. A document refuses a state written by another
core or another release, and says why.

## Failures

A failure is the result of the call that met it, never a later event:
`ok: false`, with diagnostics. A document that cannot go on (a core
panic, a cycle found after load) returns that fatal result to every
later call until it is loaded again.

## Workers and servers

The API runs in your thread. A web worker, a server that holds the
document while a browser renders it, drag coalescing: each is a wrapper
you write around the API, which is easy because every call is plain
data in and plain data out. A remote wrapper forwards only the
viewer-facing part of a result (`changes` and `requests`) to the viewer.

## The language server

`core.analyze(source)` resolves the names in a source without evaluating
it: `resolvePath` from a source node, `namesUnder`, `positions` and the
name-level diagnostics.

## Where it lives

- The types: `packages/cells-core/crates/cells-core/src/api.rs`.
- The calls: `packages/doenetml-core/src/index.ts`.
- The implementation: `packages/doenetml-core/src/cells/` over the
  WebAssembly binding (`packages/cells-core/crates/cells-wasm`); the
  tree and its changes are built in the core
  (`packages/cells-core/crates/cells-core/src/view`).
- The decisions: ADR 0120 and its amendments.
