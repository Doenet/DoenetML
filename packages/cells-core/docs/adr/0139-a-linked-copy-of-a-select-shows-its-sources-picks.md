# A linked copy of a select shows its source's picks

Status: in progress 2026-12-23 (`compile/stages/outline/choice.rs`
`rebuild_choice_extend`, `compile/stages/outline/copies.rs`
`clone_children`, `compile/stages/plan/mod.rs`, `build/expand/choice.rs`
`expand_choice`). Builds on ADR 0128 (a rebuilt repeat that shows its
source links each iteration) and on the follower selects of #3894.

## Context

A select draws its picks at load from a stream seeded by the document and
the select's position (ADR 0085). Showing a select again is a common way
to write a problem: a select picks a whole problem in a `<p>` or a
`<section>`, and an extend of it, or of the container holding it, shows
the same problem again, in a summary, a solution or a second graph.

This core refused that. A select in a container copied by `extend` or by
a bare `$p` was `cells-uncopyable-type` ("a select would draw again"), and
an extend of a select was `cells-banned` ("extend on a <select>: reference
its interface names instead"). Rebuilt from its DoenetML where the copy
stands, the select would have drawn from another position's stream and
shown other picks: a silent wrong value. Only a select cloned through a
pick's path (a copy of a pick, #3894) was rebuilt as a *follower*: its
choice takes its original's drawn options instead of drawing.

The markers this decides, at the time of writing:

- choices.md: "an extend of a select, an extend of that, and an extend of
  what holds it show the same pick" (#3893); "an extend of a select of
  several shows the same picks, nested selections included" (#3893); "an
  extend of a select that picks one picks one" (#3163); "an extend of what
  holds a repeat of selects shows the same picks as the iterations come and
  go" (#3868); "a reference to a repeat of selects, and an extend of what
  holds it, show the same picks as the iterations come and go" (#3015).
- lists.md: "an extend of a select of several with displayWithCommas false
  shows its picks with nothing between them" (#3893); "an index after a
  group made from a select whose options hold text and strings is an error"
  (#3893).
- references.md: "the names of a list that extends another are reached
  through an extend of a paragraph, a group…" (#4437, #3893).
- select.md: "a reference to a select of several shows its picks again"
  (#3015).

## Decision

1. **A linked copy of a select follows its source's picks.** A select that
   is shown again, by `extend`, by `copyWithState`, by a bare `$s`, or as a
   clone in a container copied by `extend` or a bare `$p`, is outlined
   again from its source's DoenetML where the copy stands (as a
   conditional is, ADR 0128's addendum), and its choice *follows* its
   source (`ChoiceDef::follows`): at the build its picks are the source's
   drawn options (`ChoiceInst::branch_of`), never a draw of its own. An
   extend of a select that picks one, which reads as its pick where a value
   is wanted, is made again as the whole select.

2. **A `copy` draws anew.** A `copy` makes a new select (COPIES-1.1): it is
   outlined again the same way and draws from its own position's stream.

3. **What can't be linked is refused, not shown with state of its own.** A
   pick's components are made anew in the follower. One that a reader
   changes (an input, an answer, a draggable object) or that draws would
   have state of its own, so a follower whose picks hold one is refused
   (`refuse_stateful_extends`), as a rebuilt repeat's iterations are (ADR
   0128, decision 3). Linking each pick's components to their counterparts
   in the source's pick of the same position, as ADR 0128 decision 1 does
   for iterations, is left for a later decision.

## Consequences

- An extend of a select, an extend of that extend, and an extend or a bare
  copy of a `<p>` holding selects show the same picks as the source, at
  every variant.
- A bare `$s` of a select of several shows copies of each of its picks:
  pending (step 2 of the implementation).
- A follower in a repeat's iteration under an extend of the repeat follows
  the source's select in the iteration of the same position: pending.
