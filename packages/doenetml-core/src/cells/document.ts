/**
 * The cells core's document behind the core API (ADR 0120, migration step 3).
 *
 * It is the cells bridge (`./bridge/`: the table, the loader, the
 * diagnostics, the words and the saved state) and the document parts of the
 * cells worker's session, behind synchronous calls that each return a
 * `Update`. The cells worker (`doenetml-worker/src/cells`) is a consumer
 * of it.
 *
 * It has the load, the reads, the state, the host's calls, property
 * requests with `writable`, the verbs, credit and time (`setTime`).
 */
import type { LoadRandomnessUsed } from "../index";
import { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import type { DastElement, DastNodes, DastRoot } from "@doenet/parser";
import { snapshotMismatch } from "./bridge/savedState";
import { CellsBridge, type ForceFlags } from "./bridge/bridge";
import { parseView } from "./bridge/viewJson";
import {
    cellsDiagnosticRecord,
    cellsDiagnosticRecords,
    dastNodes,
} from "./bridge/diagnostics";
import {
    loadCellsDocumentNow,
    type CellsLoadOptions,
} from "./bridge/loadCellsCore";
import {
    propertiesOf,
    readProperty,
    type PropertyType,
} from "./bridge/properties";
import {
    answerNumbers,
    submittedEvents,
    type EventBody,
} from "./bridge/events";
import {
    referenceSites,
    showReference as showSite,
    type ReferenceSites,
} from "./bridge/showReference";
import { stateReport } from "./bridge/stateReport";
import { numberTyped, parseTypedLatex } from "./bridge/actions";
import { NONE, type CellsTable } from "./bridge/table";
import { vertexCells } from "./bridge/items";
import {
    ANCHOR_MOVES,
    resolveRendererAction,
    withValueChanged,
} from "./bridge/actions";
import { cellsWords, nestedWords } from "./bridge/words";
import { widgetOf, widgetsOf, type WidgetWrite } from "./widgetWrites";
import type {
    AnswerChange,
    SubmissionContext,
    Attempt,
    Update,
    ComponentIdx,
    DiagnosticRecord,
    DocumentAnswer,
    DocumentComponent,
    DocumentCredit,
    DocumentStructure,
    DoenetDocument,
    ExternalReference,
    Element,
    ElementChange,
    TreeChanges,
    EditableProperty,
    Tree,
    FlatPath,
    Flags,
    LoadInput,
    LocaleData,
    PathResolution,
    PropertyRequest,
    RequestOptions,
    Drag,
    ReferenceShown,
    RefusalReason,
    RefusedRequest,
    Snapshot,
    Variant,
} from "../index";
import { type CellsCoreHandle, coreStopped } from "./handle";

/** The flags a document loads with when its input sets none: the viewer's
 * defaults (`defaultFlags` of `@doenet/utils`), so every consumer loads
 * alike. They are written out here, as the API depends on cells-core and
 * the parser alone; a test of the worker's (`flags.test.ts`) holds them
 * equal. */
export const DEFAULT_FLAGS: Required<
    Pick<
        Flags,
        | "showCorrectness"
        | "showFeedback"
        | "showHints"
        | "solutionDisplayMode"
        | "readOnly"
    >
> = {
    showCorrectness: true,
    showFeedback: true,
    showHints: true,
    solutionDisplayMode: "button",
    readOnly: false,
};

/** Source text as the viewer parses it: normalized, with each external
 * reference whose source is given expanded, and the references whose source
 * is not. */
export type SourceParser = (
    source: string,
    externals: Record<string, string>,
) => {
    dast: DastRoot;
    missing: { uri: string; position?: ExternalReference["position"] }[];
};

/** How a document turns text into a DAST: its source, and the text of a
 * declared reference (`lezerToDast`). */
export type DocumentParsers = {
    source: SourceParser;
    text: (text: string) => unknown;
};

/** An error box with the code and args of the diagnostic it shows, as a
 * parser's `DastError` has them (`_positionErrors`). */
type CodedErrorBox = Extract<Element, { kind: "error" }> & {
    code?: DiagnosticRecord["code"];
    args?: DiagnosticRecord["args"];
};

/**
 * A tree read (`getTree`) on a document made with `render: false`, which
 * builds none. A caller that needs the tree creates its document with
 * `render: true`.
 */
export class NotRenderedError extends Error {
    readonly code = "notRendered";
    constructor() {
        super(
            "The document was created with `render: false`, so it has no tree; create it with `render: true` to read one.",
        );
        this.name = "NotRenderedError";
    }
}

/** How the message of a fatal result, a panic in the cells core, begins. */
export const FATAL_PREFIX = "The cells core stopped:";

/** Every consumer loads the first variant when it names none. */
const DEFAULT_VARIANT = 1;

/** The types `trigger` presses: a button that sets or calls something. */
const TRIGGERED = new Set(["triggerSet", "callAction", "updateValue"]);

/** The types `trigger` clicks, with the name of their click: that action
 * fires the triggers that wait on it (ADR 0092). A graph object's is its
 * own (#3346); a triangle, a rectangle and a regular polygon are polygons
 * to it. */
const CLICKED = new Map(
    [
        "point",
        "text",
        "number",
        "label",
        "image",
        "line",
        "lineSegment",
        "ray",
        "vector",
        "circle",
        "polygon",
        "polyline",
        "curve",
    ]
        .map((t): [string, string] => [t, `${t}Clicked`])
        .concat(
            ["triangle", "rectangle", "regularPolygon"].map(
                (t): [string, string] => [t, "polygonClicked"],
            ),
        ),
);

/** The types whose `open` only `revealSolution` sets: a request may close
 * them, never open them. */
const SOLUTIONS = new Set(["solution", "givenAnswer"]);
/** Divisions a reader opens and closes, even in a read-only document. */
const NAVIGATED_DIVISIONS = new Set([
    "section",
    "aside",
    "proof",
    "hint",
    "solution",
    "givenAnswer",
]);

/** A drag a renderer action's args name (`{ id, end? }`), or none. */
function dragOf(arg: unknown): Drag | undefined {
    if (typeof arg !== "object" || arg === null) return undefined;
    const { id, end } = arg as { id?: unknown; end?: unknown };
    if (typeof id !== "number" || !Number.isFinite(id)) return undefined;
    return end === true ? { id, end: true } : { id };
}

/** Whether a hold refuses a write of `cells`, prop `prop` of `c`. One
 * point's coordinates: every one held. A shape's points: any one point
 * whose coordinates are all held, as a vertex from a fixed point keeps the
 * shape from moving whole. Any other prop: any one cell held. A coordinate
 * held alone (`<number fixed>`) stays where it is while the drag moves the
 * others, as the current core's movePoint (#3812, #4886). */
function refusedByHold(
    core: Core,
    c: number,
    prop: string,
    cells: number[],
): boolean {
    const allHeld = (ks: number[]) =>
        ks.length > 0 && ks.every((k) => core.is_held(k));
    if (core.is_coords_prop(c, prop)) return allHeld(cells);
    if (core.is_point_prop(c, prop)) {
        let items = false;
        for (let k = 1; ; k++) {
            const item = core.item_prop(c, prop, k);
            if (item === undefined) break;
            items = true;
            const own = Array.from(core.prop_cells(c, item) as Uint32Array);
            if (allHeld(own)) return true;
        }
        if (items) return false;
        return allHeld(cells);
    }
    return cells.some((k) => core.is_held(k));
}

/** Whether a hold keeps one of the points `pairs` moves (`Effect`'s
 * `points`: x and y by turns): both its coordinates held, and asked for
 * another place. */
function keepsAPoint(
    core: Core,
    table: CellsTable,
    pairs: [cell: number, value: number][],
): boolean {
    for (let i = 0; i + 1 < pairs.length; i += 2) {
        const point = [pairs[i], pairs[i + 1]];
        if (
            point.every(([k]) => core.is_held(k)) &&
            point.some(([k, v]) => !Object.is(table.value(k), v))
        ) {
            return true;
        }
    }
    return false;
}

/** A failed call's update (`ok: false`, step D): its `failure` says why,
 * and the document is as it was, at `credit`. */
function failed(
    message: string,
    code: string,
    credit: DocumentCredit = { creditAchieved: 0 },
): Update {
    return {
        ok: false,
        failure: { code, message },
        credit,
        nextWakeAt: null,
        snapshotChanged: false,
        questions: [],
        refusedRequests: [],
    };
}

export class CellsDocument implements DoenetDocument {
    readonly _core: CellsCoreHandle;
    readonly _render: boolean;
    _bridge: CellsBridge | undefined;
    _dast: DastRoot | undefined;
    _source: string | undefined;
    _flags: Flags = {};
    /** The JavaScript viewer's `force*` props, which the host's viewer
     * gives apart from the API's flags (`setForceFlags`). */
    _force: ForceFlags = {};
    /** The host's `initializeCounters`, which its viewer gives apart from
     * the API's attempt (`setInitializeCounters`, #3996). */
    _initializeCounters: Record<string, number> | undefined;
    _attempt: Attempt = {};
    _locale: LocaleData | undefined;
    /** The reader's style overrides, as JSON (`setStyleOverrides`). */
    _styleOverrides: string | undefined;
    _variantIndex = DEFAULT_VARIANT;
    _externals: Record<string, string> = {};
    /** The core's generation the document was loaded under. */
    _generation = -1;
    /** Each element as last returned in a diff, as JSON, by id. */
    _sent = new Map<number, string>();
    /** Whether the next result's diff is whole elements compared with
     * `_sent`: after a load (`_sent` empty, so every element) or a reload
     * (`_sent` the elements as the viewer holds them). Otherwise a diff is
     * the core's own (ADR 0120, step 5), with `writable` added. */
    _wholeDiff = true;
    /** Each element's `writable` as last returned, joined, by id. */
    _sentWritable = new Map<number, string>();
    /** The diagnostics as last returned, as JSON. */
    _sentDiagnostics = "";
    /** The fatal result every call returns until the next load. */
    _fatal: Update | undefined;
    /** The id of a reader's drag still open: its moves keep every sort's
     * order where it was as it opened (ADR 0120, A20; #4314). */
    _openDrag: number | undefined;
    /** Why the last load could not restore the state it was given. */
    _unrestorable: string | undefined;
    /** The references the load declared, to show (`showReference`). */
    _references: ReferenceSites = { sites: [], byKey: new Map() };
    /** Each answer's number among those written in the source, by DAST
     * node. */
    _answerNumbers = new Map<number, number>();
    /** Each answer as last reported, as JSON, by id. */
    _reportedAnswers = new Map<number, string>();
    /** The `submitted` events of containers' check work (a section's, the
     * document's) since last taken: no answer's, so in no `Update`. */
    _checkWorkEvents: EventBody[] = [];

    /** The `submitted` events of containers' check work since last asked,
     * in turn, each to go before its answers'. */
    takeCheckWorkEvents(): EventBody[] {
        return this._checkWorkEvents.splice(0);
    }
    /** The writable props of each component's type that its cells allow,
     * before holds and `readOnly`, by component: they change only with a
     * rebuild. */
    _writableCache = new Map<number, string[]>();
    /** The cells the ticks since the last result changed: whose components
     * (`_cellOwner`) may have another `writable`. */
    _changedCells = new Set<number>();
    /** Whether a tick rebuilt since answers were last reported. */
    _rebuiltSinceReport = false;
    /** Each cell's component, by cell, built when first needed after a
     * load or a rebuild (`_ownerOfCells`). */
    _cellOwner: Int32Array | undefined;
    /** What the ticks since the last update refused (an `<updateValue>`
     * whose write changed nothing, an action not allowed now, a change past
     * the size budget): said once, in the next update, never kept (step
     * D). */
    _tickRefusals: RefusedRequest[] = [];
    /** The time the host last told it, in ms (`setTime`). */
    _now: number | undefined;
    /** The entropy the core's view keys its opaque html ids with: one per
     * document, so a reload keeps the ids the viewer holds. */
    _salt = Math.random();
    /** The load's own seed, apart from its variant's: what a sampler
     * without `variantDeterminesSeed` draws from, so a new load in the
     * same variant draws again (#3011). Fresh at each `load`, and kept by
     * that load's reloads (a change of its flags or variant, a state
     * loaded); a saved state brings back the draws it saved. */
    _loadSeed = newLoadSeed();

    /** How text becomes a DAST, which the API's core gives (`loadCore`);
     * a document made without them, as the cells worker makes it, loads
     * only a DAST (`_loadDast`) and declares no reference, so the worker
     * carries no parser. */
    readonly _parsers: DocumentParsers | undefined;

    /** Whether it computes only what its renderers and graders read. */
    readonly _prune: boolean;

    constructor(
        core: CellsCoreHandle,
        render: boolean,
        parsers?: DocumentParsers,
        prune = render,
    ) {
        this._core = core;
        this._render = render;
        this._parsers = parsers;
        this._prune = render && prune;
    }

    /** DoenetML text as a DAST, for a declared reference. */
    _parseText(): (text: string) => unknown {
        return (text) => {
            if (!this._parsers) {
                throw Error(
                    "This document parses no text: it declares no reference.",
                );
            }
            return this._parsers.text(text);
        };
    }

    // --- Changes --------------------------------------------------------

    load(input: LoadInput): Update & LoadRandomnessUsed {
        return this._loadFrom(input) as Update & LoadRandomnessUsed;
    }

    /**
     * `load`, of `dast` as given in place of `input.source` parsed: for the
     * cells worker, whose host may have expanded its external references
     * itself (`expandExternalReferences`) and normalized it. Not part of
     * `DoenetDocument`; `input.source` still places what diagnostics point
     * at.
     */
    _loadDast(dast: DastRoot, input: LoadInput, state?: string): Update {
        return this._loadFrom(input, dast, state);
    }

    /** A load, of `parsed` when given, and restoring `rawState`, the
     * core's own state (`save_state`) that the caller checked, when given
     * in place of `input.snapshot`. */
    _loadFrom(input: LoadInput, parsed?: DastRoot, rawState?: string): Update {
        this._fatal = undefined;
        this._openDrag = undefined;
        this._source = input.source;
        this._externals = { ...(input.externals ?? {}) };
        this._flags = { ...(input.flags ?? {}) };
        this._attempt = { ...(input.attempt ?? {}) };
        this._locale = input.locale;
        this._references = referenceSites(
            (input.references ?? []).map(({ ref, at }) => ({
                ref,
                ...(at !== undefined ? { at } : {}),
            })),
            this._parseText(),
        );
        this._variantIndex = input.variantIndex ?? DEFAULT_VARIANT;
        // The load's two random inputs (ADR 0120, A11): as given, or drawn.
        this._loadSeed = input.seed ?? newLoadSeed();
        if (input.anchorSalt !== undefined) this._salt = input.anchorSalt;
        // The source, parsed and normalized as the viewer does, with each
        // external reference the caller supplied expanded.
        if (!parsed && !this._parsers) {
            throw Error("This document loads only a DAST (`_loadDast`).");
        }
        const { dast, missing } = parsed
            ? { dast: parsed, missing: [] }
            : this._parsers!.source(input.source, this._externals);
        this._dast = dast;
        let state: string | undefined = rawState;
        let stateDiagnostic: DiagnosticRecord | undefined;
        if (input.snapshot !== undefined) {
            const why = this._stateMismatch(input.snapshot);
            if (why) {
                stateDiagnostic = {
                    type: "warning",
                    message: `The saved state was not restored: ${why}.`,
                };
            } else {
                state = input.snapshot.state;
            }
        }
        // Each element is new to the viewer.
        this._sent.clear();
        this._sentDiagnostics = "";
        this._sentDiagnosticRecords = undefined;
        this._sentWritable.clear();
        this._wholeDiff = true;
        this._answerNumbers = answerNumbers(this._dast);
        const loaded = this._run(() => this._loadDocument(state));
        if (loaded) return loaded;
        // What a load computes is the baseline the calls report changes of.
        this._reportCredit(this._bridge!);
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
        // What it used, so a host can record them and replay the load
        // (A11).
        Object.assign(result, {
            seed: this._loadSeed,
            anchorSalt: this._salt,
        });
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

    /** Draw by the JavaScript viewer's `force*` props (`ForceFlags`) from
     * the next load on: before a load, which takes no flags of theirs. A
     * loaded document takes them with `setFlags`. */
    setForceFlags(force: ForceFlags) {
        this._force = { ...force };
    }

    /** Number the document's divisions from the numbers `counters` gives
     * (`CellsLoadOptions.initializeCounters`), from the next load on. */
    setInitializeCounters(counters: Record<string, number> | undefined) {
        this._initializeCounters = counters;
    }

    /** Set flags, and the JavaScript viewer's `force*` props (`force`,
     * each left out keeping its value). A change of what the document
     * draws by is one new load, at the state the document is in. */
    setFlags(flags: Flags, force?: ForceFlags): Update {
        if (this._fatal) return this._fatal;
        const bridge = this._loaded();
        const before = JSON.stringify([this._display(), this._drawFlags()]);
        this._flags = { ...this._flags, ...stripUndefined(flags) };
        if (force) {
            this._force = { ...this._force, ...stripUndefined(force) };
        }
        if (JSON.stringify([this._display(), this._drawFlags()]) !== before) {
            // The bridge withholds what the display flags hide as it
            // computes each element, so a change of them is a new load, at
            // the state the document is in.
            return this._reload(bridge.core.save_state());
        }
        const failed = this._run(() => this._applyFlags(bridge));
        return failed ?? this._result();
    }

    setLocale(locale: LocaleData): Update {
        if (this._fatal) return this._fatal;
        const bridge = this._loaded();
        this._locale = locale;
        // The core's words are an input of its compile, so a new locale is
        // a new load, at the state the document is in.
        return this._reload(bridge.core.save_state());
    }

    setStyleOverrides(overrides: unknown | null): Update {
        if (this._fatal) return this._fatal;
        this._styleOverrides =
            overrides == null ? undefined : JSON.stringify(overrides);
        // Before a load, the load draws with them.
        if (!this._bridge) {
            return {
                ok: true,
                credit: { creditAchieved: 0 },
                nextWakeAt: null,
                snapshotChanged: false,
                questions: [],
                refusedRequests: [],
            };
        }
        const bridge = this._loaded();
        const failed = this._run(() =>
            bridge.core.set_style_overrides(this._styleOverrides),
        );
        return failed ?? this._result();
    }

    setVariant(variantIndex: number): Update {
        if (this._fatal) return this._fatal;
        this._loaded();
        this._variantIndex = variantIndex;
        return this._reload(undefined);
    }

    restore(snapshot: Snapshot): Update {
        if (this._fatal) return this._fatal;
        this._loaded();
        const why = this._stateMismatch(snapshot);
        if (why)
            return this._refused(`The saved state was not restored: ${why}.`);
        this._variantIndex = snapshot.variantIndex;
        if (snapshot.attempt) this._attempt = { ...snapshot.attempt };
        return this._reload(snapshot.state, { refuseUnrestorable: true });
    }

    request(asked: PropertyRequest[], options?: RequestOptions): Update {
        if (this._fatal) return this._fatal;
        const bridge = this._loaded();
        bridge.table.sync();
        // A reader's drag (A20): its first move holds every sort's order
        // where it is, until it ends; a new id, or a request of none, ends
        // an open one. An end of a drag that isn't open does nothing.
        const drag = options?.drag;
        const opened = this._openDragFor(bridge, drag, asked.length === 0);
        if (typeof opened === "object") return opened;
        const pinned = opened;
        const changes = dragRules(bridge, asked);
        const refusedRequests: RefusedRequest[] = [];
        // The changes on points (a point's coordinates, a list of points or
        // one of them) are one point group, so a constrained point carries
        // the others with it (ADR 0006); the others are plain requests. All
        // of them are one tick.
        // The inputs whose values the plain requests write: one names itself
        // to the core, which tells what is typed in it from what another
        // input writes (INTERACTION-2.3, #3220).
        const writers = new Set<number>();
        const plain: [cell: number, value: number][] = [];
        const points: [cell: number, value: number][] = [];
        // A widget edit the core makes by its own action (typing into a
        // text input, a page turned), or an edit entered (#3277): each is a
        // tick of its own, after the others, since an action is carried out
        // as one tick. Its arguments are encoded when it runs: a tick drops
        // a typed text no cell holds (ADR 0121).
        const acts: {
            component: ComponentIdx;
            action: string;
            args: () => number[];
        }[] = [];
        // How many parts of each component the changes move (a vertex, a
        // vector's head): one moved alone is governed by its own drag flag,
        // more by `draggable` (#3369).
        const parts = new Map<number, number>();
        for (const { component, property: prop, index } of changes) {
            const c = bridge._componentById.get(component);
            if (c === undefined || c === NONE) continue;
            if (bridge.core.is_drag_part(c, prop, index !== undefined)) {
                parts.set(c, (parts.get(c) ?? 0) + 1);
            }
        }
        const writes = changes.map((change) => {
            const c = bridge._componentById.get(change.component);
            const alone = c === undefined || (parts.get(c) ?? 0) <= 1;
            return this._write(bridge, change, alone);
        });
        // A whole drag of a shape given as its parts (a vector's tail and
        // head) moves all of them or none: one part a hold keeps where it
        // is keeps the others (#2870), as the current core's move does.
        const heldWhole = new Set<number>();
        changes.forEach((change, i) => {
            const write = writes[i];
            const c = bridge._componentById.get(change.component);
            if (
                c !== undefined &&
                (parts.get(c) ?? 0) > 1 &&
                "reason" in write &&
                (write.reason === "fixed" || write.reason === "fixLocation")
            ) {
                heldWhole.add(change.component);
            }
        });
        for (const [i, change] of changes.entries()) {
            let write = writes[i];
            if (heldWhole.has(change.component) && !("reason" in write)) {
                const c = bridge._componentById.get(change.component)!;
                write = {
                    reason: this._isFixed(bridge, c) ? "fixed" : "fixLocation",
                };
            }
            if ("act" in write) {
                if (write.refused) {
                    refusedRequests.push({
                        component: change.component,
                        property: change.property,
                        reason: write.refused,
                    });
                }
                acts.push({ component: change.component, ...write.act });
                continue;
            }
            if ("actions" in write) {
                if (write.refused) {
                    refusedRequests.push({
                        component: change.component,
                        property: change.property,
                        reason: write.refused,
                    });
                }
                write.actions.forEach((action, k) =>
                    acts.push({
                        component: change.component,
                        action,
                        args: () =>
                            k !== 0
                                ? []
                                : action === "updateImmediateValue" &&
                                    write.latex
                                  ? [write.arg(), write.latex()]
                                  : [write.arg()],
                    }),
                );
                continue;
            }
            if ("reason" in write) {
                refusedRequests.push({
                    component: change.component,
                    property: change.property,
                    ...(change.index !== undefined
                        ? { index: change.index }
                        : {}),
                    reason: write.reason,
                });
            } else {
                const c = bridge._componentById.get(change.component);
                if (write.points) {
                    points.push(...write.pairs);
                } else if (write.pairs.length > 0 && c !== undefined) {
                    // A reader's write to an input marks it changed (ADR
                    // 0094), as the cells bridge's does (#3612).
                    const marked = withValueChanged(bridge.table, c, {
                        kind: "request",
                        pairs: write.pairs,
                    });
                    plain.push(
                        ...("pairs" in marked ? marked.pairs : write.pairs),
                    );
                    writers.add(c);
                }
            }
        }
        // What the core says a change holds where it is (a ray's other
        // point), unless the request writes it: part of the point group.
        const written = new Set(points.map(([k]) => k));
        for (const change of changes) {
            if (change.index !== undefined) continue;
            const c = bridge._componentById.get(change.component);
            if (c === undefined || c === NONE) continue;
            const core = bridge.core;
            const own = Array.from(
                core.prop_cells(
                    c,
                    core.write_prop(c, change.property),
                ) as Uint32Array,
            );
            if (!own.some((k) => written.has(k))) continue;
            for (const partner of core.held_with(
                c,
                change.property,
            ) as string[]) {
                for (const k of core.prop_cells(c, partner) as Uint32Array) {
                    if (written.has(k)) continue;
                    written.add(k);
                    points.push([k, bridge.table.value(k)]);
                }
            }
        }
        const any = plain.length + points.length > 0;
        const failed = !any
            ? undefined
            : this._run(() => {
                  const cellsOf = (pairs: [number, number][]) =>
                      Uint32Array.from(pairs.map(([k]) => k));
                  const valuesOf = (pairs: [number, number][]) =>
                      Float64Array.from(pairs.map(([, v]) => v));
                  const core = bridge.core;
                  this._tick(
                      bridge,
                      points.length === 0
                          ? writers.size === 1
                              ? core.request_from(
                                    [...writers][0],
                                    cellsOf(plain),
                                    valuesOf(plain),
                                )
                              : core.request(cellsOf(plain), valuesOf(plain))
                          : plain.length === 0
                            ? core.request_points(
                                  cellsOf(points),
                                  valuesOf(points),
                              )
                            : core.request_with_points(
                                  cellsOf(plain),
                                  valuesOf(plain),
                                  cellsOf(points),
                                  valuesOf(points),
                              ),
                  );
              });
        if (failed) return failed;
        for (const { component, action, args } of acts) {
            const failedAct = this._run(() => {
                const c = bridge._componentById.get(component);
                if (c === undefined || c === NONE) return;
                this._tick(
                    bridge,
                    bridge.core.act_with(c, action, Float64Array.from(args())),
                );
            });
            if (failedAct) return failedAct;
        }
        if (drag?.end && this._openDrag === drag.id) {
            const closed = this._closeDrag(bridge);
            if (closed) return closed;
        }
        const result = this._result({
            snapshotChanged: any || acts.length > 0 || pinned,
        });
        result.refusedRequests = [
            ...refusedRequests,
            ...result.refusedRequests,
        ];
        return result;
    }

    /** Before the changes of a call that `drag` says are a drag's move:
     * a new id ends an open drag and opens this one, holding every sort's
     * order where it is, and no drag ends an open one (A20). An end of a
     * drag that isn't open, with no changes, changes nothing. Whether a
     * drag opened, or the failed update. */
    _openDragFor(
        bridge: CellsBridge,
        drag: Drag | undefined,
        empty: boolean,
    ): boolean | Update {
        if (this._openDrag === drag?.id) return false;
        // An end of a drag that isn't open, with no move, is no call of
        // that drag's: the open one stays open.
        if (drag?.end && empty) return false;
        const closed = this._closeDrag(bridge);
        if (closed) return closed;
        if (drag === undefined) return false;
        const failed = this._run(() =>
            this._tick(bridge, bridge.core.pin_sorts(true)),
        );
        if (failed) return failed;
        this._openDrag = drag.id;
        bridge.table.sync();
        return true;
    }

    /** Ends the reader's drag that is open, if one is: every sort follows
     * its operands again (A20). The failed update, if the tick fails. */
    _closeDrag(bridge: CellsBridge): Update | undefined {
        if (this._openDrag === undefined) return undefined;
        this._openDrag = undefined;
        return this._run(() =>
            this._tick(bridge, bridge.core.pin_sorts(false)),
        );
    }

    submit(answer?: ComponentIdx): Update {
        return this._verb((bridge) => {
            if (answer === undefined) {
                // Every answer not just submitted, as the document's
                // check-work button.
                this._tick(
                    bridge,
                    bridge.core.act_by_name(
                        bridge.table.root(),
                        "submitAllAnswers",
                    ),
                );
                return true;
            }
            const c = this._componentOf(bridge, answer);
            switch (bridge.table.componentType(c)) {
                case "answer":
                    this._tick(bridge, bridge.core.submit(c));
                    return true;
                case "pretzel":
                    this._tick(
                        bridge,
                        bridge.core.act_by_name(c, "submitAnswer"),
                    );
                    return true;
            }
            // A container with section-wide check work: its button submits
            // every answer in it (ADR 0097, #3675). A document that renders
            // leaves a literal `sectionWideCheckWork` uncomputed (it is
            // pruned), and there whether it shows its button decides.
            const on = (prop: string) => {
                const [cell] = bridge.core.prop_cells(c, prop) as Uint32Array;
                return cell === undefined || !bridge.core.is_live(cell)
                    ? undefined
                    : bridge.table.value(cell) === 1;
            };
            if (
                on("sectionWideCheckWork") ??
                on("createSubmitAllButton") ??
                false
            ) {
                this._tick(
                    bridge,
                    bridge.core.act_by_name(c, "submitAllAnswers"),
                );
                return true;
            }
            return `Component ${answer} is not an answer or a container with section-wide check work, so it cannot be submitted.`;
        });
    }

    trigger(componentIdx: ComponentIdx): Update {
        return this._verb(
            (bridge) => {
                const c = this._componentOf(bridge, componentIdx);
                const type = bridge.table.componentType(c);
                if (TRIGGERED.has(type)) {
                    this._tick(bridge, bridge.core.trigger(c));
                    return true;
                }
                const click = CLICKED.get(type);
                if (click) {
                    // A click, which fires the triggers that wait on it
                    // (ADR 0092).
                    this._tick(bridge, bridge.core.act_by_name(c, click));
                    return true;
                }
                return `Component ${componentIdx} (a \`<${type}>\`) is not a button or something clicked, so it cannot be triggered.`;
            },
            {
                navigation: (bridge) =>
                    this._onlyNavigates(bridge, componentIdx),
            },
        );
    }

    revealSolution(componentIdx: ComponentIdx): Update {
        const mode = this._display().solutionDisplayMode;
        if (mode === "buttonRequirePermission") {
            // The host decides, and answers with `grantSolutionView`.
            const result = this._verb(
                (bridge) => {
                    this._solution(bridge, componentIdx);
                    return false;
                },
                { navigation: true },
            );
            if (result.ok) {
                result.questions = [
                    { type: "solutionView", component: componentIdx },
                ];
            }
            return result;
        }
        if (mode === "none") {
            return this._refused(
                "Solutions are not shown (`solutionDisplayMode` is `none`).",
            );
        }
        return this.grantSolutionView(componentIdx);
    }

    grantSolutionView(componentIdx: ComponentIdx): Update {
        return this._verb(
            (bridge) => {
                const c = this._solution(bridge, componentIdx);
                const [open] = bridge.core.prop_cells(c, "open") as Uint32Array;
                this._tick(
                    bridge,
                    bridge.core.request(
                        Uint32Array.of(open),
                        Float64Array.of(1),
                    ),
                );
                return true;
            },
            { navigation: true },
        );
    }

    setTime(now: number): Update {
        if (this._fatal) return this._fatal;
        if (!Number.isFinite(now)) {
            return this._refused(`The time is a number of ms, not ${now}.`);
        }
        const bridge = this._loaded();
        this._now = now;
        // A read-only document drops every tick, so nothing on it is due.
        let stepped = false;
        const failed = this._run(() => {
            bridge.table.sync();
            // Each animation the time steps, one step a tick, until none is
            // due: each step moves its last step on by its interval, and
            // the core catches up at most a bounded number of steps, so
            // this ends; the bound here only guards against a core that
            // would not.
            for (let n = 0; n < MAX_TIME_STEPS; n++) {
                const c = bridge.core.animation_due(now);
                if (c === NONE) break;
                this._tick(
                    bridge,
                    bridge.core.act_with(c, "animateTo", Float64Array.of(now)),
                );
                stepped = true;
            }
        });
        if (failed) return failed;
        return this._result({ snapshotChanged: stepped });
    }

    /**
     * A renderer action, translated as the prototype's actions have been
     * (`cells/actions.ts`), for the cells worker while the prototype sends
     * them, until it makes property requests and the verbs (ADR 0120,
     * migration step 9). Not part of `DoenetDocument`. An action on no
     * element, or one no entry translates, changes nothing.
     */
    _rendererAction(action: {
        componentIdx: number;
        actionName: string;
        args?: Record<string, unknown>;
    }): Update {
        if (this._fatal) return this._fatal;
        const bridge = this._loaded();
        let ticked = false;
        const start = performance.now();
        // A move of a reader's drag names it (`args.drag`, A20), as a
        // request's options do.
        const drag = dragOf(action.args?.drag);
        bridge.table.sync();
        const opened = this._openDragFor(bridge, drag, false);
        if (typeof opened === "object") return opened;
        if (opened) ticked = true;
        const failed = this._run(() => {
            bridge.table.sync();
            const c = bridge._componentById.get(action.componentIdx);
            if (c === undefined || c === NONE) {
                this._refuseAction(
                    action.componentIdx,
                    "cells-action-no-element",
                    `no element ${action.componentIdx} takes the action ${action.actionName}`,
                );
                return;
            }
            const effect = resolveRendererAction(
                bridge.table,
                c,
                action.actionName,
                action.args ?? {},
            );
            if (effect === null) {
                this._refuseAction(
                    action.componentIdx,
                    "cells-action-unknown",
                    `a <${bridge.table.componentType(c)}> has no action ${action.actionName}`,
                );
                return;
            }
            const core = bridge.core;
            // A disabled input takes no reader's change (INHERITANCE-1.4,
            // ADR 0122), as the core API's request refuses it; a read-only
            // document's own rule (its reader's navigation) is the bridge's.
            if (
                effect.kind !== "none" &&
                effect.kind !== "submit" &&
                effect.kind !== "trigger" &&
                !this._readOnly() &&
                core.comp_disabled(c)
            ) {
                return;
            }
            // A value drawn at its anchor that its `draggable`, `fixed` or
            // `fixLocation` holds: its drag moves nothing, wherever its
            // anchor's coordinates are kept (INHERITANCE-1.1 to 1.3).
            if (ANCHOR_MOVES.has(action.actionName) && !core.movable(c)) {
                return;
            }
            let changed: Uint32Array;
            switch (effect.kind) {
                case "none":
                    return;
                case "request":
                case "points": {
                    // A shape's whole drag, of several points, moves none
                    // of them when a hold keeps one it moves, both its
                    // coordinates (#2870), as the core API's request
                    // (`refusedByHold`); a point asked for where it is is
                    // no move, and a coordinate held alone stays while the
                    // drag moves the others (#3812, #6025).
                    if (
                        effect.kind === "points" &&
                        effect.pairs.length > 2 &&
                        keepsAPoint(core, bridge.table, effect.pairs)
                    ) {
                        return;
                    }
                    if (CellsBridge.strict)
                        bridge._checkInteractive(effect.pairs);
                    const cells = Uint32Array.from(effect.pairs, (p) => p[0]);
                    const values = Float64Array.from(effect.pairs, (p) => p[1]);
                    changed =
                        effect.kind === "points"
                            ? core.request_points(cells, values)
                            : // The input acting, named to the core
                              // (INTERACTION-2.3, #3220).
                              core.request_from(c, cells, values);
                    break;
                }
                case "submit":
                    changed = core.submit(effect.answer);
                    break;
                case "trigger":
                    changed = core.trigger(effect.component);
                    break;
                case "act":
                    changed = effect.args
                        ? core.act_with(
                              effect.component,
                              effect.action,
                              new Float64Array(effect.args),
                          )
                        : core.act_by_name(effect.component, effect.action);
                    break;
            }
            this._tick(bridge, changed);
            ticked = true;
        });
        if (failed) return failed;
        if (drag?.end && this._openDrag === drag.id) {
            const closed = this._closeDrag(bridge);
            if (closed) return closed;
            ticked = true;
        }
        const tickedAt = performance.now();
        const result = this._result({ snapshotChanged: ticked });
        if (ticked) {
            this._lastTickTiming = {
                core: tickedAt - start,
                bridge: performance.now() - tickedAt,
            };
        }
        return result;
    }

    /** For the benchmark: the last renderer action's time in the core's
     * tick and in making its result (the column the bridge's tree
     * had), when it ticked. */
    _lastTickTiming: { core: number; bridge: number } | undefined;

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

    getTree(): Tree {
        const bridge = this._loaded();
        const tree = this._coreTree(bridge);
        const elements: Record<ComponentIdx, Element> = {};
        for (const e of Object.values(tree.elements)) {
            elements[e.id] = this._withWritable(bridge, e);
        }
        return { root: tree.root, elements };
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
        // From the document, as `$path` resolves it: a name several
        // components bear is not unique, and what a repeat makes is
        // reached through its iteration (`r[1].a`). From `origin`, as a
        // reference written there resolves (#2947).
        if (origin === undefined) {
            const c = bridge.core.resolve_root_path(written);
            if (c === -2) return { status: "notUnique" };
            const id = c < 0 ? undefined : bridge._idByComponent.get(c);
            if (id === undefined) return { status: "notFound" };
            return {
                status: "resolved",
                component: this._component(bridge, id),
            };
        }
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
            if (this._prune && !this._computed(bridge, c, name)) {
                pruned.push(name);
                continue;
            }
            const read = readProperty(
                bridge.core,
                bridge.table,
                c,
                name,
                property,
            );
            // A math that is one number is that number to the core API, as
            // the JS core sends it (a math input bound to `<math>1</math>`),
            // its `value` and its `immediateValue` alike, so an edit equal to
            // the value reads equal; what the bridge shows stays its text.
            const value =
                (name === "value" || name === "immediateValue") &&
                property.type === "math" &&
                typeof read === "string" &&
                !this._holdsText(bridge, c, name)
                    ? mathAsNumber(read)
                    : read;
            if (value !== undefined) values[name] = value;
        }
        if (pruned.length > 0) {
            throw Error(
                `This document renders, so it computes only what its renderers and graders read (it is pruned), and ${pruned.map((n) => `\`${n}\``).join(", ")} of component ${componentIdx} ${pruned.length === 1 ? "is" : "are"} not computed. Read ${pruned.length === 1 ? "it" : "them"} on a document made with \`render: false\`, which computes every property.`,
            );
        }
        return values;
    }

    /** Whether `c`'s `name` is a text though its type says math: that of a
     * `<substitute type="text">`, whose `3` is the text. */
    _holdsText(bridge: CellsBridge, c: number, name: string): boolean {
        const [cell] = bridge.core.prop_cells(c, name) as Uint32Array;
        return cell !== undefined && bridge.core.cell_holds(cell) === "text";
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
        const bridge = this._loaded();
        // The scored parts: the answers, and a part scored as a whole (a
        // `<pretzel>`, a `<matching>`, a `<cardSort>`) in place of the
        // answers inside it, as the current core's.
        const answers = bridge.scored();
        // Where each answer is, and the path that names it, are the build's:
        // kept until a rebuild makes the answers anew, so a read does not
        // walk the source each time. Whether the path reaches it now is not:
        // a case not shown hides what it holds.
        if (this._answerPlaces?.answers !== answers) {
            const nodes = this._dast ? dastNodes(this._dast) : [];
            const places = new Map<number, { path?: string; position?: any }>();
            for (const c of answers) {
                const path = pathOfRootName(bridge.rootName(c));
                const position = (nodes[bridge.table.node(c)] as any)?.position;
                places.set(c, {
                    ...(path !== undefined ? { path } : {}),
                    ...(position ? { position } : {}),
                });
            }
            this._answerPlaces = { answers, places };
        }
        const { places } = this._answerPlaces;
        return answers.flatMap((c) => {
            const answer = this._answer(bridge, c);
            if (!answer) return [];
            const { maxNumAttempts, numAttemptsLeft, ...rest } = answer;
            const { path, position } = places.get(c) ?? {};
            const reaches =
                path !== undefined && bridge.core.resolve_root_path(path) === c;
            return [
                {
                    ...rest,
                    ...(reaches ? { path } : {}),
                    ...(position ? { position } : {}),
                },
            ];
        });
    }

    /** The build's answers' paths, each reaching its answer or not as the
     * document now is, and positions (`getAnswers`), by the answers they are
     * of. */
    _answerPlaces?: {
        answers: number[];
        places: Map<number, { path?: string; position?: any }>;
    };

    getDocumentCredit(): DocumentCredit {
        const bridge = this._loaded();
        return { creditAchieved: bridge.credits().score };
    }

    showReference(ref: string, at?: string): ReferenceShown {
        const bridge = this._loaded();
        const shown = showSite(
            bridge,
            this._references,
            ref,
            at,
            (path) => {
                const c = bridge.core.resolve_path(path);
                return c === NONE ? undefined : c;
            },
            this._parseText(),
        );
        this._positionErrors(
            bridge,
            Object.values(shown.tree.elements),
            (id) => shown.errorDiagnostics[id],
        );
        return {
            tree: shown.tree,
            value: shown.value,
            diagnostics:
                shown.diagnostics as unknown as ReferenceShown["diagnostics"],
        };
    }

    getDiagnostics(): DiagnosticRecord[] {
        return [...this._diagnostics(this._loaded())];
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

    snapshot(): Snapshot {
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

    // --- Changes, inside -------------------------------------------------

    /** A tick's changes, given to the bridge, which recomputes what they
     * reach; a rebuild renumbers the cells, so what is cached of them is
     * dropped. */
    _tick(bridge: CellsBridge, changed: Uint32Array) {
        // What the tick refused, by the components as numbered before a
        // rebuild renumbers them.
        this._takeRefusals(bridge);
        bridge._afterTick(changed);
        if (bridge.core.last_rebuilt()) {
            this._writableCache.clear();
            this._cellOwner = undefined;
            this._rebuiltSinceReport = true;
        }
        for (const cell of changed) this._changedCells.add(cell);
    }

    /** The last tick's refusals, as the update's `refusedRequests`, each
     * placed in the source by its node, as a diagnostic is. */
    _takeRefusals(bridge: CellsBridge) {
        const refusals = JSON.parse(bridge.core.last_refusals_json()) as {
            component?: number;
            node?: number;
            reason: RefusedRequest["reason"];
            code: string;
            message: string;
            args?: Record<string, string | number | string[]>;
        }[];
        if (refusals.length === 0) return;
        const nodes = dastNodes(this._dast);
        for (const r of refusals) {
            const at =
                r.node === undefined
                    ? undefined
                    : cellsDiagnosticRecord(
                          {
                              kind: "info",
                              code: r.code,
                              message: r.message,
                              node: r.node,
                          },
                          nodes,
                          this._source,
                      ).position;
            const component =
                r.component === undefined
                    ? undefined
                    : bridge._idByComponent.get(r.component);
            this._tickRefusals.push({
                component: component ?? -1,
                reason: r.reason,
                code: r.code,
                message: r.message,
                ...(at ? { position: at } : {}),
            });
        }
    }

    /** A renderer action the document can't take (on no element, or one no
     * entry translates): refused in the call's update, once, as an action
     * its target doesn't allow (step D), never a diagnostic. */
    _refuseAction(component: number, code: string, message: string) {
        this._tickRefusals.push({
            component,
            reason: "notAllowedNow",
            code,
            message,
        });
    }

    /** Whether component `id` is a button a read-only document leaves
     * enabled, since it only turns pages or opens hints and solutions
     * (`navigates`). The core still does nothing else it may ask for. */
    _onlyNavigates(bridge: CellsBridge, id: ComponentIdx): boolean {
        const c = bridge._componentById.get(id);
        return (
            c !== undefined &&
            c !== NONE &&
            TRIGGERED.has(bridge.table.componentType(c)) &&
            !bridge.core.comp_disabled(c)
        );
    }

    /** A verb: `act` runs it, and returns whether it changed the state, or
     * why it is refused. A read-only document takes none but a reader's
     * `navigation`. */
    _verb(
        act: (bridge: CellsBridge) => boolean | string,
        {
            navigation = false,
        }: { navigation?: boolean | ((bridge: CellsBridge) => boolean) } = {},
    ): Update {
        if (this._fatal) return this._fatal;
        const bridge = this._loaded();
        // A reader's navigation (opening a solution) a read-only document
        // still takes (CORE-REQUESTS row 78, #4367).
        if (
            this._readOnly() &&
            !(typeof navigation === "function"
                ? navigation(bridge)
                : navigation)
        ) {
            return this._refused("The document is read only.");
        }
        let outcome: boolean | string = false;
        // Any verb ends a reader's drag that is open (A20).
        const closed = this._closeDrag(bridge);
        if (closed) return closed;
        const failed = this._run(() => {
            bridge.table.sync();
            outcome = act(bridge);
        });
        if (failed) return failed;
        if (typeof outcome === "string") return this._refused(outcome);
        return this._result({ snapshotChanged: outcome });
    }

    /** The component of solution `id`, or an error saying it is none. */
    _solution(bridge: CellsBridge, id: ComponentIdx): number {
        const c = this._componentOf(bridge, id);
        const type = bridge.table.componentType(c);
        if (!SOLUTIONS.has(type)) {
            throw Error(`Component ${id} (a \`<${type}>\`) is not a solution.`);
        }
        return c;
    }

    /** The cells and values a property request writes, or the actions
     * it runs, or why it is refused. `alone` says whether it is the only
     * change of its request that moves a part of its component (#3369). */
    _write(
        bridge: CellsBridge,
        { component, property: prop, index, value }: PropertyRequest,
        alone: boolean,
    ):
        | { pairs: [number, number][]; points: boolean }
        | {
              act: { action: string; args: () => number[] };
              refused?: RefusalReason;
          }
        | {
              actions: string[];
              arg: () => number;
              latex?: () => number;
              refused?: RefusalReason;
          }
        | { reason: RefusalReason } {
        const c = bridge._componentById.get(component);
        if (c === undefined || c === NONE) {
            return { reason: this._readOnly() ? "readOnly" : "notEditable" };
        }
        const type = bridge.table.componentType(c);
        if (this._readOnly() && !this._navigation(type, prop)) {
            return { reason: "readOnly" };
        }
        const widget = widgetOf(type, prop);
        if (widget !== undefined) {
            if (index !== undefined) return { reason: "notEditable" };
            const refusal = this._widgetRefusal(bridge, c, widget);
            if (refusal) return { reason: refusal };
            const write: WidgetWrite = widget.write(bridge, c, value);
            switch (write.kind) {
                case "refused":
                    return { reason: write.reason };
                case "cells":
                    return { pairs: write.pairs, points: !!write.points };
                case "act":
                    return {
                        act: {
                            action: write.action,
                            args: () => write.args,
                        },
                    };
            }
        }
        const property = propertiesOf(type).get(prop);
        if (property === undefined) return { reason: "notEditable" };
        const core = bridge.core;
        // A shape over a repeat's points (ADR 0075) holds no vertices of
        // its own: they are the points', and a write of them, or of one,
        // is of the points' coordinates, as the cells bridge's move.
        const over =
            prop === "vertices" &&
            (core.prop_cells(c, prop) as Uint32Array).length === 0
                ? vertexCells(bridge.table, c)
                : [];
        if (over.length > 0) {
            return this._writeOverPoints(bridge, c, over, index, value, alone);
        }
        // One item of a list is the list's prop of that item (`vertex2`).
        const item =
            index === undefined ? undefined : core.item_prop(c, prop, index);
        if (index !== undefined && item === undefined) {
            return { reason: "notEditable" };
        }
        const target = item ?? targetProp(bridge, c, prop, property);
        // What its drag flags forbid a reader to move (`draggable`, or a
        // part's own: `verticesDraggable`, ...) is refused, as the current
        // core's move actions drop such a drag (ADR 0120, #3369). A disabled
        // input takes no reader's change (INHERITANCE-1.4, ADR 0122),
        // however its cells are shared.
        // A reader's navigation in a read-only document, drawn disabled
        // throughout, still goes through (CORE-REQUESTS row 78).
        const navigation = this._readOnly() && this._navigation(type, prop);
        if (
            !core.is_writable_prop(c, target) ||
            (core.comp_disabled(c) && !navigation)
        ) {
            return { reason: "notEditable" };
        }
        if (core.is_drag_refused(c, prop, item !== undefined, alone)) {
            return { reason: this._dragRefusal(bridge, c) };
        }
        const cells = Array.from(core.prop_cells(c, target) as Uint32Array);
        // An edit typed into an input is held until it is entered, whatever
        // holds the value it is bound to: only the entry snaps back
        // (INTERACTION-1.1, #4329). An input fixed itself takes none.
        const ownFixed = this._isFixed(bridge, c);
        const edit = prop === "immediateValue" && !ownFixed;
        const held = !edit && refusedByHold(core, c, target, cells);
        // Its entry is refused, and the edit dropped: the core's own entry
        // (`updateValue`) snaps the input back to the value it holds.
        if (
            held &&
            prop === "value" &&
            !ownFixed &&
            index === undefined &&
            (core.prop_cells(c, "immediateValue") as Uint32Array).length > 0
        ) {
            return {
                act: { action: "updateValue", args: () => [] },
                refused: "fixed",
            };
        }
        if (held) {
            // Held where it is: a location (a point's, a shape's) by a
            // fixLocation, unless the component itself is fixed; any other
            // value (an input's, bound to a fixed component) by a fixed.
            return {
                reason:
                    this._isFixed(bridge, c) || !core.is_point_prop(c, target)
                        ? "fixed"
                        : "fixLocation",
            };
        }
        // The edit being typed is the input's action (`updateImmediateValue`),
        // and its value that edit entered (`updateValue`), as the core says
        // (#3277), with the value encoded as its `immediateValue` holds it.
        // A math input's value given as LaTeX is what its editor holds,
        // typed and entered as Enter enters it (#3597), as a number by one
        // bound to a number (#3460); as text, a plain write.
        const typed =
            type === "mathInput" &&
            latexOf(value) !== undefined &&
            index === undefined;
        const typedAndEntered = typed && prop === "value";
        const actions =
            index !== undefined
                ? []
                : typedAndEntered
                  ? ["updateImmediateValue", "updateValue"]
                  : (core.write_actions(c, prop) as string[]);
        if (actions.length > 0) {
            const [edit] = core.prop_cells(c, "immediateValue") as Uint32Array;
            // Encoded when its action runs: a tick drops a typed text no
            // cell holds (ADR 0121), and other actions may run first.
            const arg = () => encodeValue(bridge, c, edit, value) ?? NaN;
            // LaTeX typed is sent with the edit, as the field holds it, for
            // the core to draw and keep as typed (#3627, row 92).
            const latex = typed
                ? () => core.typed_text(latexOf(value)!)
                : undefined;
            return edit === undefined ||
                encodeValue(bridge, c, edit, value) === undefined
                ? { reason: "invalidValue" }
                : {
                      actions,
                      arg,
                      ...(latex ? { latex } : {}),
                      // Entered into an input bound to a number, what is no
                      // number is refused, and its edit is dropped: the
                      // input shows its number again (INTERACTION-1.1).
                      ...(typedAndEntered &&
                      encodeValue(bridge, c, cells[0], value) === undefined
                          ? { refused: "invalidValue" as const }
                          : {}),
                  };
        }
        // Opening a solution asks the host first (`revealSolution`).
        if (SOLUTIONS.has(type) && prop === "open" && value !== false) {
            return { reason: "notEditable" };
        }
        // An array of points, `[[x, y], …]`, is its coordinates in order.
        const flat = Array.isArray(value) ? value.flat() : undefined;
        // One point in the plane, `[x, y]` as a drag gives it, written to a
        // point of one or three coordinates: its first alone, or its first
        // two with its third kept, as the current core's movePoint (#2989).
        const planar =
            flat !== undefined &&
            flat.length === 2 &&
            (cells.length === 1 || cells.length === 3) &&
            core.is_coords_prop(c, target);
        if (planar) cells.splice(2);
        const values = planar
            ? flat.slice(0, cells.length)
            : cells.length === 1 &&
                item === undefined &&
                !isArrayProperty(property)
              ? [value]
              : flat !== undefined && flat.length === cells.length
                ? flat
                : undefined;
        if (values === undefined) return { reason: "invalidValue" };
        const pairs: [number, number][] = [];
        for (let i = 0; i < cells.length; i++) {
            const encoded = encodeValue(bridge, c, cells[i], values[i]);
            if (encoded === undefined) return { reason: "invalidValue" };
            pairs.push([cells[i], encoded]);
        }
        return { pairs, points: core.is_point_prop(c, target) };
    }

    /** A write of the vertices of shape `c` over a repeat's points,
     * `over` (`[xCell, yCell]` each), whole or, with `index`, one: a point
     * group of the points' coordinates, refused as a list of points is. */
    _writeOverPoints(
        bridge: CellsBridge,
        c: number,
        over: [number, number][],
        index: number | undefined,
        value: unknown,
        alone: boolean,
    ):
        | { pairs: [number, number][]; points: boolean }
        | { reason: RefusalReason } {
        const core = bridge.core;
        const moved =
            index === undefined
                ? over
                : over[index - 1] !== undefined
                  ? [over[index - 1]]
                  : [];
        if (moved.length === 0 || core.comp_disabled(c)) {
            return { reason: "notEditable" };
        }
        if (core.is_drag_refused(c, "vertices", index !== undefined, alone)) {
            return { reason: this._dragRefusal(bridge, c) };
        }
        const cells = moved.flat();
        if (cells.some((k) => core.is_held(k))) {
            return {
                reason: this._isFixed(bridge, c) ? "fixed" : "fixLocation",
            };
        }
        const flat = Array.isArray(value) ? value.flat() : undefined;
        if (flat === undefined || flat.length !== cells.length) {
            return { reason: "invalidValue" };
        }
        const pairs: [number, number][] = [];
        for (let i = 0; i < cells.length; i++) {
            const encoded = encodeValue(bridge, c, cells[i], flat[i]);
            if (encoded === undefined) return { reason: "invalidValue" };
            pairs.push([cells[i], encoded]);
        }
        return { pairs, points: true };
    }

    /** Why widget property `widget` of component `c` may not be written
     * now: it is drawn only in a graph and `c` is in none, its guard is
     * not writable, or a hold refuses it. None when it may be. */
    _widgetRefusal(
        bridge: CellsBridge,
        c: number,
        { guard, inGraph }: { guard?: string; inGraph?: boolean },
    ): RefusalReason | undefined {
        if (inGraph && !inAGraph(bridge, c)) return "notEditable";
        if (guard === undefined) return undefined;
        const core = bridge.core;
        if (!core.is_writable_prop(c, guard)) return "notEditable";
        // A value's drag by its anchor, which its `draggable` may forbid
        // (INHERITANCE-1.3), as any property's (`_write`).
        if (
            guard === "anchorX" &&
            core.is_drag_refused(c, "anchor", false, true)
        ) {
            return this._dragRefusal(bridge, c);
        }
        const cells = Array.from(core.prop_cells(c, guard) as Uint32Array);
        if (cells.some((k) => core.is_held(k))) {
            // As a write's (`_write`): a location by a fixLocation, any
            // other value (a text input's, bound to a fixed text) by a fixed.
            return this._isFixed(bridge, c) || !core.is_point_prop(c, guard)
                ? "fixed"
                : "fixLocation";
        }
        return undefined;
    }

    /** Why the core refuses a drag of component `c` (`is_drag_refused`): it
     * is fixed where it sits, as a reference in a fixed graph is, whose
     * cells its source, not fixed, still moves (#5802); else its drag flags
     * forbid it. */
    _dragRefusal(bridge: CellsBridge, c: number): RefusalReason {
        return this._isFixed(bridge, c) ? "fixed" : "notEditable";
    }

    /** Whether component `c`'s `fixed` holds it, rather than its
     * `fixLocation` or `fixAxes`. */
    _isFixed(bridge: CellsBridge, c: number): boolean {
        const [fixed] = bridge.core.prop_cells(c, "fixed") as Uint32Array;
        return fixed !== undefined && bridge.table.value(fixed) === 1;
    }

    _readOnly(): boolean {
        return this._flags.readOnly ?? DEFAULT_FLAGS.readOnly;
    }

    /** Whether `prop` of a `type` is a reader's navigation, which a
     * read-only document still takes (CORE-REQUESTS row 78, the
     * JavaScript core's `overrideReadOnly`): a paginator's page, a
     * division's, a hint's or a solution's open state. */
    _navigation(type: string, prop: string): boolean {
        return (
            (type === "paginator" && prop === "currentPage") ||
            (NAVIGATED_DIVISIONS.has(type) && prop === "open")
        );
    }

    /** The props of component `c` a consumer may request now: its type's
     * public props whose cells are all interactive and none held, and
     * whose drag flags let them move; none on a read-only document. Of a
     * list whose items differ, the entry says which items may be written
     * alone (`items`) and whether the whole may (`whole: false`, #3369). */
    /** The public props of component `c` a request could write at all
     * (`is_writable_prop`), cached per component: what `_writable` narrows
     * by what holds them now. */
    _writableCandidates(bridge: CellsBridge, c: number): string[] {
        let candidates = this._writableCache.get(c);
        if (candidates === undefined) {
            candidates = [];
            for (const [name, property] of propertiesOf(
                bridge.table.componentType(c),
            )) {
                if (
                    bridge.core.is_writable_prop(
                        c,
                        targetProp(bridge, c, name, property),
                    )
                ) {
                    candidates.push(name);
                }
            }
            this._writableCache.set(c, candidates);
        }
        return candidates;
    }

    _writable(bridge: CellsBridge, c: number): EditableProperty[] {
        if (this._readOnly()) {
            // Only a reader's navigation (CORE-REQUESTS row 78).
            const type = bridge.table.componentType(c);
            return widgetsOf(type)
                .filter(
                    ([name, widget]) =>
                        this._navigation(type, name) &&
                        this._widgetRefusal(bridge, c, widget) === undefined,
                )
                .map(([name]) => ({ property: name }));
        }
        const core = bridge.core;
        if (core.comp_disabled(c)) return [];
        const candidates = this._writableCandidates(bridge, c);
        const type = bridge.table.componentType(c);
        const properties = propertiesOf(type);
        const free = (prop: string) =>
            !refusedByHold(
                core,
                c,
                prop,
                Array.from(core.prop_cells(c, prop) as Uint32Array),
            );
        const out: EditableProperty[] = [];
        for (const name of candidates) {
            const target = targetProp(bridge, c, name, properties.get(name)!);
            const whole =
                !core.is_drag_refused(c, name, false, true) && free(target);
            // A list's items, each written alone.
            const items: number[] = [];
            let count = 0;
            for (let k = 1; ; k++) {
                const item = core.item_prop(c, name, k);
                if (item === undefined) break;
                count = k;
                if (
                    core.is_writable_prop(c, item) &&
                    !core.is_drag_refused(c, name, true, true) &&
                    free(item)
                ) {
                    items.push(k);
                }
            }
            if (!whole && items.length === 0) continue;
            out.push({
                property: name,
                ...(items.length < count ? { items } : {}),
                ...(whole ? {} : { whole: false as const }),
            });
        }
        // A widget property (ADR 0120, Decision 4): writable whole, while
        // the core's holds and the read-only flag allow.
        for (const [name, widget] of widgetsOf(type)) {
            if (
                !out.some((w) => w.property === name) &&
                this._widgetRefusal(bridge, c, widget) === undefined
            ) {
                out.push({ property: name });
            }
        }
        return out;
    }

    /** An element as the API returns it, with its `writable` props. */
    /** The tree the core's view holds (ADR 0120, step 5), as the API
     * sends it. */
    _coreTree(bridge: CellsBridge): Tree {
        // A document made with `render: false` keeps no view, and a read
        // does not turn one on.
        if (!this._render) throw new NotRenderedError();
        const json = bridge.core.view_tree_json();
        if (!json) throw Error("The core's view is not enabled.");
        const tree = parseView(json) as Tree;
        this._positionErrors(bridge, Object.values(tree.elements));
        return tree;
    }

    /** Give each error box among `elements` the `position` the document's
     * diagnostics give the diagnostic it shows (`getDiagnostics`), so a
     * viewer can say where it was found though two share a message, and
     * its `code` and `args`, as a parser's `DastError` has them, so a
     * viewer can say it in the reader's language (#1568). Which diagnostic
     * a box shows is the view's (`view_error_diagnostic`), or `diagnosticOf`'s
     * for a tree the view drew apart (`showReference`). */
    _positionErrors(
        bridge: CellsBridge,
        elements: Iterable<Element | undefined>,
        diagnosticOf: (id: number) => number | undefined = (id) =>
            bridge.core.view_error_diagnostic(id),
    ) {
        let nodes: any[] | undefined;
        for (const e of elements) {
            if (e?.kind !== "error") continue;
            const i = diagnosticOf(e.id);
            const d = i === undefined ? undefined : bridge.diagnostics[i];
            if (!d) continue;
            nodes ??= this._dast ? dastNodes(this._dast) : [];
            const { position, code, args } = cellsDiagnosticRecord(
                d,
                nodes,
                this._source,
            );
            if (position) e.position = position;
            const coded: CodedErrorBox = e;
            if (code) coded.code = code;
            if (args) coded.args = args;
        }
    }

    /** `e` with the props a request may change, which the core's view
     * leaves to the document. Its id is its component's, as the bridge
     * numbers them (the parity check holds the two equal). */
    _withWritable(bridge: CellsBridge, e: Element): Element {
        if (e.kind === "component") {
            const c = bridge._componentById.get(e.id);
            if (c !== undefined && c !== NONE) {
                e.editableProperties = this._writable(bridge, c);
            }
        }
        return e;
    }

    // --- Credit -----------------------------------------------------------

    /** Answer `c` as a result reports it, without what it submitted. */
    _answer(bridge: CellsBridge, c: number): AnswerChange | undefined {
        const { table } = bridge;
        const id = bridge._idByComponent.get(c);
        if (id === undefined) return undefined;
        const value = (prop: string) => {
            const cell = table.cell(c, prop);
            return cell === undefined ? NaN : table.value(cell);
        };
        const answerNumber = this._answerNumbers.get(table.node(c));
        const name = table.name(c);
        const componentType = table.componentType(c);
        const maxNumAttempts = value("maxNumAttempts");
        const numAttemptsLeft = value("numAttemptsLeft");
        return {
            component: id,
            ...(componentType !== "answer" ? { componentType } : {}),
            ...(answerNumber !== undefined ? { answerNumber } : {}),
            ...(name ? { name } : {}),
            rootName: bridge.rootName(c),
            creditAchieved: bridge.credit(c),
            numSubmissions: value("numSubmissions") || 0,
            ...(Number.isFinite(maxNumAttempts) ? { maxNumAttempts } : {}),
            ...(Number.isFinite(numAttemptsLeft) ? { numAttemptsLeft } : {}),
        };
    }

    /** Into `result`, each answer that changed since last reported and
     * what each submitted since; without a result, only what is now
     * reported. */
    _reportCredit(bridge: CellsBridge, result?: Update) {
        const submitted = new Map<number, AnswerChange["submitted"]>();
        if (result) {
            for (const event of submittedEvents(bridge, this._answerNumbers)) {
                if (!("answerNumber" in event.object)) {
                    this._checkWorkEvents.push(event);
                    continue;
                }
                const {
                    response,
                    responseText,
                    responseSources,
                    componentTypes,
                    numSubmissions,
                    numAttemptsLeft,
                } =
                    event.result as unknown as Required<AnswerChange>["submitted"];
                submitted.set(event.object.componentIdx as number, {
                    response,
                    responseText,
                    responseSources,
                    componentTypes,
                    numSubmissions,
                    numAttemptsLeft,
                    context: event.context as unknown as SubmissionContext,
                });
            }
        }
        const changes: AnswerChange[] = [];
        // An answer's report changes only with its own cells, an
        // ancestor's (a container's attempt cap) or a descendant's (its
        // inputs), among the cells the ticks changed; each is reported
        // the first time, and one submitted is reported again.
        // After a rebuild the cells are numbered anew: every answer.
        const all =
            this._reportedAnswers.size === 0 || this._rebuiltSinceReport;
        this._rebuiltSinceReport = false;
        const near = all ? null : this._answersNear(bridge);
        const answers = bridge.answers();
        const answerSet = new Set(answers);
        // An answer as it changes; a block scored as one (a `<matching>`)
        // when it is submitted, as the current core records it.
        const blocks = bridge
            .scored()
            .filter(
                (c) =>
                    !answerSet.has(c) &&
                    submitted.has(bridge._idByComponent.get(c) ?? -1),
            );
        for (const c of [...answers, ...blocks]) {
            if (
                near &&
                !near.has(c) &&
                !submitted.has(c) &&
                !blocks.includes(c)
            )
                continue;
            const answer = this._answer(bridge, c);
            if (!answer) continue;
            const json = JSON.stringify(answer);
            const sub = submitted.get(answer.component);
            // Said of the submission only where another of the same answer
            // followed it in this call.
            if (sub?.numSubmissions === answer.numSubmissions) {
                delete sub.numSubmissions;
                delete sub.numAttemptsLeft;
            } else if (sub?.numAttemptsLeft === null) {
                delete sub.numAttemptsLeft;
            }
            if (json !== this._reportedAnswers.get(answer.component) || sub) {
                changes.push(sub ? { ...answer, submitted: sub } : answer);
                this._reportedAnswers.set(answer.component, json);
            }
        }
        if (result && changes.length > 0) result.answers = changes;
    }

    // --- Internals ------------------------------------------------------

    /** Load `_dast` into a new core, at `state`; the old core is freed only
     * once the new one loaded. */
    _loadDocument(
        state: string | undefined,
        { refuseUnrestorable = false } = {},
    ): void {
        const dast = drawnAs(this._dast!, this._drawFlags());
        const words = cellsWords(dast, this._locale);
        const nested = nestedWords(dast, this._locale);
        const options: CellsLoadOptions = {
            variant: this._variantIndex,
            state,
            ...(this._attempt.maxNumAttempts != null
                ? { maxNumAttempts: this._attempt.maxNumAttempts }
                : {}),
            autoSubmit: this._attempt.autoSubmit ?? false,
            initializeCounters: this._initializeCounters,
            // A document that renders computes what its renderers and
            // graders read; one that does not is read by property, so it
            // computes every prop.
            // and so does one with references to show, which read cells
            // nothing of the document reads.
            prune: this._prune && this._references.sites.length === 0,
            words: words.core,
            describe: words.describe,
            nestedWords: nested,
            source: this._source,
            sites: this._references.sites,
            // A change of it is a new load (`setFlags`): the planners read
            // it (answer.show-correctness).
            showCorrectness: this._display().showCorrectness !== false,
            // So is `showFeedback`: the planners give no feedback without
            // it (#2993).
            showFeedback: this._display().showFeedback !== false,
            // And `solutionDisplayMode`, which fixes every solution's
            // `open` where the reader can't change it (#4529).
            solutionDisplayMode: this._display().solutionDisplayMode,
            loadSeed: this._loadSeed,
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
                coreStopped(err, undefined)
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
        this._writableCache.clear();
        this._cellOwner = undefined;
        this._changedCells.clear();
        this._tickRefusals = [];
        this._generation = this._core.generation();
        bridge.words = words.bridge;
        bridge.nestedWords = nested;
        this._applyFlags(bridge);
        if (this._styleOverrides !== undefined) {
            bridge.core.set_style_overrides(this._styleOverrides);
        }
        // A state saved mid-drag comes back with no drag open (A20): every
        // sort follows its operands, before anything reads it.
        this._openDrag = undefined;
        bridge.core.pin_sorts(false);
        // The tree is the core's own (ADR 0120, step 5): it withholds
        // what the display flags hide, so a change of them reloads.
        if (this._render) this._enableView(bridge);
    }

    /** Keep the core's view (ADR 0120, step 5) under the display flags,
     * in the document's words. */
    _enableView(bridge: CellsBridge) {
        bridge.core.view_enable(
            JSON.stringify(this._display()),
            JSON.stringify(bridge.words),
            this._salt,
            bridge.nestedViewWords,
        );
    }

    /** A new load of the same source, at `state`, diffed against what the
     * viewer holds: element ids follow stable component identity, so a
     * reload sends only what differs. */
    _reload(
        state: string | undefined,
        options: { refuseUnrestorable?: boolean } = {},
    ): Update {
        const failed = this._run(() => {
            // What the viewer holds, to compare the new load with.
            if (this._render && this._bridge) this._holdSent(this._bridge);
            this._loadDocument(state, options);
        });
        return failed ?? this._result({ snapshotChanged: true });
    }

    /** Keep the elements as the viewer holds them, whole, in `_sent`, for
     * the next diff to compare a new load with. */
    _holdSent(bridge: CellsBridge) {
        const tree = this._coreTree(bridge);
        this._sent.clear();
        for (const e of Object.values(tree.elements)) {
            this._sent.set(e.id, JSON.stringify(this._withWritable(bridge, e)));
        }
        this._wholeDiff = true;
    }

    _applyFlags(bridge: CellsBridge) {
        const flags = { ...DEFAULT_FLAGS, ...stripUndefined(this._flags) };
        bridge.autoSubmit = this._attempt.autoSubmit ?? false;
        bridge.setReadOnly(flags.readOnly);
        bridge.display = this._display();
    }

    /** The display flags the bridge applies: the JavaScript viewer's
     * `forceShowCorrectness` shows correctness, and its
     * `forceShowSolution` shows the solutions `"none"` withholds. */
    _display() {
        const flags = { ...DEFAULT_FLAGS, ...stripUndefined(this._flags) };
        return {
            showCorrectness:
                flags.showCorrectness ||
                this._force.forceShowCorrectness === true,
            showFeedback: flags.showFeedback,
            showHints: flags.showHints,
            solutionDisplayMode:
                flags.solutionDisplayMode === "none" &&
                this._force.forceShowSolution === true
                    ? "button"
                    : flags.solutionDisplayMode,
        };
    }

    /** The flags that say how the source is drawn (`graphRenderer`,
     * `revealCascades`), which the document applies to the source it
     * loads (`drawnAs`). */
    _drawFlags() {
        return {
            graphRenderer: this._flags.graphRenderer ?? null,
            revealCascades: this._flags.revealCascades ?? false,
            // `readOnly` draws everything disabled (INHERITANCE, the
            // implementation notes), as the JavaScript viewer does.
            forceDisable:
                this._force.forceDisable === true ||
                (this._flags.readOnly ?? DEFAULT_FLAGS.readOnly),
            forceShowCorrectness: this._force.forceShowCorrectness ?? false,
            // But a reader still turns pages (CORE-REQUESTS row 78).
            keepNavigation:
                this._force.forceDisable !== true &&
                (this._flags.readOnly ?? DEFAULT_FLAGS.readOnly),
        };
    }

    _stateMismatch(snapshot: Snapshot): string | undefined {
        const mismatch = snapshotMismatch(snapshot, {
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
                return "another minor release of the core saved it";
            default:
                return "it is in a format this release does not read";
        }
    }

    /** A call refused before it reached the core, with why: a failure
     * (`cells-refused`), the document as it was. */
    _refused(message: string): Update {
        let credit: DocumentCredit | undefined;
        try {
            const bridge = this._bridge;
            if (bridge) {
                credit = { creditAchieved: bridge.credit(bridge.table.root()) };
            }
        } catch {
            credit = undefined;
        }
        return failed(message, "cells-refused", credit);
    }

    /** Run a call into the core; a panic makes the document's fatal
     * result, and any other error is the call's failure. Returns the
     * failed result, or undefined when the call ran. */
    _run(call: () => void): Update | undefined {
        try {
            call();
            return undefined;
        } catch (err) {
            const panic = this._core.takePanicMessage();
            const message =
                panic ?? (err instanceof Error ? err.message : String(err));
            if (coreStopped(err, panic)) {
                // The instance is poisoned: its core is dropped without
                // `free`, and every call returns this until a reload.
                this._bridge = undefined;
                this._core.reset();
                this._fatal = failed(
                    `${FATAL_PREFIX} ${message}. Load the document again, from its last saved state.`,
                    "cells-fatal",
                );
                return this._fatal;
            }
            return this._refused(message);
        }
    }

    /** What a call produced (A17): the credit and the wake time, whole;
     * the diff since the last update; what the ticks refused; and the
     * diagnostics on a load, or when a call compiled the document again
     * (step D: a run makes none). */
    _result({
        snapshotChanged = false,
        alwaysDiagnostics = false,
    }: {
        snapshotChanged?: boolean;
        alwaysDiagnostics?: boolean;
    } = {}): Update {
        const bridge = this._loaded();
        const result: Update = {
            ok: true,
            credit: { creditAchieved: 0 },
            nextWakeAt: null,
            snapshotChanged,
            questions: [],
            refusedRequests: this._tickRefusals.splice(0),
        };
        // What the call produced is read from the core too, so a failure
        // reading it fails the call, as one in the call itself does.
        const failed = this._run(() => {
            if (snapshotChanged) this._reportCredit(bridge, result);
            result.credit = {
                creditAchieved: bridge.credit(bridge.table.root()),
            };
            if (this._render) result.tree = this._diff(bridge);
            // When the host next calls `setTime`: at once (the last time it
            // said, which has passed) while an animation waits to learn it.
            const wake = bridge.core.next_wake_at();
            if (!Number.isNaN(wake)) {
                result.nextWakeAt =
                    wake === -Infinity ? (this._now ?? 0) : wake;
            }
            const diagnostics = this._diagnostics(bridge);
            // The same records as the last sent are not compared again.
            const same = diagnostics === this._sentDiagnosticRecords;
            const json = same
                ? this._sentDiagnostics
                : JSON.stringify(diagnostics);
            if (alwaysDiagnostics || json !== this._sentDiagnostics) {
                result.diagnostics = [...diagnostics];
                this._sentDiagnostics = json;
            }
            this._sentDiagnosticRecords = diagnostics;
        });
        // What the ticks changed is read: the credit's report and the
        // diff have used it.
        this._changedCells.clear();
        return failed ?? result;
    }

    /** What changed in the tree since the last result: after a load or a
     * reload, whole elements that differ from what was returned (every one
     * after a load); else the core's own changes of the ticks since, each
     * new element with its `writable`, and the `writable` of every other
     * that changed. */
    _diff(bridge: CellsBridge): TreeChanges {
        if (this._wholeDiff) return this._wholeElementsDiff(bridge);
        const json = bridge.core.view_take_changes_json();
        const diff: TreeChanges = json
            ? (parseView(json) as TreeChanges)
            : { elements: {} };
        const whole = (change: ElementChange | undefined) =>
            change && "element" in change ? change.element : undefined;
        this._positionErrors(bridge, Object.values(diff.elements).map(whole));
        for (const change of Object.values(diff.elements)) {
            const e = whole(change);
            if (!e) continue;
            this._withWritable(bridge, e);
            if (e.kind === "component") {
                this._sentWritable.set(
                    e.id,
                    JSON.stringify(e.editableProperties),
                );
            }
        }
        // What a request may change follows what holds it (`fixed="$b"`),
        // which any tick may change: a component's own flags (`fixed`,
        // `disabled`, its drag flags), or an ancestor's, among the cells
        // the ticks changed. What holds its cells changes only in a rebuild,
        // whose whole elements are sent again. So a component none of whose
        // cells, nor an ancestor's, changed keeps its `writable`, and the
        // work is bounded by what the ticks changed, not by the document.
        const touched = this._touchedComponents(bridge);
        for (const [id, before] of this._sentWritable) {
            if (whole(diff.elements[id])) continue;
            const c = bridge._componentById.get(id);
            if (c === undefined || c === NONE) continue;
            // A component with no prop a request could ever write has
            // none writable after any tick: most of a document's elements.
            if (this._writableCandidates(bridge, c).length === 0) continue;
            if (!this._touched(bridge, c, touched)) continue;
            const writable = this._writable(bridge, c);
            const now = JSON.stringify(writable);
            if (now === before) continue;
            this._sentWritable.set(id, now);
            const change = (diff.elements[id] ??= {});
            if (!("element" in change)) change.editableProperties = writable;
        }
        return diff;
    }

    /** The answers a cell the ticks changed is near: of the answer, of
     * an ancestor of it, or of a descendant of it. */
    _answersNear(bridge: CellsBridge): Set<number> {
        const touched = this._touchedComponents(bridge);
        const out = new Set<number>();
        if (touched.size === 0) return out;
        const answers = new Set(bridge.answers());
        for (const c of answers) {
            if (this._touched(bridge, c, touched)) out.add(c);
        }
        // An answer above a touched component (its inputs).
        for (const t of touched) {
            for (
                let k: number | null = t;
                k !== null;
                k = bridge.table.parent(k)
            ) {
                if (answers.has(k)) out.add(k);
            }
        }
        return out;
    }

    /** The components a cell the ticks changed belongs to. */
    _touchedComponents(bridge: CellsBridge): Set<number> {
        const owner = this._ownerOfCells(bridge);
        const out = new Set<number>();
        for (const cell of this._changedCells) {
            const c = owner[cell];
            if (c !== undefined && c >= 0) out.add(c);
        }
        return out;
    }

    /** Whether `c` or an ancestor of it is among `touched`. */
    _touched(bridge: CellsBridge, c: number, touched: Set<number>): boolean {
        if (touched.size === 0) return false;
        for (let k: number | null = c; k !== null; k = bridge.table.parent(k)) {
            if (touched.has(k)) return true;
        }
        return false;
    }

    /** Each cell's component (`propBase`/`propCells` of the table), -1 for
     * a cell of none; built once per load or rebuild. */
    _ownerOfCells(bridge: CellsBridge): Int32Array {
        if (this._cellOwner) return this._cellOwner;
        bridge.table.sync();
        const { propBase, propCells } = bridge.table.cols;
        const owner = new Int32Array(bridge.table.cols.cells.length).fill(-1);
        for (let c = 0; c < propBase.length; c++) {
            const end =
                c + 1 < propBase.length ? propBase[c + 1] : propCells.length;
            for (let i = propBase[c]; i < end; i++) {
                const cell = propCells[i];
                if (cell < owner.length) owner[cell] = c;
            }
        }
        this._cellOwner = owner;
        return owner;
    }

    /** Whole elements that differ from `_sent`; `_sent` is let go
     * after. */
    _wholeElementsDiff(bridge: CellsBridge): TreeChanges {
        const tree = this._coreTree(bridge);
        // The core's own changes, kept since the last call, are let go.
        bridge.core.view_take_changes_json();
        const diff: TreeChanges = { elements: {} };
        this._sentWritable.clear();
        for (const element of Object.values(tree.elements)) {
            const e = this._withWritable(bridge, element);
            if (e.kind === "component") {
                this._sentWritable.set(
                    e.id,
                    JSON.stringify(e.editableProperties),
                );
            }
            if (this._sent.get(e.id) !== JSON.stringify(e)) {
                diff.elements[e.id] = { element: e };
            }
        }
        this._sent.clear();
        this._wholeDiff = false;
        return diff;
    }

    _diagnostics(bridge: CellsBridge): DiagnosticRecord[] {
        // The same as the last time while the build's are: they are
        // replaced only when the document is compiled, and making the
        // records reads the DAST.
        const memo = this._diagnosticsMemo;
        if (memo && memo.build === bridge.diagnostics) return memo.records;
        const records = cellsDiagnosticRecords(
            bridge.diagnostics,
            this._dast,
            this._source,
        );
        this._diagnosticsMemo = { build: bridge.diagnostics, records };
        return records;
    }

    /** The records `_sentDiagnostics` is the JSON of. */
    _sentDiagnosticRecords: DiagnosticRecord[] | undefined;

    /** What `_diagnostics` last made, and from what. */
    _diagnosticsMemo:
        | {
              build: unknown;
              records: DiagnosticRecord[];
          }
        | undefined;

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

/** The prop of component `c` a request on its prop `name` writes: a math
 * value's expression where it holds one (as `readProperty` reads it), else
 * the prop itself. */
function targetProp(
    bridge: CellsBridge,
    c: number,
    name: string,
    property: PropertyType,
): string {
    const core = bridge.core;
    // The edit being typed, which the input's action takes (#3277), may
    // be asked for when its `value` may.
    if (name === "immediateValue" && core.write_actions(c, name).length > 0) {
        const value = propertiesOf(bridge.table.componentType(c)).get("value");
        if (value !== undefined) return targetProp(bridge, c, "value", value);
    }
    // What a reader moves in the prop's place, as the core says (a
    // circle's `center` is its numerical center).
    const written = core.write_prop(c, name);
    if (written !== name) return written;
    if (
        name === "value" &&
        (property.type === "math" || property.type === "coords")
    ) {
        const [expr] = core.prop_cells(c, "expr") as Uint32Array;
        if (
            expr !== undefined &&
            core.cell_holds(expr) === "math" &&
            core.cell_class(expr) !== "constant"
        ) {
            return "expr";
        }
    }
    return name;
}

/** The actions of a `<callAction>` that turn a page, or open or close a hint
 * or a solution. */
const NAVIGATING_ACTIONS = new Set([
    "setpage",
    "revealhint",
    "closehint",
    "revealsolution",
    "closesolution",
]);

/** Whether `node` is a button that only navigates (INHERITANCE-1.4, #5504): a
 * `<callAction>` of one of those actions, or a `<triggerSet>` of them. */
function navigates(node: DastElement): boolean {
    const name = node.name.toLowerCase();
    if (name === "triggerset") {
        const pressed = node.children.filter(
            (child): child is DastElement =>
                child.type === "element" &&
                child.name.toLowerCase() !== "label",
        );
        return pressed.length > 0 && pressed.every(navigates);
    }
    if (name !== "callaction") return false;
    return Object.entries(node.attributes).some(
        ([k, attribute]) =>
            k.toLowerCase() === "actionname" &&
            attribute.children.length === 1 &&
            attribute.children[0].type === "text" &&
            NAVIGATING_ACTIONS.has(
                attribute.children[0].value.trim().toLowerCase(),
            ),
    );
}

/** `dast` as the draw flags say to draw it (ADR 0120, migration step 10):
 * with `graphRenderer`, every `<graph>` drawn by that renderer, whatever
 * its `renderer` attribute says; with `revealCascades`, every `<cascade>`
 * showing every step (`revealAll`). A copy; `dast` itself is unchanged.
 * PreTeXt export sets both, in place of rewriting the source.
 *
 * The JavaScript viewer's `force*` props, which it applies to what its
 * renderers are given and never to the core (`forceRendererState`):
 * `forceDisable`, everything disabled; `forceShowCorrectness`, every
 * `showCorrectness` true (and the flag, `_display`). This core takes no
 * `suppressCheckWork` and no `hide` on a solution (an error at each), so
 * check work and solutions are shown already: `forceUnsuppressCheckWork`
 * draws nothing differently, and `forceShowSolution` only shows the
 * solutions `solutionDisplayMode` `"none"` withholds (`_display`). */
function drawnAs(
    dast: DastRoot,
    {
        graphRenderer,
        revealCascades,
        forceDisable = false,
        forceShowCorrectness = false,
        keepNavigation = false,
    }: {
        graphRenderer: string | null;
        revealCascades: boolean;
        forceDisable?: boolean;
        forceShowCorrectness?: boolean;
        keepNavigation?: boolean;
    },
): DastRoot {
    if (
        graphRenderer === null &&
        !revealCascades &&
        !forceDisable &&
        !forceShowCorrectness
    ) {
        return dast;
    }
    const set = (node: DastElement, name: string, value: string) => {
        node.attributes[name] = {
            type: "attribute",
            name,
            children: [{ type: "text", value }],
        };
    };
    const copy = structuredClone(dast);
    // Every element, walked here: the parser's `visit` would bring the
    // parser into the cells worker, which carries none.
    // `held`: in something the author wrote a `disabled` on.
    const walk = (nodes: DastNodes[], held = false) => {
        for (const node of nodes) {
            if (node.type !== "element") continue;
            if (node.name === "graph" && graphRenderer !== null) {
                set(node, "renderer", graphRenderer);
            } else if (node.name === "cascade" && revealCascades) {
                set(node, "revealAll", "true");
            }
            // An attribute's name is matched in any case, as written.
            const named = (name: string) =>
                Object.keys(node.attributes).filter(
                    (k) => k.toLowerCase() === name.toLowerCase(),
                );
            const heldHere = named("disabled").length > 0;
            // Disabled from the document down (INHERITANCE-1.5), and
            // wherever a `disabled` is written: only what takes it is given
            // it (INHERITANCE-1.4).
            if (
                forceDisable &&
                keepNavigation &&
                node.name === "paginatorControls"
            ) {
                // Its buttons only turn pages: as written, else enabled.
                if (named("disabled").length === 0) {
                    set(node, "disabled", "false");
                }
            } else if (
                forceDisable &&
                keepNavigation &&
                !held &&
                named("disabled").length === 0 &&
                navigates(node)
            ) {
                set(node, "disabled", "false");
            } else if (forceDisable) {
                const written = named("disabled");
                if (node.name.toLowerCase() === "paginatorcontrols") {
                    // As the current core's `disabledDirectly`: a
                    // paginator's controls are moved through the document,
                    // not worked in, so they follow only a `disabled`
                    // written on them, not the forcing or `readOnly`.
                    if (written.length === 0) set(node, "disabled", "false");
                } else {
                    for (const k of written) set(node, k, "true");
                    if (node.name === "document" && written.length === 0) {
                        set(node, "disabled", "true");
                    }
                }
            }
            if (forceShowCorrectness) {
                for (const k of named("showCorrectness")) {
                    set(node, k, "true");
                }
            }
            walk(node.children, held || heldHere);
        }
    };
    walk(copy.children);
    return copy;
}

/** `changes` as they write: the changes on a component whose type has a
 * drag rule (ADR 0125; a whole drag of a line given by a slope writes its
 * first point) replaced by what the core says they write. */
function dragRules(
    bridge: CellsBridge,
    changes: PropertyRequest[],
): PropertyRequest[] {
    const core = bridge.core;
    const ruled = new Map<number, PropertyRequest[]>();
    for (const change of changes) {
        const c = bridge._componentById.get(change.component);
        if (c === undefined || c === NONE || !core.has_drag_rule(c)) continue;
        ruled.set(c, [...(ruled.get(c) ?? []), change]);
    }
    if (ruled.size === 0) return changes;
    const out: PropertyRequest[] = changes.filter(
        (change) => !ruled.has(bridge._componentById.get(change.component)!),
    );
    for (const [c, own] of ruled) {
        const numbers = own.map(({ value }) =>
            [value].flat(2).filter((v) => typeof v === "number"),
        );
        const written = own.every(
            ({ value }, i) => numbers[i].length === [value].flat(2).length,
        )
            ? core.drag_rule(
                  c,
                  JSON.stringify(
                      own.map(({ property, index }, i) => ({
                          prop: property,
                          ...(index !== undefined ? { index } : {}),
                          value: numbers[i],
                      })),
                  ),
              )
            : undefined;
        if (written === undefined) {
            out.push(...own);
            continue;
        }
        const component = own[0].component;
        for (const { prop, index, value } of JSON.parse(written) as {
            prop: string;
            index?: number;
            value: number[];
        }[]) {
            out.push({
                component,
                property: prop,
                ...(index !== undefined ? { index } : {}),
                value,
            });
        }
    }
    return out;
}

/** Whether component `c` sits in a `<graph>`, below it in the tree. */
function inAGraph(bridge: CellsBridge, c: number): boolean {
    for (
        let p = bridge.table.parent(c);
        p !== null;
        p = bridge.table.parent(p)
    ) {
        if (bridge.table.componentType(p) === "graph") return true;
    }
    return false;
}

/** Whether a property's value is an array, as `readProperty` reads it. */
function isArrayProperty({ type, isArray }: PropertyType): boolean {
    return isArray || type.endsWith("List") || type === "point";
}

/** `value` as the value of `cell` of component `c`, in the
 * encoding `readProperties` returns: a math as text in DoenetML's math
 * syntax, parsed by the core as the component parses what is typed into
 * it (blank is no value); a text as its string; a boolean as true or
 * false; a number as itself, or as text that is one. A math may also be
 * given as `{ latex }`, the LaTeX a math input's editor holds, read as
 * the input reads it from its editor: with its options, and the blank
 * when it does not parse (#3597); as a number, LaTeX that is one.
 * Undefined when it is not such a value. */
function encodeValue(
    bridge: CellsBridge,
    c: number,
    cell: number,
    value: unknown,
): number | undefined {
    const core = bridge.core;
    const latex = latexOf(value);
    if (latex !== undefined) {
        switch (core.cell_holds(cell)) {
            case "math":
                return parseTypedLatex(core, c, latex);
            case "text":
                return undefined;
        }
        // A number: the LaTeX read as the input reads it, as a number
        // (CORE-REQUESTS row 173).
        const n = numberTyped(core, c, latex);
        return Number.isNaN(n) && latex.trim() !== "" ? undefined : n;
    }
    switch (core.cell_holds(cell)) {
        case "math": {
            if (typeof value === "number") value = String(value);
            if (value === null) return NaN;
            if (typeof value !== "string") return undefined;
            if (value.trim() === "") return NaN;
            try {
                return core.parse_math_for(c, value);
            } catch {
                return undefined;
            }
        }
        case "text":
            if (typeof value !== "string") return undefined;
            // Typed, not interned: the core keeps it only while it is the
            // value.
            return core.typed_text(value);
    }
    if (typeof value === "boolean") return value ? 1 : 0;
    if (value === null) return NaN;
    if (typeof value === "number") return value;
    // A blank entry is no number (an emptied input), as the bridge asks.
    if (typeof value === "string" && value.trim() === "") return NaN;
    // Text, read as the core reads a math's text as a number (`3/4` is
    // 0.75, VALUES-2.8; CORE-REQUESTS row 173).
    if (typeof value === "string") {
        const n = core.number_of_text(value);
        return Number.isNaN(n) ? undefined : n;
    }
    return undefined;
}

/** The LaTeX of a value given as `{ latex }`; undefined for any other. */
function latexOf(value: unknown): string | undefined {
    if (typeof value !== "object" || value === null) return undefined;
    const keys = Object.keys(value);
    const { latex } = value as { latex?: unknown };
    return keys.length === 1 && typeof latex === "string" ? latex : undefined;
}

function stripUndefined<T extends object>(o: T): Partial<T> {
    return Object.fromEntries(
        Object.entries(o).filter(([, v]) => v !== undefined),
    ) as Partial<T>;
}

function hasAny(o: object): boolean {
    return Object.values(o).some((v) => v !== undefined);
}

/** The most animation steps one `setTime` takes. */
const MAX_TIME_STEPS = 1_000_000;

/** The path `resolvePath` takes to a component, from its root name (its
 * html id): `r:2.a` is `r[2].a`. None for an id that is no path: an
 * element's own (`_id_<n>`) or an opaque one (`_oid_…`). */
function pathOfRootName(rootName: string): string | undefined {
    if (rootName.startsWith("_id_") || rootName.startsWith("_oid_")) {
        return undefined;
    }
    return rootName.replace(/:(\d+)/g, "[$1]");
}

/** `text`, a math's text as the bridge reads it, as the number it is when
 * it is just a number written plainly (`3`, `-1.5`), as the JS core sends a
 * math that is one number; any other text as it is. */
function mathAsNumber(text: string): unknown {
    const n = Number(text);
    return text.trim() !== "" && Number.isFinite(n) && String(n) === text
        ? n
        : text;
}

/** A seed for a new load (`CellsDocument._loadSeed`, #3011). */
function newLoadSeed(): number {
    return Math.floor(Math.random() * 2 ** 32);
}
