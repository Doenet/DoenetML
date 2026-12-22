# `<group>`

What a `<group>` does: it shows what is written in it, in its place, and adds nothing of its own.
This is a tag spec ([README](README.md)), but a group is almost entirely the principles' tag: what
it does is stated by them and checked there, and this file names them rather than restating them.
It holds no statement of its own yet: each behavior its tests check is a principle's, listed
below, with the cases under that principle.

- **Its content, in its place.** A group shows its children where it is written, in the order
  written, and the tag around it reads them as if they had been written there: a `<p>` shows them,
  a `<math>`, a `<number>`, an `<integer>`, a `<text>` or a `<boolean>` reads them as part of its
  content (PLACEMENT-1.1, REFERENCES-1.3). A group has no box, no line and
  no value but its content (PLACEMENT-1.2).
- **`rendered`.** `rendered="false"` withholds a group's children while it holds; they come back
  as they were, with what the reader entered in them, and an extend of the group, which takes the
  source's `rendered`, is withheld with it (PLACEMENT-1.2, REFERENCES-1.5).
- **Commas.** A group is never a list: its items are shown without commas, unless
  `displayWithCommas` (written `asList` before) is written on it; a repeat, a sequence or a
  collection inside it still shows its own items with commas (LISTS-1.1).
- **One component, several, none.** A group holding one component stands for it: a tag made from
  it, an index or a property after it applies to that component. Holding several, it only holds
  them: reach one by its name (`$g.P`); an index or a property after the group names nothing, an
  error. An empty group shows nothing (LISTS-2.4). A group holding only a reference to another
  group of several stands for that reference, so an index after it names nothing either.
- **Names.** A group puts no wall around the names in it: `$x` finds an `x` written in a group as
  it would one written beside it, so two groups can read each other's content (NAMES-1.2), and
  `$g.x` walks down into it (NAMES-1.3).
- **Extends and copies.** An extend of a group shows the same children again, still linked, and
  children written inside the extend come after them (PLACEMENT-1.2, REFERENCES-1.6,
  REFERENCES-1.9); what it holds is reached through the extend's own name, through extends of
  extends too (REFERENCES-1.10, NAMES-1.4). A bare `$g` is its extend with nothing added
  (REFERENCES-1.2). A copy is the group's DoenetML written again, unlinked (COPIES-1.1); a copy of
  an extend pastes the source's DoenetML with the extend's written attributes on top (COPIES-2.1).
- **Attributes on it.** A group is a container: `fixed`, `fixLocation`, `disabled` and `styleNumber`
  written on it, or on its extend or copy, apply to everything it shows
  (INHERITANCE-1.5). A reference to what a fixed group shows is fixed, and `fixed="false"` on it
  can't undo that (INHERITANCE-1.6); `disabled="false"` on an extend, and any attribute written on
  a copy, decides (INHERITANCE-2.4, INHERITANCE-1.7).
- **In other tags.** In a `<list>`, a `<sort>` or a `<shuffle>`, a group of several is one item
  (LISTS-2.5); in a repeat's `for`, too (REPEATS-2.1).

`<stickyGroup>`, a group of graphical objects that attract each other when dragged, is a tag of its
own, with a spec of its own to come: its tests are screened with these (`screening/group.md`).
