# The 142 schema tags without a `docs/tags` page

Exit criterion 1 ([exit-criteria.md](exit-criteria.md)) asks that every tag of the 0.8 schema has a
`docs/tags` page with cases, or is listed in [removed-in-0.8.md](removed-in-0.8.md). 142 of the 272 have
neither (2f64aac49, 2026-12-25). This lists them by what each would take. The count goes by file name, so a
tag stated on another tag's page counts as missing.

- **None is renderer-only.** Each is in the schema, so an author can write it, and each has a page in
  the author docs (`packages/docs-nextra/content/reference`).
- **None is an alias in the schema.** The nearest are the variants below: small subclasses in the
  JavaScript core.
- **36 are already stated**, on another tag's page or in a principle.
- **41 appear in no spec case at all**; they are marked `*`. A tag without the mark appears in at least one case,
  which may be about something else.

The groups are a reading of the statements and of the JavaScript classes, for the maintainer to correct.

## 1. Stated on another page (36)

They need no page of their own if the criterion accepts "stated on a page or in a principle".

| Stated in | Tags |
| --- | --- |
| answer.md | `<award>`, `<when>`, `<considerAsResponses>` |
| choiceInput.md, answer.md | `<choice>` |
| conditionalContent.md | `<case>`, `<else>` |
| select.md | `<option>` |
| feedback.md | `<feedbackDefinition>` |
| function.md | `<piecewiseFunction>` |
| module.md | `<moduleAttributes>` |
| md.md, me.md | `<mrow>`, `<mdn>`, `<men>` |
| number.md | `<integer>` |
| point.md | `<constrainTo>`, `<constrainToGrid>`, `<constrainToGraph>`, `<constrainToInterior>`, `<attractTo>`, `<attractToGrid>` |
| problem.md | `<part>`, `<task>` |
| section.md | `<subsection>`, `<introduction>`, `<conclusion>`, `<title>` |
| figure.md | `<caption>` |
| sampleRandomNumbers.md, selectPrimeNumbers.md | `<selectRandomNumbers>`, `<samplePrimeNumbers>` |
| tabular.md, spreadsheet.md | `<row>`, `<column>`, `<cell>`, `<cellBlock>` |
| Principles | `<setup>` (PLACEMENT-1.4), `<isBlank>` (VALUES-2.5), `<variantControl>` (CHOICES-2.9) |

## 2. Small variants (30)

Each is a class of at most 22 lines in the JavaScript core, over a shared one. A statement and a case or
two each, on the page of the tag it varies, would do.

| On the page of | Tags |
| --- | --- |
| section, problem | `<subsubsection>`, `<activity>`*, `<question>`*, `<exercise>`, `<exercises>`, `<problems>`, `<example>`, `<definition>`, `<theorem>`, `<note>`, `<statement>`* |
| solution | `<givenAnswer>`* |
| q, em, c | `<sq>`, `<lq>`, `<rq>`, `<lsq>`, `<rsq>`, `<insert>`*, `<delete>`*, `<attr>`, `<tag>`, `<tagc>`, `<tage>` |
| br | `<hr>`* |
| cumulativeSum | `<cumulativeMax>`, `<cumulativeMin>`, `<cumulativeProduct>`, `<differences>` |
| indexOf | `<argMax>`, `<argMin>` |

## 3. Parts of a tag that has no page either (13)

They go on the page of the tag they are part of (group 4).

| Part of | Tags |
| --- | --- |
| `<matching>` | `<match>`, `<premise>`, `<response>` |
| `<cardSort>` | `<pile>`, `<card>` |
| `<parsons>` | `<block>`*, `<anyOrder>`* |
| `<curve>` | `<bezierControls>`, `<controlVectors>`* |
| `<chart>` | `<series>`* |
| `<annotations>` | `<annotation>`* |
| `<odeSystem>` | `<rightHandSide>`* |
| `<paginator>` | `<paginatorControls>`* |

## 4. Behavior of its own, stated nowhere (63)

These are the real gap: each needs statements and cases.

| Area | Tags |
| --- | --- |
| Graphs (21) | `<angle>`, `<bestFitLine>`, `<curve>`, `<parabola>`*, `<ray>`, `<regularPolygon>`, `<endpoint>`, `<equilibriumPoint>`, `<equilibriumLine>`*, `<equilibriumCurve>`*, `<cobwebPolyline>`*, `<intersection>`, `<pegboard>`*, `<regionBetweenCurves>`*, `<regionBetweenCurveXAxis>`*, `<slopeField>`*, `<vectorField>`*, `<stickyGroup>`, `<attractToConstraint>`, `<constraintUnion>`, `<annotations>`* |
| Math and functions (16) | `<clampFunction>`, `<wrapFunctionPeriodic>`*, `<derivative>`, `<coords>`, `<interval>`, `<matrix>`, `<periodicSet>`*, `<subsetOfReals>`, `<latex>`, `<substitute>`, `<solveEquations>`, `<odeSystem>`*, `<eigenDecomposition>`*, `<setSmallToZero>`*, `<hasSameFactoring>`, `<matchesPattern>` |
| Lists and data (4) | `<binCounts>`, `<split>`*, `<summaryStatistics>`, `<chart>` |
| Inputs and scored activities (8) | `<matrixInput>`, `<fractionInput>`, `<subsetOfRealsInput>`, `<codeEditor>`, `<matching>`, `<cardSort>`, `<parsons>`*, `<pretzel>`* |
| Chemistry (6) | `<atom>`, `<ion>`, `<ionicCompound>`*, `<electronConfiguration>`*, `<orbitalDiagram>`*, `<orbitalDiagramInput>`* |
| Document and text (8) | `<displayDoenetML>`*, `<pre>`*, `<span>`, `<lorem>`, `<pluralize>`*, `<page>`*, `<paginator>`, `<sbsGroup>`* |

## What the maintainer can decide

1. Does a tag stated on another page count? If so, 142 becomes 106 with no new spec.
2. Are groups 2 and 3 to be stated on the pages of the tags they belong to? That is 43 tags, with no page of
   their own.
3. Which of the 63 must have a page before the switch? The 27 marked ones among them are in no case at all.
