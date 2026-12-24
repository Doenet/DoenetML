# A choice input of math choices settles as a math choice input

Status: implemented 2026-12-24 (#3731;
`components/inputs/choice_input.rs` `math_choices`, `math::DEFINITION`;
`Settle::MathChoices`; `SymKind::PlaceMath`). Choices written directly in
the input only: choices a repeat, a group or a select makes, and a
reference as a choice's content, keep its values texts here. An answer's
implicit choice input stays a text one.

## Context

A `<choiceInput>` whose every choice holds one math has math values
(TYPES-2.1): `$ci` and `$ci.selectedValue` are the chosen choice's math,
a `<point extend="$ci.selectedValue"/>` is a point, and a math input bound
to it chooses the choice its entry equals (choiceInput.write). The current
core decides this when the document loads (`propertyTypesAtLoad.ts`,
`ChoiceInput.js`'s `componentType`): a math when each choice's content, as
written, is one component holding a math (a `<math>`, a `<number>`, math
notation), space around it counting as content.

In the cells core a prop's type is fixed by its component type
(`types.props.rs`): a choice input's `selectedValue` is a text, so a math
input bound to one was `cells-value-does-not-fit`, and a point made from
one `doenet-e0065`.

## Decision

1. As a `<list>` settles into the typed list of its entries, a
   `<choiceInput>` settles at outline into `MathChoiceInput` when the
   choices written in it each hold one such component (`math_choices`,
   a scan of the written children, no reference resolved). The type is
   internal: no tag makes it.
2. Both types come from one table (`choice_input_component!`): the same
   props in the same order, one planner. Only `reads_as`, the type of
   `selectedValue` and `selectedValues` (`types.props.rs`, `types.rs`),
   and the answer role differ.
3. Its value is the math shown at its place, by `PlaceMath`: the missing
   value (a blank) for none. Its inverse writes the place of the first
   choice whose math `equals` the one asked, as `ChoiceInput.js` compares
   them; a math equal to none, or a blank, is refused. Each entry of
   `selectedValues` is the same at its place.
4. A choice's `math` is built where a math choice input is written
   (`compile::read_names`), as where `choiceMaths` is read.
5. A bare `$ci` is its math (`text: Held(selectedValue)`, and a math's
   `expr` read from a default that is a math, `value_alias`).
6. A choice input made by `extend` or `copy` of one, writing no children
   of its own, is of its referent's type (`extending`). One of the other
   type, with choices of its own, is refused as not made yet
   (`ExtendAs::NotBuilt`, #4426): its choices aren't added. A math choice
   input with none of its choices' maths (a `copy`, whose choices aren't
   copied) is the blank, as one of texts is the empty text.

## Consequences

- The markers on #3731 whose choices are written directly clear; those
  whose choices a repeat makes wait on #3694, and the copy that adds a
  choice of words on #4426.
- An answer whose choices are maths still records a text response (its
  implicit input plays `ImplicitChoiceInput`, which only the text type
  does). Moving it is answer-response typing (stream 2, #3706).
