# An element where a value is read is its value, and an attribute takes a math

Status: proposed 2026-12-09. Supersedes the PLACEMENT-1.1 holds in ADR 0041
(decision 9's departures), ADR 0045 (step 5's `<math>` child) and ADR 0053
(the `<text>` amendment's "PLACEMENT-1.1 otherwise stays on hold"). Lifts the
`cells-bad-attribute-value ... (math expressions are out of scope)` refusal.
Builds on ADR 0043 (math over numbers), ADR 0053 (the `<text>` carve-out),
ADR 0076 (typing) and ADR 0087 (holds).

## Context

Two user decisions of sweep 7:

- **PLACEMENT-1.1 is no longer on hold.** An element written inside math, a
  `<number>`, a `<boolean>`, a `<when>`, an operator, an award or a point's
  coordinates was refused ("a `<math>` inside math", "a `<text>` in a math
  answer"), except in a `<text>` (ADR 0053's amendment) and as a list's
  entry (ADR 0041 decision 9). The user chose the upstream principles:
  VALUES-1.1 (a reference where a value is read acts as that value written
  there), VALUES-2.2 (`<math><number hide>5</number>+1</math>` is `5 + 1`),
  PLACEMENT-1.1 (a composite disappears inside a typed container) and VALUES-1.4 (`<math><boolean>true</boolean>+1</math>` is `<math>$b+1</math>`,
  a blank with `w0203`).
- **An attribute that takes a number or a boolean takes a math** (ATTRIBUTES-1.1 to
  ATTRIBUTES-1.3). `xMin="$a+1"`, `hide="!$h"`, `credit="$$f($x)"`,
  `fixLocation="$r[1]=1"` and `<point xs="2$n+1 1">` were refused as
  `cells-bad-attribute-value`. An invalid literal (`numToSelect="x"`,
  `credit=""`) stays an error (sweep 5).

Decided refusals that stay: no element-wise operation on lists (a
`<mathList>` or `<hasSameFactoring>` in a `<when>`, a list in a
`<boolean>`), and an element inside index brackets
(`$l[<number>2</number>]`).

## Decision

1. **An element in a value position is planned as if named and referenced
   there.** Outlining builds it as a component of the element it is written
   in, its row marked `value` (`Elem::value`), and the reader that reads the
   position plans a reference to it (`Reader::plan_value_elem`: one
   `Step::Elem`, its default prop, displayed as `<tag>`), exactly where a
   `$name` would be planned (`plan_value_ref`). So it follows the element's
   value, takes a write as a reference does (a point's coordinate drags
   into it), and is typed by the typing stage as a reference is: a boolean
   in math is a type mix with `w0203`, whose message names `<boolean>`.
   - Where: a type whose children are math text or a value
     (`ChildrenKind::Math | Value`: `<math>`, `<number>`, `<boolean>`, an
     operator, a point's coordinates and constraints, an input's value, a
     `<fractionInput>`'s `<math>`), a `<when>`'s condition, an answer's or
     an award's content (`<answer><math>x</math>+<math>y</math></answer>`,
     `<award><math>x</math></award>`), which also decide its type as the
     current core does (`answer_value_kind`: text where every element is a
     text, boolean where every one is a boolean, else math).
   - What: a content element no group of the container takes, with a
     default prop, and no structure or machinery
     (`Reader::is_value_element`). A tag no type has is outlined and
     reported as before. An `<evaluate>` is still inlined (ADR 0088).
   - A `$mi` inside an element inside a `<when>`
     (`<when><math>$mi</math> = x</when>`) is the answer's submitted
     response, as one written in the `<when>` is (`when_macros`).
2. **It is not drawn on its own.** A `value` row is left out of its
   container's child list (the build's `child_entries`, the template
   graph's `children`), with its parent kept, so the bridge and the
   rendered text see only the container. `hide` on it does not pass into
   the value (VALUES-2.2): `<number hide>5</number>+x` is `5 + x`.
3. **Kept refusals.**
   - A composite (`<group>`, a repeat, a choice, `<setup>`, `<module>`, a
     `<collect>`) has no value of its own, so it stays "a `<group>` inside
     math". Upstream PLACEMENT-1.1 shows a composite's content in place; a bare
     reference to a composite stays refused here (sweep 5), and so does the
     element. See open questions.
   - A list written in a condition (`<boolean><list>1 2</list> = ...`, a
     `<mathList>` in a `<when>`) is refused, "a condition does not compare
     lists entry by entry", and so is `<hasSameFactoring>` in a `<when>`
     (`refuse_when_elements`).
   - **A written input is never its value** (REFERENCES-1.11, REFERENCES-1.3):
     `<math><mathInput/>+1</math>` is refused, saying to write the input
     outside with a name and its reference here (`ComponentType::is_input`).
   - An element inside index brackets.
4. **A number attribute takes a math** (`Reader::plan_value`): a literal
   number or one reference as before; an expression over references or
   elements is read as math and recomputed from them
   (`plan_math`, `plan_from_expr`), so it takes a write as a `<math>` does
   (INTERACTION-1.3: `xMin="$a+1"` written −10 sets `a` to −11); plain text is a
   number as math reads it (`2+2` is 4, ATTRIBUTES-1.1), and a number in scientific
   notation (`-1e308`) is that number, as the current core's number
   attributes read it. Text that is no number (`x`, `abc`, blank) stays
   `cells-bad-attribute-value`, now worded "cannot be '…': it takes a number
   or a reference".
5. **A list attribute's items may be expressions**
   (`Reader::plan_scalar_list`, `xs="2$n+1 1"`): items are separated by
   spaces, except inside brackets or around an operator between two
   operands (`$a - $b` is one item, `$a -$b` two). A literal item stays a
   given value a drag writes; a comma, or an item that is no number, is
   refused.
6. **A boolean attribute written as an expression is a condition**, as a
   `<boolean>`'s content is (`hide="!$h"`, `hide="$a > 2"`,
   `hide="not $show"`): planned into hidden ports after the element's
   (`Planning::plan_condition_after`) for a table prop of boolean type,
   `hide` as a display setting, a `<conditionalContent>`'s `hide`, and a
   hold flag (`fixed`, `fixLocation`, ADR 0087), which then holds while the
   condition does. A container's expression reaches what sits in it as a
   reference to the container's own flag (`giver_flag`). Like a `<boolean>`
   of more than one reference, it takes no write.
7. **Left refused, by name.**
   - A value bound to an expression (`bindValueTo="$a+$b"`): each input's
     planner binds a reference, so it is refused as "written as an
     expression: write the expression in a named `<math>`".
   - A number attribute written as a relation (`credit="$t=cat"`) is a
     math that does not parse, as `<number>$t = cat</number>` is: see open
     questions.

## Consequences

- Parity on the 64 files of the values area: 858 → 956 of 2345 before
  merging `cells` (982 after), no test that passed fails; of the area's
  296 failing tests, 97 pass. Many more now load and
  stop on a later gap (an unsupported attribute, a retired list tag).
- Tested by `tests/value_elements.rs`, `tests/attribute_expressions.rs`,
  `tests/principles.rs` (`placement_1_1_an_element_inside_math_is_its_value`),
  `tests/boolean.rs`, `tests/named_gaps_content.rs`, the `answer`,
  `text` and `fraction_input` specs, and the record's unit test
  (`an_element_no_group_takes_is_content`).

## Amendment: a choice that is a value's whole content (2026-12-22)

`<integer name="numP"><conditionalContent><case condition="$P.y < 0">$num2a</case><else>$num1a</else></conditionalContent></integer>`
(unit-circle, venn) was refused: a choice is a composite, with no value of
its own, and the math text refused it ("a `<conditionalContent>` inside
math"). Now a reactive choice that is the whole content of an element
reading a value or math text (`is_value_choice`) is built as a component
of that element, never drawn, as a value element is. Its `choice` cell is
a real one, planned as any conditional's.

The element's value is the value of the case shown. Each case's content
is read as the element's own children would be, and a choose by
`choice + 1` picks among them, the missing value while no case holds
(`Planning::plan_choice_value`). This is the same model as a choice shown
as text (`PlanCtx::choice_shown`, CHOICES-1.3): one choice, its cell, and
the holder picking among its cases' values.

A case that names an element of its own is not read so: from the holder,
a reference can't reach what a case holds. Such a choice, and a choice
among other content (`<math>1 + <conditionalContent>…</conditionalContent></math>`),
are refused as before.

## Amendment: any boolean attribute (2026-12-25)

Point 6 left out the boolean attributes a type reads by its own declaration
(`AttrKind::Flag`: `draggable`, `displayXAxis`, `filled`,
`displayWithAngleBrackets`), which refused an expression and with it the
whole component. Now loading writes the expression as the content of a
`<boolean>` the attribute holds, after the document's nodes
(`Dast::write_conditions`), and the attribute reads that element as a number
attribute reads the `<evaluate>` in `radius="$$f(1)"` (#3428). So a copy, an
iteration and a case each have their own, and it takes no write. What is
wrong with it is told at the attribute's element. An attribute read when the
document loads (`selectMultiple`, a polygon's `rigid`) still takes no
reference at all.

## Amendment: a choice or a repeat in a when (2026-12-25)

A `<conditionalContent>` or a `<select>` written
in a `<when>` is what it shows, as a reference to it is, a text, a math, a
number or a boolean. Where each branch holds one component and each is marked
`isResponse` (an `<else>` among the cases), it makes one response, the value
of the one shown. A conditional that marks only some is refused: how many
responses it makes would follow the case shown. An element marked
`isResponse` in a `<repeat>` in a `<when>` is a response per iteration.

## Open questions

- **A composite inside a typed container.** Upstream PLACEMENT-1.1 shows its
  content in place (`<math><group>x</group>+1</math>`); here it stays
  refused, as a bare reference to one does (sweep 5). 10 tests wait on
  this: 6 of `compositesInTypedContainers.test.ts`, 2 of
  `repeatForSequence.test.ts`, 1 each of `repeat.test.ts` and
  `listcomponentcollections.test.ts`.
- **A relation in a number attribute** (`credit="$animal=cat"`, 2 tests of
  `answer.test.ts`): read it as a condition, 1 or 0, or refuse it as
  `<number>` refuses a relation.
- **A value bound to an expression** (`bindValueTo="$a+$b"`, 2 tests of
  `value_references.test.ts`, which also use the removed
  `modifyIndirectly`).
