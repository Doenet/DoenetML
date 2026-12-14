# Attributes

What an attribute holds, written as plain text, as one reference or as an expression, and where a
change through it lands.

Part of the [DoenetML principles](README.md). `ATTRIBUTES-1.n` are Tier 1, author guarantees;
`ATTRIBUTES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

An attribute's value is written in one of three forms: plain text (`displayDigits="4"`), exactly
one reference (`hide="$b"`), or an expression (`hide="$a > 2"`). Each form has its own rule, and
an author can learn all three. An attribute's **name** is matched exactly (NAMES-1.1).

Every example is a case in [cases/attributes.json](cases/attributes.json), run on the JavaScript
core and the cells core. A result reads "shows" for what the rendered document shows, "box" for an
error box, and `[…]` for an input's value. A diagnostic is given by its level and the text it
marks; its code is today's, and a maintainer may change it (DIAGNOSTICS, Tier 3).

---

### ATTRIBUTES-1.1: plain text is read as the attribute's type

**Rule.** An attribute written as plain text is read, when the document loads, as a value of the
attribute's type:
- a number is read from the text as a math is, so `2+2` is `4`, and spaces around it don't count;
  an integer is rounded;
- a list attribute is a list of its type: `xs="1 2"` on a `<point>` is two maths;
- a keyword is read without case: `simplify="FULL"` and `hide="TRUE"` work;
- an attribute written with no value is its value for true: `simplify` is `full`, `hide` hides.

Text that isn't a value of the attribute's type (a keyword the attribute doesn't take, a word
where it reads a number) is an error at the attribute, and the tag is made as if the attribute
weren't written.

**Examples.**
| Written | Result |
|---|---|
| `<number displayDigits="2+2">1.23456</number>` | shows `1.235` |
| `<number displayDigits=" 4 ">1.23456</number>` | shows `1.235` |
| `<number displayDigits="4.6">1.23456</number>` | shows `1.2346`: the digits are rounded to 5 |
| `<math simplify>x+x</math>` | shows `2 x` |
| `<math simplify="FULL">x+x</math><p hide="TRUE">a</p><p>b</p>` | shows `2 x b` |
| `<point name="P" xs="1 2"/><p>$P.x $P.y</p>` | shows `(1, 2) 1 2` |
| `<number displayDigits="bad">1.23456</number>` | error at `displayDigits="bad"`: shows `1.23` (the default digits), then a box |
| `<math simplify="nonsense">x+x</math>` | error at `simplify="nonsense"`: shows `x + x`, then a box |

**Exceptions.**
- An attribute that names a type, a tag or a property (`type`, `componentType`, `sortByProp`) is a
  name, matched exactly, not a keyword: TYPES-2.5.
- A value from a reference that can change is judged as the document runs, with an info while it
  is invalid: DIAGNOSTICS-2.8.

**Related.** ATTRIBUTES-2.1, DIAGNOSTICS-2.8, NAMES-1.1, TYPES-2.5.

**Status.** Known violations: #3072 (text that isn't a valid value is read as `NaN` or the
default, silently or with a warning or info at the whole tag), #2825 (no box after a tag with
an attribute in error).

### ATTRIBUTES-2.1: a reader's change to an attribute written as plain text is kept

**Rule.** A value a reader gives an attribute written as plain text, or not written at all,
through an input bound to it or by dragging (an `anchor`), replaces the written value, and is
restored on reload. It reaches the references that take the attribute from that component, and
not one that writes the attribute itself (ATTRIBUTES-2.4).

**Examples.**
| Written | Result |
|---|---|
| `<p name="p" hide="false">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>` | shows `a [false]`; checking `bi` shows `[true]`, and so it stays after a reload |
| `<graph name="g" xMin="-4"/><mathInput name="mi" bindValueTo="$g.xMin"/><p>$g.xMin</p>` | shows `[graph] [-4] -4`; typing `-8` into `mi` shows `[graph] [-8] -8`, and so it stays after a reload |

**Exceptions.** A component that is fixed refuses the change: INHERITANCE-1.1.

**Related.** ATTRIBUTES-1.1, ATTRIBUTES-2.4, INHERITANCE-1.7, SAVING-2.1.

**Status.** Holds.

### ATTRIBUTES-1.2: an attribute that is exactly one reference reads as that reference

**Rule.** An attribute whose whole value is one reference (`hide="$b"`, `xMin="$n"`) is the value
of what it references, read as the attribute's type, and follows it as it changes.

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><p hide="$b">a</p>` | shows `[false] a`; checking `b` shows `[true]` |
| `<number name="n">-3</number><graph name="g" xMin="$n"/><p>$g.xMin</p>` | shows `-3 [graph] -3` |

**Exceptions.**
- An attribute that names a type, a tag or a property, or decides whether a value is one value or
  a list, is written as plain text: a reference there is an error, TYPES-2.5.
- A value of a type the attribute can't be made from (a text in `hide`) is a blank with a warning:
  REFERENCES-2.2.

**Related.** ATTRIBUTES-2.2, ATTRIBUTES-1.3, REFERENCES-2.2, TYPES-2.5.

**Status.** Holds.

### ATTRIBUTES-2.2: a change to an attribute that is one reference goes to what it references

**Rule.** A change to an attribute written as exactly one reference, from an input bound to it or
by a drag, is a change to what the reference names, as a change through the reference itself
would be (INTERACTION-1.2).

**Examples.**
| Written | Result |
|---|---|
| `<boolean name="b">false</boolean><p hide="$b" name="p">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>` | shows `false a [false]`; checking `bi` makes `b` true: shows `true [true]`, and so after a reload |
| `<number name="n">-3</number><graph name="g" xMin="$n"/><mathInput name="mi" bindValueTo="$g.xMin"/>` | shows `-3 [graph] [-3]`; typing `-7` into `mi` shows `-7 [graph] [-7]` |

**Exceptions.** What the reference names refuses the change when it can't take one (a fixed
component, a value computed from others): INHERITANCE-1.1, INTERACTION-2.2.

**Related.** ATTRIBUTES-1.2, ATTRIBUTES-2.3, INTERACTION-1.2.

**Status.** Holds.

### ATTRIBUTES-1.3: an attribute written as an expression is recomputed from its references

**Rule.** An attribute written as an expression of references and text (`hide="$a > 2"`,
`condition="$x = 3"`, a point's `($a, 2$a)`) is computed as the same expression written as a value
of the attribute's type would be, and is recomputed whenever a reference changes.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="a" prefill="1"/><p hide="$a > 2">a</p>` | shows `[1] a`; typing `3` into `a` shows `[3]` |
| `<mathInput name="x" prefill="1"/><conditionalContent><case condition="$x = 3">three</case><else>other</else></conditionalContent>` | shows `[1] other`; typing `3` into `x` shows `[3] three` |
| `<mathInput name="a" prefill="1"/><point>($a, 2$a)</point>` | shows `[1] (1, 2)`; typing `3` into `a` shows `[3] (3, 6)` |

**Exceptions.** An attribute that must be plain text: TYPES-2.5.

**Related.** ATTRIBUTES-1.2, ATTRIBUTES-2.3, VALUES-1.1.

**Status.** Holds.

### ATTRIBUTES-2.3: a change to an attribute written as an expression goes back through it as for a value of its type

**Rule.** A change to an attribute written as an expression is taken by the rule for a value of
the attribute's type written the same way:
- **A math or a number** takes a change as a `<math>` does (INTERACTION-1.3): when the expression
  is linear in exactly one changeable reference, the change lands on that reference. Dragging a
  point whose coordinates are an expression changes its references, and a coordinate that is
  constant text takes the new value as its text: in `($i, 0)`, the `0` becomes the new y.
- **A boolean** takes a change as a `<boolean>` does (INTERACTION-2.2): `hide="not $b"` and
  `hide="$b or false"` run backward and change `b`; `hide="$a or $b"` and a comparison take none,
  and the change is refused.

An input bound to an attribute that, as written, can never take a change is a warning at load, at
the input. Its message says why the value can't change, quoting the reference and the attribute
as written, and offers both fixes: bind to something that can change, to change it, or make the
input `disabled` or `fixed`, to only show it. An input that is `disabled` or `fixed`, written on
it or inherited, is no warning: it only shows the value.

**Examples.**
| Written | Result |
|---|---|
| `<math name="a">3</math><graph name="g" xMin="$a+1"/><mathInput name="mi" bindValueTo="$g.xMin"/>` | shows `3 [graph] [4]`; typing `-10` into `mi` makes `a` `-11`: shows `-11 [graph] [-10]` |
| `<math name="a">3</math><graph><circle name="c" radius="2$a"/></graph><mathInput name="mi" bindValueTo="$c.radius"/>` | shows `3 [graph] [6]`; typing `10` into `mi` shows `5 [graph] [10]` |
| `<math name="a">3</math><graph><point name="P" x="2$a+1"/></graph><mathInput name="mi" bindValueTo="$P.x"/>` | shows `3 [graph] [7]`; typing `11` into `mi` shows `5 [graph] [11]` |
| `<boolean name="b">false</boolean><p name="p" hide="not $b">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>` | shows `false [true]`; no warning; unchecking `bi` makes `b` true: shows `true a [false]` |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>` | warning at `<booleanInput name="bi" bindValueTo="$p.hide"/>`, quoting `$p.hide` and `$a or $b`; shows `false false a [false]`; checking `bi` changes nothing: shows `false false a [false]` |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide" disabled/>` | shows `false false a [false]`; no warning |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><p disabled><booleanInput name="bi" bindValueTo="$p.hide"/></p>` | shows `false false a [false]`; no warning: `bi` inherits `disabled` |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide" fixed/>` | shows `false false a [false]`; no warning |

**Exceptions.**
- An expression that doesn't run backward (two changeable references, a power): INTERACTION-2.2.
- A property that takes no change whatever its attribute is written as: Tier 3, below.

**Why.** An author who binds an input means it to change something, so a binding that never
can is likely a mistake; an input meant only to show a value says so with `disabled` or `fixed`.

**Related.** ATTRIBUTES-1.3, ATTRIBUTES-2.2, INTERACTION-1.3, INTERACTION-2.2, DIAGNOSTICS-2.3.

**Status.** Known violations: #3178 (the warning at a binding that can never write isn't given),
#3208 (a boolean that reduces to `$b` or `not $b` doesn't run backward).

### ATTRIBUTES-2.4: a change to a reference's attribute lands on whoever supplied the value

**Rule.** A change to an attribute of a reference (an `extend`, `$x`) lands where the value came
from:
- on the source, when the reference takes the attribute from it;
- on the reference, when the reference writes the attribute itself.

`fixed` and `fixLocation` follow the same rule, with two cases of their own: a `copy` has its own
(it is a new component, not a reference), and a change through a property or a list entry
(`<math extend="$m.value"/>`) is refused, since the property's `fixed` is its source's. So a
`<sequence>`'s entries, fixed by default (INHERITANCE-2.3), can't be unfixed through a reference.

**Examples.**
| Written | Result |
|---|---|
| `<text name="t">a</text> <text extend="$t" name="r"/><booleanInput name="bi" bindValueTo="$r.hide"/>` | shows `a a [false]`; checking `bi` hides both: shows `[true]` |
| `<text name="t">a</text> <text extend="$t" name="r" hide="false"/><booleanInput name="bi" bindValueTo="$r.hide"/>` | shows `a a [false]`; checking `bi` hides only `r`: shows `a [true]` |
| `<math name="m">1</math><math extend="$m" name="r"/><booleanInput name="bi" bindValueTo="$r.fixed"/><p>$m.fixed</p>` | shows `1 1 [false] false`; checking `bi` fixes `m`: shows `1 1 [true] true` |
| `<point name="A">(1,2)</point><point extend="$A" name="B" fixLocation="false"/><booleanInput name="bi" bindValueTo="$B.fixLocation"/><p>$A.fixLocation</p>` | shows `(1, 2) (1, 2) [false] false`; checking `bi` changes only `B`: shows `(1, 2) (1, 2) [true] false`, and so after a reload |
| `<math name="m">1</math><math copy="$m" name="r"/><booleanInput name="bi" bindValueTo="$r.fixed"/><p>$m.fixed</p>` | shows `1 1 [false] false`; checking `bi` fixes only `r`: shows `1 1 [true] false` |
| `<math name="m">1</math><math extend="$m.value" name="r"/><booleanInput name="bi" bindValueTo="$r.fixed"/><p>$m.fixed</p>` | shows `1 1 [false] false`; checking `bi` is refused: shows `1 1 [false] false` |

**Exceptions.**
- What `fixed` means for a reference, and what it inherits from where it sits: INHERITANCE-1.6.
- A `copy` is not a reference: it is its source's DoenetML pasted, with attributes of its own, COPIES-1.1.

**Why.** The value is stored once, where it was supplied, so a reader's change has one place to go
and every reference that reads it agrees.

**Related.** ATTRIBUTES-2.1, ATTRIBUTES-2.2, INHERITANCE-1.6, INHERITANCE-1.7, COPIES-1.1.

**Status.** Holds.

---

## Tier 3

- **Which properties take a change at all is the tag's.** A curve's `parMin` and `parMax` and a
  line's `slope` take none in the JavaScript core, whatever their attribute is written as
  (`parMin="-2"`, `parMin="$a"`, `parMin="$a-4"`), and dragging a line written as
  `equation="y=2x+$b"` doesn't change `b`. That is the property's limit, not the expression's.
- **Which attributes are held as expressions,** and which keep a component of their own, is the
  JavaScript core's choice (`EXPRESSION_ATTRIBUTES` in
  `packages/doenetml-worker-javascript/src/utils/dast/expressionAttributes.ts`, chosen by measuring
  fixtures). Authors see the same values either way.
