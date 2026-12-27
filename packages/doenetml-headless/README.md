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
tamper-proof, and this package does not make it so. What recomputing on a
server does buy is that the server no longer takes the browser's word for the
credit itself.

So, in a result:

- `credit` is the answer's `creditAchievedIfSubmit`, recomputed when the state
  is loaded, from the inputs as the state holds them. It ignores attempt
  limits (an answer whose attempts are used up is still graded) and it is not
  reduced by `creditByAttempt`.
- `stored.creditAchieved` and `stored.numSubmissions` are what the state
  itself says. They are restored exactly as stored, so they are the browser's
  claim, shown beside the recomputed credit for comparison and nothing more.
- `document.credit` is the document's own `creditAchievedIfSubmit`. The
  document weighs its parts itself, by their weights, and a section with
  `sectionWideCheckWork` counts as the one part it is; read this, do not add
  up the answers. A document that weighs nothing (no answers, or every
  weight 0) gets full credit, as it does in `creditAchieved`. A `<problem>`
  or other aggregating section that weighs nothing has full credit of its
  own, but carries no weight in the document, so it adds nothing to
  `document.credit`.

`answers` are the document's scored parts in the order a reader meets them (a
repeat's iteration by iteration, a select's in the order selected): each
`<answer>`, and each component scored as a whole, such as a `<pretzel>`
(`componentType: "pretzel"`, with no `inputs`). A copy of an answer is not
reported beside it, an answer inside an unopened `<solution>` does not exist
yet, and the `<answer>` that gives each of a pretzel's problems' answer is not
among them, since the pretzel turns it into text.

**Snapshot the state at the moment of submission.** `creditAchievedIfSubmit`
reflects the inputs as they were when the state was saved, not as they were
when the student last submitted. A state saved after the student changed an
input grades work they never submitted. The viewer reports a state in the same
update as each submission, marked `onSubmission: true` inside the payload; a
host that stores those reports as the snapshots of its checks, and treats the
other reports as the running state only, grades what was submitted. A graded
result carries `savedState.onSubmission` so a host can tell which it has.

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
// result.document: { credit, stored: { creditAchieved } }
// result.diagnostics, result.variantIndex, result.numVariants, result.savedState
```

`savedState` is the payload the viewer reports to its host, stored as it came,
as an object or as its JSON text: the `state` of `reportScoreAndState` (the
`SPLICE.reportScoreAndState` message's `state`, for the iframe). It carries
`data_format_version`, `cid`, `coreInfo`, `coreState`, `attemptNumber` and
`onSubmission`, among others.

Each grade runs a fresh core: the JavaScript core applies a saved state only
when it is created.

`gradeState` refuses, with a `HeadlessError` whose `code` says why:

| `code`              | when                                                                                      |
| ------------------- | ----------------------------------------------------------------------------------------- |
| `invalidState`      | the state is not such a payload                                                           |
| `dataFormatVersion` | its `data_format_version` is not the one the core reads; the error names both             |
| `documentMismatch`  | it was written for a different document source (its `cid`, a hash of the source, differs) |
| `variantMismatch`   | it was written for a different variant than `variantIndex`                                |
| `attemptMismatch`   | with the `attemptNumber` option, it was written for a different attempt                   |

`data_format_version` marks the format of the saved state. It changes only
when an older state would no longer be read correctly, and states are never
converted between formats, so a state in another format is refused rather
than misapplied. It is not a runtime version: many releases share one format
version, so a match does not mean the same release wrote the state. Whether to
grade each state with the release that wrote it is the host's decision.

Options: `flags` (viewer flags, as `DoenetViewer` takes them; none of them
changes the credit, and `allowLoadState` is not consulted, since the state is
always applied), `attemptNumber` (a state that records no attempt is not
checked), and `coreFactory` (see [Cores](#cores)).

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
- A point whose coordinates come from a fixed point (`<point>$A</point>` or
  `coords="$A"` with `A` fixed) stays where it is, and `setValue` returns
  normally. The document reports nothing for it, and a point is not read
  back, since one that a constraint or attractor keeps in place has taken the
  value.

`submit(core, path)` submits an `<answer>` or a `<pretzel>`, or, for any other
component (a section with `sectionWideCheckWork`, the document), all the
answers under it, as its check-work button does.

## Command line

```bash
doenet-headless check <file> [--variant <n>] [--core cells|javascript] [--json]
doenet-headless grade <file> --variant <n> --state <state.json> [--attempt <n>] [--core cells|javascript] [--json]
```

`--core` picks the core (see [Cores](#cores)): `cells`, the default, or
`javascript`. Human-readable by default, JSON with `--json`. Standard output carries only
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
`capabilities.showReference` false, and its `showReference` rejects. A core
with a clock (`capabilities.clock`) has `advanceTime(ms)`, which lets that much
time pass for the document, so its running animations take the steps due in it;
time passes only then, so an animation stands still in a core whose caller never
calls it. A core that draws a reader's style overrides
(`capabilities.styleOverrides`) takes them when it is made (`styleOverrides`, as
`DoenetViewer` takes them) and has `setStyleOverrides`, which changes or clears
them; they are the host's, not in the state it saves. A
`HeadlessCoreFactory` makes cores and says
which `data_format_version` they read, so a state is checked before a core is
made from it.

The default is the cells core, through the core API
(`createCellsApiHeadlessCoreFactory` in `@doenet/doenetml-worker`,
`src/cells/headless.ts`), over its WASM, which ships in this package beside its
code (`cells_wasm_bg.wasm`, read from disk and instantiated once per process,
when the first core is made; `loadDefaultCoreFactory()` gives that factory). A
host that keeps that file elsewhere names it with the
`DOENET_HEADLESS_CELLS_WASM` environment variable.

The JavaScript core stays available until it is retired:
pass `javascriptCoreFactory` as the `coreFactory` option of
`createHeadlessCore`, `gradeState` or `check`, run the CLI with
`--core javascript`, or set `DOENET_HEADLESS_CORE=javascript` to make it the
default for a whole process. It runs over the resolver WASM that also ships
beside the code (`lib_doenetml_worker_bg.wasm`; elsewhere, named with
`DOENET_HEADLESS_RESOLVER_WASM`). A state is graded by the core that saved
it: the two cores write different `data_format_version`s, and each refuses
the other's. Any other core plugs in by passing its factory as `coreFactory`;
which core is the default is decided in one file, `src/defaultCore.ts`.

The package's tests run on both cores. A test the cells core fails today is
marked with `failsOnCells` (`test/knownFailures.ts`), which names the issue
the difference is listed under (#3163 for most, #3075 for diagnostics); the
JavaScript core passes it.

On the cells core, answers' stable keys are their names where a name reaches one answer
and nothing else; a key through a repeat or a named container is not formed
yet, so such an answer has none. `gradeState` reads the variant of a saved state from
`coreInfo`, where the JavaScript core records it in
`generatedVariantString` and the cells core as `variantIndex`. `setValue` sends the JavaScript core's
actions, which the adapter translates into requests, except a point's
`movePoint` (the adapter takes the renderer's `move`); it refuses a disabled
input or choice by reading what the cells core does not have (an input's
`disabled` property, a `<choice disabled>` drawn disabled in its flat DAST).
On the cells core it sets a text, math, boolean or choice input, and does not
refuse a disabled one.

The JavaScript core computes in English, even for a document that declares
another language with `lang` or that a viewer shows with a non-English
`documentLocale`, where the viewer computes the words the core writes into the
content (a boolean's text, for one) in that language; an answer that compares a
response with such words is graded here against the English ones. It has no
host to fetch external DoenetML from (a `copy="doenet:..."` reference is reported as an error, and
the document is graded without the content it names, where a viewer whose host
fetches it shows that content and its answers), and
runs with the viewer's default flags except that it sends no events (as the
viewer does by default, it keeps no local state and does not auto-submit).
