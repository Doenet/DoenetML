import React from "react";
import { Label } from "./doenet/label";
import type { GraphRenderers } from "./graph-renderers";
import { graphRenderers, loadGraphRenderers } from "./load-graph-renderers";
import { lazyRenderer, registerLazyTags } from "./lazy-renderers";
import { setMayTypesetTags } from "../lazy-mathjax";
import {
    loadPrefigureRenderers,
    prefigureRenderers,
} from "./load-prefigure-renderers";
import { BasicComponent, BasicComponentWithPassthroughChildren } from "./types";
import {
    Answer,
    Document,
    M,
    MathRow,
    P,
    PointInText,
    Problem,
    Division,
    Text,
    TextValue,
    TextInput,
    Number,
    Boolean,
    Title,
    _Fragment,
    Xref,
    Ol,
    Li,
    Ul,
    C,
    Feedback,
    Figure,
    Footnote,
    _Omit,
    _PassThroughWithTag,
    Angle,
    Q,
    Tag,
    Sq,
    TagC,
    BooleanInput,
    BlockQuote,
    AsList,
    // markup-text group
    Lorem,
    OrbitalDiagram,
    Button,
    Table,
    Tabular,
    Cell,
    Row,
    Hint,
    NumberInput,
    Ref,
    SideBySide,
    Slider,
    Solution,
    Stack,
    FractionInput,
    MatrixInput,
    Image,
    Embed,
    Spreadsheet,
    TabularOrSpreadsheet,
    Insert,
    Delete,
    // inputs viewer group
    // pretzel viewer group
    Pretzel,
    PretzelResponse,
    // parsons viewer group
    // structure viewer group
    Paginator,
    PaginatorControls,
    AnimateFromSequence,
    // graph-regions viewer group
    // values viewer group
    OrbitalDiagramInput,
} from "./doenet";

/** The graph renderer `name`, once the graph renderers have loaded. */
function fromGraphRenderers(name: keyof GraphRenderers): BasicComponent<any> {
    function FromGraphRenderers(
        props: React.ComponentProps<BasicComponent<any>>,
    ) {
        const Component = (graphRenderers() ?? React.use(loadGraphRenderers()))[
            name
        ] as BasicComponent<any>;
        return React.createElement(Component, props);
    }
    FromGraphRenderers.displayName = name;
    return FromGraphRenderers;
}

// In chunks of their own, loaded for a document that may draw them
// (`lazy-renderers.ts`), as are the map's other `lazyRenderer` entries.
// MathQuill: an `<answer>` with no input of its own makes one, and a
// `<matrixInput>` draws one in each cell.
const MathInput = lazyRenderer(
    "MathInput",
    () => import("./doenet/math-input"),
    {
        alsoFor: ["answer", "matrixInput"],
    },
);
// react-select: an `<answer>` with choices makes one.
const ChoiceInput = lazyRenderer(
    "ChoiceInput",
    () => import("./doenet/choice-input"),
    { alsoFor: ["answer"] },
);

const GraphRenderer = fromGraphRenderers("Graph");
/** A graph, behind the boundary its renderers load at. */
function LazyGraph(props: React.ComponentProps<BasicComponent<any>>) {
    return React.createElement(
        React.Suspense,
        { fallback: null },
        React.createElement(GraphRenderer, props),
    );
}
/** The PreFigure renderer `name` (`doenet/prefigure.tsx`), a chunk of its
 * own loaded only by a page that draws a PreFigure graph or a chart,
 * behind a boundary of its own while it loads. */
function fromPrefigureRenderers(
    name: "PrefigureGraph" | "PrefigureChart",
): BasicComponent<any> {
    function FromPrefigureRenderers(
        props: React.ComponentProps<BasicComponent<any>>,
    ) {
        const Component = (prefigureRenderers() ??
            React.use(loadPrefigureRenderers()))[name];
        return React.createElement(Component, props);
    }
    FromPrefigureRenderers.displayName = name;
    return function Lazy(props: React.ComponentProps<BasicComponent<any>>) {
        return React.createElement(
            React.Suspense,
            { fallback: null },
            React.createElement(FromPrefigureRenderers, props),
        );
    };
}
const PrefigureGraph = fromPrefigureRenderers("PrefigureGraph");
/** A graph: drawn by PreFigure with `renderer="prefigure"`, as
 * `DoenetViewer` draws it, else on a JSXGraph board. */
function GraphOrPrefigure(props: React.ComponentProps<BasicComponent<any>>) {
    return props.node.data.props.renderer === "prefigure"
        ? PrefigureGraph(props)
        : LazyGraph(props);
}
/** A chart, drawn by PreFigure, as `DoenetViewer` draws it. */
const LazyChart = fromPrefigureRenderers("PrefigureChart");
const GraphInGraph = fromGraphRenderers("GraphInGraph");
const BooleanInputInGraph = fromGraphRenderers("BooleanInputInGraph");
const ButtonInGraph = fromGraphRenderers("ButtonInGraph");
const ChoiceInputInGraph = fromGraphRenderers("ChoiceInputInGraph");
const MathInputInGraph = fromGraphRenderers("MathInputInGraph");
const NumberInputInGraph = fromGraphRenderers("NumberInputInGraph");
const SliderInGraph = fromGraphRenderers("SliderInGraph");
const TextInputInGraph = fromGraphRenderers("TextInputInGraph");
const PaginatorControlsInGraph = fromGraphRenderers("PaginatorControlsInGraph");
const AngleInGraph = fromGraphRenderers("AngleInGraph");
const CircleInGraph = fromGraphRenderers("CircleInGraph");
const CobwebPolylineInGraph = fromGraphRenderers("CobwebPolylineInGraph");
const FieldInGraph = fromGraphRenderers("FieldInGraph");
const ImageInGraph = fromGraphRenderers("ImageInGraph");
const LegendInGraph = fromGraphRenderers("LegendInGraph");
const LineInGraph = fromGraphRenderers("LineInGraph");
const LineSegmentInGraph = fromGraphRenderers("LineSegmentInGraph");
const PegboardInGraph = fromGraphRenderers("PegboardInGraph");
const PointInGraph = fromGraphRenderers("PointInGraph");
const PolygonInGraph = fromGraphRenderers("PolygonInGraph");
const PolylineInGraph = fromGraphRenderers("PolylineInGraph");
const RayInGraph = fromGraphRenderers("RayInGraph");
const RegionInGraph = fromGraphRenderers("RegionInGraph");
const ValueInGraph = fromGraphRenderers("ValueInGraph");
const VectorInGraph = fromGraphRenderers("VectorInGraph");

export type CommonProps = {
    monitorVisibility?: boolean;
};
export type Component = {
    // At this point, we don't care about the type of the data prop
    // The component author should make sure it's correct.
    // TODO: Can we make this a union of all possible data props?
    component: BasicComponent<any>;
    passthroughChildren?: false;
} & CommonProps;
export type ComponentWithPassthroughChildren = {
    component: BasicComponentWithPassthroughChildren<any>;
    passthroughChildren: true;
} & CommonProps;

export type RendererObject = Record<
    string | symbol,
    Component | ComponentWithPassthroughChildren
>;

const NoProcessingConverter: ComponentWithPassthroughChildren = {
    component: _PassThroughWithTag,
    passthroughChildren: true,
};
const PassThroughWithoutTagConverter: ComponentWithPassthroughChildren = {
    component: _Fragment,
    passthroughChildren: true,
};
const OmitElementConverter: Component = {
    component: _Omit,
};

/**
 * Pass through the element and all its children, but render it under a
 * different HTML tag name.
 */
function passThroughWithRenamedTag(
    newTagName: string,
): ComponentWithPassthroughChildren {
    return {
        component: ({ ...args }) => {
            const { node, ...rest } = args;
            const newNode = { ...node, name: newTagName };
            return _PassThroughWithTag({ node: newNode, ...rest });
        },
        passthroughChildren: true,
    };
}

/**
 * Render this component as `reactNode`, possibly wrapped in a span with htmlId applied to the id field
 * @param reactNode
 */
function renderAs(
    reactNode: React.ReactNode,
    options?: { wrapInSpanWithId?: boolean },
): Component {
    return {
        component: ({ node, htmlId }) => {
            if (options?.wrapInSpanWithId) {
                return React.createElement("span", { id: htmlId }, [reactNode]);
            }
            return reactNode;
        },
        passthroughChildren: false,
    };
}

/**
 * A sectioning component other than `section` itself, which the core sends
 * as `division`: drawn as a division under its own name.
 */
const Section: ComponentWithPassthroughChildren = {
    component: Division,
    passthroughChildren: true,
    monitorVisibility: true,
};

/**
 * A shape drawn only in a graph. Outside one it is nothing but its anchor,
 * as in production.
 */
const GraphOnly: Component = renderAs(null, { wrapInSpanWithId: true });

/**
 * A map of tag names to components. This is used for naive component rendering, where the
 * tag name uniquely determines the component to render.
 */
export const TEXT_MODE_COMPONENTS: RendererObject = {
    // A `<label>` outside a graph, as DoenetViewer's span: an input's or
    // an answer's own label, which it draws in its `<label for>`
    // (`labelElementId`), or one written apart.
    label: { component: Label, passthroughChildren: true },
    row: { component: Row, passthroughChildren: true },
    table: { component: Table, passthroughChildren: true },
    // A spreadsheet comes as a `tabular` with its cells (#2923).
    tabular: { component: TabularOrSpreadsheet, passthroughChildren: true },
    cell: { component: Cell, passthroughChildren: true },
    // A span, as the JavaScript viewer draws it (`containerInline`).
    caption: passThroughWithRenamedTag("span"),
    conclusion: passThroughWithRenamedTag("div"),
    // cell: passThroughWithRenamedTag("td"),
    _fragment: { component: _Fragment, passthroughChildren: true },
    abs: { component: M },
    activity: Section,
    alert: passThroughWithRenamedTag("strong"),
    and: { component: Boolean },
    angle: { component: Angle },
    answer: { component: Answer, passthroughChildren: true },
    argMax: { component: M },
    argMin: { component: M },
    aside: { component: Division, passthroughChildren: true },
    asList: { component: AsList, passthroughChildren: true },
    atom: { component: M },
    attr: { component: C, passthroughChildren: true },
    blockQuote: { component: BlockQuote, passthroughChildren: true },
    boolean: { component: Boolean },
    booleanInput: { component: BooleanInput },
    br: { component: _PassThroughWithTag },
    c: { component: C, passthroughChildren: true },
    callAction: { component: Button },
    ceil: { component: M },
    // A span, as the JavaScript viewer draws it (`containerInline`).
    choice: passThroughWithRenamedTag("span"),
    choiceInput: { component: ChoiceInput },
    circle: GraphOnly,
    curve: GraphOnly,
    slopeField: GraphOnly,
    vectorField: GraphOnly,
    clampFunction: { component: M },
    clampNumber: { component: M },
    convertSetToList: { component: M },
    count: { component: M },
    derivative: { component: M },
    division: {
        component: Division,
        passthroughChildren: true,
        monitorVisibility: true,
    },
    div: passThroughWithRenamedTag("div"),
    document: { component: Document, passthroughChildren: true },
    electronConfiguration: { component: M },
    ellipsis: renderAs("…", { wrapInSpanWithId: true }),
    em: NoProcessingConverter,
    equilibriumCurve: GraphOnly,
    example: Section,
    exercise: Section,
    evaluate: { component: M },
    extractMath: { component: M },
    feedback: { component: Feedback, passthroughChildren: true },
    figure: { component: Figure, passthroughChildren: true },
    floor: { component: M },
    footnote: { component: Footnote },
    fractionInput: { component: FractionInput, passthroughChildren: true },
    function: { component: M },
    gcd: { component: M },
    graph: { component: GraphOrPrefigure },
    hasSameFactoring: { component: Boolean },
    hint: { component: Hint, passthroughChildren: true },
    hr: { component: _PassThroughWithTag },
    indexOf: { component: M },
    iff: { component: Boolean },
    implies: { component: Boolean },
    image: { component: Image, passthroughChildren: true },
    intComma: { component: TextValue },
    // The operator of a math, as text (ADR 0104).
    extractMathOperator: { component: TextValue },
    introduction: passThroughWithRenamedTag("div"),
    integer: { component: Number },
    interval: { component: M },
    ion: { component: M },
    ionicCompound: { component: M },
    isBetween: { component: Boolean },
    isBlank: { component: Boolean },
    isInteger: { component: Boolean },
    isNumber: { component: Boolean },
    latex: { component: TextValue },
    lcm: { component: M },
    legend: GraphOnly,
    li: { component: Li, passthroughChildren: true },
    // Outside a graph a line is its equation.
    line: { component: M },
    lineSegment: GraphOnly,
    lq: renderAs("“"),
    lsq: renderAs("‘"),
    m: { component: M, passthroughChildren: true },
    matchesPattern: { component: Boolean },
    // A matching and a card sort, from the cells core's view (#3349).
    matching: {
        component: lazyRenderer("Matching", () => import("./doenet/matching")),
    },
    cardSort: {
        component: lazyRenderer("Matching", () => import("./doenet/matching")),
    },
    // Its items, each a block of its content (the current core's
    // `containerBlock`).
    premise: passThroughWithRenamedTag("div"),
    response: passThroughWithRenamedTag("div"),
    // A `<match>` outside a matching shows its premise and response, as
    // the current viewer's group does; the view calls its response
    // `matchResponse`.
    match: passThroughWithRenamedTag("span"),
    matchResponse: passThroughWithRenamedTag("div"),
    // An `<option>` outside a `<select>` draws nothing, as in the current
    // viewer, which keeps its content for the select to choose from.
    option: renderAs(null),
    card: passThroughWithRenamedTag("div"),
    // A `<description>` its owner draws where it belongs (a video's
    // disclosure, a matching's popover): a block of its content, as the
    // current core's `containerBlock`.
    description: passThroughWithRenamedTag("div"),
    math: { component: M },
    mathInput: { component: MathInput },
    matrixInput: { component: MatrixInput, passthroughChildren: true },
    matrix: { component: M },
    max: { component: M },
    md: { component: M, passthroughChildren: true },
    mdash: renderAs("—"),
    mdn: { component: M, passthroughChildren: true },
    me: { component: M, passthroughChildren: true },
    mean: { component: M },
    median: { component: M },
    men: { component: M, passthroughChildren: true },
    min: { component: M },
    mod: { component: M },
    // A row of a display that holds inputs: they are drawn over its slots
    // in the display (`MathRow`).
    mrow: { component: MathRow, passthroughChildren: true },
    nbsp: renderAs(" "),
    ndash: renderAs("–"),
    not: { component: Boolean },
    note: Section,
    number: { component: Number },
    numberInput: { component: NumberInput },
    odeSystem: { component: M },
    ol: { component: Ol, passthroughChildren: true },
    or: { component: Boolean },
    orbitalDiagram: { component: OrbitalDiagram },
    p: { component: P, passthroughChildren: true },
    parabola: GraphOnly,
    piecewiseFunction: { component: M },
    paragraphs: Section,
    pluralize: { component: TextValue },
    point: { component: PointInText },
    polygon: GraphOnly,
    polyline: GraphOnly,
    pre: passThroughWithRenamedTag("pre"),
    problem: {
        component: Problem,
        passthroughChildren: true,
        monitorVisibility: true,
    },
    proof: Section,
    product: { component: M },
    q: { component: Q, passthroughChildren: true },
    question: Section,
    // Outside a graph a ray is nothing but its anchor, as in production.
    ray: renderAs(null, { wrapInSpanWithId: true }),
    ref: { component: Ref, passthroughChildren: true },
    rightHandSide: { component: M },
    round: { component: M },
    rq: renderAs("”"),
    rectangle: GraphOnly,
    regularPolygon: GraphOnly,
    rsq: renderAs("’"),
    searchSorted: { component: M },
    setSmallToZero: { component: M },
    sideBySide: { component: SideBySide, passthroughChildren: true },
    sign: { component: M },
    solution: { component: Solution, passthroughChildren: true },
    span: passThroughWithRenamedTag("span"),
    slider: { component: Slider },
    sq: { component: Sq, passthroughChildren: true },
    stack: { component: Stack, passthroughChildren: true },
    standardDeviation: { component: M },
    statement: passThroughWithRenamedTag("div"),
    subsection: Section,
    subsubsection: Section,
    subsetOfReals: { component: M },
    sum: { component: M },
    summaryStatistics: {
        component: lazyRenderer(
            "SummaryStatistics",
            () => import("./doenet/summary-statistics"),
        ),
    },
    tag: { component: Tag, passthroughChildren: true },
    tagc: { component: TagC, passthroughChildren: true },
    text: { component: Text },
    theorem: Section,
    textInput: { component: TextInput },
    title: { component: Title, passthroughChildren: true },
    triangle: GraphOnly,
    triggerSet: { component: Button },
    tuple: { component: M },
    ul: { component: Ul, passthroughChildren: true },
    updateValue: { component: Button },
    variance: { component: M },
    vector: { component: M },
    video: {
        component: lazyRenderer("Video", () => import("./doenet/video")),
        passthroughChildren: true,
    },
    // A GeoGebra material; the cells core has no `<embed>` yet (#2920).
    embed: { component: Embed },
    // A Handsontable grid; the cells core sends a spreadsheet as a
    // `tabular` for now (#2923).
    spreadsheet: { component: Spreadsheet },
    wrapFunctionPeriodic: { component: M },
    wrapNumberPeriodic: { component: M },
    xor: { component: Boolean },

    // markup-text group
    delete: { component: Delete, passthroughChildren: true },
    insert: { component: Insert, passthroughChildren: true },
    lorem: { component: Lorem, passthroughChildren: true },

    // inputs viewer group
    subsetOfRealsInput: {
        component: lazyRenderer(
            "SubsetOfRealsInput",
            () => import("./doenet/subset-of-reals-input"),
        ),
    },
    codeEditor: {
        component: lazyRenderer(
            "CodeEditor",
            () => import("./doenet/code-editor"),
        ),
    },
    // pretzel viewer group
    pretzel: { component: Pretzel },
    _pretzelResponse: { component: PretzelResponse },
    // parsons viewer group
    parsons: {
        component: lazyRenderer("Parsons", () => import("./doenet/parsons")),
    },
    // A block is drawn by its problem, in the column it sits in: a span of
    // its content, as the current viewer's `containerInline`.
    block: passThroughWithRenamedTag("span"),
    anyOrder: PassThroughWithoutTagConverter,
    // structure viewer group
    paginator: { component: Paginator, passthroughChildren: true },
    paginatorControls: { component: PaginatorControls },
    animateFromSequence: { component: AnimateFromSequence },
    // graph-regions viewer group
    cobwebPolyline: GraphOnly,
    pegboard: GraphOnly,
    regionBetweenCurves: GraphOnly,
    regionBetweenCurveXAxis: GraphOnly,
    // values viewer group
    chart: { component: LazyChart },
    orbitalDiagramInput: { component: OrbitalDiagramInput },
    // A substitute over math (one over text is sent as a text).
    substitute: { component: M },

    // For PreTeXt compatibility
    pretext: { component: _Fragment, passthroughChildren: true },
    article: { component: _Fragment, passthroughChildren: true },
    book: { component: _Fragment, passthroughChildren: true },
    xref: { component: Xref, passthroughChildren: true },
};

registerLazyTags(TEXT_MODE_COMPONENTS);

/** The renderers that typeset with MathJax. */
const TYPESETTING = new Set<unknown>([
    M,
    MathRow,
    PointInText,
    Angle,
    Embed,
    MathInput,
    ChoiceInput,
    // With `renderAsMath`, typeset (#5812).
    Number,
]);

/**
 * The tags of a source that may typeset: those drawn by a renderer that
 * typesets, a graph (its labels and values), an answer (the inputs the
 * core makes for it), and those below; `test/may-typeset.test.tsx` checks
 * that no renderer that typesets is left out. A source with none of them loads no MathJax up front
 * (`LazyMathJaxContext`); one that typesets all the same loads it when it
 * first does.
 */
export const MAY_TYPESET_TAGS: readonly string[] = [
    ...Object.entries(TEXT_MODE_COMPONENTS)
        .filter(([, renderer]) => TYPESETTING.has(renderer.component))
        .map(([tag]) => tag),
    "graph",
    "answer",
    // A math input in each cell.
    "matrixInput",
    // Its results, the DoenetML entered in it, drawn.
    "codeEditor",
];

/**
 * The tags of `MAY_TYPESET_TAGS` that typeset only with an attribute
 * written: a number or an integer is text unless `renderAsMath` is
 * (`number.render-as-math`), so a document of plain numbers loads no
 * MathJax up front. One that turns it on otherwise still typesets, once
 * MathJax has loaded.
 */
export const TYPESET_ONLY_WITH: Readonly<Record<string, string>> = {
    number: "renderAsMath",
    integer: "renderAsMath",
};

setMayTypesetTags(MAY_TYPESET_TAGS, TYPESET_ONLY_WITH);

/**
 * The elements a core sends for a value, which a graph would draw as a label
 * (an operator's number, a boolean, a formatted text, math notation).
 */
/**
 * The elements a core sends for a value it draws in a graph as a label at
 * its anchor, which a drag moves (an operator's number, a formatted text,
 * math notation).
 */
const VALUES_AT_AN_ANCHOR = [
    "abs",
    "argMax",
    "argMin",
    "ceil",
    "clampNumber",
    "convertSetToList",
    "count",
    "evaluate",
    "floor",
    "gcd",
    "indexOf",
    "intComma",
    "integer",
    "latex",
    "lcm",
    "m",
    "math",
    "max",
    "md",
    "mdn",
    "me",
    "mean",
    "median",
    "men",
    "min",
    "mod",
    "number",
    "pluralize",
    "product",
    "round",
    "searchSorted",
    "setSmallToZero",
    "sign",
    "standardDeviation",
    "substitute",
    "sum",
    "text",
    "variance",
    "wrapNumberPeriodic",
];

/**
 * The values a graph does not draw, as in production: a boolean and the
 * boolean operators, and a tuple.
 */
const VALUES_NOT_IN_A_GRAPH = [
    "and",
    "boolean",
    // A part of a math and its operator (ADR 0104), which have no anchor.
    "extractMath",
    "extractMathOperator",
    "iff",
    "implies",
    "isBetween",
    "isBlank",
    "isInteger",
    "isNumber",
    "not",
    "or",
    "tuple",
    "xor",
];

export const GRAPH_MODE_COMPONENTS: RendererObject = {
    // Inputs and buttons, over the board's corner (see `inGraphControl`).
    booleanInput: { component: BooleanInputInGraph },
    callAction: { component: ButtonInGraph },
    choiceInput: { component: ChoiceInputInGraph },
    // A graph in a graph draws its children on the outer board.
    graph: { component: GraphInGraph },
    mathInput: { component: MathInputInGraph },
    numberInput: { component: NumberInputInGraph },
    slider: { component: SliderInGraph },
    textInput: { component: TextInputInGraph },
    triggerSet: { component: ButtonInGraph },
    updateValue: { component: ButtonInGraph },
    circle: { component: CircleInGraph },
    // An image at its anchor (#2920).
    image: { component: ImageInGraph },
    legend: { component: LegendInGraph },
    line: { component: LineInGraph },
    lineSegment: { component: LineSegmentInGraph },
    point: { component: PointInGraph },
    polygon: { component: PolygonInGraph },
    polyline: { component: PolylineInGraph },
    // Named for their own types, as DoenetViewer's renderers are: a curve
    // through points and a line.
    equilibriumCurve: { component: PolylineInGraph },
    equilibriumLine: { component: LineInGraph },
    ray: { component: RayInGraph },
    // Polygons given another way: each sends its vertices as a polygon does.
    rectangle: { component: PolygonInGraph },
    regularPolygon: { component: PolygonInGraph },
    triangle: { component: PolygonInGraph },
    vector: { component: VectorInGraph },
    angle: { component: AngleInGraph },
    slopeField: { component: FieldInGraph },
    vectorField: { component: FieldInGraph },
    // A `<label>` the core sends in a graph (#3344): its text at its
    // anchor, as a text is.
    label: { component: ValueInGraph },
    // A value placed in a graph is a label at its anchor. One whose core
    // sends no anchor is not drawn (`ValueInGraph`).
    ...Object.fromEntries(
        VALUES_AT_AN_ANCHOR.map((name) => [name, { component: ValueInGraph }]),
    ),
    ...Object.fromEntries(
        VALUES_NOT_IN_A_GRAPH.map((name) => [name, OmitElementConverter]),
    ),
    // structure viewer group
    // Drawn as nothing wherever it is: its animation's clock.
    animateFromSequence: { component: AnimateFromSequence },
    paginatorControls: { component: PaginatorControlsInGraph },
    // graph-regions viewer group
    cobwebPolyline: { component: CobwebPolylineInGraph },
    pegboard: { component: PegboardInGraph },
    regionBetweenCurves: { component: RegionInGraph },
    regionBetweenCurveXAxis: { component: RegionInGraph },
};
