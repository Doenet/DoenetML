import type { ResolverCore } from "./rust-resolver-adapter";

/** A place in the source, as the core API gives one. */
type ApiPosition = { start: { offset?: number } };

/** A path's part, as the core API takes one: its name and its indices, as
 * written. */
type ApiPathPart = { name: string; index: string[] };

/** What the core API's `analyze` gives (`DocumentAnalysis` in
 * `@doenet/doenetml-core`, ADR 0120, Decision 7), as far as the language
 * server reads it. Declared here so that this package doesn't depend on
 * the core. */
export interface ApiDocumentAnalysis {
    resolvePath(
        path: ApiPathPart[],
        origin: number,
        options?: { skipParentSearch?: boolean },
    ):
        | { status: "resolved"; node: number; unresolved: ApiPathPart[] }
        | { status: "notFound" | "notUnique" | "indeterminate" };
    positions(): [number, ApiPosition][];
    /** What the core found wrong in the source, as it would report it on
     * a load (`DiagnosticRecord`s of `@doenet/utils`). */
    diagnostics(): ApiDiagnostic[];
    dispose(): void;
}

/** A diagnostic the analysis reports, as far as the language server reads
 * it (`DiagnosticRecord` of `@doenet/utils`). */
export type ApiDiagnostic = {
    type: "error" | "warning" | "info" | "accessibility";
    message: string;
    code?: string;
    args?: Record<string, unknown>;
    position?: {
        start: { offset?: number };
        end: { offset?: number };
    };
};

/** The core API's entry the language server needs: `DoenetCore.analyze`. */
export interface ApiAnalyzer {
    analyze(source: string): ApiDocumentAnalysis;
}

/** The text an index part was written as: its DAST children's text. */
function indexText(value: unknown[]): string {
    return value
        .map((node) =>
            typeof node === "string"
                ? node
                : typeof node === "object" &&
                    node !== null &&
                    "value" in node &&
                    typeof (node as { value: unknown }).value === "string"
                  ? (node as { value: string }).value
                  : "",
        )
        .join("")
        .trim();
}

/**
 * A {@link ResolverCore} over the core API's `analyze` (ADR 0120, Decision
 * 7): the names of a source, resolved without evaluating it, for the
 * language server's completions and checks. Each `setSource` analyzes the
 * new source; the nodes are the analysis's source nodes, by position, and
 * a path is resolved by the analysis. A path that resolves to nothing
 * throws, as the Rust resolver's does, and the adapter treats it as
 * unresolved.
 */
export function apiResolverCore(core: ApiAnalyzer): ResolverCore & {
    /** The diagnostics of the source last set; none before one is. */
    diagnostics(): ApiDiagnostic[];
    dispose(): void;
} {
    let analysis: ApiDocumentAnalysis | null = null;
    const current = () => {
        if (!analysis) throw Error("No source was set.");
        return analysis;
    };
    const nodes = () =>
        current()
            .positions()
            .map(([idx, position]) => ({ idx, position }));
    return {
        async setSource({ source }) {
            analysis?.dispose();
            analysis = core.analyze(source);
        },
        // The analysis evaluates nothing, so it reads no flags.
        async setFlags() {},
        async returnDast() {
            return {
                elements: nodes().map(({ idx, position }) => ({
                    data: { id: idx },
                    position,
                })),
            };
        },
        async resolvePath({ path, origin, skipParentSearch }) {
            const parts = path.path.map(({ name, index }) => ({
                name,
                index: index.map(({ value }) => indexText(value)),
            }));
            const resolved = current().resolvePath(parts, origin, {
                skipParentSearch,
            });
            if (resolved.status !== "resolved") {
                throw Error(`The path does not resolve (${resolved.status}).`);
            }
            return {
                nodeIdx: resolved.node,
                nodesInResolvedPath: [resolved.node],
                unresolvedPath:
                    resolved.unresolved.length > 0
                        ? resolved.unresolved.map(({ name }) => ({ name }))
                        : null,
                originalPath: parts.map(({ name }) => ({ name })),
            };
        },
        diagnostics() {
            return analysis?.diagnostics() ?? [];
        },
        dispose() {
            analysis?.dispose();
            analysis = null;
        },
    };
}
