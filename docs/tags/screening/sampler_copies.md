# Screening: the tests of the copies of a sampler

Where each of the JavaScript core's tests in `sampler_copies.test.ts` went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case under a principle or in a tag
spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate
of another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`sampler_copies.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/sampler_copies.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

The tests are about a `copyWithState`, a `copy` and an `extend` of the three samplers: what each
shows of its source's draws, where the sampler's settings are written after it, and through a reload.
None of it belongs to one tag, so every case is under the principles.

## [`sampler_copies.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/sampler_copies.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 40 | ${tag}: copyWithState shows its source's draws, copy draws its own, and both keep them through a reload | principle case | `COPIES-1.3: a copyWithState of a sampler keeps its draws, beside it and in a section, and a copy's own draws stay too, through a reload` | Three tests, one per sampler: its draws, those of a `copyWithState` beside it and of one in a section, and a copy's own, through a reload. As in the test, whether a copy of the multivariate sampler draws other counts isn't checked, since they can match by chance. | CHOICES-1.1, COPIES-1.3, internal |
| 86 | an extend of a sampler drawing from what is written after it keeps the draws through a reload | principle case | `COPIES-1.3: a copyWithState of a sampler whose count, exclusions, range or number drawn from a group written after it gives, and an extend of one, show its draws, which a reload keeps` | The extend `ae` of the first sampler of the case, whose count of 2 is in a group written after it. | CHOICES-1.1, internal |
| 237 | name | principle case | `COPIES-1.3: a copyWithState of a sampler whose count, exclusions, range or number drawn from a group written after it gives, and an extend of one, show its draws, which a reload keeps`, `COPIES-1.3: a copyWithState of a sampler whose count a conditional written after it gives, in a group or not, shows its draws, which a reload keeps` | Nine tests, named by the loop's variable: a count from a group, from a group in a group, from a conditional and from a conditional in a group, what is excluded, a range, a range for primes, and the number a multivariate sampler draws. A type from a text is an error now, as `type` is written literally (decided by the maintainer (#3250, December 28); `ATTRIBUTES-1.1`). Each case checks what is drawn, and its `copyWithState`, through a reload. The cases write the primes' range as `from` and `to`, the test as `minValue` and `maxValue`. | internal |
| 268 | a copyWithState of a sampler with a fractional numSamples shows its source's draws | principle case | `COPIES-1.3: a copyWithState of a sampler of numbers or of primes whose numSamples is 2.5 shows its three draws` | A `numSamples` of 2.5 draws three numbers or primes, by either rounding: the test rounds up, and `sampleRandomNumbers.num-samples` rounds to the nearest, a half up. The copy shows them. | COPIES-1.3, internal |
| 296 | a copyWithState of a group whose sampler draws from that copy reports the cycle | principle case | `NAMES-1.7: a sampler in a group that takes its count from the same sampler in a copy or a copyWithState of the group is a cycle, an error at the reference, and the rest renders` | The one error, where the test reads only its message. The case takes the count from `numItems`, which is public; `numSamples` isn't. The JavaScript core marks the tag, not the reference (#3886). |  |
