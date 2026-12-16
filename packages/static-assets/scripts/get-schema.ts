/*
 * Builds the DoenetML schema from the worker's component definitions.
 *
 * The `createComponentInfoObjects` import below reaches the worker's *source*,
 * which in turn resolves `@doenet/utils`, `@doenet/i18n` and `@doenet/parser` to
 * their built `dist/`. Generating against an unbuilt or stale sibling therefore
 * produces a schema built from old code instead of failing, so the npm scripts
 * that run the generators — `build:schema`, `build:assets` and
 * `check:docs-coverage` — are wireit scripts that depend on the worker's
 * `build:deps`, which names those builds. See the header of
 * `test/generator-script-dependencies.test.ts` for the full reasoning and the
 * test that keeps the wiring honest. (The `test` script reaches this module too
 * and is not yet covered — Doenet/DoenetML#1675.)
 */
import * as fs from "node:fs";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
import {
    AliasDescription,
    createComponentInfoObjects,
    SchemaSubarrayDescription,
} from "../../doenetml-worker-javascript/src/utils/componentInfoObjects";
import {
    LIST_VALUE_TYPES,
    listTypeNamed,
} from "../../doenetml-worker-javascript/src/utils/listTypes";
import type { MathDefaultValue, ValidValueEntry } from "../src/schema";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REFERENCE_DOCS_DIR = path.resolve(
    __dirname,
    "../../docs-nextra/content/reference",
);

/**
 * Resolved set of doc slugs that have an actual `.mdx` page on disk.
 * Computed lazily so this module can be imported without filesystem access
 * (e.g., in environments where the docs package is absent).
 */
let _existingDocSlugs: Set<string> | null = null;
export function getExistingDocSlugs(): Set<string> {
    if (_existingDocSlugs !== null) return _existingDocSlugs;
    try {
        _existingDocSlugs = new Set(
            fs
                .readdirSync(REFERENCE_DOCS_DIR)
                .filter((f) => f.endsWith(".mdx"))
                .map((f) => f.slice(0, -".mdx".length)),
        );
    } catch {
        _existingDocSlugs = new Set();
    }
    return _existingDocSlugs;
}

/**
 * Encode a `defaultValue` for inclusion in the schema JSON.
 *
 * - JSON has no representation for `Infinity`, `-Infinity`, or `NaN` —
 *   `JSON.stringify` silently rewrites them to `null`, which is
 *   indistinguishable from an explicit `null` default. To preserve the
 *   distinction, encode each non-finite number as a sentinel string. Help
 *   consumers render strings as-is, so `<booleanList maxNumber>` surfaces as
 *   `"Infinity"` instead of being silently dropped as `null`.
 *
 * - `math-expressions` `Expression` objects (e.g. the default of the `<math>`
 *   `assumptions` attribute) round-trip through `JSON.stringify` as
 *   `{ objectType: "math-expression", tree: ... }`, which is opaque to a
 *   reader. Replace them with a `{ type: "math", latex }` sentinel so the
 *   docs UI can render the LaTeX with MathJax.
 *
 * - A finite number that is not an integer is shown to authors to at most
 *   four significant digits, so a default computed as a fraction (a
 *   `<video>`'s `aspectRatio`, 16/9) reads `1.778`, not
 *   `1.7777777777777777`. Integers (`12345` too) and short decimals
 *   (`0.1`, `1e-14`) are unchanged. The component keeps its exact default;
 *   only what the schema shows is rounded.
 */
function encodeDefaultValueForJson(val: unknown): unknown {
    if (isMathExpression(val)) {
        const sentinel: MathDefaultValue = {
            type: "math",
            latex: val.toLatex(),
        };
        return sentinel;
    }
    if (typeof val !== "number" || Number.isInteger(val)) return val;
    if (Number.isFinite(val)) return Number(val.toPrecision(4));
    if (Number.isNaN(val)) return "NaN";
    return val > 0 ? "Infinity" : "-Infinity";
}

/**
 * `math-expressions` exports its `Expression` class as the default export
 * of `math-expressions`. Instances carry a `tree` (own property), a
 * prototype `toLatex()`, and a `toJSON()` that writes the
 * `{ objectType: "math-expression", tree }` shape that shows up in the
 * default schema serialization — but `objectType` is only present on the
 * `toJSON` output, not on the instance itself. So we probe for the
 * instance shape (`toLatex` + `tree`) rather than the serialized one, and
 * stay free of a direct `math-expressions` dependency in this module.
 */
function isMathExpression(
    val: unknown,
): val is { toLatex: () => string; tree: unknown } {
    return (
        typeof val === "object" &&
        val !== null &&
        typeof (val as { toLatex?: unknown }).toLatex === "function" &&
        "tree" in val
    );
}

/**
 * The slug declared by a component class (or its default).
 * - undefined `docsSlug` field (or missing) → falls back to the component type.
 * - explicit `null` → intentionally undocumented.
 * - explicit string → override (e.g. `"answer1"` for `<answer>`).
 *
 * Explicit `undefined` (e.g. `{ ...other, docsSlug: undefined }` from a spread)
 * is treated the same as a missing field — only `null` reserves the
 * "intentionally undocumented" semantics.
 *
 * This is the *declared* value; whether the page actually exists is a
 * separate concern (see `getExistingDocSlugs`).
 */
export function getDeclaredDocsSlug(
    componentDocs: { docsSlug?: string | null } | undefined,
    componentType: string,
): string | null {
    const slug = componentDocs?.docsSlug;
    if (slug === null) return null;
    if (typeof slug === "string") return slug;
    return componentType;
}

// Create schema of DoenetML by extracting component, attributes and children
// from component classes.
// CodeMirror.jsx reads in the json file to form its autocompletion scheme.

type AttributeObject = {
    createPrimitiveOfType: string;
    createStateVariable: string;
    createComponentOfType: string;
    createReferences?: boolean;
    allowStrings?: boolean;
    defaultValue: unknown;
    public: boolean;
    excludeFromSchema: boolean;
    /**
     * Asymmetric companion to `excludeFromSchema`: hide the attribute's
     * companion state variable (`createStateVariable`) from the schema
     * while leaving the attribute itself author-facing. Used when an
     * attribute is public but its `createStateVariable` points at a
     * plumbing-named state var (e.g. `<answer>`'s `colorCorrectness`
     * attribute → `colorCorrectnessPreliminary` state var, with a
     * separate same-named state def computing the author-facing value).
     * The runtime still creates and reads the state var; only the schema
     * layer drops it. See #1089.
     */
    stateVarExcludeFromSchema?: boolean;
    validValues?: ValidValueEntry[];
    /**
     * The non-enforcing counterpart to `validValues` — values worth offering
     * an author where the list is helpful but genuinely incomplete. See
     * `AttributeDefinition.suggestedValues` in the worker for the contract.
     */
    suggestedValues?: ValidValueEntry[];
    /** See `AttributeDefinition.namesListType` in the worker. */
    namesListType?: boolean;
    /** See `AttributeDefinition.valueNamesComponentType` in the worker. */
    valueNamesComponentType?: boolean;
    valueForTrue?: unknown;
    valueForFalse?: unknown;
    /** See `AttributeDefinition.fallBackIgnoresValues` in the worker. */
    fallBackIgnoresValues?: unknown[];
    /** See `AttributeDefinition.fallBackToParentDefault` in the worker. */
    fallBackToParentDefault?: boolean;
    description: string;
};

/**
 * The values of an attribute naming a `<list>`'s type (LISTS-2.8,
 * `listTypeNamed`): the value types, `content` and every author tag that
 * names an object, and, for a tag naming none but meaning one, the type to
 * write (`integer` → `number`, a content tag → `content`).
 */
function listTypeValues(
    componentInfoObjects: Parameters<typeof listTypeNamed>[1],
): {
    values: string[];
    valueSuggestions: Record<string, string>;
} {
    const values: string[] = [...LIST_VALUE_TYPES, "content"];
    const valueSuggestions: Record<string, string> = {};
    for (const tag of Object.keys(
        componentInfoObjects.allComponentClasses,
    ).sort()) {
        const named = listTypeNamed(tag, componentInfoObjects);
        if (named.kind === "object") {
            values.push(tag);
        } else if (named.kind === "none" && named.suggestion !== undefined) {
            valueSuggestions[tag] = named.suggestion;
        }
    }
    return { values, valueSuggestions };
}

/**
 * Reject a `{value, description}` list that bypassed the TypeScript contract.
 *
 * The worker's components are plain JavaScript, so a bare string in the list
 * is caught here or not at all — and every offered value must ship with
 * author-facing help text, since the autocomplete and help panel have nothing
 * else to show beside it.
 */
function assertValueEntries(
    entries: ValidValueEntry[],
    field: "validValues" | "suggestedValues",
    type: string,
    attrName: string,
): void {
    for (const entry of entries) {
        if (
            typeof entry !== "object" ||
            entry === null ||
            typeof entry.value !== "string" ||
            typeof entry.description !== "string" ||
            entry.description.trim() === ""
        ) {
            throw new Error(
                `Invalid ${field} entry for \`${type}.${attrName}\`: every entry must be a {value, description} object with a non-empty description. Got: ${JSON.stringify(entry)}`,
            );
        }
    }
}

type ComponentClass = {
    componentType: string;
    renderChildren: boolean;
    canDisplayChildErrors: boolean;
    includeBlankStringChildren: boolean;
    returnChildGroups: () => {
        group: string;
        componentTypes: string[];
        excludeFromSchema?: boolean;
    }[];
    returnStateVariableDefinitions: () => Record<string, unknown>;
    /**
     * If a component class has the static variable excludeFromSchema set,
     * then we ignore it completely in the schema.
     */
    excludeFromSchema: boolean;
    /**
     * If a composite component class has the static variable allowInSchemaAnywhere set to true,
     * then we will treat it as though it were any component type when determining schema relationships.
     *
     * Use this for a composite whose replacements are copies of whatever the
     * author put inside it (`<group>`, `<repeat>`, `<select>`, …), or which
     * produces no replacements at all (`<setup>`). Neither kind has a
     * replacement type the schema could check against, so both must be
     * accepted wherever their container accepts any children.
     */
    allowInSchemaAnywhere?: boolean;
    /**
     * If a composite component class has the static variable allowInSchemaAsComponent set
     * then we will treat it as though it were any of those
     * component types (as well as its actual component type)
     * when determining schema relationships
     *
     * Use this only for a composite with a fixed replacement type — `<mathList>`
     * expands to `math`, `<intersection>` to `point`. Note that each listed type
     * is the *starting* type of the inherit/adapt walk below, so an abstract type
     * such as `_inline` matches only containers that accept arbitrary inline
     * content; it does not reach a container that accepts one concrete inline
     * type (`<math>` accepts `math`, but `_inline` neither inherits from nor
     * adapts to `math`). A composite that can legitimately appear inside such a
     * container wants `allowInSchemaAnywhere` instead.
     */
    allowInSchemaAsComponent?: string[];
    listEntryComponentType?: string;
    createAttributesObject: () => Record<string, AttributeObject>;
    /**
     * If set, then for the purpose of generating the schema,
     * this component will act as though it could only be inherited from the specified component types.
     * If an empty array, then it will be treated as though it did not inherit from any other component type.
     * (It is assumed, but not checked, that the component actually does inherit from those types.)
     */
    inSchemaOnlyInheritAs?: string[];
    /**
     * If true, descendants are accessible only via index (e.g. $name[1].member).
     * Autocomplete uses this to decide whether `$name.` offers descendant names.
     */
    takesIndex?: boolean;
    getAdapterComponentType: (...args: any[]) => string;
    numAdapters: number;
    /**
     * The static variable additionalSchemaChildren on a component class
     * can be used to add children to the schema that wouldn't show up otherwise.
     * Two uses are:
     * 1. to include children that are accepted by sugar but are not in a child group
     *    because the sugar moves them to no longer be children.
     * 2. to add composite children to the schema even though they should be expanded.
     *    (Typically composite children are not added to a child group,
     *    as that would prevent the composite from being expanded)
     */
    additionalSchemaChildren?: string[];
    /** If `true` and `additionalSchemaChildren` is set, then those children will not be inherited by subclasses */
    additionalSchemaChildrenDoNotInherit?: boolean;
    /** Class-level help metadata. */
    componentDocs?: {
        /** A one-sentence summary of the component. */
        summary: string;
        /**
         * Reference-page slug for this component, used to link from editor help.
         * - Undefined → default to the component type (e.g. "abs" → /reference/abs).
         * - String → explicit override (e.g. "answer" → /reference/answer1).
         * - null → component is intentionally undocumented; no link is shown.
         */
        docsSlug?: string | null;
        /**
         * Author-facing tag name to show in the docs index instead of the
         * internal `componentType`. Set on alias targets (e.g. `matrixRow` has
         * `displayName: "row"`) so the index displays the user-written tag
         * rather than the implementation-detail componentType. When undefined,
         * the docs renderer falls back to `componentType`.
         */
        displayName?: string;
        /**
         * Disambiguation phrase appended in parentheses after the displayed
         * tag in the docs index — e.g. `<row>` gets `displayContext: "in a
         * table"` and `matrixRow` gets `displayContext: "in a matrix"` so the
         * two entries render as `<row> (in a table)` and `<row> (in a matrix)`.
         */
        displayContext?: string;
        /**
         * Map from child component type → alias target component type. When
         * the editor shows help for a child whose component type is in this
         * map, the help is taken from the alias target instead. Used to
         * redirect e.g. `<row>` inside `<matrix>` to the `<matrixRow>` help,
         * mirroring the runtime sugar. The alias targets may be
         * `excludeFromSchema` components — their help payloads are emitted in
         * the schema's `aliasedElements` registry.
         */
        childAliases?: Record<string, string>;
    };
};

interface ComponentInfoObjects extends ReturnType<
    typeof createComponentInfoObjects
> {
    allComponentClasses: Record<string, ComponentClass>;
}

type PropertyDescription = {
    name: string;
    /** Component type the property resolves to. Optional because some
     * public state variables (mainly array slots) don't declare a
     * `createComponentOfType`. */
    type?: string;
    isArray: boolean;
    numDimensions?: number;
    indexedArrayDescription?: ArrayElementDescription[];
    /**
     * Per-dimension alias table for array state variables — copied verbatim
     * from the runtime's `theStateDef.indexAliases` via
     * `BaseComponent.returnStateVariableInfo`. Each entry indexes a
     * dimension and lists the alias names that select position 0..N within
     * it (e.g. `[["x","y","z"]]` for a 1-dim point coordinate).  Used by
     * the editor's autocomplete and context-help to chase coordinate
     * chains like `$vector.head.x` or `$line.points[1].x` without ever
     * resolving through the array slot's `type`.
     */
    indexAliases?: string[][];
    description: string;
    fromAttribute?: boolean;
    /** Docs-only: functional group for the reference docs. See
     * `AttributeDefinition.groupName`. */
    groupName?: string;
    /** Docs-only: surface this property in the docs "Highlighted" section.
     * See `AttributeDefinition.highlighted`. */
    highlighted?: boolean;
};

type ArrayElementDescription = {
    /** Component type at this dimension. Optional for the same reason as
     * `PropertyDescription.type`: an unwrapped array slot whose parent
     * state variable lacks `createComponentOfType` has no type. */
    type?: string;
    isArray: boolean;
    numDimensions?: number;
};

type WrappingComponentElement =
    string | { componentType: string; isAttributeNamed: string };

type ArrayEntryPrefixDescription = {
    arrayVariableName: string;
    numDimensions: number;
    wrappingComponents: WrappingComponentElement[][];
};

type StateVariableDescription = {
    public: boolean;
    createComponentOfType?: string;
    isArray: boolean;
    numDimensions?: number;
    schemaSubarrays?: Record<string, SchemaSubarrayDescription>;
    wrappingComponents?: WrappingComponentElement[][];
    getArrayKeysFromVarName?: Function;
    arrayVarNameFromPropIndex?: Function;
    description: string;
    fromAttribute?: boolean;
    /**
     * If `true`, this state variable is excluded from the author-facing
     * schema even though it remains usable at runtime. Set by the runtime
     * for plumbing state vars (renamed-aside `Original`/`Preliminary`
     * forms, internal coordination state) that should not appear in
     * autocomplete or context help. Companion to
     * `AttributeObject.excludeFromSchema` (which hides the attribute and
     * its companion state var, #1090). See #1089.
     */
    excludeFromSchema?: boolean;
    /** Docs-only: functional group for the reference docs. See
     * `AttributeDefinition.groupName`. */
    groupName?: string;
    /** Docs-only: surface in the docs "Highlighted" section. See
     * `AttributeDefinition.highlighted`. */
    highlighted?: boolean;
};

type PublicStateVariableDescription = {
    public: boolean;
    /** Some public state variables (mainly array slots) don't declare a
     * `createComponentOfType` — kept optional to match the underlying
     * `StateVariableDescription`. The ternary in `singlePropFromDescription`
     * is load-bearing for these cases. */
    createComponentOfType?: string;
    isArray: boolean;
    numDimensions?: number;
    schemaSubarrays?: Record<string, SchemaSubarrayDescription>;
    wrappingComponents?: WrappingComponentElement[][];
    getArrayKeysFromVarName?: Function;
    arrayVarNameFromPropIndex?: Function;
    /**
     * Per-dimension alias table populated by the runtime in
     * `BaseComponent.returnStateVariableInfo` from each state def's
     * `indexAliases` (e.g. `Vector.head` carries `[["x","y","z"]]`).
     * Surfaced into the schema by `singlePropFromDescription` so the editor
     * can resolve `$vector.head.x` and `$line.points[1].x` without chasing
     * through the array slot's `type`.
     */
    indexAliases?: string[][];
    description: string;
    fromAttribute?: boolean;
    /**
     * Resting value the runtime uses when nothing else (attribute, child,
     * parent) sets the state variable. Surfaced here by
     * `BaseComponent.returnStateVariableInfo` from each state def's
     * `hasEssential` + `defaultValue` pair. Used by the attribute loop to
     * fall back when an attribute declaration does not carry its own
     * `defaultValue` (e.g. number-display attrs like `padZeros`,
     * `displayDigits`, whose default lives on the state variable).
     */
    defaultValue?: unknown;
    /** See `StateVariableDescription.excludeFromSchema`. */
    excludeFromSchema?: boolean;
    /** Docs-only: functional group for the reference docs. See
     * `AttributeDefinition.groupName`. */
    groupName?: string;
    /** Docs-only: surface in the docs "Highlighted" section. See
     * `AttributeDefinition.highlighted`. */
    highlighted?: boolean;
};

type SchemaAttribute = {
    name: string;
    /**
     * The attribute's own type, derived from its `createComponentOfType` /
     * `createPrimitiveOfType` declaration (`string` is normalized to `text`).
     * An attribute with a list of valid values has type `keyword`.
     */
    type?: string;
    /** Values accepted by validation/schema checks. */
    values?: string[];
    /**
     * Optional author-facing subset used for autocomplete suggestions. Each
     * entry carries the literal value plus an optional human-readable
     * description. Boolean aliases injected via `valueForTrue`/`valueForFalse`
     * are intentionally kept out of this list and live only in `values`.
     */
    autocompleteValues?: ValidValueEntry[];
    /**
     * `true` when the entries in `autocompleteValues` are suggestions rather
     * than the permitted set — the attribute declared `suggestedValues`, so
     * there is no companion `values` list and an unlisted value is not an
     * error. Author-facing surfaces use it to stay honest about the list: the
     * help panel labels it "Suggested values" rather than "Allowed values",
     * and autocomplete keeps its free-text behavior for a value the list
     * doesn't contain.
     */
    suggestedValuesOnly?: boolean;
    /**
     * For an attribute naming a `<list>`'s type (`namesListType`, LISTS-2.8), the
     * type to write for a value that names none but means one: `number` for
     * `integer`, `content` for a content tag (`p`, `section`). Its `values`
     * are then every type a list may be (the value types, `content` and
     * every object tag), while `autocompleteValues` are the few offered
     * (`suggestedValuesOnly`).
     */
    valueSuggestions?: Record<string, string>;
    /**
     * `true` when the attribute's value names a tag (`<collect
     * componentType>`, a `<list>`'s `type`), matched exactly (NAMES-1.1):
     * a value naming a tag in another case is applied under the tag's
     * spelling, with `doenet-w0197`, for now.
     */
    namesComponentType?: boolean;
    /**
     * `true` when the attribute is list-valued (e.g. `createComponentOfType:
     * "textList"`) and declares `validValues`. In that case `validValues`
     * constrains *each item* of the list, so the LSP and docs phrase the
     * constraint per-item and the schema-violation check validates each
     * whitespace-separated token rather than the whole value.
     */
    isList?: boolean;
    /** One-sentence description of the attribute, surfaced in editor help and docs. */
    description: string;
    /** Default value for the attribute (if defined). */
    defaultValue?: unknown;
    /**
     * Values a parent or container has for the attribute that this element
     * doesn't inherit, taking its own `defaultValue` instead (the worker's
     * `fallBackIgnoresValues`): a graphical object's `styleNumber` doesn't
     * inherit 0. Read by the editor to follow the runtime's style number.
     */
    notInheritedValues?: unknown[];
    /**
     * `true` when the element takes its parent's value even when that is the
     * parent's own default (the worker's `fallBackToParentDefault`): a
     * `<label>`'s `styleNumber` is its object's.
     */
    inheritsParentDefault?: boolean;
    /** Docs-only: functional group this attribute belongs to in the reference
     * docs (e.g. `"number-display"`). See `AttributeDefinition.groupName`. */
    groupName?: string;
    /** Docs-only: when `true`, surface this attribute in the docs "Highlighted"
     * section. See `AttributeDefinition.highlighted`. */
    highlighted?: boolean;
};

type SchemaElement = {
    /** The component type of this component */
    name: string;
    /** The types of children this component can have */
    children: string[];
    /**
     * Compact per-child bucket: a digit string aligned position-for-position
     * with `children`. Each character is the smallest (most direct) rank by
     * which that child is allowed here:
     *   `0` — directly listed in one of this component's child groups
     *         (e.g. `<math>` for `<number>`);
     *   `1` — inherits from a directly-listed type;
     *   `2` — reaches the list only via an adapter (e.g. `<point>` adapting
     *         to `math`), or via `allowInSchemaAnywhere`/`AsComponent`.
     *
     * Encoded as a string rather than a `Record<string, number>` so that the
     * generated JSON doesn't grow one pretty-printed line per (element ×
     * child); a 90-child element contributes ~90 characters instead of
     * ~92 lines.
     */
    childBuckets: string;
    /**
     * Abstract (`_`-prefixed) componentTypes this element inherits from, in
     * order from nearest to furthest (so `[..., "_block", "_base"]` for a
     * block component). The editor reads this to let the per-container
     * suggestion-override map (`CONTAINER_SUGGESTION_OVERRIDES`) be keyed by
     * an abstract ancestor (e.g. `_sectioningComponent`) and apply to every
     * concrete element that inherits from it — picked by first match in the
     * chain, so a more specific ancestor override wins over a broader one.
     */
    abstractAncestors: string[];
    /** The attributes that can be specified on this component */
    attributes: SchemaAttribute[];
    /** The properties (public state variables) that this component has */
    properties: PropertyDescription[];
    /** Whether this component can be a top-level component */
    top: boolean;
    /** Whether this component accepts string children */
    acceptsStringChildren: boolean;
    /** Whether descendants are accessible only via index */
    takesIndex: boolean;
    /** One-sentence summary of the component, surfaced in editor help and docs. */
    summary: string;
    /**
     * Reference-page slug for this component, or `null` when no docs page
     * exists for it. The generator always emits this field — either a string
     * (resolved from the `componentDocs.docsSlug` declared on the class, or
     * the component type when none is declared) or `null` (intentionally
     * undocumented or no `.mdx` page on disk). Editor help reads this
     * directly; an absent field would be a bug.
     */
    docsSlug: string | null;
    /**
     * Author-facing tag name shown in the docs index in place of `name`.
     * Present only when the class declares `componentDocs.displayName` (e.g.
     * `matrixRow → "row"`). Undefined means "use `name` as-is".
     */
    displayName?: string;
    /**
     * Parenthetical disambiguator appended to the displayed tag in the docs
     * index, e.g. `displayContext: "in a table"` renders as `<row> (in a
     * table)`. Used alongside `displayName` to distinguish multiple entries
     * that share an author-facing tag.
     */
    displayContext?: string;
    /**
     * Map from child component type → alias element name in `aliasedElements`.
     * When editor help is computed for a child of this element whose
     * component type is in this map, the help is read from the alias instead.
     */
    childContextHelp?: Record<string, string>;
    /**
     * Layout classification derived from the component's inheritance chain:
     * `"inline"` for descendants of `_inline` (InlineComponent), `"block"`
     * for descendants of `_block` (BlockComponent), `"other"` for anything
     * else. The pretty-printer reads this to decide whether to flow children
     * as prose (`fill`) or break each on its own line.
     */
    layoutCategory: "inline" | "block" | "other";
};

/**
 * Help payload for an alias-only component (e.g. one with
 * `excludeFromSchema = true` but referenced via `childAliases`). Mirrors the
 * help-relevant fields of `SchemaElement`.
 *
 * `children` / `acceptsStringChildren` are populated the same way regular
 * `SchemaElement`s populate them (via `determineChildren`) so the LSP can
 * validate the alias's children against the alias target's child groups
 * rather than against the canonical entry's — e.g. `<row>` inside `<matrix>`
 * is the `matrixRow` alias (a `MathList`), so its allowed children are
 * `<math>` etc., not the tabular `<row>`'s `<cell>` (issue #1174).
 */
type AliasedSchemaElement = {
    name: string;
    summary: string;
    docsSlug: string | null;
    /** See `SchemaElement.displayName`. */
    displayName?: string;
    /** See `SchemaElement.displayContext`. */
    displayContext?: string;
    attributes: SchemaAttribute[];
    properties: PropertyDescription[];
    /** See `SchemaElement.children`. */
    children: string[];
    /** See `SchemaElement.childBuckets`. */
    childBuckets: string;
    /** See `SchemaElement.abstractAncestors`. */
    abstractAncestors: string[];
    /** See `SchemaElement.acceptsStringChildren`. */
    acceptsStringChildren: boolean;
};

/**
 * Child-relation ranks encoded as digits in `SchemaElement.childBuckets`.
 * Smaller is more direct. See `SchemaElement.childBuckets` and
 * `classifyInheritOrAdapt`.
 */
const CHILD_RANK_DIRECT = 0;
const CHILD_RANK_INHERITED = 1;
const CHILD_RANK_ADAPTER = 2;

/**
 * Generates a comprehensive schema of all DoenetML components and their metadata.
 *
 * This function creates a schema that includes:
 * - All non-abstract, non-excluded component types
 * - Component attributes with their valid values
 * - Component children relationships (including inherited/adapted types)
 * - Public state variables (i.e., properties)
 * - Array entry prefixes and property aliases
 *
 * The schema generation process:
 * 1. Creates component info objects and filters out excluded components
 * 2. Builds a map of inherited and adapted component types
 * 3. Removes abstract components (prefixed with "_")
 * 4. For each component, collects:
 *    - Attributes from the component's attribute object
 *    - Valid child component types from child groups
 *    - String children acceptance flags
 *    - Additional schema children from component class metadata
 *    - Public state variable descriptions and aliases
 *
 * @returns {Object} An object containing an `elements` array of {@link SchemaElement} objects,
 *          where each element represents a component type with its full schema definition
 *          including name, children, attributes, properties, and string acceptance
 */
export function getSchema(
    componentInfoObjects: ComponentInfoObjects = createComponentInfoObjects() as ComponentInfoObjects,
) {
    // Work on a shallow copy so the schema filtering doesn't mutate the
    // shared registry (`publicStateVariableInfo` reads classes lazily from
    // it, so deletions break later property lookups for excluded classes
    // referenced via `childAliases`).
    let componentClasses = { ...componentInfoObjects.allComponentClasses };
    const allClassesIncludingExcluded =
        componentInfoObjects.allComponentClasses;

    // If a component class has the static variable excludeFromSchema set,
    // then we ignore it completely.
    for (const type in componentClasses) {
        const cClass = componentClasses[type];
        if (cClass.excludeFromSchema) {
            delete componentClasses[type];
        }
    }

    // The two schema marks contradict each other: one says the replacement
    // type is unpredictable, the other names it. Both are statics, so a
    // composite that extends a marked one inherits the mark even when it
    // declares a replacement type of its own (`SortIndices extends Sort`, but
    // always expands to `number`). The loop below would silently let
    // `allowInSchemaAnywhere` win and widen the subclass to every container,
    // so hard-fail instead and make the subclass say which it means.
    for (const type in componentClasses) {
        const cClass = componentClasses[type];
        if (cClass.allowInSchemaAnywhere && cClass.allowInSchemaAsComponent) {
            throw Error(
                `\`${type}\` sets both allowInSchemaAnywhere and allowInSchemaAsComponent ` +
                    `[${cClass.allowInSchemaAsComponent.join(", ")}]. A composite either has an ` +
                    `unpredictable replacement type or a fixed one, not both. If the mark comes ` +
                    `from a base class, set \`static allowInSchemaAnywhere = false\` on the subclass.`,
            );
        }
    }

    /**
     * A record of, for each component type, the list of all component types that
     * inherit from or adapt to that component type.
     */
    const inheritedOrAdaptedTypes: Record<string, string[]> = {};
    /**
     * Parallel to `inheritedOrAdaptedTypes`: for each `type1`, a map from each
     * member type2 to how it reaches `type1` (`CHILD_RANK_*`). Composites
     * pulled in via `allowInSchemaAsComponent`/`allowInSchemaAnywhere` are
     * ranked as adapters — they're not natural literal children.
     */
    const inheritedOrAdaptedRanks: Record<string, Record<string, number>> = {};

    for (const type1 in componentClasses) {
        const inherited: string[] = [];
        const ranks: Record<string, number> = {};
        for (const type2 in componentClasses) {
            // Skip abstract components
            if (type2[0] === "_") {
                continue;
            }

            const relation = classifyInheritOrAdapt({
                startingType: type2,
                destinationType: type1,
                componentInfoObjects,
            });
            if (relation !== "none") {
                inherited.push(type2);
                ranks[type2] = relationBucket(relation);
                continue;
            }

            // If a composite component class has the static variable allowInSchemaAsComponent set
            // then we will, in addition, treat is as though it were any of those
            // component types when determining schema relationships

            // A list component (`listEntryComponentType`) is likewise treated as
            // the type of its entries, which is how its parent sees it, unless
            // the class itself sets `allowInSchemaAsComponent` to nothing to
            // keep out of the schema (`<controlVectors>`, which only
            // `<bezierControls>` holds).
            const cClass = componentClasses[type2];
            const listOptsOut =
                Object.hasOwn(cClass, "allowInSchemaAsComponent") &&
                !cClass.allowInSchemaAsComponent;
            const alternativeTypes = cClass.listEntryComponentType
                ? listOptsOut
                    ? undefined
                    : [cClass.listEntryComponentType]
                : componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: type2,
                        baseComponentType: "_composite",
                    })
                  ? cClass.allowInSchemaAsComponent
                  : undefined;
            if (alternativeTypes) {
                for (let alt_type of alternativeTypes) {
                    if (
                        classifyInheritOrAdapt({
                            startingType: alt_type,
                            destinationType: type1,
                            componentInfoObjects,
                        }) !== "none"
                    ) {
                        inherited.push(type2);
                        ranks[type2] = CHILD_RANK_ADAPTER;
                        break;
                    }
                }
            }

            // If a composite component class has the static variable allowInSchemaAnywhere set to true,
            // then we will, in addition, treat it as though it were any component type when determining schema relationships.
            // The one exception is that we don't want to treat it as though it were an _error component type,
            // as that would cause it to show up in the schema as a possible child of even components with no children.

            if (
                componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: type2,
                    baseComponentType: "_composite",
                }) &&
                cClass.allowInSchemaAnywhere &&
                type1 !== "_error"
            ) {
                inherited.push(type2);
                ranks[type2] = CHILD_RANK_ADAPTER;
            }
        }
        inheritedOrAdaptedTypes[type1] = inherited;
        inheritedOrAdaptedRanks[type1] = ranks;
    }

    // Remove abstract components from the schema
    // (Use shallow copy as we still need them in componentInfoObjects for other functionality.)
    componentClasses = { ...componentClasses };
    for (const type in componentClasses) {
        if (type[0] === "_") {
            delete componentClasses[type];
        }
    }

    function determineChildren(cClass: ComponentClass) {
        let children: string[] = [];
        const childRanks: Record<string, number> = {};
        let acceptsStringChildren = false;
        // Whether the class declares `_base` as a child, i.e. takes arbitrary
        // content rather than a named set of children. Only such a class needs
        // the `allowInSchemaAnywhere` widening below.
        let acceptsAnyChild = false;

        // Record `name` as a child, keeping the smallest (most direct) rank
        // when it's reachable through more than one declared child group.
        const addChild = (name: string, rank: number) => {
            children.push(name);
            const existing = childRanks[name];
            if (existing === undefined || rank < existing) {
                childRanks[name] = rank;
            }
        };
        // Expand a declared child-group type to itself plus everything that
        // inherits from or adapts to it, carrying each member's relation rank.
        const addExpanded = (type2: string) => {
            for (const member of inheritedOrAdaptedTypes[type2]) {
                addChild(
                    member,
                    inheritedOrAdaptedRanks[type2][member] ?? CHILD_RANK_DIRECT,
                );
            }
        };

        const childGroups = cClass.returnChildGroups();

        for (const groupObj of childGroups) {
            // one can add a excludeFromSchema to a child group
            // to keep it from showing up in the schema
            if (!groupObj.excludeFromSchema) {
                for (const type2 of groupObj.componentTypes) {
                    if (type2 in inheritedOrAdaptedTypes) {
                        addExpanded(type2);
                    }
                    if (
                        type2 === "string" ||
                        type2 === "_base" ||
                        type2 === "_inline"
                    ) {
                        acceptsStringChildren = true;
                    }
                    if (type2 === "_base") {
                        acceptsAnyChild = true;
                    }
                }
            }
        }

        // The static variable additionalSchemaChildren on a component class
        // can be used to add children to the schema that wouldn't show up otherwise.
        // Two uses are:
        // 1. to include children that are accepted by sugar but are not in a child group
        //    because the sugar moves them to no longer be children
        // 2. to add composite children to the schema even though they should be expanded,
        //    (as adding a composite child to a child group will prevent it from being expanded)
        if (cClass.additionalSchemaChildren) {
            for (const type2 of cClass.additionalSchemaChildren) {
                if (type2 in inheritedOrAdaptedTypes) {
                    if (cClass.additionalSchemaChildrenDoNotInherit) {
                        // Only the declared type itself is added (no
                        // inheritance), so it's a direct child.
                        addChild(type2, CHILD_RANK_DIRECT);
                    } else {
                        addExpanded(type2);
                    }
                }
                if (
                    type2 === "string" ||
                    type2 === "_base" ||
                    type2 === "_inline"
                ) {
                    acceptsStringChildren = true;
                }
                if (type2 === "_base") {
                    acceptsAnyChild = true;
                }
            }
        }

        // The other half of `allowInSchemaAnywhere`. That mark says the
        // composite's replacements are copies of whatever an author puts inside
        // it, so it is accepted wherever its container accepts children — and
        // by the same argument such a composite must accept whatever its
        // container would have. It already says so, by declaring `_base` as a
        // child; what `_base` no longer reaches is a component narrowed by
        // `inSchemaOnlyInheritAs`, which deliberately inherits from nothing.
        // Without this, `<chart><repeat><series>…</series></repeat></chart>` is
        // reported as a series in the wrong place, when a composite is exactly
        // what an author reaches for to build one series per group of data.
        //
        // Gated on `_base` because `allowInSchemaAnywhere` says nothing about
        // what a composite takes *inside* it: `<select>` takes only `<option>`
        // and `<collect>` takes no children at all, and widening those would
        // accept in the editor what core then rejects as an invalid child.
        if (cClass.allowInSchemaAnywhere && acceptsAnyChild) {
            for (const type2 in componentClasses) {
                addChild(type2, CHILD_RANK_ADAPTER);
            }
        }

        children = [...new Set(children)];
        // Encode the per-child bucket as a digit string aligned with
        // `children`, so the JSON doesn't grow one line per (element ×
        // child) when pretty-printed. Consumers either index into it
        // directly or rehydrate a Record on demand.
        const childBuckets = children
            .map((name) => String(childRanks[name] ?? CHILD_RANK_DIRECT))
            .join("");
        return { children, childBuckets, acceptsStringChildren };
    }

    const { children: documentChildren } = determineChildren(
        componentClasses["document"],
    );

    const documentChildrenSet = new Set(documentChildren);

    /**
     * Extract attributes, properties, summary, and docsSlug for a class.
     * Used for both regular schema elements and alias-target help payloads.
     */
    function buildHelpPayloadForClass(
        type: string,
        cClass: ComponentClass,
    ): Pick<
        SchemaElement,
        "attributes" | "properties" | "summary" | "docsSlug"
    > {
        const attributes: SchemaAttribute[] = [];
        const attrObj = cClass.createAttributesObject();
        // Collect state-variable names that must be excluded from the
        // schema. Three sources, all merged into one set so the property /
        // alias loops can filter through a single check:
        //
        //   (a) Attribute is excluded *and* declares a `createStateVariable`
        //       — hides the companion state var alongside the attribute
        //       (PR #1090; covers `<subsetOfRealsInput>`'s `xMin`).
        //
        //   (b) Attribute declares `stateVarExcludeFromSchema` — keeps the
        //       attribute author-facing but hides its plumbing-named
        //       companion state var (e.g. `<answer>`'s `colorCorrectness`
        //       attribute → `colorCorrectnessPreliminary` state var).
        //
        //   (c) State variable itself carries `excludeFromSchema: true`,
        //       propagated by `BaseComponent.returnStateVariableInfo` from
        //       the state def — covers directly-defined plumbing vars,
        //       most prominently the renamed-aside entries produced by
        //       `renameStateVariable` (`disabledOriginal`, `valuePreRound`,
        //       …). See #1089.
        // Only sources (a)/(b) — both attribute-derived — can be computed
        // here. Source (c) lives on the state def and is folded in by
        // `buildPropertiesForType` below, which has access to the state
        // variable descriptions. The merged set is then used to gate both
        // properties and aliases inside that function.
        const attributeExcludedStateVariableNames = new Set<string>();
        for (const attrName in attrObj) {
            const attrDef = attrObj[attrName];
            if (
                (attrDef.excludeFromSchema ||
                    attrDef.stateVarExcludeFromSchema) &&
                attrDef.createStateVariable
            ) {
                attributeExcludedStateVariableNames.add(
                    attrDef.createStateVariable,
                );
            }
        }
        // Map state variable name → its essential `defaultValue`, when the
        // state def declares one. Used below to surface a default for
        // attributes (e.g. `padZeros`, `displayDigits`) whose attribute
        // declaration omits `defaultValue` because the actual resting value
        // is defined on the state variable, not the attribute. We read from
        // the *full* (non-public-only) state variable info so non-public
        // state defs can still donate a default to a public attribute.
        const stateVarDefaults: Record<string, unknown> = {};
        const stateVarInfo =
            componentInfoObjects.stateVariableInfo[type]
                ?.stateVariableDescriptions;
        if (stateVarInfo) {
            for (const varName in stateVarInfo) {
                const svDesc = stateVarInfo[varName] as {
                    defaultValue?: unknown;
                };
                if (svDesc.defaultValue !== undefined) {
                    stateVarDefaults[varName] = svDesc.defaultValue;
                }
            }
        }
        for (const attrName in attrObj) {
            const attrDef = attrObj[attrName];
            if (attrDef.excludeFromSchema) continue;

            // Hard-fail on missing description. Mirrors the validValues
            // guard below and the per-component summary guard further on.
            if (
                typeof attrDef.description !== "string" ||
                attrDef.description.trim() === ""
            ) {
                throw new Error(
                    `Invalid description for attribute \`${type}.${attrName}\`: every non-excluded attribute must declare a non-empty \`description\`. Got: ${JSON.stringify(attrDef.description)}`,
                );
            }

            const attrSpec: SchemaAttribute = {
                name: attrName,
                description: attrDef.description,
            };
            // Docs-only grouping metadata, surfaced into the reference docs.
            if (attrDef.groupName !== undefined) {
                attrSpec.groupName = attrDef.groupName;
            }
            if (attrDef.valueNamesComponentType) {
                attrSpec.namesComponentType = true;
            }
            if (attrDef.highlighted !== undefined) {
                attrSpec.highlighted = attrDef.highlighted;
            }
            // Prefer the default declared on the attribute itself. When it
            // doesn't declare one, fall back to the matching state
            // variable's default — this covers number-display attributes
            // like `padZeros`, `displayDigits`, `displayDecimals`, etc.
            // whose actual resting value is defined on the state variable
            // (so the runtime can also inherit it from a child/parent)
            // rather than on the attribute. The matching state variable is
            // the one named by `createStateVariable`, or — when the
            // attribute doesn't even declare a `createStateVariable` — a
            // state variable with the same name as the attribute.
            //
            // The attribute-name fallback relies on a codebase convention:
            // when a `returnXxxAttributes()` helper omits both
            // `defaultValue` and `createStateVariable` from an attribute
            // declaration, the attribute and its backing state variable
            // share a name (e.g. `padZeros` → `padZeros`). If that
            // convention is ever broken — an attribute happens to share a
            // name with an unrelated state variable — this would silently
            // pull in the wrong default. We accept that risk because the
            // alternative (a heavier explicit mapping) would force every
            // attribute declaration to wire up a state variable name even
            // when the existing convention already pairs them.
            const fallbackStateVarName =
                attrDef.createStateVariable ?? attrName;
            const fallbackDefault = stateVarDefaults[fallbackStateVarName];
            const resolvedDefault =
                attrDef.defaultValue !== undefined
                    ? attrDef.defaultValue
                    : fallbackDefault;
            if (resolvedDefault !== undefined) {
                attrSpec.defaultValue =
                    encodeDefaultValueForJson(resolvedDefault);
            }
            // How the attribute is inherited where the runtime departs from
            // "a value written around it": read by the editor so its style
            // number matches the runtime's (INHERITANCE-1.5).
            if (
                attrDef.fallBackIgnoresValues &&
                attrDef.fallBackIgnoresValues.length > 0
            ) {
                attrSpec.notInheritedValues = attrDef.fallBackIgnoresValues;
            }
            if (attrDef.fallBackToParentDefault) {
                attrSpec.inheritsParentDefault = true;
            }

            const booleanAliasValues: string[] = [];
            if (attrDef.valueForTrue !== undefined)
                booleanAliasValues.push("true");
            if (attrDef.valueForFalse !== undefined)
                booleanAliasValues.push("false");

            if (attrDef.validValues && attrDef.suggestedValues) {
                throw new Error(
                    `Attribute \`${type}.${attrName}\` declares both \`validValues\` and \`suggestedValues\`. They are the enforcing and non-enforcing forms of the same list — pick one.`,
                );
            }

            if (attrDef.validValues) {
                assertValueEntries(
                    attrDef.validValues,
                    "validValues",
                    type,
                    attrName,
                );
                const validValueStrings = attrDef.validValues.map(
                    (v) => v.value,
                );
                attrSpec.values =
                    booleanAliasValues.length > 0
                        ? [
                              ...new Set([
                                  ...validValueStrings,
                                  ...booleanAliasValues,
                              ]),
                          ]
                        : validValueStrings;
                attrSpec.autocompleteValues = attrDef.validValues;

                // List-valued attributes (e.g. `createComponentOfType:
                // "textList"`, or a `*Array` primitive) interpret `validValues`
                // per-item. Mark the schema entry so the LSP and docs phrase
                // the constraint as "each item must be one of …" and the
                // schema-violation check validates each token, not the whole
                // value.
                const isListType =
                    (typeof attrDef.createComponentOfType === "string" &&
                        attrDef.createComponentOfType.endsWith("List")) ||
                    (typeof attrDef.createPrimitiveOfType === "string" &&
                        attrDef.createPrimitiveOfType.endsWith("Array"));
                if (isListType) {
                    attrSpec.isList = true;
                }
            } else if (attrDef.suggestedValues) {
                assertValueEntries(
                    attrDef.suggestedValues,
                    "suggestedValues",
                    type,
                    attrName,
                );
                // Only `autocompleteValues` — deliberately not `values`. The
                // two consumers of `values` are the language server's
                // "must be one of" check and the RELAX NG schema, and neither
                // should fire for a list that is a helpful subset rather than
                // the permitted set. The autocomplete and context-help paths
                // read `autocompleteValues` and are unaffected.
                attrSpec.autocompleteValues = attrDef.suggestedValues;
                attrSpec.suggestedValuesOnly = true;
                if (attrDef.namesListType) {
                    // every type a `<list>` may be (LISTS-2.8), as the load reads
                    // it: too many to offer, but the language server checks
                    // a value against them, and suggests a type for a value
                    // naming none but meaning one
                    Object.assign(
                        attrSpec,
                        listTypeValues(componentInfoObjects as any),
                    );
                }
            } else if (
                attrDef.createPrimitiveOfType === "boolean" ||
                attrDef.createComponentOfType === "boolean"
            ) {
                attrSpec.values = ["true", "false"];
            }

            // The attribute's type comes from its own declaration, not from a
            // mapping to a same-named property. A `string` primitive is
            // surfaced as `text`; an attribute that enumerates valid values is
            // surfaced as `keyword`; a reference-creating attribute is
            // surfaced as `reference` — or `referenceOrText` when it also sets
            // `allowStrings` (e.g. `<ref to>`, which accepts a URL string in
            // addition to a component reference).
            //
            // `suggestedValues` is intentionally absent here: `keyword` says
            // the value is drawn from a closed set, which is the one thing a
            // suggestion list does not say. Such an attribute keeps the type
            // its own declaration gives it (`text` for `<document lang>`).
            if (attrDef.validValues) {
                attrSpec.type = "keyword";
            } else if (attrDef.createReferences) {
                attrSpec.type = attrDef.allowStrings
                    ? "referenceOrText"
                    : "reference";
            } else {
                const rawType =
                    attrDef.createComponentOfType ??
                    attrDef.createPrimitiveOfType;
                if (rawType) {
                    attrSpec.type = rawType === "string" ? "text" : rawType;
                }
            }

            attributes.push(attrSpec);
        }

        const properties = buildPropertiesForType(
            type,
            attributeExcludedStateVariableNames,
        );

        // Hard-fail on missing summary. Fires for every class that reaches
        // the schema, plus alias targets promoted via `childAliases`
        // (e.g. `<row>` → `<matrixRow>`) — those are `excludeFromSchema`
        // but still emit help payloads here.
        const summary = cClass.componentDocs?.summary;
        if (typeof summary !== "string" || summary.trim() === "") {
            throw new Error(
                `Invalid componentDocs.summary for \`${type}\`: every component reaching the schema must declare a non-empty \`static componentDocs = { summary: "..." }\`. Got: ${JSON.stringify(summary)}`,
            );
        }

        const out: Pick<
            SchemaElement,
            | "attributes"
            | "properties"
            | "summary"
            | "docsSlug"
            | "displayName"
            | "displayContext"
        > = {
            attributes,
            properties,
            docsSlug: null,
            summary,
        };

        const declaredSlug = getDeclaredDocsSlug(cClass.componentDocs, type);
        if (declaredSlug !== null && getExistingDocSlugs().has(declaredSlug)) {
            out.docsSlug = declaredSlug;
        }
        // Author-facing label overrides for the docs index. Both are optional
        // and only emitted when declared on the class — most components leave
        // `name` as the displayed tag and have no parenthetical disambiguator.
        if (typeof cClass.componentDocs?.displayName === "string") {
            out.displayName = cClass.componentDocs.displayName;
        }
        if (typeof cClass.componentDocs?.displayContext === "string") {
            out.displayContext = cClass.componentDocs.displayContext;
        }
        return out;
    }

    function buildPropertiesForType(
        type: string,
        attributeExcludedStateVariableNames: ReadonlySet<string> = new Set(),
    ): PropertyDescription[] {
        const info = componentInfoObjects.publicStateVariableInfo[type];
        if (!info) return [];
        const {
            stateVariableDescriptions,
            arrayEntryPrefixes,
            aliases,
        }: {
            stateVariableDescriptions: Record<string, StateVariableDescription>;
            arrayEntryPrefixes: Record<string, ArrayEntryPrefixDescription>;
            aliases: Record<string, AliasDescription>;
        } = info;

        const publicStateVariableDescriptions =
            stateVariableDescriptions as Record<
                string,
                PublicStateVariableDescription
            >;

        // Build the full excluded set by folding the state-def-level
        // `excludeFromSchema` flags (source (c) in the caller's comment) in
        // with the attribute-derived names (sources (a)/(b)) the caller
        // already passed in. Done here rather than in the caller because
        // the merged set must gate alias resolution below — an alias whose
        // *target* is excluded should be dropped too, regardless of which
        // source put the target in the set — and the caller doesn't have
        // `publicStateVariableDescriptions` in hand to make that decision.
        const allExcluded = new Set(attributeExcludedStateVariableNames);
        for (const varName in publicStateVariableDescriptions) {
            if (publicStateVariableDescriptions[varName].excludeFromSchema) {
                allExcluded.add(varName);
            }
        }

        const properties: PropertyDescription[] = [];

        for (const varName in publicStateVariableDescriptions) {
            if (allExcluded.has(varName)) continue;
            const description = publicStateVariableDescriptions[varName];
            properties.push(
                ...propFromDescription({
                    parentType: type,
                    varName,
                    description,
                    arrayEntryPrefixes,
                    includeSchemaSubarrays: true,
                }),
            );
        }

        const arrayEntryPrefixesLongestToShortest = Object.keys(
            arrayEntryPrefixes,
        ).sort((a, b) => b.length - a.length);

        for (const aliasName in aliases) {
            const aliasInfo = aliases[aliasName];
            const aliasTargetName = aliasInfo.target;
            // Skip aliases that point at an excluded state variable; they
            // would otherwise act as a backdoor for the same excluded property.
            if (allExcluded.has(aliasTargetName)) continue;
            // Defensive: also skip if the alias *name* itself is in the
            // excluded set. In normal use this cannot fire — the runtime
            // populates `aliases` and `stateVariableDescriptions` from a
            // single switch in `BaseComponent.returnStateVariableInfo`, so a
            // name lives in exactly one of those maps. The check guards
            // against a future code path where an attribute's
            // `createStateVariable` (which feeds `allExcluded`) collides
            // with an alias name; without it, such a collision would
            // resurrect the excluded property under its aliased form.
            if (allExcluded.has(aliasName)) continue;
            // An alias may also be excluded on its own (independent of its
            // target), e.g. a runtime-convenience alias.
            if (aliasInfo.excludeFromSchema) continue;
            const aliasTarget =
                publicStateVariableDescriptions[aliasTargetName];
            if (aliasTarget) {
                const aliasDescription: PublicStateVariableDescription = {
                    ...aliasTarget,
                    fromAttribute: false,
                };
                if (aliasInfo.description !== undefined) {
                    aliasDescription.description = aliasInfo.description;
                }
                properties.push(
                    ...propFromDescription({
                        parentType: type,
                        varName: aliasName,
                        description: aliasDescription,
                        arrayEntryPrefixes,
                        includeSchemaSubarrays: false,
                    }),
                );
            } else {
                for (const prefix of arrayEntryPrefixesLongestToShortest) {
                    if (
                        aliasTargetName.substring(0, prefix.length) === prefix
                    ) {
                        const arrayEntry = arrayEntryPrefixes[prefix];
                        const arrayVariableName = arrayEntry.arrayVariableName;
                        // Honor the underlying array state var's exclusion
                        // here too — otherwise an alias whose target points
                        // at an entry of an excluded array (e.g.
                        // `someExcludedArray1`) would leak the array's
                        // contents back into the schema. Today's audit
                        // shows no such case, but future renames may
                        // introduce one.
                        if (allExcluded.has(arrayVariableName)) break;
                        const arrayStateVarDescription =
                            publicStateVariableDescriptions[arrayVariableName];

                        const arrayEntryDescription: PublicStateVariableDescription =
                            {
                                public: true,
                                createComponentOfType:
                                    arrayStateVarDescription.createComponentOfType,
                                description:
                                    aliasInfo.description ??
                                    arrayStateVarDescription.description,
                                isArray: arrayEntry.numDimensions > 0,
                                numDimensions: arrayEntry.numDimensions,
                                wrappingComponents:
                                    arrayEntry.wrappingComponents ||
                                    arrayStateVarDescription.wrappingComponents,
                                getArrayKeysFromVarName:
                                    arrayStateVarDescription.getArrayKeysFromVarName,
                                arrayVarNameFromPropIndex:
                                    arrayStateVarDescription.arrayVarNameFromPropIndex,
                            };

                        properties.push(
                            ...propFromDescription({
                                parentType: type,
                                varName: aliasName,
                                description: arrayEntryDescription,
                                arrayEntryPrefixes,
                                includeSchemaSubarrays: false,
                            }),
                        );
                        break;
                    }
                }
            }
        }

        return properties;
    }

    const elements: SchemaElement[] = [];

    for (const type in componentClasses) {
        const cClass = componentClasses[type];

        const helpPayload = buildHelpPayloadForClass(type, cClass);
        const { children, childBuckets, acceptsStringChildren } =
            determineChildren(cClass);

        const isInline = componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: type,
            baseComponentType: "_inline",
        });
        const isBlock = componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: type,
            baseComponentType: "_block",
        });
        const layoutCategory: "inline" | "block" | "other" = isInline
            ? "inline"
            : isBlock
              ? "block"
              : "other";

        const element: SchemaElement = {
            name: type,
            children,
            childBuckets,
            abstractAncestors: abstractAncestorChain(cClass),
            attributes: helpPayload.attributes,
            properties: helpPayload.properties,
            top:
                cClass.componentType === "document" ||
                documentChildrenSet.has(cClass.componentType),
            acceptsStringChildren,
            takesIndex: cClass.takesIndex ?? false,
            docsSlug: helpPayload.docsSlug,
            summary: helpPayload.summary,
            layoutCategory,
        };
        if (helpPayload.displayName !== undefined) {
            element.displayName = helpPayload.displayName;
        }
        if (helpPayload.displayContext !== undefined) {
            element.displayContext = helpPayload.displayContext;
        }

        elements.push(element);
    }

    // Resolve `childAliases`: for each parent that declares them, populate
    // `childContextHelp` and emit help payloads for any alias targets that
    // are excluded from the main schema.
    const aliasedElements: Record<string, AliasedSchemaElement> = {};
    for (const el of elements) {
        const cClass = allClassesIncludingExcluded[el.name];
        const childAliases = cClass?.componentDocs?.childAliases;
        if (!childAliases) continue;

        el.childContextHelp = { ...childAliases };

        for (const targetName of Object.values(childAliases)) {
            if (
                aliasedElements[targetName] ||
                elements.some((e) => e.name === targetName)
            ) {
                continue; // already emitted
            }
            const targetClass = allClassesIncludingExcluded[targetName];
            if (!targetClass) continue;
            const payload = buildHelpPayloadForClass(targetName, targetClass);
            // Populate `children` / `acceptsStringChildren` from the alias
            // target's own child groups so the LSP can validate `<row>` inside
            // `<matrix>` against `matrixRow`'s `MathList` children (math, …)
            // rather than against the tabular `<row>`'s `<cell>` (#1174).
            const { children, childBuckets, acceptsStringChildren } =
                determineChildren(targetClass);
            const aliased: AliasedSchemaElement = {
                name: targetName,
                attributes: payload.attributes,
                properties: payload.properties,
                docsSlug: payload.docsSlug,
                summary: payload.summary,
                children,
                childBuckets,
                abstractAncestors: abstractAncestorChain(targetClass),
                acceptsStringChildren,
            };
            if (payload.displayName !== undefined) {
                aliased.displayName = payload.displayName;
            }
            if (payload.displayContext !== undefined) {
                aliased.displayContext = payload.displayContext;
            }
            aliasedElements[targetName] = aliased;
        }
    }

    return { elements, aliasedElements };
}

function propFromDescription({
    parentType,
    varName,
    description,
    arrayEntryPrefixes,
    includeSchemaSubarrays,
}: {
    parentType: string;
    varName: string;
    description: PublicStateVariableDescription;
    arrayEntryPrefixes: Record<string, ArrayEntryPrefixDescription>;
    includeSchemaSubarrays: boolean;
}): PropertyDescription[] {
    const props = [
        singlePropFromDescription({
            parentType,
            varName,
            description,
            arrayEntryPrefixes,
        }),
    ];

    if (
        includeSchemaSubarrays &&
        description.isArray &&
        description.schemaSubarrays
    ) {
        /*
         * Contract: All entries in schemaSubarrays must have corresponding entries in arrayEntryPrefixes.
         *
         * schemaSubarrays defines alternative array representations with their dimensions,
         * while arrayEntryPrefixes defines the naming convention and wrapping components for accessing array entries.
         * Each subarray name requires both definitions to generate complete schema information.
         */
        for (const subarrayName in description.schemaSubarrays) {
            const schemaSubarrayDescription =
                description.schemaSubarrays[subarrayName];
            const prefixDescription = arrayEntryPrefixes[subarrayName];

            if (!prefixDescription) {
                throw new Error(
                    `schemaSubarray "${subarrayName}" for state variable "${varName}" ` +
                        `is not defined in arrayEntryPrefixes`,
                );
            }

            props.push(
                singlePropFromDescription({
                    parentType,
                    varName: subarrayName,
                    description: {
                        ...description,
                        isArray: schemaSubarrayDescription.numDimensions > 0,
                        numDimensions: schemaSubarrayDescription.numDimensions,
                        wrappingComponents:
                            prefixDescription.wrappingComponents,
                        // Subarray entries have a different name from the
                        // parent array; they're never themselves created
                        // directly from a same-named attribute.
                        fromAttribute: false,
                        // Prefer the subarray's own description; fall back to
                        // the parent array's so something useful surfaces
                        // even when the subarray is undescribed.
                        description:
                            schemaSubarrayDescription.description ??
                            description.description,
                    },
                    arrayEntryPrefixes,
                }),
            );
        }
    }

    return props;
}

function singlePropFromDescription({
    parentType,
    varName,
    description,
    arrayEntryPrefixes,
}: {
    parentType: string;
    varName: string;
    description: PublicStateVariableDescription;
    arrayEntryPrefixes: Record<string, ArrayEntryPrefixDescription>;
}): PropertyDescription {
    const componentType = description.createComponentOfType;

    // Hard-fail on missing description. Single choke point for direct
    // state vars, aliases, and array-entry-prefix aliases — the existing
    // fallback assembly (`aliasInfo.description ?? arrayStateVarDescription.description`)
    // is preserved upstream, so this only fires when *every* candidate is empty.
    //
    // Plumbing state vars marked `excludeFromSchema` short-circuit upstream
    // in `buildHelpPayloadForClass` (via the `allExcluded` gate) and never
    // reach this function, so they don't need to invent author-facing copy.
    if (
        typeof description.description !== "string" ||
        description.description.trim() === ""
    ) {
        throw new Error(
            `Invalid description for property \`${parentType}.${varName}\` (createComponentOfType=${componentType}): every public state variable, alias, or array-entry property feeding the schema must have a non-empty \`description\`. Got: ${JSON.stringify(description.description)}`,
        );
    }

    const prop: PropertyDescription =
        componentType !== undefined
            ? {
                  name: varName,
                  type: componentType,
                  isArray: description.isArray,
                  description: description.description,
              }
            : {
                  name: varName,
                  isArray: description.isArray,
                  description: description.description,
              };

    if (description.fromAttribute) {
        prop.fromAttribute = true;
    }

    // Docs-only grouping metadata. For attribute-derived properties this is
    // also derivable from the same-named attribute in the docs pipeline; for
    // pure-output properties it is the only source.
    if (description.groupName !== undefined) {
        prop.groupName = description.groupName;
    }
    if (description.highlighted !== undefined) {
        prop.highlighted = description.highlighted;
    }

    if (description.isArray) {
        const numDimensions = description.numDimensions || 1;

        prop.numDimensions = numDimensions;
        prop.indexedArrayDescription = [];

        // Carry the runtime-side per-dimension alias table onto the schema
        // so editor autocomplete / context-help can chase coordinate chains
        // like `$vector.head.x` and `$line.points[1].x` purely through the
        // alias table — never through the array slot's `type`, which is the
        // entry's representation, not a license to expose the inner
        // component's properties.  Only emitted when the runtime declared
        // it on the state var.
        if (description.indexAliases) {
            prop.indexAliases = description.indexAliases;
        }

        const wrappingComponents = description.wrappingComponents || [];

        const arrayEntryPrefixesLongestToShortest = Object.keys(
            arrayEntryPrefixes,
        ).sort((a, b) => b.length - a.length);

        prop.indexedArrayDescription.push(
            createArrayElementDescription(
                wrappingComponents,
                numDimensions,
                componentType,
            ),
        );

        // if the array dimension is two or larger,
        // then we have array elements that are slices of the array
        // but are more than one element
        let propIndexStandin: number[] = [];
        for (let dim = 1; dim < numDimensions; dim++) {
            propIndexStandin.push(1);

            // TODO: fix technical debt so don't have to go through varName
            const varNameForIndexed = description.arrayVarNameFromPropIndex?.(
                propIndexStandin,
                varName,
            ) as string;

            let foundMatch = false;

            for (let prefix of arrayEntryPrefixesLongestToShortest) {
                if (varNameForIndexed.substring(0, prefix.length) === prefix) {
                    const prefixDescription = arrayEntryPrefixes[prefix];

                    const numDimensions = prefixDescription.numDimensions;
                    const wrappingComponents =
                        prefixDescription.wrappingComponents;

                    prop.indexedArrayDescription.push(
                        createArrayElementDescription(
                            wrappingComponents,
                            numDimensions,
                            componentType,
                        ),
                    );

                    foundMatch = true;
                    break;
                }
            }

            if (!foundMatch) {
                throw Error(
                    `Invalid array state variable ${varName} as arrayVarNameFromPropIndex didn't return an array entry`,
                );
            }
        }
    }
    return prop;
}

function createArrayElementDescription(
    wrappingComponents: WrappingComponentElement[][],
    numDimensions: number,
    componentType: string | undefined,
): ArrayElementDescription {
    if (wrappingComponents.length === numDimensions) {
        // the last dimension of the array is wrapped,
        // which means the final result isn't actually an array,
        // but a single component of the wrapped type
        const wrapping = wrappingComponents[wrappingComponents.length - 1][0];

        return {
            isArray: false,
            type:
                typeof wrapping === "string"
                    ? wrapping
                    : wrapping.componentType,
        };
    } else if (wrappingComponents.length > 0) {
        // although the last dimension isn't wrapped, some inner dimension is wrapped,
        // which means the final result is an array, but of a lower dimensions,
        // with type given by the last wrapping component
        const wrapping = wrappingComponents[wrappingComponents.length - 1][0];

        return {
            isArray: true,
            type:
                typeof wrapping === "string"
                    ? wrapping
                    : wrapping.componentType,
            numDimensions: numDimensions - wrappingComponents.length,
        };
    } else {
        // array is not wrapped
        return componentType !== undefined
            ? { isArray: true, type: componentType, numDimensions }
            : { isArray: true, numDimensions };
    }
}

/**
 * Walk a component class's prototype chain and collect the `static
 * componentType` of every abstract (`_`-prefixed) ancestor, in order from
 * nearest to furthest. Used to emit `SchemaElement.abstractAncestors`.
 *
 * JS `class … extends Parent` sets `Object.getPrototypeOf(child)` to
 * `Parent`, so walking the constructor prototype chain visits each ancestor
 * class in turn. The walk stops at the first prototype that isn't a class
 * with a `componentType` (i.e. `Function.prototype` / `Object`).
 */
function abstractAncestorChain(cClass: ComponentClass): string[] {
    const chain: string[] = [];
    let current: unknown = Object.getPrototypeOf(cClass);
    while (typeof current === "function") {
        const ct = (current as { componentType?: unknown }).componentType;
        if (typeof ct === "string" && ct.startsWith("_")) {
            chain.push(ct);
        }
        current = Object.getPrototypeOf(current);
    }
    return chain;
}

type ChildRelation = "direct" | "inherit" | "adapt" | "none";

/** Map a `classifyInheritOrAdapt` result to its emitted `CHILD_RANK_*`. */
function relationBucket(relation: Exclude<ChildRelation, "none">): number {
    switch (relation) {
        case "direct":
            return CHILD_RANK_DIRECT;
        case "inherit":
            return CHILD_RANK_INHERITED;
        case "adapt":
            return CHILD_RANK_ADAPTER;
    }
}

/**
 * Classify how `startingType` reaches `destinationType` for schema-children
 * purposes — the ranked counterpart of the old `checkIfInheritOrAdapt`
 * boolean:
 *   - `"direct"`  — same component type;
 *   - `"inherit"` — inherits from it (honoring `inSchemaOnlyInheritAs`);
 *   - `"adapt"`   — only reachable by adapting into a type that inherits from it;
 *   - `"none"`    — unrelated.
 *
 * As before, inheritance can be overridden by the static variable
 * `inSchemaOnlyInheritAs` on the component class (see `checkIfInherit`).
 */
function classifyInheritOrAdapt({
    startingType,
    destinationType,
    componentInfoObjects,
}: {
    startingType: string;
    destinationType: string;
    componentInfoObjects: ComponentInfoObjects;
}): ChildRelation {
    if (startingType === destinationType) {
        return "direct";
    }

    if (
        checkIfInherit({
            startingType,
            destinationType,
            componentInfoObjects,
        })
    ) {
        return "inherit";
    }

    const startingClass =
        componentInfoObjects.allComponentClasses[startingType];
    const numAdapters = startingClass.numAdapters;

    for (let n = 0; n < numAdapters; n++) {
        const adapterComponentType = startingClass.getAdapterComponentType(
            n,
            componentInfoObjects.publicStateVariableInfo,
        );

        if (
            checkIfInherit({
                startingType: adapterComponentType,
                destinationType,
                componentInfoObjects,
            })
        ) {
            return "adapt";
        }
    }

    return "none";
}

/**
 * Determine if `startingType` inherits from `destinationType`.
 *
 * For the purposes of building the schema, inheritance can be overridden by the static variable `inSchemaOnlyInheritAs`
 * on the component class object.
 *
 * The rules for determining if component type `startingType` inherits from component type `destinationType`
 * depend on whether the component class of  `startingType` has `inSchemaOnlyInheritAs` set:
 * - if `inSchemaOnlyInheritAs` is not set, `startingType` must inherit from `destinationType` (or be equal to `destinationType`),
 * - if `inSchemaOnlyInheritAs` is set, `destinationType` must be in that list or be equal to `startingType`.
 *
 * Return true if `startingType` inherits from `destinationType`.
 * Otherwise return false.
 */
function checkIfInherit({
    startingType,
    destinationType,
    componentInfoObjects,
}: {
    startingType: string;
    destinationType: string;
    componentInfoObjects: ComponentInfoObjects;
}) {
    const startingClass =
        componentInfoObjects.allComponentClasses[startingType];

    // The static variable inSchemaOnlyInheritAs overrides the standard inheritance
    // rules for determining the children of the schema.
    // If inSchemaOnlyInheritAs is an empty array, then only the actual component type is used.
    // Any component types in inSchemaOnlyInheritAs are not checked to see if
    // startingType actually inherit from them, but the idea is that they should.
    // (Otherwise, the autocompletion will suggest invalid child types.)
    if (startingClass.inSchemaOnlyInheritAs) {
        if (
            startingType === destinationType ||
            startingClass.inSchemaOnlyInheritAs.includes(destinationType)
        ) {
            return true;
        }
    } else if (
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: startingType,
            baseComponentType: destinationType,
        })
    ) {
        return true;
    }

    return false;
}
