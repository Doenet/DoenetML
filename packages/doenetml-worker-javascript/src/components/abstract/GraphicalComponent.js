import BaseComponent from "./BaseComponent";
import {
    STYLE_OVERRIDE_CATEGORIES,
    attributeSpecFromStyleAttribute,
    returnSelectedStyleStateVariableDefinition,
} from "@doenet/utils";
import {
    rendererVariablesWithOnDemand,
    whereDrawnRendererVariablesOnDemand,
    whereDrawnStateVariablesOnDemand,
} from "../../utils/defaultStyleNumber";
import {
    returnLabelAttributes,
    returnLabelStateVariableDefinitions,
} from "../../utils/label";

/**
 * Resolves the override attribute groups a subclass opts into. `this` is the
 * class itself in static methods, so the lookup walks the prototype chain and
 * picks up a subclass's `static styleOverrideCategories` if present.
 *
 * Validates each category name up front so a typo (e.g. `["marker", "fil"]`)
 * fails loudly at component init with a message naming the bad category and
 * the offending componentType, instead of producing a downstream
 * `for…in undefined` TypeError when `createAttributesObject` iterates the
 * resolved group.
 */
function resolveOverrideGroups(cls) {
    const categories = cls.styleOverrideCategories ?? [];
    return categories.map((cat) => {
        const group = STYLE_OVERRIDE_CATEGORIES[cat];
        if (!group) {
            const valid = Object.keys(STYLE_OVERRIDE_CATEGORIES).join(", ");
            throw new Error(
                `Component "${cls.componentType}" lists unknown style override category "${cat}" in static styleOverrideCategories. ` +
                    `Valid categories are: ${valid}.`,
            );
        }
        return group;
    });
}

/**
 * `labelTextStyle`: the text colors a graphical object's label is drawn in,
 * when it isn't drawn in the object's line or marker color
 * (`applyStyleToLabel`): its `<label>` child's style, which is the object's
 * unless the label writes its own `styleNumber` (INHERITANCE-1.5, #2695). A
 * label taken from the source of a copy or an `extend` (`labelFromShadowSource`)
 * is in the style of the `<label>` it copies from there, so `extend` keeps a
 * label's own `styleNumber`. Any other label with no `<label>` child
 * (`labelIsName`) is in the object's style. An adapter whose label is its
 * source's (a function's curve in a graph) draws it in its source's label
 * style.
 *
 * It isn't among the class's state variables: a component makes it on
 * demand (`labelTextStyleOnDemand`), when its renderer has a label to draw
 * (`rendererVariablesOnDemandGiven`), so an object with no label has neither
 * it nor its dependencies.
 */
function returnLabelTextStyleDefinition(component) {
    const source = component.adaptedFrom;
    if (source && adapterTakesSourceLabel(source, component)) {
        return {
            forRenderer: true,
            returnDependencies: () => ({
                sourceLabelTextStyle: {
                    dependencyType: "stateVariable",
                    componentIdx: source.componentIdx,
                    variableName: "labelTextStyle",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        labelTextStyle: dependencyValues.sourceLabelTextStyle,
                    },
                };
            },
        };
    }
    return {
        forRenderer: true,
        returnDependencies: () => ({
            labelChild: {
                dependencyType: "child",
                childGroups: ["labels"],
                variableNames: ["selectedStyle"],
                dontRecurseToShadows: true,
            },
            // A copy or an `extend` also reads the `<label>` children copied
            // from its source, whose label `label` takes through the source
            // (`labelFromShadowSource`).
            ...(component.shadows
                ? {
                      labelChildIncludingShadows: {
                          dependencyType: "child",
                          childGroups: ["labels"],
                          variableNames: ["selectedStyle"],
                      },
                      labelFromShadowSource: {
                          dependencyType: "stateVariable",
                          variableName: "labelFromShadowSource",
                      },
                  }
                : {}),
            selectedStyle: {
                dependencyType: "stateVariable",
                variableName: "selectedStyle",
            },
        }),
        definition({ dependencyValues }) {
            const last = (children) => children?.[children.length - 1];
            const labelChild =
                last(dependencyValues.labelChild) ??
                (dependencyValues.labelFromShadowSource
                    ? last(dependencyValues.labelChildIncludingShadows)
                    : undefined);
            const style =
                labelChild?.stateValues.selectedStyle ??
                dependencyValues.selectedStyle;
            return {
                setValue: {
                    labelTextStyle: {
                        textColor: style.textColor,
                        textColorDarkMode: style.textColorDarkMode,
                    },
                },
            };
        },
    };
}

/**
 * Whether `adapter`, made from `source` by one of its `adapters`, takes its
 * label from it (the adapter shadows `label`).
 */
function adapterTakesSourceLabel(source, adapter) {
    return (source.constructor.adapters ?? []).some(
        (spec) =>
            typeof spec === "object" &&
            spec.componentType === adapter.componentType &&
            spec.stateVariablesToShadow?.includes("label"),
    );
}

/**
 * The definition of `labelTextStyle` for `component`, as
 * `createOnDemandStateVariableDefinitions` returns it, when `stateVariable`
 * is that and its class has labels; otherwise none.
 */
export function labelTextStyleOnDemand(component, stateVariable) {
    if (
        stateVariable !== "labelTextStyle" ||
        component.constructor.includeLabels === false
    ) {
        return [];
    }
    return [["labelTextStyle", returnLabelTextStyleDefinition(component)]];
}

export default class GraphicalComponent extends BaseComponent {
    static componentType = "_graphical";

    // A graphical object with no style is drawn in style 1 (INHERITANCE-1.5).
    static drawsInStyleColors = true;

    /**
     * One drawn as text outside a graph (`drawnAsTextOutsideGraph`) makes
     * `styleNumberWhereDrawn` and `textStyleWhereDrawn` when they are read,
     * which is only where it is drawn as text (`utils/defaultStyleNumber.ts`),
     * and one with a label to draw makes `labelTextStyle`
     * (`labelTextStyleOnDemand`).
     */
    createOnDemandStateVariableDefinitions({ stateVariable }) {
        return [
            ...whereDrawnStateVariablesOnDemand(
                this.constructor,
                stateVariable,
            ),
            ...labelTextStyleOnDemand(this, stateVariable),
        ];
    }

    get rendererVariablesOnDemand() {
        return whereDrawnRendererVariablesOnDemand(this);
    }

    /**
     * What the renderer reads that the component makes on demand, decided by
     * the values it is sent (`RendererInstructionBuilder`): `labelTextStyle`
     * when it has a label to draw.
     */
    rendererVariablesOnDemandGiven(stateValues) {
        return this.constructor.includeLabels !== false && stateValues.label
            ? ["labelTextStyle"]
            : [];
    }

    get rendererVariables() {
        const onDemand = [];
        if (this.constructor.drawnAsTextOutsideGraph) {
            onDemand.push("textStyleWhereDrawn");
        }
        if (this.constructor.includeLabels !== false) {
            onDemand.push("labelTextStyle");
        }
        return rendererVariablesWithOnDemand(this.constructor, onDemand);
    }

    /**
     * Subclasses opt into per-component style overrides by listing the
     * groups they use, e.g. `static styleOverrideCategories = ["marker"]`
     * for point-like components, `["line", "fill"]` for closed shapes.
     * Leaving this empty (the default) keeps the component as a pure
     * `<styleDefinition>` consumer with no per-component override surface.
     */
    static styleOverrideCategories = [];

    static returnStyleOverrideGroups() {
        return resolveOverrideGroups(this);
    }

    static addStyleOverrideAttributes(attributes) {
        for (const group of GraphicalComponent.returnStyleOverrideGroups.call(
            this,
        )) {
            for (const [styleAttr, spec] of Object.entries(group)) {
                attributes[styleAttr] = attributeSpecFromStyleAttribute(spec);
            }
        }
    }

    /**
     * Whether this component can carry a label.
     *
     * Every graphical component gets the whole label surface from here — the
     * `labels` child group, the `labelIsName`, `applyStyleToLabel` and
     * `maskLabel` attributes, and the `label` state variables — which suits the
     * ones drawn at a place a label can sit beside. A component that covers the
     * whole viewport — a field, say — has no such place, and its renderer draws
     * no label however one is written. Setting this false drops the surface
     * whole, so a `<label>` is refused rather than accepted and ignored, and
     * nothing is left offering to style or mask a label that cannot exist.
     * Dropping only part of it would not do: the `label` state variable depends
     * on the `labels` child group, so removing the group alone would leave it
     * pointing at nothing.
     *
     * Tested against `false` rather than for truthiness because these methods
     * are also borrowed by classes outside this hierarchy — `Function` calls
     * `GraphicalComponent.returnStateVariableDefinitions.call(this)` — where
     * the flag is simply absent and labels are wanted.
     */
    static includeLabels = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        if (this.includeLabels !== false) {
            Object.assign(attributes, returnLabelAttributes());

            attributes.applyStyleToLabel = {
                createComponentOfType: "boolean",
                createStateVariable: "applyStyleToLabel",
                defaultValue: false,
                public: true,
                forRenderer: true,
                description:
                    "Whether to apply this component's selected style to its label.",
            };
            attributes.maskLabel = {
                createComponentOfType: "boolean",
                createStateVariable: "maskLabel",
                defaultValue: false,
                public: true,
                forRenderer: true,
                description:
                    "Whether to give the label an opaque background so it stays legible when it overlaps an axis, grid line, or another object.",
            };
        }

        attributes.layer = {
            createComponentOfType: "integer",
            createStateVariable: "layer",
            defaultValue: 0,
            public: true,
            forRenderer: true,
            attributesForCreatedComponent: { valueOnNaN: "0" },
            description:
                "Z-order layer index used to stack graphical components (higher values render on top).",
        };

        // Per-component non-color style overrides — only the groups this
        // subclass opts into via `static styleOverrideCategories`. Colors
        // stay <styleDefinition>-only so per-styleNumber WCAG contrast
        // diagnostics remain authoritative.
        GraphicalComponent.addStyleOverrideAttributes.call(this, attributes);

        return attributes;
    }

    static returnChildGroups() {
        if (this.includeLabels === false) {
            return [];
        }
        return [
            {
                group: "labels",
                componentTypes: ["label"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        const overrideAttributeNames =
            GraphicalComponent.returnStyleOverrideGroups
                .call(this)
                .flatMap((group) => Object.keys(group));

        let selectedStyleDefinition =
            returnSelectedStyleStateVariableDefinition({
                overrideAttributeNames,
            });

        Object.assign(stateVariableDefinitions, selectedStyleDefinition);

        if (this.includeLabels !== false) {
            let labelDefinitions = returnLabelStateVariableDefinitions();

            Object.assign(stateVariableDefinitions, labelDefinitions);
        }

        return stateVariableDefinitions;
    }
}
