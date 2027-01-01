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

/** A diagnostic's args: each a text, a number (a count an entry picks a
 * plural by), or a list of texts. */
export type CellsDiagnosticArgs = Record<string, string | number | string[]>;

/** One entry of `diagnostics_json` (`cells-core/src/diagnostics.rs`). */
export type CellsDiagnostic = {
    kind: "error" | "warning" | "info" | "accessibility";
    level?: 1 | 2;
    code: string;
    message: string;
    node?: number;
    /** What fills its message in: text, or a list (`Arg::List`, a JSON
     * array) that the viewer joins in its language with its count, as
     * `@doenet/i18n`'s formatter does (CORE-REQUESTS row 94). */
    args?: CellsDiagnosticArgs;
    /** The attribute of `node`, an element, the diagnostic is about. */
    attribute?: string;
};

/** The position of attribute `name` of DAST element `element`, compared
 * without case, as the core reads attribute names. */
function attributePosition(element: any, name: string): Position | undefined {
    const attributes = element?.attributes;
    if (!attributes || typeof attributes !== "object") return undefined;
    const entries = Object.entries<any>(attributes).map(
        ([key, attr]) =>
            [typeof attr?.name === "string" ? attr.name : key, attr] as const,
    );
    // The attribute written as the diagnostic names it, then one written in
    // another case: of `name="a" NAME="b"`, an error at `NAME` is at
    // `NAME="b"`, not at the first written (#5094).
    const exact = entries.find(([written]) => written === name);
    if (exact) return exact[1]?.position;
    const lower = name.toLowerCase();
    return entries.find(([written]) => written.toLowerCase() === lower)?.[1]
        ?.position;
}

/** The cells core's code for one of the parser's error nodes that names
 * no code of its own (`Diagnostic::parse`): reported with no code, as the
 * current core reports it (`diagnosticCodeFrom`). */
export const PARSE_ERROR_UNCODED = "cells-parse-error";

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

/** The core's code for an entry or an operand that is half an expression
 * (`<list>3 / 4</list>`), which it names in the argument `text`. */
const HALF_EXPRESSION = "cells-missing-operand";

/**
 * Where entry `text` stands in the text written in `element`, the `nth`
 * from 0 of those alike: among spaces and commas, as a list splits its text
 * (LISTS-1.6). None where the text is all there is, or is not in the source as
 * it is read (a character reference in it).
 */
function entryPosition(
    element: any,
    text: string,
    nth: number,
    source: string | undefined,
): Position | undefined {
    if (source === undefined || element?.type !== "element") return undefined;
    const children: any[] = element.children ?? [];
    // What is all that is written in the tag is the tag's own (`<math>8/</math>`).
    if (children.length === 1 && children[0].value?.trim() === text) {
        return undefined;
    }
    for (const child of children) {
        const start = child?.position?.start;
        if (child?.type !== "text" || typeof start?.offset !== "number") {
            continue;
        }
        const value: string = child.value;
        if (!source.startsWith(value, start.offset)) continue;
        for (
            let at = value.indexOf(text);
            at !== -1;
            at = value.indexOf(text, at + 1)
        ) {
            const beside = [value[at - 1], value[at + text.length]];
            if (beside.some((c) => c !== undefined && !/[\s,]/.test(c))) {
                continue;
            }
            if (nth-- > 0) continue;
            const before = value.slice(0, at).split("\n");
            const line = start.line + before.length - 1;
            const column =
                before[before.length - 1].length +
                (before.length === 1 ? start.column : 1);
            return {
                start: { line, column, offset: start.offset + at },
                end: {
                    line,
                    column: column + text.length,
                    offset: start.offset + at + text.length,
                },
            };
        }
    }
    return undefined;
}

import { dastNodes } from "./dastNodes";
export { dastNodes };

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
    args: CellsDiagnosticArgs | undefined = d.args,
    message: string = d.message,
    /** How many before it say the same of the same node. */
    nth = 0,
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
            : d.code === HALF_EXPRESSION && typeof d.args?.text === "string"
              ? entryPosition(element, d.args.text, nth, source)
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
    const seen = new Map<string, number>();
    const nth = (d: CellsDiagnostic) => {
        const key = JSON.stringify([d.node, d.code, d.message]);
        const before = seen.get(key) ?? 0;
        seen.set(key, before + 1);
        return before;
    };
    return list
        .map(
            (d, i) =>
                [
                    cellsDiagnosticRecord(
                        d,
                        nodes,
                        source,
                        d.args,
                        d.message,
                        nth(d),
                    ),
                    i,
                ] as const,
        )
        .sort((a, b) => at(a[0]) - at(b[0]) || a[1] - b[1])
        .map(([r]) => r);
}
