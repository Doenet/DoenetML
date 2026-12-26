# Size limits

The sizes an author or a reader can reach that the core caps, and what a
document past one does. The constants, with why each is what it is, are in
`crates/cells-core/src/limits.rs`; a limit kept elsewhere is named in the
table.

A limit passed at load by what the DoenetML fixes, or by a count an input
gives, is an error at its tag, and the rest of the document loads. One a
reader's change would pass refuses the change, with a warning at the input,
and the document stays as it was.

| Limit                                                                                                  | Most      | Past it                                                                                                |
| ------------------------------------------------------------------------------------------------------ | --------- | ------------------------------------------------------------------------------------------------------ |
| Components of a document, repeat iterations counted                                                    | 250,000   | `cells-too-large` at the repeat                                                                        |
| Cells of a document                                                                                    | 5,000,000 | `cells-too-large` at the repeat                                                                        |
| Items a live list gives an operator that reads each (`MAX_READ_ITEMS`, `components/operators/sort.rs`) | 254       | an error at the operator, or the change refused                                                        |
| Values written in a `<repeat for>`, a list among them counted by its entries only where its length is fixed | 254 | `cells-unsupported` at the repeat; one `$list` alone has only the document's limit |
| Values a `<selectFromSequence>` or a typed `<repeatForSequence>` lists (`MAX_SEQUENCE`)                | 1,000     | `cells-unsupported` at it; a `<sequence>` has only the document's limit                                |
| Numbers of a sampler (`numSamples`)                                                                    | 1,000     | an error at the sampler, or the change refused                                                         |
| Boxes of a `<matrixInput>`                                                                             | 253       | `cells-too-large`                                                                                      |
| Entries of a `<matrix>`                                                                                | 100,000   | `cells-too-large`                                                                                      |
| Variables of a function                                                                                | 63        | `cells-too-large`; a larger `numInputs` is ignored, with a warning                                     |
| `numOutputs` of a function                                                                             | 1,000     | ignored, with a warning                                                                                |
| Choices of a `<choiceInput>` with `selectMultiple`, or that an answer chooses among                    | 63        | `cells-unsupported`                                                                                    |
| Cases of a `<conditionalContent>`                                                                      | 63        | `cells-unsupported`                                                                                    |
| Categories, or cut points, of a `<tally>`, and its operands, together                                  | 64        | `cells-unsupported`                                                                                    |
| Values a `<selectFromSequence>` leaves out, and its combinations' entries                              | 60        | `cells-unsupported`                                                                                    |
| Vertices of a polygon                                                                                  | 100       | `cells-unsupported`; a regular polygon has 100                                                         |
| Vertices of a rigid polygon                                                                            | 30        | `cells-unsupported`                                                                                    |
| Points of a `<cobwebPolyline>` (`MAX_VERTICES`, `components/geometry/cobweb_polyline.rs`)              | 18        | it shows the first 18 (`cells-limit-reached`)                                                          |
| Points a `<function>` goes through (`MAX_THROUGH`, `components/values/curve.rs`)                       | 49        | an error at the function, or the change refused; 16 where it is given maxima, minima or extrema        |
| Variables, and values, of the function a `<functionIterates>` iterates                                 | 8         | `cells-unsupported`                                                                                    |
| Values of a `<periodicSet>`'s `asList`                                                                 | 1,000     | the list ends there                                                                                    |
| References in one math                                                                                 | 255       | an error at the math                                                                                   |
| Terms of a sum or product in math text, and depth of a math                                            | 512       | `cells-bad-math`                                                                                       |
| Nodes of a symbolic iterate of a `<functionIterates>`                                                  | 32,768    | that iterate and those after it are blank (`cells-limit-reached`, said at load for a written count)    |
| Ports of one element                                                                                   | 4,096     | `cells-too-large` at the element                                                                       |
| Length of a text a document computes                                                                   | 1 MB      | cut there                                                                                              |
| Text a document holds in all                                                                           | 256 MB    | a new text has no value                                                                                |
| Nesting of elements                                                                                    | 100       | the document is refused                                                                                |
| Presses one action sets off in turn                                                                    | 64        | the rest are left out                                                                                  |

Real documents are far from these. Of the 7,234 the docs and the spec cases
hold (2026-12-25; `scripts/fuzz-corpus.mjs` writes them out), none makes
5,000 components, and none passes a limit but the few spec cases about a
`<tally>` and a `<selectFromSequence>` of many values.
