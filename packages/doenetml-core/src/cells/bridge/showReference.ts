/**
 * `showReference` on the cells core (`HeadlessCore`, `@doenet/utils`; the
 * core API's `showReference`, ADR 0120): what a reference shows and is, as
 * if written as the last child of a component, apart from the document.
 *
 * The cells core resolves a reference when it compiles, so the references
 * are declared when a document is loaded (`HeadlessCoreOptions.references`)
 * and compiled with it as reference sites: each planned where its path
 * puts it, built in each instance of that place (each iteration of a
 * repeat), and listed among no component's children, so what the document
 * shows, saves and reports is as it would be without them (the core's
 * `Dast::append_sites`). Asking reads a site as built, live: its tree
 * on a scratch bridge, so no element id of the document's is used or made,
 * its values as `readProperties` reads them, and the diagnostics it causes.
 */
import type { Core, Tree } from "@doenet/cells-core/pkg/cells_wasm.js";
import { parseView } from "./viewJson";
import type {
    DiagnosticRecord,
    Position,
    ReferenceShown,
    ReferenceSite,
    ReferenceValue,
} from "@doenet/cells-core/pkg/cells_wasm.js";
import { CellsBridge } from "./bridge";
import { cellsDiagnosticRecord, type CellsDiagnostic } from "./diagnostics";
import { propertiesOf, readProperty } from "./properties";
import { NONE } from "./table";

/** The macro node a reference is written as, or why it is not one
 * reference with literal indices. */
/** DoenetML text as a DAST (`lezerToDast`): given by the caller, so a
 * consumer that declares no reference (the cells worker) carries no
 * parser. */
export type ParseText = (text: string) => unknown;

export function referenceMacro(ref: string, parse: ParseText): any {
    const root = parse(ref) as any;
    const nodes = (root.children ?? []).filter(
        (n: any) => !(n.type === "text" && n.value.trim() === ""),
    );
    const [node] = nodes;
    if (nodes.length !== 1 || node.type !== "macro") {
        throw Error(`"${ref}" is not one reference.`);
    }
    for (const part of node.path ?? []) {
        for (const index of part.index ?? []) {
            const literal =
                index.value?.length === 1 &&
                index.value[0].type === "text" &&
                /^\s*\d+\s*$/.test(index.value[0].value);
            if (!literal) {
                throw Error(
                    `"${ref}" is not a reference with literal indices.`,
                );
            }
        }
    }
    return node;
}

/** The written form of a site's place: the path, without its `$`. */
function placeOf(at: string | undefined): string | undefined {
    if (at === undefined) return undefined;
    return at.startsWith("$") ? at.slice(1) : at;
}

/** A site's key: its reference and its place, as written. */
function siteKey(ref: string, at: string | undefined) {
    return `${ref}\u0000${placeOf(at) ?? ""}`;
}

/** The sites declared at load, as the core takes them and as asking finds
 * them. */
export type ReferenceSites = {
    /** For the core's load: each site's reference and place as macro
     * nodes. */
    sites: [unknown, unknown | null][];
    /** Each site's index in `sites`, and its reference's macro, by key. */
    byKey: Map<string, { index: number; macro: any }>;
};

/** The sites `references` declare. A reference that is not one with
 * literal indices is left out: asking about it rejects, saying why. */
export function referenceSites(
    references: ReferenceSite[] | undefined,
    parse: ParseText,
): ReferenceSites {
    const sites: [unknown, unknown | null][] = [];
    const byKey = new Map<string, { index: number; macro: any }>();
    for (const { ref, at } of references ?? []) {
        const key = siteKey(ref, at);
        if (byKey.has(key)) continue;
        let macro: any;
        let place: any = null;
        try {
            macro = referenceMacro(ref, parse);
            const p = placeOf(at);
            if (p !== undefined) place = referenceMacro(`$${p}`, parse);
        } catch {
            continue;
        }
        byKey.set(key, { index: sites.length, macro });
        sites.push([macro, place]);
    }
    return { sites, byKey };
}

/** What a reference site shows: the core API's `ReferenceShown`, with
 * its diagnostics as `@doenet/utils` records, and which of the document's
 * diagnostics each of its error boxes shows, by the box's id, for the
 * document to position them (`_positionErrors`). */
export type SiteShown = ReferenceShown & {
    errorDiagnostics: Record<number, number>;
};

/**
 * What declared reference `ref` shows and is at `at`, in the document
 * `bridge` holds: `resolve` finds the component a path names, from the
 * root. Rejects as `HeadlessCore.showReference` does: a reference that is
 * not one with literal indices, an `at` that does not name one component,
 * and a reference and place not declared at load.
 */
export function showReference(
    bridge: CellsBridge,
    declared: ReferenceSites,
    ref: string,
    at: string | undefined,
    resolve: (path: string) => number | undefined,
    parse: ParseText,
): SiteShown {
    // The reference is checked first: a malformed one is never declared.
    referenceMacro(ref, parse);
    const place = placeOf(at);
    let atComponent = bridge.table.root();
    if (place !== undefined) {
        const c = resolve(place);
        if (c === undefined) {
            throw Error(`"${at}" does not name one component.`);
        }
        atComponent = c;
    }
    const site = declared.byKey.get(siteKey(ref, at));
    if (!site) {
        throw Error(
            `The cells core shows only the references declared when it is made (HeadlessCoreOptions.references): "${ref}"${at ? ` at "${at}"` : ""} was not.`,
        );
    }
    const { core, table } = bridge;
    table.sync();
    const c = core.site_component(site.index, atComponent);
    const diagnostics = (
        JSON.parse(core.site_diagnostics_json(site.index)) as CellsDiagnostic[]
    ).map((d) => ({
        ...cellsDiagnosticRecord(d, [], undefined),
        ...(site.macro.position
            ? { position: site.macro.position as Position }
            : {}),
        inReference: true,
    }));
    if (c === NONE || c === 0xffffffff) {
        // Nothing drawn: a tree with no elements, whose root names none.
        return {
            tree: { root: 0, elements: {} },
            errorDiagnostics: {},
            value: [],
            diagnostics,
        };
    }
    return {
        ...describe(bridge, c, atComponent),
        value: valuesOf(core, table, c),
        diagnostics,
    };
}

/** The tree of component `c` alone, drawn where it stands in `at`, as the
 * core's view describes a reference site: its ids are its own, so the
 * document's are not changed. */
function describe(
    bridge: CellsBridge,
    c: number,
    at: number,
): { tree: Tree; errorDiagnostics: Record<number, number> } {
    return parseView(
        bridge.core.view_site_json(
            c,
            inGraph(bridge, at),
            JSON.stringify(bridge.display),
            JSON.stringify(bridge.words),
            bridge.nestedViewWords,
        ),
    ) as { tree: Tree; errorDiagnostics: Record<number, number> };
}

/** Whether component `at`, or one it is in, is a graph: what is drawn in
 * it is drawn as a graph draws it. */
function inGraph(bridge: CellsBridge, at: number): boolean {
    const { table } = bridge;
    let c: number | null = at;
    while (c !== null && c !== NONE && c >= 0) {
        if (table.componentType(c) === "graph") return true;
        if (c === table.root()) break;
        c = table.parent(c);
    }
    return false;
}

/** What component `c` is: its `value`, or its `coords` (a point's) or
 * `displacement` (a vector's) where it has no `value`; one with none of
 * them that holds others stands for what it holds, as the JavaScript
 * core's `valueOf`. */
function valuesOf(
    core: Core,
    table: CellsBridge["table"],
    c: number,
): ReferenceValue[] {
    const componentType = table.componentType(c);
    const properties = propertiesOf(componentType);
    for (const name of ["value", "coords", "displacement"]) {
        const property = properties.get(name);
        if (property === undefined) continue;
        let value = readProperty(core, table, c, name, property);
        // A value the schema types as its own tag (`<round>`, `<abs>`,
        // `<sum>`) that is no number is its expression, as a `<math>`'s
        // is (#4677, REFERENCES-1.3).
        if (
            property.type === componentType &&
            typeof value === "number" &&
            Number.isNaN(value)
        ) {
            value = readProperty(core, table, c, name, {
                ...property,
                type: "math",
            });
        }
        if (value !== undefined) return [{ componentType, value }];
    }
    const held = table
        .children(c)
        .flatMap((child) =>
            "component" in child ? valuesOf(core, table, child.component) : [],
        );
    return held.length > 0 ? held : [{ componentType }];
}

export type { DiagnosticRecord };
