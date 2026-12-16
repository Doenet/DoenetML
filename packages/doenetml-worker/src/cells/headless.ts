/**
 * The cells core behind the `HeadlessCore` interface of `@doenet/utils`, so
 * what runs a document headless (the principle cases, `@doenet/doenetml-
 * headless`) can run it on the cells core as it does on the JavaScript one.
 *
 * It lives beside the cells bridge because it is the bridge, headless: a
 * document is the cells core behind a `CellsBridge`, as in the cells worker
 * (`./worker.ts`), so its actions are the renderer actions the bridge
 * resolves (`./actions.ts`), its components are the bridge's elements (a
 * component's `componentIdx` is its element id, which a rebuild keeps), and
 * its flat DAST is the bridge's. Nothing here is in the worker bundles: no
 * entry imports this module.
 *
 * What the cells core cannot do through the interface:
 *
 * - grading (`getAnswers`, `getDocumentCredit`): the core keeps an answer's
 *   credit as last submitted, not the credit it would get if submitted now,
 *   so both reject and `capabilities.grading` is `false`;
 * - `loadState`: a saved state is restored when a core is created;
 * - refused changes: the core does not report a change it refused, so
 *   `dispatchAction` resolves with none;
 * - flags: the core takes none, so `options.flags` is ignored;
 * - `showReference`: not yet, so it rejects, `capabilities.showReference` is
 *   `false`, and `options.references` is ignored;
 * - `notUnique`: the core resolves a path by its own rules, so a path
 *   resolves or is `notFound`.
 */
import {
    Core,
    dast_positions_json,
} from "@doenet/cells-core/pkg/cells_wasm.js";
import {
    isTypedListTag,
    lezerToDast,
    normalizeDocumentDast,
} from "@doenet/parser";
import {
    cidFromText,
    type DiagnosticRecord,
    type HeadlessComponent,
    type HeadlessCore,
    type HeadlessCoreFactory,
    type HeadlessCoreOptions,
    type HeadlessFlatDast,
    type Position,
} from "@doenet/utils";
import { doenetSchema } from "@doenet/static-assets/schema";
import { CellsBridge } from "./bridge";
import { initCellsCore } from "./loadCellsCore";
import { NONE } from "./table";

/** What the cells core's wasm can be initialized from. */
export type CellsWasmSource = BufferSource | WebAssembly.Module;

export type CellsHeadlessCoreFactoryOptions = {
    /**
     * The cells core's wasm (`cells_wasm_bg.wasm`). Initialized once per
     * process; later factories reuse the first initialization. Left out, it
     * is fetched from beside the script, as the cells worker fetches it.
     */
    wasm?: CellsWasmSource | (() => Promise<CellsWasmSource>);
};

/** A diagnostic as the core reports it (`diagnostics_json`). */
type CellsDiagnostic = {
    kind: "error" | "warning" | "info" | "accessibility";
    code: string;
    message: string;
    node?: number;
    level?: 1 | 2;
};

/** What `serializeState` writes into `coreInfo`, and creation reads back. */
type CellsCoreInfo = { variantIndex?: number };

/**
 * The cells core's `HeadlessCoreFactory`. Its `dataFormatVersion` names the
 * core's release: the core restores only a state a core of the same release
 * saved.
 */
export async function createCellsHeadlessCoreFactory({
    wasm,
}: CellsHeadlessCoreFactoryOptions = {}): Promise<HeadlessCoreFactory> {
    const memory = await initCellsCore(
        typeof wasm === "function" ? await wasm() : wasm,
    );
    const dataFormatVersion = `cells-${Core.release_id()}`;
    return {
        dataFormatVersion,
        create(options) {
            return createCellsHeadlessCore(options, memory, dataFormatVersion);
        },
    };
}

/** A property as the schema describes it: its type (`""` where the schema
 * gives none, as for a `<slider>`'s `value`) and whether it is an array. */
type PropertyType = { type: string; isArray: boolean };

/** Properties by component type: the schema's `properties`, the public
 * state variables of DoenetML, with each one's type. A typed list
 * (`numberList`, …), which is not a tag (the parser rewrites a typed list
 * tag to a `<list>`), has the properties of a `<list>`. */
let propertiesByType: Map<string, Map<string, PropertyType>> | null = null;

function propertiesOf(componentType: string): Map<string, PropertyType> {
    if (!propertiesByType) {
        propertiesByType = new Map(
            doenetSchema.elements.map((element: any) => [
                element.name,
                new Map(
                    (element.properties ?? []).map((p: any) => [
                        p.name,
                        { type: p.type ?? "", isArray: p.isArray === true },
                    ]),
                ),
            ]),
        );
    }
    return (
        propertiesByType.get(componentType) ??
        (isTypedListTag(componentType)
            ? propertiesByType.get("list")
            : undefined) ??
        new Map()
    );
}

async function createCellsHeadlessCore(
    { doenetML, variantIndex = 1, savedState }: HeadlessCoreOptions,
    memory: WebAssembly.Memory,
    dataFormatVersion: string,
): Promise<HeadlessCore> {
    // The DAST the prototype sends the cells worker (`dast/thunks.ts`), with
    // its positions, which place the diagnostics.
    const dastJson = new TextEncoder().encode(
        JSON.stringify(normalizeDocumentDast(lezerToDast(doenetML))),
    );
    let state: string | undefined;
    if (savedState) {
        if (typeof savedState.coreState !== "string") {
            throw Error("The saved state has no `coreState` string.");
        }
        state = savedState.coreState;
        const info = readCoreInfo(savedState.coreInfo);
        if (typeof info.variantIndex === "number") {
            variantIndex = info.variantIndex;
        }
    }
    // Every prop computed (`prune` off), not only those a renderer reads, so
    // `readProperties` reads any of them.
    const core = new Core(dastJson, undefined, false, state, variantIndex);
    let bridge: CellsBridge;
    try {
        bridge = new CellsBridge(core, memory);
    } catch (e) {
        core.free();
        throw e;
    }
    const table = bridge.table;
    const variant = JSON.parse(core.variant_json()) as {
        index?: number;
        allPossibleVariants?: unknown[];
    } | null;
    const cid = await cidFromText(doenetML);
    const attemptNumber =
        typeof savedState?.attemptNumber === "number"
            ? savedState.attemptNumber
            : 1;
    /** The warnings a tick reported as it ran (an `<updateValue>` whose
     * write changed nothing): the core keeps only the last tick's. */
    const tickWarnings: CellsDiagnostic[] = [];
    let positions: Map<number, Position> | null = null;
    let terminated = false;

    function live() {
        if (terminated) {
            throw Error("This headless core has been terminated.");
        }
        table.sync();
    }

    /** The component an element id draws. */
    function componentOf(componentIdx: number): number {
        live();
        const c = bridge._componentById.get(componentIdx);
        if (c === undefined) {
            throw Error(`No component with index ${componentIdx}.`);
        }
        return c;
    }

    function toComponent(c: number): HeadlessComponent {
        return {
            componentIdx: bridge._idByComponent.get(c)!,
            componentType: table.componentType(c),
        };
    }

    /** A prop's value, read as the schema types it: a boolean as true or
     * false, a text as its string, a math as its text, a number as itself;
     * an array property (`isArray`, a list type, a point), or a prop of
     * several cells, as an array of them, even of one. */
    function readProp(
        c: number,
        name: string,
        { type, isArray }: PropertyType,
    ): unknown {
        // A math's value is a number when the core made it one, and else
        // the expression in its `expr` cell (ADR 0043), as its renderer
        // shows it (`mathLatex` in `./contracts.ts`).
        if (name === "value" && type === "math") {
            const [expr] = Array.from(
                core.prop_cells(c, "expr") as Uint32Array,
            );
            if (
                expr !== undefined &&
                core.cell_holds(expr) === "math" &&
                !Number.isNaN(table.value(expr))
            ) {
                return core.expr_text(expr);
            }
        }
        const cells = Array.from(core.prop_cells(c, name) as Uint32Array);
        if (cells.length === 0) return undefined;
        const one = (cell: number): unknown => {
            const v = table.value(cell);
            if (table.isMissing(cell)) return null;
            switch (core.cell_holds(cell)) {
                case "text":
                    return Number.isNaN(v) ? "" : table.string(v);
                case "math":
                    return Number.isNaN(v) ? null : core.expr_text(cell);
            }
            if (type === "boolean") return Number.isNaN(v) ? null : v !== 0;
            return v;
        };
        return cells.length === 1 &&
            !isArray &&
            !type.endsWith("List") &&
            type !== "point"
            ? one(cells[0])
            : cells.map(one);
    }

    function positionOf(node: number | undefined): Position | undefined {
        if (node === undefined) return undefined;
        if (!positions) {
            positions = new Map(
                JSON.parse(dast_positions_json(dastJson)) as [
                    number,
                    Position,
                ][],
            );
        }
        return positions.get(node);
    }

    function toRecord(d: CellsDiagnostic): DiagnosticRecord {
        const position = positionOf(d.node);
        const base = {
            message: d.message,
            code: d.code,
            ...(position ? { position } : {}),
        } as Omit<DiagnosticRecord, "type">;
        return d.kind === "accessibility"
            ? { ...base, type: "accessibility", level: d.level ?? 2 }
            : ({ ...base, type: d.kind } as DiagnosticRecord);
    }

    return {
        capabilities: {
            loadState: false,
            grading: false,
            showReference: false,
        },
        variantIndex:
            typeof variant?.index === "number" ? variant.index : variantIndex,
        numVariants: variant?.allPossibleVariants?.length ?? 1,

        async dispatchAction({ componentIdx, actionName, args = {} }) {
            const c = componentOf(componentIdx);
            // The bridge resolves the renderer action and runs the tick; an
            // action it has no entry for throws (`strict`). An action that
            // changes nothing (a text input's `updateValue`) runs no tick,
            // and the core's last tick's outcome is then an earlier
            // action's: the bridge's tick timings tell whether one ran.
            bridge.takeTimings();
            bridge.dispatch(
                {
                    component: table.componentType(c),
                    componentIdx,
                    actionName,
                    args,
                },
                { strict: true },
            );
            if (bridge.takeTimings().ticks.length === 0) {
                return { refusedChanges: [] };
            }
            const rebuildError = core.last_rebuild_error();
            if (rebuildError) {
                throw Error(
                    `The cells core refused the action "${actionName}": its rebuild failed: ${rebuildError}`,
                );
            }
            tickWarnings.push(
                ...(JSON.parse(core.last_warnings()) as CellsDiagnostic[]),
            );
            // The core reports no change it refused.
            return { refusedChanges: [] };
        },

        async resolvePath(path) {
            live();
            const written = path.startsWith("$") ? path.slice(1) : path;
            if (
                !/^[A-Za-z_][\w-]*(\[\d+\])*(\.[A-Za-z_][\w-]*(\[\d+\])*)*$/.test(
                    written,
                )
            ) {
                throw Error(
                    `"${path}" is not a path of names joined by "." with literal indices.`,
                );
            }
            const c = core.resolve_path(written);
            if (c === NONE || !bridge._idByComponent.has(c)) {
                return { status: "notFound" };
            }
            return { status: "resolved", component: toComponent(c) };
        },

        async getChildren(componentIdx) {
            const c = componentOf(componentIdx);
            return table
                .children(c)
                .flatMap((child) =>
                    "component" in child &&
                    bridge._idByComponent.has(child.component)
                        ? [toComponent(child.component)]
                        : [],
                );
        },

        async readProperties(componentIdx, propertyNames) {
            const c = componentOf(componentIdx);
            const properties = propertiesOf(table.componentType(c));
            const values: Record<string, unknown> = {};
            for (const name of propertyNames) {
                // Only a property (a public state variable, by the schema)
                // is read; the core's other props are its own.
                const property = properties.get(name);
                if (property === undefined) continue;
                const value = readProp(c, name, property);
                if (value !== undefined) values[name] = value;
            }
            return values;
        },

        async getFlatDast() {
            live();
            return bridge.flatDast() as unknown as HeadlessFlatDast;
        },

        async getAnswers() {
            throw Error(
                "getAnswers is not supported by the cells core (capabilities.grading is false): it keeps an answer's credit as last submitted, not the credit it would get if submitted now.",
            );
        },

        async getDocumentCredit() {
            throw Error(
                "getDocumentCredit is not supported by the cells core (capabilities.grading is false).",
            );
        },

        // A stub, to be replaced by the cells core's own: it accepts
        // `options.references` and ignores them.
        async showReference() {
            throw Error(
                "showReference is not supported by the cells core yet (capabilities.showReference is false).",
            );
        },

        async getDiagnostics() {
            live();
            const current = JSON.parse(
                core.diagnostics_json(),
            ) as CellsDiagnostic[];
            return [...current, ...tickWarnings].map(toRecord);
        },

        async serializeState() {
            live();
            const coreInfo: CellsCoreInfo = {
                variantIndex:
                    typeof variant?.index === "number"
                        ? variant.index
                        : variantIndex,
            };
            return {
                data_format_version: dataFormatVersion,
                cid,
                coreInfo: JSON.stringify(coreInfo),
                coreState: core.save_state(),
                attemptNumber,
            };
        },

        async terminate() {
            if (terminated) return;
            terminated = true;
            core.free();
        },
    };
}

function readCoreInfo(coreInfo: unknown): CellsCoreInfo {
    if (typeof coreInfo !== "string") return {};
    try {
        const info = JSON.parse(coreInfo);
        return typeof info === "object" && info !== null ? info : {};
    } catch {
        return {};
    }
}
