# Checks decide, and analyses only optimize

Status: proposed 2026-12-09. The user's decisions of 2026-12-09: what
ADR 0076 called a refinement is only ever an optimization; that rule is
part of the design, not a habit; `cells-no-entry` stays and is not one of
them. Amends ADR 0076: its §1's sentence on refinements and its §9 are
replaced by this; its types, relations, places and typing stage stand.
Builds on ADR 0027 (the compile runs in stages), ADR 0032 (plans are
typed ports), ADR 0043 (numeric or symbolic), ADR 0028 (constants) and
ADR 0050 (a failure is replaced by an error box).

## Context

ADR 0076 split what the core knows of a value in two: its **type**, which
an author can name, and **refinements** beneath it (how the value is
held, numeric or symbolic, how many entries, writable, constant). It
gave refinements one exception: a refinement may raise an author's error
where "the DoenetML proves" a reference can never give anything
(`cells-no-entry`).

Three things went wrong with that.

1. **The exception misfired.** `cells-no-entry` read an element's
   written text as a fact about its value. A `<math name="mt"
   extend="$m0"/>` has no text of its own, so `$mt[2]` of a three-entry
   `$m0` was refused as naming "no entries". The check was a guess about
   a value, in the place of a rule about what is written.
2. **The other refinements still decide what loads.** The seal's type
   pass, which infers how each port is held (`PortType`), raises author
   errors from what it infers; ADR 0076 §8 said those go away and they
   have not. Planning's `ValueKind` is the author type with a fact about
   cells laid over it (`ValueKind::Point` for any value of several
   cells), so a planner cannot tell which of the two it is reading.
3. **The word invites it.** In the literature a *refinement type* is a
   type: `{x: int | x > 0}` is checked, and a program that fails it is
   rejected. Calling the optimizer's knowledge "refinements" says the
   opposite of what is meant.

## Decision

### 1. Two layers, with compiler names

- A **check** decides what a document means and what an author is told.
  A check reads the **written form**: tags, attributes, literals, names,
  `extend`, the order of children, and the declarations of the component
  types. There are two kinds:
  - the **type check** (ADR 0076): what each thing is, and `fit` at
    every place;
  - a **well-formedness check**: a rule on the written form that is not
    a rule about types. `cells-no-entry` is one (§3).
- An **analysis** computes **facts**: what the core can work out about a
  value or a cell beyond its type, in order to build something smaller
  or faster. A fact is what ADR 0076 called a refinement. The analyses
  are the ones ADR 0076 §9 lists:

  | Analysis | Its facts | Where |
  |---|---|---|
  | representation selection | how a port is held (`PortType`): a number cell, a string id, an engine handle | the seal's type pass (ADR 0032) |
  | numeric or symbolic | whether a math lowers to operators | the dataflow (ADR 0043) |
  | shape | how many cells a value has now | planning, the seal |
  | writability | whether a cell can be written, and through which inverse | ADR 0018, ADR 0026 |
  | constant folding | whether a cell is a constant | ADR 0028 |

"Refinement" is retired (see Considered options for the other names).
"Semantic analysis", the textbook name for the checks, is not used: here
an analysis is never a check.

### 2. The rule: facts are erasable

> A document's diagnostics, and every value it shows, are a function of
> its written form. No fact of any analysis is an input to either.

Equivalently: replace every analysis by the one that knows nothing (each
port held in the widest representation its type allows, every math
symbolic until evaluated, no count known, nothing constant) and the same
documents load, with the same diagnostics and the same values. Only time
and size change. This is the property a compiler states as "the
optimizer preserves semantics", with the checks as the semantics.

What follows from it:

- **An analysis raises no author diagnostic.** Not an error, a warning
  or an info. There is no exception: ADR 0076 §9's is withdrawn.
- **A check reads no fact.** The typing stage and the well-formedness
  checks run from the written form and the declarations. Where a check
  would need to know something of a value (is this math a tuple *now*),
  the answer is the conservative one: the document loads, and the value
  is the missing value until it is not (ADR 0046).
- **An analysis must be sound, and may be incomplete.** A fact is "this
  is certainly so". "Don't know" is always a legal answer, and the build
  for "don't know" must be right, only slower.
- **A fact that disagrees with a type is a bug in the core**, as ADR
  0076 §9 has it: an internal error and a failing test, never something
  an author sees.

### 3. `cells-no-entry` is a well-formedness check

The rule, in what an author writes:

> An element **written with its entries** has exactly those entries: a
> `<list>`'s written items, a `<point>`'s coordinates, a `<math>` whose
> own text is a tuple, and a `<math>` whose own text is one value, which
> has none. A **literal** index into it that is not one of them is an
> error at load.

"Written with its entries" is a property of the element's own source: it
has text of its own, no reference in that text, and no `extend`. An
element that takes its value from somewhere else (an `extend`, a
reference in its text, an input) is not written with its entries: any
index into it loads, and is the missing value where it names nothing
(ADR 0041). An index that is not a literal is never this error.

The count is fixed by the form, not found by looking at a value: a math
written as a tuple holds each entry in a cell of its own (ADR 0064 §1),
and a write changes an entry, never how many there are. So the check
reads two literals the author wrote, the element's entries and the
index, and nothing else. It lives with the reads of the written form
(`compile/read/written.rs`), not with any analysis.

This is the same kind of rule as ADR 0076 §6's on a tuple: a position
named by a written literal, judged at load.

**Amended (2026-12-24, NAMES-1.3, #4584).** A `<math>` that is an extend
or a copy of another and writes no value of its own (no children, no
`format`) is read as its referent's written form: `$n[1]` of `<math
name="n" extend="$m"/>` is an error where `$m[1]` is. NAMES-1.3 makes an
index the DoenetML proves can never name anything an error, and `$n[1]`
of a scalar showed the scalar. This follows what is written, the
reference and the referent's own text, and asks nothing of any analysis,
so §2 holds. A reference in the element's text still isn't followed.

**Amended (2027-01-01, DIAGNOSTICS-2.2, #5378).** A `<math>` whose whole
content is one reference (`<math name="mr">$m</math>`) has as many entries
as what the reference names, where that many are written: `$mr[4]` is an
error where `$m[4]` is. It is the same value, and the DoenetML proves the
index names nothing. Content of more than one reference alone still isn't
followed, and no analysis is asked, so §2 holds.

### 4. How the code holds the rule

- **Modules.** Checks are `components/types*.rs` (declarations, `fit`),
  `compile/read/types.rs` (the typing stage's reads),
  `compile/read/same_as.rs` and `compile/read/written.rs`
  (well-formedness on written entries). Analyses are the seal's passes
  and the planners' shape reads. A check module imports nothing from an
  analysis.
- **The seal's type pass has no way to fail a document of its own.** Its
  author diagnostics are a closed list, `LegacyCheck`, each a check that
  ADR 0076 §8 moves to the typing stage; `Types::fail` takes one. A new
  author diagnostic cannot be added to the pass without adding to that
  list, whose doc comment says not to. The list is emptied by the
  migration below and then deleted with `Types::fail`.
- **The assertion that facts agree with types** (`seal/types.rs`, ADR
  0076 migration step 7) stays, in debug builds.
- **Names.** A type is an `AuthorType` or a `PropType`. A fact is named
  for its analysis (`PortType`, `LeafShape`). Nothing that is a fact is
  called a type in new code, and nothing is called a refinement.

## What does not hold the rule yet

Each is a departure today, and a migration step.

1. **The seal's type pass raises author errors** (`LegacyCheck`,
   `compile/stages/seal/types.rs`). Six, by how a reference is held:

   | Check | Diagnostic | Reached by the suite (2026-12-09) |
   |---|---|---|
   | `Cells` | `cells-arity-mismatch`: a prop reads one cell, the reference names several | yes |
   | `LeafCells` | `cells-bad-math`: "a reference inside math must name one cell" | yes |
   | `TextInMath` | `cells-unsupported`: "a text value inside math" | once, a text list in math |
   | `TextAsNumber` | `cells-unsupported`: "a text value used as a number" | no |
   | `MixedShapes` | `cells-bad-math`: "values of different shapes" | no |
   | `InterfaceKinds` | `cells-unsupported`: "a different kind of value in different branches" | no |

   Each is a type rule read off the representation: a list or a point
   where one value is wanted, a text where a number is. Step: the typing
   stage judges the place by `fit` (ADR 0076 §8), the diagnostic names
   types, and the seal's case becomes `Error::Internal`. The three the
   suite does not reach go first: find a document that reaches each, or
   show there is none.
2. **The graph and the build raise the same errors again**, by a cell's
   type: `compile/graph/mod.rs`, `compile/graph/math.rs`,
   `compile/graph/expand.rs`, `build/expand/mod.rs`,
   `build/expand/math.rs`, `build/expand/resolve.rs`. Step: with 1, each
   becomes an internal error; a build never finds what the checks did
   not report.
3. **`ValueKind` is a type with a fact laid over it.**
   `ref_value_kind` (`compile/read/values.rs`) answers from the typing
   stage and then replaces the answer with `ValueKind::Point` for any
   value of several cells, and planners decide a type mix
   (`cells-type-mix`) from the result. Step: planners are handed the
   reference's type and `fit` (ADR 0076 §8), and ask for the shape
   separately, by a name that says it is a fact.
4. **No test erases the facts.** Step, last: a build mode in which every
   analysis answers "don't know", and the suite's diagnostics and values
   compared under it.

## Open

- **A `<math>` written as one value, and written to.** `$ms[1]` of
  `<math name="ms">5</math>` is `cells-no-entry` by §3, also where an
  `<updateValue>` or a bound input may later write a tuple to `ms`. By
  §3 that is the rule: written as one value, it has no entries. If a
  write can give such a math entries a reference would read, the user
  decides whether the rule stands (the form decides) or a math written
  as one value is not "written with its entries".
- **Numeric or symbolic.** ADR 0043 states it by the operands' types,
  which is a check's input. Whether any shown value depends on what the
  dataflow finds beyond that has not been audited against §2.

## Considered options

- **Keep "refinement".** Rejected: a refinement type is a checked type,
  the meaning this ADR forbids.
- **"Analysis" and "fact"** (chosen). The compiler-construction pair:
  LLVM separates analysis passes, which compute facts and change
  nothing, from the verifier and the front end, which diagnose; a
  dataflow analysis computes dataflow facts.
- **"Inference", "inferred property".** Accurate for the seal's
  fixpoint, but "type inference" is a check in most languages, so it
  blurs the same line.
- **"Abstract value"** (abstract interpretation). Exact for the
  lattices (`PortType::join`), and too narrow for writability and
  constants as they are computed here.
- **"Annotation", "attribute"** (LLVM's `nonnull`, `readonly`).
  Rejected: both words already mean something an author writes.
- **Keep ADR 0076 §9's exception, and make its proof sound** (follow
  `extend`, ask whether anything writes the element). Rejected: the
  proof would need the writability analysis, so a fact would decide a
  diagnostic.
- **Entry count in the type** (`Math[2]`). Rejected again, for ADR
  0076's reason. A well-formedness check gives the error without it.
- **`cells-no-entry` as a warning.** Rejected by the user: it stays an
  error.

## Consequences

- A document's diagnostics can be computed without sealing or building
  anything, which the language server needs.
- An analysis can be made more or less precise, replaced, or switched
  off to find a bug, with no test of a diagnostic or a value changing.
  That is a test worth having once the departures above are gone: load
  the suite with every analysis answering "don't know".
- Some documents that could be refused load instead, and show the
  missing value: `$mt[4]` of a `<math>$m0</math>` whose `$m0` has three
  entries.
