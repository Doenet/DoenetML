/**
 * The cells core's analysis behind the core API (ADR 0120, Decision 7):
 * the names of a source, resolved as a document resolves them, without
 * evaluating it. The source is parsed and normalized as a load does; the
 * core outlines it and walks its references, and reports a failure rather
 * than compiling again around it.
 */
import { Analysis, diagnose_json } from "@doenet/cells-core/pkg/cells_wasm.js";
import { encodeDast } from "@doenet/cells-core/cdast-encode";
import {
    expandExternalReferencesSync,
    lezerToDast,
    normalizeDocumentDast,
    type DastRoot,
} from "@doenet/parser";
import {
    cellsDiagnosticRecords,
    dastNodes,
    type CellsDiagnostic,
} from "./bridge/diagnostics";
import type {
    AnalysisResolution,
    DiagnosticRecord,
    DocumentAnalysis,
    FlatPath,
    Position,
    SourceNodeIdx,
} from "../index";
import type { CellsCoreHandle } from "./core";

export class CellsAnalysis implements DocumentAnalysis {
    readonly _core: CellsCoreHandle;
    readonly _source: string;
    readonly _dast: DastRoot;
    _analysis: Analysis | undefined;
    /** The core's generation the analysis was made under. */
    readonly _generation: number;
    _positions: [SourceNodeIdx, Position][] | undefined;
    _diagnostics: DiagnosticRecord[] | undefined;
    /** The DAST in the binary wire format; `null` for a source with a
     * parser error, sent as JSON. */
    readonly _binary: Uint8Array | null;

    constructor(core: CellsCoreHandle, source: string) {
        this._core = core;
        this._source = source;
        // Parsed and normalized as a load does; it is given no external
        // documents, so a reference to one stays as written.
        this._dast = normalizeDocumentDast(
            expandExternalReferencesSync(lezerToDast(source), {}).dast,
            "referenced",
        );
        // The binary wire format, or JSON for a source with a parser
        // error, whose message the binary format does not carry.
        this._binary =
            encodeDast(this._dast, { refuseParserErrors: true }) ?? null;
        const bytes =
            this._binary ??
            new TextEncoder().encode(JSON.stringify(this._dast));
        this._generation = core.generation();
        this._analysis = this._run(() => new Analysis(bytes));
    }

    resolvePath(
        path: FlatPath,
        origin: SourceNodeIdx,
        options: { skipParentSearch?: boolean } = {},
    ): AnalysisResolution {
        const analysis = this._live();
        const parts = path.map(({ name, index }) => ({ name, index }));
        return JSON.parse(
            this._run(() =>
                analysis.resolve_path_json(
                    JSON.stringify(parts),
                    origin,
                    options.skipParentSearch ?? false,
                ),
            ),
        );
    }

    namesUnder(node: SourceNodeIdx): string[] {
        const analysis = this._live();
        return this._run(() => analysis.names_under(node));
    }

    positions(): [SourceNodeIdx, Position][] {
        // The core numbers the nodes as `dastNodes` lists them, and keeps
        // no positions. The root, the whole source, is no node a reference
        // is written in.
        this._positions ??= dastNodes(this._dast).flatMap(
            (node, idx): [SourceNodeIdx, Position][] =>
                idx > 0 && node?.position
                    ? [[idx, node.position as Position]]
                    : [],
        );
        return this._positions;
    }

    diagnostics(): DiagnosticRecord[] {
        if (!this._diagnostics) {
            const analysis = this._live();
            // Every diagnostic a load would report, from one build through
            // the exhaustive view (`diagnose_json`): an unsupported
            // attribute and a cycle as well as the names' (#2950). A source
            // with a parser error, which the binary format does not carry,
            // has the names' alone.
            const binary = this._binary;
            const list: CellsDiagnostic[] = JSON.parse(
                this._run(() =>
                    binary
                        ? diagnose_json(binary)
                        : analysis.diagnostics_json(),
                ),
            );
            this._diagnostics = cellsDiagnosticRecords(
                list,
                this._dast,
                this._source,
            ) as unknown as DiagnosticRecord[];
        }
        return this._diagnostics;
    }

    dispose(): void {
        const analysis = this._analysis;
        this._analysis = undefined;
        // One of an instance a trap dropped must not be freed: its `free`
        // would reach the new instance.
        if (analysis && this._generation === this._core.generation()) {
            analysis.free();
        }
    }

    _live(): Analysis {
        if (!this._analysis) throw Error("The analysis was disposed.");
        if (this._generation !== this._core.generation()) {
            this._analysis = undefined;
            throw Error(
                "The cells core restarted after a failure; analyze the source again.",
            );
        }
        return this._analysis;
    }

    /** Run a call into the core; a panic drops the poisoned instance, and
     * the call throws. */
    _run<T>(call: () => T): T {
        try {
            return call();
        } catch (err) {
            const panic = this._core.takePanicMessage();
            if (
                panic !== undefined ||
                err instanceof WebAssembly.RuntimeError
            ) {
                this._analysis = undefined;
                this._core.reset();
                throw Error(
                    `The cells core stopped: ${panic ?? (err as Error).message}. Analyze the source again.`,
                );
            }
            throw err;
        }
    }
}
