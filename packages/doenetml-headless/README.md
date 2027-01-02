# @doenet/doenetml-headless

Run DoenetML without a browser, in plain Node: grade a saved state of a
document, check a document for problems, and set a document's inputs and
points from a script or a test.

```bash
npm install @doenet/doenetml-headless math-expressions
```

`math-expressions` is a peer dependency, the math engine the core computes
with. Node 20 or later.

## What it is for, and what it is not

**`gradeState` reports the credit the document assigns to a stored state in a
given variant. It is not evidence of what the student did.** The saved state
comes from the student's browser, and everything in it can be changed there:
the input values, the random selections that made the variant, and any other
state the credit depends on. Nothing run in a student's browser can be made
tamper-proof, and this package does not make it so. What it recomputes is the
credit of an answer that could be submitted now; for any other, it reports the
credit the state holds, as `credit` below says.

So, in a result:

- `credit` is the credit the answer would have if it were submitted now, with
  the inputs as the state holds them. It counts `creditByAttempt`, and ignores
  the `maxNumAttempts` flag. **An answer that would not take a submission now
  keeps the credit the state says it has**: one submitted and not changed
  since, one whose attempts are used up (by its own `maxNumAttempts` or, in a
  section with `sectionWideCheckWork`, by the section's), and a disabled one.
  For those, `credit` is `stored.creditAchieved`, the browser's claim, and is
  not checked against the inputs.
- `error`, when an answer has one, says that its `credit` could not be
  computed: it is also `stored.creditAchieved`, unchecked, and
  `document.credit` may be without this answer. It can happen where what the
  document shows hangs on the attempts left. The other answers are graded as
  ever.
- `stored.creditAchieved` and `stored.numSubmissions` are what the state
  itself says. They are restored exactly as stored, so they are the browser's
  claim, shown beside `credit` for comparison and nothing more.
- `document.credit` is the credit the document would have if every answer were
  submitted now, on the same terms. The document weighs its parts itself, by
  their weights, and a section with `sectionWideCheckWork` counts as the one
  part it is; read this, do not add up the answers. A document that weighs
  nothing (no answers, or every weight 0) gets full credit, as it does in
  `creditAchieved`. A `<problem>` or other aggregating section that weighs
  nothing has full credit of its own, but carries no weight in the document, so
  it adds nothing to `document.credit`.

`answers` are the document's scored parts in the order a reader meets them (a
repeat's iteration by iteration, a select's in the order selected): each
`<answer>`, and each component scored as a whole, such as a `<pretzel>`
(`componentType: "pretzel"`, with no `inputs`). A reference to an answer
(`$ans`) is not reported beside it, but the answers in a section or other
container that a reference shows again are, and they count in `document.credit`
too. Each has a stable key only if a path reaches it there: `t.ans` for `$s`
written in `<section name="t">`, and none for `$s` written outside any named
container. An answer inside a `<solution>` is among them, opened or not, and
counts in `document.credit`. The `<answer>` that gives each of a pretzel's
problems' answer is not among them, since the pretzel turns it into text.

**Snapshot the state at the moment of submission.** `credit` reflects the
inputs as they were when the state was saved, not as they were when the student
last submitted. A state saved after the student changed an input grades work
they never submitted. The viewer reports a state in the same update as each
submission, marked `onSubmission: true` inside the payload; a host that stores
those reports as the snapshots of its checks, and treats the other reports as
the running state only, grades what was submitted. In such a snapshot the
answer just submitted has the credit the state says it has. A graded result
carries `savedState.onSubmission` so a host can tell which it has.

**There is no grading from events.** The `response` in a `submitted` event is
what the author chose to show an instructor, and need not determine the
credit. In

```xml
<mathInput name="a" forAnswer="$ans" />
<mathInput name="b" />
<answer name="ans"><award><when>$a = $b</when></award></answer>
```

`b` decides the credit but is not part of the response, so no mapping from
responses back to inputs can be right in general. Grade from the saved state.

## Grading a saved state

```js
import { gradeState } from "@doenet/doenetml-headless";

const result = await gradeState(doenetML, variantIndex, savedState);
// result.answers: [{ stableKey, credit, stored: { creditAchieved, numSubmissions }, inputs, ... }]
//   and `error`, on an answer whose credit could not be computed
// result.document: { credit, stored: { creditAchieved } }
// result.diagnostics, result.variantIndex, result.numVariants, result.savedState
```

`savedState` is the payload the viewer reports to its host, stored as it came,
as an object or as its JSON text: the `state` of `reportScoreAndState` (the
`SPLICE.reportScoreAndState` message's `state`, for the iframe). The viewer
must run the cells core, as this package does: a state the JavaScript core
saved is refused. What `serializeState()` of a core made here returns is graded
too.

Each grade runs a fresh core: a saved state is applied when a core is created.

`gradeState` refuses, with a `HeadlessError` whose `code` says why:

| `code`              | when                                                                                      |
| ------------------- | ----------------------------------------------------------------------------------------- |
| `invalidState`      | the state is not such a payload                                                           |
| `dataFormatVersion` | another core, or another release of the core, wrote it; the error names both              |
| `documentMismatch`  | it was written for a different document source (its `cid`, a hash of the source, differs) |
| `variantMismatch`   | it was written for a different variant than `variantIndex`                                |
| `attemptMismatch`   | with the `attemptNumber` option, it was written for a different attempt                   |

A state is read only by the release of the cells core that wrote it, and is
never converted. A core's release names the commit it was built from, so each
version of this package has its own: grade a state with the version published
with the viewer that reported it. A state with no `cid` is not checked against
the source.

Options: `flags` (viewer flags, as `DoenetViewer` takes them; none of them
changes how the credit is worked out, and `allowLoadState` is not consulted,
since the state is always applied), `attemptNumber` (a state that records no
attempt is not checked), and `coreFactory` (see [Cores](#cores)).

## Checking a document

```js
import { check } from "@doenet/doenetml-headless";

const result = await check(doenetML, { variantIndex: 1 });
// result.diagnostics: every diagnostic, of every type (error, warning, info, accessibility)
// result.answers: [{ stableKey, componentType, position, inputs }]
// result.answersWithoutStableKey, result.numVariants
```

## Stable keys

A component's stable key is a path from the document root that reaches it and
nothing else, each step resolving uniquely from the one before it: the same
condition under which the resolver gives a component a root name. It is
written as a reference without the `$`, such as `ans`, `p1.same` or
`r[2].inRepeat` (the shortest such path is reported).

Having a name is not enough. Two `<answer name="same">` in different
paragraphs have no stable key until each paragraph has a name of its own, and
an answer with no name has none. Inside a saved state components are keyed by
an index that stays the same only while the document does not change, so it
is not a key a file of expected answers can use; `componentIdx` in a result is
that index, for correlating within one run, never to store.

## Setting values

For tests and content checks: give inputs the raw values a student enters,
move points as a student drags them, submit, and read the credit.

```js
import {
    createHeadlessCore,
    setValue,
    submit,
} from "@doenet/doenetml-headless";

const core = await createHeadlessCore({ doenetML, variantIndex: 1 });
try {
    await setValue(core, "x", "2x+1"); // by path
    await setValue(core, { answer: "ans", position: 1 }, "3"); // an answer's own input
    await submit(core, "ans");
    const answers = await core.getAnswers();
    const state = await core.serializeState(); // the state a viewer would report
} finally {
    await core.terminate();
}
```

The target is either a path from the root (`"x"`, `"$r[3].g.mi"`) or an
answer's path and the position of one of the answer's own inputs, numbered
from 1. The second form is the only way to reach an input that cannot be
named, such as the one `<answer name="ans">x</answer>` makes for itself, or an
unnamed `<mathInput/>` written inside the answer. Either way the target needs a
stable key, and an input reached through an answer needs the answer to have
one. A target without one is refused (`noStableKey`), never guessed; a path
that names nothing, an `answer` that names something other than an
`<answer>`, or a position the answer has no input at is refused as `notFound`. A string that is not written as
a path at all (names joined by `.`, literal indices) throws a plain `Error`.

| component         | value                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `<mathInput>`     | the LaTeX typed, a string                                                                                                                                                                                                                                                                                                                                                                                              |
| `<textInput>`     | the text, a string                                                                                                                                                                                                                                                                                                                                                                                                     |
| `<booleanInput>`  | `true` or `false`                                                                                                                                                                                                                                                                                                                                                                                                      |
| `<choiceInput>`   | the positions of the selected choices, numbered from 1 in the order the reader sees them (shuffled, if the choices are), as an array or one number; one position unless it has `selectMultiple`, each at most once, none of a disabled choice; several are selected in increasing position, as checkboxes select them, or, for an `inline` input, in the order given, as its dropdown keeps the order they were picked |
| `<fractionInput>` | `{ numerator, denominator }`, each the LaTeX typed                                                                                                                                                                                                                                                                                                                                                                     |
| `<matrixInput>`   | the LaTeX of every cell, as an array of rows of the matrix's current size                                                                                                                                                                                                                                                                                                                                              |
| `<point>`         | its coordinates, `[x, y]` or `[x, y, z]` as the point has, moved as a drag moves it                                                                                                                                                                                                                                                                                                                                    |

Each value is turned into the actions the component's renderer sends. Any other
type is refused (`unsupportedTarget`), as are a disabled or fixed input, a disabled choice, or a point that
cannot be moved (`targetDisabled`, since it would ignore the value) and a value
of the wrong shape (`invalidValue`). A value the document does not take is
refused as `targetDisabled` too: an input bound to a fixed component
(`<mathInput bindValueTo="$m"/>` with `<math name="m" fixed>`) keeps its value,
and a point that extends one with a fixed location stays where it is. A point
a constraint or attractor moves somewhere else has taken the value, as a drag
does, and so has an input whose value the document changes into something else
(a bound `<math simplify>` simplifying what was typed). A value the target
already has is not refused for coming from a fixed source, since nothing would
change; a target that is itself disabled or fixed is refused all the same.

Two cases are not caught:

- A value the document turns into exactly the value the input already has is
  refused, though it was taken: `x+x` typed into an input showing `2x` and
  bound to a `<math simplify>`, or `2.50` into a `<textInput>` bound to a
  `<number>` that is 2.5. Reading the value back cannot tell this from a fixed
  source.
- A point whose coordinates come from a fixed `<math>` or `<number>`
  (`<point>$m</point>` with `m` fixed, or `x="$n"` with `n` fixed) keeps those
  coordinates, and `setValue` returns normally. A point is not read back, since
  one that a constraint or attractor keeps in place has taken the value.

`submit(core, path)` submits an `<answer>` or a `<pretzel>`, or all the answers
under a section or other container with `sectionWideCheckWork`, as its
check-work button does, or under the document. Any other component is an error.

## Command line

```bash
doenet-headless check <file> [--variant <n>] [--json]
doenet-headless grade <file> --variant <n> --state <state.json> [--attempt <n>] [--json]
```

Human-readable by default, JSON with `--json`. Standard output carries only
that report: anything the core logs while it runs (with `console.log`,
`console.info`, `console.debug` or `console.warn`) goes to standard error, as
do refusals and errors. Exit codes: 0 when the
document has no errors; 1 when it has an error among its diagnostics (the
report is still printed); 2 for a usage or file problem or any other failure;
3 when `grade` refuses the saved state.

## Cores

The package depends only on the `HeadlessCore` interface (in `@doenet/utils`):
create a core from a document, a variant, flags and an optional saved state;
dispatch an action; resolve a path; read a component's children and
properties (public properties only, what an author reads as `$c.name`; any
other name is absent from the result); read the document as its renderers
draw it, as flat DAST (`getFlatDast`, computed only when called; `setValue`
calls it for a `<choiceInput>`, to read which choices are drawn disabled);
read the answers, the document credit and the diagnostics; read how many
variants the document has, their names and the one loaded; serialize the state; optionally load a state into a running core
(`loadState`, when `capabilities.loadState` is true); terminate. A core that
cannot grade says so with `capabilities.grading` false, and its `getAnswers`
and `getDocumentCredit` reject. A core can also say what a reference shows and
is, written where the document doesn't have it (`showReference(ref, at)`),
without changing the document; one that cannot says so with
`capabilities.showReference` false, and its `showReference` rejects. The cells
core shows only the references declared when it is made (the `references`
option). A core with a clock (`capabilities.clock`) has `advanceTime(ms)`, which
lets that much time pass for the document, so its running animations take the steps due in it;
time passes only then, so an animation stands still in a core whose caller never
calls it. A core that draws a reader's style overrides
(`capabilities.styleOverrides`) takes them when it is made (`styleOverrides`, as
`DoenetViewer` takes them) and has `setStyleOverrides`, which changes or clears
them; they are the host's, not in the state it saves. A
`HeadlessCoreFactory` makes cores and says
which `data_format_version` they read, so a state is checked before a core is
made from it.

The core the package runs is the cells core, through the core API
(`createCellsApiHeadlessCoreFactory` in `@doenet/doenetml-worker`,
`src/cells/headless.ts`), over its WASM, which ships in this package beside its
code (`cells_wasm_bg.wasm`, read from disk and instantiated once per process,
when the first core is made; `loadDefaultCoreFactory()` gives that factory). A
host that keeps that file elsewhere names it with the
`DOENET_HEADLESS_CELLS_WASM` environment variable.

Any other core plugs in by passing its factory as the `coreFactory` option of
`createHeadlessCore`, `gradeState` or `check`. A state is graded by the core
that saved it: each core writes its own `data_format_version`, and refuses
another's.

`gradeState` and `check` run a document in English, whatever its `lang`: the
words the core writes (a boolean's text, a problem's label) are the English
ones. `createHeadlessCore` takes the message catalogs of other languages, as
its `localeData` option.

A document's external DoenetML is not fetched: a `copy="doenet:..."` reference
is reported as an error, and the document is graded without the content it
names, where a viewer whose host fetches it shows that content and its answers.
