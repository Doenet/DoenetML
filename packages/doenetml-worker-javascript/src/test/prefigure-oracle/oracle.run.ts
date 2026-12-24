/**
 * The PreFigure oracle (#2925): for each DoenetML of the corpus, the JS
 * core's `prefigureXML` and PreFigure warnings, against what
 * `graphToPrefigure` makes of the cells core's view of the same document.
 * A measurement, not a check: it writes its report and passes. See
 * `README.md`.
 */
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { it } from "vitest";
import { isErrorRecord, type DiagnosticRecord } from "@doenet/utils";
import { graphToPrefigure, type CellsGraphView } from "@doenet/utils/prefigure";
import { createTestCore } from "../utils/test-core";
import { loadCore, type DoenetCore } from "../../../../doenetml-core/src";
import { docsFiles, examplesInFiles } from "../docsExamples/docsExamples";
import {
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

function corpusCases(): OracleCase[] {
    const cases: OracleCase[] = [];
    const seen = new Set<string>();
    if (CORPUS && fs.existsSync(CORPUS)) {
        for (const line of fs.readFileSync(CORPUS, "utf8").split("\n")) {
            if (!line.trim()) continue;
            const { doenetML, theme, test } = JSON.parse(line);
            const key = `${theme}\n${doenetML}`;
            if (seen.has(key) || !doenetML.includes("<graph")) continue;
            seen.add(key);
            cases.push({
                source: "test",
                name: test ?? "?",
                doenetML,
                theme: theme ?? undefined,
            });
        }
    }
    if (process.env.PREFIGURE_ORACLE_DOCS !== "0") {
        for (const example of examplesInFiles(docsFiles())) {
            if (!example.source.includes("<graph")) continue;
            const doenetML = withPrefigureRenderer(example.source);
            const key = `undefined\n${doenetML}`;
            if (seen.has(key)) continue;
            seen.add(key);
            cases.push({
                source: "docs",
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
                v.componentType === "graph" &&
                typeof v.stateValues?.prefigureXML === "string",
        )
        .map(([idx, v]: [string, any]) => ({
            idx: Number(idx),
            xml: v.stateValues.prefigureXML as string,
        }))
        .sort((a, b) => a.idx - b.idx);
    const warnings = (
        (core as any).core.diagnostics as DiagnosticRecord[]
    ).filter((d) => PREFIGURE_CODES.has((d as any).code));
    return { xmls: graphs.map((g) => g.xml), warnings };
}

let cellsCore: DoenetCore | null = null;

async function cellsSide(c: OracleCase) {
    cellsCore ??= await loadCore({
        wasm: fs.readFileSync(
            path.join(packages, "cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    });
    const doc = cellsCore.createDocument();
    try {
        const result = doc.load({ source: c.doenetML });
        const flat = doc.getFlatDast();
        const elements = flat.elements as CellsGraphView["elements"];
        // The graphs not inside a graph, in document order.
        const graphIds: number[] = [];
        const walk = (children: unknown[], inGraph: boolean) => {
            for (const child of children) {
                if (typeof child !== "object" || child === null) continue;
                const el = elements[(child as { id: number }).id];
                if (!el) continue;
                const isGraph = el.type === "element" && el.name === "graph";
                if (isGraph && !inGraph) graphIds.push(el.data.id);
                walk(el.children ?? [], inGraph || isGraph);
            }
        };
        walk(flat.children as unknown[], false);
        const xmls: string[] = [];
        const warnings: DiagnosticRecord[] = [];
        for (const graphId of graphIds) {
            const out = graphToPrefigure({
                elements,
                graphId,
                darkMode: c.theme === "dark",
            });
            if (out.xml !== null) xmls.push(out.xml);
            warnings.push(...out.warnings);
        }
        const errors = (result.diagnostics ?? []).filter((d) =>
            isErrorRecord(d as DiagnosticRecord),
        );
        return {
            xmls,
            warnings,
            loadErrors: errors.length,
            loadErrorCodes: errors.map(
                (d) => (d as { code?: string }).code ?? "?",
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
        outcomes.push(compareCase(c, js, cells));
    }
    const summary = summarize(outcomes);
    fs.writeFileSync(REPORT, JSON.stringify({ summary, outcomes }, null, 2));
    console.log(JSON.stringify(summary, null, 2));
});
