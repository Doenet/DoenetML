# Renderers draw a vocabulary of what is shown, not the author's components

Status: accepted 2026-12-28 for implementation. Nothing is implemented
yet. Every decision is the maintainer's, made 2026-12-28 in the core-API
discussion: the three principles (an element type describes meaning, not
pixels; specialized widgets stay types of their own; a renderer does not
see the author's component type), Decisions 5 to 7 as drafted, and
Decisions 8 to 13 as each was settled. Decision 10 is superseded by
"Decision 10, revised", accepted 2026-12-29: styles are the renderer's,
and the core sends what the document says. It refines ADR 0120's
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
    style: ElementStyle; // { number, table, overrides? }: Decision 10, revised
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
```

The view's contract for each type returns its struct, so a renamed or
dropped property fails to compile in the core and in every TypeScript
consumer. A JSON Schema is generated from the same structs, for consumers
not in TypeScript and for the docs. With a type's properties fixed by its
struct, ADR 0120 amendment A9 (a change never adds or removes a property)
holds by construction: an optional field that appears or disappears
sends the element whole.

**Which fields are optional** (decided by the maintainer, 2026-12-28). In
the inventory, 310 of the 1,390 (type, property) pairs were sent on only
some elements of their type: an attribute the author did not write sent
as nothing (`fixed`, `layer`, `labelTextStyle`), a thing that is not there
(`labelElementId`), what applies only in some places (a section's
`submitLabel`, `numSubmissions` and `justSubmitted`, sent only where it
has check work), and what the flags withhold (`creditAchieved`). A
renderer had to guess what a missing property meant. In the structs:

1. **A field is required unless its struct marks it optional.** A
   required field is always present with a value: where the author wrote
   nothing, the core sends the default (`layer: 0`), never nothing.
2. **A field is optional only where its absence means something**, and
   the struct says which of two meanings it has:
   - **nothing is there**: `label?` (no label), `number?` (the math is not
     a number), `checkWorkWith?` (no input answers for it);
   - **withheld by the flags**: credit when `showCorrectness` is false.
3. **Fields that are there or not together are one optional object**, not
   several optional fields: a section's check work is
   `checkWork?: { submitLabel, numSubmissions, justSubmitted, ... }`, and
   its absence says the section has no check work.
4. **No field is absent for "use your own default".** A renderer keeps no
   defaults of the core's.

So a `?` in the generated TypeScript always means "may truly not be
there", and a missing value is never a guess.

### 6. Shared parts, defined once

What many types share is one type in the API, not a set of loose
properties repeated per contract:

- **`MathValue`**: `{ latex: string; number?: number }` (Decision 12).
- **`BooleanValue`**: `{ value: boolean | null; text: string }`
  (Decision 11).
- **A label is an element.** An object's label is `label?: ComponentIdx`,
  a `label` element whose children are its content (text, math, both),
  with a `labelPosition` where the type has one. It replaces `label`
  strings, `labelHasLatex`, `hasLatex` and `labelForGraph`.
- **Styles are referenced, not repeated** (Decision 10).
- **What may move is what may be written.** `draggable`, `movable`,
  `verticesDraggable`, `endpointsDraggable` and the like leave the
  properties: ADR 0120 amendment A8's `editableProperties` says what a
  consumer may write, whole and by item.
- **Placement in a graph.** A value or label placed in a graph has
  `anchor: number[]` and `positionFromAnchor`, one shape for every type
  that has them.
- **Common to many:** `disabled` (an input or control that may not be
  used now), `shortDescription` (its accessible name, where the author
  gave one).

### 7. Requests use the vocabulary's names

A property a consumer may write is named as the element's property, and
`editableProperties` names those (ADR 0120 amendment, A8). The core maps a
request onto the component's own public properties. So a renderer speaks
one vocabulary for what it reads and what it writes; the author's
property names are for hosts and graders (`readProperties`,
`keyOf`), not renderers.

Decided by the maintainer, 2026-12-28:

1. **Which properties are editable is checked in the core, not typed
   per type.** Whether a property may be written now is the core's answer
   (the document's wiring, the author's `draggable`, `fixed` and the like,
   the read-only flag), so a type that names the properties its type may
   ever write would sit beside a run-time answer that decides everything.
   `editableProperties` stays keyed by property name. What is checked is
   that the core never offers a property a renderer cannot name: every key
   of an element's `editableProperties` is a property of the element's
   type (Migration, step 5).
2. **Typed request values are decided with the input and graph families.**
   A request's `value` is `unknown` today, in the encoding
   `readProperties` returns, so a renderer that sends a number where the
   core expects `{ latex }` finds out only from a refusal. A request typed
   by element type and property (`value: number[]` for a point's
   `coordinates`) would catch that when the renderer is built, and falls
   out of the same structs. Whether to type requests so, and how, is
   settled when the input and graph families are written (Migration, step
   2), where the editable properties are.

### 8. A renderer and its core are the same release, so every type is known

Decided by the maintainer, 2026-12-28: renderers and the core are never
run at different versions; they ship and are deployed together.

1. **The list of types is closed for a release.** A renderer suite handles
   every type of the release it is built with. There is no fallback for a
   type a renderer does not know, because one never arrives: a core that
   adds a type ships with the renderers that draw it.
2. **The compiler checks it.** The element union is generated from the
   core's types (Decision 5), so a renderer that switches on `type` is
   checked to be exhaustive (TypeScript's `never` in the default branch),
   and a type added in the core fails the renderer's build until it is
   drawn. The prototype's registry is typed as a record over every type,
   with the same effect.
3. **An unknown type at run time is a bug.** If one reaches a renderer
   (a build mixing releases by mistake), it shows an error in that
   element's place, naming the type, and draws nothing of it: it does not
   guess. A consumer that wants to check can compare `core.release` (ADR
   0120 amendment, A13) with the release it was built for.
4. **Renderers outside the viewer follow the same rule.** PreTeXt and
   print, a screen reader view or a native viewer are built against a
   release's generated types and shipped with that release's core.

### 9. The vocabulary

The rules for merging and naming are decided by the maintainer,
2026-12-28. The list is provisional: each family's migration settles its
own types under the rules and updates the table (see "When the list is
settled" below).

**When two things are one type.** Two things are one type when they carry
the same properties and every difference between them is a value of one
(a `kind`, an `extent`) that a renderer may show. They are two types when
they carry different properties, or when a renderer has to lay them out
differently in kind, not in a detail. How a thing looks is never a reason
for a type of its own; a difference in what it is may be. Applied to the
cases the inventory left open:

- **`line`, `segment` and `ray` are one type, `line`**, with
  `extent: "line" | "ray" | "segment"`: each is two points and which ends
  go on. (The prototype already draws a ray as a JSXGraph line with
  `straightFirst: false`.)
- **`vector` stays its own**: its head and tail move apart from each
  other, and its value is a displacement, a math value.
- **`polygon` and `polyline` stay apart**: a polygon is closed and has an
  inside (it is filled, and is a region), which is a difference in what it
  is, not a flag.
- **`cobweb` stays its own**, a specialized widget (Decision 3): it
  carries its curve and labels its steps.
- **`curve` stays apart from `polyline`**: it carries its definition and
  domain (Decision 2), not vertices.
- **A checkbox and a toggle button are one type, `toggle`.** Whether it
  shows as a button is a property: the author asked for it, so it is
  meaning, but it is not a different thing.

**How a type is named.** A type is named for what a reader sees or does,
as an English noun in camel case. Where the author's tag already says
that (`point`, `circle`, `slider`, `answer`, `paragraph`), the type keeps
it; where the tag is DoenetML's own jargon (`subsetOfRealsInput`,
`callAction`, `cobwebPolyline`), the type is named for its meaning
(`numberLineInput`, `button`, `cobweb`). A name says what the thing is,
never how one renderer draws it (`emphasis`, not `italic`; `disclosure`,
not `collapsible`). The draft names still to be checked under this rule
include `inline` and `block` (containers that only hold their children),
`disclosure`, `feedbackBox`, `numberLineInput`, `animationControl`,
`matchingItem`, `angleMark`, `field` and `pegboard`.

The provisional list:

| Family | Types |
| --- | --- |
| Values in text | `math`, `text`, `boolean` |
| Document structure | `document`, `section`, `paragraph`, `block`, `title`, `caption`, `description`, `figure`, `footnote`, `blockQuote`, `preformatted`, `rule`, `lineBreak` |
| Inline meaning | `inline`, `emphasis`, `strong`, `code`, `quote`, `inserted`, `deleted`, `link` |
| Lists and layout | `list`, `listItem`, `table`, `tableRow`, `tableCell`, `sideBySide` |
| Revealable | `disclosure` (hint, solution, given answer), `feedbackBox` |
| Graph | `graph`, `point`, `line`, `vector`, `circle`, `polygon`, `polyline`, `curve`, `region`, `angleMark`, `field`, `cobweb`, `pegboard`, `legend`, `label` |
| Inputs and controls | `textInput`, `mathInput`, `toggle`, `choiceInput`, `choice`, `slider`, `matrixInput`, `fractionInput`, `numberLineInput`, `codeEditor`, `button`, `answer`, `animationControl`, `paginator` |
| Media | `image`, `video`, `chart` |
| Specialized widgets | `matching`, `matchingItem`, `parsons`, `pretzel`, `spreadsheet`, `orbitalDiagram`, `orbitalDiagramInput` |

That is 71 types: the inventory's 78 after its merges and the merge of
`segment` and `ray` into `line`. The inventory's merges: an image in a graph is an
`image` with a placement; a value placed in a graph is its value type
(`math`, `text`) with a placement, and a label in a graph a `label`; a
`<table>` with a title is a `figure` holding a `table`; a stack is a
`sideBySide` of one column; a paginator's controls are part of the
`paginator`. Characters the core sends as elements today (`nbsp`,
`mdash`, `ndash`, the quote marks) are text.

**When the list is settled.** Writing a family's structs is what shows
which merges hold, so each family's migration PR (Migration, step 2)
settles that family's types under the two rules: its names, its merges,
and a home for each component of the family that has none yet. It
updates this table in the same PR. Those to place include four kinds of
element the inventory could not classify (`block`, `statement`, `option`,
`tagc`) and schema elements the corpus never sent (likely homes:
`xLabel` and `yLabel` as a graph's axis labels, `label` elements;
`regionHalfPlane` a `region`; a graph's `annotations` its `description`;
`definition` and `objectives` kinds of `section`; to check: `pile`,
`series`, `bezierControls`, `controlVectors`, `periodicSet`,
`eigenDecomposition`, `solveEquations`, `match`, `response`). The list is
final when the last family lands.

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

### 10. Styles are resolved by the core, sent once, and referenced by id

*Superseded 2026-12-29 by "Decision 10, revised" below. Kept as the record
of what was decided first; not to be implemented.*

Decided by the maintainer, 2026-12-28.

An element's look has three sources: the style table of its scope (ADR
0084: the defaults or a `<stylePalette>`, with the `<styleDefinition>`s
over it, inherited and changed section by section), its style number (ADR
0126's order, which may be a reference and so change as the document
runs), and the override attributes it or its referents write
(`lineColor`, `markerStyle`, ...). Today the view resolves all three for
every element and sends the result, up to 38 keys, as its
`selectedStyle` (`document/styles.rs`, `selected_style_map`): twenty points
in style 1 send the same style twenty times.

1. **The core resolves a style exactly as it does now**, and keeps one copy
   of each distinct result. The tree carries them once, beside its
   elements:

   ```ts
   interface Tree {
       root: ComponentIdx;
       elements: Record<ComponentIdx, Element>;
       styles: Record<StyleId, Style>;
   }
   ```

   An element that draws in a style carries `style: StyleId`. Two elements
   whose resolved styles are equal share an id; an element whose override
   attributes give it a style of its own gets an entry of its own.
2. **A `StyleId` is an opaque key**, like an element id: it is not the
   style number (the same number names different styles in different
   scopes, and overrides make more), it is stable while its style is in
   the tree, and nothing may be stored by it. A renderer that has to say
   which style something is says its color words, which are meaning.
3. **A `Style` is complete and resolved.** Every key of the table
   (`style/table.rs`): line, marker, fill, text, high-contrast and
   background colors, each with its dark-mode value and the words for both;
   widths, opacities, and line, marker and fill styles with their words.
   Missing words and dark-mode colors are derived by the core (ADR 0084),
   so an entry has every field, typed by a struct like the element types.
   A renderer resolves nothing. Light or dark is the renderer's choice,
   from the reader's setting, between values both in the entry.
4. **A style changes in one place.** `TreeChanges` gains a channel for
   styles:

   ```ts
   interface TreeChanges {
       elements: Record<ComponentIdx, ElementChange>;
       styles?: Record<StyleId, Style>;
   }
   ```

   An entry in `styles` is a style that enters the tree or whose values
   changed; it is sent whole (a style is small, and A9's rule then holds
   for it too). An element moving to another style is a change of its
   `style` property. A changed `<styleDefinition>` value changes one entry,
   not every element drawn in it.
5. **Styles are forgotten as elements are** (ADR 0120 amendment, A5). The
   tree's styles are those its elements name; a style no element in the
   tree names is dropped from it, decided over the whole call, and is sent
   again whole if an element names it later. A consumer applying changes
   keeps every style it was sent and needs no rule of its own: an unnamed
   style is harmless, and a consumer that wants to may drop the entries no
   element names.
6. **Headings draw in the same styles.** A section's title colors
   (`titleColor`, `titleColorDarkMode`, `titleColorWord`) leave its
   properties: the title carries the `style` its colors come from.
7. **A reader's preferences change styles, not elements.** ADR 0084 leaves
   reader style overrides unsupported; if they come, they change entries of
   `styles` (the core resolves them in), and no element is re-sent.

This replaces `selectedStyle` and every `…DarkMode`, `…Word` and title
color property on elements.

### 10, revised. Styles are the renderer's; the core sends what the document says

Status: accepted by the maintainer 2026-12-29 for implementation,
replacing Decision 10. Point 5 and the overriding rule in point 2 were
decided first, the rest with the whole.

**Context.** The maintainer wants styles to be mainly a renderer's
concern: in the future a student switches between themes, and nothing of
that reaches the core. Decision 10 puts the opposite in the core. Today
the core:

1. settles a style table per section at load (ADR 0084): the default
   palette of six styles or a `<stylePalette>`, with the author's
   `<styleDefinition>`s over it;
2. derives what the author leaves out: dark-mode colors (lightened until
   they clear WCAG contrast) and the words for colors, widths and line,
   marker and fill styles;
3. decides which style each component is in (ADR 0126): its style number,
   through references, containers, a type's default, and a 0 that gives
   way;
4. applies the override attributes a component or its referents write
   (`lineColor`, `markerStyle`, ...);
5. resolves all of it into one style per element (`selectedStyle`, or
   Decision 10's styles by id);
6. lets a document read style values as content (`$P.styleNumber`,
   `$P.lineColorWordDarkMode`, `$t.textColor`, `$P.textStyleDescription`,
   `$P.styleDescriptionWithNoun`; about 33 principle cases read one);
7. reports low contrast as diagnostics at load.

Items 3 and 4, and the author's definitions in item 1, are the
document: which elements are drawn alike, and what the author wrote.
The default palette, the derived colors, dark mode, high contrast, and
resolving a style into colors (items 1 in part, 2 and 5) are a theme's.
Item 6 is where the two meet: the core turns `$P.lineColorWord` into the
text "blue" as it computes, so the word is fixed before any renderer knows
the theme, and a theme that draws style 1 in red leaves the text saying
"blue".

**Decision.**

1. **The core sends what the document says, and resolves no colors.**
   An element drawn in a style carries its style as the document gives
   it, beside its properties (not among them: a style is presentation
   chosen through the styles' abstraction, not what the element is, and a
   palette changes no element):

   ```ts
   style: {
       number: number;            // its style number (ADR 0126)
       table: StyleTableId;       // the style table of its scope
       overrides?: StyleSettings; // the override attributes written on it or its referents
   };
   ```

   The tree carries each scope's table once, as the author wrote it:

   ```ts
   interface Tree {
       root: ComponentIdx;
       elements: Record<ComponentIdx, Element>;
       styleTables: Record<StyleTableId, StyleTable>;
   }

   interface StyleTable {
       palette?: string;                                   // a <stylePalette> the author chose
       definitions: Record<number, StyleSettings>;         // each <styleDefinition>, as written
   }
   ```

   `StyleSettings` holds only keys the author wrote: nothing is derived. A
   changed `<styleDefinition>` value changes one table, and no element; a
   style number that changes (a reference) changes the element's `style`.
2. **The renderer owns the theme.** It maps a style number to a style
   from its palette and derives what is missing: dark-mode and
   high-contrast colors, and the words. A theme the student chooses is the
   renderer's palette; switching it is no call. **A reader's theme
   overrides the author's** (decided by the maintainer, 2026-12-29, for
   now, to be revisited): where a reader has chosen a theme, its values
   win over the author's `<stylePalette>`, `<styleDefinition>`s and
   override attributes; with none chosen, the renderer lays the author's
   table and the element's overrides over its default palette. A
   `styleWord` follows what is drawn either way.
3. **A style word shown is an element.** Where a document shows a style
   value (`$P.lineColorWord`, `$P.lineColor`, `$P.textStyleDescription`,
   `$P.styleDescriptionWithNoun`, ...), the tree holds an element, not
   text:

   ```ts
   { type: "styleWord", style: /* as above */, key: "lineColorWord" }
   ```

   The renderer draws it as that key of that style in the theme and mode
   it is drawing in, so the text always says what is drawn. The `…DarkMode`
   keys become the renderer's choice of mode: a `styleWord` names the key
   without its mode. The element carries the style, not only the element
   it came from, so it is drawn right where the styled element is not in
   the tree (hidden, or in another section).
4. **The words are in the document's language, from the renderer.** See
   "Why style words are not like a boolean's" below.
5. **A style value is never computed with** (decided by the maintainer,
   2026-12-29). A style word, color, width or description may be shown,
   but a document that computes with one (compares it, puts it in a
   condition, an answer, a math or a text another component computes
   with) is in error, at load, with a diagnostic at the reference. The
   core never needs a theme, and no credit turns on one. `$P.styleNumber`
   is the document's, not a theme's, and stays a value like any other.
6. **Contrast.** The core can check only what the author wrote (a
   definition's text color against its background) and keeps that as a
   load diagnostic. A theme's contrast is the theme's.

This replaces `selectedStyle`, the resolved `Style` and `styles` of
Decision 10, the `…DarkMode` and `…Word` properties, and the text the
core makes today from a style reference.

**Why style words are not like a boolean's** (Decision 11). A boolean's
word is a value the document computes: `$t.text` is "verdadero" in a
Spanish document, the core makes it from the document's words in the
locale data, and a document may compare it, store it or grade it. It is
the document's content, so it comes from the core, and the renderer prints
it. A style word is a description of what a renderer draws: which color
depends on the theme, which only the renderer knows, and point 5 keeps it
out of every computation. So it never needs to be a value in the core,
and it cannot be one without the core knowing the theme. It comes from the
renderer, with the theme. Its language is still the document's (a
Spanish document says "rojo"), not the reader's interface language: the
renderer reads the document's language from the tree (the `document`
element's language) and words the color in it. So a renderer translates
style words, from its theme's names for its own colors, and does not
translate a boolean's words, which arrive translated.

**With it.**
- The `document` type has a `language` property, which a renderer reads
  to word a `styleWord`.
- An element's `style` is beside its properties, and `ElementChange` has
  `style?` for an element that moves to another style number, table or
  overrides; `TreeChanges` has a `styleTables` channel, each table whole.
  Tables are forgotten with A5's walk, as elements are; until A5 lands an
  unreferenced table is kept, which is harmless.
- To revisit later: point 2's rule (ordinary themes under the author's
  choices and accessibility themes over them, and a way for an author to
  fix a style's colors to match an image), set aside for now.

### 11. A boolean is sent with the document's word for it

Decided by the maintainer, 2026-12-28.

A `<boolean>`, and each of the 12 operators that shows one (`and`, `or`,
`not`, `isNumber`, `matchesPattern`, ...), sends `value` today: `true` or
`false`, or the blank `＿` as a string when the value is missing
(`view/math.rs`, `bool_value`). The prototype prints it as `String(value)`,
in English. The core already has the document's words for true and
false: the host gives them in the locale data (`boolean-true`,
`boolean-false`), and the core uses them wherever a boolean becomes text
(`sym/engine.rs`, `boolean_word`). So in `<document lang="es">` a
boolean's `$t.text` shows "verdadero" (the tag case "a boolean's text is
in the document's language, and its value isn't", `docs/tags/boolean.md`),
while the same boolean shown on its own shows "true"; and a toggle button's
label takes a third set of words, the renderer's own (`tContent`).

1. **A boolean is a `BooleanValue`**, a shared part:

   ```ts
   interface BooleanValue {
       value: boolean | null; // null: missing
       text: string;          // the document's word for it
   }
   ```

   `value` is the meaning: a renderer may draw a mark, set an accessible
   state, or style true and false apart. `text` is the word in the
   document's language, the word the boolean's `text` property gives
   (`$t.text`), and the blank when `value` is null. A `boolean` element's
   properties are `{ value: BooleanValue }`, and every other boolean a type
   shows is one.
2. **One source of words.** A document shows the same word for a boolean
   wherever it is shown, and a renderer needs no words of its own to print
   one. A renderer that draws it otherwise (an icon, a switch) uses
   `value`.
3. **The words are the document's, not the reader's interface.** A
   boolean's words are content, set by the document's language. A
   toggle-button `toggle` (`booleanInput` with `asToggleButton`) labels its
   two states from its `BooleanValue`, and is not worded by the renderer.
   What is the renderer's own interface, such as a check-work button's
   words, stays the renderer's.

This replaces the `value` that is a boolean or the blank's string, and the
renderer's words for a boolean.

### 12. A math value is its LaTeX and its number

Decided by the maintainer, 2026-12-28.

```ts
interface MathValue {
    latex: string;   // the math as the document shows it
    number?: number; // its value, when it is a number
}
```

1. **`latex` is the content.** It is the LaTeX `$m.latex` gives, with the
   document's display settings applied (digits, padding, ...): the core
   decides how the math is written, and every renderer that shows math
   (the viewer, PreTeXt and print, a graph's labels) typesets it.
2. **`number` is there for what needs a value**: a position in a graph, a
   slider, a chart. It replaces the `numerical…` duplicates.
3. **No text form.** A text notation of the math (what `$m.text` gives) is
   not sent. No renderer reads one: the viewer's speech for screen readers
   comes from its math engine (MathJax builds it from the LaTeX), PreTeXt
   and print use the LaTeX, and consumers that are not renderers (grading,
   analytics, the editor) read the math itself with `readProperties`, not
   the tree. A text would send every math twice, computed again on every
   change that moves it.
4. **Speech is the renderer's.** How math is spoken (ClearSpeak or
   MathSpeak, terse or verbose, how a reader steps through an expression)
   is the reader's preference and the platform's, as light or dark is, so
   the renderer builds it from the content.
5. **What could be added.** If a consumer comes to need the core's exact
   text, it is an optional `text`, sent by the core: a renderer does not
   derive one from the LaTeX, because the LaTeX is a presentation form
   (`\frac`, `\,`, `\text{…}`), and parsing it back gives something near
   `$m.text`, not the same, in each renderer that tries. If one comes to
   need the expression's structure (speech a reader can step through
   without MathJax, a native accessible view), it is MathML made by the
   core, not a spoken string. Neither is needed now.

This replaces `latex` and `renderMode` as loose properties, the
`{ "math_object": ... }` encoding of the old Rust core, and the
`numerical…` duplicates.

### 13. A list item's layout is the renderer's

Decided by the maintainer, 2026-12-28.

A list item's number lines up with what leads the item: on its first line
when that is text or a paragraph (which then loses its top margin), beside
its top when it is a graph, a table or a side-by-side; a wrapper (a
`<div>`, an `<answer>`, a `<sideBySide>`) passes the question to its own
first child, and a hidden child is passed over. ADR 0084 (item 6) ported
the current core's chain (`listItemChild.ts`) as roles each author type
declares (`ListItemRole`) and functions the document reads
(`document/list_items.rs`), and the view sends the results as CSS words:
`firstChildListItemAlignment` on a list item or a section,
`renderInlineForListItem` and `listItemInlineAlignment` on the child that
leads it (on about 24 element types), and `isListItem` and
`firstVisibleChildAdjustedForListItem` on a section.

1. **The layout is not sent.** Where an item's number sits beside a graph
   is visual layout, not meaning (Decision 2): PreTeXt and print lay out
   their own lists, and a screen reader has no use for it. The properties
   above leave the elements.
2. **The renderer's rule is short, because the tree is already in the
   vocabulary.** The chain is long in the core because it runs over the
   author's components: hundreds of tags, groups, repeats and gates to look
   through, hidden children to pass over. The tree has done that: a hidden
   element is not in it (`view/tree.rs`, `hidden_by_hide`), what stands as
   its children is flattened or an `inline`, and every element is of a
   vocabulary type. A visual renderer's rule is a table over types: take
   the item's first child; for a `block`, an `answer`, a `sideBySide` or an
   `inline`, take its first child in turn; text and the types drawn as text
   (`paragraph`, `text`, `math`, `boolean`, ...) put the number on the first
   line, every other type beside the top. The table is the renderer's to
   keep; this ADR does not fix it.
3. **It follows `hide` with no rule of its own.** A child that hides or
   shows changes its parent's `children`, and the renderer lays the item
   out again.
4. **What the rule needs is in the tree.** Where the lead turns on
   something other than type and order (a `choiceInput` written inline
   does not lead an item; a section shown as an item of a list), that is a
   property of the element's meaning, written into its type's struct
   (`inline` on a `choiceInput`), never a list-item property. Each family's
   migration checks its cases.

The roles and functions of `document/list_items.rs` stop being part of the
API. They may stay in the core for an exporter that wants them.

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
- **Styles resolved on every element** (today's `selectedStyle`). As
  simple for a renderer as the first Decision 10, but every element repeats its
  style, and a changed definition re-sends every element drawn in it.
  Rejected by the maintainer.
- **Send the style tables, numbers and overrides, and let the renderer
  resolve.** Smallest, and closest to what the author wrote, but every
  renderer would reimplement the core's style rules (scope tables, the
  number's inheritance, overrides through references, a chart series
  taking the next number, derived words and dark-mode colors), which about
  33 principle cases test in the core today. Rejected by the maintainer:
  it is logic every consumer has to understand. (Decision 10, revised,
  takes a lighter form of it: the core still settles each element's
  number and which table and overrides apply, so a renderer only looks a
  number up and lays the author's settings over its theme.)
- **A math value with a text form**, the core's text notation or a spoken
  form. The text notation has no reader among the renderers; a spoken form
  would need a speech engine in the core (none exists in Rust, and the
  Speech Rule Engine is a large JavaScript library with rules per
  language), and would fix speech that is the reader's preference.
  Rejected by the maintainer.
- **A boolean's value only, worded by each renderer.** The meaning alone,
  but every renderer (viewer, PreTeXt, print, a screen reader) would need
  words of its own that match the core's, and today's split shows they
  drift: a host that gives the core Spanish words shows "verdadero" from
  `$t.text` and "true" from the boolean. Rejected by the maintainer.
- **A boolean as its word only**, a `text`. A renderer could not tell it
  is a boolean, to draw a mark or give an accessible state. Rejected by
  Decision 2.
- **The core decides a list item's layout and sends it as meaning**
  (`marker: "firstLine" | "top"` on the item, `leadsListItem` on its
  lead). No logic in a renderer, and the chain stays tested in one place,
  but it is visual layout in the elements, on about 24 types. Rejected by
  the maintainer: over the vocabulary's types the renderer's rule is a few
  lines.
- **Send the component type beside the vocabulary type**, for renderers
  that want it. Rejected by Decision 4: a renderer that branches on the
  author's component ties itself to the author's language again, which is
  what the vocabulary removes.

## Consequences

- A renderer suite implements about 70 types, not hundreds of tags, and a new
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

1. **The shared parts and the tree's style tables.** `MathValue`,
   `BooleanValue` (its `text` from `boolean_word` with the document's
   words), labels as elements and placement in `api.rs`, with their
   TypeScript and JSON Schema generated. `ElementStyle`, `StyleTableId`,
   `StyleTable`, `StyleSettings`, the tree's `styleTables` and the
   `styleTables` channel of `TreeChanges` (Decision 10, revised): the
   view sends each scope's table as the author wrote it and an element's
   `style` beside its `selectedStyle` until its family moves; a test that
   a changed `<styleDefinition>` value sends one table and no change of
   any element's `style`. A style value computed with is an error at load
   (point 5), with a diagnostic at the reference; a shown one becomes a
   `styleWord` element with the family that shows it. `selectedStyle`,
   the `…Word` and `…DarkMode` properties and the core's derived colors
   go as each family moves.
2. **One family at a time.** For each family of Decision 9 (values, then
   structure, inline, lists, revealable, graph, inputs, media, widgets):
   declare its types' structs, make the view's contracts map components
   onto them and return the structs, and move the prototype's renderers
   for the family onto them in the same PR, settling the family's types
   under Decision 9's rules and updating its table. The leaks the inventory lists
   go with their family: `componentType`, the renderer switches, the
   `numerical…` duplicates, `labelHasLatex`, `selectedStyle`, the
   list-item properties (Decision 13, with the family's renderers laying
   out a list item by the rule).
3. **The prototype's registry.** With every family moved, the prototype
   maps the vocabulary's types to renderers, and its table of author
   tags is removed.
4. **Characters and gaps.** The characters sent as elements become text;
   the inventory's gaps (a `<clampFunction>` in text sent with no
   properties, a `mathValue` in a graph sent with no position) are fixed
   or recorded.
5. **The inventory as a check.** The inventory's run becomes a test: every
   element the corpus sends is of a vocabulary type and matches its
   struct, and every key of its `editableProperties` is a property of its
   type (Decision 7).

## Open questions

None. The names and merges not settled above are settled family by
family in the migration, under Decision 9's rules.
