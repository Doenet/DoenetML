/**
 * Per-instance attribute-name lookup for `<module copy="$x" .../>` (or
 * `extend=`) sites.  Issue #1154 (out-of-scope extension).
 *
 * The runtime accepts arbitrary author-defined attributes on a `<module>`
 * because `Module extends Group` and `Module.acceptAnyAttribute = true`, and
 * the names that count as "valid" are whatever the referenced module's
 * `<moduleAttributes>` block declares.  The LSP needs to mirror that:
 * `<module copy="$drawBalloon" center="(-5,0)" color="1" />` should NOT
 * warn on `center` / `color` when the resolved `<module name="drawBalloon">`
 * has `<moduleAttributes><point name="center"/><number name="color"/></moduleAttributes>`.
 *
 * This module hosts:
 *   - `RESERVED_MODULE_ATTRIBUTE_NAMES`: the names a runtime `<moduleAttributes>`
 *     block silently ignores (because they collide with `<module>`'s own
 *     attributes per `ModuleAttributes.js:111-114`).  The set is pinned against
 *     the canonical schema by a unit test so drift between the runtime's
 *     dynamic list and our snapshot is caught loudly.
 *   - `getModuleDeclaredAttributes(moduleDefn)`: walks the definition's
 *     children for `<moduleAttributes>` and extracts each declared attribute
 *     name along with the child element's component type (e.g. `"point"` for
 *     `<point name="center">`).
 *   - `mergeDeclaredIntoSchemaAttributes(...)`: synthesizes `SchemaAttribute`
 *     entries for the completion path, threading the component type through
 *     the description so the dropdown and help panel show e.g.
 *     "Author-declared module attribute (`<point>`)".
 *
 * The resolver-dependent helpers that bridge a `<module copy="$x" ...>` site
 * to its definition's DAST node live alongside in a later step (using the
 * `_rustIndexToDastElement` map the rust-resolver-adapter already maintains).
 */

import { toXml } from "@doenet/parser";
import type { DastElement, DastNodes, DastRoot } from "@doenet/parser";
import type { SchemaAttribute } from "./index";
import type { RustResolverAdapter } from "./rust-resolver-adapter";
import { findAttributeKey } from "./dast-attribute-utils";

/**
 * Names the runtime silently rejects inside `<moduleAttributes>` because they
 * collide with attributes the `<module>` component itself already declares.
 * Mirrors `ModuleAttributes.js:111-114`:
 *
 *   const existingModuleAttrNames = Object.keys(
 *       module.constructor.createAttributesObject(),
 *   ).map((x) => x.toLowerCase());
 *   existingModuleAttrNames.push("name");
 *
 * `Module` extends `Group` and removes `styleNumber`, so the canonical set is
 * Group's attributes minus `styleNumber`, plus `name`.  This snapshot is
 * pinned in `module-attributes.test.ts` to the schema's `<module>` attribute
 * list plus `RESERVED_MODULE_ATTRIBUTE_NAMES_NOT_IN_SCHEMA` (the schema
 * generator runs `createAttributesObject()` against the real class, so any
 * future addition there will fail that pin-test).
 *
 * Stored lowercased and compared without case, as the core still compares
 * them (`existingModuleAttrNames.includes(childName.toLowerCase())` in
 * `ModuleAttributes.js`): a declared name that differs from one of the
 * `<module>`'s own only in case is not used as a module attribute either.
 * Attributes starting with `_` (such as
 * `_createComponentOfType`) are left out: a `<moduleAttributes>` child's name
 * must start with a letter, so none can collide with them.
 */
export const RESERVED_MODULE_ATTRIBUTE_NAMES_NOT_IN_SCHEMA: ReadonlySet<string> =
    new Set([
        // `<module>` attributes marked `excludeFromSchema`, which the schema
        // therefore leaves out but the runtime reserves all the same
        "ispotentialresponse",
        "permid",
        // No longer an attribute of any component, but the parser drops it
        // from every element with a deprecation warning (#2336), so a
        // `<module>` could never be given one of this name. When that
        // deprecation (`applyModifyIndirectlyRemoval` in
        // `parser/src/dast-normalize/deprecations.ts`) is removed, remove
        // this entry too, along with `modifyIndirectly` in the
        // "skips reserved names" test in `module-attributes.test.ts`.
        "modifyindirectly",
    ]);

export const RESERVED_MODULE_ATTRIBUTE_NAMES: ReadonlySet<string> = new Set([
    "name",
    "hide",
    "disabled",
    "fixed",
    "fixlocation",
    "isresponse",
    "extend",
    "copy",
    "copywithstate",
    "rendered",
    "aslist",
    ...RESERVED_MODULE_ATTRIBUTE_NAMES_NOT_IN_SCHEMA,
]);

/**
 * Read the `name` attribute's text value off a DAST element, or `undefined`
 * when absent / non-textual.  Mirrors how `<moduleAttributes>` consumes its
 * children at runtime: `child.attributes.name?.primitive?.value` at
 * `ModuleAttributes.js:123` — only primitive (text) name values count, so
 * a name attribute like `<text name="$dyn">…</text>` is treated as nameless.
 *
 * Kept module-local rather than added to `dast-attribute-utils.ts` because
 * the runtime-equivalent contract here ("primitive text only") is narrower
 * than the general-purpose attribute-value reader.
 */
function readPrimitiveNameAttribute(el: DastElement): string | undefined {
    const key = findAttributeKey(el, "name");
    if (key === undefined) return undefined;
    const children = el.attributes[key]?.children;
    if (!children || children.length !== 1) return undefined;
    const only = children[0];
    if (only.type !== "text") return undefined;
    const trimmed = only.value.trim();
    return trimmed.length > 0 ? trimmed : undefined;
}

/**
 * Metadata captured for one author-declared attribute on a `<module>`.
 *
 * `componentType` is the tag name, as written, of the child element that
 * carried the `name=` attribute inside `<moduleAttributes>` — e.g. `"point"`
 * for `<point name="center">`.  Surfaced verbatim in the completion and
 * help-panel descriptions so authors see what type of value the original
 * module declared (#1189).
 *
 * `defaultValueText` is the serialized inner content of the declaring
 * element, used as the runtime default when the instance omits the
 * attribute — e.g. `"(3,4)"` for `<point name="P">(3,4)</point>`.
 * `undefined` when the declaring element is empty (`<point name="P"/>`)
 * or has only whitespace text.  Surfaced as the synthesized SchemaAttribute's
 * `defaultValue` so the help panel's existing "Default:" row picks it up
 * (#1189 base-default extension).  Chain overrides like `<module copy="$m"
 * P="(5,6)" />` (where a downstream copier overrides the declared default
 * and copiers of THAT site should see `(5,6)`) are out of scope here —
 * tracked separately.
 */
export type DeclaredModuleAttribute = {
    componentType: string;
    defaultValueText?: string;
};

/**
 * Serialize a declaring child element's inner content as the textual
 * default for the synthesized attribute.  Returns `undefined` when the
 * element is empty or has only whitespace text — those cases would render
 * as a blank "Default:" row in the help panel, which is noise.
 *
 * Uses the same `toXml` serializer the validation layer uses elsewhere so
 * complex inner content (nested elements, macros) round-trips through the
 * same shape the author would have to type.
 */
function readDeclaredDefaultValueText(el: DastElement): string | undefined {
    if (el.children.length === 0) return undefined;
    const serialized = toXml(el.children);
    const trimmed = serialized.trim();
    return trimmed.length > 0 ? trimmed : undefined;
}

/**
 * Map from attribute name, as declared, to declared-attribute metadata for a
 * `<module>` definition's `<moduleAttributes>` child. Names are matched
 * exactly (NAMES-1.1, D51), as the core matches them (`moduleAttributesWritten`
 * in `utils/moduleAttributeNames.ts`); one written on the instance in
 * another case is the schema check's `doenet-w0197`.
 *
 * Behavior:
 *   - Returns an empty map when `moduleDefn` is not a `<module>` element
 *     (tag matched exactly: `<Module>` is no component).
 *   - Returns an empty map when `<moduleAttributes>` is absent, or present
 *     but contains no qualifying children.
 *   - For each direct child element of `<moduleAttributes>` that has a
 *     primitive `name` attribute, records the name as declared, and the
 *     child's tag name as `componentType`.
 *   - Skips children whose name collides with `RESERVED_MODULE_ATTRIBUTE_NAMES`
 *     — the runtime ignores those (silent warning), so synthesizing a
 *     "declared" entry for `hide` / `name` / `copy` would mislead the
 *     completion dropdown.
 *
 * Only DIRECT children of `<moduleAttributes>` are considered, matching the
 * runtime's `for (const child of children)` walk at `ModuleAttributes.js:122`.
 */
export function getModuleDeclaredAttributes(
    moduleDefn: DastElement,
): Map<string, DeclaredModuleAttribute> {
    if (moduleDefn.name !== "module") return new Map();

    const attrsBlock = moduleDefn.children.find(
        (c): c is DastElement =>
            c.type === "element" && c.name === "moduleAttributes",
    );
    if (!attrsBlock) return new Map();

    const declared = new Map<string, DeclaredModuleAttribute>();
    for (const child of attrsBlock.children) {
        if (child.type !== "element") continue;
        const name = readPrimitiveNameAttribute(child);
        if (name === undefined) continue;
        if (RESERVED_MODULE_ATTRIBUTE_NAMES.has(name.toLowerCase())) continue;
        // LSP-side tie-breaker: when `<moduleAttributes>` declares the
        // same name twice (e.g. `<point name="dup"/><number name="dup"/>`),
        // the synthesized SchemaAttribute can only carry one component
        // type and one default-value text, so we pick source-order first.
        // This is NOT runtime parity — `ModuleAttributes.js` walks every
        // direct child and processes each duplicate independently; we
        // pick first because the help/completion surfaces need a single
        // metadata payload per name.  An author-authored duplicate is
        // already its own diagnostic at runtime (warns on the second).
        if (declared.has(name)) continue;
        const meta: DeclaredModuleAttribute = {
            componentType: child.name,
        };
        const defaultText = readDeclaredDefaultValueText(child);
        if (defaultText !== undefined) meta.defaultValueText = defaultText;
        declared.set(name, meta);
    }
    return declared;
}

/**
 * Build a merged `SchemaAttribute[]` from the canonical `<module>` schema
 * list plus synthesized entries for each `declared` name not already present.  Used by the completion path so author-declared names
 * appear in the attribute-name dropdown alongside canonical ones.
 *
 * Synthesized entries carry:
 *   - `name`: the declared name, as declared, which is how the core matches
 *     it (`moduleAttributesWritten`).
 *   - `description`: the declared child's component type wrapped in backticks
 *     so the markdown-rendered help panel and autocomplete dropdown surface
 *     it as inline code — e.g. "Author-declared module attribute
 *     (\`<point>\`)" for `<point name="center">` (#1189).
 *
 * No `values` or `autocompleteValues` (names-only scope, per plan).
 */
export function mergeDeclaredIntoSchemaAttributes(
    canonical: SchemaAttribute[],
    declared: ReadonlyMap<string, DeclaredModuleAttribute>,
): SchemaAttribute[] {
    if (declared.size === 0) return canonical;

    const canonicalNames = new Set(canonical.map((a) => a.name));
    const merged = canonical.slice();
    for (const [name, meta] of declared) {
        if (canonicalNames.has(name)) continue;
        const synthesized: SchemaAttribute = {
            name,
            description: describeDeclaredModuleAttribute(meta),
        };
        // Surface the declared default's serialized inner content as the
        // synthesized attribute's `defaultValue` so the help panel's
        // existing "Default:" row picks it up — same path canonical
        // schema attributes use, no renderer changes needed (#1189).
        if (meta.defaultValueText !== undefined) {
            synthesized.defaultValue = meta.defaultValueText;
        }
        merged.push(synthesized);
    }
    return merged;
}

/**
 * Build the description string for a synthesized author-declared module
 * attribute.  Exported so other surfaces (e.g. the schema-violations layer's
 * follow-up diagnostics, or future help-panel enrichments) can render the
 * same text without re-deriving it from the child element.  The component
 * type is wrapped in backticks so LSP markdown rendering surfaces it as
 * inline code (matches how canonical schema descriptions reference element
 * names — `asMarkdown` in get-completion-items.ts already declares the text
 * as markdown).
 */
export function describeDeclaredModuleAttribute(
    meta: DeclaredModuleAttribute,
): string {
    return `Author-declared module attribute (\`<${meta.componentType}>\`)`;
}

/**
 * Read a bare-name reference path (e.g. `$drawBalloon` or `$s.m`) from an
 * attribute's children, returning the segment names as an array (one
 * element for `$drawBalloon`, two for `$s.m`, …).  Returns `undefined` when
 * the attribute is anything more complex than a bare-name macro path:
 * multiple children, text, any segment carrying a bracket index (`$arr[0]`),
 * or a missing segment name.
 *
 * The runtime resolver handles arbitrarily complex reference values, but the
 * per-instance attribute augmentation only fires for bare-name paths —
 * bracket-bearing segments are conservatively skipped per the plan's
 * scope-lock, so the LSP never silently augments a site whose runtime
 * resolution we can't follow exactly (the takesIndex semantics under a
 * sectioning parent are subtle enough that bracket support is its own
 * follow-up rather than a freebie of multi-segment lookup).
 */
export function readBareReferencePath(
    moduleElement: DastElement,
    attributeName: string,
): string[] | undefined {
    const key = findAttributeKey(moduleElement, attributeName);
    if (key === undefined) return undefined;
    const children = moduleElement.attributes[key]?.children;
    if (!children || children.length !== 1) return undefined;
    const only = children[0];
    // Only bare-name macros (`$x`, `$s.m`).  Function-macro values
    // (`copy="$$f(x)"`) and plain-text values are intentional fallthroughs:
    // the caller treats `undefined` as "no augmentation applies".
    if (only.type !== "macro") return undefined;
    if (only.path.length === 0) return undefined;
    const names: string[] = [];
    for (const part of only.path) {
        if (part.index.length !== 0) return undefined;
        if (!part.name) return undefined;
        names.push(part.name);
    }
    return names;
}

/**
 * Resolve a `<module copy="$x" .../>` (or `copyWithState=`, `extend=`) instance to the
 * `<module name="x">` declaration's DAST node via the rust resolver bridge.
 *
 * Multi-segment paths (`copy="$s.m"`) are supported: the resolver walks
 * the path the same way the runtime does, including descending into named
 * descendants of a `<section>`/`<group>`/etc. parent.
 *
 * Returns `null` when:
 *   - `moduleElement` is not a `<module>` element,
 *   - none of `copy=`, `copyWithState=` and `extend=` is present,
 *   - the attribute value is not a bare-name path (any segment with a
 *     bracket index, text content, or empty path returns undefined),
 *   - the resolver returns nothing or partially resolves the path,
 *   - the resolved target is not a `<module>` element,
 *   - the resolved target IS `moduleElement` itself (self-copy guard).
 *
 * `copy=` is consulted first, then `copyWithState=`, and `extend=` only when
 * both are absent / non-bare.  All have equivalent effect on
 * `<moduleAttributes>` consumption at runtime, so reading any is
 * sufficient — the precedence here matches what the runtime would resolve
 * given more than one.
 *
 * Intentionally non-recursive: this function follows exactly one
 * `copy`/`extend` edge.  Cycles (`a` copies `b` copies `a`) are out of
 * scope; the runtime collapses chains through a different mechanism the
 * LSP doesn't reproduce.
 */
export async function resolveCopyExtendReference(
    moduleElement: DastElement,
    adapter: RustResolverAdapter,
): Promise<DastElement | null> {
    if (moduleElement.name !== "module") return null;

    const referencePath =
        readBareReferencePath(moduleElement, "copy") ??
        readBareReferencePath(moduleElement, "copyWithState") ??
        readBareReferencePath(moduleElement, "extend");
    if (!referencePath) return null;

    const target = await adapter.resolveBarePathAtOrigin(
        moduleElement,
        referencePath,
    );
    if (!target) return null;
    if (target === moduleElement) return null;
    if (target.name !== "module") return null;

    return target;
}

/**
 * For a `<module copy="$x" .../>` instance, return a map from
 * each attribute name declared by `$x`'s `<moduleAttributes>` block to its
 * declared metadata (currently just the child element's component type).
 *
 * Returns `null` (NOT an empty map) when no augmentation applies — the
 * caller distinguishes "fall back to canonical" from "augmentation
 * succeeded but the declared set was empty", and only the former is
 * meaningful here (an empty declared set means the target had no
 * additional attributes, so the canonical list is already complete and
 * augmentation would be a no-op).
 *
 * Per scope-lock: no wildcard fallback.  When this returns `null`, the
 * canonical `<module>` attribute list applies as-is and any unknown
 * attribute remains a (correct) warning.
 */
export async function getEffectiveModuleAttributes(
    moduleInstance: DastElement,
    adapter: RustResolverAdapter,
): Promise<Map<string, DeclaredModuleAttribute> | null> {
    const target = await resolveCopyExtendReference(moduleInstance, adapter);
    if (!target) return null;
    const declared = getModuleDeclaredAttributes(target);
    if (declared.size === 0) return null;
    return declared;
}

/**
 * Walk a DAST tree and return every `<module>` element that authored a
 * `copy=`, `copyWithState=` or `extend=` attribute (the element name matched
 * exactly; the attribute key without case — `findAttributeKey` — as the
 * parser, for one release, still applies `Copy` as `copy`, with
 * `doenet-w0197`).  Used
 * by the precompute pass on `AutoCompleter` so we only fire per-instance
 * resolution for sites that could be augmented, not every `<module>` in
 * the document.
 *
 * Definition sites (`<module name="m">...</module>` without a copy/extend
 * reference) are intentionally skipped: there's no target to resolve, and
 * the `<moduleAttributes>` block inside them is consumed by other
 * validation paths (it lives as a child, not a reference target).
 */
export function collectModuleInstancesWithCopyOrExtend(
    root: DastRoot | DastElement,
): DastElement[] {
    const out: DastElement[] = [];
    const walk = (node: DastNodes) => {
        if (node.type !== "element") return;
        if (
            node.name === "module" &&
            (findAttributeKey(node, "copy") !== undefined ||
                findAttributeKey(node, "copyWithState") !== undefined ||
                findAttributeKey(node, "extend") !== undefined)
        ) {
            out.push(node);
        }
        for (const child of node.children) {
            walk(child as DastNodes);
        }
    };
    for (const child of root.children) {
        walk(child as DastNodes);
    }
    return out;
}
