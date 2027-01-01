/**
 * One document on the cells core, as a worker serves it (ADR 0020): a
 * consumer of the core API's document (ADR 0120, migration step 6). It keeps
 * the DAST from `setSource` until the load, the moves a newer one has
 * superseded, and what a worker does around the document that the API does
 * not: renderer actions translated for the prototype until it makes property
 * requests (step 9), and a trap's recovery. The cells core's own worker
 * (`./worker.ts`) serves the renderer through one.
 */
import type { LocaleData } from "@doenet/i18n";
import { missingFileError } from "../missingFileError";
import { resolveWasmInput } from "../wasmLoading";
import { CELLS_WASM_FILE_NAME } from "../../../doenetml-core/src/cells/bridge/loadCellsCore";
import type { DastRoot } from "@doenet/parser";
import type {
    ActionResponse,
    FlatPathPart,
    RefResolution,
} from "@doenet/doenetml-worker-rust";
import type { FlatDastRootWithErrors } from "../CoreWorker";
import type { DiagnosticRecord, ReaderStyleOverrides } from "@doenet/utils";
import type { Update, Flags, Tree } from "../../../doenetml-core/src/index";
import { flatDastTree, flatDastUpdates } from "./flatDast";
import {
    CellsDocument,
    FATAL_PREFIX,
} from "../../../doenetml-core/src/cells/document";
import {
    type CellsCoreHandle,
    cellsCoreHandle,
} from "../../../doenetml-core/src/cells/handle";
import {
    type CellsBridge,
    type CellsComponentDump,
    type DisplayFlags,
    type ForceFlags,
    type RendererAction,
    SHOW_EVERYTHING,
} from "../../../doenetml-core/src/cells/bridge/bridge";
import {
    type CellsLoadOptions,
    cellsCoreGeneration,
    cellsCoreReady,
    loadCellsDocument,
} from "../../../doenetml-core/src/cells/bridge/loadCellsCore";
import { DOCUMENT_BUILD_ERROR_NAME } from "../documentBuildError";
import { answerNumbers } from "../../../doenetml-core/src/cells/bridge/events";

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

/** How many ticks' timings are kept until `timings` takes them. */
const TICK_TIMINGS_KEPT = 1000;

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

/** The cells core, instantiated once per worker: every document a worker
 * hosts shares its one instance. The worker takes a DAST, so its documents
 * have no parser (`CellsDocument._parse`). */
let handlePromise: Promise<CellsCoreHandle> | undefined;
/** The compiled module a host handed this worker (`provideCellsWasmModule`),
 * which saves each worker compiling the wasm on its own. */
let providedModule: WebAssembly.Module | undefined;
export function theCore(): Promise<CellsCoreHandle> {
    // The module the host compiled, when it gave one; else the wasm beside
    // the worker's script, found as the Rust core's is
    // (`../wasmLoading.ts`), when nothing loaded it first.
    return (handlePromise ??= cellsCoreHandle(
        async () =>
            providedModule ??
            resolveWasmInput(CELLS_WASM_FILE_NAME).catch((e) => {
                throw missingFileError(e);
            }),
    ));
}

/**
 * Instantiate the cells core from `module`, compiled once by the host for
 * all its workers (`compileCellsWasm`), instead of fetching and compiling
 * the wasm in this worker. Taken only before the core is first
 * instantiated; false when it came too late, and the worker goes on with
 * its own.
 */
export function provideCellsWasmModule(module: WebAssembly.Module): boolean {
    if (handlePromise) return false;
    providedModule = module;
    return true;
}

/** What the document refused in a call, as a renderer shows it: a passing
 * note at the element (step D), never an error box or a diagnostic. */
export type RefusalNote = {
    /** The element, as the tree numbers it; absent for none. */
    component?: number;
    code: string;
    message: string;
    reason: string;
};

/** A renderer action's response from the cells worker: the worker
 * interface's, with what the call refused, and how long until the document
 * next needs the time (`DocumentClock`), in ms, null for not at all: the
 * viewer calls `advanceClock` then. */
export type CellsActionResponse = ActionResponse & {
    refusedRequests?: RefusalNote[];
    wakeIn?: number | null;
};

/** A call's changes to the tree as a renderer action's updates, in the
 * worker interface's flat DAST (`./flatDast`), and what it refused. */
export function actionResponse(result: Update): CellsActionResponse {
    const payload: ActionResponse["payload"] = {};
    for (const [id, update] of Object.entries(flatDastUpdates(result.tree))) {
        payload[Number(id)] = {
            type: "elementUpdate",
            ...update,
        } as ActionResponse["payload"][number];
    }
    const refused = (result.refusedRequests ?? []).flatMap((r) =>
        r.message
            ? [
                  {
                      ...(r.component >= 0 ? { component: r.component } : {}),
                      code: r.code ?? "",
                      message: r.message,
                      reason: r.reason,
                  },
              ]
            : [],
    );
    return refused.length ? { payload, refusedRequests: refused } : { payload };
}

export class CellsSession {
    _dast: DastRoot | undefined = undefined;
    /** The loaded document, through the core API. */
    doc: CellsDocument | undefined = undefined;
    /** The latest ticket handed to each kind of move (`supersedingKey`). */
    _latest = new Map<string, number>();
    _tickets = 0;
    /** What `initialize` asked of every load: the variant, the state and
     * the attempt's options (`maxNumAttempts`, `autoSubmit`). */
    _load: Omit<CellsLoadOptions, "seed" | "words"> = {};
    /** The host's `readOnly` flag, set on every load. */
    _readOnly = false;
    /** Why the last load could not restore the state it was given, as the
     * core said; null when it restored it or was given none. It then
     * loaded fresh. */
    unrestorable: string | null = null;
    /** The host's display flags. */
    _display: DisplayFlags = SHOW_EVERYTHING;
    /** The host's locale and catalogs, from `initialize`. */
    _localeData: LocaleData | undefined = undefined;
    /** The reader's style overrides (`DoenetML`'s `styleOverrides`), from
     * `initialize` or `setStyleOverrides`, set on every load. */
    _styleOverrides: ReaderStyleOverrides | null = null;

    /**
     * Load as variant `variant` (ADR 0085) and restore `state`, a state
     * `saveState` returned, from the next load on.
     */
    initialize({
        readOnly = false,
        display = SHOW_EVERYTHING,
        force = {},
        localeData,
        styleOverrides = null,
        ...options
    }: Omit<CellsLoadOptions, "seed" | "words"> & {
        readOnly?: boolean;
        display?: DisplayFlags;
        /** The JavaScript viewer's `force*` props (`ForceFlags`). */
        force?: ForceFlags;
        localeData?: LocaleData;
        styleOverrides?: ReaderStyleOverrides | null;
    }) {
        this._load = options;
        this._readOnly = readOnly;
        this._display = display;
        this._force = force;
        this._localeData = localeData;
        this._styleOverrides = styleOverrides;
    }

    /** The JavaScript viewer's `force*` props the document draws by. */
    _force: ForceFlags = {};

    /** The source `dast` was parsed from, which places what diagnostics
     * point at. */
    _source = "";

    setSource(dast: DastRoot, source?: string) {
        this.free();
        this._dast = dast;
        this._source = source ?? "";
        this._answerNumbers = undefined;
    }

    _answerNumbers: Map<number, number> | undefined = undefined;

    /** The `answerNumber` of each written `<answer>`, by DAST node
     * (`answerNumbers`); none before a source is set. */
    answerNumbers(): Map<number, number> {
        if (!this._dast) return new Map();
        return (this._answerNumbers ??= answerNumbers(this._dast));
    }

    /** The bridge inside the loaded document, which translates renderer
     * actions and reads what the API does not offer yet (a developer's
     * dump, the benchmark's timings, a variant's picks). */
    get bridge(): CellsBridge | undefined {
        return this.doc?._bridge;
    }

    /** The flags the API's document takes, from the host's. */
    _flags(): Flags {
        return {
            ...this._display,
            solutionDisplayMode: this._display
                .solutionDisplayMode as Flags["solutionDisplayMode"],
            readOnly: this._readOnly,
        };
    }

    /** Load the document and return its flat DAST; `variantIndex`
     * overrides the variant `initialize` asked for. */
    async load(variantIndex?: number) {
        if (!this._dast) {
            throw Error("Cannot return dast before setting source and flags");
        }
        this.free();
        const dast = this._dast;
        const handle = await theCore();
        // After a trap, the instance its reset makes (`resetCellsCore`):
        // the next document loads in it, however soon it comes.
        await cellsCoreReady();
        this._checkInstance();
        const doc = new CellsDocument(handle, true);
        doc.setForceFlags(this._force);
        doc.setInitializeCounters(this._load.initializeCounters);
        // Set before the load, which draws with them.
        if (this._styleOverrides) doc.setStyleOverrides(this._styleOverrides);
        this.unrestorable = null;
        const result = doc._loadDast(
            dast,
            {
                source: this._source,
                flags: this._flags(),
                locale: this._localeData,
                variantIndex: variantIndex ?? this._load.variant,
                attempt: {
                    ...(this._load.maxNumAttempts !== undefined
                        ? { maxNumAttempts: this._load.maxNumAttempts }
                        : {}),
                    autoSubmit: this._load.autoSubmit ?? false,
                },
            },
            this._load.state,
        );
        this._throwIfFailed(result);
        this.doc = doc;
        this.loadResult = result;
        this._generation = cellsCoreGeneration();
        // A state the core cannot restore (a document changed in a way it
        // cannot follow, ADR 0017) is never applied: the document loaded
        // fresh.
        this.unrestorable = doc._unrestorable ?? null;
        if (this.unrestorable !== null) {
            console.warn(
                "the cells core could not restore the saved state:",
                this.unrestorable,
            );
        }
        const described = performance.now();
        const root = flatDastTree(doc.getTree());
        // The benchmark's column for the flat DAST the load sends.
        const bridge = doc._bridge;
        if (bridge) bridge.loadTiming.bridge += performance.now() - described;
        const elements: FlatDastRootWithErrors["elements"] = [];
        for (const [id, e] of Object.entries(root.elements)) {
            elements[Number(id)] =
                e as FlatDastRootWithErrors["elements"][number];
        }
        const diagnostics = this.diagnostics();
        return {
            type: "root" as const,
            children: root.children as FlatDastRootWithErrors["children"],
            elements,
            warnings: diagnostics
                .filter((d) => d.type === "warning" || d.type === "info")
                .map((d) => ({ type: "warning" as const, message: d.message })),
            diagnostics,
        };
    }

    /** The loaded document's tree, as the API returns it. */
    tree(): Tree {
        return this._loaded("read the tree").getTree();
    }

    /** What the last load returned. */
    loadResult: Update | undefined = undefined;

    /** A call on the loaded document (ADR 0120's verbs and requests), its
     * fatal result thrown as `_throwIfFailed` throws it. */
    call(what: string, act: (doc: CellsDocument) => Update): Update {
        const result = act(this._loaded(what));
        this._throwIfFailed(result, { load: false });
        return result;
    }

    /** The instance the loaded document belongs to (`cellsCoreGeneration`). */
    _generation = -1;

    /**
     * A call's result as the worker answers it: a fatal one (a trap in the
     * core, after which the API's document refuses every call until a
     * load) is thrown, marked as the document's
     * (`DOCUMENT_BUILD_ERROR_NAME`), so the viewer shows its failure
     * screen instead of retrying; so is a load that failed. A refused call
     * otherwise changes nothing and is answered as it is.
     */
    _throwIfFailed(result: Update, { load = true } = {}) {
        if (result.ok) return;
        const message =
            result.failure?.message ??
            result.diagnostics?.find((d) => d.type === "error")?.message ??
            "the cells core refused the call";
        const fatal = message.startsWith(FATAL_PREFIX);
        if (!fatal && !load) return;
        if (fatal) {
            console.error("the cells core trapped:", message);
            this.doc = undefined;
            this._latest.clear();
        }
        const error = new Error(message);
        if (fatal) error.name = DOCUMENT_BUILD_ERROR_NAME;
        throw error;
    }

    /**
     * Throw if the loaded document belonged to an instance another
     * session's trap dropped: the documents a worker hosts (`createCore`)
     * share one instance, and its reset ends every document in it.
     */
    _checkInstance() {
        if (!this.doc || this._generation === cellsCoreGeneration()) {
            return;
        }
        this.doc = undefined;
        this._latest.clear();
        const error = new Error(
            "The cells core was restarted after another document in this worker failed; reload the document",
        );
        error.name = DOCUMENT_BUILD_ERROR_NAME;
        throw error;
    }

    _loaded(what: string): CellsDocument {
        this._checkInstance();
        if (!this.doc) throw Error(`Cannot ${what} before returning dast`);
        return this.doc;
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
     * it waited: then it changes nothing and is answered with no updates.
     * The call's result comes too, for what the worker reports of it. */
    dispatch(
        action: RendererAction,
        current: () => boolean,
    ): { response: CellsActionResponse; result: Update | undefined } {
        const doc = this._loaded("handle an action");
        if (!current()) return { response: { payload: {} }, result: undefined };
        doc._lastTickTiming = undefined;
        const result = doc._rendererAction(action);
        this._throwIfFailed(result, { load: false });
        if (doc._lastTickTiming) {
            this._tickTimings.push(doc._lastTickTiming);
            if (this._tickTimings.length > TICK_TIMINGS_KEPT) {
                this._tickTimings.shift();
            }
        }
        const response = actionResponse(result);
        // A read-only document changes nothing, and the element acted on is
        // sent its props again, so a renderer that moved ahead of the core
        // (a drag, a keystroke) returns to them.
        if (this._readOnly && !(action.componentIdx in response.payload)) {
            const sent = doc.getTree().elements[action.componentIdx];
            if (sent && sent.kind === "component") {
                response.payload[action.componentIdx] = {
                    type: "elementUpdate",
                    changedState: { ...sent.properties },
                } as ActionResponse["payload"][number];
            }
        }
        return { response, result };
    }

    /** The element a path names, from the document or, with `origin` (an
     * element id), as a reference written there resolves it (#2947). */
    resolvePath(path: FlatPathPart[], origin?: number): RefResolution {
        const doc = this._loaded("resolve a path");
        const resolved = doc.resolvePath(
            path.map((part) => ({
                name: part.name,
                index: part.index.map((i) => i.value.join("")),
            })),
            origin,
        );
        const nodeIdx =
            resolved.status === "resolved" ? resolved.component.component : -1;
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
        if (!this.doc) return undefined;
        return this._loaded("save").snapshot().state;
    }

    /**
     * The document's diagnostics as a viewer's records (ADR 0013): the
     * load's, which depend on the source alone, and the last tick's failed
     * rebuild, at the input whose change it refused, until the next tick
     * (#3042).
     */
    diagnostics(): DiagnosticRecord[] {
        if (!this.doc) return [];
        return this._loaded("read diagnostics").getDiagnostics() as
            DiagnosticRecord[] | never;
    }

    /** The document's credit and each answer's, in the answers' order:
     * read from the bridge's credit cells, not through `getAnswers`, whose
     * answers carry their paths and positions, which a state report at
     * every submission does not need (600 answers' paths on a textbook
     * cost an Enter 50 ms). */
    credits(): { score: number; answerCredits: number[] } | undefined {
        if (!this.doc) return undefined;
        this._loaded("read credit");
        const bridge = this.bridge;
        if (!bridge) return undefined;
        return bridge.credits();
    }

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
        if (!unpruned) return bridge.stateVariables();
        const full = await loadCellsDocument(dast, {
            ...this._load,
            variant: this.doc!.variant.index,
            state: this.saveState(),
            prune: false,
        });
        try {
            return full.stateVariables();
        } finally {
            full.core.free();
        }
    }

    /**
     * What a host is told of the loaded document's variants (ADR 0085):
     * every variant it may be, whether or not it loaded as one; what its
     * variant components picked, as the current core's
     * `generatedVariantInfo` (`null` at a seed, or where the core does not
     * report a component's picks yet); and how many of each type of
     * component the document holds at its top level
     * (`baseComponentCounts`), by the cells core's types.
     */
    variantInfo(): CellsVariantInfo | null {
        const bridge = this.bridge;
        if (!bridge) return null;
        const core = bridge.core;
        const { allPossibleVariants } = JSON.parse(
            core.all_possible_variants_json(),
        );
        const baseComponentCounts: Record<string, number> = {};
        bridge.table.sync();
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
    }

    /** The variant the document loaded as (ADR 0085), `null` for a load
     * at a seed. */
    variant(): CellsVariant | null {
        const bridge = this.bridge;
        if (!bridge) return null;
        return JSON.parse(bridge.core.variant_json());
    }

    /**
     * The reader's style overrides changed (`null` for none): the loaded
     * document draws with them at once, as `DoenetViewer`'s core takes its
     * `setStyleOverrides`, and every later load does too. The updates are
     * an action's.
     */
    setStyleOverrides(overrides: ReaderStyleOverrides | null): ActionResponse {
        this._styleOverrides = overrides;
        if (!this.doc) return { payload: {} };
        const result = this._loaded(
            "set the style overrides",
        ).setStyleOverrides(overrides);
        this._throwIfFailed(result, { load: false });
        return actionResponse(result);
    }

    /** Submit every answer, one tick each. */
    submitAllAnswers():
        { response: ActionResponse; result: Update } | undefined {
        if (!this.doc) return undefined;
        const result = this._loaded("submit").submit();
        this._throwIfFailed(result, { load: false });
        return { response: actionResponse(result), result };
    }

    /** For the benchmark: where the load and the ticks since the last call
     * spent their time. */
    timings() {
        const bridge = this.bridge;
        if (!bridge) return null;
        const ticks = this._tickTimings;
        this._tickTimings = [];
        return { load: bridge.loadTiming, ticks };
    }

    /** The latest renderer actions' timings that ticked, for `timings`. */
    _tickTimings: { core: number; bridge: number }[] = [];

    /** Free the loaded document, if any. */
    free() {
        if (this.doc && this._generation === cellsCoreGeneration()) {
            this.doc.dispose();
        }
        this.doc = undefined;
        this._latest.clear();
    }
}
