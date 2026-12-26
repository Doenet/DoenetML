# Screening: the tests of a bare reference and the extend written out

Where each of the JavaScript core's tests in `extend_parity.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle or
in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`extend_parity.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/extend_parity.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

The tests are about REFERENCES-1.2 and REFERENCES-2.1: `$x` and `<T extend="$x"/>` are made the same
way, so they agree everywhere. Beside what is shown, they read the types of the components the core
makes and the marks on a response, which are its own; the cases read what the document shows.

## [`extend_parity.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/extend_parity.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 53 | are made and shown the same way | principle case | `REFERENCES-2.1: in a paragraph, fixed or not, the two forms of a reference to each kind of value and to a property agree, before and after the source is hidden`, `REFERENCES-2.1: in a text, the two forms of a reference to each kind of value and to a property agree, before and after the source is hidden`, `REFERENCES-2.1: in a math, the two forms of a reference to each kind of value and to a property agree, before and after the source is hidden` | Each of the seven references in the four containers, before and after the source is hidden, which hides both forms or neither. The components made are internals. | REFERENCES-2.1, REFERENCES-1.2, internal |
| 126 | an extend that changes the type, or adds anything, stays a component | principle case | `REFERENCES-1.9: a math inside the extend of a math is an error, and an extend that changes the type or a setting, a copy and both forms of a reference show the value`, `REFERENCES-1.1: a math made from a math with a name, from an entry of a collect and from the entry's value has the value, and a point made from a point in a graph is a point` | The math written inside an extend of a math, an error (REFERENCES-1.9). The rest is which component each form makes, an internal; the cases show the value of each, and the two points a graph draws. | internal |
| 183 | are the same in an answer that records the references in its awards | principle case | `REFERENCES-2.1: in an answer with no input, a reference in a condition and the extend written out are the same responses, and one marked as the response is the only one`, `TYPES-2.2: a math response and a text response, each reached by name with its own type` | The responses, their number and the credit of each answer. A math and a text response keep their types; the types the core records for the responses written as extends, which no name reaches, the marks and the components made are internals. | internal |
