import ConstrainToAngles, {
    constrainToNearestAngle,
} from "./ConstrainToAngles";

/**
 * `<constrainToAngles>` that moves a position only when the nearest angle
 * is within `threshold` of it.
 */
export default class AttractToAngles extends ConstrainToAngles {
    static componentType = "attractToAngles";

    static componentDocs = {
        summary:
            "Attracts a graphical component's position to specified angles when nearby.",
    };
    static excludeFromSchema = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.threshold = {
            createComponentOfType: "number",
            createStateVariable: "threshold",
            defaultValue: 0.3,
            public: true,
            description:
                "Distance within which the position is attracted to an angle.",
        };
        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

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
                threshold: {
                    dependencyType: "stateVariable",
                    variableName: "threshold",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    applyConstraint: (variables) =>
                        constrainToNearestAngle({
                            variables,
                            angles: dependencyValues.angles,
                            center: dependencyValues.center,
                            threshold: dependencyValues.threshold,
                        }),
                },
            }),
        };

        return stateVariableDefinitions;
    }
}
