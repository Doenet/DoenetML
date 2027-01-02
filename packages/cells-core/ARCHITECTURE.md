# Architecture

This is the map of the cells core. `GLOSSARY.md` defines the vocabulary,
and `docs/adr/` records why things are the way they are. Unless a path
says otherwise, it is relative to `crates/cells-core/src/`.

The core was built in numbered rounds (plans 2 to 8) before it joined this
repository. When an ADR or a comment cites a plan by number, it means that
round's brief and measurements, which are not in this repository.

## The idea

Most cores are organized around components, each holding its own state
variables. This one is organized around data:

- **Cells.** All of a document's state is one flat array of `f64`. A cell
  may represent a number, a boolean, a string id or a handle into the
  symbolic engine. Every cell is in one of three classes:
  - *essential*: independent state that a student's action can write.
    Essential cells are the only cells a write can finally change.
  - *constant*: a value that no tick changes. It depends only on the
    source and its scope (ADR 0028). An author's value that no student
    can change is a constant.
  - *derived*: computed from other cells.

  A constant that is the same in every instance of its template slot is a
  *document constant*. It is stored once per session, in a pool at the
  front of the cells, so a rebuild never makes a new cell for it.
- **Instructions.** The dependency graph is a list of instructions. Each
  instruction is an operator bound to its input cells and to the cell or
  cells it writes. An operator may have an inverse, so that a request to
  change a derived cell can be turned into changes to essential cells.
- **Components and props are only names.** A prop maps to one cell or to
  a list of cells. Two props that are equal by construction (a reference,
  a copy) share one cell. So do two props that apply the same operator to
  the same cells (ADR 0033). Components are not nodes of the graph.
- **Only what leaves the core is computed.** An *output* is a prop a
  renderer reads or a score a grader reads. A cell that no output needs,
  and that the core does not read itself, is *dead*, and a build gives it
  no cell (ADR 0019).

The work is split by when it happens:

- **Build time** does all the work on strings and all the reasoning about
  the document's shape: parsing, compiling, building and scheduling.
- **Tick time** handles one request from a renderer on an input's cell,
  or one action (a submit, a trigger). A tick only reads the scheduled
  program and writes cells. It never looks at components, tag names or
  the DAST, with one exception: snapping a sticky group reads the
  component table (`document/sticky.rs`).

## The pipeline

Each stage is one function from the type above it to the type below it.
`lib.rs` has the same map with each name linked (`npm run doc`).

```
 DoenetML source
   │  @doenet/parser (scripts/parse-dast.mjs) → JSON or binary
   ▼
 dast/       dast::load → Dast
             flat, columnar nodes and one string table
   │
   ▼
 compile/    compile::compile(Dast) → Compiled        once per load
             lint → outline → parse → plan → link → seal
             → share → check (over a TemplateGraph)
             Compiled: the source and its Plans, a Template
             per document, repeat body and choice branch
   │
   ▼
 build/      build::build(&Compiled, &Session,        per structure
                          &mut MathStore, &Counts)                ▲
             → BuildOutput                                        │
             expand (and resolve) → define → emit                 │
   │                                                              │
   ▼                                                              │
 program/    BuildOutput::schedule_built → Program::schedule      │
             → Built { cells, program, components, .. }           │
   │                                                              │
   ▼                                                              │
 document/   Document { built, session, math, loaded }            │
             Document::load runs every stage above                │
   │            ▲                                                 │
   │            └── Request / PointRequest from a renderer        │
   ▼                                                              │
 tick/       Document::request → TickOutcome                      │
             snap → invert → recompute                            │
             a repeat's count changed: Document::rebuild ─────────┘
```

### Parse (`dast/`)

The JavaScript parser `@doenet/parser` turns the source into a DAST. The
core loads the DAST, as JSON (`dast/json.rs`) or in a binary wire format
(`dast/binary.rs`, ADR 0002), into a `Dast`: parallel arrays indexed by
`NodeId`, and one string table.

### Compile (`compile/`, ADR 0015)

The compile runs once per load and depends on the source alone. It turns
the DAST into a `Template` for the document, for each repeat body and for
each choice branch. Every prop in a template has a `Source`: a literal, a
default, an operator over references, a math expression, and so on. Every
reference has a `RefPlan`, which is its path: a list of steps whose kinds
planning decided, ending at a port of the type that the path reaches. So
a build follows a reference by walking arrays, and never compares names
(ADR 0032). Nothing in a plan names an iteration, so the work on strings
happens once per element of a template, not once per stamped copy.

The compile runs in stages (ADR 0027, ADR 0029, ADR 0030;
`Compiler::compile`). Each stage is a module of `stages/` with a single
entry function, which is all that the driver (`compile/mod.rs`) sees of
it. Each stage works through a view of its own, which holds what earlier
stages made as read-only and its own table as writable (`Outlining`,
`Parsing`, `Planning`, `Linking`, `Seal`; ADR 0031). It returns what it
made for the later stages. The types the stages hand on are in `ir/`.
Code that more than one stage uses is either in `read/` (the readers:
`refs.rs`, `maths.rs`, `source.rs`, ...) or beside the type it makes
(`ir/names.rs`, `ir/boxes.rs`).

| Stage | Module | What it does |
|---|---|---|
| lint | `stages/lint.rs` | Checks the rules that need only the DAST |
| outline | `stages/outline/` | Makes every element, template and name; plans nothing |
| parse | `stages/parse.rs` | Parses every `<math>`'s text once |
| plan | `stages/plan/` | Plans every element with its type's planner |
| link | `stages/link/` | Ties plans together; replaces the readers of failed elements with error boxes |
| seal | `stages/seal/` | Makes choice interfaces, checks arity, assigns keys and slot offsets, infers port types |
| share | `stages/share.rs` | Merges equal computations into one cell |
| check | `stages/check.rs` | Finds every error over the template graph, and each port's attributes |

The driver (`compile::compile`) lints once and then makes attempts. An
attempt runs outline through share (`Compiler::compile`), and then the
check. Up to linking, an element that fails is replaced by an error box in
place, within the attempt, because nothing has been made from its plan
yet. When a later stage or the check fails on an element, the driver
records that element's node and starts a new attempt from outlining, with
that node replaced by an error box (`plan_and_check`, ADR 0050, decision
4). A failure that names no node ends the compile with an error.

```mermaid
flowchart LR
    dast[Dast] --> lint
    lint --> outline
    subgraph attempt["one attempt: Compiler::compile"]
        outline --> parse --> plan --> link --> seal --> share
    end
    share --> check
    check -->|passes| compiled[Compiled]
    attempt -->|"a stage after link<br/>fails on an element"| retry["replace that element<br/>with an error box"]
    check -->|"fails on an element"| retry
    retry -->|"next attempt"| outline
```

**Lint** (`stages/lint.rs`) makes one walk over the DAST for the rules
that need nothing else, such as the accessibility rules. It looks up
attributes with `Dast::attr_peek`, which does not record the attribute
as read (ADR 0021). So lint can run first without changing which
attributes are rejected as unread (ADR 0027).

**Outline** (`stages/outline/`) makes every element, template and name.
It also decides what a reference reads of each element when the
element's own source decides it, such as a `<math>`'s type or a
`<collect>`'s collected type. It gives container copies their clones
(including a bare `$p` of a container, ADR 0093), and gives answers their
synthetic children. It plans nothing (ADR 0030).

**Parse** (`stages/parse.rs`) parses every `<math>`'s text once.

**Plan** (`stages/plan/`) plans every element. Each element is planned by
its component type's planner (see [Add a component
type](docs/guide/component.md#add-a-component-type)). A planner reads the
source and what outlining and parsing made, but never another element's
plan (ADR 0029). So elements can be planned in any order. What one
element shares with another, such as an extend's essential state, is
linked once all of them are planned. The methods of `PlanCtx` with one
caller stay in `ctx.rs`: each reads the planning state, which a planner may
not see by design.

**Link** (`stages/link/`) runs once every element is planned. An element
that reads an element that was replaced by an error box is replaced by an
error box too, and this repeats until nothing more changes. A dependency
between elements can be in the tree, in the plan or in the read list
(ADR 0050). Link also replaces with an error box every element that has
an attribute nothing read (ADR 0021), and ties together the state that
plans share.

**Seal** (`stages/seal/`) makes the choice interfaces, checks arity, and
assigns keys and slot offsets. It also infers every port's type
(`stages/seal/types.rs`, ADR 0032). This inference is a fixpoint over
every template, computed from the ports' sources and the references
between them. Every build reads the port types to decide what a cell
holds and whether a math value is symbolic.

**Share** (`stages/share.rs`, ADR 0033) makes equal computations share
one cell, by adding an alias to the plans. It works per template:

1. It builds a union-find over the cells that the ports will make. A
   reference is merged with its target, following its plan. A reference
   to a port of the same template is merged with that port, and an
   extend's referent in another template is reached through its path.
2. It then merges two derived ports when they apply the same operator to
   the same cells, are the same output of equal vector operators, or are
   the same math text. Two ports are merged only if their cells would
   carry the same request marks, port types and holds, and merging
   repeats until nothing changes. The referent's port is kept if there is
   one; otherwise the port with the lowest index is kept.

So an extend that overrides nothing an instruction reads shares the
referent's instruction, whatever its planner did, and so do two unrelated
elements that compute the same thing. Every build and the check's
template graph see this as a fact of the plan, so no build pays to find
it. Share also classifies the math expressions (`Plans::expr_class`), so
that a build lowers a subexpression that two maths in one scope share
only once (`Builder::lower`).

**Check** (`stages/check.rs`, ADR 0012, ADR 0014) comes last. It finds
every error the document can have, and it does all of its work over the
template graph (described below), which represents every iteration count
and every pick. It:

- stamps the template graph. Stamping fails on an element that cannot be
  built (`Stamp::fail`, which names the element to replace with an error
  box);
- rejects any dependency loop that could close at some iteration count,
  and finds the document's structural depth;
- defines the graph and walks it to find what every build reads of each
  port (see [Build](#build-build));
- checks the prefill rule;
- evaluates the constants (`compile/graph/eval.rs`, ADR 0037): which
  ports are constants, read only through stable references, and the
  range of each, which is exact for a document constant;
- checks every load-time choice against those constants: each parameter
  must be a constant, and every draw must be possible in every scope. It
  records each `<select>`'s `numToSelect` for the builds;
- warns of each request that no build could carry out (ADR 0026).

The check makes no program (ADR 0035). Every document goes through the
check, whether or not it has repeats, so a load is always the same
sequence of steps. What happens to an element that cannot be built is
described in [An element cannot be
built](docs/guide/what_happens_when.md#an-element-cannot-be-built). The
input signature (ADR 0017), which compares two versions of a document, is
also computed from the template graph's definitions
(`compile/graph/signature.rs`), with an engine of its own for the hash of
a math value.

#### The template graph (`compile/graph/`)

The template graph lets the check reason about every iteration count and
every load-time choice without building each one. It stamps every live
template once, from the plans alone. One iteration stands in for every
iteration of a repeat, and every option of a select and every case of a
conditional content is stamped. The stamping runs in the order a build resolves references.

The graph has a node for every port of every element, and for every
component that the stamping makes beside them: a stand-in for a choice's
interface, a stand-in for a whole pick, a case, a `$ref` child, a
collect's copy, a point list's point. It also has a node for each value
that a read passes through: a leaf inside a math expression, a choose
over a dynamic index, a gate. There is an edge for every dependency,
labelled with how the read moves between iterations (`Coord`).

The cycle and count checks run over the graph
(`compile/graph/cycles.rs`). They use Tarjan's algorithm with a
Bellman-Ford pass per strongly connected component (ADR 0012), a loop
check on the graph of repeats, and the structural depth with its
warnings. A cycle is reported by its first node, in stamping order, that
is a port of a named component.

Every node carries its definition (`Def`), as a build's slot carries its
source. Define runs over the graph (`compile/graph/define.rs`): it makes
cells by a union-find over the aliases, finds the flags that hold each
cell, orients the author's operators, checks the prefill rule, and runs
the writable and live walks. The classes those walks find become the
ports' attributes. The refuse warnings are computed from the same cells
(`compile/graph/refuse.rs`).

`tests/load_check_is_sound.rs` checks that every dependency of every
build, at every iteration count and seed, is an edge the graph has, with
a label the iterations satisfy.

The template graph replaced the *abstract build*, which stamped the
document through a view that folded every iteration into one (ADR 0032,
step 8). Before that build was removed, the graph was checked against it
on every document: the graph, definitions, walks, warnings, failures and
input signature all had to agree. The graph keeps that build's order of
components, so a message names a component the same way.

#### The compile's tables and output

Each stage keeps its own table (ADR 0031). A template is the combination
of these tables: outlining's part (`Outlined`, read-only once outlining
is done), the error-box and planning part (`Tables`), and sealing's part
(`SealedTemplate`). They are put together into `Plans` when the compile
is done.

The result of the compile is `Compiled` (`ir/compiled.rs`): the source
and the `Plans` made from it. The plans hold the templates, their plans,
the ports' attributes that the check found, and the source's diagnostics,
including the check's warnings. The stages borrow the source, which is
passed to each stage that needs it, and produce `Plans`; only the
finished `Compiled` owns the source. A build reads the source and plans
together as a borrowed `CompiledRef`. A `CompiledRef` can come from the
check, from the source the compile planned, or from a `Compiled` that a
document keeps (`Compiled::view`).

### Build (`build/`)

A build turns the compile into cells and instructions for one particular
structure: a particular iteration count for every repeat, and a
particular draw for every select. It has three steps.

A template is compiled once, and stamped once per scope. For example, a
document with a repeat `r` has two templates. A build at an iteration
count of 3 stamps the document's template into scope 0, and the repeat's
body into one scope per iteration. A point `p` in the body becomes three
components, `$r[1].p`, `$r[2].p` and `$r[3].p`, each with its own slots:

```mermaid
flowchart LR
    subgraph compiled["Compile: once per load"]
        T0["template: the document<br/>(contains repeat r)"]
        T1["template: r's body<br/>(contains point p)"]
        T0 -.->|"r's body"| T1
    end
    subgraph built["Build: at count 3"]
        S0["scope 0: the document"]
        S1["scope of r[1]: p"]
        S2["scope of r[2]: p"]
        S3["scope of r[3]: p"]
        S0 --> S1
        S0 --> S2
        S0 --> S3
    end
    T0 -->|"stamped once"| S0
    T1 -->|"stamped per iteration"| S1
    T1 --> S2
    T1 --> S3
```

**Expand** (`build/expand/`) stamps each template into components once
per *scope* (the document, and each iteration of each repeat), and
resolves references to slots. Its working state is its `Builder`. What it
hands on to define and emit is an `Expanded`; no later step holds a
`Builder`.

**Define** (`build/define.rs`, ADR 0035) does four things:

- It merges aliased slots into cells with a union-find, and finds the one
  slot that defines each cell.
- It orients the author's operators (ADR 0026).
- It checks the prefill rule: a prefill must name a value that is not
  computed, unless that value is a counted value.
- It classifies every cell.

A given value (an attribute's value or a default) is essential only when
a student's action can write it (ADR 0018). `build/writable.rs` finds
these by walking back from every input prop to wherever a request on
each cell goes. A class is computed only when it is live (ADR 0019).
`build/live.rs` walks back from every root through what each cell needs.
The roots are the rendered props of rendered components, scores, inputs,
what an action or snapping reads, and repeat counts.

Both walks see the cells that the slots will make (`SlotCells`,
`build/slot_cells.rs`) only through each cell's definition (`Def`). A
definition gives two relations, once:

- what the cell *needs*: what its source reads, and the flags that hold
  it;
- where a request on the cell *goes*: what its inverse may write, never
  past a constant hold.

`Program::needs` gives the first relation again for the cells of a
finished build.

The check runs the same walks over the template graph and marks the
writable and live ports. These marks are *port attributes* (`PortAttrs`),
stored by template slot in the check's table for each template
(`Checked`). Every build classifies its cells by these attributes, so a
slot has the same class in every build. A class that no port names, such
as that of a synthesized component like a choice's interface, is live
when something live reads it (`Defined::by_attributes`). A build's own
walks are what the tests use to check the attributes. What define makes,
`Defined`, is what emit reads.

The refuse analysis (`program/refuse.rs`) decides which requests must be
refused because the write they need would also move the requested cell
along another path (ADR 0026). It is one rule over a graph. The check
applies it to the template graph's cells (`compile/graph/refuse.rs`), and
a document applies it to its program (`Interactive::refused_bits`).

**Emit** (`build/emit.rs`) numbers the cells: first the constants, with
the session's pool of document constants at the front (ADR 0028), then
the essential cells, then the derived cells. It binds the operators to
their cells as instructions, seeds values and compiles the formulas of curves. A
dead class gets no cell: its props name the single dead cell, a constant
NaN, and its instruction is never bound. If a live class needs the dead
cell, as an instruction's input or as a hold's flag, the build fails
(`Error::Unchecked`). With `LoadOptions::prune` off, every class is
computed.

Emit also makes the constants (ADR 0028):

- A document constant (marked by the port attribute
  `PortAttrs::DOCUMENT_CONSTANT`), an operator's constant and the
  missing-referent cell use a cell of the session's **constant pool**.
  The pool has one cell per distinct value. Every build starts its cells
  from the pool and appends to it, so a document constant has the same
  cell index in every build of the session.
- Every other constant is a *scope constant*, and gets a cell of its own.
- An instruction whose inputs are all constants made in its own scope or
  a scope around it is **folded** (`Emit::folded_slots`). Its outputs are
  numbered among the constants, it is run once when emit ends, and the
  program keeps no instruction for it.
- A *counted value* is one a build counts from the structure it stamped,
  such as a collect's count of items from a repeat, or a section's number
  after a repeat. It is a derived cell in every build, never a constant.
  The check marks the ports that hold one (`PortAttrs::COUNTED`).

#### What a build reads

A load compiles once and then builds until the structure settles
(`settle` in `document/load.rs`). After each build, the document computes
every derived cell. If some repeat's `count` cell then disagrees with the
iteration count that build used, the next pass builds again at the new
counts, carrying this pass's essential values. The structural depth that
the check found bounds the number of passes; a structure that has not
settled by then is a bug in the core (`Error::Unchecked`). A rebuild runs
the same loop, starting from the counts that the count cells hold when
the tick changes them.

```mermaid
flowchart TD
    compile["compile once"] --> build
    build["build at the current counts:<br/>expand → define → emit"] --> schedule["schedule_built"]
    schedule --> compute["compute every derived cell"]
    compute --> settled{"does every repeat's count cell<br/>hold the count this build used?"}
    settled -->|yes| doc["Document"]
    settled -->|"no: read the new counts"| build
    settled -->|"no, and no passes left"| err["Error::Unchecked"]
```

A build learns the document's structure from the counts it was asked to
build (`Counts`) and from the session's seed. These decide how many
iterations each repeat has, and so which iteration or item an index
names, what a collect gathers and what a select draws. The cycle check
reasons about the template graph, which represents every count and every
draw, and `tests/load_check_is_sound.rs` checks every build against it.
A structural read that the graph does not model is one that the cycle
check cannot see.

Only expand (with resolve) reads the counts. If define finds a loop of
aliases, that is a gap in the check, reported as `Unchecked`. Emit reads
nothing about the structure (ADR 0035). As a result, the check needs only
the graph and the cells' definitions, never a numbered cell or a bound
instruction. This gives a rule for where code goes:

- A rule about what a cell *is* (its class, what it needs, where a
  request on it goes, what an author may reference) belongs in define or
  earlier.
- A rule about how a cell is numbered or how an instruction is bound
  belongs in emit.
- A diagnostic raised in emit is in the wrong place, and a structural
  read in emit is a bug.

A build reads the compile and the session, never the template graph. The
check hands a build facts about template slots (the port attributes and
the structural depth), and the graph itself is dropped when the check
ends (ADR 0036).

A build reads the `Session` (`session.rs`) and returns the next one. The
session is everything that survives from one build to the next: the
scope table, every essential value keyed by (scope, template slot), the
strings made at run time, the random seed, the math engine with the
handle of each constant expression, and the constant pool. The old
session is not changed until a build succeeds, so a failed rebuild leaves
the document as it was.

### Schedule (`program/`)

`BuildOutput::schedule_built` sorts the instructions topologically
(`Program::schedule`) into a `Program`, and returns the `Built` (the
cells, the program and the component table) with the session the build
returned. `Document::load` uses it. `BuildOutput::schedule` does the same
and wraps the result in a `Document`.

### Document (`document/`)

A `Document` is a loaded document. It holds:

- what one build made, which a rebuild replaces: the cells and what each
  holds (`value_types`), the program and its symbolic state, the
  `ComponentTable` and the string table;
- what a rebuild carries over: the session, what the load decided
  (`Loaded`: the compile, the keys, and the source's literal attributes
  for a renderer), and how ticks recompute.

The `Document` is the API that the wasm binding and the tests use.

### Tick (`tick/`)

A tick handles a request: it snaps, inverts, writes essential cells,
recomputes what is downstream, and reports a `TickOutcome`. See [A user
drags a point](docs/guide/what_happens_when.md#a-user-drags-a-point).

```mermaid
flowchart TD
    req["Request or PointRequest"] --> accept{"interactive, not refused,<br/>a value the cell can hold?"}
    accept -->|no| dropped["dropped"]
    accept -->|yes| snap["snap: sticky groups"]
    snap --> invert["invert down to essential cells"]
    invert -->|"undefined, or reaches only constants"| dropped
    invert --> write["write the essential cells<br/>and mark them touched"]
    write --> recompute["recompute: Full or DirtyClosure"]
    recompute --> settled{"structure settled?"}
    settled -->|yes| outcome["TickOutcome"]
    settled -->|"no: a count changed"| rebuild["Document::rebuild"]
    rebuild -->|succeeds| outcome
    rebuild -->|"fails: undo the writes,<br/>drop every request"| outcome
```

A request on a cell that is not interactive, on a cell whose request the
refuse analysis rejects, with an infinite value the cell does not accept,
or with a value the cell cannot hold is dropped before inversion
(`Document::tick`, `document/request.rs`). After the tick, any follow-up
ticks run: a button pressed by the document, such as a `triggerWhen`
(`Document::tick_and_follow`, ADR 0042).

### View (`view/`, ADR 0120 step 5)

A `View` is what a viewer was sent of a `Document`: the tree, with
element ids by stable component identity (DAST node and scope), what the
host's flags withhold, and, after each tick, the changes of the elements
that read a changed cell (every element after a rebuild). It produces the
API's types (`api::Tree`, `api::TreeChanges`). It is the only tree: the
bridge that built one in JavaScript was removed once the viewer and the
API read the view (ADR 0120). The cells worker turns it into the flat
DAST the renderers and the worker interface take
(`packages/doenetml-worker/src/cells/flatDast.ts`).

### The worker and the bridge

The core runs in a web worker of its own (built as `cells-worker.js`, shipped
as `doenetml-worker/index.js`, ADR 0020). The viewer talks to the worker through Comlink. The bridge
(`packages/doenetml-core/src/cells/bridge/`) translates between the renderer's
vocabulary and the core's: it turns the component table into the flat
DAST that the renderer draws (the view's tree, as `flatDast.ts` turns
it), turns each renderer action into requests or
an action, and turns the cells a tick changed into updates for the
elements that read them. After a rebuild, it recomputes every element.

```mermaid
sequenceDiagram
    participant R as Renderer (main thread)
    participant W as Worker (worker.ts, session.ts)
    participant B as CellsBridge (bridge.ts, actions.ts)
    participant C as Core (cells-wasm)
    R->>W: setSource(dast), then returnDast()
    W->>B: loadCellsDocument(dast)
    B->>C: new Core(DAST as JSON, seed)
    C-->>B: component table, cells, diagnostics, error boxes
    B-->>R: the flat DAST of every element
    R->>W: dispatchAction(renderer action)
    Note over W: dropped if a newer move<br/>of the same kind arrived
    W->>B: dispatch(action)
    B->>C: request, request_points, submit or trigger
    C-->>B: the changed cells, and whether it rebuilt
    B-->>R: updates for the elements that read a changed cell
```

## The main types

| Type | Where | What it is |
|---|---|---|
| `Dast` | `dast/mod.rs` | The parsed source, as parallel arrays indexed by `NodeId`. |
| `ComponentType`, `ComponentDef`, `PropDef` | `components/` | The tag vocabulary: each type's props, where each prop's value comes from (an attribute, its children, an operator over its own props, or its planner), its flags, and its planner. |
| `Compiled`, `CompiledRef`, `Plans`, `Template` | `compile/ir/compiled.rs`, `compile/ir/template.rs` | The compile's output: the source and its `Plans`, with one template per document, repeat body and choice branch, and a plan for every prop and reference. Made once per load. A build reads it as a `CompiledRef`. |
| `TemplateGraph` | `compile/graph/mod.rs` | Every live template stamped once from the plans: the ports, the values stamped beside them, and what each reads, labelled by how the read moves between iterations (`Coord`). Each node is defined as a build's slot is (ADR 0032, step 8). The check's stamping failures, cycle check, define, walks, refuse warnings and the input signature all read it, and every build is checked against it (`tests/load_check_is_sound.rs`). |
| `Defined` | `build/define.rs` | What define made of a build's resolved slots: the cells they will make (`SlotCells`), and each slot's class (essential, live), taken from the port attributes that the compile keeps (ADR 0035). Emit reads it. |
| `BuildOutput` | `build/mod.rs` | The cells, instructions and component table of one stamped build, before scheduling. |
| `Session`, `Counts`, `Pool` | `session.rs` | What survives every build: scopes, essential values, strings, the seed and the constant pool (ADR 0028); and the counts a build stamps. |
| `MathStore` | `session.rs` | The math engine, and the handles of the source's constant expressions. The document owns it beside the session and lends it to each build and tick (ADR 0015, amended 2026-11-05). |
| `Structure` | `build/structure.rs` | What one build made: its repeats, and the keys of its essential cells. |
| `Program`, `Instr`, `Op`, `VecOp` | `program/` | The instruction set. `Op` (`scalar.rs`) is a scalar operator, with its evaluation and inverse. `VecOp` (`vector.rs`) reads and writes several cells. Symbolic operators call the math engine. A `Program` is read-only while a tick runs; the state its symbolic instructions keep between runs is a `SymState`, stored beside it in the document. |
| `Document`, `Built` | `document/mod.rs` | A loaded document and its API: what one build made (`Built`, which a rebuild replaces and which the document reads through), the session, the math store, and what the load decided. `output_cells` and `is_live` (`document/outputs.rs`) say which cells leave the document and which it computes. |
| `Renders`, `Live` | `components/decl.rs`, `build/mod.rs` | Where a component type is drawn (always, never, or only in a graph), which decides whether its `rendered` props are outputs; and a build's bit per cell saying whether it computes that cell (ADR 0019). |
| Index types (see below) | `index.rs` | Positions in the core's arrays, each its own type. |
| `ComponentTable` | `document/table.rs` | The components, stored by column: type, name, parent, children, the component each reference refers to (`referent`, ADR 0024), and the cell index of each prop. `prop_cells` lists those indices one component after another, starting at `prop_base[c]` (ADR 0016). The cells they name are not contiguous, since emit orders cells by class and aliased props share a cell. References and renderers read it. |
| `Request`, `PointRequest`, `TickOutcome` | `tick/` | A tick's input (set a cell; move points together) and its result. |
| `Recompute`, `DirtyClosure` | `tick/eval.rs` | The document's setting for how a tick recomputes: every instruction, or the dirty closure of what changed, whose tables are `DirtyClosure`. |
| `Diagnostic` | `diagnostics.rs` | An error, warning or lint finding, tied to a DAST node (ADR 0013). |
| `Engine`, `Tree`, `Tape` | `sym/` | The symbolic engine behind math cells: math-expressions-rs, called directly (ADR 0008, ADR 0011). A math cell holds a handle into it. `Tape` compiles a curve of constant shape to numeric steps. |

**Index types** (`index.rs`). Each position in the core's arrays has its
own type over a `u32`, made by `index_type!`, so that one kind of index
cannot be passed where another is expected; `index()` gives the
position. They are:

- `CellIdx`: a cell. A text cell holds a `StrId` as its value
  (`StrId::to_value`).
- `CompIdx`: a component in the component table.
- `NodeId`: a DAST node.
- `StrId`: a string in a string table.
- `ScopeId`: one of the session's scopes.
- `OperandIdx`, `MemoIdx`, `SymIdx`: a program's operands, its symbolic
  memo, and its symbolic instructions.
- The compile's and the build's ids: `TemplateId`, `ElemId`, `RefId`,
  `ChoiceId`, `ElemKey`, `ExprId`, `SlotId`, `Handle`.

Two lists mix kinds of entry, and their types say so. A child list's
`ChildEntry` (`document/table.rs`) is either a component or a text
child's string. A literal attribute's `AttrValue` (`dast/attrs.rs`) is
either a string or text that the attributes keep. A math expression's
leaves also say what they are by their type: `Expr<L>` and `sym::Tree<L>`
hold `RefId`s in the compile, `SlotId`s in a build, and `CellIdx`s once
emit rebinds them.

## Where to change things

The reading paths, organized by what you came to do, are chapters of the
crate's rustdoc (`npm run doc`, the `_guide` module). Each is a file under
`docs/guide/`:

- [`renderer.md`](docs/guide/renderer.md): drawing a loaded document, and
  changing what a renderer reads.
- [`component.md`](docs/guide/component.md): adding a component type or
  an operator, and changing how a request is inverted.
- [`compile.md`](docs/guide/compile.md): the compile's stages, each
  stage's module, entry point and table, error boxes and the retry.
- [`what_happens_when.md`](docs/guide/what_happens_when.md): what happens
  when a document loads, a user drags a point, a repeat's count changes,
  an element cannot be built, the language server asks for diagnostics,
  or an answer is submitted.

## The other crates

- `crates/cells-wasm`: the browser binding.
- `crates/cells-docgen`: the generator of synthetic DoenetML behind the
  fixtures. `tests/load_check_is_sound.rs` checks a small document of each
  of its shapes.
- `crates/cells-bench`: fixture helpers, the `stats` binary, and the
  `golden` example behind `scripts/golden-diff.sh`. Performance across
  cores is measured in `packages/benchmark`.

## Checking a change

- `cargo test` runs the unit and integration tests. Many of them check
  the scheduled program against `testing/reference.rs`, a simple
  recursive evaluator that ignores the schedule.
- `testing/dast.rs` builds a DAST in Rust, for a unit test of the core
  that needs neither the parser nor node. `tests/dast_builder.rs` checks
  it against the parser.
- **Component specs.** A component's spec (`testing/spec.rs`, ADR 0016)
  sits beside its definition. For example,
  `components/geometry/circle.spec.rs` is the spec of
  `components/geometry/circle.rs`, which includes it as a test-only
  module (`#[path = "circle.spec.rs"] mod spec;`). A type defined in its
  family's `mod.rs` (such as the slider) has its spec beside that
  `mod.rs` (`components/inputs/slider.spec.rs`), and is included there.
  Each `spec!` case gives DoenetML, a sequence of requests, and the
  values an author should see after each request. Every case is also
  checked against the reference evaluator and against the component's
  cost snapshot in `components/snapshots/`. `SPEC_UPDATE=1` rewrites a
  snapshot; review the change together with the code that caused it.

  A new component needs a spec. A unit test (`components/mod.rs`) fails
  for a component without one, or with a spec file that its definition
  does not include, unless the component is listed in `WITHOUT_SPEC`.
  That list only shrinks: writing a listed type's spec means removing it
  from the list.
- `tests/load_check_is_sound.rs` checks that the load's check is sound:
  what the compile's check finds about a document holds for every build a
  student can reach. It builds every golden document, the regressions and
  constructs it lists, and one small document of each shape that
  `cells-docgen` makes, at iteration counts 0 to 4 and four seeds. (The
  corpus is chosen to cover constructs, not for size.) It checks that:
  - a document that passed the cycle check never fails a build with a
    cycle or with a structure that does not settle;
  - each build matches the template graph (`build/coverage.rs`): every
    dependency is one the template graph has, with a label its
    iterations satisfy. This tests the assumptions the cycle check rests
    on directly, instead of waiting for a missed cycle;
  - classification is sound (ADR 0018): at each count and seed, nothing
    that a build's own walk finds writable is a port the check did not
    mark writable. Every request on an interactive cell, and every submit
    and trigger, made with every value essential (`LoadOptions::classify`
    off), writes only cells that the attributes make essential;
  - constants are sound (ADR 0028): a slot that is a constant in one
    build of a scope is the same constant in every build of that scope,
    at every count, and a document constant is the same in every scope of
    its template.
- `tests/constants.rs` counts each document's constants and pool. It
  checks that a full recompute changes no constant, that a folded curve
  is still drawn, and that a document constant keeps its pooled cell
  through rebuilds. `tests/live.rs` checks that folding, like pruning,
  changes no live value (`LoadOptions::fold` off against on), and that
  sharing does not either (`LoadOptions::share`, which turns off the
  compile's share stage, ADR 0033).
- **What a test may request.** A test of a component requests only what
  a renderer would, through an input where no renderer requests it
  directly. A test of the core's machinery (an inversion through a
  `<number>`, a forced count) uses `testing::request_unchecked`, and,
  where no input reaches its document, loads with classification off. A
  test that reads a prop that no renderer reads (a circle's diameter, a
  line's slope) loads unpruned (`test_utils::load_unpruned`), as the
  JavaScript worker's parity harness does. A spec reads an unpruned
  document and ticks a pruned one beside it. The two must agree on every
  live cell (`testing::live_cells_agree`), and the spec's cost snapshot
  is the pruned one's.
- `tests/live.rs` checks the live attribute (ADR 0019) on every golden
  document and on `sir.doenet`, at four seeds and counts 0 to 4. It
  checks that nothing a build's own walk finds live is missing from the
  attribute; that every output and every essential cell is live; that
  everything a live cell needs (`Program::needs`) is live; that a cell
  held by a constant flag accepts no request; and that a pruned load and
  an unpruned one, given the same requests, submits and triggers, hold
  the same value in every live cell. `tests/outputs.rs` checks the marks
  and which components are rendered.
- `tests/safe_edits.rs` tests `compare_versions` (ADR 0017) the same way.
  Every golden document, and a few documents with inputs of every kind,
  get generated edits. For every edit that `compare_versions` calls safe,
  a generated session's saved state is restored into the edited version.
  Every input must then come back as the student left it (or, where the
  student left it unchanged, at the new starting value), and every point
  must stay inside its graph. `SAFE_EDITS_LONG=1` runs many more edits
  and sessions, and also `fixtures/sir.doenet`.
- `scripts/golden-diff.sh [base]` compares every component's props,
  after load and after a fixed script of requests, against a base commit,
  loaded unpruned. A refactor should leave the output identical.
- `packages/benchmark/scripts/perf-diff.sh [base]` compares speed against
  a base commit, loaded pruned as a browser loads (`CELLS_PRUNE=1`).
- `scripts/tick-diff.sh [base]` and `scripts/load-diff.sh [base]` compare
  a tick and a load, natively, against a base commit, over the synthetic
  shapes of `cells-bench`. A change to the compile or the build records
  both results in its ADR: a pass that makes a tick cheaper is paid for
  at every load, and the load is where the cost shows.
  `docs/load-cost.md` has the history of the load time and where it goes.
- `npm run coverage` runs every test in a separate process under coverage
  instrumentation. It needs `rustup component add llvm-tools-preview`,
  and takes about five minutes. It rewrites two reports:
  - `docs/rare-code.md`: which lines of the core few tests reach, by
    module, file, function, and the group of tests that reaches them.
    This is a map of where machinery serves few purposes, not a gate;
    rerun it when the question comes up.
  - `docs/capabilities.md`: what the engine's code is for. It starts
    from the capabilities listed by hand in `scripts/capabilities.mjs`
    (each a name and the files or functions that exist for it), and
    reports which tests ask for each capability and what each costs per
    test that asks for it. When code moves, or a new mechanism is added,
    edit that list. `npm run lint` fails on an entry that names nothing,
    and the report's "unexplained" code is what the list does not cover
    yet.

  `npm run coverage:report` rewrites the reports from the last run's
  table (`results/coverage/matrix.json.gz`).
- `npm run doc` builds the contributor docs as CI does, with private
  items and with warnings denied, so a broken intra-doc link fails the
  build. `npm run doc:public` builds the public API alone, which is what
  `cells-wasm`, the bridge and a test author read. It also denies
  `missing_docs`: every `pub` item is API (`unreachable_pub` rejects one
  that is not), and must have a doc comment. The `_guide` chapters
  (`docs/guide/`) are in both builds.

### Keeping the shape

The crate's structure is described by its module tree and its rustdoc
(`docs/rustdoc-organization-plan.md` set this up). To keep it that way:

1. A module is one of three things: a stage (one entry function, one
   output table), a table or IR type that the stages share, or a reader
   that several stages run. Its parent directory says which
   (`compile/stages/`, `compile/ir/`, `compile/read/`). Code that is none
   of these is a file in its parent module.
2. A submodule is private unless its parent re-exports what others need.
   `unreachable_pub` enforces that `pub` means API, and `missing_docs`
   enforces that the API is documented.
3. When a type's methods are spread over several files (`Outlining`,
   `Planning`, `Reader`, `Seal`, `Builder`, `SlotCells`, `Stamp`,
   `Document`, `Built`), every `impl` block of it has a doc comment
   naming the stage or role it serves and what it reads and writes.
   Rustdoc shows that comment as a heading over the block's methods on
   the type's page. Rustdoc does not keep the blocks in a fixed order, so
   each heading must make sense on its own.
4. Every `mod.rs` lists its submodules in reading order, one line each;
   rustdoc's own list is alphabetical.
5. A method belongs to the struct of the stage that runs it. A stage
   holds earlier stages' tables read-only, and owns its own table.
6. New explanations for people go in a `_guide` chapter under
   `docs/guide/`, linked from here. This file is the map, not the manual.

### One place for each question

Fixes made one case at a time once left the compile with many answers to
one question. Each of these is asked in one place; a new case is a change
there, not a function beside it.

| Question | Asked of |
|---|---|
| What a group, an iteration, an option or a case holds, and whether that is one component (LISTS-2.4) | `compile/read/holds.rs`, and `compile/held.rs` before outlining is done |
| Which element a reference names | `static_target`, `ref_target` (`compile/read/refs.rs`) |
| Whether an input holds a list (LISTS-1.7) | `is_list_input` (`compile/read/values.rs`); of its own `list` alone, `Dast::says_list` |
| How many entries a reference gives | `static_entries` (`compile/stages/plan/lists.rs`); from the source, `list_written` and `sequence_written` (`compile/read/`) |
| What messages a document has | `compile_listing` (`compile/mod.rs`), for a load and for the editor (ADR 0013) |

Two more rules keep it so:

- The third fix of one question replaces the earlier ones, and does not add
  a case.
- `tests/counts_that_only_go_down.rs` counts the lines that compare a tag
  with a string, the tables of the compile, and the passes over the source
  and over the messages. Its limits only go down; raising one is the
  maintainer's decision.
