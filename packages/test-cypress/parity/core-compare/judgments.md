# Judgments of the differences in `results.md`

What each listed difference is, judged against the spec (`docs/principles`,
`docs/tags`), then the current core where the spec is silent. A verdict is
one of:

- **fixed**: the cells core was wrong and is fixed (the commit says where);
- **cells as the spec states**: the JavaScript core differs from the spec;
- **open in the spec**: the spec leaves it open (the issue it names);
- **harness**: how `shows` reads the flat DAST, not what a reader sees;
- **parked**: owned elsewhere, and loud or known;
- **finding**: the cells core is wrong and not fixed yet; sent to the
  orchestrator.

## Docs examples

| what differs | examples | verdict |
| --- | --- | --- |
| an `<eigenDecomposition>` of a matrix input shows 10 digits, not 3 | eigenDecomposition.mdx | **fixed**: its display settings are its own or the default, never a sole child's, as `EigenDecomposition.js` (no `childGroupsIfSingleMatch`) |
| `<lorem>` words run together | lorem, section, example, … | **harness**: the renderer (`lorem.tsx`) puts the spaces between the items; each core also draws its own words (set aside as random) |
| a parabola or best fit line listed as a curve or a line in a graph | parabola.mdx, bestFitLine.mdx | **harness**: the renderer the cells core draws it with |
| `<stickyGroup>` listed as its shapes | stickyGroup.mdx | **harness**: the renderer |
| a chart's data shown as text | chart.mdx, tally.mdx | **parked**: chart geometry (known failures of `chart.mdx`) |
| `$x.width` blank in the JavaScript core, a size in the cells core | column, graph, image, slider, tabular, textInput, video | **cells as the spec states**: a size is a property (PROPERTIES-1.1); the JavaScript core shows its object as nothing |
| `NaN` in the JavaScript core, `＿` in the cells core | number, integer, mean, median, sort, … | **cells as the spec states**: no value is the blank (VALUES-1.2) |
| `labelIsName` keeps letter case (`change Stuff`) | triggerSet.mdx | **cells as the spec states**: INHERITANCE (labelIsName), "letter case is kept" |
| the sum of no items is `0` | mathInput.mdx | **cells as the spec states**: tags/sum.md, the empty sum is 0 |
| a count of nothing collected is `0` | count.mdx | **cells as the spec states** |
| an index into a matrix is a row as a vector | concepts/references.mdx | **cells as the spec states**: LISTS (an index into a matrix gives a row), names.md "one index selects a row of a matrix as a vector" (#3241) |
| a point extending a math that is no point is a blank | concepts/references.mdx | **cells as the spec states**: VALUES-1.2 |
| `yIntercept` exact (`19/8`) or a decimal (`2.38`) | concepts/essentialConcepts.mdx | **open in the spec**: tags/line.md, exact or decimal is open (#4066) |
| a `<number>` of a complex number is `NaN` | isNumber.mdx | **open in the spec**: tags/number.md, complex values are open (#3501) |
| complex eigenvectors scaled differently | eigenDecomposition.mdx | each is a unit eigenvector; which one is not stated: **open in the spec** (no tags page) |
| `<latex>`, `<displayDoenetML>` shown only by the cells core | latex.mdx, displayDoenetML.mdx | JavaScript core shows nothing headless: **harness** |
| `n = 2` vs `n = 0` in an animation | animateFromSequence.mdx | **parked**: `<animateFromSequence>` is not this stream's |

## Spec cases whose shows the case doesn't state at that point

Most of these are cases marked as failing on one core (`expectedFailures`),
differing where the case checks something else (`showsOf`, `renders`). Those
marked `cells` are tracked by their markers; those marked `js` alone pass on
the cells core. Of the unmarked ones:

| what differs | verdict |
| --- | --- |
| an award's `awarded` follows the live input where its `<when>` holds a value element (`<isNumber>$mi</isNumber>`), before any submission (tags/answer.md, "numAwardsCredited read from an input", step 3) | **finding**: tags/answer.md, "`$aw.awarded` is true for the awards the last submission used" |
| a math input bound to a symbolic coordinate of a shape's point (`$l.midpoint.x`, `$l.endpoints[1].x`) shows nothing, its value blank (tags/lineSegment.md) | **finding**: the coordinate is a table number, NaN where the point is symbolic |
| a reload after a `load` step loaded the first document | **harness**: fixed in `load.run.ts` |
| a parabola listed as a curve | **harness** |
| a chart's data shown as text, a closed solution's content shown | **harness**: what the renderer draws |
| a label's math as `\(…\)` | **harness**: the label's renderer form |
| a blank response shown as `＿` | **cells as the spec states**: VALUES-1.2 |
| decimals or fractions from a drag through a repeat's value | **open in the spec** (#4066) |
| a typed entry shown as typed (`1/3`) or as read (`\frac{1}{3}`) | not stated; both pass the case |
