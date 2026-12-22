# Screening: the `<sideBySide>` tests

Where each of the JavaScript core's `<sideBySide>` tests went, by the line it starts on, sorted
into the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`sideBySide.md`](../sideBySide.md) (or [`stack.md`](../stack.md)), or under a principle; a
principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`sidebyside.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/sidebyside.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Every test is `internal`: its checks read the widths, margins and alignments as written
(`allWidthsSpecified`, `allMarginsSpecified`, or an `<sbsGroup>`'s `specifiedWidths` and
`specifiedMargins`), which the schema doesn't list, beside the `widths`, `margins`, `vAligns` and
`gapWidth` drawn, which it does and `renders` reads. Most tests then change the layout through
inputs bound to `$(sbs.width1)`, `$(sbs.margin1)` and `$(sbs.vAlign1)`: a change to a property
changes the side by side (PROPERTIES-1.2), through entry names made by rule, which PROPERTIES-1.5
deprecates in favor of `$sbs.widths[1]`.

`sideBySide.widths` states the default, widths whose rest goes to the margins, and scaling down
what is over. It doesn't state what the tests check beyond that, all of which a case can read with
`renders`: that widths not given take what is left, in equal parts, before any margin does; that
widths and margins all given and short of the width leave the rest as the gap between the panels
(`gapWidth`), or, with one panel, add it to the right margin; that over the width, a width not given
is 0; what the singular `width` and `margins="auto"` mean; and how the layout follows a width, a
margin or an alignment written through an input, where a change keeps what was written apart from
what was worked out (a width that was only filled in isn't scaled down as if written). Those tests
are open, unstated.

## [`sidebyside.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/sidebyside.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 477 | sideBySide with no arguments, one panel, change margins first | open: unstated, checkable now | `sideBySide.widths: two panels share the width equally, with no margins, at the top`, `PROPERTIES-1.2` | One panel with no attributes is the whole width, which the case checks for two. Margins written through inputs take the width from the panel; a width written short of the rest goes to the right margin; one written over it scales the margins and itself down, ignoring the right margin's addition; the alignment typed changes `vAligns`. How the rest goes with one panel, and what is kept from a change, no statement says. | internal |
| 720 | sideBySide with no arguments, one panel, change width first | open: unstated, checkable now | `sideBySide.widths: what widths leave over is split into the margins`, `PROPERTIES-1.2` | The test at line 477 changing the width first: what it leaves is split into the margins, which the case checks; margins written after it then keep the width, the rest going to the right margin, or scale it down when over, which no statement says. | internal |
| 864 | sideBySide with singular relative arguments, one panel | open: unstated, checkable now | `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels`, `PROPERTIES-1.2` | `width="80%" margins="10%" vAlign="middle"` on one panel: the singular `width`, and one margin read for both sides. Changed through inputs, short of the width the rest goes to the right margin, and over it all is scaled down, which the case checks. The singular `width` and the right margin's rest are unstated. | internal |
| 984 | sideBySide with plural relative arguments, one panel | open: unstated, checkable now | `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels`, `PROPERTIES-1.2` | The test at line 864 with `widths="80%" margins="15% 5%" vAligns="middle"`: two margins, left and right. The same changes, the same unstated rest. | internal |
| 1104 | sideBySide with singular relative arguments and auto margins, one panel | open: unstated, checkable now | `sideBySide.widths: what widths leave over is split into the margins`, `PROPERTIES-1.2` | `margins="auto"` is margins not given, so what the width leaves is split into them, which the case checks; the meaning of `auto`, and the changes through inputs as at line 864, no statement says. | internal |
| 1223 | sideBySide with no arguments, two panels, change margins first | open: unstated, checkable now | `sideBySide.widths: two panels share the width equally, with no margins, at the top`, `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels`, `PROPERTIES-1.2` | Two panels with no attributes, which the first case checks. Margins written through inputs take the width from the panels, which share the rest; widths then written short of the width leave the rest as the gap (`gapWidth`), which no statement says; over it all is scaled down, the second case. | internal |
| 1532 | sideBySide with no arguments, two panels, change widths first | open: unstated, checkable now | `sideBySide.widths: what widths leave over is split into the margins`, `PROPERTIES-1.2` | The test at line 1223 changing a width first: the other panel takes the rest; with both widths written, what they leave is split into the margins, which the case checks, and over the width scaled down. A width not given taking the rest is unstated. | internal |
| 1672 | sideBySide with singular relative arguments, two panels | open: unstated, checkable now | `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels`, `PROPERTIES-1.2` | `width="20%" margins="10%" vAlign="middle"` on two panels: 80% written leaves a gap of 20, as `sideBySide.widths` says; changed through inputs, a total over the width is scaled down, which the case checks. | internal |
| 1840 | sideBySide with plural relative arguments, two panels | open: unstated, checkable now | `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels`, `PROPERTIES-1.2` | `widths="20% 10%" margins="10% 20%" vAligns="middle bottom"`: one alignment per panel, which the statement says, and the rest as the gap, which it doesn't; the changes through inputs as at line 1672. | internal |
| 2008 | sideBySide with half-specified plural relative arguments and auto margins | open: unstated, checkable now | `sideBySide.widths: what widths leave over is split into the margins`, `PROPERTIES-1.2` | `widths="20%" margins="auto" vAligns="middle"` on two panels: the second width, not given, takes the rest and the margins are 0, before any margin takes it, which no statement says; with both widths written, the rest goes to the margins, which the case checks. | internal |
| 2206 | sideBySide with no arguments, four panels | open: unstated, checkable now | `sideBySide.widths: two panels share the width equally, with no margins, at the top`, `PROPERTIES-1.2` | Four panels with no attributes share the width, as the case's two do; widths and margins written through inputs: the widths not given share the rest, all given leave a gap between the panels, and over the width a width not given is 0. Those three rules are unstated. | internal |
| 2484 | sideBySide with singular relative arguments, four panels | open: unstated, checkable now | `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels`, `PROPERTIES-1.2` | `width="15%" margins="5%"` on four panels: 100% exactly, then changes through inputs that leave a gap or scale down. The gap is unstated. | internal |
| 2598 | sideBySide with plural relative arguments, four panels | open: unstated, checkable now | `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels`, `PROPERTIES-1.2` | `widths="5% 10% 15% 20%" margins="5% 2%" vAligns="middle"`: one alignment given for four panels, the rest at the top, and a gap of the rest; changes through inputs as at line 2484. An alignment list shorter than the panels and the gap are unstated. | internal |
| 2757 | copy sideBySide and overwrite parameters | open: unstated, checkable now | `REFERENCES-1.5`, `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels` | Extends of a four-panel side by side with `widths`, `margins` and `vAligns` of their own, which replace the source's (REFERENCES-1.5, whose cases don't use a side by side); two widths given for four panels leave the other two the rest, which no statement says. | internal |
| 2803 | sideBySide absolute measurements turned to absolute with warning | principle, no case yet | `DIAGNOSTICS-2.8` | `width="100px" margins="1px"`, lengths a side by side doesn't honor: two warnings at the tag, one for the widths and one for the margins, and the widths read as relative (`widthsAbsolute`, `marginsAbsolute`, which the schema doesn't list). DIAGNOSTICS-2.8 makes an attribute that can't be honored an error at the attribute, and the tag made as if it weren't written; no case checks it for a side by side. | internal |
| 2853 | sbsGroup with no arguments, one panel | open: another spec | `<sbsGroup>` | Side by sides in an `<sbsGroup>` take its widths, margins and alignments unless they write their own, changed through inputs on the group and on each: `<sbsGroup>`'s, which has no spec. | internal |
| 3574 | sbsGroup with no arguments, two panels | open: another spec | `<sbsGroup>` | The test at line 2853 with two panels. | internal |
| 4349 | sbsGroup with singular arguments, sidebysides with plural or no arguments, two panels | open: another spec | `<sbsGroup>` | A group's singular attributes beside side by sides' own plural ones, which win: `<sbsGroup>`'s. | internal |
| 5184 | sbsGroup with plural arguments, sidebysides with singular or no arguments, two panels | open: another spec | `<sbsGroup>` | A group's plural attributes beside side by sides' own singular ones: `<sbsGroup>`'s. | internal |
| 6164 | copy sbsGroup and overwrite parameters | open: another spec | `<sbsGroup>`, `REFERENCES-1.5` | Extends of an `<sbsGroup>` with attributes of their own, which reach the side by sides in them that write none: `<sbsGroup>`'s. | internal |
| 6269 | sbsGroup absolute measurements turned to absolute with warning | open: another spec | `<sbsGroup>`, `DIAGNOSTICS-2.8` | The test at line 2803 on an `<sbsGroup>`: `<sbsGroup>`'s. | internal |
| 6321 | sideBySide with a stack | tag spec case | `stack.content: a stack in a side by side is one panel`, `sideBySide.widths: what widths and margins leave over is the gap, and vAligns aligns each panel` | A `<stack>` of three paragraphs is one panel, which the case checks; `width="49%" margins="0%"` leave a gap of 2, as the gap case checks with other widths. | internal |
| 6352 | sideBySide with singular relative arguments from inputs, two panels | open: unstated, checkable now | `ATTRIBUTES-1.3`, `ATTRIBUTES-2.3`, `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels` | `width="$(w)%" margins="$(m)%" vAlign="$v"` from inputs: the layout follows the inputs (ATTRIBUTES-1.3), a width written through `$(sbs.width2)` sets the one `width`, so both panels change, and goes back through the expression (ATTRIBUTES-2.3); a width from the input that isn't a number is a width not given. The gap, the singular `width` and the invalid width are unstated. | internal |
| 6615 | sideBySide with plural relative arguments from inputs, two panels | open: unstated, checkable now | `ATTRIBUTES-1.3`, `ATTRIBUTES-2.3`, `sideBySide.widths: widths and margins that add up to more than the width are scaled down, and vAlign aligns the panels` | The test at line 6352 with `widths`, `margins` and `vAligns` each written from two inputs. | internal |
