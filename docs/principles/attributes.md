# Attributes

What an attribute holds, written as text, as one reference or as an expression, and where a
change through it lands.

Part of the [DoenetML principles](README.md). `ATTRIBUTES-1.n` are Tier 1, author guarantees;
`ATTRIBUTES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

An attribute's value is written in one of three forms. Each form has a different rule, and
authors can learn all three.

An attribute's **name** is matched exactly (NAMES-1.1, D51). A keyword in its **value** is
read without case: `simplify="FULL"` and `hide="True"` work.

---

### ATTRIBUTES-1.1: plain text is read as the attribute's type
| Written | Value |
|---|---|
| `displayDigits="2+2"` | 4 |
| `displayDigits=" 4 "` | 4 |
| `displayDigits="4.6"` | 5 |
| `displayDigits="bad"` | NaN, so no rounding |
| `simplify` with no value | `full` |
| an invalid enum value | the default |
| `hide="TRUE"` | hidden |


Evidence:
- `T/copying/attribute_values.test.ts`: `:324` "a literal attribute is read as its type", `:372`,
  `:434`, `:627`, `:855`;
- `T/utils/attributes.test.ts`.

Code: `W/utils/literalAttribute.ts:343`, `:449` (#2224).

### ATTRIBUTES-2.1: a reader's change over an attribute written as text is kept
A value the reader writes over a literal is kept, and restored on reload. Examples are
toggling `hide` and dragging an `anchor`.

### ATTRIBUTES-1.2: an attribute that is exactly one reference reads as that reference
`hide="$b"` on `<p name="p">`, with `b` a `<boolean>`, is b's value.

Evidence:
- `T/copying/attribute_values.test.ts:926` "an attribute that is one reference follows its
  referent and writes to it";
- `:1013` (where diagnostics point).

Code: `W/utils/literalAttribute.ts:533` (#2226).

### ATTRIBUTES-2.2: a change to it goes back through the reference
A write to the attribute, for example toggling `$p.hide` from a bound input, with
`hide="$b"` on `<p name="p">` and `b` a `<boolean>`, is written to `b` (**[probe]**).

Gap: writes are tested only for `hide` and `xMin`.

### ATTRIBUTES-1.3: an attribute written as an expression is recomputed from its references
Examples: `hide="$a > 2"`, `condition="$x = 3"`, `<point>($a, 2$a)</point>`.

Evidence: `T/tagSpecific/expressionAttributes.test.ts`, `:126`, `:143`, `:424`, `:455`, `:490`,
`:515`.

Tier 3: the file loads every document twice, as expression attributes and as attribute
components, and asserts which components "hold" expressions. That only proves two internal
representations agree.
- Keep the expected texts and drag results.
- Drop the both-ways harness and the `held`/`numHeld` lists.
- Drop the direct unit tests at `:608-669`.

The eligibility list `EXPRESSION_ATTRIBUTES` (`W/utils/dast/expressionAttributes.ts:49`) was
chosen by fixture measurements, and is not a principle.

### ATTRIBUTES-2.3: a change to it goes back through the expression
- **A math expression takes a write by the same rule as a `<math>`** (INTERACTION-1.3): when it is
  linear in exactly one changeable reference, the write lands on that reference.
  - **[probe]** With `a` = 3, each of these takes a write from a `<mathInput>` bound to the
    attribute, and changes `a`:
    - `<graph xMin="$a+1"/>`: −10 sets `a` = −11;
    - `<circle radius="2$a"/>`: 10 sets `a` = 5;
    - `<point x="2$a+1"/>`: 11 sets `a` = 5.
  - Dragging a point whose coordinates are an expression writes back through its references,
    and through any constant text: in `($i, 0)`, the `0` becomes the new y.
  - A write fails only where the component has no way to take it. A curve's `parMin` and
    `parMax`, and a line's `slope`, have no inverse at all. Dragging a line written as
    `equation="y=2x+$b"` does not change `b`. That holds whether or not the equation is held as
    an expression slot, so it is a limitation of the line, not of math expressions.
- **A boolean expression takes no write.** `hide="$b or false"` under a bound input silently
  does nothing (**[probe]**). It follows the same rule as a `<boolean>`, which takes a write
  only when it has no children, a single text child, or a single boolean child such as `$b`
  (`W/components/Boolean.js`, the `value` inverse). Anything else refuses the write: several
  children, `not $b`, `$b or false`, or a comparison. D15 proposes stating this as the rule. The
  silence should be reported (D15).

### ATTRIBUTES-2.4: a change lands on whoever supplied the value
- A write to a reference's attribute lands on the source when the reference inherited the
  attribute.
- It lands on the reference when the reference wrote the attribute itself.

Examples:
- `T/copying/context_attributes.test.ts:268`: a write to `$r.fixed`, where `r` is
  `<math name="r" extend="$m"/>` of a `<math>` `m`, reaches `m`.
- `T/copying/attribute_values.test.ts:887`: a write to `$B.fixLocation`, where B is
  `<point name="B" extend="$A" fixLocation="false"/>` of a point `A`, stays on B.

This is principled, but hard to explain. The `fixed` case is a problem (D7).
