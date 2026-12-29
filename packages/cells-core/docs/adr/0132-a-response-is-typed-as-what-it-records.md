# A response is typed as what it records

Status: implemented 2026-12-22 (`compile/read/types.rs` `ref_type` and
`value_response_kind`, `compile/read/refs.rs` `response_at` and
`own_choice_text`, `components/inputs/choice_input.rs` `responseValue` and
`submittedValue`, `compile/ir/settled.rs` `answers_outlined`). Builds on
#3706 (a response record of the kind of the input it records) and ADR 0098
(the values an answer records).

## Context

A reference to an answer's response (`$a.submittedResponse`,
`$a.currentResponses.ti`) is typed where it is read, and a `<text>` or a
`<point>` made from it checks that type (TYPES-2.1). Three readings
disagreed with what the response holds:

- A value the answer records (ADR 0098: a `<text>` `<considerAsResponses>`
  names, an outside `<textInput>` a `<when>` reads, a point prop) was
  typed by the response's declared prop, a math, whatever it held, so a
  `<text>` made from a recorded text was refused, and one made from a
  recorded point was allowed.
- An extend naming an answer's one response was planned while outlining,
  before the answer's responses were made, and so read the answer's own
  `submitted`, a math, where the answer records another response.
- An answer of a choice input of its own holds the place chosen, a number,
  as its `submitted`; a reference typed it as the choice's text, so a
  `<text>` made from it read a number as text (a debug check's panic).

## Decision

1. **A value response is typed by its value's kind**: a text a text, a
   boolean a boolean, a number a number, a math a math, a point a point.
   A text a `<when>` reads by name as no text (`$l[3] = c`) is a math, as
   the condition compares it.
2. **An extend naming an answer's one response waits for the answer's
   responses**: before every answer's children are outlined, a reference
   to the one response of an answer with none yet is `NoResponse`, which
   plans the extend again once they are (`answers_outlined`).
3. **A choice answer's response is the choice's text**, as the current
   core's: the input's private `responseValue` and `submittedValue`, the
   texts of `selectedChoice` and `submittedChoice`, blank for none. The
   answer's own `submitted` stays the place chosen, which its credit
   reads.

## Consequences

- `<text extend="$a.submittedResponse"/>` gives the text recorded, for an
  outside `<textInput>`, a choice input, or a `<text>` it considers.
- A `<text>` made from a recorded point is an error (`doenet-e0065`).
- A text response not yet submitted shows empty, not blank: its submitted
  copy is a writable text.
