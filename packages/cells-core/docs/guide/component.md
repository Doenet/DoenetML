# Adding a component or an operator

For someone adding a tag, or an operator a tag computes with. A component
type is declared once, in [`components`](crate::components), and the
compile and the build read the declaration; the worked example is
`<circle>`: [`components::geometry::circle`](crate::components::geometry::circle)
(`components/geometry/circle.rs`) and its spec beside it,
`circle.spec.rs`. Paths below are relative to `crates/cells-core/src/`.

The vocabulary: a type's row is a
[`ComponentDef`](crate::components::ComponentDef), its props are
[`PropDef`](crate::components::PropDef)s, and each prop says where its
value comes from with a [`PropFrom`](crate::components::PropFrom): an
attribute, the children, an operator over the type's own props, or the
type's [`Planner`](crate::compile::api::Planner), which is the type's
prop table (`Props`) or a function of the element's record (`Plan`).

## Add a component type

A component type is one [`component!`](crate::components::define::component)
block ([`components::define`](crate::components::define)) in one of the
family directories under `components/`: `containers/`, `geometry/`,
`inputs/`, `operators/`, `structure/` or `values/`.

**A type built entirely from its prop table** (attributes, children,
defaults, and operators over its own props) goes in an inline module of the
family's `mod.rs`:

```rust,ignore
pub mod clamped {
    use super::*;

    component! {
        /// `<clamped lo="0" hi="1">`: its `value` held between `lo` and `hi`.
        tags: ["clamped"],
        flags: [copyable],
        default_prop: clamped,
        props {
            value: attr(0.0),
            lo: attr(0.0),
            hi: attr(1.0),
            atLeastLo: computed(OpSpec::Max, [value, lo]),
            clamped: computed(OpSpec::Min, [atLeastLo, hi]),
        }
        planner: Props,
    }
}
```

A container with nothing else to say is an entry of a `containers!` list
in `containers/mod.rs` or `containers/blocks/mod.rs` (`caption:
["caption"];`), and the four value lists are one `value_list!` definition
in `values/mod.rs`; each still makes a module with its `DEFINITION`.

Then register it with one line in the `component_types!` list in
[`components`](crate::components) (`components/mod.rs`): `Clamped => values::clamped::DEFINITION,`. Nothing else
is needed; a request on `clamped` inverts through the operators' own
inverses. The core reads no prop by position (`the_core_names_no_type`):
what it needs of a type is one of the declarations below. A position
another component reads (`pub const VALUE: usize = Props::AT.value;`) is
named in the module, and the module re-exported from `components/prop.rs`.

**A type whose wiring depends on which attributes the author gave** names a
planner of its own as the block's last section:

- `Plan(plan)` to return the element's plan, with the copy rules
  (`extend`), `fixed` and its list's length applied around it
  (`plan_with_extend`, `compile/stages/plan/copies.rs`); the points, lines and circle
  are planned this way,

Such a type lives in its own file, block and planner together (for
example `values/text.rs`, registered as `values::text::DEFINITION`).
`geometry/circle.rs` and `geometry/line.rs` are the models. A planner is a
function of its element's record (ADR 0034): given a [`PlanCtx`](crate::compile::api::PlanCtx), it reads
the attributes and children the compile parsed (`Attrs::of(ctx.record())`),
picks which ports are leaves and through which operators the rest derive,
and returns its wiring from a `Planned` struct literal
([`ElemWiring::set_planned`](crate::compile::api::ElemWiring::set_planned), ADR 0016): a field per prop
the table does not give itself, so a `computed`, `aggregate` or `anchor`
prop is not the planner's to write. It reaches no DAST, node or `extend`:
a test keeps those out of `components/`, and another counts `PlanCtx`'s
methods. Rules for planners:

- Use only what [`compile::api`](crate::compile::api) (`compile/api.rs`) exports. Logic two planners both need
  belongs in `compile/` behind `api.rs`, once. Behavior a family shares
  belongs in the family's `mod.rs`.
- Name a value of the wiring by its *port* (`GLOSSARY.md`, ADR 0032), as
  the wiring hands it out: a table prop by `Props::PORTS.radius`, a list
  point's coordinates by `wiring.item(k)`, a helper value by what made it
  (`wiring.hidden(..)`). A planner never computes a position: `Props::AT`,
  the table's positions, is for what reads a built component (the build,
  the document), and a test holds `components/` to it.
- A type built on shared machinery names it in its block and has no
  planner (`machinery: Answer`, `Choice`, `RepeatFor`,
  `FunctionIterates`, `Collect`; ADR 0034): the compile calls it. A type
  only what owns it plans (an `<award>` by its `<answer>`, a constraint in
  its point's record) says `flags: [owned]` and `owner: Answer`, and the
  compile refuses one standing free. A type that cannot be extended says
  `flags: [not_extendable]`, and the compile refuses the extend; no
  planner sees `extend` (its record is the merge).
- A type that holds one value says so in one line (`value: Number`,
  `value: Math(expr)`): it shows in text as that kind, `extend="$x.prop"`
  makes its `value` of a scalar, and a bare reference reads it. A table
  ending `..anchor` has the two props of where the value is drawn in a
  graph, which the compile plans. A prop that counts the type's list is
  `list_len`, wired from the list the planner makes.
- Types that differ only in what they compute share one block, and the
  planner they share matches on no type: the block says what it is among
  them (`variant: Reduction::All` on `<and>`), each other type is the
  definition under its own tag with its own value (`DEFINITION.variant(&["or"],
  &Reduction::Any)`), and the planner reads it back
  (`ctx.component_type().variant::<Reduction>()`). The value is of
  whatever type the planner chooses: an operator the program already has,
  or an enum beside the block (`operators/fold.rs`).
- What a planner would know about another type belongs to that type: a
  point constrained to a component wires what the target declares
  (`constrain_target { ports: [cx, cy, radius], op: ProjectCircle }`,
  ADR 0034), and matches on no `ComponentType`.
- Declare the attributes the planner reads, each with its kind
  (`attributes { center: Point, radius: Scalar, through: Points(3) }`,
  ADR 0032), and read them typed from the element's record
  (`let attrs = Attrs::of(ctx.record())`), never from the source: the
  compile parsed them before planning, the element's own or its `extend`
  referent's, each where its writer sits. Say what gave a given leaf
  (`Wire::given_by(attr::radius, v)`, `Wire::point(p, attr::through, k)`,
  `Wire::scalar(source, GivenId::Attr(attr::x, 0))`), so a copy giving
  the same attribute keeps it as its own and one not giving it shares
  the referent's. A value the planner introduces that no attribute gives
  is a parameter (`params { DIST }`, `wiring.param(param::DIST, 1.0)`);
  one the children give is `GivenId::Children(k)`.
- Declare how the type reads its children (`children: Value`, ADR 0034):
  `None` (read and built as nothing, a shape's), `Math` (math text, as
  written: a `<math>`'s, a point's `(a, b)`), `Value` (a blank, a literal,
  one reference or math text: a `<number>`'s, a `<text>`'s), `List` (a
  list's entries: pieces of text split at the spaces outside any bracket
  pair, each reference and each element child, a component of the
  list, the entries of the sequence it names, a `<list type="number">`'s; ADR
  0041, read through `PlanCtx::list_entries`), or, the
  default, `Rendered` (built as components). Groups of element children
  follow the kind (`children: Math { constraints: [ConstrainTo,
  ConstrainToGrid] }`): each member is parsed into a record of its own, as
  its type declares, written directly under the element or inside a
  wrapper named as the group is (`<constraints>`). The compile parses them
  into the record beside the attributes, and the planner reads them typed
  (`attrs.children`, `attrs.constraints`), never the source.
- A `<label>` or `<shortDescription>` child is a component of the element
  on every type, for the renderer to read (ADR 0024); the parse of the
  children passes over it.
- What an extend omits comes from its referent, planned where the
  referent sits (ADR 0023): the record is merged (ADR 0032), its children
  part by part (the referent's math text when the element has none, the
  referent's members of a group the element has none of), and `ctx.tuple`
  and the rest pick the referent's scope for the referent's math text, so
  a planner need not think about it.
- A type a bare reference reads as a value says so in its block
  (`reads_as: Math` on `<mathInput>`, ADR 0025); the build then makes a
  `<math>` aliasing the input's props for `$mi`, and `<math
  extend="$mi"/>` or `<mathInput extend="$n"/>` is the extend of the
  referent's default prop ([`extend_as`](crate::components::types::extend_as)).
- A type the core makes or recognizes without a tag says which part it
  plays (`roles: [Root]` on `<document>`, `roles: [ImplicitInput]` on
  `<mathInput>`, ADR 0038): the root, the error box of a refused element, an
  iteration's index, value and item, a list's point, a case, an answer's
  response and implicit input, a `$ref` child's number or text, an award,
  a when, a choice input's option, and what a function's iterates
  iterate. The core names the
  [`Role`](crate::components::Role) (`Role::Root.ty()`,
  `ty.plays(Role::Refused)`), never the type, and each role is claimed by
  exactly one type, checked when the crate compiles.
- A type that is structure rather than content says which kind
  ([`StructureKind`](crate::components::StructureKind), ADR 0038):
  `structure: Transparent` on `<group>` and `<collect>`, `Transparent {
  choice: choice }` on `<conditionalContent>`, `Gate { active: active }`
  on `<case>`, `Repeat { count: count }` on the repeats. Scoring, section
  numbers, a sticky group's members, a component's text and the input
  signature look through it by its kind, so a new container that behaves
  like one of these declares it and is looked through everywhere.
- What the core reads of a type's values it reads from declarations too
  (ADR 0038). A prop that stands for an expression says so
  (`expr_of: expr` on a `<math>`'s `value`, `expr_when: submitted` on an
  answer's `correct`, [`ExprOf`](crate::components::ExprOf)), and math
  text reading it binds the expression. An input says what an answer's
  response reads of it (`response: Math(expr)`,
  [`ResponseKind`](crate::components::ResponseKind)), which also makes it
  an answer's input. A value says how it shows in text (`text:
  Number(value)`, [`TextKind`](crate::components::TextKind)); a type
  with none shows its children's text.
- A type that changes where its descendants are says so (`encloses:
  Graph(xmin, xmax, ymin, ymax)` on `<graph>`, `encloses:
  Sticky(threshold, relativeToGraphScales)` on `<stickyGroup>`,
  [`Encloses`](crate::components::Encloses), ADR 0038). What is drawn
  only in a graph is drawn inside the first; its bounds are the view a pan
  or zoom writes, which `fixAxes` holds and saved state keeps apart; the
  second's members snap by its settings. Math notation says `encloses:
  Notation` (ADR 0104): what is drawn only in a graph is rendered inside
  it, as its value.
- The rest of what the core asks of a type is declared beside it too
  (ADR 0038): `needs: Label` for the accessibility lint; `scored: Skip`,
  `Item(credit, weight)` or `Aggregates(weight, aggregateScores)` for
  scoring, an aggregate's own credit and number being the props it
  declares as aggregates; `rewrite { rendered: ConditionalContent }` for
  what an element becomes with an attribute; `settle: FromMathText(f)`,
  `Collects(Point)` or `CollectsByAttr(componentType)` for what outlining
  settles from the source; `extend_value: Scalar(value)`, `Point(f)`,
  `Expr(f)`, `List`, `Attr(name)` or `Children` for what
  `extend="$x.prop"` makes of a value (the last two: the value given as
  that attribute or as the children, for the planner, ADR 0073);
  `numbered:
  Titled(include, label, f)` for a section's number and title;
  `counted: Figures(number)` for a document-wide counter it takes a
  number from (ADR 0044); `gate: Step(completed, all, future) { skip,
  message, headed }` for a gate it sets on each child by its place, a
  `<cascade>`'s steps (ADR 0062); `inner { numerator: FractionInputPart, .. }`
  for the inputs it owns, which its planner plans (`ctx.inner(k)`,
  `ctx.plan_inner`) and wires (ADR 0045); `item: Number(item)` on a
  repeat-like type for the component it makes per iteration, wired by a
  function beside the type over an
  [`ItemCtx`](crate::compile::api::ItemCtx) (the iteration's position
  and the repeat's own ports, ADR 0040); `structural { when: [to, ..],
  is: T }` for the type an element is when its count follows a value (a
  structural sequence, ADR 0041); `static_count: f` for how many entries
  a static sequence's record makes, so a reference to it among a list's
  children contributes them; `list { capped: [x, y], live: numPoints }`
  for a capped list of points, `live: n` after a value list's `values:`
  for one of values (ADR 0041, a dynamic sequence: as many entries as
  its planner's cap, its rows hidden past the live length by its hide
  sequence, `ElemWiring::hide_past`, ADR 0086); `sequences: [a, b]` after
  a value list's `values:` for its named sequences, one cell per entry
  each (`ElemWiring::set_sequence`, ADR 0086); and the prop option
  `infinite`. A free owned type is refused with what owns it
  ([`ComponentType::free_owned_refusal`](crate::components::ComponentType::free_owned_refusal)).
- The core names no type: a unit test in `components/mod.rs`
  (`the_core_names_no_type`) refuses any `ComponentType` variant or
  `components::prop` position outside `components/`. What the core needs
  of a type is one of the declarations above, a role, or a `Machinery`
  variant.
- A type a student acts on lists its actions (`actions { submitAnswer:
  submit }`, ADR 0040): each a function beside the type over a read-only
  [`ActionView`](crate::ActionView) (a prop's value, a request on a prop of
  its own, its children, its target, another component's action) that
  returns requests. [`Document::act`](crate::Document::act) carries one out
  as a tick; a press is the action `trigger` and a submit `submitAnswer`. An
  action requests only props marked `written_by_action` or `interactive`
  (ADR 0018), and a spec reaches one with `act("name", "trigger")`. A
  button the document presses declares the 0/1 prop whose rise presses it
  (`triggers { when: triggerWhen }`) and the components it waits on as
  attributes (`triggerWith: After(Act)`, ADR 0042); an action that is a
  click or a focus says so (`pointClicked: nothing [Click]`).
- `fixed` is not the planner's: `plan_elem` records, beside the plans,
  what holds the element ([`ElemPlan::hold`](crate::compile::ir::ElemPlan::hold), from the table `HOLD_ATTRS`): the
  element's own setting, else the nearest container's (ADR 0022). The
  build holds every cell of a held element ([`Program::holds`](crate::program::Program::holds)), and the
  inversion refuses a request on a held cell; the plans are never
  rewritten. A type whose every value is a location says `located` among
  its flags, and `fixLocation` then holds it the same way.
- A combination of attributes the planner cannot honor is a warning
  ([`PlanCtx::warn`](crate::compile::api::PlanCtx::warn)), never a silent NaN: what it cannot define is
  `Wire::undefined` (or `Source::undefined`) of what `warn` returns. A
  value not given (an attribute's default, an emptied input, an entry
  past a tuple's end) is `NO_VALUE` or `Wire::absent()`. `Wire::constant`
  refuses NaN, and a test (`components/mod.rs`) finds any `f64::NAN` a
  component writes.
- An attribute the planner never looks up is refused: linking replaces
  with an error box any element carrying an attribute nothing read while the document was
  planned (`compile/stages/link/unread.rs`, ADR 0021), so an author's attribute never
  does nothing silently. Reading an attribute (`ctx.attr`, `d.attr`) is
  what accepts it; an attribute a renderer reads from the literal
  attributes instead, and the core never does, is declared in the block
  (`presentation { to }`) or, for one every type may carry, in
  [`PRESENTATION_ATTRS`](crate::components::PRESENTATION_ATTRS) (`components/mod.rs`).

The renderer for the new type is the prototype's
(`packages/doenetml-prototype/src/renderers/`), fed by a contract for the
type in the core's view (`crates/cells-core/src/view/`, ADR 0120) and its
actions in the bridge's `actions.ts`
(`packages/doenetml-worker/src/cells/`).
Mark every prop it requests `interactive` in the block (`value: attr(0.0) {
interactive }`; a list whose points it drags, `interactive: true`): these
are the document's inputs (ADR 0017), and the core refuses a request on any
other (ADR 0018), which the bridge's test
(`packages/doenetml-worker/src/cells/interactive.test.ts`) catches first. A prop an action writes instead is `written_by_action`. A
spec reaches a prop no renderer requests (a circle's `radius`) through an
input bound to it, `<mathInput bindValueTo="$c.radius"/>`, as a document
does; never mark a prop interactive for its spec. Mark every prop the
renderer reads `rendered` (a list whose points it draws, `rendered:
true`), a score a grader reads `score`, and a prop an action reads
`read_by_action`; a type drawn only in a graph, or nowhere, says so with
`renders: InGraph` or `renders: Never`. These are the document's outputs
(ADR 0019), and the bridge's tests fail on a contract's read of any
other cell.

### Checklist for a typical component

What an author writes for a new value, input, shape or container, as the
code stands (2026-11-09, ADR 0038 step 7). Its length is the measure of the
interface's size: an item a typical author meets that serves one type is a
candidate for a hook, or for removal.

**Every type**

1. A `component!` block in a family file: `tags`, `props` (each prop's
   source: `attr`, `children`, `computed`, `by_planner`, `aggregate`), and
   `planner: Props` or `Plan(plan)`.
2. One line in `component_types!` (`components/mod.rs`).
3. Prop flags for its renderer: `interactive`, `rendered`, and, where it
   applies, `written_by_action`, `read_by_action`, `score`.
4. A contract in the core's view (`crates/cells-core/src/view/`), its
   actions in the bridge's `actions.ts`, and a renderer in the prototype
   when no existing one draws it.
5. A spec beside it (`<file>.spec.rs`, included by `#[path]`), or the type
   in `WITHOUT_SPEC`.

**With a planner** (`Plan(plan)`)

6. `attributes { .. }`, each with its kind, read from the record.
7. `children:` when it reads its children.
8. Its wiring through [`PlanCtx`](crate::compile::api::PlanCtx) and
   `Props::PORTS`, and `ctx.warn` for what it cannot honor.

**By what the type is**

| A type that | Declares |
|---|---|
| copies with `$name`, or reads as its value | `flags: [copyable]`, `default_prop`, `reads_as` |
| holds a value | `text:`, `extend_value: Scalar(value)`, `expr_of` on a prop standing for an expression |
| is an input | `needs: Label`, `response:` when an answer may read it |
| is a shape | `renders: InGraph`, `flags: [located]`, `list { .. }` or `combined_props`, `sticky:`, `constrain_target` |
| is a container | `flags: [container]`, `structure:` when looked through, `scored: Skip` when scores skip it, `encloses: Graph(..)` for a graph's like |
| takes attributes a renderer reads | `presentation { .. }` |
| is a value a graph draws as a label | `anchorX: anchor(0), anchorY: anchor(1)` (ADR 0047), planned for it; `Wire::absent()` for each in a planner's `Props` |
| accepts the current core's spellings | `alternate_names { .. }` |

**Beyond a typical component** (one type's behavior, or the machinery's):
`roles`, `machinery`, `owner` and `flags: [owned]`, `not_extendable`,
`rewrite`, `settle`, `submit`, `numbered`, `counted`, `gate`,
`inner`, `item`, `structural`, `static_count`, `scored: Item(..)`
and `Aggregates(..)`, `extend_value: Point(..)`, `Expr(..)`, `List`,
`Attr(..)` and `Children`,
`encloses: Sticky(..)`, the prop option `infinite`, `expr_when`.

The baseline: 5 items for every type, 3 more with a planner, 20
declarations by what the type is, and 19 beyond a typical component that
sit in the same block, which an author reads past. ADR 0039 (proposed)
shrinks the last to 5.

## Add an operator

Add one entry to `scalar_ops!` in `program/scalar.rs` (ADR 0016) giving its
inputs (at most two, so an instruction stays 16 bytes; a literal is an
input, a constant), its evaluation, and its inverse, declared `exact`,
`projection` or `drops`. An operator that reads more is a vector one
([`VecOp`](crate::program::VecOp), as `Clamp` is), whose inputs a program parks in its operands. The macro (`program/ops.rs`) generates the
[`Op`](crate::program::Op) and [`OpSpec`](crate::program::OpSpec) variants and every match arm. The tests in
`program::scalar::inverses` check each inverse against what its entry
declares, over a fixed table of values for each input,
and that it writes only an input it declares ([`OpSpec::writes`](crate::program::OpSpec::writes), ADR 0018:
an `exact` or `projection` inverse its first, a `drops` one none). The
compile finds what a student can write by those declarations, so a vector
operator declares its own in [`VecOp::writes`](crate::program::VecOp::writes), the last column of the table
in `program/vector.rs`, checked by the `writes` tests there.

A document reaches an operator through a component's prop table or planner,
or through math lowering (`build/expand/math.rs`). Operators over several
cells are `VecOp`s in `program/vector.rs`.

A component type that is an operator over operands that may be
expressions (`<abs>`, `<sum>`) is numeric or symbolic by its operands'
types (ADR 0043): its planner wires an `expr` and a `value` through
`components/operators/over_math.rs`, the operator over numbers for the one
and the engine's operator, spelled as text over the operands
(`PlanCtx::operator_expr`) and finished by a `Post`, for the other.

## Change how a request inverts

Scalar inverse rules are [`Op::invert`](crate::program::Op::invert), vector rules [`VecOp::invert`](crate::program::VecOp::invert). The
engine that orders requests and keeps point groups together is
[`tick::invert`](crate::tick::invert) (`tick/invert.rs`).
