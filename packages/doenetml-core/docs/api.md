# The DoenetML core API

This is how a program talks to a DoenetML core: a viewer, an editor,
headless grading, PreTeXt export, printing, the language server, a test.
It explains the API as a consumer uses it. Why it is this way is in
ADR 0120 (`packages/cells-core/docs/adr/0120-one-core-api-a-synchronous-call-returns-its-diff.md`)
and, for what an element is, ADR 0146
(`packages/cells-core/docs/adr/0146-renderers-draw-a-vocabulary-of-what-is-shown-not-the-authors-components.md`).

The package is internal to this repository. Programs outside it use the
published packages built on it (`@doenet/standalone`,
`@doenet/doenetml-iframe`, `@doenet/doenetml-headless`, ...), so a call or
name here can change without breaking them. A snapshot can't: hosts store it.

> **Names.** This page uses the names of ADR 0120's amendment of
> 2026-12-28. Its rows A1–A4, A11, A14, A17 and A18 are implemented. The
> others are not yet: until they are, an element carries `htmlId` for
> `anchor`, its `editableProperties` are a list of
> `{ property, items?, whole? }` entries (A8 keys them), there is no
> `doc.call` (A13), and the node and key names are as before; the
> amendment's table maps one to the other.
> What an element is follows ADR 0146, also accepted and not implemented:
> today an element's `type` is mostly the author's tag and its properties
> are an untyped map, and the vocabulary replaces them family by family.

The types are declared in Rust (`packages/cells-core/crates/cells-core/src/api.rs`)
and generated into TypeScript, so the Rust declarations are the
reference for every field. The calls are declared in
`packages/doenetml-core/src/index.ts`.

## The idea in one paragraph

You get a core once, create a document, and load DoenetML source into
it. After that, **nothing in the document changes except in response to
a call you make**, and every call is synchronous and returns an
`Update`: what changed in the tree you render, plus everything else the
call produced (credit, refused requests, questions for the host, and a
load's diagnostics). The core runs no timers, pushes nothing, and does no I/O.

```ts
import { loadCore } from "@doenet/doenetml-core";

const core = await loadCore(); // the only asynchronous step
const doc = core.createDocument({ render: true });
const first = doc.load({ source: "<p>Hello <math>x+1</math></p>" });
// first.tree holds the whole tree, as a change from an empty document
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
| `snapshot` | A snapshot to resume from (see [Snapshots](#snapshots)). |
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

Every call that changes the document returns an `Update` (ADR 0120,
A17): what changed since your last call, plus what this call caused.
Small state is sent whole every time; large state is a delta, absent when
unchanged; the events are about this call alone.

| Field | For | What it is |
| --- | --- | --- |
| `ok` | everyone | False when the call failed; `failure` says why, and the document is as it was. |
| `failure` | everyone | When `ok` is false: `{ code, message, position? }`. |
| `credit` | the host | The document's credit as last submitted, every time. |
| `nextWakeAt` | the host | When to call `setTime` next, in ms; `null` for never. Every time. |
| `snapshotChanged` | the host | `snapshot()` would now return something new. When to store it is yours. |
| `tree` | the viewer | What changed in the tree; absent when nothing did, and always for a document made with `render: false`. |
| `answers` | the host | Each answer whose credit or submissions changed, whole, and what it submitted. |
| `questions` | the viewer | Questions for the host, answered by a later call. Always present. |
| `refusedRequests` | the viewer and the host | What this call refused, and why. Always present. |
| `diagnostics` | the host | The document's diagnostics, from a call that compiles it (a load, a new variant or locale) only. |
| `unresolvedExternals` | the host | After a load: the external references to fetch. |

**Diagnostics come from the compile alone** (ADR 0013): a fact about the
source, the same at every seed and after any sequence of calls. No click,
drag or tick makes one, so no message appears or disappears as values
change. What a call could not do is said in that call's
`refusedRequests` and nowhere else: the next update does not repeat it,
and `getDiagnostics()` never lists it.

The core produces no events. If you want xAPI-style statements
(`submitted`, `interacted`, `viewed`), build them from the call you made
and its result: `answers` carries every field a `submitted` statement
needs.

## The tree

What you render is a tree of elements, sent flat: a map of elements by
id, in which each element lists its children by id, and the styles the
elements are drawn in.

```ts
interface Tree {
    root: ComponentIdx; // the document element
    elements: Record<ComponentIdx, Element>;
    styles: Record<StyleId, Style>;
}

type Child = string | ComponentIdx; // text, or an element
```

An element is a component to render, of one of the vocabulary's types,
or an error box shown in a component's place. `Element` is a union
discriminated by `type`, generated from the core's Rust declarations, so
each type's properties are typed:

```ts
type Element = MathElement | ParagraphElement | PointElement | LineElement | ... | ErrorElement;

interface PointElement {
    kind: "component";
    type: "point";
    id: ComponentIdx;
    anchor?: string;
    style: StyleId;
    properties: {
        coordinates: number[]; // in graph coordinates
        coordinatesMath: MathValue;
        label?: ComponentIdx;
        labelPosition: LabelPosition;
        layer: number;
    };
    editableProperties: Record<string, EditableProperty>;
    children: Child[];
}

interface ErrorElement {
    kind: "error";
    id: ComponentIdx;
    message: string;
    severity: "error" | "warning";
    position?: Position;
    children: Child[];
}
```

(The point's fields are illustrative; each type's fields are its Rust
struct.)

**Rendering.** Start at `root`, look each id up in `elements`, and
recurse into its `children`. The order of `children` is the order to
render in; the order of `elements`, and of the ids themselves, means
nothing. Text children are literal text, with list commas and
whitespace already where DoenetML puts them.

**`type`** says what is shown, never which DoenetML component it came
from. There are about 70 types in families: values (`math`, `text`,
`boolean`), document structure (`section`, `paragraph`, `figure`, ...),
inline meaning (`emphasis`, `code`, `link`, ...), lists and tables, things
to reveal (`disclosure`, `feedbackBox`), graphs (`graph`, `point`, `line`,
`circle`, `curve`, ...), inputs and controls (`mathInput`, `toggle`,
`slider`, `button`, `answer`, ...), media, and widgets with an
interaction of their own (`matching`, `parsons`, `spreadsheet`, ...). The
list is in ADR 0146, Decision 9. Many components are one type (every
math value shown in text is a `math`), and one component can be
different types in different places (a `<point>` in text is a `math`, in
a graph a `point`). The type alone decides the properties.

**The list of types is closed.** A renderer and its core are always the
same release. Switch on `type` exhaustively (TypeScript checks it, with
`never` in the default branch), and a type added in a release fails your
build until you draw it. An unknown type at run time is a bug: show an
error in its place rather than guess. `core.release` names the release.

**`properties`** are the values the renderer reads, already computed, and
they say what the thing is, not how one renderer draws it: a curve
carries its formula and domain, not only samples; coordinates are in
graph coordinates. A renderer runs no DoenetML logic. What the host's flags withhold (a
hidden hint, feedback, a solution, credit when `showCorrectness` is
false) is never in the tree. A number property that may be NaN is
`number | null`, and null means NaN.

**Values.** Two shapes recur in many types:

```ts
interface MathValue {
    latex: string; // the math as the document shows it: typeset this
    number?: number; // its value, when it is a number
}

interface BooleanValue {
    value: boolean | null; // null: missing
    text: string; // the document's word for it, in its language
}
```

There is no text form of a math value: typeset the LaTeX, and build
speech for screen readers from it (MathJax does). Print a boolean's
`text`, which is the word the document uses everywhere (in Spanish,
"verdadero"); use `value` to draw it otherwise, as a mark or a switch. A
toggle button labels its states from its `BooleanValue`. Words that are
your interface, not the document's (a check-work button's), are yours.

**Labels are elements.** An object's label is `label?: ComponentIdx`, a
`label` element whose children are its content: text, math, or both.
There is no flag saying whether a label string has LaTeX in it.

**Elements named by a property.** A label, a description and the like
are named by a property holding an element's id. Such an element is in
`elements` but in no list of children; the renderer of the element that
names it decides where it goes. An element appears in at most one list
of children.

**Styles.** An element drawn in a style's colors carries `style`, which
names an entry of the tree's `styles`. The core has resolved everything:
the style tables of the document's sections, its style number, and the
attributes written on it (`lineColor`, ...). An entry is complete: line,
marker, fill, text and background colors, each with its dark-mode value
and the words that name both, and widths, opacities and line, marker and
fill styles. Choose light or dark from the reader's setting. A
`StyleId` is opaque: it is not the author's style number. Many elements
share an entry, and a changed style definition changes one entry, not
the elements drawn in it.

**What you lay out is yours.** Where a list item's number sits beside
what leads the item (on a paragraph's first line, beside a graph's top)
is not sent. Lay it out from the tree: take the item's first child,
look through a `block`, `answer`, `sideBySide` or `inline` to its first
child, and put the number on the first line for text-like types and
beside the top for the rest. A child that hides or shows changes its
parent's `children`, so the layout follows it.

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
    styles?: Record<StyleId, Style>; // entries new to the tree, or changed: each whole
}

type ElementChange =
    | { element: Element } // replace it whole
    | {
          properties?: Record<string, unknown>; // only those that changed: some of its type's properties
          children?: Child[]; // the whole new list
          editableProperties?: Record<string, EditableProperty>; // the whole new set
      };
```

Applying them:

```ts
function apply(
    elements: Map<ComponentIdx, Element>,
    styles: Map<StyleId, Style>,
    changes: TreeChanges,
) {
    for (const [id, style] of Object.entries(changes.styles ?? {})) {
        styles.set(id, style);
    }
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
            if (change.editableProperties) {
                next.editableProperties = change.editableProperties;
            }
        }
        elements.set(id, next);
    }
}
```

Some consequences, with what each looks like:

- **A value changes:** each element that shows it gets a `properties`
  change with that property alone. Nothing else is sent.
- **A style definition changes:** its entry arrives in `styles`. No
  element is sent; an element that moves to another style gets a change
  of its `style`.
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
keep it: both are correct. Styles work the same way: a style that an
element entering the tree names arrives whole if it is new to the tree,
and you may drop a style no element names, or keep it.

A value sent in a change replaces the old value whole: there are no
changes inside a property's value or inside a list of children.

## Changing the document

### Requesting values

A consumer changes values by asking for them. `request` takes a list of
changes and carries them out together, in one call:

```ts
interface PropertyRequest {
    component: ComponentIdx;
    property: string;
    index?: number; // one item of a list property, from 1
    value: unknown; // in the encoding readProperties returns
}

doc.request([{ component: inputId, property: "value", value: 3 }]);
```

The property names are the element's: you request the property you
read (a point's `coordinates`, an input's `value`), in the vocabulary of
its type. An element's `editableProperties` say what you may request
now, by property name:

```ts
interface EditableProperty {
    whole: boolean; // may the whole value be written
    items?: number[]; // list properties only: the items that may be written alone
}
```

This is also what may be dragged: there are no `draggable` or `movable`
properties. May you write it whole? `whole`. May you write item `k` alone (with
`index: k`)? `items.includes(k)`. The two are separate because DoenetML
controls them separately: a polygon may be draggable as a whole while
its vertices are not (`verticesDraggable="false"`), or the reverse. A
property with no entry may not be written. A math
value may also be given as `{ latex }`, the LaTeX a math input's editor
holds: on a `<mathInput>`'s `value` it is typed and entered, as Enter
enters it.

A request the core will not carry out is not an error: it is in the
update's `refusedRequests`, with a reason (`notEditable`, `fixed`,
`fixLocation`, `readOnly`, `invalidValue`). A verb can be refused too,
with a `code`, a `message` and a `position` to show it by: an
`<updateValue>` whose write its target can't take (`changedNothing`,
`doenet-w0223`), an action its target doesn't allow now
(`notAllowedNow`, `cells-action-refused`), a change past the size the
core builds (`tooLarge`, `cells-too-large`; the document stays as it
was). Such an entry names its `component` and no `property`. A renderer
may show its message at the component for as long as it likes; the core
keeps none of it. The tree then shows where
the value actually landed: a point dragged against a constraint is sent
where the constraint put it.

A reader's drag names itself: each move is a request with
`{ drag: { id } }` as its second argument, the same `id` for every move of
the drag, and the release adds `end: true`, with its last changes or none
(`doc.request([], { drag: { id, end: true } })`). While a drag is open, a
`<sort>` keeps the order it had as the drag opened, so the point a drag
started on stays the one it moves. A new id, a request with no drag, or
any verb ends an open drag; an end of a drag that isn't open changes
nothing. Save and record events once a drag ends.

### The verbs

| Call | What it does |
| --- | --- |
| `submit(answer?)` | Submit one answer, or every answer of the document or of a container with section-wide check work. |
| `trigger(id)` | Fire a button, a `<callAction>`, a `<triggerSet>`, an `<updateValue>`, or a clicked point. |
| `revealSolution(id)` | Open a solution. If the flags require the host's permission, the result's `questions` holds a `solutionView` question instead. |
| `grantSolutionView(id)` | The host's yes to a `solutionView` question. |

The core never waits for the host: it asks in `questions`, and you
answer, as slowly as you like, with another call.

### The host's settings

`setFlags`, `setLocale`, `setVariant`, `restore` and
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

Reads change nothing and return no `Update`.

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
| `snapshot()` | A snapshot to store, so the student can resume. |

Credit is always as last submitted; there is no "credit if submitted
now".

## Keys: what a host keeps things by

A component has three names, each for its own use:

| Name | For | Holds for |
| --- | --- | --- |
| id | rendering: the same element as last call | the document's life |
| anchor | links, page ids, tests | the document's life; spelling may change between releases |
| key | what you keep | every load of the same source and every variant, within a release |

An id and an anchor hold for one document's life. To keep something
across sessions, students or versions of a document (an answer's
submissions, a record of what a student did), key it by the
component's **key**: a stable name that is the same in every load of
the same source, in every variant, and across ordinary edits of the
source (ADR 0017). `keyOf(id)` gives a component's key and
`componentByKey(key)` goes back. Each answer in `Update.answers` and
`getAnswers()` carries its `key`; record its submissions under it. Keys
are for the host: they are never in the tree.

**Recording what a student did.** A document's history is its load
input and its calls, in order, with `core.release`. A recorded call names
components by id, which is right for replaying that session (the same
release and inputs give the same ids) but not for comparing sessions:
ids follow the order components are first seen, so two students can
have different ids for the same question. Record `keyOf(id)` beside each
call as you record it, and group across students and attempts by key.
To follow a question across releases, or to label a report, use the
author's name (`resolvePath("$q3")` works on any release): a key's
spelling is not kept across releases, and an unnamed component has no
name that is.

## Calls as values

Every call is also a value, `Call` (`{ request: [...] }`,
`{ submit: id }`, `{ setTime: now }`, ...), and `doc.call(c)` carries one
out, as the method of the same name does. A host that records, sends or
replays calls uses this one definition. `core.release` names the core's
release, so anything recorded can say which release produced it.

## Consumers that do not render

Create the document with `render: false`. It builds no tree and returns
no `tree`, and it computes every property, so `readProperties` can
read any of them. A document that renders computes only what its
renderers and graders read, and `readProperties` refuses a property it
did not compute rather than return a stale value. `render` is fixed for
the document's life.

## Snapshots

The core saves nothing: storing is yours. `snapshot()` returns what to
store so a student can resume, an envelope (`dataFormatVersion`,
`coreKind`, `release`, `attempt`, `variantIndex`) around a `state` that
only the core that made it reads. Resume from it with
`load({ ..., snapshot })` or `restore(snapshot)`. A snapshot restores
under any patch of the minor release that made it: a patch keeps every
key a snapshot can hold, and restores every value into a usable
document, though what a student sees may differ slightly (ADR 0148). The
release is DoenetML's own: one version says what is backwards
incompatible, for documents and for snapshots alike. A
document refuses a snapshot made by another core or another minor
release, and says why (`snapshotMismatch`).

A snapshot holds what the student did, including what their submits
wrote (the button's state, attempts used). It does not hold grades: the
call that submits reports them (`answers`), and they are yours to record.
A core never reloads or replays them, and after a patch the document's
own memory of them may differ from your record.

## Failures

A failure is the update of the call that met it, never a later event:
`ok: false`, with its `failure` (`code`, `message`, `position?`), and the
document as it was. A call refused before it reaches the core (a verb on
a read-only document, a bad argument) is `cells-refused`. A document that
cannot go on (a core panic, `cells-fatal`) returns that fatal update to
every later call until it is loaded again.

## Workers and servers

The API runs in your thread. A web worker, a server that holds the
document while a browser renders it, drag coalescing: each is a wrapper
you write around the API, which is easy because every call is plain
data in and plain data out. A remote wrapper forwards only the
viewer-facing part of an update (`tree`, `questions` and
`refusedRequests`) to the viewer.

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
