# Placement: content sits where its tag is written

Content a tag produces appears where the tag is written, and the tags that are mostly that rule:
`<group>`, `<module>`, `<setup>` and `<solution>`. Lists, repeats and choices have their own
documents: [lists.md](lists.md), [repeats.md](repeats.md), [choices.md](choices.md).

Part of the [DoenetML principles](README.md). `PLACEMENT-1.n` are Tier 1, author guarantees;
`PLACEMENT-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case in [cases/placement.json](cases/placement.json), run on the JavaScript
core and the cells core. A result reads "shows" for what the rendered document shows, "box" for an
error box, `[…]` for an input's value and `＿` for a blank. A diagnostic is given by its level and
the text it marks; its code is today's, and a maintainer may change it (DIAGNOSTICS, Tier 3).

These principles are stated tag by tag, by what each tag shows ("a repeat shows its content once
per item, where the repeat is written"), so that each can be taught with its own tag. No author
needs a word for the tags that show content made from what is written in them.

---

### PLACEMENT-1.1: content a tag produces appears where the tag is written

**Rule.** What a `<group>`, `<module>`, `<repeat>`, `<select>`, `<conditionalContent>`, `<collect>`
or `<sort>` shows appears where the tag is written, in the order written, and the tag around it
reads it as if it had been written there: a `<p>` shows it, a `<math>` reads it as part of its
expression, a `<list>` as its items. That holds whatever the tag holds and wherever it is, also
inside a tag that reads its content as one value. An attribute that sets how a tag shows its
content (`asList`, to be named `displayWithCommas`) never changes that value: a `<group>`'s value
is its content, with or without commas.

**Examples.**
| Written | Result |
|---|---|
| `<p>a<group><text>b</text> <math>x</math></group>c</p>` | shows `ab xc` |
| `<math>1 + <group>2 3</group></math>` | shows `1 + 2 3`: the product `2 * 3`, added to 1 |
| `<math>1 + <select><option><math>2</math></option></select></math>` | shows `1 + 2` |
| `<math>(<repeat for="1 2 3" valueName="v">$v</repeat>)</math>` | shows `(1, 2, 3)` |
| `<list type="number"><repeat for="1 2" valueName="v"><number>$v</number></repeat> 5</list>` | shows `1, 2, 5` |
| `<booleanInput name="b"/><p>a<conditionalContent><case condition="$b"><text>b</text></case></conditionalContent>c</p>` | shows `[false] ac`; checking `b` shows `[true] abc` |
| `<math>(<group asList><math>x</math><math>t</math></group>)</math>` | shows `x t`, the product, as without `asList` |

**Exceptions.**
- Several items that a tag repeats, picks or gathers are a list: they show with commas, and in a
  `<math>` outside brackets a list is a blank: LISTS-1.1.
- In a `<list>`, a `<sort>` or a `<shuffle>`, a `<group>` of several components is one item, not
  its components: LISTS-2.5.
- A `<setup>` shows nothing, wherever it is written: PLACEMENT-1.4.
- Which names inside such a tag can be reached from outside it: NAMES-1.4, CHOICES-1.5.

**Related.** PLACEMENT-1.2, PLACEMENT-1.4, LISTS-1.1, LISTS-2.4, LISTS-2.5, VALUES-1.1.

**Status.** Known violation: #2747 (`asList` makes a `<group>` in a `<math>` a list).

### PLACEMENT-1.2: a `<group>` is its children

**Rule.** A `<group>` shows what is written in it, in its place, and adds nothing of its own:
no box, no line, no value but its content. `rendered="false"` withholds its children while it
holds; when it no longer does, they come back as they were, with what the reader entered in them.
An `extend` of a group shows the same children again, and children written inside the extend come
after them.

**Examples.**
| Written | Result |
|---|---|
| `<group name="g"><text>a</text></group><group extend="$g"><text>b</text></group>` | shows `a a b` |
| `<booleanInput name="r"/><group rendered="$r"><p>a</p></group><p>b</p>` | shows `[false] b` |
| `<booleanInput name="r" prefill="true"/><group rendered="$r"><mathInput name="mi"/></group>` | shows `[true] []`; typing `5` into `mi` shows `[true] [5]`; unchecking `r` shows `[false]`; checking it again shows `[true] [5]` |

**Exceptions.**
- A group holding one component stands for it; an empty group shows nothing, bare or by
  reference; a group made from a component that isn't a group is an error: LISTS-2.4.
- Commas between a group's items: LISTS-1.1.
- What an extend of another tag may add: REFERENCES-1.6, REFERENCES-1.9.

**Related.** PLACEMENT-1.1, PLACEMENT-1.3, LISTS-2.4, REFERENCES-1.6, SAVING-1.1.

**Status.** Holds.

### PLACEMENT-1.3: a `<module>`'s attributes are parameters, set by a copy and not by an extend

**Rule.** A `<module>` is a group whose `<moduleAttributes>` declare its parameters: each
component written there is a default, and its name is an attribute of the module.
- **A copy sets them.** `<module copy="$m" item="banana"/>` makes the module again with `item`
  banana. A value supplied replaces the default's whole value, as content written in a copy
  replaces its source's: the default's other attributes (`displayDigits`) stay. A reference in a
  supplied value means what it means where the copy is written (NAMES-1.5).
- **A declared attribute reads as a built-in attribute of its type:** a boolean written with no
  value is `true`, and a number left empty is an error.
- **An extend can't set them.** It is the same module again, linked to its source, so a declared
  attribute written on it is an error, located on the extend, which shows the box in place of its
  content. Like a group's extend, it can add children, a name or `hide`.
- **To use a module several times, define it in a `<setup>` and copy it.** Each copy is written
  again: it has its own random choices. `copyWithState` repeats the source's choices and reader
  state; a declared attribute on it that reaches a choice inside gives a warning, and the source's
  choices stay.

**Examples.**
| Written | Result |
|---|---|
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module copy="$m" item="banana"/>` | shows `I like apple. I like banana.` |
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>$item</p></module><text name="fruit">pear</text><module copy="$m" item="$fruit"/>` | shows `apple pear pear` |
| `<module name="m"><moduleAttributes><point name="P" xs="1 2" displayDigits="2"/></moduleAttributes><p>$P</p></module><module copy="$m" P="(3.14159,4)"/>` | shows `(1, 2) (3.1, 4)` |
| `<module name="m"><moduleAttributes><boolean name="b">false</boolean></moduleAttributes><p>$b</p></module><module copy="$m" b/>` | shows `false true` |
| `<module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>$n</p></module><module copy="$m" n=""/>` | error at `n=""`: shows `1 1`, then a box |
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m" item="banana"/>` | error at the extend (`e0060`): shows `I like apple.`, then a box |
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m"><p>Me too.</p></module>` | shows `I like apple. I like apple. Me too.` |
| `<setup><module name="m"><moduleAttributes><number name="k">2</number></moduleAttributes><p><selectFromSequence from="1" to="$k" numToSelect="$k" sort/></p></module></setup><module copy="$m" k="4"/><module copyWithState="$m" k="4"/>` | shows `1, 2, 3, 4 1, 2`; a warning at the `copyWithState` (`w0186`), and an info at the `<selectFromSequence>` (`i0023`, its unique variants can't be counted) |

**Exceptions.**
- What a copy may change that an extend can't: COPIES-1.12, REFERENCES-1.9.
- An attribute the module doesn't declare is an error at the attribute: DIAGNOSTICS-2.8.
- A copy's own random choices, and `copyWithState`'s: COPIES-1.1, COPIES-1.3.

**Related.** PLACEMENT-1.2, PLACEMENT-1.4, COPIES-1.12, REFERENCES-1.9, NAMES-1.5, ATTRIBUTES-1.1.

**Status.** Known violation: #2013 (a declared boolean written with no value is `false`, and an
empty number is `NaN`, with no diagnostic).

### PLACEMENT-1.4: `<setup>` content exists and can be referenced, but is never shown

**Rule.** What is written in a `<setup>` is made, and a reference reaches it as it reaches
anything written, but the `<setup>` shows nothing where it is written, and adds nothing to the
tag around it.

**Examples.**
| Written | Result |
|---|---|
| `<setup><number name="n">5</number></setup><p>$n</p>` | shows `5` |
| `<p>a<setup><text>b</text></setup>c</p>` | shows `ac` |
| `<math>1+<setup><number name="n">5</number></setup>2</math>` | shows `1 + 2` |

**Exceptions.** An error inside a `<setup>` shows its box at the `<setup>`'s place: DIAGNOSTICS-1.2.

**Related.** PLACEMENT-1.1, PLACEMENT-1.3, DIAGNOSTICS-1.2.

**Status.** Holds.

### PLACEMENT-1.5: a `<solution>`'s content is not sent to the reader until revealed

**Rule.** Until a reader opens a `<solution>` (or the host shows it), what it holds is not sent to
the reader's page at all: it is not drawn, and it can't be found in the page.

**Examples.**
| Written | Result |
|---|---|
| `<solution><p>secret</p></solution><p>after</p>` | shows `after` |

**Exceptions.** How a host lets a reader open a solution (`solutionDisplayMode`) is the host's.

**Related.** SAVING-1.1.

**Status.** Holds.

---

## Tier 3

- **That a `<group>`'s or a `<solution>`'s content is not created** until it is first shown,
  rather than created and withheld. What an author sees is PLACEMENT-1.2's and PLACEMENT-1.5's.
- **A typed list tag reads a `<group>`'s components as its items:**
  `<numberList><group><number>1</number><number>2</number></group> 5</numberList>` is `1, 2, 5`.
  A `<list>` doesn't: there a group of several is one item (LISTS-2.5), so
  `<list type="number">` with the same content is an error. The typed list tags are being phased
  out.
- **How the JavaScript core builds these tags.** It splices what a tag produces into the tag's
  parent, and turns a `collect`, `sort`, `shuffle` or a repeat of single values into one list
  component when the result looks the same. The cells core does neither: it stamps what a repeat
  holds per scope, rebuilds on a count change (ADR 0004), and splits choices by timing (ADR 0009).
  Neither is something an author can tell apart (LISTS-2.2).

## Left for other families: `extend` and `copy` of repeats, choices and gathering tags

These notes belong to REFERENCES, COPIES, INHERITANCE, LISTS, REPEATS and CHOICES, and stay here
until those families are folded. A `<group>`'s and a `<module>`'s rows are PLACEMENT-1.2's and
PLACEMENT-1.3's.

| | `extend` | `copy` |
|---|---|---|
| Content | the same as the source (REFERENCES-1.9) | the source's DoenetML pasted (COPIES-1.1) |
| Content attributes (`for`, `to`, `numToSelect`, `condition`) | ignored, with warning w0168 | `to` on a repeat applies; `condition` on a conditionalContent applies to the case its sugar made, and `valueName`/`indexName` apply (#2542) |
| Children written inside | dropped, with warning w0169, except group and module, which append | **added to every iteration** of a repeat (#2212) |
| `hide` on the source | an `extend` of a hidden list or collect is hidden | a bare `$x` of a hidden list, group, repeat, select or conditionalContent is **shown**; of a hidden collect, hidden (D9) |

Each "but" in that table is an inconsistency. [decisions.md](decisions.md) D4 proposes a single
rule:

> A copy is the source's DoenetML pasted, then the attributes written on the copy override it.
> Children written inside are appended after the source's content.

D9 proposes that a reference to a hidden component is always hidden.

Evidence:
- `T/diagnostics/warningsInfos.test.ts:1144-1406`;
- `repeatIterationValues.test.ts:234`;
- `repeat.test.ts:623`;
- `repeatForSequence.test.ts:1491`, `:1523`;
- `select.test.ts:432`, `:2493`;
- `conditionalcontent.test.ts:1213`;
- `listcomponentcollections.test.ts:816`.

---

## Tier 3 candidates (lists, repeats and choices)

- **What was built.** Census and type checks: `repeatIterationValues.test.ts:387-468`, the
  `_repeatValueList` assertions and the guard list in `repeatValueLists.test.ts:836-920`,
  `repeatPointLists.test.ts:874`, `listcomponentcollections.test.ts:1263`, `:1283`.
- **Reuse and rebuild heuristics.**
  - `sort.test.ts:1096-1750` checks whether replacements are reused or rebuilt on a reorder,
    including a "more than half moved means rebuild" rule at `:1168`.
  - `compositeCommas.test.tsx:152` pins the exact range array.
- **Saved-state key formats:** `conditionalcontent_case_state.test.ts:385-478`, and the stateId
  prefixes in `shuffle`, `sort` and `collect`.
- **Evaluation order:** `conditionalcontent_case_state.test.ts:188`.
- **Forms that D13 and D22 ban** (names some branch lacks, or of different types), and the
  tests that assert a plain `$x` from outside finds nothing. #2281's
  `conditionalContentSelectInterfaceNames.test.ts` rewrites several of them:
  - `conditionalcontent.test.ts:272`, `:416`, `:670`, `:865`, `:1030`, `:1064`, `:1139`, `:1213`,
    `:1306`;
  - `select.test.ts:357`, `:432`, `:2897`.

  The tests of a non-literal `numToSelect` (`select.test.ts:283`, `:544`) are not in this list:
  they stay binding (CHOICES-1.1).

  PR #2281 already rewrites these in `conditionalContentSelectInterfaceNames.test.ts`.
- **Tests that state their own behavior is undesired:** `select.test.ts:2493`, `:2545`, `:2636`,
  which encode #246.
- **Regression pins for a loop bug:** `repeatForSequence.test.ts:2936`, `:3003` (#2319). They hold
  trivially under "state by index".
- **Known differences between the list and composite forms:** `repeatValueLists.test.ts:177`,
  `repeatPointLists.test.ts:271` (#2229, #2255).
- **Crash regressions** (`conditionalcontent.test.ts:1651`, `:1721`, `repeat.test.ts:2522-2609`):
  keep them only as "loads without error" smoke tests.

## Coverage gaps (lists, repeats and choices)

- Commas in math for repeat, select, collect and sequence.
- Iteration state when items change identity or `exclude` changes.
- A select or shuffle inside a case, and nested choices: a case inside a case, or a case inside a
  repeat inside a case.
- Attributes on a copy of a composite (`condition`, `valueName`).
- The extend warnings for collect, sort, shuffle, selectFromSequence and conditionalContent.
- The meaning of `fixed="false"` on a repeat is not documented on the reference pages (#2229).
