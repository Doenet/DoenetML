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
    js: {
        "concepts/essentialConcepts.mdx#7c79006931": {
            ref: "#4007",
            reason: "pt is converted with a rounded factor: 450pt is 599.9999999998499px",
            fails: ["after the load: renders d: width"],
        },
        "concepts/essentialConcepts.mdx#20338cbf15": {
            ref: "#1788",
            reason: "em is read as a multiple of 100%, so 20em and 6em are past 100% and capped there, with warnings",
            fails: [
                "after the load: renders essay: width",
                "after the load: renders essay: height",
                'after the load: unexpected warning doenet-w0220 at "width=\\"20em\\""',
                'after the load: unexpected warning doenet-w0220 at "height=\\"6em\\""',
            ],
        },
        "concepts/essentialConcepts.mdx#7c5aae89a4": {
            ref: "#3072, #4043",
            reason: "a size written that can't be read is a warning, not an error (#3072); one from a reference gets no diagnostic: no warning from a value that can't change, past 100% or unreadable, and no info from an input's value it can't read (#4043)",
            fails: [
                'no error at "width=\\"300 furlongs\\""',
                'no error at "width=\\"wide\\""',
                'no error at "width=\\"-50px\\""',
                'no error at "width=\\"huge\\""',
                'no warning at "width=\\"$m\\""',
                'no warning at "width=\\"$s\\""',
                'no info at "width=\\"$w px\\""',
                'unexpected warning doenet-w0218 at "width=\\"300 furlongs\\""',
                'unexpected warning doenet-w0218 at "width=\\"wide\\""',
                'unexpected warning doenet-w0218 at "width=\\"-50px\\""',
                'unexpected warning doenet-w0218 at "width=\\"huge\\""',
            ],
        },
        "reference/mathInput.mdx#e81cce0330": {
            ref: "#4005",
            reason: "minWidth is an integer, not a size: its value is a number, not 50px",
            fails: [
                "after the load: $mi1.minWidth is",
                "after the load: $mi2.minWidth is",
                "after the load: $mi3.minWidth is",
            ],
        },
        "reference/mathInput.mdx#4efac63c51": {
            ref: "#4005",
            reason: "minWidth is an integer, not a size: it shows as 50, not 50px",
            fails: ["after the load: shows"],
        },
        "reference/textInput.mdx#08213df71f": {
            ref: "#4006",
            reason: "a size property is a <componentSize>, which shows nothing and has no text value",
            fails: ["after the load: $ti.width is"],
        },
        "reference/selectPrimeNumbers.mdx#80d6adef52": {
            ref: "#3888",
            reason: "an info that some variants may repeat, at a constant exclude with from",
            fails: [
                'after the load (variant 1): unexpected info doenet-i0034 at "<selectPrimeNumbers',
                'after the load (variant 2): unexpected info doenet-i0034 at "<selectPrimeNumbers',
            ],
        },
        "reference/selectFromSequence.mdx#9887f8e6b6": {
            ref: "#3888",
            reason: "an info that some variants may repeat, at sort, which does not stop the count",
            fails: [
                'after the load (variant 1): unexpected info doenet-i0031 at "<selectFromSequence',
                'after the load (variant 2): unexpected info doenet-i0031 at "<selectFromSequence',
                'after the load (variant 3): unexpected info doenet-i0031 at "<selectFromSequence',
            ],
        },
        "reference/selectPrimeNumbers.mdx#6b33a8456d": {
            ref: "#3888",
            reason: "an info that some variants may repeat, at sort, which does not stop the count",
            fails: [
                'after the load (variant 1): unexpected info doenet-i0031 at "<selectPrimeNumbers',
                'after the load (variant 2): unexpected info doenet-i0031 at "<selectPrimeNumbers',
            ],
        },
        "reference/boolean.mdx#a123486f81": {
            ref: "#374",
            reason: "the allowed error is a part of the smaller number, so 99.005 doesn't match 100",
            fails: ["after step 3 (typeMath): shows"],
        },
        "reference/collect.mdx#f97b8f1e44": {
            ref: "#3797",
            reason: "the info for the empty count is at the whole repeatForSequence, and stays once a count is typed",
            fails: [
                'after the load: no info at "to=\\"$n\\""',
                'after the load: unexpected info doenet-i0014 at "<repeatForSequence name=\\"wordRepeat\\"',
                'after step 1 (typeMath): unexpected info doenet-i0014 at "<repeatForSequence name=\\"wordRepeat\\"',
                'after step 2 (typeText): unexpected info doenet-i0014 at "<repeatForSequence name=\\"wordRepeat\\"',
                'after step 3 (typeText): unexpected info doenet-i0014 at "<repeatForSequence name=\\"wordRepeat\\"',
            ],
        },
        "reference/collect.mdx#3bea1b015a": {
            ref: "#3797",
            reason: "the info for the empty count is at the whole repeatForSequence, and stays once a count is typed",
            fails: [
                'after the load: no info at "to=\\"$n\\""',
                'after the load: unexpected info doenet-i0014 at "<repeatForSequence from=\\"1\\"',
                'after step 1 (typeMath): unexpected info doenet-i0014 at "<repeatForSequence from=\\"1\\"',
            ],
        },
        "reference/integer.mdx#4ba5ea0a23": {
            ref: "#3210",
            reason: "an integer computed from the empty input is NaN, not a blank",
            fails: ["after the load: shows"],
        },
        "reference/integer.mdx#a3e07053c6": {
            ref: "#3210",
            reason: "an integer computed from the empty input is NaN, not a blank",
            fails: ["after the load: shows"],
        },
        "reference/math.mdx#ff8fb21b36": {
            ref: "#3490",
            reason: "x+ typed into the input is read as one symbol, \\operatorname{x+}, not x + ＿",
            fails: ["after step 1 (typeMath): shows"],
        },
        "reference/number.mdx#2d980d1afb": {
            ref: "#3210",
            reason: "a number computed from the empty input is NaN, not a blank",
            fails: ["after the load: shows"],
        },
        "reference/repeatForSequence.mdx#2171f68d25": {
            ref: "#3797",
            reason: "the info that to is blank marks the whole tag, not the attribute, and stays once it is a number",
            fails: [
                'after the load: no info at "to=\\"$n\\""',
                'after the load: unexpected info doenet-i0014 at "<repeatForSequence \\n  name=\\"inputs\\"',
                'after step 1 (typeMath): unexpected info doenet-i0014 at "<repeatForSequence \\n  name=\\"inputs\\"',
                'after step 2 (typeMath): unexpected info doenet-i0014 at "<repeatForSequence \\n  name=\\"inputs\\"',
                'after step 3 (typeMath): unexpected info doenet-i0014 at "<repeatForSequence \\n  name=\\"inputs\\"',
            ],
        },
        "reference/repeatForSequence.mdx#786699b151": {
            ref: "#3797",
            reason: "the info that to is blank marks the whole tag, not the attribute, and stays once it is a number",
            fails: [
                'after the load: no info at "to=\\"$n\\""',
                'after the load: unexpected info doenet-i0014 at "<repeatForSequence name=\\"randomPoints\\"',
                'after step 1 (typeMath): unexpected info doenet-i0014 at "<repeatForSequence name=\\"randomPoints\\"',
            ],
        },
        "reference/graph.mdx#8e8a2d17e1": {
            ref: "#4006",
            reason: "$g.width is a size property, which shows nothing",
            fails: ["after the load: shows"],
        },
        "reference/polygon.mdx#1668e9ee10": {
            ref: "#3797",
            reason: "the info for the empty count stays once a count is typed",
            fails: [
                'after step 1 (typeMath): unexpected info doenet-i0014 at "<repeatForSequence ',
            ],
        },
        "reference/triggerSet.mdx#46aa0b040a": {
            ref: "#3636",
            reason: "labelIsName lowercases the word after the split: change stuff",
            fails: ["after the load: $changeStuff.label is"],
        },
        "reference/updateValue.mdx#21a22ebcd7": {
            ref: "#3940",
            reason: "what is chained to an action whose target isn't shown doesn't run",
            fails: ["after step 3 (click): clicks shows"],
        },
        "reference/updateValue.mdx#b93a82a703": {
            ref: "#4120",
            reason: "a warning at load (w0203), not an error: the updateValue is a button",
            fails: [
                "after the load: shows",
                'after the load: no error at "<updateValue name=\\"uv\\"',
                'after the load: unexpected warning doenet-w0203 at "<updateValue name=\\"uv\\"',
            ],
        },
        "reference/sort.mdx#0feaa19247": {
            ref: "#3210",
            reason: "the blank entry of a number list is NaN, not a blank: the list and the sort show NaN",
            fails: ["after the load: shows"],
        },
    },
    cells: {
        "reference/function.mdx#fe3f599b07": {
            ref: "#2983",
            reason: "no info at a styleNumber written on a function drawn as text",
            fails: ['after the load: no info at "styleNumber=\\"2\\""'],
        },
        "reference/function.mdx#143186dda8": {
            ref: "#2983",
            reason: "the style descriptions are unknown properties: an error box for each",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$f.styleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$f.styleDescriptionWithNoun"',
                'after the load: unexpected error cells-unknown-prop at "$g.styleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$g.styleDescriptionWithNoun"',
                'after the load: unexpected error cells-unknown-prop at "$h.styleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$h.styleDescriptionWithNoun"',
            ],
        },
        "reference/functionIterates.mdx#5786d86662": {
            ref: "#3645",
            reason: "a functionIterates written in text shows nothing",
            fails: ["after the load: shows"],
        },
        "reference/functionIterates.mdx#d4f536ab17": {
            ref: "#3645, #3436",
            reason: "a function and a functionIterates in text show nothing, and an iterate picked by index shows as a tuple",
            fails: ["after the load: shows"],
        },
        "reference/circle.mdx#4330e54d0f": {
            ref: "#3447",
            reason: "throughPoints gives one coordinate, not points",
            fails: [
                "after the load: $c.throughPoints[1] is",
                "after the load: $c.throughPoints[2] is",
                "after the load: $c.throughPoints[3] is",
            ],
        },
        "reference/circle.mdx#38fc70bc69": {
            ref: "#3447",
            reason: "throughPoints gives one coordinate, so the graphs draw a number, not the points",
            fails: ["after the load: shows"],
        },
        "reference/circle.mdx#5bc83fa1c7": {
            ref: "#4162, #2982",
            reason: "draggable and hide are unsupported attributes on a circle: errors at the whole tag, the circle can be dragged, and it is still drawn when hidden",
            fails: [
                "after the load: renders circleA: movable",
                'after the load: unexpected error cells-unsupported-attribute at "<circle \\n    name=\\"circleA\\" \\n    layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n    applyStyleToLabel \\n    labelIsName \\n    hide=\\"$hideCircleA\\" \\n    draggable=\\"false\\" \\n    center=\\"(2,2)\\" \\n    radius=\\"5\\"/>": attribute \'draggable\'',
                'after the load: unexpected error cells-unsupported-attribute at "<circle \\n    name=\\"circleA\\" \\n    layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n    applyStyleToLabel \\n    labelIsName \\n    hide=\\"$hideCircleA\\" \\n    draggable=\\"false\\" \\n    center=\\"(2,2)\\" \\n    radius=\\"5\\"/>": attribute \'hide\'',
                "after step 1 (setBoolean): shows",
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<circle \\n    name=\\"circleA\\" \\n    layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n    applyStyleToLabel \\n    labelIsName \\n    hide=\\"$hideCircleA\\" \\n    draggable=\\"false\\" \\n    center=\\"(2,2)\\" \\n    radius=\\"5\\"/>": attribute \'draggable\'',
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<circle \\n    name=\\"circleA\\" \\n    layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n    applyStyleToLabel \\n    labelIsName \\n    hide=\\"$hideCircleA\\" \\n    draggable=\\"false\\" \\n    center=\\"(2,2)\\" \\n    radius=\\"5\\"/>": attribute \'hide\'',
            ],
        },
        "reference/circle.mdx#c031f8797d": {
            ref: "#3447",
            reason: "throughPoints gives one coordinate, not points",
            fails: ["after the load: shows"],
        },
        "reference/circle.mdx#bd7aa0f657": {
            ref: "#2983",
            reason: "the style descriptions are unknown properties: an error box for each",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$circle1.styleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$circle1.styleDescriptionWithNoun"',
                'after the load: unexpected error cells-unknown-prop at "$circle1.fillStyleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$circle1.borderStyleDescription"',
            ],
        },
        "reference/regionHalfPlane.mdx#aa5307ed56": {
            ref: "#3981",
            reason: "a constraint with a half plane written inside it is an error, and the point is not made",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported at "<point name=\\"P\\"',
                "after step 1 (drag): Error: no drag for a <_error>",
            ],
        },
        "reference/regionHalfPlane.mdx#a329e494c6": {
            ref: "#3981",
            reason: "a constraint with a half plane written inside it is an error, and the point is not made",
            fails: [
                "after the load: renders P: it is not drawn",
                'after the load: unexpected error cells-unsupported at "<point name=\\"P\\"',
                "after step 1 (drag): Error: no drag for a <_error>",
            ],
        },
        "reference/regionHalfPlane.mdx#e3bc5bf2dc": {
            ref: "#3981",
            reason: "a constraint with a half plane written inside it is an error, and the point is not made",
            fails: [
                "after the load: renders P: it is not drawn",
                'after the load: unexpected error cells-unsupported at "<point name=\\"P\\"',
                "after step 1 (drag): Error: no drag for a <_error>",
            ],
        },
        "reference/regionHalfPlane.mdx#d4aabd244a": {
            ref: "#3981",
            reason: "a constraint with a half plane written inside it is an error, and the point is not made",
            fails: [
                "after the load: renders P: it is not drawn",
                'after the load: unexpected error cells-unsupported at "<point name=\\"P\\"',
                "after step 1 (drag): Error: no drag for a <_error>",
            ],
        },
        "reference/triangle.mdx#f1ceb19111": {
            ref: "#3616",
            reason: "filled is an unsupported attribute on a triangle: an error at the whole tag",
            fails: [
                'after the load: unexpected error cells-unsupported-attribute at "<triangle name=\\"t\\"',
                'after step 1 (drag): unexpected error cells-unsupported-attribute at "<triangle name=\\"t\\"',
            ],
        },
        "reference/triangle.mdx#be0fa95b4f": {
            ref: "#3447",
            reason: "vertices gives one coordinate, not points",
            fails: ["after the load: shows"],
        },
        "reference/triangle.mdx#747754fce4": {
            ref: "#3616, #4059",
            reason: "filled is an unsupported attribute on a triangle, and an unknown property: an error box for each",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<triangle name=\\"p1\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<triangle name=\\"p2\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<triangle name=\\"p3\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<triangle name=\\"p4\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<triangle name=\\"p5\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<triangle name=\\"p6\\"',
                'after the load: unexpected error cells-unknown-prop at "$p1.filled"',
            ],
        },
        "reference/triangle.mdx#711cb5b3f1": {
            ref: "#3320",
            reason: "draggable reads as a number, 1 or 0",
            fails: ["after the load: shows"],
        },
        "reference/triangle.mdx#4029f972a7": {
            ref: "#3320",
            reason: "verticesDraggable reads as a number, 1 or 0",
            fails: ["after the load: shows"],
        },
        "reference/triangle.mdx#c26b1ccdf7": {
            ref: "#2982",
            reason: "hide is an unsupported attribute on a triangle: an error at the whole tag, and it is still drawn when hidden",
            fails: [
                'after the load: unexpected error cells-unsupported-attribute at "<triangle \\n    name=\\"tri1\\"',
                "after step 1 (setBoolean): shows",
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<triangle \\n    name=\\"tri1\\"',
            ],
        },
        "reference/triangle.mdx#2c91a48ba2": {
            ref: "#3616, #2983",
            reason: "filled is an unsupported attribute on a triangle, and the style descriptions are unknown properties: an error box for each",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<triangle \\n    name=\\"tri1\\"',
                'after the load: unexpected error cells-unknown-prop at "$tri1.styleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$tri1.styleDescriptionWithNoun"',
                'after the load: unexpected error cells-unknown-prop at "$tri1.fillStyleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$tri1.borderStyleDescription"',
            ],
        },
        "reference/cell.mdx#bd0fbda5f0": {
            ref: "#4023",
            reason: "a cell has no colSpan, hAlign, bottomBorder, endBorder or prefill property: cells-unknown-prop",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$c1.colSpan"',
                'after the load: unexpected error cells-unknown-prop at "$c1.hAlign"',
                'after the load: unexpected error cells-unknown-prop at "$c1.bottomBorder"',
                'after the load: unexpected error cells-unknown-prop at "$c2.endBorder"',
                'after the load: unexpected error cells-unknown-prop at "$c2.prefill"',
            ],
        },
        "concepts/essentialConcepts.mdx#7c79006931": {
            ref: "#2995",
            reason: "width is an unsupported attribute: error boxes beside the inputs, and no width is sent",
            fails: [
                "after the load: shows",
                "after the load: renders a: width is not sent",
                "after the load: renders b: width is not sent",
                "after the load: renders c: width is not sent",
                "after the load: renders d: width is not sent",
                "after the load: renders e: width is not sent",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"a\\" width=',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"b\\" width=',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"c\\" width=',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"d\\" width=',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"e\\" width=',
            ],
        },
        "concepts/essentialConcepts.mdx#ee51b5b618": {
            ref: "#2995",
            reason: "expanded and width are unsupported attributes: error boxes beside the input, no width is sent, and an error, not a warning, at the tag",
            fails: [
                "after the load: shows",
                "after the load: renders wide: width is not sent",
                'after the load: no warning at "width=\\"150%\\""',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"wide\\" expanded width=',
            ],
        },
        "concepts/essentialConcepts.mdx#20338cbf15": {
            ref: "#2995",
            reason: "expanded, width and height are unsupported attributes: error boxes beside the input, and no size is sent",
            fails: [
                "after the load: shows",
                "after the load: renders essay: width is not sent",
                "after the load: renders essay: height is not sent",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"essay\\" expanded width=',
            ],
        },
        "concepts/essentialConcepts.mdx#7c5aae89a4": {
            ref: "#2995",
            reason: "expanded and width are unsupported attributes: no width is sent, and an error at the tag, not a diagnostic at the attribute",
            fails: [
                "renders far: width is not sent",
                "renders word: width is not sent",
                "renders neg: width is not sent",
                "renders cp: width is not sent",
                "renders q: width is not sent",
                "renders t: width is not sent",
                "renders r: width is not sent",
                'no error at "width=\\"300 furlongs\\""',
                'no error at "width=\\"wide\\""',
                'no error at "width=\\"-50px\\""',
                'no error at "width=\\"huge\\""',
                'no warning at "width=\\"$m\\""',
                'no warning at "width=\\"$s\\""',
                'no info at "width=\\"$w px\\""',
                'unexpected error cells-unsupported-attribute at "<textInput name=\\"far\\"',
                'unexpected error cells-unsupported-attribute at "<textInput name=\\"word\\"',
                'unexpected error cells-unsupported-attribute at "<textInput name=\\"neg\\"',
                'unexpected error cells-unsupported-attribute at "<textInput name=\\"src\\"',
                'unexpected error cells-unsupported-attribute at "<textInput name=\\"cp\\"',
                'unexpected error cells-unsupported-attribute at "<textInput name=\\"q\\"',
                'unexpected error cells-unsupported-attribute at "<textInput name=\\"t\\"',
                'unexpected error cells-unsupported-attribute at "<textInput name=\\"r\\"',
            ],
        },
        "reference/selectFromSequence.mdx#62c731677a": {
            ref: "#3222",
            reason: "no info that some variants may repeat",
            fails: [
                'after the load (variant 1): no info at "<selectFromSequence',
                'after the load (variant 2): no info at "<selectFromSequence',
                'after the load (variant 3): no info at "<selectFromSequence',
            ],
        },
        "reference/selectPrimeNumbers.mdx#182b46d61b": {
            ref: "#3222",
            reason: "no info that some variants may repeat",
            fails: [
                'after the load (variant 1): no info at "<selectPrimeNumbers',
                'after the load (variant 2): no info at "<selectPrimeNumbers',
            ],
        },
        "reference/samplePrimeNumbers.mdx#c8b95b3e4e": {
            ref: "#3011",
            reason: "resample is refused, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/samplePrimeNumbers.mdx#a2f42f388a": {
            ref: "#3011",
            reason: "resample is refused, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/samplePrimeNumbers.mdx#0c6de901f0": {
            ref: "#3011",
            reason: "resample is refused, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/samplePrimeNumbers.mdx#cc9495e612": {
            ref: "#3011",
            reason: "resample is refused, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/samplePrimeNumbers.mdx#c1d4803a7e": {
            ref: "#3011",
            reason: "a reload in a variant other than 1 brings back variant 1's draws",
            fails: ["after a save and reload (variant 2):"],
        },
        "reference/sampleMultivariateRandomNumber.mdx#ddfd36c50d": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"again\\"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"again\\"',
            ],
        },
        "reference/sampleMultivariateRandomNumber.mdx#51552e9d11": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction actionName=\\"resample\\" target=\\"$committee\\"',
            ],
        },
        "reference/sampleMultivariateRandomNumber.mdx#a4b3ebbbaa": {
            ref: "#3913, #3011",
            reason: "$draw.means and $draw.variances show only their first entry, and the resample button does nothing, with a warning",
            fails: [
                "after the load: shows",
                'after the load: unexpected warning cells-action-unsupported at "<callAction actionName=\\"resample\\" target=\\"$draw\\"',
            ],
        },
        "reference/sampleRandomNumbers.mdx#b26da196e9": {
            ref: "#3908",
            reason: "a reload in a variant other than 1 brings back variant 1's draw of a single sample",
            fails: ["after a save and reload: <document>"],
        },
        "reference/sampleRandomNumbers.mdx#cb19b54e4c": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"getNew\\"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"getNew\\"',
            ],
        },
        "reference/sampleRandomNumbers.mdx#d8f00edddb": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#14d4e72031": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#fb99df619b": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#9c8e6e74ee": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#3061483d49": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#73b6e9b178": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#6c284381df": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#f3d49bbe6d": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#63296ee7ed": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#db15f4c815": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#5e50956dac": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#aae156a277": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/sampleRandomNumbers.mdx#e0890ef1a1": {
            ref: "#3011",
            reason: "no resample action: the button does nothing, with a warning",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/collect.mdx#5190814fcb": {
            ref: "#3015",
            reason: "a reference to a collect is refused",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-uncopyable-type at "$collectPoints"',
            ],
        },
        "reference/collect.mdx#f97b8f1e44": {
            ref: "#3847, #3797",
            reason: "a repeat over a collect is refused, and the empty count gives no info",
            fails: [
                "after the load: shows",
                'after the load: no info at "to=\\"$n\\""',
                'after the load: unexpected error cells-unsupported at "<repeat for=\\"$collectWords\\"',
                "after step 1 (typeMath): shows",
                'after step 1 (typeMath): unexpected error cells-unsupported at "<repeat for=\\"$collectWords\\"',
                "after step 2 (typeText): shows",
                'after step 2 (typeText): unexpected error cells-unsupported at "<repeat for=\\"$collectWords\\"',
                "after step 3 (typeText): shows",
                'after step 3 (typeText): unexpected error cells-unsupported at "<repeat for=\\"$collectWords\\"',
            ],
        },
        "reference/collect.mdx#f6d58b6179": {
            ref: "#3847",
            reason: "a collect can't be a polygon's vertices, and the callAction's anchor and addChildren are unsupported",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<callAction',
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
                'after the load: unexpected error cells-no-default-prop at "<polygon',
                "after step 1 (click): shows",
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction',
                'after step 1 (click): unexpected error cells-no-default-prop at "<polygon',
                "after step 2 (click): shows",
                'after step 2 (click): unexpected error cells-unsupported-attribute at "<callAction',
                'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction',
                'after step 2 (click): unexpected error cells-no-default-prop at "<polygon',
            ],
        },
        "reference/collect.mdx#40f693b6eb": {
            ref: "#3015",
            reason: "a reference to a collect is refused",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-uncopyable-type at "$quadraticFunctions"',
            ],
        },
        "reference/collect.mdx#072c6f0eb2": {
            ref: "#3847",
            reason: "a repeat over a collect is refused",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported at "<repeat for=\\"$collectRadii\\"',
                'after the load: unexpected error cells-unknown-prop at "$c.radius"',
            ],
        },
        "reference/collect.mdx#3bea1b015a": {
            ref: "#3003, #3797",
            reason: "a collect has no numItems, and the empty count gives no info",
            fails: [
                'after the load: no info at "to=\\"$n\\""',
                "after step 1 (typeMath): $collectPoints.numItems is",
            ],
        },
        "reference/collect.mdx#56ed0a1f95": {
            ref: "#3003",
            reason: "a collect has no numItems",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$c.numItems"',
            ],
        },
        "reference/answer.mdx#809bd81c43": {
            ref: "#3760",
            reason: "displayDigitsForCreditAchieved is cells-unsupported-attribute: the credit shows 0.333",
            fails: [
                "after the load: shows",
                'unexpected error cells-unsupported-attribute at "<answer name=\\"ans\\" displayDigitsForCreditAchieved=\\"6\\">',
                "after step 2 (submit): shows",
            ],
        },
        "reference/answer.mdx#72315f3549": {
            ref: "#3760, #2991",
            reason: "numAwardsCredited is no property, nor are the comparison and check-work attributes; disableAfterCorrect is cells-unsupported-attribute",
            fails: [
                "after the load: $ans.numAwardsCredited is",
                'unexpected error cells-unsupported-attribute at "<answer name=\\"ans\\" ',
                'unexpected error cells-unknown-prop at "$ans.inline"',
                'unexpected error cells-unknown-prop at "$ans.matchPartial"',
                'unexpected error cells-unknown-prop at "$ans.symbolicEquality"',
                'unexpected error cells-unknown-prop at "$ans.forceFullCheckWorkButton"',
                'unexpected error cells-unknown-prop at "$ans.forceSmallCheckWorkButton"',
                'unexpected error cells-unknown-prop at "$ans.simplifyOnCompare"',
                'unexpected error cells-unknown-prop at "$ans.expandOnCompare"',
                'unexpected error cells-unknown-prop at "$ans.unorderedCompare"',
                'unexpected error cells-unknown-prop at "$ans.matchByExactPositions"',
                'unexpected error cells-unknown-prop at "$ans.numAwardsCredited"',
            ],
        },
        "reference/answer.mdx#e85e7d8e35": {
            ref: "#3760, #2995, #2991",
            reason: "selectMultiple, shuffleOrder, displayDigitsForCreditAchieved and the other attributes listed are no properties; disableAfterCorrect is cells-unsupported-attribute",
            fails: [
                "after the load: $ans.selectMultiple is",
                "after the load: $ans.shuffleOrder is",
                "after the load: $ans.displayDigitsForCreditAchieved is",
                'unexpected error cells-unsupported-attribute at "<answer name=\\"ans\\" ',
                'unexpected error cells-unknown-prop at "$ans.allowedErrorInNumbers"',
                'unexpected error cells-unknown-prop at "$ans.allowedErrorIsAbsolute"',
                'unexpected error cells-unknown-prop at "$ans.numSignErrorsMatched"',
                'unexpected error cells-unknown-prop at "$ans.numPeriodicSetMatchesRequired"',
                'unexpected error cells-unknown-prop at "$ans.caseInsensitiveMatch"',
                'unexpected error cells-unknown-prop at "$ans.matchBlanks"',
                'unexpected error cells-unknown-prop at "$ans.disableAfterCorrect"',
                'unexpected error cells-unknown-prop at "$ans.submitLabel"',
                'unexpected error cells-unknown-prop at "$ans.selectMultiple"',
                'unexpected error cells-unknown-prop at "$ans.shuffleOrder"',
                'unexpected error cells-unknown-prop at "$ans.splitSymbols"',
                'unexpected error cells-unknown-prop at "$ans.expanded"',
                'unexpected error cells-unknown-prop at "$ans.displayDigitsForResponses"',
                'unexpected error cells-unknown-prop at "$ans.displayDigitsForCreditAchieved"',
            ],
        },
        "reference/award.mdx#d92c804de9": {
            ref: "#2993",
            reason: "feedbackText is cells-unsupported-attribute, and the comparison attributes are no properties of an award",
            fails: [
                'unexpected error cells-unknown-prop at "$aw.matchPartial"',
                'unexpected error cells-unknown-prop at "$aw.symbolicEquality"',
                'unexpected error cells-unknown-prop at "$aw.simplifyOnCompare"',
                'unexpected error cells-unknown-prop at "$aw.expandOnCompare"',
                'unexpected error cells-unknown-prop at "$aw.unorderedCompare"',
                'unexpected error cells-unknown-prop at "$aw.matchByExactPositions"',
                'unexpected error cells-unknown-prop at "$aw.allowedErrorInNumbers"',
                'unexpected error cells-unknown-prop at "$aw.allowedErrorIsAbsolute"',
                'unexpected error cells-unknown-prop at "$aw.numSignErrorsMatched"',
                'unexpected error cells-unknown-prop at "$aw.numPeriodicSetMatchesRequired"',
                'unexpected error cells-unknown-prop at "$aw.caseInsensitiveMatch"',
                'unexpected error cells-unknown-prop at "$aw.matchBlanks"',
            ],
        },
        "reference/award.mdx#28dfaca525": {
            ref: "#3761",
            reason: "an award has no creditAchieved",
            fails: [
                "after the load: shows",
                'unexpected error cells-unknown-prop at "$aw1.creditAchieved"',
                'unexpected error cells-unknown-prop at "$aw2.creditAchieved"',
                "after step 2 (submit): shows",
                "after step 3 (typeMath): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/answer.mdx#0e5abc8a4b": {
            ref: "#3679",
            reason: "referencesAreResponses naming a property is refused, and a function has no styleNumber (#2983)",
            fails: [
                'unexpected error cells-unsupported-attribute at "<triggerSet anchor=',
                'unexpected error cells-unknown-prop at "$fPrime.styleNumber',
                'unexpected error cells-unknown-prop at "$f.styleNumber',
                'unexpected error cells-unsupported-attribute at "<label forObject=',
                'unexpected error cells-unsupported at "<answer name=\\"ans1\\">',
                "after step 1 (submit): Error: the cells bridge has no renderer action _error.submitAnswer",
            ],
        },
        "reference/answer.mdx#1bcfb88825": {
            ref: "#3640",
            reason: "caseInsensitiveMatch on a math answer is refused",
            fails: [
                'unexpected error cells-unsupported at "<answer name=\\"c\\" caseInsensitiveMatch>',
                "after step 7 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue",
            ],
        },
        "reference/answer.mdx#2379656f86": {
            ref: "#2991",
            reason: "numSubmittedResponses is unknown",
            fails: [
                "after the load: shows",
                "after step 1 (submit): shows",
                "after step 3 (submit): shows",
                'unexpected error cells-unknown-prop at "$ans1.numSubmittedResponses',
            ],
        },
        "reference/answer.mdx#299c403431": {
            ref: "#2991",
            reason: "numResponses is unknown",
            fails: [
                "after the load: shows",
                'unexpected error cells-unknown-prop at "$ans1.numResponses',
                'unexpected error cells-unknown-prop at "$ans2.numResponses',
            ],
        },
        "reference/answer.mdx#44b9083d12": {
            ref: "#2991",
            reason: "numResponses is unknown, and the submitted point response shows a blank (#3706)",
            fails: [
                "after the load: shows",
                "after step 2 (submit): shows",
                'unexpected error cells-unknown-prop at "$ans1.numResponses',
            ],
        },
        "reference/answer.mdx#5803827a7f": {
            ref: "#3668",
            reason: "an answer whose content is a list is refused",
            fails: [
                'unexpected error cells-unsupported at "<answer name=\\"a\\">',
                'unexpected error cells-unsupported at "<answer name=\\"b\\" unorderedCompare>',
                'unexpected error cells-unsupported at "<answer name=\\"c\\">',
                "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue",
            ],
        },
        "reference/answer.mdx#58fdb52773": {
            ref: "#2991",
            reason: "displayDigitsForResponses is refused, and a bare $ans is a copy of the answer",
            fails: [
                "after the load: shows",
                "after step 2 (submit): shows",
                'unexpected error cells-unsupported-attribute at "<answer name=\\"ans\\" ',
            ],
        },
        "reference/answer.mdx#6c9e2b18b1": {
            ref: "#3712, #3001, #2995",
            reason: "simplifyOnCompare isn't applied to an answer's content, so x^2+x+x+1 earns nothing; a label's for and preselectChoice are errors",
            fails: [
                "after step 8 (submit): $c.creditAchieved is",
                'unexpected error cells-unsupported-attribute at "<label for=\\"$a\\">',
                'unexpected error cells-unsupported-attribute at "<label for=\\"$b\\">',
                'unexpected error cells-unsupported-attribute at "<label for=\\"$c\\">',
                'unexpected error cells-unsupported-attribute at "<choiceInput name=\\"simpOnComp\\"',
            ],
        },
        "reference/answer.mdx#90e0e391b4": {
            ref: "#3712, #3001",
            reason: "simplifyOnCompare isn't applied to an answer's content, so 1+2x+x^2 and (x+1)^2 earn nothing; a label's for is an error",
            fails: [
                "after step 8 (submit): $c.creditAchieved is",
                "after step 12 (submit): $d.creditAchieved is",
                'unexpected error cells-unsupported-attribute at "<label for=\\"$a\\">',
                'unexpected error cells-unsupported-attribute at "<label for=\\"$b\\">',
                'unexpected error cells-unsupported-attribute at "<label for=\\"$c\\">',
                'unexpected error cells-unsupported-attribute at "<label for=\\"$d\\">',
            ],
        },
        "reference/answer.mdx#95ffae61c6": {
            ref: "#3668",
            reason: "a list written with commas as the content doesn't compare with the list typed: no credit",
            fails: [
                "after step 6 (submit): $b.creditAchieved is",
                "after step 8 (submit): $b.creditAchieved is",
            ],
        },
        "reference/answer.mdx#bdd73946bb": {
            ref: "#3473",
            reason: 'an answer whose content is a <math splitSymbols="false"> is refused',
            fails: [
                'unexpected error cells-unsupported at "<answer name=\\"a\\" splitSymbols=\\"false\\">',
                "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue",
            ],
        },
        "reference/answer.mdx#f0172c7bca": {
            ref: "#3700",
            reason: "the content f() is refused: cells-bad-math",
            fails: [
                'unexpected error cells-bad-math at "<answer name=\\"ans\\" matchBlanks>',
                "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue",
            ],
        },
        "reference/award.mdx#07f1e7ea1b": {
            ref: "#2991",
            reason: "numResponses is unknown",
            fails: [
                "after the load: shows",
                'unexpected error cells-unknown-prop at "$ans.numResponses',
            ],
        },
        "reference/answer.mdx#41d12ab4df": {
            ref: "#3665",
            reason: "a reference to a text as an answer's content adds a math input, not a text input",
            fails: [
                "after step 2 (typeText): Error: the cells bridge has no renderer action mathInput.updateImmediateValue",
            ],
        },
        "reference/answer.mdx#d40db3d543": {
            ref: "#2982",
            reason: "disabled is cells-unsupported-attribute on <answer>, so the second answer is never disabled",
            fails: [
                "after the load: $ans2.disabled is",
                'after the load: unexpected error cells-unsupported-attribute at "<answer name=\\"ans2\\"',
                "after step 1 (typeMath): $ans2.disabled is",
                'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<answer name=\\"ans2\\"',
                'after step 2 (submit): unexpected error cells-unsupported-attribute at "<answer name=\\"ans2\\"',
            ],
        },
        "reference/award.mdx#440b599107": {
            ref: "#3640",
            reason: "caseInsensitiveMatch on an award is refused",
            fails: [
                'unexpected error cells-unsupported at "<answer name=\\"b\\" type=\\"text\\">',
                'unexpected error cells-unsupported at "<answer name=\\"c\\">',
                "after step 5 (typeText): Error: the cells bridge has no renderer action _error.updateImmediateValue",
            ],
        },
        "reference/award.mdx#aca00e6c9b": {
            ref: "#3712, #2995",
            reason: "simplifyOnCompare isn't applied to an award's content, so x^2+x+x+1 earns nothing; preselectChoice is an error",
            fails: [
                "after step 8 (submit): $c.creditAchieved is",
                'unexpected error cells-unsupported-attribute at "<choiceInput name=\\"simpOnComp\\"',
            ],
        },
        "reference/award.mdx#af6f1b5780": {
            ref: "#3668",
            reason: "a list written with commas in an award doesn't compare with the list typed: no credit",
            fails: [
                "after step 6 (submit): $b.creditAchieved is",
                "after step 8 (submit): $b.creditAchieved is",
            ],
        },
        "reference/award.mdx#c05e95d2fd": {
            ref: "#3712",
            reason: "simplifyOnCompare isn't applied to an award's content, so 1+2x+x^2 and (x+1)^2 earn nothing",
            fails: [
                "after step 8 (submit): $c.creditAchieved is",
                "after step 12 (submit): $d.creditAchieved is",
            ],
        },
        "reference/award.mdx#d6386a438e": {
            ref: "#3668",
            reason: "an award whose content is a list is refused",
            fails: [
                'unexpected error cells-unsupported at "<answer name=\\"a\\">',
                'unexpected error cells-unsupported at "<answer name=\\"b\\">',
                'unexpected error cells-unsupported at "<answer name=\\"c\\">',
                "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue",
            ],
        },
        "reference/award.mdx#ead431e993": {
            ref: "#3700",
            reason: "the award's content f() is refused: cells-bad-math",
            fails: [
                'unexpected error cells-bad-math at "<answer name=\\"ans\\">',
                "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue",
            ],
        },
        "reference/boolean.mdx#0ee91c1ea0": {
            ref: "#3536",
            reason: "a list in a boolean is unsupported: each boolean is an error",
            fails: [
                "after the load: shows",
                "after step 1 (typeMath): shows",
                "after step 2 (typeMath): shows",
                "after step 3 (typeMath): shows",
                "unexpected error cells-unsupported at",
            ],
        },
        "reference/boolean.mdx#a123486f81": {
            ref: "#374",
            reason: "the allowed error is a part of the smaller number, so 99.005 doesn't match 100",
            fails: ["after step 3 (typeMath): shows"],
        },
        "reference/boolean.mdx#45a013ba04": {
            ref: "#3544",
            reason: "the value property shows as 0 or 1",
            fails: ["after the load: shows", "after step 1 (typeMath): shows"],
        },
        "reference/boolean.mdx#5075d916a1": {
            ref: "#3535",
            reason: "caseInsensitiveMatch is not read: an error, and TTKLP doesn't match",
            fails: [
                "after the load: shows",
                "after step 1 (typeText): shows",
                "after step 2 (typeText): shows",
                "after step 3 (typeText): shows",
                'unexpected error cells-unsupported-attribute at "<boolean caseInsensitiveMatch>',
            ],
        },
        "reference/boolean.mdx#6c0999307b": {
            ref: "#3535",
            reason: "a boolean has no comparison-setting properties",
            fails: [
                "after the load: shows",
                "unexpected error cells-unknown-prop",
            ],
        },
        "reference/boolean.mdx#97298e6268": {
            ref: "#3535",
            reason: "a boolean has no text property",
            fails: [
                "after the load: shows",
                "after step 1 (typeMath): shows",
                'unexpected error cells-unknown-prop at "$bool.text"',
            ],
        },
        "reference/boolean.mdx#9b8f71f2bb": {
            ref: "#3557",
            reason: "a warning at the blank in the input's prefill",
            fails: [
                'after the load: unexpected warning cells-bad-math at "<mathInput name=\\"mi\\" prefill=\\"()/x\\">',
            ],
        },
        "reference/boolean.mdx#e4a65d2128": {
            ref: "#3535",
            reason: "a boolean has no comparison-setting properties, and allowedErrorInNumbers isn't read between two numbers: false",
            fails: [
                "after the load: shows",
                "unexpected error cells-unknown-prop",
            ],
        },
        "reference/booleanInput.mdx#6144ac4b30": {
            ref: "#2982, #2985",
            reason: "hide on a circle and anchor on a boolean input are unsupported attributes: error boxes, and the circle stays drawn",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<circle radius=\\"5\\" center=\\"(1,2)\\" hide=\\"$hideCircle\\"/>"',
                'after the load: unexpected error cells-unsupported-attribute at "<booleanInput name=\\"showGrid\\" anchor=',
                'after the load: unexpected error cells-unsupported-attribute at "<booleanInput name=\\"hideCircle\\" anchor=',
                "after step 1 (setBoolean): shows",
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<circle radius=\\"5\\" center=\\"(1,2)\\" hide=\\"$hideCircle\\"/>"',
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<booleanInput name=\\"showGrid\\" anchor=',
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<booleanInput name=\\"hideCircle\\" anchor=',
                "after step 2 (setBoolean): shows",
                'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<circle radius=\\"5\\" center=\\"(1,2)\\" hide=\\"$hideCircle\\"/>"',
                'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<booleanInput name=\\"showGrid\\" anchor=',
                'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<booleanInput name=\\"hideCircle\\" anchor=',
            ],
        },
        "reference/booleanInput.mdx#43e3abfd6d": {
            ref: "#2995",
            reason: "asToggleButton is an unsupported attribute: an error box beside the input",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<booleanInput name=\\"bool2\\" asToggleButton',
                "after step 1 (setBoolean): shows",
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<booleanInput name=\\"bool2\\" asToggleButton',
                "after step 2 (setBoolean): shows",
                'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<booleanInput name=\\"bool2\\" asToggleButton',
            ],
        },
        "reference/booleanInput.mdx#b44ef20e69": {
            ref: "#2984",
            reason: "no label property from labelIsName",
            fails: ["after the load: $CheckMe.label is"],
        },
        "reference/booleanInput.mdx#680eddf878": {
            ref: "#2982",
            reason: "disabled is an unsupported attribute on a boolean input: an error box beside it",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<booleanInput bindValueTo=\\"$onBoolean\\" name=\\"lightOn\\" disabled/>"',
                "after step 1 (typeText): shows",
                'after step 1 (typeText): unexpected error cells-unsupported-attribute at "<booleanInput bindValueTo=\\"$onBoolean\\" name=\\"lightOn\\" disabled/>"',
                "after step 2 (typeText): shows",
                'after step 2 (typeText): unexpected error cells-unsupported-attribute at "<booleanInput bindValueTo=\\"$onBoolean\\" name=\\"lightOn\\" disabled/>"',
                "after step 3 (setBoolean): shows",
                'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<booleanInput bindValueTo=\\"$onBoolean\\" name=\\"lightOn\\" disabled/>"',
            ],
        },
        "reference/booleanInput.mdx#14f05fad20": {
            ref: "#3611",
            reason: "a boolean input's value property is 1 or 0, and shows as 1 or 0",
            fails: [
                "after the load: shows",
                "after step 1 (setBoolean): shows",
            ],
        },
        "reference/booleanInput.mdx#ca83a4bd1b": {
            ref: "#3611",
            reason: "a boolean input has no text property: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$bi.text"',
                "after step 1 (setBoolean): shows",
                'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$bi.text"',
            ],
        },
        "reference/booleanInput.mdx#945052cfb5": {
            ref: "#2995, #2984, #3611",
            reason: "asToggleButton is unsupported, and a boolean input has no prefill, asToggleButton, labelIsName or label property",
            fails: [
                "after the load: $CheckMe.prefill is",
                "after the load: $CheckMe.asToggleButton is",
                "after the load: $CheckMe.labelIsName is",
                "after the load: $CheckMe.label is",
                'after the load: unexpected error cells-unsupported-attribute at "<booleanInput name=\\"CheckMe\\"',
                'after the load: unexpected error cells-unknown-prop at "$CheckMe.prefill"',
                'after the load: unexpected error cells-unknown-prop at "$CheckMe.asToggleButton"',
                'after the load: unexpected error cells-unknown-prop at "$CheckMe.labelIsName"',
                'after the load: unexpected error cells-unknown-prop at "$CheckMe.label"',
            ],
        },
        "reference/choice.mdx#27deb487d7": {
            ref: "#3693",
            reason: "preSelect is an unsupported attribute on a choice: nothing starts selected",
            fails: [
                "after the load: $t.selected is",
                'after the load: unexpected error cells-unsupported-attribute at "<choice name=\\"t\\" preSelect credit=\\"1\\">',
            ],
        },
        "reference/choice.mdx#982a57dbc9": {
            ref: "#2993",
            reason: "feedbackText is an unsupported attribute on a choice, and not a property",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<choice name=\\"first\\" credit=\\"1\\" feedbackText=\\"A is correct\\">',
                'after the load: unexpected error cells-unknown-prop at "$first.feedbackText"',
            ],
        },
        "reference/choice.mdx#3c7f5483e4": {
            ref: "#3693",
            reason: "math is not a property of a choice",
            fails: [
                "after the load: $c1.math is",
                'after the load: unexpected error cells-unknown-prop at "$c1.math"',
            ],
        },
        "reference/choiceInput.mdx#bec8664973": {
            ref: "#3536",
            reason: "a list in a comparison is an error, so no case is shown",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-bad-math at "<conditionalContent>',
                "after step 1 (choose): shows",
                'after step 1 (choose): unexpected error cells-bad-math at "<conditionalContent>',
                "after step 2 (choose): shows",
                'after step 2 (choose): unexpected error cells-bad-math at "<conditionalContent>',
            ],
        },
        "reference/choiceInput.mdx#cc7932e804": {
            ref: "#3690",
            reason: "shuffleOrder is not a property",
            fails: [
                "after the load (variant 1): $shuffled.shuffleOrder is",
                "after the load (variant 2): $shuffled.shuffleOrder is",
            ],
        },
        "reference/choiceInput.mdx#342e344ce8": {
            ref: "#2995",
            reason: "preselectChoice is an unsupported attribute: nothing starts selected",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<choiceInput name=\\"preselected\\" preselectChoice=\\"2\\">',
            ],
        },
        "reference/choiceInput.mdx#463bb80c2a": {
            ref: "#2995",
            reason: "bindValueTo is an unsupported attribute: the choice input is bound to nothing",
            fails: [
                "after the load: bound shows",
                'after the load: unexpected error cells-unsupported-attribute at "<choiceInput name=\\"bound\\" bindValueTo=\\"$m\\">',
                "after step 1 (choose): $m is",
                'after step 1 (choose): unexpected error cells-unsupported-attribute at "<choiceInput name=\\"bound\\" bindValueTo=\\"$m\\">',
            ],
        },
        "reference/choiceInput.mdx#7e6f8c35a8": {
            ref: "#2995",
            reason: "numChoices is not a property",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$question1.numChoices"',
            ],
        },
        "reference/choiceInput.mdx#dc8339258e": {
            ref: "#2995",
            reason: "choiceTexts is not a property",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$question1.choiceTexts"',
                'after the load: unexpected error cells-unknown-prop at "$question1.choiceTexts[2]"',
            ],
        },
        "reference/choiceInput.mdx#ba2d7289b9": {
            ref: "#2995",
            reason: "choiceMaths is not a property",
            fails: [
                "after the load: $question1.choiceMaths[1] is",
                "after the load: $question1.choiceMaths[2] is",
                "after the load: $question1.choiceMaths[3] is",
                'after the load: unexpected error cells-unknown-prop at "$question1.choiceMaths"',
                'after the load: unexpected error cells-unknown-prop at "$question1.choiceMaths[2]"',
            ],
        },
        "reference/choiceInput.mdx#8208a0cb40": {
            ref: "#3691",
            reason: "selectedIndices shows only the first chosen, and a blank with none",
            fails: ["after the load: shows", "after step 1 (choose): shows"],
        },
        "reference/choiceInput.mdx#7e027f2b58": {
            ref: "#3691",
            reason: "selectedValues shows only the first chosen, and a blank with none",
            fails: ["after the load: shows", "after step 1 (choose): shows"],
        },
        "reference/case.mdx#b7c3ecbf9d": {
            ref: "#3536",
            reason: "a list in a comparison is an error, so no case is shown",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-bad-math at "<conditionalContent>',
                "after step 1 (choose): shows",
                'after step 1 (choose): unexpected error cells-bad-math at "<conditionalContent>',
                "after step 2 (choose): shows",
                'after step 2 (choose): unexpected error cells-bad-math at "<conditionalContent>',
            ],
        },
        "reference/case.mdx#70798624da": {
            ref: "#3842",
            reason: "an answer holding only an input is refused, so nothing can be typed",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported at "<answer name=\\"intAns\\"',
                "after step 1 (typeMath): Error:",
            ],
        },
        "reference/case.mdx#893482e8e4": {
            ref: "#3835",
            reason: "a case's name is an unknown reference, so its conditionSatisfied is an error",
            fails: [
                "after the load: shows",
                'after the load: unexpected error doenet-w0104 at "$case1.conditionSatisfied"',
                'after the load: unexpected error doenet-w0104 at "$case2.conditionSatisfied"',
                "after step 1 (typeMath): shows",
                'after step 1 (typeMath): unexpected error doenet-w0104 at "$case1.conditionSatisfied"',
                'after step 1 (typeMath): unexpected error doenet-w0104 at "$case2.conditionSatisfied"',
                "after step 2 (typeMath): shows",
                'after step 2 (typeMath): unexpected error doenet-w0104 at "$case1.conditionSatisfied"',
                'after step 2 (typeMath): unexpected error doenet-w0104 at "$case2.conditionSatisfied"',
            ],
        },
        "reference/conditionalContent.mdx#0992e262cb": {
            ref: "#3536",
            reason: "a list in a comparison is an error, so no case is shown",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-bad-math at "<conditionalContent>',
                "after step 1 (choose): shows",
                'after step 1 (choose): unexpected error cells-bad-math at "<conditionalContent>',
                "after step 2 (choose): shows",
                'after step 2 (choose): unexpected error cells-bad-math at "<conditionalContent>',
            ],
        },
        "reference/conditionalContent.mdx#7f6f16dcb7": {
            ref: "#3536",
            reason: "a list of texts in a comparison is refused, so no shape is drawn",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported at "<conditionalContent \\n      condition=\\"$shape.selectedValues = circle\\"',
                'after the load: unexpected error cells-unsupported at "<conditionalContent \\n      condition=\\"$shape.selectedValues = square\\"',
                'after the load: unexpected error cells-unsupported at "<conditionalContent \\n      condition=\\"$shape.selectedValues = pentagon\\"',
                "after step 1 (choose): shows",
                'after step 1 (choose): unexpected error cells-unsupported at "<conditionalContent \\n      condition=\\"$shape.selectedValues = circle\\"',
                'after step 1 (choose): unexpected error cells-unsupported at "<conditionalContent \\n      condition=\\"$shape.selectedValues = square\\"',
                'after step 1 (choose): unexpected error cells-unsupported at "<conditionalContent \\n      condition=\\"$shape.selectedValues = pentagon\\"',
                "after step 2 (choose): shows",
                'after step 2 (choose): unexpected error cells-unsupported at "<conditionalContent \\n      condition=\\"$shape.selectedValues = circle\\"',
                'after step 2 (choose): unexpected error cells-unsupported at "<conditionalContent \\n      condition=\\"$shape.selectedValues = square\\"',
                'after step 2 (choose): unexpected error cells-unsupported at "<conditionalContent \\n      condition=\\"$shape.selectedValues = pentagon\\"',
            ],
        },
        "reference/else.mdx#9a263d06be": {
            ref: "#3755",
            reason: "a bare $choice has no value, so the conditional is an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-no-default-prop at "<conditionalContent>',
                "after step 1 (choose): shows",
                'after step 1 (choose): unexpected error cells-no-default-prop at "<conditionalContent>',
                "after step 2 (submit): shows",
                'after step 2 (submit): unexpected error cells-no-default-prop at "<conditionalContent>',
                'after step 3 (choose): unexpected error cells-no-default-prop at "<conditionalContent>',
                "after step 4 (submit): shows",
                'after step 4 (submit): unexpected error cells-no-default-prop at "<conditionalContent>',
            ],
        },
        "reference/group.mdx#e6bfd15899": {
            ref: "#3845",
            reason: "a group of points as a polygon's vertices has no default prop: the polygon is an error box, and the graph draws a number in its place",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-no-default-prop at "<polygon',
            ],
        },
        "reference/group.mdx#5f9749096f": {
            ref: "#2982",
            reason: "hide isn't supported on <group>: an error box, and the group's objects stay drawn when it is checked",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<group name=\\"group1\\" hide',
                "after step 1 (setBoolean): shows",
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<group name=\\"group1\\" hide',
            ],
        },
        "reference/math.mdx#ff8fb21b36": {
            ref: "#3490",
            reason: "x+ typed into the input is read as one symbol, \\operatorname{x+}, not x + ＿",
            fails: ["after step 1 (typeMath): shows"],
        },
        "reference/mathInput.mdx#139439f0db": {
            ref: "#2996",
            reason: "prefillLatex is an unsupported attribute, and rawRendererValue an unknown prop, on <mathInput>",
            fails: [
                "after the load: shows",
                'unexpected error cells-unsupported-attribute at "<mathInput name=\\"userInput\\" prefillLatex',
                'unexpected error cells-unknown-prop at "$userInput.rawRendererValue',
            ],
        },
        "reference/mathInput.mdx#22c4fb2fcd": {
            ref: "#2996, #3557",
            reason: "format is unsupported on <mathInput>, so the LaTeX prefill is an error; a blank in a prefill is a warning",
            fails: [
                "after the load: shows",
                'unexpected error cells-bad-math at "<mathInput name=\\"fraction1\\"',
                'unexpected warning cells-bad-math at "<mathInput name=\\"fraction2\\"',
                "after step 1 (typeMath): Error",
            ],
        },
        "reference/mathInput.mdx#3fe5105af5": {
            ref: "#3630, #3557",
            reason: "the box shows the prefill in text notation; a blank in a prefill is a warning",
            fails: [
                "after the load: shows",
                'unexpected warning cells-bad-math at "<mathInput name=\\"userInput\\" prefill=\\"x^() sin()\\"',
            ],
        },
        "reference/mathInput.mdx#43353da025": {
            ref: "#3598",
            reason: "a text prefill is split whatever splitSymbols says",
            fails: ["after the load: shows"],
        },
        "reference/mathInput.mdx#4efac63c51": {
            ref: "#2996",
            reason: "a math input's attributes aren't props, and prefillLatex is unsupported",
            fails: [
                "after the load: shows",
                'unexpected error cells-unknown-prop at "$mi1.prefill',
                'unexpected error cells-unknown-prop at "$mi1.format',
                'unexpected error cells-unknown-prop at "$mi1.functionSymbols',
                'unexpected error cells-unknown-prop at "$mi1.splitSymbols',
                'unexpected error cells-unknown-prop at "$mi1.unionFromU',
                'unexpected error cells-unknown-prop at "$mi1.hideNaN',
                'unexpected error cells-unknown-prop at "$mi1.minWidth',
                'unexpected error cells-unsupported-attribute at "<mathInput',
                'unexpected error cells-unknown-prop at "$mi2.prefillLatex',
                'unexpected error cells-unknown-prop at "$mi2.format',
            ],
        },
        "reference/mathInput.mdx#554437ac89": {
            ref: "#3630",
            reason: "the box shows the value, not the LaTeX typed",
            fails: ["after step 1 (typeMath): shows"],
        },
        "reference/mathInput.mdx#61743b5c2e": {
            ref: "#2996",
            reason: "functionSymbols is an unsupported attribute on <mathInput>, and a math read with it is read without it after a reload",
            fails: [
                "after the load: shows",
                'unexpected error cells-unsupported-attribute at "<mathInput name=\\"function2\\" functionSymbols',
                "after step 2 (typeMath): shows",
                "after a save and reload: <p> (<document> (the document's child 1)'s child 5)'s child 2 is",
                "after a save and reload: it saves",
            ],
        },
        "reference/mathInput.mdx#638a603142": {
            ref: "#2996",
            reason: "latex is an unknown prop on <mathInput>",
            fails: [
                "after the load: shows",
                'unexpected error cells-unknown-prop at "$mi1.latex',
                "after step 1 (editMath): shows",
                "after step 2 (typeMath): shows",
            ],
        },
        "reference/mathInput.mdx#707c444488": {
            ref: "#3782, #3627",
            reason: "an edit typed into an empty input isn't its immediateValue (#3782); the box shows the value while an edit is typed (#3627)",
            fails: ["after step 1 (editMath): shows"],
        },
        "reference/mathInput.mdx#7ff7b18281": {
            ref: "#2996",
            reason: "hideNaN is an unsupported attribute on <mathInput>; a <number/> with no content is a blank (#3509)",
            fails: [
                "after the load: shows",
                'unexpected error cells-unsupported-attribute at "<mathInput name=\\"mi2\\" hideNaN',
            ],
        },
        "reference/mathInput.mdx#90902bac75": {
            ref: "#3557",
            reason: "a blank in a prefill is a warning",
            fails: [
                'after the load: unexpected warning cells-bad-math at "<mathInput name=\\"userFraction\\" prefill=\\" / \\"',
            ],
        },
        "reference/mathInput.mdx#91e8519947": {
            ref: "#2996",
            reason: "text is an unknown prop on <mathInput>",
            fails: [
                "after the load: shows",
                'unexpected error cells-unknown-prop at "$mi1.text',
                "after step 1 (typeMath): shows",
            ],
        },
        "reference/mathInput.mdx#9339463853": {
            ref: "#2996",
            reason: "unionFromU is an unsupported attribute on <mathInput>",
            fails: [
                "after the load: shows",
                'unexpected error cells-unsupported-attribute at "<mathInput name=\\"union\\" unionFromU',
                "after step 2 (typeMath): shows",
            ],
        },
        "reference/mathInput.mdx#a93b2341d0": {
            ref: "#3630",
            reason: "the input's box and value are not rounded to 10 digits",
            fails: ["after the load: shows", "after step 1 (drag): shows"],
        },
        "reference/mathInput.mdx#b3b9fdeb08": {
            ref: "#2996",
            reason: "anchor is an unsupported attribute on <mathInput>, and filled on <regularPolygon> (#2921)",
            fails: [
                "after the load: shows",
                'unexpected error cells-unsupported-attribute at "<mathInput name=\\"expr\\" anchor',
                'unexpected error cells-unsupported-attribute at "<regularPolygon numSides',
            ],
        },
        "reference/mathInput.mdx#ca2ef5fbdc": {
            ref: "#2996",
            reason: "rawRendererValue is an unknown prop on <mathInput>",
            fails: [
                "after the load: shows",
                'unexpected error cells-unknown-prop at "$mi1.rawRendererValue',
                "after step 1 (editMath): shows",
            ],
        },
        "reference/mathInput.mdx#d830b32878": {
            ref: "#3630",
            reason: "the box shows the value, not the LaTeX typed",
            fails: ["after step 1 (typeMath): shows"],
        },
        "reference/mathInput.mdx#d84fe8031c": {
            ref: "#3610, #2996",
            reason: "a <mathInput list> bound by its content is an error; numItems is an unknown prop",
            fails: [
                "after the load: shows",
                'unexpected error cells-unknown-prop at "$roots.numItems',
                'unexpected error cells-arity-mismatch at "<mathInput name=\\"li\\" list>',
                "after step 1 (typeMath): shows",
                "after step 2 (typeMath): Error",
            ],
        },
        "reference/mathInput.mdx#dbd75f9fe1": {
            ref: "#3192",
            reason: "a bare $ans.submittedResponses of an answer with two responses is an error",
            fails: [
                'unexpected error doenet-e0102 at "$ans.submittedResponses',
            ],
        },
        "reference/mathInput.mdx#e80cfe9a6e": {
            ref: "#2996",
            reason: "removeStrings is an unsupported attribute on <mathInput>",
            fails: [
                "after the load: shows",
                'unexpected error cells-unsupported-attribute at "<mathInput name=\\"mi2\\" removeStrings',
                "after step 2 (typeMath): shows",
            ],
        },
        "reference/mathInput.mdx#e81cce0330": {
            ref: "#2996",
            reason: "minWidth is an unsupported attribute on <mathInput>, and has no value",
            fails: [
                "after the load: $mi1.minWidth is",
                "after the load: $mi2.minWidth is",
                "after the load: $mi3.minWidth is",
                'unexpected error cells-unsupported-attribute at "<mathInput name=\\"mi2\\" minWidth',
                'unexpected error cells-unsupported-attribute at "<mathInput name=\\"mi3\\" minWidth',
                "after the load: renders mi1: minWidth is not sent",
                "after the load: renders mi2: minWidth is not sent",
                "after the load: renders mi3: minWidth is not sent",
            ],
        },
        "reference/number.mdx#2d980d1afb": {
            ref: "#2987",
            reason: "valueOnNaN is an unsupported attribute, so the numbers with it are blanks or NaN",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<number',
                "after step 1 (typeMath): shows",
                'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<number',
                "after step 2 (typeMath): shows",
                'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<number',
                "after step 3 (typeMath): shows",
                'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<number',
            ],
        },
        "reference/number.mdx#3aef004efc": {
            ref: "#2987",
            reason: "a number has no latex property",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$n1.latex"',
            ],
        },
        "reference/number.mdx#5574c8df32": {
            ref: "#3506",
            reason: "a number counting one boolean takes 5, and the boolean stays false",
            fails: ["after step 2 (typeMath): shows"],
        },
        "reference/number.mdx#7e55625e46": {
            ref: "#3511",
            reason: "a comparison written in a number with convertBoolean is NaN, not 1 or 0",
            fails: ["after the load: shows"],
        },
        "reference/number.mdx#82a9828862": {
            ref: "#3508",
            reason: "a number's anchor has no value",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$n1.anchor"',
            ],
        },
        "reference/number.mdx#887ea8d033": {
            ref: "#2987",
            reason: "a number has no text property",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$n1.text"',
            ],
        },
        "reference/number.mdx#ca94c5f410": {
            ref: "#3508",
            reason: "a number's draggable has no value",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$n1.draggable"',
                'after the load: unexpected error cells-unknown-prop at "$n2.draggable"',
            ],
        },
        "reference/point.mdx#1c0f86f0a1": {
            ref: "#3320",
            reason: "the point is missing from <m>P = $p</m>",
            fails: ["after the load: shows", "after step 1 (drag): shows"],
        },
        "reference/point.mdx#da9a287185": {
            ref: "#3320",
            reason: "the point is missing from <m>P = $p</m>",
            fails: ["after the load: shows", "after step 1 (drag): shows"],
        },
        "reference/point.mdx#4668ac1227": {
            ref: "#3320, #3292",
            reason: "the points are missing from their <m>, and no label is sent",
            fails: ["after the load: shows"],
        },
        "reference/point.mdx#f280ac0c4c": {
            ref: "#3320",
            reason: "the points are missing from their <m>",
            fails: ["after the load: shows"],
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
            ref: "#3000, #2985, #3178, #4157",
            reason: "xTickScaleFactor on <graph> and anchor on <booleanInput> are errors, and an info at load says a request on p.y is dropped; and the animation can't set a <number> written -4pi, so the point doesn't move",
            fails: [
                'after the load: unexpected info cells-request-meets-no-inverse at "<point name=\\"p\\" styleNumber=\\"2\\">',
                'after the load: unexpected error cells-unsupported-attribute at "<booleanInput name=\\"on\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<graph size=\\"small\\" xMin=\\"-5pi\\"',
                'after step 1 (setBoolean): unexpected info cells-request-meets-no-inverse at "<point name=\\"p\\" styleNumber=\\"2\\">',
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<booleanInput name=\\"on\\"',
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<graph size=\\"small\\" xMin=\\"-5pi\\"',
                'after step 2 (wait): unexpected info cells-request-meets-no-inverse at "<point name=\\"p\\" styleNumber=\\"2\\">',
                'after step 2 (wait): unexpected error cells-unsupported-attribute at "<booleanInput name=\\"on\\"',
                'after step 2 (wait): unexpected error cells-unsupported-attribute at "<graph size=\\"small\\" xMin=\\"-5pi\\"',
                "after step 2 (wait): renders p: coords is",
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
        "reference/point.mdx#842851163a": {
            ref: "#2985",
            reason: "showCoordsWhenDragging is an unsupported attribute, and no property",
            fails: [
                "after the load: shows",
                "after the load: $A.showCoordsWhenDragging is",
                "after the load: $B.showCoordsWhenDragging is",
                'after the load: unexpected error cells-unsupported-attribute at "<point name=\\"B\\" ',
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
        "reference/point.mdx#61d7f73106": {
            ref: "#2985, #3379",
            reason: "applyStyleToLabel and maskLabel on B are unsupported attributes, so maskLabel is no property; layer is no property",
            fails: [
                "after the load: shows",
                "after the load: $A.layer is",
                "after the load: $B.layer is",
                "after the load: $A.maskLabel is",
                "after the load: $B.maskLabel is",
                'after the load: unexpected error cells-unsupported-attribute at "<point \\n    name=\\"B\\" \\n    applyStyleToLabel \\n',
                "after step 1 (setBoolean): shows",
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
        "reference/repeat.mdx#3321cdf2dc": {
            ref: "#3616",
            reason: "filled is an unsupported attribute on <rectangle>: an error box after the graph",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle',
            ],
        },
        "reference/repeat.mdx#fa4317cee1": {
            ref: "#3794",
            reason: "$inputs[$n], an index from an input into a repeat read whole in a <p>, is refused: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported at "$inputs[$n]"',
                "after step 1 (typeMath): shows",
                'after step 1 (typeMath): unexpected error cells-unsupported at "$inputs[$n]"',
            ],
        },
        "reference/repeat.mdx#0675558406": {
            ref: "#3015",
            reason: "a copy of an iteration holding a <p> is refused: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-uncopyable-type at "$nameR[2].toyR[1].numR[3]"',
            ],
        },
        "reference/repeat.mdx#465306cf8e": {
            ref: "#3015",
            reason: "a copy of an iteration holding a <p> is refused: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-uncopyable-type at "$nameR[2]"',
            ],
        },
        "reference/repeat.mdx#e3cc8ee8b1": {
            ref: "#3015, #3794",
            reason: "a bare $randomPoints is refused, and so is $randomPoints[$n] in a <p>: error boxes",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-uncopyable-type at "$randomPoints"',
                'after the load: unexpected error cells-unsupported at "$randomPoints[$n]"',
                "after step 1 (typeMath): shows",
                'after step 1 (typeMath): unexpected error cells-uncopyable-type at "$randomPoints"',
                'after step 1 (typeMath): unexpected error cells-unsupported at "$randomPoints[$n]"',
            ],
        },
        "reference/select.mdx#4598856c95": {
            ref: "#3015",
            reason: "a bare $groupSelect of a select of several is refused: an error box",
            fails: [
                "after the load (variant 1): shows",
                'after the load (variant 1): unexpected error cells-banned at "$groupSelect"',
                "after the load (variant 2): shows",
                'after the load (variant 2): unexpected error cells-banned at "$groupSelect"',
            ],
        },
        "reference/select.mdx#5c42bf2529": {
            ref: "#3852",
            reason: "$roll.numItems of a select of several is refused (cells-banned: it needs an index)",
            fails: [
                "after the load (variant 1): $roll.numItems is",
                "after the load (variant 2): $roll.numItems is",
            ],
        },
        "reference/select.mdx#62d04124cb": {
            ref: "#3907",
            reason: "$f[1].formula is an unknown reference and $$f[1](0) is refused: blanks and error boxes",
            fails: [
                "after the load (variant 1): shows",
                'after the load (variant 1): unexpected error doenet-w0104 at "$f[1].formula"',
                'after the load (variant 1): unexpected error doenet-w0104 at "$f[2].formula"',
                'after the load (variant 1): unexpected error cells-unsupported at "<point',
                "after the load (variant 2): shows",
                'after the load (variant 2): unexpected error doenet-w0104 at "$f[1].formula"',
                'after the load (variant 2): unexpected error doenet-w0104 at "$f[2].formula"',
                'after the load (variant 2): unexpected error cells-unsupported at "<point',
            ],
        },
        "reference/select.mdx#fa7e630101": {
            ref: "#3015, #3852",
            reason: "a bare $s of a select of several is refused: an error box; and $s.numItems is refused (cells-banned: it needs an index)",
            fails: [
                "after the load (variant 1): shows",
                'after the load (variant 1): unexpected error cells-banned at "$s"',
                "after the load (variant 1): $s.numItems is",
                "after the load (variant 2): shows",
                'after the load (variant 2): unexpected error cells-banned at "$s"',
                "after the load (variant 2): $s.numItems is",
            ],
        },
        "reference/repeat.mdx#eb17d9d0a8": {
            ref: "#3608",
            reason: "a point whose y is $v^2 is an info at load, though nothing drags it",
            fails: [
                'after the load: unexpected info cells-request-meets-no-inverse at "<point name=\\"P\\">($v, $v^2)</point>"',
            ],
        },
        "reference/repeat.mdx#78943a734d": {
            ref: "#3825, #3608",
            reason: "a repeat whose for is another repeat is refused, and $d.P and $d.L name nothing: an error box; and an info at the point",
            fails: [
                "after the load: shows",
                'after the load: unexpected info cells-request-meets-no-inverse at "<point name=\\"P\\">($k, $k^2)</point>"',
                'after the load: unexpected error cells-unsupported at "<repeat for=\\"$data\\" valueName=\\"d\\">',
                'after the load: unexpected error cells-unknown-prop at "$d.P"',
                'after the load: unexpected error cells-unknown-prop at "$d.L"',
            ],
        },
        "reference/textInput.mdx#00e043c9cb": {
            ref: "#2995",
            reason: "expanded is an unsupported attribute: an error box beside the input, and no size is sent",
            fails: [
                "after the load: shows",
                "after the load: renders longText: width is not sent",
                "after the load: renders longText: height is not sent",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"longText\\" expanded>',
                "after step 1 (typeText): shows",
                'after step 1 (typeText): unexpected error cells-unsupported-attribute at "<textInput name=\\"longText\\" expanded>',
            ],
        },
        "reference/textInput.mdx#cea2e59abe": {
            ref: "#2995",
            reason: "a text input's width is not sent",
            fails: ["after the load: renders userText: width is not sent"],
        },
        "reference/textInput.mdx#a45c55c7de": {
            ref: "#2995",
            reason: "expanded is an unsupported attribute: an error box beside the input, and no size is sent",
            fails: [
                "after the load: shows",
                "after the load: renders essay: width is not sent",
                "after the load: renders essay: height is not sent",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"essay\\" expanded>',
            ],
        },
        "reference/textInput.mdx#8cf4932ce3": {
            ref: "#2995",
            reason: "width is an unsupported attribute: error boxes beside the inputs, and no width is sent",
            fails: [
                "after the load: shows",
                "after the load: renders wide: width is not sent",
                "after the load: renders narrow: width is not sent",
                "after the load: renders bare: width is not sent",
                "after the load: renders inches: width is not sent",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"wide\\" width=',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"narrow\\" width=',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"bare\\" width=',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"inches\\" width=',
            ],
        },
        "reference/textInput.mdx#ae49782d14": {
            ref: "#2995",
            reason: "expanded and width are unsupported attributes: error boxes beside the input, and no width is sent",
            fails: [
                "after the load: shows",
                "after the load: renders half: width is not sent",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"half\\" expanded width=',
            ],
        },
        "reference/textInput.mdx#c13fa36a1f": {
            ref: "#2995",
            reason: "expanded and height are unsupported attributes: error boxes beside the inputs, and no height is sent",
            fails: [
                "after the load: shows",
                "after the load: renders tall: height is not sent",
                "after the load: renders tallInches: height is not sent",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"tall\\" height=',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"tallInches\\" height=',
            ],
        },
        "reference/textInput.mdx#55583f136f": {
            ref: "#3615",
            reason: "a text answer whose award compares a text input outside it earns no credit",
            fails: [
                "after step 2 (submit): $ans.creditAchieved is",
                "after step 3 (typeText): $ans.creditAchieved is",
            ],
        },
        "reference/textInput.mdx#089a6f3eb8": {
            ref: "#2985, #3616",
            reason: "anchor on a text input and filled on a regular polygon are unsupported attributes: the input has no anchor",
            fails: [
                "after the load: $shape.anchor is",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"shape\\" anchor=',
                'after the load: unexpected error cells-unsupported-attribute at "<regularPolygon numSides=\\"5\\"',
                "after step 1 (typeMath): $shape.anchor is",
                'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<textInput name=\\"shape\\" anchor=',
                'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<regularPolygon numSides=\\"5\\"',
            ],
        },
        "reference/textInput.mdx#6cc66ec05f": {
            ref: "#2995, #3640",
            reason: "forAnswer on a text input and caseInsensitiveMatch on an answer are unsupported: error boxes, and no submission",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"c1\\" forAnswer=',
                'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\\"c2\\" forAnswer=',
                'after the load: unexpected error cells-unsupported at "<answer name=\\"ans\\" matchPartial caseInsensitiveMatch>',
                "after step 1 (typeText): shows",
                'after step 1 (typeText): unexpected error cells-unsupported-attribute at "<textInput name=\\"c1\\" forAnswer=',
                'after step 1 (typeText): unexpected error cells-unsupported-attribute at "<textInput name=\\"c2\\" forAnswer=',
                'after step 1 (typeText): unexpected error cells-unsupported at "<answer name=\\"ans\\" matchPartial caseInsensitiveMatch>',
                "after step 2 (typeText): shows",
                'after step 2 (typeText): unexpected error cells-unsupported-attribute at "<textInput name=\\"c1\\" forAnswer=',
                'after step 2 (typeText): unexpected error cells-unsupported-attribute at "<textInput name=\\"c2\\" forAnswer=',
                'after step 2 (typeText): unexpected error cells-unsupported at "<answer name=\\"ans\\" matchPartial caseInsensitiveMatch>',
                "after step 3 (submit): Error: the cells bridge has no renderer action _error.submitAnswer",
            ],
        },
        "reference/textInput.mdx#56c274d99f": {
            ref: "#2984, #3616",
            reason: "no label property from labelIsName; filled on a regular polygon is an unsupported attribute",
            fails: [
                "after the load: $shape.label is",
                "after the load: $Hi.label is",
                'after the load: unexpected error cells-unsupported-attribute at "<regularPolygon numSides=\\"3\\"',
            ],
        },
        "reference/textInput.mdx#08213df71f": {
            ref: "#2995, #2984, #3611",
            reason: "width is unsupported, and a text input has no prefill, expanded, width, labelIsName or draggable property",
            fails: [
                "after the load: $ti.prefill is",
                "after the load: $ti.expanded is",
                "after the load: $ti.width is",
                "after the load: $ti.labelIsName is",
                "after the load: $ti.draggable is",
                'after the load: unexpected error cells-unsupported-attribute at "<textInput',
                'after the load: unexpected error cells-unknown-prop at "$ti.prefill"',
                'after the load: unexpected error cells-unknown-prop at "$ti.expanded"',
                'after the load: unexpected error cells-unknown-prop at "$ti.width"',
                'after the load: unexpected error cells-unknown-prop at "$ti.labelIsName"',
                'after the load: unexpected error cells-unknown-prop at "$ti.draggable"',
            ],
        },
        "reference/text.mdx#d6efe512f6": {
            ref: "#3579",
            reason: "a text's anchor has no value",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$a.anchor"',
            ],
        },
        "reference/text.mdx#f39e5921cc": {
            ref: "#3579",
            reason: "a text's draggable has no value",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$a.draggable"',
                'after the load: unexpected error cells-unknown-prop at "$b.draggable"',
            ],
        },
        "reference/variance.mdx#64a1f98073": {
            ref: "#3589",
            reason: "the variance of a list from a <mathInput list> shows its formula, not its value",
            fails: ["after the load: shows", "after step 1 (typeMath): shows"],
        },
        "reference/vector.mdx#6229994fe1": {
            ref: "#3320",
            reason: "the vector is missing from <m>v = $v</m>",
            fails: ["after the load: shows"],
        },
        "reference/vector.mdx#270f864a19": {
            ref: "#2989",
            reason: "a vector has no xs property: an error box",
            fails: [
                "after the load: shows",
                "after the load: unexpected error cells-unknown-prop at",
            ],
        },
        "reference/vector.mdx#6e2d17fb9d": {
            ref: "#3428",
            reason: "displayWithAngleBrackets is refused, so the vector shows in parentheses",
            fails: [
                "after the load: shows",
                "after the load: unexpected error cells-unsupported-attribute at",
            ],
        },
        "reference/vector.mdx#7299e4796f": {
            ref: "#3320",
            reason: "draggable reads as a number, 1 or 0",
            fails: [
                "after the load: $v1.draggable is",
                "after the load: $v2.draggable is",
            ],
        },
        "reference/vector.mdx#a1435fd05c": {
            ref: "#2982",
            reason: "hide is refused",
            fails: ["unexpected error cells-unsupported-attribute at"],
        },
        "reference/vector.mdx#106a55f661": {
            ref: "#2989",
            reason: "a vector has no xs property: an error box",
            fails: [
                "after the load: shows",
                "after the load: unexpected error cells-unknown-prop at",
            ],
        },
        "reference/vector.mdx#31702c44f9": {
            ref: "#2989",
            reason: "a vector has no numDimensions property: an error box",
            fails: [
                "after the load: shows",
                "after the load: unexpected error cells-unknown-prop at",
            ],
        },
        "reference/vector.mdx#4955ff319b": {
            ref: "#3428",
            reason: "displayWithAngleBrackets is refused and a vector has no latex property",
            fails: [
                "after the load: shows",
                "after the load: unexpected error cells-unsupported-attribute at",
                "after the load: unexpected error cells-unknown-prop at",
            ],
        },
        "reference/answer.mdx#60c21927bd": {
            ref: "#2991",
            reason: "an answer has no feedbacks property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unknown-prop at",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/award.mdx#0bd2dbbee8": {
            ref: "#3718",
            reason: "an award of credit 0 that matches isn't awarded, so the feedback reading it doesn't show",
            fails: ["after step 2 (submit): shows"],
        },
        "reference/award.mdx#4b45aeacf2": {
            ref: "#3718",
            reason: "an award of credit 0 that matches isn't awarded, so the feedback reading it doesn't show",
            fails: ["after step 2 (submit): shows"],
        },
        "reference/award.mdx#5563d3bef2": {
            ref: "#2991",
            reason: "an answer has no feedbacks property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unknown-prop at",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/award.mdx#cfff0edcf8": {
            ref: "#2993",
            reason: "an award has no feedbacks property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unknown-prop at",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/award.mdx#f5b18be343": {
            ref: "#2991",
            reason: "an answer has no feedbacks property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unknown-prop at",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/choice.mdx#0e97547002": {
            ref: "#2993, #2991",
            reason: "a choice's feedbackText is refused, and an answer has no feedbacks property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unsupported-attribute at",
                "unexpected error cells-unknown-prop at",
                "after step 1 (choose): shows",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/choice.mdx#a5d49e27b4": {
            ref: "#3755",
            reason: "a choice has no submitted property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unknown-prop at",
                "after step 1 (choose): shows",
                "after step 2 (submit): shows",
                "after step 3 (choose): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/choiceInput.mdx#b32cbdf077": {
            ref: "#2993, #2995",
            reason: "a choice's feedbackText is refused, and a choice input has no feedbacks property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unsupported-attribute at",
                "unexpected error cells-unknown-prop at",
                "after step 1 (choose): shows",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/feedback.mdx#15f46f188e": {
            ref: "#3668",
            reason: "an award holding a list is refused",
            fails: [
                "after the load: shows",
                "unexpected error cells-unsupported at",
                "after step 1 (typeMath): Error:",
            ],
        },
        "reference/feedback.mdx#364a558415": {
            ref: "#2993, #2991",
            reason: "a choice's feedbackText is refused, and an answer has no feedbacks property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unsupported-attribute at",
                "unexpected error cells-unknown-prop at",
                "after step 1 (choose): shows",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/feedback.mdx#60bab02a65": {
            ref: "#3762",
            reason: "a choice answer's submitted response is the place of the choice chosen, so it never equals the choice's text",
            fails: [
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
                "after step 6 (submit): shows",
            ],
        },
        "reference/feedback.mdx#737d45c2eb": {
            ref: "#3765, #3766",
            reason: "a feedback with no condition is refused, and updateWith is not read",
            fails: [
                "after the load: shows",
                "unexpected error cells-unsupported at",
                "after step 1 (typeMath): shows",
                "after step 2 (submit): shows",
                "after step 3 (editMath): shows",
                "after step 4 (typeMath): shows",
            ],
        },
        "reference/feedbackDefinition.mdx#171625d673": {
            ref: "#2991",
            reason: "an answer has no feedbacks property",
            fails: [
                "unexpected error cells-unknown-prop at",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/feedbackDefinition.mdx#6b744ffc42": {
            ref: "#2991",
            reason: "an answer has no feedbacks property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unknown-prop at",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
                "after step 6 (submit): shows",
            ],
        },
        "reference/feedbackDefinition.mdx#de4ce2c550": {
            ref: "#2991",
            reason: "an answer has no feedbacks property",
            fails: [
                "after the load: shows",
                "unexpected error cells-unknown-prop at",
                "after step 2 (submit): shows",
                "after step 4 (submit): shows",
            ],
        },
        "reference/repeatForSequence.mdx#3a1c4b9290": {
            ref: "#3608",
            reason: "a point whose coordinates can't run backward is an info at load",
            fails: [
                'after the load: unexpected info cells-request-meets-no-inverse at "<point>(5 cos($v), 5 sin($v))</point>"',
            ],
        },
        "reference/repeatForSequence.mdx#2171f68d25": {
            ref: "#3794, #3798, #3075",
            reason: "$inputs[$n] is refused outside a math, and no info for the blank to or the indices past the end",
            fails: [
                "after the load: shows",
                'after the load: no info at "to=\\"$n\\""',
                'after the load: no info at "$inputs[1]"',
                'after the load: no info at "$inputs[2]"',
                'after the load: no info at "$inputs[$n]"',
                'after the load: unexpected error cells-unsupported at "$inputs[$n]"',
                "after step 1 (typeMath): shows",
                'after step 1 (typeMath): unexpected error cells-unsupported at "$inputs[$n]"',
                "after step 2 (typeMath): shows",
                'after step 2 (typeMath): unexpected error cells-unsupported at "$inputs[$n]"',
                "after step 3 (typeMath): shows",
                'after step 3 (typeMath): unexpected error cells-unsupported at "$inputs[$n]"',
            ],
        },
        "reference/repeatForSequence.mdx#f913f9bc27": {
            ref: "#2921",
            reason: "filled on a regular polygon is an unsupported attribute: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<regularPolygon numSides=\\"5\\"',
            ],
        },
        "reference/repeatForSequence.mdx#786699b151": {
            ref: "#3015, #3794, #3798, #3075",
            reason: "$randomPoints and $randomPoints[$n] are refused, and no info for the blank to or the index",
            fails: [
                "after the load: shows",
                'after the load: no info at "to=\\"$n\\""',
                'after the load: no info at "$randomPoints[$n]"',
                'after the load: unexpected error cells-uncopyable-type at "$randomPoints"',
                'after the load: unexpected error cells-unsupported at "$randomPoints[$n]"',
                "after step 1 (typeMath): shows",
                'after step 1 (typeMath): unexpected error cells-uncopyable-type at "$randomPoints"',
                'after step 1 (typeMath): unexpected error cells-unsupported at "$randomPoints[$n]"',
            ],
        },
        "reference/line.mdx#de58bcdd50": {
            ref: "#3808",
            reason: "a line written as an equation shows its equation rearranged, not as written",
            fails: ["after the load: shows"],
        },
        "reference/line.mdx#34f34f0205": {
            ref: "#2999",
            reason: "yIntercept is an unknown property",
            fails: ["after step 1 (typeMath): $line1.yIntercept is"],
        },
        "reference/line.mdx#872152341a": {
            ref: "#2999",
            reason: "yIntercept is an unknown property",
            fails: ["after step 1 (typeMath): $line1.yIntercept is"],
        },
        "reference/line.mdx#4e41500c92": {
            ref: "#4162, #2982",
            reason: "draggable and hide are unsupported attributes on a line: error boxes, the line can be dragged, and it is still drawn when hidden",
            fails: [
                "after the load: renders lineA: movable",
                'after the load: unexpected error cells-unsupported-attribute at "<line \\n    name=\\"lineA\\" \\n    layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n    applyStyleToLabel \\n    labelIsName \\n    hide=\\"$hideLineA\\" \\n    draggable=\\"false\\">\\n      y = x\\n    </line>": attribute \'draggable\'',
                'after the load: unexpected error cells-unsupported-attribute at "<line \\n    name=\\"lineA\\" \\n    layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n    applyStyleToLabel \\n    labelIsName \\n    hide=\\"$hideLineA\\" \\n    draggable=\\"false\\">\\n      y = x\\n    </line>": attribute \'hide\'',
                "after step 1 (setBoolean): shows",
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<line \\n    name=\\"lineA\\" \\n    layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n    applyStyleToLabel \\n    labelIsName \\n    hide=\\"$hideLineA\\" \\n    draggable=\\"false\\">\\n      y = x\\n    </line>": attribute \'draggable\'',
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<line \\n    name=\\"lineA\\" \\n    layer=\\"1\\" \\n    styleNumber=\\"3\\" \\n    applyStyleToLabel \\n    labelIsName \\n    hide=\\"$hideLineA\\" \\n    draggable=\\"false\\">\\n      y = x\\n    </line>": attribute \'hide\'',
            ],
        },
        "reference/line.mdx#7b474498e0": {
            ref: "#2999",
            reason: "variables is an unknown property",
            fails: [
                "after the load: $line1.variables is",
                'after the load: unexpected error cells-unknown-prop at "$line1.variables"',
            ],
        },
        "reference/line.mdx#b95abfd9f0": {
            ref: "#2999",
            reason: "points as a whole is an unknown property: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$line1.points"',
            ],
        },
        "reference/line.mdx#dafb9ea610": {
            ref: "#2999",
            reason: "xIntercept and yIntercept are unknown properties: an error box for each",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$line1.xIntercept"',
                'after the load: unexpected error cells-unknown-prop at "$line1.yIntercept"',
            ],
        },
        "reference/line.mdx#2f7f23ae5f": {
            ref: "#2999",
            reason: "coeffVar1 and coeffVar2 are unknown properties, and coeff0 has the other sign",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$line1.coeffVar1"',
                'after the load: unexpected error cells-unknown-prop at "$line1.coeffVar2"',
            ],
        },
        "reference/line.mdx#a7c431b73b": {
            ref: "#2999",
            reason: "latex is an unknown property: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$line1.latex"',
            ],
        },
        "reference/graph.mdx#f804fe76fa": {
            ref: "#3347",
            reason: "anchor is an unsupported attribute on an image, an input and a button in a graph: error boxes after the graph",
            fails: [
                "after the load: shows",
                "after step 1 (typeText): shows",
                'unexpected error cells-unsupported-attribute at "<image',
                'unexpected error cells-unsupported-attribute at "<textInput anchor',
                'unexpected error cells-unsupported-attribute at "<booleanInput anchor',
                'unexpected error cells-unsupported-attribute at "<callAction',
            ],
        },
        "reference/graph.mdx#835840dcd3": {
            ref: "#4077",
            reason: "a width written as a reference is an error, and the graph isn't drawn",
            fails: [
                "renders g: it is not drawn",
                "$g.size is",
                'unexpected error doenet-e0090 at "width=\\"$w\\""',
            ],
        },
        "reference/graph.mdx#32e297e024": {
            ref: "#3000, #3294",
            reason: "the axis labels aren't drawn (#3000), and the placements aren't sent to the renderer (#3294)",
            fails: [
                "after the load: renders g: xLabel",
                "after the load: renders g: yLabel",
                "after the load: renders g: xLabelPosition",
                "after the load: renders g: yLabelPosition",
            ],
        },
        "reference/graph.mdx#8fcf91faa6": {
            ref: "#3000, #3294",
            reason: "the y-axis label isn't drawn (#3000), and its alignment isn't sent to the renderer (#3294)",
            fails: [
                "after the load: renders g: yLabel",
                "after the load: renders g: yLabelAlignment",
            ],
        },
        "reference/graph.mdx#8069bd4ed1": {
            ref: "#3616, #3000, #3320",
            reason: "filled is an unsupported attribute on <regularPolygon> (#3616), identicalAxisScales is no property (#3000), and the booleans show as 1 (#3320)",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<regularPolygon',
                'after the load: unexpected error cells-unknown-prop at "$g.identicalAxisScales"',
            ],
        },
        "reference/graph.mdx#8e8a2d17e1": {
            ref: "#3616, #3320, #4078",
            reason: "filled is an unsupported attribute on <regularPolygon> (#3616), the booleans show as 0 and 1 (#3320), and $g.width is a number (#4078)",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<regularPolygon',
            ],
        },
        "reference/graph.mdx#f9b77c06e2": {
            ref: "#3616",
            reason: "filled is an unsupported attribute on <regularPolygon>: an error box after the graph",
            fails: [
                "after the load: shows",
                "after step 1 (navigate): shows",
                'unexpected error cells-unsupported-attribute at "<regularPolygon',
            ],
        },
        "reference/label.mdx#9c56f5145f": {
            ref: "#3293",
            reason: "anchor is an unsupported attribute on a <label> in a graph, which isn't drawn: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<label anchor',
            ],
        },
        "reference/label.mdx#08b3b58f97": {
            ref: "#3013",
            reason: "addChildren is unsupported: a warning at the button",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction',
            ],
        },
        "reference/label.mdx#bc03f29e5b": {
            ref: "#2983",
            reason: "a point has no styleNumber property for the updateValue to target",
            fails: [
                'after the load: unexpected error cells-unknown-prop at "$A.styleNumber"',
            ],
        },
        "reference/label.mdx#8c009cb2ba": {
            ref: "#3347, #2995",
            reason: "anchor (#3347) and width (#2995) are unsupported attributes on a <textInput> in a graph: error boxes",
            fails: [
                "after the load: shows",
                "after step 1 (typeText): shows",
                'unexpected error cells-unsupported-attribute at "<textInput name=\\"input\\" anchor',
            ],
        },
        "reference/label.mdx#c8861d7f95": {
            ref: "#3001",
            reason: "for is an unsupported attribute on <label>: an error box in place of the label",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<label for',
            ],
        },
        "reference/label.mdx#69125c3e3e": {
            ref: "#3293, #3001",
            reason: "anchor is an unsupported attribute on a <label> in a graph, which isn't drawn (#3293), and draggable is neither an attribute nor a property of a label (#3001)",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<label anchor',
                'after the load: unexpected error cells-unsupported-attribute at "<label draggable',
                'after the load: unexpected error cells-unknown-prop at "$label1.draggable"',
            ],
        },
        "reference/label.mdx#242645fb72": {
            ref: "#3293, #3001",
            reason: "anchor is an unsupported attribute on a <label> in a graph, which isn't drawn (#3293), and a label has no text property (#3001)",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<label anchor',
                'after the load: unexpected error cells-unknown-prop at "$label1.text"',
            ],
        },
        "reference/label.mdx#035c02bf7a": {
            ref: "#3293, #3001",
            reason: "anchor is an unsupported attribute on a <label> in a graph, which isn't drawn (#3293), and a label has no latex property (#3001)",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<label anchor',
                'after the load: unexpected error cells-unknown-prop at "$label1.latex"',
            ],
        },
        "reference/label.mdx#4fc520f34f": {
            ref: "#3293",
            reason: "anchor is an unsupported attribute on a <label> in a graph, which isn't drawn: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<label anchor',
            ],
        },
        "reference/label.mdx#5ddd6f3498": {
            ref: "#3993",
            reason: "the button's label is sent with labelHasLatex false, so its math shows as LaTeX source",
            fails: ["after the load: shows"],
        },
        "reference/legend.mdx#1ef49c2fdd": {
            ref: "#4068",
            reason: "every label is a line swatch with no style",
            fails: [
                "after the load: renders lg: entry 1: swatch",
                "after the load: renders lg: entry 1: its swatch is a line, whose style has no markerColor",
                "after the load: renders lg: entry 2: swatch",
                "after the load: renders lg: entry 2: its swatch is a line, whose style has no markerColor",
                "after the load: renders lg: entry 3: swatch",
                "after the load: renders lg: entry 3: its swatch is a line, whose style has no markerColor",
                "after the load: renders lg: entry 4: swatch",
                "after the load: renders lg: entry 4: its swatch is a line, whose style has no markerColor",
            ],
        },
        "reference/legend.mdx#344e11bb02": {
            ref: "#3292, #4068",
            reason: "forObject is refused, with error boxes (#3292), and the entries have no style (#4068)",
            fails: [
                "after the load: renders lg: entry 1: style.lineColor",
                "after the load: renders lg: entry 2: style.lineColor",
                "after the load: renders lg: entry 3: style.lineColor",
                'after the load: unexpected error cells-unsupported-attribute at "<label forObject',
            ],
        },
        "reference/legend.mdx#48d435470d": {
            ref: "#3989",
            reason: "position is refused, with error boxes, and every legend is drawn upper right",
            fails: [
                "after the load: renders lg2: position",
                "after the load: renders lg3: position",
                "after the load: renders lg4: position",
                'after the load: unexpected error cells-unsupported-attribute at "<legend name=\\"lg2\\" position',
                'after the load: unexpected error cells-unsupported-attribute at "<legend name=\\"lg3\\" position',
                'after the load: unexpected error cells-unsupported-attribute at "<legend name=\\"lg4\\" position',
            ],
        },
        "reference/legend.mdx#6cca3d19c9": {
            ref: "#4068, #3616",
            reason: "displayClosedSwatches is refused and every swatch is a line with no style (#4068); the rectangle's filled is refused (#3616), each with an error box",
            fails: [
                "after the load: renders lg: entry 1: swatch",
                "after the load: renders lg: entry 1: its swatch is a line, whose style has no filled",
                "after the load: renders lg: entry 2: swatch",
                "after the load: renders lg: entry 2: its swatch is a line, whose style has no filled",
                "after the load: renders lg: entry 3: style.lineColor",
                "after the load: renders lg: entry 4: swatch",
                "after the load: renders lg: entry 4: its swatch is a line, whose style has no markerColor",
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle center',
                'after the load: unexpected error cells-unsupported-attribute at "<legend name=\\"lg\\" displayClosedSwatches',
            ],
        },
        "reference/legend.mdx#75d32d3e92": {
            ref: "#4068, #3292, #3616",
            reason: "the entry has no style and its math is sent as text (#4068); forObject (#3292) and the rectangle's filled (#3616) are refused, with error boxes",
            fails: [
                "after the load: renders lg: entry 1: label is",
                "after the load: renders lg: entry 1: style.lineColor",
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle vertices',
                'after the load: unexpected error cells-unsupported-attribute at "<label forObject',
            ],
        },
        "reference/legend.mdx#c2e560d771": {
            ref: "#3989, #3292",
            reason: "boxed is refused, with an error box (#3989), and so is forObject (#3292)",
            fails: [
                "after the load: renders lg: boxed",
                'after the load: unexpected error cells-unsupported-attribute at "<legend name=\\"lg\\" boxed styleNumber',
                'after the load: unexpected error cells-unsupported-attribute at "<label forObject',
            ],
        },
        "reference/legend.mdx#cc4bcadc9f": {
            ref: "#3989, #3292",
            reason: "boxed is refused, with an error box (#3989), and so is forObject (#3292)",
            fails: [
                "after the load: renders lg: boxed",
                'after the load: unexpected error cells-unsupported-attribute at "<legend name=\\"lg\\" boxed>',
                'after the load: unexpected error cells-unsupported-attribute at "<label forObject',
            ],
        },
        "reference/yLabel.mdx#903d7fc1a4": {
            ref: "#3000, #3294",
            reason: "the y-axis label isn't drawn (#3000), and its alignment isn't sent to the renderer (#3294)",
            fails: [
                "after the load: renders g: yLabel",
                "after the load: renders g: yLabelAlignment",
            ],
        },
        "reference/cellBlock.mdx#56c7b1ad00": {
            ref: "#3367",
            reason: "cells-unknown-prop: a spreadsheet has none of its grid's properties",
            fails: [
                "after the load: $s.cellB2.text is",
                "after the load: $s.cellC2.text is",
                "after the load: $s.cellB3.text is",
                "after the load: $s.cellC4.text is",
                "after the load: $s.cellA1.text is",
            ],
        },
        "reference/cellBlock.mdx#1a790164ef": {
            ref: "#3367",
            reason: "cells-unknown-prop: a spreadsheet has none of its grid's properties",
            fails: [
                "after the load: $s.cellA1.text is",
                "after the load: $s.cellB3.text is",
                "after the load: $s.cellD1.text is",
                "after the load: $s.cellD2.text is",
                "after the load: $s.cellE3.text is",
            ],
        },
        "reference/spreadsheet.mdx#bacd2446b8": {
            ref: "#3367",
            reason: "cells-unknown-prop: a spreadsheet has none of its grid's properties",
            fails: [
                "after the load: $s.numRows is",
                "after the load: $s.numColumns is",
            ],
        },
        "reference/spreadsheet.mdx#894386426c": {
            ref: "#3367",
            reason: "cells-unknown-prop: a spreadsheet has none of its grid's properties",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$foods.cellA2"',
            ],
        },
        "reference/spreadsheet.mdx#ebf057d892": {
            ref: "#3367",
            reason: "cells-unknown-prop: a spreadsheet has none of its grid's properties",
            fails: [
                "after the load: $s.cellA1.text is",
                "after the load: $s.cellB1.text is",
                "after the load: $s.cellC3.text is",
                "after the load: $s.cellD3.text is",
                "after the load: $s.cellB3.text is",
                "after the load: $s.cellB2.text is",
            ],
        },
        "reference/spreadsheet.mdx#e47515b96e": {
            ref: "#3367",
            reason: "cells-unknown-prop: a spreadsheet has none of its grid's properties",
            fails: [
                "after the load: $s.numRows is",
                "after the load: $s.numColumns is",
            ],
        },
        "reference/spreadsheet.mdx#e77ccac659": {
            ref: "#2970",
            reason: "a spreadsheet's layout attributes are not properties",
            fails: [
                "after the load: $s.rowHeaders is",
                "after the load: $s.columnHeaders is",
            ],
        },
        "reference/spreadsheet.mdx#60e45601dc": {
            ref: "#2970",
            reason: "a spreadsheet's layout attributes are not properties, and it is drawn as a plain table: no rows when none are written, no headers, nothing hidden",
            fails: [
                "after the load: $s.hiddenRows[1] is",
                "after the load: $s.hiddenRows[2] is",
                "after the load: $s.hiddenColumns[1] is",
                "after the load: $s.hiddenColumns[2] is",
                "after the load: renders s: rows: 0 drawn",
                "after the load: renders s: rowHeaders is",
                "after the load: renders s: columnHeaders is",
                "after the load: renders s: hiddenRows is",
                "after the load: renders s: hiddenColumns is",
            ],
        },
        "reference/spreadsheet.mdx#e58437bc27": {
            ref: "#2970",
            reason: "a spreadsheet's layout attributes are not properties, and it is drawn as a plain table, with no rows or columns fixed",
            fails: [
                "after the load: $s.fixedRowsTop is",
                "after the load: $s.fixedColumnsLeft is",
                "after the load: renders s: fixedRowsTop is",
                "after the load: renders s: fixedColumnsLeft is",
            ],
        },
        "reference/spreadsheet.mdx#cc72bf93db": {
            ref: "#2970",
            reason: "a spreadsheet is drawn as a plain table: a formula is drawn as written, not computed",
            fails: [
                "after the load: renders s: rows[1][3] is",
                "after the load: renders s: rows[2][3] is",
                "after the load: renders s: rows[3][1] is",
                "after the load: renders s: rows[3][3] is",
            ],
        },
        "reference/spreadsheet.mdx#49740ada05": {
            ref: "#2970",
            reason: "a spreadsheet is drawn as a plain table, which a reader can't type into",
            fails: ["after the load: renders s: editable is"],
        },
        "reference/spreadsheet.mdx#3038281fb7": {
            ref: "#2970",
            reason: "a spreadsheet is drawn as a plain table: only the rows written, and nothing a reader can type into",
            fails: [
                "after the load: renders s: rows: 3 drawn",
                "after the load: renders s: editable is",
                "after the load: renders s: fixedCells is",
            ],
        },
        "reference/spreadsheet.mdx#afb7891f78": {
            ref: "#2970",
            reason: "a spreadsheet is drawn as a plain table: no width, and an empty one has no rows or columns",
            fails: [
                "after the load: renders s: width is",
                "after the load: renders s: numRows is",
                "after the load: renders s: numColumns is",
                "after the load: renders t: width is",
                "after the load: renders t: numRows is",
                "after the load: renders t: numColumns is",
            ],
        },
        "reference/lineSegment.mdx#6769a279b4": {
            ref: "#3447",
            reason: "endpoints as a whole is an unknown property: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$segment1.endpoints"',
            ],
        },
        "reference/lineSegment.mdx#20c3ce18cc": {
            ref: "#3320",
            reason: "draggable reads as a number, 1 or 0",
            fails: ["after the load: shows"],
        },
        "reference/lineSegment.mdx#a384bac198": {
            ref: "#3320",
            reason: "endpointsDraggable reads as a number, 1 or 0",
            fails: ["after the load: shows"],
        },
        "reference/lineSegment.mdx#8f90cf92e5": {
            ref: "#2985",
            reason: "showCoordsWhenDragging is an unsupported attribute and no property: an error box for each",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<lineSegment name=\\"segment2\\"',
                'after the load: unexpected error cells-unknown-prop at "$segment1.showCoordsWhenDragging"',
                'after the load: unexpected error cells-unknown-prop at "$segment2.showCoordsWhenDragging"',
            ],
        },
        "reference/lineSegment.mdx#3cbab03d40": {
            ref: "#2982",
            reason: "hide is unsupported on a segment: an error box, and it is still drawn",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<lineSegment ',
                'after step 1 (drag): unexpected error cells-unsupported-attribute at "<lineSegment ',
                'after step 2 (drag): unexpected error cells-unsupported-attribute at "<lineSegment ',
                "after step 3 (setBoolean): shows",
                'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<lineSegment ',
            ],
        },
        "reference/lineSegment.mdx#c43746baef": {
            ref: "#3447",
            reason: "endpoints as a whole is an unknown property: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$segment1.endpoints"',
            ],
        },
        "reference/lineSegment.mdx#8c4a9d8c4f": {
            ref: "#3447",
            reason: "endpoints as a whole is an unknown property: an error box",
            fails: [
                'after the load: unexpected error cells-unknown-prop at "$segment1.endpoints"',
                'after step 1 (typeMath): unexpected error cells-unknown-prop at "$segment1.endpoints"',
                'after step 2 (typeMath): unexpected error cells-unknown-prop at "$segment1.endpoints"',
                'after step 3 (typeMath): unexpected error cells-unknown-prop at "$segment1.endpoints"',
            ],
        },
        "reference/lineSegment.mdx#1c0d149906": {
            ref: "#2989",
            reason: "numDimensions is an unknown property: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$segment1.numDimensions"',
            ],
        },
        "reference/polygon.mdx#72767038ae": {
            ref: "#4065, #3346",
            reason: "reflectPolygon isn't an action of a polygon (a warning at each callAction), and a click on a shape isn't an action of the cells core: the click step throws",
            fails: [
                'after the load: unexpected warning doenet-w0102 at "<callAction target=\\"$poly1\\"',
                'after the load: unexpected warning doenet-w0102 at "<callAction target=\\"$poly2\\"',
                "after step 1 (click): Error: the cells bridge has no renderer action polygon.polygonClicked",
            ],
        },
        "reference/polyline.mdx#36459f8186": {
            ref: "#4065, #3346",
            reason: "reflectPolyline isn't an action of a polyline (a warning at each callAction), and a click on a shape isn't an action of the cells core: the click step throws",
            fails: [
                'after the load: unexpected warning doenet-w0102 at "<callAction target=\\"$poly1\\"',
                'after the load: unexpected warning doenet-w0102 at "<callAction target=\\"$poly2\\"',
                "after step 1 (click): Error: the cells bridge has no renderer action polyline.polylineClicked",
            ],
        },
        "reference/polygon.mdx#1668e9ee10": {
            ref: "#3075",
            reason: "no info for the blank to",
            fails: ['after the load: no info at "<repeatForSequence '],
        },
        "reference/polygon.mdx#819587e7bd": {
            ref: "#3013, #3847, #4110",
            reason: "addChildren and deleteChildren do nothing, a collect can't be read as the polygon's vertices, and anchor is refused on a callAction",
            fails: [
                "after the load: $poly.numVertices is",
                'after the load: unexpected error cells-unsupported-attribute at "<callAction name=\\"add\\"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<callAction name=\\"delete\\"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"delete\\"',
                'after the load: unexpected error cells-no-default-prop at "<polygon name=\\"poly\\"',
                "after step 1 (click): $poly.numVertices is",
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction name=\\"add\\"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction name=\\"delete\\"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"delete\\"',
                'after step 1 (click): unexpected error cells-no-default-prop at "<polygon name=\\"poly\\"',
                "after step 2 (click): $poly.numVertices is",
                'after step 2 (click): unexpected error cells-unsupported-attribute at "<callAction name=\\"add\\"',
                'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                'after step 2 (click): unexpected error cells-unsupported-attribute at "<callAction name=\\"delete\\"',
                'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"delete\\"',
                'after step 2 (click): unexpected error cells-no-default-prop at "<polygon name=\\"poly\\"',
                "after step 3 (click): $poly.numVertices is",
                'after step 3 (click): unexpected error cells-unsupported-attribute at "<callAction name=\\"add\\"',
                'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                'after step 3 (click): unexpected error cells-unsupported-attribute at "<callAction name=\\"delete\\"',
                'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"delete\\"',
                'after step 3 (click): unexpected error cells-no-default-prop at "<polygon name=\\"poly\\"',
            ],
        },
        "reference/polygon.mdx#4930435dee": {
            ref: "#3447",
            reason: "vertices gives one coordinate, not points",
            fails: ["after the load: shows"],
        },
        "reference/polygon.mdx#abb15b1dbb": {
            ref: "#4059",
            reason: "filled is an unknown property",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$p1.filled"',
            ],
        },
        "reference/polygon.mdx#1bbfae365c": {
            ref: "#3320",
            reason: "draggable reads as a number, 1 or 0",
            fails: ["after the load: shows"],
        },
        "reference/polygon.mdx#ba1ba0a003": {
            ref: "#3320",
            reason: "verticesDraggable reads as a number, 1 or 0",
            fails: ["after the load: shows"],
        },
        "reference/polygon.mdx#590fa9e175": {
            ref: "#2982",
            reason: "hide is unsupported on a polygon: an error box, and it is still drawn",
            fails: [
                'after the load: unexpected error cells-unsupported-attribute at "<polygon ',
                'after step 1 (drag): unexpected error cells-unsupported-attribute at "<polygon ',
                'after step 2 (drag): unexpected error cells-unsupported-attribute at "<polygon ',
                "after step 3 (setBoolean): shows",
                'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<polygon ',
            ],
        },
        "reference/polygon.mdx#ef266b7977": {
            ref: "#2983",
            reason: "the style descriptions are unknown properties",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$poly1.styleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$poly1.styleDescriptionWithNoun"',
                'after the load: unexpected error cells-unknown-prop at "$poly1.fillStyleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$poly1.borderStyleDescription"',
            ],
        },
        "reference/polyline.mdx#1e65e574bc": {
            ref: "#3447",
            reason: "vertices gives one coordinate, not points",
            fails: ["after the load: shows"],
        },
        "reference/polyline.mdx#70429bfa70": {
            ref: "#3320",
            reason: "draggable reads as a number, 1 or 0",
            fails: ["after the load: shows"],
        },
        "reference/polyline.mdx#19b4a864c2": {
            ref: "#3320",
            reason: "verticesDraggable reads as a number, 1 or 0",
            fails: ["after the load: shows"],
        },
        "reference/polyline.mdx#db224aa31c": {
            ref: "#2982",
            reason: "hide is unsupported on a polyline: an error box, and it is still drawn",
            fails: [
                'after the load: unexpected error cells-unsupported-attribute at "<polyline ',
                'after step 1 (drag): unexpected error cells-unsupported-attribute at "<polyline ',
                'after step 2 (drag): unexpected error cells-unsupported-attribute at "<polyline ',
                "after step 3 (setBoolean): shows",
                'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<polyline ',
            ],
        },
        "reference/polyline.mdx#2fc4cff209": {
            ref: "#2983",
            reason: "the style descriptions are unknown properties",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$poly1.styleDescription"',
                'after the load: unexpected error cells-unknown-prop at "$poly1.styleDescriptionWithNoun"',
            ],
        },
        "reference/rectangle.mdx#338f2d3f5d": {
            ref: "#3616",
            reason: "filled is an unsupported attribute on a rectangle",
            fails: [
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle name=\\"r1\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle name=\\"r2\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle name=\\"r3\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle name=\\"r4\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle name=\\"r5\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle name=\\"r6\\"',
            ],
        },
        "reference/rectangle.mdx#c2670b8bb9": {
            ref: "#3447",
            reason: "vertices gives one coordinate, not points, so a vertex in the graph is a number",
            fails: ["after the load: shows", "after step 1 (drag): shows"],
        },
        "reference/rectangle.mdx#9e0ef8ae72": {
            ref: "#3616",
            reason: "filled is an unsupported attribute on a rectangle",
            fails: [
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle name=\\"rect\\"',
                'after step 1 (drag): unexpected error cells-unsupported-attribute at "<rectangle name=\\"rect\\"',
            ],
        },
        "reference/rectangle.mdx#0e61f66664": {
            ref: "#3447",
            reason: "vertices gives one coordinate, not points",
            fails: ["after the load: shows", "after step 1 (drag): shows"],
        },
        "reference/rectangle.mdx#c6109712a5": {
            ref: "#3447",
            reason: "vertices gives one coordinate, not points",
            fails: ["after the load: shows", "after step 2 (drag): shows"],
        },
        "reference/rectangle.mdx#2c7544d221": {
            ref: "#4063",
            reason: "rigid and preserveSimilarity are unsupported on a rectangle: a corner drag resizes it",
            fails: [
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle name=\\"r\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle name=\\"s\\"',
                "after step 1 (drag): renders r: vertices",
                'after step 1 (drag): unexpected error cells-unsupported-attribute at "<rectangle name=\\"r\\"',
                'after step 1 (drag): unexpected error cells-unsupported-attribute at "<rectangle name=\\"s\\"',
                "after step 2 (drag): renders s: vertices",
                'after step 2 (drag): unexpected error cells-unsupported-attribute at "<rectangle name=\\"r\\"',
                'after step 2 (drag): unexpected error cells-unsupported-attribute at "<rectangle name=\\"s\\"',
            ],
        },
        "reference/rectangle.mdx#de7993d3c0": {
            ref: "#2982, #3616",
            reason: "hide and filled are unsupported on a rectangle: error boxes, and it is still drawn",
            fails: [
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle ',
                'after step 1 (drag): unexpected error cells-unsupported-attribute at "<rectangle ',
                'after step 2 (drag): unexpected error cells-unsupported-attribute at "<rectangle ',
                "after step 3 (setBoolean): shows",
                'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<rectangle ',
            ],
        },
        "reference/rectangle.mdx#ba75c28178": {
            ref: "#3447, #3320",
            reason: "vertices gives one coordinate, and verticesDraggable reads as 1",
            fails: ["after the load: shows"],
        },
        "reference/updateValue.mdx#8c76c370c4": {
            ref: "#2983, #2982",
            reason: "no styleNumber prop on a circle, and disabled is unsupported on an updateValue",
            fails: [
                "after the load: $circ.styleNumber is",
                "after the load: $uv.disabled is",
                "after the load: unexpected error cells-unsupported-attribute",
                "after the load: unexpected error cells-unknown-prop",
                "after step 1 (click): $circ.styleNumber is",
                "after step 1 (click): $uv.disabled is",
                "after step 1 (click): unexpected error cells-unsupported-attribute",
                "after step 1 (click): unexpected warning doenet-w0223",
                "after step 1 (click): unexpected error cells-unknown-prop",
            ],
        },
        "reference/updateValue.mdx#366c5148eb": {
            ref: "#3461",
            reason: "the emptied list saves as a blank, and reloads as one blank item: the round trip changes it",
            fails: ["after a save and reload:"],
        },
        "reference/updateValue.mdx#ce515f2b92": {
            ref: "#2982",
            reason: "disabled is unsupported on an updateValue",
            fails: [
                "after the load: $uv.disabled is",
                "after the load: unexpected error cells-unsupported-attribute",
                "after step 1 (click): $uv.disabled is",
                "after step 1 (click): unexpected error cells-unsupported-attribute",
            ],
        },
        "reference/updateValue.mdx#b51a504d8d": {
            ref: "#2982, #3592",
            reason: "disabled is unsupported (an error box), and newValue isn't read as a text: the text is emptied",
            fails: [
                "after the load: shows",
                "after the load: unexpected error cells-unsupported-attribute",
                "after step 1 (click): shows",
                "after step 1 (click): unexpected error cells-unsupported-attribute",
            ],
        },
        "reference/updateValue.mdx#60dbc1e541": {
            ref: "#4102",
            reason: "a line's equation has no value, and the updateValue warns that it can never take a change",
            fails: [
                "after the load: $line1.equation is",
                "after the load: unexpected warning doenet-w0223",
                "after step 1 (click): $line1.equation is",
                "after step 1 (click): unexpected warning doenet-w0223",
            ],
        },
        "reference/updateValue.mdx#d33d7d64f7": {
            ref: "#2983",
            reason: "no styleNumber prop: the circle stays red",
            fails: [
                "after the load: $circ.styleNumber is",
                "after the load: unexpected error cells-unknown-prop",
                "after step 1 (typeMath): $circ.styleNumber is",
                "after step 1 (typeMath): unexpected error cells-unknown-prop",
                "after step 2 (submit): renders circ: style.lineColor",
                "after step 2 (submit): $circ.styleNumber is",
                "after step 2 (submit): unexpected error cells-unknown-prop",
            ],
        },
        "reference/updateValue.mdx#92ccc1fb8c": {
            ref: "#2983, #3854",
            reason: "no styleNumber prop; the point does move, but the click adds a warning (w0223) at movePoint",
            fails: [
                "after the load: $p.styleNumber is",
                "after the load: unexpected error cells-unknown-prop",
                "after step 1 (click): $p.styleNumber is",
                "after step 1 (click): unexpected warning doenet-w0223",
                "after step 1 (click): unexpected error cells-unknown-prop",
            ],
        },
        "reference/updateValue.mdx#dbd10c0782": {
            ref: "#2983, #3293",
            reason: "no styleNumber prop, and a label's anchor is unsupported",
            fails: [
                "after the load: $p.styleNumber is",
                "after the load: unexpected error cells-unknown-prop",
                "after the load: unexpected error cells-unsupported-attribute",
                "after step 1 (click): $p.styleNumber is",
                "after step 1 (click): unexpected error cells-unknown-prop",
                "after step 1 (click): unexpected error cells-unsupported-attribute",
            ],
        },
        "reference/callAction.mdx#f029555b25": {
            ref: "#3013",
            reason: "addChildren is refused (cells-action-unsupported): a click adds nothing",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                "after step 1 (click): shows",
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                "after step 2 (click): shows",
                'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
            ],
        },
        "reference/callAction.mdx#dce16ae7ca": {
            ref: "#3013",
            reason: "addChildren and deleteChildren are refused (cells-action-unsupported)",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"delete\\"',
                "after step 1 (click): shows",
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"delete\\"',
                "after step 2 (click): shows",
                'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"delete\\"',
                "after step 3 (click): shows",
                'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"delete\\"',
            ],
        },
        "reference/callAction.mdx#c7dfc52ec1": {
            ref: "#3011",
            reason: "resample is refused (cells-action-unsupported): the numbers stay",
            fails: [
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"again\\"',
                "after step 1 (click): p shows",
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"again\\"',
            ],
        },
        "reference/callAction.mdx#a34a4cff1d": {
            ref: "#2984, #4110, #3013",
            reason: "no label property from labelIsName, anchor is an unsupported attribute on a button, and addChildren is refused",
            fails: [
                "after the load: $AddPoint.label is",
                "after the load: $AddPoint.anchor is",
                'after the load: unexpected error cells-unsupported-attribute at "<callAction name=\\"AddPoint\\"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"AddPoint\\"',
                "after step 1 (click): shows",
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction name=\\"AddPoint\\"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"AddPoint\\"',
            ],
        },
        "reference/callAction.mdx#e4de4b3763": {
            ref: "#4110, #3013",
            reason: "anchor is an unsupported attribute on a button, and addChildren is refused",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<callAction name=\\"add\\"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
                "after step 1 (click): shows",
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction name=\\"add\\"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\\"add\\"',
            ],
        },
        "reference/callAction.mdx#dae6760c4a": {
            ref: "#3013, #2983",
            reason: "addChildren is refused, and styleDescriptionWithNoun is no property (an error box)",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$p.styleDescriptionWithNoun"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction actionName=\\"addChildren\\"',
                "after step 1 (drag): shows",
                'after step 1 (drag): unexpected error cells-unknown-prop at "$p.styleDescriptionWithNoun"',
                'after step 1 (drag): unexpected warning cells-action-unsupported at "<callAction actionName=\\"addChildren\\"',
                "after step 2 (drag): shows",
                'after step 2 (drag): unexpected error cells-unknown-prop at "$p.styleDescriptionWithNoun"',
                'after step 2 (drag): unexpected warning cells-action-unsupported at "<callAction actionName=\\"addChildren\\"',
                "after step 3 (drag): shows",
                'after step 3 (drag): unexpected error cells-unknown-prop at "$p.styleDescriptionWithNoun"',
                'after step 3 (drag): unexpected warning cells-action-unsupported at "<callAction actionName=\\"addChildren\\"',
                "after step 4 (drag): shows",
                'after step 4 (drag): unexpected error cells-unknown-prop at "$p.styleDescriptionWithNoun"',
                'after step 4 (drag): unexpected warning cells-action-unsupported at "<callAction actionName=\\"addChildren\\"',
            ],
        },
        "reference/callAction.mdx#d9af29b099": {
            ref: "#3013, #2983, #2982",
            reason: "addChildren is refused (the rectangle it adds is no tag: its attributes are unsupported), a circle has no styleNumber property, so changeColor refuses its write, and disabled is an unsupported attribute on an updateValue",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<updateValue \\n  name=\\"changeColor\\"',
                'after the load: unexpected error cells-unknown-prop at "$circ.styleNumber"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction  \\n  triggerWith=\\"$changeColor\\"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$bool\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<rectangle width=\\"4\\"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$ans\\"',
                "after step 1 (click): shows",
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 1 (click): unexpected error cells-unknown-prop at "$circ.styleNumber"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction  \\n  triggerWith=\\"$changeColor\\"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$bool\\"',
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<rectangle width=\\"4\\"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$ans\\"',
                "after step 2 (setBoolean): shows",
                'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 2 (setBoolean): unexpected warning doenet-w0223 at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$circ.styleNumber"',
                'after step 2 (setBoolean): unexpected warning cells-action-unsupported at "<callAction  \\n  triggerWith=\\"$changeColor\\"',
                'after step 2 (setBoolean): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$bool\\"',
                'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<rectangle width=\\"4\\"',
                'after step 2 (setBoolean): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$ans\\"',
                "after step 3 (setBoolean): shows",
                'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 3 (setBoolean): unexpected warning doenet-w0223 at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$circ.styleNumber"',
                'after step 3 (setBoolean): unexpected warning cells-action-unsupported at "<callAction  \\n  triggerWith=\\"$changeColor\\"',
                'after step 3 (setBoolean): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$bool\\"',
                'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<rectangle width=\\"4\\"',
                'after step 3 (setBoolean): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$ans\\"',
                'after step 4 (typeMath): unexpected error cells-unsupported-attribute at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 4 (typeMath): unexpected warning doenet-w0223 at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 4 (typeMath): unexpected error cells-unknown-prop at "$circ.styleNumber"',
                'after step 4 (typeMath): unexpected warning cells-action-unsupported at "<callAction  \\n  triggerWith=\\"$changeColor\\"',
                'after step 4 (typeMath): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$bool\\"',
                'after step 4 (typeMath): unexpected error cells-unsupported-attribute at "<rectangle width=\\"4\\"',
                'after step 4 (typeMath): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$ans\\"',
                "after step 5 (submit): shows",
                'after step 5 (submit): unexpected error cells-unsupported-attribute at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 5 (submit): unexpected warning doenet-w0223 at "<updateValue \\n  name=\\"changeColor\\"',
                'after step 5 (submit): unexpected error cells-unknown-prop at "$circ.styleNumber"',
                'after step 5 (submit): unexpected warning cells-action-unsupported at "<callAction  \\n  triggerWith=\\"$changeColor\\"',
                'after step 5 (submit): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$bool\\"',
                'after step 5 (submit): unexpected error cells-unsupported-attribute at "<rectangle width=\\"4\\"',
                'after step 5 (submit): unexpected warning cells-action-unsupported at "<callAction \\n  triggerWith=\\"$ans\\"',
            ],
        },
        "reference/callAction.mdx#456453a272": {
            ref: "#3013, #2983",
            reason: "addChildren is refused (the circle it adds is no tag: its radius is unsupported), and styleDescriptionWithNoun is no property (an error box)",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$p.styleDescriptionWithNoun"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction \\n  actionName=\\"addChildren\\"',
                'after the load: unexpected error cells-unsupported-attribute at "<circle radius=\\"5\\"',
                "after step 1 (click): shows",
                'after step 1 (click): unexpected error cells-unknown-prop at "$p.styleDescriptionWithNoun"',
                'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction \\n  actionName=\\"addChildren\\"',
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<circle radius=\\"5\\"',
            ],
        },
        "reference/triggerSet.mdx#98bc57658b": {
            ref: "#2982, #3592",
            reason: "disabled is an unsupported attribute on a triggerSet (an error box, no disabled property), and the untyped write to the text empties it",
            fails: [
                "after the load: $go.disabled is",
                'after the load: unexpected error cells-unsupported-attribute at "<triggerSet name=\\"go\\"',
                "after step 1 (click): $animal is",
                "after step 1 (click): $go.disabled is",
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<triggerSet name=\\"go\\"',
            ],
        },
        "reference/triggerSet.mdx#c8f77e57e2": {
            ref: "#2983, #4110, #2982",
            reason: "a circle has no styleNumber property (error boxes), a button has no anchor property, and disabled is an unsupported attribute on a triggerSet",
            fails: [
                "after the load: shows",
                "after the load: $go.anchor is",
                'after the load: unexpected error cells-unsupported-attribute at "<triggerSet \\n    name=\\"go\\"',
                'after the load: unexpected error cells-unknown-prop at "$circ.styleNumber"',
                "after step 1 (click): shows",
                'after step 1 (click): unexpected error cells-unsupported-attribute at "<triggerSet \\n    name=\\"go\\"',
                'after step 1 (click): unexpected error cells-unknown-prop at "$circ.styleNumber"',
            ],
        },
        "reference/triggerSet.mdx#8ca10dafb1": {
            ref: "#4102, #2983",
            reason: "a line's equation has no value and can never take a change, and a circle has no styleNumber property",
            fails: [
                "after the load: $line1.equation is",
                'after the load: unexpected warning doenet-w0223 at "<updateValue \\n    target=\\"$line1.equation\\"',
                'after the load: unexpected error cells-unknown-prop at "$circ.styleNumber"',
                'after step 1 (typeMath): unexpected warning doenet-w0223 at "<updateValue \\n    target=\\"$line1.equation\\"',
                'after step 1 (typeMath): unexpected error cells-unknown-prop at "$circ.styleNumber"',
                "after step 2 (submit): $line1.equation is",
                "after step 2 (submit): $circ.styleNumber is",
                'after step 2 (submit): unexpected warning doenet-w0223 at "<updateValue \\n    target=\\"$line1.equation\\"',
                'after step 2 (submit): unexpected error cells-unknown-prop at "$circ.styleNumber"',
            ],
        },
        "reference/triggerSet.mdx#fd2c036658": {
            ref: "#2983, #4110, #2982",
            reason: "a circle has no styleNumber property: error boxes at the disabled condition and the write; anchor and disabled are unsupported attributes on a triggerSet",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<triggerSet \\n    anchor=\\"(-5,5)\\"',
                'after the load: unexpected error cells-unknown-prop at "$circ.styleNumber"',
                "after step 1 (setBoolean): shows",
                'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet \\n    anchor=\\"(-5,5)\\"',
                'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$circ.styleNumber"',
                "after step 2 (setBoolean): shows",
                'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<triggerSet \\n    anchor=\\"(-5,5)\\"',
                'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$circ.styleNumber"',
            ],
        },
        "reference/triggerSet.mdx#ce15d44aab": {
            ref: "#2983, #4110, #2982",
            reason: "a circle has no styleNumber property, a button has no anchor property, and disabled is an unsupported attribute on a triggerSet: error boxes",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<triggerSet \\n    name=\\"trigger\\"',
                'after the load: unexpected error cells-unknown-prop at "$circ.styleNumber"',
                'after the load: unexpected error cells-unknown-prop at "$trigger.anchor"',
            ],
        },
        "reference/triggerSet.mdx#46aa0b040a": {
            ref: "#2984, #2982",
            reason: "no label property from labelIsName, and disabled is an unsupported attribute on a triggerSet",
            fails: [
                "after the load: $changeStuff.label is",
                'after the load: unexpected error cells-unsupported-attribute at "<triggerSet \\n  name=\\"changeStuff\\"',
            ],
        },
        "reference/animateFromSequence.mdx#ed1719db10": {
            ref: "#4104",
            reason: "animationMode written as one reference is an error at load (e0090), where ATTRIBUTES-1.2 reads it as that reference",
            fails: [
                "after the load: $anim.animationMode is",
                'after the load: unexpected error doenet-e0090 at "animationMode=\\"$userMode.text\\""',
                "after step 1 (typeText): $anim.animationMode is",
                'after step 1 (typeText): unexpected error doenet-e0090 at "animationMode=\\"$userMode.text\\""',
            ],
        },
        "reference/animateFromSequence.mdx#db4175b18d": {
            ref: "#4103",
            reason: "animationMode is no property: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$counting.animationMode"',
            ],
        },
        "reference/animateFromSequence.mdx#9aa074270e": {
            ref: "#4103",
            reason: "currentAnimationDirection is no property: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unknown-prop at "$countingAnimation.currentAnimationDirection"',
            ],
        },
        "reference/updateValue.mdx#21a22ebcd7": {
            ref: "#3941",
            reason: "a warning (w0223) that the target can't take the value, not the info",
            fails: [
                'after step 3 (click): no info at "<updateValue name=\\"uv\\"',
                'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\\"uv\\"',
            ],
        },
        "reference/updateValue.mdx#b93a82a703": {
            ref: "#4120",
            reason: "a warning at load (w0203), not an error: the updateValue is a button",
            fails: [
                "after the load: shows",
                'after the load: no error at "<updateValue name=\\"uv\\"',
                'after the load: unexpected warning doenet-w0203 at "<updateValue name=\\"uv\\"',
            ],
        },
        "reference/updateValue.mdx#09a5dd05d3": {
            ref: "#4100",
            reason: "the math item doesn't change, and the text item is emptied",
            fails: [
                "after step 1 (click): p shows",
                "after step 2 (click): p shows",
            ],
        },
        "reference/styleDefinition.mdx#3b9dfe50b3": {
            ref: "#2983",
            reason: "styleDescriptionWithNoun is no property: the references in the paragraph are errors",
            fails: [
                'unexpected error cells-unknown-prop at "$redCircle.styleDescriptionWithNoun"',
                'unexpected error cells-unknown-prop at "$thickRedLine.styleDescriptionWithNoun"',
            ],
        },
        "reference/sort.mdx#ae40cf201b": {
            ref: "#4186",
            reason: "sortByComponent from an input is an error (cells-banned): an error box in place of the sort",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-banned at "<sort sortByComponent',
                "after step 1 (typeMath): shows",
                'after step 1 (typeMath): unexpected error cells-banned at "<sort sortByComponent',
                "after step 2 (typeMath): shows",
                'after step 2 (typeMath): unexpected error cells-banned at "<sort sortByComponent',
            ],
        },
        "reference/sort.mdx#5d9d0b1fa9": {
            ref: "#4175",
            reason: "an info cells-request-meets-no-inverse with no place, for each coordinate of each point, at load",
            fails: [
                'after the load: unexpected info cells-request-meets-no-inverse at ""',
            ],
        },
        "reference/sort.mdx#e0819611d4": {
            ref: "#4175",
            reason: "an info cells-request-meets-no-inverse with no place, for each coordinate of each point, at load",
            fails: [
                'after the load: unexpected info cells-request-meets-no-inverse at ""',
            ],
        },
        "reference/indexOf.mdx#8ae99be990": {
            ref: "#3984",
            reason: "a list target is an arity error: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-arity-mismatch at "<indexOf type=\\"text\\" target=\\"$wanted\\"',
            ],
        },
        "reference/indexOf.mdx#a4d5b762d5": {
            ref: "#4187",
            reason: "an indexOf between index brackets is a bad index (cells-bad-index): error boxes",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-bad-index at "$masses[',
                'after the load: unexpected error cells-bad-index at "$sites[',
            ],
        },
        "reference/indexOf.mdx#e8cb098875": {
            ref: "#3984",
            reason: "a target written with a space is one target: New York is found at 2",
            fails: ["after the load: shows"],
        },
        "reference/searchSorted.mdx#aa9a97cdf9": {
            ref: "#4179",
            reason: "no warning when the values out of order come from a referenced list",
            fails: [
                'after the load: no warning at "<searchSorted target=\\"80\\">$scores</searchSorted>"',
            ],
        },
        "reference/searchSorted.mdx#90fdc2f97d": {
            ref: "#3005",
            reason: 'one target only: target="New York" gives one place',
            fails: ["after the load: shows"],
        },
        "reference/shuffle.mdx#bbc1893b97": {
            ref: "#4183",
            reason: "a shuffle of referenced items draws the same order in variants 1 and 2",
            fails: ["after step 1 (load): shows"],
        },
        "reference/shuffle.mdx#3894d6c470": {
            ref: "#4183",
            reason: "a shuffle of referenced items draws the same order in variants 1 and 2",
            fails: ["after step 1 (load): shows"],
        },
        "reference/shuffle.mdx#2c52296f2f": {
            ref: "#4176",
            reason: "a <group> among the items is an error, cells-no-default-prop: an error box",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-no-default-prop at "<shuffle>',
            ],
        },
        "reference/tally.mdx#1f390ae0f2": {
            ref: "#3913",
            reason: "$t.categories shows only its first category, apple",
            fails: ["after the load: shows"],
        },
        "reference/tally.mdx#881d087229": {
            ref: "#3005, #3011",
            reason: "a searchSorted of 60 targets is an arity error (#3005), so the counts are 0; resample is refused (#3011)",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-arity-mismatch at "<searchSorted name=\\"which\\"',
                'after the load: unexpected warning cells-action-unsupported at "<callAction actionName=\\"resample\\"',
            ],
        },
        "reference/tally.mdx#7ab8f6d758": {
            ref: "#4180",
            reason: "no info that values matched none of the declared categories",
            fails: [
                'after the load: no info at "<tally categories=\\"1 2\\">$scores</tally>"',
            ],
        },
        "reference/tally.mdx#0b7e76c0cc": {
            ref: "#4180",
            reason: "2x and 2*x are two categories as maths, and the categories show only the first",
            fails: ["after the load: shows"],
        },
        "reference/tally.mdx#ca714701f7": {
            ref: "#3913, #2960",
            reason: "$t.categories shows only its first category (#3913); size is unsupported on <chart> (#2960)",
            fails: [
                "after the load: shows",
                'after the load: unexpected error cells-unsupported-attribute at "<chart type=\\"bar\\"',
            ],
        },
        "reference/standardDeviation.mdx#87b3af3126": {
            ref: "#4233",
            reason: "the standard deviation shows every digit, 1.9235384061671346, not the default rounding",
            fails: ["after the load: shows"],
        },
        "reference/standardDeviation.mdx#1d8c23237c": {
            ref: "#4233",
            reason: "the population standard deviation shows every digit, 1.7204650534085253, not the default rounding",
            fails: ["after the load: shows"],
        },
        "reference/cumulativeSum.mdx#ca1f24cc4d": {
            ref: "#3645",
            reason: "displayDigits isn't passed to the totals, which show every digit (1.3611111111111112)",
            fails: ["after the load: shows"],
        },
    },
};
