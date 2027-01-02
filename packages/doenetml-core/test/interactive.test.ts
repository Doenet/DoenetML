/**
 * Every request a renderer action makes is on a cell the core marks
 * interactive (ADR 0017, 0018): every renderer action the cells document
 * knows (`_rendererAction`, as the cells worker sends them) is carried out
 * on every element that takes it, in the interactive document below and
 * every golden document.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { RENDERER_ACTIONS } from "../src/cells/bridge/actions";
import { loadCore, type DoenetCore } from "../src";
import { loadAsViewer } from "./viewerShim";

const CELLS_CORE = path.resolve(__dirname, "../../cells-core");

/** The arguments each renderer action is carried out with: what its
 * renderer would send. */
const ARGS: Record<string, Record<string, Record<string, unknown>[]>> = {
    point: {
        move: [{ x: 2, y: 3 }],
        movePoint: [{ x: 1, y: 2, pointRole: "point" }],
        pointClicked: [{}],
        pointFocused: [{}],
    },
    graph: {
        changeBoundingBox: [{ xMin: -9, xMax: 9, yMin: -8, yMax: 8 }],
    },
    textInput: {
        updateImmediateValue: [{ text: "3" }],
        updateValue: [{}],
        focusChanged: [{ focused: true }],
    },
    booleanInput: {
        updateBoolean: [{ boolean: true }],
        focusChanged: [{ focused: true }],
    },
    choiceInput: {
        updateSelectedIndices: [{ selectedIndices: [2] }],
        focusChanged: [{ focused: true }],
    },
    line: {
        moveLine: [{ point1coords: [1, 1], point2coords: [2, 3] }],
    },
    lineSegment: {
        moveLineSegment: [
            { point1coords: [1, 1], point2coords: [2, 3] },
            { point2coords: [4, 4] },
        ],
        moveLineSegmentSinglePoint: [
            { x: 1, y: 2, pointRole: "endpoint1" },
            { x: 3, y: 4, pointRole: "endpoint2" },
        ],
    },
    circle: {
        moveCircle: [{ center: [1, 1] }],
        changeRadius: [{ radius: 3 }, { radius: -1 }, { radius: NaN }],
    },
    polyline: {
        movePolyline: [
            { pointCoords: { 0: [1, 1], 1: [2, 1], 2: [1, 2] } },
            { pointCoords: { 1: [3, 1] } },
        ],
        reflectPolyline: [{}],
    },
    polygon: {
        movePolygon: [
            { pointCoords: { 0: [1, 1], 1: [2, 1], 2: [1, 2] } },
            { pointCoords: { 1: [3, 1] } },
        ],
        reflectPolygon: [{}],
        movePolygonCenter: [{ center: [1, 1] }],
    },
    slider: { changeValue: [{ value: 4 }] },
    numberInput: { updateValue: [{ value: 3 }] },
    mathInput: {
        updateValue: [{ text: "3" }],
        updateRawValue: [{ rawRendererValue: "\\frac{1}{2}" }],
        focusChanged: [{ focused: true }],
    },
    hint: { toggle: [{ open: true }], revealHint: [{}], closeHint: [{}] },
    answer: { submitAnswer: [{}, { ifChanged: true }] },
    triggerSet: { triggerActions: [{}] },
    video: {
        recordVideoReady: [{ duration: 60 }],
        recordVideoStarted: [{ beginTime: 0, duration: 60, rate: 1 }],
        recordVideoWatched: [{ beginTime: 0, endTime: 10, duration: 60 }],
        recordVideoPaused: [{ endTime: 10, duration: 60 }],
        recordVideoSkipped: [{ beginTime: 10, endTime: 30, duration: 60 }],
        recordVideoCompleted: [{ duration: 60 }],
        recordVideoSourceChanged: [{}],
        setTime: [{ time: 5 }],
        playVideo: [{}],
        pauseVideo: [{}],
    },
    solution: { revealSolution: [{}], closeSolution: [{}] },
    // A click or a focus (ADR 0092).
    text: { textClicked: [{}], textFocused: [{}] },
    number: { numberClicked: [{}], numberFocused: [{}] },
    math: { mathClicked: [{}], mathFocused: [{}] },
    label: { labelClicked: [{}], labelFocused: [{}] },
    image: { imageClicked: [{}], imageFocused: [{}] },
    section: {
        revealSection: [{}],
        closeSection: [{}],
        submitAllAnswers: [{}],
    },
    aside: {
        revealSection: [{}],
        closeSection: [{}],
        submitAllAnswers: [{}],
    },
    proof: {
        revealSection: [{}],
        closeSection: [{}],
        submitAllAnswers: [{}],
    },
    ray: {
        moveRay: [{ endpointcoords: [1, 1], throughcoords: [2, 3] }],
    },
    vector: {
        moveVector: [
            { tailcoords: [1, 1], headcoords: [2, 3] },
            { headcoords: [4, 4] },
            { tailcoords: [0, 1] },
        ],
        moveVectorSinglePoint: [
            { x: 2, y: 2, pointRole: "head" },
            { x: 0, y: 0, pointRole: "tail" },
            { x: 1, y: 1, pointRole: "displacement" },
        ],
    },
    rectangle: {
        movePolygon: [
            { pointCoords: { 0: [1, 1], 1: [2, 1], 2: [2, 2], 3: [1, 2] } },
            { pointCoords: { 1: [3, 1] } },
        ],
        movePolygonCenter: [{ center: [1, 1] }],
        moveRectangleCenter: [{ center: [2, 2] }],
        changeWidth: [{ width: 3 }],
        changeHeight: [{ height: 1 }],
    },
    regularPolygon: {
        movePolygon: [
            { pointCoords: { 0: [1, 1], 1: [2, 1], 2: [1, 2] } },
            { pointCoords: { 1: [3, 1] } },
        ],
        movePolygonCenter: [{ center: [1, 1] }],
        changeRadius: [{ radius: 2 }],
    },
    triangle: {
        movePolygon: [
            { pointCoords: { 0: [1, 1], 1: [2, 1], 2: [1, 2] } },
            { pointCoords: { 1: [3, 1] } },
        ],
        reflectPolygon: [{}],
        movePolygonCenter: [{ center: [1, 1] }],
        moveTriangleCenter: [{ center: [0, 0] }],
    },
    bestFitLine: {
        moveLine: [{ point1coords: [1, 1], point2coords: [2, 3] }],
    },
    equilibriumPoint: { move: [{ x: 2, y: 3 }], switchPoint: [{}] },
    endpoint: { move: [{ x: 2, y: 3 }], switchPoint: [{}] },
    equilibriumLine: {
        moveLine: [{ point1coords: [1, 1], point2coords: [2, 3] }],
        switchLine: [{}],
    },
    callAction: { callAction: [{}] },
    updateValue: { updateValue: [{}] },
    _fractionInputComponent: {
        focusChanged: [{ focused: true }],
        updateValue: [{ text: "3" }, {}],
        updateRawValue: [{ rawRendererValue: "\\frac{1}{2}" }],
    },
    _matrixComponentInput: {
        focusChanged: [{ focused: true }],
        updateValue: [{ text: "3" }, {}],
        updateRawValue: [{ rawRendererValue: "\\frac{1}{2}" }],
    },
    spreadsheet: {
        onChange: [
            {
                changes: [
                    [0, 1, null, "x"],
                    [1, 0, "", "2+3"],
                ],
            },
        ],
    },
    matrixInput: {
        updateNumRows: [{ numRows: 2 }],
        updateNumColumns: [{ numColumns: 3 }],
    },
    curve: {
        moveThroughPoint: [{ throughPointInd: 1, throughPoint: [2, 3] }],
        // Its Bézier controls (ADR 0091).
        changeVectorControlDirection: [
            { throughPointInd: 1, direction: "both" },
        ],
        moveControlVector: [
            { controlVectorInds: [0, 1], controlVector: [1, 2] },
            { controlVectorInds: [1, 0], controlVector: [-1, 0] },
        ],
    },
    equilibriumCurve: {
        moveThroughPoint: [{ throughPointInd: 0, throughPoint: [2, 3] }],
        changeVectorControlDirection: [
            { throughPointInd: 0, direction: "symmetric" },
        ],
        moveControlVector: [
            { controlVectorInds: [0, 0], controlVector: [1, 2] },
        ],
        switchCurve: [{}],
    },
    // A container's button submitting its answers (ADR 0097).
    ...Object.fromEntries(
        ["document", "p", "div", "span", "ol", "ul", "li"].map((type) => [
            type,
            { submitAllAnswers: [{}] },
        ]),
    ),
    // markup-text group
    givenAnswer: { revealSolution: [{}], closeSolution: [{}] },
    // inputs viewer group
    subsetOfRealsInput: {
        addPoint: [{ value: 1 }, { value: 4 }],
        toggleInterval: [{ intervalInd: 1 }],
        togglePoint: [{ pointInd: 0 }],
        movePoint: [{ pointInd: 1, value: 3, transient: false }],
        deletePoint: [{ pointInd: 0 }],
        setToR: [{}],
        clear: [{}],
    },
    codeEditor: {
        updateImmediateValue: [{ text: "<p>hi</p>" }],
        updateValue: [{}],
    },
    // pretzel viewer group
    pretzel: { submitAnswer: [{}] },
    _pretzelResponse: {
        updateImmediateValue: [{ text: "2" }],
        updateValue: [{}],
    },
    // parsons viewer group
    parsons: {
        updateArrangement: [
            { order: [2, 0, 1], indents: [0, 0, 1] },
            { order: [], indents: [] },
        ],
    },
    matching: {
        setMatch: [
            { premiseSlot: 1, responseSlot: 2, matched: true },
            { premiseSlot: 1, responseSlot: 2, matched: false },
        ],
        clearMatches: [{}],
        submitAnswer: [{}],
    },
    cardSort: {
        setMatchWith: [{ premiseSlot: 2, ontoPremiseSlot: 1 }],
        setMatch: [
            { premiseSlot: 3, pile: "new", matched: true },
            { premiseSlot: 3, pile: 1, matched: true },
            { premiseSlot: 3, matched: false },
        ],
        clearMatches: [{}],
        submitAnswer: [{}],
    },
    // structure viewer group
    paginator: { setPage: [{ number: 2 }] },
    paginatorControls: { setPage: [{ number: 1 }] },
    animateFromSequence: {
        startAnimation: [{}],
        advanceAnimation: [{}],
        toggleAnimation: [{}, {}],
        stopAnimation: [{}],
    },
    // graph-regions viewer group
    cobwebPolyline: {
        movePolyline: [
            { pointCoords: { 1: [2, 1] } },
            { pointCoords: { 0: [1, 0] } },
        ],
    },
    // values viewer group
    orbitalDiagramInput: {
        addRow: [{}],
        removeRow: [{}],
        addBox: [{}],
        removeBox: [{}],
        addUpArrow: [{}],
        addDownArrow: [{}],
        removeArrow: [{}],
        updateRowText: [{ newValue: "2p" }],
        selectRow: [{ index: 1 }, { index: 0 }],
        selectBox: [{ index: 1 }, { index: 0 }],
    },
};

// A graph object's click and focus take no arguments (#3346).
for (const [type, name] of [
    ["line", "line"],
    ["lineSegment", "lineSegment"],
    ["ray", "ray"],
    ["vector", "vector"],
    ["circle", "circle"],
    ["polygon", "polygon"],
    ["triangle", "polygon"],
    ["rectangle", "polygon"],
    ["regularPolygon", "polygon"],
    ["polyline", "polyline"],
    ["curve", "curve"],
    ["function", "curve"],
    ["piecewiseFunction", "curve"],
    ["derivative", "curve"],
    ["clampFunction", "curve"],
    ["wrapFunctionPeriodic", "curve"],
    ["parabola", "curve"],
    ["endpoint", "point"],
    ["equilibriumPoint", "point"],
    ["bestFitLine", "line"],
    ["equilibriumLine", "line"],
    ["equilibriumCurve", "curve"],
]) {
    ARGS[type] = {
        ...ARGS[type],
        [`${name}Clicked`]: [{}],
        [`${name}Focused`]: [{}],
    };
}

/** A document with an element of every interactive kind (the removed cells
 * viewer's `interactive.test.tsx` document). */
const DOC = `
<graph name="g">
  <point name="p">(1,2)</point>
  <point name="q" extend="$p" y="3"/>
  <line name="l" through="(0,0) (1,1)"/>
  <line name="ld" through="(0,1)" slope="2"/>
  <lineSegment name="s" endpoints="(0,0) (1,0)"/>
  <circle name="c" through="(0,0) (2,0) (0,2)"/>
  <circle name="cr" center="(3,3)" radius="1"/>
  <polygon name="pg" vertices="(0,0) (1,0) (0,1)"/>
  <collect name="pts" componentType="point" from="$g2"/>
  <polyline name="pl" vertices="(0,0) (1,1) (2,0)"/>
  <repeat name="rps" for="1 2" valueName="u"><point x="$u" y="4"/></repeat>
  <polyline name="plr" vertices="$rps"/>
  <function name="f">x^2</function>
  <ray name="ry" endpoint="(0,0)" direction="(1,1)"/>
  <vector name="v" tail="(1,1)" head="(2,3)"/>
  <rectangle name="rc" center="(1,1)" width="2"/>
  <regularPolygon name="rp" numVertices="5"/>
  <triangle name="tri" vertices="(2,2) (3,2)"/>
  <clampFunction name="cf" lowerValue="-1" upperValue="2">$f</clampFunction>
  <wrapFunctionPeriodic name="wf">$f</wrapFunctionPeriodic>
  <bestFitLine name="bf" data="$p $q (3,3)"/>
  <intersection name="int">$l $ld</intersection>
  <parabola name="pb" through="(0,0) (1,1)"/>
  <equilibriumPoint name="ep" switchable>(3,0)</equilibriumPoint>
  <endpoint name="ept" open switchable>(4,0)</endpoint>
  <equilibriumLine name="el" through="(0,2) (1,3)" switchable/>
  <curve name="cv" through="(0,0) (1,2) (3,1)"><bezierControls>(1,1)</bezierControls></curve>
  <equilibriumCurve name="ec" through="(0,1) (2,2)" switchable/>
  <piecewiseFunction name="pw"><function domain="[0,1]">x</function><function>0</function></piecewiseFunction>
  <curve name="pc">(t, t^2)</curve>
  <regionBetweenCurves name="rbc" boundaryValues="0 2">$f $pw</regionBetweenCurves>
  <regionBetweenCurveXAxis name="rbx" function="$f" boundaryValues="$n 3"/>
  <regionHalfPlane name="rhp" boundaryValue="1"/>
  <point name="inRegion" xs="1 9"><constrainTo>$rbc</constrainTo></point>
  <point name="attracted" xs="7 3"><attractToConstraint><constraintUnion><constrainTo>$l</constrainTo><constrainToGrid/></constraintUnion></attractToConstraint></point>
  <pegboard name="pegs" dx="2"/>
  <cobwebPolyline name="cw" function="$f" initialPoint="(0.5,0)" numPoints="$n"/>
</graph>
<p><vector>(1, 2)</vector> <angle through="(1,0) (0,0) (0,1)"/></p>
<graph name="g2"><point>(0,0)</point><point>(1,1)</point></graph>
<graph name="bound" xmin="$n" xmax="$n + 20"><point>(5,5)</point></graph>
<numberInput name="n" value="1"/>
<booleanInput name="b"/>
<boolean name="bb">true</boolean>
<booleanInput name="bBound" bindValueTo="$bb"/>
<mathInput name="mi"/>
<mathInput name="miBound" bindValueTo="$n"/>
<textInput name="ti"/>
<slider name="sl" from="0" to="10"/>
<slider name="slBound" from="0" to="10" bindValueTo="$n"/>
<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
<hint name="h"><p>help</p></hint>
<solution name="sol"><p>answer</p></solution>
<theorem><statement><p>claim</p></statement></theorem>
<proof><p>reason</p></proof>
<boolean name="k"/>
<triggerSet name="t"><label>Go</label><updateValue target="$k" newValue="true"/></triggerSet>
<video name="vid" youtube="tJ4ypc5L6uU"/>
<answer name="a">2x</answer>
<callAction name="ca" target="$a" actionName="submitAnswer"><label>Check</label></callAction>
<number name="clicks">0</number><number name="clicks1">$clicks + 1</number>
<updateValue name="uv" target="$clicks" newValue="$clicks1"><label>Count</label></updateValue>
<updateValue target="$clicks" newValue="$clicks1" triggerWhenObjectsClicked="$p" triggerWhen="$n > 5"/>
<number name="num">$n + 1</number>
<clampNumber name="cl">5</clampNumber>
<math name="mm">x + $n</math>
<math name="tu">(1, 2, 3)</math>
<text name="tx">words</text>
<p><m>x = $num</m></p>
<md><mrow>y = $mm</mrow></md>
<evaluate name="e" function="$f" input="2"/>
<section name="sec"><p>inside</p></section>
<aside><title>More</title><p>aside</p></aside>
<conditionalContent name="cc"><case condition="$n > 2"><p>big</p></case><else><p>small</p></else></conditionalContent>
<select name="sel"><option><p>one</p></option><option><p>two</p></option></select>
<repeatForSequence name="r" from="1" to="3" valueName="v"><number>$v</number></repeatForSequence>
<setup><number name="hidden">$n + 2</number></setup>
<fractionInput name="fi" prefillNumerator="1"/>
<matrixInput name="mxi" prefill="(1,2)"/>
<spreadsheet name="ss" minNumRows="2" minNumColumns="2"><cell>a</cell></spreadsheet>
<givenAnswer name="ga"><p>given</p></givenAnswer>
<subsetOfRealsInput name="sri" prefill="(0, 5)"/>
<codeEditor name="ce" prefill="&lt;p>x&lt;/p>"/>
<pretzel name="pz" mode="circuit">
  <problem><statement>1+1</statement><answer>2</answer></problem>
  <problem><statement>2+1</statement><answer>3</answer></problem>
  <problem isDistractor><statement>2+2</statement><answer>5</answer></problem>
</pretzel>
<matching name="mtc"><match><premise>A</premise><response>1</response></match><match><premise>B</premise><response>2</response></match></matching>
<cardSort name="cs"><pile><card>a1</card><card>a2</card></pile><card>c</card></cardSort>
<parsons name="prs"><block>a</block><anyOrder><block indent="1">b</block><block indent="1">c</block></anyOrder><block distractor>d</block></parsons>
<paginatorControls name="pc" paginator="$pgn"/>
<paginator name="pgn"><p>page one</p><p>page two</p></paginator>
<number name="anim">1</number>
<animateFromSequence name="afs" target="$anim" from="1" to="5"/>
<module name="mod"><moduleAttributes><text name="who">you</text></moduleAttributes><p>Hi $who</p></module>
<orbitalDiagramInput name="odi" prefill="(u,d) (u)" prefillLabel="1s 2s"><label>Diagram</label></orbitalDiagramInput>
<odeSystem initialConditions="1"><rightHandSide>-x</rightHandSide></odeSystem>
<chart type="bar">1 $n</chart>
`;

/** What the bridge must have requested, as `type.prop`: one per kind of
 * control, so an action that stops reaching its cells fails here rather
 * than passing vacuously. */
const EXPECTED_REQUESTS = [
    "graph.xmin",
    "graph.ymax",
    "point.x",
    "point.y",
    "line.x1",
    "line.y2",
    "lineSegment.x1",
    "lineSegment.y2",
    "circle.cx",
    "circle.cy",
    "polygon.list[0]",
    "polyline.list[0]",
    "numberInput.value",
    "booleanInput.value",
    "mathInput.expr",
    "mathInput.value",
    // A textInput's typing and entering are core actions (#3277), not
    // requests on its value.
    "slider.value",
    // A choice is the core's action (`updateSelectedIndices`, #3726), not
    // a request on its selected index.
    "hint.open",
    "solution.open",
    "section.openState",
    "aside.openState",
    "proof.openState",
    "ray.endpointX",
    "ray.throughY",
    "vector.tailX",
    "vector.headY",
    "rectangle.list[0]",
    // A whole drag asks for its center (ADR 0091).
    "regularPolygon.cx",
    "triangle.list[0]",
    "equilibriumPoint.x",
    "equilibriumPoint.stable",
    "endpoint.open",
    "equilibriumLine.x1",
    "equilibriumLine.stable",
    "_fractionInputComponent.expr",
    "_matrixComponentInput.expr",
    "matrixInput.numRows",
    "matrixInput.numColumns",
    // markup-text group
    "givenAnswer.open",
    // pretzel viewer group
    "_pretzelResponse.value",
    // graph-regions viewer group
    "cobwebPolyline.list[2]",
];

let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({
        wasm: fs.readFileSync(
            path.join(CELLS_CORE, "pkg-test/cells_wasm_bg.wasm"),
        ),
    });
});

async function load(source: string): Promise<any> {
    return loadAsViewer(core, source);
}

/** Load `source`, record what the bridge requests and reads (and what its
 * checks refuse), and carry out every renderer action on every element. */
async function exercise(source: string) {
    const bridge = await load(source);
    const requested = new Set<string>();
    const refused: string[] = [];
    const described = new Map<number, string>();
    const describe = (cell: number) => {
        if (!described.has(cell)) described.set(cell, bridge._describe(cell));
        return described.get(cell)!.split(", ");
    };
    const checkInteractive = bridge._checkInteractive.bind(bridge);
    bridge._checkInteractive = (pairs) => {
        for (const [cell] of pairs) {
            for (const name of describe(cell)) requested.add(name);
        }
        try {
            checkInteractive(pairs);
        } catch (e) {
            refused.push(String(e));
            throw e;
        }
    };

    const root = bridge.flatDast();
    // Every element sent, by its component type, as it stands at load.
    const elements = (root.elements as any[]).filter(
        (e) => e?.type === "element",
    );
    for (const element of elements) {
        const c = bridge._componentById.get(element.data.id);
        if (c === undefined) continue;
        const type = bridge.table.componentType(c);
        for (const [actionName, argsList] of Object.entries(ARGS[type] ?? {})) {
            for (const args of argsList) {
                try {
                    bridge.dispatch({
                        component: element.name,
                        actionName,
                        componentIdx: element.data.id,
                        args,
                    });
                } catch (e) {
                    // A check's refusal is recorded already.
                    if (!refused.includes(String(e))) refused.push(String(e));
                }
            }
        }
    }
    return { requested, refused };
}

describe("a renderer action requests only interactive cells", () => {
    it("carries out every renderer action it has", () => {
        for (const [type, actions] of Object.entries(RENDERER_ACTIONS)) {
            for (const actionName of Object.keys(actions)) {
                expect(
                    ARGS[type]?.[actionName],
                    `${type}.${actionName} needs arguments here`,
                ).toBeDefined();
            }
        }
    });

    it("throws on a request on a cell that is not interactive", async () => {
        const bridge = await load(`<number name="n">1</number>`);
        bridge.flatDast();
        const cell = bridge.table.cell(bridge.core.resolve_path("n"), "value")!;
        expect(() => bridge._checkInteractive([[cell, 2]])).toThrow(
            /number\.value.*interactive/,
        );
    });

    it("in the interactive document", async () => {
        const { requested, refused } = await exercise(DOC);
        expect(refused).toEqual([]);
        expect([...requested]).toEqual(
            expect.arrayContaining(EXPECTED_REQUESTS),
        );
    });

    it("a drag of a value in a graph moves its anchor", async () => {
        const bridge = await load(`<graph>
  <shortDescription>values</shortDescription>
  <number name="n">3</number>
  <math name="m" anchor="(1,2)">x</math>
  <text name="t">hi</text>
  <label name="l">here</label>
  <point name="P">(4,5)</point>
  <abs name="a" anchor="$P">-2</abs>
  <angle name="ang" through="(1,0) (0,0) (0,1)"/>
</graph>`);
        const root = bridge.flatDast();
        const byName = (name: string) => {
            const c = bridge.core.resolve_path(name);
            const id = bridge._idByComponent.get(c)!;
            return root.elements[id] as any;
        };
        expect(byName("m").data.props.numericalAnchor).toEqual([1, 2]);
        expect(byName("n").data.props.numericalAnchor).toEqual([0, 0]);
        expect(byName("t").data.props.positionFromAnchor).toBe("center");
        expect(byName("ang").data.props).toMatchObject({
            numericalFirstPoint: [1, 0],
            numericalVertex: [0, 0],
            radians: Math.PI / 2,
            radius: 1,
        });
        const value = (name: string, prop: string) =>
            bridge.table.value(
                bridge.table.cell(bridge.core.resolve_path(name), prop)!,
            );
        for (const [name, actionName, x, y] of [
            ["n", "moveNumber", -1, 2],
            ["m", "moveMath", 3, 4],
            ["t", "moveText", 5, 6],
            ["l", "moveLabel", 7, 8],
        ] as const) {
            bridge.dispatch({
                component: {
                    n: "number",
                    m: "math",
                    t: "text",
                    l: "label",
                }[name],
                actionName,
                componentIdx: byName(name).data.id,
                args: { x, y },
            });
            expect([value(name, "anchorX"), value(name, "anchorY")]).toEqual([
                x,
                y,
            ]);
        }
        // Anchored at a point, the drag moves the point.
        bridge.dispatch({
            component: "abs",
            actionName: "moveMath",
            componentIdx: byName("a").data.id,
            args: { x: 1, y: 1 },
        });
        expect([value("P", "x"), value("P", "y")]).toEqual([1, 1]);
    });

    it("an input's focused follows the reader's focus, and is not saved (#3677)", async () => {
        const source = `<p><textInput name="ti"/><mathInput name="mi"/>
<booleanInput name="bi"/><choiceInput name="ci"><choice>a</choice></choiceInput></p>`;
        const bridge = await load(source);
        const before = bridge.core.save_state();
        for (const [name, component] of [
            ["ti", "textInput"],
            ["mi", "mathInput"],
            ["bi", "booleanInput"],
            ["ci", "choiceInput"],
        ]) {
            const c = bridge.core.resolve_path(name);
            const focused = () =>
                bridge.table.value(bridge.table.cell(c, "focused")!);
            const focusChanged = (focused: boolean) =>
                bridge.dispatch({
                    component,
                    actionName: "focusChanged",
                    componentIdx: bridge._idByComponent.get(c)!,
                    args: { focused },
                });
            expect(focused(), name).toBe(0);
            focusChanged(true);
            expect(focused(), name).toBe(1);
            expect(bridge.core.save_state(), name).toEqual(before);
            focusChanged(false);
            expect(focused(), name).toBe(0);
        }
    });

    it("a fraction or a matrix input is focused while a box of it is (#3677)", async () => {
        const source = `<p><fractionInput name="f"/><matrixInput name="m" numRows="1" numColumns="2"/></p>`;
        const bridge = await load(source);
        for (const [name, component] of [
            ["f", "_fractionInputComponent"],
            ["m", "_matrixComponentInput"],
        ]) {
            const input = bridge.core.resolve_path(name);
            const within = (c: number | null): boolean =>
                c !== null && (c === input || within(bridge.table.parent(c)));
            const boxes = [...bridge._idByComponent.keys()].filter(
                (c) => bridge.table.componentType(c) === component && within(c),
            );
            expect(boxes, name).toHaveLength(2);
            const focused = () =>
                bridge.table.value(bridge.table.cell(input, "focused")!);
            const focusChanged = (box: number, focused: boolean) =>
                bridge.dispatch({
                    component: "mathInput",
                    actionName: "focusChanged",
                    componentIdx: bridge._idByComponent.get(box)!,
                    args: { focused },
                });
            for (const box of boxes) {
                focusChanged(box, true);
                expect(focused(), name).toBe(1);
                focusChanged(box, false);
                expect(focused(), name).toBe(0);
            }
        }
    });

    it("a regular polygon's radius control takes it to 0 and back (#5282)", async () => {
        const bridge = await load(`<graph>
  <shortDescription>polygons</shortDescription>
  <regularPolygon name="Q" center="(0,0)" circumradius="2" numSides="4"/>
  <regularPolygon name="R" vertices="(1,0) (3,0)" numSides="4"/>
  <regularPolygon name="S" vertices="(101,70) (103,71)" numSides="5"/>
</graph>`);
        const idOf = (name: string) =>
            bridge._idByComponent.get(bridge.core.resolve_path(name))!;
        // Its radius, as drawn: its first vertex's distance from the mean
        // of its vertices.
        const radius = (name: string) => {
            const vertices = bridge.flatDast().elements[idOf(name)].data.props
                .numericalVertices as number[][];
            const n = vertices.length;
            const cx = vertices.reduce((a, v) => a + v[0], 0) / n;
            const cy = vertices.reduce((a, v) => a + v[1], 0) / n;
            return Math.hypot(vertices[0][0] - cx, vertices[0][1] - cy);
        };
        const angle = (name: string) => {
            const [[x0, y0], [x1, y1]] = bridge.flatDast().elements[idOf(name)]
                .data.props.numericalVertices as number[][];
            return Math.atan2(y1 - y0, x1 - x0);
        };
        for (const name of ["Q", "R", "S"]) {
            const angle0 = angle(name);
            const changeRadius = (r: number) =>
                bridge.dispatch({
                    component: "regularPolygon",
                    actionName: "changeRadius",
                    componentIdx: idOf(name),
                    args: { radius: r },
                });
            changeRadius(0);
            // So small that it is shown as 0 (`displaySmallAsZero`, 1e-14);
            // beside a center as far out as S's a double has no such step.
            const shownAs0 = name === "S" ? 1e-12 : 1e-14;
            expect(radius(name), name).toBeLessThan(shownAs0);
            changeRadius(2.5);
            expect(radius(name), name).toBeCloseTo(2.5, 5);
            expect(angle(name), name).toBeCloseTo(angle0, 5);
            // A negative radius is that least one too.
            changeRadius(-1);
            expect(radius(name), name).toBeLessThan(shownAs0);
            changeRadius(1);
            expect(radius(name), name).toBeCloseTo(1, 5);
            expect(angle(name), name).toBeCloseTo(angle0, 5);
        }
    });

    it("a collapsible division opens and closes", async () => {
        const bridge = await load(`<aside name="a"><p>z</p></aside>
<section name="s" collapsible><p>y</p></section>
<section name="plain"><p>x</p></section>`);
        const props = (name: string) => {
            const c = bridge.core.resolve_path(name);
            const id = bridge._idByComponent.get(c)!;
            return (bridge.flatDast().elements[id] as any).data;
        };
        expect(props("plain").props).toMatchObject({
            collapsible: false,
            open: true,
        });
        // An aside starts closed, a collapsible section open (ADR 0084).
        for (const [name, component, startOpen] of [
            ["a", "aside", false],
            ["s", "section", true],
        ] as const) {
            expect(props(name).props).toMatchObject({
                collapsible: true,
                open: startOpen,
            });
            for (const [actionName, open] of [
                ["revealSection", true],
                ["closeSection", false],
                ["revealSection", true],
            ] as const) {
                bridge.dispatch({
                    component,
                    actionName,
                    componentIdx: props(name).id,
                    args: {},
                });
                expect(props(name).props.open).toBe(open);
            }
        }
    });

    // pretzel viewer group
    it("a pretzel lays out its problems, and a numbering is submitted", async () => {
        const bridge = await load(`<pretzel name="pz" maxNumColumns="3">
  <problem name="q1"><statement>one</statement><answer>A1</answer></problem>
  <problem name="q2"><statement>two</statement><answer>A2</answer></problem>
  <problem name="d" isDistractor><statement>three</statement><answer>A3</answer></problem>
  <problem name="q3"><statement>four</statement><answer>A4</answer></problem>
</pretzel>`);
        const elements = () => bridge.flatDast().elements as any[];
        const idOf = (name: string) =>
            bridge._idByComponent.get(bridge.core.resolve_path(name))!;
        const pretzel = () => elements()[idOf("pz")];
        /** The text of an element and those under it. */
        const text = (id: number | null): string => {
            if (id === null) return "";
            return (elements()[id].children as any[])
                .map((child) =>
                    typeof child === "string" ? child : text(child.id),
                )
                .join("")
                .trim();
        };
        const statements = ["one", "two", "three", "four"];
        const answers = ["A1", "A2", "A3", "A4"];
        const props = pretzel().data.props;
        expect(props).toMatchObject({
            mode: "pretzel",
            maxNumColumns: 3,
            numSubmissions: 0,
            disabled: false,
            delegateCheckWork: false,
        });
        // Each place: the statement and box of the problem shown there,
        // beside the answer of the problem before it that is no
        // distractor (a distractor's own), wrapping around.
        const shown: number[] = [];
        for (const place of props.places) {
            const k = statements.indexOf(text(place.statement));
            expect(k).toBeGreaterThanOrEqual(0);
            shown.push(k);
            const paired = k === 2 ? 2 : k === 0 ? 3 : k === 3 ? 1 : 0;
            expect(text(place.answer)).toBe(answers[paired]);
            // The given answer is its content alone, not a solution.
            expect(elements()[place.answer].name).toBe("span");
            expect(elements()[place.response].name).toBe("_pretzelResponse");
        }
        expect([...shown].sort()).toEqual([0, 1, 2, 3]);

        const type = (place: number, value: string) =>
            bridge.dispatch({
                component: "_pretzelResponse",
                actionName: "updateImmediateValue",
                componentIdx: pretzel().data.props.places[place].response,
                args: { text: value },
            });
        const submit = () =>
            bridge.dispatch({
                component: "pretzel",
                actionName: "submitAnswer",
                componentIdx: idOf("pz"),
                args: {},
            });
        // Numbered in order, the distractor marked x.
        const numbering = ["1", "2", "x", "3"];
        shown.forEach((k, place) => type(place, numbering[k]));
        const boxes = pretzel().data.props.places.map(
            (place: any) => elements()[place.response].data.props.value,
        );
        expect(boxes).toEqual(shown.map((k) => numbering[k]));
        submit();
        expect(pretzel().data.props).toMatchObject({
            creditAchieved: 1,
            numSubmissions: 1,
            justSubmitted: true,
        });
        // A change clears `justSubmitted`; a wrong numbering earns none.
        type(shown.indexOf(2), "4");
        expect(pretzel().data.props.justSubmitted).toBe(false);
        submit();
        expect(pretzel().data.props).toMatchObject({
            creditAchieved: 0,
            numSubmissions: 2,
            justSubmitted: true,
        });
    });

    // #3277: a textInput's typing is its immediateValue and moves `value`
    // only when entered; a math input's Enter or blur, sent without text,
    // enters its edit and parses no text "undefined".
    it("typing moves a typed input's value only when entered", async () => {
        const bridge =
            await load(`<textInput name="ti" prefill="a"/><text name="t">$ti</text>
<mathInput name="mi" prefill="x"/>`);
        const elements = () => bridge.flatDast().elements as any[];
        const idOf = (name: string) =>
            bridge._idByComponent.get(bridge.core.resolve_path(name))!;
        const props = (name: string) => elements()[idOf(name)].data.props;
        const text = (name: string): string => props(name).value;
        const act = (
            component: string,
            name: string,
            actionName: string,
            args: Record<string, unknown>,
        ) =>
            bridge.dispatch({
                component,
                actionName,
                componentIdx: idOf(name),
                args,
            });
        act("textInput", "ti", "updateImmediateValue", { text: "ab" });
        expect(props("ti").immediateValue).toBe("ab");
        expect(text("t")).toBe("a");
        act("textInput", "ti", "updateValue", {});
        expect(text("t")).toBe("ab");

        act("mathInput", "mi", "updateValue", {});
        expect(props("mi").text).toBe("x");
    });

    // #3359: MathQuill's LaTeX, parsed by the core with the input's
    // options. While the student types, the field is sent back what was
    // typed; once entered, it keeps what was typed (mathInput.box) until
    // the value changes from elsewhere.
    it("a math input takes LaTeX as typed and enters it", async () => {
        const bridge = await load(
            `<mathInput name="mi" prefill="x"/><mathInput name="n" bindValueTo="$k"/><number name="k">1</number>`,
        );
        const elements = () => bridge.flatDast().elements as any[];
        const idOf = (name: string) =>
            bridge._idByComponent.get(bridge.core.resolve_path(name))!;
        const props = (name: string) => elements()[idOf(name)].data.props;
        const act = (
            name: string,
            actionName: string,
            args: Record<string, unknown>,
        ) =>
            bridge.dispatch({
                component: "mathInput",
                actionName,
                componentIdx: idOf(name),
                args,
            });
        act("mi", "updateRawValue", { rawRendererValue: "\\frac{1}{" });
        // Half typed: the field keeps it, the expression is the blank.
        expect(props("mi").rawRendererValue).toBe("\\frac{1}{");
        act("mi", "updateRawValue", { rawRendererValue: "\\frac{1}{2}" });
        expect(props("mi").rawRendererValue).toBe("\\frac{1}{2}");
        expect(props("mi").text).toBe("1/2");
        act("mi", "updateValue", {});
        expect(props("mi").text).toBe("1/2");
        expect(props("mi").rawRendererValue).toBe("\\frac{1}{2}");

        // Bound to a number: the number typed, on Enter.
        act("n", "updateRawValue", { rawRendererValue: "5" });
        act("n", "updateValue", {});
        expect(props("n").text).toBe("5");
    });

    it("a math input's box keeps the LaTeX entered, until the value changes from elsewhere (mathInput.box)", async () => {
        const bridge = await load(
            `<math name="m">x</math><mathInput name="a" bindValueTo="$m"/><mathInput name="b" bindValueTo="$m"/>`,
        );
        const elements = () => bridge.flatDast().elements as any[];
        const idOf = (name: string) =>
            bridge._idByComponent.get(bridge.core.resolve_path(name))!;
        const props = (name: string) => elements()[idOf(name)].data.props;
        const act = (
            name: string,
            actionName: string,
            args: Record<string, unknown>,
        ) =>
            bridge.dispatch({
                component: "mathInput",
                actionName,
                componentIdx: idOf(name),
                args,
            });
        // Typed in the reader's notation: entered, the box keeps it.
        act("a", "updateRawValue", { rawRendererValue: "1/2" });
        act("a", "updateValue", {});
        expect(props("a").rawRendererValue).toBe("1/2");
        expect(props("a").text).toBe("1/2");
        // The other input, given the same value, shows its own LaTeX.
        expect(props("b").rawRendererValue).toBe(props("b").latex);
        // Changed from elsewhere: the box shows the new value.
        act("b", "updateRawValue", { rawRendererValue: "y" });
        act("b", "updateValue", {});
        expect(props("a").text).toBe("y");
        expect(props("a").rawRendererValue).toBe(props("a").latex);
    });

    it("a fraction or a matrix input's box enters the LaTeX typed into it on Enter, as its renderer sends it", async () => {
        const bridge = await load(
            `<fractionInput name="f"/><matrixInput name="m" numRows="1" numColumns="1"/><math name="mv">$m</math>`,
        );
        const elements = () => bridge.flatDast().elements as any[];
        const boxes = (name: string) => {
            const c = bridge.core.resolve_path(name);
            return elements()
                .filter((e) => e?.name === "mathInput")
                .map((e) => e.data.id)
                .filter((id) => {
                    let k = bridge._componentById.get(id);
                    while (k !== undefined && k !== null) {
                        if (k === c) return true;
                        k = bridge.table.parent(k);
                    }
                    return false;
                });
        };
        // A field's keystroke and its Enter, with no text: the box's value.
        const type = (id: number, latex: string) => {
            bridge.dispatch({
                component: "mathInput",
                actionName: "updateRawValue",
                componentIdx: id,
                args: { rawRendererValue: latex },
            });
            bridge.dispatch({
                component: "mathInput",
                actionName: "updateValue",
                componentIdx: id,
                args: {},
            });
        };
        const [numerator] = boxes("f");
        type(numerator, "2");
        expect(elements()[numerator].data.props.text).toBe("2");
        const [cell] = boxes("m");
        type(cell, "x2x");
        const mv = bridge._idByComponent.get(bridge.core.resolve_path("mv"))!;
        expect(elements()[mv].data.props.latex).not.toMatch(/＿/);
    });

    it("a circuit's first box holds 1 and is disabled", async () => {
        const bridge = await load(`<pretzel name="pz" mode="circuit">
  <problem><statement>one</statement><answer>A1</answer></problem>
  <problem><statement>two</statement><answer>A2</answer></problem>
</pretzel>`);
        const elements = bridge.flatDast().elements as any[];
        const props =
            elements[bridge._idByComponent.get(bridge.core.resolve_path("pz"))!]
                .data.props;
        expect(props.mode).toBe("circuit");
        expect(
            props.places.map((p: any) => elements[p.response].data.props),
        ).toEqual([
            { value: "1", disabled: true },
            { value: "", disabled: false },
        ]);
    });

    const golden = path.join(CELLS_CORE, "crates/cells-bench/golden");
    const documents = [
        ...fs
            .readdirSync(golden)
            .filter((f) => f.endsWith(".doenet"))
            .map((f) => path.join(golden, f)),
        path.join(CELLS_CORE, "fixtures/sir.doenet"),
    ];
    it.each(documents.map((f) => [path.basename(f), f]))(
        "in %s",
        async (_, file) => {
            const { refused } = await exercise(fs.readFileSync(file, "utf8"));
            expect(refused).toEqual([]);
        },
    );
});
