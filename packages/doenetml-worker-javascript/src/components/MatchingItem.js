import BlockComponent from "./abstract/BlockComponent";
import { returnPassThroughListItemChildStateVariableDefinitions } from "../utils/listItemChild";
import { textFromChildren } from "../utils/text";

/**
 * The shared base of `<premise>` and `<response>`, the two kinds of item in a
 * `<matching>` problem.
 *
 * An item is a plain block-level container, drawn by the same renderer as
 * `<div>`. The enclosing `<matching>` decides where it is shown and what it
 * is matched to; the item only carries its content, its text (for option
 * labels and screen-reader announcements) and the `matchGroup` that an
 * enclosing `<match>` (a composite) gives it when it is expanded.
 */
export default class MatchingItem extends BlockComponent {
    // Content, one type with all content (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isContent = true;

    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }
    static componentType = "_matchingItem";

    static rendererType = "containerBlock";

    // Which premise and response were written together is the answer, and
    // component indices count up in the order written, so an unnamed item
    // (and anything unnamed inside it) is not given an id made from its index
    // (`RendererInstructionBuilder.getRendererId`).
    static hidesAuthoredOrder = true;
    static renderChildren = true;

    // An item is meaningful only inside a `<matching>`, which lists it as a
    // child by name.
    static inSchemaOnlyInheritAs = [];

    static canDisplayChildErrors = true;

    static includeBlankStringChildren = true;

    static createAttributesObject() {
        const attributes = super.createAttributesObject();

        // Set by a `<match>` when it is expanded: its premises and its first
        // response, written directly in it, get the match's component index.
        // `<matching>` uses it only for an item in none of its own
        // `<match>`es (a copy of the matching). Never authored.
        attributes.matchGroup = {
            createPrimitiveOfType: "integer",
            createStateVariable: "matchGroup",
            defaultValue: null,
            excludeFromSchema: true,
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "anything",
                componentTypes: ["_base"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnPassThroughListItemChildStateVariableDefinitions(),
        );

        stateVariableDefinitions.text = {
            description: "The item's content as a text string.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                children: {
                    dependencyType: "child",
                    childGroups: ["anything"],
                    variableNames: ["text"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        text: textFromChildren(dependencyValues.children),
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }

    recordVisibilityChange({ isVisible }) {
        this.coreFunctions.requestRecordEvent({
            verb: "visibilityChanged",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
            },
            result: { isVisible },
        });
    }
}
