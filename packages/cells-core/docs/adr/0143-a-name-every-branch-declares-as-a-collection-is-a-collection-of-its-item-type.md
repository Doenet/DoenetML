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

## Amendment: the value follow for a list site is not done yet (2026-12-24)

Decision 3's value follow, for a collection name read as values
(`<list>$cc.x</list>`, `<list>$cc.x 5/4</list>`, `$$f($cc.x)`), was
tried and set aside. This records why, so the next attempt starts here.

- **The case copies do not reach it.** In a `<list>` of values, `$cc.x`
  is a value site, not a child reference, so `copy_cases` (and
  `container_ref`) never see it. They serve `<list extend="$cc.x"/>`,
  `$cc.x[k]` and a tag made from the name.
- **The graph stand-in does not reach it.** A stand-in chooses, port by
  port, among its members' ports. A repeat or a select of several has no
  item ports: its items are built per iteration or pick. A stand-in of
  lists whose counts differ shows the longest one's slots, the shorter
  one's missing value included, and its `numItems` is wrong. A stand-in
  of capped selections read in a list is an arity mismatch, and `<list
  extend>` of one fails the seal's held-type check.
- **The layout that would work** is a capped list (ADR 0129) per
  reading site. Each of its [`MAX_LIVE_ITEMS`] entries would be a
  `Choose` on the conditional's `choice` cell over each case's item k,
  read through the case-copy path `Item(Picks, k)`, `InOption(b)`,
  `Elem(x)`, `Iter(k)`. Its live length would be a `Choose` over the
  cases' counts, planned in `live_operands`. The seal's refusal of a
  collection entry would have to know that this reader takes it.
- **What the markers need beyond that.** Each choices.md case also needs
  something more: a collection before other entries (ADR 0129's "not
  done"), lists of points, paragraphs or atoms (component items, which
  case copies serve), function arguments, or a collect's info following
  the case. So the follow alone retires none of them.

Until then, a collection name read as values stays a loud refusal
(`cells-unsupported`, "a `<repeat>` in a branch interface"), never a
silent blank.

## Amended: value lists of different lengths follow the case shown

A `<list>` of values every branch declares, of another length in each, is
the shown one's by that name (#4584). When sealing finds a reference that
reads such lists whole or by index, it fails with
`Error::BranchListsDiffer`, and the compile starts again with those lists,
and those they extend, capped (`Boxes::live_lists`): each has its written
count as its live length (ADR 0129), so the stand-in chooses the length as
it chooses the entries, and an entry past it is the missing value. Only a
document with such lists pays for it.

A list or an operator that holds the name takes its items: spliced where
the lengths are the same, else as the live entries of a capped list, the
items after them moved up. Two of changing lengths in one list stay
refused, and so do lists of points, which are not capped this way.

## Amended: so do those an index only the run knows names one of

`$c[$i]` of a collect of lists of different lengths, and `$r[$i]` of a
repeat of lists, are read the same way: planning or the template graph
fails with `Error::NeedLiveLists`, naming the lists and the error to give
where that doesn't help, and the next compile caps them. A collect whose
lists all have live lengths gathers lists of the capped type; one that has
such a list among others has the others capped. A choose over the lists'
entries is missing past a shorter one's end, and the live length is a
choose over theirs.

## Amended: a sort, or a group of one list, beside a list

A name that is a list in one case and in another a `<sort>` or a
`<shuffle>`, or a `<group>` of one reference to one of these, is the list
of what each names (#3840). The names such a sort or group has, where a
reference reads one through a choice, get a `<list extend="$x"/>` after
the document's nodes (`Dast::ordered_paths`), and outlining makes that
list in each branch under a name no author can write
(`Settled::ordered_lists`). A document with no such name gets none.

- A sort beside a list reads the lists made, whole, by index and by
  property. A `copy`, or an extend by another tag, is still of what the
  name is.
- A group is shown whole as it is, with its own `hide`; an index or a
  property after its name, and what reads its items or its value (a list,
  an operator, a value tag), read the list.
- The reference in the group may be to a conditional or a select of one
  pick that shows a list: the list is of the one it shows.
- A group of a reference to one value (`<group name="x">$m</group>`)
  beside a value stands for that value (`make_named_value`), unless the
  group has an attribute of its own.
- Lists of points are left out, as above.
- The list made in a case takes its source's display settings as its own
  (`case_list_setting`), since the stand-in chooses among ports and
  doesn't see what a member shows by. Settings written on one item don't
  reach an index through the cases, for these or for plain lists.
- A stand-in for lists of which only some have a live length has the
  entries of the longest (`ListShape::stand_in_props`); it had none, and
  an index read a blank.

[`MAX_LIVE_ITEMS`]: ../../crates/cells-core/src/components/operators/sort.rs
