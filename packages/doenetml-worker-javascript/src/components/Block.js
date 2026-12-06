import BlockComponent from "./abstract/BlockComponent";
import { returnPassThroughListItemChildStateVariableDefinitions } from "../utils/listItemChild";
import { textFromChildren } from "../utils/text";

/** Collapse every run of whitespace to one space and trim the ends. */
function normalizeWhitespace(s) {
    return s.replace(/\s+/g, " ").trim();
}

/**
 * The tags `source` writes, in order: each tag's name and the names of the
 * attributes written on it, all in lower case. Comments are skipped, and
 * text (an escaped `&lt;` included) is not a tag. `null` when a tag cannot
 * be read to its end, so that a caller can treat the source as unknown.
 */
function writtenTags(source) {
    const text = source.replace(/<!--[\s\S]*?(?:-->|$)/g, "");
    const tagStart = /<([A-Za-z_][\w.-]*)/g;
    // One attribute (`name`, `name="..."`, `name='...'`, `name=value`) or
    // the end of the tag.
    const attributeOrEnd =
        /\s*(?:(\/?>)|([^\s=/>"']+)(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>"']+))?)/y;
    const tags = [];
    let match;
    while ((match = tagStart.exec(text))) {
        const tag = { name: match[1].toLowerCase(), attributes: [] };
        let at = tagStart.lastIndex;
        for (;;) {
            attributeOrEnd.lastIndex = at;
            const part = attributeOrEnd.exec(text);
            if (!part) {
                return null;
            }
            at = attributeOrEnd.lastIndex;
            if (part[1] !== undefined) {
                break;
            }
            tag.attributes.push(part[2].toLowerCase());
        }
        tagStart.lastIndex = at;
        tags.push(tag);
    }
    return tags;
}

/**
 * The lower-case names of the component types that are, or inherit from, one
 * of `baseTypes`, by the name an author may write them with (any case).
 */
function typeNamesInheritingFrom(componentInfoObjects, baseTypes) {
    const mapping = componentInfoObjects.componentTypeLowerCaseMapping;
    return Object.keys(mapping).filter((lower) =>
        baseTypes.some((baseComponentType) =>
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: mapping[lower],
                baseComponentType,
            }),
        ),
    );
}

// The attributes a block's own tag may have and still be interchangeable
// with another block: they do not change what the block draws.
// (`extend` and `copy` make the block a copy, which takes its source's key.)
const ATTRIBUTES_KEEPING_KEY = new Set([
    "name",
    "isdistractor",
    "hide",
    "extend",
    "copy",
]);

// Components numbered by their place in the document (an equation number,
// "Figure 2", a footnote mark): the same DoenetML written twice is drawn
// with two numbers.
const NUMBERED_TYPES = [
    "men",
    "mdn",
    "mrow",
    "figure",
    "table",
    "footnote",
    "odeSystem",
];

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
        // swapped are still the right program). Two blocks with the same key
        // are interchangeable; a block with no key (`null`) matches only
        // itself. So a key is given only where it is sure to mean "draws
        // the same", and anything this cannot be sure of has no key: a
        // false reject at worst, never a false accept.
        //
        // - A block whose content is the children written inside its own
        //   tag: the key is that source exactly as written (ends trimmed
        //   only: inside `<pre>` the spaces before every line, the first or
        //   a later one, are its indentation, which is the whole difference
        //   between a right and a wrong line of Python), with its text. It
        //   has no key when its tag has an attribute other than `name`,
        //   `isDistractor` and `hide` (a style number, `disabled`: they
        //   change what is drawn); or its content writes
        //   - a component that creates variants (a random number, a
        //     `<select>`, a shuffle, a `<choiceInput>`), as the same source
        //     written twice may then draw two different things;
        //   - a composite (a `<repeat>`, a `<conditionalContent>`), whose
        //     values, not its source, decide what it draws (a reference such
        //     as `$r` is not written as a tag and is allowed: both blocks
        //     show the one thing it names);
        //   - a `copy` attribute, as an unlinked copy draws its own random
        //     values afresh;
        //   - a component numbered by its place in the document (an
        //     equation number, "Figure 2").
        // - A copy of a block (`$a`, `<block extend="$a"/>`,
        //   `<block copy="$a"/>`) draws what its source draws, so it takes
        //   its source's key, and has none when the source has none. It has
        //   no key when it adds children of its own, or an attribute other
        //   than those above, which its source's key does not cover.
        // - Any other block, such as one a composite made (a `<repeat>`, a
        //   `<group>`), has no key.
        // Blocks stamped from one template, which share their source, are
        // also kept apart by the `<parsons>` (`computeBlockClasses`).
        stateVariableDefinitions.contentKey = {
            returnDependencies: ({ componentInfoObjects }) => ({
                text: {
                    dependencyType: "stateVariable",
                    variableName: "text",
                },
                // The block as written: its own tag, or the reference that
                // made it.
                source: {
                    dependencyType: "doenetML",
                    raw: true,
                },
                childrenSource: {
                    dependencyType: "doenetML",
                    displayOnlyChildren: true,
                    raw: true,
                },
                sourceComposite: {
                    dependencyType: "sourceCompositeIdentity",
                },
                // Component types, by the name an author may write them with
                // (any case), that rule out a key: they create variants, are
                // composites, or are numbered by their place.
                typeNamesWithoutKey: {
                    dependencyType: "value",
                    value: [
                        ...Object.keys(
                            componentInfoObjects.componentTypeLowerCaseMapping,
                        ).filter(
                            (lower) =>
                                componentInfoObjects
                                    .componentTypeLowerCaseMapping[lower] in
                                componentInfoObjects.componentTypesCreatingVariants,
                        ),
                        ...typeNamesInheritingFrom(componentInfoObjects, [
                            "_composite",
                            ...NUMBERED_TYPES,
                        ]),
                    ],
                },
                shadowSource: {
                    dependencyType: "shadowSource",
                    variableNames: ["contentKey", "numContentChildren"],
                },
                unlinkedCopySource: {
                    dependencyType: "unlinkedCopySource",
                    variableNames: ["contentKey", "numContentChildren"],
                },
                numContentChildren: {
                    dependencyType: "stateVariable",
                    variableName: "numContentChildren",
                },
            }),
            definition({ dependencyValues }) {
                const {
                    text,
                    source,
                    childrenSource,
                    sourceComposite,
                    typeNamesWithoutKey,
                    shadowSource,
                    unlinkedCopySource,
                    numContentChildren,
                } = dependencyValues;
                const noKey = { setValue: { contentKey: null } };
                if (typeof text !== "string" || typeof source !== "string") {
                    return noKey;
                }

                // The attributes on the block's own tag, if it was written
                // as a tag (not as a reference such as `$a`).
                let ownAttributes = [];
                if (source.startsWith("<")) {
                    const tags = writtenTags(source);
                    if (!tags?.length || tags[0].name !== "block") {
                        return noKey;
                    }
                    ownAttributes = tags[0].attributes;
                }
                if (
                    ownAttributes.some(
                        (name) => !ATTRIBUTES_KEEPING_KEY.has(name),
                    )
                ) {
                    return noKey;
                }

                // A copy takes its source's key, key or none.
                const copied = shadowSource ?? unlinkedCopySource;
                if (copied) {
                    const sourceKey = copied.stateValues?.contentKey;
                    if (
                        typeof sourceKey !== "string" ||
                        copied.stateValues.numContentChildren !==
                            numContentChildren
                    ) {
                        return noKey;
                    }
                    return { setValue: { contentKey: sourceKey } };
                }

                // Otherwise only a block written as a tag, with its content
                // written inside it, can have a key.
                if (
                    sourceComposite ||
                    !source.startsWith("<") ||
                    typeof childrenSource !== "string"
                ) {
                    return noKey;
                }
                const tags = writtenTags(childrenSource);
                const withoutKey = new Set(typeNamesWithoutKey);
                if (
                    tags === null ||
                    tags.some(
                        (tag) =>
                            withoutKey.has(tag.name) ||
                            tag.attributes.includes("copy"),
                    )
                ) {
                    return noKey;
                }
                return {
                    setValue: {
                        contentKey:
                            normalizeWhitespace(text) +
                            "\u0000" +
                            childrenSource.trim(),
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
