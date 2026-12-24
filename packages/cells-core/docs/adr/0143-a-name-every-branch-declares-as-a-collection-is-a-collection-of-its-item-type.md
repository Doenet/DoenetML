# A name every branch declares as a collection is a collection of its item type

Status: proposed 2026-12-24 (#3840); decision 1 implemented
(`compile/stages/outline/lists.rs` `branch_list_joins`,
`components/types.rs` `join_lists`). Builds on CHOICES-1.5, ADR 0076 §5
(a number beside a math is a math), the branch interface
(`compile/stages/seal/choice.rs` `finish_choices`) and the case copies of
an interface name read whole (`compile/stages/outline/copies.rs`
`copy_cases`).

## Context

CHOICES-1.5 says a name every branch of a `<conditionalContent>` (or every
option of a one-pick `<select>`) declares is visible outside it when every
branch declares it with one type, and that "a collection's type is 'a
collection of T', not its tag, so a `<repeat>` of maths and a `<select>`
of several maths match". This core compares the branches' elements by
component type (`types::join` of each branch's `stand_type`). Two
collections of different tags, or one list of numbers and another of
maths, join at no type, so every reference to the name is
`doenet-e0094` (the every-branch type error). One of the same tag whose
type is no value (a `<repeat>`, a `<select>` of several) is joined, and
then refused as "a <repeat> in a branch interface" (cells-unsupported),
because the interface reads a name through a *stand-in*: one made
component of the joined type whose ports choose among the branches'
ports. A collection has no fixed ports: its items are children, as many
as the shown branch makes.

The markers this decides, at the time of writing: in choices.md, "a select
of several maths and a list of maths are alike", "a list made from, or
holding, a name a repeat declares in one case and a select of several in
the other…", "a list made from a name the branches declare takes the type
they hold…", "with no else, a list made from a name in the case is one
blank entry…", "a list of numbers in one case and of maths in another is
one type, of maths…" (two), "a name every branch declares as a list gives
the shown list's items to a function…", "a repeat of maths and a select of
several maths named alike are read alike…", "a repeat of maths and a
select of several texts differ", "collections of one tag and different
item types differ, while numItems works", "of collections of different
item types, a property of an item differs…", "a property only some
branches' tags have is an error, though numItems works", "collections
named in branches are compared by their items…"; in diagnostics.md "a
repeat in a branch whose for is an error has only that error".

## Decision

1. **Lists whose items join are retyped at outline.** When every branch
   declares a name as a typed list (`TypeDecl::ListOf`) and the item types
   are numbers and maths, at least one a math, each branch's list of
   numbers is outlined as a list of maths (`<list type="number">1 2</list>`
   is a `<mathList>` of 1 and 2, which shows the same). The interface then
   joins them at one type, and the stand-in, the graph and the build read
   one list type in every branch, as they already do for two lists of
   maths. The pass runs over the choices the outline made, only where a
   name is declared in more than one branch with list types that differ,
   so it costs nothing when no name is (the perf gate).

2. **An interface entry is a component type or a collection of an item
   type.** `finish_choices` gives a name whose branch elements are each a
   *collection* (a `<repeat>`, a `<select>` of several, a list, a
   `<sort>`/`<shuffle>`, a `<group>` holding one of these, by
   `stands_for`) an entry `Collection { item }`, where `item` is the type
   the branches' item types join at (`types::join`, a number beside a
   math a math; a list's `TypeDecl::ListOf`, an iteration's or a pick's
   one component's type, by the existing `iteration_type` readers). Item
   types that join at nothing are `doenet-e0094` at the reference, its
   message naming the item types (`<math>`, `<text>`), not the tags. A
   collection beside a component that is no collection (a `<group>` of
   two, a `<math>`) is the same error.

3. **A collection entry is never a stand-in; it is read through the shown
   branch.** What a reference does with it:

   - **Read whole as content or as a tag** (`$cc.x`, `<list
     extend="$cc.x"/>`, `<list>$cc.x</list>`): the case copies of an
     interface name read whole (`copy_cases`, already used for a name
     that is no value), now also for a collection entry: the reference
     becomes a conditional following the choice, each case a copy of what
     that branch names. For a one-pick `<select>`, whose branch is fixed
     at the build, the follower select of ADR 0140 does the same.
   - **An index after it** (`$cc.x[2]`): each case's copy is of
     `$x[2]` in that branch (the index step pushed after the branch's
     element, as `copy_cases` pushes the element step); read as a value
     (`<math>$cc.x[2]^2</math>`), a value follow (`VecOp::Follow`, the
     choice's active case choosing among the branches' item values,
     the missing value past a branch's end).
   - **A prop of it** (`$cc.x.numItems`): a prop every branch's
     collection has, read by name through a value follow; one some
     branch lacks is `doenet-e0094` at the reference, as a property some
     branch's component lacks is (LISTS-2.4).
   - **Given to a function** (`$$f($cc.x)`): its items, through the value
     follow, as a list's.

4. **Seal, graph and build each see only what they see today.** The seal
   checks a collection entry's members agree by item type
   (`members_agree` over the items, not the collections). The graph makes
   no stand-in for it: the following conditionals and value follows are
   ordinary components and ops the outline and the planner made. The
   build expands the case copies as it expands any conditional's cases,
   so `resolve` never meets a member of a type other than the one a path
   was planned to.

## Consequences

- A name's type no longer depends on its tag where the items agree: the
  readers that ask "what is `$cc.x`" (`iface_stand_type`) answer
  "a collection of T", and a parent that takes a list of T takes it.
- Retyping a list of numbers as a list of maths changes what
  `$cc.x[1]` is in that branch (a math, shown the same); `$x.numbers` is
  then no prop of it. A list of numbers that no other branch's list of
  maths joins is not retyped.
- Copies made in a case as its source's case changes (copies.md, #3840)
  and a select or conditional standing for what it shows inside a branch
  (choices.md "a reference through a selection inside a selection…") are
  not decided here.
