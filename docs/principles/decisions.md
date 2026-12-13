# Decisions: inconsistencies and proposed rules

Each entry below is a place where current behavior does not follow a clean principle. Each gives:
- the behavior, with a concrete document;
- the options;
- a recommendation;
- the tests that would change.

Entries are in priority order, judged by how much each one affects (a) what authors can be told
and (b) how much special-case code a new core would need to reproduce it.

The first section lists defects that need no decision. Paths: `T/` is
`packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

## Defects found during the survey (no principle question)

| # | Defect | Probe | Where |
|---|---|---|---|
| B1 | (#3204) `<math extend="$m" fixed="false"/>` of a fixed `m` lets a bound input change `m` (also for `<number>` and `<text>`). For points and inputs the same write is refused. | `m` becomes 5. Confirmed twice | The check "a shadow source is fixed" exists only on the `setEssentialValue` path (`W/core/EssentialValueWriter.ts:1200-1222`). A literal child is written through `setDependency`, which does not re-check |
| B2 | **Symptom gone** (**[probe]** at `894d3ea`): setting `$Q2.fixed` false leaves the source fixed and a drag is refused; the write is now refused outright, and what such a write should do is #2235's question. Was: A write to `$Q.fixed`, where Q extends a point inside `<graph fixed>`, unfixes the source, which can then be dragged (#2197, open) | reproduces | `W/utils/contextAttribute.js:206-258` forwards the write |
| B3 | One-input math operators report `canBeModified` from the wrong variable. `<sign>$n</sign>` claims it can be changed, but a bound input snaps back | yes | `W/components/abstract/MathBaseOperatorOneInput.js:94-97` reads `mathOperator` rather than `inverseMathOperator` |
| B4 | `copy="$r[2].p"` of repeat content that shows `$i`, or a copy landing in a repeat whose `valueName` matches an outside name, shows `＿` **with no warning**. The `extend` form works. **Fixed by #2397** (D1): it shows the iteration's value | yes | `resolvesIntoOwnAncestry` (`W/core/dependencies/refResolutionDependencies.ts:320`). An unlinked copy has no shadows chain to fall back on |
| B5 | **Fixed by #2542** (#2217, #2211, #2216); #2215 by earlier PRs. Before (**[probe]** at `894d3ea`): `maxNumber` on a copy of a collect (#2215) and `valueName` on a copy of a repeat with no children (#2211 row 1) now work; `condition` on a copy (#2217), `valueName`/`indexName` with children (#2211) and `replacement` on a copy of a substitute (#2216) remain. Was: Attributes on a copy or extend of a composite are mishandled: `condition` on a copy of a conditionalContent is ignored (#2217), `valueName` on a copy of a repeat misreads (#2211), and `maxNumber` on an extend of a collect blanks it (#2215) | #2217 confirmed | `W/components/abstract/Copy.js` |
| B6 | **Fixed by #2518.** An index into a composite of references (`$g[1]` with `<group name="g">$x</group>`) can panic the resolver (#1942). Under D27 (revised) this form names nothing, with a warning; #2517 checks the panic goes with it | — | `ref_expand.rs` |
| B7 | `doNotExpandAsShadowed` is read in four places but set by no component | — | `W/core/CompositeExpander.ts:338`, `CompositeReplacementUpdater.ts:125`, `:1650`, `ComponentLifecycle.ts:177` |
| B8 | **Fixed by #2344.** A `<group copy>` drew new random values for nested content, and a random child added to it repeated the source's first draw (#2342). Both broke COPIES-1.3 | fixed on main, variants 1–3 | `copyVariants` in `W/components/abstract/Copy.js`; the group was serialized before its inner content expanded |
| B9 | **Fixed** (by #2393; confirmed and pinned by #2470, closing #2371). **Partly fixed on main** (**[probe]** at `a90ac9b`, after #2393): `$r[1].d.h` and `$cc.d.h` in #2371's repeat and conditionalContent examples now resolve; its reload example is not rechecked. A reference that reaches a list copy through a repeat index or a `<conditionalContent>` case renders empty, where the `<p>` form works: `$r[1].d.h` from outside a repeat (also after a reload, for iterations made at load), and `$cc.d.h` after the case switches (#2371). It breaks NAMES-1.3 | reported in the issue | `RefResolutionDependency` waits for a list copy's `_copy` only when the path's first resolved node is the list copy itself (`W/core/dependencies/refResolutionDependencies.ts`) |
| B10 | **Fixed by #2393** (closing #2376). `$e.h` named nothing for a list extend `<mathList name="e" extend="$l"/>`, while `$E.h` resolves for `<p name="E" extend="$P"/>`. It broke REFERENCES-1.10 | fixed on main | a linked list extend was made without its children; it now holds them when one of them holds a name (`childrenHoldAName`) |
| B11 | **Fixed by #2468 and #2467** (closing #2389): a requested variant's choices are taken as given, a `copy` chooses again (D33), and no select throws. (#2389) A `copy` of a `<select>` with a different `numToSelect` makes the whole document fail to load ("Number of indices specified for select must match number to select"). The same on a `<selectFromSequence>` shows nothing, with that error | `<select copy="$x" numToSelect="4"/>` of a 2-pick select | the copy is given its source's picks (COPIES-1.3), which no longer fit; `Select.js:363` throws where `<selectFromSequence>` reports `doenet-e0037`. D33 proposes the rule |
| B12 | **Fixed by #2409** (D32). Warnings on an extend of a tag that makes its own content were inconsistent: a child written inside `<shuffle extend>` was ignored with no warning, and a bare `<conditionalContent extend="$x"/>` warned that its children are ignored, though none were written (the parser's sugar gave it a `<case>`). Content changes are now errors, and the sugar skips an element written with `extend` | fixed on main | `extendChangesContentErrors` in `W/components/abstract/Copy.js`; the `conditionalContent` and `repeat` sugar |
| B13 | **Fixed by #2483** (closing #2395); **the `extend` half is revised by REFERENCES-1.9 (#2668):** children inside an extend of a point are an error; `<point copy="$P">(3,4)</point>` keeps working. (#2395) Coordinates written as a child of a point `copy` or `extend` are ignored: `<point copy="$P">(3,4)</point>` and `<point extend="$P">(3,4)</point>` stay at P's coordinates, at load and after a drag, while `xs="3 4"` applies. The child is sugar for `xs`, so the two should agree (REFERENCES-1.5, REFERENCES-1.7) | **[probe]** on main, at load and after a drag | not traced: the point-children sugar seems not to apply to children appended to a copy or extend |
| B14 | **Fixed by #2400** (closing #2398). A copy of an `extend` resolved references to outside names from where the extend is written, not from the source, breaking D1: `<group copy="$B.gB"/>` of `<group name="gB" extend="$A.g"/>` showed B's `n`. #2400 keeps an outside referent as a referent in every unlinked copy, and also fixed references between sibling replacements of an extend (`$g.x` in a copy of an extend of `g`) and `$me.a` through an extend of a `<module>` | fixed on main at `a53fbb9` | `remapCopiedRefResolution` (`W/utils/componentIndices.ts`), `createComponentIndicesForShadowedReplacements` |
| B15 | **Fixed by #2412** (closing #2405). A copy of a section whose content references the section (`<section copy="$S"/>` of `<section name="S"><p>hi [$S]</p></section>`) stopped the document with "infinite loop while calculating replacement changes": the copy remade its counterpart of `$S` on every pass. Now both report `doenet-e0005` and render; a copy of a point whose label holds `$P` shows its own coordinates. The guard that stopped the document is still there for any other such loop (B21, #2418) | fixed on main | `sourceContainsCopy` in `Copy.replacementForSource` |
| B16 | **Fixed by #2411** (closing #2406). A copy or extend of a `<collect>` inside an extended group showed nothing (`doenet-w0072`). The cause was not `from`, which kept its referent, but the type check: the copy, written as `<collect>`, got a `_collectList` and wrapped it in a new, empty `<collect>`. The same affected `<sort>` and `<shuffle>`, where a copy could show another order | fixed on main | `replacementIsOfType` in `verifyReplacementsMatchSpecifiedType` (`W/utils/copy.js`) |
| B17 | **Fixed by #2410** (closing #2407). An index that names nothing was reported inconsistently. Now an index below 1 on something that exists gives `doenet-w0104` quoting the whole reference, literal or dynamic; past the end is silent (#1499); an index that cannot apply (`$n.value[1]`) gives `doenet-w0100` and shows nothing, so `bindValueTo="$n.value[1]"` no longer binds to `n`. Left: entries of a list component (B18, #2413) and function references (B19, #2419) | fixed on main | the Rust resolver codes the failure (`ref_expand.rs`); `arrayEntryNamesFromPropIndex` |
| B18 | **Fixed by #2431** (closing #2413). An index on an entry of a list component was not reported like other indices: `$pl[2].coords[1]` showed the whole coordinates. Now `w0100`, and `$pl[1].xs[0]`, `$l[1][0]` give `w0104` | fixed on main | `W/utils/listEntryReference.ts` |
| B19 | **Fixed by #2432** (closing #2419). A function reference that names nothing gave an uncoded warning. Now `w0104`/`w0105`, quoting `$$f(2)`, and `＿` in a `<math>`. Follow-ups: #2434 | fixed on main | `RS/ref_expand.rs`, `convertNormalizedDast.ts` |
| B20 | **Fixed by #2427** (closing #2414). `type` on a copy of a `<sort>` was ignored. Now the copy re-reads its text with its own `type`, also for `<shuffle>`, `<sortIndices>`, `<tally>`, `<indexOf>`, `<searchSorted>`, `<argMin>`, `<argMax>` | fixed on main | `retypeTextPieces` |
| B21 | **Fixed by #2425** (closing #2418). A replacement loop stopped the document after 100 passes with an internal error. Now the composites on the loop get `doenet-e0005` at their positions, stop updating, and the rest renders. The error is still thrown if no composite can be singled out | fixed on main | `replacementChangesFromCompositesToUpdate`, `markCompositeInError` |
| B22 | **Fixed by #2484** (closing #2437). (#2437; #2447 did the load-time half: a case holding `$m` holds m's tag. Showing that component still gives the default, and so does a `<conditionalContent>` or `<select>` nested in a case or option, with no info.) A related-type extend whose one component comes **through a reference** shows the default of the written tag, with no diagnostic: `<point extend="$cc"/>` with active case `<case>$m</case>` shows `(0, 0)`; also a group holding `$cc`, a group holding an extend, and a group beside an empty repeat. Breaks REFERENCES-2.2 | reported in the issue | `componentStoodFor` does not look into a `_copy` (`W/components/abstract/Copy.js`) |
| B23 | **Fixed by #2447** (closing #2433): the string is made the given type. `<text extend="$cc"/>` of a `<conditionalContent>` whose cases are bare text throws "Cannot create property 'componentIdx' on string". Breaks REFERENCES-2.2 and DIAGNOSTICS-2.5 | reported in the issue | the case's one component is a string |
| B24 | **Fixed by #2484** (closing #2429). (#2429) `<mathInput bindValueTo="$sori"/>` or `bindValueTo="$sori.subsetValue"` of a `<subsetOfRealsInput>` throws "object is not a tree node", and so does an unnamed `<subsetOfReals extend="$S"/>`, the reference page's own example. `doenet-e0062` (D26) recommends exactly this `bindValueTo` | reported in the issue | not traced |
| B25 | (#2430) With expression attributes disabled (a test-only setting), `<number extend="$r[2].io[1]"/>` gives `doenet-e0005` after its iteration is withheld and shown again. Since #2424 | reported in the issue | not traced |
| B26 | **Fixed by #2472.** (#2438) An extend of an iteration, `<group name="g2" extend="$r[1]"/>`, takes child indices with `w0179` instead of passing through: `$g2[2]` names nothing where `$r[1][2]` is the inner repeat's iteration 2. Breaks REFERENCES-1.9 (an extend is the same component) with NAMES-1.3's pass-through. | #2424, "Not covered" | the extend is a `<group>` the author wrote |
| B27 | **Fixed by #2472.** (#2438) An index is not applied uniformly to values (NAMES-1.3): an index beyond an array's dimensions is dropped for `<point>`, `<vector>`, `<matrix>`, `<matrixInput>` (`$P[1][1]` is `3`, `$M[1][2][3]` is `2`), while `$c[2][1]` of a `<coords>` names nothing and warns; a tuple of tuples is indexed one level (`$m[1][2]` of `((1,2),(3,4))` names nothing, silently); a list entry two levels deep (`$ml[1][1][2]` is a blank); `$l.coords[1]` ignores the index. | #2431, "Known gaps" | `variableForIndexAsProp` arrays (`xs`, `displacement`, `matrix`) |
| B28 | **Fixed by #2472.** (#2438) An index past a list held by a repeat iteration reaches the `<setup>` the repeat adds for `valueName`: `$r[1][4].v` of `<repeat name="r" for="1 2" valueName="v">$l</repeat>` (3 entries) shows `1`, silently. Breaks NAMES-1.4. | #2431, "Known gaps" | `doenetAttributes.iterationAliases` |
| B29 | **Fixed by #2471.** (#2439) `<math name="m">(1, $m[2])</math>` fails with an internal error ("Cannot read properties of undefined") instead of the circular-dependency error it gave before #2431. Breaks NAMES-1.7 and DIAGNOSTICS-2.3. | #2431, "Known gaps" | the scalar check evaluates the value while the reference is resolved |
| B30 | **Fixed by #2484** (closing #2440). (#2440) Allowed REFERENCES-2.2 pairs that give a default instead of converting: `<point extend="$mi"/>` of a mathInput holding `(1,2)` shows `(0, 0)`; `<boolean extend="$t"/>` of text `true` is `false`. Also every value tag other than its own from a `<textInput>`, `<math>` and `<text>` from a `<booleanInput>`, `<text>` from a `<mathInput>`, and `<math>`/`<number>` from a `<boolean>`: the new tag holds the source itself as a child and warns `doenet-w0107` "Invalid children" (comment on #2440). A property source is not checked against its value: `<point extend="$P.x"/>` makes the point `3`. | #2427, "Known limits" | the wrapping in `verifyReplacementsMatchSpecifiedType` |
| B31 | **Fixed by #2443** (closing #2441). A type-changed copy could change on reload: an unlinked `<point copy="$mi"/>` saved after `mi` changed whether it is a tuple, and a copy of a `<conditionalContent>` made during a mismatch or from another case, were remade from the state at reload. A save now holds the type-change decision and the case the copy was made from, and the same holds within a session when a copy is deleted and made again. Residuals: B35, B36, B37. | #2427, #2436 | the saved snapshot did not record the decision |
| B32 | **Fixed by #2471**: `e0005` at both extends at load, nothing new after. (#2439) **Not fixed** (confirmed while working on #2458): with `c1` and `c2` each extending the other in a case, setting the case true reports two more `e0005`s and an uncoded error, so the errors appear after load (DIAGNOSTICS-1.1, #2463). #2447 had given one `e0005` per cycle in place of the inner extend. Before: Two `<conditionalContent>`s extending each other show "holds nothing" infos instead of `doenet-e0005` (on main before #2436 the switch threw). Breaks NAMES-1.7. | #2436, "Known limits" | the re-entrancy guard |
| B33 | **Fixed by #2444** (closing #2442). A value-driven diagnostic did not track the value: diagnostics were append-only, so infos piled up, and an index diagnostic was decided once. Now a component reports a condition's diagnostics as they are now (`setConditionDiagnostics`), and `[]` withdraws them. Residuals: `doenet-w0181` past the end of a repeat that shrank is still reported only after a reload (#1499); `Chart.js`, `CountOperators.js` and `listIndexOperators.js` still use the append-only channel (#2422). | #2427, #2431, #2436 | `DiagnosticsManager` was append-only |
| B34 | **Fixed by #2472** for `<mathList>`, and by #2518 for a `<numberList>`/`<textList>` entry (#2478). (#2438) An index into a scalar entry of a list, or past a list entry's end, gives a blank `＿` with no diagnostic, and a write through it lengthens or replaces the entry: `$tl[1][3]`, `$ml[2][1]`. Breaks VALUES-1.2 and NAMES-1.3. | #2431, "Known gaps"; same on main for an index past an entry's end | an entry property has a value for every entry |
| B35 | **Fixed by #2481** (closing #2446), and through an extend of a `<conditionalContent>` by #2549; not for a source a composite in the case makes (#2485 item 1). (#2446) A copy of a component named inside a `<conditionalContent>`, `<p copy="$cc.p"/>`, is remade on load from the case active then, not the case it was made from. Only a copy of the `<conditionalContent>` itself keeps its case. Breaks SAVING-2.1 and COPIES-1.2. | #2443, "Known limits" | #2443's held case is recorded only for a copy of the `<conditionalContent>` |
| B36 | **Fixed by #2481**: a saved value is restored only to its own type; the id collision remains (#2485). (#2446) `<group copy="$col"/>` of a `<collect>` whose collected `<mathInput>` the reader typed into throws on reload (`dependencyValues.value.trim is not a function`) once the collect holds a `<textInput>` instead, because its case changed. The saved value reaches the new textInput through the per-`stateId` restore. Breaks SAVING-2.1, SAVING-2.3 and DIAGNOSTICS-2.5. On main before #2443 too. | #2443, "Known limits" | a restored value is matched by `stateId`, not checked against the new component's type |
| B37 | A copy that made nothing, and would make nothing again, is not held in a save, so a reload can report a different info for why it shows nothing: `doenet-i0053` "the math is not a tuple" before, `doenet-e0065` "a text" after, when its case changed. What is shown is the same. Breaks DIAGNOSTICS-2.6. #2447 removed the run-time `e0065`, so this example no longer arises. Whether two other infos can still differ is not checked. | #2443, "Known limits" | a save holds a copy only when its remake would differ |
| B38 | **Fixed by #2482** (closing #2449). (#2449) `$m` of `<math name="m" extend="$nothing"/>` reports the error again where `$m` is written, because `$m` copies the `_error` now in m's place. The cause is at m alone (DIAGNOSTICS-2.4). Decided: a reference to a component in error shows a blank and reports nothing more. Since #2458 (D37) this example's `m` is a missing math, not an error; #2449 still applies to the errors that remain. | #2447, "Deviations" | a reference to an error component copies the `_error` |
| B39 | **Fixed by #2468** (closing #2448): an `<option copy>` counts as one option; a bare `$o` among options gives up counting, info `doenet-i0056`. (#2448) A `<select>` whose options are all written with `copy` fails to load: "Number of indices specified for select must match number to select". Breaks DIAGNOSTICS-2.5. On main before #2447 too. | #2447, "Deviations" | not traced |
| B40 | **Fixed by #2471.** (#2453) `<group extend="$cc.x"/>`, and since #2451 `<group extend="$x"/>`, of a name every case declares with one type, shows the active case's `x` until the case changes. The first switch reports a spurious `doenet-e0005`, and after it the group is empty for good. `<math extend="$cc.x"/>` and bare `$cc.x` follow the case. Breaks CHOICES-1.5 and NAMES-1.7. Same on main before #2451. | #2451, "Not changed" | the copy recomputes its replacement changes in a loop when the case changes; not pinned down |

B1 and B2 both break the Tier 1 promise of INHERITANCE-1.1, "a fixed component cannot be changed by any
interaction". They should be fixed on main whatever happens to the rewrite.

---

## D1. Should a copy re-bind names outside the copied part where it lands? (affects the author model)

**Folded into COPIES-1.4 (a reference to the copied part names the copy's counterpart, by referent, not spelling) and COPIES-1.6 (a reference to outside the copied part keeps its referent, also through a copy of an `extend` and in repeat content). Left: #376 (the same for an `extend`, REFERENCES).** The reasoning is in the issues and PRs that decided and did it.

## D2. Which of the source's current state does a copy carry?

**Partly folded into COPIES-1.2 (an attribute written on a `copyWithState` decides over the carried state, including the reader's change to that attribute). Open: #3229 (which of the reader's changes to attributes are carried).** The rest is left for its family's fold.

**Today.** A copy starts from the source's current reader state (COPIES-1.2). How much of that state
depends on how it is stored:

| Reader's write on the source | Carried into a copy made later? | Test |
|---|---|---|
| a literal `hide` or `expand` | yes, also through a reload | `unlinked_copy_reload.test.ts:469`, `attribute_values.test.ts:690`, `:820` |
| `fixed` or `fixLocation` | **no** ("the write is not written DoenetML") | `context_attributes.test.ts:594` |
| a number written as text in a repeat iteration (`xMin`) | **no** | `attribute_values.test.ts:690` |

The two stated rationales contradict each other.

**Recommendation.** "A copy is the source's DoenetML pasted, starting from all of the source's
current reader state." That means everything the reader changed, attributes included. This is the
snapshot idiom authors already use, and it is one rule with no per-storage cases. It changes
`context_attributes.test.ts:594` and the `xMin` half of `attribute_values.test.ts:690`.

The alternative, "a copy is only the written DoenetML, and no reader state is carried", would
remove the snapshot idiom (COPIES-1.2). That is Tier 1, so do not take it.

## D3. A copy of an authored value list is its DoenetML pasted (done, #2367)

**Folded into COPIES-1.1, COPIES-1.4, COPIES-1.13 and COPIES-1.2 (a copy of a list is its DoenetML pasted, like any other component), COPIES-2.1 (a copy of an extend of a list pastes what the extend names) and COPIES-1.5 (of a property, the values).** The reasoning is in the issues and PRs that decided and did it.

## D4. Children and attributes on an `extend` or `copy` of a composite

**Folded into COPIES-1.10 (children written inside a copy come after the source's), COPIES-1.12 (attributes written on a copy of a repeat or a `<conditionalContent>` apply) and REFERENCES-1.9 (on an extend of a tag that makes its content, an attribute that decides it and children written inside are errors; a `<group>`'s or `<module>`'s extend adds children). Open: #3230 (children inside a copy of a repeat).** The reasoning is in the issues and PRs that decided and did it.

## D5. Do a "copy of an extend" generically

**Folded into COPIES-2.1 (a copy of an extend behaves as the source's DoenetML with the extend's attributes on top: it follows what that refers to, whichever tag it is, and the copy's attributes reach its content).** The reasoning is in the issues and PRs that decided and did it.

## D6. Where does a reference written in or on a copy tag resolve?

**Folded into NAMES-1.5 (a reference resolves where it is written, among what is written: beside a copy, in an attribute on it, and in a child written inside it; an attribute on a module's definition naming its own attribute is an error there) and NAMES-2.1 (an attribute resolves as if written in a child of its tag). Left: #3233.** The reasoning is in the issues and PRs that decided and did it.

## D7. `fixed` through linked references

**Folded into ATTRIBUTES-2.4 (where a change to a reference's `fixed` lands, as D65 decision 1 settled it) and INHERITANCE-1.6 (a reference is fixed when its source is, for whatever reason; `fixed` written on a linked reference can only add). Left: #3204.** The reasoning is in the issues and PRs that decided and did it.

## D8. What `disabled` protects

**Folded into INHERITANCE-1.4 (what a disabled input, button or answer refuses) and INHERITANCE-1.5 (a container's `disabled` reaches its content; a reference takes its source's own). Left: #3212 (`disabled` on components that take no input, a `fixed` input drawn as disabled).** The reasoning is in the issues and PRs that decided and did it.

## D9. Is a reference to a hidden component hidden?

**Folded into INHERITANCE-2.4 (a component's own `hide` carries to every reference to it, of every kind of component; hiding from a container or a `<setup>` doesn't; a part, a property, and a bare reference to an input or answer, are shown).** The reasoning is in the issues and PRs that decided and did it.

## D10. One way to show a missing value (decided by D37)

**Folded into VALUES-1.2 (a reference to one thing that isn't there is a blank, `＿` inline and not drawn) and VALUES-2.3 (a property with no value now is a blank).** The reasoning is in the issues and PRs that decided and did it.

## D11. When is a reference its value, and when is it the referent?

**Folded into VALUES-1.5 (what is written inside a value component, a display wrapper or an object made from its content is part of its value, and a collect doesn't find it; a reference follows the same rule, as the `extend` it means; a collect never looks into an attribute). Left: #3219.** The reasoning is in the issues and PRs that decided and did it.

## D12. Iteration state belongs to iteration k

**Folded into REPEATS-1.3 (a reader's work stays with an iteration's position; a change that rebuilds every iteration loses it).** The reasoning is in the issues and PRs that decided and did it.

## D13. Accept ADR 0009's branch interface for choices?

**Folded into CHOICES-1.5 (a name inside a choice is visible when every branch declares it, with one type), CHOICES-2.1 (a `numToSelect` may be a reference to another selection or to what can't change) and REFERENCES-1.9 (an extend of a `case` is an error). Left: #3012 (the cells core's ban on a `numToSelect` that is a reference).** The reasoning is in the issues and PRs that decided and did it.

## D14. Cycles are always a located diagnostic, and the rest of the document still renders

**Folded into DIAGNOSTICS-2.5 (a cycle is `e0005` at a component on it, and the rest renders) and NAMES-1.7. Left: #3071, #2854.** The reasoning is in the issues and PRs that decided and did it.

## D15. Make inversion uniform, and say when it fails

**Folded into ATTRIBUTES-2.3 (an attribute written as an expression takes a change as a value of its type does), INTERACTION-1.1 (a binding that can never write is a warning), INTERACTION-1.3 and INTERACTION-2.2 (what runs backward: a boolean that reduces to `$b` or `not $b`, a text only as one value), INTERACTION-1.1 (a `<number>` refuses an entry that isn't a number, or a blank), INTERACTION-2.4 (one change writing one value twice: the first write wins) and INTERACTION-2.3 (a value that snaps writes the value it shows). Left: #3178, #3202, #3208, #3211, #3220.** The reasoning is in the issues and PRs that decided and did it.

## D16. Is credit a record of the submission, or derived?

**Folded into ANSWERS-1.1 (credit is set at a submission and changes only at the next). Left: #3009.** The reasoning is in the issues and PRs that decided and did it.

## D17. Variant stability under edits

**Folded into CHOICES-2.11 (unique variants are the combinations in a fixed shuffled order; adding a random component can change every variant; a section with its own `<variantControl>` is one digit, not kept apart), decided in #3216. Left: #3223 (spreading the first `numVariants` variants evenly).** The reasoning is in the issues and PRs that decided and did it.

## D18. Saved state across edits, and withheld content

**Folded into SAVING-1.1 (hidden or withheld content keeps the reader's work), SAVING-2.1 (only what can't be computed again is saved; the rest is computed again) and saving.md's Tier 3 note on a reload into an edited document.** The reasoning is in the issues and PRs that decided and did it.


## D19. Smaller rules to settle

**Folded into PROPERTIES-1.3 (deep property chains), INHERITANCE-1.9 (`labelIsName` on a copy), inheritance.md's Tier 3 note (`draggable` belongs in the writer), VALUES-2.1 (display settings through arithmetic), REFERENCES-1.5 (an extend that makes another tag takes the source's attributes its own tag has, a list's and a single value's alike) and LISTS-1.3 (a `<conditionalContent>`'s case is a wrapper, not a list). Left: #2852.** The reasoning is in the issues and PRs that decided and did it.

## D20. Make what a property carries data-driven

**Folded into PROPERTIES-1.1 (a property keeps its source's display settings and nothing else). Left: #3182.** The reasoning is in the issues and PRs that decided and did it.

## D21. Which components does a bare reference read as a value?

**Folded into REFERENCES-1.3 (a reference that names an input is its value, as is one to an `<award>`, a `<choice>` and an `<answer>` of one response; `extend` with the input's tag is the input again; a reference to what holds an input shows it again). Open: #3192 (what a bare `$a` of an answer with several responses gives). Left: #2727.** The reasoning is in the issues and PRs that decided and did it.

## D22. How should names inside a `conditionalContent` work?

**Folded into CHOICES-1.5 (names inside a `<conditionalContent>` or a one-pick selection are visible, as a group's are, under the every-branch, one-type rule; two cases declaring a name don't make it ambiguous; a selection of several keeps its names private).** The reasoning is in the issues and PRs that decided and did it.

## D23. What `fixed` means

**Folded into INHERITANCE-1.1 (`fixed` is documented by what it refuses, and follows what defines it), INHERITANCE-1.3 (`draggable="false"` refuses only the reader's drag), INHERITANCE-1.2 (`fixLocation` is `fixed` for position only) and inheritance.md's Tier 3 note on `modifyIndirectly`.** The reasoning is in the issues and PRs that decided and did it.

## D24. How to present repeating, choosing and grouping to authors

**Partly folded into PLACEMENT-1.1 (content a tag produces appears where it is written, and each tag is taught by what it shows).** The rest is left for its family's fold.

**Today.** The docs and these principles group `group`, `repeat`, `select`, `conditionalContent`,
`collect`, `module` and others as "composites" that disappear and are replaced by their content.
That is how the current core is built, but it is not a distinction authors need. To an author:
- a `<repeat>` shows its content once per item;
- a `<select>` shows what it picked;
- a `<conditionalContent>` shows the active case;
- a `<group>` just holds content together.

**Recommendation.** Teach each tag by what it shows, and drop "composite" from author-facing
text. Three rules then cover what the category was used to explain:
1. "Content a tag produces appears where the tag is written, and any parent reads it as if you
   had written it there." This is true for every tag, so it needs no category name.
2. "Several items that a tag repeats, picks or gathers are shown as a list, separated by
   commas. A `<group>` is not a list unless you say `asList`."
3. The naming rules, which depend on the tag: repeat iterations are private; a choice per D22.

What remains genuinely composite-specific, such as an `extend` of a repeat ignoring `for` (REFERENCES-1.9)
or children on a copy of a repeat (D4), should be stated on the tag's own reference page.

**Words kept out of author-facing text** (decided, November 2026). The test for a word is
whether authors meet it in what they write: a tag or attribute name, or its plain English sense.
A word the core uses for how it is built, which authors never write, stays out of the docs, the
diagnostic messages, the schema's descriptions (editor hover and reference pages) and the
language server's text:
- **composite** (the category of `<group>`, `<repeat>`, `<select>` …): name the tags, or say what
  they do ("a tag that holds others", "a choice");
- **template** for what is written inside a `<repeat>`: say "what is written inside the
  repeat". Authors don't write a `<template>` in a `<repeat>` (they did in the older `<map>`).
  Nothing else is wrong with the word: where authors type `<template>`, or in its plain sense
  (an editor snippet, a `pattern`), it is fine;
- **wrapper** (a group, iteration, pick or case holding several components): say what holds them;
- **state variable**, **prop**: say "property";
- **replacement**, **shadow**, **sugar**, **essential**, **adapter** in their implementation
  senses;
- internal ids and names: `componentIdx`, `_error`, `_copy`, and other tags starting with `_`,
  also as the type of an attribute or property on a reference page (`_componentWithSelectableType`,
  `_variableName`): name what the author writes instead ("number, math, text or letters, by
  `type`", "variable name").

A diagnostic locates its problem by position and by the names the author wrote, never by an
internal id. Known violations: #2588.

## D25. A table's title and a figure's caption take the first child, not the last

**Folded into REFERENCES-1.7 (of a child a component uses one of, the last written wins). Open: #3237 (a `<table>`'s title and a `<figure>`'s caption, which take the first).** The reasoning is in the issues and PRs that decided and did it.

## D26. Which type changes may an `extend`, a `copy` or a `copyWithState` make?

**Folded into COPIES-2.2 (the same table decides `copy` and `copyWithState`; a composite that stands for one component is its content) and REFERENCES-2.2 (a different tag is allowed only between related types, decided at load; any other pair is an error at load whose message gives the clearer form). Left: #2646, #2727.** The reasoning is in the issues and PRs that decided and did it.

## D27. What may an index select?

**Folded into NAMES-1.3 (an index selects what a tag makes and the entries of a value, never a container's children; an input's value and `.value` index alike; a scalar has no entries) and REPEATS-1.2 (an index after a repeat selects an iteration; nested repeats take one index per level). Left: #2674, #1499.** The reasoning is in the issues and PRs that decided and did it.

## D28. Can "start from a passed-in value" work without `.value`?

**Folded into COPIES-1.7 (to start from another component's current value, copy its value). Open: #3231 (whether the natural spelling can work without `.value`).** The reasoning is in the issues and PRs that decided and did it.

## D29. Hidden entries in lists

**Folded into LISTS-1.5 (a hidden entry is not drawn but still counts; a reference follows the entry's own `hide`; a list's own attributes fill in for its entries; a tag that ignores its own hiding counts what would be drawn), LISTS-2.7 (`$l[k].hide` is the source's own and `$l[k].hidden` counts what holds it; a change to `$l[k].hide` goes to the source), LISTS-1.4, INHERITANCE-1.5 and VALUES-2.2. Left: #3226.** The reasoning is in the issues and PRs that decided and did it.

## D30. Should identity that leaves the core be stable across a reload?

**Folded into SAVING-2.5 (what names a component to a host is the same on every load). Left: #3195.** The reasoning is in the issues and PRs that decided and did it.


## D31. An explicit way to set attributes on many components at once (deferred until authors ask)

**Folded into INHERITANCE-1.5 (a list's own attributes fill in for its entries and never override them; a reference to each, as a `<repeat>` of extends, sets an attribute on many; a shorter form waits until authors ask).** The reasoning is in the issues and PRs that decided and did it.

## D32. An extend cannot change what a tag makes

**Folded into PLACEMENT-1.3 (a declared attribute on a `<module>`'s extend is an error), PLACEMENT-1.2 (an extend of a `<group>` or `<module>` adds children), REFERENCES-1.9 (an extend is the same thing again: it can't change what a tag makes, with the message saying what to write instead) and REFERENCES-1.2 (a `<case>`, `<else>` or `<option>` can't be extended, bare `$c` included). Left: #2764, #2686.** The reasoning is in the issues and PRs that decided and did it.

## D33. Two kinds of copy: written again here, or duplicated with its state (decided, Tier 1)

**Folded into COPIES-1.1 (`copy` is written again here: no reader state, its own random choices, a choosing tag chooses again), COPIES-1.2 (`copyWithState` carries the reader's state; an attribute written on it decides; a URI's is a `copy`, with a warning), COPIES-1.3 (`copyWithState` keeps every choice; what would change one is an error, or a warning when reached at run time), PLACEMENT-1.3 (the module pattern) and copies.md's Tier 3 notes (the migration, shared draws). Left: #2457.** The reasoning is in the issues and PRs that decided and did it.

## D34. A text's notation when it is read as math: `isLatex` and `format` (decided, D65; Tier 2)

**Folded into VALUES-2.7 (a text read as math keeps its own notation, `isLatex` written or a `.latex` property, or else takes the reader's; one text reference is one operand) and values.md's Tier 3 note (whether a text operator keeps its input's notation). Left: #2408.** The reasoning is in the issues and PRs that decided and did it.

## D35. What error, warning and info mean (decided, Tier 2)

**Folded into DIAGNOSTICS-2.1 (what each level means) and DIAGNOSTICS-2.2 (the level follows where the condition comes from). Left: #2506, #1499.** The reasoning is in the issues and PRs that decided and did it.

## D36. A tag you write makes that tag (decided, Tier 1; revises D26)

**Folded into REFERENCES-1.1 (a tag you write makes that tag, decided at load from the DoenetML) and REFERENCES-2.2 (what a composite must guarantee to stand for one component, and the errors when it can't), as D37 revised them. Left: #3235.** The reasoning is in the issues and PRs that decided and did it.

## D37. A missing value is a blank, and a bare reference is its extend again (decided, Tier 1; revises D10, D36, REFERENCES-1.1, REFERENCES-1.2)

**Folded into VALUES-1.2 (rules 1–3 and question 4: a reference to one thing gives it or a blank; a collection gives its members, possibly none; a blank is `＿` inline and not drawn; `hide` still hides it), VALUES-2.3 (question 2: an operator holds or propagates a blank), REFERENCES-1.1 (rules 4 and 6, question 3: a tag whose source is missing is missing, whatever it adds, not `<T/>`; each cause is reported as for the bare reference) and REFERENCES-1.2 (rule 5: `$x` is the extend again, missing included). Left: #3235, #1499.** The reasoning is in the issues and PRs that decided and did it.

## D38. Errors are decided at load, the same for every variant (decided, Tier 1)

**Folded into DIAGNOSTICS-1.1. Left: #2563, #3071.** The reasoning is in the issues and PRs that decided and did it.

## D39. No variant is broken by a selection (decided, Tier 1)

**Folded into CHOICES-1.1 (a selection is never made again; a sampler is not a selection), CHOICES-1.2 (the reader decides whether a selection appears, never what it chooses from, and every selection can be made, with what stays outside the guarantee) and CHOICES-2.1 to CHOICES-2.8 (how it is checked: what a parameter may read, existence, position, no failure by chance, proof at load, analysable forms, order, every option checked). Left: #2563, #2578, #2506, and #2457 (the converter reports what CHOICES-2.1 and CHOICES-2.5 reject).** The reasoning is in the issues and PRs that decided and did it.

## D40. Decisions from the review of open issues (November 2026)

**Folded into VALUES-2.3 (decisions 1–3 and the type rule decided after: what is computed from a blank, `null` never shown, an `<angle>` with no measure), NAMES-1.5 (decision 4: the names in the arguments of a function reference that names nothing are made, as if in a `<setup>`), LISTS-2.4 (decision 5), ACTIONS-1.1 and SAVING-1.1 (decision 6) and LISTS-1.6 (decision 7). Left: #3210; the review's undecided recommendations are in #2485, #2408, #2457 and #2155.** The reasoning is in the issues and PRs that decided and did it.

## D41. One thing, many things, and wrappers: what an index and a property reach (decided, Tier 1)

**Folded into LISTS-1.3 (one thing, many things and wrappers, decided by the tag as written; `<functionIterates>` is many things and `<solveEquations>` one), LISTS-2.3 (a collection's own properties; decision 1 as D59 reverted it), LISTS-2.4 (a wrapper of several only holds its components) and LISTS-2.5 (a `<sort>` and a `<shuffle>` take one type). Left: #3225 (its open questions), #2569.** The reasoning is in the issues and PRs that decided and did it.

## D42. An award or a choice can only be copied (decided, Tier 1)

**Folded into ANSWERS-2.2 (an award or a choice can only be copied; `extend` and `copyWithState` are an error at load suggesting `copy`).** The reasoning is in the issues and PRs that decided and did it.

## D43. A reference inside an extend to something inside it means the extend's counterpart (decided, Tier 1; revises REFERENCES-1.8)

**Folded into REFERENCES-1.8 (a reference inside an extend to something inside it means the extend's counterpart; to something outside, what it means in the source; a `for` pointing outside is dropped). Left: #3236, #2537.** The reasoning is in the issues and PRs that decided and did it.

## D44. A repeat's `for` holds one type, decided at load (decided, Tier 1; done by #2600, closing #2567)

**Folded into REPEATS-2.1 (decisions 1, 2, 4, 5 and 6, and decision 3 for a repeat's `for`) and LISTS-2.5 (decision 3: integer, number and math are one type, the widest present, wherever one type is asked for). Left: #2569.** The reasoning is in the issues and PRs that decided and did it.

## D45. Every value a reference reaches has one type, decided from the DoenetML (decided, Tier 1)

**Folded into TYPES-1.1 (one type, from the DoenetML), TYPES-2.1 (a property's type, worked out at load), TYPES-2.2 (an answer's responses), TYPES-2.3 (an undecided type is an error at load), TYPES-2.4 (saved state) and TYPES-2.6 (plain text in a list, and a number beside a text). Left: #2646.** The reasoning is in the issues and PRs that decided and did it.

## D46. What a type is for a list, sort, shuffle or repeat: values, objects and content (decided; Tier 1)

**Partly folded into REPEATS-2.1 (in a repeat's `for`, several components held together are content), REFERENCES-1.11 (part 2 item 1 as amended: an input written as a tag is shown where it is written, never a value), LISTS-2.5 (part 2: values, objects and content, with integer, number and math one type; a written input is no item; item 8's comparison of values, blanks last), TYPES-2.6 (item 8 and its amendment: plain text is maths unless `type` says otherwise, in the tags that compare or count too), LISTS-1.8 (part 1, items 1–5, 12 and 16: one `<list>`, its type decided at load, every list typed, how it shows, `<ol>` and `<ul>`, the hints), LISTS-1.7 (item 9: a math is one entry), LISTS-2.8 (item 11, as D83 revised it) and lists.md's Tier 3 note (items 6, 7, 10, 14 and 15: the typed tags' migration, how an entry reads its settings). Left: #2678, #2768.** The reasoning is in the issues and PRs that decided and did it.

Every item is now in a principle (item 13, the hints' stage, goes with item 5). Kept partly folded until the citations of D46 across the repository (about 300, in code, tests, diagnostics and the cells core's docs) are rewritten to principle ids; item 8 stays below until then.

8. **Pieces of text are math unless `type` says otherwise** (decided, option (a)): the rule a
   `<repeat>`'s `for`, `<select>`'s and `<answer>`'s sugar use (D45 decision 7), so DoenetML keeps
   one rule for values to show or compute with. `<list>1, 2, 3</list>` is a math list showing
   `1, 2, 3`. Detecting numbers was rejected: numbers are floating point, so `1/3` would turn into
   `0.3333…`, and the display would flip as a piece changed (`1/2, 3` showing `0.5, 3`, then
   `1/2, 3, x`). `type="number"` asks for numbers.
   **Amended December 2026, on review of #2758: the same for the tags that compare or count
   items.** `<sort>`, `<shuffle>`, `<sortIndices>`, the counting operators (`<tally>`, …) and the
   list-index operators (`<indexOf>`, `<argMin>`, `<argMax>`, `<searchSorted>`) read text pieces
   as maths unless `type` says otherwise, replacing their own "numbers, else texts" reading
   (`inferTypeFromStrings`). On `main` that reading made `<sort>10 9 x</sort>` the texts
   `10, 9, x`, `<sort>(3,4) (1,2)</sort>` strings, and `<indexOf target="b">a b c</indexOf>` `0`
   (the target a math, the items texts). As maths they are `9, 10, x`, tuples, and `2`; maths with
   no numerical value are ordered by their text, so `<sort>b a c</sort>` is still `a, b, c`.
   Words need `type="text"`, as in a `<list>` (`<sort>banana apple</sort>` as maths shows
   `a p p l e`). The converter (#2457) writes `type="text"` where 0.7 read the pieces as texts.
   **How maths compare** (decided December 2026, on review of #2765), pair by pair, for ordering
   and equality alike, so no item changes how two others compare: two values that both have a
   numerical value compare by value (a `<number>` and a `<math>` alike, D44: `1/2` equals `0.5`
   and comes before `1`); when only one has, it comes first and they differ; when neither has,
   they compare by their text, as the author sees it (not math-expressions' sort key, which
   orders terms within an expression). Ties keep their written order. A tally's `categories`
   keep the items' type. **A blank equals nothing** (VALUES-1.2), by text included, so two blanks
   never match (`<indexOf target="x²">x² y</indexOf>` is `0`: `x²` doesn't parse, so both are
   blanks); `matchBlanks` stays an `<answer>`'s own exception. **A value holding a blank goes
   after every other value**, in the order written, in `<sort>`, `<sortIndices>`,
   `<argMin>`/`<argMax>`, `<searchSorted>` and a tally's categories (`<sort>a+＿ b</sort>` is
   `b, a + ＿`). **A blank takes no part in what `<argMin>`, `<argMax>` and `<searchSorted>` compute**
   (decided December 2026, #2768 item 1): they skip blank items and `NaN`, as a `<searchSorted>`
   target that takes no part in the ordering gives `0` (D66 decision 5); the position still
   counts them (`<argMax>1 ＿ 3</argMax>` is `3`); with every item blank, the result is missing,
   with an info while it lasts (DIAGNOSTICS-2.2). Blanks sorting last is a display order, kept by `<sort>`
   and `<sortIndices>`. **Done by #2765**, the whole amendment (`inferTypeFromStrings` removed). Leftovers #2768 (a blank in `<argMin>`/`<argMax>`, an invalid `type` on `<indexOf>`, a copy changing a sort's `type`).

## D47. Decisions from the review of #2571–#2576 (November 2026)

**Folded into VALUES-1.4 (decisions 3 and 4: a boolean is not a number and a number is not a boolean where a value is read, a mix is a blank with a warning, `convertBoolean` and a comparison are the ways to ask, `credit` takes a boolean), REFERENCES-2.2 (decisions 3 and 4 for a tag made by `extend`: an error suggesting `<number convertBoolean>` or a comparison), CHOICES-2.9 (decision 1: a `<variantControl>` attribute that can't be honored is an error at it, with a fallback) and REFERENCES-1.7 (decision 2: an `<award>` uses its last `<when>`). Left: #2580, #2854.** The reasoning is in the issues and PRs that decided and did it.

## D48. Decisions from the review of #2591 (November 2026)

**Folded into NAMES-1.5 (decision 1: a child written in a copy doesn't see the source's `valueName`; the copy writes its own) and COPIES-2.4 (decision 2: a tag that makes its own content is made only from its own kind, one error however the source is written). Left: #3233.** The reasoning is in the issues and PRs that decided and did it.

## D49. Decisions from the review of #2595 (November 2026)

**Folded into VALUES-2.6 (a point takes each coordinate from `x`/`y`/`z`, then `coords`, then its content; content they override entirely is a warning; content of unknown size gives as many coordinates as its value has; the point is blank only when a coordinate it uses is). Left: #3210.** The reasoning is in the issues and PRs that decided and did it.

## D50. Decisions from the review of #2597 (November 2026)

**Folded into SAVING-2.4 (an input that isn't being edited shows its edit entered: at a reload, shown again, hidden or disabled, in a `copyWithState`; under `readOnly` with nothing saved). Left: #3196.** The reasoning is in the issues and PRs that decided and did it.


## D51. Tag, attribute and property names are case-sensitive (decided, Tier 1; November 2026)

**Folded into NAMES-1.1 (decisions 1 and 2: tag, attribute and property names are matched exactly, a tag with `copy` or `extend` too, with a suggestion; an attribute in another case is applied with a warning for one release) and ATTRIBUTES-1.1 (decision 3). Left: #2627 (the warning becomes an error in a later release).** The reasoning is in the issues and PRs that decided and did it.

## D52. Decisions from the review of #2603 (decided, November 2026)

**Folded into TYPES-2.2 (decision 1: a missing response has its entry's type), TYPES-2.1 (decision 2: a property made into points or vectors has that type) and COPIES-1.2 (decision 3: a `copyWithState` of an `<answer>` may add children, and is an answer of its own whose credit is its source's until submitted). Left: #2646.** The reasoning is in the issues and PRs that decided and did it.

## D53. Decisions from the review of #2569 (PR 23; decided, November 2026)

**Folded into LISTS-2.2 (decision 1: a sort or shuffle only reorders, and a point keeps its dimension) and LISTS-1.6 (decision 2: `⟨ ⟩` are brackets). Left: #2569.** The reasoning is in the issues and PRs that decided and did it.

## D54. `<updateValue>` reads `newValue` as its target's type (decided, Tier 1; November 2026)

**Folded into ACTIONS-1.3 (`newValue` read as the target's type, decided at load, with the errors for targets of several types and a disagreeing `type`) and ACTIONS-1.2 (a target that can never take a change is a warning). Left: #2706, #3178, #3190.** The reasoning is in the issues and PRs that decided and did it.

## D55. An answer's type comes from its input (decided, Tier 1; November 2026; done by #2648)

**Folded into ANSWERS-1.3 (the input decides the answer's type, the awards' typed content when there is none, and whether the answer adds an input is decided at load). Left: #2764, #2580.** The reasoning is in the issues and PRs that decided and did it.

## D56. A section's own number is a number; `sectionNumber` stays a text (decided, Tier 1; November 2026; done by #2635)

`sectionNumber` is the label shown: a `<section>` in a `<section>` includes its parent's number,
so it is `"2.3"` (`enumeration.join(".")` in `SectioningComponent.js`). It can't be a number:
section 2.10 follows 2.9, but the number 2.10 is less than 2.9. So `$s.sectionNumber > 2` is
never true, silently (#2623 item 8).

**Decided:**
1. `sectionNumber` stays a text, the label shown.
2. A new public property, **`ownNumber`**, is the section's own position as a number: 3 for
   section 2.3, 2 for top-level section 2, missing for an unnumbered section (VALUES-1.2). A list item,
   `<problem>`, `<part>` and every other component numbered the same way gets it too.
3. `enumeration` (the parts, `[2, 3]`) stays internal.
4. The type-mix warning for ordering a text against a number (#2623 item 8, if decided) suggests
   `ownNumber` when the text is a `sectionNumber`.

## D57. A circular dependency thrown while the document loads becomes a located `e0005` (decided, Tier 2; November 2026; done by #2625)

**Folded into DIAGNOSTICS-2.5; the backstop itself is a Tier 3 note in diagnostics.md. Left: #3071.** The reasoning is in the issues and PRs that decided and did it.

## D58. Ordering a text against a number is a type mix (decided, Tier 1; November 2026)

**Folded into VALUES-1.4 (ordering a text against a number can never hold: `false`, with a warning).** The reasoning is in the issues and PRs that decided and did it.

## D59. A name or property after a collection is the collection's own (decided, Tier 1; November 2026; done by #2636)

**Folded into LISTS-2.3 (decisions 1, 4, 6, 7 and 8), LISTS-1.3 (decision 3), CHOICES-1.8 (decision 2) and ACTIONS-1.4 (decision 5). Left: #2652, #2674.** The reasoning is in the issues and PRs that decided and did it.

## D60. Compound attribute and property names are camelCase (decided, Tier 1; November 2026; done by #2632)

**Folded into NAMES-2.2 (a name made of several words is camelCase).** The reasoning is in the issues and PRs that decided and did it.

## D61. Decisions from the review of #2625 (decided, November 2026)

**Folded into DIAGNOSTICS-2.5 and NAMES-1.7.** The reasoning is in the issues and PRs that decided and did it.

## D62. Decisions from the review of #2628 (decided, November 2026)

**Folded into DIAGNOSTICS-2.8 (decision 1: an attribute written twice is a warning at the second, the first kept), NAMES-1.1 and TYPES-2.5 (decision 2: a value naming a tag or a property is a name, matched exactly). Left: #2647.** The reasoning is in the issues and PRs that decided and did it.

## D63. A type, tag or property named in an attribute is written literally (TYPES-2.5; November 2026)

**Folded into TYPES-2.5 (a type, tag or property named in an attribute is written literally, and is a tag name matched exactly; the three `type`s that choose a kind are its exception). Left: #2647.** The reasoning is in the issues and PRs that decided and did it.

## D64. A collection keeps its kind when a tag is made from it (decided, November 2026)

**Folded into REFERENCES-2.2 (a `<group>` made from a collection, a list included, is an error naming `<group>$r</group>` and `<repeat extend="$r"/>`).** The reasoning is in the issues and PRs that decided and did it.

## D65. The decisions waiting in #2509's table (decided, November 2026)

**Partly folded into ATTRIBUTES-2.4 (decision 1, and #2750 item 2: `fixLocation` through a property is refused), PROPERTIES-2.1 (decision 10), SAVING-2.5 (decision 3, with #2750 item 8: every event names its object by `rootName`, else its `stateId`; left: #3195), INTERACTION-2.4 (decision 2, with #2750 item 1: the first write wins per component), INTERACTION-1.4 (#2781 item 5: a drag whose writes disagree deforms the object, `rigid` keeps it whole; left: #2832) INTERACTION-1.1 (decision 6: an input bound by a reference child) and INHERITANCE-2.4 (#2750 item 3: a bare reference to a hidden input or answer is shown; with #2776, a reference to a named copy is hidden as the copy is) and VALUES-2.7 (decision 5) and CHOICES-1.5 (#2781 items 1 and 2, under decision 3: a scalar tag of a name the branches type differently is an error, as the bare form is; a number beside a math is one type) and CHOICES-1.8 (decision 7).** The rest is left for its family's fold.

Each follows the recommendation in #2509, except where noted.

1. Folded into ATTRIBUTES-2.4: a change to a reference's `fixed` lands on its source, unless the
   reference writes its own; a `copy` has its own; through a property or a list entry it is refused.
2. Folded into INTERACTION-2.4: a drag writing one value twice, the first write wins.
3. **An event's identity across a reload** (#2365, D30): a component with no root name is reported
   by its `stateId`.

   Decisions 1–3 **done by #2742**: a property reference or a type-changing `extend` of a
   property or entry refuses a write to `fixed`, and a type-changing `extend` of a component
   passes it to the source; the first write wins for points, repeats made a list and the
   rectangle (#1510); an unnamed answer's `rootName` is its `stateId`. Leftovers #2750.

   **Decided December 2026 (#2781 items 1–4):** a scalar tag of a name the branches type
   differently is `e0094`, as the bare form and list tags are (D74 item 4, REFERENCES-1.2; CHOICES-1.5's `e0066`
   is for other tag changes); a `<number name="x">` beside a `<math name="x">` in branches is one
   type, the widest (D44), as collections are; a `<row>` written in a `<setup>` keeps its tabular
   kind when a `<matrix>` references it (TYPES-2.1), the message suggesting a `<matrix>` in the setup;
   a titled block inside a titled block is numbered within it (D66 decision 16). Items 1 and 2's
   scalar-tag wording was then refined by #2779 (`e0066` naming the branches for an item). Items 1–4
   **done by #2790** (closing #2781): a scalar tag of such a name is `e0094`; a number beside a math
   is one type, also for what a one-shown-thing shows (`<math extend="$cc"/>`); the setup row's
   `w0107` says why. Item 5 **done by #2795** (INTERACTION-1.4, with shapes that keep their shape); leftovers #2800, done by #2829 (leftovers #2832). Item 5: INTERACTION-1.4
   (amended): a drag whose writes disagree deforms the object; `rigid` keeps it whole.
   **Done by #2776** (closing #2750, items 3, 4, 11 carried to #2781): the first write wins in
   every graphical component (each inverse writes in reverse order; `<math>`'s too); `fixLocation`
   through a property is refused; a reference to a named copy is hidden as the copy is; the
   sectioning Cypress tests follow D66 decision 16.

   **Decided December 2026 (#2750 items 1–3, 8):**
   - **The first write wins per component** for now: the polygon, polyline and every other
     component writing coordinates to one value order their inverses so the first write lands
     last. A core-wide rule waits for the cells core, where a drag's writes are one transaction.
   - **`fixLocation` through a property reference is refused**, as `fixed` is (decision 1): a
     property is a value, not the component. `disabled`, `hidden` and `draggable` are unchanged.
   - **Every event gets a stable identity** (`rootName`, else the `stateId`) **and a field naming
     its kind of object** (`answer`, `section`, `document`), so doenet.org records answers by
     kind. A host change, low priority; until then section and document events stay as they are.
   - **A bare reference to a hidden input or answer is shown** (D9's exception): it is the
     input's value (REFERENCES-1.3), and a value reference is shown (PROPERTIES-1.1, D29 rule 4).
     `<mathInput extend="$mi"/>`, the input again, is hidden with it.
4. **Copy replacement ids derived from the sources' `stateId`s** (#2485 item 3): left to the new
   core.
5. Folded into VALUES-2.7: a text's own notation decides how it is read as math. Left: #2408.
6. Folded into INTERACTION-1.1: an input bound to a value is written with a reference child, by the
   converter and in messages; `bindValueTo` stays for a `<choiceInput>`.
7. Folded into CHOICES-1.8: a selection's options need not agree; only a reference that needs one type is checked.
8. **Showing a student's answer** (#2155) is a feature, deferred.
9. **The older count names on authored lists** (`numComponents`, `numPoints`, `numVertices`, …)
   are retired in favor of `numItems`, so that eventually every collection has the same names.
   As in D60, an old property spelling names nothing, with a suggestion of `numItems`.
10. Folded into PROPERTIES-2.1: a property with an attribute's name is the attribute's value,
    written or default (not every attribute has one; #3181 decided not to add them all).

Still open: D46 part 1 (since decided: one `<list>`), #2581 item 4
(`$slider.items` of a `from`/`to`/`step` slider).

## D66. Decisions from the sweep of older issues (decided, November 2026)

**Partly folded into PLACEMENT-1.3 (decision 18), ANSWERS-1.7 (decision 2), ANSWERS-1.5 (decision 14), ANSWERS' Tier 3 note (decision 15), INTERACTION-2.4 (decision 13) and INHERITANCE-2.4 (decision 1) and CHOICES-2.10 (decisions 11 and 12) and REFERENCES-2.2 (decision 17). Left: #2013, #2580, #2754, #2653.** The rest is left for its family's fold.

The sweep checked 121 older open issues against the principles on `main`. These were decided,
each following the recommendation except where noted:

1. Folded into INHERITANCE-2.4: a component's own `hide` carries to every reference to it (#246).
2. Folded into ANSWERS-1.7: an answer's `<label>` labels its one input; with several, a warning. Left: #2580, #2754.
3. **`$x{…}` is removed from the reference grammar** (#1910, #1911, #1858; changed from the
   recommendation): now, on the 0.8 branch, with no warning first. 0.7 has been out for a while,
   and the braces did nothing there either. The braces are then plain text. The docs examples
   that still use them are rewritten (#1857).
4. **The core decides what an author sees** (#1555): it warns of a tag placed where no parent uses
   it (DIAGNOSTICS-2.1, #1886). The schema's checks stay as an editor hint. (Core half done by #2726;
   the editor half stays on #1886.)
5. **`<searchSorted>` with a target that takes no part in the ordering gives `0`** (#1965), as
   `<indexOf>` does, with a warning at load for a literal target.
6. **`<number>` reads text as `<math>` does** (#1849; D44: one type): no JavaScript literals
   (`0x10`, `0b101`), and `1E3` only with `parseScientificNotation`.
7. **`<isNumber>` and `isnumber()` read the expression as written**, neither simplifying first
   (#1797).
8. **Operator words in a `<boolean>` are keywords**, read without case (#1326; D51 decision 3):
   `true AND true` is `true`. So are the tests `isblank()`, `isnumber()` and `isinteger()`
   (decided December 2026): `isBlank($x)` is `isblank($x)`, as the tags `<isBlank>`, … suggest.
9. **A one-value operator applies to each entry of a list and gives a list** (#1954; `<floor>`,
   `<abs>`, …), with lists of different lengths an error at load where known. A feature, after the
   type chain.
10. **A `<text>`'s value is trimmed and its runs of spaces collapsed** (#21), so value and display
    agree. Low priority.
11. Folded into CHOICES-2.10: variants named without `numVariants` take that many of the document's combinations, as unique variants do. Left: #2653.
12. Folded into CHOICES-2.10: a select whose options read another selection is allowed (CHOICES-2.1), and counted with it. Left: #2653.
13. Folded into INTERACTION-2.4: #1510 is #2257, the first write wins.
14. Folded into ANSWERS-1.5: a page with nothing to score has full credit.
15. Folded into ANSWERS' Tier 3 note: one `submitLabel`, its default depending on `showCorrectness`.
16. **Sections are numbered among themselves; titled blocks** (`<aside>`, `<definition>`,
    `<example>`, `<problem>`, …) **share one counter within their section**, as PreTeXt does
    (#1490, #1262).
17. Folded into REFERENCES-2.2: an angle can be made from a math, number or text, not a point or vector.
18. Folded into PLACEMENT-1.3: a declared attribute reads as a built-in attribute of its type.
    Left: #2013.

**Done so far:** decision 1 by #2746 (closing #246; no migration warning, by the user's
decision), decision 16 by #2749 (closing #1490); decisions 2 and 15 by #2671 (with #1874, #1873, #2097, #1853, #1279, #1565 from
the sweep); decision 14 by #2634 (closing #2630 and #388); decision 3 by #2725 (closing #1910,
#1911, #1858, #1857): a `{…}` after a reference is text, so `$x{z}` shows `7{z}`, and the v0.6
upgrade still turns the braces into the element form. No hint is added for a `{` after a reference (December 2026): the braces didn't work properly in 0.7, so no 0.7 document relied on them. Also from the sweep, by #2724: #1958,
#1959 (the `<randomizedTextList>` deletion), #2207, and #1957's load failure (DIAGNOSTICS-2.5).

Also from the sweep: 34 issues were closed as fixed, superseded or duplicates (with #2156, answered
by D65 decision 7), and the rest still broken were scheduled in #2509 (PRs 51–60) under rules
already decided.

## D67. Decisions from the leftovers of #2648, #2650 and #2651, and `$slider.items` (decided, November 2026)

**Partly folded into ANSWERS-1.3 (decisions 2–5), VALUES-1.4 (decision 1: `convertBoolean` counts every boolean) and VALUES-2.6 (decisions 6 and 7: a vector takes the point's order; a written `xs` ranks with `coords`). Left: #2647.** The rest is left for its family's fold.

Each follows the recommendation in its issue.

1. Folded into VALUES-1.4: `<number convertBoolean>` counts every boolean in its expression.
2. Folded into ANSWERS-1.3: an answer's `type` is matched exactly, after trimming. Left: #2647.
3. Folded into ANSWERS-1.3: where award content is both of another type and a boolean–number mix, the one warning is the type's.
4. Folded into ANSWERS-1.3: a warning about a reference names its value.
5. Folded into ANSWERS-1.3: a `type` that names no type is a warning at `type`.
6. Folded into VALUES-2.6: a vector takes the point's order.
7. Folded into VALUES-2.6: a written `xs` ranks with `coords`.
8. **`$slider.items` of a `from`/`to`/`step` slider is the values it steps through** (#2581 item
   4), as a list, as it is for a slider given its items. It can then take an index (#2581 item 5).

Decisions 6 and 7 **done by #2730** (closing #2655): also, a copy's written content replaces the
source's coordinate attributes (D78 decision 2), and a value passed to a module replaces its
default's whole value (PLACEMENT-1.3). Leftovers #2737; #2655 items 3–4 wait for the cells core.

## D68. A text is never read as a boolean; a comparison decides one (decided, November 2026)

**Folded into VALUES-1.4 (decisions 2–4) and REFERENCES-2.2 (decision 1: a `<boolean>` made from a text, or what stands in as one, is an error suggesting `<boolean>$t = true</boolean>`).** The reasoning is in the issues and PRs that decided and did it.

## D69. A component becomes only what it stands in as (decided, November 2026)

**Folded into REFERENCES-2.2 (a component is made into what it stands in as and no further, a further conversion an error naming the property, the same reading in a value tag's content a blank with a warning; an `<angle>` is a math, made only from a value; a tag is made from a value only by the table's pairs). Left: #2854.** The reasoning is in the issues and PRs that decided and did it.

## D70. A comparison with a missing operand is missing (decided, November 2026; revises D40; reversed by D88)

**Folded into VALUES-1.3, which states the rule that reversed it: a comparison with a blank operand is `false`, and a boolean is never blank.** The reasoning is in the issues and PRs that decided and did it.

## D71. A container's extend can present more; a value's or object's can't (decided, November 2026; REFERENCES-1.9)

**Folded into REFERENCES-1.9 (an extend shares its source's state and can be presented differently; a value's or object's extend can't add children, a container's can, and its own presentation properties are its own; a list's and a `<spreadsheet>`'s extend adds, and a list made from any collection; a matrix's `<row>` can't), REFERENCES-1.6 (what an extend adds comes after the source's) and COPIES-1.10 (item 8: a list's copy adds the entries written in it). Left: #2804.** The reasoning is in the issues and PRs that decided and did it.

## D72. A one-shown-thing is not a collection: no item index, no `numItems` (decided, November 2026)

**Folded into CHOICES-1.8 (a `<conditionalContent>` and a selection that picks one stand for what they show: an index reaches into it, no `numItems`, one definition from what is written) and CHOICES-1.5 (a group of one component stands for it in the every-branch rule). Left: #2674 (`$cc.numItems` is a warning).** The reasoning is in the issues and PRs that decided and did it.

## D73. A wrapper or conditional with nothing to show shows nothing (decided, November 2026)

**Folded into VALUES-1.2 (an empty `<group>`, an empty case that is shown and a `<conditionalContent>` with no case shown show nothing, by reference too; a tag made from one is a blank).** The reasoning is in the issues and PRs that decided and did it.

## D74. A reference whose meaning depends on the branch shown is an error (decided, November 2026)

**Folded into CHOICES-1.5 (a name some branch lacks, or declares with another type, and an index into branches that don't hold one component of one type, are errors at load, bare or on a tag; a collection's type is "a collection of T"). Left: #2686, #2851, #2796.** The reasoning is in the issues and PRs that decided and did it.

## D75. A reference the DoenetML proves can never give anything is an error (decided, November 2026)

**Folded into DIAGNOSTICS-2.7 (the errors) and DIAGNOSTICS-2.5 (a tag holding one is made with a blank). Left: #2674, #2857.** The reasoning is in the issues and PRs that decided and did it.

## D76. An invalid attribute is an error; an attribute ignored in deference to another is a warning (decided, November 2026)

**Folded into DIAGNOSTICS-2.8 (the attribute rules) and DIAGNOSTICS-1.2 (the box). Left: #2825.** The reasoning is in the issues and PRs that decided and did it.

## D77. A `<group>` is made only from a composite (decided, November 2026, in #2670's review)

**Folded into REFERENCES-2.2 (a `<group>` made from one component that isn't a composite, or from a property or entry, is an error naming `<group>$m</group>` and `<math extend="$m"/>`).** The reasoning is in the issues and PRs that decided and did it.

## D78. Decisions from the leftovers of #2670 and #2672 (decided, November 2026)

**Folded into COPIES-1.10 (decision 2, with #2707 item 1: a value's copy replaces its content; a tag holding like things adds), COPIES-2.4 (decision 1 for a copy), REFERENCES-1.9 and REFERENCES-2.2 (decision 1 for an extend: a tag that makes its own content is made only from a reference that always names the same written tag of its kind) and REFERENCES-2.2 (decision 3: an `<angle>` reads a text as a math). Left: #2686.** The reasoning is in the issues and PRs that decided and did it.

## D79. An index into a list reads one entry, not the whole list (decided, November 2026; revises #2513's edge)

**Folded into NAMES-1.7 (an index into a list reads the entry it names and the entries before it that decide its place, so an entry may read an earlier entry of its own list). Left: #2699.** The reasoning is in the issues and PRs that decided and did it.

## D80. An index after a property selects the entries of its value (decided, November 2026; generalizes D27; done by #2844)

**Folded into NAMES-1.3 (an index after any property selects the entries of its value, also after an alias of an array's entry; a change through it changes that entry) and ANSWERS-1.2 (item 5: an answer's one response is a response, not a record). Left: #2853, #2674.** The reasoning is in the issues and PRs that decided and did it.

## D81. A math is one value; several values are a `<list>` (decided, November 2026, on review of #2708)

**Folded into LISTS-1.7 (decisions 1, 2, 3 and 5: a math is one value, several values are a `<list>`, `<mathInput list>`, a function given a list), ANSWERS-1.8 (decision 4) and LISTS-2.9. Left: #2747, #2764.** The reasoning is in the issues and PRs that decided and did it.

## D82. Brackets around a list (decided, November 2026, on review of #2708)

**Folded into LISTS-2.9 (a list in brackets is its items written there; an empty list and a list of one; `{$l}` is the set written out; LaTeX brackets only where LaTeX is read) and LISTS-1.1 (`displayWithCommas` doesn't change it).** The reasoning is in the issues and PRs that decided and did it.

## D83. `type` on a `<list>` names a value type, an object tag, or `content` (decided, December 2026)

**Folded into LISTS-2.8 (`type` names a value type, an object tag or `content`; integer, number and math are one type, so no `type="integer"`).** The reasoning is in the issues and PRs that decided and did it.

## D84. An answer's responses are a record, reached by name (decided, December 2026)

**Folded into ANSWERS-1.2 (the responses are the inputs, reached by the path to their input; the singular with one response; every input written in the answer), TYPES-2.2 (decision 7) and TYPES-2.5 (decision 9). Left: #2756, #3192.** The reasoning is in the issues and PRs that decided and did it.

## D85. A list is set as a whole, by an action or a bound input (decided, December 2026; #2689)

**Folded into ACTIONS-1.4 (decisions 1 to 4, 7 and 8 for an action), ACTIONS-1.5 (the list actions follow decision 3), INTERACTION-1.7 (decisions 2, 3, 5, 7, 8 and 9 for a bound input) and INTERACTION-1.6 (decision 6, an object's dimension, and its level when refused). Left: #3178.** The reasoning is in the issues and PRs that decided and did it.

## D86. A cascade step's own `aggregateScores`, and a section's title color (decided, December 2026; #2757)

**Folded into ANSWERS-1.5 (a section with nothing to score is complete; `colorCorrectness="false"` turns off its title's completion color). Left: #2757.** The reasoning is in the issues and PRs that decided and did it.

## D87. What a style number means for text: style 0 is the page's text (decided, December 2026; #2695)

**Folded into INHERITANCE-1.5 (style 0 is the page's text and the default of everything but graphical objects; the nearest enclosing `styleNumber` wins; a label takes its object's style) and inheritance.md's Tier 3 note on styles (every component obeys its style; style 1's text color; text size; palettes). Left: #2695.** The reasoning is in the issues and PRs that decided and did it.

## D88. `＿` is one value, "no usable value", and logic over it is two-valued (decided, December 2026; reverses D70)

**Folded into VALUES-1.2 (decision 1: `＿` is one value, "no usable value"; decision 4: the cause is reported by DIAGNOSTICS-2.2), VALUES-1.3 (decisions 3 and 9: a blank equals nothing, logic over it is two-valued, each negated relation is the negation of its relation), VALUES-2.4 (decision 10: an empty text is the empty string), VALUES-2.5 (decisions 5, 7 and 8: `<isBlank>` and `valueOnBlank` act on a value that is wholly blank), ANSWERS-1.9 (decision 2) and ANSWERS-1.2 (decision 6). Left: #2830, #2581.** The reasoning is in the issues and PRs that decided and did it.

## D89. A set answer: a lone value never matches a set, and duplicates count only as written (decided, December 2026; #2792)

**Folded into ANSWERS-1.6 (a lone value never matches a set, in every comparison; sets compare as sets, except under `symbolicEquality`) and its Tier 3 note (counting a set's elements). Left: #2830, #2818.** The reasoning is in the issues and PRs that decided and did it.

## D90. Point and vector lists take each other's items, by the single tag's rule (decided, December 2026; #2824)

**Folded into LISTS-2.10 (a list of points takes vectors and a list of vectors points, entry by entry; points and vectors with no `type` are an error). Left: #2824.** The reasoning is in the issues and PRs that decided and did it.

## D91. The editor follows the principles: autocomplete, help, and what it shows as a document is edited (decided, December 2026; #2836)

**Why.** Since #2752 an answer's responses are fields reached by name (D84), but autocomplete
offers none after `$a.submittedResponses.`, and help on `$a.submittedResponses.x` says "Help for
multi-part references like $a.b.c is not yet supported". Help on `<module copy="$m">` doesn't list
the attributes `m` declares, though autocomplete offers them. A declared module attribute is
flagged after every edit until the viewer updates (#2786). No principle said what the editor
should offer, so none of this could be audited.

**Decided:**
1. **A new family, EDITOR (`editor.md`, Tier 2):** autocomplete offers what the DoenetML accepts
   there, no more and no less (EDITOR-2.1); the editor reads the core's resolution (EDITOR-2.2, as D45
   item 2 already says for types); help covers everything autocomplete offers, at every depth
   (EDITOR-2.3); help on something with members lists them (EDITOR-2.4); editor text follows the
   author-facing words (EDITOR-2.5); the editor follows the text, not the viewer's last update
   (EDITOR-2.6). Tier 2: they govern authoring, not what a document computes.
2. **What the editor shows comes from three sources:** the parser, schema and Rust resolver; what
   the core decides at load (in `convertNormalizedDast`, before any component is created); and
   what depends on values. The first two follow each edit, if the load phase is fast enough to
   repeat after each pause in typing (#2838 measures it first; otherwise the cells core). The
   third comes from the viewer's last run until the cells core.
3. **Text invalid only while being typed:** a diagnostic at the token being typed waits for a
   pause; an unfinished tag doesn't take over the rest of the document, which keeps the last
   parse without errors there. The viewer still shows every error as a box (DIAGNOSTICS-1.2).

Issues: #2838 (the core's resolution in the language server, measured first), #2839 (an answer's
response fields), #2840 (help for every chain, a module copy's tag), #2841 (a conformance test),
#2842 (typing). Tracking: #2836. Related: #2786, #1555.

**Decided December 2026:** a list has no property giving its item type. The type is literal and
fixed at load (TYPES-2.5, D83), so no DoenetML acts on it; help on a list names it instead, written
or inferred (EDITOR-2.3, #2840).

## D92. `asList` becomes `displayWithCommas`, a display setting only (decided, December 2026)

**Folded into LISTS-1.1 (decisions 1, 3, 4 and 5: `displayWithCommas`, a display setting only; `asList` read with a deprecation warning; the `<asList>` tag gone) and PLACEMENT-1.1 (decision 2). Left: #2845, #2747.** The reasoning is in the issues and PRs that decided and did it.

## D93. Lists are one-dimensional for now, and the forms that would make a list of lists are errors (decided, December 2026)

**Folded into LISTS-2.11 (lists are one-dimensional; the forms that would make a list of lists are errors at load). Left: #2847. Open: #2846.** The reasoning is in the issues and PRs that decided and did it.
