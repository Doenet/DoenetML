# Screening: the tests of the codes a diagnostic carries

Where each of the JavaScript core's tests in `diagnosticCodes.test.ts`, `selectErrorCodes.test.ts`
and `compositeFailures.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`diagnosticCodes.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/diagnosticCodes.test.ts)
- [`selectErrorCodes.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/selectErrorCodes.test.ts)
- [`compositeFailures.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/compositeFailures.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

The first two files check that a diagnostic is a code with its arguments, so that it can be shown in
another language, and that its English words are those it had before. A case checks what the document
says, where and how seriously, and the words that quote it, not the arguments; a test of those alone
is sorted as the core's internals. Many expect a warning where the specs now have an error
(DIAGNOSTICS-2.1, DIAGNOSTICS-2.7). The last file makes the core's own code fail, to see that the rest
of the document is still there.

## [`diagnosticCodes.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/diagnosticCodes.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 28 | attaches a code to a message with no arguments | tag spec case | `ray.parts: a through point beside an endpoint and a direction is ignored, with a warning` | A `through` beside an `endpoint` and a `direction` is ignored, with a warning. Its code and wording aren't compared. |  |
| 46 | carries the list a message names, not the sentence it built | tag spec case | `lineSegment.overspecified: a slope and a midpoint beside two endpoints are ignored, with a warning at each` | A slope and a length beside two endpoints are ignored, with a warning at each, where the test expects one info at the segment that names both. |  |
| 69 | agrees the verb with a one-attribute list | tag spec case | `lineSegment.overspecified: slope and length beside an endpoint and a midpoint, and midpointOffset with no midpoint, are ignored, with a warning at each` | A slope beside an endpoint and a midpoint is ignored, with a warning at it. |  |
| 87 | attaches a code to the midpointOffset notice | tag spec case | `lineSegment.overspecified: slope and length beside an endpoint and a midpoint, and midpointOffset with no midpoint, are ignored, with a warning at each` | A `midpointOffset` with no midpoint is ignored, with a warning at it. |  |
| 104 | carries interpolated values as data | tag spec case | `line.not-a-line: an equation attribute that isn't linear, or that holds for no point or for every point, is an error at it` | An equation that isn't linear is an error at it, where the test expects a warning at the line. |  |
| 123 | lets the main thread re-render the record in another language | JavaScript internals |  | It shows a record's message in another language from its code and arguments. |  |
| 142 | leaves a diagnostic that has not migrated untouched | JavaScript internals |  | It gives the function that translates a record one with no code. |  |
| 161 | gives every warning either a registered code or an English message | principle case | `NAMES-1.3: a reference to an entry with an index past it, on a tag, is an error` | An index into a property that has no entries is reported: the case. That each code is in the registry is the core's internals. |  |
| 189 | emits only codes the registry defines | JavaScript internals |  | It checks each code against the registry. What the document's ray and segment report are in the rows above. |  |
| 217 | names the reference an index cannot be applied to | principle case | `NAMES-1.3: a reference to an entry with an index past it, on a tag, is an error` | An index into a property that has no entries, on a tag, is an error at the reference, where the test expects a warning at the tag. |  |
| 245 | names the reference when the array can make no name for the index | principle case | `NAMES-1.3: a reference to an entry with an index past it, on a tag, is an error` | So is an index into one coordinate of a vertex. |  |
| 264 | names the reference an index cannot be applied to in a target attribute | principle case | `DIAGNOSTICS-2.7: a target with an index into what has no entries, a missing property with indices, in an updateValue, an extend of one and an animation, is an error at each reference written, and a click changes nothing` | The same in an `<updateValue>`'s target is an error at load, where the test expects two warnings once it is clicked. |  |
| 304 | writes each index of a property no target has | principle case | `DIAGNOSTICS-2.7: a target with an index into what has no entries, a missing property with indices, in an updateValue, an extend of one and an animation, is an error at each reference written, and a click changes nothing` | A target with indices after a property no point has is an error at load that names the property. |  |
| 333 | names the reference an index cannot be applied to in an animation target | principle case | `DIAGNOSTICS-2.7: a target with an index into what has no entries, a missing property with indices, in an updateValue, an extend of one and an animation, is an error at each reference written, and a click changes nothing` | The same in an `<animateFromSequence>`'s target. |  |
| 358 | names the reference in the target of a copied updateValue | principle case | `DIAGNOSTICS-2.7: a target with an index into what has no entries, a missing property with indices, in an updateValue, an extend of one and an animation, is an error at each reference written, and a click changes nothing` | An extend of the `<updateValue>` adds no diagnostic, where the test expects two at the extend once it is clicked. |  |
| 386 | names the target a missing action was asked of | principle case | `LISTS-2.6: a callAction on an entry runs the action of the entry's tag, named in any letter case, and one the tag doesn't have is an error at load` | An action the target's tag doesn't have is an error at `actionName` at load, where the test expects a warning at the `<callAction>` once it is clicked. |  |
| 417 | codes a circular dependency a composite reports | principle case | `NAMES-1.7: a reference in an iteration to an iteration an input picks, which may be its own, is an error at the reference, and the rest renders` | A reference in an iteration that may name its own is an error at the reference, and the rest renders. |  |
| 437 | codes children that did not match, across the pass that raises them | principle case | `DIAGNOSTICS-2.1: a graph written in a point is a warning at it, and what is around the point shows` | A graph in a point is a warning at the graph. |  |
| 454 | codes a reference resolved too late for the first pass | principle case | `DIAGNOSTICS-2.7: an index after a conditional that never shows its one paragraph is an error at the reference` | An index after a conditional whose one paragraph is never shown is an error at the reference, where the test expects a warning. |  |
| 492 | codes the resolution failure raised after every candidate origin fails | principle case | `DIAGNOSTICS-2.7: a name that two components in an iteration have is an error at the reference that names it through the iteration, on a tag too` | A name two components of an iteration have is an error at the reference, where the test expects a warning at the tag. |  |
| 515 | codes an attribute value that fell back to its default | tag spec case | `math.format: a format it doesn't take is an error at it, on an extend too, and the content is read as text; an extend of that math reports nothing more` | A `format` a math doesn't take is an error at it, where the test expects an info. |  |
| 538 | codes an attribute value that was dropped for want of a default | tag spec case | `chart.type: a type that names no chart is one error, at the attribute, and the chart keeps its data` | A `type` that names no chart is an error at it, where the test expects an info. |  |
| 565 | keeps a parser warning's code across the flattening | principle case | `DIAGNOSTICS-2.8: an attribute written under the name it had before is read, with a deprecation warning at it that says the new name` | `sortResults` is read as `sort`, with a deprecation warning. |  |
| 589 | keeps a parser error's code across the flattening | principle case | `DIAGNOSTICS-2.5: a paragraph or a math with no closing tag is one error, at its opening tag, and what is around it shows` | A `<p>` with no closing tag is an error at it that quotes it. |  |

## [`selectErrorCodes.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/selectErrorCodes.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 138 | renders each code to the English sentence it replaced | JavaScript internals |  | It checks the English words of each code. |  |
| 145 | groups a count of four figures, which the concatenation did not | JavaScript internals |  | It checks how a count of four digits is written in a message. |  |
| 160 | writes that English onto the state variable beside the code | JavaScript internals |  | It checks a state variable that holds an error's code and words. | internal |
| 176 | has nothing to carry when nothing went wrong | JavaScript internals |  | It checks the same state variable where nothing is wrong. |  |
| 193 | reaches the box a `<select>` becomes | tag spec case | `select.picks: more picks than options, inside a graph, is an error at the select, with no info` | More picks than options is an error at the `<select>`; the code and the arguments the test reads are the core's. | internal |
| 209 | reaches the box a `<selectFromSequence>` becomes | principle case | `DIAGNOSTICS-1.1: a selection that can never select is an error in every variant` | More numbers than the sequence has is an error at the `<selectFromSequence>`; the code and the arguments the test reads are the core's. | internal |
| 225 | reaches the box a `<selectPrimeNumbers>` becomes | tag spec case | `selectPrimeNumbers.primes: a range with too few primes is an error at load` | More primes than the range has is an error at the `<selectPrimeNumbers>`; the code and the arguments the test reads are the core's. | internal |
| 242 | keeps the coprime pair as two situations rather than one | tag spec case | `selectFromSequence.coprime: coprime numbers that can't be drawn are an error at load, from what is written or what exclude leaves` | Coprime numbers that can't be drawn, from the sequence or from what `exclude` leaves, are an error at the tag; which of two codes it has is the core's. | internal |

## [`compositeFailures.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/compositeFailures.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 103 | reports a failure registering replacements while building | JavaScript internals |  | It makes the core's own code fail as a repeat is built. | internal |
| 149 | control: the same document builds with nothing injected | tag spec case | `repeat.literal-per-iteration: a literal written in an iteration past a shrink comes back as it was, through a reload` | The same document with nothing failing: a repeat shows its iterations. |  |
| 170 | reports a failure registering replacements while updating | JavaScript internals |  | It makes the core's own code fail as a repeat gains iterations. | internal |
| 214 | control: the same update with nothing injected | tag spec case | `repeat.literal-per-iteration: a literal written in an iteration past a shrink comes back as it was, through a reload` | The same with nothing failing: a repeat gains iterations as its count grows. |  |
| 244 | reports a failure adjusting which replacements are withheld | JavaScript internals |  | It makes the core's own code fail as a repeat loses iterations. | internal |
| 311 | reports a failure registering a shadow's replacements | JavaScript internals |  | It makes the core's own code fail as an extend of a conditional switches. | internal |
| 367 | control: the same shadowed update with nothing injected | tag spec case | `conditionalContent.extend: an extend, and an extend of it, show the case their source shows, and reach its names` | The same with nothing failing: a conditional and its extend switch together. |  |
| 390 | control: the same withholding with nothing injected | tag spec case | `repeat.literal-per-iteration: a literal written in an iteration past a shrink comes back as it was, through a reload` | The same with nothing failing: a repeat loses iterations as its count shrinks. |  |
