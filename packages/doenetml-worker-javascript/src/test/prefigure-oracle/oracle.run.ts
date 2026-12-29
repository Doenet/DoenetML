/**
 * The PreFigure oracle (#2925): for each DoenetML of the corpus, the JS
 * core's `prefigureXML` and PreFigure warnings, against what
 * `graphToPrefigure` makes of the cells core's view of the same document.
 * A measurement, not a check: it writes its report and passes. See
 * `README.md`.
 */
import { flatDastTree } from "../../../../doenetml-worker/src/cells/flatDast";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { it } from "vitest";
import { createTranslator } from "@doenet/i18n";
import { isErrorRecord, type DiagnosticRecord } from "@doenet/utils";
import { graphToPrefigure, type CellsGraphView } from "@doenet/utils/prefigure";
import { createTestCore } from "../utils/test-core";
import { loadCore, type DoenetCore } from "../../../../doenetml-core/src";
import { docsFiles, examplesInFiles } from "../docsExamples/docsExamples";
import {
    asCellsReadsScientific,
    compareCase,
    PREFIGURE_CODES,
    summarize,
    type OracleCase,
    type OracleOutcome,
} from "./compare";

const packages = path.resolve(import.meta.dirname, "../../../..");
const CORPUS = process.env.PREFIGURE_ORACLE_CORPUS;
const REPORT =
    process.env.PREFIGURE_ORACLE_REPORT ??
    path.join(os.tmpdir(), "prefigure-oracle-report.json");

/** Each graph of a docs example drawn by PreFigure. */
function withPrefigureRenderer(source: string): string {
    return source.replace(/<graph\b([^>]*?)(\/?)>/g, (_m, attrs, close) => {
        const rest = String(attrs).replace(/\srenderer\s*=\s*"[^"]*"/g, "");
        return `<graph renderer="prefigure"${rest}${close}>`;
    });
}

/** A document with something PreFigure draws: a graph or a chart. */
const DRAWN = /<(graph|chart)\b/;

function corpusCases(): OracleCase[] {
    const cases: OracleCase[] = [];
    const seen = new Set<string>();
    if (CORPUS && fs.existsSync(CORPUS)) {
        for (const line of fs.readFileSync(CORPUS, "utf8").split("\n")) {
            if (!line.trim()) continue;
            const { doenetML, theme, test, file } = JSON.parse(line);
            const key = `${theme}\n${doenetML}`;
            if (seen.has(key) || !DRAWN.test(doenetML)) continue;
            seen.add(key);
            cases.push({
                source: "test",
                family: file ?? "test",
                name: test ?? "?",
                doenetML,
                theme: theme ?? undefined,
            });
        }
    }
    if (process.env.PREFIGURE_ORACLE_DOCS !== "0") {
        for (const example of examplesInFiles(docsFiles())) {
            if (!DRAWN.test(example.source)) continue;
            const doenetML = withPrefigureRenderer(example.source);
            const key = `undefined\n${doenetML}`;
            if (seen.has(key)) continue;
            seen.add(key);
            cases.push({
                source: "docs",
                family: "docs",
                name: `${example.file}:${example.line}`,
                doenetML,
            });
        }
    }
    return cases;
}

async function jsSide(c: OracleCase) {
    const { core } = await createTestCore({
        doenetML: c.doenetML,
        theme: c.theme as "dark" | "light" | undefined,
    });
    const stateVariables = await core.returnAllStateVariables(false, true);
    const graphs = Object.entries(stateVariables)
        .filter(
            ([, v]: [string, any]) =>
                (v.componentType === "graph" || v.componentType === "chart") &&
                typeof v.stateValues?.prefigureXML === "string" &&
                // A hidden graph or chart renders nothing, so the cells
                // view, which leaves it out, has nothing to convert.
                v.stateValues?.hidden !== true,
        )
        .map(([idx, v]: [string, any]) => ({
            idx: Number(idx),
            xml: v.stateValues.prefigureXML as string,
            annotated: v.stateValues.hasAuthorAnnotations === true,
        }))
        .sort((a, b) => a.idx - b.idx);
    const warnings = (
        (core as any).core.diagnostics as DiagnosticRecord[]
    ).filter((d) => PREFIGURE_CODES.has((d as any).code));
    return {
        xmls: graphs.map((g) => g.xml),
        annotated: graphs.map((g) => g.annotated),
        warnings,
    };
}

let cellsCore: DoenetCore | null = null;
/** The built-in English, which names a chart's unlabeled series. */
const ENGLISH = createTranslator(["en"], {});

async function cellsSide(c: OracleCase) {
    cellsCore ??= await loadCore({
        wasm: fs.readFileSync(
            path.join(packages, "cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    });
    const doc = cellsCore.createDocument();
    try {
        const result = doc.load({ source: c.doenetML });
        // The converter reads the flat DAST the viewer is sent (the worker
        // interface's), which the cells worker makes of the tree.
        const flat = flatDastTree(doc.getTree());
        const elements = flat.elements as CellsGraphView["elements"];
        // The graphs not inside a graph that PreFigure draws, and the
        // charts, in document order: the JS core's `prefigureXML` is null
        // for a graph its own renderer draws (`renderer="doenet"`).
        const graphIds: number[] = [];
        const walk = (children: unknown[], inGraph: boolean) => {
            for (const child of children) {
                if (typeof child !== "object" || child === null) continue;
                const el = elements[(child as { id: number }).id];
                if (!el) continue;
                const isGraph = el.type === "element" && el.name === "graph";
                const isChart = el.type === "element" && el.name === "chart";
                const drawnByPrefigure =
                    isGraph && el.data.props?.renderer === "prefigure";
                if ((drawnByPrefigure && !inGraph) || isChart) {
                    graphIds.push(el.data.id);
                }
                walk(el.children ?? [], inGraph || isGraph);
            }
        };
        walk(flat.children as unknown[], false);
        const xmls: string[] = [];
        const annotated: boolean[] = [];
        const warnings: DiagnosticRecord[] = [];
        for (const graphId of graphIds) {
            const out = graphToPrefigure(
                { elements, graphId, darkMode: c.theme === "dark" },
                { translate: ENGLISH },
            );
            if (out.xml !== null) {
                xmls.push(out.xml);
                annotated.push(out.hasAuthorAnnotations);
            }
            warnings.push(...out.warnings);
        }
        const errors = (result.diagnostics ?? []).filter((d) =>
            isErrorRecord(d as DiagnosticRecord),
        );
        return {
            xmls,
            annotated,
            warnings,
            loadErrors: errors.length,
            loadErrorCodes: errors.map(
                (d) => (d as { code?: string }).code ?? "?",
            ),
            loadErrorMessages: errors.map((d) =>
                String((d as { message?: unknown }).message ?? ""),
            ),
        };
    } finally {
        doc.dispose();
    }
}

it("compares the JS core's prefigureXML with graphToPrefigure on the cells view", async () => {
    const cases = corpusCases();
    const outcomes: OracleOutcome[] = [];
    for (const c of cases) {
        let js, cells;
        try {
            js = await jsSide(c);
        } catch (e) {
            outcomes.push({ case: c, status: "js-throws", detail: String(e) });
            continue;
        }
        if (js.xmls.length === 0) {
            outcomes.push({ case: c, status: "no-js-graph" });
            continue;
        }
        try {
            cells = await cellsSide(c);
        } catch (e) {
            outcomes.push({
                case: c,
                status: "cells-throws",
                detail: String((e as Error)?.stack ?? e),
            });
            continue;
        }
        // The JS side again with its scientific attributes as the spec
        // reads them, to classify that known difference (README).
        const rewritten = asCellsReadsScientific(c.doenetML);
        let jsAsCellsReads: { xmls: string[] } | undefined;
        if (rewritten !== null) {
            try {
                jsAsCellsReads = await jsSide({ ...c, doenetML: rewritten });
            } catch {
                jsAsCellsReads = undefined;
            }
        }
        outcomes.push(compareCase(c, js, cells, jsAsCellsReads));
    }
    const summary = summarize(outcomes);
    fs.writeFileSync(REPORT, JSON.stringify({ summary, outcomes }, null, 2));
    console.log(JSON.stringify(summary, null, 2));
});
