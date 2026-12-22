import VectorListComponent from "./VectorList";

export default class ControlVectors extends VectorListComponent {
    // a tag, though built on `<vectorList>`'s class, which is not
    static excludeFromSchema = false;
    static componentType = "controlVectors";

    // The control vectors of one point of a `<curve>`, not a collection
    // LISTS-1.3 names: its `direction` and `pointNumber` stay properties
    // (`bindValueTo="$cv.direction"`).
    static attributesAreProperties = true;

    // Not a collection (LISTS-1.3), though built on `<vectorList>`'s code
    // (LISTS-2.2): a `copy` given vectors replaces its source's, as an
    // object's (COPIES-1.10), rather than adding to them.
    static holdsItems = false;

    static componentDocs = {
        summary:
            "Bezier control vectors at points defining a curve (used inside `<bezierControls>`)",
    };

    static inSchemaOnlyInheritAs = [];

    // don't let it appear in schema as a vector
    static allowInSchemaAsComponent = undefined;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.direction = {
            createComponentOfType: "text",
            createStateVariable: "direction",
            defaultValue: "symmetric",
            public: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "symmetric",
                    description:
                        "Mirror the control vector on both sides of the vertex.",
                },
                {
                    value: "previous",
                    description:
                        "Apply the control vector toward the previous segment only.",
                },
                {
                    value: "next",
                    description:
                        "Apply the control vector toward the next segment only.",
                },
                {
                    value: "both",
                    description:
                        "Apply independent control vectors to both adjacent segments.",
                },
                {
                    value: "none",
                    description: "No control vector at this vertex.",
                },
            ],
            description:
                "Direction in which the control vectors apply at the vertex.",
        };
        attributes.pointNumber = {
            createComponentOfType: "number",
            createStateVariable: "pointNumber",
            defaultValue: null,
            public: true,
            description:
                "1-based index of the vertex these control vectors attach to.",
        };
        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // Not a list (LISTS-1.3), so its number of dimensions is its own
        // property (`$cv.numDimensions`), as it was of a `<vectorList>`.
        stateVariableDefinitions.numDimensions = {
            ...stateVariableDefinitions.numDimensions,
            description:
                "The number of dimensions of the items, the largest among them.",
            public: true,
            shadowVariable: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
        };

        // Control vectors are interactive editing handles for jsxgraph and have
        // no meaning in the prefigure (static) renderer. Overriding hidden to
        // always be true ensures they propagate parentHidden=true to their
        // vector children, causing the prefigure dispatcher to skip them.
        // BezierControls reads controlVectors.hide (the raw attribute SV),
        // not .hidden, for its hiddenControls array, so this override does
        // not affect jsxgraph control handle visibility.
        stateVariableDefinitions.hidden = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { hidden: true } }),
        };

        return stateVariableDefinitions;
    }
}
