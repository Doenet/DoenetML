import { Position, Source } from "@doenet/doenetml-worker";
import type { ValidValueEntry } from "@doenet/static-assets/schema";
import {
    isUnflattenedComponent,
    UnflattenedComponent,
} from "./intermediateTypes";
import type { VariableRefAttribute } from "../variableRefAttribute";
import type { LiteralAttribute } from "../literalAttribute";
export type { Position };

/**
 * A JSON representation of an instance of a DoenetML component
 */
export type SerializedComponent = {
    type: "serialized";
    componentType: string;
    componentIdx: number;
    stateId?: string;
    children: (SerializedComponent | string)[];
    attributes: Record<string, SerializedAttribute>;
    position?: Position;
    sourceDoc?: number;
    childrenPosition?: Position;
    extending?: Source<SerializedRefResolution>;
    originalIdx?: number;
    /**
     * Set by `ValueRef.serialize` on a component it makes to shadow one
     * state variable of a live component instead of a live counterpart: the
     * attribute components it adds, and the reference itself, serialized as
     * a component, when its referent cannot move. A linked copy turns it
     * into a `referenceShadow` (`postProcessCopy`); an unlinked one copies
     * from `originalIdx`, if it has one.
     */
    shadowsVariableOf?: {
        componentIdx: number;
        variableName: string;
        /**
         * The variable is the implicit prop of a component of a type whose
         * implicit prop is of its own type, so the shadow takes that
         * component's attributes too, as a copy of it does.
         */
        fromImplicitProp?: boolean;
    };
    state: Record<string, any>;
    skipSugar?: boolean;
    /**
     * The sugar of this component and of everything in it has already been
     * applied, so `applySugar` leaves it as it is. Set only while the sugar
     * of a component's type is applied to children that were sugared where
     * they were written (`addChildrenFromComposite` in `Copy.js`).
     */
    sugarApplied?: boolean;
    preSugarInd?: number;
    doenetAttributes: Record<string, any>; // TODO: remove doenetAttributes?
};

export function isSerializedComponent(
    obj: unknown,
): obj is SerializedComponent {
    const typedObj = obj as SerializedComponent;
    return (
        typeof typedObj === "object" &&
        typedObj !== null &&
        typedObj.type === "serialized" &&
        typeof typedObj.componentType === "string" &&
        typeof typedObj.componentIdx === "number" &&
        Array.isArray(typedObj.children) &&
        typedObj.children.every(
            (child) =>
                typeof child === "string" || isSerializedComponent(child),
        ) &&
        typeof typedObj.attributes === "object" &&
        typedObj.attributes !== null &&
        Object.values(typedObj.attributes).every((attr) =>
            isSerializedAttribute(attr),
        ) &&
        typeof typedObj.state === "object" &&
        typedObj.state !== null &&
        typeof typedObj.doenetAttributes === "object" &&
        typedObj.doenetAttributes !== null
    );
}

export type SerializedRefResolution = {
    nodeIdx: number;
    unresolvedPath: SerializedRefResolutionPathPart[] | null;
    originalPath: SerializedRefResolutionPathPart[];
    nodesInResolvedPath: number[];
    /**
     * For a name written inside the collection a `<group>` or a reference
     * stands for (`$g.P` of `<group name="g">$pl</group>`), the component
     * the run time resolves the path from, and the index in `originalPath`
     * of the part to start at (`namesAfterCollectionsAtLoad.ts`).
     */
    standIn?: { origin: number; from: number };
    /**
     * For a field of an `<answer>`'s record of responses
     * (`$a.submittedResponses.mi`, ANSWERS-1.2), the answer's field slot it reads
     * (`responseRecordAtLoad.ts`): the record written, the variable of the
     * slots, and the slot (from 1).
     */
    responseSlot?: { record: string; variable: string; slot: number };
};

export interface SerializedRefResolutionPathPart {
    name: string;
    index: SerializedPathIndex[];
    position?: Position;
    sourceDoc?: number;
}

export interface SerializedPathIndex {
    value: (SerializedComponent | string)[];
    position?: Position;
    sourceDoc?: number;
}

/** The allowable data types for primitive attributes */
export type PrimitiveAttributeValue =
    | { type: "string"; value: string }
    | { type: "boolean"; value: boolean }
    | { type: "number"; value: number }
    | { type: "numberArray"; value: number[] }
    | { type: "stringArray"; value: string[] };

export function isPrimitiveAttributeValue(
    obj: unknown,
): obj is PrimitiveAttributeValue {
    const typedObj = obj as PrimitiveAttributeValue;
    return (
        typeof typedObj === "object" &&
        typedObj !== null &&
        ((typedObj.type === "string" && typeof typedObj.value === "string") ||
            (typedObj.type === "boolean" &&
                typeof typedObj.value === "boolean") ||
            (typedObj.type === "number" &&
                typeof typedObj.value === "number") ||
            (typedObj.type === "numberArray" &&
                Array.isArray(typedObj.value) &&
                typedObj.value.every((val) => typeof val === "number")) ||
            (typedObj.type === "stringArray" &&
                Array.isArray(typedObj.value) &&
                typedObj.value.every((val) => typeof val === "string")))
    );
}

/** An attribute that has been resolved into a (serialized) component */
type ComponentAttribute = {
    type: "component";
    name: string;
    component: SerializedComponent;
    /**
     * What was written, where a `copyWithState` of a module holds the value
     * its source chose with in place of it (`keepChoicesReachedByModuleAttributes`
     * in `Copy.js`); a `copy` of it is given this instead (COPIES-1.1).
     */
    authoredComponent?: SerializedComponent;
    ignoreFixed?: boolean;
    sourceDoc?: number;
};

function isComponentAttribute(obj: unknown): obj is ComponentAttribute {
    const typedObj = obj as ComponentAttribute;
    return (
        typeof typedObj === "object" &&
        typedObj !== null &&
        typedObj.type === "component" &&
        typeof typedObj.name === "string" &&
        isSerializedComponent(typedObj.component) &&
        (typedObj.ignoreFixed === undefined ||
            typeof typedObj.ignoreFixed === "boolean") &&
        (typedObj.sourceDoc === undefined ||
            typeof typedObj.sourceDoc === "number")
    );
}

/** An attribute whose value is a primitive data type */
type PrimitiveAttribute = {
    type: "primitive";
    name: string;
    primitive: PrimitiveAttributeValue;
    ignoreFixed?: boolean;
    /** where it is written, for a diagnostic about it (DIAGNOSTICS-2.4) */
    position?: Position;
    sourceDoc?: number;
};

function isPrimitiveAttribute(obj: unknown): obj is PrimitiveAttribute {
    const typedObj = obj as PrimitiveAttribute;
    return (
        typeof typedObj === "object" &&
        typedObj !== null &&
        typedObj.type === "primitive" &&
        typeof typedObj.name === "string" &&
        isPrimitiveAttributeValue(typedObj.primitive) &&
        (typedObj.ignoreFixed === undefined ||
            typeof typedObj.ignoreFixed === "boolean") &&
        (typedObj.sourceDoc === undefined ||
            typeof typedObj.sourceDoc === "number")
    );
}

export type ReferencesAttribute = {
    type: "references";
    name: string;
    references: SerializedComponent[];
    stringChildren: string[];
    position?: Position;
    sourceDoc?: number;
    ignoreFixed?: boolean;
};

function isReferencesAttribute(obj: unknown): obj is ReferencesAttribute {
    const typedObj = obj as ReferencesAttribute;
    return (
        typeof typedObj === "object" &&
        typedObj !== null &&
        typedObj.type === "references" &&
        typeof typedObj.name === "string" &&
        Array.isArray(typedObj.references) &&
        typedObj.references.every((reference) =>
            isSerializedComponent(reference),
        ) &&
        (typedObj.ignoreFixed === undefined ||
            typeof typedObj.ignoreFixed === "boolean") &&
        (typedObj.sourceDoc === undefined ||
            typeof typedObj.sourceDoc === "number")
    );
}

/**
 * An attribute that has not yet been resolved from determining its parent component type.
 * Typically used to store attributes in composites before they are added to its replacements.
 */
export type UnresolvedAttribute = {
    type: "unresolved";
    name: string;
    children: (UnflattenedComponent | string)[];
    /**
     * What was written, where a `copyWithState` of a module holds the value
     * its source chose with in place of it, on a choosing tag written with
     * `copy` or `extend` (`keepChoicesReachedByModuleAttributes` in
     * `Copy.js`); a `copy` of it is given this instead (COPIES-1.1).
     */
    authoredChildren?: (UnflattenedComponent | string)[];
    /**
     * Whether it is a reference to a text in a boolean attribute that also
     * takes words, passed on to the attribute component it becomes
     * (`doenetAttributes.givenText`, `booleanNumberMixAtLoad.ts`).
     */
    givenText?: boolean;
    position?: Position;
    sourceDoc?: number;
    ignoreFixed?: boolean;
};

function isUnresolvedAttribute(obj: unknown): obj is UnresolvedAttribute {
    const typedObj = obj as UnresolvedAttribute;
    return (
        typeof typedObj === "object" &&
        typedObj !== null &&
        typedObj.type === "unresolved" &&
        typeof typedObj.name === "string" &&
        Array.isArray(typedObj.children) &&
        typedObj.children.every(
            (child) =>
                typeof child === "string" || isUnflattenedComponent(child),
        ) &&
        (typedObj.ignoreFixed === undefined ||
            typeof typedObj.ignoreFixed === "boolean") &&
        (typedObj.sourceDoc === undefined ||
            typeof typedObj.sourceDoc === "number")
    );
}

/** An instance of an attribute in a `SerializedComponent` */
export type SerializedAttribute =
    | ComponentAttribute
    | PrimitiveAttribute
    | ReferencesAttribute
    | UnresolvedAttribute
    | VariableRefAttribute
    | LiteralAttribute
    | ExpressionAttribute;

export function isSerializedAttribute(
    obj: unknown,
): obj is SerializedAttribute {
    return (
        isComponentAttribute(obj) ||
        isPrimitiveAttribute(obj) ||
        isReferencesAttribute(obj) ||
        isUnresolvedAttribute(obj) ||
        isVariableRefAttribute(obj) ||
        isLiteralAttribute(obj) ||
        isExpressionAttribute(obj)
    );
}

/**
 * An attribute its component holds as text and references, with no
 * attribute component (`utils/expressionAttribute.js`): the template of what
 * the attribute component held, each reference a constant code, and a slot
 * for each reference (`utils/referenceSlot.ts`).
 */
export type ExpressionAttribute = {
    type: "expression";
    name: string;
    /** The type the attribute component would have been. */
    componentType: string;
    template: SerializedComponent;
    slots: {
        refResolution: SerializedRefResolution;
        /** How the reference is read (`utils/dast/valueReferences.ts`). */
        readPlan: Record<string, any>;
    }[];
    /** The text written to the template's nodes, by node, of a copy. */
    writes?: Record<string, any>;
    /**
     * Of a copy with reader state (`copyWithState`), the writes its source
     * was made with, which a `copy` of it takes in place of `writes` (COPIES-1.1).
     */
    authoredWrites?: Record<string, any>;
    /** Where the author wrote it, for diagnostics about the attribute. */
    position?: any;
    sourceDoc?: number;
};

export function isExpressionAttribute(
    obj: unknown,
): obj is ExpressionAttribute {
    const typedObj = obj as ExpressionAttribute;
    return (
        typeof typedObj === "object" &&
        typedObj !== null &&
        typedObj.type === "expression" &&
        typeof typedObj.name === "string" &&
        typeof typedObj.componentType === "string" &&
        Array.isArray(typedObj.slots)
    );
}

export function isLiteralAttribute(obj: unknown): obj is LiteralAttribute {
    const typedObj = obj as LiteralAttribute;
    return (
        typeof typedObj === "object" &&
        typedObj !== null &&
        typedObj.type === "literal" &&
        typeof typedObj.name === "string" &&
        typeof typedObj.componentType === "string" &&
        (typedObj.text === undefined || typeof typedObj.text === "string") &&
        (typedObj.sourceDoc === undefined ||
            typeof typedObj.sourceDoc === "number")
    );
}

export function isVariableRefAttribute(
    obj: unknown,
): obj is VariableRefAttribute {
    const typedObj = obj as VariableRefAttribute;
    return (
        typeof typedObj === "object" &&
        typedObj !== null &&
        typedObj.type === "variableRef" &&
        typeof typedObj.name === "string" &&
        typeof typedObj.componentIdx === "number" &&
        typeof typedObj.stateVariable === "string" &&
        typeof typedObj.componentType === "string" &&
        typeof typedObj.isShadow === "boolean"
    );
}

/**
 * Information about the definition of an attribute for a component type.
 *
 * Typically most fields are undefined, as many cover specialized cases.
 */
export type AttributeDefinition<T> = {
    /**
     * Keep the attribute a component even when the author wrote a literal of
     * a type that is otherwise held as the literal (`literalAttribute.ts`),
     * for a reader that reads more of the component than its value.
     */
    keepAttributeComponent?: boolean;
    /**
     * Hold the attribute as a literal (`literalAttribute.ts`) when the author
     * wrote plain numbers for a `math` or the coordinates of a `point`, which
     * parse the same whatever the parse settings: `anchor="(1,2)"`. Opted in
     * by attribute, since a reader of a `point` or `math` attribute may read
     * its component by index.
     */
    literalWhenNumeric?: boolean;
    /**
     * The attribute is read before references can be (a `<variantControl>`'s,
     * read to decide the document's variants before anything in it is made):
     * a reference written in it is ignored, with `doenet-e0085` at the
     * attribute, and the rest of what is written is kept. An attribute that
     * holds nothing else is left out, as if not written (CHOICES-2.9).
     */
    readBeforeReferences?: boolean;
    /**
     * The attribute is read only in some modes of its component: when
     * `attribute` (`type`) is one of `values` (lower case). Written where the
     * DoenetML gives another mode, it does nothing, and is warned of at load
     * (`doenet-w0217`, DIAGNOSTICS-2.8, `attributesIgnoredInModeAtLoad.ts`).
     */
    appliesOnlyWhen?: { attribute: string; values: string[] };
    /**
     * A size attribute whose percentage is a share of something only in some
     * modes of its component: when `attribute` (`expanded`) is one of
     * `values` (lower case). A percentage written where the tag writes another
     * mode as a literal does nothing: it is warned of at load and left out
     * (`doenet-w0269`, DIAGNOSTICS-2.8, `componentSizesAtLoad.ts`). A mode not
     * written decides nothing, as it can come from a parent.
     */
    percentageReadOnlyWhen?: { attribute: string; values: string[] };
    /** Create an attribute of type "component" with componentType `createComponentOfType` */
    createComponentOfType?: string;
    /** Create an attribute of type "primitive" with primitive type determined by `createPrimitiveOfType` */
    createPrimitiveOfType?: string;
    /** Create an attribute that is a list of references */
    createReferences?: boolean;
    /** Currently used only in combination with `createReferences`. Indicates strings are also acceptable for the attribute. */
    allowStrings?: boolean;
    /**
     * If specified, then create a state variable named `createStateVariable` in the component
     * whose value is determined by this attribute
     */
    createStateVariable?: string;
    /**
     * The state variable created from this attribute keeps the first value
     * it is computed with, and ignores later changes to the attribute, as
     * for something made once from it, such as a select's selection.
     */
    immutable?: boolean;
    /**
     * If creating a state variable and the attribute is not specified,
     * give the state variable the value `defaultValue`.
     */
    defaultValue?: T;
    /** The state variable created from this attribute is public. */
    public?: boolean;
    /** The value of the state variable created from this attribute is sent to the renderer. */
    forRenderer?: boolean;
    /** If `true`, then variable from this attribute ignores the value of the `fixed` variable. */
    ignoreFixed?: boolean;
    /**
     * A reference does not take this attribute of its source as its own:
     * the attribute component is not looked up past the component a
     * reference made (`isReferenceShadow`), though it is past a component
     * inside a copied one, where the attribute was written. For
     * `fixed` and `fixLocation`, which a reference reads from its source
     * alongside where it sits instead (`utils/contextAttribute.js`).
     */
    notFromReferenceSource?: boolean;
    /**
     * Attributes that this one, written on a reference (an `extend` or
     * `copy`), replaces as well as itself: the reference takes none of them
     * from its source. For two ways of writing one setting, such as
     * `variable` and `variables`, or `displayDigits` and `displayDecimals`:
     * whatever they do together on a single component (`variables` wins over
     * `variable`; the two display attributes combine), one written on a
     * reference replaces both of its source's. A state variable reading one
     * of them stops looking through to the source where the reference writes
     * another (`dontRecurseToShadowsIfHaveAttribute`). Read where a copy
     * takes its source's attributes: of the source it names (`Copy.js`) and,
     * for a copy of a reference, of what the reference shadows
     * (`serializeShadowedAttributes` in `BaseComponent.js`).
     */
    replacesOnReference?: string[];
    excludeFromSchema?: boolean;
    /**
     * Set by the developer in the attribute definition: the *name* of a state
     * variable on the rendered parent. Leaving this field undefined means there
     * is no parent fallback.
     *
     * Resulting behavior for a DoenetML author: when the author does not give
     * this attribute a value, the state variable created from this attribute
     * takes its value by copying that named state variable from the parent,
     * instead of using `defaultValue`.
     *
     * If `fallBackToSourceCompositeStateVariable` is also set, the source
     * composite is consulted before the parent (see that field).
     */
    fallBackToParentStateVariable?: string;
    /**
     * Set by the developer in the attribute definition: the *name* of a state
     * variable on the source composite — the innermost composite (e.g. a
     * `<group>`) that created this component. Leaving this field undefined means
     * there is no source-composite fallback.
     *
     * Resulting behavior for a DoenetML author: when the author does not give
     * this attribute a value, the state variable created from this attribute
     * takes its value by copying that named state variable from the source
     * composite, instead of using `defaultValue`.
     *
     * When both this and `fallBackToParentStateVariable` are set, the source
     * composite is consulted first: its value wins over the parent's whenever the
     * composite set it to a non-default value (so a more-local setting on a
     * wrapping composite beats a more-distant one on the rendered parent). If the
     * composite's value is left at its default, the parent's value is used.
     */
    fallBackToSourceCompositeStateVariable?: string;
    /**
     * Set by the developer in the attribute definition, with
     * `fallBackToParentStateVariable`: take the parent's value even when it is
     * the parent's own default. A `<label>` uses it for `styleNumber`, so a
     * label takes its object's style, written or default (INHERITANCE-1.5).
     */
    fallBackToParentDefault?: boolean;
    /**
     * Set by the developer in the attribute definition, with the fall-backs:
     * values a parent or source composite has that this component doesn't
     * inherit, taking its own default instead. A graphical object doesn't
     * inherit style 0, the page's text, which draws no graphics
     * (INHERITANCE-1.5, `utils/defaultStyleNumber.ts`).
     */
    fallBackIgnoresValues?: unknown[];
    /**
     * Set by the developer in the attribute definition: values the attribute
     * can't take. Written in place, such a value is an error at load (a
     * check of its own, as `graphicalStyleNumberAtLoad.ts`); reached through
     * a reference, the attribute is read as if it weren't written, with
     * `doenet-i0048` at the attribute while it has the value: an info when
     * the value can change, a warning when the DoenetML decides it
     * (DIAGNOSTICS-2.2, DIAGNOSTICS-2.8). A graphical object can't take style 0.
     */
    invalidValues?: unknown[];
    /** when create the `createComponentOfType`, give it these attributes */
    attributesForCreatedComponent?: Record<string, string>;
    /** when create the `createComponentOfType`, copy these attributes from the parent */
    copyComponentAttributesForCreatedComponent?: string[];
    // TODO: track down how `stateVariableToShadow` is used.
    stateVariableToShadow?: string;
    /** If `true` in an array state variable that has wrapping components,
     * add the attribute to the outer component
     * rather than the inner components (the default) */
    addToOuterIfWrappedArray?: boolean;
    /**
     * If this attribute value is specified to be "true" or it is given no value,
     * then set the attribute's value to `valueForTrue`.
     */
    valueForTrue?: T;
    /**
     * If this attribute value is specified to be "false",
     * then set the attribute's value to `valueForFalse`.
     */
    valueForFalse?: T;
    /**
     * Assuming the attribute is numerical, clamp the value of the state variable
     * created from this attribute to values between the clamp limits
     */
    clamp?: [number, number];
    /**
     * A list of the valid values for this attribute. `validValues` is
     * string-only (decoupled from the generic `T`) because every existing
     * use is on a string-typed attribute; a numeric enum would need a
     * separate mechanism.
     *
     * Each entry is a `{value, description}` pair. The description is
     * surfaced in editor autocomplete and the context-sensitive help panel.
     *
     * On a list-typed attribute (e.g. `createComponentOfType: "textList"`),
     * `validValues` constrains *each item* of the list rather than the whole
     * value: every item must be one of the listed values. At runtime, items
     * that aren't allowed are dropped with a diagnostic (see
     * `validateAttributeValue`); in the schema the attribute is marked as a
     * list of keywords so the LSP and docs phrase the constraint per-item.
     */
    validValues?: ValidValueEntry[];
    /**
     * Values to *offer* an author, without constraining them — the open-ended
     * counterpart to `validValues`.
     *
     * Same `{value, description}` shape, and reaches the same author-facing
     * surfaces (autocomplete with per-value tooltips, the context-help panel,
     * the reference docs). What it does not do is validate: the schema entry
     * gets `autocompleteValues` but no `values`, so the language server raises
     * no "must be one of" warning and the runtime coerces nothing. The
     * attribute keeps its own type rather than being surfaced as a `keyword`.
     *
     * Use it where a list is genuinely helpful but genuinely incomplete.
     * `<document lang>` is the case it exists for: the suggestions are the
     * locales this repository ships catalogs for, while any BCP-47 tag is
     * legitimate — an unlisted one still reaches the rendered `lang` attribute,
     * and a deployment can supply a catalog of its own that no build-time list
     * could know about.
     *
     * Mutually exclusive with `validValues`; declaring both is a build error.
     */
    suggestedValues?: ValidValueEntry[];
    /**
     * Whether the attribute names the type of a `<list>` (LISTS-2.8): a value
     * type, an object tag or `content` (`listTypeNamed` in
     * `utils/listTypes.ts`), decided at load. The schema gives every one of
     * them as its `values` (too many to offer: `suggestedValues` are
     * offered), and, in `valueSuggestions`, the type to write for a value
     * that names none but means one (`integer`, a content tag).
     */
    namesListType?: boolean;
    /** When the value of this attribute is changed, call the action `triggerActionOnChange`. */
    triggerActionOnChange?: string;
    /** One-sentence description of the attribute, surfaced in editor help and docs. */
    description: string;
    /**
     * Docs-only: the functional group this attribute belongs to in the
     * reference docs (e.g. `"number-display"`, `"labels"`). Attributes sharing
     * a `groupName` render together in a collapsible section. When omitted, the
     * attribute falls into the generic "Other" group. The group vocabulary and
     * display labels live in the docs renderer, so adding a new group does not
     * require a worker change.
     */
    groupName?: string;
    /**
     * Docs-only: when `true`, this attribute is hand-picked as one of the most
     * useful for the component and is surfaced in the "Highlighted" section
     * (open by default) at the top of the reference docs, in addition to its
     * `groupName` section.
     */
    highlighted?: boolean;
    /** If `true`, attribute values are converted to lower case */
    toLowerCase?: boolean;
    /** If `true`, leave the attribute serialized when the component is created */
    leaveRaw?: boolean;
    /** If this primitive attribute is not specified, create the attribute with this value */
    defaultPrimitiveValue?: T;
    /**
     * Run this function on the value of this primitive attribute,
     * modifying its value to the return value,
     * or creating an error if this function throws an exception.
     */
    validatePrimitives?: (arg: T) => T;
    /**
     * When creating a state variable from this numerical attribute
     * and the result is not a finite number, instead use the value `transformNonFiniteTo`.
     */
    transformNonFiniteTo?: T;
    /**
     * When creating the text state variable from this attribute,
     * trim off the whitespace from the beginning and end.
     */
    trim?: boolean;
};

export interface DoenetMLComponentClass<T> {
    componentType: string;
    createAttributesObject: () => Record<string, AttributeDefinition<T>>;
    [k: string]: any;
}

export type DoenetMLComponent<T> = {
    componentType: string;
    componentIdx: number;

    [k: string]: any;
};
