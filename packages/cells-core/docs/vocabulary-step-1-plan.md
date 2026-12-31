# ADR 0146, migration step 1: the shared parts and the tree's styles

Status: draft plan, 2026-12-29. Nothing here is implemented. It plans step 1
of ADR 0146's migration
([`adr/0146-renderers-draw-a-vocabulary-of-what-is-shown-not-the-authors-components.md`](adr/0146-renderers-draw-a-vocabulary-of-what-is-shown-not-the-authors-components.md)),
which comes after ADR 0120's amendment step 1, the rename (done, b007dabf38).
Its questions are at the end, for the maintainer.

## What step 1 is

ADR 0146's text:

> `MathValue`, `BooleanValue` (its `text` from `boolean_word` with the
> document's words), labels as elements and placement in `api.rs`, with
> their TypeScript and JSON Schema generated. `StyleId`, `Style`, the
> tree's `styles` and the `styles` channel of `TreeChanges` (Decision 10):
> the view interns each resolved style per call, sends an element's
> `style` beside its `selectedStyle` until its family moves, and forgets
> unnamed styles with A5's walk; a test that a changed `<styleDefinition>`
> value sends one style and no element.

Nothing a renderer reads changes in step 1: every property sent today is
still sent, and the prototype, which reads the flat DAST through the cells
worker (`packages/doenetml-worker/src/cells/flatDast.ts`), draws as before.
Step 1 adds types, the tree's styles, and an element's `style`.

## Where things are today

- **Styles.** `Document::selected_style_map` (`document/styles.rs`)
  resolves a component's style, all 38 keys of `style/table.rs` (light and
  dark colors and their words, widths, opacities, line, marker and fill
  styles and their words), with the cells it read. The view puts the
  result on an element as `selectedStyle` at 10 places (`view/graph.rs`
  `style_of` and `insert_text_style`, `view/inputs.rs`, `view/rest.rs`).
  The cells read are followed (`Reader::follow`), so a change of a
  `<styleDefinition>` re-describes every element drawn in the style.
- **Booleans.** `view/math.rs`, `bool_value`: `true`, `false`, or the blank
  `＿` as a string. The document's words are `Engine::boolean_word`
  (`sym/engine.rs`).
- **Math.** `latex` and `renderMode` as loose properties, and
  `numerical…` duplicates for graphs.
- **Labels.** A graph object sends its label as text (`label`,
  `labelHasLatex`, `labelForGraph`, `view/graph.rs`); an input names its
  `<label>` child by `labelElementId` (`view/inputs.rs`). api.md already
  describes elements named by a property.
- **The view's memory.** `View::sent` holds every element sent, and nothing
  is forgotten when it leaves the tree: ADR 0120's A5 (the tree the root
  reaches) is its migration step 2, not done.
- **JSON Schema.** None is generated for the API's types. `tsify-next`
  generates the TypeScript; the `cells-schema` binary writes the authoring
  schema (tags and attributes), not the API's.

## The plan, as four PRs

Each leaves every suite green and the prototype unchanged.

### 1. The shared parts in `api.rs`

Types only, with serde round-trip tests like `a_call_result_reads_as_the_api_says`:

- `MathValue { latex: String, number: Option<f64> }`.
- `BooleanValue { value: Option<bool>, text: String }` (`null` is missing).
- `Placement { anchor: Vec<f64>, position_from_anchor: PositionFromAnchor }`,
  with the enum of the positions sent today.
- The label convention: `label: Option<ComponentIdx>` and `LabelPosition`,
  declared for the families to use. No element sends one yet.
- `StyleId` (an opaque `u32`) and `Style`, a struct with one field per key
  of `style/table.rs`, every field required (Decision 10.3: the core
  derives what an author leaves out). Generated from the same key list as
  `style::table::Key` (the `keys!` macro), so a key added there is a field
  here, or a test that compares the two lists.
- Helpers in the view, used by no element yet, each with a test:
  `math_value(r, c, prop)` (the LaTeX `$m.latex` gives, with the display
  settings, and the number when it is one) and `boolean_value(r, c, prop)`
  (`text` from `boolean_word` with the document's words, the blank when
  missing), with a test that `<document lang="es">` gives "verdadero".

### 2. The tree's styles, interned

- `Tree.styles: BTreeMap<StyleId, Style>` and
  `TreeChanges.styles: Option<BTreeMap<StyleId, Style>>`, and `style:
  Option<StyleId>` on a component element, beside `selectedStyle`.
- The view keeps a style table: a style's key (question 1) to its id and
  its last value sent. At each place that computes `selectedStyle` today,
  the view also interns the style and sets the element's `style`.
- At the end of a call, the styles whose value changed or that entered the
  tree go into `TreeChanges.styles`, each whole. A change of an element's
  style id is a change of `style` (question 2).
- `document.ts`: `getTree()` includes `styles`; `_diff` passes the styles
  channel through; `_wholeElementsDiff` sends every style. `flatDast.ts`
  drops styles (the prototype reads `selectedStyle`). `HeadlessCore` and
  to-pretext ignore them.
- Tests (Rust, `tests/view_styles.rs`): twenty points in style 1 send one
  style; a point with a `lineColor` of its own has a style of its own; a
  style number from a reference that changes moves the element to another
  style; a changed `<styleDefinition>` value sends one style entry and no
  change of any element's `style` (question 3). In TypeScript: the
  worker's merged tree (`Page` in `growingList.test.ts`) holds a style for
  every element that names one.

### 3. Forgetting styles (with A5)

Decision 10.5 forgets a style when no element in the tree names it,
"with A5's walk". A5 is not done, and the view forgets no element either.
So either:

- **A5 first** (ADR 0120's migration step 2: the view forgets an element
  that leaves the tree and sends it whole when it comes back), then styles
  forgotten in the same walk; or
- **styles kept** until A5 lands: an unnamed style is harmless (10.5 says
  so for a consumer), and the forgetting is added with A5.

The plan takes the second, so step 1 does not wait on A5 (question 4).

### 4. JSON Schema

Generating a JSON Schema from the API's structs needs `schemars` (or
`tsify-next`'s output turned into one). Neither is in the workspace. The
plan adds `schemars` behind the `tsify` feature, derives it on the API's
types, and writes `schema/core-api.schema.json` with a `schema:api` script
and a test that the file is up to date, as `cells-schema` does for the
authoring schema (question 5).

## Questions for the maintainer

1. **What a style's id is keyed by.** Decision 10.1 says two elements whose
   resolved styles are equal share an id; 10.4 says a changed
   `<styleDefinition>` value changes one entry and no element. Keyed by
   value, a changed definition gives a new value, so a new id, and every
   element drawn in it moves to the new id. Keyed by where the style comes
   from (the scope's table, the style number, the override values
   written), a changed definition changes the entry under the same id, but
   two places that resolve to equal values (style 1 in two sections with
   no definitions of their own, or an override that writes what the table
   has) have two ids. The plan keys by where it comes from, so 10.4 holds
   and 10.1 holds for elements of the same source; equal styles from
   different sources are two entries.
2. **Where an element's `style` lives.** ADR 0146's `PointElement` puts
   `style` beside `properties`, not in them, and ADR 0120's `ElementParts`
   (`properties?`, `children?`, `writable?`) has no place for it. The plan
   adds `style?: StyleId` to `ElementParts`. The alternative is a
   `style` property in `properties`.
3. **The test while `selectedStyle` is still sent.** Until a family drops
   `selectedStyle`, a changed `<styleDefinition>` still changes every
   element's `selectedStyle`, so "no element" can hold only for the
   element's `style`. The plan's step-1 test checks one style entry and no
   change of `style`; "no element changed" becomes a test as each family
   moves.
4. **Forgetting before A5.** Is keeping unnamed styles until A5 lands
   acceptable for step 1?
5. **A JSON Schema generator.** Adding `schemars` to cells-core (a new
   dependency, under the `tsify` feature, so not in the wasm build), or
   another way.
