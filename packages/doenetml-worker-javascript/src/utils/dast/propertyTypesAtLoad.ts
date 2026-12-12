/**
 * The type of every property, decided from the DoenetML when the document
 * loads (TYPES-1.1; Doenet/DoenetML#2568): every value a reference reaches
 * has one type, and what the reader enters, or saved state, never changes
 * it.
 *
 * Most properties have one type, which their component declares
 * (`shadowingInstructions.createComponentOfType`): `x` of a `<point>` is a
 * `<math>`. The few that don't declare one are typed here, by one function
 * each, from what is written (TYPES-2.1): the primitive attributes (`type`) and
 * the tags of what is written in the component, a reference typed as REFERENCES-2.2
 * types it (a bare `$y` is y's tag, a repeat's `valueName` the type its `for`
 * holds). Never from a value.
 *
 * | Property | Decided by |
 * |---|---|
 * | `<slider>`'s `value`, `items` | its `type` (`items` is a list of it) |
 * | `<animateFromSequence>`'s `value` | its `type` (`letters` is a text) |
 * | `<choiceInput>`'s `selectedValues` | a math when every choice holds one math, else a text |
 * | `<tally>`'s `categories` | its `type` with `categories` written (text by default), else a number when every value is a number by its tag, else a text |
 * | `<markers>`' `markers` | a text when any is a `<text>`, else a number |
 * | a selectable type's `value`, `values` | its `type`, else a number |
 * | `<answer>`'s `currentResponses`, `submittedResponses` | each response's: its input's type, or its component's tag (an empty text with no `value` or `values`), also when it may be missing (D52 decision 1); a component with several values as one list of their type (`mathList` for a `<mathInput list>`, ANSWERS-1.2); a property made into points or vectors as what wraps it (D52 decision 2); the type of each entry when their number and order are known, else the one type they share; else not decided (`answerResponseTypes`) |
 * | `<answer>`'s field slots (`_currentResponseFields`, `_submittedResponseFields`, ANSWERS-1.2) | each the type of the response its path reaches, decided by `responseRecordAtLoad.ts` |
 *
 * What is decided is marked on the component
 * (`doenetAttributes.propertyTypes`, by variable name), and on a tag made
 * with `extend` or `copy` of one, from what it copies and what is written in
 * it. The run time reads it, and never works a type out: a reference to the
 * property makes components of the types marked
 * (`StateVariableInitializer.ts`), and a copy passes them on (`Copy.js`). The
 * checks at load read it too: a reference written as a tag
 * (`typeChangeAtLoad.ts`), and the one-type checks of a `<sort>`, a
 * `<shuffle>` and a repeat's `for` (`reorderedItemsAtLoad.ts`).
 *
 * A type that can't be decided from the DoenetML (an answer's responses of
 * more than one type beside a list whose length can change, a choice holding
 * a `<repeat>` of what isn't typed) is not marked, and a reference that reads
 * it is an error at load, `doenet-e0091`, in place of the reference
 * (TYPES-2.3, `referencesToUndecidedTypes`). The component itself still works:
 * an answer grades and records its responses as before.
 *
 * Also reported here: an `<answer>` reading a response from a
 * `<conditionalContent>` that is of one type in one case and of another in
 * another (`doenet-e0082`, TYPES-2.2, CHOICES-1.5), which becomes that error.
 */
import type { SerializedComponent, SerializedAttribute } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { documentReferents } from "./valueReferences";
import { itemReader } from "./reorderedItemsAtLoad";
import { unwrapSource } from "./convertNormalizedDast";
import { attributeOf, literalBoolean, literalText } from "./choiceErrorsAtLoad";
import { sequenceEntryComponentType } from "../sequence";
import { kindOfComponentType } from "../componentKinds";
import { codedDiagnostic } from "../diagnostics";
import { errorComponentState } from "./errors";
import { LIST_INPUT } from "./listInputsAtLoad";
import { publicAliasSubstitutions } from "../../StateVariableNameResolver";
import { typeHasProperty } from "./typeChangeAtLoad";

/**
 * What `doenetAttributes.propertyTypes` holds: a type by variable name, or,
 * for an array whose entries may differ in type (an `<answer>`'s responses,
 * TYPES-2.2), the type of each entry (none for an answer with no responses).
 */
export type PropertyTypes = Record<string, string | string[]>;

/**
 * The components with a property whose type is decided here, by the class
 * that declares it, with the variables decided.
 */
const DECIDED_HERE: Record<string, string[]> = {
    slider: ["value", "items"],
    animateFromSequence: ["value"],
    choiceInput: ["selectedValues"],
    tally: ["categories"],
    markers: ["markers"],
    _componentWithSelectableType: ["value"],
    _componentListWithSelectableType: ["values"],
    answer: [
        "currentResponses",
        "submittedResponses",
        "_currentResponseFields",
        "_submittedResponseFields",
    ],
};

/**
 * The type a response is recorded as of an input with a `componentType` of
 * its own (`Answer.js`'s `currentResponses`), other than a `<choiceInput>`,
 * whose type is decided here. Any other component is recorded as its tag.
 */
const INPUT_RESPONSE_TYPES: Record<string, string> = {
    mathInput: "math",
    textInput: "text",
    booleanInput: "boolean",
    codeEditor: "text",
    fractionInput: "math",
    matrixInput: "matrix",
};

/**
 * The type of a property of a component, read from the DoenetML, by what
 * `propertyTypeOf` finds.
 *
 * - `type`: the type of one value it holds, or, for an array (`several`), of
 *   each entry. A list tag (`numberList`) for a property holding a list as
 *   one value (a `<slider>`'s `items`).
 * - `undecided`: the component's class does not declare it, and the
 *   DoenetML does not decide it.
 */
export type PropertyType =
    | { type: string; several: boolean; variableName: string }
    | { undecided: true; variableName: string };

/**
 * A response of an `<answer>` found in what is written
 * (`answerResponseTypes`): its type, `undefined` when not known, and how
 * many entries it gives, `undefined` when that is not known (a list).
 */
type Response = {
    type: string | undefined;
    count: number | undefined;
    /**
     * The node of the response's source, when it is one written component
     * (ANSWERS-1.2): an input, a component marked a response, or what a reference
     * to a whole component (`$mi`) names. `undefined` when the response has
     * no such source (a property, `$P.x`, or text) or it isn't known.
     */
    source?: number;
};

/**
 * What an `<answer>`'s responses are, read from what is written
 * (`answerResponseInfo`): each response, in order, when known, and the
 * fewest there can be (`minCount`), counting only those made whatever the
 * document does, for the singular `submittedResponse` (ANSWERS-1.2).
 */
export type AnswerResponseInfo = {
    responses: Response[];
    minCount: number;
};

/**
 * What decides the types of the properties of the components of
 * `serializedComponents` (see above), with `referents` the document's
 * (`documentReferents`, typing a repeat's `valueName`).
 */
export function propertyTypeReader({
    componentInfoObjects,
    referents,
}: {
    componentInfoObjects: ComponentInfoObjects;
    referents: ReturnType<typeof documentReferents>;
}) {
    /**
     * Each `<conditionalContent>` an `<answer>` reads a response from that
     * is of one type in one case and of another in another (TYPES-2.2,
     * CHOICES-1.5), with the two types.
     */
    const responseCaseErrors = new Map<
        SerializedComponent,
        { firstType: string; secondType: string }
    >();
    const { componentsByIdx, copiesByCreatedIdx, referentType } = referents;
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;
    let reader: ReturnType<typeof itemReader> | undefined;

    /**
     * The types decided of each component, by its index; `null` while they
     * are being decided, so a component whose type reaches its own (a
     * choice holding `$ci` of its own `<choiceInput>`) is not decided.
     */
    const decided = new Map<number, PropertyTypes | null>();

    // matched exactly, as a tag is (NAMES-1.1, D51)
    function canonical(type: string | undefined) {
        return type === undefined
            ? undefined
            : componentInfoObjects.componentTypeAsWritten(type);
    }

    function inherits(componentType: string, base: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: base,
        });
    }

    function isComposite(componentType: string) {
        return componentInfoObjects.isCompositeComponent({
            componentType,
            includeNonStandard: true,
        });
    }

    /** The reference a `_copy` is of. */
    function refOf(component: SerializedComponent) {
        const extending: any = component.extending;
        return extending
            ? (unwrapSource(extending) as
                  { nodeIdx: number; unresolvedPath: any[] | null } | undefined)
            : undefined;
    }

    /** The tag a `_copy` written as a tag makes, if it is written as one. */
    function tagOf(copy: SerializedComponent) {
        const attribute = copy.attributes?._createComponentOfType;
        return attribute === undefined
            ? undefined
            : canonical(literalText(attribute));
    }

    /**
     * The class, of those `DECIDED_HERE`, a component of `componentType` is
     * built on, if any.
     */
    function decidingClass(componentType: string) {
        return Object.keys(DECIDED_HERE).find((base) =>
            inherits(componentType, base),
        );
    }

    /**
     * What `node` is written as: its tag, its attributes and its children,
     * and, for a tag made with `extend` or `copy` (`<choiceInput
     * extend="$ci">…</choiceInput>`), the attributes and children of what it
     * copies, before its own. `undefined` when that isn't known from the
     * DoenetML.
     */
    function written(
        node: SerializedComponent,
        seen: Set<number> = new Set(),
    ):
        | {
              tag: string;
              attribute: (name: string) => SerializedAttribute | undefined;
              children: (SerializedComponent | string)[];
          }
        | undefined {
        if (seen.has(node.componentIdx)) {
            return undefined;
        }
        seen.add(node.componentIdx);
        if (node.componentType !== "_copy") {
            return {
                tag: node.componentType,
                attribute: (name) => attributeOf(node, name),
                children: node.children ?? [],
            };
        }
        const tag = tagOf(node);
        const ref = refOf(node);
        if (
            tag === undefined ||
            !ref ||
            ref.nodeIdx < 0 ||
            (ref.unresolvedPath ?? []).length > 0
        ) {
            return undefined;
        }
        const source =
            componentsByIdx.get(ref.nodeIdx) ??
            copiesByCreatedIdx.get(ref.nodeIdx);
        const copied = source && written(source, seen);
        if (!copied) {
            return undefined;
        }
        return {
            tag,
            attribute: (name) =>
                attributeOf(node, name) ?? copied.attribute(name),
            children: [...copied.children, ...(node.children ?? [])],
        };
    }

    /**
     * The tag of what a component written in a component (a choice's
     * content, a tally's item) is, read as REFERENCES-2.2 reads it: a bare `$y` is
     * y's tag, a tag made with `extend` or `copy` its own tag. `undefined`
     * when the DoenetML doesn't say.
     */
    function tagOfComponent(component: SerializedComponent) {
        if (component.componentType !== "_copy") {
            return component.componentType;
        }
        const tag = tagOf(component);
        if (tag !== undefined) {
            return tag;
        }
        const ref = refOf(component);
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
            return undefined;
        }
        return referentType(ref.nodeIdx);
    }

    /** The node a reference or a tag made with `extend` names, if known. */
    function nodeOf(component: SerializedComponent) {
        if (component.componentType !== "_copy") {
            return component;
        }
        const ref = refOf(component);
        if (tagOf(component) !== undefined) {
            return component;
        }
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
            return undefined;
        }
        return (
            componentsByIdx.get(ref.nodeIdx) ??
            copiesByCreatedIdx.get(ref.nodeIdx)
        );
    }

    /**
     * The type a value of `component`, written as a choice's content, is
     * read as by `<choiceInput>`: whether it is a math (`Choice.js`'s
     * `math`: a math or number value, or LaTeX). `undefined` when the
     * DoenetML doesn't say.
     */
    function isMathContent(
        component: SerializedComponent | string,
    ): boolean | undefined {
        if (typeof component === "string") {
            return false;
        }
        if (component.componentType === "_error") {
            // an error, as one in place of a reference whose type isn't
            // decided (`doenet-e0091`), holds no math
            return false;
        }
        if (component.componentType === "_copy") {
            const ref = refOf(component);
            const path = ref?.unresolvedPath ?? [];
            if (tagOf(component) === undefined && ref && path.length > 0) {
                // a property (`$P.x`), as its type says
                const property = propertyOfReference(component);
                if (!property || "undecided" in property || property.several) {
                    return undefined;
                }
                return isMathType(property.type, undefined);
            }
        }
        const tag = tagOfComponent(component);
        if (tag === undefined) {
            return undefined;
        }
        return isMathType(tag, nodeOf(component));
    }

    /**
     * Whether a component of `tag` (`node`, if known) holds a math, read as
     * `isMathContent` reads it.
     */
    function isMathType(
        tag: string,
        node: SerializedComponent | undefined,
    ): boolean | undefined {
        if (!allClasses[tag]) {
            return undefined;
        }
        if (isComposite(tag)) {
            // A composite that makes only components that hold no math, as
            // its class declares (`allowInSchemaAsComponent`: a `<lorem>`
            // makes texts or paragraphs), holds none; what any other makes
            // isn't known here.
            const makes = allClasses[tag].allowInSchemaAsComponent;
            return Array.isArray(makes) &&
                makes.length > 0 &&
                makes.every(
                    (made: string) =>
                        !isComposite(made) &&
                        isMathType(made, undefined) === false,
                )
                ? false
                : undefined;
        }
        if (allClasses[tag].listEntryComponentType !== undefined) {
            // the list of its entries, not one math
            return false;
        }
        const kind = kindOfComponentType(
            tag,
            componentInfoObjects,
            undefined,
            node ? valueTypesOf(node) : undefined,
        );
        if (kind?.kind === "value") {
            return kind.type === "math";
        }
        if (kind === undefined && decidingClass(tag) !== undefined) {
            // an input whose type is not decided
            return undefined;
        }
        // Something with no math value of its own is read by its LaTeX, as
        // an `<m>` is.
        const info: any = componentInfoObjects.publicStateVariableInfo[tag];
        return info?.stateVariableDescriptions?.latex !== undefined;
    }

    /**
     * The choices of a `<choiceInput>` written as `children`, through what
     * makes them (a `<repeat>`'s template, a `<group>`, a `<sort>` or
     * `<shuffle>`, the options of a `<select>`, the cases of a
     * `<conditionalContent>`), and whether there
     * may be others not known.
     */
    function choicesIn(
        children: (SerializedComponent | string)[],
        found: { choices: SerializedComponent[]; unknown: boolean },
        seen: Set<number>,
    ) {
        for (const child of children) {
            if (typeof child !== "object" || seen.has(child.componentIdx)) {
                continue;
            }
            const type = tagOfComponent(child);
            if (
                type === "choice" &&
                child.componentType === "_copy" &&
                tagOf(child) === undefined
            ) {
                // A bare `$c` is not a choice but whether it was submitted
                // (its `submitted`), a boolean the `<choiceInput>` ignores.
                continue;
            }
            if (type === "choice") {
                const node = nodeOf(child);
                if (node) {
                    found.choices.push(node);
                } else {
                    found.unknown = true;
                }
                continue;
            }
            if (child.componentType === "_copy") {
                const node = nodeOf(child);
                if (
                    node &&
                    node !== child &&
                    type !== undefined &&
                    (type === "group" || isComposite(type))
                ) {
                    choicesIn(
                        [node],
                        found,
                        new Set(seen).add(child.componentIdx),
                    );
                } else if (type === undefined || isComposite(type)) {
                    found.unknown = true;
                }
                continue;
            }
            if (
                [
                    "repeat",
                    "repeatForSequence",
                    "group",
                    "select",
                    "option",
                    "conditionalContent",
                    "case",
                    // which reorder their children, but make no others
                    "sort",
                    "shuffle",
                    // a `<list>` of objects or content
                    "list",
                ].includes(child.componentType)
            ) {
                choicesIn(
                    child.children ?? [],
                    found,
                    new Set(seen).add(child.componentIdx),
                );
            } else if (isComposite(child.componentType)) {
                found.unknown = true;
            }
        }
        return found;
    }

    /**
     * The content of a choice, as written, if known. Blank text is kept, as
     * the choice keeps it (`includeBlankStringChildren`): a `<math>` with
     * space around it is not one math (`Choice.js`'s `math`), so the choice
     * is a text.
     */
    function choiceContent(choice: SerializedComponent) {
        return written(choice)?.children;
    }

    /** A `<choiceInput>`'s `selectedValues` (`ChoiceInput.js`). */
    function choiceInputType(
        children: (SerializedComponent | string)[],
    ): string | undefined {
        const { choices, unknown } = choicesIn(
            children,
            { choices: [], unknown: false },
            new Set(),
        );
        let allMath = choices.length > 0;
        let undecided = unknown;
        for (const choice of choices) {
            const content = choiceContent(choice);
            if (content === undefined) {
                undecided = true;
                continue;
            }
            // more than one child (blank text among them), or none, is
            // read as a text
            const math =
                content.length === 1 ? isMathContent(content[0]) : false;
            if (math === undefined) {
                undecided = true;
            } else if (!math) {
                // A choice that is a text makes them all texts, whatever
                // the others are.
                return "text";
            }
        }
        if (undecided) {
            return undefined;
        }
        return allMath ? "math" : "text";
    }

    /** A selectable type's `type` (`ComponentWithSelectableType.js`). */
    function selectableType(attribute: SerializedAttribute | undefined) {
        const type =
            attribute === undefined
                ? undefined
                : literalText(attribute)?.toLowerCase();
        if (type === "text" || type === "letters") {
            return "text";
        }
        if (type === "math" || type === "boolean") {
            return type;
        }
        return "number";
    }

    /**
     * A `<tally>`'s `categories` (`CountOperators.js`): of its `type` when
     * they are written, else of the type of the values it counts: a number
     * when every value is a number by its tag, a math when they are numbers
     * and maths, with at least one math (D44: number and math are one type;
     * text pieces with no `type` are maths, D46 part 1 item 8), and a text
     * otherwise, or with none.
     */
    function tallyType(
        node: SerializedComponent,
        attribute: (name: string) => SerializedAttribute | undefined,
        children: (SerializedComponent | string)[],
    ): string | undefined {
        if (attribute("categories") !== undefined) {
            const typeAttribute = attribute("type");
            if (typeAttribute === undefined) {
                return "text";
            }
            const type = literalText(typeAttribute)?.toLowerCase();
            if (type === "letters" || type === "text") {
                return "text";
            }
            // as its `_componentListWithSelectableType` reads it
            return type === "math" || type === "boolean" ? type : "number";
        }
        reader ??= itemReader({ componentInfoObjects, referents });
        // each component a wrapper of several (a `<group>`) holds, as the
        // tally counts each
        const seen = new Set([node.componentIdx]);
        const { items, unknown } = reader.eachComponent(
            reader.itemsOfChildren(children, seen),
            seen,
        );
        if (
            items.some(
                (item) =>
                    item.kind === "one" &&
                    !inherits(item.tag, "number") &&
                    !inherits(item.tag, "math"),
            )
        ) {
            return "text";
        }
        if (unknown) {
            return undefined;
        }
        if (items.length === 0) {
            return "text";
        }
        return items.some(
            (item) => item.kind === "one" && inherits(item.tag, "math"),
        )
            ? "math"
            : "number";
    }

    /** `<markers>`' `markers` (`Markers.js`): any text makes them texts. */
    function markersType(
        children: (SerializedComponent | string)[],
    ): string | undefined {
        let unknown = false;
        for (const child of children) {
            if (typeof child !== "object") {
                continue;
            }
            const tag = tagOfComponent(child);
            if (tag === undefined) {
                unknown = true;
            } else if (inherits(tag, "text")) {
                return "text";
            }
        }
        return unknown
            ? undefined
            : children.some(
                    (child) =>
                        typeof child === "object" &&
                        inherits(tagOfComponent(child)!, "number"),
                )
              ? "number"
              : "text";
    }

    /**
     * The node of the source of the response `component` is recorded as
     * (ANSWERS-1.2): a reference to a whole component (`$mi`) names it, and any
     * other component written as one is its own; a reference to a
     * property (`$P.x`) has none.
     */
    function sourceOf(component: SerializedComponent): number | undefined {
        if (
            component.componentType === "_copy" &&
            tagOf(component) === undefined
        ) {
            const ref = refOf(component);
            return ref &&
                ref.nodeIdx >= 0 &&
                (ref.unresolvedPath ?? []).length === 0
                ? ref.nodeIdx
                : undefined;
        }
        return component.componentIdx;
    }

    /**
     * Whether the `<choiceInput>` `node` is written to select several
     * (`selectMultiple`): `undefined` when that isn't known, written as a
     * reference.
     */
    function selectsMultiple(node: SerializedComponent): boolean | undefined {
        const attribute: any = written(node)?.attribute("selectMultiple");
        if (attribute === undefined) {
            return false;
        }
        const boolean = literalBoolean(attribute);
        if (boolean !== undefined) {
            return boolean;
        }
        if (
            attribute.type !== "primitive" &&
            Array.isArray(attribute.children) &&
            attribute.children.length === 0
        ) {
            return true;
        }
        const text = literalText(attribute)?.trim().toLowerCase();
        return text === "true" || text === ""
            ? true
            : text === "false"
              ? false
              : undefined;
    }

    /**
     * The response a component `component` written as one is recorded as
     * (`Answer.js`'s `currentResponses`): an input as its value's type, a
     * reference (`$mi`, a value reference) as what it reads, a list as its
     * entries, of any number, and any other component by what it has
     * (`responseRead`). A response that is missing when the document runs
     * (an index past the end, a reference to a `<choiceInput>` with nothing
     * selected) is recorded as a missing value of the same type (D52
     * decision 1), so whether it may be missing doesn't change its type.
     */
    function responseOf(
        component: SerializedComponent | string,
        inAward = false,
    ): Response {
        const response = responseRead(component, inAward);
        return typeof component === "string"
            ? response
            : { ...response, source: sourceOf(component) };
    }

    /**
     * The type of the entry an index into a list the author writes names
     * (`$ml[3]` of a `<mathList>`), its entry type, also past its end, where
     * it is missing of that type. `undefined` for any other reference.
     */
    function listEntryOfReference(ref: {
        nodeIdx: number;
        unresolvedPath: any[] | null;
    }) {
        const path = ref.unresolvedPath ?? [];
        if (
            path.length !== 1 ||
            path[0]?.name !== "" ||
            (path[0].index ?? []).length !== 1
        ) {
            return undefined;
        }
        const tag = referentType(ref.nodeIdx);
        return tag === undefined
            ? undefined
            : allClasses[tag]?.listEntryComponentType;
    }

    /**
     * The response `component` is read as, `inAward` when it is in an
     * `<award>` rather than a `<considerAsResponses>` or an input.
     */
    function responseRead(
        component: SerializedComponent | string,
        inAward: boolean,
    ): Response {
        if (typeof component === "string") {
            return { type: "text", count: 1 };
        }
        let tag: string | undefined;
        let node: SerializedComponent | undefined;
        if (
            component.componentType === "_copy" &&
            tagOf(component) === undefined
        ) {
            const ref = refOf(component);
            if (ref && ref.nodeIdx < 0) {
                // names nothing: recorded as a blank math
                return { type: "math", count: 1 };
            }
            const entry = ref && listEntryOfReference(ref);
            if (entry !== undefined) {
                return { type: entry, count: 1 };
            }
            if (ref && (ref.unresolvedPath ?? []).length > 0) {
                const property = propertyOfReference(component);
                if (!property && namesNoProperty(ref)) {
                    // names nothing (`doenet-w0104`): recorded as a blank
                    // math, as a name of nothing is
                    return { type: "math", count: 1 };
                }
                if (!property || "undecided" in property) {
                    return { type: undefined, count: undefined };
                }
                return property.several
                    ? { type: property.type, count: undefined }
                    : { type: property.type, count: 1 };
            }
            // a bare `$y` reads y's value: an input's, as its type, or a
            // component of its tag
            tag = tagOfComponent(component);
            node = nodeOf(component);
            if (
                tag !== undefined &&
                allClasses[tag]?.variableForImplicitProp &&
                !inherits(tag, "choiceInput")
            ) {
                const valueType = valueTypeOfInput(tag, node);
                if (valueType !== undefined) {
                    return { type: valueType, count: 1 };
                }
            }
        } else {
            tag = tagOfComponent(component);
            node = nodeOf(component);
        }
        if (component.componentType === "collect") {
            // `<collect isResponse>`: each component it collects, of the tag
            // it collects, of a number not known
            const collected = attributeOf(component, "componentType");
            const type = collected && canonical(literalText(collected)?.trim());
            return type === undefined || isComposite(type)
                ? { type: undefined, count: undefined }
                : {
                      type: responseOfTag(type, undefined, inAward).type,
                      count: undefined,
                  };
        }
        return responseOfTag(tag, node, inAward);
    }

    /**
     * The response a component of `tag` (`node`, if known) is recorded as,
     * `inAward` as for `responseRead`.
     */
    function responseOfTag(
        tag: string | undefined,
        node: SerializedComponent | undefined,
        inAward: boolean,
    ): Response {
        if (tag === undefined || tag === "group" || isComposite(tag)) {
            return { type: undefined, count: undefined };
        }
        const entry = allClasses[tag]?.listEntryComponentType;
        if (entry !== undefined) {
            // one response holding the list (ANSWERS-1.2), of the list's tag
            return { type: tag, count: 1 };
        }
        if (inherits(tag, "choiceInput")) {
            const type = node
                ? propertyTypesOf(node).selectedValues
                : undefined;
            // a `<choiceInput selectMultiple>` is one response holding a
            // list of what is selected (ANSWERS-1.2), a `<list>` of its type
            const several = node ? selectsMultiple(node) : false;
            return {
                type:
                    typeof type !== "string" || several === undefined
                        ? undefined
                        : several
                          ? `${type}List`
                          : type,
                count: 1,
            };
        }
        if (inherits(tag, LIST_INPUT)) {
            // a `<mathInput list>` is one response holding a list of maths
            // (D81 item 3, ANSWERS-1.2)
            return { type: "mathList", count: 1 };
        }
        const inputType = Object.entries(INPUT_RESPONSE_TYPES).find(([input]) =>
            inherits(tag!, input),
        )?.[1];
        if (inputType !== undefined) {
            return { type: inputType, count: 1 };
        }
        // Any other component is recorded by what it has
        // (`currentResponses`, as `wholeReferentResponse` in `ValueRef.js`):
        // its `values`, each as its tag; its `value`, as its tag; else an
        // empty text (a `<line>`, an `<m>`). One with only a `formula` (a
        // function) is a math in an award, which reads its formula, and an
        // empty text in a `<considerAsResponses>`, which doesn't.
        const info: any = componentInfoObjects.stateVariableInfo[tag];
        const has = (name: string) =>
            name in (info?.stateVariableDescriptions ?? {}) ||
            name in (info?.aliases ?? {});
        if (has("values")) {
            return { type: tag, count: undefined };
        }
        if (has("value")) {
            return { type: tag, count: 1 };
        }
        if (has("formula") && inAward) {
            return { type: "math", count: 1 };
        }
        return { type: "text", count: 1 };
    }

    /**
     * The type of the value a bare reference to a component of `tag`
     * (`node`) reads (its implicit property), as its class declares it or
     * as decided here. `undefined` when not known.
     */
    function valueTypeOfInput(
        tag: string,
        node: SerializedComponent | undefined,
    ) {
        const variable = allClasses[tag]?.variableForImplicitProp;
        const decided = node ? propertyTypesOf(node)[variable] : undefined;
        if (typeof decided === "string") {
            return decided;
        }
        const info: any = componentInfoObjects.publicStateVariableInfo[tag];
        const description = info?.stateVariableDescriptions?.[variable];
        const declared = description?.createComponentOfType;
        if (typeof declared !== "string") {
            return undefined;
        }
        // a value that is a list of entries (a `<mathInput list>`'s
        // `items`) is one list, a `<list>` of their type (D81 item 3, ANSWERS-1.2)
        if (description.isArray && allClasses[`${declared}List`]) {
            return `${declared}List`;
        }
        return declared;
    }

    /**
     * The responses the components `components`, written in an `<award>`,
     * hold: one marked a response (`isResponse` written, or a reference
     * `referencesAreResponses` names, `named`), or, in `potential`, a
     * reference the answer's sugar marked `isPotentialResponse`; and those
     * of what they hold. Those in a `<conditionalContent>` follow CHOICES-1.5's
     * every-branch rule (`caseResponses`); those in another composite (a
     * `<select>`, a `<repeat>`) are of a number not known; a reference
     * copying a component written with `isResponse` is a response not known.
     */
    function awardResponses(
        components: (SerializedComponent | string)[],
        named: { nodeIdx: number; path: string }[],
        found: { responses: Response[]; potential: Response[] },
    ) {
        for (const component of components) {
            if (typeof component !== "object") {
                continue;
            }
            if (isMarkedResponse(component, named)) {
                found.responses.push(responseOf(component, true));
                continue;
            }
            if (isMarkedPotential(component)) {
                found.potential.push(responseOf(component, true));
                continue;
            }
            if (
                component.componentType === "_copy" &&
                copiesResponses(component)
            ) {
                // made, when the document runs, of copies of responses
                // (`$g` of a `<group>` holding `<math isResponse>`), whose
                // number and place are not known here
                found.responses.push({ type: undefined, count: undefined });
                continue;
            }
            if (
                component.componentType !== "_copy" &&
                component.componentType !== "conditionalContent" &&
                component.componentType !== "group" &&
                isComposite(component.componentType)
            ) {
                // a `<select>`, a `<repeat>`, …: which of the responses it
                // holds it makes, how many times and in what order, is not
                // known here
                const held = awardResponses(
                    [
                        ...Object.values(component.attributes ?? {}).flatMap(
                            (attribute: any) =>
                                attribute.type === "component" &&
                                attribute.component
                                    ? [attribute.component]
                                    : [],
                        ),
                        ...(component.children ?? []),
                    ],
                    named,
                    { responses: [], potential: [] },
                );
                found.responses.push(...ofUnknownCount(held.responses));
                found.potential.push(...ofUnknownCount(held.potential));
                continue;
            }
            if (component.componentType === "conditionalContent") {
                const cases: {
                    responses: Response[];
                    potential: Response[];
                }[] = [];
                for (const part of component.children ?? []) {
                    if (typeof part !== "object") {
                        continue;
                    }
                    cases.push(
                        awardResponses(part.children ?? [], named, {
                            responses: [],
                            potential: [],
                        }),
                    );
                }
                const merged = caseResponses(component, cases);
                found.responses.push(...merged.responses);
                found.potential.push(...merged.potential);
                continue;
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    awardResponses([attr.component], named, found);
                }
            }
            awardResponses(component.children ?? [], named, found);
        }
        return found;
    }

    /**
     * The responses of the cases of a `<conditionalContent>`, by the
     * every-branch rule (CHOICES-1.5): what each case holds when every case
     * holds responses of the same types and number; else, as their number
     * is not known, one response of a number not known, of the one type
     * they share, if they share one. A response of different types in
     * different cases (the first a `<math>` in one case and a `<text>` in
     * another) is an error (`responseCaseErrors`), and the responses are
     * not known. With no `<else>`, no case may be shown, holding none.
     */
    function caseResponses(
        container: SerializedComponent,
        writtenCases: { responses: Response[]; potential: Response[] }[],
    ): { responses: Response[]; potential: Response[] } {
        // an `<else>`, which sugar makes a `<case>` with no `condition`
        const hasElse = (container.children ?? []).some(
            (child) =>
                typeof child === "object" &&
                (child.componentType === "else" ||
                    (child.componentType === "case" &&
                        attributeOf(child, "condition") === undefined)),
        );
        const cases = hasElse
            ? writtenCases
            : [...writtenCases, { responses: [], potential: [] }];
        if (cases.every((c) => c.responses.length + c.potential.length === 0)) {
            return { responses: [], potential: [] };
        }
        const signature = (r: Response[]) =>
            r.map((x) => `${x.type}:${x.count}`).join(",");
        const first = cases[0];
        if (
            cases.every(
                (c) =>
                    signature(c.responses) === signature(first.responses) &&
                    signature(c.potential) === signature(first.potential),
            )
        ) {
            return first;
        }
        const conflict =
            typesInCases(cases.map((c) => c.responses)) ??
            typesInCases(cases.map((c) => c.potential));
        if (conflict) {
            responseCaseErrors.set(container, {
                firstType: conflict[0],
                secondType: conflict[1],
            });
            return {
                responses: [{ type: undefined, count: undefined }],
                potential: [],
            };
        }
        // not as many in each case
        return {
            responses: ofUnknownCount(cases.flatMap((c) => c.responses)),
            potential: ofUnknownCount(cases.flatMap((c) => c.potential)),
        };
    }

    /**
     * The responses `responses`, when it is not known how many of them are
     * made or in what order: none when there are none, else one response
     * of a number not known, of the one type they share, if they share one.
     */
    function ofUnknownCount(responses: Response[]): Response[] {
        if (responses.length === 0) {
            return [];
        }
        const types = new Set(responses.map((x) => x.type));
        return [
            {
                type: types.size === 1 ? [...types][0] : undefined,
                count: undefined,
            },
        ];
    }

    /**
     * Whether the reference or tag made with `extend` or `copy` `component`
     * copies a component written with `isResponse` that what it names holds
     * (`$g` of a `<group>` holding `<math isResponse>`): the copy is a
     * response too when the document runs.
     */
    function copiesResponses(
        component: SerializedComponent,
        seen: Set<number> = new Set(),
    ): boolean {
        const ref = refOf(component);
        if (!ref || ref.nodeIdx < 0 || seen.has(ref.nodeIdx)) {
            return false;
        }
        seen.add(ref.nodeIdx);
        const node =
            componentsByIdx.get(ref.nodeIdx) ??
            copiesByCreatedIdx.get(ref.nodeIdx);
        if (node === undefined) {
            return false;
        }
        const holdsResponse = (
            pieces: (SerializedComponent | string)[],
        ): boolean =>
            pieces.some((piece) => {
                if (typeof piece !== "object" || piece === null) {
                    return false;
                }
                if (isMarkedResponse(piece, [])) {
                    return true;
                }
                if (
                    piece.componentType === "_copy" &&
                    copiesResponses(piece, seen)
                ) {
                    return true;
                }
                return holdsResponse([
                    ...Object.values(piece.attributes ?? {}).flatMap(
                        (attribute: any) =>
                            attribute.type === "component" &&
                            attribute.component
                                ? [attribute.component]
                                : [],
                    ),
                    ...(piece.children ?? []),
                ]);
            });
        return (
            holdsResponse(node.children ?? []) ||
            (node.componentType === "_copy" && copiesResponses(node, seen))
        );
    }

    /**
     * Two types one response has in different cases, `responsesOfCases`
     * the responses of each case in order, or `undefined` when none has.
     * Responses are compared by place, up to the first whose number of
     * entries is not known (a list), after which places don't line up.
     */
    function typesInCases(
        responsesOfCases: Response[][],
    ): [string, string] | undefined {
        for (let place = 0; ; place++) {
            const atPlace = responsesOfCases.flatMap((r) =>
                r.length > place ? [r[place]] : [],
            );
            if (atPlace.length === 0) {
                return undefined;
            }
            const types = [
                ...new Set(
                    atPlace.flatMap((x) =>
                        x.type === undefined ? [] : [x.type],
                    ),
                ),
            ];
            if (types.length > 1) {
                return [types[0], types[1]];
            }
            if (atPlace.some((x) => x.count !== 1)) {
                return undefined;
            }
        }
    }

    /**
     * Whether `component` is written with `isResponse` (true), or is a
     * reference an award's `referencesAreResponses` names (`named`, as
     * `Award.js` marks it when the document runs).
     */
    function isMarkedResponse(
        component: SerializedComponent,
        named: { nodeIdx: number; path: string }[],
    ) {
        const attribute: any = attributeOf(component, "isResponse");
        if (attribute !== undefined) {
            // read as the document reads the boolean it is made into
            // (`createPrimitiveFromAttribute`): written with no value, or
            // as `true` in any case. A tag made with `extend`, a
            // `<collect>`, a `<module>` and a `<repeat>` hold it as written.
            if (
                (attribute.type !== "primitive" &&
                    Array.isArray(attribute.children) &&
                    attribute.children.length === 0) ||
                literalText(attribute)?.toLowerCase() === "true"
            ) {
                return true;
            }
        }
        if (component.componentType !== "_copy" || named.length === 0) {
            return false;
        }
        const ref = refOf(component);
        if (!ref) {
            return false;
        }
        const path = JSON.stringify(
            (ref.unresolvedPath ?? []).map((part: any) => part.name),
        );
        return named.some((n) => n.nodeIdx === ref.nodeIdx && n.path === path);
    }

    /**
     * The children of a case, through the `<group>` with no attributes that
     * its sugar wraps them in.
     */
    function withoutSugarGroup(children: (SerializedComponent | string)[]) {
        const shown = children.filter(
            (child) => typeof child !== "string" || child.trim() !== "",
        );
        const [only] = shown;
        if (
            shown.length === 1 &&
            typeof only === "object" &&
            only.componentType === "group" &&
            Object.keys(only.attributes ?? {}).length === 0
        ) {
            return only.children ?? [];
        }
        return children;
    }

    /** Whether the answer's sugar marked `component` a potential response. */
    function isMarkedPotential(component: SerializedComponent) {
        const attribute = attributeOf(component, "isPotentialResponse");
        return (
            attribute !== undefined &&
            literalText(attribute)?.toLowerCase() === "true"
        );
    }

    /** The inputs written `forAnswer` the `<answer>` `answerIdx`. */
    function inputsForAnswer(answerIdx: number) {
        const inputs: SerializedComponent[] = [];
        for (const component of componentsByIdx.values()) {
            const attribute: any = attributeOf(component, "forAnswer");
            if (attribute?.type !== "references") {
                continue;
            }
            for (const reference of attribute.references ?? []) {
                const ref =
                    typeof reference === "object" && reference?.extending
                        ? refOf(reference)
                        : undefined;
                if (
                    ref?.nodeIdx === answerIdx &&
                    (ref.unresolvedPath ?? []).length === 0
                ) {
                    inputs.push(component);
                }
            }
        }
        return inputs;
    }

    /**
     * The references an `<award>`'s `referencesAreResponses` (`attribute`)
     * names, each by what it resolved to and the names after it.
     */
    function referencesNamed(attribute: any) {
        // as an `<award>` holds it (`references`), or as written on a tag
        // made with `copy` (`<award copy="$aw" referencesAreResponses="$mi"/>`),
        // which holds it unresolved, its references among its children
        const references =
            attribute?.type === "references"
                ? (attribute.references ?? [])
                : Array.isArray(attribute?.children)
                  ? attribute.children
                  : [];
        return references.flatMap((reference: any) => {
            const ref =
                reference?.componentType === "_copy"
                    ? refOf(reference)
                    : undefined;
            return ref
                ? [
                      {
                          nodeIdx: ref.nodeIdx,
                          path: JSON.stringify(
                              (ref.unresolvedPath ?? []).map(
                                  (part: any) => part.name,
                              ),
                          ),
                      },
                  ]
                : [];
        });
    }

    /**
     * Whether the `<answer>` `node`, with children `children`, skips the
     * input its sugar made when it is first (`skippedFirstInput` in
     * `Answer.js`): unless an award compares the input with what it holds
     * (one written with content and no `<when>`), or the answer is
     * `handGraded`, it is skipped, and it is skipped when there is another
     * input too. `undefined` when the DoenetML doesn't say: `handGraded`
     * written as a reference, or a composite among the children, which may
     * make inputs.
     */
    function skipsSugaredInput(
        node: SerializedComponent,
        children: (SerializedComponent | string)[],
    ): boolean | undefined {
        let numInputs = 0;
        let requiresInput = false;
        for (const child of children) {
            if (typeof child !== "object") {
                continue;
            }
            const tag = tagOfComponent(child);
            if (tag === undefined) {
                return undefined;
            }
            if (inherits(tag, "_input")) {
                numInputs++;
            } else if (inherits(tag, "award")) {
                const award = written(child);
                if (!award) {
                    return undefined;
                }
                const content = award.children.filter(
                    (c) => typeof c === "object" || c.trim() !== "",
                );
                if (
                    content.length > 0 &&
                    !content.some(
                        (c) =>
                            typeof c === "object" && c.componentType === "when",
                    )
                ) {
                    requiresInput = true;
                }
            } else if (tag === "group" || isComposite(tag)) {
                return undefined;
            }
        }
        if (numInputs > 1) {
            return true;
        }
        let handGraded: boolean | undefined = false;
        const attribute: any = attributeOf(node, "handGraded");
        if (attribute !== undefined) {
            const text =
                attribute.type !== "primitive" &&
                Array.isArray(attribute.children) &&
                attribute.children.length === 0
                    ? "true"
                    : literalText(attribute)?.trim().toLowerCase();
            handGraded =
                text === "true" || text === ""
                    ? true
                    : text === "false"
                      ? false
                      : undefined;
        }
        if (requiresInput || handGraded === true) {
            return false;
        }
        return handGraded === undefined ? undefined : true;
    }

    /**
     * The types of an `<answer>`'s responses (`currentResponses`, TYPES-2.2),
     * read from what is written as `Answer.js` reads them when the document
     * runs: the inputs written `forAnswer` it, then, in order, the responses
     * its awards hold, its inputs, and what its `<considerAsResponses>`
     * holds; or, with none of those, the references its awards hold, which
     * its sugar marked potential responses.
     *
     * The type of each entry, in order, when the number each gives and
     * their order are known; else the one type they share, whatever their number; else
     * `undefined`, not decided. The input its sugar made, which it skips
     * when its awards read other inputs (`skippedFirstInput`), is left out
     * or kept in its place as `skipsSugaredInput` decides, and, where that
     * isn't known, counted only among the types they share.
     */
    function answerResponseTypes(
        node: SerializedComponent,
        children: (SerializedComponent | string)[],
    ): string | string[] | undefined {
        const info = answerResponseInfo(node, children);
        if (info === undefined) {
            return undefined;
        }
        const { responses: chosen, orderKnown } = info;
        if (chosen.length === 0) {
            return [];
        }
        if (chosen.some((r) => r.type === undefined)) {
            return undefined;
        }
        const types = [...new Set(chosen.map((r) => r.type!))];
        if (types.length === 1) {
            return types[0];
        }
        if (orderKnown && chosen.every((r) => r.count !== undefined)) {
            // each response's entries, as many as it gives
            return chosen.flatMap((r) => Array(r.count!).fill(r.type!));
        }
        return undefined;
    }

    const responseInfos = new Map<
        number,
        (AnswerResponseInfo & { orderKnown: boolean }) | undefined | null
    >();

    /**
     * What the `<answer>` `node`'s responses are, read as
     * `answerResponseTypes` reads them: the responses, in order, whether
     * their order is known, and the fewest there can be. `undefined` when
     * not decided (an answer copying another written with children, an
     * award copied in ways not read here).
     */
    function answerResponseInfo(
        node: SerializedComponent,
        children: (SerializedComponent | string)[],
    ): (AnswerResponseInfo & { orderKnown: boolean }) | undefined {
        const idx = node.componentIdx;
        if (responseInfos.has(idx)) {
            return responseInfos.get(idx) ?? undefined;
        }
        responseInfos.set(idx, null);
        const info = readAnswerResponseInfo(node, children);
        responseInfos.set(idx, info);
        return info;
    }

    function readAnswerResponseInfo(
        node: SerializedComponent,
        children: (SerializedComponent | string)[],
    ): (AnswerResponseInfo & { orderKnown: boolean }) | undefined {
        const ownChildren = (node.children ?? []).filter(
            (child) => typeof child !== "string" || child.trim() !== "",
        );
        if (node.componentType === "_copy" && ownChildren.length === 0) {
            // A tag made with `extend` or `copy` that writes nothing of its
            // own has the responses of what it copies, whose types it keeps
            // (`Copy.js`): those decided of it, so a reference to the copy
            // (`$a2.currentResponses` of `<answer extend="$a" name="a2"/>`)
            // is typed as one to its source is.
            const ref = refOf(node);
            const source =
                ref &&
                ref.nodeIdx >= 0 &&
                (ref.unresolvedPath ?? []).length === 0
                    ? (componentsByIdx.get(ref.nodeIdx) ??
                      copiesByCreatedIdx.get(ref.nodeIdx))
                    : undefined;
            const sourceWritten = source && written(source);
            return source && sourceWritten
                ? answerResponseInfo(source, sourceWritten.children)
                : undefined;
        }
        let anyAwardCopied = false;
        const responses: Response[] = [];
        const potential: Response[] = [];
        const uncertain: Response[] = [];
        let orderKnown = true;

        const forAnswer = inputsForAnswer(node.componentIdx);
        if (forAnswer.length > 1) {
            orderKnown = false;
        }
        responses.push(...forAnswer.map((input) => responseOf(input)));

        const skipSugared = skipsSugaredInput(node, children);
        let firstInput = true;
        for (const child of children) {
            if (typeof child !== "object") {
                continue;
            }
            const tag = tagOfComponent(child);
            if (tag === undefined) {
                continue;
            }
            if (inherits(tag, "award")) {
                // An `<award copy="$aw"/>` holds its source's children, then
                // those written in it (COPIES-1.1), when the DoenetML gives its
                // source (`written`).
                const award = written(child);
                if (!award) {
                    return undefined;
                }
                anyAwardCopied ||= child.componentType === "_copy";
                const found = awardResponses(
                    award.children,
                    referencesNamed(award.attribute("referencesAreResponses")),
                    { responses: [], potential: [] },
                );
                responses.push(...found.responses);
                potential.push(...found.potential);
            } else if (inherits(tag, "_input")) {
                const response = responseOf(child);
                if (
                    firstInput &&
                    child.doenetAttributes?.createdFromSugar &&
                    !inherits(tag, "choiceInput")
                ) {
                    // skipped, or not, as its awards decide
                    // (`skippedFirstInput`)
                    if (skipSugared === undefined) {
                        uncertain.push(response);
                        orderKnown = false;
                    } else if (!skipSugared) {
                        responses.push(response);
                    }
                } else {
                    responses.push(response);
                }
                firstInput = false;
            } else if (inherits(tag, "considerAsResponses")) {
                for (const held of child.children ?? []) {
                    if (typeof held === "string") {
                        if (held.trim() !== "") {
                            responses.push(responseOf(held));
                        }
                        continue;
                    }
                    if (held.componentType === "conditionalContent") {
                        const cases = (held.children ?? [])
                            .filter(
                                (part): part is SerializedComponent =>
                                    typeof part === "object",
                            )
                            .map((part) => ({
                                responses: withoutSugarGroup(
                                    part.children ?? [],
                                )
                                    .filter(
                                        (c) =>
                                            typeof c === "object" ||
                                            c.trim() !== "",
                                    )
                                    .map((c) => responseOf(c)),
                                potential: [],
                            }));
                        responses.push(...caseResponses(held, cases).responses);
                        continue;
                    }
                    responses.push(responseOf(held));
                }
            }
        }

        const usePotential = responses.length === 0 && uncertain.length === 0;
        const chosen = usePotential ? potential : [...responses, ...uncertain];
        if (chosen.length === 0 && anyAwardCopied) {
            // No responses, as written: none to give a type. One that copies
            // an award, whose references may be marked responses in ways not
            // read here, is not decided.
            return undefined;
        }
        // made whatever the document does: not the input its sugar may skip
        const minCount = (usePotential ? potential : responses).reduce(
            (sum, r) => sum + (r.count ?? 0),
            0,
        );
        return { responses: chosen, minCount, orderKnown };
    }

    /**
     * The types decided here of the properties of `node`, a component or a
     * tag made with `extend` or `copy`, by variable name (see above).
     */
    function propertyTypesOf(node: SerializedComponent): PropertyTypes {
        const idx = node.componentIdx;
        if (decided.has(idx)) {
            return decided.get(idx) ?? {};
        }
        decided.set(idx, null);
        const result: PropertyTypes = {};
        const ofNode = written(node);
        const base = ofNode && decidingClass(ofNode.tag);
        if (ofNode && base) {
            const { attribute, children } = ofNode;
            const set = (name: string, type: string | undefined) => {
                if (type !== undefined) {
                    result[name] = type;
                }
            };
            if (base === "slider") {
                const type = selectableType(attribute("type"));
                const sliderType = type === "text" ? "text" : "number";
                set("value", sliderType);
                set("items", `${sliderType}List`);
            } else if (base === "animateFromSequence") {
                set("value", sequenceEntryComponentType(attribute("type")));
            } else if (base === "choiceInput") {
                set("selectedValues", choiceInputType(children));
            } else if (base === "tally") {
                set("categories", tallyType(node, attribute, children));
            } else if (base === "markers") {
                set("markers", markersType(children));
            } else if (base === "_componentWithSelectableType") {
                set("value", selectableType(attribute("type")));
            } else if (base === "_componentListWithSelectableType") {
                set("values", selectableType(attribute("type")));
            } else if (base === "answer") {
                const types = answerResponseTypes(node, children);
                if (types !== undefined) {
                    result.currentResponses = types;
                    // what was submitted is of the types the DoenetML gives,
                    // never those saved (TYPES-2.4)
                    result.submittedResponses = types;
                    // the singulars, the first response's (ANSWERS-1.2, D88)
                    const first = typeof types === "string" ? types : types[0];
                    if (typeof first === "string") {
                        result.currentResponse = first;
                        result.submittedResponse = first;
                    }
                }
                // Each field slot of its record of responses
                // (`responseRecordAtLoad.ts`, ANSWERS-1.2) has the type of the
                // response it reaches, decided there; a slot whose type
                // isn't decided is read by no reference (`doenet-e0091`).
                const fields = node.doenetAttributes?.responseFields;
                if (Array.isArray(fields) && fields.length > 0) {
                    const slotTypes = fields.map(
                        (field: { type?: string }) => field.type,
                    ) as string[];
                    result._currentResponseFields = slotTypes;
                    result._submittedResponseFields = slotTypes;
                }
            }
        }
        decided.set(idx, result);
        return result;
    }

    /**
     * The types of the values of `node` read as REFERENCES-2.2 reads its implicit
     * property (`kindOfComponentType`): the types decided here, by variable
     * name.
     */
    function valueTypesOf(node: SerializedComponent) {
        return propertyTypesOf(node);
    }

    /**
     * The type of the property `name`, with `numIndices` indices after it,
     * of the component `node` (or, with no node, one of `componentType`,
     * whose types are then those its class declares). `undefined` when
     * `name` is not a public property of it.
     */
    function propertyTypeOf({
        componentType,
        node,
        name,
        numIndices,
        index,
    }: {
        componentType: string;
        node: SerializedComponent | undefined;
        name: string;
        numIndices: number;
        /** the index written after it, when it is a literal (`[2]`) */
        index?: number;
    }): PropertyType | undefined {
        const componentClass = allClasses[componentType];
        if (!componentClass) {
            return undefined;
        }
        const [variableName] = publicAliasSubstitutions({
            stateVariables: [name],
            componentClass,
            componentInfoObjects,
        });
        if (
            variableName === undefined ||
            variableName.startsWith("__not_public_")
        ) {
            return undefined;
        }
        const info: any =
            componentInfoObjects.publicStateVariableInfo[componentType];
        if (!info) {
            return undefined;
        }
        let description = info.stateVariableDescriptions[variableName];
        let arrayVariable = variableName;
        let several = false;
        let entryNameIndex: number | undefined;
        let entryWrapping: unknown[][] | undefined;
        let entryDimensions: number | undefined;
        if (description) {
            several =
                Boolean(description.isArray) &&
                numIndices < (description.numDimensions ?? 1);
        } else {
            // the name of an array entry: its array, by the longest prefix
            const prefix = Object.keys(info.arrayEntryPrefixes ?? {})
                .filter((p) => variableName.startsWith(p))
                .sort((a, b) => b.length - a.length)[0];
            const entry = prefix && info.arrayEntryPrefixes[prefix];
            if (!entry) {
                return undefined;
            }
            arrayVariable = entry.arrayVariableName;
            description = info.stateVariableDescriptions[arrayVariable];
            several = numIndices < entry.numDimensions;
            entryWrapping = entry.wrappingComponents;
            entryDimensions = entry.numDimensions;
            // the entry a name such as `currentResponse2` names, of an array
            // of one dimension, whose entries have none left
            const ending = variableName.substring(prefix.length);
            if (
                /^[1-9]\d*$/.test(ending) &&
                entry.numDimensions === 0 &&
                (description?.numDimensions ?? 1) === 1
            ) {
                entryNameIndex = Number(ending);
            }
        }
        if (!description?.public) {
            return undefined;
        }
        // Entries made, when the document runs, into components that wrap
        // them (`returnWrappingComponents` in `Core.js`): `$c.center` is a
        // `<point>`, `$pl.vertices` points and `$v.displacement` a
        // `<vector>`, of the type of the component that wraps them, not of
        // the one its class declares (D52 decision 2, TYPES-2.1).
        const wrapped = wrappedType({
            wrapping: entryWrapping ?? description.wrappingComponents,
            dimensionsLeft:
                (entryDimensions ?? description.numDimensions ?? 1) -
                numIndices,
        });
        if (wrapped) {
            return { ...wrapped, variableName: arrayVariable };
        }
        const declared = description.createComponentOfType;
        if (typeof declared === "string") {
            return { type: declared, several, variableName: arrayVariable };
        }
        const decided = node ? propertyTypesOf(node)[arrayVariable] : undefined;
        // Of entries that may differ in type (TYPES-2.2), a literal index has
        // its entry's type, and the whole, or an index that can reach several
        // entries, the one type they share, if they share one.
        const type = Array.isArray(decided)
            ? index !== undefined && entryNameIndex === undefined
                ? decided[index - 1]
                : entryNameIndex !== undefined
                  ? decided[entryNameIndex - 1]
                  : new Set(decided).size === 1
                    ? decided[0]
                    : undefined
            : decided;
        return type === undefined
            ? { undecided: true, variableName: arrayVariable }
            : { type, several, variableName: arrayVariable };
    }

    /**
     * The type of the components that wrap the entries of a property
     * (`wrapping`, its `wrappingComponents`, whose entry `k - 1` wraps what
     * has `k` dimensions, as `Copy.js` wraps them, from the innermost), with
     * `dimensionsLeft` of its dimensions not indexed: the outermost wrapper
     * made, of the most dimensions wrapped, and `several` when fewer than
     * are left are wrapped (`$pl.vertices`, several points; `$s.cells`, one
     * `<cellBlock>` of `<row>`s). `undefined` when none are wrapped.
     */
    function wrappedType({
        wrapping,
        dimensionsLeft,
    }: {
        wrapping: unknown[][] | undefined;
        dimensionsLeft: number;
    }): { type: string; several: boolean } | undefined {
        for (let dimensions = dimensionsLeft; dimensions >= 1; dimensions--) {
            const outer: any = wrapping?.[dimensions - 1]?.[0];
            if (outer === undefined) {
                continue;
            }
            const type =
                typeof outer === "string" ? outer : outer?.componentType;
            return typeof type === "string"
                ? { type, several: dimensions < dimensionsLeft }
                : undefined;
        }
        return undefined;
    }

    /**
     * The type of the property a reference `copy` names, when it is one
     * name of a property, with indices, after a component that is not a
     * composite (`$P.x`, `$ci.selectedValues[2]`). `undefined` otherwise.
     */
    function propertyOfReference(
        copy: SerializedComponent,
    ): PropertyType | undefined {
        const ref = refOf(copy);
        const path = ref?.unresolvedPath ?? [];
        if (!ref || ref.nodeIdx < 0 || path.length !== 1) {
            return undefined;
        }
        const part = path[0];
        if (typeof part?.name !== "string" || part.name === "") {
            return undefined;
        }
        const componentType = referentType(ref.nodeIdx);
        if (componentType === undefined || isComposite(componentType)) {
            return undefined;
        }
        const node =
            componentsByIdx.get(ref.nodeIdx) ??
            copiesByCreatedIdx.get(ref.nodeIdx);
        return propertyTypeOf({
            componentType,
            node: node?.componentType === "_placeholder" ? undefined : node,
            name: part.name,
            numIndices: (part.index ?? []).length,
            index: literalIndex(part.index?.[0]),
        });
    }

    /**
     * Whether a reference `ref`, of one name after a component that is not
     * a composite (`$t.foo`), names no property that component has, so it
     * names nothing when the document runs (`doenet-w0104`). Only of a class
     * created as the one registered, as a subclass decided by an attribute
     * (`classForSerializedComponent`) may have properties it lacks.
     */
    function namesNoProperty(ref: {
        nodeIdx: number;
        unresolvedPath?: any[] | null;
    }): boolean {
        const path = ref.unresolvedPath ?? [];
        const name = path[0]?.name;
        if (ref.nodeIdx < 0 || path.length !== 1 || typeof name !== "string") {
            return false;
        }
        const componentType = referentType(ref.nodeIdx);
        const componentClass =
            componentType === undefined ? undefined : allClasses[componentType];
        if (
            !componentClass ||
            isComposite(componentType!) ||
            componentClass.classForSerializedComponent !==
                allClasses._base?.classForSerializedComponent
        ) {
            return false;
        }
        return !typeHasProperty({
            componentType: componentType!,
            propName: name,
            componentInfoObjects,
        });
    }

    /** The index `piece` is written as, when it is a literal (`2`). */
    function literalIndex(piece: any): number | undefined {
        const value = piece?.value;
        if (
            Array.isArray(value) &&
            value.length === 1 &&
            typeof value[0] === "string" &&
            /^\s*[1-9]\d*\s*$/.test(value[0])
        ) {
            return Number(value[0]);
        }
        return undefined;
    }

    return {
        responseCaseErrors,
        propertyTypesOf,
        propertyTypeOf,
        tagOf,
        tagOfComponent,
        nodeOf,
        propertyOfReference,
        namesNoProperty,
        decidingClass,
        responseRead,
        inputsForAnswer,
        answerResponseInfo,
    };
}

/**
 * Mark each component of `serializedComponents` with a property whose type
 * is decided here, and each tag made with `extend` or `copy` of one, with
 * the types decided (`doenetAttributes.propertyTypes`).
 */
export function markPropertyTypesAtLoad({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];
    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const { propertyTypesOf, decidingClass, tagOf, responseCaseErrors } =
        propertyTypeReader({
            componentInfoObjects,
            referents,
        });

    /**
     * Whether `component`, of `tag`, is an `<answer>` made with `copy` (or
     * `copyWithState`) that writes children of its own. (One made with
     * `extend` that writes any is an error, `doenet-e0084`, as an extend
     * shares its source's responses, REFERENCES-1.9.)
     */
    function answerCopyWritingChildren(
        component: SerializedComponent,
        tag: string,
    ) {
        return (
            component.componentType === "_copy" &&
            decidingClass(tag) === "answer" &&
            (component.children ?? []).some(
                (child) => typeof child !== "string" || child.trim() !== "",
            )
        );
    }

    const marked: [SerializedComponent, PropertyTypes][] = [];
    const seen = new Set<SerializedComponent>();
    function visit(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component !== "object" || seen.has(component)) {
                continue;
            }
            seen.add(component);
            const tag =
                component.componentType === "_copy"
                    ? tagOf(component)
                    : component.componentType;
            if (tag !== undefined && decidingClass(tag) !== undefined) {
                const types = propertyTypesOf(component);
                if (
                    Object.keys(types).length > 0 ||
                    answerCopyWritingChildren(component, tag)
                ) {
                    // Marked even with none decided for an `<answer>` made
                    // with `copy` that writes children of its own, which
                    // may add responses: the types of what it copies, which
                    // it would otherwise keep (`Copy.js`), are not its
                    // types.
                    marked.push([component, types]);
                }
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    visit([attr.component]);
                } else if (Array.isArray(attr.children)) {
                    visit(attr.children);
                }
            }
            visit(component.children ?? []);
        }
    }
    visit(serializedComponents);

    // Marked once all are decided, so that what one reads of another is
    // what was written.
    for (const [component, types] of marked) {
        component.doenetAttributes = {
            ...component.doenetAttributes,
            propertyTypes: types,
        };
    }

    // A `<conditionalContent>` an answer reads a response from that is of
    // one type in one case and of another in another is an error at load
    // (TYPES-2.2, CHOICES-1.5), shown in place of it, as it would be in any case.
    for (const [container, { firstType, secondType }] of responseCaseErrors) {
        const diagnostic = {
            ...codedDiagnostic({
                type: "error",
                code: "doenet-e0082",
                args: { firstType, secondType },
            }),
            position: container.position,
            sourceDoc: container.sourceDoc,
        };
        diagnostics.push(diagnostic);
        const errorComponent = container as any;
        errorComponent.componentType = "_error";
        errorComponent.state = errorComponentState(
            diagnostic.message,
            diagnostic,
        );
        errorComponent.attributes = {};
        errorComponent.children = [];
        errorComponent.doenetAttributes = {};
    }
    return diagnostics;
}

/**
 * What a property whose type the DoenetML doesn't decide is, for the wording
 * of `doenet-e0091`: an `<answer>`'s responses, a `<choiceInput>`'s values,
 * or another.
 */
function undecidedWhat(variableName: string) {
    return [
        "currentResponses",
        "submittedResponses",
        "_currentResponseFields",
        "_submittedResponseFields",
    ].includes(variableName)
        ? "responses"
        : variableName === "selectedValues"
          ? "choices"
          : "other";
}

/**
 * A reference among `serializedComponents` that reads a property whose type
 * the DoenetML doesn't decide (TYPES-2.3, D52): `$a.currentResponses` of an
 * `<answer>` whose responses are of more than one type in places not known,
 * also written as a tag (`<math extend="$a.currentResponses[2]"/>`), or a
 * bare `$a` of one, which reads its `submittedResponses`. A reference that
 * reads such a property needs its type, whether it makes a component of it
 * or reads its value in an expression, so each is an error at load,
 * `doenet-e0091`, in place of the reference, with `what` the kind of
 * property for its wording. A tag of another type made from the whole
 * `<answer>` (`<point extend="$a"/>`) reads it as a bare `$a` does. (A tag of
 * its own type, `<answer copy="$a"/>`, copies it, and reads no property.)
 *
 * Run after `markPropertyTypesAtLoad`, whose types it reads.
 */
export function referencesToUndecidedTypes({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const {
        propertyOfReference,
        propertyTypeOf,
        propertyTypesOf,
        tagOf,
        decidingClass,
    } = propertyTypeReader({ componentInfoObjects, referents });
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;
    const found: { copy: SerializedComponent; what: string }[] = [];

    /** The property `copy`, a reference, reads, if its type isn't decided. */
    function undecided(copy: SerializedComponent): string | undefined {
        const ref: any = copy.extending
            ? unwrapSource(copy.extending as any)
            : undefined;
        if (!ref || ref.nodeIdx < 0) {
            return undefined;
        }
        const path = ref.unresolvedPath ?? [];
        const node =
            referents.componentsByIdx.get(ref.nodeIdx) ??
            referents.copiesByCreatedIdx.get(ref.nodeIdx);
        const typesOfNode =
            node && node.componentType !== "_placeholder"
                ? propertyTypesOf(node)
                : {};
        if (path.length > 0) {
            const property = propertyOfReference(copy);
            if (!property || !("undecided" in property)) {
                return undefined;
            }
            // The whole of entries each of a type decided
            // (`$a.currentResponses` of a `<mathInput>` and a
            // `<textInput>`) makes a component of each one's type.
            return Array.isArray(typesOfNode[property.variableName]) &&
                (path[0].index ?? []).length === 0
                ? undefined
                : property.variableName;
        }
        // a bare `$a` reads the property its component reads as its value
        const componentType = referents.referentType(ref.nodeIdx);
        if (
            componentType === undefined ||
            decidingClass(componentType) === undefined
        ) {
            return undefined;
        }
        const variable = allClasses[componentType]?.variableForImplicitProp;
        if (typeof variable !== "string") {
            return undefined;
        }
        const tag = tagOf(copy);
        if (
            tag !== undefined &&
            (decidingClass(componentType) !== "answer" ||
                componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: tag,
                    baseComponentType: componentType,
                }))
        ) {
            // A tag of the component's own type copies it
            // (`<answer copy="$a"/>`). One of another type made from an
            // `<answer>` (`<point extend="$a"/>`) reads its submitted
            // responses, as a bare `$a` does, and needs their type
            // (`readsImplicitProp` in `typeChangeAtLoad.ts`). One made from
            // a `<choiceInput>` is checked by what its choices hold there,
            // and made from its value as it runs (D4).
            return undefined;
        }
        const property = propertyTypeOf({
            componentType,
            node: node?.componentType === "_placeholder" ? undefined : node,
            name: variable,
            numIndices: 0,
        });
        return property &&
            "undecided" in property &&
            !Array.isArray(typesOfNode[property.variableName])
            ? property.variableName
            : undefined;
    }

    const seen = new Set<SerializedComponent>();
    function visit(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component !== "object" || seen.has(component)) {
                continue;
            }
            seen.add(component);
            if (component.componentType === "_copy") {
                const variableName = undecided(component);
                if (variableName !== undefined) {
                    found.push({
                        copy: component,
                        what: undecidedWhat(variableName),
                    });
                    continue;
                }
            }
            // not the references an attribute such as `forAnswer` names,
            // which name components and read nothing of them
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    visit([attr.component]);
                } else if (Array.isArray(attr.children)) {
                    visit(attr.children);
                }
            }
            visit(component.children ?? []);
        }
    }
    visit(serializedComponents);

    // A reference to a component that holds another found here (`$ci` of a
    // `<choiceInput>` with a choice holding `$a.currentResponses[2]`) waits
    // for the next round: once the one it holds is an error, the type may
    // be decided. With none that doesn't, all are errors.
    const foundCopies = new Set(found.map(({ copy }) => copy));
    function holdsFound(
        pieces: (SerializedComponent | string)[],
        seenHere: Set<SerializedComponent>,
    ): boolean {
        return pieces.some((piece) => {
            if (typeof piece !== "object" || seenHere.has(piece)) {
                return false;
            }
            seenHere.add(piece);
            if (foundCopies.has(piece)) {
                return true;
            }
            return holdsFound(
                [
                    ...Object.values(piece.attributes ?? {}).flatMap(
                        (attribute: any) =>
                            attribute.type === "component" &&
                            attribute.component
                                ? [attribute.component]
                                : Array.isArray(attribute.children)
                                  ? attribute.children
                                  : [],
                    ),
                    ...(piece.children ?? []),
                ],
                seenHere,
            );
        });
    }
    const ready = found.filter(({ copy }) => {
        const ref: any = unwrapSource(copy.extending as any);
        const node =
            referents.componentsByIdx.get(ref.nodeIdx) ??
            referents.copiesByCreatedIdx.get(ref.nodeIdx);
        return !node || !holdsFound([node], new Set());
    });
    return ready.length > 0 ? ready : found;
}
