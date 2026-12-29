# A curve flips and names its functions, a field holds its function, and a click target is a build fact

Status: proposed 2026-11-30. Sweep 5's props and tags that fit the
machinery as it stands: what they decide that no ADR says. Follows ADR
0049 (a curve's function and its samples), ADR 0087 (a constrain target
per element), ADR 0040 and 0042 (actions, and what a button waits on),
ADR 0019 (only outputs are computed) and ADR 0081 (a function of several
variables).

## Context

The current core's `<curve>` takes `flipFunction`, drawing its
function's graph `x = f(y)`, and a point constrained to it then rides it
by its `y`; it names the variable it gives its children
(`variableForChild`) and evaluates the functions it is drawn by (`fs`,
one for a function's graph, two for a parametric curve). The cells
core's curve kept a function's graph's function as props (ADR 0087) and a
parametric curve's coordinates as hidden ports only.

`<slopeField>` and `<vectorField>` draw a function of `x` and `y` on a
lattice. The parser's sugar wraps a field's expression in a `<function
variables="x y">` child (moving the field's own `variables` onto it), so
a field always holds one `<function>`; the renderer evaluates the
function from the definitions it is sent (`fDefinitions`).

A `<text>`, `<number>`, `<label>` and `<image>` a button names in
`triggerWhenObjectsClicked` are click targets: the renderer shows them as
clickable and sends their click (`textClicked`, ...), which presses the
button, as a point's `pointClicked` does (ADR 0042).

## Decision

1. **`flipFunction` is a literal, and a flipped graph is sampled and
   ridden by `y`.** It decides the wiring, so a reference in it is
   refused. A flipped function's graph keeps `curveType` 0 (a function)
   and is sampled as the parametric curve `(f(t), t)` over the graph's
   y-range cut to the domain. `ConstrainTarget::Graph` says whether the
   graph is `flipped`; a point riding a flipped one takes the `y` asked,
   held in the domain, and `x = f(y)`.
2. **A curve's functions are props.** `variableForChild` is the math
   cell of the variable it gives its children; a parametric curve's
   first coordinate's function sits in the function props a function's
   graph uses (`functionExpr`, `variable`, the domain's) and its second's
   in the same names ending in `2`. `Document::curve_function_value(c,
   k, x)` evaluates function `k` from them, as `function_value` does a
   function's.
3. **A field plans the `<function>` it holds as a curve plans its
   members.** One reference in it names a function passed through in
   its own variables and domain (`<function variables="x y">$F</function>`
   with `F` in `u, v` is `F`); otherwise its formula is in its
   variables. The field's props are the function's formula
   (`expr`), its variables (`variablesExpr`, a tuple for several), its
   inputs, outputs and one-input domain, and `haveFunction`, whether it
   gives the outputs the field needs (for a reference, computed from the
   referent's `numOutputs`; a formula with the wrong number is warned
   of). The bridge sends `fDefinitions` built from them, one formula
   definition per output.
4. **A group member accepts the normalizer's compatibility name.** A
   member (a curve's or a field's `<function>`) is no component, so no
   reference reaches it by name; the name the normalizer gives an
   unnamed element (`_function1`) is accepted on it, an author's name is
   still refused (ADR 0021).
5. **Whether a component is a click target is a fact of the build.** A
   text, a number, a label and an image list click and focus actions
   (`textClicked`, `textFocused`, ...), which request nothing and fire
   the event a button waits on. `Document::click_target(c)` is whether a
   component the document presses (ADR 0042) waits on a click of `c`
   through an attribute it does not ignore (one with `triggerWhen`, or a
   button inside a `<triggerSet>`, ignores it); the links and the
   pressed components are fixed by the build, so the bridge reads no
   cell for it.

## Departures

- A click on a *fixed* click target still fires; the current core's
  does not. The `fixed` flag of a text or a number is pruned (ADR 0019)
  unless something reads it, and reading it for every type that takes a
  click would add a cell to every number and text of every document.
  Options: (a) make `fixed` a root prop of the types with click actions
  (one cell each, always); (b) keep it a root only for an element a
  click link names, which the template graph would have to learn; (c)
  leave it (now). The user's call.
- A parametric curve's functions are evaluated in a number of steps the
  engine (the `math-expressions` crate) takes, which rounds `x^5` by
  repeated multiplication where the current core's `Math.pow` rounds
  once: nine parametrized-curve tests miss by an ulp at 1e-12.

## Migration

- Done: `flipFunction`, `variableForChild`, a parametric curve's second
  function, `curve_function_value`, the flipped ride; `<slopeField>` and
  `<vectorField>`; the click actions and `click_target`; the member
  compatibility name.
- Not done: `nearestPointAsCurve` (a projection onto a function's graph,
  which needs a nearest-point search); a constrain target of a
  parametric curve or a spline (refused, ADR 0087).
