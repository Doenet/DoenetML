import { DoenetSourceObject, RowCol } from "../doenet-source-object";
import { findAttributeContainingOffset } from "../doenet-source-object/methods/attribute-helpers";
import { doenetSchema } from "@doenet/static-assets/schema";
import type { ValidValueEntry } from "@doenet/static-assets/schema";
import { COMPLETION_SNIPPETS } from "@doenet/static-assets/completion-snippets";
import type { CompletionSnippetCursor } from "@doenet/static-assets/completion-snippet-protocol";
import { DastAttribute, DastElement, isTypedListTag } from "@doenet/parser";
import { getCompletionItems } from "./methods/get-completion-items";
import { getSchemaViolations } from "./methods/get-schema-violations";
import { getTypedListTagFixes } from "./methods/typed-list-tag-fixes";
import {
    getCompletionContext,
    isParenthesizedRefMacro,
    segmentFitsBareMacro,
    type CompletionContext,
    type RefMemberCompletionContext,
} from "./methods/get-completion-context";
import {
    getElementNameAttributeValue,
    type RustResolverAdapter,
} from "./rust-resolver-adapter";
import {
    branchDeclarationBelow,
    branchDeclarations,
} from "./branch-declarations";
import { isRepeatLikeElement } from "./repeat-elements";
import {
    collectModuleInstancesWithCopyOrExtend,
    getEffectiveModuleAttributes,
    type DeclaredModuleAttribute,
} from "./module-attributes";

// Re-exported so consumers (notably `@doenet/lsp`'s context-help feature)
// can type a precomputed completion context they thread into
// `computeContextHelp` to avoid a redundant schema walk per RPC.
export type { TypedListTagFix } from "./methods/typed-list-tag-fixes";
export {
    type CompletionContext,
    type RefMemberCompletionContext,
    isParenthesizedRefMacro,
    segmentFitsBareMacro,
};

/**
 * Per-attribute fields surfaced in autocomplete and the help panel.
 *
 * `values` is the validation set (plain strings, may include boolean aliases
 * like `"true"`/`"false"` injected by `valueForTrue`/`valueForFalse`).
 * `autocompleteValues` is the author-facing list with per-value descriptions —
 * boolean aliases are intentionally omitted so they don't pollute suggestions.
 *
 * The two are independent. An attribute declaring `suggestedValues` has
 * `autocompleteValues` and no `values` at all: it offers completions while
 * accepting anything, so the schema-violation check (which reads only `values`)
 * never fires for it.
 */
export type SchemaAttribute = {
    name: string;
    description?: string;
    /**
     * Component type the attribute's value is parsed as (the worker's
     * `createComponentOfType`). Carried so author-facing surfaces can explain
     * a value syntax the description alone can't — the help panel reads
     * `componentSize` to list the length units an attribute accepts.
     * Optional: only attributes read from the generated schema carry one. A
     * synthesized attribute (an author-declared `<module>` one, from
     * `mergeDeclaredIntoSchemaAttributes`) leaves it unset, so the surfaces
     * that key off it treat the value as unexplained rather than mistyped.
     */
    type?: string;
    values?: string[];
    autocompleteValues?: ValidValueEntry[];
    /**
     * `true` when `autocompleteValues` are suggestions rather than the
     * permitted set. Accompanied by an absent `values`, except on an
     * attribute naming a `<list>`'s type (LISTS-2.8), whose `values` are every type
     * a list may be, too many to offer (`valueSuggestions`). Author-facing
     * surfaces read it to stay honest about the list: the help panel labels it
     * "Suggested values", and autocomplete keeps the free-text "wrap in
     * quotes" hint for a bare value the list doesn't contain instead of going
     * silent as it does for an enum.
     */
    suggestedValuesOnly?: boolean;
    /**
     * `true` when the attribute is list-valued and its `values` constrain each
     * item of the list (not the whole value). Schema-violation checks split the
     * authored value into its entries by the rule for lists and validate each
     * token; the help panel
     * phrases the constraint per-item.
     */
    isList?: boolean;
    /**
     * On an attribute naming a `<list>`'s type (LISTS-2.8): the type to write for a
     * value that names none but means one (`integer` → `number`, a content
     * tag such as `p` → `content`).
     */
    valueSuggestions?: Record<string, string>;
    /**
     * `true` when the value names a tag (`<collect componentType>`, a
     * `<list>`'s `type`), matched exactly: one in another case is the
     * core's `doenet-w0197`.
     */
    namesComponentType?: boolean;
    defaultValue?: unknown;
    /**
     * Values a container has for the attribute that the element doesn't
     * inherit, taking its own `defaultValue` instead: a graphical object's
     * `styleNumber` doesn't inherit 0 (the worker's `fallBackIgnoresValues`).
     */
    notInheritedValues?: unknown[];
    /**
     * `true` when the element takes its parent's value even when that is the
     * parent's own default: a `<label>`'s `styleNumber` is its object's (the
     * worker's `fallBackToParentDefault`).
     */
    inheritsParentDefault?: boolean;
};

/**
 * Per-dimension entry shape mirrored from the schema generator's
 * `ArrayElementDescription` (see `static-assets/src/schema.ts`). `type` is
 * optional because an unwrapped array slot without `createComponentOfType`
 * has no type.
 */
export type ArrayElementDescription = {
    type?: string;
    isArray: boolean;
    numDimensions?: number;
};

/**
 * Per-property fields. `type`/`isArray` are help-only metadata.
 * `numDimensions`, `indexedArrayDescription`, and `indexAliases` are
 * carried only for array properties so the editor can chase coordinate
 * chains (`$vector.head.x`) through the alias table — see
 * `auto-completer/index-aliases.ts`.
 */
export type SchemaProperty = {
    name: string;
    description?: string;
    type?: string;
    isArray?: boolean;
    numDimensions?: number;
    indexedArrayDescription?: ArrayElementDescription[];
    indexAliases?: readonly (readonly string[])[];
};

export type ElementSchema = {
    name: string;
    summary?: string;
    /** Slug into the docs site, used by the help panel to link out. */
    docsSlug?: string | null;
    top: boolean;
    attributes: SchemaAttribute[];
    properties?: SchemaProperty[];
    children: string[];
    /**
     * Per-child bucket encoded as a digit string aligned position-for-position
     * with `children`. `0` = listed in a child group, `1` = inherits from a
     * listed type, `2` = reaches the list only via an adapter (or
     * `allowInSchemaAnywhere`/`AsComponent`). The suggestions panel uses this
     * to prefer natural children and drop adapter-only ones. Optional because
     * hand-built test schemas and pre-#1229 snapshots omit it.
     *
     * Stored as a compact string rather than a `Record<string, number>`
     * because the pretty-printed JSON would otherwise carry one line per
     * (element × child) — for 243 elements that's ~24k lines vs ~250.
     */
    childBuckets?: string;
    /**
     * Abstract (`_`-prefixed) componentTypes this element inherits from,
     * nearest first. The suggestions ranker uses this to let an override
     * keyed by an abstract ancestor (e.g. `_sectioningComponent`) apply to
     * every concrete element inheriting from it. Optional because
     * hand-built test schemas and pre-#1229 snapshots omit it.
     */
    abstractAncestors?: string[];
    acceptsStringChildren: boolean;
    takesIndex?: boolean;
    /** Map from child component type → key in `aliasedElements` providing
     *  context-specific help (e.g. `<row>` inside `<matrix>` → `matrixRow`). */
    childContextHelp?: Record<string, string>;
};

/**
 * Help-only payload carrying alias-specific descriptions (e.g. `matrixRow`).
 * Aliased entries are looked up via a parent element's `childContextHelp` and
 * are never themselves valid top-level/child elements, but they still carry
 * the children/attributes used to validate and complete what the author wrote
 * (e.g. `<row>` inside `<matrix>` accepts `<math>` children and the `MathList`
 * attribute set, not the tabular `<row>`'s; issue #1174).
 *
 * `children` / `acceptsStringChildren` are optional here for backward
 * compatibility with consumers that build aliased entries from older schema
 * snapshots and tests that only need help text. The schema generator
 * populates them on every emitted alias as of #1174.
 */
export type AliasedElementSchema = {
    name: string;
    summary?: string;
    docsSlug?: string | null;
    attributes: SchemaAttribute[];
    properties?: SchemaProperty[];
    children?: string[];
    /** See `ElementSchema.childBuckets`. */
    childBuckets?: string;
    /** See `ElementSchema.abstractAncestors`. */
    abstractAncestors?: string[];
    /**
     * Populated for parity with `ElementSchema` and consumed by downstream
     * tools (e.g. doc generators); the LSP's validation/completion paths
     * don't read this field directly yet — they only consult `children`
     * and `attributes` when resolving an alias.
     */
    acceptsStringChildren?: boolean;
};

export type ProcessedSnippet = {
    key: string;
    element: string;
    normalizedElement: string;
    snippet: string;
    description: string;
    cursor?: CompletionSnippetCursor;
};

export type ResolveRefMemberContainerArgs = {
    /** Character offset into the source string (0-based) */
    offset: number;
    /** Path segments to resolve (e.g., ["foo", "bar"] for $foo.bar) */
    pathParts: string[];
    /** Per-path-part index flags aligned with pathParts. */
    pathPartHasIndex?: boolean[];
    /** Optional flat-tree node index at the given offset, for Rust-backed resolution */
    nodeIndex?: number | null;
};

export type RefMemberContainerResolution = {
    node: DastElement | null;
    unresolvedPathParts: string[];
    /**
     * When the lookup partially resolved (i.e. `node` is null because of a
     * trailing unresolved segment), this is the deepest node that DID
     * resolve. Used by the help layer to perform an `indexAliases`
     * chase: e.g. for `$vector.head.x` the resolver returns `node: null`
     * with `unresolvedPathParts: ["head"]` and
     * `partiallyResolvedNode: <vector>`, and the help layer then checks
     * whether `head` is an array property of `<vector>` whose alias
     * table covers `x`. Unset (or `null`) when no node resolved.
     */
    partiallyResolvedNode?: DastElement | null;
    /**
     * Descendant names that are actually visible from the resolved node (respecting
     * visibility rules like `ChildrenInvisibleToTheirGrandparents`).
     * Resolvers must always provide this field.
     */
    visibleDescendantNames: string[];
    /**
     * Names that, after `node`, name nothing, though `node`'s schema may
     * have a property by them: declared in some but not every branch of a
     * branch container (`$v.head` for a `<point name="head">` in one
     * branch's vector `v`, runtime `doenet-e0093`). Neither completion nor
     * help offers a property by them.
     */
    hiddenMemberNames?: string[];
    /**
     * When `node` is the first of the declarations of a name in every
     * branch of a branch container, each a collection, of tags that differ
     * (a `<repeat>` and a `<select>` of several, alike by item type, CHOICES-1.5): the others. A property after the name is offered only
     * when every one's tag has it, as one only some have is an error
     * (`doenet-e0093`, #2745 item 7).
     */
    otherDeclarations?: DastElement[];
};

export type ResolveRefMemberContainer = (
    args: ResolveRefMemberContainerArgs,
) => Promise<RefMemberContainerResolution | null>;

/**
 * Bundle of resolution + schema data the help layer needs to describe a
 * referent: which node the ref points at, where it lives in the source, and
 * the alias-aware schema entries that provide its summary and docs link.
 */
export type RefHelpInfo = {
    referent: DastElement;
    line: number | undefined;
    ownEntry: ElementSchema | undefined;
    effectiveEntry: ElementSchema | AliasedElementSchema | undefined;
};

/**
 * Repeat-introduced binding visible at a cursor offset: the `<repeat>` /
 * `<repeatForSequence>` ancestor that declares `valueName` or `indexName`,
 * plus which role the name plays. Pure-AST — no rust resolver needed.
 */
export type DerivedRepeatNameInfo = {
    owner: DastElement;
    role: "valueName" | "indexName";
    /** 1-indexed source line of the introducing repeat. */
    line: number | undefined;
};

export type AutoCompleterOptions = {
    sourceObj?: DoenetSourceObject;
    rustResolverAdapter?: RustResolverAdapter;
    getAdditionalRefNames?: (offset: number) => string[];
};

/**
 * Shift snippet cursor offsets after trimming leading whitespace.
 */
function adjustCursorForTrimStart(
    cursor: CompletionSnippetCursor,
    trimmedCharacters: number,
): CompletionSnippetCursor {
    if ("caretOffset" in cursor) {
        return {
            caretOffset: Math.max(0, cursor.caretOffset - trimmedCharacters),
        };
    }

    return {
        selectionStartOffset: Math.max(
            0,
            cursor.selectionStartOffset - trimmedCharacters,
        ),
        selectionEndOffset: Math.max(
            0,
            cursor.selectionEndOffset - trimmedCharacters,
        ),
    };
}

/**
 * The bundled schema elements, retyped as `ElementSchema[]`. The JSON import's
 * structurally-inferred type doesn't satisfy `ElementSchema` (TS widens absent
 * optional fields differently across elements), so we assert the shape once
 * here — the generator guarantees it — and reuse this reference. Keeping it
 * a single shared constant also preserves the
 * `schema === BUNDLED_SCHEMA_ELEMENTS` identity check in `setSchema`.
 */
const BUNDLED_SCHEMA_ELEMENTS =
    doenetSchema.elements as unknown as ElementSchema[];

/**
 * A class to make auto-completion queries on DoenetML source.
 *
 * The completer covers both XML editing workflows and ref workflows such as
 * `$name` and `$name.member`, using the current parsed source plus schema data.
 */
export class AutoCompleter {
    sourceObj: DoenetSourceObject = new DoenetSourceObject();
    schema: ElementSchema[] = [];
    _rustResolverAdapter?: RustResolverAdapter;
    _getAdditionalRefNamesImpl?: (offset: number) => string[];
    /**
     * A map of element names (in lower case) to their canonical
     * capitalization. Names are matched exactly (NAMES-1.1), so this is not
     * how a written tag is recognized (`normalizeElementName` is exact): it
     * is what suggests the spelling of one written in another case
     * (`elementNameDifferingOnlyInCase`), and what lets context help show
     * the docs of the tag a mistyped one was meant to be
     * (`findSchemaElementIgnoringCase`). A lower-cased name two elements
     * share maps to neither (`null`), as it suggests neither.
     */
    schemaLowerToUpper: Record<string, string | null> = {};
    /**
     * Every attribute name some element (or aliased entry) declares, as
     * declared. Names are matched exactly (NAMES-1.1).
     */
    schemaAttributeNames: Set<string> = new Set();
    schemaTopAllowedElements: string[] = [];
    schemaElementsByName: Record<string, ElementSchema> = {};
    /**
     * Aliased schema entries (e.g. `matrixRow`) keyed by their alias name.
     * Used for context-help lookup via parent `childContextHelp`. These are
     * not real elements; do not consult them for child/attribute validation.
     */
    schemaAliasedElementsByName: Record<string, AliasedElementSchema> = {};
    /**
     * Lower-cased index over `schemaAliasedElementsByName` so help lookups can
     * tolerate non-canonical author casing in the alias name. Built once in
     * `setSchema`; aliased maps are small.
     */
    schemaAliasedElementsByLowerName: Map<string, AliasedElementSchema> =
        new Map();
    parentChildMap: Map<string, Set<string>> = new Map();
    nodeAttributeMap: Map<
        string,
        Map<
            string,
            {
                correctCase: Set<string>;
                lowerCase: Set<string>;
                isList: boolean;
            } | null
        >
    > = new Map();
    /**
     * Processed snippets indexed by element (normalized to schema capitalization) for quick lookup.
     */
    snippetsByNormalizedElement: Map<string, ProcessedSnippet[]> = new Map();
    /**
     * Processed snippets indexed by their key (the snippet's unique identifier,
     * which is also the completion `label`). Used by the help layer to look up
     * a snippet's description and template text from a highlighted autocomplete
     * row.
     */
    snippetsByKey: Map<string, ProcessedSnippet> = new Map();

    /**
     * Per-instance allow-list of attributes declared by the `<module>`
     * a given `<module copy="$x" .../>` (or `extend=`) site resolves to
     * (issue #1154 out-of-scope extension).  Keyed by the DAST element of
     * the copy-site; the inner map is lowercased attribute name →
     * declared-attribute metadata (currently the child element's
     * component type, per #1189).
     *
     * Populated by `_refreshModuleInstanceAttributes()` once per source
     * revision; the validation and completion paths consult this map
     * synchronously to augment their canonical-schema decisions for the
     * specific instance.  Sites that don't resolve, target a non-`<module>`,
     * or hit a `<module>` without `<moduleAttributes>` are NOT in the map
     * (per scope-lock: canonical schema applies as-is in those cases).
     */
    _moduleInstanceAttributeAllowlist: Map<
        DastElement,
        Map<string, DeclaredModuleAttribute>
    > = new Map();

    /**
     * `_sourceRevision` snapshot from the rust adapter that the per-instance
     * allowlist was last computed against.  Starts at `-1` so the first
     * refresh always runs.  When the adapter's revision matches, the
     * refresh returns early — back-to-back validation + completion calls
     * between edits do at most one resolver round-trip per site total.
     */
    _moduleInstanceAllowlistSourceRevision = -1;

    /**
     * In-flight refresh promise so concurrent callers (e.g. validation and
     * completion awaited in parallel) join the same `Promise.all` batch
     * instead of each firing their own.  Cleared in a `finally` so the
     * next post-edit call starts a fresh round.  Sequential coalescing
     * still hinges on `_moduleInstanceAllowlistSourceRevision` above.
     */
    _moduleInstanceAllowlistRefreshInFlight: Promise<void> | null = null;

    constructor(
        source?: string,
        schema: ElementSchema[] = BUNDLED_SCHEMA_ELEMENTS,
        options?: AutoCompleterOptions,
    ) {
        this.sourceObj = options?.sourceObj ?? new DoenetSourceObject();
        if (source != null) {
            // Adding a space at the end of the source so that a final "<"
            // will be parsed as a text "<" rather than an invalid element.
            this.sourceObj.setSource(source + " ");
        }
        this._rustResolverAdapter = options?.rustResolverAdapter;
        this._getAdditionalRefNamesImpl = options?.getAdditionalRefNames;
        if (schema) {
            this.setSchema(schema);
        }
    }

    /**
     * Return any additional ref names injected for this offset.
     */
    getAdditionalRefNames(offset: number): string[] {
        return this._getAdditionalRefNamesImpl?.(offset) ?? [];
    }

    /**
     * Attach a rust resolver adapter after construction.  The LSP uses this
     * to plug in the adapter once its worker is ready, without rebuilding
     * the AutoCompleter (which would otherwise force a swap with a fresh
     * `sourceObj` / schema setup).  Queries issued before this is called
     * fall back to the no-rust paths.
     */
    setRustResolverAdapter(adapter: RustResolverAdapter) {
        this._rustResolverAdapter = adapter;
        this._getAdditionalRefNamesImpl = (offset: number) =>
            adapter.getDerivedRepeatNames(offset);
    }

    /**
     * Test whether `name` is addressable from `offset`.
     * Returns `false` when no Rust resolver adapter is set.
     */
    async isNameAddressable(offset: number, name: string): Promise<boolean> {
        if (this._rustResolverAdapter) {
            return this._rustResolverAdapter.isNameAddressableFromOffset(
                offset,
                name,
            );
        }
        return false;
    }

    /**
     * Classify an unresolved reference `$pathParts.join(".")` at `offset`.
     * Delegates to the Rust resolver (the runtime's own algorithm) so
     * `notFound` / `multiple` verdicts are authoritative — and works for a
     * whole member chain (e.g. `["s2", "m"]`), not just a bare name, so the
     * panel can report which whole reference failed. Returns `"indeterminate"`
     * when no resolver is attached (cold start, JS-only tests) so the help
     * layer never presents an incomplete-view miss as a definite verdict.
     */
    async classifyReference(
        offset: number,
        pathParts: string[],
    ): Promise<"found" | "notFound" | "multiple" | "indeterminate"> {
        if (
            this._rustResolverAdapter &&
            typeof this._rustResolverAdapter.classifyReferenceFromOffset ===
                "function"
        ) {
            return this._rustResolverAdapter.classifyReferenceFromOffset(
                offset,
                pathParts,
            );
        }
        return "indeterminate";
    }

    /**
     * Resolve the ref container for member completion from parsed path parts.
     *
     * `pathParts` includes the currently edited segment as its last item.
     * For example, in `$P.coords` this resolves to `P`, while in `$P.coords.`
     * it resolves to `coords`.
     */
    async resolveRefMemberContainerAtOffset(
        offset: number,
        pathParts: string[],
        pathPartHasIndex?: boolean[],
    ): Promise<RefMemberContainerResolution> {
        if (this._rustResolverAdapter) {
            const resolved =
                await this._rustResolverAdapter.resolveRefMemberContainerAtOffset(
                    offset,
                    pathParts,
                    pathPartHasIndex,
                );
            if (resolved) {
                return resolved;
            }
        }
        const unresolvedPathParts =
            pathParts.length > 0 ? pathParts.slice(0, -1) : [];
        return {
            node: null,
            unresolvedPathParts,
            visibleDescendantNames: [],
        };
    }

    /**
     * Rebuild `_moduleInstanceAttributeAllowlist` for every `<module copy=…>`
     * (or `extend=`) site in the current source.  Issued in parallel via
     * `Promise.all`, so a document with N module-copy sites pays one
     * resolver round-trip per site total — not per validation/completion
     * call.
     *
     * Coalesces by `_sourceRevision` from the rust adapter: when the source
     * hasn't changed since the last refresh, this returns immediately.  Two
     * back-to-back callers (validation then completion) thus do at most one
     * resolution per site between each edit, and rapid keystroke bursts
     * drain in one batch when the typing pauses.
     *
     * Disabled when the rust adapter is absent (cold start, tests without
     * WASM) — the allowlist is cleared, and validation/completion fall
     * through to canonical-only behavior identical to today.
     */
    async _refreshModuleInstanceAttributes(): Promise<void> {
        if (!this._rustResolverAdapter) {
            this._moduleInstanceAttributeAllowlist.clear();
            this._moduleInstanceAllowlistSourceRevision = -1;
            return;
        }
        const rev = this._rustResolverAdapter._sourceRevision;
        if (rev === this._moduleInstanceAllowlistSourceRevision) return;

        // Concurrent callers (validation + completion awaited in parallel)
        // would otherwise each issue a full `Promise.all` batch since the
        // revision check passes before either has finished writing.  Stash
        // the in-flight promise so they share one round-trip per site.
        if (this._moduleInstanceAllowlistRefreshInFlight) {
            return this._moduleInstanceAllowlistRefreshInFlight;
        }

        const adapter = this._rustResolverAdapter;
        const refresh = (async () => {
            // `rev` was captured before any await.  If an `updateSource`
            // lands during the `Promise.all` below, `adapter._sourceRevision`
            // will advance past `rev` and `this.sourceObj.dast` may be
            // re-parsed.  The entries we write here then reference the
            // OLD parse's DAST elements while consumers look up new-parse
            // refs and miss — falling back to canonical-only validation
            // for one cycle.  That's self-correcting: the next refresh
            // sees `_sourceRevision !== _moduleInstanceAllowlistSourceRevision`
            // (because we stamp the OLD `rev`, not the current one) and
            // re-runs against the new parse.  No wrong augmentation can
            // be produced — only briefly-missing augmentation.
            const instances = collectModuleInstancesWithCopyOrExtend(
                this.sourceObj.dast,
            );
            const entries = await Promise.all(
                instances.map(async (el) => {
                    const declared = await getEffectiveModuleAttributes(
                        el,
                        adapter,
                    );
                    return [el, declared] as const;
                }),
            );
            this._moduleInstanceAttributeAllowlist.clear();
            for (const [el, declared] of entries) {
                if (declared) {
                    this._moduleInstanceAttributeAllowlist.set(el, declared);
                }
            }
            this._moduleInstanceAllowlistSourceRevision = rev;
        })();
        this._moduleInstanceAllowlistRefreshInFlight = refresh.finally(() => {
            this._moduleInstanceAllowlistRefreshInFlight = null;
        });
        return this._moduleInstanceAllowlistRefreshInFlight;
    }

    /**
     * Set the schema to be used for auto-completion. Optionally also pass an
     * `aliasedElements` map (e.g. `doenetSchema.aliasedElements`) so help
     * lookups can resolve parent-scoped child aliases. When `schema` is the
     * bundled `doenetSchema.elements` and no explicit alias map is provided,
     * the bundled `doenetSchema.aliasedElements` is used so alias-aware help
     * works automatically — no matter whether the schema is set via the
     * constructor or via a later `setSchema()` call. Pass `{}` explicitly to
     * opt out.
     *
     * Note: the auto-load is keyed on **reference identity** to
     * `doenetSchema.elements`, not on deep equality. Callers that pass a copy
     * — e.g. `setSchema([...doenetSchema.elements])` to clone before
     * mutating — silently lose alias-awareness. Pass
     * `doenetSchema.aliasedElements` explicitly in that case.
     */
    setSchema(
        schema: ElementSchema[],
        aliasedElements?: Record<string, AliasedElementSchema>,
    ) {
        this.schema = schema;
        this.schemaAliasedElementsByName =
            aliasedElements ??
            (schema === BUNDLED_SCHEMA_ELEMENTS
                ? (doenetSchema.aliasedElements as Record<
                      string,
                      AliasedElementSchema
                  >)
                : {});
        this.schemaAliasedElementsByLowerName = new Map(
            Object.entries(this.schemaAliasedElementsByName).map(([k, v]) => [
                k.toLowerCase(),
                v,
            ]),
        );
        this.schemaLowerToUpper = {};
        for (const e of this.schema) {
            const lower = e.name.toLowerCase();
            this.schemaLowerToUpper[lower] =
                lower in this.schemaLowerToUpper &&
                this.schemaLowerToUpper[lower] !== e.name
                    ? null
                    : e.name;
        }
        // Seed the attribute names from both the canonical elements and the
        // aliased entries.  Without the alias contribution, an attribute
        // that exists only on an alias target (e.g. a hypothetical `<row>`
        // inside `<matrix>` carrying an attribute that no canonical element
        // declares) would be reported as `UNKNOWN_NAME` by
        // `normalizeAttributeName`, short-circuiting the alias-aware checks
        // in `isAllowedAttribute` / `getAttributeAllowedValues` before they
        // ever ran.
        this.schemaAttributeNames = new Set([
            ...Object.values(this.schemaAliasedElementsByName).flatMap((e) =>
                e.attributes.map((a) => a.name),
            ),
            ...this.schema.flatMap((e) => e.attributes.map((a) => a.name)),
        ]);
        this.schemaElementsByName = Object.fromEntries(
            this.schema.map((e) => [e.name, e]),
        );
        this.schemaTopAllowedElements = this.schema
            .filter((e) => e.top)
            .map((e) => e.name);
        this.parentChildMap = new Map(
            this.schema.map((e) => [e.name, new Set(e.children)]),
        );
        this.nodeAttributeMap = new Map(
            this.schema.map((e) => [
                e.name,
                new Map(
                    e.attributes.map((a) => [
                        a.name,
                        a.values
                            ? {
                                  correctCase: new Set(a.values),
                                  lowerCase: new Set(
                                      a.values.map((v) => v.toLowerCase()),
                                  ),
                                  isList: Boolean(a.isList),
                              }
                            : null,
                    ]),
                ),
            ]),
        );
        this._initializeSnippets();
    }

    /**
     * Get completion items at the given offset, including XML, snippet, and
     * ref-specific completions.
     */
    getCompletionItems = (
        offset: number | RowCol,
        cachedContext?: CompletionContext,
        explicit = false,
    ) => getCompletionItems.call(this, offset, cachedContext, explicit);

    /**
     * Get a list of LSP `Diagnostic`s for schema violations.
     */
    getSchemaViolations = getSchemaViolations;

    /**
     * Quick fixes that rewrite the typed list tags (`<mathList>`, …) in a
     * range of source offsets to `<list type="…">`.
     */
    getTypedListTagFixes = getTypedListTagFixes;

    /**
     * Get the high-level completion context at the given cursor position,
     * including incomplete ref contexts that may not yet parse as full macros.
     */
    getCompletionContext = getCompletionContext;

    /**
     * Get the children allowed inside an `elementName` named element.
     * The name is matched exactly. When `parentName` is provided and
     * declares a `childContextHelp` alias for `elementName` (e.g. `<row>`
     * inside `<matrix>` → `matrixRow`), the alias target's children are
     * returned instead of the canonical entry's — so in-tag completions
     * for `<row>` inside `<matrix>` offer `<math>`, not `<cell>` (#1174).
     *
     * When the resolved alias entry omits `children` (allowed by
     * `AliasedElementSchema` for backward compatibility with consumers
     * that build aliases from older schema snapshots), fall back to the
     * canonical entry's children rather than returning `[]` — matching
     * the symmetric fallback in `isAllowedChild`.
     */
    _getAllowedChildren(elementName: string, parentName?: string): string[] {
        const effective = this._resolveEffectiveByName(elementName, parentName);
        if (effective?.children) {
            return effective.children;
        }
        const normalized = this.normalizeElementName(elementName);
        return this.schemaElementsByName[normalized]?.children || [];
    }

    /**
     * Child-relation ranks for the children returned by `_getAllowedChildren`
     * for the same `(elementName, parentName)` — child component type → bucket
     * (0 direct, 1 inherited, 2 adapter-only; see `ElementSchema.childBuckets`).
     * Reads from the same alias-aware entry `_getAllowedChildren` uses so the
     * names and ranks stay aligned. Returns `{}` when the resolved entry
     * predates `childBuckets` (hand-built test schemas), so callers treat every
     * child as a direct (rank 0) child and keep it.
     */
    _getChildRanks(
        elementName: string,
        parentName?: string,
    ): Record<string, number> {
        // Mirror `_getAllowedChildren`'s fallback: prefer the alias-resolved
        // entry when it carries `children`, otherwise fall back to the
        // canonical entry — so the rank map keys line up with whatever
        // `_getAllowedChildren` just returned.
        const effective = this._resolveEffectiveByName(elementName, parentName);
        const entry = effective?.children
            ? effective
            : this.schemaElementsByName[this.normalizeElementName(elementName)];
        const children = entry?.children;
        const buckets = entry?.childBuckets;
        if (!children || !buckets) return {};
        // Rebuild the per-child Record from the compact digit string on
        // demand — the schema stores `childBuckets` as a string aligned
        // with `children` so the JSON stays small (see
        // `SchemaElement.childBuckets`).
        const ranks: Record<string, number> = {};
        for (let i = 0; i < children.length; i++) {
            const ch = buckets.charCodeAt(i) - 48; // '0' === 48
            ranks[children[i]] = ch >= 0 && ch <= 9 ? ch : 0;
        }
        return ranks;
    }

    /**
     * Whether this element accepts string children (text content), with
     * alias-aware resolution mirroring `_getAllowedChildren`. Used by the
     * suggestions panel to decide whether to say "type text here" alongside
     * (or instead of) the component suggestions.
     */
    _getAcceptsStringChildren(
        elementName: string,
        parentName?: string,
    ): boolean {
        const effective = this._resolveEffectiveByName(elementName, parentName);
        if (
            effective?.children &&
            typeof effective.acceptsStringChildren === "boolean"
        ) {
            return effective.acceptsStringChildren;
        }
        const normalized = this.normalizeElementName(elementName);
        return (
            this.schemaElementsByName[normalized]?.acceptsStringChildren ??
            false
        );
    }

    /**
     * Convenience over `resolveEffectiveSchemaElement` that accepts an
     * element name (canonical or author-cased) rather than a pre-fetched
     * own entry. Returns the alias-aware effective entry: the alias when
     * the (grand)parent declares a `childContextHelp` redirect for this
     * element, otherwise the element's own canonical entry.
     *
     * Callers that need to branch on whether an alias actually applied
     * can compare `result.name` to the normalized input name: when they
     * differ, an alias took effect; when they match, this returned the
     * canonical passthrough. Returns `undefined` only when the element
     * name itself is unrecognized.
     */
    _resolveEffectiveByName(
        elementName: string,
        parentName?: string,
    ): ElementSchema | AliasedElementSchema | undefined {
        const normalized = this.normalizeElementName(elementName);
        if (normalized === "UNKNOWN_NAME") return undefined;
        const ownEntry = this.schemaElementsByName[normalized];
        return this.resolveEffectiveSchemaElement(ownEntry, parentName);
    }

    /**
     * The schema entry of the element `name` names, matched exactly as
     * written (NAMES-1.1): `<MATH>` is no element, as the core reports it
     * (`doenet-e0002`).
     */
    findSchemaElement(name: string): ElementSchema | undefined {
        return Object.prototype.hasOwnProperty.call(
            this.schemaElementsByName,
            name,
        )
            ? this.schemaElementsByName[name]
            : undefined;
    }

    /**
     * The schema entry of the element `name` names, or, when it names none,
     * of the one it differs from only in case (`<MATH>` → `<math>`). For
     * context help only, which shows the docs of the tag a mistyped one was
     * meant to be; a check matches names exactly (`findSchemaElement`), and
     * the schema check reports `<MATH>` as no element, suggesting `<math>`.
     */
    findSchemaElementIgnoringCase(name: string): ElementSchema | undefined {
        return (
            this.findSchemaElement(name) ??
            this.findSchemaElement(
                this.elementNameDifferingOnlyInCase(name) ?? "",
            )
        );
    }

    /**
     * The element of the schema that `name` differs from only in case, to
     * suggest when it names none (`<MATH>` → `math`), as the core's
     * `nameDifferingOnlyInCase` does for `doenet-e0002`. `undefined` when
     * `name` is an element as written, or none or several match.
     */
    elementNameDifferingOnlyInCase(name: string): string | undefined {
        if (this.findSchemaElement(name)) {
            return undefined;
        }
        const lower = name.toLowerCase();
        return Object.prototype.hasOwnProperty.call(
            this.schemaLowerToUpper,
            lower,
        )
            ? (this.schemaLowerToUpper[lower] ?? undefined)
            : undefined;
    }

    /**
     * Case-insensitive lookup among aliased help-only schema entries. Aliased
     * entries are resolved via a parent's `childContextHelp` and are not
     * valid authored elements; this exists solely for documentation lookup.
     */
    findAliasedSchemaElement(name: string): AliasedElementSchema | undefined {
        return (
            this.schemaAliasedElementsByName[name] ??
            this.schemaAliasedElementsByLowerName.get(name.toLowerCase())
        );
    }

    /**
     * Resolve the schema entry that supplies *help/documentation* for a child
     * element placed inside `parentName`. When the parent declares a
     * `childContextHelp` alias for the child (e.g. `<row>` inside `<matrix>`
     * → `matrixRow`), return the aliased entry; otherwise return the child's
     * own entry. Single source of truth for both autocomplete documentation
     * and the context-help panel.
     */
    resolveEffectiveSchemaElement(
        ownEntry: ElementSchema | undefined,
        parentName: string | undefined,
    ): ElementSchema | AliasedElementSchema | undefined {
        if (!ownEntry) return undefined;
        if (!parentName) return ownEntry;
        const parentEntry = this.findSchemaElement(parentName);
        const aliasName = parentEntry?.childContextHelp?.[ownEntry.name];
        if (!aliasName) return ownEntry;
        return this.findAliasedSchemaElement(aliasName) ?? ownEntry;
    }

    /**
     * Look up a bare ref `$name` at `offset` and return the data both the
     * autocomplete dropdown and the context-help panel need: the referent
     * node, the 1-indexed source line where it's defined, and the alias-aware
     * schema entries for help text. Returns `null` when the name doesn't
     * resolve from `offset`.
     *
     * Uses the AST-only parent-chain walk in `getReferentAtOffset`, so it
     * finds elements with a `name` attribute but does not see repeat-introduced
     * names (`valueName`/`indexName`). For those, see
     * `resolveDerivedRepeatNameForHelp`.
     */
    resolveRefNameForHelp(offset: number, name: string): RefHelpInfo | null {
        const referent = this.sourceObj.getReferentAtOffset(offset, name);
        if (!referent) return null;
        return this._buildRefHelpInfo(referent);
    }

    /**
     * Look up a bare ref `$name` at `offset` that names a declaration in the
     * branches of a `<conditionalContent>` or a one-pick `<select>`,
     * resolved through the container (issue #2455). Such a name is
     * declared once per branch, so the AST-only `resolveRefNameForHelp`
     * misses it; the Rust resolver decides whether it resolves, and the
     * first branch's declaration (every branch's has the same tag) is
     * described. Returns `null` when no resolver is attached or the name is
     * not such a declaration.
     */
    async resolveBranchNameForHelp(
        offset: number,
        name: string,
    ): Promise<RefHelpInfo | null> {
        const adapter = this._rustResolverAdapter;
        if (
            !adapter ||
            typeof adapter.resolveBranchNameFromOffset !== "function"
        ) {
            return null;
        }
        const referent = await adapter.resolveBranchNameFromOffset(
            offset,
            name,
        );
        return referent ? this._buildRefHelpInfo(referent) : null;
    }

    /**
     * Look up a bare ref `$name` at `offset` against repeat-introduced
     * bindings only. Walks the parent chain from `offset` and, for each
     * ancestor `<repeat>` / `<repeatForSequence>`, checks whether its
     * `valueName` or `indexName` attribute literal equals `name`.
     *
     * Returns `null` when no enclosing repeat binds `name`. Companion to
     * `resolveRefNameForHelp` — the help layer tries the named-element
     * path first (richer schema metadata) and falls through here for
     * repeat-introduced names that the runtime resolver would see but the
     * DAST-by-name walk misses.
     *
     * Pure AST — no rust resolver involved. Available as soon as the
     * editor has parsed the document, so help for `$i` inside a repeat
     * works during the cold-start window too.
     */
    resolveDerivedRepeatNameForHelp(
        offset: number,
        name: string,
    ): DerivedRepeatNameInfo | null {
        let current: DastElement | undefined =
            this.sourceObj.elementAtOffset(offset) ?? undefined;
        while (current) {
            const match = this.resolveDerivedRepeatNameOnElement(current, name);
            if (match) return match;
            const parent = this.sourceObj.getParent(current);
            current =
                parent && parent.type === "element"
                    ? (parent as DastElement)
                    : undefined;
        }
        return null;
    }

    /**
     * Check whether `element` itself introduces `name` as a `valueName` or
     * `indexName` binding. Returns `null` for non-repeat elements or when
     * neither attribute matches.
     *
     * Companion to `resolveDerivedRepeatNameForHelp` for cases where the
     * caller already has the candidate element — e.g. the resolver-returned
     * container for `$r[1].v`, where the runtime resolver augments
     * `visibleDescendantNames` with the repeat's `valueName`/`indexName`
     * (see `rust-resolver-adapter._resolveRefMemberContainer`) but the
     * named-descendant tree-walk in `resolveRefMemberDescendantHelp` misses
     * them because they're not in the `name=` attribute tree.
     */
    resolveDerivedRepeatNameOnElement(
        element: DastElement,
        name: string,
    ): DerivedRepeatNameInfo | null {
        if (!isRepeatLikeElement(element)) {
            return null;
        }
        for (const role of ["valueName", "indexName"] as const) {
            const attr = element.attributes[role];
            if (
                attr &&
                attr.children.length === 1 &&
                attr.children[0].type === "text" &&
                attr.children[0].value === name
            ) {
                const startOffset = element.position?.start.offset;
                const line =
                    startOffset != null &&
                    startOffset < this.sourceObj.source.length
                        ? this.sourceObj.offsetToRowCol(startOffset).line
                        : undefined;
                return { owner: element, role, line };
            }
        }
        return null;
    }

    /**
     * For a `$container.member` cursor whose container is already resolved,
     * decide whether `memberName` matches a uniquely-addressable named
     * descendant of `container`, or a name every branch of a branch
     * container declares (in `container` itself, or below it for
     * `$sec.x`). Returns the help bundle when it does;
     * otherwise `null` so the caller can fall back to property lookup.
     *
     * Mirrors runtime ref-resolution precedence (`getMacroReferentAtOffset`):
     * a same-named descendant shadows a property on the container.
     */
    resolveRefMemberDescendantHelp(
        container: DastElement,
        memberName: string,
    ): RefHelpInfo | null {
        const descendant = this.sourceObj.getNamedDescendant(
            container,
            memberName,
        );
        if (descendant) return this._buildRefHelpInfo(descendant);

        // Branch fallback: for a `<conditionalContent>` or a `<select>`
        // whose branches (`<case>` / `<else>` / `<option>`) each declare a
        // descendant with the same `name`, `getNamedDescendant` returns
        // `null` because the name is not unique. The resolver put the name
        // in `visibleDescendantNames` (gating this call) only when every
        // branch declares it with one tag (`sharedBranchNames`), so the first
        // branch's declaration describes them all. A `<select>` is read as
        // after an index into its picks (`$s[2].x`), which is the only way
        // a select that picks several exposes the names of its options.
        const declarations = branchDeclarations(container, [memberName], true);
        const compositeMatch = Array.isArray(declarations)
            ? declarations[0]
            : null;
        if (compositeMatch) return this._buildRefHelpInfo(compositeMatch);
        // A name declared in the branches of a branch container below
        // `container` (`$sec.x`), which the resolver lists when every
        // branch declares it with one tag.
        const belowMatch = branchDeclarationBelow(container, memberName);
        if (belowMatch) return this._buildRefHelpInfo(belowMatch);
        return null;
    }

    /**
     * Build the schema/line bundle the help panel needs from an
     * already-resolved referent node. Shared between the bare-ref path
     * (`resolveRefNameForHelp`) and the member-ref path that resolves a
     * named descendant of a container.
     */
    _buildRefHelpInfo(referent: DastElement): RefHelpInfo {
        // Recompute the line from the byte offset against the live source so
        // the displayed number always matches CodeMirror's (1-indexed) gutter.
        // Trusting `position.start.line` directly would surface stale or
        // synthetic line numbers (e.g. sugar transformations stamp placeholder
        // `{line:1, column:1}` positions on synthetic nodes — see
        // `parser/src/lezer-to-dast/gobble-function-arguments.ts`).
        const startOffset = referent.position?.start.offset;
        const line =
            startOffset != null && startOffset < this.sourceObj.source.length
                ? this.sourceObj.offsetToRowCol(startOffset).line
                : undefined;
        const normalized = this.normalizeElementName(referent.name);
        const ownEntry = this.schemaElementsByName[normalized];
        const effectiveEntry = this.resolveEffectiveSchemaElement(
            ownEntry,
            this.sourceObj.getParentElementName(referent),
        );
        return { referent, line, ownEntry, effectiveEntry };
    }

    /**
     * Gets the attribute where offset is between its start and end position, if one exists.
     */
    _getAttributeContainsOffset(
        node: DastElement,
        offset: number,
    ): DastAttribute | null {
        return findAttributeContainingOffset(
            Object.values(node.attributes),
            offset,
        );
    }

    /**
     * Set the DoenetML source string. All future queries will be run on this source.
     */
    setSource(source: string) {
        this.sourceObj.setSource(source + " ");
        return this;
    }

    get source() {
        return this.sourceObj.source;
    }

    /**
     * `name` if it is an element of the schema, as written, and
     * `"UNKNOWN_NAME"` otherwise. Tag names are matched exactly (NAMES-1.1,
     * NAMES-1.1): `<MATH>` is not `<math>`. A typed list tag (`<mathList>`,
     * …), which the parser rewrites to a `<list>`, is a `"list"`.
     */
    normalizeElementName(name: string): string | "UNKNOWN_NAME" {
        if (isTypedListTag(name)) {
            return "list";
        }
        return this.findSchemaElement(name) ? name : "UNKNOWN_NAME";
    }

    /**
     * `name` if some element of the schema has an attribute of that name, as
     * written, and `"UNKNOWN_NAME"` otherwise. Attribute names are matched
     * exactly (NAMES-1.1); one written in another case is found, for now,
     * by the schema check's `doenet-w0197` path.
     */
    normalizeAttributeName(name: string): string | "UNKNOWN_NAME" {
        return this.schemaAttributeNames.has(name) ? name : "UNKNOWN_NAME";
    }

    /**
     * Gets whether the child is allowed inside the parent. This function
     * normalizes the name of the parent and child before checking. When
     * `grandparentName` is provided and declares a `childContextHelp` alias
     * for `parentName` (e.g. `<row>` inside `<matrix>` → `matrixRow`), the
     * check runs against the alias target's children — so `<math>` inside
     * `<row>` inside `<matrix>` is allowed (#1174).
     */
    isAllowedChild(
        parentName: string,
        childName: string,
        grandparentName?: string,
    ): boolean {
        const normalizedParent = this.normalizeElementName(parentName);
        const normalizedChild = this.normalizeElementName(childName);
        if (
            normalizedParent === "UNKNOWN_NAME" ||
            normalizedChild === "UNKNOWN_NAME"
        ) {
            return false;
        }
        if (grandparentName) {
            // Alias-aware path: when the grandparent redirects this
            // parent's child schema (e.g. `<matrix>` → `matrixRow`), use
            // the alias target's children rather than the canonical
            // parent's. Fall through to the canonical map when no alias
            // applies so the hot path stays a single Set lookup.
            const effective = this._resolveEffectiveByName(
                normalizedParent,
                grandparentName,
            );
            if (
                effective &&
                effective.name !== normalizedParent &&
                effective.children
            ) {
                return effective.children.includes(normalizedChild);
            }
        }
        return (
            this.parentChildMap.get(normalizedParent)?.has(normalizedChild) ||
            false
        );
    }

    /**
     * Checks whether the given attribute is allowed on the given element.
     * This function normalizes the name of the element and attribute before
     * checking. When `parentName` is provided and declares a
     * `childContextHelp` alias for `elementName` (e.g. `<row>` inside
     * `<matrix>` → `matrixRow`), the check runs against the alias target's
     * attribute set — so `unordered` on `<row>` inside `<matrix>` is allowed
     * even though it isn't an attribute of the tabular `<row>` (#1174).
     *
     * When `perInstanceAllowlist` is provided (currently only for
     * `<module copy="$x" .../>` sites whose target's `<moduleAttributes>`
     * declared `attributeName`), the check returns true if the attribute
     * name, as written, is in the allowlist OR the canonical/alias check
     * passes — union semantics, since canonical attributes like `hide` /
     * `name` remain valid regardless of what the target declared (#1154).
     */
    isAllowedAttribute(
        elementName: string,
        attributeName: string,
        parentName?: string,
        perInstanceAllowlist?: ReadonlyMap<string, DeclaredModuleAttribute>,
    ): boolean {
        // Check the per-instance allowlist against the raw (author-typed)
        // attribute name BEFORE normalizing — an author-declared name need
        // not exist anywhere else in the schema (e.g. `balloonShape`), in
        // which case `normalizeAttributeName` would yield `UNKNOWN_NAME`
        // and the early-return below would block it.  The allowlist is
        // keyed by the declared names, matched exactly as the core does
        // (`moduleAttributesWritten`).
        if (perInstanceAllowlist && perInstanceAllowlist.has(attributeName)) {
            return true;
        }
        const normalizedElement = this.normalizeElementName(elementName);
        const normalizedAttribute = this.normalizeAttributeName(attributeName);
        if (
            normalizedElement === "UNKNOWN_NAME" ||
            normalizedAttribute === "UNKNOWN_NAME"
        ) {
            return false;
        }
        if (parentName) {
            const effective = this._resolveEffectiveByName(
                normalizedElement,
                parentName,
            );
            if (effective && effective.name !== normalizedElement) {
                return effective.attributes.some(
                    (a) => a.name === normalizedAttribute,
                );
            }
        }
        return (
            this.nodeAttributeMap
                .get(normalizedElement)
                ?.has(normalizedAttribute) || false
        );
    }

    /**
     * Gets the schema for a given attribute of a given element. This function
     * normalizes the name of the element and attribute before checking.
     * When `parentName` is provided and declares a `childContextHelp` alias,
     * the attribute's enumerated-values metadata comes from the alias target
     * — closing the autocomplete-vs-help divergence noted in #1092 for the
     * value enumeration the same way #1174 closes it for the attribute set.
     */
    getAttributeAllowedValues(
        elementName: string,
        attributeName: string,
        parentName?: string,
    ) {
        const normalizedElement = this.normalizeElementName(elementName);
        const normalizedAttribute = this.normalizeAttributeName(attributeName);
        if (
            normalizedElement === "UNKNOWN_NAME" ||
            normalizedAttribute === "UNKNOWN_NAME"
        ) {
            return null;
        }
        if (parentName) {
            const effective = this._resolveEffectiveByName(
                normalizedElement,
                parentName,
            );
            if (effective && effective.name !== normalizedElement) {
                const aliasAttr = effective.attributes.find(
                    (a) => a.name === normalizedAttribute,
                );
                if (aliasAttr) {
                    return aliasAttr.values
                        ? {
                              correctCase: new Set(aliasAttr.values),
                              lowerCase: new Set(
                                  aliasAttr.values.map((v) => v.toLowerCase()),
                              ),
                              isList: Boolean(aliasAttr.isList),
                          }
                        : null;
                }
                // The alias entry exists but doesn't declare this
                // attribute — the canonical lookup is meaningless here
                // (we're shadowing the canonical entry by alias).
                return null;
            }
        }
        return (
            this.nodeAttributeMap
                .get(normalizedElement)
                ?.get(normalizedAttribute) || null
        );
    }

    /**
     * Initialize snippets map after schema is set.
     * Processes all snippets and indexes them by their normalized element name for quick lookup.
     */
    _initializeSnippets() {
        this.snippetsByNormalizedElement.clear();
        this.snippetsByKey.clear();

        Object.entries(COMPLETION_SNIPPETS).forEach(([key, snippet]) => {
            const rawSnippet = snippet.snippet ?? "";
            const trimmedSnippet = rawSnippet.trimStart();
            const trimmedCharacters = rawSnippet.length - trimmedSnippet.length;
            const normalizedElement = this.normalizeElementName(
                snippet.element,
            );
            if (normalizedElement === "UNKNOWN_NAME") {
                // Skip snippets whose element isn't in the active schema.
                // Tests intentionally supply reduced schemas, so unknown
                // here is normal — not a misconfiguration.
                return;
            }

            const processed: ProcessedSnippet = {
                key,
                element: snippet.element,
                normalizedElement,
                snippet: trimmedSnippet,
                description: snippet.description,
                cursor: snippet.cursor
                    ? adjustCursorForTrimStart(
                          snippet.cursor,
                          trimmedCharacters,
                      )
                    : undefined,
            };

            if (!this.snippetsByNormalizedElement.has(normalizedElement)) {
                this.snippetsByNormalizedElement.set(normalizedElement, []);
            }
            this.snippetsByNormalizedElement
                .get(normalizedElement)!
                .push(processed);
            this.snippetsByKey.set(key, processed);
        });
    }

    /**
     * Look up a processed snippet by its key (matches the completion `label`).
     * Returns `undefined` when the key isn't registered — for example when the
     * active schema doesn't include the snippet's root element.
     */
    findSnippet(key: string): ProcessedSnippet | undefined {
        return this.snippetsByKey.get(key);
    }

    /**
     * Get snippets allowed for a given set of allowed element names.
     * Filters snippets by:
     * 1. Whether their element is in the allowed elements set
     * 2. Whether their key contains the typed text
     *
     * @param allowedElements - Set of allowed element names
     * @param typedPrefix - The text typed after `<` (used for substring filtering)
     * @returns Array of ProcessedSnippets that match the criteria
     */
    _getSnippetsForElements(
        allowedElements: Set<string>,
        typedPrefix: string = "",
    ): ProcessedSnippet[] {
        const results: ProcessedSnippet[] = [];

        // Iterate through allowed elements and collect their snippets
        for (const elementName of allowedElements) {
            const snippets =
                this.snippetsByNormalizedElement.get(elementName) || [];
            results.push(...snippets);
        }

        // Filter by typed text on snippet key (substring, so the snippet
        // surfaces when its key contains the typed text — matching element
        // name matching).
        if (typedPrefix) {
            const prefixLower = typedPrefix.toLowerCase();
            return results.filter((s) =>
                s.key.toLowerCase().includes(prefixLower),
            );
        }
        return results;
    }
}

// Export resolver adapter for external use
export { RustResolverAdapter } from "./rust-resolver-adapter";
export type {
    ResolverCore,
    RustResolverAdapterOptions,
} from "./rust-resolver-adapter";
export { apiResolverCore } from "./api-resolver-core";
export type {
    ApiAnalyzer,
    ApiDiagnostic,
    ApiDocumentAnalysis,
} from "./api-resolver-core";
