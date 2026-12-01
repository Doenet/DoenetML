import ConstraintComponent from "./abstract/ConstraintComponent";
import { returnWrapNonLabelsDescriptionsSugarFunction } from "../utils/label";
import me from "math-expressions";
import { findFiniteNumericalValue } from "../utils/math";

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

        // Angles given only as references (`$list`, `$a, $b`) become one
        // `<mathList>`, whose entries are the angles: a list is several
        // values, which a `<math>` is not (D81, F decisions 1). (References
        // next to each other, `$a $b`, are one entry, a `<math>` of them,
        // their product, as it was in a `<math>`.)
        // Angles written as text, with or without references (`pi/4`,
        // `3 pi / 4`, `45 deg`, `0, pi/2`, `$a + pi/4`), become one
        // `<math>`, as before: a math list (`0, pi/2`) is one angle per
        // entry. Angles written as components (`<angle>`, `<math>`,
        // `<number>`) are each one angle, except a `<math>` that is a list,
        // one per entry.
        // Whether a reference is a list is known only once the document
        // loads: there, a list written between commas or next to other
        // references (`$l, pi/4`, `pi/4, $l`, `$l $m`, `$a $l`) is taken
        // out of what this sugar made, its items each an angle
        // (`separateAngleLists` in `listsInMathAtLoad.ts`; lists usable in
        // `<constrainToAngles>`, decided 2026-12-01).
        const wrapInMathList = returnWrapNonLabelsDescriptionsSugarFunction({
            wrappingComponentType: "mathList",
            onlyStringOrMacros: true,
            wrapSingleIfNotWrappingComponentType: true,
        });
        const wrapInMath = returnWrapNonLabelsDescriptionsSugarFunction({
            wrappingComponentType: "math",
            onlyStringOrMacros: true,
            wrapSingleIfNotWrappingComponentType: true,
        });
        sugarInstructions.push({
            replacementFunction(args) {
                const onlyReferences =
                    args.matchedChildren.some(
                        (child) => typeof child !== "string",
                    ) &&
                    args.matchedChildren.every((child) =>
                        typeof child === "string"
                            ? /^[\s,]*$/.test(child)
                            : child.extending && "Ref" in child.extending,
                    );
                return (onlyReferences ? wrapInMathList : wrapInMath)(args);
            },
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
            }),
            definition({ dependencyValues }) {
                let angles = [];
                // a math that is a list (`0, pi/2`) is one angle per entry; a
                // number, or an angle's radians, is one angle
                const addAnglesOf = (value) => {
                    let tree = value?.tree;
                    let operands =
                        Array.isArray(tree) && tree[0] === "list"
                            ? tree.slice(1).map((x) => me.fromAst(x))
                            : [value];
                    for (let operand of operands) {
                        let angle = findFiniteNumericalValue(operand);
                        if (Number.isFinite(angle)) {
                            angles.push(angle);
                        }
                    }
                };
                // the entries of the list references are wrapped in (sugar
                // above), each one angle, or one per entry for a math that
                // is a list (`$a` of `<math name="a">0, pi/2</math>`)
                for (let child of dependencyValues.angleListChildren) {
                    for (let value of child.stateValues.maths) {
                        addAnglesOf(value);
                    }
                }
                for (let child of dependencyValues.angleChildren) {
                    addAnglesOf(child.stateValues.value);
                }
                return { setValue: { angles } };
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
