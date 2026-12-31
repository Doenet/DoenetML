# Screening: the `<slider>` tests

Where each of the JavaScript core's `<slider>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`slider.md`](../slider.md), or under a principle; a principle or a tag statement with no case yet; the
JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks several
things is sorted by the part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`slider.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/slider.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Most of these tests also read a slider's `index`, `firstItem` and `lastItem`, which the JavaScript core
sends its renderer: where the handle is, and the slider's first and last values, from which the renderer
places its tick labels (which `renders` doesn't describe). What they say of a slider is its value, its
first and its last one, which the cases read (the value, and where the slider stops when moved past
its ends), so the tests are sorted by it.

## [`slider.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/slider.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 28 | two number slider | tag spec case | `slider.items: numbers written in a slider are its values, in order, and it moves to the nearest` | Two numbers as children, moved below, between and above them. The case has three, out of order. | internal |
| 118 | no arguments, default to number slider from 0 to 10 | tag spec case | `slider.value: a slider goes from 0 to 10 by 1 unless written, starts at its first value, and moves to the nearest value`, `slider.bound: an input bound to a slider, or an action, moves it to the nearest value`, `PROPERTIES-1.1: a from/to/step slider's items are the values it steps through` | The default range and step, moved inside and outside the range, and by an input bound to it: values typed between steps (2.5 to 3), below the range (-103.9 to 0) and not a number (taken back), the last case's steps; a reference to the slider follows it. The test also expects `items` empty for a slider given by `from`, `to` and `step`, which PROPERTIES-1.1 reverses on purpose (#2581): its items are the values it steps through. | internal |
| 297 | step 0.1 | tag spec case | `slider.value: a slider with its own range and step, which ends at its last whole step` | A step of 0.1, moved to the nearest tenth. The test also expects `items` empty for a slider given by `from`, `to` and `step`, which PROPERTIES-1.1 reverses on purpose (#2581): its items are the values it steps through. | internal |
| 364 | from 100 to 200 | tag spec case | `slider.value: a slider with its own range and step, which ends at its last whole step` | A range of 100 to 200. The test also expects `items` empty for a slider given by `from`, `to` and `step`, which PROPERTIES-1.1 reverses on purpose (#2581): its items are the values it steps through. | internal |
| 431 | initial value | tag spec case | `slider.initial-value: an initial value is where the slider starts, at the nearest value it takes` | An `initialValue` of 7, then moved. The test also expects `items` empty for a slider given by `from`, `to` and `step`, which PROPERTIES-1.1 reverses on purpose (#2581): its items are the values it steps through. | internal |
| 484 | bind value to | tag spec case | `slider.bound: a bound slider shows the nearest value it takes, and writes it only when moved`, `slider.bound: a slider bound to a value that isn't a number, or is blank, sits at from until it is one`, `slider.bound: a value typed in the input a slider is bound to stays as typed, and one entered in an input bound to the slider reaches both`, `slider.bound: an input bound to a slider, or an action, moves it to the nearest value`, `PROPERTIES-1.1: a from/to/step slider's items are the values it steps through` | A slider bound to a math input, blank at first, with another input bound to the slider: values entered between steps, outside the range, and not a number, in either input, and the slider moved (the third case's steps, with a value that isn't a number typed in each input, and the second's, where `$s` is the first value while the bound one isn't a number). The test also expects `items` empty for a slider given by `from`, `to` and `step`, which PROPERTIES-1.1 reverses on purpose (#2581): its items are the values it steps through. | internal |
| 687 | label with math | tag spec case | `slider.drawn: a slider is labeled by its label, or by its name` | A label with an `<m>`. |  |
| 703 | label is name | tag spec case | `slider.drawn: a slider is labeled by its label, or by its name` | `labelIsName` on `mySlider`. The test expects `my slider`; INHERITANCE-1.9 keeps the name's letter case on purpose (#3621), `my Slider`, which the JavaScript core fails (#3636). |  |
| 721 | text slider displays each text value whole | tag spec case | `slider.items: a slider of texts takes the texts written in it, in order` | A slider of three texts, moved to each; the value shown beside it is the text, one with a space whole. | internal |
| 776 | the items of a slider are a list | principle case | `PROPERTIES-1.1: a slider's items are a list, which an index reads`, `slider.items: numbers written in a slider are its values, in order, and it moves to the nearest`, `slider.items: a slider of texts takes the texts written in it, in order`, `slider.items: lists made from a slider's items`, `PROPERTIES-1.1: a from/to/step slider's items are the values it steps through` | `$s.items` is a list, of numbers or of texts, its numbers in order, and so is a list extending it. The test expects none for a slider given `from`, `to` and `step`, which PROPERTIES-1.1 says are the values it steps through (#2581). The test extends the items in a `<numberList>` and a `<textList>`, which are deprecated (a warning) in favor of `<list>`, which takes its type from the list it extends: the case's. | TYPES-2.1, internal |
