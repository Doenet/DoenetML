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

**Folded.** Every row was fixed, or is an issue: B1 is #3204; B3 is #3247; B7 is #3248; B37 is #3071 (DIAGNOSTICS-2.6). B2's symptom is gone (#2235, closed), B4 was fixed by #2397, and B25 (#2430) no longer reproduces.

---

## D1. Should a copy re-bind names outside the copied part where it lands? (affects the author model)

**Folded into COPIES-1.4 (a reference to the copied part names the copy's counterpart, by referent, not spelling) and COPIES-1.6 (a reference to outside the copied part keeps its referent, also through a copy of an `extend` and in repeat content). Left: #376 (the same for an `extend`, REFERENCES).** The reasoning is in the issues and PRs that decided and did it.

## D2. Which of the source's current state does a copy carry?

**Folded into COPIES-1.2 (an attribute written on a `copyWithState` decides over the carried state, including the reader's change to that attribute, and a `copyWithState` carries every change the reader made, attributes included). Left: #3243.** The reasoning is in the issues and PRs that decided and did it.

## D3. A copy of an authored value list is its DoenetML pasted (done, #2367)

**Folded into COPIES-1.1, COPIES-1.4, COPIES-1.13 and COPIES-1.2 (a copy of a list is its DoenetML pasted, like any other component), COPIES-2.1 (a copy of an extend of a list pastes what the extend names) and COPIES-1.5 (of a property, the values).** The reasoning is in the issues and PRs that decided and did it.

## D4. Children and attributes on an `extend` or `copy` of a composite

**Folded into COPIES-1.10 (children written inside a copy come after the source's), COPIES-1.12 (attributes written on a copy of a repeat or a `<conditionalContent>` apply) and REFERENCES-1.9 (on an extend of a tag that makes its content, an attribute that decides it and children written inside are errors; a `<group>`'s or `<module>`'s extend adds children). Decided in #3230: children inside a copy of a repeat go into every iteration (COPIES-1.10).** The reasoning is in the issues and PRs that decided and did it.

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

**Folded into PLACEMENT-1.1, EDITOR-2.5 and the docs-authoring guide (`.claude/skills/doenetml-docs-authoring/SKILL.md`). Left: #2588.** The reasoning is in the issues and PRs that decided and did it.

## D25. A table's title and a figure's caption take the first child, not the last

**Folded into REFERENCES-1.7 (of a child a component uses one of, the last written wins, including a table's title and a figure's caption). Left: #3245, #2580.** The reasoning is in the issues and PRs that decided and did it.

## D26. Which type changes may an `extend`, a `copy` or a `copyWithState` make?

**Folded into COPIES-2.2 (the same table decides `copy` and `copyWithState`; a composite that stands for one component is its content) and REFERENCES-2.2 (a different tag is allowed only between related types, decided at load; any other pair is an error at load whose message gives the clearer form). Left: #2646, #2727.** The reasoning is in the issues and PRs that decided and did it.

## D27. What may an index select?

**Folded into NAMES-1.3 (an index selects what a tag makes and the entries of a value, never a container's children; an input's value and `.value` index alike; a scalar has no entries) and REPEATS-1.2 (an index after a repeat selects an iteration; nested repeats take one index per level). Left: #2674, #1499.** The reasoning is in the issues and PRs that decided and did it.

## D28. Can "start from a passed-in value" work without `.value`?

**Folded into COPIES-1.7 (to start from another component's current value, use `initialValue` or copy its value). #3231 decided it as an `initialValue` attribute on the value tags, implemented in #3244.** The reasoning is in the issues and PRs that decided and did it.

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

**Folded into LISTS-1.3 (one thing, many things and wrappers, decided by the tag as written; `<functionIterates>` is many things and `<solveEquations>` one), LISTS-2.3 (a collection's own properties; decision 1 as D59 reverted it), LISTS-2.4 (a wrapper of several only holds its components) and LISTS-2.5 (a `<sort>` and a `<shuffle>` take one type). Left: #3241 (implementing #3225's decisions, folded into LISTS-1.3 and LISTS-2.3), #2569.** The reasoning is in the issues and PRs that decided and did it.

## D42. An award or a choice can only be copied (decided, Tier 1)

**Folded into ANSWERS-2.2 (an award or a choice can only be copied; `extend` and `copyWithState` are an error at load suggesting `copy`).** The reasoning is in the issues and PRs that decided and did it.

## D43. A reference inside an extend to something inside it means the extend's counterpart (decided, Tier 1; revises REFERENCES-1.8)

**Folded into REFERENCES-1.8 (a reference inside an extend to something inside it means the extend's counterpart; to something outside, what it means in the source; a `for` pointing outside is dropped). Left: #3236, #2537.** The reasoning is in the issues and PRs that decided and did it.

## D44. A repeat's `for` holds one type, decided at load (decided, Tier 1; done by #2600, closing #2567)

**Folded into REPEATS-2.1 (decisions 1, 2, 4, 5 and 6, and decision 3 for a repeat's `for`) and LISTS-2.5 (decision 3: integer, number and math are one type, the widest present, wherever one type is asked for). Left: #2569.** The reasoning is in the issues and PRs that decided and did it.

## D45. Every value a reference reaches has one type, decided from the DoenetML (decided, Tier 1)

**Folded into TYPES-1.1 (one type, from the DoenetML), TYPES-2.1 (a property's type, worked out at load), TYPES-2.2 (an answer's responses), TYPES-2.3 (an undecided type is an error at load), TYPES-2.4 (saved state) and TYPES-2.6 (plain text in a list, and a number beside a text). Left: #2646.** The reasoning is in the issues and PRs that decided and did it.

## D46. What a type is for a list, sort, shuffle or repeat: values, objects and content (decided; Tier 1)

**Folded into REPEATS-2.1 (in a repeat's `for`, several components held together are content), REFERENCES-1.11 (part 2 item 1 as amended: an input written as a tag is shown where it is written, never a value), LISTS-2.5 (part 2: values, objects and content, with integer, number and math one type; a written input is no item; item 8's comparison of values, blanks last), TYPES-2.6 (item 8 and its amendment: plain text is maths unless `type` says otherwise, in the tags that compare or count too), LISTS-1.8 (part 1, items 1–5, 12 and 16: one `<list>`, its type decided at load, every list typed, how it shows, `<ol>` and `<ul>`, the hints), LISTS-1.7 (item 9: a math is one entry), LISTS-2.8 (item 11, as D83 revised it) and lists.md's Tier 3 note (items 6, 7, 10, 14 and 15: the typed tags' migration, how an entry reads its settings). Left: #2678, #2768.** The reasoning is in the issues and PRs that decided and did it.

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

**Folded into PROPERTIES-1.4 (`sectionNumber` is the number shown, a text; `ownNumber` is the section's own place, a number, blank when it shows no number; ordering a `sectionNumber` against a number is a type mix whose warning suggests `ownNumber`).** The reasoning is in the issues and PRs that decided and did it.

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

**Folded into ATTRIBUTES-2.4 (decision 1), INTERACTION-2.4 (decision 2), SAVING-2.5 (decision 3, and every event names its object's kind; left: #3195), INTERACTION-1.4, INTERACTION-1.1 (decision 6), INHERITANCE-2.4, VALUES-2.7 (decision 5; left: #2408), CHOICES-1.5, CHOICES-1.8 (decision 7), LISTS-2.3 (decision 9: the older count names name nothing on a `<list>`) and PROPERTIES-2.1 (decision 10). Decision 4 (copy ids from the sources' `stateId`s) is left to the new core, #2485 item 3; decision 8 (showing a student's answer) is #2155. Left: #2832.** The reasoning is in the issues and PRs that decided and did it.

## D66. Decisions from the sweep of older issues (decided, November 2026)

**Folded into INHERITANCE-2.4 (decision 1), ANSWERS-1.7 (decision 2), DIAGNOSTICS-2.1 (decision 4: a tag placed where no parent uses it is a warning; the editor half is #1886), LISTS-2.12 (decision 5), VALUES-2.8 (decision 6), VALUES-2.9 (decision 7), VALUES-1.6 (decision 8), LISTS-1.9 (decision 9), VALUES-2.10 (decision 10), CHOICES-2.10 (decisions 11 and 12), INTERACTION-2.4 (decision 13), ANSWERS-1.5 (decision 14), ANSWERS' Tier 3 note (decision 15), PROPERTIES-2.2 (decision 16), REFERENCES-2.2 (decision 17) and PLACEMENT-1.3 (decision 18). Decision 3 (`$x{…}` removed from the grammar) was done by #2725. Left: #1965, #1849, #1797, #1326, #1954, #21, #2013, #2580, #2754, #2653.** The reasoning is in the issues and PRs that decided and did it.

## D67. Decisions from the leftovers of #2648, #2650 and #2651, and `$slider.items` (decided, November 2026)

**Folded into VALUES-1.4 (decision 1), ANSWERS-1.3 (decisions 2–5), VALUES-2.6 (decisions 6 and 7) and PROPERTIES-1.1 (decision 8: a slider's `items` are the values it steps through, a list an index reads). Left: #2647, #2581.** The reasoning is in the issues and PRs that decided and did it.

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

**Folded into EDITOR-2.1 (autocomplete offers what the DoenetML accepts, sound and complete), EDITOR-2.2 (the editor reads the core's resolution), EDITOR-2.3 (help at every depth; on a list, its item type, which no property gives), EDITOR-2.4 (help lists members), EDITOR-2.5 (author-facing words) and EDITOR-2.6 (the three sources, following the text, and text invalid only while typed). Left: #2786, #2838, #2839, #2840, #2841, #2842, #3239.** The reasoning is in the issues and PRs that decided and did it.

## D92. `asList` becomes `displayWithCommas`, a display setting only (decided, December 2026)

**Folded into LISTS-1.1 (decisions 1, 3, 4 and 5: `displayWithCommas`, a display setting only; `asList` read with a deprecation warning; the `<asList>` tag gone) and PLACEMENT-1.1 (decision 2). Left: #2845, #2747.** The reasoning is in the issues and PRs that decided and did it.

## D93. Lists are one-dimensional for now, and the forms that would make a list of lists are errors (decided, December 2026)

**Folded into LISTS-2.11 (lists are one-dimensional; the forms that would make a list of lists are errors at load). Left: #2847. Open: #2846.** The reasoning is in the issues and PRs that decided and did it.
