import BlockComponent from "./abstract/BlockComponent";
import { returnPassThroughListItemChildStateVariableDefinitions } from "../utils/listItemChild";
import { textFromChildren } from "../utils/text";

/** Collapse every run of whitespace to one space and trim the ends. */
function normalizeWhitespace(s) {
    return s.replace(/\s+/g, " ").trim();
}

/**
 * One candidate step of a `<parsons>` problem.
 *
 * A block is a plain block-level container, drawn by the same renderer as
 * `<div>`. The enclosing `<parsons>` decides where it is shown — in the
 * solution area or among the unused blocks — and whether it belongs in the
 * solution at all (`isDistractor`).
 */
export default class Block extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
        });
    }
    static componentType = "block";
    // Content, one type with all content (COLL-4, D46; `utils/componentKinds.ts`).
    static isContent = true;

    static componentDocs = {
        summary:
            "A candidate step of a `<parsons>` problem, which the reader moves into or out of the solution",
        docsSlug: "parsons",
    };
    static rendererType = "containerBlock";

    // The order blocks were written in is the answer, so an unnamed block
    // (and anything unnamed inside it) is not given an id that counts up in
    // that order (`RendererInstructionBuilder.getRendererId`).
    static hidesAuthoredOrder = true;
    static renderChildren = true;

    // A block is meaningful only inside a `<parsons>`, which lists it as a
    // child by name; without this the schema would offer it wherever any
    // block-level content is allowed.
    static inSchemaOnlyInheritAs = [];

    static canDisplayChildErrors = true;

    static includeBlankStringChildren = true;

    static createAttributesObject() {
        const attributes = super.createAttributesObject();

        attributes.isDistractor = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "isDistractor",
            defaultValue: false,
            public: true,
            highlighted: true,
            description:
                "Whether this block is a distractor: a step that does not belong in the solution and must be left unused.",
        };

        // The blocks that must come somewhere before this one. Read only by
        // the enclosing `<parsons>`, which turns them into its answer key;
        // nothing about them reaches the page.
        attributes.dependsOn = {
            createReferences: true,
            description:
                'References to the blocks that must come somewhere before this one in the solution. When any block has `dependsOn`, every order that keeps these requirements is correct; `dependsOn=""` says the block may go anywhere.',
        };

        // The level this block belongs at, when the `<parsons>` grades
        // indentation. Like `dependsOn`, part of the key and never sent to
        // the page: every block is placed at level 0.
        // A number, not an integer, so a fractional level is reported (and
        // matches no level a reader can set) rather than rounded.
        attributes.indent = {
            createComponentOfType: "number",
            description:
                "The indentation level this block belongs at, counting from 0, when the enclosing `<parsons>` has `indentation`. Ignored on a distractor.",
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
            description: "The block's content as a text string.",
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

        // What decides whether two blocks are the same line to the reader, so
        // the `<parsons>` grades them as interchangeable (two `}` blocks
        // swapped are still the right program). Two blocks share a key only
        // when both their text (runs of whitespace collapsed, ends trimmed)
        // and the DoenetML their content was written with (ends trimmed
        // only: inside `<pre>` the spaces before a line are its indentation,
        // which is the whole difference between a right and a wrong line of
        // Python) agree. The text alone is not enough: a graph or an image
        // has no text, so two different pictures would agree. A block whose
        // DoenetML cannot be read (no source position) has no key and so
        // matches no other block. Blocks stamped from one template, which
        // share their DoenetML, are kept apart by the `<parsons>`
        // (`computeBlockClasses`).
        stateVariableDefinitions.contentKey = {
            returnDependencies: () => ({
                text: {
                    dependencyType: "stateVariable",
                    variableName: "text",
                },
                doenetML: {
                    dependencyType: "doenetML",
                    displayOnlyChildren: true,
                },
            }),
            definition({ dependencyValues }) {
                const { text, doenetML } = dependencyValues;
                if (typeof text !== "string" || typeof doenetML !== "string") {
                    return { setValue: { contentKey: null } };
                }
                return {
                    setValue: {
                        contentKey:
                            normalizeWhitespace(text) +
                            "\u0000" +
                            doenetML.trim(),
                    },
                };
            },
        };

        stateVariableDefinitions.indent = {
            description:
                "The indentation level this block belongs at, counting from 0 (0 when not given). Used only when the enclosing `<parsons>` has `indentation`.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            additionalStateVariablesDefined: ["indentSpecified"],
            returnDependencies: () => ({
                indentAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "indent",
                    variableNames: ["value"],
                },
            }),
            definition({ dependencyValues }) {
                const value = dependencyValues.indentAttr?.stateValues.value;
                if (value == null) {
                    return { setValue: { indent: 0, indentSpecified: false } };
                }
                // A level that is not a whole number at least 0 is kept as
                // written, so the `<parsons>` can report it.
                return { setValue: { indent: value, indentSpecified: true } };
            },
        };

        // Where `dependsOn` points, as the `<parsons>` needs it: for each
        // reference, the component it names (`null` when it names none, or
        // names only part of one) and where it was written, for a warning.
        // `dependsOnSpecified` tells an absent attribute from an empty one,
        // which says the block may go anywhere.
        stateVariableDefinitions.dependsOnTargets = {
            additionalStateVariablesDefined: ["dependsOnSpecified"],
            returnDependencies: () => ({
                refResolutions: {
                    dependencyType: "attributeRefResolutions",
                    attributeName: "dependsOn",
                    includeStringChildren: true,
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                const refResolutions = (
                    dependencyValues.refResolutions ?? []
                ).filter(
                    // Commas between references are separators, not text.
                    (resolution) =>
                        resolution.stringChild === undefined ||
                        resolution.stringChild.replace(/[\s,]/g, "") !== "",
                );
                return {
                    setValue: {
                        dependsOnSpecified: !usedDefault.refResolutions,
                        // Text that is not a reference (`ga` for `$ga`)
                        // names nothing, so it is a target of `null`, which
                        // the `<parsons>` reports and never drops.
                        dependsOnTargets: refResolutions.map((resolution) => ({
                            componentIdx:
                                resolution.unresolvedPath === null &&
                                resolution.componentIdx !== -1
                                    ? resolution.componentIdx
                                    : null,
                            position: resolution.position,
                            sourceDoc: resolution.sourceDoc,
                        })),
                    },
                };
            },
        };

        // The components this block is a copy of, nearest first, so a
        // `dependsOn` copied with its `<parsons>` (`extend`), which still
        // names the original's blocks, finds the copy's own.
        stateVariableDefinitions.shadowSourceIndices = {
            returnDependencies: () => ({
                shadowSource: {
                    dependencyType: "shadowSource",
                    variableNames: ["shadowSourceIndices"],
                },
            }),
            definition({ dependencyValues }) {
                const source = dependencyValues.shadowSource;
                if (!source) {
                    return { setValue: { shadowSourceIndices: [] } };
                }
                return {
                    setValue: {
                        shadowSourceIndices: [
                            source.componentIdx,
                            ...(source.stateValues.shadowSourceIndices ?? []),
                        ],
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
