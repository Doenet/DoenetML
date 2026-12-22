# Cells core — Domain Glossary

The cells core is a DoenetML core organized around data (cells) rather than
around the components an author writes. This file defines the canonical
vocabulary. It is a glossary only; design decisions are recorded in
`docs/adr/`.

The terms are in two levels:

- **Core concepts** are what every contributor needs. Read them in order:
  each definition builds on the ones before it, and names the entry to
  look ahead to where it must use a later term.
- **Specialized terms** belong to one part of the core or one mechanism.
  They are in alphabetical order; look them up as you meet them.

The last section explains the references the docs use: ADR numbers,
plans, the principles' decisions and rules, and sweeps.

## Core concepts

**Component** — One instance of a DoenetML tag in a loaded document, such as
a `number`, a `numberInput`, a `graph` or a `point`. A component has props
and an identity that the renderer uses, but it computes nothing itself.

**Component type** — What a component is: `point`, `number`, `section`
(`ComponentType`), together with its props and where each prop's value
comes from. One component type may have several tags: `section`, `problem`
and `example` are all of type `Section`. A component type is not a *value
type* (number, math or text), which is the kind of value a cell or prop
holds.
_Avoid_: kind (the current core and DoenetML's docs say component type)

**Prop** — A named value of a component, such as a point's `x`. A prop maps
to one cell or to an ordered list of cells: a point's `coords` maps to its
`x` and `y` cells. Props only name cells; they are not nodes of the
dependency graph.

**Cell** — One double-precision (`f64`) value in the document's state. All
of a document's state is a single flat array of cells, and the cells are
the nodes of the dependency graph. A cell's number may represent an
integer, a boolean (0 or 1), a string id or a handle into the symbolic
engine. Whether the cell holds a number, a text or a math value is its
**value type**. The value type is the port type that the compile inferred
for the port that defines the cell (see **Port**); aliasing never changes
it (ADR 0032). The core reads the value type when a request arrives or
when state is saved, never while a tick recomputes.

Every cell is in one of three classes: essential, constant or derived
(defined below).

**Operator** — A function that computes a derived cell from its input
cells, such as `Add` or `Round`. Any operator may also have an inverse,
which turns a request on its output into requests on its inputs. Operators
enter a document through components and through math text. A reference
that copies a value unchanged is not an operator; it is an alias.

**Instruction** — An operator bound to its input cells and to the cell, or
consecutive cells, that it writes. The program is the list of instructions
in schedule order.

**Alias** — Two props that are equal by construction share one cell. This
happens for a reference such as `x="$p1.x"`, and for an extend such as
`$p1`. Aliasing is decided from the document's structure when it is
loaded, never by comparing values.

**Essential cell** — A cell with no dependencies, which a student's action
can write (ADR 0018). A student's action is a request, which reaches the
cell through inverses, or a submit or trigger action. Essential cells are
the only cells a write can finally change. Together with the seed, their
values are the minimum independent data that recreates the document's
state. An essential cell starts at its given value (an attribute's value
or the type's default). A given value that nothing a student does can
reach is a constant instead. The compile decides which given values are
essential, once, per template slot, from the source.

**Constant** — A cell whose value depends only on the source, the seed and
the scope it is in (ADR 0028). No tick changes it, and no rebuild changes
it while its scope still exists. Constants include:

- every given value no student's action can write (ADR 0018), such as a
  point's default `hide` or the values of an element under a literal
  `fixed`;
- an operator's constant: a factor, clamp bounds or an exponent.
  Operators carry no literals, so each constant is an input like any
  other, written `Arg::Const` in a plan and `(value)` in a type's table;
- an expression written in the document (a math handle);
- an iteration's index;
- the shared NaN cell that a missing referent names;
- the outputs of a fold.

A **document constant** is the same in every instance of its template
slot, and has a cell in the constant pool. A **scope constant** also
depends on its scope, so each build makes its cell. Examples are an
iteration's index, a `<selectFromSequence>` pick, and a fold over its draw
and its parameters (ADR 0037). The check marks every port that is a
constant, of either kind (`PortAttrs::CONSTANT`, ADR 0037). Such a port is
read only through stable references and is never a counted value, and if
it is computed, every flag that holds it is itself a constant.

The constants are the first cells of the array (`..n_const`), starting
with the constant pool. A constant has no producing instruction and no
essential key, and a request that reaches a constant is dropped. When the
load is pruned, a constant that nothing live reads gets no cell (ADR
0019). The dead cell is itself a constant, outside the pool.
_Avoid_: fixed cell (*fixed* is the attribute, whose effect is a hold)

**Derived cell** — A cell whose value an operator computes from other
cells. It is never written directly: a request on a derived cell is
inverted, through operators, until it reaches essential cells. A derived
cell that nothing live reads is dead, and a pruned load gives it no cell
and no instruction (ADR 0019).

**Request** — A renderer's request to set a cell to a value. Requests are
addressed by cell. The core accepts a request only on an *interactive*
cell, which is a cell of a prop that some component type's definition
marks interactive (ADR 0018). A request on any other cell is refused and
reported as dropped. The core resolves an accepted request by inverting it
through operators until it reaches essential cells, and then recomputes.

**Inverse** — The rule an operator uses to turn a requested output value
into requested input values. Most operators write one input, their first
argument; a fan-out inverse writes several. Each operator declares which
inputs its inverse may write (`OpSpec::writes`, ADR 0018); this is how the
compile finds the essential cells. A request is dropped when its inversion
is undefined for the current values (division by zero), or when it
reaches only constants: a derived cell that no input reaches has only
constants among its ancestors.

**Action** — Something a student does that the core carries out itself,
in one tick. `submit` copies an answer's responses into its `submitted`
cells and counts the submission. `trigger` sets the target of each
`<updateValue>`. The props an action writes are marked *written by
action*, not interactive, so no renderer can set them directly (ADR 0018).

**Tick** — One run of the core in response to a request or an action. A
tick resolves the requests to essential cells, recomputes the derived
cells and reports which cells changed. What a tick reports is its **tick
outcome** (`TickOutcome`): the changed cells, the dropped requests, and
whether the document was rebuilt.

**Renderer** — The view layer as a whole. It draws the document from the
components' props and turns what a student does into renderer actions. It
is DoenetML's prototype renderer, which the other cores share. It sees the
document in their vocabulary, through the bridge, and never sees cells. A
second renderer, `packages/cells-viewer`, read cells and the component
table directly (ADR 0001). It was kept to compare the two, and removed in
December 2026 (ADR 0020). The code that draws one component type is a
**component renderer**.
_Avoid_: renderer for a single component type's view (say component renderer)

**Bridge** — The code between the core and the renderer
(`packages/doenetml-core/src/cells/bridge/`). It turns the component table, and
the cells each tick changed, into the components' props as the renderer
reads them. It turns each renderer action into requests or an action. Its
element ids follow the components' stable identity, so a rebuild reaches
the renderer as updates, not as a new document.
_Avoid_: adapter, translation layer

**Output** — A cell whose value leaves the core (ADR 0019). An output is
either a prop that a component renderer reads, of a component that is
*rendered*, or a score that a grader reads (the document's and an
aggregating section's `creditAchieved`, an answer's `credit`). A component
type's definition marks the first kind `rendered` and the second `score`.
A component is rendered when the children lists reach it from the
document and its type's rule (`Renders`) allows it where it is. An
`<award>`, or anything inside a `<setup>`, is never rendered; a line is
rendered only inside a graph. A dynamic `hide`, or a case that is not
active, leaves a component rendered.

**Live cell** — A cell the document must compute. A cell is live if it is
a root (an output, or a cell the core reads itself; see **Root**), or if
some root reads it, through aliases and through every input of the
instructions that compute it. Every essential cell is live. The compile
finds the live template slots once, over the template graph, and records
them as a port attribute (`PortAttrs::LIVE`) that every build reads.

A cell that is not live is **dead**. A load with `LoadOptions::prune` on,
which is the default, gives a dead value no cell: every prop that would
name it names the single **dead cell** instead, a constant NaN that
nothing computes. When the load is not pruned, every cell is computed and
`Document::is_live` says which are needed.

**Template** — The part of the source that the build stamps once per
scope: the document itself, the body of each repeat, and each branch of a
choice. The compile makes each template once from the DAST: its elements,
the sources of their props, and their references as paths relative to the
nesting of templates. Templates exist only while building; the renderer
never sees them.

**Element** — One tag as the compile sees it: an entry of a template
(`ElemId`), with its node in the DAST, its component type and its name.
The build stamps each element into one component per scope, so an element
inside a repeat's template becomes one component per iteration. The
compile works with elements; the build and the document work with
components.

**Scope** — A region in which names are looked up. The document is scope
0, and every iteration of a repeat is a scope. A name inside a repeat's
template exists once per scope, so `p` in iteration 3 is `$r[3].p`. A bare
`$p` is looked up from the referring component's scope outward. Scope ids
stay the same for the life of a document.

**Iteration** — One instance of a repeat's template, identified by its
position, counting from 1. The essential keys of an iteration's cells
include that position.

**Compile** — The stage that runs once per load (ADR 0015). It turns the
source into templates and their plans, then checks them over the template
graph. Every element that cannot be built is replaced by an error box.
Its product, `Compiled`, is what every build stamps. It depends on the
source alone, not on the seed (ADR 0014).

**Compile stages** — The compile's steps. Each reads only what earlier
stages made (ADR 0027, ADR 0029). In order:

1. *Lint*: the rules that need nothing but the DAST, such as the
   accessibility rules.
2. *Outline*: every element, template and name. Outlining also decides
   what a reference reads of each element when the element's own source
   decides it (a `<math>`'s type, what a `<collect>` collects), and makes
   the clones of a container copy, of which a bare `$p` of a container is
   one (ADR 0093).
3. *Parse*: every `<math>`'s text, parsed once.
4. *Plan*: every element's plan, made from the source and from what
   outlining and parsing produced, never from another element's plan.
5. *Link*: what ties plans together once all are made: the shared state,
   and replacing with an error box every element that reads one that was
   replaced.
6. *Seal*: what reads every plan without changing any: choice interfaces,
   arity, keys and slot offsets.
7. *Share*: equal derived computations made into one cell (see **Shared
   computation**).
8. *Check*: see **The check**. It makes no program (ADR 0035, ADR 0032).

These steps are called stages, not passes: a *pass* is one build while
the iteration counts settle.

**Plan** — What the compile records for each template. For each port it
records the port's *source* (`Source`, ADR 0032), which is one of:

- a *leaf*: a given value, a constant or a scope constant;
- a *dataflow expression* over other ports: an alias, an operator, a
  lowered math, a symbolic template or an aggregate;
- a *scope specialization*, which chooses between two sources by the
  scope the template is stamped in.

For each reference it records a *reference plan* (`RefPlan`). This is a
path of steps that lead up through templates, to a child element, into a
repeat's iteration, into an item of a collection (a collect's, a point
list's, a select's picks) or through a choice's interface name. The path
ends at a port of the type it reaches. Planning decides each step's kind
from the outlined table. Expansion turns plans into slots for each scope
by walking arrays; it never compares names.

**Port** — One value of an element's wiring, as its planner names it (ADR
0032). A port is one of: a public prop of its type's table
(`Props::PORTS`); a coordinate of one of the points of its list
(`ElemWiring::item`); or a *hidden port*, which holds a helper value the
planner made (`ElemWiring::hidden`). A planner gets a port only from the
wiring, never by computing a number, so no planner works out where a
value sits. The build numbers an element's ports into its slots in the
wiring's order: the table's props, then two for each point of the list,
then the hidden ports.

Every port has a **port type** (`PortType`, ADR 0032): number, text or
math. The compile infers it once from the port's source and the ports it
reads (`compile/stages/seal/types.rs`). Every build reads it to decide
what the port's cell holds, whether a `<math>` is a math cell, and which
reference inside math text is a math leaf. A reference inside math that
names a value of several cells has a **leaf shape** (`LeafShape`, ADR
0089): a tuple, or a list of tuples, in the expression.

Every port also has **port attributes** (`PortAttrs`, ADR 0032 step 8,
ADR 0036): what the check found about it, which every build reads. There
is one bit each for writable, live, counted value, document constant and
constant (ADR 0037). They are stored by template slot, in the check's
table for each template (`Checked`), beside each `<select>`'s
`numToSelect` as the check evaluated it.
_Avoid_: slot (a slot is the build's numbering of a port)

**Slot** — At build time, one port of one component, before aliases merge
slots into cells. The build numbers each element's ports in the order of
its wiring. A *template slot* is the same position within a template,
shared by every instance of the template; essential keys use it.

**Template graph** — The graph the compile's check builds to reason about
every iteration count and every load-time choice at once
(`compile/graph/`, ADR 0032 step 8). It stamps every live template once,
from the plans alone: one iteration stands in for all the iterations of a
repeat, and every option of a select and every case of a conditional
content is stamped. It has a node for every port and an edge for every
read, and each edge is labelled with how the read moves between
iterations (`Coord`). The check finds the document's errors, cycles,
structural depth and port attributes on this graph and then drops it; no
build reads it (ADR 0036).

**The check** — The compile's last stage (`compile/stages/check.rs`, ADR
0012, ADR 0014). It builds the template graph and uses it to find every
error the document can have at any iteration count: elements that cannot
be built, dependency cycles, the structural depth, and load-time choices
that some draw cannot make. It also computes each port's attributes,
which every build reads. When an element cannot be built, it is replaced
by an error component and the compile runs again. Not the same as the
type check of ADR 0105 (see **Check (ADR 0105)**).

**Build** — One run from the compile, the session and a set of iteration
counts to cells, a program and a component table. Its steps are:

1. *Expand* stamps the templates into components and slots, and
   *resolves* each reference to a slot.
2. *Define* merges aliased slots into the cells they will share, orients
   the author's operators, and classifies every cell (essential or not,
   live or dead). What a cell *is* is decided here or earlier.
3. *Emit* numbers the cells and binds operators to them as instructions.
   It reads nothing about the document's structure (ADR 0035).
4. *Schedule* orders the instructions.

A *load* is a compile followed by builds until the structure *settles*.
A *rebuild* is builds until it settles again.

**Session** — What survives every build of a document (ADR 0015):

- the scope table;
- every essential value, by key, and which of them a student touched;
- values kept for scopes not yet stamped;
- strings created while the document runs;
- the seed;
- the symbolic engine, with the handle of each constant expression;
- the constant pool (ADR 0028).

A build reads the session and returns the next one. Saved state is the
touched part of the session, written out.

**Rebuild** — Making the cell array, program and component table again
from the document when its structure changes, for example when a
repeat's iteration count changes. A rebuild happens inside the tick that
changed the count, and must fit the same interactive time budget as any
other tick. Essential values survive a rebuild through their essential
keys. Document constants keep their cells in the pool, so a rebuild makes
only scope constants, folds, and essential and derived cells again (ADR
0028). See ADR 0004.

**Structural cell** — A cell whose value determines the document's
structure, such as a repeat's iteration count. A change to a structural
cell causes a rebuild.

**Diagnostic** — An error, warning, info or accessibility finding about
the document: a kind, a code, its arguments and the DAST node it is
about. Diagnostics depend only on the document's text. The compile's
check finds them over the template graph, and `diagnose`, which the
language server calls, returns the same list a load reports. A tick never
produces a diagnostic (ADR 0013).

**Error component** — The `_error` component that the compile puts in
place of an element that could not be built. It has no name, no children
and no cells. Its DAST node points to its diagnostic in the load's list.
The rest of the document is built around it (ADR 0013). The renderer
draws it as an error box.

**Error box** — The box the renderer shows for an error, so that an author
cannot miss it (DIAGNOSTICS-1.2). An element that cannot be built is
*replaced by an error box*: the compile turns it into an error component,
which the renderer draws as an error box. Every other error gets an error
box placed instead of, before or after the nearest shown component
(`Document::error_boxes`, `document/error_boxes.rs`); an error about the
whole document, which names no node, has none. Older docs and identifiers
say an element is "boxed" (`Boxes`, `box_in_place`); that means it is
replaced by an error box.

## Specialized terms

**Abstract build** — A historical term. Before the template graph
existed, the check ran a build through a view that folded every iteration
of a repeat into one. The template graph replaced it (ADR 0032, step 8),
but some ADRs and comments still mention it.

**Aggregate** — A port whose source is an operator over the ports of a
collection (`Flow::Aggregate`, declared in a type's table as
`aggregate(op, collection)`). Examples are the document's and a section's
credit, a section's number, and the count of a collect or a polyline. The
build computes it from the tree it stamped (`build/expand/aggregate.rs`),
and the template graph makes it over its templates
(`compile/graph/aggregate.rs`), by the same walks (`src/aggregate.rs`,
`AggregateTree`). Nothing overrides an aggregate, and a copy gets its own. An aggregate over
a collection that crosses a repeat is a counted value.

**Alternate name** — The current core's spelling of a prop, accepted in
references so that its documents resolve unchanged: `$c.centerX1` is
`$c.centerX`.
_Avoid_: alias (an alias is two props sharing one cell)

**Analysis**, **fact** — An *analysis* works out what the core can know
about a value or a cell beyond its type, so that it can build something
smaller or faster. What an analysis finds is a *fact*: how a port is held
(`PortType`), whether it is numeric or symbolic, how many cells it has,
whether it is writable, whether it is constant (ADR 0105). Facts can be
erased: if every analysis answered "don't know", the same documents would
load with the same diagnostics and values. An analysis raises no
diagnostic for the author, and a fact that disagrees with a type is a bug
in the core.
_Avoid_: refinement (a refinement type is a checked type); type, for a fact

**Author type** — What a component, an entry or a reference *is*, in words
an author would use: a tag (`math`, `point`; all content is one type), a
list of a type, or a tuple (`AuthorType`, ADR 0076). It is decided from
the DoenetML alone, and is the same in every variant. Three relations
connect author types:

- *is a*: an integer is a number, and a number is a math;
- *stands in as*: an input stands in as its value;
- *converts to*: a text converts to a number.

`fit` decides whether a value of one type is accepted where another is
wanted. Anything finer, such as how the value is held, how many cells it
has, or whether it is currently numeric, is a *fact*, never a type.
_Avoid_: value type, for this (a value type is how a cell holds a value)

**Branch** — One alternative of a choice: a `<case>`, `<else>` or
`<option>` and the content inside it. Like an iteration, a branch is a
region in which names are looked up.

**Branch interface** — The names a choice exposes to the rest of the
document: those that every branch declares, with types that join (a
number beside a math is a math). Everything else in a branch is private to
it. A conditional content with no `<else>` has the names every case
declares, the missing value while no case is shown. `$cc.x` is legal only
if `x` is in it, and so is a bare `$x` that finds the choice: the name
table registers a conditional content's branch names, and a select's that
picks one, at the choice's ancestors (CHOICES-1.5). A reference that
names one some branch lacks, or whose types don't join, is an error there
(`e0093`, `e0094`); the compile's seal stage checks the planned types. A name inside an interface name is a path: `$cc.h.P` names
the `P` inside each branch's `h`, and is legal when every branch has one,
of one type. A choice whose content feeds a typed parent (a `<math>`, a
`<function>`) must produce that same type from every branch.
_Avoid_: mirrored branches (the interface is the rule; branches may otherwise
differ freely)

**Build-time variety** — Complexity in a component's inverse that comes
from the many ways an author may specify the component: a line by two
points, by a point and a slope, or by an equation. In the cell model, each
way is a different chain of operators chosen when the document is built,
so the variety never reaches an inverse.

**Capped list** — A list prop whose number of entries follows a value at
tick time (ADR 0041, decision 2, "a dynamic sequence"). It has as many
entries as its cap, which the type determines (two where a circle meets a
line). Its **live length** is a prop of the type's table; the entries
past it hold the missing value, and their rows are hidden by the list's
own **hide sequence**. It has one cell per entry, with no name (ADR 0086).
A list whose count has no cap stays inside the math handle instead, and
`[k]` on it is a projection (`$mi[2]`).

**Check (ADR 0105)** — The checks that decide what a document means and
what its author is told, from the written form alone: tags, attributes,
literals, names, `extend` and the component types' declarations (ADR
0105). The *type check* judges author types (`fit`). A *well-formedness
check* is a rule about the written form that is not about types. For
example, `cells-no-entry` requires a literal index into an element written
with its entries to name one of them. A check reads no fact. Not the same
as the compile stage called *the check*.
_Avoid_: semantic analysis (an analysis here is never a check)

**Choice cell** — The cell holding the index of a reactive choice's active
branch: the first branch whose condition holds. It is an ordinary derived
cell, not a structural one.

**Classify** — To decide, for every value slot, whether it is essential, a
constant or derived (ADR 0018, ADR 0028). The check classifies every port
once, over the template graph, and every build reads the result as port
attributes. Docs and comments also use "class" as a verb and "the
classing" for this. `LoadOptions::classify` off (tests only) makes every
given value essential.

**Collection** — A set of components around an element, which the compile
describes and the build makes concrete (ADR 0032). Examples are the scored
items under an element, the sections among its siblings and through it,
and the components of a type under what a collect gathers from. A
collection reaches through containers, repeats and choices, with a *gate*
for each choice branch (a case's `active`).

**Combined prop** — A prop made of several single-cell props of the same
component, read together. A point's `coords` is its `x` and `y`, and a
circle's `center` is its `centerX` and `centerY`. A combined prop has no
cells of its own.
_Avoid_: view (the renderer is the view layer, and `View` is the build's
structure view)

**Component table** — The table of components, stored by column: each
component's type, name, parent, children, the referent of a reference,
and the cell index of each prop. The bridge reads it directly, as it reads
cells. It replaced an earlier serialized render manifest.

**Constant pool** — The session's cells for its document constants, for
operators' constants, and for the missing-referent cell (ADR 0028). The
pool has one cell per distinct value, keyed by value type and bits, at the
front of every build's cells (`Session::pool`, `Document::n_pool`). Where
a build would make a cell for such a value, it uses the pooled cell, and
it appends any value the pool lacks. So the pool only grows, and a
document constant keeps its cell index across rebuilds.

**Copy** — `<T copy="$x"/>`: an extend that shares nothing. It is as if
x's DoenetML were written again where the copy is. Its given values start
where x's are written, its random draws are its own, and a reference
inside the copied part names the copy's counterpart, while a reference to
something outside it keeps its referent (ADR 0056).

**Copy with state** — `<T copyWithState="$x"/>`: a copy whose values are
seeded from x's where an extend would share them, so it starts from x's
state and keeps x's random choices (ADR 0056).

**Counted value** — A value a build counts from the structure it stamped,
which therefore follows the iteration counts (ADR 0028). Examples are a
collect's count of items from a repeat, a section's number after a
repeat, and the credit of a section whose answers are all inside repeats.
It is a derived cell in every build, holding the number that build
counted, and never a constant. The compile's check finds which template
slots hold one and records it as a port attribute (`PortAttrs::COUNTED`),
because a build at a count with nothing to count cannot tell.

**Cycle** — A dependency loop among cells at any iteration count the
document can reach, not only at the count it loads with. A cycle is
rejected at load time (ADR 0012).

**DAST** — The parsed DoenetML source, as `@doenet/parser` produces it.
The core loads it, as JSON or in the binary wire format, into a `Dast`:
flat arrays of nodes indexed by `NodeId`, and one string table
(`dast/`).

**Document seed** — The one random seed a document is loaded with. Each
load-time choice draws from its own stream, derived from the seed, the
choice's stable key and its scope. So a choice draws the same way wherever
it is rebuilt, and in every version of the document that keeps its key.
An extend draws what its referent drew, unless it gives a parameter of the
draw (ADR 0059). A copy makes its own draw, and a copy with state takes
its referent's (ADR 0056).

**Dropped request** — A request that changed nothing and is reported back
in the tick outcome (`TickOutcome::dropped`). A request is dropped when it
is on a cell that is not interactive, when its inverse is undefined for
the current values, or when it reaches only constants.

**Dynamic index** — An index that reads a cell: `$r[$n].p.x` (ADR 0032),
`$P[$k]`, `$l.points[$k]` (ADR 0041). The step keeps every item of the
collection, and a value read through it is a *choose* over the items'
values by the index cell. The result is NaN unless the cell holds an
integer from 1 to the count; an index is never rounded. The choose's
inverse writes the item the index cell names. A select's pick comes from
the seed, so its index is never a cell.

**Encloses** — What a component changes about the place of its
descendants, declared on its type (`Encloses`, ADR 0038). A graph
encloses: what is drawn only in a graph is drawn inside it, and its bounds
are the view. A sticky group encloses: its members snap by its threshold.

**Entry step** — `[k]` after a port, applied to the sequence of cells the
port holds (ADR 0041, `EntryIndex`): a point's coordinates, a combined
prop's parts, a list's points. A literal index in range is planned as the
entry's own port. An index that is a cell, or one that names nothing
(`$P[3]` on a two-dimensional point, `$P[0]`, `$P[2.5]`), is an entry step
that the build applies after the port's cells: a choose, or the missing
value.

**Essential key** — The identity of an essential cell, independent of its
index: the scope it is in and its slot within that scope's template
(which element, which prop). Which elements are replaced by error boxes
is decided at load (ADR 0014), so the slot is the same in every build.
Essential values are kept by key across rebuilds, so an iteration that
disappears and comes back returns with its last values. Saved state names
a cell by its stable keys instead, which no session order and no ordinary
edit changes.

**Evaluator** — The strategy that recomputes derived cells in a tick
(`Recompute`, `tick/eval.rs`): either every instruction in schedule order,
or only the instructions downstream of the cells that changed (the dirty
closure). Both give the same values.

**Expression prop** — A prop that represents an expression when it holds a
math value: inside math text it is read as the expression, not as its
value (ADR 0038). Its declaration says where the expression is and which
prop says that there is one: `expr_of: expr` on a `<math>`'s `value`,
`expr_when: submitted` on an answer's `correct`.

**Extend** — The component a component-level reference produces:
`extend="$p1"`, a bare `$p1`, or the clones of a container extend. An
extend may override individual props with attributes (`<point
extend="$p1" y="3"/>`). Overridden props get their own cells, and the rest
stay aliased to the referent's.

**Fan-out inverse** — An inverse that turns one requested output value
into requests on several inputs at once: a circle's radius moves both
coordinates of its through point. Each of those requests is then inverted
on its own.

**Fold** — An instruction whose inputs, and the flags that hold it, are
all constants made in its own scope or a scope around it. A build
evaluates it once, at its end (ADR 0028). Its outputs are constants, and
the program keeps no instruction for it. Each build decides its own
folds; a counted value never folds. `LoadOptions::fold` off, in tests,
keeps every instruction.

**Function iterates** — A function applied repeatedly to an initial value
(`<functionIterates>`). It is built as a repeat whose iteration `k` holds
one tuple: the initial value for `k = 1`, and otherwise the function
lowered over the cells of iteration `k - 1`. The number of iterates is its
structural cell.

**Gate** — The product of the `active` cells of the cases around a
component: 1 while every one of those cases is chosen. A built branch's
content exists whether it is shown or not. The current core gets some
behaviour from inactive content not existing (credit that skips its
answers, section numbers that skip its sections); this core gets it by
multiplying in a gate. `hide` is not a gate.

**Given leaf** — A port whose value is given rather than computed (ADR
0032): an attribute's literal, the children's value, or a parameter's
default. What gave it is its identity (`GivenId`: the attribute and which
of its leaves, the children, or the parameter). An extend shares with its
referent every given leaf whose attribute it did not write: the extend's
port aliases the referent's port with the same identity, across scopes
too. A hidden port that holds a given leaf is saved under the name of its
identity (`_radius`).
_Avoid_: shared state (what the identity replaced: a name a planner had
to declare and put on every leaf)

**Given value** — A value the source gives a prop, by an attribute or the
type's default (`Source::Given`). It is essential when a student's action
can write it, and a constant otherwise (ADR 0018).
_Avoid_: literal (a literal is text written in the source)

**Hold** — What `fixed` (or `fixAxes`) puts on an element. While any of
its flags is nonzero, every cell of the element refuses requests
(`Program::holds`); values computed forward are not affected. A literal
`fixed` holds by a constant flag, so classification makes the element's
values constants. If a held element's slot would otherwise share another
element's cell, it gets a cell of its own (`OpSpec::Copy`), so that the
hold applies to it and not to the other element. A reference to a held
element shares its cell and is held with it. An element's `fixed` is its
own, or else that of the nearest container (ADR 0022). `fixLocation`
holds a *located* type (one whose every value is a location: the geometry
types) the same way. A hold is not a gate.

**Input** — What a student can act on (ADR 0017): an element with a prop
that its definition marks *interactive* (one a renderer may request) or
*written by action* (an answer, an `<updateValue>`, ADR 0018), or a
select. An input's *domain* is the set of values a request on it can
take: any value of its type; inside a graph, the bounds the author set; a
choice input's choices, in order; a select's options.

**Input signature** — For each input of a document, computed from its
source alone (ADR 0017): its interactive props, its domain, and its
*derivation*. The derivation is a hash of everything that decides what the
input shows and whether it exists or can be acted on, named by stable keys
and literals, never by cell indices. Because the derivation names each
essential cell the input reads, it also fixes the cells the input writes.

**Interactive** — Of a prop: one a renderer may send a request to, as its
component type's definition marks it (ADR 0018). The core accepts a
request only on a cell of an interactive prop; see **Request**.

**Iteration count** — The structural cell that holds how many iterations a
repeat has: the floor of its driving value, clamped between zero and the
repeat's cap. A value that is not a number counts as zero.

**List prop** — The one prop of a component type that holds entries. The
entries are read the same way however they are stored (`$c.throughPoints`,
`$c.throughPoint2`, `$l.points[2].x`). An entry is either a point (two
cells) or a value (one cell, such as a `<numberList>`'s `numbers`, ADR
0041); `ComponentType::list_width` says which. A list of points is one of
two kinds:

- As many points as the element was given (a circle's `throughPoints`, a
  polygon's `vertices`). These are stored after the props of the type's
  table. The list's length is the element's prop count minus the table's,
  so it needs no cell of its own, and a point past the end is the missing
  value (ADR 0016).
- A fixed number of the table's own props: a line's `points` are `x1`,
  `y1` and `x2`, `y2`.

**Load-time choice** — A choice made once, while the document is built,
from the document seed: a `<select>` and its relatives. Branches that are
not chosen are never built into the document; they have no cells and no
components. The check stamps every branch into the template graph (ADR
0014). What a load-time choice chose does not change while a student
works. Its parameters (`from`, `to`, `step`, `exclude`, `numToSelect`) may
read any constant, and nothing a tick writes (ADR 0037). A `<select>`'s
`numToSelect` must be a document constant, and its weights must be
literals. The check evaluates the parameters (see **Range**) and rejects
a choice that some draw or some scope could not make.

**Local inverse** — An inverse that uses only the operator's own inputs,
their current values and the requested value. Every inverse in the core
is local. The only other thing a request needs is the realized value of
the points requested with it (see **Point group**, **Lookahead**), never
state saved from an earlier tick.

**Lookahead** — Finding out, during inversion, what value a cell would
actually take if a given value were requested of it. The request is
inverted on a scratch copy of the cells, and the affected instructions are
evaluated forward. No cell is written and no tick runs. The request
engine uses lookahead on a point group to learn which points are
constrained before it queues the rest.

**Lowering** — Replacing a `<math>` whose leaves are all number literals or
number-typed components with numeric operators at build time, so that it
never becomes a math cell. Constant math text that is not a number as
written (`6/2`, `pi/2`) is instead kept as written, in a math cell (ADR
0043). Lowering is decided at build time, never from values at run time.

**Made** — Of a copy with state: it has taken its snapshot of x. A copy
that is shown when it is built is made then. A copy inside a case that is
closed when it is built is made in a follow-up of the tick that first
opens the case. Saved state records which copies are made (ADR 0056).

**Math cell** — A cell whose value is a handle into the symbolic engine
rather than a number. A math cell may be essential (a `mathInput`'s
expression), a constant (an expression written in the document) or
derived (the result of a symbolic instruction). Operators on math cells
are in the same program and schedule as numeric operators.

**Missing** — The value of a reference that names nothing (no referent,
an ambiguous name, an index past the end), and of anything computed from
such a reference. It is `program::MISSING`, a NaN distinguished from a
computation's NaN by its bits, and shown as `＿` (ADR 0046). Any
comparison with it is false.

**Missing referent** — An indexed reference that names no component or
entry: `$r[32]` when there are ten iterations, `$r[2.5]`, `$P[3]`. It
resolves to the shared constant NaN cell. After a rebuild that creates
iteration 32, it aliases the real cell.

**Named sequence** — An additional sequence that a list declares over its
element's own ports, one cell per entry, public under its name: a
shuffle's `componentOrder`, a tally's `categories`, a multivariate
sample's `means` (ADR 0053, ADR 0086).

**Operator over math** — A component type whose value is an operator over
operands that may be expressions: `<abs>`, `<sum>`, `<round>` (ADR 0043).
It is numeric, its operator applied to numbers, when type inference
proves every operand a number. Otherwise it is symbolic: a math cell
(`expr`) holding the engine's operator over the operands, which its
`value` evaluates. `forceSymbolic` and `forceNumeric` override this. It is
decided for each element when the document is compiled, never from values
at run time.

**Parse arena** — The build's arena of math text parsed into expressions
whose leaves are references. It decides lowering, and gives a line's
equation its coefficients. It is never used during a tick.
_Avoid_: expression arena (it named both of the above)

**Pass** — One build during a load or a rebuild. A load runs builds until
the structure settles, and each of those builds is a pass; the structural
depth bounds how many there are. The compile's steps are called stages,
not passes.

**Planner** — The function a component type provides to plan its
elements: from an element's record, it gives every port of the element a
source (ADR 0034). It reaches the compile only through `compile::api`,
and never reads another element's plan (ADR 0029). See
`docs/guide/component.md`.

**Point group** — Points requested together in one tick: a drag of a whole
shape from the renderer, or the points that one inverse moves at once.
When a constraint holds back some, but not all, of the group's points,
the request engine moves every point of the group by the same shift, so
the group keeps its shape. This is a soft preference about dragging, not
a rule about the document: the same requests sent one at a time move only
the points they name. See ADR 0006.

**Point list** — A `<list type="point">` (formerly `<pointList>`). It is
either a static sequence of its own points, given as pieces (`(1,2)`),
references, authored points or other point lists' points, each entry a
row; or it extends a list prop of points (a line's `points`, a polygon's
`vertices`), with one point per item, each aliasing the item's cells.

**Presentation attribute** — An attribute that a renderer reads from the
document's literal attributes (a `styleNumber`, a `<ref>`'s `to`) and
that the core never looks up. It describes how a component is shown,
which is document text, not state. It is declared in
`PRESENTATION_ATTRS` (for every type) or in a type's
`presentation { .. }`. Every other attribute an author writes must be
read by the core while the document is planned; otherwise its element is
an error component (ADR 0021).

**Projection inverse** — The inverse of an idempotent operator (`Round`,
`Floor`, `Clamp`): the requested output value is passed through the
operator itself, and the result is requested of the input. See ADR 0003.

**Prune** — To give no cell to a value that nothing live reads. A load
prunes by default (`LoadOptions::prune`); see **Live cell**.

**Range** — What the check's constant evaluator gives a constant port
(ADR 0037, `compile/graph/eval.rs`): an interval `[lo, hi]` of `f64`, or
⊤, meaning any value, NaN included. A document constant's range is its
one value, computed by the operators' evaluations (with an engine of the
evaluator's own for a math constant). A scope constant's range contains
its value in every scope: an iteration's index ranges over its repeat's
count, and a draw over `[0, 1)`. An operator applies its range rule
(`range` in `scalar_ops!`, `VecOp::range`), which may be wider than the
values it actually produces, but never narrower.

**Reactive choice** — A choice that a cell decides, and that can change on
any tick (`<conditionalContent>`). Its active branch can change without
the meaning of the document's names changing. A branch that becomes active
again returns with the state it was left in. Every branch is built, each
in a case whose `active` cell says whether it is shown. An interface name
chooses among the branches' cells, so a change of branch is an ordinary
tick, never a rebuild.

**Realized value** — The value a cell actually takes after a request. It
differs from the requested value when a projection inverse is on the
chain, as with a snapped point. Lookahead computes it without a tick.

**Record** — An element's declared attributes as the compile parsed them
(ADR 0032), each in the scope it was written in, before anything is
planned. A planner reads the record, which is typed (`Attrs`), instead of
the source. An extend with overrides is planned from its own record
merged over its referent's. When the referent is in another template, the
referent's record is first rebased through the reference's path.

**Reference** — A `$name` or `$name.prop` in the document. A
component-level reference (`$p1`) produces an extend that shares every
cell with the referent. The exception is a reference to an input, which
is read as a value of the input's declared type (`$mi` is a `<math>`, ADR
0025). A prop-level reference (`$p1.x`) aliases that one prop. A bare
`$name` where a value is expected resolves to the referent's default prop
(`value` for numbers and inputs). A reference that names nothing gives a
warning and the missing value (ADR 0046).

**Renderer action** — What a renderer sends when a student acts: a
component, an action name and its arguments (`point.move {x, y}`), in the
form the other cores accept. The core never sees one: the bridge turns
each into requests (for a move) or an action (for a submit).
_Avoid_: action (an action is what the core carries out itself)

**Response kind** — What an answer's response reads from an input, by the
kind of value it is: math, boolean, text or a choice's index
(`ResponseKind`, ADR 0038). Declaring a response kind makes a type usable
as an answer's input.

**Rigid inverse** — The inverse of the identity vector operator (`Shape`)
that a `rigid` polygon owns. It projects the requested change onto a
rigid motion or a similarity. The document asked for this coupling, so it
is part of the dependency graph.

**Role** — A part the core needs some component type to play (`Role`, ADR
0038). The roles are: the root; the error component that replaces a
refused element; an iteration's index, value and item; a list's point; a
case; an answer's response and its implicit input; a `$ref` child's
number or text; an award; a when; a choice input's option; and the
function that a `<functionIterates>` iterates. A type's definition claims
a role (`roles: [Root]`), exactly one type plays each role, and the core
names the role, never the type.

**Root** — A cell the document must compute (ADR 0019): an output, or a
cell the core reads itself whether or not anything shows it. The cells
the core reads itself are an input's cells, what an action reads (a
response a submit copies, an `<updateValue>`'s `newValue`, marked
`read_by_action`), a repeat's count, and what snapping a sticky group
reads.

**Row** — An entry of a list whose entries are its own (a value list, a
list operator, a sampler, a point list), as a component of the entry's
type. The row is a child of the list, and its ports alias the entry's
cells (ADR 0041, decision 4). An authored child that is one entry of the
entry's type is its own row. `$pl[k]` names the row as a component (for a
link, or a port after it), and a renderer draws it as its own type.

**Safe for every student** — Of an edit to a document: every old input is
unchanged, with the same or a larger domain and the same derivation, and
no new input reads old state unless its domain contains every value.
Saved state then carries over exactly, whatever a student did
(`compare_versions`).

**Schedule** — The topological order in which derived cells are
recomputed after essential cells change. It is fixed once the document is
loaded.

**Scored item** — An answer, or a section that aggregates scores, counted
in the credit of the nearest document or aggregating section above it. A
section that does not aggregate is looked through.

**Seed** — The value an essential cell takes when it is first built, read
from another cell: a `mathInput`'s `prefill="$n"`, or a copy with state's
values. Unlike an alias, a seed does not link the two cells afterwards.
(The *document seed* is the random seed; see **Document seed**.)

**Settle** — The structure *settles* when, after a build is computed,
every repeat's `count` cell holds the iteration count that build used
(`Built::structure_settled`), so no further build is needed. A load builds
until the structure settles, and so does a rebuild.

**Shared computation** — Two instructions that apply the same operator to
the same input cells. The compile's share stage makes them one, by an
alias in the plans (`compile/stages/share.rs`, ADR 0033), so both props
name one cell. This is how an extend that overrides nothing an
instruction reads gets its referent's derived props. It is decided by the
dataflow, not by values or planners, and a leaf is never shared this way.
`LoadOptions::share` off, in tests, keeps every instruction.

**Stable key** — The name by which saved state identifies an element (ADR
0017). It is one of:

- its name path through its named ancestors: `s.a`, or `r[*].q` in a
  repeat's body;
- for an unnamed element, its nearest named ancestor's key, its tag, and
  its position among that ancestor's unnamed elements of the same tag:
  `s.mathInput#2`;
- for an element the compile makes, the element it is made for and its
  position among those: `a+1`.

A prop is identified by its name, and a hidden port by the shared state
it holds. A scope is identified by the repeat's iteration, the case's key
or the select's option.

**Stable reference** — A read whose referent exists in every build the
session can reach (ADR 0037): a read through no index, a read into its
own iteration, or a read whose every index falls inside a count that is a
constant. Only a stable reference passes a constant on; a reference past
every count reads the missing value.

**Stamp** — To instantiate a template for one scope: make a component for
each of its elements and a slot for each port. A build stamps each
template once per scope; the check stamps every live template once into
the template graph.

**Sticky group** — A container whose members (points, polygons, polylines,
line segments) snap, when one of them is dragged, to the vertices and
edges of the *other* members within a threshold. A dragged member never
attracts itself. Snapping acts only on requests: it never moves a member
that nobody asked to move, so it is not a rule about the document.

**Structural depth** — For a repeat: how many repeats must be expanded,
one after another, before its count can be computed, plus one. Nesting
adds one, and a count that reads a cell inside another repeat's
iterations adds one. A document loads in depth + 1 build passes, and a
rebuild takes at most that many. The compile's check bounds the depth from
the source (the template graph's depth, which no build exceeds), and load
and rebuild allow that many passes, so a structure that does not settle
within them is a bug in the core. The second kind of dependency (a count
that reads into another repeat) is reported as a warning, since authors
can avoid it.

**Structure kind** — How a component type is structure rather than
content (`StructureKind`, ADR 0038). It is one of:

- *transparent*: expanded in place, with its children scored, numbered
  and gathered as its parent's (a group, a collect, a choice);
- a *gate*: its children are present while its `active` is 1 (a case);
- a *repeat*: one scope per iteration, `count` of them.

The walks that look through containers read the structure kind instead of
naming types.

**Symbolic engine** — The store of symbolic expressions: math-expressions-rs,
called directly (`sym::Engine`, ADR 0008, ADR 0011). Math cells hold
handles into it. The core treats expressions as opaque and works on them
only through the operations the engine provides. The document owns the
engine, beside the session (`MathStore::engine`), and lends it to each
build and each tick. It only grows, so a handle stays valid for the whole
session. Equal expressions have equal handles: an expression made again
gets the handle it had before, so when a symbolic instruction's result
does not change, nothing after it is recomputed.

**Symbolic instruction** — An instruction whose output is a math cell
computed from other math cells (simplify, expand, substitute, derivative),
or whose output is a number computed from math cells (evaluate, equals).
Symbolic instructions run inside a tick, like any other instruction.

**Tags table** — One `component!` block that makes several component
types, one per row of its `tags { .. }` (ADR 0102). Everything the block
declares is shared. A row gives its tag, any declared field it changes
(`<q>`'s text, `<differences>`'s entries) and, in a table that has one,
the argument its planner takes: the `<floor>` row passes the planner
`OneInput(SnapFloor, Floor)`.
_Avoid_: variant (a document's variant is what a load chose, ADR 0085)

**Tape** — A curve's expression compiled at build time into a sequence of
numeric steps, when its shape cannot change, so that sampling the curve
skips the symbolic engine.

**Touched** — Of an essential cell: a request wrote it, whether or not the
value changed, or it was restored from saved state that contained it.
Saved state contains exactly the touched values; an untouched cell takes
the default of the document's current version.

**Tuple** — A value with entries, one cell per entry. A `<math>` written
`(a, b)` or `(a, b, c)` is a math holding its entries (`entries`): `$m[k]`
and `$m.x` are entry `k`, and a pair gives a point its coordinates. One
iterate of a `<functionIterates>` is the internal `Tuple` type.

**Vector operator** — An operator with several inputs and possibly several
outputs, such as a circle computed from its through points, or a choice's
interface name. Requests in one tick on its outputs are gathered into one
vector, with the outputs not requested kept at their current values, and
inverted once.
_Avoid_: multi-output instruction

**View state** — A graph's own bounds, which only panning and zooming
write. They are saved together with the default they had, and a restore
drops them if the author has changed that default. Bounds given by a
reference (`xmin="$n"`) are the referent's cell, and so part of the
student's work.

**Wire format** — The encoding in which a parsed document reaches the
core: either the DAST JSON of the current DoenetML worker, or the compact
binary form described in ADR 0002.

**Wiring** — An element's ports as its planner fills them
(`ElemWiring`): the component type's props, two ports for each point of
its list, and the hidden ports the planner adds. A planner reaches a port
only through the wiring, and the build numbers an element's ports into
slots in the wiring's order.

## References used in these docs

**ADR 0001, ADR 0032, …** — A decision record in `docs/adr/`, by number.
"ADR 0032, step 8" is a step of that ADR's migration. To see every ADR with
its status, run `npm run adr-index -w @doenet/cells-core`.

**Plans 2 to 8** — The numbered rounds in which the core was built before
it joined this repository. Their briefs and measurements are not in this
repository.

**D1, D46, D81, …** — A numbered decision of the DoenetML principles, in
`docs/principles/decisions.md` at the repository root.

**DIAGNOSTICS-1.2, REFERENCES-1.3, …** — A rule of the DoenetML
principles, by area and number, in `docs/principles/` (for example
`docs/principles/diagnostics.md`). `docs/principles-alignment.md` reviews
the core against them.

**Sweep 3, sweep 7, …** — In the ADRs: a numbered round of triage, in
which the JavaScript core's tests were run against this core and each gap
was fixed or decided; the decisions became ADRs. In `docs/rare-code.md`,
a *sweep* is something else: a test that reaches many more lines than the
median test.
