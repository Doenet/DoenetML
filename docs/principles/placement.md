# Placement: content sits where its tag is written

Content a tag produces appears where the tag is written, and the tags that are mostly that rule:
`<group>`, `<module>`, `<setup>` and `<solution>`. Lists, repeats and choices have their own
documents: [lists.md](lists.md), [repeats.md](repeats.md), [choices.md](choices.md).

Part of the [DoenetML principles](README.md). `PLACEMENT-1.n` are Tier 1, author guarantees;
`PLACEMENT-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

How the JavaScript core builds these tags, which the principles leave out:

A *composite* (`group`, `repeat`, `repeatForSequence`, `select`, `selectFromSequence`, `shuffle`,
`sort`, `collect`, `conditionalContent`, `module`, `setup`) produces content that stands where the
composite was written. A *value list* (`mathList`, `numberList`, `pointList`, `sequence`, …) holds
an array and presents it as one item per entry.

Main uses two mechanisms that authors should not be able to tell apart:
- **real composites**, which splice replacements into their parent
  (`W/core/CompositeExpander.ts:892`);
- **list components** (`W/components/abstract/ValueListComponent.js`). The `listForms.ts` and
  `repeatLists.ts` passes turn `collect`, `sort`, `shuffle` and single-value repeat templates
  into these whenever the result looks the same.

The cells core keeps neither mechanism. It stamps templates per scope, rebuilds on a count
change (ADR 0004), and splits choices by timing (ADR 0009).

**"Composite" is an implementation term, not an author concept.** The tags grouped here do
different jobs:
- grouping: `group`, `module`, `setup`;
- repeating: `repeat`, `repeatForSequence`;
- choosing: `select`, `conditionalContent`, `shuffle`;
- gathering: `collect`, `sort`.

That they all "replace themselves with their content" is how the current core works. Authors
should not have to think about it. The principles below are stated so that each can be taught
as part of its own tag ("a repeat shows its content once per item, where the repeat is
written"), without the category. D24 proposes how to present them.

---

### PLACEMENT-1.1: content a tag produces appears where the tag is written
This holds inside typed containers too. `<setup>` contributes nothing.

| Written | Result |
|---|---|
| `<math>1 + <group>2 3</group></math>` | `1 + 2 * 3` |
| `<numberList><group><number>1</number><number>2</number></group> 5</numberList>` | `[1, 2, 5]` |
| `<math>1+<setup><number name="n">5</number></setup>2</math>` | `1 + 2` |

Evidence: `T/tagSpecific/compositesInTypedContainers.test.ts`. Its header states the
principle, and it has one test per composite:
- `:41`, `:50`, group in math and in numberList;
- `:59`, `:68`, repeat and repeatForSequence in math;
- `:77`, select in math; `:86`, module in math;
- `:95`, shuffle in numberList; `:109`, sort in numberList;
- `:118`, collect in math;
- `:130`, `:139`, setup.

Gaps:
- Only `<math>` and `<numberList>` are tested as containers, not `<mathList>`, `<textList>`,
  `<pointList>`, `<text>` or `<boolean>`.
- `conditionalContent` and `sequence` are not in the file.

The one deliberate exception is LISTS-1.1: commas.

### PLACEMENT-1.2: a `<group>` is its children
- A group is its children.
- `rendered="false"` withholds them, and they return unchanged.
- Tier 3: that the children are not created until first rendered (`group.test.ts:800`).

### PLACEMENT-1.3: a `<module>`'s attributes are parameters, set by a copy and not by an extend
- A module is a group whose `<moduleAttributes>` are parameters.
- A **copy** can override them: `<module copy="$m" item="banana"/>`.
- An **extend** cannot. It shows the same content, linked to the source, and a module
  attribute written on it is an error, `doenet-e0060` (D32, #2409; `module.test.ts:1474`,
  `:1571`). Like a group's extend, it can add children, `hide` or a name.
- References in a supplied attribute resolve where the copy is written (NAMES-1.5).
- A supplied value replaces the default's whole value, as a copy's written content does (D78
  decision 2): with `<point name="P" xs="1 2"/>` in `<moduleAttributes>`, `P="(3,4)"` is
  `(3, 4)`, the default's coordinate attributes dropped and its other attributes
  (`displayDigits`) kept (done by #2730).
- A declared attribute acts as a built-in one of its type (D66): a boolean written with no
  value is `true`, and a number left empty is `e0072`. **Known violation** (#2013): the bare
  boolean is `false`, and the empty number `NaN` with no diagnostic.
- **`<module copy="$m" …/>` is the pattern for a module defined in `<setup>`** (D33): each use
  is written again, with its own random values. `<module copyWithState="$m"/>` repeats the
  source's draws and reader state (COPIES-1.3); an attribute on it that changes a nested choice
  gives a warning, and the source's choices win.
- **Known violation:** through 0.7, `copy` repeats the source's draws, so every `<module copy>`
  of one module shows the same values, and an attribute that changes a nested choice shows
  nothing (**[probe]**, `numToSelect="$k"`).
- Evidence: `module.test.ts:68`, `:539`, `:1606-1910`.

### PLACEMENT-1.4: `<setup>` content exists and can be referenced, but is never shown
- Its content exists and can be referenced, but is never shown.
- Evidence: `compositesInTypedContainers.test.ts:130`, `:139`.

### PLACEMENT-1.5: a `<solution>`'s content is not sent to the reader until revealed
- Its content is not sent to the viewer until revealed.
- Evidence: `solution.test.ts:221`, `:655`, `:692`.
- Tier 3: that the content is not *created* first (`:50`).

---

## `extend` and `copy` of groups, repeats, choices and gathering tags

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

## Tier 3 candidates (placement, lists, repeats and choices)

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
- **Lazy creation:** `group.test.ts:800`, `solution.test.ts:50`.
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

## Coverage gaps (placement, lists, repeats and choices)

- Typed containers beyond `<math>` and `<numberList>`, and commas in math for repeat, select,
  collect and sequence.
- Iteration state when items change identity or `exclude` changes.
- A select or shuffle inside a case, and nested choices: a case inside a case, or a case inside a
  repeat inside a case.
- Attributes on a copy of a composite (`condition`, `valueName`).
- The extend warnings for collect, sort, shuffle, selectFromSequence and conditionalContent.
- The meaning of `fixed="false"` on a repeat is not documented on the reference pages (#2229).
