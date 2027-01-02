/**
 * What a reader could do on a page, made up from what is drawn: for each
 * kind of element, the actions its renderer sends, as
 * `doenetml-core/src/cells/bridge/actions.ts` names them. They are plausible,
 * not right: an answer gets one expression and then another, whatever it
 * asks for.
 */
export type Action = {
    componentIdx: number;
    component: string;
    actionName: string;
    args: Record<string, unknown>;
};

type Element = {
    name: string;
    data: { id: number; props: Record<string, any> };
};

/** One thing a reader does: the actions a renderer sends for it. */
export type Interaction = { kind: string; actions: Action[] };

const shift = ([x, y]: number[]) => [x + 1, y + 0.5];
const all = (points: number[][]) =>
    Object.fromEntries(points.map((p, i) => [i, shift(p)]));

/** What `e` takes, in the order a reader might. */
function interactionsOf({ name, data: { id, props } }: Element): Interaction[] {
    const component = props.componentType ?? name;
    const act = (actionName: string, args = {}): Action => ({
        componentIdx: id,
        component,
        actionName,
        args,
    });
    const typed = (latex: string) => ({
        kind: "type",
        actions: [
            act("updateRawValue", { rawRendererValue: latex }),
            act("updateValue"),
        ],
    });
    const one = (kind: string, actionName: string, args = {}) => ({
        kind,
        actions: [act(actionName, args)],
    });
    const points: number[][] | undefined =
        props.numericalVertices ??
        props.numericalPoints ??
        props.numericalEndpoints;
    switch (name) {
        case "mathInput":
            return [typed("2"), typed("\\frac{x^2}{3}+1")];
        case "matrixInput":
            return [
                one("resize", "updateNumRows", { numRows: 2 }),
                one("resize", "updateNumColumns", { numColumns: 2 }),
            ];
        case "textInput":
        case "codeEditor":
            return [
                {
                    kind: "type",
                    actions: [
                        act("updateImmediateValue", { text: "hello" }),
                        act("updateValue"),
                    ],
                },
            ];
        case "numberInput":
            return [one("type", "updateValue", { value: 3 })];
        case "booleanInput":
            return [one("choose", "updateBoolean", { boolean: true })];
        case "choiceInput":
            return [
                one("choose", "updateSelectedIndices", {
                    selectedIndices: [1],
                }),
                one("choose", "updateSelectedIndices", {
                    selectedIndices: [2],
                }),
            ];
        case "slider":
            return [
                one("slide", "changeValue", {
                    value:
                        props.items?.[1] ??
                        (Number(props.from) + Number(props.to)) / 2,
                }),
            ];
        case "spreadsheet":
            return [
                one("type", "onChange", {
                    changes: [
                        [0, 0, "", "3"],
                        [1, 0, "", "x"],
                    ],
                }),
            ];
        case "point": {
            const at =
                props.numericalXs ?? props.numericalCoords ?? props.coords;
            const [x, y] = Array.isArray(at) ? at.map(Number) : [1, 1];
            return [
                one("drag", "move", {
                    x: (x || 0) + 1,
                    y: (y || 0) + 0.5,
                }),
                one("click", "pointClicked", { componentIdx: id }),
            ];
        }
        case "line":
            return points?.length === 2
                ? [
                      one("drag", "moveLine", {
                          point1coords: shift(points[0]),
                          point2coords: shift(points[1]),
                      }),
                  ]
                : [];
        case "lineSegment":
            return points?.length === 2
                ? [
                      one("drag", "moveLineSegment", {
                          point1coords: shift(points[0]),
                      }),
                      one("drag", "moveLineSegment", {
                          point1coords: shift(points[0]),
                          point2coords: shift(points[1]),
                      }),
                  ]
                : [];
        case "ray":
            return points?.length === 2
                ? [one("drag", "moveRay", { throughcoords: shift(points[1]) })]
                : [];
        case "vector":
            return points?.length === 2
                ? [
                      one("drag", "moveVector", {
                          headcoords: shift(points[1]),
                      }),
                      one("drag", "moveVector", {
                          tailcoords: shift(points[0]),
                          headcoords: shift(points[1]),
                      }),
                  ]
                : [];
        case "circle":
            return props.numericalCenter
                ? [
                      one("drag", "moveCircle", {
                          center: shift(props.numericalCenter),
                      }),
                  ]
                : [];
        case "polygon":
        case "polyline": {
            const move = name === "polygon" ? "movePolygon" : "movePolyline";
            return points?.length
                ? [
                      one("drag", move, {
                          pointCoords: { 0: shift(points[0]) },
                      }),
                      one("drag", move, { pointCoords: all(points) }),
                  ]
                : [];
        }
        case "graph":
            return [
                one("zoom", "changeBoundingBox", {
                    xMin: -5,
                    xMax: 5,
                    yMin: -4,
                    yMax: 6,
                }),
            ];
        case "updateValue":
            return [one("press", "updateValue")];
        case "callAction":
            return [one("press", "callAction")];
        case "triggerSet":
            return [one("press", "triggerActions")];
        case "hint":
            return [one("open", "toggle", { open: true })];
        case "solution":
        case "givenAnswer":
            return [one("open", "revealSolution")];
        case "section":
        case "division":
        case "aside":
        case "proof":
            return props.collapsible
                ? [
                      one("open", "revealSection"),
                      one("open", "closeSection"),
                      one("open", "revealSection"),
                  ]
                : [];
        case "paginatorControls":
            return [one("press", "setPage", { number: 2 })];
        case "animateFromSequence":
            return [one("press", "toggleAnimation")];
        case "subsetOfRealsInput":
            return [
                one("choose", "addPoint", { value: 1 }),
                one("choose", "toggleInterval", { intervalInd: 0 }),
            ];
        case "orbitalDiagramInput":
            return ["addRow", "addBox", "addUpArrow", "addDownArrow"].map(
                (name) => one("press", name),
            );
        case "matching":
            return [
                one("choose", "setMatch", { premiseSlot: 0, responseSlot: 0 }),
            ];
        case "cardSort":
            return [one("choose", "setMatch", { premiseSlot: 0, pile: "new" })];
        case "pretzel":
            return [one("submit", "submitAnswer")];
        case "video":
            return [
                one("play", "recordVideoReady", { duration: 10 }),
                one("play", "recordVideoStarted", {
                    beginTime: 0,
                    duration: 10,
                }),
            ];
        default:
            return [];
    }
}

/** The most of each element's kind that is used, of the many some pages
 * have: the first ones, as what later ones run is nearly the same. */
const EACH = 12;

/** The interactions of the elements drawn, in the page's order; the
 * answers' submissions apart. */
export function interactions(elements: (Element | null | undefined)[]) {
    const uses: Interaction[] = [];
    const submissions: Interaction[] = [];
    const seen = new Map<string, number>();
    for (const e of elements) {
        // An error box has no properties.
        if (!e?.data?.props) continue;
        const n = (seen.get(e.name) ?? 0) + 1;
        seen.set(e.name, n);
        if (n > EACH) continue;
        if (e.name === "answer") {
            submissions.push({
                kind: "submit",
                actions: [
                    {
                        componentIdx: e.data.id,
                        component: "answer",
                        actionName: "submitAnswer",
                        args: {},
                    },
                ],
            });
        } else uses.push(...interactionsOf(e));
    }
    return { uses, submissions };
}
