import ConstraintComponent from "./abstract/ConstraintComponent";
import { returnWrapNonLabelsDescriptionsSugarFunction } from "../utils/label";
import me from "math-expressions";
import { findFiniteNumericalValue } from "../utils/math";
import { codedDiagnostic } from "../utils/diagnostics";

/**
 * Moves a 2D position to the nearest of a set of angles about a center,
 * keeping its distance from the center. `<attractToAngles>` does the same
 * only within its `threshold`.
 */
export default class ConstrainToAngles extends ConstraintComponent {
    static componentType = "constrainToAngles";

    static componentDocs = {
        summary:
            "Constrains a graphical component's position to specified angles.",
    };
    static excludeFromSchema = true;

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["string"];

    // The white space between references separates angles (`$a $b`), as in
    // a list written as text (LISTS-1.6), so the sugar sees it.
    static includeBlankStringChildren = true;
    static removeBlankStringChildrenPostSugar = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.center = {
            createComponentOfType: "point",
            description:
                "The point the angles are measured about (default: the origin).",
        };
        return attributes;
    }

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        // Angles written as text and references are a list (LISTS-1.6, angles
        // decided on review of #2733): the text is split as a list's is,
        // by commas if there is one outside brackets, else by spaces, so
        // `pi/4 3pi/4`, `0, pi/2, pi` and `$a $b` are each two or three
        // angles, and a list reference gives its items (`$l, pi/4`,
        // `$a $b $l`). They become one `<mathList>`, whose entries are the
        // angles: a single angle is written without spaces (`pi/4`) or as
        // a component. Angles written as components (`<angle>`, `<math>`,
        // `<number>`) are each one angle, except a `<math>` that is a list,
        // one per entry.
        sugarInstructions.push({
            replacementFunction: returnWrapNonLabelsDescriptionsSugarFunction({
                wrappingComponentType: "mathList",
                onlyStringOrMacros: true,
                wrapSingleIfNotWrappingComponentType: true,
            }),
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "angles",
                componentTypes: ["math", "number", "angle"],
            },
            {
                group: "angleLists",
                componentTypes: ["mathList"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        const componentType = this.componentType;

        // For each `<mathList>` child, each entry's piece of text as
        // written, or `null` for an entry that is not a piece of text (a
        // reference). A copy takes its source's, as its `<mathList>`'s
        // entries are copies, not pieces, so it names what was dropped as
        // its source does and the warning is reported once.
        stateVariableDefinitions.angleTexts = {
            shadowVariable: true,
            returnDependencies: () => ({
                angleListChildren: {
                    dependencyType: "child",
                    childGroups: ["angleLists"],
                    variableNames: ["entryStructure", "textPieces"],
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    angleTexts: dependencyValues.angleListChildren.map(
                        ({ stateValues: { entryStructure, textPieces } }) =>
                            entryStructure.map(({ pieceInd }) =>
                                pieceInd === undefined
                                    ? null
                                    : (textPieces[pieceInd] ?? null),
                            ),
                    ),
                },
            }),
        };

        stateVariableDefinitions.angles = {
            returnDependencies: () => ({
                angleChildren: {
                    dependencyType: "child",
                    childGroups: ["angles"],
                    variableNames: ["value"],
                },
                angleListChildren: {
                    dependencyType: "child",
                    childGroups: ["angleLists"],
                    variableNames: ["maths"],
                },
                angleTexts: {
                    dependencyType: "stateVariable",
                    variableName: "angleTexts",
                },
            }),
            definition({ dependencyValues }) {
                let angles = [];
                // What has no numerical value, so is no angle and is
                // dropped, with `doenet-w0222` (decided on review of
                // #2733): pieces of text (the `/` of `3 pi / 4`, meant as
                // `3pi/4`), and values (a reference to a math `t`). Not an
                // empty piece (`pi/4,,pi/2`). A value with a blank
                // in it is not named: it was reported where the blank came
                // from (a list as an operand, `doenet-w0203`), or is a
                // reference to nothing or to an empty math.
                const droppedText = [];
                const droppedValues = [];
                // a math that is a list (`0, pi/2`) is one angle per entry; a
                // number, or an angle's radians, is one angle
                const addAnglesOf = (value, { text } = {}) => {
                    let tree = value?.tree;
                    let operands =
                        Array.isArray(tree) && tree[0] === "list"
                            ? tree.slice(1).map((x) => me.fromAst(x))
                            : [value];
                    for (let operand of operands) {
                        let angle = findFiniteNumericalValue(operand);
                        if (Number.isFinite(angle)) {
                            angles.push(angle);
                        } else if (text !== undefined) {
                            if (text.trim() !== "") {
                                droppedText.push(text.trim());
                            }
                        } else if (
                            operand instanceof me.class &&
                            !containsBlank(operand.tree)
                        ) {
                            droppedValues.push(operand.toString());
                        }
                    }
                };
                // the entries of the list the text is (sugar above), or of a
                // list given as a child, each one angle, or one per entry
                // for a math that is a list (`$a` of `<math
                // name="a">0, pi/2</math>`)
                dependencyValues.angleListChildren.forEach(
                    (child, childInd) => {
                        const texts = dependencyValues.angleTexts[childInd];
                        child.stateValues.maths.forEach((value, ind) => {
                            addAnglesOf(value, {
                                text: texts?.[ind] ?? undefined,
                            });
                        });
                    },
                );
                for (let child of dependencyValues.angleChildren) {
                    addAnglesOf(child.stateValues.value);
                }

                // decided again each time, so withdrawn once every angle
                // has a value (a referenced math changes)
                const conditionDiagnostics = [];
                for (const [reason, dropped] of [
                    ["text", droppedText],
                    ["value", droppedValues],
                ]) {
                    if (dropped.length > 0) {
                        conditionDiagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0222",
                                args: {
                                    componentType,
                                    reason,
                                    dropped: {
                                        list: dropped.map((x) => `\`${x}\``),
                                        type: "conjunction",
                                    },
                                },
                            }),
                        );
                    }
                }
                return { setValue: { angles }, conditionDiagnostics };
            },
        };

        stateVariableDefinitions.center = {
            returnDependencies: () => ({
                centerAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "center",
                    variableNames: ["numericalXs"],
                },
            }),
            definition({ dependencyValues }) {
                if (!dependencyValues.centerAttr) {
                    return { setValue: { center: [0, 0] } };
                }
                // `null` when the center has no numerical value: the
                // constraint then does nothing
                let xs = dependencyValues.centerAttr.stateValues.numericalXs;
                let center =
                    xs.length >= 2 && xs.every(Number.isFinite) ? xs : null;
                return { setValue: { center } };
            },
        };

        stateVariableDefinitions.applyConstraint = {
            returnDependencies: () => ({
                angles: {
                    dependencyType: "stateVariable",
                    variableName: "angles",
                },
                center: {
                    dependencyType: "stateVariable",
                    variableName: "center",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    applyConstraint: (variables) =>
                        constrainToNearestAngle({
                            variables,
                            angles: dependencyValues.angles,
                            center: dependencyValues.center,
                        }),
                },
            }),
        };

        return stateVariableDefinitions;
    }
}

/**
 * The position `variables` (`{x1, x2}`) moved to the nearest of `angles`
 * (radians) about `center`, keeping its distance from it, as a constraint
 * result. Only for a 2D position with numerical coordinates; anything else
 * is left unconstrained (`{}`).
 *
 * With `threshold`, the result is unconstrained unless the move is shorter
 * than `threshold`.
 */
export function constrainToNearestAngle({
    variables,
    angles,
    center,
    threshold = Infinity,
}) {
    if (
        center === null ||
        variables.x1 === undefined ||
        variables.x2 === undefined ||
        variables.x3 !== undefined
    ) {
        return {};
    }

    let x1 = findFiniteNumericalValue(variables.x1);
    let x2 = findFiniteNumericalValue(variables.x2);
    if (!Number.isFinite(x1) || !Number.isFinite(x2)) {
        return {};
    }

    let dx1 = x1 - center[0];
    let dx2 = x2 - center[1];
    let foundAngle = Math.atan2(dx2, dx1);

    let closestDistance = Infinity;
    let closestAngle;

    for (let angle of angles) {
        // the angular distance, in [0, pi]
        let difference = Math.abs(angle - foundAngle) % (2 * Math.PI);
        let distanceToAngle = Math.min(difference, 2 * Math.PI - difference);

        if (distanceToAngle < closestDistance) {
            closestAngle = angle;
            closestDistance = distanceToAngle;
        }
    }

    if (closestAngle === undefined) {
        return {};
    }

    let magnitude = Math.sqrt(dx1 * dx1 + dx2 * dx2);
    let newX1 = center[0] + magnitude * Math.cos(closestAngle);
    let newX2 = center[1] + magnitude * Math.sin(closestAngle);

    if (Math.sqrt((newX1 - x1) ** 2 + (newX2 - x2) ** 2) >= threshold) {
        return {};
    }

    return {
        constrained: true,
        variables: { x1: newX1, x2: newX2 },
    };
}

/** Whether the math tree `tree` has a blank (`＿`) in it. */
function containsBlank(tree) {
    return Array.isArray(tree) ? tree.some(containsBlank) : tree === "＿";
}
