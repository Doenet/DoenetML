import CompositeComponent from "./abstract/CompositeComponent";
import me from "math-expressions";
import { codedDiagnostic } from "../utils/diagnostics";
import {
    branchCanChange,
    numReplacementsCanChange,
} from "../utils/decidedByDoenetML";
export default class Intersection extends CompositeComponent {
    static componentType = "intersection";

    static componentDocs = {
        summary: "Renders intersections between graphical objects",
    };
    static allowInSchemaAsComponent = ["point"];

    static stateVariableToEvaluateAfterReplacements =
        "readyToExpandWhenResolved";

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.asList = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "asList",
            defaultValue: true,
            description:
                "Whether to render the items separated by commas (true) or with no separator (false).",
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "lines",
                componentTypes: ["line", "lineSegment"],
            },
            {
                group: "circles",
                componentTypes: ["circle"],
            },
            {
                group: "polygonsPolylines",
                componentTypes: ["polygon", "polyline"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.lineChildren = {
            returnDependencies: () => ({
                lineChildren: {
                    dependencyType: "child",
                    childGroups: ["lines"],
                    variableNames: [
                        "numDimensions",
                        "numericalPoints",
                        "numericalEndpoints",
                    ],
                    variablesOptional: true,
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    lineChildren: dependencyValues.lineChildren,
                },
            }),
        };

        stateVariableDefinitions.circleChildren = {
            returnDependencies: () => ({
                circleChildren: {
                    dependencyType: "child",
                    childGroups: ["circles"],
                    variableNames: ["numericalCenter", "numericalRadius"],
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    circleChildren: dependencyValues.circleChildren,
                },
            }),
        };

        stateVariableDefinitions.polyChildren = {
            returnDependencies: () => ({
                polyChildren: {
                    dependencyType: "child",
                    childGroups: ["polygonsPolylines"],
                    variableNames: ["numDimensions", "numericalVertices"],
                },
            }),
            definition: ({ dependencyValues, componentInfoObjects }) => ({
                setValue: {
                    polyChildren: dependencyValues.polyChildren.map((child) => {
                        if (
                            componentInfoObjects.isInheritedComponentType({
                                inheritedComponentType: child.componentType,
                                baseComponentType: "polygon",
                            })
                        ) {
                            child = { ...child };
                            child.stateValues = { ...child.stateValues };
                            child.stateValues.isPolygon = true;
                        }
                        return child;
                    }),
                },
            }),
        };

        stateVariableDefinitions.readyToExpandWhenResolved = {
            returnDependencies: () => ({
                lineChildren: {
                    dependencyType: "stateVariable",
                    variableName: "lineChildren",
                },
                circleChildren: {
                    dependencyType: "stateVariable",
                    variableName: "circleChildren",
                },
                polyChildren: {
                    dependencyType: "stateVariable",
                    variableName: "polyChildren",
                },
            }),
            markStale: () => ({ updateReplacements: true }),
            definition: function () {
                return { setValue: { readyToExpandWhenResolved: true } };
            },
        };

        return stateVariableDefinitions;
    }

    static async createSerializedReplacements({
        component,
        componentInfoObjects,
        nComponents,
        workspace,
    }) {
        if (workspace.replacementsCreated === undefined) {
            workspace.replacementsCreated = 0;
        }

        let diagnostics = [];

        const lineChildren = await component.stateValues.lineChildren;
        const circleChildren = await component.stateValues.circleChildren;
        const polyChildren = await component.stateValues.polyChildren;

        let lines = lineChildren.map((x) => x.stateValues);
        let numLines = lines.length;

        let circles = circleChildren.map((x) => x.stateValues);
        let numCircles = circles.length;

        let polys = polyChildren.map((x) => x.stateValues);
        let numPolys = polys.length;

        let totNums = numLines + numCircles + numPolys;

        // More than two items is a condition decided again each time the
        // replacements are, so it is reported on the condition channel: it
        // goes away when an item does, as when a case holding one is no
        // longer shown (#958, B33). Its level follows where the items come
        // from (DIAGNOSTICS-2.2): a warning when they are written, an info when one
        // of them is in content that can come to be other content, or is
        // made by a composite whose number of replacements can change.
        let tooManyItems = [];
        if (totNums > 2) {
            const ctx = component.coreFunctions?.changeContext?.();
            const countCanChange =
                ctx !== undefined &&
                [...lineChildren, ...circleChildren, ...polyChildren].some(
                    (child) => itemCanGo(child, ctx),
                );
            tooManyItems.push(
                codedDiagnostic({
                    type: countCanChange ? "info" : "warning",
                    code: "doenet-w0055",
                }),
            );
        }
        workspace.conditionDiagnostics = {
            ...workspace.conditionDiagnostics,
            moreThanTwoItems: tooManyItems,
        };

        if (totNums !== 2) {
            return { replacements: [], diagnostics, nComponents };
        }

        let points = [];

        if (numCircles === 2) {
            points = intersectTwoCircles(circles);
        } else if (numLines === 2) {
            points = intersectTwoLines(lines);
        } else if (numPolys === 2) {
            points = intersectTwoPolys(polys);
        } else {
            if (numCircles === 1) {
                if (numLines === 1) {
                    points = intersectLineAndCircle(lines[0], circles[0]);
                } else {
                    points = intersectPolyAndCircle(polys[0], circles[0]);
                }
            } else {
                points = intersectLineAndPoly(lines[0], polys[0]);
            }
        }

        if (points.length === 0) {
            return { replacements: [], diagnostics, nComponents };
        }

        const stateIdInfo = {
            prefix: `${component.stateId}|`,
            num: workspace.replacementsCreated,
        };

        let serializedReplacements = points.map((pt) => ({
            type: "serialized",
            componentType: "point",
            componentIdx: nComponents++,
            stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
            state: {
                coords: me.fromAst(["vector", ...pt]),
                draggable: false,
                fixed: true,
            },
            attributes: {},
            doenetAttributes: {},
            children: [],
        }));

        workspace.replacementsCreated = stateIdInfo.num;

        return {
            replacements: serializedReplacements,
            diagnostics,
            nComponents,
        };
    }

    static async calculateReplacementChanges({
        component,
        components,
        componentInfoObjects,
        nComponents,
        workspace,
    }) {
        let diagnostics = [];

        let replacementChanges = [];

        const stateIdInfo = {
            prefix: `${component.stateId}|`,
            num: workspace.replacementsCreated,
        };

        let replacementResults = await this.createSerializedReplacements({
            component,
            components,
            componentInfoObjects,
            nComponents,
            workspace,
        });

        let serializedIntersections = replacementResults.replacements;
        diagnostics.push(...replacementResults.diagnostics);
        const newNComponents = replacementResults.nComponents;

        let nNewIntersections = serializedIntersections.length;

        let recreateReplacements = true;

        if (nNewIntersections === component.replacements.length) {
            recreateReplacements = false;

            for (let ind = 0; ind < nNewIntersections; ind++) {
                if (
                    serializedIntersections[ind].componentType !==
                    component.replacements[ind].componentType
                ) {
                    // found a different type of replacement, so recreate from scratch
                    recreateReplacements = true;
                    break;
                }
                // only need to change state variables

                if (serializedIntersections[ind].state === undefined) {
                    // Note: No state by which to update intersection component, so recreating
                    break;
                }
                if (serializedIntersections[ind].componentType !== "point") {
                    // Note: Have not implemented state changes for an intersection that results in this component type, so recreating`,
                    recreateReplacements = true;
                    break;
                }

                let replacementInstruction = {
                    changeType: "updateStateVariables",
                    component: component.replacements[ind],
                    stateChanges: {
                        coords: serializedIntersections[ind].state.coords,
                    },
                };
                replacementChanges.push(replacementInstruction);
            }
        }

        if (recreateReplacements === false) {
            // reset replacementsCreated to overwrite any changes made in createSerializedReplacements
            workspace.replacementsCreated = stateIdInfo.num;
            return { replacementChanges, diagnostics, nComponents };
        }

        // replace with new intersection
        let replacementInstruction = {
            changeType: "add",
            changeTopLevelReplacements: true,
            firstReplacementInd: 0,
            numberReplacementsToReplace: component.replacements.length,
            serializedReplacements: serializedIntersections,
        };
        nComponents = newNComponents;

        // keep the new value of replacementsCreated that was set in createSerializedReplacements

        return {
            replacementChanges: [replacementInstruction],
            diagnostics,
            nComponents,
        };
    }
}

function intersectTwoLines(lines) {
    // for now, have only implemented for two lines
    // in 2D with constant coefficients
    let line1 = lines[0];
    let line2 = lines[1];

    if (line1.numDimensions !== 2 || line2.numDimensions !== 2) {
        console.log("Intersection of lines implemented only in 2D");
        return [];
    }

    let [[x1, y1], [x2, y2]] =
        line1.numericalPoints || line1.numericalEndpoints;
    let [[x3, y3], [x4, y4]] =
        line2.numericalPoints || line2.numericalEndpoints;

    if (!(
        Number.isFinite(x1) &&
        Number.isFinite(y1) &&
        Number.isFinite(x2) &&
        Number.isFinite(y2) &&
        Number.isFinite(x3) &&
        Number.isFinite(y3) &&
        Number.isFinite(x4) &&
        Number.isFinite(y4)
    )) {
        console.log(
            "Intersection of lines implemented only for numerical values",
        );
        return [];
    }

    let dx12 = x1 - x2;
    let dx34 = x3 - x4;
    let dy12 = y1 - y2;
    let dy34 = y3 - y4;

    let D = dx12 * dy34 - dx34 * dy12;

    if (Math.abs(D) < 1e-14) {
        // parallel, identical or undefined lines.
        return [];
    }

    let line1isSegment = Boolean(line1.numericalEndpoints);
    let line2isSegment = Boolean(line2.numericalEndpoints);

    if (line1isSegment || line2isSegment) {
        // check if intersection point will lie on the line segment

        let dx13 = x1 - x3;
        let dy13 = y1 - y3;

        if (line1isSegment) {
            let num = (dx13 * dy34 - dy13 * dx34) * Math.sign(D);
            if (num < 0 || num > Math.abs(D)) {
                // intersection misses line segment 1
                return [];
            }
        }

        if (line2isSegment) {
            let num = (dx13 * dy12 - dy13 * dx12) * Math.sign(D);
            if (num < 0 || num > Math.abs(D)) {
                // intersection misses line segment 2
                return [];
            }
        }
    }

    let det12 = x1 * y2 - x2 * y1;
    let det34 = x3 * y4 - x4 * y3;

    let x = (det12 * dx34 - det34 * dx12) / D;
    let y = (det12 * dy34 - det34 * dy12) / D;

    return [[x, y]];
}

function intersectTwoCircles(circleChildren) {
    let circ1 = circleChildren[0];
    let r1 = circ1.numericalRadius;
    let [x1, y1] = circ1.numericalCenter;

    let circ2 = circleChildren[1];
    let r2 = circ2.numericalRadius;
    let [x2, y2] = circ2.numericalCenter;

    if (!(
        Number.isFinite(x1) &&
        Number.isFinite(y1) &&
        Number.isFinite(r1) &&
        Number.isFinite(x2) &&
        Number.isFinite(y2) &&
        Number.isFinite(r2)
    )) {
        console.log(
            "Intersection of circles implemented only for numerical values",
        );
        return [];
    }

    let dx = x2 - x1;
    let dy = y2 - y1;
    let dr2 = r1 ** 2 - r2 ** 2;
    let sr2 = r1 ** 2 + r2 ** 2;

    let cDist2 = dx ** 2 + dy ** 2;

    if (cDist2 === 0) {
        // circles with identical centers
        return [];
    }

    let D = (2 * sr2) / cDist2 - dr2 ** 2 / cDist2 ** 2 - 1;

    if (D < 0) {
        // circles do not intersect
        return [];
    }

    let c = dr2 / (2 * cDist2);

    let x = (x1 + x2) / 2 + c * dx;
    let y = (y1 + y2) / 2 + c * dy;

    let intersectionPoints = [];

    if (D === 0) {
        // single point of intersection
        intersectionPoints.push([x, y]);
    } else {
        let D2 = Math.sqrt(D) / 2;

        intersectionPoints.push([x + D2 * dy, y - D2 * dx]);
        intersectionPoints.push([x - D2 * dy, y + D2 * dx]);
    }

    return intersectionPoints;
}

function intersectLineAndCircle(line, circle) {
    if (line.numDimensions !== 2) {
        console.log("Intersection involving lines implemented only in 2D");
        return [];
    }

    let [[x1, y1], [x2, y2]] = line.numericalPoints || line.numericalEndpoints;
    let r = circle.numericalRadius;
    let [cx, cy] = circle.numericalCenter;

    if (!(
        Number.isFinite(x1) &&
        Number.isFinite(y1) &&
        Number.isFinite(x2) &&
        Number.isFinite(y2) &&
        Number.isFinite(r) &&
        Number.isFinite(cx) &&
        Number.isFinite(cy)
    )) {
        console.log(
            "Intersection of line and circle implemented only for numerical values",
        );
        return [];
    }

    // make everything relative to center of circle

    x1 -= cx;
    x2 -= cx;
    y1 -= cy;
    y2 -= cy;

    let dx = x2 - x1;
    let dy = y2 - y1;

    let dr2 = dx ** 2 + dy ** 2;

    if (dr2 === 0) {
        // have degenerate line
        return [];
    }

    let det = x1 * y2 - x2 * y1;
    let det2 = det ** 2;

    let D = r ** 2 * dr2 - det2;

    if (D < 0) {
        // no intersection
        return [];
    }

    let x = cx + (det * dy) / dr2;
    let y = cy - (det * dx) / dr2;

    let intersectionPoints = [];

    if (D === 0) {
        // one intersection
        intersectionPoints.push([x, y]);
    } else {
        let sqrtD = Math.sqrt(D);
        let signDy = dy < 0 ? -1 : 1;
        let xshift = (signDy * dx * sqrtD) / dr2;
        let yshift = (Math.abs(dy) * sqrtD) / dr2;

        intersectionPoints.push([x + xshift, y + yshift]);
        intersectionPoints.push([x - xshift, y - yshift]);
    }

    if (line.numericalEndpoints) {
        // have a line segment
        // need to check in intersections are between endpoints

        intersectionPoints = intersectionPoints.filter((pt) => {
            let [x, y] = pt;
            x -= cx;
            y -= cy;

            if (x2 > x1) {
                if (x < x1 || x > x2) {
                    return false;
                }
            } else if (x2 < x1) {
                if (x < x2 || x > x1) {
                    return false;
                }
            } else if (y2 > y1) {
                if (y < y1 || y > y2) {
                    return false;
                }
            } else if (y < y2 || y > y1) {
                return false;
            }

            return true;
        });
    }

    return intersectionPoints;
}

function ptEqual(pt1, pt2) {
    return pt1[0] === pt2[0] && pt1[1] == pt2[1];
}

function dedupPts(points) {
    return points.filter(
        (pt, ind, arr) => !arr.slice(0, ind).some((pt2) => ptEqual(pt, pt2)),
    );
}

function intersectTwoPolys(polys) {
    let poly1 = polys[0];
    let poly2 = polys[1];

    if (poly1.numDimensions !== 2 || poly2.numDimensions !== 2) {
        console.log(
            "Intersection involving polygons/polylines implemented only in 2D",
        );
        return [];
    }

    let intersectionPts = [];

    let numVertices1 = poly1.numericalVertices.length;
    let numEdges1 = numVertices1;
    if (!poly1.isPolygon) {
        numEdges1--;
    }

    let numVertices2 = poly2.numericalVertices.length;
    let numEdges2 = numVertices2;
    if (!poly2.isPolygon) {
        numEdges2--;
    }

    for (let ind1 = 0; ind1 < numEdges1; ind1++) {
        let ind1a = (ind1 + 1) % numVertices1;
        let segmentFromPoly1 = {
            numericalEndpoints: [
                poly1.numericalVertices[ind1],
                poly1.numericalVertices[ind1a],
            ],
            numDimensions: 2,
        };

        for (let ind2 = 0; ind2 < numEdges2; ind2++) {
            let ind2a = (ind2 + 1) % numVertices2;
            let segmentFromPoly2 = {
                numericalEndpoints: [
                    poly2.numericalVertices[ind2],
                    poly2.numericalVertices[ind2a],
                ],
                numDimensions: 2,
            };

            intersectionPts.push(
                ...intersectTwoLines([segmentFromPoly1, segmentFromPoly2]),
            );
        }
    }

    return dedupPts(intersectionPts);
}

function intersectLineAndPoly(line, poly) {
    if (line.numDimensions !== 2 || poly.numDimensions !== 2) {
        console.log(
            "Intersection involving lines and polygons/polylines implemented only in 2D",
        );
        return [];
    }

    let points = [];

    let numVertices = poly.numericalVertices.length;
    let numEdges = numVertices;
    if (!poly.isPolygon) {
        numEdges--;
    }

    for (let ind = 0; ind < numEdges; ind++) {
        let ind2 = (ind + 1) % numVertices;
        let segmentFromPoly = {
            numericalEndpoints: [
                poly.numericalVertices[ind],
                poly.numericalVertices[ind2],
            ],
            numDimensions: 2,
        };

        points.push(...intersectTwoLines([line, segmentFromPoly]));
    }

    return dedupPts(points);
}

function intersectPolyAndCircle(poly, circle) {
    if (poly.numDimensions !== 2) {
        console.log(
            "Intersection involving polygons/polylines implemented only in 2D",
        );
        return [];
    }

    let points = [];

    let numVertices = poly.numericalVertices.length;
    let numEdges = numVertices;
    if (!poly.isPolygon) {
        numEdges--;
    }

    for (let ind = 0; ind < numEdges; ind++) {
        let ind2 = (ind + 1) % numVertices;
        let segmentFromPoly = {
            numericalEndpoints: [
                poly.numericalVertices[ind],
                poly.numericalVertices[ind2],
            ],
            numDimensions: 2,
        };

        points.push(...intersectLineAndCircle(segmentFromPoly, circle));
    }

    return dedupPts(points);
}

/**
 * Whether the item `child` of an intersection is in content that can come
 * to be other content (`branchCanChange`), or is a reference to a component
 * that is (`$cc.l3`, of a line in a case whose condition is from an input),
 * or is made by a composite whose number of replacements can change
 * (`numReplacementsCanChange`: a repeat whose `length` is from an input), so
 * that the number of items can change as a reader works.
 */
function itemCanGo(child, ctx) {
    const seen = new Set();
    let current = ctx.components[child.componentIdx];
    while (current && !seen.has(current.componentIdx)) {
        seen.add(current.componentIdx);
        if (branchCanChange(current, ctx)) {
            return true;
        }
        // or made by a composite whose number of replacements can change
        // (a repeat whose `length` is from an input)
        let composite = current.replacementOf;
        while (composite && !seen.has(composite.componentIdx)) {
            seen.add(composite.componentIdx);
            if (numReplacementsCanChange(composite, ctx)) {
                return true;
            }
            composite = ctx.components[composite.componentIdx]?.replacementOf;
        }
        current = current.shadows
            ? ctx.components[current.shadows.componentIdx]
            : undefined;
    }
    return false;
}
