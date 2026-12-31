# The renderer protocol

What a renderer receives from the cells core and what it may send back: the
contract between the core and the viewer that draws a DoenetML document.
ADR 0147 makes this page the spec of that contract, written by hand where
it says what things mean and generated where it lists what the code
declares (its Decision 4, decided 2026-12-29: hybrid).

- **Hand-written:** the tree, ids, what a change means, actions, what goes
  to the host and not the renderer, and what a renderer may assume and must
  refuse.
- **Generated:** the declarations of the API's types, the element types of
  the rendering vocabulary with their properties, and the renderer actions.
  Each generated part sits between `<!-- BEGIN GENERATED: … -->` and `<!-- END GENERATED: … -->` and is
  written by `npm run renderer-protocol -w @doenet/doenetml-core`. The
  test `packages/doenetml-core/test/rendererProtocol.test.ts` fails when
  one no longer matches the code. Don't edit inside them.

How a program uses the core as a whole (loading, reading, snapshots, the
language server) is in `packages/doenetml-core/docs/api.md`. This page is
the part of it a renderer depends on, and it uses ADR 0120's names after
the amendment's rename (b007dabf38). What the elements are follows ADR 0146,
whose migration has not started: until a family of types moves, an
element's `type` is mostly the author's tag and its properties an untyped
map. The generated parts show which types are declared.

## Versions

A renderer and its core are always the same release (ADR 0146, Decision
8). The protocol is versioned by `dataFormatVersion`, which is
`cells-<release>`, the core's `Core.release_id()`. A host that stores what a
renderer showed (a snapshot, a saved state) keeps it with that version, and
a renderer is never given a tree of another version. A change to anything
on this page is a change of release. The generated parts are those of the
release built from the commit this page is in.

## Today's path from the core to the prototype

The prototype viewer (`packages/doenetml-prototype`) does not read the
core's tree directly yet. The cells worker
(`packages/doenetml-worker/src/cells/`) loads the document through the core
API and gives the prototype:

- the tree converted to the flat DAST the prototype's renderers were
  written for (`flatDast.ts`: `flatDastTree`, `flatDastUpdates`), with
  each element's `type` as the flat DAST's `name` and its `properties` as
  `data.props`;
- its renderer actions (`{ componentIdx, actionName, args }`), each turned
  by the bridge's table (`doenetml-core/src/cells/bridge/actions.ts`,
  `RENDERER_ACTIONS`) into property requests, a moved group of points, or
  a verb. The core never sees a renderer action.

ADR 0120's migration step 9 replaces both: the prototype reads the tree
and sends property requests and verbs. Until then, the renderer actions
below are part of the protocol, and the meanings on this page hold through
the conversion.

## The tree

The document is a tree of elements, sent flat: `elements` maps each
element's id to the element, and each element lists its children in order,
as text or as an element's id. Start at `root` and follow `children`. The
order of `elements`, and the ids themselves, mean nothing.

An element is either a **component**, `kind: "component"`, drawn by the
renderer for its `type` from its `properties`; or an **error box**,
`kind: "error"`, shown where the content it is about would be, with its
`message`, its `severity` and, in `children`, whatever is still shown
inside it.

- **`type` says what is shown, not which component it came from.** The
  renderer draws what the type and the properties say and runs no DoenetML
  logic: every value is already computed, and what the flags withhold (a
  hidden hint, credit when `showCorrectness` is false) is never in the
  tree.
- **Text children are literal.** List commas and the whitespace DoenetML
  puts between things are already there.
- **An element named by a property** (an input's label, a graph object's
  label) is in `elements` and in no list of children. The renderer of the
  element that names it places it.
- **An element appears in at most one list of children.**
- **A number property that may be NaN is `number | null`**, and null is
  NaN: JSON has no NaN.
- **`htmlId`** (ADR 0120's `anchor`, not renamed yet) is the element's
  readable unique name in the page: what a `<ref>` targets and what tests
  select by. Treat it as opaque.

<!-- BEGIN GENERATED: tree-types -->

```ts
/**
 * The whole tree, as `getTree` returns it.
 */
export interface Tree {
    /**
     * The document element, the same for the document's life.
     */
    root: ComponentIdx;
    /**
     * Each element, by its id.
     */
    elements: Record<ComponentIdx, Element>;
}

/**
 * A component, by the id of its element in the flat DAST. Stable for the
 * life of a document, across every call, rebuilds included.
 */
export type ComponentIdx = number;

/**
 * A child: text, or an element by its id. An element appears in at most
 * one list of children; one a property names (`labelElementId`) is in
 * none, and its renderer places it (ADR 0120, A1).
 */
export type Child = string | ComponentIdx;

/**
 * An element of the tree: a component as its renderer draws it, or an
 * error box in its place.
 */
export type Element =
    | {
          kind: "component";
          id: ComponentIdx;
          type: string;
          htmlId?: string;
          node?: number;
          properties: Record<string, unknown>;
          editableProperties: EditableProperty[];
          children: Child[];
      }
    | {
          kind: "error";
          id: ComponentIdx;
          message: string;
          severity: Severity;
          position?: Position;
          node?: number;
          htmlId?: string;
          children?: Child[];
      };

/**
 * What an error box shows.
 */
export type Severity = "error" | "warning";

/**
 * A place in the source.
 */
export interface Position {
    /**
     * Where it starts.
     */
    start: Point;
    /**
     * Where it ends.
     */
    end: Point;
}

/**
 * A point in the source: a line and a column, from 1, and an offset.
 */
export interface Point {
    /**
     * The line, from 1.
     */
    line: number;
    /**
     * The column, from 1.
     */
    column: number;
    /**
     * The offset from the start of the source.
     */
    offset?: number;
}

/**
 * A property a consumer may request now (ADR 0120, #3369). `{ property }`
 * alone: the whole property, and each of its items alone. Where a list's
 * items differ (a polygon some of whose vertices may not be dragged
 * alone), `items` lists those that may, from 1; `whole: false` says the
 * whole property may not be written, only the items listed.
 */
export interface EditableProperty {
    /**
     * The property.
     */
    property: string;
    /**
     * The items that may be written alone, when not all may.
     */
    items?: number[];
    /**
     * `false` when the whole property may not be written; absent when it
     * may.
     */
    whole?: false;
}

/**
 * What changed in the tree. A load returns the whole of it, as changes
 * from an empty document; a rebuild returns only what differs.
 */
export interface TreeChanges {
    /**
     * Each element that changed, by its id.
     */
    elements: Record<ComponentIdx, ElementChange>;
}

/**
 * How one element changed: replaced whole, or some of its parts. Never
 * both, so a consumer handles one shape or the other (ADR 0120, A4).
 */
export type ElementChange = { element: Element } | ElementParts;

/**
 * The parts of an element that changed ([`ElementChange::Parts`]).
 */
export interface ElementParts {
    /**
     * The properties whose values changed, only those.
     */
    properties?: Record<string, unknown>;
    /**
     * Its whole new list of children.
     */
    children?: Child[];
    /**
     * Its new `editableProperties`, when it changed.
     */
    editableProperties?: EditableProperty[];
}
```

<!-- END GENERATED: tree-types -->

## The element types

What each type's properties are. Under ADR 0146 each type is a Rust struct
generated into TypeScript, so a renamed or dropped property fails to build
in the core and in the renderer. A property is required unless its type
marks it optional, and an optional property is absent only where its
absence means something: nothing is there, or the flags withhold it. A
renderer keeps no defaults of the core's.

<!-- BEGIN GENERATED: element-types -->

No element type is declared yet: ADR 0146's migration declares
them family by family (its step 2). Until a family moves, its
elements' `type` is a string and their `properties` an untyped
map, as `Element` above says.

<!-- END GENERATED: element-types -->

## Ids

- **An element keeps its id for the document's life**, across every call,
  including a change of the document's structure. Key renderers by id and
  they keep their own state (focus, a drag in progress, an open editor)
  across changes.
- **Ids are not names.** Don't keep anything beyond the document's life by
  an id or an `htmlId`; a host keeps things by the API's keys (api.md,
  "Keys").

## What a change means

`load` sends the whole tree as a change from an empty document. Every later
call's `Update` holds only what changed, in its `tree` (a `TreeChanges`;
absent for a document made with `render: false`): for each element that
changed, either the element whole (`{ element }`) or its parts
(`properties`, `children`, `editableProperties`).

- **A value changes:** each element that shows it gets a `properties`
  change with that property alone.
- **An element appears:** it arrives whole, and its parent gets its new
  `children`.
- **An element goes away:** its parent gets its new `children` without it.
  There is no removal entry.
- **Elements are reordered:** their parent gets its new `children`, the
  same ids in a new order.
- **A change never adds or removes a property.** A `properties` change
  only updates values the element has. When the set of an element's
  properties would change, the element arrives whole. So merging
  `properties` into what the renderer holds is always right.
- **A value replaces the old value whole.** There are no changes inside a
  property's value or inside a list of children.
- **An element that enters the tree arrives whole**, even if it was sent
  before, so a renderer may drop any element the root no longer reaches.

Where the core breaks these today, the renderer shows a wrong value
without knowing:

- **ADR 0120's A5 is not implemented.** The view remembers every element it
  has sent, so an element that comes back is not always sent whole. Keep
  elements the root no longer reaches until it is.

## Actions

A renderer changes the document only by asking, and every ask is one
synchronous call whose result carries what changed. The core runs no
timers and pushes nothing: a renderer never sees a change it did not ask
for, apart from the host's calls (flags, locale, time), whose results the
host passes on in the same way.

- **Property requests.** A renderer asks for a property's new value
  (`PropertyRequest`): a point's coordinates, an input's value. It may ask
  only for what the element's `editableProperties` list, whole or by item.
  That is also what may be dragged: there are no `draggable` properties.
- **Verbs.** `submit`, `trigger`, `revealSolution` and
  `grantSolutionView`, by the element's id.
- **A refused request is not an error.** It is in the update's
  `refusedRequests` with its reason, and the tree shows where the value
  landed: a point dragged against a constraint is sent where the
  constraint put it. Draw the tree, never the value asked for.
- **A call that fails** has `ok: false` and a `failure` (a code and a
  message): a bug of the core, shown to the reader as the document
  failing, never as a value.

**Transient and committed.** Some actions say where something is, not
how far it moved: a drag's `move`, `moveLine`, `moveCircle`,
`movePolygon`, a graph's `changeBoundingBox`, a slider's `changeValue`.
Any one of these makes an earlier one for the same element and the same
parts pointless, so the worker drops an earlier one that has not run yet
(`ABSOLUTE_ACTIONS` in `doenetml-worker/src/cells/session.ts`). Every other
action is committed: it runs, in order, and is never dropped. An input
sends what is typed as it is typed (`updateImmediateValue`, which changes
only the input's `immediateValue`) and commits it on Enter or blur
(`updateValue`, which changes its `value` and everything bound to it).

### The renderer actions

The actions the prototype's renderers send, by the element's `type`, until
they make property requests. Their arguments are not listed: each
resolver reads its own (many through a shared wrapper such as `draggable`),
and no declaration names them that a generator could read without guessing.
They become typed with the step that replaces them, since a property
request's value is the property's own type. An action not in this table is refused: a
`notAllowedNow` refused request with the code `cells-action-unknown`, told
at its element. One for an id the document does not have (a rebuild
removed the element) is refused the same way with
`cells-action-no-element`. With no element to tell it after, the
prototype shows nothing for it.

A `…Clicked` or `…Focused` action takes `gestureId`, a number, where a
pointer sent it: the time of its event, the same for every object under the
pointer, so that what waits on several of them is pressed once (#3346). One
from a key has none.

<!-- BEGIN GENERATED: renderer-actions -->

| Element `type`            | Actions                                                                                                                                                                                             |
| ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `_fractionInputComponent` | `focusChanged`, `updateRawValue`, `updateValue`                                                                                                                                                     |
| `_matrixComponentInput`   | `focusChanged`, `updateRawValue`, `updateValue`                                                                                                                                                     |
| `_pretzelResponse`        | `updateImmediateValue`, `updateValue`                                                                                                                                                               |
| `animateFromSequence`     | `advanceAnimation`, `startAnimation`, `stopAnimation`, `toggleAnimation`                                                                                                                            |
| `answer`                  | `submitAnswer`                                                                                                                                                                                      |
| `aside`                   | `closeSection`, `revealSection`                                                                                                                                                                     |
| `bestFitLine`             | `lineClicked`, `lineFocused`, `moveLine`                                                                                                                                                            |
| `booleanInput`            | `focusChanged`, `updateBoolean`                                                                                                                                                                     |
| `callAction`              | `callAction`                                                                                                                                                                                        |
| `cardSort`                | `clearMatches`, `setMatch`, `setMatchWith`, `submitAnswer`                                                                                                                                          |
| `choiceInput`             | `focusChanged`, `updateSelectedIndices`                                                                                                                                                             |
| `circle`                  | `changeRadius`, `circleClicked`, `circleFocused`, `moveCircle`                                                                                                                                      |
| `clampFunction`           | `curveClicked`, `curveFocused`                                                                                                                                                                      |
| `cobwebPolyline`          | `movePolyline`                                                                                                                                                                                      |
| `codeEditor`              | `updateImmediateValue`, `updateValue`                                                                                                                                                               |
| `curve`                   | `changeVectorControlDirection`, `curveClicked`, `curveFocused`, `moveControlVector`, `moveThroughPoint`                                                                                             |
| `derivative`              | `curveClicked`, `curveFocused`                                                                                                                                                                      |
| `div`                     | `submitAllAnswers`                                                                                                                                                                                  |
| `document`                | `submitAllAnswers`                                                                                                                                                                                  |
| `endpoint`                | `move`, `pointClicked`, `pointFocused`, `switchPoint`                                                                                                                                               |
| `equilibriumCurve`        | `changeVectorControlDirection`, `curveClicked`, `curveFocused`, `moveControlVector`, `moveThroughPoint`, `switchCurve`                                                                              |
| `equilibriumLine`         | `lineClicked`, `lineFocused`, `moveLine`, `switchLine`                                                                                                                                              |
| `equilibriumPoint`        | `move`, `pointClicked`, `pointFocused`, `switchPoint`                                                                                                                                               |
| `function`                | `curveClicked`, `curveFocused`                                                                                                                                                                      |
| `givenAnswer`             | `closeSolution`, `revealSolution`                                                                                                                                                                   |
| `graph`                   | `changeBoundingBox`                                                                                                                                                                                 |
| `hint`                    | `closeHint`, `revealHint`, `toggle`                                                                                                                                                                 |
| `image`                   | `imageClicked`, `imageFocused`                                                                                                                                                                      |
| `label`                   | `labelClicked`, `labelFocused`                                                                                                                                                                      |
| `li`                      | `submitAllAnswers`                                                                                                                                                                                  |
| `line`                    | `lineClicked`, `lineFocused`, `moveLine`                                                                                                                                                            |
| `lineSegment`             | `lineSegmentClicked`, `lineSegmentFocused`, `moveLineSegment`, `moveLineSegmentSinglePoint`                                                                                                         |
| `matching`                | `clearMatches`, `setMatch`, `submitAnswer`                                                                                                                                                          |
| `math`                    | `mathClicked`, `mathFocused`                                                                                                                                                                        |
| `mathInput`               | `focusChanged`, `updateRawValue`, `updateValue`                                                                                                                                                     |
| `matrixInput`             | `updateNumColumns`, `updateNumRows`                                                                                                                                                                 |
| `number`                  | `numberClicked`, `numberFocused`                                                                                                                                                                    |
| `numberInput`             | `updateValue`                                                                                                                                                                                       |
| `ol`                      | `submitAllAnswers`                                                                                                                                                                                  |
| `orbitalDiagramInput`     | `addBox`, `addDownArrow`, `addRow`, `addUpArrow`, `removeArrow`, `removeBox`, `removeRow`, `selectBox`, `selectRow`, `updateRowText`                                                                |
| `p`                       | `submitAllAnswers`                                                                                                                                                                                  |
| `paginator`               | `setPage`                                                                                                                                                                                           |
| `paginatorControls`       | `setPage`                                                                                                                                                                                           |
| `parabola`                | `curveClicked`, `curveFocused`                                                                                                                                                                      |
| `parsons`                 | `updateArrangement`                                                                                                                                                                                 |
| `piecewiseFunction`       | `curveClicked`, `curveFocused`                                                                                                                                                                      |
| `point`                   | `move`, `movePoint`, `pointClicked`, `pointFocused`                                                                                                                                                 |
| `polygon`                 | `movePolygon`, `movePolygonCenter`, `polygonClicked`, `polygonFocused`, `reflectPolygon`                                                                                                            |
| `polyline`                | `movePolyline`, `polylineClicked`, `polylineFocused`, `reflectPolyline`                                                                                                                             |
| `pretzel`                 | `submitAnswer`                                                                                                                                                                                      |
| `proof`                   | `closeSection`, `revealSection`                                                                                                                                                                     |
| `ray`                     | `moveRay`, `rayClicked`, `rayFocused`                                                                                                                                                               |
| `rectangle`               | `changeHeight`, `changeWidth`, `movePolygon`, `movePolygonCenter`, `moveRectangleCenter`, `polygonClicked`, `polygonFocused`                                                                        |
| `regularPolygon`          | `changeRadius`, `movePolygon`, `movePolygonCenter`, `polygonClicked`, `polygonFocused`                                                                                                              |
| `section`                 | `closeSection`, `revealSection`, `submitAllAnswers`                                                                                                                                                 |
| `slider`                  | `changeValue`                                                                                                                                                                                       |
| `solution`                | `closeSolution`, `revealSolution`                                                                                                                                                                   |
| `span`                    | `submitAllAnswers`                                                                                                                                                                                  |
| `spreadsheet`             | `onChange`                                                                                                                                                                                          |
| `subsetOfRealsInput`      | `addPoint`, `clear`, `deletePoint`, `movePoint`, `setToR`, `toggleInterval`, `togglePoint`                                                                                                          |
| `text`                    | `textClicked`, `textFocused`                                                                                                                                                                        |
| `textInput`               | `focusChanged`, `updateImmediateValue`, `updateValue`                                                                                                                                               |
| `triangle`                | `movePolygon`, `movePolygonCenter`, `moveTriangleCenter`, `polygonClicked`, `polygonFocused`, `reflectPolygon`                                                                                      |
| `triggerSet`              | `triggerActions`                                                                                                                                                                                    |
| `ul`                      | `submitAllAnswers`                                                                                                                                                                                  |
| `updateValue`             | `updateValue`                                                                                                                                                                                       |
| `vector`                  | `moveVector`, `moveVectorSinglePoint`, `vectorClicked`, `vectorFocused`                                                                                                                             |
| `video`                   | `pauseVideo`, `playVideo`, `recordVideoCompleted`, `recordVideoPaused`, `recordVideoReady`, `recordVideoSkipped`, `recordVideoSourceChanged`, `recordVideoStarted`, `recordVideoWatched`, `setTime` |
| `wrapFunctionPeriodic`    | `curveClicked`, `curveFocused`                                                                                                                                                                      |

On any element with an anchor (`anchorX`, `anchorY`): `moveButton`, `moveImage`, `moveInput`, `moveLabel`, `moveMath`, `moveNumber`, `moveText`, each with the anchor's new `x` and `y`. On any element: `recordVisibilityChange`, which changes nothing.

<!-- END GENERATED: renderer-actions -->

### The request types

<!-- BEGIN GENERATED: request-types -->

```ts
/**
 * A change a consumer asks for: a new value of a public property, in the
 * encoding `readProperties` returns it in. A math may also be given as
 * `{ "latex": "..." }`, the LaTeX a math input's editor holds, read as the
 * input reads it from its editor (with its options; LaTeX that does not
 * parse is the blank). On a `<mathInput>`'s `value` it is typed and
 * entered, as Enter enters it (#3597); on the `immediateValue` of one
 * bound to a number, which has no edit, it changes nothing.
 */
export interface PropertyRequest {
    /**
     * The component.
     */
    component: ComponentIdx;
    /**
     * The property.
     */
    property: string;
    /**
     * One item of a list property, from 1 (`vertices` item 2): the change
     * writes that item alone. Absent, it writes the whole value.
     */
    index?: number;
    /**
     * Its new value.
     */
    value: unknown;
}

/**
 * What a call refused (step D): a requested change, or an action its
 * target doesn't allow now, or a change whose rebuild asked for more than
 * the core builds. Said once, in the update of the call that asked.
 */
export interface RefusedRequest {
    /**
     * The component: the request's, the action's, or the input whose
     * change was refused.
     */
    component: ComponentIdx;
    /**
     * The property a request named; absent for an action's refusal.
     */
    property?: string;
    /**
     * The item of a list property the change named, from 1.
     */
    index?: number;
    /**
     * Why.
     */
    reason: RefusalReason;
    /**
     * The stable name of the situation, as a diagnostic's (`doenet-w0223`,
     * `cells-action-refused`, `cells-too-large`), where a message goes
     * with the refusal.
     */
    code?: string;
    /**
     * That message, an English sentence, for a renderer to show at the
     * component for as long as it likes.
     */
    message?: string;
    /**
     * Where in the source the component was written.
     */
    position?: Position;
}

/**
 * Why a call refused what it was asked.
 */
export type RefusalReason =
    | "notEditable"
    | "fixed"
    | "fixLocation"
    | "readOnly"
    | "invalidValue"
    | "changedNothing"
    | "notAllowedNow"
    | "tooLarge";
```

<!-- END GENERATED: request-types -->

## What goes to the host, not the renderer

A call's `Update` carries more than the tree's changes. The rest is the
host's: `credit` and `nextWakeAt` (in every update: the document's credit,
and when to call `setTime` next, or null), `answers` (each answer whose
credit or submissions changed), `snapshotChanged` (when to save),
`questions` (a solution that needs the host's permission, always a list),
`diagnostics` (only from a call that compiled the document: the load, a
change of source; a run never makes one), and `unresolvedExternals`. A
renderer doesn't read them to draw. A viewer that is also the host (the
prototype's `DoenetViewer`) routes them to its host callbacks.

`refusedRequests`, always a list, is both the host's and the renderer's.
A refusal that comes with a `message` (an Enter that changed nothing,
`changedNothing`, `doenet-w0223`; an action not allowed now,
`notAllowedNow`; a change whose rebuild would be too large, `tooLarge`,
`cells-too-large`) is told to the reader at its `component`, for a
moment, as a note, never as an error box or a diagnostic. It is in that
one update and kept nowhere: nothing about it is in the tree or in the
diagnostics, before or after. The prototype receives them with its
renderer action's response (the cells worker's `refusedRequests`) and
shows each after its element for a few seconds, announced as a status
(`refusal-note.tsx`); one in a graph is shown after the graph.

## What a renderer may assume, and must refuse

A renderer may assume:

- every id in a list of children, or in a property that names an element,
  is in `elements`;
- the properties of a declared type are the ones its declaration lists,
  with the types it gives;
- a change never adds or removes a property;
- the tree is the one the flags allow: nothing withheld is there to hide.

A renderer must refuse, loudly:

- **an element whose `type` it has no renderer for:** show an error in its
  place naming the type, and never draw nothing or guess;
- **an id it was never sent:** a bug of the core or the conversion; fail,
  and never draw a blank;
- **a property its type does not declare, or one of the wrong kind:**
  report it rather than coerce it.

A silent wrong value is worse than a refusal: a reader who sees an error
knows something is wrong, but a wrong drawing is believed.
