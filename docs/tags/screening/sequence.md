# Screening: the `<sequence>` tests

Where each of the JavaScript core's `<sequence>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`sequence.md`](../sequence.md), or under a principle; a principle or a tag statement with no case
yet; the JavaScript core's internals; a duplicate of another test; or open, with why. A test that
checks several things is sorted by the part least covered, and the cases that check the rest are
named beside it. `src/test/principles/screening.test.ts` checks the record against the tests and
the spec files.

**Covers:**

- [`sequence.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/sequence.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Most of these tests read a `<p>`'s children, which is private, to check what the `<p>` shows: the
cases check what it shows. How many values a sequence has where floating point leaves its count
near a whole number is the one count rule of CHOICES-2.5, and those tests are sorted as its cases.
`<repeatForSequence>`'s tests are in [its record](repeatForSequence.md).

## [`sequence.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/sequence.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 24 | number sequence, no parameters | tag spec case | `sequence.parameters: with nothing written, a sequence is the numbers 1 to 10` | `<sequence/>` is the numbers 1 to 10, read through the `<p>`'s children (private state), which the case checks as what the `<p>` shows. | internal |
| 43 | number sequence, just from | tag spec case | `sequence.parameters: from, step or length alone, with the others from 1 by 1, ten values` | `from` alone: ten values from it, by 1. | internal |
| 62 | number sequence, just to | tag spec case | `sequence.parameters: with to and no from, the sequence ends at to` | `to` alone: from 1 to it. | internal |
| 81 | number sequence, just step | tag spec case | `sequence.parameters: from, step or length alone, with the others from 1 by 1, ten values` | `step` alone: ten values from 1 by it. | internal |
| 100 | number sequence, just length | tag spec case | `sequence.parameters: from, step or length alone, with the others from 1 by 1, ten values` | `length` alone: that many values from 1. | internal |
| 119 | number sequence, from and to | tag spec case | `sequence.parameters: from and to count by 1, and stop before passing to` | `from` and `to`: by 1, from one to the other. | internal |
| 138 | number sequence, from and to, not matching | tag spec case | `sequence.parameters: from and to count by 1, and stop before passing to` | A `to` off the step's grid: the values stop at the last that doesn't pass it. | internal |
| 164 | number sequence, from and to, adjust for round-off error | principle case | `CHOICES-2.5: a count floating point leaves just short of a whole number is that number`, `sequence.parameters: from and to count by 1, and stop before passing to` | `to` written as `(0.1+0.7)*10`, 7.999… in floating point, still ends at 8: the one count rule, which the first case checks with this document. | internal |
| 190 | math sequence, from and to, adjust for round-off error | principle case | `CHOICES-2.5: a count floating point leaves just short of a whole number is that number` | The test at line 164 for a math sequence, which the case's other sequence of the same document checks. | internal |
| 216 | number sequence, from and step | tag spec case | `sequence.parameters: with from and a step or a length, no to` | `from` and `step`: ten values. | internal |
| 235 | number sequence, from and length | tag spec case | `sequence.parameters: with from and a step or a length, no to` | `from` and `length`. | internal |
| 254 | number sequence, to and step | tag spec case | `sequence.parameters: with to and no from, the sequence ends at to` | `to` and `step`: the values end at `to`, counted back as far as from 1 would give (3 to 21 by 3). | internal |
| 273 | number sequence, to and step, adjust for round-off error | principle case | `CHOICES-2.5: a count rounded up ends at to, counted from from or back from to` | `to="1.4" step="0.1"`: a count rounded up, ending at `to` and counted back to 1; the case checks the same with numbers and maths and reads the first and last entries. | internal |
| 301 | math sequence, to and step, adjust for round-off error | principle case | `CHOICES-2.5: a count rounded up ends at to, counted from from or back from to` | The test at line 273 for a math sequence. | internal |
| 329 | number sequence, to and length | tag spec case | `sequence.parameters: with to and no from, the sequence ends at to` | `to` and `length`: the values end at `to`. | internal |
| 348 | number sequence, step and length | tag spec case | `sequence.parameters: with from and a step or a length, no to` | `step` and `length`, from 1. | internal |
| 367 | number sequence, from, to, and step | tag spec case | `sequence.parameters: from, to and step, and a step away from to gives no values` | `from`, `to` and a negative `step`: 9, 7, 5, 3. | internal |
| 393 | number sequence, from, to, and step, adjust for round-off errors | principle case | `CHOICES-2.5: a count rounded up ends at to, counted from from or back from to` | 0.2 to 0.5 by 0.1 has four values, the last 0.5, which the case checks by reference. | internal |
| 423 | math sequence, from, to, and step, adjust for round-off errors | principle case | `CHOICES-2.5: a count rounded up ends at to, counted from from or back from to` | The test at line 393 for a math sequence. | internal |
| 453 | number sequence, from, to, and length | tag spec case | `sequence.parameters: from, to and length give the step` | `from`, `to` and `length` give the step. | internal |
| 479 | number sequence, from, step, and length | tag spec case | `sequence.parameters: with from and a step or a length, no to` | `from`, `step` and `length`. | internal |
| 505 | number sequence, to, step, and length | tag spec case | `sequence.parameters: with to and no from, the sequence ends at to` | `to`, `step` and `length`: the values end at `to`. | internal |
| 531 | letters sequence, lowercase | tag spec case | `sequence.letters: the case comes from from, whatever the case of to` | Letters from `c` to `Q`, five of them: the step comes from `from`, `to` and `length`, and the case from `from`. The case writes `to="O"`, so the step is a whole number of letters; the test's `Q` gives the same five letters on both cores, by a step this spec doesn't pin. | internal |
| 552 | letters sequence, uppercase | tag spec case | `sequence.letters: the case comes from from, whatever the case of to` | Uppercase letters from `Y` down to `f` by 4: the case from `from`, whatever the case of `to`. | internal |
| 573 | letters sequence, multicharacter | tag spec case | `sequence.letters: past z come two letters, counted as a spreadsheet's columns` | Letters from `aZ` by 3: two-letter values counted as a spreadsheet's columns. | internal |
| 593 | letters sequence, stays valid | tag spec case | `sequence.letters: counted back from to, letters never go before a` | Letters counted back from `q` by 3: fewer than `length` values, never before `a`. | internal |
| 615 | letters sequence, no parameters | tag spec case | `sequence.letters: with nothing written, the letters a to j` | `type="letters"` alone: `a` to `j`. | internal |
| 641 | math sequence, calculate step | tag spec case | `sequence.math: the step may be an expression, and is found from from, to and length` | A math sequence from `3x` to `3y` in four values: the step found as an expression. The test compares the values' trees; the case checks what they show. | internal |
| 669 | number sequence, excludes | tag spec case | `sequence.exclude: exclude follows an input`, `sequence.exclude: values in exclude are left out, numbers within round-off` | Values left out, among them one from an input, which follows what is typed: another value, one out of range, a blank, which the first case checks; literals out of range (0), the second. | internal |
| 809 | number sequence, excludes, adjust for round-off errors | tag spec case | `sequence.exclude: values in exclude are left out, numbers within round-off` | `exclude=".3 .6 .7"` leaves out 0.3, 0.6 and 0.7 as counted by 0.1. | internal |
| 839 | letters sequence, excludes | tag spec case | `sequence.exclude: letters are left out without regard to case` | Letters left out from a text input, without regard to case, following what is typed. | internal |
| 990 | math sequence, excludes | tag spec case | `sequence.exclude: maths are left out as maths` | Maths left out as maths, one from an input that follows what is typed. | internal |
| 1154 | math sequence, excludes, adjust for round-off errors | tag spec case | `sequence.exclude: maths are left out as maths` | The test at line 809 for a math sequence, which the case's second sequence checks. | internal |
| 1184 | sequence of decimals rounds on display | tag spec case | `sequence.display: entries are rounded for display only` | Entries counted by 0.1 show as tenths, and their values aren't rounded. The test reads the unrounded value through private state; a reference compares to 1e-9, so the case reads it as 0.3. | internal |
| 1216 | sequence with number operators | tag spec case | `sequence.parameters: a parameter may be an expression, written or through references` | `from` and `to` read `<number>`s holding a `<min>` and a `<max>`. | internal |
| 1245 | initially invalid to | tag spec case | `sequence.invalid: a parameter from an input shows nothing while it is invalid, with an info` | `to` from an input that is blank shows nothing, then a value once the input is a number. The test reads whether the sequence is valid through private state; the case checks the info DIAGNOSTICS-2.2 asks for, which the test doesn't read. | internal |
| 1285 | number sequence, excluding every 3 plus another | tag spec case | `sequence.exclude: exclude takes expressions, lists and other sequences` | `exclude` reads another, hidden sequence and a number. |  |
| 1298 | number sequence, excluding from different sources | tag spec case | `sequence.exclude: exclude takes expressions, lists and other sequences` | `exclude` reads a math list, a number list and a number. The test writes `<mathList>` and `<numberList>`, deprecated; the case writes `<list type>`. |  |
| 1312 | sequences hide dynamically | tag spec case | `sequence.parameters: a parameter and hide read from inputs follow them` | `hide` and `length` read from inputs: the sequence follows both, hidden or shown. |  |
| 1464 | sequence fixed by default | principle case | `INHERITANCE-2.3: an input bound to a sequence's entry snaps back, and follows the entry as the parameters change` | Inputs bound to entries snap back, and follow them as `from` and `step` change; past the end, the input is blank. A binding that can never write is a warning (INTERACTION-1.1, #3178), which the test doesn't read and the case does. |  |
| 1640 | can override fixed property | tag spec case | `sequence.written-entry: a written entry is kept through a reload, and gone when a parameter changes` | With `fixed="$fx"` false, an input bound to an entry writes it, and `fx` true refuses writes again (INHERITANCE-2.3); a written entry is kept until `from` or `step` changes and is then the sequence's again, as decided on #3792, which the case checks with a reload between. The test's toggle of `fixed` from an input is INHERITANCE-2.3's; the cells core takes no write (#3799). |  |
| 1817 | unlinked copies are not fixed | principle case | `COPIES-1.5: a copy of a sequence's entry isn't fixed, takes what is typed, and no longer follows the sequence` | `<number copy="$s[1]"/>` in an input holds the entry's value, takes an entry, and doesn't follow the sequence: a copy of a generated value isn't fixed, as decided on #3792 (#3803 on the cells core). |  |
| 2165 | number sequence, from and to using strings with operators | tag spec case | `sequence.parameters: a parameter may be an expression, written or through references` | `from="2-5" to="3+1"`: parameters written as expressions. | internal |
| 2191 | number sequence, excludes with operators from macros | tag spec case | `sequence.exclude: exclude takes expressions, lists and other sequences` | `exclude="$n1 $n2-$n1 $n2/$n1 $n2+1"`: each expression one value. | internal |
| 2221 | warnings | tag spec case | `sequence.invalid: an invalid literal parameter is an error at the attribute, and is as if not written` | Invalid literal parameters. The test expects an info at the tag for each, and nothing shown; DIAGNOSTICS-2.8 makes each an error at the attribute, and the sequence as if it weren't written, as decided on #3792, which the case checks on both cores, failing on each (#3798). |  |
| 2317 | sequence displays as list by default | tag spec case | `sequence.display: displayWithCommas on a sequence and on its extend` | Commas by default and none with `asList="false"`, which an extend can write either way. The test writes the deprecated `asList` and doesn't read its warning (LISTS-1.1); the case writes `displayWithCommas`, which the JavaScript core doesn't take yet (#2845). |  |
| 2417 | rounding | tag spec case | `sequence.display: display settings act on the entries and pass to a reference to one` | `displayDigits`, `displayDecimals` and `padZeros` on a sequence act on its entries and on a number made from one. | internal |
| 2598 | number sequence, exclude with roundoff error on zero excluded value | tag spec case | `sequence.exclude: values in exclude are left out, numbers within round-off` | `exclude="0"` leaves out the entry counted from -1.8 by 0.6 that floating point leaves near 0. | internal |
| 2628 | a count within floating point of a whole number is that number | principle case | `CHOICES-2.5: a count floating point leaves just short of a whole number is that number`, `CHOICES-2.5: a count not near a whole number is rounded down` | Eight sequences whose count floating point leaves just short of a whole number, or not near one, number and math: the first case checks those rounded up, the second those rounded down. | internal |
| 2685 | a count is rounded up only within the floating point of its parameters, and the values never go past `to` | principle case | `CHOICES-2.5: a count rounded up ends at to, counted from from or back from to` | A count rounded up only within the floating point of its parameters, ending at `to`: the test calls the core's sequence functions (private) and reads `sequenceValues`; the documents' values are what the case checks, by reference, to within 1e-9, so that the last value is exactly `to` isn't checked. | internal |
| 2821 | self-referential exclude is reported as circular | principle case | `NAMES-1.7: a sequence's exclude that reads its own entry is an error at the reference` | `exclude="$a[1]"` on the sequence `a`: a cycle, an error at `$a[1]`. |  |
