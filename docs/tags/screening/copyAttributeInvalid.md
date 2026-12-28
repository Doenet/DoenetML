# Screening: the tests of an attribute a copy or an extend doesn't have

Where each of the JavaScript core's tests in `copyAttributeInvalid.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`copyAttributeInvalid.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/copyAttributeInvalid.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

The tests write an attribute the tag doesn't have beside `extend`, `copy` or `copyWithState`, on each
kind of component, on a module, and on a tag made from a reference that names nothing
(DIAGNOSTICS-2.8).

## [`copyAttributeInvalid.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/copyAttributeInvalid.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 35 | is an error at the attribute, the same for every kind of component | principle case | `DIAGNOSTICS-2.8: an attribute the tag doesn't have is an error at it on an extend, a copy and a copyWithState of a math, a property, a section, a group and a list, each made without it`, `DIAGNOSTICS-2.8: link and blink are attributes a point does not have, each an error at it on a point, a copy and an extend; the copy stays a copy and the extend follows` | An extend, a copy and a copyWithState of a math, an extend of a property, of a section, of a group and of a list, a copy of a list, and an attribute in another letter case: one error at the attribute, which it quotes, and each is made, shown by a reference to it. A point, and the attribute `link`, are in the second case. The test's `<mathList>` is a list here, as the typed list tags are being phased out. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.4, DIAGNOSTICS-2.5, DIAGNOSTICS-2.8 |
| 148 | an attribute the component or the copy has is not reported | principle case | `DIAGNOSTICS-2.8: an attribute the tag has, written on an extend of a math or a list, is no diagnostic` | `simplify` and `hide` on an extend of a math, and an attribute of the list on an extend of a list: no diagnostic. The test writes `asList`, which now has a deprecation warning (LISTS-1.1), so the case writes `hide`. |  |
| 161 | on a component without copy or extend, it is still an error | principle case | `DIAGNOSTICS-2.4: an attribute the tag doesn't have is an error at the attribute; the tag is made, a box after it` | On a math written plainly, one error. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.8 |
| 174 | is an error on a module, plainly, copied or extended, unless its <moduleAttributes> declare it | principle case | `DIAGNOSTICS-2.8: an attribute a module doesn't declare is an error at it on a module written plainly, a copy, a copyWithState and an extend, and the module's own attributes still apply` | On an extend, on a copy that also sets a declared attribute, on a module written plainly with declared attributes, and on one with none: one error at the attribute, and the module shows. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.4, DIAGNOSTICS-2.5, DIAGNOSTICS-2.8 |
| 226 | a module attribute its <moduleAttributes> declare is not reported | tag spec case | `module.attributes: a copy shows the defaults, or the values it sets`, `DIAGNOSTICS-2.8: an attribute a module doesn't declare is an error at it on a module written plainly, a copy, a copyWithState and an extend, and the module's own attributes still apply` | A declared attribute written on a copy has no diagnostic. One written on the definition is in the second case. |  |
| 240 | is an error, the same for every kind of component, beside the error of the reference (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5) | principle case | `DIAGNOSTICS-2.8: a tag made from a reference that names nothing has a second error at an attribute it doesn't have, and none at one it has` | Two errors for each: at the reference and at the attribute, on an extend and a copy of a math, and an extend of a list and of a group. What a reference to such a list or group shows is `DIAGNOSTICS-2.7`'s: the test expects a blank, and they hold nothing. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, DIAGNOSTICS-2.7, DIAGNOSTICS-2.8, changed |
| 297 | an attribute of the reference itself is not an error (DIAGNOSTICS-2.1) | principle case | `DIAGNOSTICS-2.8: a tag made from a reference that names nothing has a second error at an attribute it doesn't have, and none at one it has` | An attribute the tag has, `hide`, is no second error. The test also writes `asList`, which a math doesn't have now. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.7, changed |
