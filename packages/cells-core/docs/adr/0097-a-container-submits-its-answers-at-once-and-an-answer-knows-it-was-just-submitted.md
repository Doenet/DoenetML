# A container submits its answers at once, and an answer knows it was just submitted

Status: proposed 2026-12-02. The user's sweep 5 decision to build
`sectionWideCheckWork`: a container's `submitAllAnswers` action submitting
each descendant answer, and a `numSubmissions` counter. Follows ADR 0040
(actions as named functions), ADR 0042 (an action is one tick), ADR 0077
(an answer's submit and its derived credit) and ADR 0062 (scored items
and their gates). The current core's rules are `utils/scoredSection.js`,
`utils/answer.js`, `Answer.js` and `abstract/Input.js`.

## Context

A container with `sectionWideCheckWork` (a section and the other
divisions, the document, `<p>`, `<div>`, `<span>`, `<ol>`, `<ul>`,
`<li>`) shows one check-work button for the answers it holds, and their
own buttons go away. Its parity tests read, of the container,
`numSubmissions`, `numAttemptsLeft`, `createSubmitAllButton`,
`justSubmitted`, `creditAchieved` and `creditAchievedForCheckWork`; of an
answer under it, `delegateCheckWork*`, `numAttemptsLeft` and `disabled`;
and of an input under it, the credit it is colored by. The cells core
refused the attribute everywhere, had no answer `justSubmitted` (the
parity adapter kept one beside the core), no `maxNumAttempts`, and scored
`<p>`, `<li>` and the rest as containers looked through, never as items.

## Decision

1. **A container that may hold check work** declares, besides its credit,
   `sectionWideCheckWork` (0/1), `numSubmissions` (written by its
   action), `maxNumAttempts` (infinity when not given),
   `numAttemptsLeft`, `suppressAnswerSubmitButtons`,
   `createSubmitAllButton`, `justSubmitted` and
   `creditAchievedForCheckWork`, and the action `submitAllAnswers`
   (`components/containers/check_work.rs`). The nearest enclosing such
   container is the one it is under (`PlanCtx::check_work_ancestor`, a
   reference up the tree, ADR 0050): under one that suppresses its
   answers' buttons it makes no button, suppresses its answers' too, and
   its attempts left are that one's; else it makes the button when it has
   check work, and its attempts left are its `maxNumAttempts` less its
   submissions, never below 0. A container that writes neither
   `sectionWideCheckWork` nor `maxNumAttempts` holds no check work of its
   own: it counts no submission (a constant 0) and passes on the
   attempts left of the one it is under. (The current core counts a
   press of `submitAllAnswers` on any container; here such a press
   submits the answers and its count is dropped.)
2. **`<p>`, `<div>`, `<span>`, `<ol>`, `<ul>` and `<li>` are scored
   containers** (`scored: Aggregates`), as a section is: each aggregates
   the credit of what it holds with `aggregateScores` or
   `sectionWideCheckWork`, and is then a scored item of the container
   above it, else is looked through as before.
3. **Check work decides how a container is wired**, as `aggregateScores`
   does: a `sectionWideCheckWork` given by a reference (`="$swcw"`) is
   accepted where the container aggregates anyway (a `<problem>`, a
   section with `aggregateScores`, the document), and refused where it
   would decide the aggregation (`cells-unsupported`).
4. **`submitAllAnswers` is one tick** (ADR 0042): with an attempt left,
   each answer under the container, inside nested containers too (the
   current core's `answerDescendants`; an answer inside an answer is not
   looked for), that was not just submitted, submits (its own action's
   requests), and the container counts the submission
   (`ActionView::descendants_acting`, `ActionView::value_of`). Each
   answer's submit is an action that acted, for what waits on it.
5. **An answer knows whether it was just submitted.** `justSubmitted` is
   derived, as its credit is (ADR 0077): 1 once it was submitted while
   each live response (its own, then each `response` child) holds what
   its submitted copy holds, the missing value equal to itself. The
   current core's is set by a submit and cleared, until the next submit,
   by any change of what its credit reads; here a response changed and
   changed back to the same number, text or choice is just submitted
   again. A container's `justSubmitted` is 1 while each scored item under
   it in an active case is (`AggOp::JustSubmitted`): an answer's own, an
   aggregating container's its own, so every answer under it counts.
   `numSubmissions`, the answer's and the container's, only ever counts
   up.
6. **Attempts.** An answer has `maxNumAttempts`; its `numAttemptsLeft` is
   the container's while it is under one that suppresses its button, else
   its own, and `disabled` is 1 when none is left. A submit with none
   left does nothing.
   Amended 2026-12-23 (#3678): where a reference in the document names
   `maxNumAttempts` (`Dast::mentions_part`), an answer's limit is a
   stored given. So is the limit of a container with check work of its
   own. The given is the literal written, or infinity when nothing is
   written, and saved state names it by the attribute. It is read rounded
   as `Math.round` rounds (`OpSpec::Round`), so a write is stored rounded,
   under the host's cap as before. A document that never names the prop
   plans the limit as before, a constant when not written.
7. **Delegation.** An answer's `delegateCheckWorkToAncestor` is the
   enclosing container's suppression; `delegateCheckWorkToInput` holds
   when not and it has one input child (made or written);
   `delegateCheckWork` is either.
8. **The credit the button reports** (`AggOp::CheckWorkCredit`, the port
   of the container's suppression in the op): the missing value (the
   current core's `null`) unless the container suppresses its answers'
   buttons and holds items whose weighted mean is not already its score:
   none weighs anything, or one is an aggregating container. Then it is
   the items' weighted mean of their own such credit (else their
   credit), each weighing the same when none weighs anything.
9. **What a renderer reads**: the button's labels
   (`submitLabel`, `submitLabelNoCorrectness`), `showCorrectness`,
   `colorCorrectness` and `colorAnswersSeparately` are presentation,
   literal attributes. An input under a container making the button is
   colored by the container (its check-work credit, else its credit, and
   its `justSubmitted`) unless that container colors its answers
   separately; the bridge sends the container's check-work props when it
   suppresses its answers' buttons, and its action `submitAllAnswers`.

## Consequences

- A synthesized root (a DAST not normalized) is planned by its type's
  planner from an empty record, so its check-work props are those of a
  `<document>` that writes none.
- Every answer carries 5 more instructions (its `justSubmitted`), and
  every scored container a few constant cells.
- The parity adapter reads `justSubmitted` from the core, and no longer
  keeps it.

## Left

- The warnings for a `maxNumAttempts` the check work ignores
  (`doenet-w0070` on an answer, `doenet-w0081` on a nested container):
  the current core raises them where the container's suppression holds,
  at the attribute's position; the cells core's warnings name elements.
- ~~A disabled answer's inputs still take a student's change (the current
  core disables them too): `answer.test.ts`'s "maximum number of
  attempts".~~ Done by ADR 0122: an answer's own `disabled` is now
  `closed`, and its `disabled` and its inputs' are set while it is.
- An answer in an inactive case is submitted by `submitAllAnswers` too
  (the current core's descendants are its active ones).
- `documentWideCheckWork`: the parser renames it; its deprecation warning
  is the parser's, which the parity adapter does not pass through.

## Migration

2026-12-03 (sweep 6, the user's decision to follow the current core):
decision 5 is amended. An answer's `justSubmitted` is no longer derived
from comparing its live responses with their submitted copies; it is an
essential cell, as the current core's is: its `submitAnswer` sets it to
1, and a tick clears it when it changes an essential cell the answer's
credit depends on (`Document::clear_just_submitted`,
`document/just_submitted.rs`): one its credit reads, through any
computation, or one its live responses read, not the copies its submit
takes (the current core's `creditAchievedDependencies`, the essential
values `creditAchievedIfSubmit` reads). So a change of what an award
compares with (`pointLocation.test.ts`' criterion) clears it, and a
response changed and changed back leaves it cleared until the next
submit. The cells it depends on are found once per build, by walking the
program back from the credit and the live responses
(`Program::needs`). A tick that sets it (the submit) keeps it.
Containers' `justSubmitted` (`AggOp::JustSubmitted`), `submitAllAnswers`
and the cascade read it as before. Each answer carries no instructions
for it now, where it carried five and more.

2026-12-25: a tick that rebuilds the document numbers its cells anew, so
the walk above can't say what changed. The session notes, over the
rebuild, which answers the tick submits and, for each submitted before,
how many cells its credit read (`Document::note_submitted`). Only those
submitted record a credit; one submitted before is cleared where its
credit now reads another number of cells or would be another, and keeps
the credit recorded. (Every answer just submitted recorded its credit
again after a rebuild, so a repeat made longer after a wrong submission
could give full credit.)
