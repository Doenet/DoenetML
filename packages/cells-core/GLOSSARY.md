# Cells core — Domain Glossary

A DoenetML core organized around data (cells) rather than
user-facing components. Terms below are the canonical vocabulary. This file is
a glossary only; design decisions live in `docs/adr/`.

The terms are in two levels:

- **Core concepts** are what every contributor needs. Read them in order:
  each is meant to use only the terms before it.
- **Specialized terms** belong to one part of the core or one mechanism.
  They are in alphabetical order; look them up as you meet them.

The last section explains the references the docs use: ADR numbers,
plans, the principles' decisions and rules, and sweeps.

## Core concepts

**Component** — A DoenetML tag instance (`number`, `numberInput`, `graph`,
`point`). Components own props and renderer identity but no computation of
their own.

**Component type** — What a component is: `point`, `number`, `section`
(`ComponentType`), with its props and where each prop's value comes from.
One component type may have several tags (`section`, `problem`, `example`
are all `Section`). Not to be confused with a *value type* (number, math,
text), which is the kind of value a cell or prop holds.
_Avoid_: kind (the current core and DoenetML's docs say component type)

**Prop** — A named state variable of a component, mapping to one cell or an
ordered list of cells (a point's `coords` maps to its `x` and `y` cells). Props
are a naming layer over cells; they are not graph nodes.

**Cell** — A single double-precision value in the document's state. Cells are
the nodes of the dependency graph. Every cell is essential, a constant or
derived.
A cell's number may stand for an integer, a boolean (0 or 1), a string id or
a handle into the symbolic engine. Which of number, text or math it holds is
its **value type**: the *port type* the compile settled for the port that
defines the cell (an alias never changes it, ADR 0032), read when a request
arrives or state is saved, never while the tick recomputes.

**Operator** — The numeric function that computes one derived cell from its
input cells. Every operator may carry an inverse. Identity references are not
operators: they alias. Operators reach a document through components and
math text.

**Instruction** — An operator bound to its input cells and the cell (or
consecutive cells) it writes. The program is the list of instructions in
schedule order.

**Alias** — Two state variables that are exactly equal by construction (a
reference such as `x="$p1.x"`, or a component extend `$p1`) share one cell.
Aliasing is structural, decided at load time, never by comparing values.

**Essential cell** — A cell with no dependencies that a student's action can
write: a request through the inverses, a submit or a trigger (ADR 0018).
Its value is part of the minimum independent data needed to recreate the
document state, with the seed. Initialized from its given value. The only
cells a write can ultimately land on. A given value nothing a student does can
reach is a constant instead; the compile decides which per template slot, once,
from the source.

**Constant** — A cell whose value depends on the source, the seed and
the scope it is in alone (ADR 0028): no tick changes it, and no rebuild changes
it for a scope that still exists. Every given value no student's action can
write (ADR 0018), such as a point's default `hide` or the values of an element
under a literal `fixed`; an operator's constant (a factor, clamp bounds, an
exponent; operators carry no literals, so each is an input like any other,
named in a plan as `Arg::Const` and in a type's table as `(value)`); an
expression written in the document (a math handle); an iteration's index; the
shared missing-referent NaN; a fold's outputs. A **document constant** is the
same in every instance of its template slot, and has a cell in the constant
pool; a **scope constant** (an iteration's index, a `<selectFromSequence>`
pick, a fold over its draw and its parameters, ADR 0037) depends on its scope
too, and each build makes its cell. The check marks every port that is a
constant, document or scope (`PortAttrs::CONSTANT`, ADR 0037): one read only
through stable references, never a counted value, and, computed, held by no
flag that is not one. The constants
are the first cells, `..n_const`, the pool's first. Constants have no producer
and no essential key; a request that reaches one is dropped. A constant nothing
live reads gets no cell when the load is pruned (ADR 0019); the dead cell is
itself a constant, outside the pool.
_Avoid_: fixed cell (*fixed* is the attribute, whose effect is a hold)

**Derived cell** — A cell whose value is computed by an operator from other
cells. Never written directly; a request naming a derived cell is inverted
until it reaches essential cells. One nothing live reads is dead: a pruned
load gives it no cell and no instruction (ADR 0019).

**Request** — A renderer's ask to change a cell to a value. Requests are
cell-addressed, and the core accepts one only on an *interactive* cell, one
of a prop some component's definition marks interactive (ADR 0018); a
request on any other cell is dropped. The core resolves a request by
inverting through operators until essential cells are reached, then
recomputes.

**Inverse** — The rule an operator uses to turn a requested output value into
requested input values. Most operators write one input, their first argument;
a fan-out inverse writes several. Each operator declares the inputs its
inverse may write (`OpSpec::writes`, ADR 0018), which is how the compile
finds the essential cells. A request is dropped when its inversion is
undefined for the current values (division by zero) or reaches only
constants: a derived cell no input reaches has only constant ancestors.

**Action** — A student's act the core carries out itself, as one tick:
`submit` copies an answer's responses into its `submitted` cells and counts
the submission, `trigger` sets each `<updateValue>`'s target. The props an
action writes are marked *written by action*, not interactive, so no renderer
can set them directly (ADR 0018).

**Tick** — One pass of the core in response to a request or an action (a
submit, a trigger): resolve requests to essential cells, recompute derived
cells, report changed cells. What a tick
reports is its **tick outcome** (`TickOutcome`): the changed cells, dropped
requests, and whether the document was rebuilt.

**Renderer** — The view layer as a whole: it draws the document from
components' props and turns user actions into renderer actions. It is
DoenetML's prototype renderer, shared with the other cores, and sees the
document in their vocabulary, never cells, through the bridge. A second
renderer that read cells and the component table directly (ADR 0001),
`packages/cells-viewer`, was kept to compare the two and removed in
December 2026 (ADR 0020). The code that draws one
component type is a **component renderer**.
_Avoid_: renderer for a single component type's view (say component renderer)

**Bridge** — What stands between the core and the renderer: it turns the
component table and the changed cells of each tick into the components'
props as the renderer reads them, and each renderer action into requests
or an action. Its element ids follow stable component identity, so a
rebuild reaches the renderer as updates, not a new document.
_Avoid_: adapter, translation layer

**Output** — A cell whose value leaves the core (ADR 0019): a prop a
component renderer reads, of a component that is *rendered*, or a score a
grader reads (the document's and an aggregating section's
`creditAchieved`, an answer's `credit`). A definition marks the first
`rendered`, the second `score`. A component is rendered when the children
lists reach it from the document and its type's rule (`Renders`) allows it
where it is: never for an `<award>` or anything in a `<setup>`, only in a
graph for a line. A dynamic `hide` or an inactive case leaves it rendered.

**Live cell** — A root, or a cell some root reads, through aliases and
every input of the instructions that compute it. The compile finds the live template
slots once, over the template graph, as a *port attribute*
(`PortAttrs::LIVE`), and every build reads it. Every essential cell is live. A cell that is not live is **dead**:
a load with `LoadOptions::prune`, the default, gives it no cell, and every
prop that would name it names the one **dead cell** instead, a constant NaN
that nothing computes. Unpruned, every cell is computed and
`Document::is_live` says which are needed.

**Template** — The body of a repeat (or the document itself) as compiled
once from the DAST: its elements, their props' sources, and their references
as paths relative to the template nesting. A template is instantiated once
per scope. Templates are a build-time notion; the renderer never sees them.

**Element** — One tag as the compile sees it: an entry of a template
(`ElemId`), with its node in the DAST, its component type and its name.
The build stamps each element into one component per scope, so an element
inside a repeat's template becomes one component per iteration. The
compile works with elements; the build and the document work with
components.

**Scope** — A naming region. The document is scope 0; every iteration of a
repeat is a scope. A name inside a repeat template exists once per scope, so
`p` in iteration 3 is `$r[3].p`. A bare `$p` resolves from the referencing
component's scope outward. Scope ids are stable for the life of a document.

**Iteration** — One expansion of a repeat's template, identified by its
1-based position. An iteration's essential keys include that position.

**Compile** — The once-per-load stage (ADR 0015): the source made into
templates and plans (*plan*), checked over the template graph (*check*),
with every element that fails boxed. Its product, `Compiled`, is what every
build stamps, and depends on the source alone, not the seed (ADR 0014).

**Compile stages** — The compile's steps, in order, each reading only what
earlier ones made (ADR 0027, ADR 0029). *Outline*: every element,
template and name, what a reference reads of each that its own source
settles (a `<math>`'s type, what a `<collect>` collects), and container
copies' clones, a bare `$p` of a container being one (ADR 0093). *Parse*: every `<math>`'s text parsed once. *Plan*: every
element's plan, from the source and what outlining and parsing made,
never from another element's plan. *Link*: what ties plans together once
all are made (shared state; boxing what read a boxed referent). *Seal*:
what reads every plan and changes none (choice interfaces, arity, keys,
slot offsets). *Check*: the template graph, every live template stamped
once standing for every count and pick, its failures boxed, checked for
loops at any count, defined and walked; it makes no program (ADR 0035,
ADR 0032). The abstract build, a build through a view that folded every
iteration into one, did this until the template graph replaced it. They are not called passes: a *pass* is one build while the
repeat counts settle.

**Plan** — What the compile phase records per template: each port's
*source* (`Source`, ADR 0032: a *leaf*, which is a given value, a constant
or a scope constant; a *dataflow expression* over ports, which is an
alias, an operator, a lowered math, a symbolic template or an aggregate;
or a *scope specialization* choosing between two by the scope the
template is stamped in) and each reference's *reference plan* (`RefPlan`:
a path of steps, each of a kind planning decided from the outlined table,
up through templates, to a child element, into a repeat's iteration, into
a collection's item (a collect's, a point list's, a select's picks) or
through a choice's interface name, ending at a port resolved on the type
the path reaches). Expansion turns plans into slots per scope by walking
arrays; it compares no name.

**Port** — One value of an element's wiring as its planner names it (ADR
0032): a public prop of its type's table (`Props::PORTS`), a coordinate of
one of its list's points (`ElemWiring::item`), or a *hidden port* holding
a helper value the planner made (`ElemWiring::hidden`). A planner holds a
port only as the wiring hands it out, never from a number, so no planner
computes where a value sits. The build numbers an element's ports into
its slots in the wiring's order: the table's props, then two per list
point, then the hidden ports. Every port has a **port type** (`PortType`,
ADR 0032): a number, text or math, which the compile infers once from the
port's source and the ports it reads (`compile/stages/seal/types.rs`) and every
build reads to decide what the port's cell holds, whether a `<math>` is a
math cell, and which reference leaf inside math is a math leaf; a leaf
that names a value of several cells has a **leaf shape** (`LeafShape`,
ADR 0089), a tuple or a list of them in the expression. Every port
also has **port attributes** (`PortAttrs`, ADR 0032 step 8, ADR 0036):
what the check found of it, which every build reads, a bit each for
writable, live, a counted value, a document constant and a constant (ADR
0037), kept by template slot in the check's table of each template
(`Checked`), beside each `<select>`'s `numToSelect` as the check evaluated
it.
_Avoid_: slot (a slot is the build's numbering of a port)

**Slot** — At build time, one port of one component instance, before
aliases merge slots into cells: the build numbers each element's ports in
their wiring's order. A *template slot* is the same position within a
template, shared by every instance; essential keys use it.

**Template graph** — The graph the compile's check builds to reason about
every iteration count and every load-time choice at once
(`compile/graph/`, ADR 0032 step 8). It stamps every live template once,
from the plans alone: one iteration stands in for all the iterations of a
repeat, and every option of a select and every case of a conditional
content is stamped. It has a node for every
port and an edge for every read, and each edge is labelled with how the
read moves between iterations (`Coord`). The check finds the document's
errors, cycles, structural depth and port attributes on this graph and
then drops it; no build reads it (ADR 0036).

**The check** — The compile's last stage (`compile/stages/check.rs`, ADR
0012, ADR 0014). It builds the template graph and uses it to find every
error the document can have at any iteration count: elements that cannot
be built, dependency cycles, the structural depth, and load-time choices
that some draw cannot make. It also computes each port's attributes,
which every build reads. When an element cannot be built, it is replaced
by an error component and the compile runs again. Not the same as the
type check of ADR 0105 (see **Check (ADR 0105)**).

**Build** — One pass from the compile, the session and iteration counts to
cells, program and component table: expand, resolve, define, emit,
schedule. *Expand* stamps templates into components and slots, and
*resolve* points each reference at a slot. *Define* merges aliased slots
into the cells they will share, orients the author's operators and classes
every cell (essential or not, live or dead); what a cell *is* is decided
there or earlier. *Emit* numbers the cells and binds operators into
instructions, and reads no structure view (ADR 0035). *Schedule* orders the
instructions. A *load* is a compile, then builds until the structure
*settles*; a *rebuild* is builds until it settles again.

**Session** — What survives every build of a document (ADR 0015): the scope
table, every essential value by key, which of them a student touched,
values parked for scopes not yet stamped, strings interned at runtime, the
seed, the symbolic engine with each constant expression's handle, and the
constant pool (ADR 0028). A build reads it and returns the next; saved state
is the touched part of the session written out.

**Rebuild** — A reconstruction of the cell array, program and component table
from the document when its structure changes (the iteration count of a repeat
moves). A rebuild happens inside the tick that changed the count and must fit
the same interactive budget as any other tick. Values of essential cells
survive a rebuild through their essential keys; document constants keep
their pooled cells, so a rebuild makes again only scope constants, folds,
essential and derived cells (ADR 0028). See ADR 0004.

**Structural cell** — A cell whose value determines document structure, such
as the iteration count of a repeat. A change to a structural cell triggers a
rebuild.

**Diagnostic** — An error, warning, info or accessibility finding about the
document: a kind, a code, its arguments and the node it is about. A
function of the document text alone, found by the compile's check over
the template graph; `diagnose`, which the language server calls, returns the
same list a load reports. A tick never produces one (ADR 0013).

**Error component** — The `_error` component an element that could not be
built stands as: no name, no children, no cells; its DAST node names its
diagnostic in the load's list. The rest of the document builds around it
(ADR 0013).

**Error box** — The box the renderer shows for an error, so that an author
cannot miss it (DIAGNOSTICS-1.2). An element that cannot be built is
*replaced by an error box*: the compile turns it into an error component,
which the renderer draws as an error box. Every other error gets an error
box placed instead of, before or after the nearest shown component
(`Document::error_boxes`, `document/error_boxes.rs`); an error about the
whole document, which names no node, has none. Older docs and
identifiers say an element is "boxed" (`Boxes`, `box_in_place`); that
means it is replaced by an error box.

## Specialized terms

**Abstract build** — A historical term. Before the template graph
existed, the check ran a build through a view that folded every iteration
of a repeat into one. The template graph replaced it (ADR 0032, step 8),
but some ADRs and comments still mention it.

**Aggregate** — A port whose source is an operator over a collection's
ports (`Flow::Aggregate`, declared in a type's table as
`aggregate(op, collection)`): the document's and a section's credit, a
section's number, a collect's or a polyline's count. The build
materializes it from the tree it stamped (`build/expand/aggregate.rs`);
nothing overrides it, and a copy gets its own. One over a collection that
crosses a repeat is a counted value.

**Alternate name** — The current core's spelling of a prop, accepted in
references so its documents resolve unchanged (`$c.centerX1` is
`$c.centerX`).
_Avoid_: alias (an alias is two state variables sharing one cell)

**Analysis**, **fact** — An analysis works out what the core can know of a
value or a cell beyond its type, to build something smaller or faster; what
it finds is a fact: how a port is held (`PortType`), numeric or symbolic,
how many cells, writable, constant (ADR 0105). Facts are erasable: with
every analysis answering "don't know", the same documents load with the
same diagnostics and values. An analysis raises no author diagnostic, and a
fact that disagrees with a type is a bug in the core.
_Avoid_: refinement (a refinement type is a checked type); type, for a fact

**Author type** — What a component, an entry or a reference *is*, in words an
author would use: a tag (`math`, `point`; all content is one type), a list of
a type, or a tuple (`AuthorType`, ADR 0076). Decided from the DoenetML alone,
the same in every variant. Three relations connect types: *is a* (an integer
is a number, a number is a math), *stands in as* (an input as its value) and
*converts to* (a text to a number); `fit` judges a value of one where another
is wanted. Anything finer (how the value is held, how many cells it has,
whether it is numeric now) is a *fact*, never a type.
_Avoid_: value type, for this (a value type is how a cell holds a value)

**Branch** — One alternative of a choice: a `<case>`, `<else>` or `<option>`
and the content inside it. A branch is a naming region, like an iteration.

**Branch interface** — The names a choice exposes to the rest of the
document: those that every branch declares, each with the same component
type in every branch. Everything else in a branch is private to it. The build
checks the interface; `$cc.x` is legal only if `x` is in it. A name inside
one is a path in it: `$cc.h.P` names `P` inside each branch's `h`, legal
when every branch has one of one type. A choice whose
content feeds a typed parent (a `<math>`, a `<function>`) must yield that
same type from every branch.
_Avoid_: mirrored branches (the interface is the rule; branches may otherwise
differ freely)

**Build-time variety** — Complication in a component's current inverse that
comes from the many ways the author may specify the component (a line by two
points, by a point and a slope, by an equation). In the cell model each way is
a different operator chain chosen when the document is built, so the variety
never reaches an inverse.

**Capped list** — A list prop whose count follows a value at tick time
(ADR 0041, decision 2, a dynamic sequence): as many entries as its cap,
known from the type (two where a circle meets a line), those past its
**live length**, a table prop, the missing value, their rows hidden by
its own **hide sequence**, one cell per entry with no name (ADR 0086). A
count with no cap stays inside the math handle instead, and `[k]` on it
is a projection (`$mi[2]`).

**Check (ADR 0105)** — What decides what a document means and what its author is told,
from the written form alone: tags, attributes, literals, names, `extend`
and the component types' declarations (ADR 0105). The *type check* judges
author types (`fit`); a *well-formedness check* is a rule on the written
form that is not about types (`cells-no-entry`: a literal index into an
element written with its entries names one of them). A check reads no fact.
_Avoid_: semantic analysis (an analysis here is never a check)

**Choice cell** — The cell holding the index of a reactive choice's active
branch: the first branch whose condition holds. An ordinary derived cell,
not a structural one.

**Classify** — To decide, for every value slot, whether it is essential, a
constant or derived (ADR 0018, ADR 0028). The check classifies every port
once, over the template graph, and every build reads the result as port
attributes. Docs and comments also use "class" as a verb and "the
classing" for this. `LoadOptions::classify` off (tests only) makes every
given value essential.

**Collection** — A set of components around an element, described at
compile time and materialized by the build (ADR 0032): the scored items
under it, the sections among its siblings through it, the components of
a type under what it gathers from. Each reaches through containers,
repeats and choices, with a *gate* per choice branch (a case's `active`).

**Combined prop** — A prop made of several single-cell props of the
same component, read together: a point's `coords` is its `x` and `y`, a
circle's `center` its `centerX` and `centerY`. It has no cells of its own.
_Avoid_: view (the renderer is the view layer, and `View` is the build's
structure view)

**Component table** — The columnar description of components (component
type, name, parent, children, the referent of a reference, prop cell
indices) that the bridge reads directly, the same way it reads cells. It replaces an earlier serialized render manifest.

**Constant pool** — The session's cells for its document constants, an
operator's constant and the missing-referent cell (ADR 0028): one per distinct
value, keyed by value type and bits, at the front of every build's cells
(`Session::pool`, `Document::n_pool`). A build names a pooled cell where it
would have made one, and appends a value the pool lacks, so the pool only grows
and a document constant keeps its cell index across rebuilds.

**Copy** — `<T copy="$x"/>`: an extend that shares nothing, x's DoenetML
written again where the copy sits. Its given values start where x's are
written, its draws are its own, and a reference inside the copied part
names the copy's counterpart while one outside keeps its referent (ADR
0056).

**Copy with state** — `<T copyWithState="$x"/>`: a copy seeded where an
extend would share, so it starts from x's state and keeps x's random
choices (ADR 0056).

**Counted value** — A value a build counts from the structure it stamped,
which follows the iteration counts (ADR 0028): a collect's count from a
repeat, a section's number after one, the credit of a section whose answers
are all in repeats. A derived cell in every build, holding the number its build
counted; the compile's check finds which template slots hold one, a *port
attribute* (`PortAttrs::COUNTED`), since at a count with nothing to count a
build cannot tell. Never a constant.

**Cycle** — A dependency loop among cells, at any iteration count the
document can reach, not only the count at load. Rejected at load time
(ADR 0012).

**DAST** — The parsed DoenetML source, as `@doenet/parser` produces it.
The core loads it, as JSON or in the binary wire format, into a `Dast`:
flat arrays of nodes indexed by `NodeId`, and one string table
(`dast/`).

**Document seed** — The one random seed a document is loaded with. Each
load-time choice draws from its own stream derived from the seed and the
choice's stable key and scope, so a choice draws the same way wherever it is
rebuilt and in every version of the document that keeps its key. An extend
draws what its referent drew, unless it gives a parameter of the draw (ADR
0059); a copy draws its own, and a copy with state its referent's (ADR
0056).

**Dropped request** — A request whose inverse was undefined for the current
values. It changes nothing and is reported back with the tick.

**Dynamic index** — An index that reads a cell (`$r[$n].p.x`, ADR 0032;
`$P[$k]`, `$l.points[$k]`, ADR 0041): the step keeps every item of the
collection, and a value read through it is a *choose* over the items'
values by the cell, NaN unless the cell holds an integer from 1 to the
count (an index is never rounded), whose inverse writes the item the cell
names. A select's pick comes from the seed, so its index is never a cell.

**Encloses** — What a component changes about where its descendants are: a
graph (what is drawn only in a graph is drawn inside it, with its bounds as
the view) or a sticky group (its members snap by its threshold), declared on
the type (`Encloses`, ADR 0038).

**Entry step** — `[k]` after a port, on the sequence of cells it holds
(ADR 0041, `EntryIndex`): a point's coordinates, a combined prop's, a
list's points. A literal in range is planned as the entry's own port; a
cell index, or one that names nothing (`$P[3]` on a two-dimensional
point, `$P[0]`, `$P[2.5]`), is an entry step the build takes after the
port's cells: a choose, or the missing value.

**Essential key** — The identity of an essential cell independently of its
index: the scope it lives in and its slot within that scope's template (which
element, which prop). A document's boxes are settled at load (ADR 0014), so the
slot is the same in every build. Essential values are kept by key across
rebuilds, so an iteration that disappears and reappears returns with its last
values. Saved state names a cell instead by its stable keys, which no
session order and no ordinary edit changes.

**Evaluator** — The strategy that recomputes derived cells in a tick: every
instruction in schedule order, or only the downstream closure of the cells
that changed. Both give the same values.

**Expression prop** — A prop that stands for an expression when it holds
math: read inside math text as the expression, not its value (ADR 0038). Its
declaration says where the expression is and which prop says there is one
(`expr_of: expr` on a `<math>`'s `value`, `expr_when: submitted` on an
answer's `correct`).

**Extend** — The component produced by a component-level reference
(`extend="$p1"`, a bare `$p1`, a container extend's clones). An extend may
override individual props with attributes (`<point extend="$p1" y="3"/>`);
overridden props get their own cells, the rest stay aliased.

**Fan-out inverse** — An inverse that turns one requested output value into
requests on several inputs at once (a circle's radius moving both coordinates
of its through point). Each resulting request is then inverted on its own.

**Fold** — An instruction whose every input, and every flag that holds it,
is a constant made in its own scope or one around it, evaluated once as the
build ends (ADR 0028): its outputs are constants and the program keeps no
instruction for it. Each build decides its own folds; a counted value never
folds. `LoadOptions::fold` off, in tests, keeps every instruction.

**Function iterates** — A function applied repeatedly to an initial value,
built as a repeat whose iteration `k` holds one tuple: the initial value
for `k = 1`, else the function lowered over iteration `k - 1`'s cells. The
number of iterates is its structural cell.

**Gate** — The product of the `active` cells of the cases around a
component: 1 while every one of them is chosen. A built branch's content
exists whether shown or not, so what the current core gets from inactive
content not existing (credit that skips its answers, section numbers that
skip its sections) is a gate multiplied in. `hide` is not a gate.

**Given leaf** — A port whose value is given rather than computed (ADR
0032): an attribute's literal, the children's, a parameter's default.
What gave it is its identity (`GivenId`: the attribute and which of its
leaves, the children, or the parameter), and an extend shares every given
leaf whose attribute it did not write with its referent: the extend's port
aliases the referent's port holding the same identity, across scopes too.
A hidden port holding one is saved by the identity's name (`_radius`).
_Avoid_: shared state (what the identity replaced: a name a planner had
to declare and put on every leaf)

**Given value** — A value the source gives a prop, by an attribute or the
type's default (`Source::Given`): essential when a student's action can write
it, a constant otherwise (ADR 0018).
_Avoid_: literal (a literal is text written in the source)

**Hold** — What `fixed` (or `fixAxes`) puts on an element: every cell of
it refuses a request while one of its flags is nonzero (`Program::holds`);
forward, nothing changes. A literal `fixed` holds by a constant flag, so the
classing makes the element's values constants. A held element's slot that
would share another element's cell gets one of its own (`OpSpec::Copy`), so
the hold is on it and not on the other; a reference to a held element shares
its cell and is held with it. Not to be confused with a gate. An element's
`fixed` is its own or the nearest container's (ADR 0022); `fixLocation`
holds a *located* type (one whose every value is a location: the geometry
types) the same way.

**Input** — What a student can act on (ADR 0017): an element with a prop
its definition marks *interactive* (one a renderer may request) or *written
by action* (an answer, an `<updateValue>`, ADR 0018), or a select. Its *domain* is the values a request on it can take: any value of
its type, or inside a graph the bounds the author set, a choice input's
choices in order, a select's options.

**Input signature** — Per input of a document, from its source alone (ADR
0017): its interactive props, its domain, and its *derivation*, a hash over
everything that decides what it shows and whether it exists or can be acted
on, named by stable keys and literals, never by cell indices. Since the
derivation names each essential cell it reads, it fixes the cells the input
writes too.

**Interactive** — Of a prop: one a renderer may send a request to, as its
component type's definition marks it (ADR 0018). The core accepts a
request only on a cell of an interactive prop; see **Request**.

**Iteration count** — The structural cell holding how many iterations a repeat
has: the floor of its driving value, clamped to zero and the repeat's cap, with
a non-number counting as zero.

**List prop** — A component type's one prop of entries, read alike however
they are stored (`$c.throughPoints`, `$c.throughPoint2`, `$l.points[2].x`).
An entry is a point, two cells, or a value, one cell (a `<numberList>`'s
`numbers`, ADR 0041); `ComponentType::list_width` says which.
Its points are either as many as the element was given (a circle's
`throughPoints`, a polygon's `vertices`), stored after the props of the
type's table, its length the element's prop count less the table's, so it
needs no cell of its own, and a point past the end the missing value
(ADR 0016); or a set number of the table's own props (a line's `points`
are `x1`, `y1` and `x2`, `y2`).

**Load-time choice** — A choice made once, while the document is built, from
the document seed (`<select>` and its relatives). Unchosen branches are never
built into the document: they have no cells and no components. The load's
check builds every branch once and discards it (ADR 0014). What it chose
does not move while a student works: its parameters (`from`, `to`, `step`,
`exclude`, `numToSelect`) may read any constant, and nothing a tick writes
(ADR 0037); a `<select>`'s `numToSelect` must be a document constant, and
its weights literals. The check evaluates the parameters (*Range*) and
refuses a choice some draw or some scope could not make.

**Local inverse** — An inverse that uses only the operator's own inputs, their
current values and the requested value. Every inverse in the core is
local; the one other thing a *request* needs is the realized value of the
points requested with it (see point group, lookahead), never state saved
from an earlier tick.

**Lookahead** — Asking, during inversion, what value a cell would actually
take if a given value were requested of it: the request is inverted on a
scratch copy of the cells and the affected instructions are evaluated
forward. No cell is written and no tick runs. The request engine uses it on
a point group to learn which points are constrained before queuing the rest.

**Lowering** — Replacing a `<math>` whose leaves are all number literals or
number-typed components with numeric operators at build time, so it never
becomes a math cell. Constant math text that is no number as written
(`6/2`, `pi/2`) is kept as written instead, a math cell (ADR 0043).
Decided at build time, never from runtime values.

**Made** — Of a copy with state: it has taken its snapshot of x. A copy
shown when built is made then; one in a case closed when built is made in
a follow-up of the tick that first opens the case. Saved state holds which
copies are made (ADR 0056).

**Math cell** — A cell whose value is a handle into the symbolic engine rather
than a number. A math cell may be essential (a `mathInput`'s expression),
a constant (an expression written in the document) or derived (the result of a
symbolic instruction). Operators on math cells live in the same program and
schedule as numeric operators.

**Missing** — The value of a reference that names nothing (no referent, an
ambiguous name, an index past the end) and of what is computed from one:
`program::MISSING`, a NaN told apart from a computation's NaN by its bits,
shown as `＿` (ADR 0046). A comparison with it is false.

**Missing referent** — An indexed reference that names no component or
entry (`$r[32]` when there are ten iterations, `$r[2.5]`, `$P[3]`). It resolves to the shared constant
NaN cell; after a rebuild that creates iteration 32 it aliases the real cell.

**Named sequence** — A second (third, ...) sequence a list declares over
its element's own ports, one cell per entry, public by its name: a
shuffle's `componentOrder`, a tally's `categories`, a multivariate
sample's `means` (ADR 0053, ADR 0086).

**Operator over math** — A component type whose value is an operator over
operands that may be expressions (`<abs>`, `<sum>`, `<round>`; ADR 0043):
numeric, its operator over numbers, when the type pass proves every
operand a number, else symbolic, a math cell (`expr`) holding the
engine's operator over the operands, which its `value` evaluates.
`forceSymbolic` and `forceNumeric` decide instead. Decided per element
when compiled, never from runtime values.

**Parse arena** — The build's arena of math text parsed into expressions
whose leaves are references. It decides lowering and gives a line equation
its coefficients; it is never used during a tick.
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

**Point group** — Points requested together in one tick: a whole-shape drag
from the renderer, or the points one inverse moves at once. The request
engine keeps a group together when a strict subset of it is held back by a
constraint, by the same shift. A soft preference about drag behavior, not a
document invariant; the same requests sent singly move only what they name.
See ADR 0006.

**Point list** — A `<list type="point">` (once `<pointList>`): a static sequence of its own points
(pieces `(1,2)`, references, authored points, other point lists' points),
each entry a row; or one that extends a list prop of points (a line's
`points`, a polygon's `vertices`): one point per item, each aliasing the
item's cells.

**Presentation attribute** — An attribute a renderer reads from the
document's literal attributes (a `styleNumber`, a `<ref>`'s `to`) and the
core never looks up: how a component is shown, which is document text,
not state. Declared in `PRESENTATION_ATTRS` (every type) or a type's
`presentation { .. }`. Every other attribute an author writes must be
read by the core while the document is planned, or its element is an
error component (ADR 0021).

**Projection inverse** — The inverse rule for an idempotent operator (Round,
Floor, Clamp): the requested output value is passed through the operator itself
and the result is requested of the input. See ADR 0003.

**Prune** — To give no cell to a value that nothing live reads. A load
prunes by default (`LoadOptions::prune`); see **Live cell**.

**Range** — What the check's constant evaluator gives a constant port (ADR
0037, `compile/graph/eval.rs`): `[lo, hi]` in `f64`, or ⊤ (anything, NaN
included). A document constant's is its one value, computed by the
operators' evaluations (and an engine of the evaluator's own for a math
constant); a scope constant's holds it in every scope: an iteration's index
ranges over its repeat's count, a draw over `[0, 1)`, an operator applies
its range rule (`range` in `scalar_ops!`, `VecOp::range`), which may be
wider than what it gives, never narrower.

**Reactive choice** — A choice that a cell decides and that can change on any
tick (`<conditionalContent>`). Its active branch can change without the
document's names changing meaning. A branch that becomes active again returns
with the state it was left in. Every branch is built, each in a case whose
`active` cell says whether it is shown; an interface name chooses among
the branches' cells, so a change of branch is an ordinary tick, never a
rebuild.

**Realized value** — The value a cell actually takes after a request, which
differs from the requested value when a projection inverse lies on the chain
(a snapped point). Lookahead computes it without a tick.

**Record** — An element's declared attributes as the compile parsed them
(ADR 0032), each in the scope it was written in, before anything is
planned: what its planner reads, typed (`Attrs`), instead of the source.
An extend with overrides is planned from its own record merged under
its referent's, the referent's rebased through the path when the
referent sits in another template.

**Reference** — A `$name` or `$name.prop` in the document. A component-level
reference (`$p1`) produces an extend sharing every cell with the referent,
except to an input, which it *reads as* a value of the input's declared
type (`$mi` is a `<math>`, ADR 0025); a prop-level reference (`$p1.x`)
aliases that one prop. A bare `$name` where a value is read resolves to
the referent's default prop (`value` for numbers and inputs). A reference
that names nothing is a warning and the missing value (ADR 0046).

**Renderer action** — What a renderer sends when a student acts: a
component, an action name and its arguments (`point.move {x, y}`), as the
other cores take it. The core never sees one: the bridge resolves each
into requests (a move) or an action (a submit).
_Avoid_: action (an action is what the core carries out itself)

**Response kind** — What an answer's response reads of an input, by the kind
of value it is: math, boolean, text or a choice's index (`ResponseKind`, ADR
0038). Declaring one makes a type an answer's input.

**Rigid inverse** — The inverse of the one identity vector operator (`Shape`)
a `rigid` polygon owns: it projects the requested change onto a rigid motion
or similarity. The document asked for the coupling, so it lives in the graph.

**Role** — A part the core needs some component type to play: the root, a
refused element's box, an iteration's index, value and item, a list's point,
a case, an answer's response and its implicit input, a `$ref` child's number
or text, an award, a when, a choice input's option, and the function a
function's iterates iterate (`Role`, ADR 0038). The
type's definition claims it (`roles: [Root]`), exactly one type per role, and
the core names the role, never the type.

**Root** — A cell the document must compute: an output, or one the core
reads itself whether anything shows it or not (ADR 0019): an input's, what
an action reads (a response a submit copies, an `<updateValue>`'s
`newValue`, marked `read_by_action`), a repeat's count, and what snapping
a sticky group reads.

**Row** — An entry of a list whose entries are its own (a value list, a list
operator, a sampler, a point list) as a component of the entry's type, a
child of the list, its ports aliasing the entry's cells (ADR 0041, decision
4). An authored child that is one entry of the entry's type is its own row.
`$pl[k]` names the row as a component (a link, a port after it); a renderer
draws it by its own type.

**Safe for every student** — Of an edit: every old input is unchanged, with
a domain the same or larger and the same derivation, and no new input reads
old state unless its domain holds every value. Saved state then carries over
exactly, whatever a student did (`compare_versions`).

**Schedule** — The topological order in which derived cells are recomputed
after essential cells change. Settled once the document is loaded.

**Scored item** — An answer, or a section that aggregates scores, counted
in the credit of the nearest document or aggregating section above it. A
section that does not aggregate is looked through.

**Seed** — The value an essential cell takes when it is first built, read
from another cell (a mathInput's `prefill="$n"`, a copy with state's
values). Unlike an alias, it does not bind the two afterwards.

**Settle** — The structure *settles* when, after a build is computed,
every repeat's `count` cell holds the iteration count that build used
(`Built::structure_settled`), so no further build is needed. A load builds until the
structure settles, and so does a rebuild.

**Shared computation** — Two instructions that apply the same operator to
the same input cells, which the compile makes one by an alias in the plans
(`compile/stages/share.rs`), so both props name one cell
(ADR 0033): what an extend that overrides nothing an instruction reads has
of its referent's derived props. Decided by the dataflow, not by values or
planners; a leaf is never shared this way. `LoadOptions::share` off, in
tests, keeps every instruction.

**Stable key** — What saved state names an element by (ADR 0017): its name
path through its named ancestors (`s.a`; `r[*].q` in a repeat body), or for
an unnamed element its nearest named ancestor's key, its tag and its
position among that ancestor's unnamed elements of the tag
(`s.mathInput#2`), or for an element the compile makes the element it is
made for and its position among those (`a+1`). A prop is named by its name,
a hidden port by the shared state it holds; a scope by the repeat's
iteration, the case's key or the select's option.

**Stable reference** — A read whose referent exists in every build the
session can reach (ADR 0037): one through no index, into its own
iteration, or whose every index lands inside a count that is a constant.
Only a stable reference passes a constant on; one past every count reads
the missing value.

**Stamp** — To instantiate a template for one scope: make a component for
each of its elements and a slot for each port. A build stamps each
template once per scope; the check stamps every live template once into
the template graph.

**Sticky group** — A container whose members (points, polygons, polylines,
line segments) snap, when one of them is dragged, to the vertices and edges of
the *other* members within a threshold. A dragged member never attracts
itself. Snapping acts only on requests: it never moves a member that nobody
asked to move, so it is not a document invariant.

**Structural depth** — Of a repeat: how many repeats must be expanded in
sequence before its count can be computed, plus one. Nesting adds one; a
count that reads a cell inside another repeat's iterations adds one. A
document loads in depth + 1 build passes, and a rebuild takes at most as
many. The compile's check bounds the depth from the source (the template
graph's depth, which no build exceeds), and load and rebuild allow that many
passes, so a structure that does not settle in them is a core bug. The
second kind of link is reported as a warning, since authors can avoid it.

**Structure kind** — How a component type is structure rather than content
(`StructureKind`, ADR 0038): *transparent* (expanded in place, its children
scored, numbered and gathered as its parent's: a group, a collect, a choice),
a *gate* (its children there while its `active` is 1: a case), or a *repeat*
(one scope per iteration, `count` of them). The walks that look through
containers read it instead of naming types.

**Symbolic engine** — The store of symbolic expressions: math-expressions-rs,
called directly (`sym::Engine`, ADR 0008, ADR 0011). Math cells hold handles
into it; the core treats expressions as opaque and reaches them only through
the operations the engine offers. The document owns it, beside the
session (`MathStore::engine`), and lends it to each build and each tick;
it only grows, so a handle stays valid for the session. Equal expressions have equal
handles: an expression made again finds the handle it had, so a symbolic
instruction whose result did not change cuts off what follows it.

**Symbolic instruction** — An instruction whose output is a math cell computed
from other math cells (simplify, expand, substitute, derivative), or whose
output is a number computed from math cells (evaluate, equals). Symbolic
instructions run inside a tick, like any other instruction.

**Tags table** — One `component!` block that makes several component
types, one per row of its `tags { .. }`: everything the block declares is
shared, and a row gives its tag, any declared field it changes (`<q>`'s
text, `<differences>`'s entries) and, in a table that has one, the
argument its planner takes (the `<floor>` row hands the planner
`OneInput(SnapFloor, Floor)`) (ADR 0102).
_Avoid_: variant (a document's variant is what a load chose, ADR 0085)

**Tape** — A curve's expression compiled at build time to a sequence of
numeric steps, when its shape cannot change, so sampling it skips the
symbolic engine.

**Touched** — An essential cell a request wrote, whether or not the value
changed, or one restored from saved state that held it. Saved state holds
exactly the touched values; an untouched cell takes the version's default.

**Tuple** — A value with entries, one cell per entry. A `<math>` written
`(a, b)` or `(a, b, c)` is a math holding its entries (`entries`): `$m[k]`
and `$m.x` are entry `k`, and a pair gives a point its coordinates. One
iterate of a `<functionIterates>` is the internal `Tuple`.

**Vector operator** — An operator with several inputs and possibly several
outputs (a circle from its through points, a choice's interface name).
Requests in one tick on its outputs are gathered into one vector, with
unspecified outputs at their current values, and inverted once.
_Avoid_: multi-output instruction

**View state** — A graph's own bounds, which only pan and zoom write. Saved
with the default they had; a restore drops them when the author changed
that default. Bounds given by a reference (`xmin="$n"`) are the referent's
cell, the student's work.

**Wire format** — The encoding in which a parsed document reaches the core:
either the DAST JSON of the current DoenetML worker or the compact binary
form described in ADR 0002.

**Wiring** — An element's ports as its planner fills them
(`ElemWiring`): the component type's props, two ports for each point of
its list, and the hidden ports the planner adds. A planner reaches a port
only through the wiring, and the build numbers an element's ports into
slots in the wiring's order.

## References used in these docs

**ADR 0001, ADR 0032, …** — A decision record in `docs/adr/`, by number.
"ADR 0032, step 8" is a step of that ADR's migration.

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
