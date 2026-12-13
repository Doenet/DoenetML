import ValueListComponent, {
    entryKind,
    entryValueOfType,
} from "./ValueListComponent";
import me from "math-expressions";
import { convertValueToMathExpression } from "@doenet/utils";
import {
    listSplittingAttributeValue,
    listSplittingFromAttribute,
    returnGroupIntoListEntriesOfComponentType,
    splitListEntries,
} from "../commonsugar/lists";
import { returnNumberDisplayAttributes } from "../../utils/numberDisplay";
import { returnUnorderedListStateVariableDefinitions } from "../../utils/unorderedLists";
import {
    CONTEXT_ATTRIBUTES,
    contextAttributeDefinition,
} from "../../utils/contextAttribute";
import { entriesMissingDefinition } from "../../utils/missing";
import { codedDiagnostic } from "../../utils/diagnostics";
import { copiedReferentVariableName } from "../../utils/valueReference";
import { ONE_SHOWN_WRAPPERS } from "../../utils/wrappers";
import { coordinatesValueOf } from "../../utils/math";
import { arrayKeysInFirstWriteOrder } from "../../utils/firstWriteOrder";

// A reference to the whole list reads these of the list itself, as they were
// the list's own when it was a composite (`$l.unordered`).
const AUTHORED_LIST_OWN_PROPERTIES = [
    ...ValueListComponent.listOwnProperties,
    "unordered",
    "maxNumber",
    "functionSymbols",
    "splitSymbols",
    "parseScientificNotation",
];

/**
 * Base class for the lists an author writes out: `<numberList>`,
 * `<mathList>`, `<textList>`, `<booleanList>` and `<intervalList>`. Each is a
 * list component (`ValueListComponent`, Doenet/DoenetML#2160): one component
 * holding its values, which a parent reads, and the viewer draws, as one
 * child per value.
 *
 * The entries come from the list's children, in order:
 * - its text, split by the one rule for lists (Doenet/DoenetML#2492: commas
 *   if the text has a comma outside brackets, spaces otherwise), each piece
 *   parsed as
 *   a value of the entries' type by the list (`parseTextPiece`), with no
 *   component for it;
 * - an authored child (`<math displayDigits="5">pi</math>`), which stays a
 *   component, and whose entry is its value, shown with the display settings
 *   it sets;
 * - a reference (`$a`), a value reference (`_ref`) to what it reads;
 * - a list among the children, or a reference to one, which gives its
 *   entries.
 *
 * A piece of text mixed with a reference (`$f(x)`) is made a component of
 * the entries' type by sugar, as before.
 *
 * Each entry depends on where its value comes from and nothing else
 * (`entryStructure` says where), so that `<point>($Q.y, 2)</point>` and
 * `<point name="Q">(1, $P.x)</point>`, whose coordinates are such lists,
 * read each other's coordinates without a cycle. A value written to an
 * entry goes to that same place: the child, the list a nested entry belongs
 * to, or, for a piece of text, the list itself (`textPieceWrites`, or
 * `compositeTextPieceWrites` for text a composite among the children
 * gives), which keeps it with that text and saves it.
 *
 * A list made by shadowing a variable that holds an array (a `<numberList>`
 * a reference to `matrixSize` makes) has no children, and its entries are
 * that array (`listValuesShadow`).
 */
export default class AuthoredValueList extends ValueListComponent {
    constructor(args) {
        super(args);

        // The actions of a component of the entries' type: an `<interval>`
        // is drawn, and acted on, as a `<math>` is.
        if (this.constructor.listEntriesAnchoredBySources) {
            const kind = entryKind(this.constructor.listEntryComponentType);
            const Kind = kind[0].toUpperCase() + kind.slice(1);
            Object.assign(this.actions, {
                [`move${Kind}`]: this.moveEntry.bind(this),
                [`${kind}Clicked`]: (args) =>
                    this.entryTriggered({ triggeringAction: "click", args }),
                [`${kind}Focused`]: (args) =>
                    this.entryTriggered({ triggeringAction: "focus", args }),
            });
        }
    }

    static componentType = "_authoredValueList";
    // Its entries are a set of like things it holds, so a `copy` given
    // children adds them after its source's, as a container's does (D71
    // item 8, D78 decision 2, `copyChildrenReplaceContent` in `Copy.js`).
    static holdsItems = true;

    // Documented as properties of an authored list (`mathList.mdx`), so they
    // stay, though attributes (LISTS-2.3 leaves the older properties of
    // authored lists open).
    static attributePropertiesKept = ["maxNumber", "unordered"];

    static listEntriesFixedByDefault = false;

    // Whether the list takes a write as a whole (`wholeListWrite`, ACTIONS-1.4): a
    // list an author writes out does; one that collects or reorders other
    // components (`<collect>`, `<sort>`, `<shuffle>`) does not.
    static listTakesWholeWrite = true;

    // Whether the list's `entryDisplaySettings`, `entryPresentation`,
    // `entryFixed` and `entryFixLocation` (and the arrays made from them) are
    // read entry by entry, all from one read of each entry's child
    // (`entrySourceStates`), so that a reference to one entry (`$l[1]` among
    // `l`'s children) reads only that entry's child (NAMES-1.7, #2697). The list form of `<collect>`, and a `<sort>`
    // or `<shuffle>` (`ReorderedValueList`), say not: their class is chosen
    // by the type of their entries, so the registered class must hold these
    // as a list of points does, whose `entryFixed` is one value; a
    // `<collect>` also reads its settings from what it collects, as a whole.
    static listEntrySettingsPerEntry = true;

    // Each display setting of each entry is an array of its own
    // (`entryDisplayDigits`, …).
    static get listEntryOwnArrays() {
        return entryOwnDisplayArrays(this.listEntryComponentType);
    }

    static listEntryDisplaySettingsVariable = "entryDisplaySettings";

    static includeBlankStringChildren = true;
    static removeBlankStringChildrenPostSugar = true;

    // The list reads its children as its entries, so a composite among them
    // with no replacement adds no entry.
    static descendantCompositesMustHaveAReplacement = false;

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["string"];

    // The child groups whose children are entries, besides text.
    static listChildGroups = [];

    // Whether each entry is shown in its source's style and, for a math, its
    // `renderMode` (or a referenced component's, for a reference that stands
    // for a copy of it), as the copy of each child that `<sort>` and
    // `<shuffle>` made was (`entryPresentation`). Otherwise every entry is
    // shown in the list's style. Every entry, in any list, carries its
    // source's own `hide` (LISTS-1.5).
    static listEntriesShownAsSources = false;

    // A list shown as its sources has the style of each source, which a
    // reference to every entry's (`$c.styleNumber`) reads entry by entry, as
    // it read them of each copy the composite made. `$l.hide` is the list's
    // own, as an entry's `hide` is its source's, not the list's.
    static get listOwnProperties() {
        return this.listEntriesShownAsSources
            ? AUTHORED_LIST_OWN_PROPERTIES.filter(
                  (name) => name !== "styleNumber",
              )
            : AUTHORED_LIST_OWN_PROPERTIES;
    }

    // Whether each entry is placed in a graph, and dragged there, as the
    // component it comes from is (`entryGraphSources`): the entries of maths,
    // numbers, texts and intervals, which are drawn at an anchor.
    static get listEntriesAnchoredBySources() {
        return (
            this.listEntriesHaveSources &&
            entryKind(this.listEntryComponentType) !== "boolean"
        );
    }

    // Whether the list records the component each entry comes from
    // (`entryGraphSources`) and, from it, whether each entry's source is
    // fixed (`entryFixed`, `entryFixLocation`): every list placed as its
    // sources, and a `<booleanList>`, whose entries are not placed in a
    // graph but are fixed as their sources are (#2526). A list of points or
    // vectors records its entries' sources as `entryChildren` instead.
    static get listEntriesHaveSources() {
        return this.listEntryChildRendererVariables === undefined;
    }

    /**
     * The arrays of the list holding, for each entry, whether the entry's
     * source is fixed (`fixed`) and fixed in place (`fixLocation`), with the
     * list's own: what a reference to one entry (`$c[1]`, `$pl[1].x`, `<math
     * extend="$c[1]"/>`) reads in place of the list-wide `entriesFixed`, so
     * that it is fixed as the entry's source is (#2239). None for a list that
     * holds no such arrays.
     */
    static get listEntryContextArrays() {
        return this.listEntriesHaveSources
            ? { fixed: "entryFixed", fixLocation: "entryFixLocation" }
            : undefined;
    }

    // The arrays of a list that records its entries' sources
    // (`listEntriesHaveSources`) holding a value per entry, by the entry
    // variable they are named by: those that place an entry in a graph
    // (`ENTRY_GRAPH_ARRAYS`) for a list placed as its sources, and otherwise
    // only `fixed` and `fixLocation`.
    static get listEntrySourceArrays() {
        return this.listEntriesAnchoredBySources
            ? ENTRY_GRAPH_ARRAYS
            : ENTRY_CONTEXT_ARRAYS;
    }

    static buildListEntryStateVariables() {
        const variables = super.buildListEntryStateVariables();
        if (this.listEntriesHaveSources) {
            Object.assign(variables, this.listEntrySourceArrays);
            // the component an entry is placed as, which a list holding
            // this one places that entry as in turn
            variables.listEntryGraphSource = "entryGraphSources";
        }
        Object.assign(variables, this.listEntryPresentationVariables);
        // A parent that reads `hiddenIgnoreParent` of its children, not
        // `hidden` (the text of a `<choice>` holding the list, and the child
        // a list item leads with, `childRendersSomething`), leaves out an
        // entry hidden by its source's own `hide`, by a hidden container of
        // its source inside the list, or with the list, as it leaves out a
        // hidden composite's replacements (#2375).
        variables.hiddenIgnoreParent = "entryHiddenIgnoreParents";
        // Hidden by its source's own `hide` or a hidden container inside the
        // list, not by the list itself, which a list made by a `copy=` or
        // `extend=` of this one reads in place of `hiddenIgnoreParent`.
        variables.hiddenWithinList = "entryHiddensWithinList";
        // An entry for a reference with nothing to read, or for a missing
        // child, is missing (VALUES-2.3).
        variables.valueMissing = "entriesMissing";
        if (this.listEntriesShownAsSources) {
            // the component an entry stands for, which a list reading the
            // entry stands it for in turn
            variables.listEntrySourceComponent = "entrySourceComponents";
        }
        return variables;
    }

    // Built once for each class, as the viewer reads it for each entry.
    static get listPerEntryVariables() {
        if (!Object.hasOwn(this, "builtListPerEntryVariables")) {
            const variables = [...super.listPerEntryVariables];
            if (this.listEntriesHaveSources) {
                variables.push(
                    ...Object.values(this.listEntrySourceArrays),
                    "entryGraphSources",
                );
            }
            variables.push(
                ...Object.values(this.listEntryPresentationVariables),
            );
            variables.push(
                "entryHiddenIgnoreParents",
                "entryHiddensWithinList",
                "entriesMissing",
            );
            if (this.listEntriesShownAsSources) {
                variables.push("entrySourceComponents");
            }
            this.builtListPerEntryVariables = Object.freeze(variables);
        }
        return this.builtListPerEntryVariables;
    }

    // The variable holding, for each entry, the component it stands for, or
    // `null`, whose properties are the entry's where the list holds none of
    // its own for that entry (`listEntryPropertyArrays.ts`).
    static get listEntrySourcesVariable() {
        return this.listEntriesShownAsSources
            ? "entrySourceComponents"
            : undefined;
    }

    // The attributes a component made from one entry (`<number
    // extend="$c[2]"/>`) takes from the arrays of the list, as the copy of
    // the entry's source took them
    // (`addAttributeComponentsShadowingStateVariables`): its `hide` and, for
    // a list shown as its sources, its style and `renderMode`. A drawn
    // `$c[2]` takes all but `renderMode`, which a drawn reference sends as a
    // constant.
    static get listEntryCopiedAttributes() {
        return Object.fromEntries(
            Object.entries(this.listEntryPresentationVariables)
                .filter(([name]) => name in ENTRY_ATTRIBUTE_TYPES)
                .map(([name, arrayName]) => [
                    name,
                    { stateVariableToShadow: arrayName },
                ]),
        );
    }

    // The entry variables shown as the source shows them, with the array of
    // the list that holds them: `hide`, `hidden` and the style for every
    // list, and `renderMode` for a list shown as its sources. An authored
    // child's own `styleNumber` beats the list's, which fills in for a child
    // that sets none (LISTS-1.5's container model). An entry of a list of
    // graphical objects is drawn in its child's style already
    // (`listEntryChildRendererVariables`), so that list holds only its
    // `styleNumber`, which a component made from one entry takes.
    static get listEntryPresentationVariables() {
        if (!Object.hasOwn(this, "builtListEntryPresentationVariables")) {
            const {
                renderMode,
                simplify,
                hide,
                hidden,
                selectedStyle,
                styleNumber,
            } = ENTRY_PRESENTATION_ARRAYS;
            const arrays = { hide, hidden, selectedStyle, styleNumber };
            if ("renderMode" in this.listEntryRendererDefaults) {
                arrays.renderMode = renderMode;
            }
            // and, of an entry that is a math, its `simplify` (#2521)
            if (entryKind(this.listEntryComponentType) === "math") {
                arrays.simplify = simplify;
            }
            // a `renderMode` for the entries that are drawn as maths
            this.builtListEntryPresentationVariables = !this
                .listEntriesShownAsSources
                ? this.listEntryChildRendererVariables?.includes(
                      "selectedStyle",
                  )
                    ? Object.freeze({ hide, hidden, styleNumber })
                    : Object.freeze({
                          hide,
                          hidden,
                          selectedStyle,
                          styleNumber,
                      })
                : Object.freeze(arrays);
        }
        return this.builtListEntryPresentationVariables;
    }

    // When another component has an attribute that is this list, or a
    // variable whose shadow is this list, the array of values populates it.
    static get stateVariableToBeShadowed() {
        return this.listValuesArrayName;
    }
    static primaryStateVariableForDefinition = "listValuesShadow";

    /**
     * Whether a piece of text that sugar finds on its own stays text for
     * the list to parse (`parseTextPiece`), rather than being made a
     * component of the entries' type. All pieces, unless a subclass parses
     * only some.
     */
    static keepsTextPiece(text) {
        return true;
    }

    /**
     * The pieces of `text` that are entries, as sugar separates them: by
     * `splitting`, how sugar split the list's written text, which this text
     * was kept from (`_listSplitting`), or, for text a composite among the
     * children gives, by the rule for lists on its own. `null` for text
     * that is not a list of entries (`<intervalList>` text that is not
     * intervals), which gives none and is reported.
     */
    static splitTextIntoPieces(text, splitting) {
        return splitListEntries(text, splitting);
    }

    // Whether `splitTextIntoPieces` can find text that is not a list of
    // entries, which is then reported.
    static textCanBeInvalid = false;

    /**
     * The value of the entries' type that a piece of text is: how a
     * component of that type made from the text would read it. `settings`
     * are the list's `textPieceParseSettings`.
     */
    static parseTextPiece(text, settings) {
        throw Error(`${this.componentType} must define parseTextPiece`);
    }

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        // Set by sugar, not by authors: how the list's written text was
        // split (commas or spaces, and whether brackets group), so that the
        // text it kept as strings is split the same way
        // (`listSplittingAttributeValue`), or, with none, by the rule for
        // lists, string by string. The leading `_` keeps it out of reach of
        // an author's attributes.
        attributes._listSplitting = {
            createPrimitiveOfType: "string",
            createStateVariable: "listSplitting",
            defaultValue: null,
            excludeFromSchema: true,
        };

        attributes.maxNumber = {
            description: "Maximum number of items to retain in the list.",
            createComponentOfType: "number",
            createStateVariable: "maxNumber",
            defaultValue: Infinity,
            public: true,
        };

        // Texts and booleans are not shown with number display settings.
        const kind = entryKind(this.listEntryComponentType);
        if (kind === "text" || kind === "boolean") {
            for (const name in returnNumberDisplayAttributes()) {
                delete attributes[name];
            }
        }

        return attributes;
    }

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        const listClass = this;
        const group = returnGroupIntoListEntriesOfComponentType({
            componentType: this.listEntryComponentType,
            keepTextGroup: (text) => listClass.keepsTextPiece(text),
        });

        sugarInstructions.push({
            replacementFunction: function ({
                matchedChildren,
                componentAttributes,
                componentInfoObjects,
                nComponents,
                stateIdInfo,
                isAttributeComponent,
                parentComponentType,
                writtenComponentType,
            }) {
                const { listSplitting, ...result } = group({
                    matchedChildren,
                    componentInfoObjects,
                    nComponents,
                    stateIdInfo,
                    // An attribute's list is reported as the component it is
                    // an attribute of; a list written as a tag, as itself.
                    // (a `<list>` as `<list>`)
                    parentComponentType: isAttributeComponent
                        ? parentComponentType
                        : (writtenComponentType ?? listClass.componentType),
                    // A splitting the list is created with (an attribute
                    // that says how it is split,
                    // `attributesForCreatedComponent`), in place of the rule.
                    splitting: listSplittingFromAttribute(
                        componentAttributes?._listSplitting?.value,
                    ),
                });
                if (listSplitting) {
                    result.newAttributes = {
                        _listSplitting: {
                            type: "primitive",
                            name: "_listSplitting",
                            primitive: {
                                type: "string",
                                value: listSplittingAttributeValue(
                                    listSplitting,
                                ),
                            },
                        },
                    };
                }
                return result;
            },
        });

        return sugarInstructions;
    }

    // A bare reference with no referent (`$nothing`, a `_missing`) is a
    // blank entry (VALUES-2.3, #2461). It is in the first group, so that a child's
    // place among the groups (`componentInd`) is where it is written.
    static returnChildGroups() {
        const [first, ...rest] = this.listChildGroups;
        return [
            ...(first
                ? [
                      {
                          ...first,
                          componentTypes: [...first.componentTypes, "_missing"],
                      },
                  ]
                : []),
            ...rest,
            {
                group: "strings",
                componentTypes: ["string"],
            },
        ];
    }

    async serialize(parameters = {}) {
        const serialized = await super.serialize(parameters);
        // A copy, as the list's DoenetML pasted (`copy=`), reads its values
        // from the children and attributes it is made with, also as part of
        // an unlinked copy of a `<repeat>` (`copyPrimaryEssential`).
        delete serialized.state.listValuesShadow;
        // The list a `copy=` is made of, or one pasted in its place
        // (`pasteWhatListExtends`), not a list inside the component copied.
        const copied = parameters.copyAll && !parameters.serializingDescendant;
        // A linked copy of the list (in an `extend` of its parent) has
        // no children of its own (`serializeChildrenOnlyIfUnlinked`)
        // unless one of them holds a name that the extend's name reaches
        // (`namesReachedThroughCopy`, `childrenHoldAName`).
        // An unlinked copy of it is made from the children of the list
        // it copies.
        const source =
            parameters.copyAll &&
            this.shadows &&
            parameters.components?.[this.shadows.componentIdx];
        if (source) {
            const serializedSource = await source.serialize(parameters);
            serialized.children = serializedSource.children;
            // A pasted list takes what was written to its source's
            // entries, which a shadow of it does not hold.
            serialized.state = copied
                ? { ...serialized.state, ...serializedSource.state }
                : { ...serializedSource.state, ...serialized.state };
            // its children are its source's, with what they extend
            for (const name of ["extendListViaComposite", "extendsList"]) {
                if (serializedSource.doenetAttributes?.[name] === undefined) {
                    delete serialized.doenetAttributes[name];
                } else {
                    serialized.doenetAttributes[name] =
                        serializedSource.doenetAttributes[name];
                }
            }
        } else if (copied) {
            await pasteWhatListExtends(this, serialized, parameters);
        }
        return serialized;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        const listClass = this;
        const entryType = this.listEntryComponentType;
        const kind = entryKind(entryType);
        const arrayName = this.listValuesArrayName;
        const componentGroups = this.listChildGroups.map((x) => x.group);
        const childGroups = [...componentGroups, "strings"];
        const displayNames =
            kind === "math" || kind === "number"
                ? Object.keys(returnNumberDisplayAttributes())
                : [];

        Object.assign(
            stateVariableDefinitions,
            returnUnorderedListStateVariableDefinitions(),
        );

        // A list made by an `extend` of a list through a path not resolved
        // when the extend was planned (`$r[1].ml`, no `extendsList`) is
        // fixed as the list it names once that is resolved
        // (`extendListSourceIdx`), as one through a resolved path is (#2244).
        for (const attributeName of CONTEXT_ATTRIBUTES) {
            stateVariableDefinitions[attributeName] =
                contextAttributeDefinition({
                    attributeName,
                    base: stateVariableDefinitions[attributeName],
                    sourceDependency:
                        extendedListContextDependency(attributeName),
                    // a write to `fixed` or `fixLocation` through a property
                    // (`$P.xs`) is refused (D65 decision 1)
                    sourceIsPropertyOf: (component, stateValues) =>
                        extendedListContextDependency(attributeName)(
                            component,
                            stateValues,
                        ) !== undefined &&
                        stateValues.extendListSourceIsProperty === true,
                    stateVariablesDeterminingDependencies: [
                        "extendListSourceIdx",
                        "extendListSourceIsProperty",
                    ],
                });
        }

        if (displayNames.length === 0) {
            for (const name in returnNumberDisplayAttributes()) {
                stateVariableDefinitions[name] = {
                    ...stateVariableDefinitions[name],
                    public: false,
                };
                delete stateVariableDefinitions[name].shadowingInstructions;
            }
        }

        stateVariableDefinitions.listValuesShadow = {
            defaultValue: null,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    listValuesShadow: true,
                },
            }),
            // A value written to an entry of the shadowed array is kept
            // here.
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "listValuesShadow",
                        value: desiredStateVariableValues.listValuesShadow,
                    },
                ],
            }),
        };

        // The entries written to the list as a whole (ACTIONS-1.4, #2689), which
        // stand for its entries from then on, of any count, when its entries
        // are its own (`entriesOwn`); `null` until then. Kept and saved, as
        // a value written to a piece of text is.
        stateVariableDefinitions.entriesWritten = {
            defaultValue: null,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { entriesWritten: true },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "entriesWritten",
                        value: desiredStateVariableValues.entriesWritten,
                    },
                ],
            }),
        };

        // Whether the list's entries are its own (ACTIONS-1.4): literal
        // pieces of its own text, or none. Not when any entry comes from
        // elsewhere: a component or reference written among its children
        // (`$a`), even one showing nothing now (an empty `<group>`; marked
        // at load, `componentWritten`), a composite among them, an `extend`
        // or `copy` of another list, or an array it shadows (`$P.xs`). A
        // component its sugar made of its text alone (the point `2` is in
        // `<pointList>(1,2) 2</pointList>`, `entryOfListText`) is a literal
        // piece.
        stateVariableDefinitions.entriesOwn = {
            returnDependencies() {
                return {
                    numTextEntryChildren: {
                        dependencyType: "value",
                        value: (
                            this.svComponent?.definingChildren ?? []
                        ).filter(
                            (child) => child.doenetAttributes?.entryOfListText,
                        ).length,
                    },
                    children: {
                        dependencyType: "child",
                        childGroups,
                        skipComponentIndices: true,
                    },
                    shadow: {
                        dependencyType: "stateVariable",
                        variableName: "listValuesShadow",
                    },
                    copyListViaComposite: {
                        dependencyType: "stateVariable",
                        variableName: "copyListViaComposite",
                    },
                    extendListViaComposite: {
                        dependencyType: "stateVariable",
                        variableName: "extendListViaComposite",
                    },
                    extendsList: {
                        dependencyType: "doenetAttribute",
                        attributeName: "extendsList",
                    },
                    componentWritten: {
                        dependencyType: "doenetAttribute",
                        attributeName: "componentWritten",
                    },
                };
            },
            definition: ({ dependencyValues }) => ({
                setValue: {
                    entriesOwn:
                        dependencyValues.componentWritten !== true &&
                        dependencyValues.shadow === null &&
                        dependencyValues.copyListViaComposite == null &&
                        dependencyValues.extendListViaComposite == null &&
                        dependencyValues.extendsList == null &&
                        !(
                            dependencyValues.children
                                .compositeReplacementRange ?? []
                        ).length &&
                        dependencyValues.children.filter(
                            (child) => typeof child !== "string",
                        ).length === dependencyValues.numTextEntryChildren,
                },
            }),
        };

        // The reference (`$ml`, `$mi`, or what an `extend` or `copy` of a
        // list is made with) that is the list's whole content, if it is
        // (ACTIONS-1.4): nothing else written beside it. `null`
        // otherwise.
        // (marked at load, `markWholeContentReferencesAtLoad`)
        stateVariableDefinitions.wholeContentReference = {
            returnDependencies: () => ({
                wholeContentReference: {
                    dependencyType: "doenetAttribute",
                    attributeName: "wholeContentReference",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    wholeContentReference: Number.isInteger(
                        dependencyValues.wholeContentReference,
                    )
                        ? dependencyValues.wholeContentReference
                        : null,
                },
            }),
        };

        // The authored list written as the list's whole content
        // (`<list><mathList>1 2</mathList></list>`), else `null`.
        // (marked at load, `markWholeContentReferencesAtLoad`)
        stateVariableDefinitions.wholeContentComponent = {
            returnDependencies: () => ({
                wholeContentComponent: {
                    dependencyType: "doenetAttribute",
                    attributeName: "wholeContentComponent",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    wholeContentComponent: Number.isInteger(
                        dependencyValues.wholeContentComponent,
                    )
                        ? dependencyValues.wholeContentComponent
                        : null,
                },
            }),
        };

        // What the reference that is the list's whole content shows now
        // (`wholeContentReference`), through a `<group>` holding one
        // component and a one-shown-thing showing one (a
        // `<conditionalContent>`, its `<case>`, a one-pick `<select>`; ACTIONS-1.4,
        // CHOICES-1.8, LISTS-2.4): `{ component }`, the one list shown, or
        // `{ reference }`, the reference whose replacements and sources
        // `wholeContentList` reads (the innermost one shown, or the
        // reference itself). It follows the case changing. `null` when
        // there is no such reference.
        stateVariableDefinitions.wholeContentShown = {
            stateVariablesDeterminingDependencies: ["wholeContentReference"],
            returnDependencies({ stateValues }) {
                const compositeIdx = stateValues.wholeContentReference;
                if (compositeIdx === null) {
                    return {};
                }
                return {
                    reference: {
                        dependencyType: "stateVariable",
                        variableName: "wholeContentReference",
                    },
                    shown: {
                        dependencyType: "replacement",
                        compositeIdx,
                        throughOneShown: true,
                    },
                };
            },
            definition({ dependencyValues, componentInfoObjects }) {
                if (!("shown" in dependencyValues)) {
                    return { setValue: { wholeContentShown: null } };
                }
                const reference = dependencyValues.reference;
                const content = dependencyValues.shown.filter(
                    (r) => typeof r !== "string" || r.trim() !== "",
                );
                const only = content.length === 1 ? content[0] : undefined;
                if (typeof only === "object") {
                    if (only.componentType === "_copy") {
                        return {
                            setValue: {
                                wholeContentShown: {
                                    reference: only.componentIdx,
                                },
                            },
                        };
                    }
                    if (isOneList(only.componentType, componentInfoObjects)) {
                        return {
                            setValue: {
                                wholeContentShown: {
                                    component: only.componentIdx,
                                },
                            },
                        };
                    }
                }
                return { setValue: { wholeContentShown: { reference } } };
            },
        };

        // The list that is the list's whole content (ACTIONS-1.4),
        // which a write as a whole is passed to: the authored list
        // written there, the one list a reference gives (a `<mathList>`, a
        // `<sequence>`, a `<collect>`, …) or shows now (through a group of
        // one or a one-shown-thing, `wholeContentShown`), or the
        // `<mathInput list>` whose items it gives. `null` when the content
        // is not one list (`1 $mi`, `$a $b`, a case showing two maths), or
        // is a property of a component that is not a list (`$P.xs`): those
        // are written entry by entry.
        stateVariableDefinitions.wholeContentList = {
            stateVariablesDeterminingDependencies: [
                "wholeContentShown",
                "wholeContentComponent",
            ],
            returnDependencies({ stateValues }) {
                if (stateValues.wholeContentComponent !== null) {
                    return {
                        wholeContentComponent: {
                            dependencyType: "stateVariable",
                            variableName: "wholeContentComponent",
                        },
                    };
                }
                const shown = stateValues.wholeContentShown;
                if (shown === null) {
                    return {};
                }
                if (shown.component !== undefined) {
                    return {
                        wholeContentShown: {
                            dependencyType: "stateVariable",
                            variableName: "wholeContentShown",
                        },
                    };
                }
                const compositeIdx = shown.reference;
                return {
                    replacements: {
                        dependencyType: "replacement",
                        compositeIdx,
                    },
                    sources: {
                        dependencyType: "stateVariable",
                        componentIdx: compositeIdx,
                        variableName: "replacementSourceIdentities",
                        variablesOptional: true,
                    },
                };
            },
            definition({ dependencyValues, componentInfoObjects }) {
                if ("wholeContentComponent" in dependencyValues) {
                    return {
                        setValue: {
                            wholeContentList:
                                dependencyValues.wholeContentComponent,
                        },
                    };
                }
                if ("wholeContentShown" in dependencyValues) {
                    return {
                        setValue: {
                            wholeContentList:
                                dependencyValues.wholeContentShown.component,
                        },
                    };
                }
                // a `<mathInput list>` first: a reference to one gives its
                // items, or, where it is shown by a case, a `<mathList>` of
                // them, which is not where its value is kept
                let sources = dependencyValues.sources;
                if (sources != null && !Array.isArray(sources)) {
                    sources = [sources];
                }
                if (
                    sources?.length === 1 &&
                    typeof sources[0] === "object" &&
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: sources[0].componentType,
                        baseComponentType: "_mathListInput",
                    })
                ) {
                    return {
                        setValue: { wholeContentList: sources[0].componentIdx },
                    };
                }
                const replacements = (
                    dependencyValues.replacements ?? []
                ).filter((r) => typeof r !== "string" || r.trim() !== "");
                if (
                    replacements.length === 1 &&
                    typeof replacements[0] === "object" &&
                    isOneList(
                        replacements[0].componentType,
                        componentInfoObjects,
                    )
                ) {
                    return {
                        setValue: {
                            wholeContentList: replacements[0].componentIdx,
                        },
                    };
                }
                return { setValue: { wholeContentList: null } };
            },
        };

        // The list written as a whole, by a `<mathInput list>` bound to it
        // (INTERACTION-1.7, through `oneListWrite` of the `<math>` that is the
        // list). When the entries are the list's own (`entriesOwn`), it
        // takes any number of them (ACTIONS-1.4). When its whole content is
        // one list (`wholeContentList`), the write is passed to that list,
        // whose rule decides (ACTIONS-1.4). When they come from
        // elsewhere otherwise, the same number is written to each entry,
        // through where it comes from, and another number is refused, so the
        // input snaps back (INTERACTION-1.7), as is more than `maxNumber` (an edit
        // applies or snaps back, never half). A fixed list, and one that takes no
        // write (`listTakesWholeWrite`: a `<collect>`, `<sort>` or
        // `<shuffle>`), refuse any.
        stateVariableDefinitions.wholeListWrite = {
            // a write to a reference to the list (`$l` in `<math>$l</math>`)
            // goes to the list itself, which decides
            shadowVariable: true,
            stateVariablesDeterminingDependencies: ["wholeContentList"],
            returnDependencies: ({ stateValues }) => ({
                ...(stateValues.wholeContentList === null
                    ? {}
                    : {
                          // a component without it (a `<sequence>`) reads
                          // as `null`, and refuses
                          wholeContentList: {
                              dependencyType: "stateVariable",
                              componentIdx: stateValues.wholeContentList,
                              variableName: "wholeListWrite",
                              variablesOptional: true,
                          },
                      }),
                entriesWritten: {
                    dependencyType: "stateVariable",
                    variableName: "entriesWritten",
                    onlyToSetInInverseDefinition: true,
                },
                entries: {
                    dependencyType: "stateVariable",
                    variableName: arrayName,
                    onlyToSetInInverseDefinition: true,
                },
            }),
            // Its value only says the list takes a write as a whole: a
            // component without this variable reads as `null` to the math
            // that is the list (`oneListWrite`), which then refuses the
            // write rather than write to a variable that isn't there (a
            // `<sequence>`, `<repeat>` or chooser).
            definition: () => ({ setValue: { wholeListWrite: true } }),
            async inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                stateValues,
            }) {
                const desired = desiredStateVariableValues.wholeListWrite;
                if (
                    !listClass.listTakesWholeWrite ||
                    !Array.isArray(desired) ||
                    (await stateValues.entriesFixed)
                ) {
                    return { success: false };
                }
                // an entry of a list of points or vectors is the
                // coordinates vector arithmetic (`(1,1)+(2,2)`) evaluates
                // to, as one written alone is (#2775), not one coordinate
                const values = desired.map((value) => {
                    const entry = entryValueOfType(value, entryType);
                    return listClass.coordinatesArrayName === undefined
                        ? entry
                        : coordinatesValueOf(entry);
                });
                // a list whose whole content is one list passes the write
                // to that list, whose rule decides the count (ACTIONS-1.4):
                // any for a list input or a list of its own
                // pieces, none for a `<sequence>` or `<collect>`
                if ("wholeContentList" in dependencyValues) {
                    if (
                        dependencyValues.wholeContentList !== true ||
                        values.length > (await stateValues.maxNumber)
                    ) {
                        return { success: false };
                    }
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "wholeContentList",
                                desiredValue: values,
                            },
                        ],
                    };
                }
                // a reference or one-shown-thing that is the whole content
                // but shows no one list now (a case showing nothing, or two
                // maths) is entries from elsewhere: the count is fixed (ACTIONS-1.4),
                // not the list's own
                if (
                    (await stateValues.entriesOwn) &&
                    (await stateValues.wholeContentReference) === null
                ) {
                    // more than `maxNumber` would be kept only in part
                    if (values.length > (await stateValues.maxNumber)) {
                        return { success: false };
                    }
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "entriesWritten",
                                desiredValue: values,
                            },
                        ],
                    };
                }
                if (
                    values.length !==
                        (await stateValues.entryStructure).length ||
                    // an entry that can't be written (a fixed source, an
                    // entry of a `<sequence>`) would leave the others
                    // written and it not: an edit applies or snaps back,
                    // never half (INTERACTION-1.6, ACTIONS-1.3)
                    someEntryRefusesWrite({
                        entryFixed: await stateValues.entryFixed,
                        entryFixLocation: listClass.listEntriesHaveSources
                            ? undefined
                            : await stateValues[
                                  listClass.listEntryContextArrays.fixLocation
                              ],
                    })
                ) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        { setDependency: "entries", desiredValue: values },
                    ],
                };
            },
        };

        // What the list takes written as a whole (`wholeListWrite`), so that
        // an `<updateValue>` it refuses can say why (`doenet-w0223`, ACTIONS-1.4,
        // ACTIONS-1.3): `{ takes: "any", maxNumber }` when its entries are its
        // own; `{ takes: "same", count, maxNumber }` when they come from
        // elsewhere; `{ takes: "none", reason }` for a fixed list (`fixed`),
        // one that takes no write (`computed`: a `<collect>`, `<sort>`,
        // `<shuffle>`, or a `<sequence>` as its whole content), and one with
        // an entry from elsewhere that can't be written (`entryFixed`: a
        // fixed source, an entry of a `<sequence>`, a point fixed in place),
        // as writing the others would apply the edit in half (INTERACTION-1.6).
        // A list whose whole content is one list has that list's rule,
        // within its own `maxNumber` (`contentFixed` when that list is
        // fixed). It follows the inverse of `wholeListWrite` step by
        // step; a change to one is a change to the other. A reference to
        // the list (the list an `extend` holds) has the list's rule, as a
        // write to it goes to the list (`wholeListWrite`); it has no
        // entries of its own to count.
        stateVariableDefinitions.wholeListWriteRule = {
            shadowVariable: true,
            stateVariablesDeterminingDependencies: ["wholeContentList"],
            returnDependencies: ({ stateValues }) => ({
                ...(stateValues.wholeContentList === null
                    ? {}
                    : {
                          // a component without them (a `<sequence>`) reads
                          // as `null`; a `<mathInput list>` takes any count
                          innerWrite: {
                              dependencyType: "stateVariable",
                              componentIdx: stateValues.wholeContentList,
                              variableName: "wholeListWrite",
                              variablesOptional: true,
                          },
                          innerRule: {
                              dependencyType: "stateVariable",
                              componentIdx: stateValues.wholeContentList,
                              variableName: "wholeListWriteRule",
                              variablesOptional: true,
                          },
                      }),
                entriesFixed: {
                    dependencyType: "stateVariable",
                    variableName: "entriesFixed",
                },
                entriesOwn: {
                    dependencyType: "stateVariable",
                    variableName: "entriesOwn",
                },
                wholeContentReference: {
                    dependencyType: "stateVariable",
                    variableName: "wholeContentReference",
                },
                maxNumber: {
                    dependencyType: "stateVariable",
                    variableName: "maxNumber",
                },
                entryStructure: {
                    dependencyType: "stateVariable",
                    variableName: "entryStructure",
                },
                entryFixed: {
                    dependencyType: "stateVariable",
                    variableName: "entryFixed",
                },
                ...(listClass.listEntriesHaveSources
                    ? {}
                    : {
                          // a point or vector fixed in place takes no new
                          // coordinates
                          entryFixLocation: {
                              dependencyType: "stateVariable",
                              variableName:
                                  listClass.listEntryContextArrays.fixLocation,
                          },
                      }),
            }),
            definition({ dependencyValues }) {
                const maxNumber = dependencyValues.maxNumber;
                let rule;
                if (!listClass.listTakesWholeWrite) {
                    rule = { takes: "none", reason: "computed" };
                } else if (dependencyValues.entriesFixed) {
                    rule = { takes: "none", reason: "fixed" };
                } else if ("innerWrite" in dependencyValues) {
                    if (dependencyValues.innerWrite !== true) {
                        rule = { takes: "none", reason: "computed" };
                    } else {
                        const inner = dependencyValues.innerRule ?? {
                            takes: "any",
                            maxNumber: Infinity,
                        };
                        // the inner list's reason is its own, not this
                        // list's: this list shows a list that is fixed
                        rule =
                            inner.takes === "none"
                                ? inner.reason === "fixed"
                                    ? { takes: "none", reason: "contentFixed" }
                                    : inner
                                : {
                                      ...inner,
                                      maxNumber: Math.min(
                                          inner.maxNumber,
                                          maxNumber,
                                      ),
                                  };
                    }
                } else if (
                    dependencyValues.entriesOwn &&
                    dependencyValues.wholeContentReference === null
                ) {
                    rule = { takes: "any", maxNumber };
                } else if (
                    someEntryRefusesWrite({
                        entryFixed: dependencyValues.entryFixed,
                        entryFixLocation: dependencyValues.entryFixLocation,
                    })
                ) {
                    rule = { takes: "none", reason: "entryFixed" };
                } else {
                    rule = {
                        takes: "same",
                        count: dependencyValues.entryStructure.length,
                        maxNumber,
                    };
                }
                return { setValue: { wholeListWriteRule: rule } };
            },
        };

        // What a piece of text is parsed with; a `<mathList>` gives its
        // `splitSymbols`, `functionSymbols` and `parseScientificNotation`.
        stateVariableDefinitions.textPieceParseSettings = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { textPieceParseSettings: {} } }),
        };

        // Each piece of the list's text, as written.
        stateVariableDefinitions.textPieces = {
            returnDependencies: () => ({
                stringChildren: {
                    dependencyType: "child",
                    childGroups: ["strings"],
                },
                listSplitting: {
                    dependencyType: "stateVariable",
                    variableName: "listSplitting",
                },
                copyListViaComposite: {
                    dependencyType: "stateVariable",
                    variableName: "copyListViaComposite",
                },
                extendListViaComposite: {
                    dependencyType: "stateVariable",
                    variableName: "extendListViaComposite",
                },
            }),
            definition({ dependencyValues }) {
                const textPieces = [];
                const splittingOf = stringSplittings(
                    dependencyValues,
                    dependencyValues.stringChildren,
                );
                for (const [
                    childInd,
                    text,
                ] of dependencyValues.stringChildren.entries()) {
                    textPieces.push(
                        ...(listClass.splitTextIntoPieces(
                            text,
                            splittingOf(childInd),
                        ) ?? []),
                    );
                }
                return { setValue: { textPieces } };
            },
        };

        // The value each piece of the list's text is parsed as.
        stateVariableDefinitions.textPieceValues = {
            returnDependencies: () => ({
                textPieces: {
                    dependencyType: "stateVariable",
                    variableName: "textPieces",
                },
                settings: {
                    dependencyType: "stateVariable",
                    variableName: "textPieceParseSettings",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    textPieceValues: dependencyValues.textPieces.map((piece) =>
                        listClass.parseTextPiece(
                            piece,
                            dependencyValues.settings,
                        ),
                    ),
                },
            }),
        };

        // Where a value written to each piece of text is kept: for a piece
        // of the list's own text, its index among those pieces, in
        // `textPieceWrites`; for a piece of text a composite among the
        // children gives (`<repeat>`, `<conditionalContent>`), a key in
        // `compositeTextPieceWrites` made of the innermost such composite,
        // the string's place among that composite's text, and the piece's
        // place in the string. A write so stays with its own text as other
        // text appears and disappears, and is saved and read back on load.
        stateVariableDefinitions.textPieceWriteKeys = {
            returnDependencies: () => ({
                stringChildren: {
                    dependencyType: "child",
                    childGroups: ["strings"],
                    reportCompositeChanges: true,
                },
                listSplitting: {
                    dependencyType: "stateVariable",
                    variableName: "listSplitting",
                },
                copyListViaComposite: {
                    dependencyType: "stateVariable",
                    variableName: "copyListViaComposite",
                },
                extendListViaComposite: {
                    dependencyType: "stateVariable",
                    variableName: "extendListViaComposite",
                },
            }),
            definition({ dependencyValues }) {
                const stringChildren = dependencyValues.stringChildren;
                const ranges = stringChildren.compositeReplacementRange ?? [];
                const textPieceWriteKeys = [];
                const splittingOf = stringSplittings(
                    dependencyValues,
                    stringChildren,
                );
                let ownPieceInd = 0;
                const numStringsOfComposite = {};
                for (const [childInd, text] of stringChildren.entries()) {
                    const stateId = innermostCompositeStateId(ranges, childInd);
                    let stringKey = null;
                    if (stateId !== undefined) {
                        const stringInd = numStringsOfComposite[stateId] ?? 0;
                        numStringsOfComposite[stateId] = stringInd + 1;
                        stringKey = `${stateId}:${stringInd}`;
                    }
                    const pieces =
                        listClass.splitTextIntoPieces(
                            text,
                            splittingOf(childInd),
                        ) ?? [];
                    for (const pieceInString of pieces.keys()) {
                        textPieceWriteKeys.push(
                            stringKey === null
                                ? ownPieceInd++
                                : `${stringKey}:${pieceInString}`,
                        );
                    }
                }
                return { setValue: { textPieceWriteKeys } };
            },
        };

        // A value written to a piece of the list's own text, which stands
        // for the piece's value from then on.
        stateVariableDefinitions.textPieceWrites = {
            isArray: true,
            entryPrefixes: ["textPieceWrite"],
            hasEssential: true,
            defaultValueByArrayKey: () => null,
            returnArraySizeDependencies: () => ({
                textPieceWriteKeys: {
                    dependencyType: "stateVariable",
                    variableName: "textPieceWriteKeys",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [
                    dependencyValues.textPieceWriteKeys.filter(
                        (key) => typeof key === "number",
                    ).length,
                ];
            },
            returnArrayDependenciesByKey: () => ({}),
            arrayDefinitionByKey({ arrayKeys }) {
                const useEssential = {};
                for (const arrayKey of arrayKeys) {
                    useEssential[arrayKey] = true;
                }
                return {
                    useEssentialOrDefaultValue: {
                        textPieceWrites: useEssential,
                    },
                };
            },
            inverseArrayDefinitionByKey: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "textPieceWrites",
                        value: desiredStateVariableValues.textPieceWrites,
                    },
                ],
            }),
        };

        // A value written to a piece of text a composite among the children
        // gives, by the piece's key (`textPieceWriteKeys`).
        stateVariableDefinitions.compositeTextPieceWrites = {
            hasEssential: true,
            defaultValue: {},
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { compositeTextPieceWrites: true },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "compositeTextPieceWrites",
                        value: desiredStateVariableValues.compositeTextPieceWrites,
                    },
                ],
            }),
        };

        // The value of each piece of text: what was written to it, or what
        // it is parsed as.
        stateVariableDefinitions.textPieceEntryValues = {
            returnDependencies: () => ({
                textPieceValues: {
                    dependencyType: "stateVariable",
                    variableName: "textPieceValues",
                },
                textPieceWriteKeys: {
                    dependencyType: "stateVariable",
                    variableName: "textPieceWriteKeys",
                },
                textPieceWrites: {
                    dependencyType: "stateVariable",
                    variableName: "textPieceWrites",
                },
                compositeTextPieceWrites: {
                    dependencyType: "stateVariable",
                    variableName: "compositeTextPieceWrites",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    textPieceEntryValues: dependencyValues.textPieceValues.map(
                        (value, pieceInd) => {
                            const writeKey =
                                dependencyValues.textPieceWriteKeys[pieceInd];
                            const write =
                                typeof writeKey === "number"
                                    ? dependencyValues.textPieceWrites[writeKey]
                                    : dependencyValues.compositeTextPieceWrites[
                                          writeKey
                                      ];
                            return write === null || write === undefined
                                ? value
                                : restoredValue(write, kind);
                        },
                    ),
                },
            }),
        };

        // Where each entry's value comes from, without its value: a piece
        // of text (`pieceInd`, with where a value written to it is kept,
        // `writeKey`), a child (`componentInd`, among the children that are
        // not text once a list among them is its entries; `childInd`, among
        // them as they are, with `entryInd`, the entry of a list among them),
        // or the array the list shadows (`shadowInd`). A child that is not a
        // list is one entry, whatever its value: a math is one value, even
        // one whose value is a list (`1, 2`), which is never merged into
        // several entries. A list among the children gives its count of
        // entries, read without its values, so that an entry is placed by
        // the counts of the children before it (NAMES-1.7). The one exception is
        // a list of coordinates whose only child holds a list (below): an
        // item of it (`component` of `nComponents`). A reference with
        // nothing to read (`referentInfo`
        // of `null`, as for `$r.x` of a `<repeat>`) gives a blank entry
        // (`missing`).
        stateVariableDefinitions.entryStructure = {
            returnDependencies() {
                // A list of coordinates, which a point's or vector's
                // coordinates written in brackets are made into, each
                // coordinate wrapped in a `<math>`, or a copy of an array of
                // them (`coordinateChildren`), whose only child holds a list
                // (`($a)` for `a` a list or a composite of two numbers) takes
                // the items of that list as the coordinates: the brackets
                // make a tuple of them, as `(7, 8)` is. Only then is the
                // child's value read, as there is no other entry to place.
                // Each of several coordinates is one, whatever its value,
                // except a coordinate that is one list and nothing else
                // (`$l`, `<sequence/>`; `listContent` of the `<math>`),
                // which is its items, counted without their values (NAMES-1.7):
                // `<point>($l, 7)</point>` is `(1, 2, 7)` for `l` of `1 2`
                // and `(7)` for `l` empty (LISTS-2.9).
                const component = this.svComponent;
                const coordinateChildren = Boolean(
                    component?.doenetAttributes?.coordinateChildren,
                );
                const spreadsOnlyChild =
                    coordinateChildren &&
                    (component.definingChildren ?? []).filter(
                        (child) =>
                            typeof child !== "string" || child.trim() !== "",
                    ).length === 1;
                return {
                    spreadsOnlyChild: {
                        dependencyType: "value",
                        value: spreadsOnlyChild,
                    },
                    children: {
                        dependencyType: "child",
                        childGroups,
                        variableNames: [
                            "referentInfo",
                            ...(coordinateChildren ? ["listContent"] : []),
                            ...(spreadsOnlyChild ? ["value"] : []),
                        ],
                        variablesOptional: true,
                        skipComponentIndices: true,
                    },
                    textPieceWriteKeys: {
                        dependencyType: "stateVariable",
                        variableName: "textPieceWriteKeys",
                    },
                    listSplitting: {
                        dependencyType: "stateVariable",
                        variableName: "listSplitting",
                    },
                    copyListViaComposite: {
                        dependencyType: "stateVariable",
                        variableName: "copyListViaComposite",
                    },
                    extendListViaComposite: {
                        dependencyType: "stateVariable",
                        variableName: "extendListViaComposite",
                    },
                    shadow: {
                        dependencyType: "stateVariable",
                        variableName: "listValuesShadow",
                    },
                    entriesOwn: {
                        dependencyType: "stateVariable",
                        variableName: "entriesOwn",
                    },
                    entriesWritten: {
                        dependencyType: "stateVariable",
                        variableName: "entriesWritten",
                    },
                    maxNumber: {
                        dependencyType: "stateVariable",
                        variableName: "maxNumber",
                    },
                    ...(listClass.textCanBeInvalid
                        ? {
                              isAttributeChildFor: {
                                  dependencyType: "doenetAttribute",
                                  attributeName: "isAttributeChildFor",
                              },
                              parent: {
                                  dependencyType: "parentIdentity",
                              },
                          }
                        : {}),
                };
            },
            definition({ dependencyValues }) {
                let entryStructure = [];
                // Text that is not a list of entries gives none, and is
                // reported as a child the list cannot take.
                let invalidText = false;

                const children = dependencyValues.children;
                // where each child comes from among the children as they
                // are, once a list among them is its entries
                const childSources = children.expandedChildSources;

                let pieceInd = 0;
                let componentInd = 0;
                // the lists with no items among coordinates (`listContent`)
                const emptyLists = [];
                const splittingOf = stringSplittings(
                    dependencyValues,
                    children,
                );
                for (const [recordInd, child] of children.entries()) {
                    if (typeof child === "string") {
                        const pieces = listClass.splitTextIntoPieces(
                            child,
                            splittingOf(recordInd),
                        );
                        if (pieces === null) {
                            invalidText = true;
                        }
                        for (const _piece of pieces ?? []) {
                            entryStructure.push({
                                pieceInd,
                                writeKey:
                                    dependencyValues.textPieceWriteKeys[
                                        pieceInd
                                    ],
                            });
                            pieceInd++;
                        }
                        continue;
                    }
                    const childSource = childSources?.[recordInd];
                    const source = {
                        componentInd,
                        childInd: childSource?.downstreamInd ?? componentInd,
                        ...(childSource?.entryIndex === undefined
                            ? {}
                            : { entryInd: childSource.entryIndex }),
                    };
                    // A reference with nothing to read (`$nothing`, a
                    // `_missing`) is a blank entry (VALUES-2.3, #2461), whose
                    // value is not read. In a list of points or vectors
                    // it is a missing point, drawn as a blank, not one at
                    // the origin (VALUES-1.2). A reference past the end of a
                    // list is one entry too, a blank one, as its value
                    // and `valueMissing` say (`entriesMissing`): whether
                    // it is past the end is not read here, as that reads
                    // how many entries the list has, which an index into
                    // this list (`$l[5]` among its children) would read
                    // from itself (NAMES-1.7).
                    if (
                        child.componentType === "_missing" ||
                        child.stateValues?.referentInfo === null
                    ) {
                        entryStructure.push({ ...source, missing: true });
                    } else {
                        const value = child.stateValues?.value;
                        const listContent = child.stateValues?.listContent;
                        if (listContent) {
                            emptyLists.push(...listContent.emptyLists);
                        }
                        const nComponents = listContent
                            ? listContent.numItems
                            : dependencyValues.spreadsOnlyChild &&
                                children.length === 1 &&
                                child.listEntryIndex === undefined &&
                                isMathList(value)
                              ? value.tree.length - 1
                              : 1;
                        if (nComponents !== 1) {
                            for (let i = 0; i < nComponents; i++) {
                                entryStructure.push({
                                    ...source,
                                    component: i,
                                    nComponents,
                                });
                            }
                        } else {
                            entryStructure.push(source);
                        }
                    }
                    componentInd++;
                }

                // decided again each time, so withdrawn once a list has items
                const conditionDiagnostics = [];
                if (emptyLists.length > 0 && entryStructure.length === 0) {
                    // Coordinates in brackets that are all lists with no
                    // items: the brackets hold nothing, which is a blank,
                    // as `<math>($l)</math>` is (LISTS-2.9). One blank coordinate,
                    // and an info at each list.
                    entryStructure.push({ componentInd: 0, missing: true });
                    for (const {
                        position,
                        sourceDoc,
                        reference,
                    } of emptyLists) {
                        conditionDiagnostics.push(
                            codedDiagnostic({
                                type: "info",
                                code: "doenet-i0064",
                                args: reference
                                    ? { hasReference: "yes", reference }
                                    : { hasReference: "no" },
                                ...(position ? { position, sourceDoc } : {}),
                            }),
                        );
                    }
                }

                if (children.length === 0 && dependencyValues.shadow !== null) {
                    entryStructure = dependencyValues.shadow.map(
                        (_, shadowInd) => ({ shadowInd }),
                    );
                }

                // the list written as a whole, when its entries are its own
                // (ACTIONS-1.4)
                if (
                    dependencyValues.entriesOwn &&
                    dependencyValues.entriesWritten !== null
                ) {
                    entryStructure = dependencyValues.entriesWritten.map(
                        (_, writtenInd) => ({ writtenInd }),
                    );
                }

                if (entryStructure.length > dependencyValues.maxNumber) {
                    entryStructure = entryStructure.slice(
                        0,
                        Math.max(0, dependencyValues.maxNumber),
                    );
                }

                const sendDiagnostics = [];
                if (invalidText) {
                    sendDiagnostics.push(
                        dependencyValues.isAttributeChildFor
                            ? codedDiagnostic({
                                  type: "warning",
                                  code: "doenet-w0106",
                                  args: {
                                      attribute:
                                          dependencyValues.isAttributeChildFor,
                                      componentType:
                                          dependencyValues.parent
                                              ?.componentType,
                                  },
                              })
                            : codedDiagnostic({
                                  type: "warning",
                                  code: "doenet-w0107",
                                  args: {
                                      componentType: listClass.componentType,
                                      children: "string",
                                  },
                              }),
                    );
                }
                return {
                    setValue: { entryStructure },
                    checkForActualChange: { entryStructure: true },
                    sendDiagnostics,
                    conditionDiagnostics,
                };
            },
        };

        // The number of entries is that of `entryStructure`, so it does not
        // depend on their values.
        stateVariableDefinitions.computedNumEntries = {
            ...stateVariableDefinitions.computedNumEntries,
            returnDependencies: () => ({
                entryStructure: {
                    dependencyType: "stateVariable",
                    variableName: "entryStructure",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    computedNumEntries: dependencyValues.entryStructure.length,
                },
            }),
        };

        // Each entry reads where its value comes from, and a value written
        // to it goes there.
        stateVariableDefinitions[arrayName] = {
            ...stateVariableDefinitions[arrayName],
            stateVariablesDeterminingDependencies: ["entryStructure"],
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                // Whether the entries are fixed is read when one is written,
                // so reading them does not depend on it.
                const globalDependencies = {
                    entryStructure: {
                        dependencyType: "stateVariable",
                        variableName: "entryStructure",
                    },
                };
                if (
                    stateValues.entryStructure.some(
                        (source) => source.shadowInd !== undefined,
                    )
                ) {
                    globalDependencies.shadow = {
                        dependencyType: "stateVariable",
                        variableName: "listValuesShadow",
                    };
                }
                if (
                    stateValues.entryStructure.some(
                        (source) => source.writtenInd !== undefined,
                    )
                ) {
                    globalDependencies.written = {
                        dependencyType: "stateVariable",
                        variableName: "entriesWritten",
                    };
                }
                if (
                    stateValues.entryStructure.some(
                        (source) => typeof source.writeKey === "string",
                    )
                ) {
                    globalDependencies.compositeTextPieceWrites = {
                        dependencyType: "stateVariable",
                        variableName: "compositeTextPieceWrites",
                    };
                }
                const dependenciesByKey = {};
                for (const arrayKey of arrayKeys) {
                    const source = stateValues.entryStructure[arrayKey];
                    if (source?.pieceInd !== undefined) {
                        dependenciesByKey[arrayKey] = {
                            piece: {
                                dependencyType: "stateVariable",
                                variableName: "textPieceValues",
                            },
                        };
                        if (typeof source.writeKey === "number") {
                            dependenciesByKey[arrayKey].write = {
                                dependencyType: "stateVariable",
                                variableName: `textPieceWrite${source.writeKey + 1}`,
                            };
                        }
                    } else if (
                        source?.componentInd !== undefined &&
                        !source.missing
                    ) {
                        dependenciesByKey[arrayKey] = {
                            child: {
                                dependencyType: "child",
                                childGroups: componentGroups,
                                variableNames: ["value"],
                                // an item of a coordinate that is one list
                                // (`listContent`) is that list's entry
                                ...(source.component === undefined
                                    ? {}
                                    : {
                                          variableNames: ["value", "listItems"],
                                          variablesOptional: true,
                                      }),
                                ...entryChildIndices(source),
                            },
                        };
                    }
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
            }) {
                const entries = {};
                const unchangedChecks = {};
                for (const arrayKey of arrayKeys) {
                    const source =
                        globalDependencyValues.entryStructure[arrayKey];
                    const sourceValue = entrySourceValue({
                        source,
                        dependencyValues: dependencyValuesByKey[arrayKey],
                        shadow: globalDependencyValues.shadow,
                        written: globalDependencyValues.written,
                        compositeTextPieceWrites:
                            globalDependencyValues.compositeTextPieceWrites,
                        entryType,
                    });
                    entries[arrayKey] = source?.missing
                        ? undefined
                        : source?.component === undefined
                          ? sourceValue
                          : componentOfSource({
                                source,
                                sourceValue,
                                dependencyValues:
                                    dependencyValuesByKey[arrayKey],
                            });
                    entries[arrayKey] =
                        entries[arrayKey] === undefined
                            ? blankValue(kind)
                            : entryValueOfType(entries[arrayKey], entryType);
                    unchangedChecks[arrayKey] = true;
                }
                return {
                    setValue: { [arrayName]: entries },
                    checkForActualChange: { [arrayName]: unchangedChecks },
                };
            },
            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                stateValues,
                workspace,
            }) {
                if (await stateValues.entriesFixed) {
                    return { success: false };
                }
                const entryStructure = globalDependencyValues.entryStructure;
                const desired = desiredStateVariableValues[arrayName];

                const instructions = [];
                let wroteShadow = false;
                let wroteCompositeText = false;
                // The entries of one write can arrive one by one, so what
                // was written to a source holding several of them is kept
                // in the workspace until the write is done.
                if (!workspace.itemsOfSources) {
                    workspace.itemsOfSources = {};
                }

                // The first entry's write lands last: the core keeps the
                // write that lands last, so when two entries reach one value
                // (`<mathList>$x $x</mathList>`), the first wins (D65
                // decision 2), as for a `<math>` or a point.
                for (const arrayKey of arrayKeysInFirstWriteOrder(desired)) {
                    const source = entryStructure[arrayKey];
                    if (!source) {
                        continue;
                    }
                    let value = entryValueOfType(desired[arrayKey], entryType);

                    if (source.component !== undefined) {
                        // An item of a math whose value is a list: the
                        // child or piece of text is written the whole list.
                        const sourceKey =
                            source.pieceInd === undefined
                                ? `child${source.componentInd}`
                                : `piece${source.pieceInd}`;
                        let items = workspace.itemsOfSources[sourceKey];
                        if (!items) {
                            const current = entrySourceValue({
                                source,
                                dependencyValues:
                                    dependencyValuesByKey[arrayKey],
                                shadow: globalDependencyValues.shadow,
                                compositeTextPieceWrites:
                                    globalDependencyValues.compositeTextPieceWrites,
                                entryType,
                            });
                            const listItems =
                                dependencyValuesByKey[arrayKey]?.child?.[0]
                                    ?.stateValues.listItems;
                            items = workspace.itemsOfSources[sourceKey] =
                                listItems?.length === source.nComponents
                                    ? [...listItems]
                                    : current.tree
                                          .slice(1)
                                          .map((tree) => me.fromAst(tree));
                        }
                        items[source.component] =
                            convertValueToMathExpression(value);
                        value = me.fromAst([
                            "list",
                            ...items.map((x) => x.tree),
                        ]);
                    }

                    if (typeof source.writeKey === "string") {
                        if (!workspace.compositeTextPieceWrites) {
                            workspace.compositeTextPieceWrites = {
                                ...globalDependencyValues.compositeTextPieceWrites,
                            };
                        }
                        workspace.compositeTextPieceWrites[source.writeKey] =
                            value;
                        wroteCompositeText = true;
                    } else if (source.pieceInd !== undefined) {
                        instructions.push({
                            setDependency: dependencyNamesByKey[arrayKey].write,
                            desiredValue: value,
                        });
                    } else if (source.writtenInd !== undefined) {
                        if (!workspace.wholeListEntries) {
                            workspace.wholeListEntries = [
                                ...globalDependencyValues.written,
                            ];
                        }
                        workspace.wholeListEntries[source.writtenInd] = value;
                    } else if (source.shadowInd !== undefined) {
                        if (!workspace.shadowWrites) {
                            workspace.shadowWrites = [
                                ...globalDependencyValues.shadow,
                            ];
                        }
                        workspace.shadowWrites[source.shadowInd] = value;
                        wroteShadow = true;
                    } else {
                        const child =
                            dependencyValuesByKey[arrayKey].child?.[0];
                        if (!child) {
                            continue;
                        }
                        instructions.push({
                            setDependency: dependencyNamesByKey[arrayKey].child,
                            desiredValue: valueForChild(value, child),
                            childIndex: 0,
                            variableIndex: 0,
                        });
                    }
                }

                if (workspace.wholeListEntries) {
                    instructions.push({
                        setDependency: "written",
                        desiredValue: workspace.wholeListEntries,
                    });
                }
                if (wroteShadow) {
                    instructions.push({
                        setDependency: "shadow",
                        desiredValue: workspace.shadowWrites,
                    });
                }
                if (wroteCompositeText) {
                    instructions.push({
                        setDependency: "compositeTextPieceWrites",
                        desiredValue: workspace.compositeTextPieceWrites,
                    });
                }

                return { success: true, instructions };
            },
        };

        // Whether each entry is missing (VALUES-2.3, #2461): a reference among the
        // children with nothing to read (`entryStructure`), and a child whose
        // `valueMissing` says so: a reference past the end of a list, or a
        // child that is itself missing (`<math extend="$nothing"/>`,
        // `<number>$nothing</number>`). Such an
        // entry holds the blank value of its type, is shown as `＿`, and a
        // reference to it is missing.
        // An array, read entry by entry, so that a reference to one entry
        // (`$l[1]` inside `l`'s second child) reads only that entry's child.
        stateVariableDefinitions.entriesMissing = entriesMissingDefinition({
            stateVariablesDeterminingDependencies: ["entryStructure"],
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                const globalDependencies = {
                    entryStructure: {
                        dependencyType: "stateVariable",
                        variableName: "entryStructure",
                    },
                    // A list made of a property of every entry of a list
                    // (`$pl.y`) has a blank entry where that list does
                    // (`doenetAttributes.entriesMissingFromSource`, set in
                    // `ComponentBuilder`, VALUES-2.3, #2525).
                    entriesMissingFromSource: {
                        dependencyType: "doenetAttribute",
                        attributeName: "entriesMissingFromSource",
                    },
                    // A list that is itself missing, as the `matrixSize` of a
                    // blank entry (`$ml[2].matrixSize`) is, has only blank
                    // entries (VALUES-2.3, #2460).
                    listMissing: {
                        dependencyType: "stateVariable",
                        variableName: "valueMissing",
                        variablesOptional: true,
                    },
                    sourceEntriesMissing: {
                        dependencyType: "shadowSource",
                        variableNames: ["entriesMissing"],
                        // the list it shadows a property of
                        givePropVariableValue: true,
                    },
                };
                const dependenciesByKey = {};
                for (const arrayKey of arrayKeys) {
                    const source = stateValues.entryStructure[arrayKey];
                    if (source?.componentInd !== undefined && !source.missing) {
                        dependenciesByKey[arrayKey] = {
                            child: {
                                dependencyType: "child",
                                childGroups: componentGroups,
                                variableNames: [
                                    "valueMissing",
                                    "contentMissing",
                                ],
                                variablesOptional: true,
                                ...entryChildIndices(source),
                            },
                        };
                    }
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
            }) {
                const entriesMissing = {};
                const sourceEntriesMissing =
                    globalDependencyValues.entriesMissingFromSource
                        ? globalDependencyValues.sourceEntriesMissing
                              ?.stateValues?.entriesMissing
                        : undefined;
                for (const arrayKey of arrayKeys) {
                    const source =
                        globalDependencyValues.entryStructure[arrayKey];
                    entriesMissing[arrayKey] =
                        Boolean(globalDependencyValues.listMissing) ||
                        Boolean(sourceEntriesMissing?.[arrayKey]) ||
                        Boolean(source?.missing) ||
                        Boolean(
                            dependencyValuesByKey[arrayKey]?.child?.[0]
                                ?.stateValues.valueMissing,
                        ) ||
                        // a `<math>` whose content is only missing children,
                        // which holds the blank rather than being missing
                        // (`<mathList><math>$l[$i]</math> 3</mathList>`, VALUES-2.3,
                        // #2525)
                        Boolean(
                            dependencyValuesByKey[arrayKey]?.child?.[0]
                                ?.stateValues.contentMissing,
                        );
                }
                return { setValue: { entriesMissing } };
            },
        });

        addEntryOwnDisplayArrays({
            stateVariableDefinitions,
            arrayName,
            displayNames,
        });

        // For each component among the children, whether a `copy=` or
        // `extend=` of the list made it, as what the list references
        // (`childrenFromReference`).
        stateVariableDefinitions.childrenFromListReference = {
            returnDependencies: () => ({
                children: {
                    dependencyType: "child",
                    childGroups: componentGroups,
                },
                copyListViaComposite: {
                    dependencyType: "stateVariable",
                    variableName: "copyListViaComposite",
                },
                extendListViaComposite: {
                    dependencyType: "stateVariable",
                    variableName: "extendListViaComposite",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    childrenFromListReference:
                        childrenFromReference(dependencyValues),
                },
            }),
        };

        // The display settings of each entry, or `null` for the list's. An
        // array, read entry by entry, so that a reference to one entry
        // (`$l[1]` inside `l`'s second child) reads only that entry's child
        // (NAMES-1.7), not every child, whose settings may come from it.
        stateVariableDefinitions.entryDisplaySettings = {
            // A reference to the whole list reads them from the list.
            shadowVariable: true,
            isArray: true,
            entryPrefixes: ["entryDisplaySetting"],
            stateVariablesDeterminingDependencies: ["entryStructure"],
            returnArraySizeDependencies: () => ({
                numEntries: {
                    dependencyType: "stateVariable",
                    variableName: "numEntries",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numEntries];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                const globalDependencies = {
                    entryStructure: {
                        dependencyType: "stateVariable",
                        variableName: "entryStructure",
                    },
                    childrenFromListReference: {
                        dependencyType: "stateVariable",
                        variableName: "childrenFromListReference",
                    },
                    ...Object.fromEntries(
                        displayNames.map((name) => [
                            name,
                            {
                                dependencyType: "stateVariable",
                                variableName: name,
                            },
                        ]),
                    ),

                    // An `extend` or `copy` of a list takes the settings of
                    // the list it names (`AttributeComponentDependency`),
                    // which, as that list's own, yield to an entry's own; only
                    // those written on it win over the entries'.
                    ...(this.svComponent?.doenetAttributes?.extendsList !==
                        undefined ||
                    this.svComponent?.doenetAttributes?.copyListViaComposite !==
                        undefined
                        ? Object.fromEntries(
                              displayNames.map((name) => [
                                  `written_${name}`,
                                  {
                                      dependencyType: "attributeComponent",
                                      attributeName: name,
                                      dontRecurseToShadows: true,
                                  },
                              ]),
                          )
                        : {}),
                };
                const dependenciesByKey = {};
                for (const arrayKey of arrayKeys) {
                    const source = stateValues.entryStructure[arrayKey];
                    if (source?.componentInd !== undefined) {
                        dependenciesByKey[arrayKey] = {
                            child: {
                                dependencyType: "child",
                                childGroups: componentGroups,
                                variableNames: [
                                    ...displayNames,
                                    "displaySettings",
                                    "referentInfo",
                                    "entryOfReference",
                                ],
                                variablesOptional: true,
                                ...entryChildIndices(source),
                            },
                        };
                    }
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                globalUsedDefault,
                dependencyValuesByKey,
                usedDefaultByKey,
                arrayKeys,
            }) {
                const listSettings = {};
                const listSetsDisplay = {};
                for (const name of displayNames) {
                    listSettings[name] = globalDependencyValues[name];
                    listSetsDisplay[name] =
                        !globalUsedDefault[name] &&
                        (!(`written_${name}` in globalDependencyValues) ||
                            globalDependencyValues[`written_${name}`] !== null);
                }
                // The children a `copy=` or `extend=` of the list makes
                // (`<mathList copy="$P.xs" displayDigits="3" />`) are what
                // the list references, so its own settings win over theirs.
                const entryDisplaySettings = {};
                for (const arrayKey of arrayKeys) {
                    const source =
                        globalDependencyValues.entryStructure[arrayKey];
                    const child = dependencyValuesByKey[arrayKey]?.child?.[0];
                    entryDisplaySettings[arrayKey] =
                        source?.componentInd === undefined || !child
                            ? null
                            : childDisplaySettings({
                                  child,
                                  fromReference:
                                      globalDependencyValues
                                          .childrenFromListReference[
                                          source.componentInd
                                      ],
                                  childUsedDefault:
                                      usedDefaultByKey[arrayKey]?.child?.[0],
                                  displayNames,
                                  listSettings,
                                  listSetsDisplay,
                              });
                }
                return { setValue: { entryDisplaySettings } };
            },
        };

        stateVariableDefinitions.entriesInUnorderedList = {
            returnDependencies: () => ({
                unordered: {
                    dependencyType: "stateVariable",
                    variableName: "unordered",
                },
            }),
            definition: ({ dependencyValues, usedDefault }) => ({
                setValue: {
                    entriesInUnorderedList:
                        !usedDefault.unordered &&
                        Boolean(dependencyValues.unordered),
                },
            }),
        };

        // An entry can be written unless the list is fixed.
        stateVariableDefinitions.entriesCanBeModified = {
            returnDependencies: () => ({
                entriesFixed: {
                    dependencyType: "stateVariable",
                    variableName: "entriesFixed",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    entriesCanBeModified: !dependencyValues.entriesFixed,
                },
            }),
        };

        Object.assign(
            stateVariableDefinitions,
            returnEntryPresentationDefinitions(listClass),
        );
        // An entry read by itself (`<number extend="$c[1]"/>`, `$c[1]` in a
        // `<sort>` that stays a composite) takes the entry's `hide`, and in a
        // list shown as its sources its style and `renderMode`, as the copy
        // of the entry's source did; `$c[1]` drawn, or in a `<group>`, takes
        // all but `renderMode`.
        const shadowingInstructions =
            stateVariableDefinitions[arrayName].shadowingInstructions;
        stateVariableDefinitions[arrayName].shadowingInstructions = {
            ...shadowingInstructions,
            addAttributeComponentsShadowingStateVariables: {
                ...shadowingInstructions.addAttributeComponentsShadowingStateVariables,
                ...listClass.listEntryCopiedAttributes,
            },
        };

        if (listClass.listEntriesHaveSources) {
            Object.assign(
                stateVariableDefinitions,
                returnEntryGraphDefinitions(listClass),
            );
        }

        // Read entry by entry, so that a reference to one entry (`$l[1]`
        // among `l`'s children) reads only that entry's child (NAMES-1.7): each
        // entry's display settings, presentation and, for a list recording
        // its entries' sources, whether the source is fixed, all from one
        // read of the child (`entrySourceStates`).
        if (listClass.listEntrySettingsPerEntry) {
            Object.assign(
                stateVariableDefinitions,
                entrySourceStateDefinitions({
                    listClass,
                    displayNames,
                    stateVariableDefinitions,
                }),
            );
        }

        // The number of values, by the names authors have used for it.
        stateVariableDefinitions.numComponents = {
            description: "The number of items in the list.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                numEntries: {
                    dependencyType: "stateVariable",
                    variableName: "numEntries",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: { numComponents: dependencyValues.numEntries },
            }),
        };

        stateVariableDefinitions.numValues = {
            isAlias: true,
            targetVariableName: "numComponents",
            description: "The number of values in the list.",
        };

        stateVariableDefinitions.values = {
            isAlias: true,
            targetVariableName: arrayName,
        };

        return stateVariableDefinitions;
    }

    /**
     * A drag of entry `listEntryIndex` to `(x, y, z)`, which moves the anchor
     * of the component the entry is placed as (`entryGraphSources`), unless
     * the entry is fixed, its location is fixed or it cannot be dragged.
     */
    async moveEntry({ x, y, z, listEntryIndex, ...args }) {
        if (!(await this.entryCanBeMoved(listEntryIndex))) {
            return;
        }
        const components = ["vector"];
        if (x !== undefined) {
            components[1] = x;
        }
        if (y !== undefined) {
            components[2] = y;
        }
        if (z !== undefined) {
            components[3] = z;
        }
        return await this.writeEntryFromAction({
            ...args,
            listEntryIndex,
            values: { entryAnchor: me.fromAst(components) },
            result: { x, y, z },
        });
    }

    /**
     * A click or focus on entry `listEntryIndex`, unless the entry is fixed:
     * the actions chained to the component it is placed as
     * (`entryGraphSources`), as a click on that component fires them, then
     * those chained to the entry (`$ml[2]`) and to the list (`$ml`;
     * `triggerChainedActions`).
     */
    async entryTriggered({ triggeringAction, args }) {
        const {
            listEntryIndex,
            actionId,
            gestureId,
            sourceInformation = {},
            skipRendererUpdate = false,
        } = args;
        if (
            !Number.isInteger(listEntryIndex) ||
            (await this.stateValues.entryFixed)[listEntryIndex] !== false
        ) {
            return;
        }
        const source = (await this.stateValues.entryGraphSources)[
            listEntryIndex
        ];
        if (typeof source === "number") {
            await this.coreFunctions.triggerChainedActions({
                triggeringAction,
                componentIdx: source,
                actionId,
                gestureId,
                sourceInformation,
                skipRendererUpdate: true,
            });
        }
        await this.coreFunctions.triggerChainedActions({
            triggeringAction,
            componentIdx: this.componentIdx,
            listEntryIndex,
            actionId,
            gestureId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    /** Whether entry `listEntryIndex` takes a drag (`moveEntry`). */
    async entryCanBeMoved(listEntryIndex) {
        if (!Number.isInteger(listEntryIndex)) {
            return false;
        }
        const source = (await this.stateValues.entryGraphSources)[
            listEntryIndex
        ];
        return (
            typeof source === "number" &&
            (await this.stateValues.entryFixed)[listEntryIndex] === false &&
            (await this.stateValues.entryFixLocation)[listEntryIndex] ===
                false &&
            (await this.stateValues.entryDraggable)[listEntryIndex] === true
        );
    }

    /**
     * Write `values` (by state variable) to entry `listEntryIndex`, as a drag
     * of its renderer, recording the interaction as `result`.
     */
    async writeEntryFromAction({
        listEntryIndex,
        values,
        result,
        transient,
        skippable,
        actionId,
        sourceDetails,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        const updateInstructions = Object.entries(values).map(
            ([stateVariable, value]) => ({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable,
                value: { [listEntryIndex]: value },
                sourceDetails,
            }),
        );
        if (transient) {
            return await this.coreFunctions.performUpdate({
                updateInstructions,
                transient,
                skippable,
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
        return await this.coreFunctions.performUpdate({
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                context: { listEntryIndex },
                result,
            },
        });
    }
}

/**
 * Whether a component of `componentType`, the one thing a list's whole
 * content gives, is a list a write as a whole can be passed to: a list
 * (`listEntryComponentType`) or a composite (a `<sequence>`, a `<collect>`),
 * not a group or one-shown-thing, which stands for what it shows (ACTIONS-1.4)
 * and is passed through (`wholeContentShown`).
 */
function isOneList(componentType, componentInfoObjects) {
    if (ONE_SHOWN_WRAPPERS.includes(componentType)) {
        return false;
    }
    return (
        componentInfoObjects.isCompositeComponent({
            componentType,
            includeNonStandard: false,
        }) ||
        componentInfoObjects.allComponentClasses[componentType]
            ?.listEntryComponentType !== undefined
    );
}

/**
 * The dependency by which a list made by an `extend` of a list through a
 * path not resolved when the extend was planned (`extendListViaComposite`
 * with no `extendsList`) reads `attributeName` (`fixed` or `fixLocation`) of
 * the list its `_copy` names (`extendListSourceIdx`); `undefined`, for the
 * usual sources (`utils/contextAttribute.js`), for any other list.
 */
function extendedListContextDependency(attributeName) {
    return (component, stateValues) => {
        if (
            component?.shadows ||
            component?.doenetAttributes?.extendsList !== undefined ||
            component?.doenetAttributes?.extendListViaComposite === undefined
        ) {
            return undefined;
        }
        const listIdx = stateValues.extendListSourceIdx;
        return typeof listIdx === "number"
            ? {
                  dependencyType: "stateVariable",
                  componentIdx: listIdx,
                  variableName: attributeName,
                  variablesOptional: true,
              }
            : null;
    };
}

/**
 * The arrays of a list whose entries are placed as their sources
 * (`listEntriesAnchoredBySources`) holding, for each entry, the entry
 * variable they are named by.
 */
const ENTRY_GRAPH_ARRAYS = Object.freeze({
    anchor: "entryAnchor",
    positionFromAnchor: "entryPositionFromAnchor",
    draggable: "entryDraggable",
    layer: "entryLayer",
    fixed: "entryFixed",
    fixLocation: "entryFixLocation",
});

/**
 * Those of `ENTRY_GRAPH_ARRAYS` that a list whose entries are not placed in
 * a graph (a `<booleanList>`) holds too: whether each entry's source is
 * fixed, and fixed in place (#2526).
 */
const ENTRY_CONTEXT_ARRAYS = Object.freeze({
    fixed: "entryFixed",
    fixLocation: "entryFixLocation",
});

/**
 * The variables of the component an entry is placed as that place it, each
 * with the value an entry placed as no component has, and whether the list's
 * own value of the variable also applies to every entry (`fixed`,
 * `fixLocation`).
 */
const ENTRY_GRAPH_SOURCE_VARIABLES = Object.freeze({
    positionFromAnchor: { none: "center" },
    draggable: { none: false },
    layer: { none: 0 },
    fixed: { none: false, orList: "entriesFixed" },
    fixLocation: { none: false, orList: "fixLocation" },
});

/**
 * The component whose anchor places the entry of `source`, a child of a
 * list or a component a list reads an entry from: for an entry of a list,
 * the component that list places the entry as (or `null`); for a value
 * reference, its referent when it references the referent's own value (`$m`,
 * `$m.value`) or the whole referent through its adapter (`$P`, which reads
 * `P.coords`), and none when it references another value (`$m.x`, `$l[2]`);
 * otherwise the component itself. `stateValues` holds `listEntryGraphSource` and
 * `referentInfo`, when the source has them.
 */
export function graphSourceOf(source) {
    if (!source) {
        return null;
    }
    if (source.listEntryIndex !== undefined) {
        return source.stateValues?.listEntryGraphSource ?? null;
    }
    const referentInfo = source.stateValues?.referentInfo;
    if (referentInfo !== undefined) {
        return (referentInfo?.referencedPrimaryValue ||
            referentInfo?.referencedWholeComponent) &&
            referentInfo.listEntryPosition === undefined
            ? referentInfo.componentIdx
            : null;
    }
    return source.componentIdx;
}

/**
 * The definitions of a list that records its entries' sources
 * (`listEntriesHaveSources`): the component each entry is placed as
 * (`entryGraphSources`), and from it an array of a value per entry for each
 * variable that places an entry in a graph (`ENTRY_GRAPH_ARRAYS`), or, for a
 * list whose entries are not placed in a graph (a `<booleanList>`), for
 * `fixed` and `fixLocation` only (`ENTRY_CONTEXT_ARRAYS`). An entry
 * placed as no component (one from text) is at the origin and cannot be
 * dragged. A value written to an entry's anchor (a drag, `moveEntry`) goes
 * to that component's anchor.
 */
function returnEntryGraphDefinitions(listClass) {
    const componentGroups = listClass.listChildGroups.map((x) => x.group);
    const definitions = {};
    // A list whose entries are not placed in a graph (a `<booleanList>`)
    // reads only whether each entry's source is fixed (#2526).
    const anchored = listClass.listEntriesAnchoredBySources;
    const sourceVariables = anchored
        ? ENTRY_GRAPH_SOURCE_VARIABLES
        : Object.fromEntries(
              Object.entries(ENTRY_GRAPH_SOURCE_VARIABLES).filter(
                  ([name]) => name in ENTRY_CONTEXT_ARRAYS,
              ),
          );

    // The component each entry comes from among the children, which, for a
    // child an adapter made (a `<number>` in a `<mathList>`), is that adapter.
    definitions.entryChildGraphSources = {
        returnDependencies: () => ({
            entryStructure: {
                dependencyType: "stateVariable",
                variableName: "entryStructure",
            },
            children: {
                dependencyType: "child",
                childGroups: componentGroups,
                variableNames: ["listEntryGraphSource", "referentInfo"],
                variablesOptional: true,
            },
        }),
        definition: ({ dependencyValues }) => ({
            setValue: {
                entryChildGraphSources: dependencyValues.entryStructure.map(
                    (source) =>
                        source.componentInd === undefined
                            ? null
                            : graphSourceOf(
                                  dependencyValues.children[
                                      source.componentInd
                                  ],
                              ),
                ),
            },
            checkForActualChange: { entryChildGraphSources: true },
        }),
    };

    // The value reference each entry comes from among the children, for an
    // entry placed as no component (`entryChildGraphSources`): a reference
    // to one entry of a list (`$ml[1]`) or to a value other than its
    // referent's own (`$P.x`). Such an entry is not placed as the referent,
    // but is fixed, and fixed in place, as the reference is: as its source is
    // (INHERITANCE-1.6, #2538), the entry's source for a reference to an entry
    // (`listEntrySource`).
    definitions.entryChildContextSources = {
        // A reference to the whole list reads the list's, as it reads
        // `entryGraphSources`.
        shadowVariable: true,
        returnDependencies: () => ({
            entryStructure: {
                dependencyType: "stateVariable",
                variableName: "entryStructure",
            },
            children: {
                dependencyType: "child",
                childGroups: componentGroups,
                variableNames: ["listEntryGraphSource", "referentInfo"],
                variablesOptional: true,
            },
        }),
        definition: ({ dependencyValues }) => ({
            setValue: {
                entryChildContextSources: dependencyValues.entryStructure.map(
                    (source) => {
                        const child =
                            source.componentInd === undefined
                                ? undefined
                                : dependencyValues.children[
                                      source.componentInd
                                  ];
                        if (!child || graphSourceOf(child) !== null) {
                            return null;
                        }
                        if (child.listEntryIndex !== undefined) {
                            // an entry of a list among the children
                            // (`$l2` of a list whose entries are such
                            // references), as that list holds it
                            return {
                                listIdx: child.componentIdx,
                                index: child.listEntryIndex,
                            };
                        }
                        return child.stateValues?.referentInfo
                            ? child.componentIdx
                            : null;
                    },
                ),
            },
            checkForActualChange: { entryChildContextSources: true },
        }),
    };

    // Each entry is placed as the component it comes from, the one the
    // author wrote, which an adapter was made from.
    definitions.entryGraphSources = {
        // A reference to the whole list reads the list's.
        shadowVariable: true,
        stateVariablesDeterminingDependencies: ["entryChildGraphSources"],
        returnDependencies({ stateValues }) {
            const dependencies = {
                entryChildGraphSources: {
                    dependencyType: "stateVariable",
                    variableName: "entryChildGraphSources",
                },
            };
            for (const sourceIdx of new Set(
                stateValues.entryChildGraphSources,
            )) {
                if (typeof sourceIdx === "number") {
                    dependencies[`adaptedFrom${sourceIdx}`] = {
                        dependencyType: "adapterSource",
                        componentIdx: sourceIdx,
                    };
                }
            }
            return dependencies;
        },
        definition: ({ dependencyValues }) => ({
            setValue: {
                entryGraphSources: dependencyValues.entryChildGraphSources.map(
                    (sourceIdx) =>
                        typeof sourceIdx === "number"
                            ? (dependencyValues[`adaptedFrom${sourceIdx}`]
                                  ?.componentIdx ?? sourceIdx)
                            : null,
                ),
            },
            checkForActualChange: { entryGraphSources: true },
        }),
    };

    // The variables of each entry's component that place it, by entry. An
    // entry placed as no component that comes from a value reference
    // (`entryChildContextSources`) takes the reference's `fixed` and
    // `fixLocation` only.
    const contextVariables = Object.keys(ENTRY_CONTEXT_ARRAYS);
    definitions.entryGraphValues = {
        stateVariablesDeterminingDependencies: [
            "entryGraphSources",
            "entryChildContextSources",
        ],
        returnDependencies({ stateValues }) {
            const dependencies = {
                entryGraphSources: {
                    dependencyType: "stateVariable",
                    variableName: "entryGraphSources",
                },
                entryChildContextSources: {
                    dependencyType: "stateVariable",
                    variableName: "entryChildContextSources",
                },
            };
            for (const sourceIdx of new Set(stateValues.entryGraphSources)) {
                if (typeof sourceIdx === "number") {
                    dependencies[`source${sourceIdx}`] = {
                        dependencyType: "multipleStateVariables",
                        componentIdx: sourceIdx,
                        variableNames: Object.keys(sourceVariables),
                        variablesOptional: true,
                    };
                }
            }
            for (const contextSource of stateValues.entryChildContextSources) {
                if (typeof contextSource === "number") {
                    dependencies[`reference${contextSource}`] = {
                        dependencyType: "multipleStateVariables",
                        componentIdx: contextSource,
                        variableNames: contextVariables,
                        variablesOptional: true,
                    };
                } else if (contextSource) {
                    dependencies[`list${contextSource.listIdx}`] = {
                        dependencyType: "multipleStateVariables",
                        componentIdx: contextSource.listIdx,
                        variableNames: Object.values(ENTRY_CONTEXT_ARRAYS),
                        variablesOptional: true,
                    };
                }
            }
            return dependencies;
        },
        definition: ({ dependencyValues }) => ({
            setValue: {
                entryGraphValues: dependencyValues.entryGraphSources.map(
                    (sourceIdx, ind) => {
                        if (typeof sourceIdx === "number") {
                            return (
                                dependencyValues[`source${sourceIdx}`]
                                    ?.stateValues ?? {}
                            );
                        }
                        const contextSource =
                            dependencyValues.entryChildContextSources?.[ind];
                        if (typeof contextSource === "number") {
                            return (
                                dependencyValues[`reference${contextSource}`]
                                    ?.stateValues ?? {}
                            );
                        }
                        if (contextSource) {
                            const listValues =
                                dependencyValues[`list${contextSource.listIdx}`]
                                    ?.stateValues ?? {};
                            return Object.fromEntries(
                                Object.entries(ENTRY_CONTEXT_ARRAYS).map(
                                    ([name, arrayName]) => [
                                        name,
                                        listValues[arrayName]?.[
                                            contextSource.index
                                        ],
                                    ],
                                ),
                            );
                        }
                        return null;
                    },
                ),
            },
        }),
    };

    for (const [name, { none, orList }] of Object.entries(sourceVariables)) {
        const arrayName = ENTRY_GRAPH_ARRAYS[name];
        if (
            name in ENTRY_CONTEXT_ARRAYS &&
            listClass.listEntrySettingsPerEntry
        ) {
            // read entry by entry (`entrySourceStateDefinitions`)
            continue;
        }
        definitions[arrayName] = {
            forRenderer: true,
            returnDependencies: () => ({
                entryGraphValues: {
                    dependencyType: "stateVariable",
                    variableName: "entryGraphValues",
                },
                ...(orList
                    ? {
                          listValue: {
                              dependencyType: "stateVariable",
                              variableName: orList,
                          },
                      }
                    : {}),
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    [arrayName]: dependencyValues.entryGraphValues.map(
                        (values) => {
                            const value = values?.[name] ?? none;
                            return orList
                                ? Boolean(dependencyValues.listValue || value)
                                : value;
                        },
                    ),
                },
            }),
        };
    }

    if (!anchored) {
        return definitions;
    }

    // The anchor of each entry's component, read and written there.
    definitions.entryAnchor = {
        forRenderer: true,
        isLocation: true,
        stateVariablesDeterminingDependencies: ["entryGraphSources"],
        returnDependencies({ stateValues }) {
            const dependencies = {
                entryGraphSources: {
                    dependencyType: "stateVariable",
                    variableName: "entryGraphSources",
                },
            };
            for (const sourceIdx of new Set(stateValues.entryGraphSources)) {
                if (typeof sourceIdx === "number") {
                    dependencies[`anchor${sourceIdx}`] = {
                        dependencyType: "stateVariable",
                        componentIdx: sourceIdx,
                        variableName: "anchor",
                        variablesOptional: true,
                    };
                }
            }
            return dependencies;
        },
        definition: ({ dependencyValues }) => ({
            setValue: {
                entryAnchor: dependencyValues.entryGraphSources.map(
                    (sourceIdx) =>
                        (typeof sourceIdx === "number"
                            ? dependencyValues[`anchor${sourceIdx}`]
                            : undefined) ?? me.fromAst(["vector", 0, 0]),
                ),
            },
        }),
        inverseDefinition({ desiredStateVariableValues, dependencyValues }) {
            const instructions = [];
            for (const [key, anchor] of Object.entries(
                desiredStateVariableValues.entryAnchor,
            )) {
                const sourceIdx = dependencyValues.entryGraphSources[key];
                if (
                    typeof sourceIdx === "number" &&
                    dependencyValues[`anchor${sourceIdx}`] !== undefined
                ) {
                    instructions.push({
                        setDependency: `anchor${sourceIdx}`,
                        desiredValue: anchor,
                    });
                }
            }
            return instructions.length > 0
                ? { success: true, instructions }
                : { success: false };
        },
    };

    return definitions;
}

/**
 * Give a list of math or number entries (with display settings
 * `displayNames`) an array of each display setting of each entry
 * (`entryDisplayDigits`, …, its `listEntryOwnArrays`), read from its
 * `entryDisplaySettings`, `null` for the list's: what an entry read by itself
 * (`$l[2]`, `<math copy="$l[2]"/>`) takes as its own, so that it is shown as
 * it is in the list. A list that reads its entries' settings entry by
 * entry (`listEntrySettingsPerEntry`) computes them with its
 * `entrySourceStates` instead, from these definitions' other properties.
 */
export function addEntryOwnDisplayArrays({
    stateVariableDefinitions,
    arrayName,
    displayNames,
}) {
    const valuesShadowing = {};
    for (const name of displayNames) {
        const entryArrayName = entryOwnArrayName(name);
        stateVariableDefinitions[entryArrayName] = {
            isArray: true,
            entryPrefixes: [entryArrayName],
            companionOfEachEntry: true,
            shadowVariable: true,
            shadowingInstructions: {
                createComponentOfType:
                    stateVariableDefinitions[name].shadowingInstructions
                        .createComponentOfType,
            },
            // never written: an entry that takes the default is marked
            // so (`useEssentialOrDefaultValue`)
            hasEssential: true,
            returnArraySizeDependencies: () => ({
                numEntries: {
                    dependencyType: "stateVariable",
                    variableName: "numEntries",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numEntries];
            },
            returnArrayDependenciesByKey: () => ({
                globalDependencies: {
                    entryDisplaySettings: {
                        dependencyType: "stateVariable",
                        variableName: "entryDisplaySettings",
                    },
                    listSetting: {
                        dependencyType: "stateVariable",
                        variableName: name,
                    },
                },
            }),
            // A setting neither the entry nor the list sets is a default,
            // so a copy of the entry (`<math copy="$l[1]"/>`) leaves it
            // to where the copy is.
            arrayDefinitionByKey({
                globalDependencyValues,
                globalUsedDefault,
                arrayKeys,
            }) {
                const values = {};
                const defaults = {};
                for (const arrayKey of arrayKeys) {
                    const settings =
                        globalDependencyValues.entryDisplaySettings?.[arrayKey];
                    const value =
                        settings?.[name] ?? globalDependencyValues.listSetting;
                    if (
                        !settings?.setByEntry?.includes(name) &&
                        globalUsedDefault.listSetting
                    ) {
                        defaults[arrayKey] = { defaultValue: value };
                    } else {
                        values[arrayKey] = value;
                    }
                }
                return {
                    setValue: { [entryArrayName]: values },
                    useEssentialOrDefaultValue: {
                        [entryArrayName]: defaults,
                    },
                };
            },
        };
        valuesShadowing[name] = {
            ...stateVariableDefinitions[arrayName].shadowingInstructions
                .addAttributeComponentsShadowingStateVariables[name],
            stateVariableToShadow: entryArrayName,
        };
    }
    if (displayNames.length > 0) {
        const shadowingInstructions =
            stateVariableDefinitions[arrayName].shadowingInstructions;
        stateVariableDefinitions[arrayName].shadowingInstructions = {
            ...shadowingInstructions,
            addAttributeComponentsShadowingStateVariables: {
                ...shadowingInstructions.addAttributeComponentsShadowingStateVariables,
                ...valuesShadowing,
            },
        };
    }
}

/**
 * The arrays `addEntryOwnDisplayArrays` gives a list of entries of
 * `entryType`, by display setting, as its `listEntryOwnArrays`.
 */
export function entryOwnDisplayArrays(entryType) {
    const kind = entryKind(entryType);
    if (kind !== "math" && kind !== "number") {
        return {};
    }
    return Object.fromEntries(
        Object.keys(returnNumberDisplayAttributes()).map((name) => [
            name,
            entryOwnArrayName(name),
        ]),
    );
}

/** The array holding display setting `name` of each entry. */
export function entryOwnArrayName(name) {
    return `entry${name[0].toUpperCase()}${name.slice(1)}`;
}

/**
 * The parameters of a child dependency of a list that read the child an
 * entry comes from (`source`, of `entryStructure`), alone: the child as it
 * is, and for an entry of a list among the children, that entry alone
 * (`childIndicesBeforeExpansion`, `listEntryIndex`), so that the entry reads
 * neither the other children nor the other entries of that list (NAMES-1.7).
 */
export function entryChildIndices(source) {
    return {
        childIndices: [source.childInd ?? source.componentInd],
        childIndicesBeforeExpansion: true,
        ...(source.entryInd === undefined
            ? {}
            : { listEntryIndex: source.entryInd }),
    };
}

/** Whether `value` is a math whose value is a list (`1, 2, 3`). */
export function isMathList(value) {
    return (
        value instanceof me.class &&
        Array.isArray(value.tree) &&
        value.tree[0] === "list"
    );
}

/**
 * Item `source.component` of a source that gives several entries: entry
 * `component` of the list that a coordinate is (`listItems`), whose own value
 * may be a list (`1, 2`) that the math's value merges with the others, or else
 * item `component` of the source's value, a list.
 */
function componentOfSource({ source, sourceValue, dependencyValues }) {
    const listItems = dependencyValues?.child?.[0]?.stateValues.listItems;
    if (listItems?.length === source.nComponents) {
        return listItems[source.component];
    }
    return isMathList(sourceValue)
        ? sourceValue.get_component(source.component)
        : undefined;
}

/**
 * The value of the source of an entry (`entryStructure`), from the entry's
 * dependencies: the piece of text, the child, or the entry of the shadowed
 * array. For an item of a list, the whole list.
 */
export function entrySourceValue({
    source,
    dependencyValues,
    shadow,
    written,
    compositeTextPieceWrites,
    entryType,
}) {
    if (source?.writtenInd !== undefined) {
        const value = written?.[source.writtenInd];
        return value === undefined || value === null
            ? undefined
            : restoredValue(value, entryKind(entryType));
    }
    if (source?.pieceInd !== undefined) {
        const write =
            typeof source.writeKey === "string"
                ? compositeTextPieceWrites?.[source.writeKey]
                : dependencyValues?.write;
        return write === null || write === undefined
            ? dependencyValues?.piece?.[source.pieceInd]
            : restoredValue(write, entryKind(entryType));
    }
    if (source?.componentInd !== undefined) {
        return dependencyValues?.child?.[0]?.stateValues.value;
    }
    if (source?.shadowInd !== undefined) {
        const value = shadow?.[source.shadowInd];
        return value === undefined
            ? undefined
            : restoredValue(value, entryKind(entryType));
    }
    return undefined;
}

/**
 * How each string among `children`, a child dependency of a list, is split
 * (`splitTextIntoPieces`), by its index: the list's own text as sugar split
 * the written text it was kept from (`listSplitting`), and text that a
 * composite among the children gives (`<repeat>`, `<conditionalContent>`)
 * by the rule for lists on its own, as sugar never saw it. Text that the
 * list's own `copy=` or `extend=` gives (`copyListViaComposite`,
 * `extendListViaComposite`) is the referenced list's own text.
 */
function stringSplittings(dependencyValues, children) {
    const splitting = listSplittingFromAttribute(
        dependencyValues.listSplitting,
    );
    if (!splitting) {
        return () => undefined;
    }
    const referenceComposites = [
        dependencyValues.copyListViaComposite,
        dependencyValues.extendListViaComposite,
    ].filter((idx) => idx != null);
    const ranges = (children.compositeReplacementRange ?? []).filter(
        (range) => !referenceComposites.includes(range.compositeIdx),
    );
    return (childInd) =>
        ranges.some(
            (range) => range.firstInd <= childInd && range.lastInd >= childInd,
        )
            ? undefined
            : splitting;
}

/**
 * The `stateId` of the innermost composite among a list's children whose
 * replacements include string child `childInd`, given the ranges of the
 * child dependency (`compositeReplacementRange`); `undefined` for the
 * list's own text. Of nested composites, the inner one comes later.
 */
function innermostCompositeStateId(ranges, childInd) {
    let innermost;
    for (const range of ranges) {
        if (
            range.firstInd <= childInd &&
            range.lastInd >= childInd &&
            (innermost === undefined ||
                range.lastInd - range.firstInd <=
                    innermost.lastInd - innermost.firstInd)
        ) {
            innermost = range;
        }
    }
    return innermost?.compositeStateId;
}

/** The value of an entry of `kind` that has none. */
export function blankValue(kind) {
    if (kind === "math") {
        return me.fromAst("＿");
    }
    if (kind === "boolean") {
        return false;
    }
    return kind === "text" ? "" : NaN;
}

/**
 * The display settings the entry of `child` is shown with, or `null` for the
 * list's. A setting the child sets itself wins over the list's, except that
 * the list's wins over one a reference reads from its referent: the list is
 * then the innermost thing an author wrote around the value. A setting the
 * list does not set is the child's.
 */
export function childDisplaySettings({
    child,
    fromReference = false,
    childUsedDefault,
    displayNames,
    listSettings,
    listSetsDisplay,
}) {
    if (displayNames.length === 0) {
        return null;
    }
    const isReference =
        fromReference ||
        child.stateValues.referentInfo !== undefined ||
        Boolean(child.stateValues.entryOfReference);
    const settings = {};
    // the settings the entry has of its own, rather than the list's
    const setByEntry = [];
    let differs = false;

    // `displayDigits` and `displayDecimals` go together: whichever sets one
    // of them sets both.
    const groups = [["displayDigits", "displayDecimals"]];
    for (const name of displayNames) {
        if (name !== "displayDigits" && name !== "displayDecimals") {
            groups.push([name]);
        }
    }

    // An entry of a list among the children that is shown with settings of
    // its own (`displaySettings`) has set those it lists in `setByEntry`.
    const ownSettings = child.stateValues.displaySettings ?? undefined;

    for (const names of groups) {
        const childValues = names.map((name) =>
            ownSettings ? ownSettings[name] : child.stateValues[name],
        );
        const childSets =
            childValues.every((value) => value !== undefined) &&
            (ownSettings !== undefined
                ? names.some((name) => ownSettings.setByEntry?.includes(name))
                : names.some((name) => !childUsedDefault?.[name]));
        const listSets = names.some((name) => listSetsDisplay[name]);
        const useChild = childSets && !(isReference && listSets);
        for (const [i, name] of names.entries()) {
            settings[name] = useChild ? childValues[i] : listSettings[name];
            if (settings[name] !== listSettings[name]) {
                differs = true;
            }
            if (useChild) {
                setByEntry.push(name);
            }
        }
    }

    return differs || setByEntry.length > 0
        ? { ...settings, setByEntry }
        : null;
}

/** `value`, written to an entry, as `child` takes it. */
export function valueForChild(value, child) {
    if (child.stateValues.value instanceof me.class) {
        return convertValueToMathExpression(value);
    }
    if (
        typeof child.stateValues.value === "number" &&
        value instanceof me.class
    ) {
        const number = value.evaluate_to_constant();
        return typeof number === "number" ? number : NaN;
    }
    return value;
}

/**
 * A value a list reads for an entry (one written to a piece of text, one of
 * a shadowed array, or a collected source's), as the entry holds it. A saved
 * state keeps a math as its tree.
 */
export function restoredValue(value, kind) {
    if (kind === "math" && !(value instanceof me.class)) {
        return convertValueToMathExpression(value);
    }
    return value;
}

/**
 * The arrays of a list holding, for each entry, the entry variable they are
 * named by (`listEntryPresentationVariables`: `hide` and `hidden` for every
 * list, the others for a list shown as its sources). An entry's `hide` is its
 * source's own, never the list's; a list that reads the entry
 * (`<sort>$c</sort>`) hides it by that. Its `hidden` is also true when the
 * list is hidden (LISTS-1.5).
 */
export const ENTRY_PRESENTATION_ARRAYS = Object.freeze({
    hide: "entryHides",
    hidden: "entryHiddens",
    selectedStyle: "entrySelectedStyles",
    styleNumber: "entryStyleNumbers",
    renderMode: "entryRenderModes",
    simplify: "entrySimplifies",
});

/**
 * The variables of a child, read by `entryPresentation`, that say how its
 * entry is shown: its own, and those of the referent of a reference that
 * stands for a copy of it (`copiedReferentVariableName`).
 */
export const ENTRY_PRESENTATION_SOURCE_VARIABLES = [
    "hide",
    "selectedStyle",
    "styleNumber",
    "renderMode",
    "simplify",
    copiedReferentVariableName("hide"),
    copiedReferentVariableName("selectedStyle"),
    copiedReferentVariableName("styleNumber"),
    copiedReferentVariableName("renderMode"),
    copiedReferentVariableName("simplify"),
];

/**
 * How the entry of `source`, a child or a component a list reads an entry
 * from, is shown, from its variables (`ENTRY_PRESENTATION_SOURCE_VARIABLES`):
 * `hide`, `selectedStyle`, `styleNumber` and `renderMode`, each `undefined`
 * when the source does not say, so that the list's own is used. A reference
 * that stands for a copy of its referent gives the referent's.
 *
 * A source whose `styleNumber` is its default (`usedDefault`, the
 * dependency's record of which of those variables are) sets no style, so
 * its entry takes the list's: a list's style fills in what the source leaves
 * unset, and never overrides one it sets (LISTS-1.5's container model, INHERITANCE-1.5).
 * A style the source has from where it sits (`<graph styleNumber="2">`) is
 * one it sets, as it is drawn with it.
 */
export function sourcePresentation(stateValues = {}, usedDefault) {
    const nameOf = (name) =>
        stateValues[copiedReferentVariableName(name)] != null
            ? copiedReferentVariableName(name)
            : name;
    const read = (name) => stateValues[nameOf(name)] ?? undefined;
    const setsStyle = !usedDefault?.[nameOf("styleNumber")];
    return {
        hide: read("hide"),
        selectedStyle: setsStyle ? read("selectedStyle") : undefined,
        styleNumber: setsStyle ? read("styleNumber") : undefined,
        renderMode: read("renderMode"),
        simplify: read("simplify"),
    };
}

/**
 * Whether each child of a list is made by the list's own `copy=` or
 * `extend=` (`copyListViaComposite`, `extendListViaComposite`): what the list
 * references, whose settings and hiding the list's own decide over.
 */
function childrenFromReference(dependencyValues) {
    const referenceComposites = [
        dependencyValues.copyListViaComposite,
        dependencyValues.extendListViaComposite,
    ].filter((idx) => idx != null);
    const ranges = (
        dependencyValues.children.compositeReplacementRange ?? []
    ).filter((range) => referenceComposites.includes(range.compositeIdx));
    return dependencyValues.children.map((_child, componentInd) =>
        ranges.some(
            (range) =>
                range.firstInd <= componentInd && range.lastInd >= componentInd,
        ),
    );
}

/**
 * The definitions of how each entry's source shows itself
 * (`entryPresentation`; a piece of text as the list), and from that, an
 * array of a value per entry for each presentation variable of the list
 * (`listEntryPresentationVariables`), which the viewer reads for each entry.
 * An entry is hidden with the list, by its source's own `hide`, or by a
 * hidden container of its source inside the list (`hiddenByContainer`). A list
 * shown as its sources (`listEntriesShownAsSources`) also records the
 * component each entry stands for (`entrySourceComponents`).
 */
function returnEntryPresentationDefinitions(listClass) {
    const componentGroups = listClass.listChildGroups.map((x) => x.group);
    const definitions = {};

    // An array, read entry by entry, so that a reference to one entry
    // (`$l[1]` among `l`'s children) reads only that entry's child (NAMES-1.7),
    // not every child, whose `hide` may come from it.
    definitions.entryPresentation = {
        // A reference to the whole list reads the list's.
        shadowVariable: true,
        isArray: true,
        entryPrefixes: ["entryPresentation"],
        stateVariablesDeterminingDependencies: ["entryStructure"],
        returnArraySizeDependencies: () => ({
            numEntries: {
                dependencyType: "stateVariable",
                variableName: "numEntries",
            },
        }),
        returnArraySize({ dependencyValues }) {
            return [dependencyValues.numEntries];
        },
        returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
            const globalDependencies = {
                entryStructure: {
                    dependencyType: "stateVariable",
                    variableName: "entryStructure",
                },
                childrenFromListReference: {
                    dependencyType: "stateVariable",
                    variableName: "childrenFromListReference",
                },
            };
            const dependenciesByKey = {};
            for (const arrayKey of arrayKeys) {
                const source = stateValues.entryStructure[arrayKey];
                if (source?.componentInd !== undefined) {
                    dependenciesByKey[arrayKey] = {
                        child: {
                            dependencyType: "child",
                            childGroups: componentGroups,
                            variableNames: [
                                ...ENTRY_PRESENTATION_SOURCE_VARIABLES,
                                "hiddenIgnoreParent",
                                "hiddenWithinList",
                            ],
                            variablesOptional: true,
                            ...entryChildIndices(source),
                        },
                    };
                }
            }
            return { globalDependencies, dependenciesByKey };
        },
        arrayDefinitionByKey({
            globalDependencyValues,
            dependencyValuesByKey,
            usedDefaultByKey,
            arrayKeys,
        }) {
            const entryPresentation = {};
            for (const arrayKey of arrayKeys) {
                const ind =
                    globalDependencyValues.entryStructure[arrayKey]
                        ?.componentInd;
                if (ind === undefined) {
                    entryPresentation[arrayKey] = {};
                    continue;
                }
                const stateValues =
                    dependencyValuesByKey[arrayKey]?.child?.[0]?.stateValues;
                // A child hidden by a container of its source between it
                // and the list, such as an inner `<textList hide>` or a
                // `<group hide>` it is a replacement of, hides the entry as
                // the list's own `hide` does: not drawn and `hidden`, but
                // its `hide` is still the source's own (LISTS-1.5, #2390). The
                // list a `copy=` or `extend=` of this one is made of is not
                // such a container: this list's own `hide` decides in its
                // place.
                entryPresentation[arrayKey] = {
                    ...sourcePresentation(
                        stateValues,
                        usedDefaultByKey[arrayKey]?.child?.[0],
                    ),
                    hiddenByContainer: Boolean(
                        globalDependencyValues.childrenFromListReference[ind]
                            ? stateValues?.hiddenWithinList
                            : stateValues?.hiddenIgnoreParent,
                    ),
                };
            }
            return { setValue: { entryPresentation } };
        },
    };

    Object.assign(definitions, returnEntryPresentationArrays(listClass));

    // Whether each entry is hidden by its source's own `hide` or by a hidden
    // container of its source inside the list, leaving out the list's own
    // hiding (`hiddenWithinList`).
    definitions.entryHiddensWithinList = {
        returnDependencies: () => ({
            entryPresentation: {
                dependencyType: "stateVariable",
                variableName: "entryPresentation",
            },
        }),
        definition: ({ dependencyValues }) => ({
            setValue: {
                entryHiddensWithinList: dependencyValues.entryPresentation.map(
                    (presentation) =>
                        Boolean(
                            presentation.hide || presentation.hiddenByContainer,
                        ),
                ),
            },
        }),
    };

    // Whether each entry is hidden for a parent that ignores its own hiding
    // (a `<choice>`'s text, an `<li>`'s lead): by its source's own `hide`, by
    // a hidden container of its source inside the list, or with the list.
    // The list's `hiddenIgnoreParent` includes a hidden composite the list
    // came from, such as a `<group hide>` (#2375). The entry's `hide` stays
    // its source's (LISTS-1.5).
    definitions.entryHiddenIgnoreParents = {
        returnDependencies: () => ({
            entryPresentation: {
                dependencyType: "stateVariable",
                variableName: "entryPresentation",
            },
            listHiddenIgnoreParent: {
                dependencyType: "stateVariable",
                variableName: "hiddenIgnoreParent",
            },
        }),
        definition: ({ dependencyValues }) => ({
            setValue: {
                entryHiddenIgnoreParents:
                    dependencyValues.entryPresentation.map((presentation) =>
                        Boolean(
                            dependencyValues.listHiddenIgnoreParent ||
                            presentation.hide ||
                            presentation.hiddenByContainer,
                        ),
                    ),
            },
        }),
    };

    if (!listClass.listEntriesShownAsSources) {
        return definitions;
    }

    // The component each entry stands for: an authored child itself, the
    // referent of a reference to a whole component (`$m`), and for an entry
    // of a list among the children, the component that list's entry stands
    // for, if any. A piece of text stands for none.
    definitions.entrySourceComponents = {
        shadowVariable: true,
        returnDependencies: () => ({
            entryStructure: {
                dependencyType: "stateVariable",
                variableName: "entryStructure",
            },
            children: {
                dependencyType: "child",
                childGroups: componentGroups,
                variableNames: ["listEntrySourceComponent", "referentInfo"],
                variablesOptional: true,
            },
        }),
        definition: ({ dependencyValues }) => ({
            setValue: {
                entrySourceComponents: dependencyValues.entryStructure.map(
                    (source) =>
                        source.componentInd === undefined
                            ? null
                            : sourceComponentOf(
                                  dependencyValues.children[
                                      source.componentInd
                                  ],
                              ),
                ),
            },
            checkForActualChange: { entrySourceComponents: true },
        }),
    };

    return definitions;
}

/**
 * The one per-entry variable of a list that reads each entry's settings
 * entry by entry (`listEntrySettingsPerEntry`, NAMES-1.7, Doenet/DoenetML#2697):
 * `entrySourceStates`, which reads the child an entry comes from once
 * (`entryStructure`, `entryChildIndices`), with every variable of it that
 * shows or places the entry, and, in the same definition, the arrays computed
 * from it, a value per entry each:
 * - `entryDisplaySettings`, the entry's display settings or `null` for the
 *   list's (`childDisplaySettings`), and an array of each display setting
 *   (`entryDisplayDigits`, …, `addEntryOwnDisplayArrays`);
 * - `entryPresentation`, how its source shows itself (`sourcePresentation`),
 *   and the arrays a component made from one entry takes as attributes
 *   (`entryHides`, `entryStyleNumbers`, …, `entryAttributeArrayDefinition`);
 * - for a list that records its entries' sources (`listEntryContextArrays`),
 *   `entryFixed` and `entryFixLocation`: whether the entry's child is fixed,
 *   and fixed in place, or the list is.
 *
 * Their entries keep the names references record (`entryFixed2`,
 * `entryDisplayDigits2`, `listEntryContextVariables`), and a list reading one
 * of them for one entry reads that entry's child alone. A reference that
 * reads the whole of one reads every entry's, all in one setup.
 */
function entrySourceStateDefinitions({
    listClass,
    displayNames,
    stateVariableDefinitions,
}) {
    const componentGroups = listClass.listChildGroups.map((x) => x.group);
    const attributeArrays = Object.entries(
        listClass.listEntryPresentationVariables,
    ).filter(([entryVariable]) => entryVariable in ENTRY_ATTRIBUTE_TYPES);
    const displayArrays = displayNames.map((name) => [
        name,
        entryOwnArrayName(name),
    ]);
    const contextArrays = listClass.listEntriesHaveSources
        ? Object.entries(ENTRY_CONTEXT_ARRAYS)
        : [];

    const childVariables = [
        ...displayNames,
        "displaySettings",
        "referentInfo",
        "entryOfReference",
        ...ENTRY_PRESENTATION_SOURCE_VARIABLES,
        "hiddenIgnoreParent",
        "hiddenWithinList",
        ...contextArrays.map(([name]) => name),
    ];

    const additionalStateVariablesDefined = [
        // A reference to the whole list reads these from the list, whole
        // (`shadowReadsWholeArray`), as it reads the whole list.
        {
            variableName: "entryDisplaySettings",
            isArray: true,
            entryPrefixes: ["entryDisplaySetting"],
            shadowVariable: true,
            shadowReadsWholeArray: true,
        },
        {
            variableName: "entryPresentation",
            isArray: true,
            entryPrefixes: ["entryPresentation"],
            shadowVariable: true,
            shadowReadsWholeArray: true,
        },
        ...displayArrays.map(([, arrayName]) => ({
            ...stateVariableDefinitions[arrayName],
            variableName: arrayName,
            shadowReadsWholeArray: true,
        })),
        ...attributeArrays.map(([, arrayName]) => ({
            ...stateVariableDefinitions[arrayName],
            variableName: arrayName,
        })),
        // A reference to one entry's `fixed` or `fixLocation` (`$ml[1].fixed`)
        // reads its entry of these (`listEntryPropertyPath`), as a boolean,
        // also where it is made a component (`<booleanInput>$ml[1].fixed
        // </booleanInput>`, `<boolean extend="$ml[1].fixed"/>`), which
        // stopped the document without a type here. No write goes through:
        // one to a list entry's `fixed` is refused (D65 decision 1).
        ...contextArrays.map(([, arrayName]) => ({
            variableName: arrayName,
            isArray: true,
            entryPrefixes: [arrayName],
            forRenderer: true,
            shadowingInstructions: { createComponentOfType: "boolean" },
        })),
    ];
    // only the properties of each array of its own; the rest is the group's
    for (const variable of additionalStateVariablesDefined) {
        for (const name of [
            "returnArraySizeDependencies",
            "returnArraySize",
            "returnArrayDependenciesByKey",
            "arrayDefinitionByKey",
            "returnDependencies",
            "definition",
            "stateVariablesDeterminingDependencies",
        ]) {
            delete variable[name];
        }
    }

    // the arrays of the group are defined by it alone
    for (const { variableName } of additionalStateVariablesDefined) {
        delete stateVariableDefinitions[variableName];
    }

    const definitions = {};
    definitions.entrySourceStates = {
        isArray: true,
        entryPrefixes: ["entrySourceState"],
        additionalStateVariablesDefined,
        stateVariablesDeterminingDependencies: ["entryStructure"],
        returnArraySizeDependencies: () => ({
            numEntries: {
                dependencyType: "stateVariable",
                variableName: "numEntries",
            },
        }),
        returnArraySize({ dependencyValues }) {
            return [dependencyValues.numEntries];
        },
        returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
            const component = this.svComponent;
            const globalDependencies = {
                entryStructure: {
                    dependencyType: "stateVariable",
                    variableName: "entryStructure",
                },
                childrenFromListReference: {
                    dependencyType: "stateVariable",
                    variableName: "childrenFromListReference",
                },
            };
            for (const name of displayNames) {
                globalDependencies[`display_${name}`] = {
                    dependencyType: "stateVariable",
                    variableName: name,
                };
                // An `extend` or `copy` of a list takes the settings of the
                // list it names (`AttributeComponentDependency`), which, as
                // that list's own, yield to an entry's own; only those
                // written on it win over the entries'.
                if (
                    component?.doenetAttributes?.extendsList !== undefined ||
                    component?.doenetAttributes?.copyListViaComposite !==
                        undefined
                ) {
                    globalDependencies[`written_${name}`] = {
                        dependencyType: "attributeComponent",
                        attributeName: name,
                        dontRecurseToShadows: true,
                    };
                }
            }
            for (const [entryVariable] of attributeArrays) {
                // A list has no `simplify` of its own: an entry's is its
                // source's, or `none`.
                globalDependencies[`list_${entryVariable}`] =
                    entryVariable === "simplify"
                        ? { dependencyType: "value", value: "none" }
                        : {
                              dependencyType: "stateVariable",
                              variableName: entryVariable,
                          };
            }
            for (const [name, arrayName] of contextArrays) {
                globalDependencies[`list_${arrayName}`] = {
                    dependencyType: "stateVariable",
                    variableName: ENTRY_GRAPH_SOURCE_VARIABLES[name].orList,
                };
            }
            // A list that is a reference to a whole list (`$pl` in a
            // `<sort>`, `<pointList extend="$pl"/>`) shows its entries as
            // that list shows them, which it reads whole
            // (`entryPresentation` is one of its `shadowVariable`s), and
            // they are fixed as there too.
            if (component?.shadows && !component.shadows.propVariable) {
                globalDependencies.shadowedList = {
                    dependencyType: "shadowSource",
                    variableNames: [
                        "entryPresentation",
                        ...contextArrays.map(([, arrayName]) => arrayName),
                    ],
                };
            }
            const dependenciesByKey = {};
            for (const arrayKey of arrayKeys) {
                const source = stateValues.entryStructure[arrayKey];
                if (source?.componentInd !== undefined) {
                    dependenciesByKey[arrayKey] = {
                        child: {
                            dependencyType: "child",
                            childGroups: componentGroups,
                            variableNames: childVariables,
                            variablesOptional: true,
                            ...entryChildIndices(source),
                        },
                    };
                }
            }
            return { globalDependencies, dependenciesByKey };
        },
        arrayDefinitionByKey({
            globalDependencyValues,
            globalUsedDefault,
            dependencyValuesByKey,
            usedDefaultByKey,
            arrayKeys,
        }) {
            const listSettings = {};
            const listSetsDisplay = {};
            for (const name of displayNames) {
                listSettings[name] = globalDependencyValues[`display_${name}`];
                listSetsDisplay[name] =
                    !globalUsedDefault[`display_${name}`] &&
                    (!(`written_${name}` in globalDependencyValues) ||
                        globalDependencyValues[`written_${name}`] !== null);
            }

            const setValue = {
                entrySourceStates: {},
                entryDisplaySettings: {},
                entryPresentation: {},
            };
            const useEssentialOrDefaultValue = {};
            for (const [, arrayName] of [
                ...displayArrays,
                ...attributeArrays,
                ...contextArrays,
            ]) {
                setValue[arrayName] = {};
            }
            for (const [, arrayName] of [
                ...displayArrays,
                ...attributeArrays,
            ]) {
                useEssentialOrDefaultValue[arrayName] = {};
            }

            for (const arrayKey of arrayKeys) {
                const source = globalDependencyValues.entryStructure[arrayKey];
                const ind = source?.componentInd;
                const child =
                    ind === undefined
                        ? undefined
                        : dependencyValuesByKey[arrayKey]?.child?.[0];
                const childUsedDefault = usedDefaultByKey[arrayKey]?.child?.[0];
                const stateValues = child?.stateValues;

                // the display settings of the entry, or `null` for the list's
                const displaySettings = !child
                    ? null
                    : childDisplaySettings({
                          child,
                          fromReference:
                              globalDependencyValues.childrenFromListReference[
                                  ind
                              ],
                          childUsedDefault,
                          displayNames,
                          listSettings,
                          listSetsDisplay,
                      });

                // A child hidden by a container of its source between it and
                // the list, such as an inner `<textList hide>` or a `<group
                // hide>` it is a replacement of, hides the entry as the
                // list's own `hide` does: not drawn and `hidden`, but its
                // `hide` is still the source's own (LISTS-1.5, #2390). The list a
                // `copy=` or `extend=` of this one is made of is not such a
                // container: this list's own `hide` decides in its place.
                const shadowedList =
                    globalDependencyValues.shadowedList?.stateValues;
                const presentation =
                    ind === undefined
                        ? (shadowedList?.entryPresentation?.[arrayKey] ?? {})
                        : {
                              ...sourcePresentation(
                                  stateValues,
                                  childUsedDefault,
                              ),
                              hiddenByContainer: Boolean(
                                  globalDependencyValues
                                      .childrenFromListReference[ind]
                                      ? stateValues?.hiddenWithinList
                                      : stateValues?.hiddenIgnoreParent,
                              ),
                          };

                setValue.entryDisplaySettings[arrayKey] = displaySettings;
                setValue.entryPresentation[arrayKey] = presentation;

                // Each display setting: the entry's, else the list's. A
                // setting neither the entry nor the list sets is a default,
                // so a copy of the entry (`<math copy="$l[1]"/>`) leaves it
                // to where the copy is.
                for (const [name, arrayName] of displayArrays) {
                    const value =
                        displaySettings?.[name] ??
                        globalDependencyValues[`display_${name}`];
                    if (
                        !displaySettings?.setByEntry?.includes(name) &&
                        globalUsedDefault[`display_${name}`]
                    ) {
                        useEssentialOrDefaultValue[arrayName][arrayKey] = {
                            defaultValue: value,
                        };
                    } else {
                        setValue[arrayName][arrayKey] = value;
                    }
                }

                // Each attribute a component made from the entry takes: the
                // source's, if it sets one, else the list's `styleNumber`
                // (or `renderMode`) where the list sets one, else the list's
                // default. A list's `hide` is never an entry's (LISTS-1.5).
                for (const [entryVariable, arrayName] of attributeArrays) {
                    const listValue =
                        globalDependencyValues[`list_${entryVariable}`];
                    const listSets =
                        entryVariable !== "hide" &&
                        entryVariable !== "simplify" &&
                        !globalUsedDefault[`list_${entryVariable}`];
                    const fromSource = presentation[entryVariable];
                    if (fromSource === undefined && listSets) {
                        setValue[arrayName][arrayKey] = listValue;
                    } else if (
                        fromSource === undefined ||
                        (entryVariable === "hide" && !fromSource)
                    ) {
                        useEssentialOrDefaultValue[arrayName][arrayKey] = {
                            defaultValue:
                                entryVariable === "hide" ? false : listValue,
                        };
                    } else {
                        setValue[arrayName][arrayKey] = fromSource;
                    }
                }

                // Fixed, or fixed in place, with the list, or as the entry's
                // child is: the child itself, a reference as what it
                // references is (INHERITANCE-1.6, #2538), an entry of a list among the
                // children as that list holds it (#2239, #2526).
                const context = {};
                for (const [name, arrayName] of contextArrays) {
                    context[name] = Boolean(
                        globalDependencyValues[`list_${arrayName}`] ||
                        stateValues?.[name] ||
                        shadowedList?.[arrayName]?.[arrayKey],
                    );
                    setValue[arrayName][arrayKey] = context[name];
                }

                setValue.entrySourceStates[arrayKey] = {
                    displaySettings,
                    presentation,
                    ...context,
                };
            }
            // Of a list that shadows another, the arrays a reference to the
            // whole list reads from it (`shadowVariable`) are no longer the
            // group's.
            const inGroup = new Set([
                this.svVarName,
                ...(this.additionalStateVariablesDefined ?? []),
            ]);
            for (const result of [setValue, useEssentialOrDefaultValue]) {
                for (const name in result) {
                    if (!inGroup.has(name)) {
                        delete result[name];
                    }
                }
            }
            return { setValue, useEssentialOrDefaultValue };
        },
    };
    return definitions;
}

/**
 * The arrays of a value per entry of a list
 * (`listEntryPresentationVariables`), computed from its `entryPresentation`
 * and the list's own variable of the same name: the source's where it sets
 * one, else the list's. The list's `hide` is not taken for an entry's: it
 * hides the list, which hides its entries (`hidden`), but an entry's `hide`
 * stays its source's, and the list's `hide="false"` does not show an entry
 * whose source is hidden (LISTS-1.5). Those an
 * entry read by itself takes as attributes (`ENTRY_ATTRIBUTE_TYPES`) are
 * arrays with an entry per entry (`entryAttributeArrayDefinition`). Changing
 * which entries are hidden changes the children the parent draws.
 */
export function returnEntryPresentationArrays(listClass) {
    const definitions = {};
    const arrays = listClass.listEntryPresentationVariables;
    for (const [entryVariable, arrayName] of Object.entries(arrays)) {
        if (entryVariable in ENTRY_ATTRIBUTE_TYPES) {
            definitions[arrayName] = entryAttributeArrayDefinition(
                entryVariable,
                arrayName,
            );
            continue;
        }
        definitions[arrayName] = {
            forRenderer: true,
            returnDependencies: () => ({
                entryPresentation: {
                    dependencyType: "stateVariable",
                    variableName: "entryPresentation",
                },
                listValue: {
                    dependencyType: "stateVariable",
                    variableName: entryVariable,
                },
            }),
            ...(entryVariable === "hidden"
                ? { markStale: () => ({ updateParentRenderedChildren: true }) }
                : {}),
            definition({ dependencyValues }) {
                const values = dependencyValues.entryPresentation.map(
                    (presentation) => {
                        if (entryVariable === "hidden") {
                            // Hidden with the list, by the source's own
                            // `hide`, or by a hidden container of the source
                            // inside the list (`hiddenByContainer`).
                            return Boolean(
                                dependencyValues.listValue ||
                                presentation.hide ||
                                presentation.hiddenByContainer,
                            );
                        }
                        return (
                            presentation[entryVariable] ??
                            dependencyValues.listValue
                        );
                    },
                );
                return { setValue: { [arrayName]: values } };
            },
        };
    }
    return definitions;
}

/**
 * The entry presentation variables that a component made from one entry
 * (`<number extend="$c[2]"/>`) takes as attributes of its own, as the copy
 * of the entry's source took them, with the type of each attribute. A drawn
 * `$c[2]` takes all but `renderMode`.
 */
export const ENTRY_ATTRIBUTE_TYPES = Object.freeze({
    hide: "boolean",
    styleNumber: "integer",
    renderMode: "text",
    simplify: "text",
});

/**
 * The array `arrayName` of `entryVariable` (one of `ENTRY_ATTRIBUTE_TYPES`)
 * of each entry of a list: the source's, if it sets one, else the list's
 * `styleNumber` (or `renderMode`) where the list sets one, else the list's
 * default. A list's `hide` is never an entry's (LISTS-1.5). It has an entry per
 * entry (`entryStyleNumber2`), which the component made from one entry takes
 * as its own attribute (`companionOfEachEntry`); a value neither the list
 * nor the source sets is a default, which leaves that attribute to where the
 * component is.
 */
function entryAttributeArrayDefinition(entryVariable, arrayName) {
    return {
        isArray: true,
        entryPrefixes: [arrayName.slice(0, -1)],
        companionOfEachEntry: true,
        forRenderer: entryVariable !== "hide",
        hasEssential: true,
        shadowingInstructions: {
            createComponentOfType: ENTRY_ATTRIBUTE_TYPES[entryVariable],
        },
        returnArraySizeDependencies: () => ({
            numEntries: {
                dependencyType: "stateVariable",
                variableName: "numEntries",
            },
        }),
        returnArraySize({ dependencyValues }) {
            return [dependencyValues.numEntries];
        },
        returnArrayDependenciesByKey: () => ({
            globalDependencies: {
                entryPresentation: {
                    dependencyType: "stateVariable",
                    variableName: "entryPresentation",
                },
                // A list has no `simplify` of its own: an entry's is its
                // source's, or `none`.
                ...(entryVariable === "simplify"
                    ? {
                          listValue: {
                              dependencyType: "value",
                              value: "none",
                          },
                      }
                    : {
                          listValue: {
                              dependencyType: "stateVariable",
                              variableName: entryVariable,
                          },
                      }),
            },
        }),
        arrayDefinitionByKey({
            globalDependencyValues,
            globalUsedDefault,
            arrayKeys,
        }) {
            const listSets =
                entryVariable !== "hide" &&
                entryVariable !== "simplify" &&
                !globalUsedDefault.listValue;
            const values = {};
            const defaults = {};
            for (const arrayKey of arrayKeys) {
                const fromSource =
                    globalDependencyValues.entryPresentation[arrayKey]?.[
                        entryVariable
                    ];
                if (fromSource === undefined && listSets) {
                    values[arrayKey] = globalDependencyValues.listValue;
                } else if (
                    fromSource === undefined ||
                    (entryVariable === "hide" && !fromSource)
                ) {
                    defaults[arrayKey] = {
                        defaultValue:
                            entryVariable === "hide"
                                ? false
                                : globalDependencyValues.listValue,
                    };
                } else {
                    values[arrayKey] = fromSource;
                }
            }
            return {
                setValue: { [arrayName]: values },
                useEssentialOrDefaultValue: { [arrayName]: defaults },
            };
        },
    };
}

/**
 * The component that `source` stands for as the source of an entry: an entry
 * of a list, the component that list's entry stands for (or `null`); the
 * referent of a value reference to a whole component (`$m`, not `$m.x` or
 * `$l[2]`); otherwise the component itself. `stateValues` holds
 * `listEntrySourceComponent` and `referentInfo`, when the source has them.
 */
export function sourceComponentOf(source) {
    if (!source) {
        return null;
    }
    if (source.listEntryIndex !== undefined) {
        return source.stateValues?.listEntrySourceComponent ?? null;
    }
    const referentInfo = source.stateValues?.referentInfo;
    if (
        referentInfo?.referencedPrimaryValue &&
        referentInfo.listEntryPosition === undefined
    ) {
        return referentInfo.componentIdx;
    }
    return source.componentIdx;
}

/**
 * For a `copy=` of `list`, an `extend` of a list, a property or a composite
 * (`<mathList extend="$l"/>`), paste in place of the composite that extend
 * makes (`extendListViaComposite`) what it stands for, as an unlinked copy
 * makes it, so that the copy is not linked to what `list` extends (COPIES-2.1).
 * A component it names whole (`extendsList`), a list or a `<repeat>`, is
 * pasted (its DoenetML); a property's values are held (COPIES-1.5).
 */
async function pasteWhatListExtends(list, serialized, parameters) {
    const compositeIdx = list.doenetAttributes?.extendListViaComposite;
    const composite = parameters.components?.[compositeIdx];
    const ind = serialized.children.findIndex(
        (child) => child?.componentIdx === compositeIdx,
    );
    if (!composite?.isExpanded || ind === -1) {
        return;
    }
    // A component the extend names whole is pasted itself, not what it
    // expands to: a `<repeat>`'s groups refer to its own `for`, which a
    // paste of the groups alone would stay linked to.
    const named = parameters.components?.[list.doenetAttributes.extendsList];
    const replacements = named
        ? [named]
        : composite.replacements.slice(
              0,
              composite.replacements.length -
                  (composite.replacementsToWithhold ?? 0),
          );
    const pasted = [];
    for (const replacement of replacements) {
        if (typeof replacement !== "object") {
            pasted.push(replacement);
            continue;
        }
        const serializedReplacement = await replacement.serialize({
            ...parameters,
            serializingDescendant: false,
        });
        // The copy has the name the author gave it; the name of what it
        // pastes would be a name inside the copy (`$c.l`), as for the
        // `_copy` of any copy of a list (`Copy.createReplacementForSource`).
        delete serializedReplacement.attributes?.name;
        pasted.push(serializedReplacement);
    }
    serialized.children.splice(ind, 1, ...pasted);
    delete serialized.doenetAttributes.extendListViaComposite;
    delete serialized.doenetAttributes.extendsList;
}

/**
 * Whether an entry of a list written as a whole can't take its new value,
 * so that the write is refused rather than applied to the other entries
 * alone (INTERACTION-1.6: an edit applies or snaps back, never half): its source
 * is fixed (`entryFixed`, which a `<sequence>`'s entries are, unless it is
 * written `fixed="false"`), or, for a point or vector, fixed in place
 * (`entryFixLocation`, whose coordinates are its location). A value's
 * `fixLocation` keeps where it is drawn, not its value.
 */
function someEntryRefusesWrite({ entryFixed, entryFixLocation }) {
    return (
        (entryFixed ?? []).some((fixed) => fixed === true) ||
        (entryFixLocation ?? []).some((fixLocation) => fixLocation === true)
    );
}
