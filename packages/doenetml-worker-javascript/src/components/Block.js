import BlockComponent from "./abstract/BlockComponent";
import { returnPassThroughListItemChildStateVariableDefinitions } from "../utils/listItemChild";
import { textFromChildren } from "../utils/text";

// Trimming and collapsing touch only the white space a browser collapses:
// space, tab, line feed, carriage return and form feed. A no-break space or
// an em space is drawn, so indentation typed with one counts.

/** Trim the white space a browser collapses from both ends. */
function trimCollapsed(s) {
    return s.replace(/^[ \t\n\r\f]+|[ \t\n\r\f]+$/g, "");
}

/** Collapse every run of such white space to one space and trim the ends. */
function normalizeWhitespace(s) {
    return trimCollapsed(s.replace(/[ \t\n\r\f]+/g, " "));
}

/**
 * The tags `source` writes, in order: each tag's name and the names of the
 * attributes written on it, all in lower case. A comment met outside a tag
 * is skipped (a `<!--` inside a quoted value is part of the value), and text
 * (an escaped `&lt;` included) is not a tag. `null` when a tag or a comment
 * cannot be read to its end, so that a caller can treat the source as
 * unknown.
 */
function writtenTags(source) {
    const tagStart = /<([A-Za-z_][\w.-]*)/y;
    // One attribute (`name`, `name="..."`, `name='...'`, `name=value`) or
    // the end of the tag.
    const attributeOrEnd =
        /\s*(?:(\/?>)|([^\s=/>"']+)(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>"']+))?)/y;
    const tags = [];
    let at = 0;
    for (;;) {
        const open = source.indexOf("<", at);
        if (open === -1) {
            return tags;
        }
        if (source.startsWith("<!--", open)) {
            const close = source.indexOf("-->", open + 4);
            if (close === -1) {
                return null;
            }
            at = close + 3;
            continue;
        }
        tagStart.lastIndex = open;
        const match = tagStart.exec(source);
        if (!match) {
            // a closing tag, or a `<` that starts no tag
            at = open + 1;
            continue;
        }
        const tag = { name: match[1].toLowerCase(), attributes: [] };
        at = tagStart.lastIndex;
        for (;;) {
            attributeOrEnd.lastIndex = at;
            const part = attributeOrEnd.exec(source);
            if (!part) {
                return null;
            }
            at = attributeOrEnd.lastIndex;
            if (part[1] !== undefined) {
                break;
            }
            tag.attributes.push(part[2].toLowerCase());
        }
        tags.push(tag);
    }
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
// `dependsOn` and `indent` are part of the answer key, not of what is
// drawn: the `<parsons>` keeps blocks at different levels apart itself.
const ATTRIBUTES_KEEPING_KEY = new Set([
    "name",
    "isdistractor",
    "hide",
    "extend",
    "copy",
    "dependson",
    "indent",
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
        // itself. So a key is given only where it should mean "draws the
        // same", and a block this cannot judge has no key, at the cost of a
        // false reject.
        //
        // - A block whose content is the children written inside its own
        //   tag: the key is where it was written (its parent, which decides
        //   what the names in it refer to), its text, and that source
        //   exactly as written (ends trimmed of the white space a browser
        //   collapses, and nothing else: inside `<pre>` the spaces before
        //   every line, the first or a later one, are its indentation, which
        //   is the whole difference between a right and a wrong line of
        //   Python). It
        //   has no key when its tag has an attribute other than `name`,
        //   `isDistractor`, `hide`, `dependsOn` and `indent` (a style
        //   number, `disabled`: they change what is drawn); or its content
        //   writes
        //   - a component that creates variants (a random number, a
        //     `<select>`, a shuffle, a `<choiceInput>`), as the same source
        //     written twice may then draw two different things;
        //   - a composite (a `<repeat>`, a `<conditionalContent>`), whose
        //     values, not its source, decide what it draws (a reference such
        //     as `$r` is not written as a tag and is allowed: both blocks
        //     show the one thing it names);
        //   - a `copy` attribute, as an unlinked copy draws its own random
        //     values afresh, or a `shuffleOrder` attribute (an `<answer>`
        //     makes its `<choiceInput>` without one being written);
        //   - a component numbered by its place in the document (an
        //     equation number, "Figure 2").
        // - A copy of a block (`$a`, `<block extend="$a"/>`,
        //   `<block copy="$a"/>`) draws what its source draws, so it takes
        //   its source's key, and has none when the source has none. It has
        //   no key when it adds children of its own, or an attribute other
        //   than those above, which its source's key does not cover.
        // - Any other block, such as one a composite made inside its parent
        //   (a `<repeat>` or a `<group>` in the `<parsons>`), has no key. A
        //   whole `<parsons>` inside a composite (a `<select>` of problems)
        //   is not that: its blocks are written in it.
        // Blocks stamped from one template, which share their source, are
        // also kept apart by the `<parsons>` (`computeBlockClasses`).
        // The component this block was written in, for `contentKey`.
        stateVariableDefinitions.parentIdx = {
            returnDependencies: () => ({
                parent: {
                    dependencyType: "parentIdentity",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        parentIdx:
                            dependencyValues.parent?.componentIdx ?? null,
                    },
                };
            },
        };

        stateVariableDefinitions.contentKey = {
            stateVariablesDeterminingDependencies: ["parentIdx"],
            returnDependencies: ({ stateValues, componentInfoObjects }) => ({
                parentIdx: {
                    dependencyType: "stateVariable",
                    variableName: "parentIdx",
                },
                // The composite that made the parent (a `<select>` the whole
                // `<parsons>` sits in), if any.
                parentSourceComposite:
                    stateValues.parentIdx == null
                        ? { dependencyType: "value", value: null }
                        : {
                              dependencyType: "sourceCompositeIdentity",
                              replacementIdx: stateValues.parentIdx,
                          },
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
                    parentIdx,
                    parentSourceComposite,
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
                // written inside it, can have a key. Everything inside a
                // composite counts as made by it, so a block whose parent was
                // made by the same composite (a whole `<parsons>` inside a
                // `<select>` or a `<group>`) was written as it stands; one
                // the composite made inside its parent (a `<repeat>` in the
                // `<parsons>`) was not.
                if (
                    (sourceComposite &&
                        sourceComposite.componentIdx !==
                            parentSourceComposite?.componentIdx) ||
                    parentIdx == null ||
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
                            tag.attributes.includes("copy") ||
                            tag.attributes.includes("shuffleorder"),
                    )
                ) {
                    return noKey;
                }
                return {
                    setValue: {
                        // Where it was written (its parent) decides what
                        // the names in it refer to, so it is part of the key.
                        contentKey:
                            parentIdx +
                            "\u0000" +
                            normalizeWhitespace(text) +
                            "\u0000" +
                            trimCollapsed(childrenSource),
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
