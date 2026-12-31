/**
 * Reference cycles decided at load, from the DoenetML alone (DIAGNOSTICS-2.5, NAMES-1.7,
 * DIAGNOSTICS-1.1). A reference whose value depends, through what is written, on the
 * reference itself is a circular dependency: the reference is an error
 * (`doenet-e0005`) at where it is written, and the rest of the document
 * renders (DIAGNOSTICS-2.5). The cycle is found from the references the resolver
 * resolved, over everything written, so over every case of a
 * `<conditionalContent>`, every option of a `<select>` and every template of
 * a `<repeat>`, whether shown now or not: the same errors whatever the
 * reader does and whatever the variant (Doenet/DoenetML#2439, #2463, #2473).
 *
 * The graph has an edge from a component to each component its value is read
 * from:
 *
 * - a reference (`$x`, `$m[2]`, `$t.value`, `<math extend="$x"/>`,
 *   `<math copy="$x"/>`, `<math copyWithState="$x"/>`) to what it names, when
 *   it reads what is written there:
 *   - the component as a whole;
 *   - an index into a `<math>`, or a type built on one, such as a
 *     `<matrix>` (`$m[2]`), or a reference written as one (`<math
 *     name="m2" extend="$m">`), which reads the whole value;
 *   - an index into a `<mathList>`, a `<numberList>`, a `<textList>` or a
 *     `<booleanList>`: written as a number,
 *     to the children that may give that entry and those before it whose
 *     count of entries may vary, which decide where it is
 *     (`entryReadEdges`, NAMES-1.7), so an entry may read an earlier entry of its
 *     own list; otherwise (`$l[$i]`, or into a list written with `extend`
 *     or `copy`, or, in one with a child that
 *     may be a list, an entry not surely a piece of text, which reads every
 *     child when it runs) to the whole list, but for an index into a
 *     `<textList>` or a `<booleanList>` not written as one number and not
 *     itself a child of the list (`$t[$n]` in a `<text>`), which reads one
 *     entry when it runs, so is no edge;
 *   - a property that the tag named makes from what is written in it
 *     (`PROPERTIES_READ`: the `value` of a `<number>`, the `text` of a `<p>`),
 *     or, for an input, from the attribute it starts from (`INPUTS`: the
 *     `value` of a `<mathInput>`, from its `prefill`);
 *   - of an `<answer>`, its responses
 *     (`ANSWER_PROPERTIES_READ`), which are made from its awards and inputs
 *     (`<when>$a.currentResponse=5</when>` in an award of `a`);
 *   - an index into a composite or a list of values made from its
 *     attributes (`MADE_FROM_ATTRIBUTES`: `$s[1]`, of a `<sequence>`, a
 *     `<select>`, a `<repeat>`, …), which reads those attributes (below),
 *     and, for an index written as a number, what is written in it too
 *     (`$r[1]` in the template of `<repeat name="r">`, which its first
 *     iteration holds), or, with a name after it (`$r[1].m`), what the name
 *     names in what is written in it. An index that is not a number names
 *     one of what it makes decided only when it runs (`$r[$i-1].m` in the
 *     template reads the iteration before), so reads only the attributes;
 *   - a `<collect>` made a list of values (`collectIsListFormAsWritten`), as
 *     a whole or by an index, which reads the values of what it collects
 *     from (below);
 *
 *   unless the index was taken through what a reference makes (`$h[1]` in
 *   `<group extend="$g" name="h">`, which names one of what the copy makes
 *   only when the document runs). Any other property (`$P.x`, `$x.hide`) may
 *   read nothing of what is written in `x`, and an index into a `<text>`, a
 *   `<number>` or a `<boolean>` names nothing (`doenet-w0100`), so none of
 *   these is an edge, but for a reference written as a tag that names the
 *   tag itself, whatever its path (`<group name="g" extend="$g.x"/>`);
 * - apart from values, the copies a copy makes as it is made
 *   (`madeCopyNode`, one for each reference or tag written with `extend`,
 *   `copy` or `copyWithState` that makes one, `madeCopyOf`):
 *   - a copy of what is written in a tag: a whole reference to, or an
 *     `extend` or `copy` of, a tag whose content is its children (a `<p
 *     name="q">`, a `<graph>`, a `<caption>`) or a composite (a `<group>`,
 *     a `<repeat>`, a `<select>`, …), and a `copy` or `copyWithState` of
 *     any tag, which pastes what is written in it (`<text copy="$t"/>`),
 *     to the copy of that tag (`copiedNode`), and that to the copy each
 *     reference or tag written in it makes in turn, and, for a tag that is
 *     itself a reference, to the copy that one makes (`<p name="w2"
 *     extend="$w"/>`);
 *   - a copy of what a `<collect>` collects, as an `extend` of it makes
 *     (`collectedCopies`), also through what a copy or another `<collect>`
 *     in what it collects from makes (`collectedBy`), and of what an index
 *     into what a `<repeat>` or a `<collect>`, or an extend of one, makes
 *     copies (`$r[1]`, `$r[1].w`, `itemsCopied`);
 *   - for a whole `$` reference to a `<sort>`, a `<shuffle>` or a
 *     `<collect>` that is a composite, where a value is read (a `<label>`,
 *     a `<text>`), a copy of each item it makes but a graphical one, which
 *     is read as its value, label and all left out (VALUES-1.1,
 *     `copiesOfItems`); none of a `<sort>` or `<shuffle>` made a list of
 *     values (`decideListForms`), which holds values, or of one in error
 *     (`doenet-e0076`, `doenet-e0080`), and none for an `extend` of a
 *     `<module>`, or of an extend of one, setting one of its module
 *     attributes (`doenet-e0060`), which makes nothing (`makesNothing`,
 *     review 6 and the read-only pass after it);
 *   - a copy of a graphical component, label and all: a tag written with
 *     `extend`, `copy` or `copyWithState` of one (`<point name="b"
 *     extend="$a"/>`), wherever it is written, or a whole reference to one
 *     written as content (in a `<p>`, a `<span>`, an `<em>`) or anywhere
 *     else the value-reference pass leaves it a copy (`copiesTargetsLabel`),
 *     to the copies made in its `<label>`, and in those of what it extends.
 *     Where a value is read (a `<label>`, a `<text>`, an `<m>`, a `<math>`,
 *     through a `<group>`), one with a math or text value is read as that
 *     value, not copied (VALUES-2.2, Doenet/DoenetML#2643 item 1), so
 *     `<label>$b</label>` in `a` reads b's value, as `<label>$P</label>` in
 *     `P` reads P's (#1384).
 *
 *   So `$q` in the label of a point in `q`, or in a `<text>` there, holds
 *   itself (Doenet/DoenetML#2669 item 5), as does `<p name="q">` holding
 *   `b` with `$q` in a's label, and `$b` in a `<p>` in a's label. No value
 *   reaches these nodes, as what reads the value of a copy reads no label
 *   in it: `$t` in a's label is no cycle with `<text name="t">$q</text>`,
 *   or with `<em name="q">` holding `b` or `$a` (review). Each is a start of
 *   the search, and the `_copy` making it is reported;
 * - a reference to the `hidden` of a component (`$n.hidden`), to the
 *   components in its `hide` and in the `hide` of each component it is
 *   written in, as whether it is hidden reads whether they are
 *   (Doenet/DoenetML#2643 item 10), and likewise a reference to its
 *   `fixed` or `fixLocation`, to the components in that attribute of it
 *   and of each component it is written in (Doenet/DoenetML#2654 item 2);
 * - a reference to the components in its index (`$i` in `$l[$i]`), which it
 *   reads to know what it names;
 * - a reference to a name the branches of a `<conditionalContent>` or a
 *   one-pick `<select>` declare (`$x`, `$cc.x`, CHOICES-1.5), which the resolver
 *   leaves for the container to resolve, to what the name names in each
 *   branch (`branchReads`, from the type check), read as above, as any of
 *   them may be shown, and to what decides which is shown (the `condition`
 *   of each case reading `$cc.x` is a cycle);
 * - a composite (`<conditionalContent>`, `<group>`, `<repeat>`, …), a
 *   `<case>` or an `<option>`, or a reference written as a composite that
 *   holds what is written in it too (`<group extend="$s">`, a `<module
 *   extend>`, or any composite written with `copy` or `copyWithState`; an
 *   `extend` of a `<repeat>` or another composite that makes its content
 *   makes nothing of what is written in it, `doenet-e0057`), to each
 *   child but a `<setup>`, as what it holds is made from them. A `<setup>`
 *   makes nothing, so it has no edges, though what is in it is checked;
 * - a composite or a list of values made from its attributes
 *   (`MADE_FROM_ATTRIBUTES`), to the components in its attributes, but those
 *   that only display or style it (`ATTRIBUTES_NOT_READ`), and in the
 *   `condition` of each `<case>` of a `<conditionalContent>` and the
 *   `selectWeight` of each `<option>` of a `<select>`. Not any composite: a
 *   `<collect>`'s `from` names what it collects from, which may hold it, but
 *   for a `<collect>` made a list of values, which reads them all;
 * - a tag whose value is made from its children (`VALUE_FROM_CHILDREN`: a
 *   `<math>`, a `<text>`, a `<label>`, an `<em>`, …, which takes children, so
 *   not an `<evaluate>`), a tag whose content is its children
 *   (`CONTENT_FROM_CHILDREN`: a `<p>`, a `<section>`, a `<div>`, a `<li>`,
 *   a `<caption>`, a `<table>`, a `<cell>`, a `<hint>`, …, a copy of which
 *   copies them, so that a reference to it in it holds itself), or a
 *   reference written as one, to each child;
 * - an input, to the components in the attributes its value starts from
 *   (`INPUTS`: `prefill`, `bindValueTo`, …), but not to its children;
 * - a tag that is neither a composite nor an input, to the components in
 *   the attributes it is made from (`ATTRIBUTES_READ`: the `simplify` of a
 *   `<math>`, the `input` of an `<evaluate>`, so `$$f($n)` in `n`), and
 *   through what each attribute is made as;
 * - an `<award>` or a `<considerAsResponses>`, to each child;
 * - a reference to the number of a sectioning component
 *   (`NUMBER_PROPERTIES`: `$s.sectionNumber`, `$s.title`, …), to the
 *   expansion of each composite before it that its numbering waits for
 *   (`compositesNumberingWaitsFor`, #2614 item 2). The expansion of a
 *   composite (`expansionEdges`) is to what its count is made from
 *   (`countEdges`: what it is made from but what only chooses a case, the
 *   `condition` of a `<conditionalContent>` or a `<case>` and the
 *   `selectWeight` of an `<option>`, DIAGNOSTICS-2.5), to the index
 *   of a reference and the expansion of what it is of (and, for an item of
 *   a repeat or a select, `$r[1]`, of the composites written in the item,
 *   though not to its values), to the expansion of
 *   each composite in it the numbering would wait for, and, for a
 *   `<collect>`, to the expansion of what it collects from; not to the
 *   values of what it holds, which the number does not read (`$s.title` in
 *   a section a `<repeat>` before `s` makes is valid).
 *
 * A component that takes a `<label>` as its label (a `<point>`, an input)
 * has no edge to its label, and its label may read it (`<point
 * name="P"><label>$P</label></point>` means P's value, #1384), but for a
 * copy of the component in it as content (above). A label that is content
 * (`<label><label>$l</label></label>`, `<m>`) is followed.
 *
 * Each table here lists what was found, tag by tag, to be a circular
 * dependency when the document ran before the cycle was decided at load: a
 * property or attribute not listed is not an edge, and a cycle through it is
 * still reported when it is reached: at load, by the run-time backstop, which
 * builds the document again with one node on it as `doenet-e0005` (DIAGNOSTICS-2.5,
 * `loadCycleBlame.ts`), and after load, by stopping the document.
 *
 * Every reference in a strongly connected part of that graph with an edge
 * (a cycle) is made an `_error`, which breaks every cycle, as each cycle
 * holds a reference. A reference the type check already made an error
 * (`typeChangeAtLoad`, such as a tag extending the `<conditionalContent>`
 * holding it) has no edges, as it reads nothing.
 *
 * A cycle through a property or an attribute not listed (`$n.hide` in
 * `<number name="n">`), through the coordinates of points, lines and
 * polygons (`<polygon name="p" vertices="(1,2) (3,4) $p.vertex1"/>`, a
 * point constrained to a line through it), which are read coordinate by
 * coordinate, so that points reading each other's other coordinate are
 * valid (`<point name="P1">($P2.y, 2)</point><point name="P2">($P1.y,
 * 1)</point>`) and are not decided by a graph of whole components, an index into a composite in what it makes that is
 * not written as a number (`$r[$n]`), or both the `prefill` of a
 * `<mathInput>` (or a few other attributes an input starts from) and an
 * index into a `<mathList>` or a `<numberList>` whose entry the list does
 * not say (`INPUTS_READING_ONE_ENTRY`) is not found here; it is still
 * reported when it is reached, as above (Doenet/DoenetML#2515).
 *
 * The edges from a reference to a section's number are a prediction of what
 * the run time waits for. DIAGNOSTICS-2.5 makes it an optimization: a cycle it misses is
 * caught by the backstop, so it should err toward a missing edge rather than
 * an extra one, which is a false `doenet-e0005`. A cycle through what a
 * composite counts (`<repeatForSequence to="$s.sectionNumber">`) runs away
 * without throwing, so only the edge stops it; a cycle through what chooses
 * a case can only flip it, so it has no edge, and the run time settles,
 * reports a loop at the composite, or throws and the backstop catches it
 * (DIAGNOSTICS-2.5). A generated test checks it against the run time
 * (`T/diagnostics/sectionNumberingDifferential.test.ts`, with
 * `setSectionNumberEdges`).
 */
import type { ComponentInfoObjects } from "../componentInfoObjects";
import type { SerializedComponent } from "./types";
import type { BranchRead } from "./typeChangeAtLoad";
import { codedDiagnostic } from "../diagnostics";
import { errorComponentState } from "./errors";
import type { DiagnosticRecord } from "@doenet/utils";
import { collectIsListFormAsWritten, decideListForms } from "./listForms";
import {
    declaredModuleAttributeNames,
    moduleAttributesWritten,
} from "../moduleAttributeNames";
import { serializedAttributeComponent } from "../literalAttribute";
import { propertyTypeReader } from "./propertyTypesAtLoad";
import { documentReferents } from "./valueReferences";
import { getSelfReferentialFallbackPropName } from "../copy";
import { writtenComponentType } from "../listTypes";
import {
    planReferentAdapterReference,
    planValueReference,
    staticValueReferenceTarget,
} from "../valueReference";
import {
    compositesExpandedIn,
    compositesNumberingWaitsFor,
    compositesWaitedForIn,
    NUMBER_PROPERTIES,
} from "./sectionNumberingAtLoad";
import {
    listSplittingFromAttribute,
    splitListEntries,
} from "../../components/commonsugar/lists";
import { calculateSequenceParameters } from "../sequence";

/**
 * The lists of values whose entries an index written as a number reads one
 * by one (`entryReadEdges`, NAMES-1.7), and whose children's counts the load reads
 * (`knownEntryCount`).
 */
const VALUE_LISTS = ["mathList", "numberList", "textList", "booleanList"];

/** Whether a reference to a section's number has its edges (`setSectionNumberEdges`). */
let sectionNumberEdgesOn = true;

/**
 * Turn on or off the edges from a reference to a section's number to what
 * its numbering waits for, returning what it was. For tests only: the
 * generated differential test runs a document with them off, so the run
 * time alone decides whether it is a cycle (DIAGNOSTICS-2.5).
 */
export function setSectionNumberEdges(on: boolean): boolean {
    const was = sectionNumberEdgesOn;
    sectionNumberEdgesOn = on;
    return was;
}

/**
 * Tags whose value is made from their children, and the tags that inherit
 * from them: those `getSelfReferentialFallbackPropName` lists as the tags
 * whose own reference inside them reads their value, and the inline
 * containers.
 */
const VALUE_FROM_CHILDREN = [
    "label",
    "text",
    "math",
    "m",
    "md",
    "boolean",
    "number",
    "mathList",
    "numberList",
    "textList",
    "booleanList",
    // `<em>`, `<q>` and the other inline containers, whose text is their
    // children's, which a `<text>` holding them reads
    "_inlineRenderInlineChildren",
    // what an attribute of a `<selectFromSequence>`, a `<slider>`, … holds,
    // whose value is what is written in it
    "_componentWithSelectableType",
    "_componentListWithSelectableType",
];

/**
 * Tags whose content is their children, though their value is not made from
 * them: a copy of one copies its children, so a reference to one written in
 * it holds itself (`<p name="q">a $q</p>`), wherever in it the reference is.
 */
const CONTENT_FROM_CHILDREN = [
    "p",
    "div",
    "span",
    "li",
    "ol",
    "blockQuote",
    "pre",
    "footnote",
    "_sectioningComponent",
    // `<title>`, `<shortDescription>`
    "_textOrInline",
    // The containers below hung the worker before they were listed, when
    // the reference to one ran through a label a copy copies (`<caption
    // name="ca"><span>$b</span></caption>` with `<label>$ca</label>` in a
    // point that `b` extends): the copies ran away without throwing, so
    // nothing reported them (Doenet/DoenetML#2654 item 1). A `<solution>`
    // can't be held in a label, but a reference to one in it holds itself
    // the same way. So is a `<graph>`, whose copy copies what is in it;
    // cycles through one were caught only when the document ran. It was
    // first left out because this list also said where an `extend` holds
    // its target's label (`writtenAsContent`), which gave a false
    // `doenet-e0005` to an `extend` of a point in a graph; now only what
    // holds the `extend` does (`copiesTargetsLabel`).
    "caption",
    "figure",
    "table",
    "tabular",
    "row",
    "column",
    "cell",
    "cellBlock",
    "spreadsheet",
    "chart",
    "graph",
    "sideBySide",
    "sbsGroup",
    "stack",
    "page",
    "cascade",
    "hint",
    "feedback",
    "solution",
    "description",
    "asList",
    "ref",
];

/**
 * The properties a tag makes from what is written in it, by the tag they
 * are of, each found to read it when the document runs. A tag is looked up
 * as the first it inherits from, in this order. Matched without regard to
 * case.
 */
export const PROPERTIES_READ: [string, string[]][] = [
    [
        "integer",
        [
            "value",
            "valuePreRound",
            "text",
            "math",
            "latex",
            "displayDigits",
            "displayDecimals",
            "displaySmallAsZero",
            "padZeros",
            "avoidScientificNotation",
        ],
    ],
    [
        "number",
        [
            "value",
            "text",
            "math",
            "latex",
            "displayDigits",
            "displayDecimals",
            "displaySmallAsZero",
            "padZeros",
            "avoidScientificNotation",
        ],
    ],
    [
        "math",
        [
            "value",
            "number",
            "isNumber",
            "isNumeric",
            "latex",
            "text",
            "numDimensions",
            "vector",
            "list",
            "matrixSize",
            "numRows",
            "numColumns",
            "matrix",
            "unordered",
            "displayDigits",
            "displayDecimals",
            "displaySmallAsZero",
            "padZeros",
            "avoidScientificNotation",
        ],
    ],
    [
        "text",
        [
            "value",
            "text",
            "math",
            "number",
            "numWords",
            "words",
            "numCharacters",
            "characters",
            "numListItems",
            "list",
        ],
    ],
    ["boolean", ["value", "text"]],
    ["label", ["value", "text", "latex", "hasLatex"]],
    ["m", ["latex", "text", "math"]],
    ["md", ["latex", "text"]],
    [
        "mathList",
        [
            // (its `text` and `latex` are its entries', which name nothing
            // after it, LISTS-2.3)
            "numComponents",
            "displayDigits",
            "displayDecimals",
            "displaySmallAsZero",
            "padZeros",
            "avoidScientificNotation",
        ],
    ],
    [
        "numberList",
        [
            "displayDigits",
            "displayDecimals",
            "displaySmallAsZero",
            "padZeros",
            "avoidScientificNotation",
        ],
    ],
    ["textList", ["numComponents"]],
    ["booleanList", ["numComponents"]],
    ["_inlineRenderInlineChildren", ["text"]],
    ["_textOrInline", ["value", "text"]],
    ["p", ["text"]],
    ["li", ["text"]],
    ["footnote", ["text"]],
].map(([tag, properties]) => [
    tag as string,
    (properties as string[]).map((property) => property.toLowerCase()),
]);

/**
 * The inputs, by the tag they are of: the attributes their value starts
 * from or is bound to, and the properties made from it, each found to read
 * those attributes when the document runs. Matched without regard to case.
 */
export const INPUTS: [
    string,
    { attributes: string[]; properties: string[] },
][] = [
    [
        "mathInput",
        {
            attributes: ["prefill", "prefillLatex", "bindValueTo"],
            properties: [
                "value",
                "immediateValue",
                "text",
                "latex",
                "rawRendererValue",
                "numDimensions",
                "vector",
                "list",
                "matrixSize",
                "numRows",
                "numColumns",
                "matrix",
            ],
        },
    ],
    [
        "textInput",
        {
            attributes: ["prefill", "bindValueTo"],
            properties: [
                "value",
                "immediateValue",
                "text",
                "numWords",
                "words",
                "numCharacters",
                "characters",
                "numListItems",
                "list",
            ],
        },
    ],
    [
        "booleanInput",
        {
            attributes: ["prefill", "bindValueTo"],
            properties: ["value", "text"],
        },
    ],
    [
        "matrixInput",
        {
            attributes: ["prefill", "bindValueTo"],
            properties: [
                "value",
                "immediateValue",
                "text",
                "matrix",
                "numRows",
                "numColumns",
            ],
        },
    ],
    [
        "choiceInput",
        {
            attributes: ["preselectChoice", "bindValueTo"],
            properties: ["selectedIndices", "selectedValues"],
        },
    ],
    [
        "slider",
        {
            attributes: ["initialValue", "bindValueTo"],
            properties: ["value"],
        },
    ],
].map(([tag, input]: any) => [
    tag,
    {
        attributes: input.attributes.map((name: string) => name.toLowerCase()),
        properties: input.properties.map((name: string) => name.toLowerCase()),
    },
]);

/**
 * The attributes of an input, by the tag it is of, from which its value
 * starting from (or bound to) an index into a `<mathList>` or a
 * `<numberList>` that holds the input is not a cycle when the document runs:
 * `<mathList name="l">1 $mi</mathList><mathInput name="mi"
 * prefill="$l[1]"/>` is valid, as is the same through a `<math>` that reads
 * the index (`<math name="y">$l[1]</math>`, `prefill="$y"`). An index
 * written as a number reads its entry and what decides where it is
 * (`entryReadEdges`, NAMES-1.7), so a cycle through it and one of these attributes
 * is found here when there is one (`prefill="$l[2]"`, which reads the input
 * itself); one through an index that reads the whole list (`$l[$i]`, or an
 * index into a list `entryReadEdges` gives no edges for) is not, and is
 * still reported when it is reached. Each
 * found when the document runs; read the same way, a `<choiceInput>`'s
 * `bindValueTo`, a `<slider>`'s `initialValue` and a `<textInput>`'s
 * `prefill` are each a cycle, so are found. Lower case.
 */
const INPUTS_READING_ONE_ENTRY: Record<string, string[]> = {
    mathinput: ["prefill", "prefilllatex", "bindvalueto"],
    matrixinput: ["prefill", "bindvalueto"],
    choiceinput: ["preselectchoice"],
};

/**
 * The tags, neither a composite nor an input, made from some of their
 * attributes, by the tag they are of: those attributes, each found to be
 * read when the document runs (`<math name="m" simplify="$m=1">`), and the
 * properties made from them, beyond those of `PROPERTIES_READ`, each found
 * the same way (none yet: those of a shape are read coordinate by
 * coordinate, see the top). A tag is looked up as the first it inherits
 * from, in this order. Any other
 * attribute (`hide`, `displayDigits`, `draggable`, `styleNumber`) is not
 * read to make the value. Matched without regard to case.
 */
export const ATTRIBUTES_READ: [
    string,
    { attributes: string[]; properties: string[] },
][] = [
    [
        // a `<math>` made from its attributes alone
        "evaluate",
        {
            attributes: [
                "function",
                "input",
                "forceSymbolic",
                "forceNumeric",
                "simplify",
                "expand",
                "unordered",
                "createVectors",
                "createIntervals",
                "assumptions",
            ],
            properties: [],
        },
    ],
    [
        "math",
        {
            attributes: [
                "format",
                "simplify",
                "expand",
                "unordered",
                "createVectors",
                "createIntervals",
                "functionSymbols",
                "splitSymbols",
                "parseScientificNotation",
                "assumptions",
            ],
            properties: [],
        },
    ],
    [
        "boolean",
        {
            attributes: [
                "symbolicEquality",
                "expandOnCompare",
                "simplifyOnCompare",
                "unorderedCompare",
                "matchByExactPositions",
                "allowedErrorInNumbers",
                "includeErrorInNumberExponents",
                "allowedErrorIsAbsolute",
                "numSignErrorsMatched",
                "numPeriodicSetMatchesRequired",
                "caseInsensitiveMatch",
                "matchBlanks",
            ],
            properties: [],
        },
    ],
    [
        "mathList",
        {
            attributes: [
                "maxNumber",
                "unordered",
                "functionSymbols",
                "splitSymbols",
                "parseScientificNotation",
            ],
            properties: [],
        },
    ],
    ["numberList", { attributes: ["maxNumber", "unordered"], properties: [] }],
    ["textList", { attributes: ["maxNumber", "unordered"], properties: [] }],
    ["booleanList", { attributes: ["maxNumber", "unordered"], properties: [] }],
].map(([tag, read]: any) => [
    tag,
    {
        attributes: read.attributes.map((name: string) => name.toLowerCase()),
        properties: read.properties.map((name: string) => name.toLowerCase()),
    },
]);

/**
 * The properties of an `<answer>` made from its responses, which are made
 * from what is written in its `<award>`s and inputs, each found to be read
 * when the document runs: `<when>$a.currentResponse=5</when>` in an award of
 * `a` is a cycle, as the answer reads every value written in its awards to
 * find which are responses. Lower case.
 */
const ANSWER_PROPERTIES_READ = [
    "currentresponses",
    "numresponses",
    "justsubmitted",
];

/**
 * The composites, and the lists of values not written as their entries,
 * that are made from their attributes when the document runs, so that an
 * index into one reads them (`$a[1]` in `<sequence name="a" length="$a[1]"/>`
 * is a cycle). Each attribute of each was found to be read, but those in
 * `ATTRIBUTES_NOT_READ`. Not a `<collect>`, whose `from` names what it
 * collects from, not what it reads: one in the group it collects from is
 * valid.
 */
const MADE_FROM_ATTRIBUTES = [
    "conditionalContent",
    "select",
    "repeat",
    "repeatForSequence",
    "shuffle",
    "sort",
    // a `<list>` of objects or content
    "list",
    // and `<selectFromSequence>`
    "sequence",
    "selectPrimeNumbers",
    // and `<selectRandomNumbers>`
    "sampleRandomNumbers",
];

/**
 * The attributes of a composite that only display or style what it makes,
 * not what it makes, so are not read when it is made (each found not to be
 * a cycle when the document runs). Lower case.
 */
const ATTRIBUTES_NOT_READ = new Set(
    [
        "name",
        "hide",
        "rendered",
        "disabled",
        "fixed",
        "fixLocation",
        "styleNumber",
        "displayDigits",
        "displayDecimals",
        "displaySmallAsZero",
        "padZeros",
        "avoidScientificNotation",
    ].map((name) => name.toLowerCase()),
);

/**
 * The attributes of a `<case>` of a `<conditionalContent>`, or of an
 * `<option>` of a `<select>`, that decide what the composite holding it
 * makes. Lower case.
 */
const BRANCH_ATTRIBUTES_READ: Record<string, string[]> = {
    conditionalContent: ["condition"],
    select: ["selectweight"],
};

/**
 * The attributes of a composite of `MADE_FROM_ATTRIBUTES` that only choose
 * which of its cases is shown, never how many components it makes from
 * them: the `condition` of a `<conditionalContent>` (the sugar for one
 * case). Lower case. With the attributes of its branches
 * (`BRANCH_ATTRIBUTES_READ`), they are not read by its count (`countEdges`,
 * DIAGNOSTICS-2.5).
 */
const CASE_CHOICE_ATTRIBUTES: Record<string, string[]> = {
    conditionalContent: ["condition"],
};

/** The serialized components the attribute `attribute` holds. */
function componentsOfAttribute(attribute: any): SerializedComponent[] {
    const found: SerializedComponent[] = [];
    if (attribute?.component && typeof attribute.component === "object") {
        found.push(attribute.component);
    }
    for (const reference of attribute?.references ?? []) {
        if (typeof reference === "object" && reference !== null) {
            found.push(reference);
        }
    }
    for (const child of attribute?.children ?? []) {
        if (typeof child === "object" && child !== null) {
            found.push(child);
        }
    }
    return found;
}

/** The components written in the index of each part of `path`. */
function indexComponents(path: any[] | null | undefined) {
    const found: SerializedComponent[] = [];
    for (const part of path ?? []) {
        for (const piece of part?.index ?? []) {
            for (const value of piece?.value ?? []) {
                if (typeof value === "object" && value !== null) {
                    found.push(value);
                }
            }
        }
    }
    return found;
}

/**
 * A copy a `_copy` makes as it is made (`madeCopyOf`): of what is written in
 * `target` (`holder`), of the labels of the graphical `target` (`labels`),
 * or of the items `target` makes, each judged where `copy` is written
 * (`items`, `copiesOfItems`).
 */
type MadeCopy =
    | { kind: "holder" | "labels"; target: SerializedComponent }
    | { kind: "items"; target: SerializedComponent; copy: SerializedComponent };

/** The reference a `_copy` is of, if it was resolved to a component. */
function referenceOf(copy: SerializedComponent) {
    const extending: any = copy.extending;
    if (!extending) {
        return undefined;
    }
    return (extending.Ref ??
        extending.ExtendAttribute ??
        extending.CopyAttribute ??
        extending.CopyWithStateAttribute) as
        | {
              nodeIdx: number;
              unresolvedPath: any[] | null;
              originalPath?: any[];
              nodesInResolvedPath?: number[];
          }
        | undefined;
}

/**
 * What a load that stopped on a circular dependency blamed, for the rebuild
 * (DIAGNOSTICS-2.5, `blameLoadCycle`): the authored node blamed and the authored nodes
 * on the cycle. `made` is set to the component the cycle check made the
 * error.
 */
export type LoadCycle = {
    blamed: number;
    onCycle: Set<number>;
    /**
     * The state variables the cycle runs through, lower case, of the
     * authored nodes on it the run time named (or copies of them), when the
     * check that found the cycle knew them.
     */
    variablesOnCycle?: Map<number, Set<string>>;
    made?: number;
};

/**
 * Make each reference on a cycle among `serializedComponents` an `_error`
 * with `doenet-e0005`, and return the diagnostics, to be reported at load.
 * `branchReads` is what each reference to a name the branches of a container
 * declare reads (`checkTypeChangesAtLoad`).
 */
export function breakReferenceCycles({
    serializedComponents,
    componentInfoObjects,
    branchReads = new Map(),
    loadCycles = [],
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    branchReads?: Map<SerializedComponent, BranchRead>;
    /**
     * What each load that stopped on a circular dependency blamed, when it
     * is rebuilt (DIAGNOSTICS-2.5, `blameLoadCycle`), in the order
     * blamed, each made `doenet-e0005` as though found on a cycle, whatever
     * its type.
     */
    loadCycles?: LoadCycle[];
}): DiagnosticRecord[] {
    const componentsByIdx = new Map<number, SerializedComponent>();
    // The same component can be written twice in a reference: an index is in
    // both the path as written and the path left unresolved. Each is made the
    // `_error`.
    const sameIdx = new Map<number, SerializedComponent[]>();
    const copiesByCreatedIdx = new Map<number, SerializedComponent>();
    // The edges from an input to what is in its attributes of
    // `INPUTS_READING_ONE_ENTRY`, and those from a reference to the whole
    // `<mathList>` or `<numberList>` it indexes (an index not written as a
    // number, `$l[$i]`, or one into a list `entryReadEdges` gives no edges
    // for), as `from>to`: a cycle through one of each is not one
    // (`INPUTS_READING_ONE_ENTRY`).
    const inputStartEdges = new Set<string>();
    const listIndexEdges = new Set<string>();
    // The component each component is written in, as a child.
    const parentOf = new Map<number, SerializedComponent>();

    function gather(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component === "string") {
                continue;
            }
            const existing = componentsByIdx.get(component.componentIdx);
            if (existing !== undefined) {
                if (existing !== component) {
                    sameIdx.set(component.componentIdx, [
                        ...(sameIdx.get(component.componentIdx) ?? []),
                        component,
                    ]);
                }
                continue;
            }
            componentsByIdx.set(component.componentIdx, component);
            const createdIdx = component.attributes?._createComponentIdx;
            if (
                component.componentType === "_copy" &&
                createdIdx?.type === "primitive"
            ) {
                copiesByCreatedIdx.set(
                    Number(createdIdx.primitive.value),
                    component,
                );
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                gather(componentsOfAttribute(attribute));
            }
            const reference = referenceOf(component);
            gather(indexComponents(reference?.unresolvedPath));
            gather(indexComponents(reference?.originalPath));
            for (const child of component.children ?? []) {
                if (typeof child === "object" && child !== null) {
                    parentOf.set(child.componentIdx, component);
                }
            }
            gather(component.children ?? []);
        }
    }
    gather(serializedComponents);

    function isComposite(componentType: string) {
        return componentInfoObjects.isCompositeComponent({
            componentType,
            includeNonStandard: true,
        });
    }

    /**
     * Whether the tag `componentType` is `base` or inherits from it, through
     * its classes, so that a base no tag is written as (`_valueList`) is
     * found too.
     */
    function inherits(componentType: string, base: string) {
        let componentClass =
            componentInfoObjects.allComponentClasses[componentType];
        while (componentClass) {
            if (componentClass.componentType === base) {
                return true;
            }
            componentClass = Object.getPrototypeOf(componentClass);
        }
        return false;
    }

    /**
     * Whether the value of a component of type `componentType` is made from
     * its children: it inherits from a tag in `VALUE_FROM_CHILDREN` and takes
     * children (an `<evaluate>` is a `<math>` made from its attributes alone,
     * with no child groups, so a child written in it is never read).
     */
    function valueFromChildren(componentType: string | undefined) {
        if (
            componentType === undefined ||
            !VALUE_FROM_CHILDREN.some((base) => inherits(componentType, base))
        ) {
            return false;
        }
        const childGroups =
            componentInfoObjects.allComponentClasses[
                componentType
            ]?.returnChildGroups?.() ?? [];
        return childGroups.length > 0;
    }

    /** Whether what a component of type `componentType` holds is read. */
    function readsChildren(componentType: string | undefined) {
        return (
            componentType !== undefined &&
            (valueFromChildren(componentType) ||
                CONTENT_FROM_CHILDREN.some((base) =>
                    inherits(componentType, base),
                ))
        );
    }

    /** The entry of `table` for a component of type `componentType`. */
    function entryFor<T>(
        table: [string, T][],
        componentType: string | undefined,
    ): T | undefined {
        if (componentType === undefined) {
            return undefined;
        }
        return table.find(([base]) => inherits(componentType, base))?.[1];
    }

    /** The type a reference written as a tag makes, if it is one. */
    function writtenType(copy: SerializedComponent) {
        const written = copy.attributes?._createComponentOfType;
        if (written?.type !== "primitive") {
            return undefined;
        }
        return componentInfoObjects.componentTypeAsWritten(
            String(written.primitive.value),
        );
    }

    /**
     * The component the graph has for the resolver node `nodeIdx`: the
     * component, or the copy that makes it (`_createComponentIdx`).
     */
    function nodeFor(nodeIdx: number) {
        return componentsByIdx.get(nodeIdx) ?? copiesByCreatedIdx.get(nodeIdx);
    }

    /**
     * The references (`_copy`) written in `component`, in its attributes,
     * the index of its reference and its children, at any depth, in document
     * order, into `found`, each with how many of the components in
     * `within` (below `component`) it is written in.
     */
    function gatherCopiesIn(
        component: SerializedComponent,
        within: Set<number>,
        found: { copy: SerializedComponent; depth: number }[],
        depth = 0,
    ) {
        const inside: SerializedComponent[] = [];
        for (const attribute of Object.values(component.attributes ?? {})) {
            inside.push(...componentsOfAttribute(attribute));
        }
        inside.push(...indexComponents(referenceOf(component)?.unresolvedPath));
        for (const child of component.children ?? []) {
            if (typeof child === "object" && child !== null) {
                inside.push(child);
            }
        }
        for (const one of inside) {
            if (one.componentType === "_copy") {
                found.push({ copy: one, depth });
            }
            gatherCopiesIn(
                one,
                within,
                found,
                depth + (within.has(one.componentIdx) ? 1 : 0),
            );
        }
    }

    /**
     * Whether `copy` is a reference to a section's number
     * (`$s.sectionNumber`, `$s.title`, …: `NUMBER_PROPERTIES`).
     */
    function isReferenceToNumber(copy: SerializedComponent) {
        const path = referenceOf(copy)?.unresolvedPath;
        const target = targetOf(copy);
        const targetType = target ? typeOf(target) : undefined;
        return (
            targetType !== undefined &&
            path?.length === 1 &&
            typeof path[0]?.name === "string" &&
            inherits(targetType, "_sectioningComponent") &&
            NUMBER_PROPERTIES.has(propertyNamed(targetType, path[0].name))
        );
    }

    /**
     * The first reference to the number of a section in `onCycle`, in
     * document order, among the components `onCycle` and the references
     * written in their attributes (DIAGNOSTICS-2.5, rule 1), if there is one. Of a
     * component whose state variables on the cycle are known
     * (`variablesOnCycle`), only the attributes the cycle runs through, those
     * with a state variable on it (`a`, or `__a_…` of an expression
     * attribute, `expressionAttributePrefix`): a reference in another
     * attribute (`displayDigits="$s.sectionNumber"` of a `<number>` whose
     * `hide` makes the cycle) is not where the cycle is, and the error there
     * would tell the author so.
     */
    function referenceToNumberOnCycle(
        onCycle: Set<number>,
        variablesOnCycle?: Map<number, Set<string>>,
    ) {
        const references: SerializedComponent[] = [];
        for (const idx of onCycle) {
            const component = componentsByIdx.get(idx);
            if (!component) {
                continue;
            }
            if (component.componentType === "_copy") {
                references.push(component);
            }
            const variables = variablesOnCycle?.get(idx);
            for (const [name, attribute] of Object.entries(
                component.attributes ?? {},
            )) {
                const lower = name.toLowerCase();
                if (
                    variables &&
                    !variables.has(lower) &&
                    ![...variables].some((variable) =>
                        variable.startsWith(`__${lower}_`),
                    )
                ) {
                    continue;
                }
                // the references of an expression attribute the cycle runs
                // through, when the run time names them (`__a_ref0_value`):
                // in `hide="$s.hidden and $s.sectionNumber=1"`, on a cycle
                // through `$s.hidden`, not `$s.sectionNumber`
                const slotsOnCycle = new Set<number>();
                for (const variable of variables ?? []) {
                    const match = /^__(.*)_ref(\d+)_/.exec(variable);
                    if (match?.[1] === lower) {
                        slotsOnCycle.add(Number(match[2]));
                    }
                }
                const slots =
                    slotsOnCycle.size > 0
                        ? slotReferencesOf(attribute)
                        : undefined;
                if (slots) {
                    references.push(
                        ...slots.filter((_, slot) => slotsOnCycle.has(slot)),
                    );
                    continue;
                }
                for (const one of componentsOfAttribute(attribute)) {
                    if (one.componentType === "_copy") {
                        references.push(one);
                    }
                    const inside: {
                        copy: SerializedComponent;
                        depth: number;
                    }[] = [];
                    gatherCopiesIn(one, new Set(), inside);
                    references.push(...inside.map(({ copy }) => copy));
                }
            }
        }
        const order = new Map(
            [...componentsByIdx.keys()].map((idx, i) => [idx, i]),
        );
        // to a section on the cycle: a reference to the number of another
        // section, in an attribute of a node on it, is not on it
        return references
            .filter(
                (copy) =>
                    isReferenceToNumber(copy) &&
                    onCycle.has(targetOf(copy)!.componentIdx),
            )
            .sort(
                (a, b) =>
                    order.get(a.componentIdx)! - order.get(b.componentIdx)!,
            )[0];
    }

    /**
     * The references of the attribute `attribute`, in the order of the slots
     * of the expression attribute it is made (`expressionAttributes.ts`): the
     * references written in its component (a `hide`'s `<boolean>`), or in
     * each coordinate of a `<mathList>` (a point's `xs`), in order. Or
     * `undefined` where that is not what it holds, so the slots can't be
     * told apart.
     */
    function slotReferencesOf(
        attribute: any,
    ): SerializedComponent[] | undefined {
        const component = attribute?.component;
        if (typeof component !== "object" || component === null) {
            return undefined;
        }
        const pieces =
            component.componentType === "mathList"
                ? (component.children ?? []).flatMap((child: any) =>
                      typeof child === "object" && child !== null
                          ? (child.children ?? [])
                          : [],
                  )
                : (component.children ?? []);
        const references = pieces.filter(
            (piece: any) => typeof piece === "object" && piece !== null,
        );
        return references.every(
            (piece: SerializedComponent) => piece.componentType === "_copy",
        )
            ? references
            : undefined;
    }

    /** The component the graph has for what `copy` is of, if resolved. */
    function targetOf(copy: SerializedComponent) {
        const reference = referenceOf(copy);
        return reference && reference.nodeIdx >= 0
            ? nodeFor(reference.nodeIdx)
            : undefined;
    }

    /** The type `node` has, or, for a reference, will be made as. */
    function typeOf(node: SerializedComponent) {
        return node.componentType === "_copy"
            ? writtenType(node)
            : node.componentType;
    }

    /**
     * Whether a component of type `componentType` is made from its
     * attributes when the document runs (`madeFromEdges`): one of
     * `MADE_FROM_ATTRIBUTES`.
     */
    function madeFromAttributes(componentType: string) {
        return MADE_FROM_ATTRIBUTES.some((base) =>
            inherits(componentType, base),
        );
    }

    /** The edges to the children of `component`, but a `<setup>`. */
    function childEdges(component: SerializedComponent) {
        const edges: number[] = [];
        // what sugar leaves in the `coords` of a point that its value is not
        // made from (`<point><shortDescription>$P</shortDescription>(1,2)`)
        const coords = inherits(component.componentType, "coords");
        for (const child of component.children ?? []) {
            if (typeof child === "string" || child.componentType === "setup") {
                // a `<setup>` is not part of what its parent holds or shows
                continue;
            }
            if (
                coords &&
                ["_textOrInline", "label"].some((base) =>
                    inherits(child.componentType, base),
                )
            ) {
                continue;
            }
            if (dropped(component, child)) {
                continue;
            }
            edges.push(child.componentIdx);
        }
        return edges;
    }

    /**
     * Whether `child`, a whole `$` reference written in `component`, a tag
     * whose value is made from its children (`valueFromChildren`: a
     * `<text>`, a `<math>`), is copied to a component that tag takes as no
     * child, and drops (`doenet-w0107`): `$q` of a `<p name="q">` in `<text
     * name="t">`. The value of `t` reads nothing of it, so `$t` in `q` is no
     * cycle. What the copy makes is still made (`madeCopyNode`).
     */
    function dropped(
        component: SerializedComponent,
        child: SerializedComponent,
    ) {
        const parentType = typeOf(component);
        if (
            child.componentType !== "_copy" ||
            !child.extending ||
            !("Ref" in child.extending) ||
            writtenType(child) !== undefined ||
            parentType === undefined ||
            !valueFromChildren(parentType)
        ) {
            return false;
        }
        const reference = referenceOf(child);
        if (!reference || reference.unresolvedPath?.length) {
            return false;
        }
        const target = targetOf(child);
        const targetType = target ? typeOf(target) : undefined;
        if (
            !target ||
            target === child ||
            targetType === undefined ||
            !holdsAsContent(targetType) ||
            staticValueReferenceTarget({
                targetComponentType: targetType,
                unresolvedPath: null,
                componentInfoObjects,
            }) !== undefined
        ) {
            // only a tag holding content (a `<p>`, a `<section>`), which
            // has no value: a composite gives what it holds, a list its
            // entries, and a component with a value may be read as it
            return false;
        }
        const parentClass =
            componentInfoObjects.allComponentClasses[parentType];
        return (
            parentClass !== undefined &&
            planReferentAdapterReference({
                parentClass,
                targetComponentType: targetType,
                componentInfoObjects,
            }) === undefined &&
            !takes(parentClass, targetType)
        );
    }

    /**
     * Whether a child of `componentType` is taken by a component of class
     * `parentClass`, as `ChildMatcher`'s `findChildGroup` decides: as its
     * own type, or as the type of one of its adapters.
     */
    function takes(parentClass: any, componentType: string) {
        const takesAs = (type: string) =>
            (parentClass.childGroups ?? []).some((group: any) =>
                group.componentTypes.some((base: string) =>
                    inherits(type, base),
                ),
            );
        if (takesAs(componentType)) {
            return true;
        }
        const childClass =
            componentInfoObjects.allComponentClasses[componentType];
        for (let n = 0; n < (childClass?.numAdapters ?? 0); n++) {
            const adapterType = childClass.getAdapterComponentType(
                n,
                componentInfoObjects.publicStateVariableInfo,
            );
            if (adapterType && takesAs(adapterType)) {
                return true;
            }
        }
        return false;
    }

    /**
     * The node for what the composite or list of values `idx` is made from
     * (`madeFromEdges`), which an index into it reads, apart from a
     * composite, whose edges are to what is written in it too. Negative, so
     * apart from any index.
     */
    function madeFromNode(idx: number) {
        return -idx - 1;
    }

    /**
     * The node for the responses of the `<answer>` `idx`
     * (`ANSWER_PROPERTIES_READ`), apart from the answer, which a reference
     * to the answer as a whole reads without its awards (`<when>$a=5</when>`
     * in an award of `a` is valid). Negative, apart from `madeFromNode`.
     */
    const RESPONSES = 2 ** 40;
    function responsesNode(idx: number) {
        return -RESPONSES - idx;
    }

    /**
     * The node for the expansion of the composite `idx`: what it reads to
     * make its components (`expansionEdges`), which is what the number of a
     * section after it waits for, apart from the composite, whose edges are
     * to the values of what is written in it too. Negative, apart from
     * `madeFromNode` and `responsesNode`.
     */
    const EXPANSION = 2 * RESPONSES;
    function expansionNode(idx: number) {
        return -EXPANSION - idx;
    }

    /**
     * The node for what the count of the composite `idx` is made from
     * (`countEdges`): how many components its expansion makes, which the
     * number of a section after it waits for, apart from which of its cases
     * is shown (DIAGNOSTICS-2.5). Negative, apart from the other nodes.
     */
    const COUNT = 3 * RESPONSES;
    function countNode(idx: number) {
        return -COUNT - idx;
    }

    /**
     * The node for a copy of what is written in the tag `idx` (`$q` of a
     * `<p name="q">`, `$g` of a `<group>`, `<text copy="$t"/>`), which
     * copies all that is written in it, with the labels of the graphical
     * components written with `extend` or `copy` there (`copiedEdges`). Its
     * edges are to the copies that copy makes in turn (`madeCopyNode`), not
     * to values: what reads the value of a copy of `q` (`<text
     * name="t">$q</text>`, read in a label in `q` as `$t`) reads no label in
     * it, so it is on no cycle through those labels (Doenet/DoenetML#2669
     * item 5, review). Negative, apart from the other nodes.
     */
    const COPIED = 4 * RESPONSES;
    function copiedNode(idx: number) {
        return -COPIED - idx;
    }

    /**
     * The node for the copy the `_copy` `idx` makes as it is itself copied,
     * written in what a copy copies (`copiedEdges`): the copy of what is
     * written in the tag it is of (`$q` of a `<p name="q">`, to
     * `copiedNode`), or of the labels of the graphical component it is of
     * (`<point name="b" extend="$a"/>`, `$P` written as content), whose own
     * copies it makes (`madeCopyEdges`). On a cycle, the `_copy` is.
     * Negative, apart from the other nodes.
     */
    const MADE_COPY = 5 * RESPONSES;
    function madeCopyNode(idx: number) {
        return -MADE_COPY - idx;
    }

    /**
     * The composites an item of which (`$r[1]`) is made from what is written
     * in an iteration or in an option, whichever the item is.
     */
    const ITEMS_OF_TEMPLATES = new Set([
        "repeat",
        "repeatForSequence",
        "select",
    ]);

    /**
     * The edges from the responses of the `<answer>` `answer`: to its
     * awards, which it reads every value written in to find its responses,
     * to what it takes as responses, and to its inputs.
     */
    function responsesEdges(answer: SerializedComponent) {
        const edges: number[] = [];
        for (const child of answer.children ?? []) {
            if (
                typeof child === "object" &&
                (inherits(child.componentType, "award") ||
                    inherits(child.componentType, "considerAsResponses") ||
                    inherits(child.componentType, "_input"))
            ) {
                edges.push(child.componentIdx);
            }
        }
        return edges;
    }

    /** The edges to the components in the attribute `name` of `component`. */
    function attributeEdges(component: SerializedComponent, names: string[]) {
        const edges: number[] = [];
        for (const [name, attribute] of Object.entries(
            component.attributes ?? {},
        )) {
            if (names.includes(name.toLowerCase())) {
                edges.push(
                    ...componentsOfAttribute(attribute).map(
                        (read) => read.componentIdx,
                    ),
                );
            }
        }
        return edges;
    }

    /** The name written on `component`, if a literal. */
    function nameOf(component: SerializedComponent) {
        const attribute: any = component.attributes?.name;
        if (attribute?.type === "primitive") {
            return String(attribute.primitive.value);
        }
        const children = attribute?.component?.children ?? attribute?.children;
        if (
            Array.isArray(children) &&
            children.every((child: unknown) => typeof child === "string")
        ) {
            return children.join("").trim();
        }
        return undefined;
    }

    /**
     * The components named `name` written in `root`, at any depth: what a
     * name after an index into `root` (`$r[1].m`) can name in the item the
     * index names, which is made from it. Every one, not the first: in
     * branches (a case and the `<else>` each naming `m`) which one the item
     * holds is decided when the document runs, and a cycle through any
     * branch is reported, whichever branch is written first (NAMES-1.7).
     */
    function namedIn(root: SerializedComponent, name: string) {
        const lower = name.toLowerCase();
        const found: SerializedComponent[] = [];
        const toSearch = [...(root.children ?? [])];
        while (toSearch.length > 0) {
            const component = toSearch.shift()!;
            if (typeof component !== "object") {
                continue;
            }
            if (nameOf(component)?.toLowerCase() === lower) {
                found.push(component);
            }
            if (
                component.componentType === "repeat" ||
                component.componentType === "repeatForSequence"
            ) {
                // the names in a nested template are its iterations', not
                // the item's
                continue;
            }
            toSearch.push(...(component.children ?? []));
        }
        return found;
    }

    /** Whether each part of `parts` is an index written as a number. */
    function literalIndices(parts: any[]) {
        return parts.every(
            (part: any) =>
                part.index?.length > 0 &&
                part.index.every(
                    (piece: any) =>
                        Array.isArray(piece?.value) &&
                        piece.value.every(
                            (value: unknown) => typeof value === "string",
                        ) &&
                        /^\s*[0-9]+\s*$/.test(piece.value.join("")),
                ),
        );
    }

    /**
     * How many entries the child `child` of a list of values (a
     * `<mathList>`, a `<numberList>`, …) gives, as far as the DoenetML says
     * (NAMES-1.7):
     * - `"one"`, whatever its value: a component that is neither a list
     *   nor a composite (a `<math>`, a `<number>`, a `<text>`, a
     *   `<boolean>`, an input), written as a tag or as a reference to one,
     *   or an index into a list (`$l[1]`, a blank entry past its end). A
     *   math is one value, so one entry even when its value is a list
     *   (`1, 2`), which is never merged into several;
     * - `"any"`, none included: a reference to a list, a composite or a
     *   property holding several values, a composite, or what is not known.
     *
     * An index into a list is one entry of it whether or not it is written
     * as a number (`$o[$i]`), and a reference to a property is counted by
     * the type of one value the property holds, which the load decides
     * (TYPES-2.3, TYPES-1.1, `propertyTypeReader`): `$P.x` is one entry, and
     * `$P.xs`, which holds several, is `"any"`.
     */
    function entryCountOf(child: SerializedComponent) {
        function countOfType(type: string | undefined) {
            return type === undefined ||
                inherits(type, "_valueList") ||
                isComposite(type)
                ? "any"
                : "one";
        }
        if (child.componentType !== "_copy") {
            return countOfType(child.componentType);
        }
        const written = writtenType(child);
        if (written !== undefined) {
            return countOfType(written);
        }
        const target = targetOf(child);
        const path = referenceOf(child)?.unresolvedPath ?? [];
        const targetType = target ? typeOf(target) : undefined;
        if (!target || targetType === undefined) {
            return "any";
        }
        if (path.length === 0) {
            return countOfType(targetType);
        }
        if (
            path.length === 1 &&
            path[0].name === "" &&
            path[0].index?.length === 1 &&
            VALUE_LISTS.some((base) => inherits(targetType, base))
        ) {
            // one entry, or a blank past the end, whatever the index
            return "one";
        }
        if (path.length === 1 && path[0].name !== "") {
            const property = propertyTypes().propertyOfReference(child);
            if (property && "type" in property && !property.several) {
                return countOfType(property.type);
            }
        }
        return "any";
    }

    /**
     * How many entries `child`, a child of a list of values, gives when the
     * DoenetML decides it, whatever the values (DIAGNOSTICS-1.1, NAMES-1.7), with
     * the components that decide where the entries after it are
     * (`placement`: the index of a reference written with one not given as
     * a number, `$o[$l[2]]`, which the list reads to find the entries after
     * it). `undefined` when the count can't be known at load. Counted:
     * - a child that is one entry (`entryCountOf`): 1;
     * - a list of values written in the list (`<list>5 6</list>`), the
     *   entries its children give, its text split as it splits it, and at
     *   most its `maxNumber` written as a number;
     * - a reference to a whole list whose count is known (`$k`), and an
     *   extend of one, as many as it holds;
     * - a `<sequence>` (or a `<repeatForSequence>`, per iteration) of
     *   numbers with no `exclude`, whose `length` is written as a number,
     *   or whose `from`, `to` and `step` are each written as a number or
     *   left out;
     * - a `<repeat>` over values whose count is known (`for="1 2 3"`,
     *   `for="$k"`), times the entries each iteration gives, where `$v`
     *   and `$i` (its `valueName` and `indexName`) are one entry each.
     *
     * The run time reads such a child's count from how it is written, never
     * from a value, so an entry after it is placed exactly
     * (`AuthoredValueList`'s `entryStructure`, NAMES-1.7). `visiting` keeps a list
     * that holds or repeats over itself from being counted (`undefined`).
     */
    function knownEntryCount(
        child: SerializedComponent,
        visiting: Set<number> = new Set(),
    ): { count: number; placement: number[] } | undefined {
        if (visiting.has(child.componentIdx)) {
            return undefined;
        }
        const inside = new Set(visiting).add(child.componentIdx);
        if (entryCountOf(child) === "one") {
            return {
                count: 1,
                placement:
                    child.componentType === "_copy"
                        ? indexComponents(
                              referenceOf(child)?.unresolvedPath,
                          ).map((index) => index.componentIdx)
                        : [],
            };
        }
        const type = typeOf(child);
        if (child.componentType === "_copy") {
            const path = referenceOf(child)?.unresolvedPath ?? [];
            const target = targetOf(child);
            if (path.length > 0 || !target) {
                return undefined;
            }
            if (target.componentType === "_placeholder") {
                return placeholderCount(target);
            }
            if (
                type !== undefined &&
                !VALUE_LISTS.some((base) => inherits(type, base))
            ) {
                return undefined;
            }
            return knownEntryCount(target, inside);
        }
        if (type === undefined) {
            return undefined;
        }
        if (VALUE_LISTS.some((base) => inherits(type, base))) {
            return childrenCount(child, inside);
        }
        if (inherits(type, "sequence")) {
            const length = sequenceLength(child);
            return length === undefined
                ? undefined
                : { count: length, placement: [] };
        }
        if (inherits(type, "repeat") || inherits(type, "repeatForSequence")) {
            const iterations = inherits(type, "repeat")
                ? forCount(child, inside)
                : sequenceLength(child);
            if (iterations === undefined) {
                return undefined;
            }
            const template = templateCount(child, inside);
            if (template === undefined) {
                return undefined;
            }
            return {
                count: iterations * template.count,
                placement: template.placement,
            };
        }
        return undefined;
    }

    /**
     * The entries the list of values `list`, written in a list or named by
     * a reference, gives (`knownEntryCount`): its children's, its text
     * split as it splits it, and at most its `maxNumber` (or that of the
     * list it extends) written as a number.
     */
    function childrenCount(
        list: SerializedComponent,
        visiting: Set<number>,
    ): { count: number; placement: number[] } | undefined {
        let maxNumber = Infinity;
        for (const holder of [
            list,
            list.doenetAttributes?.extendsList !== undefined
                ? componentsByIdx.get(list.doenetAttributes.extendsList)
                : undefined,
        ]) {
            const attribute: any = holder?.attributes?.maxNumber;
            if (attribute === undefined) {
                continue;
            }
            const value = literalNumber(attribute);
            if (value === undefined) {
                return undefined;
            }
            maxNumber = Math.min(maxNumber, Math.floor(value));
        }
        const splittingAttribute: any = list.attributes?._listSplitting;
        const splitting = listSplittingFromAttribute(
            splittingAttribute?.type === "primitive"
                ? String(splittingAttribute.primitive.value)
                : undefined,
        );
        let count = 0;
        const placement: number[] = [];
        for (const child of list.children ?? []) {
            if (typeof child === "string") {
                count += splitListEntries(child, splitting).length;
                continue;
            }
            const known = knownEntryCount(child, visiting);
            if (known === undefined) {
                return undefined;
            }
            count += known.count;
            placement.push(...known.placement);
        }
        return { count: Math.min(count, maxNumber), placement };
    }

    /**
     * The number the attribute `attribute` is written as, when it is
     * written as one number (`length="3"`, `from="-2"`), else `undefined`.
     */
    function literalNumber(attribute: any): number | undefined {
        let text: string | undefined;
        if (attribute?.type === "primitive") {
            text = String(attribute.primitive.value);
        } else if (attribute?.type === "component") {
            let pieces = attribute.component?.children ?? [];
            if (
                pieces.length === 1 &&
                typeof pieces[0] === "object" &&
                ["number", "integer", "math"].includes(
                    pieces[0].componentType,
                ) &&
                !pieces[0].extending
            ) {
                // what a `_componentWithSelectableType` holds
                pieces = pieces[0].children ?? [];
            }
            if (pieces.every((piece: unknown) => typeof piece === "string")) {
                text = pieces.join("");
            }
        }
        if (text === undefined || !/^\s*-?\d+(\.\d+)?\s*$/.test(text)) {
            return undefined;
        }
        return Number(text);
    }

    /**
     * How many values the `<sequence>` (or `<repeatForSequence>`)
     * `sequence` holds when its attributes are written as numbers
     * (`knownEntryCount`), else `undefined`.
     */
    function sequenceLength(sequence: SerializedComponent) {
        const attributes: any = sequence.attributes ?? {};
        if (attributes.exclude !== undefined) {
            return undefined;
        }
        if (attributes.length !== undefined) {
            const length = literalNumber(attributes.length);
            return length !== undefined &&
                Number.isInteger(length) &&
                length >= 0
                ? length
                : undefined;
        }
        const type =
            attributes.type?.type === "primitive"
                ? String(attributes.type.primitive.value).trim().toLowerCase()
                : "number";
        if (type !== "number") {
            return undefined;
        }
        const values: Record<string, number | null> = {};
        for (const name of ["from", "to", "step"]) {
            if (attributes[name] === undefined) {
                values[name] = null;
                continue;
            }
            const value = literalNumber(attributes[name]);
            if (value === undefined) {
                return undefined;
            }
            values[name] = value;
        }
        if (values.step === 0) {
            return undefined;
        }
        const { length } = calculateSequenceParameters({
            from: values.from,
            to: values.to,
            step: values.step,
            length: null,
            type: "number",
        });
        return length;
    }

    /**
     * How many values the `for` of the `<repeat>` `repeat` holds, when
     * known (`knownEntryCount`), else `undefined`.
     */
    function forCount(repeat: SerializedComponent, visiting: Set<number>) {
        const attribute: any = repeat.attributes?.for;
        const holder = attribute?.component;
        if (attribute?.type !== "component" || !holder) {
            return undefined;
        }
        const pieces =
            holder.componentType === "group"
                ? (holder.children ?? [])
                : [holder];
        let count = 0;
        for (const piece of pieces) {
            if (typeof piece === "string") {
                if (piece.trim() !== "") {
                    return undefined;
                }
                continue;
            }
            const known = knownEntryCount(piece, visiting);
            if (known === undefined) {
                return undefined;
            }
            count += known.count;
        }
        return count;
    }

    /**
     * How many entries one iteration of the `<repeat>` or
     * `<repeatForSequence>` `repeat` gives (`knownEntryCount`), else
     * `undefined`.
     */
    function templateCount(
        repeat: SerializedComponent,
        visiting: Set<number>,
    ): { count: number; placement: number[] } | undefined {
        let count = 0;
        const placement: number[] = [];
        for (const child of repeat.children ?? []) {
            if (typeof child === "string") {
                if (child.trim() !== "") {
                    return undefined;
                }
                continue;
            }
            if (child.componentType === "_repeatSetup") {
                continue;
            }
            const known = knownEntryCount(child, visiting);
            if (known === undefined) {
                return undefined;
            }
            count += known.count;
            placement.push(...known.placement);
        }
        return { count, placement };
    }

    /**
     * A reference to the `valueName` or `indexName` of a repeat (the
     * `_placeholder` `placeholder` in its `_repeatSetup`): one value each,
     * an item of what the repeat is over or a number.
     */
    function placeholderCount(placeholder: SerializedComponent) {
        const setup = parentOf.get(placeholder.componentIdx);
        const repeat = setup ? parentOf.get(setup.componentIdx) : undefined;
        if (
            setup?.componentType !== "_repeatSetup" ||
            !repeat ||
            !(
                inherits(repeat.componentType, "repeat") ||
                inherits(repeat.componentType, "repeatForSequence")
            )
        ) {
            return undefined;
        }
        return { count: 1, placement: [] };
    }

    let reader: ReturnType<typeof propertyTypeReader> | undefined;
    /**
     * What decides the type of a property at load (`propertyTypeReader`),
     * made when first needed: only a list with a reference to a property
     * among its children asks.
     */
    function propertyTypes() {
        reader ??= propertyTypeReader({
            componentInfoObjects,
            referents: documentReferents({
                serializedComponents,
                componentInfoObjects,
                typeRepeatValues: true,
            }),
        });
        return reader;
    }

    /**
     * The edges from an index written as a number into the `<mathList>`,
     * `<numberList>`, `<textList>` or `<booleanList>` `list`, of its entry
     * `entry` (from 1), when the list's children are what is written in it
     * (NAMES-1.7): to the child that gives that entry, and to what decides where it
     * is, but not to the other children. So an entry may read another entry
     * of its own list (`<numberList name="l"><number>3</number>
     * <number>$l[1]+1</number></numberList>`). A piece of text is as many
     * entries as sugar split it into (`_listSplitting`) and reads nothing.
     * Also to the attributes the list is made from (`ATTRIBUTES_READ`: its
     * `maxNumber`, which decides whether the entry is there).
     *
     * A child whose count of entries the DoenetML decides (`knownEntryCount`:
     * one entry, a list written in it, a `<sequence>` of written numbers, a
     * `<repeat>` over a known list, a reference to a list whose count is
     * known) places the entries after it exactly, as the run time reads only
     * how it is written: the entry is read from the child that holds it
     * (into a list, its entry there), through what places it (`placement`),
     * and nothing else. So `<list name="l">1 <list>5 6</list>
     * <math>$l[3]+10</math></list>` is `1, 5, 6, 16`. A child whose count is
     * not known (`<sequence length="$n"/>`) is an edge for every entry: it
     * decides where the entries after it are, may hold the entry, and the
     * list's size, which every entry is read through, reads it. After it, a
     * child is the entry only for some counts, so is no edge (DIAGNOSTICS-2.7, DIAGNOSTICS-1.1:
     * a false `e0005` is worse than a missed one). Such a cycle, when the
     * document loads, is found by the load's backstop (DIAGNOSTICS-2.5); a `<textList>`
     * that reads every child when it runs (Doenet/DoenetML#2699 item 7) is
     * found there too.
     *
     * `undefined`, which an index reads the whole list for, for a list
     * written with `extend` or `copy`, whose children are not all its
     * entries.
     */
    function entryReadEdges(
        list: SerializedComponent,
        entry: number,
    ): number[] | undefined {
        if (list.componentType === "_copy") {
            return undefined;
        }
        const splittingAttribute: any = list.attributes?._listSplitting;
        const splitting = listSplittingFromAttribute(
            splittingAttribute?.type === "primitive"
                ? String(splittingAttribute.primitive.value)
                : undefined,
        );
        const edges = attributesReadEdgesOf(list);
        // How many entries are before the child, while that is known (no
        // child before it has a count the DoenetML leaves open).
        let before: number | undefined = 0;
        for (const child of list.children ?? []) {
            if (typeof child === "string") {
                if (before !== undefined) {
                    before += splitListEntries(child, splitting).length;
                }
                continue;
            }
            const known = knownEntryCount(child);
            if (known === undefined) {
                // decides where the entries after it are, may hold the
                // entry, and the list's size reads it
                edges.push(child.componentIdx);
                before = undefined;
                continue;
            }
            if (before === undefined) {
                // the entry only for some counts of a child before it
                continue;
            }
            if (before + known.count < entry) {
                // before the entry, placing it
                edges.push(...known.placement);
            } else if (before < entry) {
                // holds the entry
                edges.push(...heldEntryEdges(child, entry - before));
            }
            before += known.count;
        }
        return edges;
    }

    /**
     * The edges to entry `entry` of `child`, a child of a list of values
     * that holds it (`entryReadEdges`): into a list written
     * there, or a list a reference names whole (`$k`), its entry; else the
     * child itself.
     */
    function heldEntryEdges(child: SerializedComponent, entry: number) {
        let list: SerializedComponent | undefined = child;
        if (
            child.componentType === "_copy" &&
            writtenType(child) === undefined &&
            (referenceOf(child)?.unresolvedPath ?? []).length === 0 &&
            !Object.keys(child.attributes ?? {}).some(
                (name) => !name.startsWith("_"),
            )
        ) {
            list = targetOf(child);
        }
        if (
            list &&
            list.componentType !== "_copy" &&
            VALUE_LISTS.some((base) => inherits(list.componentType, base))
        ) {
            return entryReadEdges(list, entry) ?? [child.componentIdx];
        }
        return [child.componentIdx];
    }

    /**
     * The edges to the components in the attributes a tag that is neither a
     * composite nor an input is made from (`ATTRIBUTES_READ`), and through
     * what each attribute is made as from what is written in it (the
     * `<function>` of `function="$f"`), which is made from that.
     */
    function attributesReadEdgesOf(component: SerializedComponent) {
        const edges: number[] = [];
        const attributesRead = entryFor(
            ATTRIBUTES_READ,
            typeOf(component),
        )?.attributes;
        if (!attributesRead) {
            return edges;
        }
        for (const idx of attributeEdges(component, attributesRead)) {
            edges.push(idx);
            const made = componentsByIdx.get(idx);
            if (
                made &&
                made.componentType !== "_copy" &&
                !readsChildren(made.componentType) &&
                !isComposite(made.componentType)
            ) {
                edges.push(...childEdges(made));
            }
        }
        return edges;
    }

    /**
     * Whether `copy`, a whole reference to the component `target`, makes a
     * copy of it, label and all, rather than reading its value. A tag
     * written with `extend` or `copy` (`<point name="b" extend="$a"/>`) is
     * not such a reference, wherever it is written (it copies the label
     * itself, `madeCopyOf`). A `$` reference does when
     * it is written as content (`writtenAsContent`: in a `<p>`, an `<em>`),
     * and wherever else the value-reference pass leaves it a copy, but not
     * where a value is read (a `<label>`, a `<text>`, an `<m>`, a `<math>`,
     * through a `<group>`: `getSelfReferentialFallbackPropName`) of a
     * graphical component with a math or text value, which is read as that
     * value (`valueInPlaceOfCopy` in `Copy.js`, VALUES-2.2), and not inside what
     * it names: `<label>$P</label>` in the label of `P` reads P's value
     * (#1384).
     */
    function copiesTargetsLabel(
        copy: SerializedComponent,
        target: SerializedComponent,
    ) {
        if (!copy.extending || !("Ref" in copy.extending)) {
            // a tag written with `extend` or `copy` is the component, and
            // holds its label as the component does, wherever it is
            // written: in a `<p>`, a `<cell>` or a `<stack>` too, where
            // `$b` in a `<when>` in what its label holds reads its value,
            // not its label (Doenet/DoenetML#2654, review). It copies that
            // label as it is made (`madeCopyOf`).
            return false;
        }
        if (writtenAsContent(copy)) {
            return true;
        }
        if (writtenIn(copy, target)) {
            return false;
        }
        const parent = parentOf.get(copy.componentIdx);
        const targetType = typeOf(target);
        if (!parent || targetType === undefined) {
            return false;
        }
        const ancestors: { componentClass: any }[] = [];
        for (
            let ancestor: SerializedComponent | undefined = parent;
            ancestor;
            ancestor = parentOf.get(ancestor.componentIdx)
        ) {
            const ancestorClass =
                componentInfoObjects.allComponentClasses[
                    ancestor.componentType
                ];
            if (!ancestorClass) {
                break;
            }
            ancestors.push({ componentClass: ancestorClass });
        }
        if (
            inherits(targetType, "_graphical") &&
            getSelfReferentialFallbackPropName({
                componentAncestors: ancestors,
                componentInfoObjects,
                replacementSourceComponentType: targetType,
            }) !== undefined
        ) {
            // where a value is read, a graphical component with a math or a
            // text value is read as its value, not copied (`Copy.js`,
            // `valueInPlaceOfCopy`). Also one made with `copy` or
            // `copyWithState`, which pastes the DoenetML of what it copies,
            // the reference to itself in its label included: that reference
            // reads the copy's value too (Doenet/DoenetML#2654 item 3).
            return false;
        }
        const parentClass =
            componentInfoObjects.allComponentClasses[
                parent.componentType
            ]?.classForSerializedComponent?.(parent) ??
            componentInfoObjects.allComponentClasses[parent.componentType];
        if (!parentClass) {
            return false;
        }
        const value = staticValueReferenceTarget({
            targetComponentType: targetType,
            unresolvedPath: null,
            componentInfoObjects,
        });
        const readsValue = value
            ? planValueReference({
                  parentClass,
                  targetComponentType: value.referentComponentType,
                  valueComponentType: value.valueComponentType,
                  fromImplicitProp: value.fromImplicitProp,
                  hasAttributes: false,
                  allowDrawn: true,
                  componentInfoObjects,
              })
            : planReferentAdapterReference({
                  parentClass,
                  targetComponentType: targetType,
                  componentInfoObjects,
              });
        return readsValue === undefined;
    }

    /**
     * Whether `component` is written in `target`.
     */
    function writtenIn(
        component: SerializedComponent,
        target: SerializedComponent,
    ) {
        for (
            let ancestor = parentOf.get(component.componentIdx);
            ancestor;
            ancestor = parentOf.get(ancestor.componentIdx)
        ) {
            if (ancestor === target) {
                return true;
            }
        }
        return false;
    }

    /**
     * The edges to the labels `target` has: its own, and, if it is a
     * reference, those of what it is of, which a copy of it holds too.
     */
    function labelEdges(target: SerializedComponent) {
        const edges: number[] = [];
        const seen = new Set<SerializedComponent>();
        let labelled: SerializedComponent | undefined = target;
        while (labelled && !seen.has(labelled)) {
            seen.add(labelled);
            for (const child of labelled.children ?? []) {
                if (
                    typeof child === "object" &&
                    inherits(child.componentType, "label")
                ) {
                    edges.push(child.componentIdx);
                }
            }
            labelled =
                labelled.componentType === "_copy" &&
                !referenceOf(labelled)?.unresolvedPath?.length
                    ? targetOf(labelled)
                    : undefined;
        }
        return edges;
    }

    /**
     * Whether `copy` is written in what holds it as content, in a `<p>`, a
     * `<span>` or an `<em>`, where a reference to a component is a copy of
     * it, label and all, not its value, as in a `<text>`, a `<math>` or a
     * `<label>`.
     */
    function writtenAsContent(copy: SerializedComponent) {
        const holderType = contentHolderTypeOf(copy);
        return holderType !== undefined && holdsAsContent(holderType);
    }

    /**
     * Whether a tag of type `componentType` holds what is written in it as
     * content, which a copy of it copies, a graphical component label and
     * all: a `<p>`, a `<span>`, an `<em>`, a `<graph>`, ….
     */
    function holdsAsContent(componentType: string) {
        return [...CONTENT_FROM_CHILDREN, "_inlineRenderInlineChildren"].some(
            (base) => inherits(componentType, base),
        );
    }

    /**
     * Whether `componentType` passes what is written in it to what holds
     * it: a composite (a `<group>`, a `<conditionalContent>`, a `<select>`,
     * a `<repeat>`), or a case or option of one. Not a `<setup>`, which
     * makes nothing.
     */
    function passesItsContent(componentType: string) {
        return (
            componentType !== "setup" &&
            (isComposite(componentType) ||
                ["case", "else", "option"].includes(componentType))
        );
    }

    /**
     * The type of what holds `component` as what it shows, past the
     * composites (and their cases and options) it is written in, which pass
     * it on (`passesItsContent`): `<p>` for `b` in `<p><group><point
     * name="b" extend="$a"/></group></p>` (Doenet/DoenetML#2669 item 4).
     */
    function contentHolderTypeOf(component: SerializedComponent) {
        for (
            let holder = parentOf.get(component.componentIdx);
            holder;
            holder = parentOf.get(holder.componentIdx)
        ) {
            const holderType = typeOf(holder);
            if (holderType === undefined || !passesItsContent(holderType)) {
                return holderType;
            }
        }
        return undefined;
    }

    /**
     * What the `_copy` `copy` copies as it is made (`madeCopyNode`):
     * `holder`, a tag what is written in which it copies, for a whole
     * reference to, or an `extend` or `copy` of, a tag holding what is
     * written in it as content (`$q` of a `<p name="q">`, which the copy is
     * made of, wherever it is written: in a `<text>` in a label too) or a
     * composite (`$g` of a `<group>`, a `<repeat>`), and for a `copy` or
     * `copyWithState` of any other tag, which pastes what is written in it
     * (`<text copy="$t"/>`); `labels`, a graphical component, for a tag
     * written with `extend` of one, or a whole reference to one that copies
     * its label (`copiesTargetsLabel`), whose labels it copies. A whole
     * reference to a name the branches of a `<conditionalContent>` or a
     * `<select>` declare (`branchReads`) copies what it names in each, as
     * any may be shown. None, for a reference that makes no such copy.
     */
    function madeCopyOf(copy: SerializedComponent): MadeCopy[] {
        if (copy.componentType === "collect") {
            let collected = collectedCopiesOf.get(copy);
            if (collected === undefined) {
                collected = collectedCopies(copy);
                collectedCopiesOf.set(copy, collected);
            }
            return collected;
        }
        if (
            copy.componentType !== "_copy" ||
            typeof copy.doenetAttributes?.typeChangeAtLoad === "object"
        ) {
            return [];
        }
        const branchRead = branchReads.get(copy);
        if (branchRead) {
            if (branchRead.rest.length > 0) {
                return [];
            }
            return branchRead.named.flatMap((idx) => {
                const named = nodeFor(idx);
                const made = named ? madeCopyOfTarget(copy, named) : undefined;
                return made ? [made] : [];
            });
        }
        const reference = referenceOf(copy);
        if (!reference || indexThroughCopy(reference)) {
            return [];
        }
        const target = targetOf(copy);
        if (!target) {
            return [];
        }
        if (reference.unresolvedPath?.length) {
            return itemsCopied(copy, target, reference.unresolvedPath).flatMap(
                (item) => {
                    const made = madeCopyOfTarget(copy, item);
                    return made ? [made] : [];
                },
            );
        }
        if (makesNothing(copy, target)) {
            return [];
        }
        if (readsItsItems(copy, target) && itemCopyEdges(copy, target)) {
            return [{ kind: "items", target, copy }];
        }
        const made = madeCopyOfTarget(copy, target);
        return made ? [made] : [];
    }

    /**
     * Whether the `_copy` `copy` of `target` is in error as written, so
     * makes nothing: of a `<sort>` or `<shuffle>` whose items are not of
     * one type (`doenetAttributes.reorderErrorAtLoad`, `doenet-e0076`,
     * `doenet-e0080`, which shows the error in place of its items), or an
     * `extend` of a `<module>`, or of an extend of one, setting one of its
     * module attributes
     * (`doenet-e0060`, `extendChangesContentErrors` in `Copy.js`).
     */
    function makesNothing(
        copy: SerializedComponent,
        target: SerializedComponent,
    ) {
        if (inError(target)) {
            return true;
        }
        // an extend of an extend of a `<module>` is a module made from the
        // same children (`extendChangesContentErrors` reads the
        // replacement's), so follow the chain to it
        const seen = new Set<SerializedComponent>();
        while (target.componentType === "_copy" && !seen.has(target)) {
            seen.add(target);
            const reference = referenceOf(target);
            const next = targetOf(target);
            if (!next || !reference || reference.unresolvedPath?.length) {
                return false;
            }
            target = next;
        }
        const targetType = typeOf(target);
        if (
            target.componentType === "_copy" ||
            targetType === undefined ||
            !inherits(targetType, "module") ||
            !copy.extending ||
            !("ExtendAttribute" in copy.extending)
        ) {
            return false;
        }
        const { writtenFor } = moduleAttributesWritten({
            written: Object.keys(copy.attributes ?? {}),
            declared: declaredModuleAttributeNames(target.children ?? []),
        });
        return writtenFor.size > 0;
    }

    /**
     * Whether `component` is a `<sort>` or `<shuffle>` in error as written
     * (`reorderedItemsAtLoad.ts`), which makes nothing of what is written in
     * it.
     */
    function inError(component: SerializedComponent) {
        return component.doenetAttributes?.reorderErrorAtLoad !== undefined;
    }

    /**
     * The type of the entries of each `<sort>` and `<shuffle>` made a list
     * of values (`decideListForms`), by `componentIdx`, decided once.
     */
    let listFormTypes: Map<number, string | null> | undefined;
    function isReorderedList(component: SerializedComponent) {
        if (!["sort", "shuffle"].includes(component.componentType)) {
            return false;
        }
        listFormTypes ??= decideListForms({
            serializedComponents,
            componentInfoObjects,
        }).decided;
        return Boolean(listFormTypes.get(component.componentIdx));
    }

    /**
     * Whether the `_copy` `copy` of `target` copies what `target` makes
     * item by item, each judged where `copy` is written (`copiesOfItems`): a
     * whole `$` reference to a `<sort>`, a `<shuffle>` or a `<collect>` that
     * is a composite, or to an `extend` or `copy` of one. Its items are
     * components the composite made itself (`Sort.js`, `Collect.js`), and
     * where a value is read (a `<label>`, a `<text>`) a graphical one is
     * read as its value, label and all left out (`valueInPlaceOfCopy` in
     * `Copy.js`, VALUES-1.1): `$s` in the label of `a`, of `<sort name="s"
     * sortByProp="x"><point extend="$a"/></sort>`, shows the points'
     * coordinates, and is no cycle when the document runs (review 6). Not a
     * `<group>`, a `<select>`, a `<repeat>` or a `<module>`, whose copy, in
     * the same place, is a cycle when the document runs.
     */
    function readsItsItems(
        copy: SerializedComponent,
        target: SerializedComponent,
    ) {
        if (
            !copy.extending ||
            !("Ref" in copy.extending) ||
            writtenType(copy) !== undefined ||
            writtenAsContent(copy)
        ) {
            return false;
        }
        const targetType = typeOf(target);
        return (
            targetType !== undefined &&
            ["sort", "shuffle", "collect"].includes(targetType) &&
            !isReorderedList(target) &&
            !collectIsListFormAsWritten(target, componentInfoObjects)
        );
    }

    /**
     * Whether a graphical component of type `itemType` that `copy` copies
     * is read as its value where `copy` is written (a `<label>`, a `<text>`,
     * an `<m>`, through a `<group>`), not copied, label and all
     * (`valueInPlaceOfCopy` in `Copy.js`, VALUES-1.1).
     */
    function readsAsValue(copy: SerializedComponent, itemType: string) {
        if (!inherits(itemType, "_graphical")) {
            return false;
        }
        const ancestors: { componentClass: any }[] = [];
        for (
            let ancestor = parentOf.get(copy.componentIdx);
            ancestor;
            ancestor = parentOf.get(ancestor.componentIdx)
        ) {
            const ancestorClass =
                componentInfoObjects.allComponentClasses[
                    ancestor.componentType
                ];
            if (!ancestorClass) {
                break;
            }
            ancestors.push({ componentClass: ancestorClass });
        }
        return (
            getSelfReferentialFallbackPropName({
                componentAncestors: ancestors,
                componentInfoObjects,
                replacementSourceComponentType: itemType,
            }) !== undefined
        );
    }

    /**
     * The type of the item `item` is: its tag, or, for a reference, the tag
     * it is written as or, if none, that of what it names.
     */
    function itemTypeOf(item: SerializedComponent) {
        const type = typeOf(item);
        if (type !== undefined || item.componentType !== "_copy") {
            return type;
        }
        if (referenceOf(item)?.unresolvedPath?.length) {
            return undefined;
        }
        const target = targetOf(item);
        return target ? typeOf(target) : undefined;
    }

    /**
     * The edges from the copy `copy` makes of the items of `target`
     * (`copiesOfItems`), when it reads one of them as its value, or `null`
     * when it reads none so, and copies `target` as any copy of it does
     * (`madeCopyOfTarget`). Decided once for each `copy`: while it is
     * being decided, `null`.
     */
    const itemCopyEdgesOf = new Map<SerializedComponent, number[] | null>();
    function itemCopyEdges(
        copy: SerializedComponent,
        target: SerializedComponent,
    ): number[] | null {
        const known = itemCopyEdgesOf.get(copy);
        if (known !== undefined) {
            return known;
        }
        itemCopyEdgesOf.set(copy, null);
        const readAsValue = { some: false };
        const edges = copiesOfItems(copy, target, new Set(), readAsValue);
        const result = readAsValue.some ? edges : null;
        itemCopyEdgesOf.set(copy, result);
        return result;
    }

    /**
     * The edges from the copy `copy` makes of the items of `target`, a
     * `<sort>`, a `<shuffle>` or a `<collect>` (`readsItsItems`): each item
     * is copied as it is (`copiesMadeIn`), but a graphical one where `copy`
     * reads it as its value (`readsAsValue`), which copies nothing. Items
     * are what is written in a `<sort>` or `<shuffle>`, through the
     * composites written there (a `<group>`, `$r[1]` of a `<repeat>`) to
     * what they hold, and what a `<collect>` collects (`collectedCopies`);
     * through an `extend` or `copy` of one, those of what it is of.
     */
    function copiesOfItems(
        copy: SerializedComponent,
        target: SerializedComponent,
        seen: Set<SerializedComponent>,
        readAsValue: { some: boolean },
    ): number[] {
        if (seen.has(target)) {
            return [];
        }
        seen.add(target);
        if (target.componentType === "_copy") {
            return [
                ...madeCopyOf(target).flatMap((made) =>
                    made.kind === "holder"
                        ? copiesOfItems(copy, made.target, seen, readAsValue)
                        : madeCopyEdgesOf(made),
                ),
                ...itemEdges(copy, target.children, seen, readAsValue),
            ];
        }
        if (target.componentType === "collect") {
            const collected = collectedCopies(target);
            const copied = collected.filter((made) => {
                const itemType =
                    made.kind === "labels"
                        ? typeOf(made.target)
                        : made.target.componentType === "_copy"
                          ? itemTypeOf(made.target)
                          : undefined;
                return itemType === undefined || !readsAsValue(copy, itemType);
            });
            if (copied.length === collected.length) {
                // the copy the collect makes, through which a cycle reports
                // it too
                return collected.length > 0
                    ? [madeCopyNode(target.componentIdx)]
                    : [];
            }
            readAsValue.some = true;
            return copied.flatMap(madeCopyEdgesOf);
        }
        return itemEdges(copy, target.children, seen, readAsValue);
    }

    /** The edges of `copiesOfItems` from the items in `children`. */
    function itemEdges(
        copy: SerializedComponent,
        children: SerializedComponent["children"] | undefined,
        seen: Set<SerializedComponent>,
        readAsValue: { some: boolean },
    ): number[] {
        const edges: number[] = [];
        for (const child of children ?? []) {
            if (
                typeof child !== "object" ||
                child === null ||
                child.componentType === "setup"
            ) {
                continue;
            }
            const itemType = itemTypeOf(child);
            if (itemType !== undefined && readsAsValue(copy, itemType)) {
                readAsValue.some = true;
                continue;
            }
            if (
                child.componentType !== "_copy" &&
                itemType !== undefined &&
                passesItsContent(itemType)
            ) {
                edges.push(
                    ...itemEdges(copy, child.children, seen, readAsValue),
                );
                continue;
            }
            const made =
                child.componentType === "_copy" ? madeCopyOf(child) : [];
            if (
                made.length > 0 &&
                made.every(
                    (one) =>
                        one.kind === "holder" &&
                        !holdsAsContent(typeOf(one.target) ?? ""),
                )
            ) {
                // a copy of a composite (`$r[1]`, `$g`), whose items are
                // those of what it copies
                for (const one of made) {
                    edges.push(
                        ...copiesOfItems(copy, one.target, seen, readAsValue),
                    );
                }
                edges.push(...copiesMadeIn(child.children));
                continue;
            }
            edges.push(...copiesMadeIn([child]));
        }
        return edges;
    }

    /**
     * What a reference with the path `path` after the composite `target`
     * copies (`madeCopyOf`): for an index into what a `<repeat>` or a
     * `<collect>` makes (`$r[1]`, `$r[$n]`, `$c[1]`), the composite, as any
     * item may be the one named and each is a copy of what is written in
     * it; with a name after it (`$r[1].w`), what the name names in what is
     * written in it. None for any other path (`$q.text`, an index into a
     * `<select>`, which names one of what its option holds, or into a list
     * of values).
     */
    function itemsCopied(
        copy: SerializedComponent,
        target: SerializedComponent,
        path: any[],
    ): SerializedComponent[] {
        // through what it is a copy of (`<repeat name="r2" extend="$r"/>`),
        // whose items it copies
        const seen = new Set<SerializedComponent>();
        while (
            target.componentType === "_copy" &&
            !seen.has(target) &&
            !referenceOf(target)?.unresolvedPath?.length
        ) {
            seen.add(target);
            const source = targetOf(target);
            if (!source) {
                break;
            }
            target = source;
        }
        const targetType = typeOf(target);
        if (
            target.componentType === "_copy" ||
            targetType === undefined ||
            !(
                ["repeat", "repeatForSequence"].includes(targetType) ||
                (targetType === "collect" &&
                    !collectIsListFormAsWritten(target, componentInfoObjects))
            )
        ) {
            return [];
        }
        let numIndices = 0;
        while (
            numIndices < path.length &&
            path[numIndices].name === "" &&
            path[numIndices].index?.length > 0
        ) {
            numIndices++;
        }
        if (numIndices === 0) {
            return [];
        }
        if (numIndices === path.length) {
            return [target];
        }
        const namePart = path[numIndices];
        if (
            numIndices + 1 !== path.length ||
            typeof namePart?.name !== "string" ||
            namePart.index?.length > 0 ||
            targetType === "collect"
        ) {
            return [];
        }
        return namedIn(target, namePart.name).filter(
            (named) => !writtenIn(copy, named),
        );
    }

    /**
     * What a `<collect>` copies as it is made (`madeCopyOf`): each component
     * it collects (`collectedBy`), copied as a tag written with `extend` of
     * it is (`madeCopyOfTarget`): a `<p>` with what is written in it, a
     * graphical component with its labels; and each reference or tag
     * written with `extend` or `copy` it collects, with the copy it makes.
     * So with `$c` in the label of a point in `<p name="q">` and `<p>$q</p>`
     * in what `c` collects from, each copy of `q` makes another (the run
     * time overflowed its stack, review 4). A `<collect>` made a list of
     * values reads no label of a point it collects (`$c` in the label of a
     * point `c` collects is no cycle), but an extend of a point it collects
     * is made with that point's label there (the run time threw), so only
     * those count; a `copy` collected there is no cycle at run time.
     */
    const collectedCopiesOf = new Map<SerializedComponent, MadeCopy[]>();
    function collectedCopies(collect: SerializedComponent): MadeCopy[] {
        const listForm = collectIsListFormAsWritten(
            collect,
            componentInfoObjects,
        );
        const made: MadeCopy[] = [];
        for (const { component: found, copied } of collectedBy(collect)) {
            if (found.componentType === "_copy") {
                // the copy it makes is collected
                const pastes =
                    found.extending !== undefined &&
                    ("CopyAttribute" in found.extending ||
                        "CopyWithStateAttribute" in found.extending);
                if (!(listForm && pastes) && madeCopyOf(found).length > 0) {
                    made.push({ kind: "holder", target: found });
                }
                continue;
            }
            // a list of values made of what is written there reads no
            // label in it (`$c` in the label of a point `c` collects), but
            // one collected in a copy of a tag holding it is made as an
            // extend of it is, label and all (the run time threw)
            const one =
                listForm && !copied
                    ? undefined
                    : madeCopyOfTarget(collect, found);
            if (one) {
                made.push(one);
            }
        }
        return made;
    }

    /**
     * What the `<collect>` `collect` collects, as written: each component
     * of the type it collects in what its `from` names, not in a `<setup>`
     * and not in one already of that type, and each reference or tag
     * written with `extend` or `copy` of that type, whose copy is
     * collected. Through the copies made there of what is written
     * elsewhere (`$g` of a `<group>`, `<section extend="$w"/>`, `$r[1]`,
     * as `from` too) and what a `<collect>` there collects, as it collects
     * from what they make. None for a `<collect>` whose `componentType` is
     * not written as a tag name, or with an `extend`.
     */
    const collectedByOf = new Map<
        SerializedComponent,
        { component: SerializedComponent; copied: boolean }[]
    >();
    function collectedBy(
        collect: SerializedComponent,
    ): { component: SerializedComponent; copied: boolean }[] {
        const known = collectedByOf.get(collect);
        if (known !== undefined) {
            return known;
        }
        // a ring of collects collecting from each other: what is found
        // there is found from the first
        collectedByOf.set(collect, []);
        // each with whether it is collected in a copy of a tag holding it
        // as content (`$g` of a `<graph>`), but for a `copy`, which pastes
        const found: { component: SerializedComponent; copied: boolean }[] = [];
        const typeAttribute = collect.extending
            ? undefined
            : serializedAttributeComponent(collect.attributes?.componentType);
        const collected =
            typeAttribute &&
            typeAttribute.children.every((child) => typeof child === "string")
                ? (typeAttribute.children as string[]).join("").trim()
                : undefined;
        if (
            collected === undefined ||
            !componentInfoObjects.allComponentClasses[collected]
        ) {
            return found;
        }
        const visited = new Set<SerializedComponent>();
        const isCollected = (component: SerializedComponent) => {
            const target =
                component.componentType === "_copy"
                    ? targetOf(component)
                    : undefined;
            const type =
                typeOf(component) ?? (target ? typeOf(target) : undefined);
            return type !== undefined && inherits(type, collected);
        };
        // what is written in `container`, and in what it is a copy of
        function visitContent(container: SerializedComponent, copied: boolean) {
            if (visited.has(container) || inError(container)) {
                // a `<sort>` or `<shuffle>` in error makes nothing
                return;
            }
            visited.add(container);
            if (container.componentType === "collect") {
                // it shows what it collects, which is collected in turn
                for (const item of collectedBy(container)) {
                    if (isCollected(item.component)) {
                        found.push({
                            component: item.component,
                            copied: copied || item.copied,
                        });
                    } else {
                        visitContent(item.component, copied || item.copied);
                    }
                }
                return;
            }
            for (const child of container.children ?? []) {
                if (typeof child === "object" && child !== null) {
                    visit(child, copied);
                }
            }
            if (container.componentType === "_copy") {
                const pastes =
                    container.extending !== undefined &&
                    ("CopyAttribute" in container.extending ||
                        "CopyWithStateAttribute" in container.extending);
                for (const made of madeCopyOf(container)) {
                    if (made.kind === "holder") {
                        const madeType = typeOf(made.target);
                        visitContent(
                            made.target,
                            copied ||
                                (!pastes &&
                                    madeType !== undefined &&
                                    holdsAsContent(madeType)),
                        );
                    }
                }
            }
        }
        function visit(component: SerializedComponent, copied: boolean) {
            if (component.componentType === "setup") {
                return;
            }
            if (isCollected(component)) {
                found.push({ component, copied });
                return;
            }
            visitContent(component, copied);
        }
        // one reference: with more, it collects nothing (`doenet-w0072`)
        const fromReads = componentsOfAttribute(collect.attributes?.from);
        for (const read of fromReads.length === 1 ? fromReads : []) {
            if (read.componentType !== "_copy") {
                continue;
            }
            // what the reference names, or, for one into what a composite
            // makes (`$r[1]`), what that is made from
            const reference = referenceOf(read);
            const target = targetOf(read);
            if (!reference || !target || indexThroughCopy(reference)) {
                continue;
            }
            const path = reference.unresolvedPath ?? [];
            let sources = [target];
            if (path.length > 0) {
                sources = itemsCopied(read, target, path);
                const targetType = typeOf(target);
                if (
                    sources.length === 0 &&
                    path.length === 1 &&
                    !(path[0].index?.length > 0) &&
                    typeof path[0].name === "string" &&
                    targetType !== undefined &&
                    ["conditionalContent", "select"].some((base) =>
                        inherits(targetType, base),
                    )
                ) {
                    // a name its branches declare (`$w` of a `<section
                    // name="w">` in a case), in each branch
                    sources = namedIn(target, path[0].name);
                }
            }
            for (const source of sources) {
                visitContent(source, false);
            }
        }
        collectedByOf.set(collect, found);
        return found;
    }

    /** What `madeCopyOf` gives for `copy`, of `target`. */
    function madeCopyOfTarget(
        copy: SerializedComponent,
        target: SerializedComponent,
    ): MadeCopy | undefined {
        const targetType = typeOf(target);
        if (
            target === copy ||
            targetType === undefined ||
            inError(target) ||
            isReorderedList(target)
        ) {
            // a `<sort>` or `<shuffle>` made a list of values holds values,
            // which a reference to it reads, as of any list (review 6)
            return undefined;
        }
        const pastes =
            copy.extending !== undefined &&
            ("CopyAttribute" in copy.extending ||
                "CopyWithStateAttribute" in copy.extending);
        if (
            holdsAsContent(targetType) ||
            (targetType !== "setup" && isComposite(targetType)) ||
            pastes
        ) {
            if (!holdsAsContent(targetType) && writtenIn(copy, target)) {
                // A copy of a composite or a `copy` of a tag in what it is
                // of meets itself as it is made, which the run time catches
                // at once, or where a value is read reads the value instead
                // (`$g` in the label of a point in `<group name="g">`,
                // `Copy.js`); the values it reads are checked as for any
                // reference.
                return undefined;
            }
            return { kind: "holder", target };
        }
        if (
            inherits(targetType, "_graphical") &&
            (!copy.extending ||
                !("Ref" in copy.extending) ||
                copiesTargetsLabel(copy, target))
        ) {
            return { kind: "labels", target };
        }
        return undefined;
    }

    /**
     * The copies made by copying what is written in `children` and in what
     * they hold (`madeCopyNode`), but in a `<setup>`.
     */
    function copiesMadeIn(
        children: SerializedComponent["children"] | undefined,
    ): number[] {
        const edges: number[] = [];
        const toVisit = [...(children ?? [])];
        while (toVisit.length > 0) {
            const child = toVisit.pop();
            if (
                typeof child !== "object" ||
                child === null ||
                child.componentType === "setup" ||
                inError(child)
            ) {
                continue;
            }
            if (madeCopyOf(child).length > 0) {
                edges.push(madeCopyNode(child.componentIdx));
            }
            toVisit.push(...(child.children ?? []));
        }
        return edges;
    }

    /**
     * The edges from a copy of what is written in `container`
     * (`copiedNode`): to the copies it makes in turn, of each reference or
     * tag written in it that makes one (`copiesMadeIn`), as it copies all
     * that is written in it, and, if `container` is itself a reference
     * (`<p name="w2" extend="$w"/>`), to the copy that makes. So `<p
     * name="q"><point name="a"><label>$q</label></point></p>` holds itself
     * (Doenet/DoenetML#2669 item 5), as it does in a `<graph>` or a
     * `<caption>`, and with `<text>$q</text>`, `$g` of `<group
     * name="g">$q</group>` or `<text copy="$t"/>` of `<text
     * name="t">$q</text>` in that label. To no value: `$q.text` in that
     * label reads no label, nor does `$t` there.
     */
    function copiedEdges(container: SerializedComponent): number[] {
        const edges = copiesMadeIn(container.children);
        if (madeCopyOf(container).length > 0) {
            edges.push(madeCopyNode(container.componentIdx));
        }
        return edges;
    }

    /**
     * The edges from the copy the `_copy` `copy` makes as it is itself
     * copied (`madeCopyNode`): to the copy of the tag it holds as content
     * (`copiedNode`), or to the copies made in the labels it copies.
     */
    function madeCopyEdges(copy: SerializedComponent): number[] {
        return madeCopyOf(copy).flatMap(madeCopyEdgesOf);
    }

    /** The edges of `madeCopyEdges` from one copy `made` it makes. */
    function madeCopyEdgesOf(made: MadeCopy): number[] {
        if (made.kind === "holder") {
            return [copiedNode(made.target.componentIdx)];
        }
        if (made.kind === "items") {
            return itemCopyEdges(made.copy, made.target) ?? [];
        }
        return labelEdges(made.target).flatMap((idx) =>
            copiesMadeIn(componentsByIdx.get(idx)?.children),
        );
    }

    /**
     * The edges from what the composite or list of values `composite` is
     * made from (`madeFromAttributes`): the
     * components in its attributes, but those that only display or style
     * it, and those in the attributes of its branches that decide which is
     * shown (`BRANCH_ATTRIBUTES_READ`).
     */
    function madeFromEdges(composite: SerializedComponent) {
        return attributesReadEdges(composite, false);
    }

    /**
     * The edges from what the count of the composite `composite` is made
     * from (`countNode`): those of what it is made from (`madeFromEdges`)
     * but the attributes that only choose which of its cases is shown, the
     * `condition` of a `<conditionalContent>` and of each `<case>`, and the
     * `selectWeight` of each `<option>` of a `<select>`
     * (`CASE_CHOICE_ATTRIBUTES`, `BRANCH_ATTRIBUTES_READ`). A cycle through
     * one of them can only flip a case, so the number of a section waiting
     * for the composite has no edge to it: the run time settles, reports a
     * loop at the composite, or throws, and the load backstop catches it
     * (DIAGNOSTICS-2.5). A cycle through a count (a `<repeatForSequence>`'s
     * `to`, a `<repeat>`'s `for`, a `<select>`'s `numToSelect`) can run away
     * without throwing, so only this edge stops it.
     */
    function countEdges(composite: SerializedComponent) {
        return attributesReadEdges(composite, true);
    }

    /**
     * The edges of `madeFromEdges`, or, with `countOnly`, of `countEdges`.
     */
    function attributesReadEdges(
        composite: SerializedComponent,
        countOnly: boolean,
    ) {
        const edges: number[] = [];
        const caseChoice = countOnly
            ? (entryFor(
                  Object.entries(CASE_CHOICE_ATTRIBUTES),
                  typeOf(composite),
              ) ?? [])
            : [];
        for (const [name, attribute] of Object.entries(
            composite.attributes ?? {},
        )) {
            const lower = name.toLowerCase();
            if (
                !ATTRIBUTES_NOT_READ.has(lower) &&
                !caseChoice.includes(lower)
            ) {
                edges.push(
                    ...componentsOfAttribute(attribute).map(
                        (component) => component.componentIdx,
                    ),
                );
            }
        }
        if (countOnly) {
            return edges;
        }
        const branchAttributes =
            BRANCH_ATTRIBUTES_READ[composite.componentType] ?? [];
        for (const branch of composite.children ?? []) {
            if (typeof branch === "string") {
                continue;
            }
            for (const [name, attribute] of Object.entries(
                branch.attributes ?? {},
            )) {
                if (branchAttributes.includes(name.toLowerCase())) {
                    edges.push(
                        ...componentsOfAttribute(attribute).map(
                            (component) => component.componentIdx,
                        ),
                    );
                }
            }
        }
        return edges;
    }

    /**
     * The edges from the input `input` to the components in the attributes
     * its value starts from (`INPUTS`).
     */
    function inputEdges(input: SerializedComponent) {
        const read = entryFor(INPUTS, input.componentType)?.attributes ?? [];
        const readingOneEntry =
            INPUTS_READING_ONE_ENTRY[input.componentType.toLowerCase()] ?? [];
        const edges: number[] = [];
        for (const [name, attribute] of Object.entries(
            input.attributes ?? {},
        )) {
            if (read.includes(name.toLowerCase())) {
                const readsOneEntry = readingOneEntry.includes(
                    name.toLowerCase(),
                );
                for (const component of componentsOfAttribute(attribute)) {
                    edges.push(component.componentIdx);
                    if (readsOneEntry) {
                        inputStartEdges.add(
                            `${input.componentIdx}>${component.componentIdx}`,
                        );
                    }
                }
            }
        }
        return edges;
    }

    /**
     * Whether `reference` has an index that the resolver took through a
     * component a reference makes (`$h[1]` in `<group extend="$g"
     * name="h">`): it resolves to what is written in that component, but
     * when the document runs it names one of what the copy makes, decided
     * then, so it is not an edge.
     */
    function indexThroughCopy(reference: {
        originalPath?: any[];
        nodesInResolvedPath?: number[];
    }) {
        const hasIndex = reference.originalPath?.some(
            (part: any) => part.index?.length > 0,
        );
        return Boolean(
            hasIndex &&
            reference.nodesInResolvedPath
                ?.slice(1, -1)
                .some(
                    (idx) =>
                        copiesByCreatedIdx.has(idx) ||
                        componentsByIdx.get(idx)?.componentType === "_copy",
                ),
        );
    }

    /**
     * The property `name` of a component of type `componentType`, in lower
     * case, as the public state variable an alias or an entry of an array
     * (`selectedIndex`, of `selectedIndices`) is of.
     */
    function propertyNamed(componentType: string, name: string) {
        let lower = name.toLowerCase();
        const info =
            componentInfoObjects.publicStateVariableInfo[componentType];
        for (const [alias, { target }] of Object.entries(
            info?.aliases ?? {},
        ) as [string, { target: string }][]) {
            if (alias.toLowerCase() === lower) {
                // `selectedIndex` is `selectedIndex1`, an entry
                lower = target.toLowerCase();
                break;
            }
        }
        // an entry of an array (`selectedIndex`, `selectedIndex2`)
        for (const [prefix, { arrayVariableName }] of Object.entries(
            info?.arrayEntryPrefixes ?? {},
        ) as [string, { arrayVariableName: string }][]) {
            const rest = lower.slice(prefix.length);
            if (
                lower.startsWith(prefix.toLowerCase()) &&
                /^[0-9_]*$/.test(rest)
            ) {
                return arrayVariableName.toLowerCase();
            }
        }
        return lower;
    }

    /**
     * The edges for the reference `from` that names `target` with `path`
     * left after it (`null` for the whole of it): what it reads there, as
     * listed in the comment at the top.
     *
     * With `forExpansion`, what a copy of it waits for to expand
     * (`expansionEdges`), not the value of a component it names, which is
     * copied whole (`$r[1]` of a `<repeatForSequence>` whose `<p>` shows
     * `$s.sectionNumber`, before `s`, is no cycle): the expansion of a
     * composite it names or indexes and of the composites in the item
     * (`compositesExpandedIn`), or of those a numbering would wait for in a
     * component that is no composite. A property it names is read as for
     * its value.
     */
    function readEdges(
        from: SerializedComponent,
        target: SerializedComponent,
        path: any[] | null,
        forExpansion = false,
    ): number[] {
        if (path === null || path.length === 0) {
            if (!forExpansion) {
                return [target.componentIdx];
            }
            // copied as a reference to it is: a composite, once it and the
            // composites it shows have expanded (`$r[1].q` of a `<group
            // name="q">` in the template)
            return isComposite(target.componentType)
                ? [
                      expansionNode(target.componentIdx),
                      ...compositesExpandedIn(
                          target.children ?? [],
                          componentInfoObjects,
                          from,
                      ).map((found) => expansionNode(found.componentIdx)),
                  ]
                : compositesWaitedForIn([target], componentInfoObjects).map(
                      (found) => expansionNode(found.componentIdx),
                  );
        }
        const targetType = typeOf(target);
        if (targetType === undefined) {
            return [];
        }
        let numIndices = 0;
        while (
            numIndices < path.length &&
            path[numIndices].name === "" &&
            path[numIndices].index?.length > 0
        ) {
            numIndices++;
        }
        const indices = path.slice(0, numIndices);
        const literal = literalIndices(indices);
        const listForm =
            target.componentType === "collect" &&
            collectIsListFormAsWritten(target, componentInfoObjects);
        if (numIndices === path.length) {
            if (VALUE_LISTS.some((base) => inherits(targetType, base))) {
                // An index written as a number reads its entry and what
                // decides where it is (NAMES-1.7), wherever the index is written:
                // so `<booleanList name="l">true $l[1]</booleanList>` is
                // valid, and so is `$l[5]` there, a blank entry, as every
                // entry is one. Otherwise (`$l[$i]`, or a list
                // `entryReadEdges` gives no edges for), the whole list, but
                // for the `<textList>` index below. An
                // index into a `<textList>` or `<booleanList>` is held to the
                // same rule as one into a `<mathList>`: one in an entry of
                // its own (`<text>$t[3]</text>`), in a list holding a
                // `<sequence>`, reads every child when the document runs
                // unless it names a piece of text before the sequence, after
                // children each one entry, so it is a cycle there too
                // (Doenet/DoenetML#2699 item 1).
                const oneLiteralIndex =
                    literal && path.length === 1 && path[0].index.length === 1;
                const entryEdges = oneLiteralIndex
                    ? entryReadEdges(
                          target,
                          Number(path[0].index[0].value.join("")),
                      )
                    : undefined;
                if (entryEdges !== undefined) {
                    return entryEdges;
                }
                if (
                    !oneLiteralIndex &&
                    ["textList", "booleanList"].some((base) =>
                        inherits(targetType, base),
                    ) &&
                    parentOf.get(from.componentIdx) !== target
                ) {
                    // An index into a `<textList>` or `<booleanList>` not
                    // written as one number (`$t[$n]`, `$t[2][1]`), and not
                    // itself a child of the list, reads one entry when the
                    // document runs, so `<text name="x">$t[$n]</text>` is
                    // valid beside `<textList name="t"><text>$x</text>
                    // b</textList>` when `n` is 2. Which entry is decided only
                    // then, so this is no edge; the cycle when `n` is 1 is
                    // found when it is reached (DIAGNOSTICS-2.5: a missed edge, not a
                    // false `e0005`).
                    return [];
                }
                if (
                    ["mathList", "numberList"].some((base) =>
                        inherits(targetType, base),
                    )
                ) {
                    // A `<mathInput>`'s `prefill` reading one entry of a
                    // `<textList>` reads every child when the document runs
                    // (`<textList name="t"><text>$mi</text> <sequence
                    // type="letters"/></textList>` with `prefill="$t[2]"` is a
                    // cycle), so only these are marked
                    // (`INPUTS_READING_ONE_ENTRY`).
                    listIndexEdges.add(
                        `${from.componentIdx}>${target.componentIdx}`,
                    );
                }
                return [target.componentIdx];
            }
            if (inherits(targetType, "math")) {
                // reads the whole value
                return [target.componentIdx];
            }
            if (listForm) {
                // its values, as one list, made from what it collects from
                return [target.componentIdx];
            }
            if (
                target.componentType !== "_copy" &&
                madeFromAttributes(targetType)
            ) {
                // One of what it makes, made from its attributes, and, for
                // an index written as a number, from what is written in it
                // (`$r[1]` in the template of `<repeat name="r">`, which
                // holds itself in its first iteration). An index that is not
                // a number names one decided when the document runs: in a
                // template, `$r[$i - 1]` names the one before. A copy of it
                // waits for it to expand and, for an iteration of a repeat
                // or an option of a `<select>`, for the composites the item
                // shows, not for its value.
                if (forExpansion) {
                    return [
                        expansionNode(target.componentIdx),
                        ...(ITEMS_OF_TEMPLATES.has(targetType)
                            ? compositesExpandedIn(
                                  target.children ?? [],
                                  componentInfoObjects,
                                  from,
                              ).map((found) =>
                                  expansionNode(found.componentIdx),
                              )
                            : []),
                    ];
                }
                return literal
                    ? [target.componentIdx]
                    : [madeFromNode(target.componentIdx)];
            }
            return [];
        }
        if (numIndices > 0) {
            if (listForm) {
                return [target.componentIdx];
            }
            if (
                target.componentType !== "_copy" &&
                madeFromAttributes(targetType)
            ) {
                // A name in one of what it makes (`$r[1].v`), which it makes
                // from its attributes, and, for an index written as a number,
                // what the name names in what is written in it, the item
                // being made from it (`$r[1].m` in `m` in the template of
                // `<repeat name="r">`).
                const edges = [
                    forExpansion
                        ? countNode(target.componentIdx)
                        : madeFromNode(target.componentIdx),
                ];
                const [namePart, ...rest] = path.slice(numIndices);
                const named =
                    literal && typeof namePart?.name === "string"
                        ? namedIn(target, namePart.name)
                        : [];
                for (const component of named) {
                    edges.push(
                        ...readEdges(
                            from,
                            component,
                            namePart.index?.length > 0
                                ? [{ name: "", index: namePart.index }, ...rest]
                                : rest,
                            forExpansion,
                        ),
                    );
                }
                return edges;
            }
            return [];
        }
        const [first, ...rest] = path;
        if (
            typeof first?.name !== "string" ||
            first.name === "" ||
            rest.length > 0
        ) {
            return [];
        }
        const property = propertyNamed(targetType, first.name);
        if (
            inherits(targetType, "_sectioningComponent") &&
            NUMBER_PROPERTIES.has(property)
        ) {
            if (!sectionNumberEdgesOn) {
                return [];
            }
            // its number, which waits for the composites before it that may
            // make a section to expand, not for the values of what they make
            // (#2614 item 2)
            return compositesNumberingWaitsFor({
                section: target,
                parentOf,
                componentInfoObjects,
            }).map((composite) => expansionNode(composite.componentIdx));
        }
        const settingAttribute =
            property === "hidden"
                ? "hide"
                : property === "fixed" || property === "fixLocation"
                  ? property
                  : undefined;
        if (settingAttribute !== undefined && !forExpansion) {
            // whether it is hidden: its own `hide`, and whether what it is
            // written in is hidden, so the `hide` of each component it is
            // in (`hidden` in `BaseComponent.js`). `<group name="g"
            // hide="$g.hidden">` and `<number name="n" hide="$n.hidden">` in
            // it are each a cycle (Doenet/DoenetML#2643 item 10). Whether it
            // is fixed, or its location is, the same way: its own `fixed`
            // (or `fixLocation`) and that of each component it is written in
            // (`addContextAttributeDefinitions` in `contextAttribute.js`),
            // so `<group name="g" fixed="$g.fixed">` and `<number name="n"
            // fixed="$n.fixed">` in it are each a cycle too
            // (Doenet/DoenetML#2654 item 2).
            const edges: number[] = [];
            for (
                let hiding: SerializedComponent | undefined = target;
                hiding;
                hiding = parentOf.get(hiding.componentIdx)
            ) {
                const hidingType = typeOf(hiding);
                if (
                    hidingType !== undefined &&
                    !isComposite(hidingType) &&
                    componentInfoObjects.publicStateVariableInfo[hidingType]
                        ?.stateVariableDescriptions &&
                    !(
                        property in
                        componentInfoObjects.publicStateVariableInfo[hidingType]
                            .stateVariableDescriptions
                    )
                ) {
                    // one whose `hidden` is its own, reading neither its
                    // `hide` nor what it is in (a `<controlVectors>`, always
                    // hidden): what is in it reads no further
                    break;
                }
                for (const [name, attribute] of Object.entries(
                    hiding.attributes ?? {},
                )) {
                    if (name.toLowerCase() === settingAttribute.toLowerCase()) {
                        edges.push(
                            ...componentsOfAttribute(attribute).map(
                                (component) => component.componentIdx,
                            ),
                        );
                    }
                }
            }
            return edges;
        }
        if (
            entryFor(PROPERTIES_READ, targetType)?.includes(property) ||
            entryFor(ATTRIBUTES_READ, targetType)?.properties.includes(
                property,
            ) ||
            (target.componentType !== "_copy" &&
                entryFor(INPUTS, targetType)?.properties.includes(property))
        ) {
            return [target.componentIdx];
        }
        if (
            target.componentType !== "_copy" &&
            inherits(targetType, "answer") &&
            ANSWER_PROPERTIES_READ.includes(property)
        ) {
            return [responsesNode(target.componentIdx)];
        }
        return [];
    }

    function edgesOf(component: SerializedComponent): number[] {
        const type = component.componentType;
        if (type === "_copy") {
            if (
                typeof component.doenetAttributes?.typeChangeAtLoad === "object"
            ) {
                // an error already, which reads nothing
                return [];
            }
            const edges: number[] = [];
            const reference = referenceOf(component);
            // what it names is read from its index
            edges.push(
                ...indexComponents(reference?.unresolvedPath).map(
                    (index) => index.componentIdx,
                ),
            );
            const branchRead = branchReads.get(component);
            const target = targetOf(component);
            if (branchRead) {
                // a name the branches declare: which branch is shown, decided
                // by the attributes of the container and its branches (a
                // case's `condition` reading `$cc.x` is a cycle), and what it
                // names in each
                const container = componentsByIdx.get(branchRead.container);
                if (container && madeFromAttributes(container.componentType)) {
                    edges.push(madeFromNode(branchRead.container));
                }
                for (const idx of branchRead.named) {
                    const named = nodeFor(idx);
                    if (named) {
                        edges.push(
                            ...readEdges(
                                component,
                                named,
                                branchRead.rest.length > 0
                                    ? branchRead.rest
                                    : null,
                            ),
                        );
                    }
                }
            } else if (target === component) {
                // made from itself (`<math name="z" extend="$z"/>`), whatever
                // the path: `<group name="g" extend="$g.x"/>` reads what it
                // makes too
                edges.push(component.componentIdx);
            } else if (target && !indexThroughCopy(reference!)) {
                edges.push(
                    ...readEdges(component, target, reference!.unresolvedPath),
                );
                // A copy of a graphical component, its label too, makes
                // the copies in that label apart from values
                // (`madeCopyNode`): `$P` in a `<p>` in the `<label>` of `P`
                // holds itself, though as the value of the label it does
                // not (#1384), and what reads the value of the `<p>` reads
                // no label.
            }
            const written = writtenType(component);
            if (
                written !== undefined &&
                (readsChildren(written) ||
                    (isComposite(written) &&
                        (!(component.extending as any)?.ExtendAttribute ||
                            written === "group" ||
                            written === "module")))
            ) {
                // what is written in it is part of what it makes; an extend
                // of a composite that makes its own content (a `<repeat>`)
                // makes nothing of what is written in it, which is an error
                // of its own (`doenet-e0057`)
                edges.push(...childEdges(component));
            }
            return edges;
        }
        if (type === "setup") {
            // makes nothing, so `$s` of a `<setup name="s">` reads nothing of
            // what is written in it; what is in it is still checked
            return [];
        }
        if (madeFromAttributes(type)) {
            return [
                ...(isComposite(type) ? childEdges(component) : []),
                madeFromNode(component.componentIdx),
            ];
        }
        if (isComposite(type)) {
            if (collectIsListFormAsWritten(component, componentInfoObjects)) {
                // A list of the values of what it collects from, which reads
                // them all: in what it collects from, it reads itself.
                return [
                    ...childEdges(component),
                    ...attributeEdges(component, ["from"]),
                ];
            }
            return childEdges(component);
        }
        if (entryFor(INPUTS, type)) {
            return inputEdges(component);
        }
        const edges: number[] = [];
        if (
            type === "case" ||
            type === "option" ||
            ["award", "considerAsResponses"].some((base) =>
                inherits(type, base),
            ) ||
            readsChildren(type)
        ) {
            edges.push(...childEdges(component));
        }
        edges.push(...attributesReadEdgesOf(component));
        return edges;
    }

    /**
     * The edges from the expansion of the composite (or the reference
     * written as a container a numbering passes through) `composite`
     * (`expansionNode`): to what its count is made from (`countNode`), to the
     * components in the index of a reference and to the expansion of what it
     * is of, and to the expansion of each composite written in it that a
     * numbering would wait for (`compositesWaitedForIn`); for a `<collect>`,
     * to the expansion of what it collects from. Not to the values
     * of what is written in it, which the number of a section after it does
     * not read: a reference to the section's number in a section a
     * `<repeat>` before it makes is no cycle (#2614 item 2). A reference to
     * a name the branches declare, to a property or to itself is read as
     * for its value.
     */
    function expansionEdges(composite: SerializedComponent): number[] {
        const type = composite.componentType;
        const edges: number[] = [];
        if (type === "_copy") {
            if (
                typeof composite.doenetAttributes?.typeChangeAtLoad === "object"
            ) {
                return [];
            }
            const reference = referenceOf(composite);
            const target = targetOf(composite);
            if (target === composite) {
                return edgesOf(composite);
            }
            const branchRead = branchReads.get(composite);
            if (branchRead) {
                // A name the branches of a `<conditionalContent>` or the
                // options of a `<select>` declare (`$cc.q`, `$sel[1].q`): it
                // is copied once the container has expanded, which reads what
                // decides the branch shown, and what it names in each branch
                // is read as a path is, by its expansion, not its value. So
                // `$cc.q` before `s`, of a `<p name="q">` that shows
                // `$s.sectionNumber`, is no cycle.
                edges.push(
                    ...indexComponents(reference?.unresolvedPath).map(
                        (index) => index.componentIdx,
                    ),
                    expansionNode(branchRead.container),
                );
                for (const idx of branchRead.named) {
                    const named = nodeFor(idx);
                    if (named) {
                        edges.push(
                            ...readEdges(
                                composite,
                                named,
                                branchRead.rest.length > 0
                                    ? branchRead.rest
                                    : null,
                                true,
                            ),
                        );
                    }
                }
                return edges;
            }
            edges.push(
                ...indexComponents(reference?.unresolvedPath).map(
                    (index) => index.componentIdx,
                ),
            );
            if (target && !indexThroughCopy(reference!)) {
                if (reference!.unresolvedPath?.length) {
                    edges.push(
                        ...readEdges(
                            composite,
                            target,
                            reference!.unresolvedPath,
                            true,
                        ),
                    );
                    // A path into a composite (`$r[1]`, `$cc.hidden`) is
                    // read once it has expanded, whether or not it may make
                    // a section: the reference waits for it.
                    if (isComposite(target.componentType)) {
                        edges.push(expansionNode(target.componentIdx));
                    }
                }
                // a composite, or a container a numbering passes through,
                // copied with what is written in it
                edges.push(
                    ...compositesWaitedForIn(
                        [target],
                        componentInfoObjects,
                    ).map((found) => expansionNode(found.componentIdx)),
                );
            }
            const written = writtenType(composite);
            if (written !== undefined && madeFromAttributes(written)) {
                edges.push(countNode(composite.componentIdx));
            }
        } else if (madeFromAttributes(type)) {
            edges.push(countNode(composite.componentIdx));
        } else if (
            collectIsListFormAsWritten(composite, componentInfoObjects)
        ) {
            return edgesOf(composite);
        } else if (type === "collect") {
            // It waits for what it collects from to expand: to the
            // expansion of the reference in its `from` and of what that
            // names, a composite (`$r` of a `<repeatForSequence>`) or not
            // (`$g` of a `<group>`, whose own expansion is to the composites
            // in it). It reads its other attributes (`componentType`,
            // `maxNumber`), and shows nothing written in it.
            for (const [name, attribute] of Object.entries(
                composite.attributes ?? {},
            )) {
                for (const read of componentsOfAttribute(attribute)) {
                    if (name.toLowerCase() !== "from") {
                        edges.push(read.componentIdx);
                        continue;
                    }
                    edges.push(expansionNode(read.componentIdx));
                    const target =
                        read.componentType === "_copy"
                            ? targetOf(read)
                            : undefined;
                    if (target) {
                        edges.push(expansionNode(target.componentIdx));
                    }
                }
            }
            return edges;
        }
        edges.push(
            ...compositesWaitedForIn(
                composite.children ?? [],
                componentInfoObjects,
            ).map((found) => expansionNode(found.componentIdx)),
        );
        return edges;
    }

    const edgesByIdx = new Map<number, number[]>();
    const onCycle = new Set<number>();
    // what a copy makes as it is copied is reached by no value, so each is
    // a start of the search (`madeCopyNode`)
    const madeCopyStarts: number[] = [];
    for (const [idx, component] of componentsByIdx) {
        if (madeCopyOf(component).length > 0) {
            madeCopyStarts.push(madeCopyNode(idx));
        }
    }

    function edges(idx: number) {
        let result = edgesByIdx.get(idx);
        if (result === undefined) {
            if (idx <= -MADE_COPY) {
                const copy = componentsByIdx.get(-idx - MADE_COPY);
                result = copy ? madeCopyEdges(copy) : [];
            } else if (idx <= -COPIED) {
                const container = componentsByIdx.get(-idx - COPIED);
                result = container ? copiedEdges(container) : [];
            } else if (idx <= -COUNT) {
                const composite = componentsByIdx.get(-idx - COUNT);
                result = composite ? countEdges(composite) : [];
            } else if (idx <= -EXPANSION) {
                const composite = componentsByIdx.get(-idx - EXPANSION);
                result = composite ? expansionEdges(composite) : [];
            } else if (idx <= -RESPONSES) {
                const answer = componentsByIdx.get(-idx - RESPONSES);
                result = answer ? responsesEdges(answer) : [];
            } else if (idx < 0) {
                const composite = componentsByIdx.get(-idx - 1);
                result = composite ? madeFromEdges(composite) : [];
            } else {
                const component = componentsByIdx.get(idx);
                result = component ? edgesOf(component) : [];
            }
            edgesByIdx.set(idx, result);
        }
        return result;
    }

    /**
     * Add to `onCycle` each node on a cycle of the graph without the edges
     * in `left`. Strongly connected parts (Tarjan), iteratively, as a
     * document can be deeper than the stack.
     */
    function findCycles(left: Set<string>) {
        const index = new Map<number, number>();
        const lowLink = new Map<number, number>();
        const onStack = new Set<number>();
        const stack: number[] = [];
        let nextIndex = 0;
        function outOf(idx: number) {
            const out: number[] = [];
            for (const next of edges(idx)) {
                const key = `${idx}>${next}`;
                if (!left.has(key)) {
                    out.push(next);
                }
            }
            return out;
        }

        for (const start of [...componentsByIdx.keys(), ...madeCopyStarts]) {
            if (index.has(start)) {
                continue;
            }
            const work: { idx: number; edge: number; out: number[] }[] = [
                { idx: start, edge: 0, out: outOf(start) },
            ];
            index.set(start, nextIndex);
            lowLink.set(start, nextIndex);
            nextIndex++;
            stack.push(start);
            onStack.add(start);

            while (work.length > 0) {
                const frame = work[work.length - 1];
                const out = frame.out;
                if (frame.edge < out.length) {
                    const next = out[frame.edge++];
                    if (!index.has(next)) {
                        index.set(next, nextIndex);
                        lowLink.set(next, nextIndex);
                        nextIndex++;
                        stack.push(next);
                        onStack.add(next);
                        work.push({ idx: next, edge: 0, out: outOf(next) });
                    } else if (onStack.has(next)) {
                        lowLink.set(
                            frame.idx,
                            Math.min(lowLink.get(frame.idx)!, index.get(next)!),
                        );
                    }
                    continue;
                }
                work.pop();
                if (work.length > 0) {
                    const parent = work[work.length - 1].idx;
                    lowLink.set(
                        parent,
                        Math.min(lowLink.get(parent)!, lowLink.get(frame.idx)!),
                    );
                }
                if (lowLink.get(frame.idx) === index.get(frame.idx)) {
                    const part: number[] = [];
                    let member: number;
                    do {
                        member = stack.pop()!;
                        onStack.delete(member);
                        part.push(member);
                    } while (member !== frame.idx);
                    if (part.length > 1 || out.includes(frame.idx)) {
                        part.forEach((idx) => onCycle.add(idx));
                    }
                }
            }
        }
    }

    // A cycle through both an attribute of an input of
    // `INPUTS_READING_ONE_ENTRY` and an index into the whole of a
    // `<mathList>` or a `<numberList>` is not one, so the cycles are those of
    // the graph without the one kind of edge, or without the other. Each
    // node's edges are marked as they are made, before they are searched,
    // and all are made by the first search, which reaches every node. An
    // index written as a number reads its entry and what decides where it is
    // (`entryReadEdges`), so through an input it is a cycle only when it is one
    // (`prefill="$l[2]"` of `<mathList name="l">1 $mi</mathList>`).
    findCycles(inputStartEdges);
    if (inputStartEdges.size > 0) {
        findCycles(listIndexEdges);
    }
    // the reference or tag making a copy is on a cycle through the copies
    // it makes (`madeCopyNode`); a `<collect>` making one is reported too,
    // though it is no `_copy`, as a cycle of collects has no other
    const collectsOnCycle = new Set<number>();
    for (const idx of [...onCycle]) {
        if (idx <= -MADE_COPY) {
            onCycle.add(-idx - MADE_COPY);
            if (
                componentsByIdx.get(-idx - MADE_COPY)?.componentType ===
                "collect"
            ) {
                collectsOnCycle.add(-idx - MADE_COPY);
            }
        }
    }

    // What a load that stopped on a circular dependency blamed (DIAGNOSTICS-2.5). First,
    // a reference to the number of a section on the cycle, itself on the
    // cycle or written in an attribute of a node on it, the first in
    // document order (DIAGNOSTICS-2.5's rule 1): one written in an attribute
    // (`hide="$s.sectionNumber=1"`) is compiled into an expression after this
    // check, so the run time's cycle names the component it is in, not it.
    // Else the node blamed, or, if it is no
    // reference, the first reference written in it, to it or to another node
    // on the cycle, which is where the author wrote the cycle (`$P.x` in
    // `<point name="P">($P.x+1, 2)</point>`, DIAGNOSTICS-2.4). The first written in
    // the most other nodes on the cycle is chosen: with that point in a
    // `<repeatForSequence>` blamed, after a `<p>$P.y</p>`, `$P.y` is to the
    // point but not on the cycle, and making it the error would leave the
    // cycle unbroken.
    const forcedCycleMembers = new Set<number>();
    for (const loadCycle of loadCycles) {
        const blamed = componentsByIdx.get(loadCycle.blamed);
        const toNumber = referenceToNumberOnCycle(
            loadCycle.onCycle,
            loadCycle.variablesOnCycle,
        );
        if (toNumber) {
            forcedCycleMembers.add(toNumber.componentIdx);
            loadCycle.made = toNumber.componentIdx;
        } else if (blamed) {
            let chosen = blamed;
            if (blamed.componentType !== "_copy") {
                const written: {
                    copy: SerializedComponent;
                    depth: number;
                }[] = [];
                const otherOnCycle = new Set(loadCycle.onCycle);
                otherOnCycle.delete(blamed.componentIdx);
                gatherCopiesIn(blamed, otherOnCycle, written);
                const toCycle = written.filter(({ copy }) => {
                    const target = targetOf(copy);
                    return (
                        target !== undefined &&
                        loadCycle.onCycle.has(target.componentIdx)
                    );
                });
                // the first of the deepest, in document order
                const deepest = toCycle.reduce<
                    (typeof toCycle)[number] | undefined
                >(
                    (best, one) =>
                        best === undefined || one.depth > best.depth
                            ? one
                            : best,
                    undefined,
                );
                chosen = deepest?.copy ?? blamed;
            }
            forcedCycleMembers.add(chosen.componentIdx);
            loadCycle.made = chosen.componentIdx;
        }
    }

    // In document order, so the errors are reported in the order written.
    // The type each names is read before any is made an `_error`, so that it
    // does not depend on that order.
    const members: [SerializedComponent, string | undefined][] = [];
    for (const [idx, component] of componentsByIdx) {
        if (
            !forcedCycleMembers.has(idx) &&
            !collectsOnCycle.has(idx) &&
            (!onCycle.has(idx) || component.componentType !== "_copy")
        ) {
            continue;
        }
        // for a name the branches declare, the type of what it names there,
        // not the container
        const branchNamed = branchReads.get(component)?.named[0];
        const target =
            branchNamed !== undefined
                ? nodeFor(branchNamed)
                : targetOf(component);
        // a typed list made from a `<list>` is named as written (DIAGNOSTICS-2.2)
        const named = target
            ? target.componentType === "_copy"
                ? typeOf(target)
                : writtenComponentType(target)
            : undefined;
        // a reference in an index (`$n` in `$l[$n]`) is made an `<integer>`,
        // a tag the author did not write (#1919), so it names the type of
        // what it is of
        members.push([
            component,
            component.componentType !== "_copy"
                ? writtenComponentType(component)
                : component.doenetAttributes?.isIndex
                  ? (named ?? writtenType(component))
                  : (writtenType(component) ?? named),
        ]);
    }
    const diagnostics: DiagnosticRecord[] = [];
    for (const [component, componentType] of members) {
        const diagnostic = codedDiagnostic({
            type: "error",
            code: "doenet-e0005",
            args: { componentType: componentType ?? "none" },
            position: component.position,
            sourceDoc: component.sourceDoc,
        });
        diagnostics.push(diagnostic);
        for (const errorComponent of [
            component,
            ...(sameIdx.get(component.componentIdx) ?? []),
        ] as any[]) {
            errorComponent.componentType = "_error";
            errorComponent.state = errorComponentState(
                diagnostic.message,
                diagnostic,
            );
            errorComponent.attributes = {};
            errorComponent.children = [];
            errorComponent.doenetAttributes = {};
            delete errorComponent.extending;
        }
    }
    return diagnostics;
}
