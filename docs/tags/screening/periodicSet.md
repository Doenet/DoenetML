# Screening: the periodicSet tests

Where each of the JavaScript core's `<periodicSet>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in a tag spec or under a
principle; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`periodicset.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/periodicset.test.ts)

The last column is the tags each test carries; none carries any. The tests are screened against the
[`<periodicSet>`](../periodicSet.md) spec. They also read a set's value as the tree the
JavaScript core holds (`periodic_set` of tuples), which isn't public: what a case checks of the
value is what it equals.

## [`periodicset.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/periodicset.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 70 | match given periodic set | tag spec case | `periodicSet.value: an answer comparing an entered set earns credit for the same set` | An answer comparing an entered set with `pi/4 3pi/4` and period `pi`: an offset alone, a period that makes it the set, a period that doesn't, offsets added, one twice, a wrong one and one that isn't a math. The case takes the same steps. The test also reads the value's tree, the JavaScript core's internals. |  |
| 294 | match copied periodic sets | tag spec case | `periodicSet.value: the same set, whichever offsets name it, is equal`, `periodicSet.properties: redundantOffsets follows the offsets and the period, on an extend too` | Extends of two entered sets compared in an answer, and `redundantOffsets` of the sets and their extends as offsets and periods change. Sets named by other offsets and periods equal: the first case; `redundantOffsets` following, an extend's too, and an extend compared: the second. |  |
| 632 | partial credit with periodic set | tag spec case | `periodicSet.value: with matchPartial, a set that holds some of the right numbers earns part of the credit` | Part credit under `matchPartial` for a set that holds some of the right numbers, and a smaller award when `redundantOffsets` is true. Part credit is the case; how much each amount is worth isn't stated. |  |
| 1206 | display periodic set as list | tag spec case | `periodicSet.as-list: asList shifts and orders the offsets, lists one twice written once, and takes its range`, `periodicSet.as-list: with no period, or no offsets, asList is empty` | `asList` with its range from inputs, past each other, and offsets in any order, one redundant: the case, with the range written. Before a period and an offset are entered, `asList` is empty: the second case. |  |
