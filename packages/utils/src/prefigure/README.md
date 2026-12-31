# PreFigure Conversion Utilities

This folder contains graph-to-PreFigure conversion logic, exported as `@doenet/utils/prefigure` (#2925). It is shared by the JS core's `prefigureXML` state variable, whose wiring (`stateVariable.ts`) and chart converters stay in `packages/doenetml-worker-javascript/src/utils/prefigure`, and by the consumers of the cells core (the prototype renderer and the PreTeXt export), through `cells/`. The JS core's old paths re-export this module.

## Organization

- `common.ts`
  - Shared low-level helpers: XML escaping, numeric/point formatting, handle generation, stable sorting.
- `label.ts`
  - Label rendering concerns: plain text vs latex, `\(...\)` delimiter replacement, line endpoint orientation, and line/vector label positioning helpers.
- `style.ts`
  - Style translation from Doenet selected styles to PreFigure attributes.
- `grid.ts`
  - The `grid` attribute translated to PreFigure's `<grid>`, including a port of PreFigure's own automatic-spacing algorithm (`find_gridspacing()` in `prefig/core/grid_axes.py`) so `grid="dense"` subdivides the spacing PreFigure would have chosen. Keep it in step with that function.
- `formulaUtils.ts`
  - Formulas translated from the math-expressions AST to the Python expression PreFigure evaluates (`astToPythonExpression`). PreFigure evaluates a formula in a restricted namespace, Python's `math` module plus a few helpers (`user_namespace.py` in `prefig/core`), so its function tables must name only what that namespace defines. Anything else is reported with warning `doenet-w0170` and the formula is not drawn.
- `pythonRaise.ts`
  - Where PreFigure raises while evaluating a formula `astToPythonExpression` wrote. It evaluates the formula's AST bottom up the way Python evaluates the translation, following which values are plain Python numbers rather than numpy floats (`math` functions return Python floats, and arithmetic on Python numbers raises on a division by zero), and the infinities, NaNs and complex numbers that reach each function. Keep its function table in step with the translation's.
- `components/`
  - Component-specific geometry converters (point, line-like, vector, circle, polygon/polyline, angle).
  - `curve.ts` and `regionBetweenCurves.ts` give PreFigure an object in parts, by domain, where its functions have no value somewhere in between or a curve of two functions has a pole: PreFigure would lose some or all of the graph from there, or never finish it. `sections.ts` finds the parts, walking the object as PreFigure 0.7.6 does.
  - `field.ts`: `slopeField` and `vectorField`, drawn as PreFigure's own `<slope-field>` and `<vector-field>` from a `<definition>` of the field's function, written by `astToPythonExpression` as a curve's formula is. The formula is evaluated at each lattice point as PreFigure's Python evaluates it (`pythonRaise.ts`), since a raise there, such as `sqrt` of a negative, loses the whole field and all drawn after it, as does a division by zero in Python floats in a vector field (a slope field draws a vertical mark). A field with such a point is given in parts, a `<group>` of fields of rectangles of the lattice, without the points where its function has no value; a value there is, such as the infinity of `ln(0)`, is written as a constant. The `spacings` come from the lattice the JSXGraph renderer draws at the graph's bounds (`thinnedLatticeLines` in `@doenet/utils`), narrowed to the function's domain.
  - `text.ts`: the text-like graph children (`text`, `number`, `math`, `m`, `md`, `label`, and components that inherit from them and have a text-like renderer), drawn as PreFigure `<label>` elements at their `anchor`, with `positionFromAnchor` as the `alignment`.
- `descendant.ts`
  - Dispatcher that routes each graphical descendant to the correct component converter and normalizes warning behavior.
- `graph.ts`
  - Graph-level XML assembly: dimensions, bbox, axes mode, axis labels, and aggregation of converted descendants.
- `cells/`
  - The cells core's view of a graph (`CellsGraphView`: its flat-DAST elements and the graph's id) adapted to the converters' input, and `graphToPrefigure(view) -> { xml, warnings }`.
  - `adapters.ts`: an adapter per flat-DAST element name, from the view's props to the `PrefigureStateValues` the JS core names. `geometry.ts` holds the graph's geometry and text; `fields.ts` the fields and regions.
  - `jsTypes.ts`: what the JS core knows of component types that the view does not send (which are graphical, and the text type each text-like child is drawn as), taken from its component classes.
  - Where the view lacks something a converter needs, it gets a view-only prop in the cells core (`packages/cells-core/crates/cells-core/src/view`), with a test in its `tests/view.rs`.
- `stateVariable.ts` (in the JS core)
  - `returnGraphPrefigureXMLStateVariableDefinition()` to keep state variable wiring out of `Graph.js`.

## Extension Workflow (Adding a New Component)

1. Add a converter in `components/<component>.ts`
   - Keep it geometry-focused and pure.
   - Return `null` for invalid/incomplete geometry.
2. Register it in `descendant.ts`
   - Route by `descendant.componentType`.
   - Reuse centralized warning behavior for unsupported or invalid elements.
3. Update dependencies in `stateVariable.ts`
   - Add a new `*Descendants` dependency with required `variableNames`.
  - If a variable is only present on some inherited subtypes, set `variablesOptional: true` on that dependency config.
   - Include it in the merged `descendants` array.
   - Text-like components are the exception: they come from the graph's `graphical` child group (`graphTextChildren`), not from a descendant query, because a descendant query would also find text that belongs to another component and is not drawn on its own, such as a point's `<label>` or a `<shortDescription>`.
     A list child (`<textList>`, `<numberList>`, `<mathList>`) is listed once per entry; the entries' values come from a `descendant` dependency with `presentListsAsEntries` (`listTextEntries`), since an entry has no component of its own to ask.
4. Add/adjust tests in `src/test/prefigure/*.test.ts`
   - Cover happy path XML shape.
   - Cover warning cases if style/geometry fallbacks are expected.

## Design Principles

- **Single responsibility**: geometry conversion lives in component files; cross-cutting concerns live in shared modules.
- **Pure transformations**: conversion helpers should be deterministic and side-effect free, except appending warnings passed by caller.
- **Centralized warnings**: keep warning text and behavior consistent via shared dispatch/build layers.
- **Shared orientation rules**: line-family and vector label placement should reuse the same oriented-endpoint helper so text placement stays consistent across converters.
- **Stable output ordering**: sort descendants by component index/name before conversion for reproducible XML.
- **Inheritance-aware dedupe**: descendant queries can match inherited component types (for example, a `polygon` can also match `polyline`; an `endpoint` can also match `point`). Always dedupe configured descendants by `componentIdx` before conversion.
- **Specific-over-generic precedence**: dedupe keeps the last match seen for a given `componentIdx`. Order `GRAPHICAL_DESCENDANT_CONFIGS` from generic to specific when overlap exists, so specific configs override generic matches.
- **Behavior preservation first**: refactors should keep generated XML and warning semantics unchanged unless a behavior change is intentional and tested.

## Inheritance and Dedupe Details

Doenet descendant dependencies include inherited component matches. This means a single concrete component can appear in multiple configured descendant lists.

Example overlaps:

- `polygon`-family (`polygon`, `triangle`, `rectangle`) may also appear in `polyline` matches.
- `endpoint` / `equilibriumPoint` may also appear in `point` matches.

To avoid duplicate XML output:

1. Build the combined configured descendant list in config order.
2. Deduplicate by `componentIdx`.
3. Keep the last match for each `componentIdx` (so later configs win).

Why `variablesOptional` matters:

- Some base-type configs intentionally include subtype-only variables (for example `point` requesting `open` so endpoint-like points can render unfilled).
- `variablesOptional: true` allows that dependency to resolve even when the variable does not exist on the base component.

Regression tests in `src/test/prefigure/*.test.ts` include a guard that fails when dedupe is removed and polygon-family shapes are duplicated.

## Testing Guidance

- Prefer focused tests in `src/test/prefigure/*.test.ts` for conversion behavior.
- Validate both:
  - emitted XML fragments, and
  - warning presence/wording when applicable.
- Run, in `packages/doenetml-worker-javascript`:
  - `npm run test -- --run src/test/prefigure/*.test.ts`
- The cells adapters' own tests are `cells/cells.test.ts` (`npx vitest run src/prefigure` in `packages/utils`).
- The oracle that compares the two cores' output over the JS tests' DoenetML and the docs examples is `packages/doenetml-worker-javascript/src/test/prefigure-oracle/`.
