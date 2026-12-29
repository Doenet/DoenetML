# An input remembers, reports and acts on a student's change, and may name its answer

Status: proposed 2026-12-02. Four user decisions from sweep 5's inputs
triage. Follows ADR 0018 (essential means a student can write it), ADR
0042 (a button pressed by the document is a follow-up tick), ADR 0045 (a
type owns a fixed set of inner inputs) and ADR 0077 (an answer's
inputs and responses).

## Context

Four behaviors of the current core's inputs had no counterpart in the
cells core, each a gap in the parity tests:

- A `<matrixInput>` bound to a value keeps its boxes. When a resize
  shrinks it and a later one grows it back, what was typed in the boxes
  that went comes back. The cells core's bound matrix input has no boxes
  of its own: its size and entries are read from the value (ADR 0045),
  so a shrink lost what it cut off.
- A student's change of an input is the input's action (`updateValue`),
  and a button `triggerWith` the input is pressed after it. In the cells
  core a student's change is a request, not an action, and only actions
  pressed what waited on them (ADR 0042).
- An input reports `valueChanged`: whether a student changed it.
- An input outside an answer may name it (`forAnswer="$ans"`), and is
  then one of that answer's inputs. The cells core finds an answer's
  inputs among its children and the inputs its whens read.

## Decision

1. **A bound `<matrixInput>` remembers its largest grid.** It keeps an
   essential math cell, the largest grid it has had. A resize
   (`SymKind::MatrixSize { remembers: true }`, its inputs the bound
   value and that cell) writes the cell first: the value merged over it,
   as large as both (`Engine::remember_grid`). It then writes the value
   resized, each entry the resize adds taken from that grid at its row
   and column (`Engine::resize_matrix_from`). An unbound matrix input
   keeps its boxes by row and column already (ADR 0045).
2. **A request that changes an input is that input acting.** A request
   whose value differs from what its cell holds is the input's
   `Event::Act` (ADR 0042). The input is the component owning the
   requested cell, or the nearest input above it: a matrix input's box,
   a fraction input's. A button `triggerWith` the input is pressed after
   the tick, as after an action (`Document::inputs_changed`). Only a
   student's request counts. A follow-up tick's writes are an action's
   requests, which already fire their own events.
3. **Inputs have `valueChanged`.** `valueChanged` is an essential 0/1 prop
   of every input: `<booleanInput>`, `<textInput>`, `<mathInput>`,
   `<choiceInput>`, `<matrixInput>` and `<fractionInput>`. It is
   interactive, 0 at first, and `immediateValueChanged` is the same cell,
   since typing commits. The bridge requests 1 on it along with a
   student's write to the input, or to a box the input owns
   (`withValueChanged`). The core never writes it itself, so a value an
   input takes from elsewhere does not mark it changed. A bound input
   has its own.
4. **`forAnswer`: outlining collects each answer's inputs that name it.**
   Before an answer's synthetic children are made, outlining resolves
   every input's `forAnswer` reference (`collect_for_answer`). An input
   whose reference names an answer in the same template, and which is
   not inside that answer, is recorded with a reference to it from the
   answer (`Settled::for_answer`). The answer then plans them as its
   inputs:
   - each gets a `response`, first and in document order;
   - a reference its whens read becomes a response only where an award's
     `referencesAreResponses` names it, and otherwise reads the input
     live;
   - an answer that compares a response (an award without a `<when>`, or
     content) compares its first `forAnswer` input's, response and
     submitted copy, and makes no implicit input.

   An input whose `forAnswer` names no answer, or an answer in another
   template, is ignored, as the current core ignores an invalid one.

   Amended 2026-12-23 (#2995, #3879): a `<choiceInput>` that names its
   answer is collected too. Its response is the text of the choice
   chosen, as for a choice input beside other inputs (#4604). An award
   whose `<when>` reads it gives it its own credit under
   `colorInputsSeparately`, so it is colored as one written in the
   answer. It does not type the answer: like a choice input written in
   one, only a `<when>` reads it. Each input an answer reads, inside it
   or outside, is sent `answerJustSubmitted`.

## Consequences

- Every input has one more essential cell; the cost snapshots and the
  writable census (`tests/writable.rs`) move by one per input.
- `SymKind::MatrixSize` reads two inputs when it remembers, and its
  inverse writes both (`SymKind::writes`).
- An input in another template than its answer (inside a
  `<conditionalContent>` case) is not collected. Its references in the
  answer's whens still read it.
- `colorInputsSeparately` and the per-input credit it needs are not part
  of this decision.

## Migration

Done 2026-12-02: decision 1 is tested in `matrix_input.spec.rs`
("bound, it remembers its largest grid"), decision 2 in
`update_value.spec.rs`, decision 3 in `boolean_input.spec.rs`,
`tests/boolean.rs` and the bridge's `withValueChanged`, and decision 4 in
`answer.spec.rs` and `tests/answer.rs`
(`for_answer_inputs_are_the_answers_inputs`).
