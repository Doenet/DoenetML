# Testing the principles

This document covers how the suite is organized today, how coupled it is to the current core,
and how to organize, tag and encode the principles. The goals are that a new core can be judged
principle by principle, and that new components are held to the same rules automatically.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/`.

## 1. What exists today

### Inventory

| Suite | Size | Character |
|---|---|---|
| JS worker Vitest (`T/`) | 14,981 tests in 350 files (December 10, 2026, before #2858 added about 11; 4,985 in 233 when this was first written) | the parity oracle. 4,332 tests carry a principle tag and 6,917 the `internal` tag (§2.2, as of #2861) |
| `T/tagSpecific/` | 5,010 tests in 177 files | one file per tag; mixes behavior, math correctness and rendering |
| `T/prefigure/` | 518 | PreFigure output, i.e. rendering |
| `T/copying/` | 1,544 | references, extend and copy. Most of the principle-stating files live here |
| `T/diagnostics/` | 1,804 | errors, warnings, circularity |
| `T/utils/` | 182 | persistence, renderer update lanes, internal helpers |
| `T/answerValidation/` | 163 | grading semantics |
| `T/conformance/` | 3,235 | the collection conformance matrix (#2712): every source of several things × every behavior |
| `T/docsExamples/` | 1,879 | the documentation's examples, loaded |
| `T/baseComponent/` | 86 | propagation, style overrides, commas, and tests of core internals |
| Rust core | 300 `#[test]` | about 52 name-resolution tests are author-observable, because the JS core uses this resolver; the rest are internal |
| Parser | 197 | `macro-parse` and `normalize-dast` pin author syntax and are core-independent |
| Cypress | 794 tests in 118 specs | almost all rendering and UI; `DocViewer/saveLoadState.cy.js` is the end-to-end reload test |
| Docs examples | about 1,840 ```` ```doenet ```` fences | **none is executed as a test** |

A rough classification of the JS worker suite:

| Class | Tests | Share |
|---|--:|--:|
| (a) author-observable behavior of constructions | ~2,400 | 48% |
| (b) rendering and UI output | ~830 | 17% |
| (c) core internals | ~150 | 3% |
| (d) diagnostics | ~450 | 9% |
| (e) math and feature correctness | ~1,150 | 23% |

The principles in this directory live almost entirely in class (a). Class (e), for example "a
function's derivative is right", is correctness that any core must reproduce, but it is not about
how constructions behave.

### Coupling to the current core

- **Reading state evaluates everything.** Tests read state through
  `core.returnAllStateVariables(false, true)`, which evaluates every state variable of every
  component. It also exposes `activeChildren` and `replacements`. There are 4,927 call sites, and
  35,661 calls to `resolvePathToNodeIdx`.
- **Tests read internal names.** 91 of the 281 state-variable names that tests read are not
  public properties in the schema. That is 954 reads in 66 files; `isNumericOperator` alone has
  324.
- **The cells core's parity run** (PR #2281, `CELLS_CORE_PARITY.md`) passes 563 of 5,302 tests.
  About 1,200 to 1,250 tests (≈23%) fail purely because of coupling. About 750 to 800 of those come
  from three helpers:
  - `getDiagnosticsByType`, which reads `core.core.diagnostics`;
  - `withListEntriesAsComponents` and `rendered-commas`, which read
    `core.core.rendererInstructionBuilder`.

  Two public APIs on the core would turn those into behavioral tests: `diagnostics()`, and a
  normalized rendered-tree query.
- **The parity report was grouped by gap** (missing prop, missing action, …), not by principle, so
  it could not answer "does the new core satisfy every Tier 1 principle?". It now has a table by
  principle and tier as well (§2.2).
- **Cypress tests select by component index.** Most build `#_id_<index>` from an index they
  look up during the test. That is fine within one load, but not across a reload (the Tier 3 note in
  [saving.md](saving.md)); PR
  #2364 fixes the one active test that carried indices across `cy.reload()`. Nine selectors
  are hard-coded instead, in `tagSpecific/repeat.cy.js` and `baseComponent/renderCommas.cy.js`.
  All nine are `#_id_0`, the document itself, so they only assume that the document gets index
  0. That is low risk, but it is still an allocation assumption. A core that numbers components
  differently would break them, and looking the document up like any other component would
  remove it.

### Tests that already state a principle
These are the seed of the principles layer. Each has a header comment stating a rule, a table
over forms, or both:
- `T/copying/extend_parity.test.ts`: references × containers, bare against extend.
- `T/copying/context_attributes.test.ts`: 23 reference forms × 5 containers × 3 settings. This is
  the most systematic file in the suite.
- `T/copying/copy_of_extend.test.ts`, `list_extend_attributes.test.ts`,
  `unlinked_copy_reload.test.ts`.
- `T/tagSpecific/compositesInTypedContainers.test.ts`, `conditionalcontent_case_state.test.ts`, and
  the `listcomponent*.test.ts` files.
- `T/baseComponent/compositeCommas.test.tsx`.
- **`T/tagSpecific/rectangle-characterization.test.ts`**, the best model. It has numbered
  invariants I1–I3, each tested in every mode, with the id in the test name, and a header saying
  that a failure "is a signal to investigate … not to rewrite the expectation".

There is **no** test that enumerates components from the schema. Coverage across components is
therefore uneven:
- `fixed` is untested on 7 of 14 graphical shapes;
- `fixLocation` is untested on every shape except point;
- `bindValueTo` has 44 test files for mathInput and none for subsetOfRealsInput;
- reload has no test for fractionInput.

## 2. A principles layer

### 2.1 Layout
```
packages/doenetml-worker-javascript/src/test/principles/
  registry.ts                 # id → { tier, family, doc, statement }, read from the docs' headings
  api.ts                      # the black-box API (§2.4)
  NAMES.names.test.ts         # one file per family; each it() carries its ids
  REFERENCES.extend.test.ts
  COPIES.copy.test.ts
  …                           # one for each of the 18 families
  generated/                  # schema-driven sweeps (§2.3)
    fixtures.ts               # a minimal instance and a mutation for each component
    exemptions.ts             # a reason for each component that is exempted from a sweep
    every-component.extend-copy.test.ts
    every-graphical.fixed.test.ts
    every-input.bindValueTo.test.ts
    every-interactive.reload.test.ts
    fixture-coverage.test.ts  # fails when a schema component has no fixture and no exemption
```

Use one file per family, not one per id. Families share fixtures, and one file per id would mean
hundreds of tiny files.

`registry.ts` reads the principles from the headings of these documents, `### FAMILY-t.n:
statement`, so the documents are the one source.

### 2.2 Tagging with native Vitest tags
The repository has Vitest 4.1, which supports native tags. In `vite.config.ts`, register every
principle id, plus `tier1`, `tier2`, `tier3`, `internal`, `rendering` and `math`. Strict tags,
which are the default, then turn a typo or an unregistered id into an error.

```ts
it("a copy of an extend pastes what the extend names", { tags: principle("COPIES-2.1") }, async () => { … });
// principle("COPIES-2.1") returns ["COPIES-2.1", "tier2"], reading the tier from registry.ts
```

- **Tag existing tests in place.** Do not move the files. `copy_of_extend.test.ts` simply gains
  `{ tags: principle("COPIES-2.1") }`.
- **Run by principle or tier.** `vitest --tags-filter tier1` or `--tags-filter COPIES-2.1`. Tag statements (`point.coordinates`) have no tier, so a tier selects only tests that name a principle; `--tags-filter 'point.*'` selects a tag's.
- **Replace the core-specific skips.** Tag census and internal-structure tests `internal`. The
  `describe.skipIf(DOENET_TEST_CORE === "rust")` blocks then become `--tags-filter '!internal'` for
  any alternative core.
- **Seed the `internal` tag mechanically.** It applies to the 40 files that touch `core.core`, the
  66 that read state variables that are not public, and the four files that already use `skipIf`.
- **Keep `@groupN`.** It is only for CI sharding, and is independent of these tags.
- **Group parity reports by principle.** Have `scripts/cells-parity.mjs` (PR #2281) and
  `packages/rust-parity` print a first table "by principle and tier": passed/total for each id,
  and what blocks it. The goal becomes "100% of tier1, ≥ X% of tier2". Untagged tests are shown as
  "unclassified".
- **Mark deliberate changes.** Tests of behavior that was deliberately changed from what the
  JavaScript core did before (ADR 0009 bans, for example) get the `changed` tag, so that an older
  core's failures count as expected rather than as gaps. The principle the test is tagged with
  states the behavior now.

**Done: the registry, the tags and `principle()`** (#2812 part 1; ids renamed in December 2026).
In `T/principles/`:
- `registry.ts` has an entry for each principle heading in this directory, `### FAMILY-t.n:
  statement`, read when it loads (`docHeadings.ts`): its tier `t`, its family, file and
  statement. A Tier 3 note has no id and no entry.
- `principle()` with several ids gives every id and the lowest tier among them. A test of a Tier 3
  note is tagged `"tier3"` alone.
- The worker's `vite.config.ts` registers a tag for every id, `tier1` to `tier3`, `internal`,
  `rendering`, `math` and `changed`.
- `registry.test.ts` fails when an id appears twice, when a heading starts like an id but isn't
  one, when a family's ids of a tier aren't numbered 1, 2, 3, … in one file, and when a
  `principle()` call in a test file names an id the docs don't have. It prints, without failing,
  how many `principle()` calls name each id: the ids with none are the gaps.
- The renaming (December 2026) replaced the old ids (`VAL-7`, `SEL-5`, …) everywhere in the
  repository: the tests' tags and names, comments in the code, and pending changesets. A
  principle that named two tiers ("Tier 1 to read, Tier 2 to write") became two principles, one
  per tier, so the old `principle("VAL-7", "write")` is `principle("ATTRIBUTES-2.2")`; a part that
  was Tier 3 (how a cycle is reported) became a Tier 3 note, and its tests are tagged `"tier3"`.
  The `changed:D…` tags became `changed`.
- `T/tagSpecific/sectionWeight.test.ts` is the worked example. [`AGENTS.md`](../../AGENTS.md)
  says how to tag a new test.

**Done: the existing tests tagged, `internal`, and the reports** (#2812 part 2):
- The files whose tests named a principle id in a test name, a `describe` name or a doc comment
  are tagged (counted on December 10, 2026, before #2858's merge): 144 files carry a
  `principle()` tag, 4,332 tests in all (2,634 Tier 1, 1,688 Tier 2, 10 Tier 3), naming 74 of the 121 principles of the time. Each test was read and tagged with what it
  checks, which is not always the id its name mentions; a mention in passing was left untagged.
  Untagged tests are the remaining files, to be tagged by family in later small PRs.
- `internal` was first seeded by a textual rule: a test whose text, or the text of a helper it
  calls, reads `core.core`, `componentInfoObjects`, an entry's `activeChildren`, `replacements`
  or `sharedParameters`, or a `stateValues` name that no component lists as a public property in
  the schema. 6,761 tests were `internal` that way, 3,235 of them the conformance matrix's. A
  textual rule is approximate: it missed 276 tests that read a private state variable by a string
  name or through a variable, and tagged tests that never reach the private read in a helper's
  text.
- The conformance matrix's rows carry the principles their comments name (`ROW_PRINCIPLES`);
  rows that name only decisions are untagged.
- `packages/rust-parity`'s dashboard has a first table "by principle and tier", for the Rust core
  and (from `npm run parity:js-tests`) the JavaScript core: for each id, the tests that hold, the known gaps (`it.fails`), the failures by kind, the same without
  `internal`, and the untagged tests as "unclassified". On the JavaScript core every tagged test
  holds but the matrix's 295 known gaps, all Tier 1.

**Done: `internal` from an instrumented run** (#2861). The tag is now decided by what a test does
when it runs, as [`AGENTS.md`](../../AGENTS.md) ("Tagging tests by principle") states:
- `npm run trace:internal -w @doenet/doenetml-worker-javascript` runs the suite with each test's
  core wrapped (`T/utils/trace-internal-reads.ts`, off unless `DOENET_TRACE_INTERNAL` names a
  directory) and records, per test, each read of a `stateValues` name the schema doesn't list as
  a property; of an entry's `activeChildren`, `replacements` or `sharedParameters`; each read or
  write of `core.core`, other than its `diagnostics` and `saveImmediately`; each call of
  `takeErrorsReportedAfterLoad`; and each use of `rustCore`, the JavaScript core's resolver. Reads by the action helpers of `T/utils/actions.ts` don't count.
  `scripts/trace-internal-report.ts` compares the run with the tags.
- What the run can't see is tagged by hand: a test that calls a module of the JavaScript core
  instead of loading a document (`T/utils/validCombinations.test.ts`,
  `T/diagnostics/errorsAfterLoad.test.ts`, which unit-tests `DiagnosticsManager`), a test that
  spies on a core's internals, the matrix, whose `beforeAll` reads its cells through
  `core.core.components`, and the `describe.skipIf(DOENET_TEST_CORE === "rust")` blocks.
- Applied on December 10, 2026, counting the tests the suite runs: 6,750 were `internal`, 6,917
  are (before #3067 added `T/tagSpecific/matching.test.ts`, traced on its own: 19 of its 25 tests
  are `internal`). 277 tests that read private state gained the tag (the 276 the textual rule was known to
  miss, and one that reads the resolver), and 230 gained it by hand: unit tests of JavaScript modules and tests that spy on the
  core's internals. 340 lost it: they call a
  helper whose text reads private state in a branch they never reach, or use a JavaScript helper
  only to compute what they expect. A re-run finds no test whose tag disagrees with what it
  reads.

### 2.3 Schema-driven sweeps
`packages/static-assets/src/generated/doenet-schema.json` lists all 269 elements, with their
attributes, public properties and abstract ancestors (`_graphical`, `_input`, `_composite`). CI
already keeps it fresh. Sweeps over it make cross-cutting principles hold for every component,
including components added later:

1. **Every component: extend and copy (REFERENCES-1.2 to REFERENCES-1.6, COPIES-1.1, COPIES-1.4).** For each fixture, write
   `<T name="a" …/>`, `<T extend="$a" name="b"/>` and `<T copy="$a" name="c"/>`, together with the
   source pasted literally. Then:
   - every public property agrees at load and after the fixture's mutation, linked for the extend
     and independent for the copy;
   - the same holds three levels deep;
   - the bare `$a` agrees with the unadorned extend.
2. **Every `_graphical` component, `fixed` and `fixLocation` (INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.5, INHERITANCE-1.6):**
   - a drag is refused when fixed;
   - a `<graph fixed>` and a `<group fixed>` pass it down, and `fixed="false"` on the item wins;
   - a reference to it is fixed;
   - with `draggable="false"`, a drag is refused but a bound input still moves it.
3. **Every input with `bindValueTo` (INTERACTION-1.1):**
   - binding to a compatible `<math>`, `<number>`, `<text>` or `<boolean>` writes through, and
     the reverse direction updates the input;
   - a fixed target refuses the write and the input snaps back.
4. **Every interactive property (SAVING-2.1).** Interact, save, then reload with `initialState`; every
   public property equals what it was before. ADR 0016 and 0017 already propose declaring
   interactive props per component. Putting that flag in the schema makes this sweep exact.
5. **Every component: diagnostics depend only on the source** (if ADR 0013 is adopted).
6. **Every single-use child (REFERENCES-1.7).** For each component with a `<label>`, `<title>`,
   `<caption>` or `<shortDescription>` child group:
   - writing two of them uses the last, with an info at the first;
   - adding one inside an `extend` or `copy` replaces the source's.
7. **Every list: a hidden entry (LISTS-1.5; done in #2368 as `listEntryHide.test.ts`).** For each list type (the authored value lists,
   `pointList`, `vectorList`, `sequence`, `sort`, `shuffle`, `collect`, `group asList`), write
   the first entry's source with `hide` and check, under one rule:
   - whether it is drawn and included in text;
   - `$l[1].hide` and `$l[1].hidden`;
   - whether `$l[1]` placed elsewhere is hidden;
   - that indices and values still count it.
8. **Every inherited attribute: one grid.** Run `context_attributes.test.ts`'s 23-form grid for
   `hide`, `disabled` and `styleNumber` too. That makes INHERITANCE-1.6 and INHERITANCE-2.4 explicit.

Each sweep starts out failing for many components. That is intended: each failure is a fixture to
write, an exemption with a reason, or an inconsistency to record as a
known violation of its principle, with an issue. The fixture-coverage lint test is what makes "a new component is
tested against the principles" enforceable.

### 2.4 A black-box test API
Principle tests should use only an API that any core can implement:

```ts
const doc = await load(doenetML, { variant, initialState, locale });
doc.value("P.x");                  // a public property, by author path
doc.text("p1");                    // what the reader sees, as text
doc.exists("r[3].q");              // name resolution
await doc.act("P", "move", { x: 3, y: 4 });
await doc.type("mi", "x+1");  await doc.submit("ans");
doc.diagnostics();                 // [{ level, code, path }]
const saved = await doc.save();    // then load(doenetML, { initialState: saved })
doc.rendered("g");                 // optional: a normalized render tree, for (b)-class tests
```

It has no component indices, no `stateValues`, no `activeChildren`, and no component types other
than ones an author writes. Every read is fresh, so tests cannot read a stale snapshot. Implement
it three times: over the JS `PublicDoenetMLCore`, over `test-core-rust.ts`, and over the cells
adapter. An ESLint `no-restricted-imports` rule scoped to `src/test/principles/**` keeps the
layer free of `test-core.ts` and `core.core`.

A first form of it exists: the `HeadlessCore` interface of `@doenet/utils`, which the JavaScript
core and the cells core both implement, and through which one runner runs the principle cases on
both ([README.md, Cases](README.md#cases)). It still names a component by its index, which a test
gets from the core (`resolvePath`, `getChildren`), never writes itself; `readProperties` reads public properties only, and `getFlatDast`
gives what the renderers draw.

Do not port all 5,000 tests. In order:
1. Rewrite the three helpers on top of public APIs.
2. Tag the files listed in §1.
3. Write the principle tests through `api.ts`, beginning with the "critical tests" listed at the
   end of each document in this directory and with the coverage gaps listed there.

### 2.5 Marking Tier 3 tests
Every document here ends with a Tier 3 list. Tag those tests `tier3`, with a short reason, rather
than deleting them. They keep guarding main until a new core replaces it, and the parity report
does not count them. The common shapes are:
- census and "which internal component was built" assertions;
- saved-state key formats;
- reuse-versus-rebuild heuristics;
- evaluation-order artifacts;
- unit tests of internal helpers;
- tests that state their own behavior is undesired, such as #246.

### 2.6 Principle cases, run on both cores

Each principle's examples are written as cases under it, in its family's file
`docs/principles/<family>.md`, each a fenced `yaml case` block in the principle's **Cases.**
(format in [README.md, Cases](README.md#cases)). One runner,
`packages/doenetml-worker-javascript/src/test/principles/cases.test.ts`, runs the same cases on
both cores through the `HeadlessCore` interface (§2.4), one Vitest test per case and core, tagged
with its principles. A case
lists its expected failures per core, each with its issue or ADR; an unlisted failure fails the
run, and so does a listed failure that passes. DIAGNOSTICS is the first family written this way
(#3076), TYPES the second, ATTRIBUTES the third, PROPERTIES the fourth, PLACEMENT the fifth, REPEATS the sixth, ACTIONS the seventh, ANSWERS the eighth, SAVING the ninth, INTERACTION the tenth, INHERITANCE the eleventh, VALUES the twelfth, CHOICES the thirteenth, LISTS the fourteenth, COPIES the fifteenth, NAMES the sixteenth, REFERENCES the seventeenth. The cases were first written apart from their principles, one JSON file per family in `docs/principles/cases/`, and were moved under their principles in #3289 (step 4 of #3250). CI runs them in a job of its own, "Principle cases (both cores)". EDITOR, the eighteenth family folded, has no cases: its principles are about the editor, which the runner (it drives the cores) can't check. Its examples are tests in the editor's own suite, `packages/lsp-tools/test/editor-principles.test.ts`, run through the language server's tools with the Rust name resolver, tagged with the same `principle()` (from `packages/lsp-tools/test/principle.ts`, which reads the worker's registry), with `it.fails` and the issue where the editor differs today. The registry test checks the `principle()` calls in `packages/lsp-tools` too.

The same rules apply when a family's examples become cases, and again when the existing tests are
converted to the cells core:
- **A diagnostic is checked by its level and the text it marks**, and by what the document shows.
  Its code and its message's words are not compared: a maintainer may change them without a
  principle changing. A case may check that a message quotes what the author wrote
  (DIAGNOSTICS-2.3).
- **A list is written with `<list>`** (with `type` where needed), never the typed list tags
  (`<mathList>`, `<numberList>`, …), which are being phased out, unless the case is about such a
  tag.

## 3. Keeping the principles true as DoenetML grows

- **Design docs.** Each principle has an id, a statement, a tier, examples, exceptions and cases
  in this directory, and its open questions in issues. Change the docs in the same PR that changes the behavior.
- **Author docs.** Put the Tier 1 statements, without ids, in the author pages
  (`packages/docs-nextra/content/concepts/`). Today `references.mdx` calls `$p` "the same point"
  and has no section on `extend` versus `copy`, attribute overrides, appended children, or the
  paste rule. The `extend` and `copy` attributes have no description in the schema. A short
  "Reusing content: `$x`, `extend`, `copy`" concept page built from the README's one-page model
  would close that gap.
- **Executable docs examples.** Add an optional fence annotation such as
  ```` ```doenet test="COPIES-1.1" ````, or an expected-values block, plus a Vitest file that loads
  those fences through `api.ts`. Start by asserting "loads without errors" for all ~1,840
  examples. **The first step is done by #2574** (closing #2530): every `doenet-example`,
  `doenet-editor`, `doenet-editor-horiz` and `doenet-viewer` block (1,823) loads through the core
  in CI (`W/test/docsExamples/`), and fails on a throw or an error-level diagnostic. An example
  that shows an error on purpose carries `expect-error` after its language. Since step 1 of
  #3250, each example runs on the cells core too, through `HeadlessCore`. There it also reads the
  flat DAST, then walks every component from the document down `getChildren`, hidden ones and a
  `<setup>`'s included, and reads every property the schema lists for it (`readProperties`); a
  property that throws fails the example, and so does an error reported once they are read. That
  matches what the JavaScript run's `returnAllStateVariables` checks of public properties. A known
  core bug is listed per core in `knownFailures/js/` and
  `knownFailures/cells/` (one JSON file per docs page), keyed by file and a hash of the example's source. Annotations that
  assert values are still to come (#3250).
- **`docs/PR_REVIEW_GUIDELINES.md`.** Add a "Principles" section. Proposed text:
  1. Does the change alter behavior covered by a principle id? The PR names the id. A Tier 1
     change needs a maintainer decision and a changeset.
  2. Is a new component in every applicable sweep, either with a fixture or with a reasoned
     exemption?
  3. Do new tests read only public properties through the black-box API, or carry the
     `internal` tag?
  4. Is a new special case recorded as an exception on its principle, or as a known violation with an
     issue?
- **`AGENTS.md`.** Under "Testing", say where the principles layer is and how to run
  `--tags-filter tier1`. In the steps for adding a component, add: "add a fixture in
  `principles/generated/fixtures.ts`, or an exemption with a reason".
- **CI.** Run `--tags-filter tier1` on every PR as a fast gate. Fail when a schema component has
  no fixture and no exemption, or when a registry id has no tagged test.
- **Guard tests over every class.** `T/baseComponent/essentialMathReload.test.ts` (#2380) is an
  example that already exists. It checks every component class for a property of SAVING-2.1, a math
  value restored as a math, so that a new component that breaks it fails a test. Sweeps of
  this kind are cheap, and they keep a principle true as components are added.
- **Schema metadata.** Add optional static fields on component classes, emitted into the schema:
  - `interactiveProps`;
  - `principleExemptions: { "COPIES-1.1": "reason" }`.

  The sweeps, the docs and a new core's component definitions can all read them.
- **Housekeeping.** Rename `T/copying/unlinked copy.test.ts` to `unlinked_copy.test.ts`; the space
  breaks shell pipelines and parity grouping.

## 4. Suggested order of work

1. Fix #3204 (a linked reference with `fixed="false"` lets a write reach its fixed source). It
   breaks a Tier 1 guarantee today.
2. Do #3243 (a `copyWithState` carries every change the reader made); INHERITANCE-1.1, INHERITANCE-1.4, INHERITANCE-1.6 and INHERITANCE-2.4 are settled. (COPIES-1.1 and LISTS-1.5 are done: #2367, #2368. COPIES-1.6 is done: #2397. CHOICES-1.5 is decided.) SAVING-2.5 (identity in events) is checked against
   doenet.org; its fix is #2365. These decide what the Tier 1 author model says.
3. Add `registry.ts`, the tags and the `principle()` helper. Tag the principle-stating files.
   Change the parity scripts to report by principle.
4. Add `diagnostics()` and a rendered-tree query to the public core. Rebase the three coupled
   helpers onto them.
5. Write `api.ts` and the first two sweeps (extend/copy, and graphical `fixed`), along with the
   fixture-coverage lint.
6. Write the concept page for authors, and the PR-review checklist.
