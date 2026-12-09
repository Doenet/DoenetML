import { returnGraphicalStyleDescriptionDefinitions } from "@doenet/utils";
import { codedDiagnostic } from "../utils/diagnostics";
import me from "math-expressions";
import {
    circleLayout,
    degrees,
    directedDegrees,
    edgesFromMatrix,
    edgesWithoutVertex,
    nextLabel,
    isBipartite,
    isTree,
    numComponents,
    sameEdge,
} from "../utils/discreteGraph";
import Polyline from "./Polyline";

/** A public array with one integer per vertex, such as `degrees[3]`. */
function perVertexIntegers({ name, description, entryPrefix, compute }) {
    return {
        description,
        public: true,
        isArray: true,
        entryPrefixes: [entryPrefix],
        shadowingInstructions: { createComponentOfType: "integer" },
        returnArraySizeDependencies: () => ({
            numVertices: {
                dependencyType: "stateVariable",
                variableName: "numVertices",
            },
        }),
        returnArraySize: ({ dependencyValues }) => [
            dependencyValues.numVertices,
        ],
        returnArrayDependenciesByKey: () => ({
            globalDependencies: {
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
                validEdges: {
                    dependencyType: "stateVariable",
                    variableName: "validEdges",
                },
            },
        }),
        arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
            const values = compute(
                globalDependencyValues.numVertices,
                globalDependencyValues.validEdges,
            );
            const result = {};
            for (const arrayKey of arrayKeys) {
                result[arrayKey] = values[arrayKey];
            }
            return { setValue: { [name]: result } };
        },
    };
}

/** A public boolean or number computed from the vertices and edges. */
function graphProperty({ name, description, type, highlighted, compute }) {
    return {
        description,
        highlighted,
        public: true,
        shadowingInstructions: { createComponentOfType: type },
        returnDependencies: () => ({
            numVertices: {
                dependencyType: "stateVariable",
                variableName: "numVertices",
            },
            validEdges: {
                dependencyType: "stateVariable",
                variableName: "validEdges",
            },
            edgeWeights: {
                dependencyType: "stateVariable",
                variableName: "edgeWeights",
            },
        }),
        definition: ({ dependencyValues }) => ({
            setValue: {
                [name]: compute(dependencyValues),
            },
        }),
    };
}

/**
 * A graph in the graph-theory sense: vertices joined by edges, drawn on a
 * `<graph>`. Vertices, dragging and constraints come from `<polyline>`; this
 * class adds the edges, which are pairs of vertex numbers (1-based).
 */
export default class DiscreteGraph extends Polyline {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            toggleEdge: this.toggleEdge.bind(this),
            addVertex: this.addVertex.bind(this),
            deleteVertex: this.deleteVertex.bind(this),
            reset: this.reset.bind(this),
            resetEdges: this.reset.bind(this),
            moveDiscreteGraph: this.movePolyline.bind(this),
            discreteGraphClicked: this.polylineClicked.bind(this),
            discreteGraphFocused: this.polylineFocused.bind(this),
        });
    }
    static componentType = "discreteGraph";

    static componentDocs = {
        summary:
            "A graph of vertices joined by edges, as in graph theory, drawn on a graph",
    };

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.numVertices = {
            createComponentOfType: "integer",
            description:
                "How many vertices to place evenly around a circle in the middle of the graph, when `vertices` is not given.",
        };

        attributes.edges = {
            createComponentOfType: "pointList",
            description:
                "The edges, each a pair of vertices, such as `(1,2) (2,3)`. A vertex is given by its number (vertices are numbered from 1 in the order of `vertices`) or by its label, such as `(A,B)`.",
            highlighted: true,
        };

        attributes.vertexLabels = {
            createComponentOfType: "textList",
            description:
                "A label for each vertex, in the order of `vertices`, such as `A B C`. Edges can then name vertices by label.",
            highlighted: true,
        };

        attributes.weights = {
            createComponentOfType: "numberList",
            description:
                "A weight for each edge, in the order of `edges`, drawn at the middle of the edge.",
            highlighted: true,
        };

        attributes.directed = {
            createComponentOfType: "boolean",
            highlighted: true,
            description:
                "Whether each edge goes one way, from its first vertex to its second, drawn as an arrow. With an adjacency matrix, the graph is directed unless the matrix is symmetric.",
        };

        attributes.editable = {
            createComponentOfType: "boolean",
            createStateVariable: "editable",
            defaultValue: false,
            public: true,
            forRenderer: true,
            highlighted: true,
            description:
                "Whether students can change the graph. Selecting one vertex and then another adds the edge between them, or removes it if it is already there. Clicking an empty spot adds a vertex there; pressing Delete removes the selected vertex and its edges.",
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            ...super.returnChildGroups(),
            // a <matrix>, or $m of a <matrixInput>, which is a math
            { group: "matrices", componentTypes: ["math"] },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // The total length of the path through the vertices in order means
        // nothing for a graph.
        delete stateVariableDefinitions.length;

        Object.assign(
            stateVariableDefinitions,
            returnGraphicalStyleDescriptionDefinitions({
                kind: "stroke",
                noun: "discrete-graph",
            }),
        );

        // The edges of an adjacency matrix child, if there is one.
        stateVariableDefinitions.matrixEdges = {
            returnDependencies: () => ({
                matrixChild: {
                    dependencyType: "child",
                    childGroups: ["matrices"],
                    variableNames: ["value"],
                },
            }),
            definition({ dependencyValues }) {
                const tree =
                    dependencyValues.matrixChild[0]?.stateValues.value.tree;
                if (!Array.isArray(tree) || tree[0] !== "matrix") {
                    return { setValue: { matrixEdges: null } };
                }
                const entries = tree[2].slice(1).map((row) =>
                    row.slice(1).map((x) => {
                        // a blank cell, as a student fills in a
                        // matrixInput, is no edge
                        const v = me.fromAst(x).evaluate_to_constant();
                        return Number.isFinite(v) ? v : 0;
                    }),
                );
                return {
                    setValue: {
                        matrixEdges: {
                            numVertices: entries.length,
                            ...edgesFromMatrix(entries),
                        },
                    },
                };
            },
        };

        stateVariableDefinitions.directed = {
            description:
                "Whether each edge goes one way, from its first vertex to its second.",
            public: true,
            forRenderer: true,
            shadowingInstructions: { createComponentOfType: "boolean" },
            returnDependencies: () => ({
                directedAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "directed",
                    variableNames: ["value"],
                },
                matrixEdges: {
                    dependencyType: "stateVariable",
                    variableName: "matrixEdges",
                },
            }),
            definition({ dependencyValues: { directedAttr, matrixEdges } }) {
                const directed = directedAttr
                    ? directedAttr.stateValues.value
                    : Boolean(matrixEdges && !matrixEdges.symmetric);
                return { setValue: { directed } };
            },
        };

        // The vertices as the author gave them, each [x, y, label, id]. The
        // id is the vertex's original number, so an edge can be matched to
        // the author's edges after vertices are added or deleted. Without
        // `vertices`, they go evenly around a circle in the middle of the
        // graph.
        stateVariableDefinitions.initialVertices = {
            returnDependencies: () => ({
                verticesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "vertices",
                    variableNames: ["points"],
                },
                numVerticesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "numVertices",
                    variableNames: ["value"],
                },
                vertexLabelsAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "vertexLabels",
                    variableNames: ["texts"],
                },
                matrixEdges: {
                    dependencyType: "stateVariable",
                    variableName: "matrixEdges",
                },
                graphAncestor: {
                    dependencyType: "ancestor",
                    componentType: "graph",
                    variableNames: ["xMin", "xMax", "yMin", "yMax"],
                },
            }),
            definition({ dependencyValues: d }) {
                const points = d.verticesAttr?.stateValues.points;
                const labels = d.vertexLabelsAttr?.stateValues.texts ?? [];
                const numFromAttr = d.numVerticesAttr?.stateValues.value;
                const n =
                    points?.length ??
                    d.matrixEdges?.numVertices ??
                    (Number.isInteger(numFromAttr) && numFromAttr >= 0
                        ? numFromAttr
                        : labels.length);

                let coords;
                if (points) {
                    coords = points.map((p) =>
                        [0, 1].map((i) => p[i]?.evaluate_to_constant() ?? NaN),
                    );
                } else {
                    const {
                        xMin = -10,
                        xMax = 10,
                        yMin = -10,
                        yMax = 10,
                    } = d.graphAncestor?.stateValues ?? {};
                    coords = circleLayout(
                        n,
                        [(xMin + xMax) / 2, (yMin + yMax) / 2],
                        0.35 * Math.min(xMax - xMin, yMax - yMin),
                    );
                }
                return {
                    setValue: {
                        initialVertices: coords.map(([x, y], i) => [
                            x,
                            y,
                            labels[i] ?? "",
                            i + 1,
                        ]),
                    },
                };
            },
        };

        // The vertices now, each [x, y, label, id]: the author's, moved,
        // added to or deleted by the student.
        stateVariableDefinitions.currentVertices = {
            hasEssential: true,
            returnDependencies: () => ({
                initialVertices: {
                    dependencyType: "stateVariable",
                    variableName: "initialVertices",
                },
            }),
            definition: ({ dependencyValues }) => ({
                useEssentialOrDefaultValue: {
                    currentVertices: {
                        defaultValue: dependencyValues.initialVertices,
                    },
                },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "currentVertices",
                        value: desiredStateVariableValues.currentVertices,
                    },
                ],
            }),
        };

        stateVariableDefinitions.numVertices = {
            ...stateVariableDefinitions.numVertices,
            description: "The number of vertices.",
            shadowingInstructions: { createComponentOfType: "integer" },
            returnDependencies: () => ({
                currentVertices: {
                    dependencyType: "stateVariable",
                    variableName: "currentVertices",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    numVertices: dependencyValues.currentVertices.length,
                },
            }),
        };

        stateVariableDefinitions.numDimensions = {
            ...stateVariableDefinitions.numDimensions,
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { numDimensions: 2 } }),
        };

        // Polyline reads vertex positions from the `vertices` attribute; here
        // they come from currentVertices, and dragging writes back to it.
        Object.assign(stateVariableDefinitions.unconstrainedVertices, {
            returnArrayDependenciesByKey({ arrayKeys }) {
                const dependenciesByKey = {};
                for (const arrayKey of arrayKeys) {
                    const [i, dim] = arrayKey.split(",").map(Number);
                    dependenciesByKey[arrayKey] = {
                        desiredUnconstrainedVertices: {
                            dependencyType: "stateVariable",
                            variableName: `desiredUnconstrainedVertexX${i + 1}_${dim + 1}`,
                        },
                    };
                }
                return {
                    globalDependencies: {
                        currentVertices: {
                            dependencyType: "stateVariable",
                            variableName: "currentVertices",
                        },
                    },
                    dependenciesByKey,
                };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                const unconstrainedVertices = {};
                for (const arrayKey of arrayKeys) {
                    const [i, dim] = arrayKey.split(",").map(Number);
                    const x = globalDependencyValues.currentVertices[i]?.[dim];
                    unconstrainedVertices[arrayKey] = me.fromAst(
                        Number.isFinite(x) ? x : "＿",
                    );
                }
                return { setValue: { unconstrainedVertices } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyNamesByKey,
            }) {
                const vertices = globalDependencyValues.currentVertices.map(
                    (v) => [...v],
                );
                const instructions = [];
                for (const [arrayKey, value] of Object.entries(
                    desiredStateVariableValues.unconstrainedVertices,
                )) {
                    const [i, dim] = arrayKey.split(",").map(Number);
                    const x =
                        typeof value === "number"
                            ? value
                            : value?.evaluate_to_constant?.();
                    if (!Number.isFinite(x) || !vertices[i]) {
                        return { success: false };
                    }
                    vertices[i][dim] = x;
                    instructions.push({
                        setDependency:
                            dependencyNamesByKey[arrayKey]
                                .desiredUnconstrainedVertices,
                        desiredValue: value,
                    });
                }
                instructions.push({
                    setDependency: "currentVertices",
                    desiredValue: vertices,
                });
                return { success: true, instructions };
            },
        });

        stateVariableDefinitions.vertexLabels = {
            forRenderer: true,
            returnDependencies: () => ({
                currentVertices: {
                    dependencyType: "stateVariable",
                    variableName: "currentVertices",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    vertexLabels: dependencyValues.currentVertices.map(
                        (v) => v[2],
                    ),
                },
            }),
        };

        // The edges as the author wrote them, each [from, to, weight], from
        // the adjacency matrix if there is one, else from `edges`. An edge
        // that doesn't join two different, existing vertices is left out,
        // with a warning for the author.
        stateVariableDefinitions.authoredEdges = {
            returnDependencies: () => ({
                edgesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "edges",
                    variableNames: ["points"],
                },
                weightsAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "weights",
                    variableNames: ["numbers"],
                },
                initialVertices: {
                    dependencyType: "stateVariable",
                    variableName: "initialVertices",
                },
                matrixEdges: {
                    dependencyType: "stateVariable",
                    variableName: "matrixEdges",
                },
            }),
            definition({ dependencyValues }) {
                const weights =
                    dependencyValues.weightsAttr?.stateValues.numbers ?? [];
                const numVertices = dependencyValues.initialVertices.length;
                const vertexLabels = dependencyValues.initialVertices.map(
                    (v) => v[2],
                );
                const authoredEdges = [];
                const diagnostics = [];

                function vertexNumber(x) {
                    const labelIndex = vertexLabels.indexOf(x.toString());
                    if (labelIndex !== -1) {
                        return labelIndex + 1;
                    }
                    const v = x.evaluate_to_constant();
                    return Number.isInteger(v) && v >= 1 && v <= numVertices
                        ? v
                        : null;
                }

                const candidates = dependencyValues.matrixEdges
                    ? dependencyValues.matrixEdges.edges.map(([a, b, w]) => [
                          [a, b],
                          w,
                      ])
                    : (
                          dependencyValues.edgesAttr?.stateValues.points ?? []
                      ).map((point, i) => [
                          point.map(vertexNumber),
                          weights[i],
                      ]);

                for (const [i, [ends, weight]] of candidates.entries()) {
                    if (
                        ends.length === 2 &&
                        ends.every((v) => v !== null && v <= numVertices) &&
                        ends[0] !== ends[1]
                    ) {
                        authoredEdges.push([
                            ...ends,
                            Number.isFinite(weight) ? weight : null,
                        ]);
                    } else {
                        diagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0267",
                                args: { edgeNumber: i + 1, numVertices },
                            }),
                        );
                    }
                }

                return {
                    setValue: { authoredEdges },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        // The edges now, each [from, to, weight]: the authored ones, changed
        // by the student if the graph is editable.
        stateVariableDefinitions.currentEdges = {
            hasEssential: true,
            returnDependencies: () => ({
                authoredEdges: {
                    dependencyType: "stateVariable",
                    variableName: "authoredEdges",
                },
            }),
            definition: ({ dependencyValues }) => ({
                useEssentialOrDefaultValue: {
                    currentEdges: {
                        defaultValue: dependencyValues.authoredEdges,
                    },
                },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "currentEdges",
                        value: desiredStateVariableValues.currentEdges,
                    },
                ],
            }),
        };

        stateVariableDefinitions.validEdges = {
            forRenderer: true,
            additionalStateVariablesDefined: [
                { variableName: "edgeWeights", forRenderer: true },
            ],
            returnDependencies: () => ({
                currentEdges: {
                    dependencyType: "stateVariable",
                    variableName: "currentEdges",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    validEdges: dependencyValues.currentEdges.map(([a, b]) => [
                        a,
                        b,
                    ]),
                    edgeWeights: dependencyValues.currentEdges.map((e) => e[2]),
                },
            }),
        };

        stateVariableDefinitions.numEdges = {
            description: "The number of edges.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                validEdges: {
                    dependencyType: "stateVariable",
                    variableName: "validEdges",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: { numEdges: dependencyValues.validEdges.length },
            }),
        };

        stateVariableDefinitions.edges = {
            description:
                "The edges, each a pair of vertex numbers. `edge2` is the second edge; `edgeVertex2_1` is the number of its first vertex.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
                returnWrappingComponents(prefix) {
                    if (prefix === "edgeVertex") {
                        return [];
                    }
                    // an edge, or the whole array: write each edge as (1,2)
                    return [
                        [
                            "point",
                            {
                                componentType: "mathList",
                                isAttributeNamed: "xs",
                            },
                        ],
                    ];
                },
            },
            isArray: true,
            numDimensions: 2,
            entryPrefixes: ["edgeVertex", "edge"],
            returnEntryDimensions: (prefix) => (prefix === "edge" ? 1 : 0),
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "edgeVertex") {
                    // edgeVertex1_2 is the second vertex of the first edge
                    const indices = varEnding
                        .split("_")
                        .map((x) => Number(x) - 1);
                    const valid =
                        indices.length === 2 &&
                        indices.every((x) => Number.isInteger(x) && x >= 0) &&
                        (!arraySize ||
                            indices.every((x, i) => x < arraySize[i]));
                    return valid ? [String(indices)] : [];
                }
                // edge3 is both vertices of the third edge
                const edgeInd = Number(varEnding) - 1;
                if (!(Number.isInteger(edgeInd) && edgeInd >= 0)) {
                    return [];
                }
                if (!arraySize) {
                    return [edgeInd + ",0"];
                }
                return edgeInd < arraySize[0]
                    ? [edgeInd + ",0", edgeInd + ",1"]
                    : [];
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "edges") {
                    return propIndex.length === 1
                        ? "edge" + propIndex[0]
                        : `edgeVertex${propIndex[0]}_${propIndex[1]}`;
                }
                if (!varName.startsWith("edgeVertex")) {
                    const edgeNum = Number(varName.slice(4));
                    if (Number.isInteger(edgeNum) && edgeNum > 0) {
                        return `edgeVertex${edgeNum}_${propIndex[0]}`;
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                numEdges: {
                    dependencyType: "stateVariable",
                    variableName: "numEdges",
                },
            }),
            returnArraySize: ({ dependencyValues }) => [
                dependencyValues.numEdges,
                2,
            ],
            returnArrayDependenciesByKey: () => ({
                globalDependencies: {
                    validEdges: {
                        dependencyType: "stateVariable",
                        variableName: "validEdges",
                    },
                },
            }),
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                const edges = {};
                for (const arrayKey of arrayKeys) {
                    const [edgeInd, end] = arrayKey.split(",").map(Number);
                    edges[arrayKey] =
                        globalDependencyValues.validEdges[edgeInd][end];
                }
                return { setValue: { edges } };
            },
        };

        stateVariableDefinitions.degrees = perVertexIntegers({
            name: "degrees",
            description:
                "The degree of each vertex: how many edge ends touch it. `$g.degrees[2]` is the degree of the second vertex.",
            entryPrefix: "degree",
            compute: degrees,
        });
        stateVariableDefinitions.outDegrees = perVertexIntegers({
            name: "outDegrees",
            description:
                "For a directed graph, how many edges leave each vertex. `$g.outDegrees[2]` is for the second vertex.",
            entryPrefix: "outDegree",
            compute: (n, edges) => directedDegrees(n, edges, 0),
        });
        stateVariableDefinitions.inDegrees = perVertexIntegers({
            name: "inDegrees",
            description:
                "For a directed graph, how many edges arrive at each vertex. `$g.inDegrees[2]` is for the second vertex.",
            entryPrefix: "inDegree",
            compute: (n, edges) => directedDegrees(n, edges, 1),
        });

        stateVariableDefinitions.numComponents = graphProperty({
            name: "numComponents",
            description:
                "How many connected pieces the graph is in, ignoring edge direction.",
            type: "integer",
            compute: ({ numVertices, validEdges }) =>
                numComponents(numVertices, validEdges),
        });
        stateVariableDefinitions.isConnected = graphProperty({
            name: "isConnected",
            description:
                "Whether every vertex can be reached from every other, ignoring edge direction.",
            type: "boolean",
            highlighted: true,
            compute: ({ numVertices, validEdges }) =>
                numVertices > 0 && numComponents(numVertices, validEdges) === 1,
        });
        stateVariableDefinitions.isTree = graphProperty({
            name: "isTree",
            description:
                "Whether the graph is a tree: connected, with no cycles.",
            type: "boolean",
            highlighted: true,
            compute: ({ numVertices, validEdges }) =>
                isTree(numVertices, validEdges),
        });
        stateVariableDefinitions.isBipartite = graphProperty({
            name: "isBipartite",
            description:
                "Whether the vertices split into two groups with every edge going between the groups.",
            type: "boolean",
            highlighted: true,
            compute: ({ numVertices, validEdges }) =>
                isBipartite(numVertices, validEdges),
        });
        stateVariableDefinitions.totalWeight = graphProperty({
            name: "totalWeight",
            description: "The sum of the weights of the edges.",
            type: "number",
            highlighted: true,
            compute: ({ edgeWeights }) =>
                edgeWeights.reduce((sum, w) => sum + (w ?? 0), 0),
        });

        // A point constrained to a graph snaps to its nearest vertex.
        // ponytail: vertices only; measure distance to the edge segments too
        // if authors want points that slide along edges.
        stateVariableDefinitions.nearestPoint = {
            returnDependencies: () => ({
                numericalVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numericalVertices",
                },
            }),
            definition({ dependencyValues }) {
                const vertices = dependencyValues.numericalVertices.filter(
                    (v) => v.every(Number.isFinite),
                );
                return {
                    setValue: {
                        nearestPoint({ variables, scales }) {
                            const x1 = variables.x1?.evaluate_to_constant();
                            const x2 = variables.x2?.evaluate_to_constant();
                            if (!(Number.isFinite(x1) && Number.isFinite(x2))) {
                                return {};
                            }
                            let closest = {};
                            let closestDistance2 = Infinity;
                            for (const [vx, vy] of vertices) {
                                const distance2 =
                                    ((x1 - vx) / scales[0]) ** 2 +
                                    ((x2 - vy) / scales[1]) ** 2;
                                if (distance2 < closestDistance2) {
                                    closestDistance2 = distance2;
                                    closest = { x1: vx, x2: vy };
                                }
                            }
                            if (
                                variables.x3 !== undefined &&
                                vertices.length > 0
                            ) {
                                closest.x3 = 0;
                            }
                            return closest;
                        },
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }

    /**
     * Add the edge between two vertices (numbered from 1), or remove it if
     * it is there. An edge the author wrote keeps its weight if it is added
     * back.
     */
    async toggleEdge({ from, to, ...updateArgs }) {
        const numVertices = await this.stateValues.numVertices;
        const isVertex = (v) =>
            Number.isInteger(v) && v >= 1 && v <= numVertices;
        if (
            !(await this.stateValues.editable) ||
            !isVertex(from) ||
            !isVertex(to) ||
            from === to
        ) {
            return;
        }
        const directed = await this.stateValues.directed;
        const edge = [from, to];
        const currentEdges = await this.stateValues.currentEdges;
        let newEdges = currentEdges.filter(
            (e) => !sameEdge([e[0], e[1]], edge, directed),
        );
        if (newEdges.length === currentEdges.length) {
            // authored edges are numbered by vertex id
            const vertices = await this.stateValues.currentVertices;
            const ids = [vertices[from - 1][3], vertices[to - 1][3]];
            const authored = (await this.stateValues.authoredEdges).find((e) =>
                sameEdge([e[0], e[1]], ids, directed),
            );
            newEdges = [...currentEdges, [from, to, authored?.[2] ?? null]];
        }
        await this.updateGraph({ edges: newEdges, ...updateArgs });
    }

    /** Add a vertex at (x, y), labelled with the next free letter. */
    async addVertex({ x, y, ...updateArgs }) {
        if (
            !(await this.stateValues.editable) ||
            !Number.isFinite(x) ||
            !Number.isFinite(y)
        ) {
            return;
        }
        const vertices = await this.stateValues.currentVertices;
        const id = Math.max(0, ...vertices.map((v) => v[3])) + 1;
        const label = nextLabel(vertices.map((v) => v[2]));
        await this.updateGraph({
            vertices: [...vertices, [x, y, label, id]],
            ...updateArgs,
        });
    }

    /** Delete a vertex (numbered from 1) and its edges. */
    async deleteVertex({ vertex, ...updateArgs }) {
        const vertices = await this.stateValues.currentVertices;
        if (
            !(await this.stateValues.editable) ||
            !Number.isInteger(vertex) ||
            vertex < 1 ||
            vertex > vertices.length
        ) {
            return;
        }
        await this.updateGraph({
            vertices: vertices.filter((_, i) => i !== vertex - 1),
            edges: edgesWithoutVertex(
                await this.stateValues.currentEdges,
                vertex,
            ),
            ...updateArgs,
        });
    }

    /** Put back the author's vertices and edges. */
    async reset(updateArgs = {}) {
        if (!(await this.stateValues.editable)) {
            return;
        }
        await this.updateGraph({
            vertices: await this.stateValues.initialVertices,
            edges: await this.stateValues.authoredEdges,
            ...updateArgs,
        });
    }

    async updateGraph({
        vertices,
        edges,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        const updateInstructions = [];
        for (const [stateVariable, value] of [
            ["currentVertices", vertices],
            ["currentEdges", edges],
        ]) {
            if (value) {
                updateInstructions.push({
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable,
                    value,
                });
            }
        }
        const result = {};
        if (vertices) {
            result.vertices = vertices.map(([x, y, label]) => [x, y, label]);
        }
        if (edges) {
            result.edges = edges.map(([a, b]) => [a, b]);
        }
        await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate: true,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result,
            },
        });
        return await this.coreFunctions.triggerChainedActions({
            componentIdx: this.componentIdx,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }
}
