# Screening: the tests of labels

Where each of the JavaScript core's tests of labels went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in a tag spec or under a principle;
a principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`label.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/label.test.ts)
- [`labelOfHidden.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/labelOfHidden.test.ts)
- [`labels.test.ts`](../../../packages/doenetml-worker-javascript/src/test/graphical/labels.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here. (`labelOfHidden.test.ts` tags its `describe` with
INHERITANCE-1.9, which a record doesn't read.)

These tests were screened with part A of the `<graph>` spec, which states a graph's axis labels
([xLabel](../xLabel.md), [yLabel](../yLabel.md)) and the labels of its legend
([legend](../legend.md)); none of them is about those. What they check is the `<label>` tag's own
(its value, text and latex, its `for`, what draws it), which has no spec yet; the label of an
object (a point's, a line's, `labelIsName`), which is the point and vector specs', or part B of the
`<graph>` spec for the other shapes; a free-standing `<label>` drawn in a graph at an anchor, part C
of the `<graph>` spec; and INHERITANCE-1.9, which says what an object's label is and what a
reference to it shows.

## [`label.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/label.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 23 | label value, text, and latex | open: another spec | `<label>` | A label's `value`, `text` and `latex`, holding text, a `<text>`, an `<m>`, a `<math>`, numbers, and text and math together: `<label>`'s, which has no spec yet. |  |
| 171 | change text label from its value, text, or latex | open: another spec | `<label>`, `INTERACTION-1.1` | Inputs bound to `value`, `text` and `latex` of a label holding text, and of its extend, change it, or refuse what it can't take: `<label>`'s. |  |
| 291 | change math label from its value, text, or latex | open: another spec | `<label>`, `INTERACTION-1.1` | Inputs bound to `value`, `text` and `latex` of a label holding a `<math>`, and of its extend, change it, or refuse what it can't take: `<label>`'s. |  |
| 424 | change m label from its value, text, or latex | open: another spec | `<label>`, `INTERACTION-1.1` | Inputs bound to `value`, `text` and `latex` of a label holding an `<m>`, and of its extend, change it, or refuse what it can't take: `<label>`'s. |  |
| 557 | cannot change multi-child label from its value, text, or latex | open: another spec | `<label>`, `INHERITANCE-1.9` | Inputs bound to a label of text and math refuse every change, as INHERITANCE-1.9's exceptions say of a label held in markup with several children; through `value`, `text` and `latex` it is `<label>`'s. |  |
| 681 | label in graph | open: another spec | `<label>` | A label drawn in a graph at an anchor, with `positionFromAnchor`, `draggable`, `fixed` and `fixLocation` from inputs, dragged: a free-standing label in a graph, part C of the `<graph>` spec (text drawn at an anchor), not yet written. |  |
| 692 | label in graph, handle bad anchor coordinates | open: another spec | `<label>` | A label's anchor from a math input that isn't coordinates (`x`), then coordinates: part C of the `<graph>` spec, as for the test at line 681. |  |
| 749 | color label via style | open: another spec | `<label>`, `INHERITANCE-1.11` | A label's text color and its description, from a `styleNumber` read from an input, in text and in a graph, and dragged: the style of a free-standing label, part C of the `<graph>` spec. |  |
| 910 | label copied by plain macro, but not value, reflects style and anchor position | open: another spec | `<label>`, `INHERITANCE-1.9` | Labels in a graph drawn again by references in another graph keep their style and anchor, and follow a drag, where `$m1.value` is the text alone: part C of the `<graph>` spec. | INHERITANCE-1.9, PROPERTIES-1.1 |
| 1238 | label point with child, part math | open: another spec | `<point>`, `point.label: a label written from the point's own coordinates`, `point.label: a label with math is typeset` | Points' labels holding math written from their own coordinates, and from each other's labels, rounded by the points' display settings, as the points are dragged: a label on an object, the point spec's, whose cases check a label from the coordinates and a typeset label, not the display settings in it. | internal |
| 1428 | copy point and override label | open: another spec | `<point>`, `INHERITANCE-1.9: a reference's own label wins` | An extend of a point with a label of its own shows that label, holding math from its own coordinates, as the points are dragged: the label of a point, the point spec's; that the extend's own label wins is INHERITANCE-1.9's case. | internal |
| 1515 | update labels | open: another spec | `<point>`, `INHERITANCE-1.9: a label the reader writes` | Points labeled by text, a `<text>`, a `<math>` and an `<m>`, changed through bound inputs and `<updateValue>`s: a label the reader writes is INHERITANCE-1.9's case; what each kind of label child takes is the point spec's. | internal |
| 1769 | label for resolves to input and answer input | open: another spec | `<label>` | A `<label for>` an input or an answer labels that input, or the answer's: `<label>`'s. | internal |
| 1820 | label for answer propagates to grouped input external labels | open: another spec | `<label>` | A `<label for>` an answer with choices labels the choice input it adds: `<label>`'s. | internal |
| 1853 | label for answer does not target explicitly authored inputs | open: another spec | `<label>` | A `<label for>` an answer with two inputs written in it labels neither: `<label>`'s. | internal |
| 1899 | label for warnings for unresolved and unsupported labels | open: another spec | `<label>` | A `for` that names nothing, a paragraph, two inputs or a graphical object, each with its warning: `<label>`'s. | internal |
| 1981 | components render the label child that their label comes from | open: another spec | `<label>` | Inputs, a slider and buttons draw their `<label>` child, with its markup: `<label>`'s. | internal |
| 2042 | an answer's input takes the label of its own answer, not of the answer's source | open: another spec | `<answer>`, `answer.label` | The input of an extend or a copy of an answer is labeled by that answer's own label, a hidden source label included, and so in a copied module: the label of an answer, `<answer>`'s, whose cases don't copy one. | internal |
| 2191 | the label of an input, a point, a button and a slider | principle, no case yet | `INHERITANCE-1.9`, `INHERITANCE-1.9: a reference to a label keeps its markup in a p, and is its text in a text` | `$ti.label`, `$pointA.label`, `$button.label`, `$slider.label` and `$ans.label` in a `<p>` are the label with its markup, and so in a group. INHERITANCE-1.9 states it for every object; its case checks an input's. | internal |
| 2241 | a label extending the label of an input | principle, no case yet | `INHERITANCE-1.9`, `REFERENCES-1.5: a reference to a label shows it again` | `<label extend="$ti.label"/>` is the input's label with its markup: INHERITANCE-1.9 says a reference to a label keeps its markup; the cases check `$l` and `$ti.label`, not an extend of `$ti.label`. | internal |
| 2262 | a reference to a label component | principle, no case yet | `INHERITANCE-1.9`, `INHERITANCE-1.9: a reference to a label keeps its markup in a p, and is its text in a text` | `$l` of a label in a `<p>` keeps its markup, which the case checks, and `$l.value` is its text, which INHERITANCE-1.9 states and no case checks. | internal |
| 2293 | no reference to a label takes its for | open: another spec | `<label>` | No reference to a label, nor a copy, takes its `for`, a `for` written on an extend applies, and a label in a copied group labels the copied input: `<label>`'s. | internal |
| 2414 | a reference to a label made again from another label does not take its for | open: another spec | `<label>` | As the test at line 2293, through a reference whose label changes with an index: `<label>`'s. | internal |
| 2473 | an unlinked copy of the label of an input | open: another spec | `<label>`, `INHERITANCE-1.9` | `<label copy="$ti.label"/>` keeps the label's markup, and a reference inside it follows its referent: what a copy of a label is, `<label>`'s. | internal |
| 2508 | a label with math | open: another spec | `<label>`, `INHERITANCE-1.9` | `$ti.label` of a label holding an `<m>` keeps the math (INHERITANCE-1.9), and a label holding only an empty `<m>` is the empty label, which nothing states: `<label>`'s. | internal |
| 2530 | a label not from a label child | principle case | `INHERITANCE-1.9: an input's label is its label child, or its name with labelIsName, and an extend shows its source's`, `INHERITANCE-1.9: labelIsName splits a name into words as camel case is, and at an underscore` | `$myInput.label` of an input labeled by `labelIsName` is `my input`; that it holds no markup is read from its private children. | internal |
| 2546 | a label where a string is wanted | principle, no case yet | `INHERITANCE-1.9`, `INHERITANCE-1.9: a reference to a label keeps its markup in a p, and is its text in a text` | `$ti.label` in a `<text>`, a `<boolean>`, an input bound to it and a graph is the label's text: INHERITANCE-1.9 states each; its case checks a `<text>`. | internal |
| 2590 | the reference follows the label as it changes | open: another spec | `<label>`, `INHERITANCE-1.9` | `$ti.label` follows a reference inside the label, and is empty while the label child is hidden by its own `hide`, though the input has `labelIsName`: an object whose label child is hidden by its own `hide` is unlabeled (as the test at `labelOfHidden.test.ts` line 173 checks), and nothing states that its name isn't used instead; `<label>`'s. | internal |
| 2640 | setting the label through updateValue | principle, no case yet | `INHERITANCE-1.9`, `INHERITANCE-1.9: a label the reader writes` | An `<updateValue>` on `$ti.label` changes the text in the label child: a label written so, which INHERITANCE-1.9 states, where its case writes a point's label through a bound input. | internal |
| 2678 | setting a label held in markup through updateValue | principle, no case yet | `INHERITANCE-1.9`, `INTERACTION-1.2` | A change to a label held in markup lands in the one child that holds the text, keeping the markup, and a label of several children refuses it, as INHERITANCE-1.9's exceptions say; no case checks either. | INTERACTION-1.2, internal |
| 2743 | the label of a copy of an input | principle case | `INHERITANCE-1.9: an input's label is its label child, or its name with labelIsName, and an extend shows its source's`, `INHERITANCE-1.9: a reference's own label wins` | Extends of an input, and an extend of an extend, show its label as it changes, and one with a label of its own shows that one. | internal |
| 2789 | the value of a label is its text, with math kept | principle, no case yet | `INHERITANCE-1.9` | `$l.value` in a `<p>` is the label's text with its math kept as math, and in a `<text>` its text; `$l` keeps the markup. INHERITANCE-1.9 states it (PROPERTIES-1.1); no case checks `$l.value`. | INHERITANCE-1.9, PROPERTIES-1.1, internal |

## [`labelOfHidden.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/labelOfHidden.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 24 | a hidden point keeps its label, for a property and for a copy or extend that shows it | principle, no case yet | `INHERITANCE-1.12`, `point.label: a label child` | A hidden point's `$P.label` is its label, and a copy and an extend that show it show the label: a hidden component's properties are still read (INHERITANCE-1.12), and no case reads a hidden object's label. |  |
| 64 | a label stays when the object, or its container, is hidden and shown again | principle, no case yet | `INHERITANCE-1.12` | A point's label, read while the point or its section is hidden, shown and hidden again, stays: as the test at line 24, through `hide` from an input. |  |
| 114 | a label made of components keeps them when the object is hidden | principle, no case yet | `INHERITANCE-1.12`, `PROPERTIES-1.1` | A hidden point's label of a `<text>`, an `<m>` and a hidden `<text>` keeps the first two and leaves out the hidden one, as a container's text does (INHERITANCE-1.12), and a hidden label's `$l.text` is its text (PROPERTIES-1.1); no case reads either. | PROPERTIES-1.1 |
| 152 | a reference in the label of a hidden object is kept, unless its referent is hidden | principle, no case yet | `INHERITANCE-1.12`, `INHERITANCE-2.4` | A hidden point's label holding `$P` shows it, and `$H`, a reference to a hidden point, nothing: the reference takes its source's `hide` (INHERITANCE-2.4), and the hidden point's label is still read (INHERITANCE-1.12). |  |
| 173 | a label with its own hide leaves the object unlabeled | principle, no case yet | `INHERITANCE-1.12`, `PROPERTIES-1.1` | A point whose label child has its own `hide` is unlabeled, hidden or shown, as a container's text leaves out a child hidden by its own `hide` (INHERITANCE-1.12); a hidden label's `$lh.text` is still its text (PROPERTIES-1.1). | PROPERTIES-1.1 |
| 207 | a reference to a label in loose text of a section makes no cycle | principle, no case yet | `INHERITANCE-1.9` | `$toggle.label` of a trigger set and `$P.label` of an input written after it, in a section's text, are their labels, with no diagnostic: a reference to a label, which INHERITANCE-1.9 states; no case puts one in a section's text. | internal |

## [`labels.test.ts`](../../../packages/doenetml-worker-javascript/src/test/graphical/labels.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 295 | labels from labelIsName are preserved when shadowed | principle case | `INHERITANCE-1.9: a reference shows its source's label`, `INHERITANCE-1.9: a copy shows the label its source showed, labelIsName included` | Points labeled by `labelIsName`, in an extend of their graph, extended into another graph with and without `labelIsName="false"`, and extends of those graphs: each shows its source's label, its name. | internal |
| 359 | labels from labelIsName are preserved when copy unlinked | principle case | `INHERITANCE-1.9: a copy shows the label its source showed, labelIsName included` | As the test at line 295, with copies. | internal |
| 423 | labelIsName in repeat | open: another spec | `<circle>`, `<line>`, `<triangle>`, `<lineSegment>`, `point.label: labelIsName`, `vector.label: labelIsName` | Points, vectors, circles, lines, triangles and line segments named `P` in a repeat, and extends of their graphs, labeled `P`: the labels of shapes, part B of the `<graph>` spec; the point and vector specs' cases check `labelIsName`. | internal |
| 577 | labelIsName converts case | principle case | `INHERITANCE-1.9: labelIsName splits a name into words as camel case is, and at an underscore` | Names with `_`, `-` and capitals split into words. The test expects the JavaScript core's lowercasing (`theThirdPoint` is `the third point`), where INHERITANCE-1.9 keeps the case (#3636). | internal |
| 618 | labelIsName and copies | principle case | `INHERITANCE-1.9: a reference shows its source's label`, `INHERITANCE-1.9: a copy shows the label its source showed, labelIsName included`, `INHERITANCE-1.9: a label the reader writes` | Extends of a point labeled by `labelIsName`, with and without their own, and a bare `$A` in a repeat; inputs bound to each one's label change it and its source's. | internal |
| 740 | copy and add labelIsName | principle, no case yet | `INHERITANCE-1.9`, `INHERITANCE-1.9: a label the reader writes` | An extend with `labelIsName` of a point with no label is labeled by its own name, as INHERITANCE-1.9's order says, and inputs bound to the labels change them; no case writes `labelIsName` on an extend. | internal |
| 1071 | label, labelIsName and copies, start with label | principle case | `INHERITANCE-1.9: a reference shows its source's label`, `INHERITANCE-1.9: a reference's own label wins`, `INHERITANCE-1.9: a label the reader writes` | Chains of extends and copies of points, some with labels of their own, and inputs bound to each one's label: each shows its source's label unless it has its own, and a change through any reaches the label it shows. | internal |
| 1081 | label, labelIsName and copies, start with labelIsName | principle case | `INHERITANCE-1.9: a copy shows the label its source showed, labelIsName included`, `INHERITANCE-1.9: a reference's own label wins`, `INHERITANCE-1.9: a label the reader writes` | As the test at line 1071, the first point labeled by `labelIsName`. | internal |
| 1091 | label, labelIsName and copies, copy in labels | principle case | `INHERITANCE-1.9: a reference shows its source's label`, `INHERITANCE-1.9: a label the reader writes` | As the test at line 1071, with labels written from other points' labels. | internal |
| 1101 | escape underscore and caret in labelForGraph except if math | open: another spec | `<point>` | Text labels with `_` and `^` are drawn as written, escaped in the private `labelForGraph`, and math labels typeset: how a point's label is drawn, the point spec's. | internal |
| 1193 | props do not shadow label | principle case | `PROPERTIES-1.1: a property has no label or style of its own` | Points and point lists made from a labeled line's points have no label. | internal |
