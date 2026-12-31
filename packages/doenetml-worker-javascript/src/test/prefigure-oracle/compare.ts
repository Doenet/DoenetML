/**
 * How the oracle compares the two cores' PreFigure (#2925): the same
 * normalization on both sides, and each difference sorted by its cause.
 */
import type { DiagnosticRecord } from "@doenet/utils";

/** The codes the PreFigure conversion raises (`packages/utils/src/prefigure`). */
export const PREFIGURE_CODES = new Set([
    "doenet-w0060",
    "doenet-w0061",
    "doenet-w0062",
    "doenet-w0063",
    "doenet-w0064",
    "doenet-w0084",
    "doenet-w0085",
    ...Array.from(
        { length: 14 },
        (_, i) => `doenet-w${String(86 + i).padStart(4, "0")}`,
    ),
    "doenet-w0118",
    "doenet-w0170",
    "doenet-w0171",
    "doenet-w0172",
    "doenet-w0173",
    "doenet-w0174",
    "doenet-w0175",
    "doenet-w0280",
]);

export interface OracleCase {
    source: "test" | "docs";
    /** The test file it was recorded from, or `docs`: the summary's split. */
    family?: string;
    name: string;
    doenetML: string;
    theme?: string;
}

export interface OracleOutcome {
    case: OracleCase;
    status:
        | "identical"
        | "different"
        | "js-throws"
        | "cells-throws"
        | "no-js-graph";
    /** Whether the XML is the same once normalized, and the warnings. */
    xmlSame?: boolean;
    /** The XML the same once handles are renamed by order of appearance. */
    xmlSameButHandles?: boolean;
    /**
     * The XML the same but for handle numbering and the known JS
     * differences where cells is right (`JS_EXTRA_SHAPES`,
     * `SCIENTIFIC_ATTRIBUTE`).
     */
    xmlMatched?: boolean;
    warningsSame?: boolean;
    /** What differs, one cause per entry, for sorting. */
    causes?: string[];
    detail?: string;
    js?: { xmls: string[]; warnings: string[] };
    cells?: { xmls: string[]; warnings: string[] };
}

/**
 * The normalization both sides get: whitespace between tags dropped, and
 * each number written to 10 significant digits, so a last-bit floating
 * difference is not a difference.
 */
export function normalizeXml(xml: string): string {
    return xml
        .replace(/>\s+</g, "><")
        .replace(/-?\d+\.\d+(?:e[-+]?\d+)?/gi, (n) => {
            const v = Number(n);
            if (!Number.isFinite(v)) return n;
            // Rounding noise about zero (7.4e-17 for 0) is zero.
            if (Math.abs(v) < 1e-12) return "0";
            return String(Number(v.toPrecision(10)));
        });
}

/**
 * The XML with each handle (`at="…"`) renamed by its order of appearance,
 * in every place it is used (`ref`, a function's name): two drawings that
 * differ only in how their handles are numbered are then the same. The
 * cores number handles by component index, which the cells core does not
 * share for what it leaves out of its view (a hidden point).
 */
/** The cause of a case whose only difference is `withoutRepeatedShapes`'s. */
export const JS_EXTRA_SHAPES = "JS extra shapes (known JS difference)";

/** A shape's stroke and fill, which a redrawn target takes from its point. */
const SHAPE_STYLE =
    /\s(?:stroke|thickness|fill|fill-opacity|stroke-opacity|dash)="[^"]*"/g;

/**
 * The XML without each self-closing shape that repeats an earlier one but
 * for its handle and its style: what the JS core draws again for a
 * constraint's target, in the style of the point the constraint is on.
 */
export function withoutRepeatedShapes(xml: string): string {
    const seen = new Set<string>();
    return xml.replace(/<[a-z-]+\b[^<>]*\/>/g, (shape) => {
        const key = shape.replace(/\bat="[^"]*"/, "").replace(SHAPE_STYLE, "");
        if (!/\bat="/.test(shape)) return shape;
        if (seen.has(key)) return "";
        seen.add(key);
        return shape;
    });
}

/** The cause of a case whose only difference is `asCellsReadsScientific`'s. */
export const SCIENTIFIC_ATTRIBUTE =
    "scientific notation in an attribute (known JS difference, VALUES-2.8, #1849)";

/**
 * The DoenetML with each attribute value written in signed scientific
 * notation (`dx="1e-20"`) spelled as the spec reads it, `1*e-20`: the
 * product of the number and `e`, then the exponent added (VALUES-2.8,
 * #1849), where the JS core reads 10 to the power. `null` when no
 * attribute is written so. Only the JS side is run on it, to tell that
 * reading apart from any other difference; the case itself is unchanged.
 */
export function asCellsReadsScientific(doenetML: string): string | null {
    let changed = false;
    const out = doenetML.replace(/<[A-Za-z][^<>]*>/g, (tag) =>
        tag.replace(
            /=(\s*)"(\s*[-+]?(?:\d+\.?\d*|\.\d+))[eE]([-+]\d+\s*)"/g,
            (_m, ws, mantissa, exponent) => {
                changed = true;
                return `=${ws}"${mantissa}*e${exponent}"`;
            },
        ),
    );
    return changed ? out : null;
}

export function canonicalHandles(xml: string): string {
    const handles: string[] = [];
    for (const m of xml.matchAll(/\bat="([^"]+)"/g)) {
        if (!handles.includes(m[1])) handles.push(m[1]);
    }
    // Longest first, so that `curve_0` is not replaced inside `curve_0_1`;
    // each into a placeholder no handle can match.
    const order = handles
        .map((h, i) => ({ h, i }))
        .sort((a, b) => b.h.length - a.h.length);
    let out = xml;
    for (const { h, i } of order) {
        const escaped = h.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        out = out.replace(
            new RegExp(`(?<![A-Za-z0-9_\u0001])${escaped}(?![A-Za-z0-9])`, "g"),
            `\u0001${i}\u0001`,
        );
    }
    return out.replace(/\u0001(\d+)\u0001/g, "h$1");
}

/** A warning as compared: its code and arguments (positions aside). */
export function warningKey(d: DiagnosticRecord): string {
    const r = d as { code?: string; args?: unknown; message?: string };
    return `${r.code ?? "?"} ${JSON.stringify(r.args ?? {})}`;
}

/** The elements of a diagram, each opening tag with its attributes. */
function elementsOf(xml: string): string[] {
    return [...xml.matchAll(/<([a-zA-Z-]+)\b[^>]*>/g)].map((m) => m[0]);
}

function tagOf(element: string): string {
    return /<([a-zA-Z-]+)/.exec(element)?.[1] ?? "?";
}

/** The causes of a difference between two diagrams: per element tag. */
function xmlCauses(js: string, cells: string): string[] {
    const a = elementsOf(js);
    const b = elementsOf(cells);
    const causes = new Set<string>();
    const count = (xs: string[]) => {
        const m = new Map<string, number>();
        for (const x of xs) m.set(x, (m.get(x) ?? 0) + 1);
        return m;
    };
    const ca = count(a);
    const cb = count(b);
    const tagsA = count(a.map(tagOf));
    const tagsB = count(b.map(tagOf));
    for (const tag of new Set([...tagsA.keys(), ...tagsB.keys()])) {
        const na = tagsA.get(tag) ?? 0;
        const nb = tagsB.get(tag) ?? 0;
        if (na > nb) causes.add(`xml: <${tag}> missing`);
        else if (nb > na) causes.add(`xml: <${tag}> extra`);
    }
    for (const [el, n] of ca) {
        if (
            (cb.get(el) ?? 0) < n &&
            tagsA.get(tagOf(el)) === tagsB.get(tagOf(el))
        ) {
            causes.add(`xml: <${tagOf(el)}> attributes`);
        }
    }
    if (causes.size === 0) causes.add("xml: text or order");
    return [...causes];
}

export function compareCase(
    c: OracleCase,
    js: { xmls: string[]; annotated?: boolean[]; warnings: DiagnosticRecord[] },
    cells: {
        xmls: string[];
        annotated?: boolean[];
        warnings: DiagnosticRecord[];
        loadErrors: number;
        loadErrorCodes?: string[];
        loadErrorMessages?: string[];
    },
    /** The JS side of `asCellsReadsScientific`'s DoenetML, if any. */
    jsAsCellsReads?: { xmls: string[] },
): OracleOutcome {
    const jsXmls = js.xmls.map(normalizeXml);
    const cellsXmls = cells.xmls.map(normalizeXml);
    const causes: string[] = [];
    let xmlSame = jsXmls.length === cellsXmls.length;
    if (!xmlSame) {
        causes.push(
            `graphs: ${jsXmls.length} on JS, ${cellsXmls.length} on cells`,
        );
    }
    for (let i = 0; i < Math.min(jsXmls.length, cellsXmls.length); i++) {
        if (jsXmls[i] !== cellsXmls[i]) {
            xmlSame = false;
            causes.push(...xmlCauses(jsXmls[i], cellsXmls[i]));
        }
    }
    if (
        xmlSame &&
        JSON.stringify(js.annotated ?? []) !==
            JSON.stringify(cells.annotated ?? [])
    ) {
        xmlSame = false;
        causes.push("hasAuthorAnnotations differs");
    }
    const handlesOnly =
        !xmlSame &&
        jsXmls.length === cellsXmls.length &&
        jsXmls.every(
            (x, i) => canonicalHandles(x) === canonicalHandles(cellsXmls[i]),
        );
    if (handlesOnly) causes.push("xml: handle numbering only");
    // A known JS difference where cells is right (README): the JS core
    // draws the targets inside a constraint (`<attractTo>$line1</attractTo>`)
    // again, so its drawing holds a shape twice.
    const jsExtraShapes =
        !xmlSame &&
        !handlesOnly &&
        jsXmls.length === cellsXmls.length &&
        jsXmls.every(
            (x, i) =>
                canonicalHandles(withoutRepeatedShapes(x)) ===
                canonicalHandles(cellsXmls[i]),
        );
    if (jsExtraShapes) {
        // Not a difference: its element causes are this one.
        for (let i = causes.length - 1; i >= 0; i--) {
            if (causes[i].startsWith("xml: ")) causes.splice(i, 1);
        }
        causes.push(JS_EXTRA_SHAPES);
    }
    // A known JS difference where cells follows the spec (README): an
    // attribute in scientific notation, which the JS core reads as a
    // power of 10 and VALUES-2.8 as the product with `e` (#1849).
    const scientific =
        !xmlSame &&
        !handlesOnly &&
        !jsExtraShapes &&
        jsAsCellsReads !== undefined &&
        jsAsCellsReads.xmls.length === cellsXmls.length &&
        jsAsCellsReads.xmls.every(
            (x, i) =>
                canonicalHandles(normalizeXml(x)) ===
                canonicalHandles(cellsXmls[i]),
        );
    if (scientific) {
        for (let i = causes.length - 1; i >= 0; i--) {
            if (causes[i].startsWith("xml: ")) causes.splice(i, 1);
        }
        causes.push(SCIENTIFIC_ATTRIBUTE);
    }
    const jsWarnings = js.warnings.map(warningKey).sort();
    const cellsWarnings = cells.warnings.map(warningKey).sort();
    const warningsSame =
        JSON.stringify(jsWarnings) === JSON.stringify(cellsWarnings);
    if (!warningsSame) {
        const codes = (ws: string[]) => new Set(ws.map((w) => w.split(" ")[0]));
        const a = codes(jsWarnings);
        const b = codes(cellsWarnings);
        for (const code of a)
            if (!b.has(code)) causes.push(`warning: ${code} missing`);
        for (const code of b)
            if (!a.has(code)) causes.push(`warning: ${code} extra`);
        if ([...a].every((x) => b.has(x)) && [...b].every((x) => a.has(x))) {
            causes.push("warning: count or args");
        }
    }
    (cells.loadErrorCodes ?? []).forEach((code, i) => {
        causes.push(loadErrorCause(code, cells.loadErrorMessages?.[i] ?? ""));
    });
    return {
        case: c,
        status: xmlSame && warningsSame ? "identical" : "different",
        xmlSame,
        xmlSameButHandles: xmlSame || handlesOnly,
        xmlMatched: xmlSame || handlesOnly || jsExtraShapes || scientific,
        warningsSame,
        causes: [...new Set(causes)],
        js: { xmls: js.xmls, warnings: jsWarnings },
        cells: { xmls: cells.xmls, warnings: cellsWarnings },
    };
}

/**
 * A load error's cause: its code, and for an unsupported attribute or an
 * unknown prop, which one, so that each can be filed on its own.
 */
function loadErrorCause(code: string, message: string): string {
    const attribute = /attribute '([^']+)' is not supported on (<[^>]+>)/.exec(
        message,
    );
    if (attribute) {
        return `cells: error at load ${code} ${attribute[2]} ${attribute[1]}`;
    }
    const prop = /has no prop '([^']+)'/.exec(message);
    if (prop) return `cells: error at load ${code} ${prop[1]}`;
    return `cells: error at load ${code}`;
}

/** Counts of a set of outcomes: all the same, the XML, the warnings. */
function counts(of: OracleOutcome[]) {
    return {
        identical: of.filter((o) => o.status === "identical").length,
        xmlIdentical: of.filter((o) => o.xmlSame).length,
        xmlIdenticalButHandles: of.filter((o) => o.xmlSameButHandles).length,
        xmlMatched: of.filter((o) => o.xmlMatched).length,
        warningsIdentical: of.filter((o) => o.warningsSame).length,
        of: of.length,
    };
}

export function summarize(outcomes: OracleOutcome[]) {
    const compared = outcomes.filter(
        (o) =>
            o.status === "identical" ||
            o.status === "different" ||
            o.status === "cells-throws",
    );
    const bySource = (source: string) =>
        counts(compared.filter((o) => o.case.source === source));
    const byFamily = new Map<string, OracleOutcome[]>();
    for (const o of compared) {
        const family = o.case.family ?? o.case.source;
        byFamily.set(family, [...(byFamily.get(family) ?? []), o]);
    }
    const families = Object.fromEntries(
        [...byFamily].map(([family, of]) => [family, counts(of)]),
    );
    // The warnings apart from the rest: they are the oracle's data, not
    // what a renderer shows (a document's diagnostics come from the core).
    const causes = new Map<string, number>();
    const warningCauses = new Map<string, number>();
    for (const o of outcomes) {
        for (const cause of o.causes ?? []) {
            const into = cause.startsWith("warning:") ? warningCauses : causes;
            into.set(cause, (into.get(cause) ?? 0) + 1);
        }
        if (o.status === "cells-throws") {
            const k = `cells throws: ${String(o.detail).split("\n")[0].slice(0, 100)}`;
            causes.set(k, (causes.get(k) ?? 0) + 1);
        }
    }
    return {
        ...counts(compared),
        tests: bySource("test"),
        docs: bySource("docs"),
        families,
        jsThrows: outcomes.filter((o) => o.status === "js-throws").length,
        noJsGraph: outcomes.filter((o) => o.status === "no-js-graph").length,
        causes: Object.fromEntries([...causes].sort((a, b) => b[1] - a[1])),
        warningCauses: Object.fromEntries(
            [...warningCauses].sort((a, b) => b[1] - a[1]),
        ),
    };
}
