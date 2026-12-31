# A type is what an author can name: one typing stage, three relations, and refinements beneath

Status: proposed 2026-11-25. Migration steps 1 to 5, 7 and 8 are done;
step 6 is begun. Amended by ADR 0105 (2026-12-09): a refinement is called
a fact of an analysis, is only ever an optimization, and raises no author
diagnostic; §1's rule on refinements and §9 are replaced by it, and
`cells-no-entry` is a well-formedness check, not a refinement. Replaces the framing of ADR 0064 (its §3, one conversion
table, and §4, `PortType::Bool`, become instances of the relations here;
its §1, §2 and §5 stand). Builds on ADR 0027 (the compile runs in
stages), ADR 0032 (plans are typed ports), ADR 0041 (every list is a
sequence), ADR 0043 (an operator is numeric or symbolic by its operands'
types) and ADR 0046 (missing is a value of its own). Read against the
DoenetML principles on Doenet/DoenetML's branch
`claude/wizardly-cray-9tas6j`: TYPES-1.1 and TYPES-2.1 to TYPES-2.5, REFERENCES-2.2
(REFERENCES-2.2), CHOICES-1.5, LISTS-2.5, VALUES-1.4, ACTIONS-1.3, ANSWERS-1.3 and
DIAGNOSTICS-2.7.

## Context

The core has no type system. It has six partial ones, each answering
part of "what is this value":

| Notion | Where | What it knows |
|---|---|---|
| `ComponentType` | `components/mod.rs` | the tag, except where `settled_type` reads a type off a `<math>`'s text |
| `PortType` (`Num`, `Text`, `Math`) | `compile/ir/port.rs` | how a port's cell is held; `Num` is the bottom, so a boolean, an integer and a misread string id are all `Num` |
| `ValueType` | `program/mod.rs` | the same three, per cell |
| `ValueKind` | `compile/read/values.rs` | what a reference reads, asked while planning; `None` through an index, an iteration or an interface name |
| `EntryKind`, `TextKind`, `PropDef::text`, `expr_of`, `ResponseKind` | `components/decl.rs`, the definitions | one fact each, per feature |
| `reads_as`, `extends_as`, `extend_reads`, `input_from_value` | `components/mod.rs` | which type changes an extend may make, as matches on types |

The checks that read them run in three stages. Outlining checks an
extend's type change. Planning checks a type mix, from `ref_value_kind`.
The seal's type pass (`stages/seal/types.rs`) checks a reference's shape
over the dataflow. ADR 0064's migration fills each stage separately, and
its "Left" list is the cases no one stage sees enough of: a mix through
an index or an interface name, an element child of an operator, a
boolean attribute given a number.

The principles state every type rule in what an author writes: a tag, a
prop, a list. None is stated in cells. So the rules have one natural
home, and the representation is beneath it.

## Decision

### 1. A type is something an author can say

A **type** is what a component, a prop, an entry or a reference *is*, in
words an author would use: "a text", "a point", "a list of maths". It is
decided from the DoenetML alone, before any value exists, and is the
same in every variant and every state (TYPES-1.1, TYPES-2.4).

Anything finer the core knows about a value is a **refinement** (§9):

> A refinement may narrow within a type. It never contradicts a type and
> never replaces one.

`settled_type` making `<math>(1,2)</math>` a `<point>` is a refinement
replacing a type, which this forbids. A boolean held in a number cell is
a refinement within `boolean`, which it allows, as long as nothing reads
the cell to decide what the value is.

### 2. The types

- **A tag.** Every component type is a type, named by its tag. LISTS-2.5's
  three kinds are declared on it: a **value** (`math`, `number`,
  `integer`, `text`, `boolean`), an **object** (`point`, `line`,
  `function`, `answer`, an input) or **content** (`p`, `section`, `m`,
  `label`, a wrapper of several components). All content is one type.
- **A list of T**: any number of entries, each a T (`mathList`, a
  `<collect>` of points, a repeat's iterations).
- **A tuple**: a fixed number of entries with a type for each position.
  An answer with a `<mathInput>` and a `<textInput>` has responses that
  are "a math and a text" (TYPES-2.2). A tuple whose positions all agree is
  a list of that type and is typed as one.

Three things are not types:

- **Written text.** `1 2 3` has no type until the place it sits in reads
  it (§4): numbers in a `<numberList>`, maths in a `<repeat for>`,
  numbers or texts by detection in a `<sort>` (TYPES-2.6).
- **Missing** (ADR 0046). Every type has the missing value. A reference
  that names nothing is a missing math (TYPES-2.2).
- **How many entries a math has**, whether it is a number now, whether a
  student can write it. These are refinements.

### 3. Three relations between types

Every rule that lets a value of one type be used as another is one of
three relations, declared by the types.

| Relation | Meaning | Examples | What happens |
|---|---|---|---|
| **is a** | usable wherever the other is wanted, unchanged | an integer is a number; a number is a math; a triangle is a polygon | nothing |
| **stands in as** | presents one prop of itself when a value is wanted | a `<mathInput>` as its math; a line as its equation; an `<ion>` as its name | the prop is read |
| **converts to** | a different value is made, which may be missing | a text to a number; a math to a point; a number to a text | a conversion, which declares whether it runs backward |

**is a** is transitive, and it is the only relation that is: a list of
T is a list of U when T is a U, so `<number>`s and `<math>`s in one list
are a list of maths.

**stands in as** has two forms (REFERENCES-2.2):

- A type that **is its value** (an input, an `<angle>`) stands in as its
  value's type and may then convert as that type does:
  `<number extend="$mi"/>`, `<point extend="$mi"/>`.
- A type that **has a value to show** (a line's equation, an ion's name,
  a label's text) stands in as that type and nothing further:
  `<text extend="$line"/>` is a mismatch.

A composite the DoenetML guarantees holds one component stands in as it
(§5).

**converts to** is REFERENCES-2.2's pairs: math, number and text among each
other, and text from a boolean; point, vector and coords among each
other; math from a point, vector or coords, and each of those from a
math; a list from the matching scalar. A boolean and a number, and a
text and a boolean, are not a pair (VALUES-1.4).

**The longest chain** from a type to a wanted type is one *stands in
as*, then one *converts to*, each optional, with *is a* free at either
end. A conversion never follows a conversion. Two types no chain
connects are a **mismatch**.

### 4. A place wants a type

A **place** is anywhere a value arrives: an attribute, a position among
an element's children, an operand, a leaf of math text, an operand of a
condition, a tag written over an `extend`. Each place declares the type
it wants, in one of four forms:

- **a type**: a point's `x` wants a number, `hide` a boolean;
- **the same as another place**: an `<updateValue>`'s `newValue` wants
  its target's type (ACTIONS-1.3), an award's content its answer's, which the
  answer's input decides (ANSWERS-1.3);
- **one type across its items**: a `<sort>`, `<shuffle>` or `<tally>`
  wants every item to be one type (LISTS-2.5), by *is a*;
- **named by a literal attribute**: `type="text"` (TYPES-2.5).

One judgment is applied at every place, `fit(have, want)`, with four
answers: the same (by *is a*), a stand-in, a conversion, or a mismatch.
What a mismatch does is the place's kind, not the pair's:

- **A tag that cannot be made** (`<boolean extend="$n"/>`) is an error:
  nothing can be put there (REFERENCES-2.2, `doenet-e0065`, `e0062`, `e0063`).
- **A value arriving where another type is wanted** (`<boolean>$n</boolean>`,
  `hide="$n"`, `<math>$b+1</math>`) is the missing value in its place,
  with a warning: the place is still made (VALUES-1.4, DIAGNOSTICS-2.7,
  `doenet-w0203`, `w0204`).

### 5. A composite's type

A `<group>`, a `<select>`, a `<conditionalContent>` and a repeat's
iteration are typed from what is written in them.

- One the DoenetML guarantees holds exactly one component (a group of
  one, a select with `numToSelect` a literal 1 or absent, a conditional
  whose every case holds one) *stands in as* it.
- Where several branches may be shown, its type is the one type every
  branch **is a**, if there is one. A `<number>` case beside a `<math>`
  case is a math. A `<point>` case beside a `<vector>` case has no type,
  though each converts to the other, since the conversion would depend
  on the branch shown.
- A name after a composite (`$s.go`) is typed the same way, over every
  component of that name (CHOICES-1.5).
- One that may hold any number of components of one type is a list of
  it.

### 6. An index

- Into **a list of T**: a T, for any index, literal or computed. Past
  the end it is missing.
- Into **a tuple**: the type of that position, and the index must be a
  **written literal** (`$a.currentResponses[2]`). Any other index
  (`[$k]`, whatever `k` is) is an error at load. So the typing stage
  reads tags and literals and never a value.
- Into **a value with entries** (ADR 0064 §2): an entry, a math or a
  number as the type declares. How many it has is a refinement.
- Into **a scalar type** (`$n[1]` of a `<number>`): an error at load
  (DIAGNOSTICS-2.7, `doenet-w0100`'s case).

### 7. Declarations

A component definition (`component!`) declares, as data:

- its kind (value, object, content), what it *is a*, what it *stands in
  as* and in which form, and what it *converts to*, each conversion with
  its direction;
- each prop's type, or a function of the element's written attributes
  and children that gives it (TYPES-2.1: a slider's `value` by its
  `type`, a choice input's `selectedValues` by its choices);
- for each attribute and each child position, the type it wants (§4).

These declarations are the one table. The typing stage reads it,
`components::types::export` gives it as data, and the schema and the
language server read that (TYPES-2.1). `EntryKind`, `TextKind`, `PropDef::text`,
`ResponseKind`, `reads_as`, `extends_as`, `extend_reads` and
`input_from_value` are restated in it and removed.

### 8. One typing stage

A stage of the compile (ADR 0027), after outlining and before planning,
with its own table (ADR 0031). It reads what outlining settled and the
declarations, and no value.

It gives:

- every element's type, and every prop's;
- every reference's type, walked along its path element by element
  (a name, an index by §6, an interface name by §5, a prop by §7);
- for every place, its `fit`: the same, which prop stands in, which
  conversion, or a mismatch with its diagnostic.

Planning reads that table. A planner asks no type question: it is
handed a reference already resolved to "this prop, converted so", or
the missing value where the place was a mismatch. `ref_value_kind`,
`Arenas::type_mix`, the type cases of `plan_extend_prop` and the checks
in `seal/types.rs` that produce an author's diagnostic go away.

### 9. Refinements

What the core knows beneath a type:

| Refinement | Within | Decided by |
|---|---|---|
| representation (`PortType`): a number cell, a string id, an engine handle | every type | the seal's type pass (ADR 0032) |
| numeric or symbolic | math and what is a math | the dataflow (ADR 0043) |
| the entries a written value has | a value with entries | its text (`<math>(1,2,3)</math>` has three) |
| writable, and through which inverse | every type | ADR 0018, ADR 0026 |
| constant | every type | ADR 0028 |

Each type declares the representations it allows (a boolean: a number
cell holding 0 or 1; a math: a number cell or a handle; a text: a string
id). The seal's pass keeps its fixpoint and now only chooses among them.

A refinement may produce one kind of author diagnostic: **an error that
a reference can never give anything** (DIAGNOSTICS-2.7), where the DoenetML proves
it. `$ms[1]` of `<math name="ms">5</math>` and `$mt[4]` of
`<math name="mt">(1,2,3)</math>` are legal by type and are errors by
refinement. Where the DoenetML does not prove it (`$mi[4]` of a
`<mathInput>`), the reference loads and is missing until it isn't. A
refinement never makes legal what the types refuse.

A refinement that disagrees with a type (a text port typed for a
boolean prop) is a bug in the core: an internal error, with a test that
no document reaches it, never an author's diagnostic.

### 10. Diagnostics

Every type diagnostic comes from the typing stage, names the tags the
author wrote, and says which relation was missing and the form that
works (DIAGNOSTICS-2.3, ADR 0064 §5): "a number is not a boolean: write
`$n != 0`". The codes are the principles'.

## Departures from the principles

Three decisions here differ from the principles as written, and should
be carried back to them:

1. **A number is a math** (§3). REFERENCES-2.2 counts an `<integer>` case and a
   `<number>` case as one type "for a `<number>` … but not for an
   `<integer>` or a `<math>`"; here `<math extend="$cc"/>` of them is
   allowed, since both are maths.
2. **An index into a tuple is a literal** (§6). TYPES-2.2 types a changing
   index when every entry it can reach shares a type; here it is
   refused.
3. **Only *is a* joins branches** (§5). REFERENCES-2.2's "two types that could
   each become T" becomes "two types".

## Considered options

- **Finish ADR 0064 as written** (`PortType::Bool`, one
  `conversion(from, to)`). Rejected as the system, kept as the behavior:
  it reaches the principles' answers, with the rules still spread over
  three stages and the type still partly read off the representation.
- **Author types as elements of the seal's lattice.** One inference,
  which sees through every alias and index for free. Rejected: it runs
  after planning, so planners cannot read it, and a rule about tags has
  to be encoded on ports and translated back for a diagnostic.
- **The typing stage alone, with the representation computed from the
  type.** Rejected: numeric or symbolic is a fact of the dataflow (ADR
  0043), not of a tag.
- **Number and math as two types with a conversion.** Rejected: a list
  of numbers and maths needs a second "same kind" relation beside the
  table, which LISTS-2.5 already had to state.
- **Entry count in the type** (`Math[2]`). Rejected: every rule gains a
  known-length and an unknown-length case, and what it would catch is
  DIAGNOSTICS-2.7's error, which a refinement gives.
- **A tuple index decided by the source** (`[$k]` where `k` is
  `<number>2</number>`). Rejected: the typing stage would evaluate
  values. The core's *constant* (ADR 0028) is too wide for it besides: a
  select's pick is one, and would give a type that differs by variant.
- **Writability and missing-ness in the type.** Rejected by the rule of
  §1: neither is something an author says a value is.

## Consequences

- One stage is the source of every type diagnostic, and a document's
  type errors are a function of its tags and literals.
- Planners get smaller: the type cases in them are answers they are
  handed.
- A new component type must declare its kind, its relations and what
  each of its places wants, or it does not compile.
- The seal's type pass keeps its work and loses its author diagnostics.
- The reference path walk (`plan_ref`, the seal's `Walk`) has to be done
  once, over elements, before planning. This is the largest cost.

## Open

The three questions this section held were decided by the user
(2026-12-02):

- **A reference's path is worked out once.** Once outlining is done the
  names are final (ADR 0030), so `plan_ref_naming` walks each reference
  from a template and scope once and keeps the walk
  (`Arenas::freeze_walks`); a later plan of it is a copy, its own
  `RefId`, since a pass may change one use's plan (a coordinate read of
  a math's entries). **Done** (2026-12-02): about one walk in seven from
  planning on was a repeat. Outlining's own walks are not kept: names
  and types still change while it runs.
- **"The same as another place" is ordered by a dependency graph.** Once
  composites are typed (§5), each place that wants another place's type
  is an edge to that place; the graph is resolved in one topological
  pass, a cycle is an error that names the chain of places, and so is a
  place whose chain ends in no type. Settling again until nothing
  changes stays only as the fallback for a list written in a list
  (`settle_lists`, `docs/list-plan.md`).
  **Done** (2026-12-02), `compile/read/same_as.rs`: built once outlining
  is done, from every place whose want is `Want::SameAs`. Two places
  exist for the graph alone: `Place::Owner` (an award's answer) and
  `Place::Inputs` (the one type the inputs written in an element share,
  through composites, ANSWERS-1.2). An answer's content is the same as
  its inputs and an award's the same as its owner's; a literal `type`
  ends a chain (TYPES-2.5), and an attribute that wants a component has its
  referent's type (an `<updateValue>`'s `target`). One pass follows each
  chain once (`order`); a cycle is `cells-type-cycle`, naming the chain.
  A chain that ends at types of no one type (an answer's inputs a
  `<mathInput>` and a `<booleanInput>`) is an error, `cells-type-several`
  (decided by the user, 2026-12-02), at the outermost place on it (each
  award), naming the chain and the types; the planner's default stands
  in its place. An award decided by a `<when>` takes no type from its
  answer, and an answer with no content of its own is no such place
  (2026-12-09, ANSWERS-1.3: what a `<when>` reads is not part of the type), so
  an answer's inputs may be of several types where its whens read them
  (types.md's `$mi = x and $ti = hi`). A place with nothing to take a type from (an answer with
  no input written, which makes its own) is no such chain, and keeps its
  default.
  `answer_inputs_kind` reads the graph. No declared relation can form a
  cycle yet; the pass is checked on a graph of its own. Inputs inside a
  composite in an answer wait for the core to take a composite there.
- **Deferred:** the declarations' export and `packages/static-assets`'
  schema. The schema is eventually replaced by this core's type facts.

## Migration

Each step leaves the tests passing.

1. The declarations (§7) beside today's flags, with a test that they
   agree with `EntryKind`, `text`, `reads_as` and the rest for every
   type.
   **Done** (2026-11-25). Each type's own declaration
   (`ComponentType::type_decl`, `components/types.rs`): its kind, what it
   *is a*, what it *stands in as* and in which form, what it *converts
   to* and each conversion's direction; or a list of a type; or another
   type's element as the author named it (`Presents`: a list over a math
   value is a `<mathList>`, a math held as a tuple a `<math>`); or typed
   by what is written in it (`ByElement`: a composite, a `<sequence>` by
   its `type`, a `<sort>`, an answer's response). They are one
   exhaustive match rather than a field of `component!`, so a type
   without one does not compile; they move into the definitions when the
   flags go (step 5). Tests (`types.test.rs`) hold them to `reads_as`,
   `EntryKind`, `ResponseKind`, `TextKind` and each type's default prop.
   What the tests found: an `<angle>` is its measure (REFERENCES-2.2), where today
   nothing reads it as one; a `<clampNumber>` declares no text; a line
   has no `equation` prop, so it declares no stand-in yet.
   Each prop's type (2026-11-25, `types.props.rs`): every single-cell,
   combined and list prop of every type has one (`ComponentType::prop_type`):
   a type, a list of a type, or given by the element (an answer's
   response, a `<sort>`'s values, a structural sequence's `from`). A name
   that means one thing everywhere (`hide`, `anchorX`, `numComponents`,
   the display settings) is declared once (`COMMON`), the rest per type,
   and a list type's list and items follow its `ListOf`. Tests hold them
   to `PropDef::text`, `expr_of`, `ListLen`, the on/off attributes,
   `TextKind`, `ResponseKind` and each type's bare reference. They agreed
   everywhere once `argMin`, `argMax`, `indexOf` and `searchSorted`
   were integers. Some props are a **code**, a number the core reads where
   an author would name something else, with no type until it is held as
   one: a curve's `curveType` (a text in the current core), a section's
   and an aside's `label` (its tag), a function's `pieces`, a
   `<summaryStatistics>`'s `statisticsShown`, an `<updateValue>`'s
   `target`, and a `<functionIterates>`'s `iterates` and
   `allIteratesWithInitial` (lengths of what the current core holds as
   lists); a renderer's sample runs (`curve`, `samples`, `samplesX`) are
   codes too.
   What each place wants (`types.places.rs`, `ComponentType::wants`):
   an attribute that gives a prop wants the prop's type; another
   attribute what its parse form takes (a value of a type, or a literal
   read at load: `Bool`, `On`, `Number`, `Text`; `Written` is refused);
   children the type of the prop they give, or the list's entries;
   rendered children content; a group the components it declares.
   `OVERRIDES` declares the rest (an `<updateValue>`'s `newValue` wants
   its `target`'s type). The export (`components::types::export`) is
   every type's declarations as JSON: §7 named `cells-docgen` for it,
   which is the generator of synthetic documents, not an exporter.
2. `fit` (§3, §4) as a function over the declarations, tested against
   REFERENCES-2.2's table and ADR 0064's probe table, called by nothing.
   **Done** (2026-11-25), but for a line's equation (step 1): `fit` and
   `is_a` (`components/types.rs`), tested against REFERENCES-2.2's pairs and ADR
   0064 §3's table, and against today's flags: every extend
   `extends_as` allows fits, reading the prop `extend_reads` names, and
   every input `input_from_value` refuses to make from a value is a
   mismatch. Three choices the ADR left open: a conversion straight to
   the wanted type is chosen over one to a type that *is a* it (a text
   wanted as a math is parsed as a math, not as a number); a list made
   from its scalar runs backward; a tuple is a list only when its
   positions are the same type, not merely related by *is a*.
3. The typing stage, computing its table and compared against what
   outlining, planning and the seal decide today, reporting nothing.
   **Done** (2026-11-25) as the stage's reads, a function of what
   outlining settled and the declarations (`compile/read/types.rs`):
   every element's type (a composite's by §5: a group of one stands in
   as it, a choice's branches join at the one type each *is a*), and
   every reference's, walked along its path through names, iterations,
   gathered items, picks and interface names (typed over every branch),
   then the prop and each `[k]` (§6). A place's fit is `Want::fit`.
   Planning's type question (`ref_value_kind`) asserts in debug builds
   that the typing stage allows its answer (`PropType::allows`, §9's
   representations), so every document the suite loads compares the two:
   about 15,000 comparisons, none disagreeing once a composite's own
   props (`$c.count` of a `<collect>`) were typed on it rather than on
   what it holds. The table is filled per reference as it is asked:
   references are planned while planning, so a table made before it
   waits for the path walk before planning (Consequences). Not compared:
   outlining's `ref_target`, which reads an interface name off its first
   branch, and the seal's port types, which are step 7's assertion.
4. The stage's diagnostics replace outlining's and planning's, one place
   kind at a time: a tag over an extend, a child, an attribute, a math
   leaf, a condition's operand.
   **Done** (2026-11-25). A tag over an extend: outlining decides it by
   `fit` (`types::extend_as`), reading the prop `x` is, stands in as or
   converts to as the build can (a math as a number); `doenet-e0062` for
   an input made from a value; where no chain connects them, an error at
   load saying which relation is missing and the form that works
   (`Error::ExtendNotA`, `cells-extend-type-mismatch`); a conversion the
   build cannot make yet (a text parsed as a number, a point as a
   vector) refused there too, saying so. A sum, an `and` and an integer
   now extend as the math, boolean and number they are. An attribute:
   a reference bound to an on/off attribute (`hide="$n"`) is fitted
   where its record is read (`AttrKind::wants_alone`), a mismatch the
   missing value with `cells-type-mix`. A child, a math leaf, a
   condition's operand: planning's warnings are the typing stage's,
   through step 5; and a boolean among an operator's operands, written
   there or referenced, is a type mix (it counted as 1).
5. Planners read the table; `ref_value_kind` and the old flags go.
   **Done** (2026-11-25) for the type questions: `ref_value_kind`,
   `ref_is_text` and `prop_is_text` answer from the typing stage
   (`PropType::value_kind`), so a reference through an iteration, a pick
   or an interface name is typed as one through names is (a text of an
   interface name that is a number in every branch is the number's text,
   where the choice was refused). `extends_as`, `extend_reads` and
   `input_from_value` are gone. Planners still read a `ValueKind`, the
   type as planning reads values, not a resolved "this prop, converted
   so"; a point's or a tuple's several cells are read by their shape, a
   refinement. Kept: `EntryKind`, `TextKind`, `ResponseKind`,
   `PropDef::text` and `boolean`, and `reads_as`, which the build reads
   for how a value is held and shown, a refinement; the tests hold each
   to the declarations.
6. Lists, tuples and composites (§2, §5, §6), with an answer's
   responses.
   **Begun** (2026-11-25): the typing stage types composites (a group of
   one, a choice's branches joined, an interface name over every
   branch), lists and tuples (`AuthorType`, `fit`); an extend of a group
   of one is of its component. An answer's type follows its input
   (2026-11-30, ANSWERS-1.3): with no `type`, an answer whose inputs are all of
   one kind compares that kind (`answer_inputs_kind`), so a
   `<textInput>`'s answer is a text answer, where it was refused. An
   extend of a reactive choice whose cases each hold one component of
   types that join (`<math extend="$cc"/>` of a number and a math) is of
   the chosen case's component (2026-12-08): its interface entry under
   the empty path, a stand-in of the joined type that reads a member of
   another type by prop name, and, where it is symbolic, a member whose
   value is a number (a number, or a lowered math) as an expression
   (`SymKind::NumberAsMath`), so a math leaf reading it has the number
   (which a named interface entry of a lowered and a symbolic math lost
   before). Cases that join at no type, or a conditional content with no
   else, stay `doenet-e0065`. A `<when>` in a text answer's award
   (2026-12-08): a `$ti` there naming the answer's `<textInput>` is the
   answer's submitted text (`Settled::text_reads`), so its credit changes
   on submit alone; the condition is a text condition, as the
   principles' VALUES-1.4 has a `<when>` compare a text: `=` or `!=`,
   joined by `and`, `or`, `not` and parentheses, split on the text as
   written so a literal keeps its spelling, the other clauses planned as
   any condition (2026-12-09). A `<textInput>` beside other inputs in an
   answer whose awards are all `<when>`s has a response as they do, its
   submitted copy a text (types.md's `<when>$mi = x and
   $ti = hi</when>`); an award with content there is still refused. Open: an answer's responses as a tuple, and §6's
   literal index into one, since no `submittedResponses` exists yet.
7. The seal's assertion (§9), and DIAGNOSTICS-2.7's errors from refinements.
   **Done** (2026-11-25). The seal's type pass asserts in debug builds
   that each table prop is held as text exactly when its type is a text,
   the missing value aside (`PropType::held_as_text`); the suite is its
   test. A literal index the DoenetML proves names no entry is an error
   at load, `cells-no-entry`: past a point's coordinates, past a written
   tuple's entries (where `$mt[4]` of `(1,2,3)` read a NaN slot), into a
   math written with none (`$ms[1]` of `<math>5</math>`, which ADR 0041
   read as the number). An index only the run decides is still ADR
   0041's missing value. `tests/sequence.rs` changes to this.
8. ADR 0064's open steps (a `<math>` is always a math, values with
   entries) on top of it.
   **Done** (2026-12-01): the representation half follows
   `docs/math-entries-plan.md`. A `<math>` is always a math; written as a
   tuple of two or more, it holds its entries in cells, `$m[k]` and
   `$m.x` are an entry, and a point reads a pair's entries as its
   coordinates. What follows is the history.
   **Begun** (2026-11-30), the type half of ADR 0064 §1: a `<math>`
   outlining holds as a point or a tuple is a math to an author. An
   extend judges and names it by its tag, a `<math>` extending one takes
   it as it is bound (ADR 0023), and it answers a math's `value` and
   `expr` as its entries (`written_prop`), so `$m.value[2]` is an entry.
   REFERENCES-2.2's point, vector and math conversions are built by reading one
   prop (`Conversion::built_prop`: coordinates, displacement), written
   back where a drag asks; a text of a point is its tuple. Open, the
   representation half (ADR 0064 §1 and §2): `settled_type` still holds
   a written pair as a `<point>`, which the SIR fixture's iterates, a
   point of vector arithmetic and the drag tests rely on, so a math
   held as one cell needs the entry instruction, tuple leaves inside
   math and an inverse through a tuple first (about twenty tests fail
   with `settled_type` returning a math, 2026-11-30). Also open, then: a
   text parsed as a number and a number shown as a text over an extend
   (both done since, ADR 0064 §3, 2026-12-08); a math of three entries as a
   point (`doenet-i0053`) is done by the math entries plan. Found on the way and fixed (2026-11-30): a
   `$ref` child of several cells (`<p>$P.coords</p>`) showed only the
   first; one that is its referent's own value now shows as the referent
   (ADR 0024), and another pair as a point.

## Amendment: several as an item, 2026-12-17

§5's composites, as items of a list, a sort or a shuffle (LISTS-2.11):

- A `<group>` of one component stands in as it. The item is the component,
  and an input written that way is an error at the input (`doenet-e0100`,
  REFERENCES-1.11).
- A `<group>` holding a list or a collection, among them a select whose
  `numToSelect` is anything but a literal 1, is several wherever it is an
  item (CHOICES-1.8). In a typed list, a sort or a shuffle it is an error
  at the item (`cells-list-of-lists`), which shows the blank. A referenced
  count is never one, whatever it is at run time.
- A `<group>` of several components is several where the list converts its
  entries (a typed list): the same error. Elsewhere it is one content item.

This is decided in one place, where a list's children become entries
(`Planning::list_entries`), from the source's structure alone. A list of
values shows its entries, so the box of an item's error follows the list
(DIAGNOSTICS-2.5, `move_out`). A bare `$g` written where its owner shows its
children is a container copy of the group (REFERENCES-1.3). Where a value
is read, it stays a reference.

## Amendment: a conditional with no else read as a value, 2026-12-23

A reactive choice with no `<else>` has an implicit empty branch, so it holds
no one component an extend of it could be, and an extend of it, or a bare
reference reading it whole, stays an error (`doenet-e0093`). A bare reference
to it read where a value is read in math, every case holding one element of
types that join, now reads the shown case's value through the interface
(`Step::Iface` with the cases' default prop), the missing value while no
case is shown (#3668; `SourceReader::cases_in_math`, `seal/choice.rs`):
`<math>($c)</math>` of a case holding `<list>1 2</list>` is (1, 2).

## Amendment: a tag made from a conditional with no else, 2026-12-24

`<math extend="$cc"/>` of a conditional with no `<else>`, each of whose cases
holds one component, extends the component of the case shown, as it does with
an else. While no case is shown it is the missing value, with `doenet-i0055` at
the tag, decided at load, as for a tag made from a name in such a conditional
(VALUES-1.2). It was refused (`doenet-e0065`, #4457). An empty `<else/>` is
still refused: a branch that holds nothing has no component to stand for.

## Amendment: a text input bound to a point, 2026-12-29

An exception to §4's refusal of a value given whole to a prop of another
type (`cells-value-does-not-fit`, `fit.rs`): a `<textInput>` whose value
is a point (`<textInput>$P</textInput>`, `bindValueTo="$P"`, or `$P`
written in a copy of a text input) shows the point's text, `(8, 9)`, as
the spec's case asks (COPIES-1.10, #4979; decided on the spec's side over
this ADR). Its value is the text of the tuple of the point's coordinates
inside math (ADR 0089), as a math input bound to the point holds it
(`text_input.rs`, `point_math`). An entry is written back by reading the
typed text as math, the conversion a `<point>` uses: a tuple of the
point's dimension writes each coordinate; any other text (`(1,2,3)` for a
point in the plane, `x`, words) is a refused request, and the point is
unchanged. Never a silent write. Every other text prop given a point whole
is still refused.
