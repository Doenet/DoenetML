# Screening: the tests of `<constrainToAngles>` and `<attractToAngles>`

Where each of the JavaScript core's tests of the angle constraints went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case in a tag spec or
under a principle; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`constrainToAngles.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/constrainToAngles.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

A constraint is a point's, so what these tags do is stated in [point.md](../point.md),
`point.constraints` and `point.attraction`; that their angles are a list is LISTS-1.6. The cells core
has both tags; where it still fails a case, the case names the issue (#2962, #4612).

## [`constrainToAngles.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/constrainToAngles.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 57 | a point constrained to one angle loads and stays on it | tag spec case | `point.constraints: constrained to angles, about the origin or a center` | One angle, at load and dragged; the case has several. |  |
| 95 | several angles, in a constraints wrapper, with a center | tag spec case | `point.constraints: constrained to angles, about the origin or a center` | Four angles about (1,1), dragged to each. |  |
| 131 | angles from references and as components | tag spec case | `point.constraints: the angles are a list, from references, components and text` | A list, a math, `<angle>` (also in degrees), `<number>` and `<math>` children, and a `<mathList>` give the same angles. |  |
| 157 | angles written as text are a list, split by LISTS-1.6 | principle case | `LISTS-1.6: angles written as text are split as a list is, and a list among them gives its items, but not one that is an operand`, `point.constraints: the angles are a list, from references, components and text`, `point.constraints: a piece of the text of angles that isn't a number is dropped, with a warning, and the rest are used` | How text is split into angles: by commas or by spaces, a sum and an angle in degrees written without spaces one each, `3 pi / 2, 0` two, and a list one per entry. The other two cases check a list by commas and by spaces, and a dropped `/`. | LISTS-1.6, internal |
| 229 | what is no angle is dropped with a warning naming it | principle case | `LISTS-1.6: a piece of the text of angles that isn't a number is dropped, with a warning, and the rest are used`, `point.constraints: with no angle that is a number, a center with a coordinate that isn't, or a point of three dimensions, the point isn't constrained` | A piece of text that is no number is dropped with a warning, and a value that is none with an info at load, as a reader can change it (LISTS-1.6), where the test has a warning that is withdrawn (#2747). The test tries more spellings, and checks what the message names, which no case reads. | internal |
| 327 | a copy of what drops an angle reports it once | principle case | `DIAGNOSTICS-2.4: a piece of an angle that is dropped is reported once, not again by an extend or a copy of the point` | An extend and a copy of a point whose constraint drops `deg` don't report it again. The case has a `<constrainToAngles>`; the test an `<attractToAngles>` too. |  |
| 355 | a list among other angles gives its items as angles | principle case | `LISTS-1.6: angles written as text are split as a list is, and a list among them gives its items, but not one that is an operand` | A list beside other angles gives its items, beside a math or a comma's piece, and one that is an operand (`$l + 1`) is the mismatch of LISTS-1.7, an error at it where the test has a warning. The test also writes two lists between commas, a product, and a `<sequence>`. | LISTS-1.6, internal |
| 466 | no angle that is a number leaves the point unconstrained | tag spec case | `point.constraints: with no angle that is a number, a center with a coordinate that isn't, or a point of three dimensions, the point isn't constrained` | An angle written as the text `t`: the point stays and `constraintUsed` is false, the case's `L` (with the warning `point.constraints` gives a dropped piece of text, which the test doesn't read; the cells core gives none, #4612); its `P` reads `t` from a reference. |  |
| 483 | the nearest angle is found across the angle -pi = pi | tag spec case | `point.constraints: the nearest angle is found across the negative axis, where an angle is written below 0` | A point just above the negative axis, nearest to an angle written below it. |  |
| 499 | a center with no numerical value leaves the point unconstrained | tag spec case | `point.constraints: with no angle that is a number, a center with a coordinate that isn't, or a point of three dimensions, the point isn't constrained` | A center with a symbol, written, for a constraint and an attraction: the case's `C` and `D`, which stay unconstrained after `$a` becomes 0, and its `N` and `M`, a center from a reference. |  |
| 524 | attractToAngles attracts only within its threshold | tag spec case | `point.attraction: attracted to an angle, only near it` | An attraction near and far, with the default threshold and a larger one; and, among two angles, to the one a drag is near: the case's `E`, dragged near the vertical axis and then near the horizontal one. |  |
| 583 | an angle constraint in a 3D point does nothing | tag spec case | `point.constraints: with no angle that is a number, a center with a coordinate that isn't, or a point of three dimensions, the point isn't constrained` | A point of three dimensions keeps its coordinates. |  |
