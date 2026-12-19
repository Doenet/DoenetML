/**
 * One document on the cells core, as a worker serves it (ADR 0020): the DAST
 * kept from `setSource` until the load, the bridge to the loaded core, and the
 * moves a newer one has superseded. The cells core's own worker
 * (`./worker.ts`) serves the renderer through one.
 */
import type { LocaleData } from "@doenet/i18n";
import type { DastRoot } from "@doenet/parser";
import type {
    ActionResponse,
    FlatPathPart,
    RefResolution,
} from "@doenet/doenetml-worker-rust";
import {
    type CellsBridge,
    type CellsComponentDump,
    type DisplayFlags,
    type RendererAction,
    SHOW_EVERYTHING,
} from "./bridge";
import {
    type CellsLoadOptions,
    cellsCoreGeneration,
    loadCellsDocument,
    resetCellsCore,
    takeCellsPanicMessage,
} from "./loadCellsCore";
import { DOCUMENT_BUILD_ERROR_NAME } from "../documentBuildError";
import { cellsDiagnosticRecords } from "./diagnostics";
import { answerNumbers } from "./events";
import type { DiagnosticRecord } from "@doenet/utils";
import { cellsWords, type CellsWords } from "./words";

/** Renderer actions that say where something is, not how far it moved: a
 * later one makes an earlier one that has not run yet pointless. */
const ABSOLUTE_ACTIONS = new Set([
    "move",
    "moveLine",
    "moveLineSegment",
    "moveCircle",
    "movePolygon",
    "changeBoundingBox",
    "changeValue",
]);

/** What a superseding move must match: the element, the action and which
 * parts it sets (one endpoint of a segment does not supersede the other). */
function supersedingKey(action: RendererAction): string | null {
    if (!ABSOLUTE_ACTIONS.has(action.actionName)) return null;
    const args = action.args ?? {};
    const parts = Object.keys(args)
        .sort()
        .map((key) =>
            key === "pointCoords"
                ? `pointCoords:${Object.keys(args[key]).sort().join(",")}`
                : key,
        );
    return `${action.componentIdx}:${action.actionName}:${parts.join(";")}`;
}

/** What a host is told of a document's variants (`variantInfo`). */
export type CellsVariantInfo = {
    allPossibleVariants: string[];
    generatedVariantInfo: Record<string, unknown> | null;
    baseComponentCounts: Record<string, number>;
};

/** The variant a document loaded as (`Core.variant_json`). */
export type CellsVariant = {
    index: number;
    name: string;
    seed: string;
    allPossibleVariants: string[];
    allVariantNames: string[];
    uniqueIndex: number | null;
};

export class CellsSession {
    _dast: DastRoot | undefined = undefined;
    bridge: CellsBridge | undefined = undefined;
    /** The latest ticket handed to each kind of move (`supersedingKey`). */
    _latest = new Map<string, number>();
    _tickets = 0;
    /** The instance the loaded core belongs to (`cellsCoreGeneration`). */
    _generation = -1;
    /** What `initialize` asked of every load: the variant, the state and
     * the core's host flags (`maxNumAttempts`, `autoSubmit`). */
    _load: Omit<CellsLoadOptions, "seed"> = {};
    /** The host's `readOnly` flag, set on every load. */
    _readOnly = false;
    /** Why the last load could not restore the state it was given, as the
     * core said; null when it restored it or was given none. It then
     * loaded fresh. */
    unrestorable: string | null = null;
    /** The host's display flags, which every load's bridge applies. */
    _display: DisplayFlags = SHOW_EVERYTHING;
    /** The host's locale and catalogs, from `initialize`. */
    _localeData: LocaleData | undefined = undefined;
    /** The words the latest load was given (`cellsWords`). */
    words: CellsWords | undefined = undefined;
    /** The entropy the core's view keys its opaque html ids with: one per
     * session, so a reload keeps the ids the viewer holds. */
    readonly _salt = Math.random();

    /**
     * Load as variant `variant` (ADR 0085) and restore `state`, a state
     * `saveState` returned, from the next load on. Without a variant, the
     * document loads at seed 0, as it did before there were variants.
     */
    initialize({
        readOnly = false,
        display = SHOW_EVERYTHING,
        localeData,
        ...options
    }: Omit<CellsLoadOptions, "seed" | "words"> & {
        readOnly?: boolean;
        display?: DisplayFlags;
        localeData?: LocaleData;
    }) {
        this._load = options;
        this._readOnly = readOnly;
        this._display = display;
        this._localeData = localeData;
    }

    /** The source `dast` was parsed from, which places what diagnostics
     * point at; none in a test that loads a DAST alone. */
    _source: string | undefined = undefined;

    setSource(dast: DastRoot, source?: string) {
        this.free();
        this._dast = dast;
        this._source = source;
        this._answerNumbers = undefined;
    }

    _answerNumbers: Map<number, number> | undefined = undefined;

    /** The `answerNumber` of each written `<answer>`, by DAST node
     * (`answerNumbers`); none before a source is set. */
    answerNumbers(): Map<number, number> {
        if (!this._dast) return new Map();
        return (this._answerNumbers ??= answerNumbers(this._dast));
    }

    /** Load the document and return its flat DAST; `variantIndex`
     * overrides the variant `initialize` asked for. */
    async load(variantIndex?: number) {
        if (!this._dast) {
            throw Error("Cannot return dast before setting source and flags");
        }
        this.free();
        const dast = this._dast;
        // The document's language is the root `<document lang>`, else the
        // host's; a locale change is a new load (the core's words are an
        // input of its compile).
        const words = cellsWords(dast, this._localeData);
        this.words = words;
        const options: CellsLoadOptions = {
            ...this._load,
            variant: variantIndex ?? this._load.variant,
            words: words.core,
        };
        this._loadedWith = options;
        this.unrestorable = null;
        return this._recovering(async () => {
            let bridge: CellsBridge;
            try {
                bridge = await loadCellsDocument(dast, options);
            } catch (err) {
                // A state the core cannot restore (a document changed in a
                // way it cannot follow, ADR 0017) is never applied: the
                // document loads fresh. A trap is not that.
                if (
                    options.state === undefined ||
                    err instanceof WebAssembly.RuntimeError
                ) {
                    throw err;
                }
                this.unrestorable =
                    err instanceof Error ? err.message : String(err);
                console.warn(
                    "the cells core could not restore the saved state:",
                    this.unrestorable,
                );
                bridge = await loadCellsDocument(dast, {
                    ...options,
                    state: undefined,
                });
            }
            this.bridge = bridge;
            this._generation = cellsCoreGeneration();
            if (this._readOnly) bridge.setReadOnly(true);
            bridge.autoSubmit = this._load.autoSubmit ?? false;
            bridge.display = this._display;
            bridge.words = words.bridge;
            // What the viewer is sent is the core's own flat DAST (ADR
            // 0120, step 5), its ids the bridge's, which the parity check
            // holds equal. The bridge is never asked for its own, so it
            // describes no element: it only translates renderer actions.
            const warnings = bridge.diagnostics
                .filter((d) => d.kind === "warning" || d.kind === "info")
                .map((d) => ({ type: "warning" as const, message: d.message }));
            bridge.core.view_enable(
                JSON.stringify(this._display),
                JSON.stringify(words.bridge),
                this._salt,
            );
            const root = JSON.parse(bridge.core.view_flat_dast_json()!) as {
                children: unknown[];
                elements: Record<number, unknown>;
            };
            const elements: unknown[] = [];
            for (const [id, e] of Object.entries(root.elements)) {
                elements[Number(id)] = e;
            }
            return {
                type: "root" as const,
                children: root.children,
                elements,
                warnings,
                diagnostics: this._records(bridge),
            } as unknown as ReturnType<CellsBridge["flatDast"]> & {
                diagnostics: DiagnosticRecord[];
            };
        });
    }

    /**
     * Run a call into the cells core, recovering from a trap in it: a panic
     * in wasm, which reaches here as a `RuntimeError` (`unreachable`) with
     * the panic's message recorded by the core's hook. The instance is then
     * poisoned, so the loaded core is dropped without `free` and the module
     * instantiated afresh, and the error is rethrown with the panic's
     * message, marked as the document's (`DOCUMENT_BUILD_ERROR_NAME`), so
     * the viewer shows its failure screen instead of retrying. The next
     * `setSource` and load run on the new instance.
     *
     * Any other error (a `JsError` from a document that does not load, a
     * bridge error) leaves the instance sound and is rethrown as it is.
     */
    _recovering<T>(call: () => T): T {
        this._checkInstance();
        let result: T;
        try {
            result = call();
        } catch (err) {
            this._recover(err);
        }
        if (result instanceof Promise) {
            return result.catch((err) => this._recover(err)) as T;
        }
        return result;
    }

    /**
     * Throw if the loaded core belonged to an instance another session's
     * trap dropped: the cores a worker hosts (`createCore`) share one
     * instance, and its reset ends every document in it. Its core is then
     * dropped without `free`, which would reach the new instance.
     */
    _checkInstance() {
        if (!this.bridge || this._generation === cellsCoreGeneration()) {
            return;
        }
        this.bridge = undefined;
        this._latest.clear();
        const error = new Error(
            "The cells core was restarted after another document in this worker failed; reload the document",
        );
        error.name = DOCUMENT_BUILD_ERROR_NAME;
        throw error;
    }

    _recover(err: unknown): never {
        const panic = takeCellsPanicMessage();
        if (panic === undefined && !(err instanceof WebAssembly.RuntimeError)) {
            throw err;
        }
        console.error("the cells core trapped:", panic ?? err);
        this.bridge = undefined;
        this._latest.clear();
        resetCellsCore();
        const error =
            err instanceof Error
                ? err
                : new Error(String(err ?? "unknown error"));
        error.name = DOCUMENT_BUILD_ERROR_NAME;
        if (panic) error.message = panic;
        throw error;
    }

    /**
     * Take a ticket for `action` as it arrives, before it waits behind the
     * actions ahead of it; the returned function says, once its turn comes,
     * whether it is still the latest of its kind. A drag sends a move per
     * pointer event, and the worker carries them out one at a time, so moves
     * that arrive faster than ticks would otherwise queue without bound.
     */
    claim(action: RendererAction): () => boolean {
        const key = supersedingKey(action);
        if (key === null) return () => true;
        const ticket = ++this._tickets;
        this._latest.set(key, ticket);
        return () => this._latest.get(key) === ticket;
    }

    /** Carry out a renderer action, unless a newer one superseded it while
     * it waited: then it changes nothing and is answered with no updates. */
    dispatch(action: RendererAction, current: () => boolean): ActionResponse {
        if (!this.bridge) {
            throw Error("Cannot handle action before returning dast");
        }
        if (!current()) return { payload: {} };
        const bridge = this.bridge;
        return this._recovering(() => {
            bridge.dispatch(action);
            const response = viewUpdates(bridge);
            // A read-only document changes nothing, and the element acted
            // on is sent its props again, so a renderer that moved ahead
            // of the core (a drag, a keystroke) returns to them.
            if (bridge.readOnly && !(action.componentIdx in response.payload)) {
                const root = JSON.parse(bridge.core.view_flat_dast_json()!);
                const sent = root.elements[action.componentIdx];
                if (sent && sent.type === "element") {
                    response.payload[action.componentIdx] = {
                        type: "elementUpdate",
                        changedState: { ...sent.data.props },
                    } as ActionResponse["payload"][number];
                }
            }
            return response;
        });
    }

    /** The element a path names, from the document or, with `origin` (an
     * element id), as a reference written there resolves it (#2947). */
    resolvePath(path: FlatPathPart[], origin?: number): RefResolution {
        if (!this.bridge) {
            throw Error("Cannot resolve a path before returning dast");
        }
        const name = path
            .map(
                (part) =>
                    part.name +
                    part.index.map((i) => `[${i.value.join("")}]`).join(""),
            )
            .join(".");
        const bridge = this.bridge;
        const nodeIdx = this._recovering(() =>
            bridge.resolveName(name, origin),
        );
        return {
            nodeIdx,
            nodesInResolvedPath: [],
            unresolvedPath: nodeIdx === -1 ? path : null,
            originalPath: path,
        };
    }

    /** The loaded document's state, which `initialize` restores in a
     * later load: every essential cell that differs from its default. */
    saveState(): string | undefined {
        const bridge = this.bridge;
        if (!bridge) return undefined;
        return this._recovering(() => bridge.core.save_state());
    }

    /**
     * The document's diagnostics as a viewer's records (ADR 0013): the
     * load's, which depend on the source alone, and the last tick's failed
     * rebuild, at the input whose change it refused, until the next tick
     * (#3042).
     */
    diagnostics(): DiagnosticRecord[] {
        const bridge = this.bridge;
        if (!bridge) return [];
        return this._records(bridge);
    }

    _records(bridge: CellsBridge): DiagnosticRecord[] {
        const failure = bridge.rebuildFailure?.diagnostic;
        return cellsDiagnosticRecords(
            failure ? [...bridge.diagnostics, failure] : bridge.diagnostics,
            this._dast,
            this._source,
        );
    }

    /** The document's credit and each answer's (`CellsBridge.credits`). */
    credits(): { score: number; answerCredits: number[] } | undefined {
        const bridge = this.bridge;
        if (!bridge) return undefined;
        return this._recovering(() => bridge.credits());
    }

    /** The options the document last loaded with, for a second load of
     * it (`allStateVariables`). */
    _loadedWith: CellsLoadOptions = {};

    /**
     * Every component's props, for a developer (`CellsBridge.stateVariables`,
     * #2948). The loaded document computes only what a renderer or a
     * grader reads; with `unpruned`, a second core loads the document with
     * every prop computed, at the state the loaded one is in, and is freed
     * after: the loaded document is left as it is.
     */
    async allStateVariables(
        unpruned = false,
    ): Promise<Record<number, CellsComponentDump>> {
        const bridge = this.bridge;
        const dast = this._dast;
        if (!bridge || !dast) return {};
        if (!unpruned) return this._recovering(() => bridge.stateVariables());
        const state = this.saveState();
        return this._recovering(async () => {
            const full = await loadCellsDocument(dast, {
                ...this._loadedWith,
                state,
                prune: false,
            });
            try {
                return full.stateVariables();
            } finally {
                full.core.free();
            }
        });
    }

    /**
     * What a host is told of the loaded document's variants (ADR 0085):
     * every variant it may be, whether or not it loaded as one; what its
     * variant components picked, as the current core's
     * `generatedVariantInfo` (`null` at a seed, or where the core does not
     * report a component's picks yet); and how many of each type of
     * component the document holds at its top level
     * (`baseComponentCounts`), by the cells core's types: a `<problem>` or
     * a `<part>` counts as a `section`, a `<feedback>` as a
     * `conditionalContent` and a copy as what it copies, where the
     * JavaScript worker counts `problem`, `part`, `feedback` and `_ref`.
     */
    variantInfo(): CellsVariantInfo | null {
        const bridge = this.bridge;
        if (!bridge) return null;
        return this._recovering(() => {
            const core = bridge.core;
            const { allPossibleVariants } = JSON.parse(
                core.all_possible_variants_json(),
            );
            const baseComponentCounts: Record<string, number> = {};
            for (const child of bridge.table.children(bridge.table.root())) {
                if (!("component" in child)) continue;
                const tag = bridge.table.tag(child.component);
                baseComponentCounts[tag] = (baseComponentCounts[tag] ?? 0) + 1;
            }
            return {
                allPossibleVariants,
                generatedVariantInfo: JSON.parse(core.generated_variant_json()),
                baseComponentCounts,
            };
        });
    }

    /** The variant the document loaded as (ADR 0085), `null` for a load
     * at a seed. */
    variant(): CellsVariant | null {
        const bridge = this.bridge;
        if (!bridge) return null;
        return this._recovering(() => JSON.parse(bridge.core.variant_json()));
    }

    submitAllAnswers(): ActionResponse | undefined {
        const bridge = this.bridge;
        if (!bridge) return undefined;
        return this._recovering(() => {
            bridge.submitAllAnswers();
            return viewUpdates(bridge);
        });
    }

    /** For the benchmark: where the load and the ticks since the last call
     * spent their time. */
    timings() {
        return this.bridge?.takeTimings() ?? null;
    }

    /** Free the loaded core, if any. */
    free() {
        if (this._generation === cellsCoreGeneration()) {
            this.bridge?.core.free();
        }
        this.bridge = undefined;
        this._latest.clear();
    }
}

/** What the ticks since the last call changed in the core's flat DAST
 * (ADR 0120, step 5), as the viewer takes a renderer action's updates. */
function viewUpdates(bridge: CellsBridge): ActionResponse {
    const json = bridge.core.view_take_diff_json();
    const payload: ActionResponse["payload"] = {};
    if (!json) return { payload };
    const diff = JSON.parse(json) as { elements: Record<number, object> };
    for (const [id, update] of Object.entries(diff.elements)) {
        payload[Number(id)] = {
            type: "elementUpdate",
            ...update,
        } as ActionResponse["payload"][number];
    }
    return { payload };
}
