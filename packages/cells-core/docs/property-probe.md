# Property and attribute probe

What `npm run probe -w @doenet/cells-core` finds of the schema's public properties and attributes on the tags both cores have (#2981, #2866). Generated; do not edit. The probe and its method are `crates/cells-bench/src/bin/probe.rs`; the full lists are in `property-probe.json`.

## Summary

|                                                     | count |   of | share |
| --------------------------------------------------- | ----: | ---: | ----: |
| tags probed                                         |   268 |  269 |       |
| properties missing                                  |   804 | 6151 |   13% |
| … attribute echo                                    |    95 |      |       |
| … computed                                          |   620 |      |       |
| … meta                                              |    60 |      |       |
| … style                                             |    29 |      |       |
| properties deferred, not probed: `doenetML` (#4057) |   268 |      |       |
| attributes refused                                  |   867 | 4847 |   18% |
| property references failing otherwise               |    18 |      |       |
| attributes failing at the probe's value             |    56 |      |       |

Properties counted on the tags that take a name. 10 tags refuse `name`, so none of their 106 properties can be referenced: `attractTo`, `attractToConstraint`, `attractToGrid`, `bezierControls`, `constrainTo`, `constrainToGraph`, `constrainToGrid`, `constrainToInterior`, `constraintUnion`, `controlVectors`. Their attributes are probed unnamed.

Attributes not tried: `name`, `extend`, `copy`, `copyWithState` (every tag's naming and copying). Tags of the schema the cells core does not have: 3.

## Tags not probed

- `updateValue`: cells-action-never-acts: this <updateValue> can never act: it has no target. Write the value it changes as its target.

## By tag

Missing properties by kind (meta, style, attribute echo, computed), and refused attributes.

| tag                              | props missing | meta | style | echo | computed | attrs refused |
| -------------------------------- | ------------: | ---: | ----: | ---: | -------: | ------------: |
| `abs`                            |          6/50 |    1 |     0 |    2 |        3 |          6/28 |
| `activity`                       |          1/33 |    0 |     1 |    0 |        0 |          1/34 |
| `alert`                          |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `and`                            |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `angle`                          |          0/25 |    0 |     0 |    0 |        0 |          1/26 |
| `animateFromSequence`            |          0/14 |    0 |     0 |    0 |        0 |          0/17 |
| `annotation`                     |          0/11 |    0 |     0 |    0 |        0 |          0/11 |
| `annotations`                    |           0/7 |    0 |     0 |    0 |        0 |           0/6 |
| `answer`                         |          1/59 |    0 |     0 |    1 |        0 |          8/46 |
| `anyOrder`                       |           0/3 |    0 |     0 |    0 |        0 |           2/8 |
| `argMax`                         |         22/49 |    1 |     0 |    2 |       19 |         13/29 |
| `argMin`                         |         22/49 |    1 |     0 |    2 |       19 |         13/29 |
| `aside`                          |          3/33 |    0 |     1 |    0 |        2 |          0/34 |
| `atom`                           |          0/36 |    0 |     0 |    0 |        0 |          1/13 |
| `attr`                           |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `attractTo`                      |       unnamed |    0 |     0 |    0 |        0 |           1/8 |
| `attractToConstraint`            |       unnamed |    0 |     0 |    0 |        0 |           1/7 |
| `attractToGrid`                  |       unnamed |    0 |     0 |    0 |        0 |          4/16 |
| `award`                          |          3/33 |    0 |     0 |    1 |        2 |          6/25 |
| `bestFitLine`                    |          6/37 |    1 |     0 |    0 |        5 |          4/22 |
| `bezierControls`                 |       unnamed |    0 |     0 |    0 |        0 |           2/7 |
| `binCounts`                      |          1/14 |    0 |     0 |    0 |        1 |          1/14 |
| `block`                          |          0/10 |    0 |     0 |    0 |        0 |           0/8 |
| `blockQuote`                     |           0/7 |    0 |     0 |    0 |        0 |           0/6 |
| `boolean`                        |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `booleanInput`                   |          4/20 |    1 |     0 |    0 |        3 |          3/15 |
| `br`                             |           0/7 |    0 |     0 |    0 |        0 |           1/6 |
| `c`                              |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `callAction`                     |          2/13 |    1 |     0 |    0 |        1 |          4/18 |
| `caption`                        |           0/8 |    0 |     0 |    0 |        0 |           0/6 |
| `card`                           |           0/8 |    0 |     0 |    0 |        0 |           0/6 |
| `cardSort`                       |          4/37 |    0 |     0 |    0 |        4 |          2/22 |
| `cascade`                        |          1/11 |    0 |     1 |    0 |        0 |          0/16 |
| `cascadeMessage`                 |          1/20 |    0 |     0 |    0 |        1 |          0/15 |
| `case`                           |           0/8 |    0 |     0 |    0 |        0 |           1/6 |
| `ceil`                           |          6/50 |    1 |     0 |    2 |        3 |          6/28 |
| `cell`                           |          0/18 |    0 |     0 |    0 |        0 |          0/13 |
| `cellBlock`                      |           2/9 |    0 |     0 |    2 |        0 |           0/8 |
| `chart`                          |         18/38 |    0 |     0 |    0 |       18 |         20/27 |
| `choice`                         |          1/15 |    0 |     0 |    1 |        0 |          0/10 |
| `choiceInput`                    |          4/29 |    0 |     0 |    0 |        4 |          0/17 |
| `circle`                         |          3/43 |    0 |     0 |    0 |        3 |         13/38 |
| `clampFunction`                  |         30/54 |    0 |     2 |    0 |       28 |         20/35 |
| `clampNumber`                    |         21/52 |    1 |     0 |    2 |       18 |         12/30 |
| `cobwebPolyline`                 |          5/46 |    0 |     0 |    0 |        5 |         14/40 |
| `codeEditor`                     |          2/20 |    0 |     0 |    2 |        0 |          0/18 |
| `collect`                        |           0/6 |    0 |     0 |    0 |        0 |           0/3 |
| `column`                         |          4/12 |    0 |     0 |    4 |        0 |          0/11 |
| `conclusion`                     |          1/19 |    0 |     0 |    0 |        1 |          0/15 |
| `conditionalContent`             |           0/7 |    0 |     0 |    0 |        0 |           1/7 |
| `considerAsResponses`            |           0/7 |    0 |     0 |    0 |        0 |           1/6 |
| `constrainTo`                    |       unnamed |    0 |     0 |    0 |        0 |           1/7 |
| `constrainToGraph`               |       unnamed |    0 |     0 |    0 |        0 |           1/7 |
| `constrainToGrid`                |       unnamed |    0 |     0 |    0 |        0 |          3/12 |
| `constrainToInterior`            |       unnamed |    0 |     0 |    0 |        0 |           1/7 |
| `constraintUnion`                |       unnamed |    0 |     0 |    0 |        0 |           1/6 |
| `controlVectors`                 |       unnamed |    0 |     0 |    0 |        0 |          5/16 |
| `convertSetToList`               |          5/49 |    1 |     0 |    2 |        2 |         11/27 |
| `coords`                         |         12/50 |    1 |     0 |    2 |        9 |          1/27 |
| `count`                          |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `cumulativeMax`                  |          0/13 |    0 |     0 |    0 |        0 |          1/14 |
| `cumulativeMin`                  |          0/13 |    0 |     0 |    0 |        0 |          1/14 |
| `cumulativeProduct`              |          0/13 |    0 |     0 |    0 |        0 |          1/14 |
| `cumulativeSum`                  |          0/13 |    0 |     0 |    0 |        0 |          1/14 |
| `curve`                          |         12/47 |    1 |     0 |    0 |       11 |          7/34 |
| `definition`                     |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `delete`                         |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `derivative`                     |         17/54 |    0 |     2 |    0 |       15 |          5/35 |
| `description`                    |           0/7 |    0 |     0 |    0 |        0 |           0/6 |
| `differences`                    |          0/13 |    0 |     0 |    0 |        0 |          1/14 |
| `displayDoenetML`                |          0/11 |    0 |     0 |    0 |        0 |           1/6 |
| `div`                            |          1/19 |    0 |     0 |    0 |        1 |          0/15 |
| `document`                       |          0/16 |    0 |     0 |    0 |        0 |          0/11 |
| `eigenDecomposition`             |          0/15 |    0 |     0 |    0 |        0 |          1/11 |
| `electronConfiguration`          |         18/50 |    1 |     0 |    2 |       15 |         11/28 |
| `ellipsis`                       |           1/8 |    0 |     0 |    0 |        1 |           1/6 |
| `em`                             |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `endpoint`                       |          7/40 |    0 |     0 |    0 |        7 |          5/30 |
| `equilibriumCurve`               |         12/49 |    1 |     0 |    0 |       11 |          7/35 |
| `equilibriumLine`                |          4/38 |    1 |     0 |    0 |        3 |          2/26 |
| `equilibriumPoint`               |          7/40 |    0 |     0 |    0 |        7 |          5/30 |
| `evaluate`                       |         20/53 |    1 |     0 |    2 |       17 |         10/32 |
| `example`                        |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `exercise`                       |          1/33 |    0 |     1 |    0 |        0 |          1/34 |
| `exercises`                      |          1/33 |    0 |     1 |    0 |        0 |          0/34 |
| `extractMath`                    |          6/52 |    1 |     0 |    2 |        3 |         12/31 |
| `extractMathOperator`            |          7/25 |    1 |     0 |    0 |        6 |          2/11 |
| `feedback`                       |           0/6 |    0 |     0 |    0 |        0 |           1/6 |
| `feedbackDefinition`             |           0/7 |    0 |     0 |    0 |        0 |           1/8 |
| `figure`                         |          1/10 |    0 |     0 |    0 |        1 |           0/8 |
| `floor`                          |          6/50 |    1 |     0 |    2 |        3 |          6/28 |
| `footnote`                       |           1/9 |    0 |     0 |    0 |        1 |           0/6 |
| `fractionInput`                  |          8/31 |    0 |     0 |    3 |        5 |          5/23 |
| `function`                       |         13/52 |    0 |     0 |    0 |       13 |          3/33 |
| `functionIterates`               |          1/18 |    0 |     0 |    0 |        1 |          4/14 |
| `gcd`                            |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `givenAnswer`                    |           0/8 |    0 |     0 |    0 |        0 |           0/6 |
| `graph`                          |          5/49 |    0 |     0 |    2 |        3 |          5/41 |
| `group`                          |           0/3 |    0 |     0 |    0 |        0 |           0/8 |
| `hasSameFactoring`               |          0/21 |    0 |     0 |    0 |        0 |         13/22 |
| `hint`                           |           1/9 |    0 |     0 |    0 |        1 |           0/6 |
| `hr`                             |           0/7 |    0 |     0 |    0 |        0 |           1/6 |
| `iff`                            |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `image`                          |          2/30 |    0 |     0 |    0 |        2 |          3/28 |
| `implies`                        |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `indexOf`                        |          1/13 |    0 |     0 |    0 |        1 |          2/14 |
| `insert`                         |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `intComma`                       |         11/25 |    1 |     0 |    0 |       10 |          2/11 |
| `integer`                        |          5/24 |    1 |     0 |    0 |        4 |          4/19 |
| `intersection`                   |           0/3 |    0 |     0 |    0 |        0 |           1/7 |
| `interval`                       |         21/50 |    1 |     0 |    2 |       18 |          4/27 |
| `introduction`                   |          1/19 |    0 |     0 |    0 |        1 |          0/15 |
| `ion`                            |          0/21 |    0 |     0 |    0 |        0 |           1/9 |
| `ionicCompound`                  |          0/13 |    0 |     0 |    0 |        0 |           4/9 |
| `isBetween`                      |          1/23 |    0 |     0 |    1 |        0 |         13/20 |
| `isBlank`                        |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `isInteger`                      |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `isNumber`                       |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `label`                          |          3/19 |    0 |     0 |    0 |        3 |          0/13 |
| `latex`                          |         13/26 |    1 |     0 |    0 |       12 |          1/11 |
| `lcm`                            |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `legend`                         |          1/15 |    0 |     0 |    0 |        1 |          2/13 |
| `li`                             |          1/20 |    0 |     0 |    0 |        1 |          0/15 |
| `line`                           |          4/36 |    1 |     0 |    0 |        3 |          2/25 |
| `lineSegment`                    |          0/30 |    0 |     0 |    0 |        0 |          3/28 |
| `list`                           |           0/8 |    0 |     0 |    0 |        0 |          5/19 |
| `lorem`                          |           0/7 |    0 |     0 |    0 |        0 |          1/13 |
| `lq`                             |           1/8 |    0 |     0 |    0 |        1 |           1/6 |
| `lsq`                            |           1/8 |    0 |     0 |    0 |        1 |           1/6 |
| `m`                              |          2/17 |    1 |     0 |    0 |        1 |          0/10 |
| `match`                          |           0/3 |    0 |     0 |    0 |        0 |           0/8 |
| `matchesPattern`                 |          1/29 |    0 |     0 |    1 |        0 |         13/26 |
| `matching`                       |          4/37 |    0 |     0 |    0 |        4 |          2/22 |
| `math`                           |          4/50 |    1 |     0 |    2 |        1 |          1/29 |
| `mathInput`                      |          9/53 |    1 |     0 |    5 |        3 |          3/33 |
| `matrix`                         |         17/50 |    1 |     0 |    2 |       14 |         12/31 |
| `matrixInput`                    |          7/34 |    0 |     0 |    1 |        6 |          4/26 |
| `max`                            |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `md`                             |          2/16 |    1 |     0 |    0 |        1 |          0/10 |
| `mdash`                          |           1/8 |    0 |     0 |    0 |        1 |           1/6 |
| `mdn`                            |          2/16 |    1 |     0 |    0 |        1 |          0/10 |
| `me`                             |          3/17 |    1 |     0 |    0 |        2 |          0/10 |
| `mean`                           |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `median`                         |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `men`                            |          3/18 |    1 |     0 |    0 |        2 |          0/10 |
| `min`                            |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `mod`                            |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `module`                         |           1/2 |    0 |     0 |    1 |        0 |           0/7 |
| `moduleAttributes`               |           0/3 |    0 |     0 |    0 |        0 |           0/6 |
| `mrow`                           |          3/18 |    1 |     0 |    0 |        2 |          3/11 |
| `nbsp`                           |           1/8 |    0 |     0 |    0 |        1 |           1/6 |
| `ndash`                          |           1/8 |    0 |     0 |    0 |        1 |           1/6 |
| `not`                            |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `note`                           |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `number`                         |          2/24 |    1 |     0 |    0 |        1 |          1/19 |
| `objectives`                     |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `odeSystem`                      |          1/33 |    0 |     0 |    0 |        1 |          2/20 |
| `ol`                             |          1/19 |    0 |     0 |    0 |        1 |          0/17 |
| `option`                         |           1/9 |    0 |     0 |    1 |        0 |           2/8 |
| `or`                             |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `orbitalDiagram`                 |           0/8 |    0 |     0 |    0 |        0 |           1/7 |
| `orbitalDiagramInput`            |          0/14 |    0 |     0 |    0 |        0 |           0/9 |
| `p`                              |          1/20 |    0 |     0 |    0 |        1 |          0/15 |
| `page`                           |           0/8 |    0 |     0 |    0 |        0 |           0/6 |
| `paginator`                      |           0/9 |    0 |     0 |    0 |        0 |           0/7 |
| `paginatorControls`              |          4/11 |    0 |     0 |    0 |        4 |          0/10 |
| `parabola`                       |          2/37 |    1 |     0 |    0 |        1 |         10/30 |
| `paragraphs`                     |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `parsons`                        |          3/27 |    0 |     0 |    0 |        3 |          1/13 |
| `part`                           |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `pegboard`                       |          0/12 |    0 |     0 |    0 |        0 |          1/11 |
| `periodicSet`                    |         19/58 |    1 |     0 |    2 |       16 |         13/34 |
| `piecewiseFunction`              |         18/51 |    0 |     2 |    0 |       16 |         11/27 |
| `pile`                           |           0/3 |    0 |     0 |    0 |        0 |           0/8 |
| `pluralize`                      |          7/27 |    1 |     0 |    0 |        6 |          2/13 |
| `point`                          |          4/38 |    0 |     0 |    0 |        4 |          4/29 |
| `polygon`                        |          0/40 |    0 |     0 |    0 |        0 |          4/38 |
| `polyline`                       |          0/33 |    0 |     0 |    0 |        0 |          2/32 |
| `pre`                            |           0/7 |    0 |     0 |    0 |        0 |           0/6 |
| `premise`                        |           0/8 |    0 |     0 |    0 |        0 |           0/7 |
| `pretzel`                        |          4/28 |    0 |     1 |    0 |        3 |          6/18 |
| `problem`                        |          1/33 |    0 |     1 |    0 |        0 |          1/34 |
| `problems`                       |          1/33 |    0 |     1 |    0 |        0 |          0/34 |
| `product`                        |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `proof`                          |          2/30 |    0 |     1 |    0 |        1 |          0/32 |
| `q`                              |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `question`                       |          1/33 |    0 |     1 |    0 |        0 |          1/34 |
| `ray`                            |          1/25 |    1 |     0 |    0 |        0 |          2/22 |
| `rectangle`                      |          2/42 |    0 |     0 |    0 |        2 |         14/41 |
| `ref`                            |          1/11 |    0 |     0 |    0 |        1 |           1/9 |
| `regionBetweenCurveXAxis`        |          0/15 |    0 |     0 |    0 |        0 |          1/15 |
| `regionBetweenCurves`            |          0/16 |    0 |     0 |    0 |        0 |          1/15 |
| `regionHalfPlane`                |          0/15 |    0 |     0 |    0 |        0 |          3/13 |
| `regularPolygon`                 |          2/45 |    0 |     0 |    0 |        2 |         13/47 |
| `repeat`                         |           0/7 |    0 |     0 |    0 |        0 |           1/9 |
| `repeatForSequence`              |           0/7 |    0 |     0 |    0 |        0 |          1/15 |
| `rightHandSide`                  |         12/50 |    1 |     0 |    2 |        9 |          1/28 |
| `round`                          |          8/52 |    1 |     0 |    2 |        5 |          6/30 |
| `row`                            |          0/13 |    0 |     0 |    0 |        0 |          0/12 |
| `rq`                             |           1/8 |    0 |     0 |    0 |        1 |           1/6 |
| `rsq`                            |           1/8 |    0 |     0 |    0 |        1 |           1/6 |
| `sampleMultivariateRandomNumber` |          1/20 |    0 |     0 |    1 |        0 |          1/13 |
| `samplePrimeNumbers`             |          0/13 |    0 |     0 |    0 |        0 |          1/17 |
| `sampleRandomNumbers`            |          4/32 |    0 |     0 |    0 |        4 |          1/34 |
| `sbsGroup`                       |          5/12 |    0 |     0 |    0 |        5 |          0/11 |
| `searchSorted`                   |          1/13 |    0 |     0 |    0 |        1 |          2/16 |
| `section`                        |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `select`                         |           1/8 |    0 |     0 |    0 |        1 |          1/10 |
| `selectFromSequence`             |          0/13 |    0 |     0 |    0 |        0 |          1/22 |
| `selectPrimeNumbers`             |          0/13 |    0 |     0 |    0 |        0 |          1/18 |
| `selectRandomNumbers`            |          4/32 |    0 |     0 |    0 |        4 |          1/32 |
| `sequence`                       |          0/13 |    0 |     0 |    0 |        0 |          1/18 |
| `series`                         |          3/17 |    0 |     0 |    0 |        3 |           2/8 |
| `setSmallToZero`                 |          6/51 |    1 |     0 |    2 |        3 |          6/29 |
| `setup`                          |           0/3 |    0 |     0 |    0 |        0 |           0/6 |
| `shortDescription`               |           1/9 |    0 |     0 |    0 |        1 |           0/6 |
| `shuffle`                        |           0/8 |    0 |     0 |    0 |        0 |           1/8 |
| `sideBySide`                     |          5/12 |    0 |     0 |    0 |        5 |          0/11 |
| `sign`                           |          6/50 |    1 |     0 |    2 |        3 |          6/28 |
| `slider`                         |          2/26 |    0 |     0 |    0 |        2 |          2/24 |
| `slopeField`                     |          0/16 |    0 |     0 |    0 |        0 |          1/16 |
| `solution`                       |           0/8 |    0 |     0 |    0 |        0 |           0/6 |
| `solveEquations`                 |          1/12 |    0 |     0 |    0 |        1 |          1/10 |
| `sort`                           |           0/8 |    0 |     0 |    0 |        0 |          1/11 |
| `sortIndices`                    |          0/13 |    0 |     0 |    0 |        0 |          1/16 |
| `span`                           |          1/19 |    0 |     0 |    0 |        1 |          0/15 |
| `split`                          |           0/3 |    0 |     0 |    0 |        0 |           1/9 |
| `spreadsheet`                    |          5/28 |    0 |     0 |    2 |        3 |          0/16 |
| `sq`                             |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `stack`                          |           0/7 |    0 |     0 |    0 |        0 |           0/6 |
| `standardDeviation`              |          6/53 |    1 |     0 |    2 |        3 |         10/31 |
| `statement`                      |          1/19 |    0 |     0 |    0 |        1 |          0/15 |
| `stickyGroup`                    |          1/15 |    0 |     0 |    0 |        1 |          3/13 |
| `styleDefinition`                |           0/6 |    0 |     0 |    0 |        0 |          1/44 |
| `stylePalette`                   |           0/7 |    0 |     0 |    0 |        0 |           1/7 |
| `subsection`                     |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `subsetOfReals`                  |         20/55 |    1 |     0 |    2 |       17 |          8/30 |
| `subsetOfRealsInput`             |          1/17 |    0 |     0 |    0 |        1 |          0/11 |
| `substitute`                     |          0/13 |    0 |     0 |    0 |        0 |          4/18 |
| `subsubsection`                  |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `sum`                            |          6/52 |    1 |     0 |    2 |        3 |         10/30 |
| `summaryStatistics`              |          1/25 |    0 |     0 |    0 |        1 |          1/12 |
| `table`                          |          0/10 |    0 |     0 |    0 |        0 |           0/8 |
| `tabular`                        |          0/16 |    0 |     0 |    0 |        0 |          0/14 |
| `tag`                            |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `tagc`                           |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `tage`                           |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `tally`                          |          1/14 |    0 |     0 |    0 |        1 |          1/14 |
| `task`                           |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `term`                           |           1/8 |    0 |     0 |    0 |        1 |           0/6 |
| `text`                           |          1/25 |    1 |     0 |    0 |        0 |          1/12 |
| `textInput`                      |          4/30 |    1 |     0 |    0 |        3 |          3/17 |
| `theorem`                        |          1/33 |    0 |     1 |    0 |        0 |          0/33 |
| `title`                          |           0/9 |    0 |     0 |    0 |        0 |           0/6 |
| `triangle`                       |          0/40 |    0 |     0 |    0 |        0 |          4/38 |
| `triggerSet`                     |          2/12 |    1 |     0 |    0 |        1 |          3/14 |
| `ul`                             |          1/19 |    0 |     0 |    0 |        1 |          0/17 |
| `variance`                       |          6/53 |    1 |     0 |    2 |        3 |         10/31 |
| `variantControl`                 |           0/7 |    0 |     0 |    0 |        0 |          1/12 |
| `vector`                         |          1/40 |    0 |     0 |    0 |        1 |          4/32 |
| `vectorField`                    |          0/17 |    0 |     0 |    0 |        0 |          1/17 |
| `video`                          |          1/20 |    0 |     0 |    0 |        1 |          2/13 |
| `when`                           |          1/24 |    0 |     0 |    0 |        1 |          4/19 |
| `wrapFunctionPeriodic`           |         30/54 |    0 |     2 |    0 |       28 |         20/35 |
| `wrapNumberPeriodic`             |         21/52 |    1 |     0 |    2 |       18 |         12/30 |
| `xLabel`                         |          4/19 |    1 |     0 |    0 |        3 |          6/13 |
| `xor`                            |          0/21 |    0 |     0 |    0 |        0 |         13/18 |
| `yLabel`                         |          4/19 |    1 |     0 |    0 |        3 |          6/13 |
