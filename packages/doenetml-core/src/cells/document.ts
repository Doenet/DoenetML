/**
 * The cells core's document behind the core API (ADR 0120, migration step 3).
 *
 * It is today's cells bridge and the document parts of the cells worker's
 * session, behind synchronous calls that each return a `CallResult`. The
 * bridge, the loader, the diagnostics, the words and the saved state are
 * imported from `doenetml-worker/src/cells`, never copied, until the
 * cut-over moves them here (ADR 0120, "While both exist").
 *
 * This part of step 3 has the load, the reads, the state and the host's
 * calls. The verbs, credit and property requests (`request`, `submit`,
 * `trigger`, `revealSolution`, `grantSolutionView`, `getAnswers`,
 * `getDocumentCredit`) and time (`setTime`) come in the next parts.
 */
import { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import {
    expandExternalReferencesSync,
    lezerToDast,
    normalizeDocumentDast,
    type DastRoot,
} from "@doenet/parser";
import { savedStateMismatch } from "@doenet/utils/saved-state";
import { defaultFlags } from "@doenet/utils";
import type { DiagnosticRecord as UtilsDiagnosticRecord } from "@doenet/utils";
import { CellsBridge } from "../../../doenetml-worker/src/cells/bridge";
import { cellsDiagnosticRecords } from "../../../doenetml-worker/src/cells/diagnostics";
import {
    loadCellsDocumentNow,
    type CellsLoadOptions,
} from "../../../doenetml-worker/src/cells/loadCellsCore";
import {
    propertiesOf,
    readProperty,
} from "../../../doenetml-worker/src/cells/properties";
import { stateReport } from "../../../doenetml-worker/src/cells/stateReport";
import { NONE } from "../../../doenetml-worker/src/cells/table";
import { cellsWords } from "../../../doenetml-worker/src/cells/words";
import type {
    Attempt,
    CallResult,
    ComponentIdx,
    DiagnosticRecord,
    DocumentAnswer,
    DocumentComponent,
    DocumentCredit,
    DocumentStructure,
    DoenetDocument,
    ExternalReference,
    FlatDastContent,
    FlatDastDiff,
    FlatDastElement,
    FlatDastRoot,
    FlatPath,
    Flags,
    LoadInput,
    LocaleData,
    PathResolution,
    PropChange,
    SavedState,
    Variant,
} from "../index";
import type { CellsCoreHandle } from "./core";

/** The flags a document loads with when its input sets none: the viewer's
 * defaults, so every consumer loads alike. */
const DEFAULT_FLAGS: Required<
    Pick<
        Flags,
        | "showCorrectness"
        | "showFeedback"
        | "showHints"
        | "solutionDisplayMode"
        | "readOnly"
    >
> = {
    showCorrectness: defaultFlags.showCorrectness,
    showFeedback: defaultFlags.showFeedback,
    showHints: defaultFlags.showHints,
    solutionDisplayMode: defaultFlags.solutionDisplayMode,
    readOnly: defaultFlags.readOnly,
};

/** Every consumer loads the first variant when it names none. */
const DEFAULT_VARIANT = 1;

/** An element as the cells bridge sends it. */
type BridgeElement =
    | {
          type: "element";
          name: string;
          children: FlatDastContent[];
          data: { id: number; props?: Record<string, unknown> };
      }
    | {
          type: "error";
          message: string;
          error_type?: "error" | "warning";
          children?: FlatDastContent[];
          data: { id: number };
      };

/** A call refused before it reached the core, with why. */
function refused(message: string): CallResult {
    return {
        ok: false,
        requests: [],
        stateChanged: false,
        refusedChanges: [],
        diagnostics: [{ type: "error", message }],
    };
}

/** Whether `err` is a panic in the cells core: a trap reaching here as a
 * `RuntimeError`, or one whose message the core's hook recorded. */
function isPanic(err: unknown, panicMessage: string | undefined): boolean {
    return (
        panicMessage !== undefined || err instanceof WebAssembly.RuntimeError
    );
}

export class CellsDocument implements DoenetDocument {
    readonly _core: CellsCoreHandle;
    readonly _render: boolean;
    _bridge: CellsBridge | undefined;
    _dast: DastRoot | undefined;
    _source: string | undefined;
    _flags: Flags = {};
    _attempt: Attempt = {};
    _locale: LocaleData | undefined;
    _variantIndex = DEFAULT_VARIANT;
    _externals: Record<string, string> = {};
    /** The core's generation the document was loaded under. */
    _generation = -1;
    /** Each element as last returned in a diff, as JSON, by id. */
    _sent = new Map<number, string>();
    _sentRoot = "";
    /** The diagnostics as last returned, as JSON. */
    _sentDiagnostics = "";
    /** The fatal result every call returns until the next load. */
    _fatal: CallResult | undefined;
    /** Why the last load could not restore the state it was given. */
    _unrestorable: string | undefined;

    constructor(core: CellsCoreHandle, render: boolean) {
        this._core = core;
        this._render = render;
    }

    // --- Changes --------------------------------------------------------

    load(input: LoadInput): CallResult {
        this._fatal = undefined;
        const unsupported = this._unsupportedFlags(input.flags ?? {});
        if (unsupported) return refused(unsupported);
        this._source = input.source;
        this._externals = { ...(input.externals ?? {}) };
        this._flags = { ...(input.flags ?? {}) };
        this._attempt = { ...(input.attempt ?? {}) };
        this._locale = input.locale;
        this._variantIndex = input.variantIndex ?? DEFAULT_VARIANT;
        // The source, parsed and normalized as the viewer does, with each
        // external reference the caller supplied expanded.
        const { dast, missing } = expandExternalReferencesSync(
            lezerToDast(input.source),
            this._externals,
        );
        this._dast = normalizeDocumentDast(dast);
        let state: string | undefined;
        let stateDiagnostic: DiagnosticRecord | undefined;
        if (input.savedState !== undefined) {
            const why = this._stateMismatch(input.savedState);
            if (why) {
                stateDiagnostic = {
                    type: "warning",
                    message: `The saved state was not restored: ${why}.`,
                };
            } else {
                state = input.savedState.state;
            }
        }
        // Each element is new to the viewer.
        this._sent.clear();
        this._sentRoot = "";
        this._sentDiagnostics = "";
        const loaded = this._run(() => this._loadDocument(state));
        if (loaded) return loaded;
        const result = this._result({ alwaysDiagnostics: true });
        if (stateDiagnostic || this._unrestorable) {
            result.diagnostics = [
                ...(stateDiagnostic ? [stateDiagnostic] : []),
                ...(this._unrestorable
                    ? [
                          {
                              type: "warning" as const,
                              message: `The saved state could not be restored, so the document loaded fresh: ${this._unrestorable}`,
                          },
                      ]
                    : []),
                ...(result.diagnostics ?? []),
            ];
        }
        if (missing.length > 0) {
            result.unresolvedExternals = missing.map(
                ({ uri, position }): ExternalReference => ({
                    uri,
                    ...(position ? { position } : {}),
                }),
            );
        }
        return result;
    }

    setFlags(flags: Flags): CallResult {
        if (this._fatal) return this._fatal;
        const unsupported = this._unsupportedFlags(flags);
        if (unsupported) return refused(unsupported);
        const bridge = this._loaded();
        const before = JSON.stringify(this._display());
        this._flags = { ...this._flags, ...stripUndefined(flags) };
        if (JSON.stringify(this._display()) !== before) {
            // The bridge withholds what the display flags hide as it
            // computes each element, so a change of them is a new load, at
            // the state the document is in.
            return this._reload(bridge.core.save_state());
        }
        const failed = this._run(() => this._applyFlags(bridge));
        return failed ?? this._result();
    }

    setLocale(locale: LocaleData): CallResult {
        if (this._fatal) return this._fatal;
        const bridge = this._loaded();
        this._locale = locale;
        // The core's words are an input of its compile, so a new locale is
        // a new load, at the state the document is in.
        return this._reload(bridge.core.save_state());
    }

    setVariant(variantIndex: number): CallResult {
        if (this._fatal) return this._fatal;
        this._loaded();
        this._variantIndex = variantIndex;
        return this._reload(undefined);
    }

    loadState(savedState: SavedState): CallResult {
        if (this._fatal) return this._fatal;
        this._loaded();
        const why = this._stateMismatch(savedState);
        if (why) return refused(`The saved state was not restored: ${why}.`);
        this._variantIndex = savedState.variantIndex;
        if (savedState.attempt) this._attempt = { ...savedState.attempt };
        return this._reload(savedState.state, { refuseUnrestorable: true });
    }

    request(_changes: PropChange[]): CallResult {
        return notYet("request", "3c+3d");
    }

    submit(_answer?: ComponentIdx): CallResult {
        return notYet("submit", "3c+3d");
    }

    trigger(_componentIdx: ComponentIdx): CallResult {
        return notYet("trigger", "3c+3d");
    }

    revealSolution(_componentIdx: ComponentIdx): CallResult {
        return notYet("revealSolution", "3c+3d");
    }

    grantSolutionView(_componentIdx: ComponentIdx): CallResult {
        return notYet("grantSolutionView", "3c+3d");
    }

    setTime(_now: number): CallResult {
        return notYet("setTime", "3f");
    }

    // --- Reads ----------------------------------------------------------

    get variant(): Variant {
        const bridge = this._loaded();
        const v = JSON.parse(bridge.core.variant_json()) as {
            index?: number;
            name?: string;
            allPossibleVariants?: unknown[];
        } | null;
        return {
            index: v?.index ?? this._variantIndex,
            count: v?.allPossibleVariants?.length ?? 1,
            ...(v?.name ? { name: v.name } : {}),
        };
    }

    getFlatDast(): FlatDastRoot {
        const bridge = this._loaded();
        const flat = bridge.flatDast();
        const elements: Record<ComponentIdx, FlatDastElement> = {};
        for (const element of flat.elements) {
            if (element) {
                const e = toApiElement(element as unknown as BridgeElement);
                elements[e.data.id] = e;
            }
        }
        return { children: flat.children as FlatDastContent[], elements };
    }

    resolvePath(
        path: string | FlatPath,
        origin?: ComponentIdx,
    ): PathResolution {
        const bridge = this._loaded();
        const written =
            typeof path === "string"
                ? path.startsWith("$")
                    ? path.slice(1)
                    : path
                : path
                      .map(
                          (part) =>
                              part.name +
                              (part.index ?? []).map((i) => `[${i}]`).join(""),
                      )
                      .join(".");
        const id = bridge.resolveName(written, origin);
        if (id === -1) return { status: "notFound" };
        return { status: "resolved", component: this._component(bridge, id) };
    }

    getChildren(componentIdx: ComponentIdx): DocumentComponent[] {
        const bridge = this._loaded();
        bridge.table.sync();
        const c = this._componentOf(bridge, componentIdx);
        return bridge.table
            .children(c)
            .flatMap((child) =>
                "component" in child &&
                bridge._idByComponent.has(child.component)
                    ? [
                          this._component(
                              bridge,
                              bridge._idByComponent.get(child.component)!,
                          ),
                      ]
                    : [],
            );
    }

    readProperties(
        componentIdx: ComponentIdx,
        names: string[],
    ): Record<string, unknown> {
        const bridge = this._loaded();
        bridge.table.sync();
        const c = this._componentOf(bridge, componentIdx);
        const properties = propertiesOf(bridge.table.componentType(c));
        const values: Record<string, unknown> = {};
        const pruned: string[] = [];
        for (const name of names) {
            // Only a public property, by the schema, is read.
            const property = properties.get(name);
            if (property === undefined) continue;
            // A document that renders computes only what its renderers and
            // graders read: a property nothing reads is not computed, and is
            // refused rather than read stale.
            if (this._render && !this._computed(bridge, c, name)) {
                pruned.push(name);
                continue;
            }
            const value = readProperty(
                bridge.core,
                bridge.table,
                c,
                name,
                property,
            );
            if (value !== undefined) values[name] = value;
        }
        if (pruned.length > 0) {
            throw Error(
                `This document renders, so it computes only what its renderers and graders read (it is pruned), and ${pruned.map((n) => `\`${n}\``).join(", ")} of component ${componentIdx} ${pruned.length === 1 ? "is" : "are"} not computed. Read ${pruned.length === 1 ? "it" : "them"} on a document made with \`render: false\`, which computes every property.`,
            );
        }
        return values;
    }

    /** Whether the core computes every cell a property is read from: on a
     * pruned document, a cell nothing reads is left as it was built. */
    _computed(bridge: CellsBridge, c: number, name: string): boolean {
        const cells = [
            ...Array.from(bridge.core.prop_cells(c, name) as Uint32Array),
            // A math's value is read from its expression when it has one.
            ...(name === "value"
                ? Array.from(bridge.core.prop_cells(c, "expr") as Uint32Array)
                : []),
        ];
        return cells.every((cell) => bridge.core.is_live(cell));
    }

    getAnswers(): DocumentAnswer[] {
        throw notYetError("getAnswers", "3c+3d");
    }

    getDocumentCredit(): DocumentCredit {
        throw notYetError("getDocumentCredit", "3c+3d");
    }

    getDiagnostics(): DiagnosticRecord[] {
        return this._diagnostics(this._loaded());
    }

    getDocumentStructure(): DocumentStructure {
        const bridge = this._loaded();
        const { allPossibleVariants } = JSON.parse(
            bridge.core.all_possible_variants_json(),
        );
        const baseComponentCounts: Record<string, number> = {};
        for (const child of bridge.table.children(bridge.table.root())) {
            if (!("component" in child)) continue;
            const tag = bridge.table.tag(child.component);
            baseComponentCounts[tag] = (baseComponentCounts[tag] ?? 0) + 1;
        }
        return { allPossibleVariants, baseComponentCounts };
    }

    saveState(): SavedState {
        const bridge = this._loaded();
        const state = bridge.core.save_state();
        // The cells worker's report, for its version and release, in the
        // envelope every core writes.
        const report = stateReport(state, {}, false);
        return {
            data_format_version: report.data_format_version,
            coreKind: report.coreKind,
            release: report.release,
            ...(hasAny(this._attempt) ? { attempt: { ...this._attempt } } : {}),
            variantIndex: this.variant.index,
            state,
        };
    }

    dispose(): void {
        const bridge = this._bridge;
        this._bridge = undefined;
        // A core of an instance a trap dropped must not be freed: its
        // `free` would reach the new instance.
        if (bridge && this._generation === this._core.generation()) {
            bridge.core.free();
        }
    }

    // --- Internals ------------------------------------------------------

    /** Load `_dast` into a new core, at `state`; the old core is freed only
     * once the new one loaded. */
    _loadDocument(
        state: string | undefined,
        { refuseUnrestorable = false } = {},
    ): void {
        const dast = this._dast!;
        const words = cellsWords(dast, this._locale);
        const options: CellsLoadOptions = {
            variant: this._variantIndex,
            state,
            ...(this._attempt.maxNumAttempts != null
                ? { maxNumAttempts: this._attempt.maxNumAttempts }
                : {}),
            autoSubmit: this._attempt.autoSubmit ?? false,
            // A document that renders computes what its renderers and
            // graders read; one that does not is read by property, so it
            // computes every prop.
            prune: this._render,
            words: words.core,
        };
        this._unrestorable = undefined;
        const memory = this._core.memory();
        let bridge: CellsBridge;
        try {
            bridge = loadCellsDocumentNow(memory, dast, options);
        } catch (err) {
            // A state the core cannot restore (a document changed in a way
            // it cannot follow, ADR 0017) is never applied.
            if (
                state === undefined ||
                refuseUnrestorable ||
                err instanceof WebAssembly.RuntimeError
            ) {
                throw err;
            }
            this._unrestorable =
                err instanceof Error ? err.message : String(err);
            bridge = loadCellsDocumentNow(memory, dast, {
                ...options,
                state: undefined,
            });
        }
        this.dispose();
        this._bridge = bridge;
        this._generation = this._core.generation();
        bridge.words = words.bridge;
        this._applyFlags(bridge);
    }

    /** A new load of the same source, at `state`, diffed against what the
     * viewer holds: element ids follow stable component identity, so a
     * reload sends only what differs. */
    _reload(
        state: string | undefined,
        options: { refuseUnrestorable?: boolean } = {},
    ): CallResult {
        const failed = this._run(() => this._loadDocument(state, options));
        return failed ?? this._result({ stateChanged: true });
    }

    _applyFlags(bridge: CellsBridge) {
        const flags = { ...DEFAULT_FLAGS, ...stripUndefined(this._flags) };
        bridge.autoSubmit = this._attempt.autoSubmit ?? false;
        bridge.setReadOnly(flags.readOnly);
        bridge.display = this._display();
    }

    /** The display flags the bridge applies. */
    _display() {
        const flags = { ...DEFAULT_FLAGS, ...stripUndefined(this._flags) };
        return {
            showCorrectness: flags.showCorrectness,
            showFeedback: flags.showFeedback,
            showHints: flags.showHints,
            solutionDisplayMode: flags.solutionDisplayMode,
        };
    }

    /** The two flags whose support comes with the flat DAST in Rust
     * (migration step 5), for PreTeXt export (step 10). */
    _unsupportedFlags(flags: Flags): string | undefined {
        const named = (["graphRenderer", "revealCascades"] as const).filter(
            (f) => flags[f] !== undefined && flags[f] !== null,
        );
        return named.length > 0
            ? `The cells document does not take ${named.map((f) => `\`${f}\``).join(" or ")} yet: it comes with the flat DAST in Rust (ADR 0120, migration step 5).`
            : undefined;
    }

    _stateMismatch(savedState: SavedState): string | undefined {
        const mismatch = savedStateMismatch(savedState, {
            coreKind: "cells",
            release: Core.release_id(),
        });
        switch (mismatch) {
            case null:
                return undefined;
            case "notAState":
                return "it is not a saved state";
            case "otherCore":
                return "another core saved it";
            case "otherRelease":
                return "another release of the core saved it";
            default:
                return "it is in a format this release does not read";
        }
    }

    /** Run a call into the core; a panic makes the document's fatal
     * result, and any other error is the call's failure. Returns the
     * failed result, or undefined when the call ran. */
    _run(call: () => void): CallResult | undefined {
        try {
            call();
            return undefined;
        } catch (err) {
            const panic = this._core.takePanicMessage();
            const message =
                panic ?? (err instanceof Error ? err.message : String(err));
            if (isPanic(err, panic)) {
                // The instance is poisoned: its core is dropped without
                // `free`, and every call returns this until a reload.
                this._bridge = undefined;
                this._core.reset();
                this._fatal = refused(
                    `The cells core stopped: ${message}. Load the document again, from its last saved state.`,
                );
                return this._fatal;
            }
            return refused(message);
        }
    }

    /** What a call produced: the diff since the last result, and the
     * diagnostics when they changed. */
    _result({
        stateChanged = false,
        alwaysDiagnostics = false,
    }: {
        stateChanged?: boolean;
        alwaysDiagnostics?: boolean;
    } = {}): CallResult {
        const bridge = this._loaded();
        const result: CallResult = {
            ok: true,
            requests: [],
            stateChanged,
            refusedChanges: [],
        };
        if (this._render) result.diff = this._diff(bridge);
        const diagnostics = this._diagnostics(bridge);
        const json = JSON.stringify(diagnostics);
        if (alwaysDiagnostics || json !== this._sentDiagnostics) {
            result.diagnostics = diagnostics;
            this._sentDiagnostics = json;
        }
        return result;
    }

    /** The flat DAST's elements that differ from what was last returned,
     * whole, and the root's children when they changed. */
    _diff(bridge: CellsBridge): FlatDastDiff {
        const flat = bridge.flatDast();
        const diff: FlatDastDiff = { elements: {} };
        const root = JSON.stringify(flat.children);
        if (root !== this._sentRoot) {
            diff.root = flat.children as FlatDastContent[];
            this._sentRoot = root;
        }
        for (const element of flat.elements) {
            if (!element) continue;
            const e = toApiElement(element as unknown as BridgeElement);
            const json = JSON.stringify(e);
            if (this._sent.get(e.data.id) !== json) {
                diff.elements[e.data.id] = { newFlatDastElement: e };
                this._sent.set(e.data.id, json);
            }
        }
        return diff;
    }

    _diagnostics(bridge: CellsBridge): DiagnosticRecord[] {
        const failure = bridge.rebuildFailure?.diagnostic;
        return cellsDiagnosticRecords(
            failure ? [...bridge.diagnostics, failure] : bridge.diagnostics,
            this._dast,
            this._source,
        ).map(toApiDiagnostic);
    }

    _loaded(): CellsBridge {
        if (this._fatal) {
            throw Error(
                "The cells core stopped; load the document again (its last result says why).",
            );
        }
        const bridge = this._bridge;
        if (!bridge) throw Error("The document is not loaded.");
        if (this._generation !== this._core.generation()) {
            this._bridge = undefined;
            throw Error(
                "The cells core restarted after another document failed; load the document again.",
            );
        }
        return bridge;
    }

    _componentOf(bridge: CellsBridge, id: ComponentIdx): number {
        const c = bridge._componentById.get(id);
        if (c === undefined || c === NONE) {
            throw Error(`No component with index ${id}.`);
        }
        return c;
    }

    _component(bridge: CellsBridge, id: ComponentIdx): DocumentComponent {
        return {
            component: id,
            componentType: bridge.table.componentType(
                this._componentOf(bridge, id),
            ),
        };
    }
}

/** An element as the API returns it: the bridge's, with no `attributes`
 * (always empty) and its `writable` props, none until property requests
 * arrive (migration step 3c+3d). */
function toApiElement(element: BridgeElement): FlatDastElement {
    if (element.type === "error") {
        return {
            type: "error",
            message: element.message,
            ...(element.error_type ? { error_type: element.error_type } : {}),
            ...(element.children && element.children.length > 0
                ? { children: element.children }
                : {}),
            data: { id: element.data.id },
        };
    }
    return {
        type: "element",
        name: element.name,
        children: element.children,
        data: {
            id: element.data.id,
            props: element.data.props ?? {},
            writable: [],
        },
    };
}

/** A `@doenet/utils` record as the API's: the same fields. */
function toApiDiagnostic(record: UtilsDiagnosticRecord): DiagnosticRecord {
    return record as unknown as DiagnosticRecord;
}

function stripUndefined<T extends object>(o: T): Partial<T> {
    return Object.fromEntries(
        Object.entries(o).filter(([, v]) => v !== undefined),
    ) as Partial<T>;
}

function hasAny(o: object): boolean {
    return Object.values(o).some((v) => v !== undefined);
}

function notYetError(call: string, part: string): Error {
    return Error(
        `\`${call}\` is not implemented yet: it comes in migration step ${part} (ADR 0120).`,
    );
}

function notYet(call: string, part: string): CallResult {
    return refused(notYetError(call, part).message);
}
