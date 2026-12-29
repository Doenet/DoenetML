# Each stage of the compile has its own table

Status: accepted 2026-11-03. Proposed 2026-11-02; every step is done (see
Migration). Amended 2026-11-02: the boundaries the tables draw leak in
three places (error-boxing, the planner context, code more than one stage runs);
see "Where the boundaries leak".

ADR 0030 made each stage of the compile a function of what it reads, and
its results values: outlining's `Outline` and `Settled`, parsing's
`Parsed`, planning's `Planned`. But most of what the stages make is
none of these. It is one row per element, `Elem` (`compile/plan.rs`),
which every stage writes in place: outlining pushes it, planning fills
its plans, linking aliases slots in them, error-boxing rewrites it, and sealing
gives it a key and a slot offset. So which stage made a field is
something one learns by reading the code, and nothing stops a stage
from writing a field it should only read.

This ADR splits `Elem` into one table per stage, parallel to each
other: row `e` of each is element `e`. A stage fills its own table and
reads earlier ones.

## Context

`Elem`'s fields by the stage that writes them:

| Field | Written by | Read by |
|---|---|---|
| `node`, `name`, `name_scope`, `planned_as`, `cloned` | outline | every later stage, the build |
| `component_type` | outline (a `<math>`'s settled type); error-boxing (`Error`) | every later stage, the build |
| `children` | outline (`Child::Macro(RefId::NONE)` placeholders); planning (a `$ref` child's plan, or its error box); error-boxing (cleared) | planning, the build |
| `body` | outline (repeat, choice, a collect's type); planning (a collect's `from`, a point list's); error-boxing (reset) | planning, refs, the build |
| `extend` | outline (a container copy's); planning (the rest's); error-boxing (cleared) | planning, linking, the build |
| `props`, `n_public`, `hold` | planning; linking (a shared slot's alias); error-boxing (cleared) | linking, sealing, the build |
| `dead` | error-boxing | the build |
| `key`, `slot_off` (and the template's `n_slots`) | seal | the build, saved state |

Three things cut across stages:

- **Error-boxing rewrites what earlier stages made.** An error box is an element
  whose `component_type` is `Error`, so error-boxing an element planned or
  linked overwrites what outlining settled, and clears its children,
  body and extend, which outlining made. Whether an element is an error box is
  read off its type.
- **Planning writes into outlining's child lists.** A `$ref` child is a
  `Child::Macro` placeholder outlining leaves in a child list, which
  planning fills with the reference's plan, or replaces with an error box.
- **An `extend` is planned by whichever stage needs it first**
  (`plan_extend`): outlining for a container copy, planning for the
  rest.

## Decision

Each template holds one table per stage, each a `Vec` indexed by
`ElemId`:

| Table | Row | Made by |
|---|---|---|
| `elems` | what outlining settles: node, name, name scope, type, the type planned as, whether cloned, children, body shape, extend | outline |
| `plans` | props, `n_public`, hold, what planning adds to a body (a collect's or point list's `from`) | plan (link aliases shared slots in it) |
| `boxes` | live, error-boxed, or dead (under an error box) | error-boxing, in any stage |
| `sealed` | key, slot offset (and the template's slot count) | seal |

- **An error box is a row in `boxes`, not a type.** Error-boxing no longer rewrites
  outlining's row or clears planning's: an element is an error box when its
  `boxes` row says so, and the build makes an `_error` component for it
  and nothing under it. `Compiled` answers what type to read an element
  as (`Error` for an error box). An element error-boxed from the start of a compile
  (an earlier compile's error box, a tag outlining cannot read) is outlined as
  `Error` as now, having no other type.
- **A `$ref` child's plan is planning's.** Outlining gives each `$ref`
  child a dense id in its child list (`Child::Macro(MacroId, _)`), and
  planning fills a table of their plans, a reference or the error box made for
  one that cannot be planned.
- **Every `extend` is planned when outlining.** Since ADR 0029 a
  reference's plan reads only what outlining settled (types, bodies,
  clones), so outlining can plan every element's `extend` once the walk
  and the container copies are done, and decide its default prop as
  `plan_extend` does now. `extend` joins outlining's row, and a failure
  error-boxes the element when outlining rather than when planning; the
  diagnostic is the same.
- **Outlining's table is read-only after outlining.** It moves into
  `Settled` while the later stages run, so the borrow checker keeps it
  as outlining left it (ADR 0030), and is put back in `Compiled` with
  the other tables at the end.

`Elem` goes. A reader that wants a stage's facts reads that stage's
table; the build reads all four.

## Where the boundaries leak

Tables alone make a layout, not a wall. Three places cross them, and
each needs its own fix for the split to hold.

### Error-boxing

Error-boxing cuts across outlining, planning and linking by design, so it must
write only its own table. Today it writes four things that are not its
own:

- **Outlining's row.** `make_box` sets the type to `Error` and clears
  children, body and extend; `box_in_place` also drops a name the name
  table did not register (`drop_unregistered_name`). That only happens
  to an element whose name was a duplicate, which outlining finds when it
  pushes the element, so outlining drops the name there, and error-boxing
  never touches the name.
- **A row of outlining's table, added while planning.** A `$ref` child
  that cannot be planned is error-boxed by pushing a new `_error` element
  (`push_error_elem` in `plan_all`), the one exception to "only
  outlining makes elements" (ADR 0030, step 4). Its error box goes in the
  table of `$ref` children's plans instead, and the build makes the
  `_error` component from that. The exception goes.
- **Planning's diagnostics.** The unread-attribute check removes the
  errors and warnings planners reported under what it error-boxes
  (`box_unread_attributes`). Instead, every diagnostic stays where its
  stage reported it, and the compile leaves out those on dead elements
  once, when it assembles the list, whichever stage error-boxed them.
- **What a reference plan reads.** `plan_ref` stops a path at an error box
  (`component_type == Error`). During planning that reads error boxes made so
  far, so a path through an element error-boxed in place plans differently
  depending on whether it was planned before or after the error box: an
  order dependence ADR 0029 meant to remove. `plan_ref` reads no error boxes:
  a path continues through an error box's outlined row, and the build reads a
  reference into an error box or under one as undefined, as it already does
  for an element under an error box.

What may read error boxes is then two things: linking (`box_readers_of_boxes`),
and `referent_type` while planning, which reads only the error boxes outlining
made (an element outlined as `Error`), so that planning, too, is
independent of its own order. A reader of an error box made while planning is
error-boxed when linking, as now.

### The planner context

`PlanCtx` wraps the whole `Compiler`. A planner under `components/`
reaches it only through `PlanCtx`'s methods, which is a narrow surface,
but the machinery behind them (`compile/planning/`) is `impl Compiler`
and can write anything: it indexes the templates directly in some 70
places, and writes `ChoiceDef`s, which outlining made. Until planning
runs against a view of its own, the tables are a layout.

The view is a `Planning` struct, and `PlanCtx` wraps it rather than
`Compiler`. It holds, read-only, outlining's table, `Settled` and
`Parsed`; and, writable, planning's table, the reference arena and
expressions (append-only), `Planned`, its caches and its warnings.
Planning's machinery is `impl Planning`. It does not error-box: a planner
returns its error, and `plan_elem`, outside the view, error-boxes. An owner
planning what it owns (ADR 0029: an answer its awards, a repeat its
iteration elements) writes those rows of planning's table, and no
others. What a choice's planner decides moves from `ChoiceDef` to
planning's table.

### Code more than one stage runs

`plan_ref` runs while outlining (a container copy's `extend`, an
answer's whens), parsing (a math's `$ref`s) and planning. It must read
only what every one of them has: the name table and outlining's rows
(and a choice's branches, which outlining makes). Today it also:

- **Expands container copies** (`outlined_elem`): a path through a copy
  not yet given its clones expands it first. That is outlining's work,
  done from inside the shared function, and a no-op afterwards. Instead
  `plan_ref` reports the copy it needs (an error naming it), and
  outlining's expansion expands that copy and plans the reference
  again; a copy reached again while it expands is still a cycle.
- **Reads planning's substitutions** (`ref_subst`: `$mi` in a `<when>`
  is the answer's submitted response). That substitution is planning's
  and moves to planning's view, which checks it before calling the
  shared function.
- **Writes outlining's `ChoiceDef`** (`iface_step` appends to `used`,
  the interface names references use, in first-use order). Which
  reference is planned first depends on the stage and the order, so the
  list does too. A step into an interface names the interface name by
  its name-table id, and sealing makes `used` from every reference plan,
  in the order they were planned.
- **Reads error boxes**, above.

What `plan_ref` writes is then the reference arena (append-only) and
`prop_sels`, a cache of a function of the source alone.

## Considered options

- **One table per stage across the whole compile, rather than per
  template.** Fewer `Vec`s, but every reader would index by (template,
  element) into a flat table through an offset per template, where a
  template's tables are what a build stamps one at a time. Per template
  matches how everything reads them.
- **Keep `Elem` and document who writes each field.** ADR 0030's step 1
  did this for `Compiler`; it showed what was wrong without stopping
  it. The table is where the stages' writes are kept apart, so that is
  where the split pays.
- **Keep error boxes as a type.** Fewer readers to change, but error-boxing would
  still overwrite outlining's row, and outlining's table could not be
  read-only.

## Consequences

- Which stage made a fact is the table it is in. A stage cannot write
  an earlier one's table: outlining's by the borrow checker, sealing's
  and planning's by being made only where their stage runs.
- An error box keeps what outlining and planning made of it, which the build
  ignores. Diagnostics of an error box are unchanged.
- The build reads four rows where it read one. The tables are indexed
  the same way, so this is the same number of lookups into smaller rows.
- `ChoiceDef` mixes stages the same way (outlining's branches and
  weights, sealing's interface); it is left for later.

## Migration

Each step lands alone, with the golden diff unchanged unless it says
otherwise.

1. **Sealing's table.** `key` and `slot_off` leave `Elem` for
   `Template::sealed`, a `Vec<Sealed>` that sealing makes, and the
   template's slot count goes with them. Done.
2. **Error boxes.** `Template::boxes`, a `Vec<BoxState>` (`Live`, `Boxed`,
   `Dead`), replaces an error box's `Error` type and `dead`; error-boxing writes
   nothing else of any stage's (no `make_box` clearing, no
   `drop_unregistered_name` outside outlining); diagnostics on dead
   elements are left out once, at the end; `plan_ref` reads no error boxes,
   and `referent_type` reads only outlining's while planning. Readers
   ask whether an element is an error box (`Compiled::is_box`) and what type to
   read it as.
   Done. A `BoxState::Boxed` row holds the error box as the build sees it
   (`Elem::as_box`: type `Error`, its node and name, nothing else), the
   stage that error-boxed it, and whether it is dead; sealing and the build
   read `Template::row`, which is that row for an error box and the element's own
   otherwise, and nothing reads `Elem::dead`, which is gone. The checks
   for an error box are `Template::is_box` and `is_dead`. An error box a reader of its
   referent's type may see is `Compiler::is_visible_box`: while planning,
   only one outlining made; `read_referent` finds the referent's element
   with `ref_target`, since an error box made in place keeps its outlined type.
   `plan_ref` stops a path only at an element outlined as `Error`, which
   has no children to go on to; through any other error box the path goes on,
   and the build reads what is under it as undefined. Error-boxing's report
   rule is `drop_reports_of_boxes`, run once at the end of the compile: an
   error box keeps its own error and loses its warnings, and what is under it
   loses both. That is what the unread-attribute check did for its own error boxes. For an error box made while planning or linking, its own warnings, and the errors and warnings of what is under it, reported before it was error-boxed, are now left out too, where they were reported before; no test or golden document has such a report.
   Tests: an error box keeps outlining's row (`compile/boxes.rs`), and a
   reference through an error box made while planning and a copy of what is
   under it give the same values and diagnostics in either order
   (`tests/diagnostics.rs`).
3. **`$ref` children.** Dense ids in child lists, and a table of their
   plans that planning fills, an error box among them; planning makes no
   element, and the debug assertion of ADR 0030 loses its exception.
   Done. `Child::Macro` holds a `RefChildId` into its template's
   `ref_children` (outlining's: the node, the element it is a child of,
   whether the path has an index) and `ref_child_plans` (planning's:
   `Ref`, `Boxed`, or `Unplanned` under an error box). Planning writes no child
   list and makes no element; the build makes an error-boxed `$ref` child's
   `_error` component from its row, while it walks the child lists, and
   that error box no longer takes a key. Outlining still makes an element for
   a `$ref` child an earlier compile error-boxed, as it does for any node error-boxed
   from the start. `drop_reports_of_boxes` leaves out a `$ref` child's
   error when what it is a child of is an error box, as when its error box was an
   element under it. Test: `compile/boxes.rs`.
4. **`plan_ref` reads only outlining's facts.** Container copies are
   expanded by outlining when a reference reports one it needs;
   `ref_subst` moves out of it; an interface step names its name by id,
   and sealing makes `used`.
   Done, with one change of plan for the substitution. A container copy
   whose clones are not made yet says so in its own row
   (`Elem::clones_pending`); `outlined_elem` reads, and fails with
   `Error::AwaitsClones` naming such a copy, which is never reported:
   outlining's expansion runs what reads references through `with_clones`,
   which makes that copy's clones and runs again, dropping what the
   attempt planned. A `$mi` in a `<when>` was a substitution planning set
   while it planned the condition (`ref_subst`); moving it to a wrapper of
   planning's would have left the math helpers, which parsing shares,
   asking which stage they are in. Which response such a `$mi` stands for
   is outlining's decision, made with the responses, so it is an outlining
   fact (`Settled::submitted`), and `plan_ref` plans the `$mi` as its
   response in every stage after outlining; `ref_subst` is gone. A
   `Step::Iface` names its name by name-table id; sealing gathers each
   choice's `used`, in the order the plans first name them, and where each
   is (`used_at`), which the build reads. `plan_ref` and `iface_step` now
   write only the reference arena and `prop_sels`. Test: a copy of what is
   inside a later copy's clones loads the same in either order
   (`tests/extend.rs`).
5. **Planning's table.** `props`, `n_public`, `hold`, a body's `from`
   and what a choice's planner decides leave `Elem` and `ChoiceDef` for
   `Template::plans`.
   Done. An `ElemPlan` row holds `props`, `n_public`, `hold` and `from`:
   the reference a `<collect>` gathers from, or the list a `<pointList
   extend="$l.points">` takes its points from, which was a body of its
   own (`Body::PointList`, gone; `Body::Collect` keeps only the type
   outlining settled). Planning makes the table before it plans; linking
   aliases shared slots in it. Sealing and the build read
   `Template::plan`, which is empty for an error box (`ElemPlan::NONE`), as
   `Template::row` is the error box's row. A choice's planner writes nothing in
   `ChoiceDef`: it reads whether the choice is reactive and its
   conditions, outlining's, and its decisions are its props, so nothing
   of `ChoiceDef` moved. Whether a name is an iteration index, which
   `plan_ref` read off the index element's props, is read from its
   outlining row (the hidden `<number>` outlining makes for `indexName`);
   reading it from planning's table had refused `$c[$i]` in a `<math>`,
   whose references are planned when parsing, since ADR 0030's step 4
   (fixed in its own commit before this step). `ElemPlan` keeps no
   `extend`: planning still clears one (`PlanCtx::alias_extended`), which
   step 6 settles.
6. **Every `extend` planned when outlining.** `extend` joins outlining's
   row.
   Done. `extend` meant two things: the reference the attribute names,
   and what the build copies, which planning decides (an extend of a prop,
   or a value an element aliases, `alias_extended`, is no copy). The
   first is outlining's row's `extend`, which `plan_extend` writes, only
   while outlining: a container copy's when it expands, every other
   element's once the copies have their clones (`plan_extends`), which
   error-boxes an element whose `extend` cannot be planned, as planning did. The
   second is `ElemPlan::extend`, which the build reads. `extend_refs`
   goes. Test: `compile/outline/copies.rs`.
7. **Planning's view.** `Planning`, holding outlining's table, `Settled`
   and `Parsed` read-only and planning's table writable; `PlanCtx` wraps
   it, and planning's machinery is `impl Planning`. Outlining's table
   moves into `Settled` while the later stages run.
   Done, as a split of the data rather than a new type. A template is
   three parts: `Outlined` (outlining's: parent, element rows, children,
   `$ref` children), `Tables` (error-boxing's and planning's: error boxes, plans, `$ref`
   children's plans) and `SealedTemplate` (sealing's). Outlining builds the
   `Outlined`s and the choices in its own state; they move into `Settled`,
   which `Compiler::compile` keeps in an immutable binding and every later
   stage holds as `&Settled`, so nothing can change outlining's table, or
   a choice as outlining made it, once outlining is done: the only
   mutable copy is gone. `Compiler` owns the `Tables`, and holds the parse
   as `&Parsed`. Sealing reads all of them through shared references and
   returns its own tables (`SealedTemplate`, and `ChoiceSeal`, a choice's
   interface and used names, which no longer live in the `ChoiceDef`
   outlining made). `Compiler::compile` puts `Compiled::templates` and
   `choices` together at the end, and no stage reads `Compiled::templates`
   while compiling: compile code reads a template through `outlined`,
   `view` and `tables`. So `Compiler`, while planning, is planning's view:
   what earlier stages made is read-only to it by type, and what it may
   write is its own table, the error boxes, and the append-only reference arena
   and expressions. `PlanCtx` still wraps `Compiler` and planning's
   machinery is still `impl Compiler`; making them a `Planning` type would
   rename every planning method without changing what planning can
   reach, and the shared code (`plan_ref`, math text, reading the source)
   would need a second home. `outlined_mut`, outlining's way to write its
   table, panics after outlining rather than failing to compile, but it
   has nothing to write by then. The golden diff is unchanged.
