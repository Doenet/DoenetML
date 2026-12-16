// The expectations of docs examples that a core is known to fail, by
// `exampleKey`: a docs example's `yaml expect` block, run as a case
// (`../docsExamples.ts`). Each entry names the issue that tracks the core's
// gap and says in one line how the expectation fails. A listed expectation
// that passes fails its test, so remove its entry when the core is fixed.
//
// A `ref` may name more than one issue, when the expectation fails for more
// than one reason: the entry goes once all of them are fixed.
//
// This list is kept by hand: unlike `js.ts` and `cells.ts`, it isn't
// generated, since each entry needs the issue of the gap it shows. The key
// is the example's file and the hash of its source, as in those lists, so
// editing the example's source changes its key, and editing the expectation
// or the rest of the page doesn't.
import type { CoreName } from "../../utils/headless-cores";
import type { KnownFailure } from "./knownFailure";

export const EXPECTATION_KNOWN_FAILURES: Record<
    CoreName,
    Record<string, KnownFailure>
> = {
    js: {},
    cells: {
        "reference/point.mdx#1c0f86f0a1": {
            ref: "#3320, #3292",
            reason: "the point is missing from <m>P = $p</m>, and no marker style is sent",
        },
        "reference/point.mdx#da9a287185": {
            ref: "#3320",
            reason: "the point is missing from <m>P = $p</m>",
        },
        "reference/point.mdx#4668ac1227": {
            ref: "#3320, #3292",
            reason: "the points are missing from their <m>, and no label is sent",
        },
        "reference/point.mdx#f280ac0c4c": {
            ref: "#3320, #3292",
            reason: "the points are missing from their <m>, and no label is sent",
        },
        "reference/point.mdx#d2e27b8573": {
            ref: "#3292",
            reason: "no marker or label style is sent",
        },
        "reference/point.mdx#3a12466c70": {
            ref: "#3320",
            reason: "the points are missing from their <m>",
        },
        "reference/point.mdx#90f3dbc218": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>",
        },
        "reference/point.mdx#a1c297c023": {
            ref: "#3000, #2985, #3178",
            reason: "xTickScaleFactor on <graph> and anchor on <booleanInput> are errors, and an info at load says a request on p.y is dropped",
        },
        "reference/point.mdx#7bfc9eb9ef": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>",
        },
        "reference/point.mdx#43e4ec9302": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>",
        },
        "reference/point.mdx#8e50280efa": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>",
        },
        "reference/point.mdx#d866e3e05f": {
            ref: "#3292",
            reason: "no label is sent",
        },
        "reference/point.mdx#842851163a": {
            ref: "#2985",
            reason: "showCoordsWhenDragging is an unsupported attribute, and no property",
        },
        "reference/point.mdx#0b601ff63b": {
            ref: "#2985",
            reason: "hideOffGraphIndicator is an unsupported attribute, and no property",
        },
        "reference/point.mdx#709d712646": {
            ref: "#3292",
            reason: "no marker style is sent",
        },
        "reference/point.mdx#29dcf4a62d": {
            ref: "#3292",
            reason: "no marker size is sent",
        },
        "reference/point.mdx#a4b84b13cd": {
            ref: "#3292",
            reason: "whether the marker is filled is not sent",
        },
        "reference/point.mdx#61d7f73106": {
            ref: "#2985, #3292",
            reason: "applyStyleToLabel and maskLabel are unsupported attributes, and no label or style is sent",
        },
        "reference/point.mdx#1a85207c2b": {
            ref: "#3163, #2985",
            reason: "a point has no xs or showCoordsWhenDragging property",
        },
        "reference/point.mdx#63a51aec9f": {
            ref: "#3163",
            reason: "a point has no numDimensions property",
        },
        "reference/point.mdx#4136b31943": {
            ref: "#3163",
            reason: "a point has no latex property",
        },
        "reference/point.mdx#df796a4a01": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>, and constraintUsed shows as 0 or 1",
        },
    },
};
