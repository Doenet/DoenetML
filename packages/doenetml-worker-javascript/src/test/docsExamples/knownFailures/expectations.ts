// The expectations of docs examples that a core is known to fail, by
// `exampleKey`: a docs example's `yaml expect` block, run as a case
// (`../docsExamples.ts`). Each entry names the issue that tracks the core's
// gap, says in one line how the expectation fails, and lists in `fails` what
// fails: substrings of the failure lines the runner reports
// (`../../principles/namedFailures.ts`). A listed expectation must fail as
// `fails` names: one that passes, fails in a way `fails` doesn't name, or no
// longer fails in a way it names, fails its test. Remove an entry of `fails`
// when its failure is fixed, and the whole entry when nothing fails.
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
import type { NamedFailure } from "../../principles/namedFailures";

export const EXPECTATION_KNOWN_FAILURES: Record<
    CoreName,
    Record<string, NamedFailure>
> = {
    js: {},
    cells: {
        "reference/point.mdx#1c0f86f0a1": {
            ref: "#3320, #3292",
            reason: "the point is missing from <m>P = $p</m>, and no marker style is sent",
            fails: [
                "after the load: shows",
                "after the load: renders p: style.markerColor",
                "after the load: renders p: style.markerStyle",
                "after the load: renders p: style.markerSize",
                "after the load: renders p: style.filled",
                "after step 1 (drag): shows",
            ],
        },
        "reference/point.mdx#da9a287185": {
            ref: "#3320",
            reason: "the point is missing from <m>P = $p</m>",
            fails: ["after the load: shows", "after step 1 (drag): shows"],
        },
        "reference/point.mdx#4668ac1227": {
            ref: "#3320, #3292",
            reason: "the points are missing from their <m>, and no label is sent",
            fails: [
                "after the load: shows",
                "after the load: renders p1: label",
                "after the load: renders p2: label",
                "after the load: renders p3: label",
            ],
        },
        "reference/point.mdx#f280ac0c4c": {
            ref: "#3320, #3292",
            reason: "the points are missing from their <m>, and no label is sent",
            fails: [
                "after the load: shows",
                "after the load: renders A: label",
                "after the load: renders B: label",
                "after the load: renders B: labelHasLatex",
            ],
        },
        "reference/point.mdx#d2e27b8573": {
            ref: "#3292",
            reason: "no marker or label style is sent",
            fails: [
                "after the load: renders P1: style.markerColor",
                "after the load: renders P1: style.markerColorDarkMode",
                "after the load: renders P1: style.markerStyle",
                "after the load: renders P1: style.labelColor",
                "after the load: renders P1: style.labelColorDarkMode",
                "after the load: renders P2: style.markerColor",
                "after the load: renders P2: style.markerColorDarkMode",
                "after the load: renders P2: style.markerStyle",
                "after the load: renders P2: style.labelColor",
                "after the load: renders P2: style.labelColorDarkMode",
                "after the load: renders P3: style.markerColor",
                "after the load: renders P3: style.markerColorDarkMode",
                "after the load: renders P3: style.markerStyle",
                "after the load: renders P3: style.labelColor",
                "after the load: renders P3: style.labelColorDarkMode",
                "after the load: renders P4: style.markerColor",
                "after the load: renders P4: style.markerColorDarkMode",
                "after the load: renders P4: style.markerStyle",
                "after the load: renders P4: style.labelColor",
                "after the load: renders P4: style.labelColorDarkMode",
                "after the load: renders P5: style.markerColor",
                "after the load: renders P5: style.markerColorDarkMode",
                "after the load: renders P5: style.markerStyle",
                "after the load: renders P5: style.labelColor",
                "after the load: renders P5: style.labelColorDarkMode",
                "after the load: renders P6: style.markerColor",
                "after the load: renders P6: style.markerColorDarkMode",
                "after the load: renders P6: style.markerStyle",
                "after the load: renders P6: style.labelColor",
                "after the load: renders P6: style.labelColorDarkMode",
            ],
        },
        "reference/point.mdx#3a12466c70": {
            ref: "#3320",
            reason: "the points are missing from their <m>",
            fails: ["after the load: shows", "after step 3 (drag): shows"],
        },
        "reference/point.mdx#90f3dbc218": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>",
            fails: ["after the load: shows", "after step 1 (drag): shows"],
        },
        "reference/point.mdx#a1c297c023": {
            ref: "#3000, #2985, #3178",
            reason: "xTickScaleFactor on <graph> and anchor on <booleanInput> are errors, and an info at load says a request on p.y is dropped",
            fails: [
                'after the load: unexpected info cells-request-meets-no-inverse at "<point name=\\"p\\" styleNumber=\\"2\\">',
                'after the load: unexpected error cells-unsupported-attribute at "<booleanInput name=\\"on\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<graph size=\\"small\\" xMin=\\"-5pi\\"',
            ],
        },
        "reference/point.mdx#7bfc9eb9ef": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>",
            fails: ["after the load: shows"],
        },
        "reference/point.mdx#43e4ec9302": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>",
            fails: ["after the load: shows"],
        },
        "reference/point.mdx#8e50280efa": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>",
            fails: ["after the load: shows"],
        },
        "reference/point.mdx#d866e3e05f": {
            ref: "#3292",
            reason: "no label is sent",
            fails: [
                "after the load: renders A: label",
                "after the load: renders B: label",
                "after the load: renders C: label",
                "after the load: renders D: label",
                "after the load: renders E: label",
                "after the load: renders F: label",
                "after the load: renders G: label",
                "after the load: renders H: label",
            ],
        },
        "reference/point.mdx#842851163a": {
            ref: "#2985",
            reason: "showCoordsWhenDragging is an unsupported attribute, and no property",
            fails: [
                "after the load: shows",
                "after the load: $A.showCoordsWhenDragging is",
                "after the load: $B.showCoordsWhenDragging is",
                'after the load: unexpected error cells-unsupported-attribute at "<point name=\\"B\\" showCoordsWhenDraggin',
            ],
        },
        "reference/point.mdx#0b601ff63b": {
            ref: "#2985",
            reason: "hideOffGraphIndicator is an unsupported attribute, and no property",
            fails: [
                "after the load: shows",
                "after the load: $A.hideOffGraphIndicator is",
                "after the load: $B.hideOffGraphIndicator is",
                'after the load: unexpected error cells-unsupported-attribute at "<point name=\\"A\\" labelIsName',
            ],
        },
        "reference/point.mdx#709d712646": {
            ref: "#3292",
            reason: "no marker style is sent",
            fails: [
                "after the load: renders circle: style.markerStyle",
                "after the load: renders circle: style.filled",
                "after the load: renders square: style.markerStyle",
                "after the load: renders square: style.filled",
                "after the load: renders triangle: style.markerStyle",
                "after the load: renders triangle: style.filled",
                "after the load: renders diamond: style.markerStyle",
                "after the load: renders diamond: style.filled",
                "after the load: renders triangleDown: style.markerStyle",
                "after the load: renders triangleDown: style.filled",
                "after the load: renders triangleLeft: style.markerStyle",
                "after the load: renders triangleLeft: style.filled",
                "after the load: renders cross: style.markerStyle",
                "after the load: renders cross: style.filled",
                "after the load: renders plus: style.markerStyle",
                "after the load: renders plus: style.filled",
            ],
        },
        "reference/point.mdx#29dcf4a62d": {
            ref: "#3292",
            reason: "no marker size is sent",
            fails: [
                "after the load: renders size3: style.markerSize",
                "after the load: renders size6: style.markerSize",
                "after the load: renders size10: style.markerSize",
                "after the load: renders size16: style.markerSize",
            ],
        },
        "reference/point.mdx#a4b84b13cd": {
            ref: "#3292",
            reason: "whether the marker is filled is not sent",
            fails: [
                "after the load: renders filled: style.filled",
                "after the load: renders open: style.filled",
            ],
        },
        "reference/point.mdx#61d7f73106": {
            ref: "#2985, #3292",
            reason: "applyStyleToLabel and maskLabel are unsupported attributes, and no label or style is sent",
            fails: [
                "after the load: shows",
                "after the load: renders A: label",
                "after the load: renders A: style.markerColor",
                "after the load: renders A: style.markerColorDarkMode",
                "after the load: renders A: style.labelColor",
                "after the load: renders A: style.labelColorDarkMode",
                "after the load: renders B: label",
                "after the load: renders B: style.markerColor",
                "after the load: renders B: style.markerColorDarkMode",
                "after the load: renders B: style.labelColor",
                "after the load: renders B: style.labelColorDarkMode",
                'after the load: unexpected error cells-unsupported-attribute at "<point \\n    name=\\"A\\" layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n',
                'after the load: unexpected error cells-unsupported-attribute at "<point \\n    name=\\"B\\" \\n    applyStyleToLabel \\n',
                "after step 1 (setBoolean): shows",
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<point \\n    name=\\"A\\" layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n',
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<point \\n    name=\\"B\\" \\n    applyStyleToLabel \\n',
            ],
        },
        "reference/point.mdx#1a85207c2b": {
            ref: "#2989, #2985",
            reason: "a point has no xs or showCoordsWhenDragging property",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$p.xs"',
                'after the load: unexpected error cells-unknown-prop at "$p.showCoordsWhenDragging"',
            ],
        },
        "reference/point.mdx#63a51aec9f": {
            ref: "#2989",
            reason: "a point has no numDimensions property",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$p.numDimensions"',
            ],
        },
        "reference/point.mdx#4136b31943": {
            ref: "#3163",
            reason: "a point has no latex property",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$p.latex"',
            ],
        },
        "reference/point.mdx#df796a4a01": {
            ref: "#3320",
            reason: "the point is missing from <m>p = $p</m>, and constraintUsed shows as 0 or 1",
            fails: [
                "after the load: shows",
                "after step 1 (drag): shows",
                "after step 2 (drag): shows",
            ],
        },
    },
};
