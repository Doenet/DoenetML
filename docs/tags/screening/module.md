# Screening: the `<module>` tests

Where each of the JavaScript core's `<module>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`module.md`](../module.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`module.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/module.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Four things recur. First, `module.md` states what a copy shows: the attributes it sets, its
source's values for the rest (the default, a value written on the definition, or a copy of a copy's
earlier copy), and that a declared component named like one of the `<module>`'s own attributes is a
warning, the tag's own attribute winning; its cases check these on copies, not `asList` or a
built-in name written on the definition or an extend. Second, NAMES-1.5 states that a reference in
an attribute on a `<module copy>` resolves where the copy is written, not among the copied content;
its one module case is the definition naming its own attribute, and the tests where a copy's
attribute names a component the module also has (`xmin="$xmin"`, `$w`, `$xmin[$i]`, `$$f(3)`) are
the principle's, with no case yet. Third, a module copied from another document
(`copy="doenet:abc"`) can't be a case: the runner loads no URI (COPIES' coverage gaps), so those
tests are NAMES-1.6's, with no case. Fourth, an empty number attribute (`m=""`) is read as not
written, with a warning, as PLACEMENT-1.3's case checks.

## [`module.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/module.test.ts)

### Attributes and copies

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 72 | module with sentence | tag spec case | `PLACEMENT-1.3: a copy sets a module's attribute`, `module.attributes: a copy shows the defaults, or the values it sets`, `module.attributes: a value given by a reference changes with it`, `module.attributes: a copy's attributes are read through its name` | A module in place with its default, copies with a literal, with a text input's value (changing with it) and with none, and `$m.item`. The test also reads `$item` from outside the module, the module's own attribute, a name found from outside its container as any other (NAMES-1.2). | PLACEMENT-1.3 |
| 157 | module with graph | tag spec case | `module.attributes: a value given by a reference changes with it`, `module.attributes: copies are independent of each other`, `COPIES-1.7: a copy of a module attribute pastes its definition: a drag writes to what the caller passed` | A graph's `size` and `aspectRatio` and a point's `x` and `y` from module attributes, given by inputs and changing with them; inputs in one copy and drags of each copy's point move that copy's point only. The test doesn't read where the copy's drag lands among the inputs it was given. |  |
| 313 | module inside a module | tag spec case | `module.attributes: a copy inside a module passes its own attribute on`, `COPIES-1.7: a copy of a module attribute pastes its definition: a drag writes to what the caller passed` | A copy of one module written inside another, with `x="$u+$vfixed"` from the outer module's attributes, and that outer module copied with inputs: a drag of the inner copy's point writes through the sum to the outer module's `u` and to the literal `y="9"`. The case checks a copy inside a module given `x="$u+1"`; no case drags through one, which COPIES-1.7 states. |  |
| 471 | apply sugar in module attributes | principle case | `PLACEMENT-1.3: a supplied value replaces the default's whole value, keeping its other attributes`, `module.attributes: a value given by a reference changes with it` | A declared `<point>` given `(3,4)` and `$Q`, the copy's point following `Q` as it is dragged. (The test reads the state it read before the drag.) |  |
| 522 | a module attribute replaces the coordinates written on its default | principle case | `PLACEMENT-1.3: a supplied value replaces the default's whole value, keeping its other attributes` | Points and vectors whose defaults give their value by `xs`, `x` and `y`, `coords`, `displacement` or content: the supplied value replaces it whole, and `displayDigits` stays. The case checks a point's `xs` only. The default `E`'s content, overridden by its `xs`, is the one `w0202`, which the case doesn't write. | PLACEMENT-1.3 |
| 593 | a module attribute replaces a default whose content is a reference or a tag | principle case | `PLACEMENT-1.3: a supplied value replaces the default's whole value, keeping its other attributes` | Defaults whose content is `$A` or a `<math>`: the supplied value replaces them, with no warning, as PLACEMENT-1.3 states; no case writes a default whose content is `$A` or a `<math>`. |  |
| 625 | invalid attributes ignored in module | tag spec case | `module.attributes: a declared disabled is a warning, and keeps its default` | A declared `<boolean name="disabled">`, which the `<module>` already has: one warning at the declaration, `$disabled` reads the boolean (`true`), and `disabled="false"` on a copy is the module's own `disabled`, leaving the declared one alone. The case checks the warning and the declared value; `disabled="false"` on a copy being the module's own is the statement's. |  |
| 664 | copy module and overwrite attribute values | principle case | `PLACEMENT-1.3: a declared number left empty is read as not written, with a warning`, `module.attributes: a copy of a copy keeps the earlier copy's attributes`, `module.types: a number that isn't one is an error, and the default is kept`, `757: module attributes named displayDigits and displayDecimals are independent on a copy`, `module.attributes: copies are independent of each other` | A chain of copies, each keeping the attributes of the copy it copies and setting more; `m=""` is read as not written, with a warning, as PLACEMENT-1.3's case checks, where the test pins it as `NaN` and reads no diagnostic (#2013); and `n="a"` is `NaN`, which the test pins and `module.types`' case replaces (an error, the default kept, #3072). Inputs in each copy are their own. | PLACEMENT-1.3 |
| 757 | module attributes named displayDigits and displayDecimals are independent on a copy | tag spec case | `module.attributes: a copy of a copy keeps the earlier copy's attributes` | Declared `<integer>`s named `displayDigits` and `displayDecimals`, which a module doesn't have: setting one on a copy leaves the other, and a copy of that copy keeps the first copy's `displayDigits` and sets `displayDecimals`. The case checks a copy of a copy with other names. |  |
| 782 | copy referencesAreResponses with parent target | tag spec case | `module.attributes: copies are independent of each other`, `NAMES-1.1: an attribute in another case is applied with a warning, for one release`, `answer.extend-copy: an extend shares the answer's submission and a copy has its own, through a reload`, `point.attraction` | Two copies of a problem whose answer reads a point by `referencesAreResponses`, the second given goal and start by references, some written in another case (`goalX`, `GoaLy`): each copy's answer has its own submitted response and credit, the point attracted to the goal. The test reads no diagnostic. |  |
| 1484 | extend copied module containing component with attribute | principle case | `COPIES-1.1: a copy is not linked to its source: a later change doesn't reach it`, `REFERENCES-1.4: dragging an extend moves its source` | A module with no attributes, a copy of it and an extend of the copy: a drag of the source reaches neither, and the copy and its extend drag together. |  |
| 1575 | extend of a module with a single child and no moduleAttributes | principle case | `PLACEMENT-1.3: an extend of a module adds children after the module's`, `REFERENCES-1.10` | A module with one child and no `<moduleAttributes>`, shown by an extend, a bare reference and a copy, its child reached through a named extend, and an extend of a copy: no error, each shows `hi` (#2227). A bare reference to a module is checked by a case only for a copy written in a setup (`module.attributes: a copy written in a setup is shown by a reference, and its attribute read`), which the cells core fails (#4257). |  |
| 1608 | copy and extend of a module with an attribute named like an Object property | principle case | `PLACEMENT-1.3: a declared attribute on an extend is an error`, `PLACEMENT-1.3: a copy sets a module's attribute` | Declared attributes named `constructor` and `toString`: a copy sets them, an extend setting them is an error for each, named in its message, and is replaced by the error (`componentType` `_error`, which isn't public). |  |
| 1648 | module attribute named like a camel-cased attribute of a module | tag statement, no case yet | `module.attributes` | A declared `asList`, which the `<module>` already has: a warning at each declaration (`m`'s through the copy `c` that writes `asList`, `n`'s on the definition), as `module.attributes` states; and the declared attribute keeps its default whether `asList` is written on the definition, a copy or an extend (#2326). `module.attributes` states it; its cases check `disabled` and `isResponse` on a copy, not `asList` on the definition or an extend. |  |
| 1686 | module attribute named isResponse | tag statement, no case yet | `module.attributes`, `module.attributes: a declared isResponse is a warning too, and keeps its default` | The test at line 1648 with `isResponse` on the definition: a warning, and the declared attribute keeps its default. `module.attributes` states it; its case writes `isResponse` on a copy, not on the definition. |  |
| 1714 | module attribute named like an attribute the copy used to set | principle case | `PLACEMENT-1.3: a copy sets a module's attribute`, `PLACEMENT-1.3: a declared attribute on an extend is an error` | A declared `link`: a copy sets it, and an extend setting it is `e0060`, showing nothing in its paragraph (#2404, #2326). |  |
| 1752 | module state inside repeat loaded correctly | principle case | `SAVING-2.3: each iteration's work comes back to that iteration`, `COPIES-1.12: a copy of a module in an iteration, of a repeat or a repeatForSequence, sets its attribute from the iteration's value`, `COPIES-1.5: a copy of a sequence's entry isn't fixed, takes what is typed, and no longer follows the sequence`, `COPIES-1.7: a copy of a module attribute pastes its definition: a drag writes to what the caller passed` | A copy of a module in each iteration of a repeat grown by an input, given `vertex="($v2,$y)"` with `v2` a copy of the iteration's value: drags of each copy's point write to `v2` and to the shared `y`, and a reload restores them. |  |

### Copies of another document

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 990 | external module | principle, no case yet | `NAMES-1.6`, `module.attributes: copies are independent of each other` | Two copies of a module from `doenet:abc`, one given attributes by reference, some in another case: each copy's answer grades its own point, its names reached through the copy's name. The runner loads no URI, so no case can copy another document. |  |
| 1167 | get new title when copy external module | principle, no case yet | `757: module attributes named displayDigits and displayDecimals are independent on a copy`, `NAMES-1.6` | A copy of `doenet:def` given a `title`, a copy of that copy (keeping the title) and one setting a newer title (a regression: duplicate indices). What a copy of a copy is given is `module.attributes`' case; the copy from another document is NAMES-1.6's, which no case can load. |  |
| 1213 | external module inside a module | principle, no case yet | `NAMES-1.6`, `313: module inside a module` | A copy of `doenet:abc` inside a module, given the module's attributes (one in another case), the module copied twice with other values: each copy's inner answer grades its own point. The runner loads no URI. |  |

### References in a copy's attributes

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 1866 | attribute value named the same as the attribute | principle, no case yet | `NAMES-1.5`, `PLACEMENT-1.3: a reference in a supplied attribute resolves where the copy is written` | `xmin="$xmin"` on a copy names the `xmin` written where the copy is, in a `<setup>` of its problem, not the copy's own, and follows an input bound to it. The PLACEMENT-1.3 case gives a reference of another name, which a copy's own names can't catch; no case gives one the module also declares. |  |
| 1902 | attribute value named the same as another of the module's components | principle, no case yet | `NAMES-1.5`, `1866: attribute value named the same as the attribute` | `$w` and `$xmax` on copies name the outer components, not the module's own `w` and `xmax`. |  |
| 1932 | reference with an index named the same as the module's components | principle, no case yet | `NAMES-1.5`, `1866: attribute value named the same as the attribute` | `xmin="$xmin[$i]"`: both names are the outer ones, not the module's `xmin` and `i`. |  |
| 1955 | attribute value named the same as the attribute, inside a repeat | principle, no case yet | `NAMES-1.5`, `COPIES-1.12: a copy of a module in an iteration, of a repeat or a repeatForSequence, sets its attribute from the iteration's value` | `xmin="$xmin"` in a repeat whose `valueName` is `xmin` names the iteration's value. The COPIES-1.12 case's value has another name. |  |
| 1982 | attribute value named the same as the attribute, in a module inside a module | principle, no case yet | `NAMES-1.5`, `313: module inside a module` | A copy inside a module given `xmin="$xmin"` names the outer module's own `xmin`, its default or what a copy of it sets. |  |
| 2016 | function evaluated in an attribute value named the same as the module's function | principle, no case yet | `NAMES-1.5`, `1866: attribute value named the same as the attribute` | `xmin="$$f(3)"` evaluates the outer `f`, not the module's. |  |
| 2044 | copy of a module copy resolves both sets of attributes where they are written | tag spec case | `module.attributes: a copy of a copy keeps the earlier copy's attributes`, `NAMES-1.5` | A copy of a copy keeps the first copy's `xmin`, resolved where that copy is written, and sets `xmax`, or overrides `xmin`. The resolution is NAMES-1.5's. | NAMES-1.5 |
| 2085 | attribute written on the module's own definition refers to the module's own attribute | principle case | `NAMES-1.5: an attribute on a module's definition that names its own attribute is an error` | `xmin="$xmin"` on the definition is `e0055`, though an `xmin` is written beside it; the attribute keeps its default and the rest renders. | NAMES-1.5 |
| 2133 | attribute written on the module's own definition sees what is written inside the module | tag spec case | `module.attributes: an attribute written on the definition replaces the default, for its copies too`, `NAMES-2.1: an attribute sees its tag's children first`, `NAMES-1.5: an attribute on a module's definition that names its own attribute is an error` | `xmin="$a"` on the definition finds the `a` inside the module before the one beside it (NAMES-2.1), and sets the declared `xmin`: the module in place shows `5`, not its default. `module.attributes`' case checks a literal on the definition. | NAMES-1.5 |
| 2181 | copy of a module attribute keeps resolving where the module is written | principle case | `REFERENCES-1.8: a reference to outside the extended content keeps its meaning`, `module.attributes: a copy's attributes are read through its name` | An extend of `$prob.m2.xmin` written in another section, beside another `xmin`, is the value the copy's reference gave, `-6`. | NAMES-1.5 |
| 2224 | attribute value named the same as the attribute, naming an outer ${kind} | principle, no case yet | `NAMES-1.5`, `1866: attribute value named the same as the attribute` | The test at line 1866 with the outer `xmin` a `<number>`, a `<group>`, a `<sequence>` or a `<mathList>`, with no warning (#2403). |  |
| 2256 | attribute value is ambiguous when the module's definition is written beside the outer component, as anywhere in that scope, an error (DIAGNOSTICS-2.1) | principle case | `NAMES-1.2: the nearest match wins; two in the nearest scope is an error` | The module's declared `xmin` and an outer one written in the same scope: `$xmin` on the copy and in a paragraph beside it are each `e0105`, the copied `xmin` taking no part. | DIAGNOSTICS-2.1, NAMES-1.5, changed |

### Random values passed to a module

The tests drag points in a repeat over a module attribute given a random selection or sample, read
through the renderer's state and the core's components (internal), with the repeat a list of
points and not.

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 2430 | selection not fixed | principle, no case yet | `INHERITANCE-2.3` | A drag of each point writes the selection written `fixed="false"` through the module's `values`. INHERITANCE-2.3's cases are a sequence's; none drags into a selection or a sample. | internal |
| 2439 | sample not fixed | principle, no case yet | `INHERITANCE-2.3`, `2430: selection not fixed` | The test at line 2430 with a sample. | internal |
| 2448 | selection fixed by default | principle, no case yet | `INHERITANCE-2.3`, `2430: selection not fixed` | A selection written without `fixed`: each drag is refused, and the selection keeps its values. | internal |
