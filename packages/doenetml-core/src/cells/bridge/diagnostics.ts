/**
 * The cells core's diagnostics (ADR 0013, `Core::diagnostics_json`) as the
 * records a viewer reads (the core API's `DiagnosticRecord`, the same
 * fields as `@doenet/utils`'): each one's
 * `kind` as its `type`, its `code`, `level` and `args`, and the `position` of
 * the DAST node it names. They depend on the source alone (ADR 0013): the
 * same at every seed, count and state.
 *
 * The worker does not translate. A record carries the core's English
 * sentence, a stable code and the values that fill the code's message in;
 * the main thread renders it in `uiLocale` through `@doenet/i18n`
 * (`createDiagnosticFormatter`), and falls back to the English for a code
 * the catalogs do not know.
 *
 * Moved here from the benchmark's parity adapter
 * (`packages/benchmark/src/cells-adapter/cells-diagnostics.ts`), which builds
 * on it.
 */
import type {
    DiagnosticRecord,
    Position,
} from "@doenet/cells-core/pkg/cells_wasm.js";

/** One entry of `diagnostics_json` (`cells-core/src/diagnostics.rs`). */
export type CellsDiagnostic = {
    kind: "error" | "warning" | "info" | "accessibility";
    level?: 1 | 2;
    code: string;
    message: string;
    node?: number;
    args?: Record<string, string>;
    /** The attribute of `node`, an element, the diagnostic is about. */
    attribute?: string;
};

/** The position of attribute `name` of DAST element `element`, compared
 * without case, as the core reads attribute names. */
function attributePosition(element: any, name: string): Position | undefined {
    const attributes = element?.attributes;
    if (!attributes || typeof attributes !== "object") return undefined;
    const lower = name.toLowerCase();
    for (const [key, attr] of Object.entries<any>(attributes)) {
        const written = typeof attr?.name === "string" ? attr.name : key;
        if (written.toLowerCase() === lower) return attr?.position;
    }
    return undefined;
}

/** The cells core's code for one of the parser's error nodes that names
 * no code of its own (`Diagnostic::parse`): reported with no code, as the
 * current core reports it (`diagnosticCodeFrom`). */
export const PARSE_ERROR_UNCODED = "cells-parse-error";

/**
 * The registry message's blanks, read from the cells core's sentence, for a
 * code whose `args` the core does not fill yet: once it fills every coded
 * diagnostic's (#3045), these are never read.
 */
export const ARGS_FROM_MESSAGE: Record<
    string,
    (message: string) => Record<string, string> | null
> = {
    // reference-no-referent
    "doenet-w0104": (m) => {
        const r = /^unknown reference '(\$.*)'$/.exec(m);
        return r ? { reference: r[1] } : null;
    },
    // reference-multiple-referents
    "doenet-w0105": (m) => {
        const r = /^reference '(\$.*)' is ambiguous: /.exec(m);
        return r ? { reference: r[1] } : null;
    },
    // component-type-invalid
    "doenet-e0002": (m) => {
        const r = /^unsupported tag <(.*)>$/.exec(m);
        return r ? { componentType: r[1] } : null;
    },
};

/** The characters of a DoenetML tag name. */
const TAG_NAME_REGEX = /^[A-Za-z0-9_:-]+/;

/**
 * `position`, an element's, narrowed to its opening tag's `<` and name: what
 * the current core points an accessibility finding at. A copy of
 * `narrowPositionToOpeningTag` in `doenetml-worker-javascript`'s
 * `utils/sourceLocation.ts`, which the cells worker cannot import without
 * that core.
 */
export function narrowToOpeningTag(
    position: Position | undefined,
    source: string | undefined,
): Position | undefined {
    if (!position || !source) return position;
    const startOffset = position.start.offset;
    if (typeof startOffset !== "number" || source[startOffset] !== "<") {
        return position;
    }
    const endOffsetLimit =
        typeof position.end.offset === "number"
            ? position.end.offset
            : source.length;
    const match = TAG_NAME_REGEX.exec(
        source.slice(startOffset + 1, endOffsetLimit),
    );
    if (!match) return position;
    const tagNameLength = 1 + match[0].length;
    return {
        start: position.start,
        end: {
            line: position.start.line,
            column: position.start.column + tagNameLength,
            offset: startOffset + tagNameLength,
        },
    };
}

/** A diagnostic's `args`: the core's, else those its sentence gives. */
export function argsOf(d: CellsDiagnostic): Record<string, string> | undefined {
    if (d.args && Object.keys(d.args).length > 0) return d.args;
    return ARGS_FROM_MESSAGE[d.code]?.(d.message) ?? undefined;
}

/** The DAST's nodes, by the id the cells core's loader gives each
 * (`cells-core/src/dast/json.rs`): the root is 0, and every other node is
 * numbered after its contents, in the order the JSON lists them (a macro's
 * index expressions, an element's attributes' children, its children). */
export function dastNodes(root: any): any[] {
    const out: any[] = [root];
    const field = (o: any, key: string, f: (v: any) => void) => {
        if (o && typeof o === "object" && o[key] !== undefined) f(o[key]);
    };
    const nodes = (list: any) => {
        if (Array.isArray(list)) for (const n of list) node(n);
    };
    const node = (n: any) => {
        for (const [key, v] of Object.entries(n)) {
            if (v === undefined) continue;
            if (key === "path" && Array.isArray(v)) {
                for (const part of v)
                    field(part, "index", (index) => {
                        if (Array.isArray(index))
                            for (const i of index) field(i, "value", nodes);
                    });
            } else if (key === "attributes" && v && typeof v === "object") {
                for (const attr of Object.values(v))
                    field(attr, "children", nodes);
            } else if (key === "children") {
                nodes(v);
            } else if (key === "input" && n.type === "function") {
                if (Array.isArray(v)) for (const arg of v) nodes(arg);
            }
        }
        // A function macro, `$$f(a, b)`, is read as the `<evaluate>` it
        // stands for: a macro of its path, a comma between two arguments,
        // then the element, each at the function macro's position.
        if (n.type === "function") {
            const args = Array.isArray(n.input) ? n.input.length : 0;
            for (let k = 0; k < Math.max(args, 1); k++) out.push(n);
        }
        out.push(n);
    };
    field(root, "children", nodes);
    return out;
}

/**
 * Diagnostic `d` as a viewer's record of it. `nodes` are the DAST's
 * (`dastNodes`), `source` the text the DAST was parsed from. An
 * accessibility finding points at its element's opening tag only, as the
 * current core's does (`Core.addDiagnostic`).
 */
export function cellsDiagnosticRecord(
    d: CellsDiagnostic,
    nodes: any[],
    source: string | undefined,
    args: Record<string, string> | undefined = argsOf(d),
    message: string = d.message,
): DiagnosticRecord {
    const record: any = { type: d.kind, message };
    if (d.code !== PARSE_ERROR_UNCODED) record.code = d.code;
    if (d.level !== undefined) record.level = d.level;
    if (args) record.args = args;
    const element = d.node === undefined ? undefined : nodes[d.node];
    // An attribute's diagnostic marks the attribute; its element when the
    // DAST has no position for it.
    let position: Position | undefined =
        (d.attribute !== undefined
            ? attributePosition(element, d.attribute)
            : undefined) ?? element?.position;
    if (d.kind === "accessibility") {
        position = narrowToOpeningTag(position, source);
    }
    if (position) record.position = position;
    return record as DiagnosticRecord;
}

/** Attribute `name` of DAST element `node`, from either form the DAST
 * writes its attributes in: a record by name, or a list. */
function attributeOf(node: any, name: string): any {
    const attrs = node?.attributes;
    if (!attrs || typeof attrs !== "object") return undefined;
    if (Array.isArray(attrs)) return attrs.find((a: any) => a?.name === name);
    return attrs[name];
}

/** A document's diagnostics as a viewer's records, in document order (the
 * core lists them by node, which numbers an element after its contents). */
export function cellsDiagnosticRecords(
    list: CellsDiagnostic[],
    dast: any,
    source: string | undefined,
): DiagnosticRecord[] {
    const nodes = dastNodes(dast);
    const at = (r: DiagnosticRecord) =>
        r.position?.start.offset ?? Number.POSITIVE_INFINITY;
    return list
        .map((d, i) => [cellsDiagnosticRecord(d, nodes, source), i] as const)
        .sort((a, b) => at(a[0]) - at(b[0]) || a[1] - b[1])
        .map(([r]) => r);
}
