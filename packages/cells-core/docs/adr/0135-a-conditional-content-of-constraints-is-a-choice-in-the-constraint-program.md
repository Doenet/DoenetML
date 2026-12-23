# A conditional content of constraints is a choice in the constraint program

Status: proposed 2026-12-23. Decides how the cells core reads a
`<conditionalContent>` among a point's constraints, or among a
constraint's objects, which it refused (#3981, #4239).

## Context

A point's constraints are one operator over a constraint program
(ADR 0080). The program's inputs are fixed when it is planned: every
constraint, and every object of one, is a code and operands. A
`<conditionalContent>` makes what it holds exist only while its case is
shown, so the constraints or objects in it come and go as the document
runs:

```xml
<point>(1.2,2.9)<conditionalContent><case condition="$b"><constrainToGrid/></case></conditionalContent></point>
<point>(1.2,2.9)<constrainTo><conditionalContent><case condition="$b">$l</case><else>$k</else></conditionalContent></constrainTo></point>
```

PLACEMENT-1.1 says a constraint in a case applies while its case is shown;
PLACEMENT-1.2 lets a constraint's objects sit in a group or a case. The
cells core refused both: the point was an error, or the constraint was
dropped with an error at it.

## Decision

1. **A choice in the program, `CASES`**: its operands are the case the
   choice shows (its `choice` prop, 1-based, 0 for none), how many cases
   `n`, then `n + 1` programs, each its length first: the one applied
   while no case is shown, then each case's. The operator applies the
   program of the case shown, and whether any of its constraints applied
   is `constraintUsed`'s part. Every case's operands are inputs all the
   time, so the program's inputs stay fixed; the choice only picks which
   of them apply.
2. **A `<conditionalContent>` among a point's constraints is one member**
   when its cases hold constraints and nothing else: each case's
   constraints are parsed where the choice is written, as a member is
   (they are no components, and a case names nothing they read). Its
   program while no case is shown is empty.
3. **A `<conditionalContent>` among a constraint's objects** (one, beside
   any written apart from it) makes the constraint a `CASES` of copies of
   it: each copy is to the objects written beside the choice and those of
   one case. The copy for no case shown is to the objects beside the
   choice alone. A case holds references (`$l`), read from the point as
   they are from the case. A reference to what the case itself holds,
   an element written in a case, and more than one choice are refused.
4. **The case shown is the choice's own** (`choice`, as the choice
   outlined computes it), so the constraint and what the document shows
   agree.

## Considered options

- **Gate each operand on the case shown** (a constraint's operands read
  as missing while its case is hidden, so it applies nothing). Rejected:
  "applies nothing" is not the same as "is not there" for each code (a
  grid of missing spacing still counts as used), and an objects choice
  would need a gate per target.
- **Re-plan the program when the case changes.** Rejected: plans are
  fixed when the document loads (ADR 0080's inputs, the
  `REPEAT_OBJECTS` refusal of #3380 for the same reason).

## Consequences

- A program holds every case's operands, so a choice of many cases or of
  objects with many points counts each toward `MAX_WIDE_VEC_IN`.
- A constraint in such a case is never made as an element of the case:
  the owner reads it, as it does one in a `<group>` (PLACEMENT-1.2), so
  it draws no `doenet-w0107`. The choice itself is built as the owner's,
  never drawn, for its `choice`.
- Not done: elements written in a case of objects
  (`<case><line>y=1</line></case>`), and a select (a load-time choice) of
  constraints.
