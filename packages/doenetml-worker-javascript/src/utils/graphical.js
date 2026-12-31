import me from "math-expressions";
import { convertValueToMathExpression } from "@doenet/utils";

export function returnAnchorAttributes() {
    return {
        anchor: {
            createComponentOfType: "point",
            // `anchor="(1,2)"` is held as its value (`literalAttribute.ts`)
            literalWhenNumeric: true,
            groupName: "positioning",
            description:
                "Coordinates of the anchor point used to position this component on a graph.",
        },
        positionFromAnchor: {
            createComponentOfType: "text",
            createStateVariable: "positionFromAnchor",
            defaultValue: "center",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            isLocation: true,
            groupName: "positioning",
            validValues: [
                {
                    value: "upperRight",
                    description:
                        "Place the component above and to the right of the anchor point.",
                },
                {
                    value: "upperLeft",
                    description:
                        "Place the component above and to the left of the anchor point.",
                },
                {
                    value: "lowerRight",
                    description:
                        "Place the component below and to the right of the anchor point.",
                },
                {
                    value: "lowerLeft",
                    description:
                        "Place the component below and to the left of the anchor point.",
                },
                {
                    value: "top",
                    description:
                        "Place the component directly above the anchor point.",
                },
                {
                    value: "bottom",
                    description:
                        "Place the component directly below the anchor point.",
                },
                {
                    value: "left",
                    description:
                        "Place the component directly to the left of the anchor point.",
                },
                {
                    value: "right",
                    description:
                        "Place the component directly to the right of the anchor point.",
                },
                {
                    value: "center",
                    description: "Center the component on the anchor point.",
                },
            ],
            description:
                "Where this component sits relative to its anchor point.",
        },
    };
}

/**
 * Shared control ordering attribute for graph-control-capable components.
 *
 * `controlOrder` uses 1-indexed slot semantics: the renderer fills slots 1, 2, 3, ...
 * with controls in order preference. A value of `0` (default) means no explicit slot
 * request: such controls are used to fill gaps between positive-order controls, and
 * their relative position may change based on what other controls request. Do not rely
 * on `controlOrder=0` to preserve authored position relative to controls with positive
 * orders; use matching positive orders to fix relative positions.
 */
export function returnGraphControlOrderAttribute() {
    return {
        createComponentOfType: "integer",
        createStateVariable: "controlOrder",
        defaultValue: 0,
        clamp: [0, Infinity],
        public: true,
        forRenderer: true,
        description:
            "Slot order for graph controls (1-indexed; 0 means no explicit slot request).",
    };
}

export function returnAnchorStateVariableDefinition() {
    return {
        anchor: {
            description:
                "The coordinates where this component is anchored on the graph.",
            defaultValue: me.fromText("(0,0)").tuples_to_vectors(),
            public: true,
            forRenderer: true,
            hasEssential: true,
            // a save holds a math-expression as its tree, so a restored value
            // must be made a math-expression again
            set: convertValueToMathExpression,
            isLocation: true,
            groupName: "positioning",
            shadowingInstructions: {
                createComponentOfType: "point",
            },
            returnDependencies: () => ({
                anchorAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "anchor",
                    variableNames: ["coords"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.anchorAttr) {
                    return {
                        setValue: {
                            anchor: dependencyValues.anchorAttr.stateValues
                                .coords,
                        },
                    };
                } else {
                    return { useEssentialOrDefaultValue: { anchor: true } };
                }
            },
            async inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                stateValues,
                initialChange,
            }) {
                // if not draggable, then disallow initial change
                if (initialChange && !(await stateValues.draggable)) {
                    return { success: false };
                }

                if (dependencyValues.anchorAttr) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "anchorAttr",
                                desiredValue: desiredStateVariableValues.anchor,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return {
                        success: true,
                        instructions: [
                            {
                                setEssentialValue: "anchor",
                                value: desiredStateVariableValues.anchor,
                            },
                        ],
                    };
                }
            },
        },
    };
}

/**
 * The coordinates of `anchor`, a math holding a point: its entries, or the
 * one coordinate it is when it is a single value.
 */
function anchorCoordinates(anchor) {
    const tree = anchor?.tree;
    if (Array.isArray(tree) && (tree[0] === "vector" || tree[0] === "tuple")) {
        return tree.slice(1);
    }
    return tree === undefined || tree === null ? [] : [tree];
}

export async function moveGraphicalObjectWithAnchorAction({
    x,
    y,
    z,
    transient,
    actionId,
    sourceInformation = {},
    skipRendererUpdate = false,
    componentIdx,
    component,
    componentType,
    coreFunctions,
}) {
    // A coordinate the move does not give (a move given `y` alone) stays
    // where the anchor has it.
    const given = [x, y, z];
    const current = anchorCoordinates(
        component ? await component.stateValues.anchor : undefined,
    );
    const numDimensions = Math.max(
        current.length,
        given.findLastIndex((value) => value !== undefined) + 1,
    );
    let components = ["vector"];
    for (let ind = 0; ind < numDimensions; ind++) {
        components.push(given[ind] ?? current[ind] ?? 0);
    }
    if (transient) {
        return await coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx,
                    stateVariable: "anchor",
                    value: me.fromAst(components),
                },
            ],
            transient,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    } else {
        return await coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx,
                    stateVariable: "anchor",
                    value: me.fromAst(components),
                },
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx,
                    componentType,
                },
                result: {
                    x,
                    y,
                    z,
                },
            },
        });
    }
}

/**
 * Whether every coordinate of `points` (arrays of numbers, or a number for
 * a point of one dimension, as a 1D vector's ends) is finite. A
 * move of a whole object (a line, segment, polygon, polyline, ray,
 * rectangle, vector or circle) whose points aren't all numbers is refused,
 * and the object snaps back (INTERACTION-1.1): a point it holds fixed that isn't
 * numerical (`(x, 0)`, a blank) leaves no relative position for the others
 * to keep (INTERACTION-1.4), which would otherwise be moved to `NaN`.
 */
export function allFinite(points) {
    return points.every((point) =>
        Array.isArray(point)
            ? point.every(Number.isFinite)
            : Number.isFinite(point),
    );
}
