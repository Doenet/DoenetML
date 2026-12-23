# An answer may be hand graded, keep symbols whole and record values as responses

Status: proposed 2026-12-03. Sweep 6, the answers' named gaps. Follows
ADR 0077 (an answer's submit and its derived credit), ADR 0083 (a
parse's options are literal), ADR 0094 (an input remembers and may name
its answer) and ADR 0097 (`justSubmitted`). The current core's rules are
`Answer.js`, `Award.js`, `MathInput.js` and `utils/answer.js`.

## Context

Three of the answers' gaps share one shape: something an answer records
at submit that the cells core either refused or did not record.

- `handGraded` (`answer.test.ts`, `cascade.test.ts`): the current core
  gives a hand-graded answer no credit on submit, and a cascade counts it
  complete once it has a response. An answer with nothing to compare
  (`<answer handGraded/>`) is allowed only so.
- `splitSymbols="false"` on a `<mathInput>` or an `<answer>`
  (`mathinput.test.ts`, `answer.test.ts`): what is typed keeps `xyz`
  whole, and so does the math the answer compares with.
- Values as responses (`answer.test.ts`, `pointLocation.test.ts`,
  `matchPartial.test.ts`, `sectioning.test.ts`): an award's
  `referencesAreResponses="$A $B"` naming points, an answer's
  `<considerAsResponses>`, and, where an answer has no input and names
  none, every value its whens read (the current core's "potential
  responses"). The current core records each at submit, so credit changes
  only on submit. ADR 0077 refused all but inputs.

## Decision

1. **`handGraded`** is a literal flag (a reference is refused,
   `cells-unsupported`). A hand-graded answer's `creditAchieved` is the
   constant 0. An answer with no content and no awards is accepted only
   when hand graded: it makes its input as a math answer does
   (`type="text"` a text input), and compares nothing. Every answer has
   `handGraded` (0/1), `responseHasBeenSubmitted` (whether it was ever
   submitted) and `responded`, whether what it last submitted is not
   blank: a math response a finite or symbolic value, a text one not the
   empty text after trimming, a choice one a choice, a boolean any
   submit (the current core's `submittedResponsesAreBlank`).
   A scored container's progress (a cascade's `numCompleted`) reads a
   hand-graded item's `responded` where it reads another item's credit
   (`Scored::Item` gains the two ports; both aggregate implementations
   test the `handGraded` port for a nonzero constant).
2. **`splitSymbols`** on a `<mathInput>` and an `<answer>` is a literal
   flag, as ADR 0083's parse options are: `"false"` parses what is typed
   into the input (and an input the answer makes) with no split, and
   the answer's content and award content too. Written with a reference
   it is refused (a parse in the tick would be needed).
3. **Values an answer records as responses.** A value named by an
   award's `referencesAreResponses`, by a `<considerAsResponses>` child
   (a new component, `numResponses`, renders nothing), or, where the
   answer has no response else (no input, no `forAnswer`, no
   `response`-named reference, nothing named), read by one of its whens,
   is a response: outlining makes a `response` element for it, as for an
   input, and a when's reference to it reads the submitted copy
   (`Settled.value_reads`, `Settled.value_responses`). A number or a
   boolean is copied as a number; a math or a point as its expression
   (`GivenMath`, evaluated). Anything else, or a reference with an
   index, is refused. `<considerAsResponses>` is refused in a choice, text
   or boolean answer and in one with no awards.
   Amended 2026-12-23 (#3879): a `<choiceInput>` that names the answer
   by `forAnswer` is a `forAnswer` input, as ADR 0094 amended says. It
   is no longer a value read by a when, and its response is colored.
4. **Credit and `justSubmitted` follow the submitted copies** (ADR 0077,
   0097): moving a point an answer records changes neither its credit
   nor anything else until the next submit, and makes it no longer just
   submitted.

## Consequences

- The golden set's census has 12 more instructions, all dead (the
  answers' `responded`).
- `answer_inputs` lists an input named by `<considerAsResponses>`;
  `Document::answer_recorded` (and the wasm `answer_submitted` with
  `answer_recorded_inputs`) lists every response it records, a value
  with no input, so a reader reads each by what its cell holds.
- `Document::splits_symbols` (and the wasm `splits_symbols`) says how
  what is typed into a math input is parsed.
- A `<when>` that reads a point an answer records reads it as of the
  last submit, as the current core does.

## Left

- `splitSymbols` written with a reference (`splitSymbols="$split"`):
  re-parsing in the tick, departing from ADR 0083, or the refusal kept.
- `justSubmitted` after a change to what its awards read that is no
  response (`pointLocation.test.ts`'s "point close enough", which
  changes a criterion input): the current core turns it false on any
  change to what the credit depends on; here it compares only the
  responses (ADR 0097).
- A hand-graded answer with a `<math>` child (still refused as every
  `<math>` answer child is).

## Migration

None yet.
