# A shape's vertices may be a repeat's points, a function macro is an evaluate, a scan is symbolic per element, and a label is a value

Status: proposed 2026-11-25. Four of sweep 3's gaps, each the user's
decision or a corollary of one: ADR 0041 step 4 (structural sequences) for
`<polyline>` and `<polygon>`, ADR 0043 (an operator is numeric or symbolic
per element) for the list operators, ADR 0024 and ADR 0053 for `$P.label`,
and function macros, which the loader dropped.

## Context

- **`<polyline>`** was a collect of the points `vertices="$name"` named
  (`Machinery::Collect`, `Settle::Collects`): written vertices
  (`vertices="(1,2) (3,4)"`), points (`$A $B`) and copies were refused,
  and nothing but the bridge read its points. A `<polygon>` reads written
  vertices and points, but `vertices="$r"` of a repeat read the repeat as
  one point. The user's decision (sweep 3): a polygon-style `Points`
  attribute may read a structural sequence, a repeat's items, and the
  Collect machinery for polyline goes.
- **`$$f(x)`**: the parser emits a function macro, which `Dast::from_json`
  and `cdast-encode.mjs` read as an unknown node, and every stage skipped:
  a silent wrong answer wherever one was written.
- **`<cumulativeSum>` and its kin** were numeric only, NaN over math.
- **`$P.label`** named nothing: a `<label>` was a `<group>`, which has no
  value, and a group is not copied by reference.

## Decision

1. **A shape over a repeat's points.** A `<polyline>` is a polygon that is
   not closed: the polygon's list, attributes and planner (`plan_vertices`,
   rigid and similar included), `Shape::Open`, and its `length`. A
   `<polyline>` or `<polygon>` whose `vertices` are one reference to a
   repeat-like element whose iterations each hold one point
   (`point_per_iteration`: a `<repeat>` whose body is one `<point>`, a point
   list over a math value, another such shape), or that extends such a
   shape, or is a clone of one in a copied container, is settled once names
   resolve (`settle_over_iterations`, as ADR 0063 settles a list over a
   value) as a repeat-like type of its own (`PolylineOverIterations`,
   `PolygonOverIterations`, `over_iterations:`): `structure: Repeat {
   count: numVertices }`, its count an alias of the source's count (a
   structural cell, so a change is a rebuild), and its item, declared
   `item: Point`, a point per iteration aliasing that iteration's point
   (`$r[i]`'s point, a reference with an `Iter` step, as `<repeat for>`'s
   item is), planned by `Machinery::OverIterations`. A vertex's request
   writes the point it is; the drag flags are the source shape's, else
   true. A clone is keyed by the copy it is in (`repeat_node`), so a copy
   holding two such shapes is refused, as their iterations would share
   that key. A `<repeat>`'s literal `hide` hides it and what it holds.
2. **A function macro is the `<evaluate>` it stands for.** Both loaders
   read `$$f(a, b)` as `<evaluate function="$f" input="a, b"/>`, byte for
   byte (`tests/wire.rs`): the arguments' nodes, then a macro of the path,
   a comma between two arguments, and the element at the function macro's
   place. In text it evaluates and shows its value (an `<evaluate>`'s text
   is its value as its cell holds it). Where an element may not stand it
   is refused where it is written: inside math (its own message) and in an
   attribute, whose literal text and single reference no longer pass over
   an element. Evaluating inside math (`<math>$$f(2) + 1</math>`) would
   need the evaluation as a leaf of the expression, which no planner
   makes.
3. **A scan over math is a list of expressions, decided per element.**
   Each entry is `Flow::HeldOf(expr, numeric)`: the operator expression
   over its prefix (`x`, `x + y`; `min(x, y)`; `y - x`) when the type pass
   types it math, else the scan's number. Every entry's operator
   expression is over all the operands (only its text over the prefix), so
   the type pass types them alike, per element (ADR 0043).
   `forceSymbolic` and `forceNumeric` decide instead. The list's entries
   are math values (`values: number of Math`).
4. **A label is a value.** `<label>` is a type of its own (it was a
   `<group>`): a container that stands as its children, with `value`, its
   children's text joined in the tick (`JoinWith`, empty separator, the
   join ADR 0053 allows: a text piece as written, a reference's or an
   element child's value), missing with an element child that has none (an
   `<m>`). A boolean among them is `true` or `false`, as a `<text>` joins
   one (amended 2026-12-09: the join had read its cell as the number `1`;
   a `<choice>`'s and a `<ref>`'s children are joined the same way,
   `PlanCtx::children_joined`). It reads as a `<text>`, so a bare reference to it is its text.
   `$P.label` on a type with no `label` prop names the component's last
   `<label>` child (ADR 0024).

## Considered options

- **A capped list of vertices**, the repeat's points copied into a fixed
  number of cells. Rejected by the user's decision: the count follows the
  repeat, a structural sequence.
- **A function macro as a node kind of its own**, handled by every stage
  that handles a macro. Rejected: every stage would need a case, and an
  `<evaluate>` already is the evaluation; the loaders' desugaring is what
  the other cores do (`ref_expand.rs`, `convertToCopy.ts`).
- **A scan decided from the records**, as a `<sort>` is (ADR 0053).
  Rejected: ADR 0043 decides by the type pass; a math list's entries and
  an unbound math input are math to it, as they are to a `<sum>`.
- **A `label` prop on every type that takes a label.** Rejected: the label
  is a component already (ADR 0024); its text is that component's value.

## Consequences

- `Settle::Collects` and the polyline's collect go; a `<polyline>` over a
  `<collect>` is a static shape of one vertex, refused as a bare reference
  to a collect is. A `<repeat>` of other than one point per iteration
  stays a static vertex too. A polyline is not yet a figure of an
  `<intersection>` or a constraint.
- A shape over a repeat's points has no center, length or list props
  (`$pl.vertices`, `$pl.vertex2`), and no `rigid`: each is an attribute or
  a reference nothing reads, refused where written.
- A scan over a math list of numbers or an unbound math input shows its
  expressions (`1, 1 + 5, 1 + 5 + 2`) where the current core, deciding per
  evaluation, shows numbers: the same consequence ADR 0043 records for a
  `<sum>`. A scan's entries are drawn as math.
- A label's `value` is its text, not the current core's (which wraps math
  in `\( \)`); a label of an `<m>` has no value.
- Found and not done: math text calling a function the lowering does not
  know (`sin`, `sqrt`) or naming `pi` in a number or a point's coordinate
  (`<point>(1, 5 sin(1))</point>`, `<number>sin(1)</number>`) is NaN
  (`Flow::Math`: "lowered if numeric, else NaN"), which several polyline
  and polygon tests over `5 sin($x)` meet; an `Evaluate` of the instantiated
  expression would be the fix.

## Migration

Done 2026-11-25, all four. Tested by `polyline.spec.rs`, `polygon.spec.rs`,
`label.spec.rs`, `scan.spec.rs`, `tests/function_macros.rs`,
`tests/label_references.rs`, `fold.spec.rs`, `tests/symbolic_operators.rs`,
`tests/wire.rs`, `tests/iterates.rs` and the bridge tests.

The found-and-not-done math text calling a function (`5 sin($x)`, `sin(1)`)
is done by ADR 0083, by lowering rather than an `Evaluate`.

2026-11-26 (ADR 0088): a function macro or `<evaluate>` in math text is
inlined as its function's formula at its inputs when the function is a
plain formula; others stay refused where written.

2026-12-02 (ADR 0091): a `<list type="point">` that extends a repeat-like element
holding a point per iteration (`extend="$r"`, `extend="$rp.vertices"` of
a `<regularPolygon>`) is settled by the same machinery as a point list
over those points (`PointListOverIterations`). A shape over a repeat's
points still names no vertices.

2026-12-08 (ADR 0053, amended): a `<text>`'s element children are built
and joined as a label's are (decision 4), each as it shows in text, a
user decision for `<text>` alone (`joins_elements`). An element that
shows in no text is refused there, where a label's is missing.

2026-12-16 (#2984, INHERITANCE-1.9): the alternative rejected above is
taken where the child is missing. The types whose renderer draws a label
(those with a `labelPosition`: the points, lines, curves and inputs) have
a `label` prop, planned after their planner for every element
(`plan_label`): the last `<label>` child's value; else the `label`
attribute; else an extend's or a copy's referent's `label`, whatever it
writes of `labelIsName`; else, with `labelIsName`, its name made a label as
the current core makes one (`name_as_label`), a given text a reader may
change through `$P.label`; else the empty text. `$P.label` still names the
`<label>` child where there is one, so in a `<p>` it keeps its markup; the
prop answers where there is none. Its order is the bridge's `label()`
(`contracts.ts`), now in the core. A constant on a prop that holds text
(`PropDef::text`) is typed as text when sealed, so the empty label costs
no state.

2026-12-24 (#3847): a `<polygon>` or `<polyline>` whose `vertices` is one
`<collect>` of points whose count a build decides (`vertices="$c"`) is a
shape over what the collect gathers, by this machinery. A collect whose
count the DoenetML fixes is read as each of its points (`$c[1] $c[2] …`),
wherever points are listed. A shape over points names its vertices by index
(`$p.vertices[2]`); read whole they are still an error. A `<bestFitLine>`
over a collect whose count changes reads the list of what it gathers
(`SymKind::FitPoints`), however many, with any other points beside it. Such
a collect among a polygon's other points, or in another shape, is refused.
Tested by `tests/collect_points.rs`.

2026-12-29 (#4852): a `<polygon>`'s or `<polyline>`'s `vertices` may hold one
repeat of points whose count a value gives beside other points, which come
before and after its (`vertices="(2,5) (0,6) $r $A"`). It is the same shape
over the repeat's points (`Reader::repeat_among_points` finds that
reference, not inside a tuple). Its count is the repeat's count plus the
points beside it. Each of those points is held after the shape's props, as
written (a literal is a given cell a request moves) or as the point it
names. The item picks its coordinates by its iteration with a `Choose`:
1. the points before, by position;
2. then the repeat's iteration `i - before` (an `Iter` step with a
   constant term);
3. then the points after.

A request writes through the pick to the branch it shows: the literal's
cell, the named point, or the repeat's point. The vertices share one
template. A vertex may read the count (`($n,5)`): the pick of its place
reads the count once, so a request on it is not refused, and moving it
changes how many there are. Still not done:
- the attributes such a shape lacks (`allowReflection`, a `label`);
- a collect, a list a value sizes, or a math of points beside other
  points;
- such a repeat beside points elsewhere (a curve's `through`), which
  stays refused at the element.

Tested by the `polyline.spec.rs` cases on points beside a repeat's and
`tests/polygon_with_a_repeat.rs`.

2026-12-31 (#4852): each iteration of the repeat may hold several points
(`<point/><point/>`, a step curve's two), alone or beside other points,
where a value gives the repeat's count. The shape has `m` vertices for each
iteration. Vertex `i` is in iteration `⌈(i - before)/m⌉`, an index term of
its own (`IndexTerm::Holding`), and its `Choose` picks which of that
iteration's points it is by `(i - before - 1) mod m`. A repeat whose count
the DoenetML fixes stays a static shape over each point. A clone of a shape
in a copied container plans its item over the copy's own points, and a copy
may hold several such shapes: a clone's iterations are keyed by its element
key (`repeat_node`), no longer by the copy.
A coordinate of a point written beside the repeat's is saved by its place
among them (`_vertices3`), where before a moved one was lost on reload.

2026-12-31 (#4852): what is read of such a shape is what a shape of as many
vertices written out has. Its center (`cx`, `cy`), its `length`, or its
`perimeter` and `area`, are aggregates over its iterations' points
(`AggOp::PointsMean`, `AggOp::PointsMeasure`), which the build wires as the
same `Centroid` and `PolygonMeasures` over the coordinates there are, so a
change to the center moves every vertex. Its `vertices` read whole is the
list of their values (`AggOp::Values`), made only where the document reads
it, each with as many coordinates as it has. While a point has other than
two, the center and the measures are blanks (ADR 0137). An index still names
the vertex itself. A shape or a list that takes
`$pl.vertices` is over that shape's points, as `$pl` was; what extends
`$pl.vertices[2]`, planned before the shape settles, is aimed at the point of
that iteration once it does. A vertex is held by its shape's `fixed`, and has
flags of its own, which what extends it reads. Still an error: `$pl.vertices`
beside other points, or read as points elsewhere (a line's `through`, a
best-fit line's `data`). Tested by
`tests/what_a_shape_over_a_repeat_measures.rs`.

2026-12-31 (#4852): such a shape may be `rigid` or keep its similarity, with
the attributes that go with them, as a polygon of points written out. The
build wires one `Shape` instruction over the coordinates its iterations'
points are given (`AggOp::Rigid`, a hidden port of the shape's with the
pivot and the least shrink after it), and each vertex is one of its outputs
(`AggOp::RigidVertex`), so a drag, a snap and a mirror of it are a written
polygon's. The template graph wires the same over its one iteration. One of
more vertices than an instruction takes (126) is an error at the shape once
its count reaches that. With points written beside the repeat's, the
instruction also reads the count (`RigidOpts::counted`), and a drag that
would change it is refused. Tested by `tests/a_rigid_shape_over_a_repeat.rs`.
