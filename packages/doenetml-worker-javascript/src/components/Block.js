import BlockComponent from "./abstract/BlockComponent";
import { returnPassThroughListItemChildStateVariableDefinitions } from "../utils/listItemChild";
import { textFromChildren } from "../utils/text";

/** Collapse every run of whitespace to one space and trim the ends. */
function normalizeWhitespace(s) {
    return s.replace(/\s+/g, " ").trim();
}

/**
 * Whether `doenetML` writes a component whose type is in `typeNames` (lower
 * case): a tag such as `<selectFromSequence` or `<choiceInput>`.
 */
function writesVariantComponent(doenetML, typeNames) {
    const names = new Set(typeNames);
    for (const match of doenetML.matchAll(/<([A-Za-z_][\w-]*)/g)) {
        if (names.has(match[1].toLowerCase())) {
            return true;
        }
    }
    return false;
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

        // How many children the block has, so a block that extends another
        // can tell whether it added children of its own (`contentKey`).
        stateVariableDefinitions.numContentChildren = {
            returnDependencies: () => ({
                children: {
                    dependencyType: "child",
                    childGroups: ["anything"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        numContentChildren: dependencyValues.children.length,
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
        // has no text, so two different pictures would agree.
        //
        // The DoenetML decides what a block shows only when nothing else
        // does, so a block has no key, and matches no other block, when
        // - its DoenetML cannot be read (no source position);
        // - it was made by a composite (a `<repeat>`, a `<select>`, a
        //   `<conditionalContent>`), whose values, not its DoenetML, decide
        //   what it shows; a plain reference (`$a`) is not such a composite,
        //   and its copy shows what the original shows;
        // - its DoenetML writes a component that creates variants (a random
        //   number, a `<select>`, a shuffle, a `<choiceInput>`), so the same
        //   DoenetML written twice may draw two different things;
        // - it extends another block and adds children of its own, which
        //   its DoenetML (the original's) does not show.
        // Blocks stamped from one template, which share their DoenetML, are
        // also kept apart by the `<parsons>` (`computeBlockClasses`).
        stateVariableDefinitions.contentKey = {
            returnDependencies: ({ componentInfoObjects }) => ({
                text: {
                    dependencyType: "stateVariable",
                    variableName: "text",
                },
                doenetML: {
                    dependencyType: "doenetML",
                    displayOnlyChildren: true,
                },
                sourceComposite: {
                    dependencyType: "sourceCompositeIdentity",
                },
                // The component types that create variants, by the name an
                // author may write them with (any case).
                variantTypeNames: {
                    dependencyType: "value",
                    value: Object.keys(
                        componentInfoObjects.componentTypeLowerCaseMapping,
                    ).filter(
                        (lower) =>
                            componentInfoObjects.componentTypeLowerCaseMapping[
                                lower
                            ] in
                            componentInfoObjects.componentTypesCreatingVariants,
                    ),
                },
                shadowSource: {
                    dependencyType: "shadowSource",
                    variableNames: ["numContentChildren"],
                },
                numContentChildren: {
                    dependencyType: "stateVariable",
                    variableName: "numContentChildren",
                },
            }),
            definition({ dependencyValues }) {
                const {
                    text,
                    doenetML,
                    sourceComposite,
                    variantTypeNames,
                    shadowSource,
                    numContentChildren,
                } = dependencyValues;
                const noKey = { setValue: { contentKey: null } };
                if (typeof text !== "string" || typeof doenetML !== "string") {
                    return noKey;
                }
                if (
                    sourceComposite &&
                    sourceComposite.componentType !== "_copy"
                ) {
                    return noKey;
                }
                if (writesVariantComponent(doenetML, variantTypeNames)) {
                    return noKey;
                }
                if (
                    shadowSource &&
                    shadowSource.stateValues?.numContentChildren !==
                        numContentChildren
                ) {
                    return noKey;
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
