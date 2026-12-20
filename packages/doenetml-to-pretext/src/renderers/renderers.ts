import { BasicComponent, BasicComponentWithPassthroughChildren } from "./types";
import * as PretextComponent from "./pretext-xml";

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

/**
 * A key used to identify the fallback renderer in the renderer object.
 * If a renderer is present with this key, it will be used in the case where no
 * specific renderer is found for a given tag name.
 */
export const FALLBACK_RENDERER_KEY = Symbol("fallback");

const TheoremLikeConverter: ComponentWithPassthroughChildren = {
    component: PretextComponent.TheoremLike,
    passthroughChildren: true,
};
const NoProcessingConverter: ComponentWithPassthroughChildren = {
    component: PretextComponent._PassThroughWithTag,
    passthroughChildren: true,
};
const PassThroughWithoutTagConverter: ComponentWithPassthroughChildren = {
    component: PretextComponent._PassThroughWithoutTag,
    passthroughChildren: true,
};
/**
 * Special converter only used for logging.
 */
const _DEBUG_PassThroughWithLoggingConverter: ComponentWithPassthroughChildren =
    {
        component: PretextComponent._PassThroughWithLogging,
        passthroughChildren: true,
    };
const OmitElementConverter = {
    component: PretextComponent._Omit,
    passthroughChildren: false,
};

/**
 * Pass through the element and all its children, but rename the tag. This can be used to change capitalization or spelling
 * of tags between Doenet and Pretext.
 */
function passThroughWithRenamedTag(
    newTagName: string,
): ComponentWithPassthroughChildren {
    return {
        component: ({ ...args }) => {
            const { node, ...rest } = args;
            const newNode = {
                ...node,
                name: newTagName,
            };
            return PretextComponent._PassThroughWithTag({
                node: newNode,
                ...rest,
            });
        },
        passthroughChildren: true,
    };
}

/**
 * Component that renders the value of `props[attr]` and nothing else. This can be used to render the `value` or `text` prop of a component.
 */
function showAttrOnly<T extends string>(
    attr: T,
): { component: BasicComponent<{ props: { [K in T]: string } }> } {
    return {
        component: ({ node }) => {
            return node.data.props[attr];
        },
    };
}

/**
 * A map of tag names to components. This is used for naive component rendering, where the
 * tag name uniquely determines the component to render.
 */
export const PRETEXT_TEXT_MODE_COMPONENTS: RendererObject = {
    image: {
        component: PretextComponent.Image,
        passthroughChildren: true,
    },
    extractMathOperator: {
        component: PretextComponent.ExtractMathOperator,
    },
    evaluate: {
        component: PretextComponent.Math,
    },
    function: {
        component: PretextComponent.Math,
    },
    extractMath: {
        component: PretextComponent.Math,
    },
    intComma: showAttrOnly("text"),
    integer: showAttrOnly("text"),
    interval: {
        component: PretextComponent.Math,
    },
    ion: {
        component: PretextComponent.Math,
    },
    ionicCompound: {
        component: PretextComponent.Math,
    },
    isBetween: {
        component: PretextComponent.Boolean,
    },
    isBlank: {
        component: PretextComponent.Boolean,
    },
    isInteger: {
        component: PretextComponent.Boolean,
    },
    isNumber: {
        component: PretextComponent.Boolean,
    },
    // The label of an input or answer is printed by that component (see
    // `detachLabelChildren`); a slider's or button's is not printed. A label written on
    // its own is printed where it stands.
    label: { component: PretextComponent.Label, passthroughChildren: true },
    latex: showAttrOnly("text"),
    matrix: {
        component: PretextComponent.Math,
    },
    matrixInput: {
        component: PretextComponent.MathInput,
    },
    orbitalDiagramInput: {
        component: PretextComponent.MathInput,
    },
    paginator: PassThroughWithoutTagConverter,
    paginatorControls: OmitElementConverter,
    // An action with nothing to print. The core API sends it as an
    // element (for its writable props); the current core sends nothing.
    animateFromSequence: OmitElementConverter,
    // Placeholder text: its items, as the current core prints the text it
    // generates in its place.
    lorem: { component: PretextComponent.Lorem, passthroughChildren: true },
    pluralize: showAttrOnly("text"),
    hasSameFactoring: {
        component: PretextComponent.Boolean,
    },
    displayDoenetML: {
        component: PretextComponent.DisplayDoenetML,
    },
    spreadsheet: {
        component: PretextComponent.Spreadsheet,
    },
    // `<tabular>`/`<row>`/`<cell>` keep their names in PreTeXt, but not their
    // attribute spellings, and a PreTeXt `<col>` has to be written from the
    // `<tabular>`'s `columnSpecs` — so they cannot ride the pass-through
    // fallback.
    tabular: {
        component: PretextComponent.Tabular,
        passthroughChildren: true,
    },
    row: {
        component: PretextComponent.Row,
        passthroughChildren: true,
    },
    cell: {
        component: PretextComponent.Cell,
        passthroughChildren: true,
    },
    booleanInput: {
        component: PretextComponent.MathInput,
    },
    asList: {
        component: PretextComponent.asList,
        passthroughChildren: true,
    },
    orbitalDiagram: {
        component: PretextComponent.OrbitalDiagram,
    },
    atom: {
        component: PretextComponent.Atom,
    },
    number: {
        component: PretextComponent.Number,
    },
    angle: {
        component: PretextComponent.Angle,
    },
    abs: {
        component: PretextComponent.Abs,
    },
    answer: {
        component: PretextComponent.Answer,
        passthroughChildren: true,
    },
    choiceInput: {
        component: PretextComponent.ChoiceInput,
        passthroughChildren: true,
    },
    choice: PassThroughWithoutTagConverter,
    p: { component: PretextComponent.P, passthroughChildren: true },
    m: { component: PretextComponent.Math },
    me: { component: PretextComponent.DisplayMath },
    md: { component: PretextComponent.DisplayMath },
    men: { component: PretextComponent.DisplayMathNumbered },
    mdn: { component: PretextComponent.DisplayMathNumbered },
    math: { component: PretextComponent.Math },
    derivative: { component: PretextComponent.Math },
    // Operators that core renders as a math. The lookup is by tag name, so
    // each one left unlisted falls through to the pass-through renderer and
    // prints as an empty tag.
    argMax: { component: PretextComponent.Math },
    argMin: { component: PretextComponent.Math },
    ceil: { component: PretextComponent.Math },
    clampFunction: { component: PretextComponent.Math },
    clampNumber: { component: PretextComponent.Math },
    convertSetToList: { component: PretextComponent.Math },
    count: { component: PretextComponent.Math },
    electronConfiguration: { component: PretextComponent.Math },
    floor: { component: PretextComponent.Math },
    gcd: { component: PretextComponent.Math },
    lcm: { component: PretextComponent.Math },
    max: { component: PretextComponent.Math },
    mean: { component: PretextComponent.Math },
    median: { component: PretextComponent.Math },
    min: { component: PretextComponent.Math },
    mod: { component: PretextComponent.Math },
    piecewiseFunction: { component: PretextComponent.Math },
    product: { component: PretextComponent.Math },
    rightHandSide: { component: PretextComponent.Math },
    round: { component: PretextComponent.Math },
    setSmallToZero: { component: PretextComponent.Math },
    sign: { component: PretextComponent.Math },
    standardDeviation: { component: PretextComponent.Math },
    sum: { component: PretextComponent.Math },
    variance: { component: PretextComponent.Math },
    wrapFunctionPeriodic: { component: PretextComponent.Math },
    wrapNumberPeriodic: { component: PretextComponent.Math },
    graph: { component: PretextComponent.Graph },
    point: { component: PretextComponent.PointInText },
    division: {
        component: PretextComponent.Division,
        passthroughChildren: true,
        monitorVisibility: true,
    },
    textInput: { component: PretextComponent.TextInput },
    mathInput: { component: PretextComponent.MathInput },
    codeEditor: { component: PretextComponent.CodeEditor },
    subsetOfReals: { component: PretextComponent.SubsetOfReals },
    displayMathNumbered: { component: PretextComponent.DisplayMathNumbered },
    text: { component: PretextComponent.Text },
    boolean: { component: PretextComponent.Boolean },
    // Operators that core renders as a boolean; see the math operators above.
    and: { component: PretextComponent.Boolean },
    iff: { component: PretextComponent.Boolean },
    implies: { component: PretextComponent.Boolean },
    matchesPattern: { component: PretextComponent.Boolean },
    not: { component: PretextComponent.Boolean },
    or: { component: PretextComponent.Boolean },
    xor: { component: PretextComponent.Boolean },
    title: { component: PretextComponent.Title, passthroughChildren: true },
    _fragment: {
        component: PretextComponent._Fragment,
        passthroughChildren: true,
    },
    // Ref and Xref share a renderer: a link within the document becomes a
    // PreTeXt <xref>, a link to a URL becomes a <url>.
    ref: { component: PretextComponent.Xref, passthroughChildren: true },
    xref: { component: PretextComponent.Xref, passthroughChildren: true },
    ol: { component: PretextComponent.Ol, passthroughChildren: true },
    ul: { component: PretextComponent.Ul, passthroughChildren: true },
    li: { component: PretextComponent.Li, passthroughChildren: true },

    // Theorem-like elements shared with DoenetML.
    // PreTeXt theorem-like elements not present in DoenetML: assumption, axiom,
    // claim, conjecture, corollary, fact, heuristic, hypothesis, lemma,
    // observation, principle, proposition, remark.
    definition: TheoremLikeConverter,
    example: TheoremLikeConverter,
    proof: TheoremLikeConverter,
    theorem: TheoremLikeConverter,
    question: TheoremLikeConverter,
    activity: TheoremLikeConverter,
    remark: TheoremLikeConverter,
    aside: TheoremLikeConverter,
    note: TheoremLikeConverter,
    problem: TheoremLikeConverter,
    // An item of a `<problems>` or `<exercises>` printed on a worksheet; see
    // `arrangePrintoutPages`.
    exercise: TheoremLikeConverter,

    // Inline text formatting elements. These are the same in Doenet and Pretext
    alert: NoProcessingConverter,
    attr: NoProcessingConverter,
    delete: NoProcessingConverter,
    em: NoProcessingConverter,
    insert: NoProcessingConverter,
    c: NoProcessingConverter,
    q: NoProcessingConverter,
    pre: NoProcessingConverter,
    ellipsis: NoProcessingConverter,
    mdash: NoProcessingConverter,
    nbsp: NoProcessingConverter,
    lq: NoProcessingConverter,
    rq: NoProcessingConverter,
    lsq: NoProcessingConverter,
    rsq: NoProcessingConverter,
    sq: NoProcessingConverter,

    // For PreTeXt compatibility
    pretext: {
        component: PretextComponent._PassThroughWithTagAndNewline,
        passthroughChildren: true,
    },
    article: {
        component: PretextComponent._PassThroughWithTagAndNewline,
        passthroughChildren: true,
    },
    book: {
        component: PretextComponent._PassThroughWithTagAndNewline,
        passthroughChildren: true,
    },
    // Inserted around a document that needs room for a reader to write; see
    // `addWritingSpace`.
    handout: {
        component: PretextComponent._PassThroughWithTagAndNewline,
        passthroughChildren: true,
    },
    // Inserted around a document written in pages, which are its children; see
    // `arrangePrintoutPages`.
    worksheet: {
        component: PretextComponent._PassThroughWithTagAndNewline,
        passthroughChildren: true,
    },
    page: {
        component: PretextComponent._PassThroughWithTagAndNewline,
        passthroughChildren: true,
    },

    // Tags where only the capitalization changes
    sideBySide: passThroughWithRenamedTag("sidebyside"),
    blockQuote: passThroughWithRenamedTag("blockquote"),

    // Tags PreTeXt spells differently. A footnote is `<fn>` there; left unmapped it
    // reaches the fallback renderer, which emits a literal `<footnote>` that PreTeXt has
    // no template for, so the note's text runs on inside the sentence that cited it.
    footnote: passThroughWithRenamedTag("fn"),

    // Tags with no representation in PreTeXt
    br: OmitElementConverter,
    hr: OmitElementConverter,
    polygon: OmitElementConverter,

    // DoenetML documents all start with `<document>` (if the user didn't supply it, it is automatically added).
    // This should not be included in Pretext.
    document: PassThroughWithoutTagConverter,
    div: PassThroughWithoutTagConverter,
    cascade: PassThroughWithoutTagConverter,

    // A given answer is what PreTeXt calls an `<answer>`.
    givenAnswer: passThroughWithRenamedTag("answer"),

    // Provide a renderer for unrecognized elements. This allows us to support
    // pretext tags we don't currently know about.
    [FALLBACK_RENDERER_KEY]: {
        component: PretextComponent._PassThroughWithTag,
        passthroughChildren: true,
    },
};

export const PRETEXT_GRAPH_MODE_COMPONENTS: RendererObject = {};
