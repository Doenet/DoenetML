# Screening: the `<number>` and `<integer>` tests

Where each of the JavaScript core's `<number>` and `<integer>` tests went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case in the tag
spec, [`number.md`](../number.md), or under a principle; a principle or a tag statement with no
case yet; the JavaScript core's internals; a duplicate of another test; or open, with why. A test
that checks several things is sorted by the part least covered, and the cases that check the rest
are named beside it. `src/test/principles/screening.test.ts` checks the record against the tests
and the spec files.

**Covers:**

- [`number.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/number.test.ts)
- [`integer.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/integer.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

What a number is beyond the clear cases, complex values, infinities and indeterminate forms among
them, is open (#3501), so the tests that check those are sorted as pending it, and the spec pins
nothing about them.

Not covered: [`numberlist.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/numberlist.test.ts)
is the test of `<numberList>`, another spec, and
[`utils/numberDisplay.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/numberDisplay.test.ts)
tests a JavaScript utility, not a tag.

## [`number.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/number.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 17 | 1+1 | tag spec case | `number.content: a number is its content evaluated` | `1+1` is 2, and an extend of it is the same number. |  |
| 35 | number that isn't a number | tag spec case | `number.content: a number is its content evaluated` | `x+1` is `NaN`, and so is an extend of it. |  |
| 53 | number becomes non-numeric through inverse | principle case | `INTERACTION-1.1: a number refuses an entry that isn't a number: the input snaps back`, `textInput.bound: bound to a number, it takes an entry read as a number's content, and refuses any other; an integer takes one rounded` | An input bound to a number given `x`. The test expects the JavaScript core's `NaN`; INTERACTION-1.1 says the number refuses the entry (#3202), and its case carries that as a JavaScript expected failure. |  |
| 89 | number in math | tag spec case | `number.content: a math or a number written inside a number is an operand, and a number inside a math is its value` | A number written inside a math is one operand of it, its value: `x+<number>3</number>` is `x + 3`. |  |
| 107 | math in number | tag spec case | `number.content: a math or a number written inside a number is an operand, and a number inside a math is its value` | A math written inside a number is an operand. |  |
| 129 | number converts to decimals | tag spec case | `number.content: a number is its content evaluated` | A number is evaluated to its decimal value, and a math reading it holds that value. |  |
| 150 | rounding | tag spec case | `number.display: a number is rounded for display, and its value isn't`, `number.display: a small number is shown as 0 or in scientific notation, written as text`, `REFERENCES-2.5: either spelling written on an extend of a number replaces both of the source's`, `number.display: displayDecimals rounds a tiny number to 0, padded or not, with displaySmallAsZero off too` | The default rounding, `displayDigits`, `displayDecimals` and `displaySmallAsZero` on numbers and on extends of them. It also reads the children of an `<m>` showing them, which isn't public. | internal |
| 631 | pad zeros with rounding | tag spec case | `number.display: a number is rounded for display, and its value isn't`, `number.properties: the value, text, latex and math of a number`, `INHERITANCE-1.8: a number's display settings follow an extend or a copy of its value, and one written there wins`, `VALUES-2.1: a whole-content reference to a number in a number, a math and an m keeps its padding and small-as-zero`, `number.display: displayDecimals rounds a tiny number to 0, padded or not, with displaySmallAsZero off too` | `padZeros` with the rounding settings, on extends, in a number, a math and an `<m>` whose whole content is a reference to the number, and through `text`, `latex` and `math`. |  |
| 1148 | dynamic rounding | open: pending a decision | #3501, `number.display: the display settings may follow a value`, `math.rounding: two settings that aren't numbers round by default, with a warning at each` | Rounding settings following inputs, which the case checks. The test also types `-\infty` as `displayDecimals`, and whether that is a number is open (#3501). It types `x` and `y` as both settings and expects every digit shown, the JavaScript core's behavior, which #3494 decided against: the default rounding, with a warning at each setting, as the `math.rounding` case named checks. `0` as `displayDigits` and `-3` as both, which both cores agree on (every digit, and `35203000`), no statement says. |  |
| 1266 | infinity and nan | open: pending a decision | #3501 | Infinities and `NaN` from `Infinity`, `1/0`, `-2/-0` and the like, written and from maths. What they are is open (#3501). Both cores agree on them. |  |
| 1392 | copy value prop copies attributes | principle case | `INHERITANCE-1.8: a number's display settings follow an extend or a copy of its value, and one written there wins`, `COPIES-1.5: an attribute written on a copy of a property applies` | An extend and a copy of `$n.value` keep the number's rounding, small-as-zero and padding, and a setting written there wins. |  |
| 1492 | display rounding preserved when only one number or math child | principle case | `VALUES-2.1: a number whose whole content is one math or number takes its rounding, small-as-zero and padding; an operand doesn't, and the number's own wins`, `VALUES-2.1: a value component written as the whole content shows its display settings; the outer's own wins`, `number.display: a number's settings that come from the math written in it pass to its value, and its own win` | A number whose whole content is one math or number takes its display settings, one with operands doesn't, and its own win; extends of their values keep them. |  |
| 1792 | value on NaN | tag spec case | `number.value-on-nan: valueOnNaN replaces NaN and a blank; valueOnBlank takes the blank`, `number.value-on-nan: an input bound to a number showing its valueOnNaN changes it`, `number.value-on-nan: a number with a missing operand takes its valueOnNaN, with the warning`, `number.content: a missing operand written in a number is a blank and a warning`, `VALUES-1.4: a boolean in a number is a type mix`, `number.value-on-nan: an entry reaches the empty number written inside a number`, `number.value-on-nan: a counted boolean added to a letter is no number, replaced by valueOnNaN`, `mathInput.hide-nan: NaN shows an empty box unless hideNaN is false` | `valueOnNaN` on numbers computed from inputs, bound to inputs, and on a number inside a number; a boolean counted by `convertBoolean` and added to a letter is no number. The test also expects `<number>8/</number>` to be `NaN`, with no warning: it is a blank with a warning (#3509), as the `number.content` case named checks. |  |
| 2236 | indeterminate forms give NaN | open: pending a decision | #3501 | `0^0`, `Infinity^0`, `0/0`, `0*Infinity` and the like are `NaN`. What a number is beyond the clear cases is open (#3501). Both cores agree on them. |  |
| 2281 | convertBoolean | principle case | `VALUES-1.4: convertBoolean counts a boolean as 1 or 0`, `VALUES-1.4: a boolean in a number is a type mix`, `number.convert-boolean: convertBoolean of false is as if it weren't written`, `number.convert-boolean: an input bound to a number counting one boolean writes it back` | A boolean in a number is 1 or 0 with `convertBoolean`, and a blank with a warning without; the test reads `valueMissing` and the core's diagnostics, which aren't public. | internal |
| 2330 | a number with convertBoolean of one boolean writes 1 or 0 back as true or false | tag spec case | `number.convert-boolean: an input bound to a number counting one boolean writes it back`, `number.convert-boolean: a number counting one boolean refuses a value other than 1 or 0` | `0` and `1` typed into an input bound to the number change the boolean, and a fixed one refuses; `5` is refused (#3506). |  |
| 2389 | can invert without convertBoolean | tag spec case | `number.convert-boolean: convertBoolean on a formula with no boolean leaves it running backward`, `INTERACTION-1.3: a number one more than another runs backward`, `number.convert-boolean: convertBoolean of false is as if it weren't written` | Inputs bound to numbers computed from another, with and without `convertBoolean`. A formula with no boolean runs backward either way (#3506); the test expects the JavaScript core's snap back with `convertBoolean`, which the case carries as a JavaScript expected failure. |  |
| 2493 | number to the power of 1/[odd integer] gives real number | tag spec case | `number.odd-roots: an odd root of a negative number is real` | `(-8)^(1/3)` and the like are real. |  |
| 2527 | complex numbers | open: pending a decision | #3501 | Complex values from `sqrt(-4)`, `i` and the like, shown and computed with. What a number is, complex values among them, is open (#3501); the cores differ. |  |
| 2958 | complex numbers and inverse definition | open: pending a decision | #3501 | Inputs bound to complex numbers. Open (#3501); the cores differ. |  |
| 3236 | complex numbers, re and im | open: pending a decision | #3501 | `re` and `im` of complex numbers. Open (#3501); the cores differ. |  |
| 3294 | number in graph | tag spec case | `graph.anchor: a text, a math, a number and an m are drawn at their anchors, the origin and centered unless written`, `graph.anchor: an anchor, a position and the settings that hold a text, from inputs, and an anchor and draggable changed by inputs bound to them`, `graph.anchor: a text held by fixLocation or fixed follows the input its anchor is written from, and refuses one bound to it`, `graph.anchor: draggable="false", fixed and fixLocation hold what is placed at an anchor`, `graph.anchor: a position is read in any case`, `number.graph: a number in a graph and its anchor` | A number in a graph, its anchor, `positionFromAnchor`, `draggable`, `fixed` and `fixLocation`, moved by a drag (`test_in_graph`). The settings come from inputs or are changed by inputs bound to them, as in the cases of a text; the test sets every position, which the case of any case samples. |  |
| 3305 | avoidScientificNotation | tag spec case | `number.display: a small number is shown as 0 or in scientific notation, written as text`, `VALUES-2.8: a number has no JavaScript literals`, `number.display: avoidScientificNotation is turned off on an extend of a number` | Scientific notation, and `avoidScientificNotation` on a number and on an extend. The test writes `7e-12`, which is `7 e - 12` (VALUES-2.8, #1849); the case writes `7/10^12`. |  |

## [`integer.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/integer.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | 1.2+1.1 | tag spec case | `number.integer: an integer rounds to the nearest whole number, a half up` | `1.2+1.1` is 2, and an extend of it is the same integer. |  |
| 29 | non-numeric value | tag spec case | `number.integer: an integer rounds to the nearest whole number, a half up` | `x+1` is `NaN`, and so is an extend of it. |  |
| 48 | entering non-integer values dynamically | tag spec case | `number.integer: an integer computed from an input follows it, rounded` | An integer computed from an input, rounded, and `NaN` for `-6.5x`. The test also reads the renderer's value, which the case reads as what is shown. |  |
| 108 | entering non-integer through inverse | principle case | `INTERACTION-1.1: an integer takes a number that isn't an integer rounded, and refuses an entry that isn't a number`, `number.integer: an integer computed from an input follows it, rounded` | An input bound to an integer given `-6.5` takes it rounded to -6 (#3505). Given `-6.5x`, the JavaScript core takes `NaN` and the cells core snaps back: INTERACTION-1.1 says the integer refuses it, and the case carries that, typing `x`, as a JavaScript expected failure (#3202). |  |
