import { literalAttributeValue } from "../utils/literalAttribute";
import { deepClone } from "@doenet/utils";
import {
    moveGraphicalObjectWithAnchorAction,
    returnAnchorAttributes,
    returnAnchorStateVariableDefinition,
} from "../utils/graphical";
import {
    returnLabelAttributes,
    returnLabelStateVariableDefinitions,
    returnRenderOnlyLabelChildDefinitions,
} from "../utils/label";
import {
    addStandardTriggeringStateVariableDefinitions,
    returnStandardTriggeringAttributes,
} from "../utils/triggering";
import InlineComponent from "./abstract/InlineComponent";
import { returnSelectedStyleStateVariableDefinition } from "@doenet/utils";
import { codedDiagnostic } from "../utils/diagnostics";
import { targetIdxOfRefResolution } from "../utils/refTargets";
import { targetsNotWithheld } from "../utils/triggering";

export default class CallAction extends InlineComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            callAction: this.callAction.bind(this),
            callActionIfTriggerNewlyTrue:
                this.callActionIfTriggerNewlyTrue.bind(this),
            moveButton: this.moveButton.bind(this),
        });
    }
    static componentType = "callAction";
    // A button is drawn in its style's color, so with no style it is style
    // 1, as a graphical object is (INHERITANCE-1.5).
    static drawsInStyleColors = true;

    static componentDocs = {
        summary:
            "Triggers an action when clicked or in response to a specified user interaction",
    };
    static rendererType = "button";
    static renderChildren = true;

    // The children of a `<callAction>` are kept serialized (see
    // `keepChildrenSerialized`) and passed to the invoked action — e.g. as the
    // components to insert for an `addChildren` action — rather than being matched
    // to child groups. Since those children can be any component, declare `_base`
    // as an additional schema child so the schema accepts arbitrary children.
    static additionalSchemaChildren = ["_base"];

    static keepChildrenSerialized({
        serializedComponent,
        componentInfoObjects,
    }) {
        if (serializedComponent.children === undefined) {
            return [];
        } else {
            let keepSerializedInds = [];
            for (let [ind, child] of serializedComponent.children.entries()) {
                if (
                    !componentInfoObjects.componentIsSpecifiedType(
                        child,
                        "label",
                    )
                ) {
                    keepSerializedInds.push(ind);
                }
            }

            return keepSerializedInds;
        }
    }

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        // attributes.width = {default: 300};
        // attributes.height = {default: 50};

        attributes.target = {
            createReferences: true,
            description:
                "Reference to the component whose action will be invoked.",
        };

        attributes.actionName = {
            createComponentOfType: "text",
            createStateVariable: "actionName",
            defaultValue: null,
            public: true,
            description:
                "Name of the action to invoke on the target component.",
        };

        attributes.draggable = {
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
            description: "Whether the action button can be dragged on a graph.",
        };

        Object.assign(attributes, returnLabelAttributes());

        Object.assign(attributes, returnAnchorAttributes());

        let triggerAttributes = returnStandardTriggeringAttributes(
            "callActionIfTriggerNewlyTrue",
        );

        Object.assign(attributes, triggerAttributes);

        attributes.numbers = {
            createComponentOfType: "numberList",
            description: "Numeric arguments passed to the invoked action.",
        };

        attributes.number = {
            createComponentOfType: "number",
            description: "Numeric argument passed to the invoked action.",
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "labels",
                componentTypes: ["label"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        let selectedStyleDefinition =
            returnSelectedStyleStateVariableDefinition();

        Object.assign(stateVariableDefinitions, selectedStyleDefinition);

        addStandardTriggeringStateVariableDefinitions(
            stateVariableDefinitions,
            "callAction",
        );

        let labelDefinitions = returnLabelStateVariableDefinitions();
        Object.assign(stateVariableDefinitions, labelDefinitions);
        Object.assign(
            stateVariableDefinitions,
            returnRenderOnlyLabelChildDefinitions(),
        );

        let anchorDefinition = returnAnchorStateVariableDefinition();
        Object.assign(stateVariableDefinitions, anchorDefinition);

        stateVariableDefinitions.clickAction = {
            forRenderer: true,
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { clickAction: "callAction" } }),
        };

        stateVariableDefinitions.targetComponentIdx = {
            // `targetOriginalPath` is the resolved path of the `target`
            // reference, kept so that a failure can quote back the `$…` the
            // author typed. The component index alone is no use for that:
            // it never appeared in the document.
            additionalStateVariablesDefined: [
                "unresolvedPath",
                "targetOriginalPath",
            ],
            returnDependencies: () => ({
                target: {
                    dependencyType: "attributeRefResolutions",
                    attributeName: "target",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.target?.length === 1) {
                    const target = dependencyValues.target[0];

                    // One entry of a list component (`$pl[2]`) is the index
                    // reserved for it, to which an action for the entry goes
                    // (`targetIdxOfRefResolution`).
                    const targetComponentIdx = targetIdxOfRefResolution(target);
                    if (targetComponentIdx !== null) {
                        return {
                            setValue: {
                                targetComponentIdx,
                                unresolvedPath: null,
                                targetOriginalPath: target.originalPath,
                            },
                        };
                    }
                }
                return {
                    setValue: {
                        targetComponentIdx: null,
                        unresolvedPath: null,
                        targetOriginalPath: null,
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }

    async callAction({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
        disabledCheckedByTriggerSet = false,
    }) {
        // A disabled action does nothing, whether its button was clicked or
        // it was triggered, and so triggers none of the actions chained to it.
        // A parent `<triggerSet>` checks before running any of its children
        // (see `triggerActions` there). In read-only mode, where everything is
        // disabled, the action still runs as before: updates are blocked
        // there anyway, and the actions read-only mode allows, such as
        // revealing a hint or changing a page, still go through.
        if (
            !disabledCheckedByTriggerSet &&
            !this.flags.readOnly &&
            (await this.stateValues.disabled)
        ) {
            return;
        }
        let targetIdx = await this.stateValues.targetComponentIdx;
        let actionName = await this.stateValues.actionName;
        if (
            targetIdx != null &&
            actionName != null &&
            (
                await targetsNotWithheld({
                    component: this,
                    targetIndices: [targetIdx],
                })
            ).length > 0
        ) {
            let args = { sourceInformation, skipRendererUpdate: true };
            if (this.serializedChildren.length > 0) {
                args.serializedComponents = deepClone(this.serializedChildren);
            }
            if (this.attributes.number) {
                args.number =
                    this.attributes.number.type === "literal"
                        ? literalAttributeValue(
                              this.attributes.number,
                              this.componentInfoObjects,
                          )
                        : await this.attributes.number.component.stateValues
                              .value;
            }
            if (this.attributes.numbers) {
                args.numbers =
                    await this.attributes.numbers.component.stateValues.numbers;
            }

            if (actionId) {
                args.actionId = actionId;
            }

            const result = await this.coreFunctions.performAction({
                componentIdx: targetIdx,
                actionName,
                args,
                event: {
                    verb: "selected",
                    object: {
                        componentIdx: this.componentIdx,
                        componentType: this.componentType,
                    },
                },
                caseInsensitiveMatch: true,
            });

            if (result?.actionUnavailable) {
                // The target resolved but has no action by this name — a
                // misspelled `actionName`, or one that belongs to a different
                // component type. Raised here rather than where the lookup
                // failed because this is the only place that still knows what
                // the author wrote: `performAction` has a component index, and
                // an author has never seen one of those.
                await this.warnActionUnavailable(actionName);
            }

            await this.coreFunctions.triggerChainedActions({
                componentIdx: this.componentIdx,
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
    }

    /**
     * Warn that `actionName` is not an action of the component `target`
     * names, quoting the reference as the author wrote it.
     *
     * Says nothing when the reference has no source behind it — a `target`
     * a composite built rather than a document supplied. There is no text to
     * quote then, and a warning that names an empty reference tells an author
     * less than the console line `performAction` has already written.
     */
    async warnActionUnavailable(actionName) {
        const referenceText = this.coreFunctions.doenetMLStringForReference(
            await this.stateValues.targetOriginalPath,
        );
        if (!referenceText) {
            return;
        }
        this.coreFunctions.addDiagnostic(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0102",
                args: { action: actionName, reference: `$${referenceText}` },
                position: this.position,
                sourceDoc: this.sourceDoc,
            }),
        );
    }

    async callActionIfTriggerNewlyTrue({
        stateValues,
        previousValues,
        actionId,
    }) {
        // Note: explicitly test if previous value is false
        // so don't trigger on initialization when it is undefined
        if (
            stateValues.triggerWhen &&
            previousValues.triggerWhen === false &&
            !(await this.stateValues.insideTriggerSet)
        ) {
            return await this.callAction({ actionId });
        }
    }

    async moveButton({
        x,
        y,
        z,
        transient,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        return await moveGraphicalObjectWithAnchorAction({
            x,
            y,
            z,
            transient,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            componentIdx: this.componentIdx,
            component: this,
            componentType: this.componentType,
            coreFunctions: this.coreFunctions,
        });
    }
}
