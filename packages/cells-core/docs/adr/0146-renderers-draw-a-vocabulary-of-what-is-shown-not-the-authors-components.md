# Renderers draw a vocabulary of what is shown, not the author's components

Status: proposed 2026-12-28. Nothing is implemented yet. Three of its
choices are the maintainer's, made 2026-12-28 in the core-API discussion:
an element type describes meaning, not pixels; specialized widgets stay
types of their own; a renderer does not see the author's component type.
The rest is proposed for the maintainer's decision. It refines ADR 0120's
Decision 3 ("the schema describes props by type and by context") and its
2026-12-28 amendment, and supersedes ADR 0020's decision that a
component's props are "whatever its prototype component renderer
declares". The evidence is
[`docs/renderer-vocabulary-inventory.md`](../renderer-vocabulary-inventory.md).

## Context

The core API sends a tree of elements (ADR 0120, Decision 3, as amended).
Today an element's type is, in most cases, the author's component tag, and
its properties are whatever the type's contract in the core's view
(`crates/cells-core/src/view`) puts in a map, typed in the API as
`Record<string, unknown>`. The inventory ran 8,492 documents (the
principle and tag cases, the docs-site examples and the benchmark corpus)
through the view and found:

- **One rendering under many names.** 225 component tags are sent as 164
  element types. 51 combinations of tag and context send exactly
  `{latex, renderMode}` under 38 names (`abs`, `ceil`, `mean`, `gcd`,
  `derivative`, ...): all of them are math in text. 17 send `{value}`
  under 15 names: all of them are booleans. The prototype's renderer
  registry maps about 257 tag names onto about 90 renderers, 51 of them
  onto `M`, and every other renderer (PreTeXt, print, a screen reader, a
  native viewer) would have to repeat that table.
- **The type does not decide the properties.** 44 tags are sent
  differently in a graph and out of one, and some differ outside graphs:
  a `<number>` is `number` with `{text}` in 2,507 documents and `math`
  with `{latex}` in 105.
- **Properties for one renderer, not for what is shown.** A
  `componentType` property on 13 types; switches of today's React
  renderer (`forceFullCheckWorkButton`, `typesetByParent`,
  `rawRendererValue`, `renderMode`, `containerTag`); every geometric value
  twice, as math and as a `numerical…` number; curves sent only as
  samples; `labelHasLatex` telling how to read a label string; a resolved
  style of about 40 fields on every element that draws in color.
- **No contract a consumer can read.** Nothing declares which properties
  an element of a type has, or their types. The prototype types its
  renderers with the old Rust core's generated types, and nothing ties
  those to what the cells view sends.

The JavaScript core had the idea already: each component class declares a
`rendererType`, and its 307 component types draw with about 112
renderers. It was a convenience of that core, not a contract of an API.

## Decision

### 1. An element's type is a type of the rendering vocabulary

The API defines a closed list of element types, each naming what is
shown: `math`, `paragraph`, `point`, `curve`, `mathInput`, `disclosure`.
The core maps every component onto them; no element is sent under an
author's tag. Many components map onto one type (every math-valued
component in text is a `math`), and one component may map onto different
types in different places (a `<point>` in text is a `math`; in a graph,
a `point`). An element's type alone decides its properties.

### 2. Meaning, not pixels

A type carries what the thing is, so that every renderer has what it
needs, not what one renderer happens to read. The test for a property:
would a visual renderer, PreTeXt and print, and a screen reader each have
what they need from it?

- A `curve` carries its definition (a function of `x`, a parametric
  curve, a Bézier curve: its formula as math, its domain), with samples as
  a convenience, not samples alone.
- A geometric value is in graph coordinates, which are meaning. It is
  sent once, as numbers named plainly (`center`, `radius`, `vertices`),
  with its math where the value is symbolic, not twice under a
  `numerical…` name.
- Inline meaning is named for its meaning: `emphasis`, `strong`, `code`,
  `quote`, never `italic` or `bold`.
- How today's viewer draws something is not a property: the size of a
  check-work button, which renderer typesets a math, which HTML tag holds
  a section.

### 3. Specialized widgets are types of their own

Where an interaction is unique (a matching, a Parsons problem, a pretzel,
a spreadsheet, an orbital diagram, a number line input), the widget is one
type. The vocabulary is open to new types; it does not grow a type because
the author's language grew a component.

### 4. A renderer does not see the author's component type

No element carries its component's tag or a `componentType` property.
What a renderer might have wanted it for has a home of its own: a link and
a test find an element by its `anchor`; an editor goes to the source by
`sourcePosition` (ADR 0120 amendment, A7); context help and other host
tools read a component's type on the host's side (`getChildren` returns
it). A renderer that wants to draw two things differently needs them to be
two types, or a property that says how they differ in meaning.

### 5. The types are declared, and generated

Each type's properties are a Rust struct with serde, generated into
TypeScript with `tsify-next` like the rest of the API, and an element is a
union discriminated by its type:

```ts
type Element = MathElement | ParagraphElement | PointElement | CurveElement | ... | ErrorElement;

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
    writableProperties: Record<string, WritableProperty>;
    children: Child[];
}
```

The view's contract for each type returns its struct, so a renamed or
dropped property fails to compile in the core and in every TypeScript
consumer. A JSON Schema is generated from the same structs, for consumers
not in TypeScript and for the docs. With a type's properties fixed by its
struct, ADR 0120 amendment A9 (a change never adds or removes a property)
holds by construction; a value that may be withheld (credit, when
`showCorrectness` is false) is an optional field, and its withholding
sends the element whole.

### 6. Shared parts, defined once

What many types share is one type in the API, not a set of loose
properties repeated per contract:

- **`MathValue`**: `{ latex: string; text: string; number?: number }`. The
  LaTeX to typeset, the engine's text for a text-only or spoken renderer,
  and the number when the value is one. It replaces `latex`,
  `renderMode`, the `{ "math_object": ... }` encoding of the old Rust
  core, and the `numerical…` duplicates.
- **A label is an element.** An object's label is `label?: ComponentIdx`,
  a `label` element whose children are its content (text, math, both),
  with a `labelPosition` where the type has one. It replaces `label`
  strings, `labelHasLatex`, `hasLatex` and `labelForGraph`.
- **Styles are referenced, not repeated.** The tree carries the
  document's styles once, `styles: Record<StyleId, Style>`, each a
  resolved style of ADR 0126's tables with its dark-mode values beside its
  light ones; an element carries `style: StyleId`. A change of a reader's
  style overrides changes `styles`, not every element. It replaces
  `selectedStyle` and the `…DarkMode` and `…Word` properties; the
  renderer chooses light or dark.
- **What may move is what may be written.** `draggable`, `movable`,
  `verticesDraggable`, `endpointsDraggable` and the like leave the
  properties: ADR 0120 amendment A8's `writableProperties` says what a
  consumer may write, whole and by item.
- **Placement in a graph.** A value or label placed in a graph has
  `anchor: number[]` and `positionFromAnchor`, one shape for every type
  that has them.
- **Common to many:** `disabled` (an input or control that may not be
  used now), `shortDescription` (its accessible name, where the author
  gave one).

### 7. Requests use the vocabulary's names

A property a consumer may write is named as the element's property, and
`writableProperties` names those (ADR 0120 amendment, A8). The core maps a
request onto the component's own public properties. So a renderer speaks
one vocabulary for what it reads and what it writes; the author's
property names are for hosts and graders (`readProperties`,
`keyOf`), not renderers.

### 8. An unknown type draws its children

A renderer that meets a type it does not know (from a newer core) draws
the element's children, so text and math inside a new container still
show. Each type puts in its children whatever of its content is text or
other elements, not only in properties, where that is its meaning.

### 9. The vocabulary

The types, from the inventory's draft, with its merges. The names are
proposed; each type's struct is written in the migration.

| Family | Types |
| --- | --- |
| Values in text | `math`, `text`, `boolean` |
| Document structure | `document`, `section`, `paragraph`, `block`, `title`, `caption`, `description`, `figure`, `footnote`, `blockQuote`, `preformatted`, `rule`, `lineBreak` |
| Inline meaning | `inline`, `emphasis`, `strong`, `code`, `quote`, `inserted`, `deleted`, `link` |
| Lists and layout | `list`, `listItem`, `table`, `tableRow`, `tableCell`, `sideBySide` |
| Revealable | `disclosure` (hint, solution, given answer), `feedbackBox` |
| Graph | `graph`, `point`, `line`, `segment`, `ray`, `vector`, `circle`, `polygon`, `polyline`, `curve`, `region`, `angleMark`, `field`, `cobweb`, `pegboard`, `legend`, `label` |
| Inputs and controls | `textInput`, `mathInput`, `toggle`, `choiceInput`, `choice`, `slider`, `matrixInput`, `fractionInput`, `numberLineInput`, `codeEditor`, `button`, `answer`, `animationControl`, `paginator` |
| Media | `image`, `video`, `chart` |
| Specialized widgets | `matching`, `matchingItem`, `parsons`, `pretzel`, `spreadsheet`, `orbitalDiagram`, `orbitalDiagramInput` |

That is 73 types, from the inventory's 78 after its merges. The inventory's merges: an image in a graph is an
`image` with a placement; a value placed in a graph is its value type
(`math`, `text`) with a placement, and a label in a graph a `label`; a
`<table>` with a title is a `figure` holding a `table`; a stack is a
`sideBySide` of one column; a paginator's controls are part of the
`paginator`. Characters the core sends as elements today (`nbsp`,
`mdash`, `ndash`, the quote marks) are text.

Two examples of meaning over today's shape:

- **`answer`** carries its submission state (`creditAchieved` where the
  flags show it, `justSubmitted`, `numSubmissions`, `numAttemptsLeft`),
  whether it shows a check-work control, and the element that control is
  drawn with (`checkWorkWith?: ComponentIdx`, an input that answers it),
  not `forceFullCheckWorkButton`, `forceSmallCheckWorkButton`,
  `delegateCheckWork` and `delegateCheckWorkToInput`.
- **`section`** carries its kind (`divisionType`: section, problem,
  exercise, theorem, ...), its number, its title (an element) and whether
  it is collapsible and open, not the HTML tag that holds it
  (`containerTag`) or how its first child aligns in a list item.

## Considered options

- **Keep the author's tags, and type each component's properties.** One
  struct per component type: about 225 structs, most of them identical
  (38 for math in text alone), with the context split inside each, and
  every renderer still mapping hundreds of tags. Rejected: it types the
  problem instead of removing it.
- **A low-level drawing vocabulary** (`path`, `textRun`, `box`). Small and
  closed, but it throws away what the thing is: a screen reader cannot say
  "the graph of f(x) = x²" from a path, and PreTeXt cannot emit PreFigure
  from one. Rejected by Decision 2.
- **Send the component type beside the vocabulary type**, for renderers
  that want it. Rejected by Decision 4: a renderer that branches on the
  author's component ties itself to the author's language again, which is
  what the vocabulary removes.

## Consequences

- A renderer suite implements 73 types, not hundreds of tags, and a new
  author component that draws as an existing type needs no renderer.
- Other renderers become practical: PreTeXt and print, a screen reader, a
  text-only viewer and a native viewer each implement a closed,
  documented list.
- The context problem disappears: what a renderer draws follows from the
  type alone.
- The contracts are rewritten: every contract returns a struct of its
  type, and every prototype renderer reads it. The work is large but
  mechanical, family by family.
- Choosing a type for each component is a decision the core makes, in one
  place, instead of every renderer's registry.
- A renderer can no longer special-case a component. Where one does today,
  the difference becomes a type or a property of meaning, which is the
  point.

## Migration

After ADR 0120's amendment step 1 (the rename), since both rewrite the same
contracts and renderers. Each step is a PR and leaves the prototype
working.

1. **The shared parts and the tree's styles.** `MathValue`, `StyleId` and
   `Style` with the tree's `styles`, labels as elements, placement, in
   `api.rs`, with their TypeScript and JSON Schema generated.
2. **One family at a time.** For each family of Decision 9 (values, then
   structure, inline, lists, revealable, graph, inputs, media, widgets):
   declare its types' structs, make the view's contracts map components
   onto them and return the structs, and move the prototype's renderers
   for the family onto them in the same PR. The leaks the inventory lists
   go with their family: `componentType`, the renderer switches, the
   `numerical…` duplicates, `labelHasLatex`, `selectedStyle`.
3. **The prototype's registry.** With every family moved, the prototype
   maps the vocabulary's 73 types to renderers, and its table of author
   tags is removed.
4. **Characters and gaps.** The characters sent as elements become text;
   the inventory's gaps (a `<clampFunction>` in text sent with no
   properties, a `mathValue` in a graph sent with no position) are fixed
   or recorded.
5. **The inventory as a check.** The inventory's run becomes a test: every
   element the corpus sends is of a vocabulary type and matches its
   struct.

## Open questions

1. **The list and the names** in Decision 9: which merges hold (whether
   `segment` and `ray` stay apart from `line`), and the names themselves.
2. **`MathValue`'s `text`**: the engine's text form, or a spoken form for
   screen readers, or both.
3. **Booleans**: sent as a value the renderer words, or with the
   document's words for `true` and `false` (the document's language is the
   core's, ADR 0001's amendment).
4. **Styles**: a resolved style per `StyleId` (proposed), or the style
   tables of ADR 0126 sent as they are, with the renderer resolving a
   style number.
5. **List-item layout** (`listItemInlineAlignment`,
   `renderInlineForListItem`): whether "this block leads a list item" is a
   property of meaning the core decides, or the renderer's own layout.
