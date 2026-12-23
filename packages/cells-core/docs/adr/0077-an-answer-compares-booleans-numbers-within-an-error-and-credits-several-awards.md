# An answer compares booleans and numbers within an error, credits several awards, and a choice says whether it is chosen

Status: proposed 2026-11-25. Sweep 4's answers: refusals in
`answer.test.ts`, `answerValidation/*`, `choiceinput.test.ts` and
`feedback.test.ts`, each settled here by following the current core's
components (`Answer.js`, `Award.js`, `ChoiceInput.js`, `Choice.js`,
`utils/checkEquality.js`) where no earlier ADR or user decision covers it.

## Context

An `<answer>` refused `type="boolean"`, `matchPartial`, `numAwardsCredited`
other than 1, `allowedErrorInNumbers` and its two companions, an `<award
extend>`, a `<label>` child, and `referencesAreResponses`. A
`<choiceInput>`'s `selectedValue` named nothing (a reference to it was the
missing value), and a `<choice>` had no `selected`. An award's and a
choice's credit were not held from 0 to 1, as the current core holds them.

## Decision

1. **Numbers within an error.** `allowedErrorInNumbers` (a literal number;
   anything else is refused), `allowedErrorIsAbsolute` and
   `includeErrorInNumberExponents` on an answer or an award (the award's
   first) are part of how values compare (`CompareOpts`, carried by
   `SymKind::Compare`, as `matchPartial` is): the engine's own
   `allowed_error_in_numbers`. Compared as written (`symbolicEquality`),
   each side's constants are floats first (`pi` is 3.14159...), as the
   current core's `checkEquality` normalizes.
2. **An award that extends another** (`<award extend="$aw" credit="0.8"/>`)
   compares what the award it names compares, an award in the same scope
   whose content is an expression (one with a `<when>` is refused), under
   its own attributes and then that award's (`AwardForm::based_on`). One
   with content of its own is refused.
3. **Several awards credited.** `numAwardsCredited="n"` (a literal) makes
   the credit the sum of the `n` greatest awards' (`Reduction::TopSum`),
   and a sum within `1e-12` of 1, or above it, is 1, the current core's
   `CREDIT_ROUNDOFF_TOLERANCE`.
4. **A boolean answer**: `type="boolean"`, or with no `type` a lone
   `<boolean>` child or awards each holding a lone `<boolean>`. Its input is
   a `<booleanInput>` child or one the answer makes
   (`Role::ImplicitBooleanInput`, outlined as a text answer's is, ADR
   0067); its content or each award's is a condition (`not $b`) or a
   `<boolean>`; credit holds when the submitted value equals it. Nothing
   submitted is the missing value, so it earns nothing.
5. **Credit is held from 0 to 1**: an award's `credit` and a choice's are a
   `Clamp` of what is given, so a request projects onto the bounds.
6. **`$ans` is the submitted response** (the answer's default prop is
   `submitted`), as the current core's `variableForImplicitProp`
   (`submittedResponses`); `$ans.creditAchieved` is the credit.
7. **A `<label>` child is the answer's**, and the input the answer makes
   shows it: the bridge's `label` of a component the compile made under an
   answer is the answer's. A `<label>` or `<shortDescription>` child is no
   content of the answer.
8. **`referencesAreResponses`** is accepted when every reference names an
   input the award's `<when>` reads, which is a response already (an input
   a when names stands for its submitted copy). Naming anything else (a
   point, an index into a group) is refused: its value would have to be
   recorded at submit.
9. **What a choice input says of its choice.** A `<choice>` is planned
   (`Plan`): `text` its children's text joined in the tick (ADR 0053),
   `selected` whether its input's `selectedChoice` is its place among the
   input's choices (`PlanCtx::place_among`, a dependency in the tree, ADR
   0050). A choice input has `selectedChoice` (the place among its choices
   of the one `choiceOrder` names at `selectedIndex`, 0 for none) and
   `selectedValue` (that choice's text, the empty text for none; alias
   `selectedValues`). A prop may say it holds a boolean (`{ boolean }`,
   `PropDef::boolean`), so `$c.selected` shows as `true` or `false`.

## Consequences

- `feedback.test.ts` reads a `<feedback>`'s `hidden` as none of its cases
  active; the adapter reads the tag the author wrote from the source, since
  `<feedback>` and `<conditionalContent>` are one type.
- A copy of a choice input whose choices are its referent's has no
  `selectedValue` of its own (missing).
- A text join shows a boolean as its number (`cat 1`, not `cat true`): a
  `JoinWith` has no booleans mask, as a `Join` has.

## Left

- A `<choice>` among an answer's children (the sugar that makes a
  `<choiceInput>`): outlining would make a choice input with no source of
  its own, whose record, order draw and plan have no precedent.
- `<choiceInput selectMultiple>`, `bindValueTo` and `preselectChoice`.
- `forAnswer` (most of its tests also need `colorInputsSeparately`),
  `splitSymbols` bound to a value (a parse in the tick), `<award>
  feedbackCodes` and `<choice feedbackText>`.
- Questions for the user: `selectedIndex` is 0 for none where the current
  core's is undefined (shown as nothing); and an answer's credit follows
  what it compares with after the submit, where the current core keeps the
  credit the submit earned.

## Migration

2026-11-26 (ADR 0088), from "Left": a `<choice>` among an answer's
children is the `<choiceInput>` outlining makes and the answer plans,
and, the user's answer to the first question, `selectedIndex` is the
missing value for none (`selectedChoice` stays 0). Credit stays derived
from what is compared after the submit (the user's answer to the
second).

2026-12-02 (ADR 0097): an answer has `justSubmitted`, derived as its
credit is (its responses are the ones it submitted), `maxNumAttempts`,
`numAttemptsLeft` and `disabled`, and delegates its check work to a
section-wide check work above it.

2026-12-03 (ADR 0098): item 8 is widened: a point, number, boolean or
math named by `referencesAreResponses` or `<considerAsResponses>`, or
read by a when of an answer that has no response else, is recorded at
submit. From "Left": a literal `splitSymbols="false"` is read; one
bound to a value stays refused.

2026-12-03 (sweep 6), from "Left": `<answer colorInputsSeparately>`, as
the current core's `creditAchievedPerInput`. A literal flag (a reference
is refused), and the answer's prop `colorInputsSeparately` (0/1). Each
award has `fractionSatisfied` (how far its `<when>` holds), and `awarded`
is `credit` times it. Each `response` has a `creditAchieved`, a score:
with the flag, over the awards whose `<when>` reads its input, the most
that the answer's credited ones earn (`Reduction::AwardCredited`: an award's
`awarded` when it is satisfied and fewer than `numAwardsCredited`
satisfied awards rank above it, by `awarded` then document order, as
`awardsUsedIfSubmit` picks them) over the most their clamped `credit`s
give; NaN when no award reads the input or they give nothing, and
without the flag. An input shows that credit where it is a number, else
its answer's (`Document::input_answer`, `Document::answer_input_credit`;
the bridge's input `creditAchieved`). Also, with `matchPartial` an
`and` in a `<when>` holds as far as its operands do on average, as the
current core's `evaluateLogic` (an `or`, the most, was already the
`Max`). Left: an award `credit` that is not a number (an error, as every
invalid attribute value), a `<math>` inside a `<when>`, and a
`<choiceInput forAnswer>`.

2026-12-08 (sweep 6, the user's decisions), from "Left":
`<choiceInput selectMultiple>`, and a bare reference to a choice input
is the text of its choice.

- **Several chosen, in the order chosen.** With `selectMultiple` (its
  own, or for the input an answer makes of its `<choice>`s the
  answer's), each `<choice>` holds essential state, `selectedRank`
  (`written_by_action`; 0 for a choice of an input that selects one):
  where it was chosen among those chosen, from 1, 0 for not chosen.
  `selected` is whether it is set. The input's action
  `updateSelectedIndices` (arguments: the places chosen, as shown, in
  the student's order) requests every choice child's rank
  (`ActionView::request_of`), 1 to the number chosen in the order
  given (a place that names no choice, or one given before, is passed
  over), and marks the input changed; of an input that selects one it
  requests `selectedIndex` (the first place, 0 for none). The current
  core also passes over a disabled choice's place; a `disabled` choice
  is refused at load here, so none is. The bridge's
  `updateSelectedIndices` calls the action (an `act` effect with
  arguments, `act_with` in the wasm API) for an input that selects
  several, and the contract sends `selectMultiple` and the chosen
  places.
- **What is chosen.** `selectedIndices` and `selectedValues` are two
  more named sequences of the choice input (after `choiceOrder`, ADR
  0053; `sequence: [..]` names several), one cell a choice: a capped
  list (ADR 0041 decision 2) of the chosen places as shown, in the
  order they were chosen, as the current core keeps
  `allSelectedIndices` (the user's decision, "follow the current
  core"), and their texts, the first `numSelectedIndices` live
  (alternate name `numValues`) and the rest missing. They are sorted
  in the tick: each place's key is `rank * (n + 1) + place` (past
  every key when not chosen), and the `k`-th sorted key less
  `k * (n + 1)` is its place, as the ranks run from 1 without a gap. A
  request on `selectedIndex` stops at the sort (dropped). `selectedIndex`
  and `selectedValue` are the first chosen. Without `selectMultiple`
  the lists hold the one `selectedIndex` names. `selectedValues` is a
  quiet sequence (`ListProp::quiet`): no renderer reads it, so a pruned
  load keeps it only where a reference does. `selectMultiple` (0/1) is
  a prop. `selectMultiple` with `selectedIndex` is refused
  (`cells-unsupported`), and so is `selectMultiple` with more than
  `MAX_CHOICES` (63) choices, the bound every answer's choice input
  has: its places are sorted and counted by vector operators.
- **The answer records the list** (2026-12-09, the user's decision,
  replacing an encoding of the places as one number). The current
  core's `submittedResponses` for an input that selects several is the
  array of its `selectedIndices`; here the answer records that list
  itself (ANSWERS-1.2: a component with several values is one field
  holding a list, not several responses; TYPES-2.5: `selectMultiple`
  is literal and decided at load). A list response is two more named
  sequences of the answer, one cell a choice (`n`, decided at load):
  `responseIndices`, the input's `selectedIndices` entry by entry, and
  `submittedIndices`, the essential copy its submit takes, each the
  missing value past its length (an empty list until submitted). The
  type declares them (`submit: Copies(response, submitted,
  responseIndices, submittedIndices)`, `Submit::lists`), and
  `submittedIndices` as a sequence an action writes (`sequence: [..]
  written [..]`, `ListProp::written`, which `is_action_prop` reads, so
  its cells are essential and the submit may write them). Every other
  answer's list is empty: no cell. `response` and `submitted` are the
  list's first entries (the input's `selectedIndex`, its response
  prop, so `Document::answer_recorded` finds the input as for one that
  selects one); with nothing chosen the first entry is missing, so
  nothing was entered (ANSWERS-1.9, `Kind::Choice`).
  - *Changed since submitted* is entry by entry: the answer's watch
    (ADR 0097) holds each live entry's essential cells (the choices'
    ranks), and the submitted entries are the submit's copies, so a
    tick that changes the list, its order included, clears
    `justSubmitted`, as any change of the current core's
    `selectedIndices` does. Past the length both lists hold the
    missing value, so the lists are equal exactly when every entry is.
  - *Saved* entry by entry, each by its sequence's name and place
    (`submittedIndices2`), as a public port is named (ADR 0032;
    `ListShape::sequence_slot_named` finds the port again), a missing
    entry as `null`.
  - *Reached by name*, `$a.submittedResponse`, `$a.currentResponses.ci`
    and the like name the whole list (the sequence), as
    `$ci.selectedIndices` does; an index into a field (`.ci[2]`) is not
    read yet.
  - The adapter's `submittedResponses` reads the list
    (`answer_submitted_list` in the wasm API) up to its first missing
    entry.
- **Credit.** From the submitted list, by the current core's
  `ChoiceInput` rule: each entry's choice (its place's, through
  `choiceOrder` when shuffled) is right when its credit is 1 (credit
  is held from 0 to 1, so a credit above 1 is right); an entry is a
  choice chosen when it is a place (missing past the length). With
  `matchPartial` (the input's or the answer's) the credit is those
  chosen and right over those chosen and right, chosen and wrong, and
  right and not chosen (1 when that is 0 over 0); without it, 1 only
  when the chosen ones are exactly the right ones: the order chosen
  does not change the credit. A submit records distinct places, so
  the entries count the choices.
- **A bare `$ci`** reads as a text (`reads_as: Text`), its default prop
  `selectedValue`: in a text, a `<text>`, a condition (`$ci = dog`), an
  attribute (`labelPosition="$ci"`) and an answer, a reference is the
  chosen choice's text. A reference's alias of its referent's prop goes
  default prop to default prop (`ComponentType::value_alias`), so a
  text's `value` is a choice input's `selectedValue`.
  `$ci.selectedIndex` is the index as before.
- **Deviations.** The current core keeps a place given twice
  (`[1, 1]`) twice; here it is chosen once. With `selectMultiple`, a
  bare `$ci` is the first
  chosen text, where the current core's is all of them; a choice of
  math reads as its text, where the current core's is a math. A
  `$ci.selectedValues` in a text shows its first entry (a named
  sequence's reference, as `choiceOrder`'s). Left: `<answer
  selectMultiple>` over an explicit `<choiceInput>` (the answer's
  attribute is read only for the input it makes), `bindValueTo`,
  `preselectChoice`, and a copy of an input that selects several
  (whose choices are its referent's: missing).

## Amendment: an award or a choice can only be copied (2026-12-18)

ANSWERS-2.2 says an `<award>` records the submissions of the answer
holding it, and a `<choice>` those of its choice input, so neither can be
made with `extend` or `copyWithState`. Decision 2's `<award extend>` is
replaced:

- An `<award>` or `<choice>` written with `extend` or `copyWithState` is an
  error at it, `doenet-e0078` (`Error::ExtendAwardOrChoice`), boxed in its
  place. The message suggests `copy`. The answer plans its other awards;
  one whose only awards are boxed records its response and credits nothing.
- A `copy` writes the award again, a new one of the answer it is in. The
  tolerance ladder decision 2 described is written with `copy`: `<award
  copy="$aw" credit="0.8" allowedErrorInNumbers="0.0001"/>`.
- An award outside an answer gets no warning, since a copy may write it
  into one.

