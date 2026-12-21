/// <reference types="vite/client" />
/**
 * The cells bridge (ADR 0020): the cells core seen through the interface the
 * prototype's renderers share with the other cores. It turns the component
 * table and each tick's changed cells into flat DAST and per-element updates,
 * and each renderer action into requests or a core action.
 *
 * Element ids follow stable component identity (DAST node and scope), kept for
 * the life of the document, so a rebuild (ADR 0004) reaches the renderer as
 * updates rather than as a new document.
 */
import type { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import type {
    ActionResponse,
    DastError,
    DastWarning,
    FlatDastElement,
    FlatDastElementContent,
    FlatDastElementUpdate,
} from "@doenet/doenetml-worker-rust";
import {
    BLOCKS,
    CONTRACTS,
    anchorProps,
    hiddenByHide,
    LIST_LIKE,
    OMITTED,
    PER_SCOPE,
    Reads,
    revealsOnRequest,
    shownItems,
    TRANSPARENT,
} from "./contracts";
import { resolveRendererAction } from "./actions";
import { CellsTable, NONE } from "./table";

/** One entry of the core's diagnostics list (ADR 0013). */
type Diagnostic = {
    kind: "error" | "warning" | "info" | "accessibility";
    code: string;
    message: string;
    node?: number;
};

/** What a component the core built as an error (`_error`) is sent as: the
 * error node, with the children a box made for a parser error keeps and
 * shows (ADR 0096), when it has any. */
type ErrorElement = DastError & {
    data: { id: number };
    children?: FlatDastElementContent[];
};

type Element = FlatDastElement | ErrorElement;

/** Where an error's box shows (DIAGNOSTICS-1.2, the core's `error_boxes_json`). */
type BoxPlace = "instead" | "before" | "after";

/** An update as the prototype's store applies it: the Rust core's fields,
 * changed props, and a whole element the renderer has not seen. */
export type ElementUpdate = FlatDastElementUpdate & {
    changedState?: Record<string, unknown>;
    newFlatDastElement?: Element;
};

/** Where a tick's time went in the worker, in ms: the core's tick, and the
 * bridge turning its changed cells into updates. */
export type TickTiming = { core: number; bridge: number };

/** One component in the debug dump (#2948), as the JavaScript core's
 * `returnAllStateVariables` lists one: its props' values by name in
 * `stateValues`, and its children, a component by its index and text as
 * itself. */
export type CellsComponentDump = {
    componentIdx: number;
    componentType: string;
    componentName: string | null;
    stateValues: Record<string, unknown>;
    activeChildren: (number | string)[];
};

/** Where a load's time went in the worker, in ms. */
export type LoadTiming = {
    /** The DAST encoded for the core. */
    encode: number;
    /** The core's load: compile and builds (ADR 0015). */
    core: number;
    /** The bridge: element ids, then the first flat DAST. */
    bridge: number;
};

/** How many ticks' timings are kept, the latest. */
const TICK_TIMINGS_KEPT = 1000;

/** Whether two prop values (JSON data: numbers, strings, booleans, null,
 * arrays and plain objects) are equal. */
function sameValue(a: unknown, b: unknown): boolean {
    if (a === b) return true;
    // NaN is a value a prop holds, and it does not change.
    if (typeof a === "number" && typeof b === "number") {
        return Number.isNaN(a) && Number.isNaN(b);
    }
    if (typeof a !== "object" || typeof b !== "object" || !a || !b) {
        return false;
    }
    if (Array.isArray(a)) {
        if (!Array.isArray(b) || a.length !== b.length) return false;
        for (let i = 0; i < a.length; i++) {
            if (!sameValue(a[i], b[i])) return false;
        }
        return true;
    }
    if (Array.isArray(b)) return false;
    const ka = Object.keys(a);
    if (ka.length !== Object.keys(b).length) return false;
    for (const k of ka) {
        if (!sameValue((a as any)[k], (b as any)[k])) return false;
    }
    return true;
}

export type RendererAction = {
    component: string;
    actionName: string;
    componentIdx: number;
    args?: Record<string, any>;
};

/**
 * The host's display flags (#2937), which the bridge applies by withholding
 * what they hide from the renderers, not by marking it hidden: a hidden
 * hint's, feedback's or solution's content is never sent, nor is the
 * credit that `showCorrectness` false hides.
 */
export type DisplayFlags = {
    showCorrectness: boolean;
    showFeedback: boolean;
    showHints: boolean;
    /** `"none"` withholds every solution; `"displayed"` shows each open,
     * and it cannot be closed; anything else (`"button"`) leaves a
     * solution to its reader. */
    solutionDisplayMode: string;
};

/** The flags that hide nothing: the JavaScript core's defaults. */
export const SHOW_EVERYTHING: DisplayFlags = {
    showCorrectness: true,
    showFeedback: true,
    showHints: true,
    solutionDisplayMode: "button",
};

/** What a division shown as a list shows: a division, a cascade or a page
 * (each of which holds the list's items), its introduction or conclusion,
 * or its title. */
const LIST_ITEM_TYPES = new Set([
    "section",
    "cascade",
    "page",
    "introduction",
    "conclusion",
    "title",
]);

export class CellsBridge {
    /** Check every cell a contract reads against the core's outputs (ADR
     * 0019), every request against its interactive cells (ADR 0018), and
     * throw on a renderer action the table does not know. On in
     * development and tests, off in a production build. */
    static strict: boolean = import.meta.env?.DEV ?? false;

    core: Core;
    table: CellsTable;
    diagnostics: Diagnostic[] = [];

    /** Element id by stable component key, for the life of the document. */
    _idByKey = new Map<string, number>();
    /** This build's component of each element id, and the reverse. */
    _componentById = new Map<number, number>();
    _idByComponent = new Map<number, number>();
    /** Whether each element is inside a graph (it takes its in-graph props). */
    _inGraph = new Map<number, boolean>();
    /** The elements as last sent, by id. */
    _sent = new Map<number, Element>();
    /** The cells each element read, and for each cell the elements that
     * read it. */
    _deps = new Map<number, number[]>();
    _readers = new Map<number, Set<number>>();
    /** The boxes of the errors no `_error` component shows (DIAGNOSTICS-1.2), by
     * the component each goes in place of, before or after: the
     * diagnostics' indices. Read per build, as the viewer read them. */
    _boxes = new Map<number, Record<BoxPlace, number[]>>();
    /** The elements each element's props name (a division's title). */
    _refs = new Map<number, number[]>();
    _outputs: Set<number> | null = null;
    _interactive: Set<number> | null = null;
    /** For the benchmark (ADR 0020's comparison): the load's timing, and
     * the latest ticks', read with `takeTimings`. */
    loadTiming: LoadTiming = { encode: NaN, core: NaN, bridge: 0 };
    _tickTimings: TickTiming[] = [];
    /** Whether the latest action submitted an answer: its state is then
     * reported at once, marked as a submission. */
    lastActionSubmitted = false;
    /** The host's `readOnly` flag: the core refuses every action, and the
     * element acted on is sent back as it is, so a renderer that moved it
     * ahead of the core puts it back (as the current core does). */
    readOnly = false;

    /** The host's display flags: set before the first `flatDast`. */
    display: DisplayFlags = SHOW_EVERYTHING;

    /** Whether the display flags withhold component `c` of `type`, with
     * all it holds: one they withhold itself, or a reference into what
     * they withhold, as `$h.title` is into a hint while hints are off
     * (#3307). A reference drawn outside withheld content would otherwise
     * send it. */
    _withholds(c: number, type: string): boolean {
        return this._withholdsItself(c, type) || this._refersIntoWithheld(c);
    }

    /** Whether `c` reaches, through its chain of referents, a component
     * the display flags withhold or one inside such a component. */
    _refersIntoWithheld(c: number): boolean {
        let seen = 0;
        for (
            let r = this.table.referent(c);
            r !== null;
            r = this.table.referent(r)
        ) {
            for (
                let a: number | null = r;
                a !== null;
                a = this.table.parent(a)
            ) {
                if (this._withholdsItself(a, this.table.componentType(a))) {
                    return true;
                }
            }
            // A chain of references is acyclic; the bound only guards it.
            if (++seen > this.table.cols.referent.length) return false;
        }
        return false;
    }

    /** Whether the display flags withhold component `c` of `type` itself.
     * A `<feedback>` is a `<conditionalContent>` written as one; a
     * `<givenAnswer>` outside a pretzel is a solution. */
    _withholdsItself(c: number, type: string): boolean {
        if (revealsOnRequest(this.table, c, type)) {
            return this.display.solutionDisplayMode === "none";
        }
        switch (type) {
            case "conditionalContent":
                return (
                    !this.display.showFeedback &&
                    this.core.written_tag(c) === "feedback"
                );
            case "hint":
                return !this.display.showHints;
            default:
                return false;
        }
    }

    /** Whether `owner`, which postpones rendering what it holds, is open,
     * as its contract sends `open`: a solution's or a given answer's `open`
     * (always, under `solutionDisplayMode` `"displayed"`), a division's when
     * it is not collapsible or its `openState`. Any other is open. */
    _revealed(reads: Reads, owner: number): boolean {
        if (
            revealsOnRequest(this.table, owner, this.table.componentType(owner))
        ) {
            return (
                this.display.solutionDisplayMode === "displayed" ||
                reads.bool(owner, "open")
            );
        }
        if (this.table.cell(owner, "openState") !== undefined) {
            return (
                !reads.bool(owner, "collapsible") ||
                reads.bool(owner, "openState")
            );
        }
        return true;
    }

    /** An element's props under the display flags: with `showCorrectness`
     * false, no credit (an answer's, an input's or a check work's), and
     * `justSubmitted` kept, so a submission shows as saved; a solution (or a given answer drawn
     * as one) open for good under `"displayed"`. */
    _displayProps(type: string, c: number, props: Record<string, unknown>) {
        // With showCorrectness false, no credit; `justSubmitted` stays, so
        // a submission still shows as saved, as on the current core.
        if (!this.display.showCorrectness && "creditAchieved" in props) {
            delete props.creditAchieved;
            props.showCorrectness = false;
        }
        if (
            revealsOnRequest(this.table, c, type) &&
            this.display.solutionDisplayMode === "displayed"
        ) {
            props.open = true;
            props.canBeClosed = false;
        }
    }

    /** The host's `autoSubmit` flag, with which the core submits answers
     * in the tick that changes their responses: such a tick counts as a
     * submission (`lastActionSubmitted`). */
    autoSubmit = false;

    /** The bridge's words in the document's language, by tag
     * (`CellsWords.bridge`): a division's label, a solution's toggle.
     * Set before the first `flatDast`; empty in English. */
    words: Readonly<Record<string, string>> = {};

    /** Whether a tick that changed `changed` submitted an answer: whether
     * an answer's `numSubmissions` is among them. */
    _submittedIn(changed: Uint32Array): boolean {
        if (changed.length === 0) return false;
        const cells = new Set(changed);
        for (let c = 0; c < this.table.length; c++) {
            if (this.table.componentType(c) !== "answer") continue;
            for (const cell of this.core.prop_cells(c, "numSubmissions")) {
                if (cells.has(cell)) return true;
            }
        }
        return false;
    }

    /** Make the document read only, or writable again. */
    setReadOnly(readOnly: boolean) {
        this.readOnly = readOnly;
        this.core.set_read_only(readOnly);
    }
    _flatDastTimed = false;

    constructor(core: Core, memory: WebAssembly.Memory) {
        this.core = core;
        this.table = new CellsTable(core, memory);
        this._readDiagnostics();
        this._assignIds();
    }

    /** Read the diagnostics and where their boxes go: they are per build,
     * since only the elements a build stamps are in them. */
    _readDiagnostics() {
        this.diagnostics = JSON.parse(this.core.diagnostics_json());
        this._boxes = new Map();
        if (!this.diagnostics.some((d) => d.kind === "error")) return;
        const boxes = JSON.parse(this.core.error_boxes_json()) as {
            diagnostic: number;
            at: number;
            place: BoxPlace;
        }[];
        for (const b of boxes) {
            if (!this.diagnostics[b.diagnostic]) continue;
            let at = this._boxes.get(b.at);
            if (!at) {
                at = { instead: [], before: [], after: [] };
                this._boxes.set(b.at, at);
            }
            at[b.place].push(b.diagnostic);
        }
    }

    /** The document as flat DAST, every element the renderer can reach.
     * Every element is computed again, so the boxes are read again too:
     * where a box goes follows what is shown now (a case shown since the
     * load shows an error in it in place, not at the case's place). */
    flatDast() {
        const start = performance.now();
        this.table.sync();
        this._readDiagnostics();
        const root = this.table.root();
        this._computeTree(root, false);
        const elements: Element[] = [];
        for (const [id, element] of this._sent) elements[id] = element;
        const warnings: DastWarning[] = this.diagnostics
            .filter((d) => d.kind === "warning" || d.kind === "info")
            .map((d) => ({ type: "warning", message: d.message }));
        if (!this._flatDastTimed) {
            this._flatDastTimed = true;
            this.loadTiming.bridge += performance.now() - start;
        }
        return {
            type: "root" as const,
            children: [
                { id: this._idByComponent.get(root)!, annotation: "original" },
            ] as FlatDastElementContent[],
            elements: elements as FlatDastElement[],
            warnings,
        };
    }

    /** Carry out a renderer action and return the updates it caused.
     *
     * An action on no element (in a live renderer, one sent for an element
     * a rebuild has since removed) is a warning and changes nothing; it
     * throws only when the caller passes `strict: true`, as the headless
     * core does. An action the bridge has no entry for throws when
     * `strict` is on, which defaults to `CellsBridge.strict` (on in
     * development and tests); otherwise it too is a warning. */
    dispatch(
        action: RendererAction,
        { strict }: { strict?: boolean } = {},
    ): ActionResponse {
        this.table.sync();
        const c = this._componentById.get(action.componentIdx);
        if (c === undefined) {
            const message = `the cells bridge: no element ${action.componentIdx} for ${action.component}.${action.actionName}`;
            if (strict === true) throw Error(message);
            console.warn(message);
            return { payload: {} };
        }
        const effect = resolveRendererAction(
            this.table,
            c,
            action.actionName,
            action.args ?? {},
        );
        if (effect === null) {
            const message = `the cells bridge has no renderer action ${this.table.componentType(c)}.${action.actionName}`;
            if (strict ?? CellsBridge.strict) throw Error(message);
            console.warn(message);
            return { payload: {} };
        }
        let changed: Uint32Array;
        const start = performance.now();
        this.lastActionSubmitted = effect.kind === "submit" && !this.readOnly;
        switch (effect.kind) {
            case "none":
                return { payload: {} };
            case "request":
            case "points": {
                if (CellsBridge.strict) this._checkInteractive(effect.pairs);
                const cells = Uint32Array.from(effect.pairs, (p) => p[0]);
                const values = Float64Array.from(effect.pairs, (p) => p[1]);
                changed =
                    effect.kind === "points"
                        ? this.core.request_points(cells, values)
                        : this.core.request(cells, values);
                break;
            }
            case "submit":
                changed = this.core.submit(effect.answer);
                break;
            case "trigger":
                changed = this.core.trigger(effect.component);
                break;
            case "act":
                changed = effect.args
                    ? this.core.act_with(
                          effect.component,
                          effect.action,
                          new Float64Array(effect.args),
                      )
                    : this.core.act_by_name(effect.component, effect.action);
                break;
        }
        const ticked = performance.now();
        if (this.autoSubmit && !this.lastActionSubmitted) {
            this.lastActionSubmitted = this._submittedIn(changed);
        }
        const payload = this._afterTick(changed);
        if (this.readOnly) {
            const sent = this._sent.get(action.componentIdx);
            if (sent && sent.type === "element") {
                payload[action.componentIdx] ??= {
                    type: "elementUpdate",
                    changedState: { ...sent.data.props },
                };
            }
        }
        this._tickTimings.push({
            core: ticked - start,
            bridge: performance.now() - ticked,
        });
        if (this._tickTimings.length > TICK_TIMINGS_KEPT) {
            this._tickTimings.shift();
        }
        return { payload };
    }

    /** The load's timing and the ticks' since the last call, which are
     * then forgotten. */
    takeTimings(): { load: LoadTiming; ticks: TickTiming[] } {
        const ticks = this._tickTimings;
        this._tickTimings = [];
        return { load: this.loadTiming, ticks };
    }

    /** The element id of the component a name path (`p.q`, `r[2].x`)
     * names, or -1. */
    /** The element id a dotted name resolves to, or -1: from the
     * document, or, with `origin` (an element id), as the component there
     * sees it, as a reference written there resolves (#2947). */
    resolveName(name: string, origin?: number): number {
        const from =
            origin === undefined ? undefined : this._componentById.get(origin);
        const c =
            from === undefined
                ? this.core.resolve_path(name)
                : this.core.resolve_path_from(name, from);
        return this._idByComponent.get(c) ?? -1;
    }

    /**
     * Every component and the value of each of its props, for a developer
     * (#2948): a number as itself, text as its string, math as its LaTeX,
     * a missing value as null, and a list prop (a polygon's vertices) as
     * the values of its cells under `list`. A math's expression is its
     * `expr`. A prop the load pruned, which nothing reads, holds no value
     * (NaN, or null for text and math); a load with `prune` false
     * (`CellsSession.allStateVariables`) computes them all.
     */
    stateVariables(): Record<number, CellsComponentDump> {
        const t = this.table;
        t.sync();
        const value = (cell: number): unknown => {
            if (t.isMissing(cell)) return null;
            const v = t.value(cell);
            switch (this.core.cell_holds(cell)) {
                case "text":
                    return Number.isNaN(v) ? null : t.string(v);
                case "math":
                    return Number.isNaN(v) ? null : this.core.expr_latex(cell);
                default:
                    return v;
            }
        };
        const out: Record<number, CellsComponentDump> = {};
        for (let c = 0; c < t.length; c++) {
            const stateValues: Record<string, unknown> = {};
            for (const name of t.propNames(c)) {
                const cell = t.cell(c, name);
                if (cell === undefined || cell === NONE) continue;
                stateValues[name] = value(cell);
            }
            const list = t.listCells(c).filter((cell) => cell !== NONE);
            if (list.length > 0) stateValues.list = list.map(value);
            out[c] = {
                componentIdx: c,
                componentType: t.componentType(c),
                componentName: t.name(c),
                stateValues,
                activeChildren: t
                    .children(c)
                    .map((child) =>
                        "component" in child ? child.component : child.text,
                    ),
            };
        }
        return out;
    }

    /**
     * The document's answers, in document order: a depth-first walk of the
     * tree from the root. The table's order is not the document's: what a
     * `<repeat>`, a `<select>` or a `<conditionalContent>` makes is added to
     * the table after the elements written in the source. An answer the
     * walk does not reach comes last, in the table's order.
     */
    answers(): number[] {
        const t = this.table;
        t.sync();
        const out: number[] = [];
        const seen = new Set<number>();
        const stack = [t.root()];
        while (stack.length > 0) {
            const c = stack.pop()!;
            if (seen.has(c)) continue;
            seen.add(c);
            if (t.componentType(c) === "answer") out.push(c);
            const children = t.children(c);
            for (let i = children.length - 1; i >= 0; i--) {
                const child = children[i];
                if ("component" in child) stack.push(child.component);
            }
        }
        for (let c = 0; c < t.length; c++) {
            if (!seen.has(c) && t.componentType(c) === "answer") out.push(c);
        }
        return out;
    }

    /** Component `c`'s `creditAchieved` prop, 0 when it has none. */
    credit(c: number): number {
        this.table.sync();
        const cells = this.core.prop_cells(c, "creditAchieved");
        return cells.length > 0 ? this.table.value(cells[0]) : 0;
    }

    /** The document's credit and each answer's, in document order
     * (`answers`): their `creditAchieved` props. */
    credits(): { score: number; answerCredits: number[] } {
        return {
            score: this.credit(this.table.root()),
            answerCredits: this.answers().map((c) => this.credit(c)),
        };
    }

    /** Submit every answer, one tick each. */
    submitAllAnswers(): ActionResponse {
        const payload: Record<number, ElementUpdate> = {};
        for (let c = 0; c < this.table.length; c++) {
            if (this.table.componentType(c) !== "answer") continue;
            Object.assign(payload, this._afterTick(this.core.submit(c)));
        }
        return { payload };
    }

    /** The updates a tick caused: the elements that read a changed cell,
     * or after a rebuild every element, recomputed and compared with what
     * was sent. */
    _afterTick(changed: Uint32Array): Record<number, ElementUpdate> {
        // A failed rebuild (#3042): the document is as it was before the
        // tick, and the failure is shown at the input that asked for it,
        // until the next tick.
        const failure = this.core.last_rebuild_diagnostic_json();
        const errorBox = this.core.last_rebuild_failure_box_json();
        const rebuilt = this.core.last_rebuilt();
        const shownAt = this._setRebuildFailure(
            failure ? (JSON.parse(failure) as Diagnostic) : null,
            errorBox ? JSON.parse(errorBox) : null,
            rebuilt,
        );
        // The elements this tick recomputes, as they were sent before it.
        const before = new Map<number, Element | undefined>();
        if (rebuilt) {
            // Every element is recomputed: what was sent is the before.
            for (const [id, element] of this._sent) before.set(id, element);
            this.table.reload();
            this.table._typedChanged.clear();
            this._readDiagnostics();
            this._nameCounts = null;
            this._outputs = null;
            this._interactive = null;
            this._componentById.clear();
            this._idByComponent.clear();
            this._readers.clear();
            this._deps.clear();
            this._refs.clear();
            this._sent.clear();
            this._assignIds();
            // Elements are computed once a flat DAST has been asked for
            // (`flatDast`); until then a rebuild only renumbers.
            if (before.size > 0) this._computeTree(this.table.root(), false);
        } else {
            this.table.sync();
            this._before = before;
            // The elements a failure's error box goes in or leaves.
            const affected = new Set<number>(shownAt);
            // An input whose typed LaTeX changed, if it was sent.
            for (const c of this.table._typedChanged) {
                const id = this._idByComponent.get(c);
                if (id !== undefined && this._sent.has(id)) affected.add(id);
            }
            this.table._typedChanged.clear();
            for (const cell of changed) {
                for (const id of this._readers.get(cell) ?? []) {
                    affected.add(id);
                }
            }
            for (const id of affected) {
                const c = this._componentById.get(id);
                if (c === undefined) continue;
                const element = this._compute(c, this._inGraph.get(id)!);
                // An element now reachable for the first time (a case that
                // became active) has never been computed.
                this._computeMissing(element, this._inGraph.get(id)!);
            }
            this._before = null;
        }
        return this._diff(before, rebuilt);
    }

    /** The last tick's failed rebuild, as a diagnostic, and where the core
     * placed its error box: before or after component `at`, the input whose
     * change was refused, or the place of what hides it (DIAGNOSTICS-1.2).
     * Null when the last tick's rebuild did not fail, or its failure has no
     * input to show it at. */
    rebuildFailure: {
        diagnostic: Diagnostic;
        at: number;
        place: "before" | "after";
    } | null = null;

    /**
     * Record the tick's failed rebuild, `d` (null when its rebuild did not
     * fail) and where the core placed its error box, and return the
     * elements whose children change: those holding the error box it adds
     * and the one it takes away. Neither is looked for in the core's
     * tables: the element is the one that showed the component
     * (`_shownIn`). After a rebuild every element is recomputed, and the
     * last failure's component index names nothing.
     */
    _setRebuildFailure(
        d: Diagnostic | null,
        errorBox: { at: number; place: "before" | "after" } | null,
        rebuilt: boolean,
    ): number[] {
        const owners: number[] = [];
        if (this.rebuildFailure && !rebuilt) {
            const owner = this._shownBy(this.rebuildFailure.at);
            if (owner !== null) owners.push(owner);
        }
        this.rebuildFailure = null;
        if (d && errorBox) {
            this.rebuildFailure = { diagnostic: d, ...errorBox };
            const owner = this._shownBy(errorBox.at);
            if (owner !== null) owners.push(owner);
        }
        return owners;
    }

    /** For each component, the component whose element showed it among its
     * children when it was last computed (`_child`), or -1: where a
     * refused rebuild's error box beside it goes. Per build. */
    _shownIn = new Int32Array(0);

    /** The id of the element that shows component `c` among its children,
     * or null when none has. */
    _shownBy(c: number): number | null {
        const owner = this._shownIn[c] ?? -1;
        if (owner < 0) return null;
        const id = this._idByComponent.get(owner);
        return id !== undefined && this._sent.has(id) ? id : null;
    }

    /** What each element recomputed this tick was before it, kept while a
     * tick recomputes; null otherwise. */
    _before: Map<number, Element | undefined> | null = null;

    _diff(
        before: Map<number, Element | undefined>,
        rebuilt: boolean,
    ): Record<number, ElementUpdate> {
        const updates: Record<number, ElementUpdate> = {};
        // A rebuild recomputes every element sent, new ones included;
        // another tick, those it recorded in `before`.
        const candidates = rebuilt ? this._sent.keys() : before.keys();
        for (const id of candidates) {
            const element = this._sent.get(id);
            if (element === undefined) continue;
            const old = before.get(id);
            if (old === element) continue;
            if (
                old === undefined ||
                old.type !== element.type ||
                old.type === "error" ||
                old.name !== (element as FlatDastElement).name
            ) {
                updates[id] = {
                    type: "elementUpdate",
                    newFlatDastElement: element,
                };
                continue;
            }
            const next = element as FlatDastElement;
            const update: ElementUpdate = { type: "elementUpdate" };
            let any = false;
            const oldProps = (old.data as any).props ?? {};
            const newProps = (next.data as any).props ?? {};
            for (const key of Object.keys(newProps)) {
                if (!sameValue(oldProps[key], newProps[key])) {
                    (update.changedState ??= {})[key] = newProps[key];
                    any = true;
                }
            }
            if (!sameValue(old.children, next.children)) {
                update.newChildren = next.children;
                any = true;
            }
            if (any) updates[id] = update;
        }
        return updates;
    }

    /** Give every component reachable from the root an element id, by its
     * stable key: a new key gets a new id, a known one keeps its own. With
     * `from`, the components reachable from it instead, keyed under
     * `fromKey`: a reference site's (`./showReference.ts`), which no
     * component of the document reaches. */
    _assignIds(from?: number, fromKey?: string) {
        this._shownIn = new Int32Array(this.table.length).fill(-1);
        const visit = (c: number, key: string) => {
            let id = this._idByKey.get(key);
            if (id === undefined) {
                id = this._idByKey.size;
                this._idByKey.set(key, id);
            }
            this._componentById.set(id, c);
            this._idByComponent.set(c, id);
            // The items whose order the display shuffles take their ids
            // in the order shown, so the ids do not tell the order they
            // were written in (#3307).
            for (const k of shownItems(this.table, c, (cell) =>
                this.table.value(cell),
            ) ?? []) {
                const node = this.table.node(k);
                if (node !== NONE) visit(k, `${node}:${this.table.scope(k)}`);
            }
            // A component the compile made has no DAST node: it is keyed by
            // its parent's key, its type and its place among such siblings.
            const made = new Map<string, number>();
            for (const child of this.table.children(c)) {
                if (!("component" in child)) continue;
                const k = child.component;
                const node = this.table.node(k);
                let childKey: string;
                if (node === NONE) {
                    const type = this.table.componentType(k);
                    const n = made.get(type) ?? 0;
                    made.set(type, n + 1);
                    childKey = `${key}/${type}#${n}`;
                } else {
                    childKey = `${node}:${this.table.scope(k)}`;
                }
                visit(k, childKey);
            }
        };
        if (from !== undefined) {
            visit(from, fromKey ?? `site:${from}`);
            return;
        }
        const root = this.table.root();
        visit(root, `${this.table.node(root)}:${this.table.scope(root)}`);
    }

    /** Compute an element and every element under it. */
    _computeTree(c: number, inGraph: boolean) {
        const element = this._compute(c, inGraph);
        for (const id of this._under(element)) {
            const k = this._componentById.get(id);
            if (k !== undefined) {
                this._computeTree(k, this._childInGraph(c, inGraph));
            }
        }
    }

    /** Compute the elements under `element` the renderer has not been sent. */
    _computeMissing(element: Element, inGraph: boolean) {
        const c = this._componentById.get(element.data.id)!;
        for (const id of this._under(element)) {
            if (this._sent.has(id)) continue;
            const k = this._componentById.get(id);
            if (k !== undefined) {
                this._computeTree(k, this._childInGraph(c, inGraph));
            }
        }
    }

    /** The elements an element shows: its children, and those its props
     * name (a division's title). */
    _under(element: Element): number[] {
        const ids = (element.children ?? []).flatMap((child) =>
            typeof child === "string" ? [] : [child.id],
        );
        return [...ids, ...(this._refs.get(element.data.id) ?? [])];
    }

    _childInGraph(c: number, inGraph: boolean): boolean {
        return (
            inGraph || CONTRACTS[this.table.componentType(c)]?.graph === true
        );
    }

    /** How many components of this build have each name, clones left out. */
    _nameCounts: Map<string, number> | null = null;

    /** The element's html id, as `DoenetViewer` builds one (#3352): the
     * author's name when no other component has it, else `_id_<c>`. A
     * container copy's clone keeps the name of what it copies, so clones
     * (components with a referent) neither take a name nor count against
     * the original's. Names a repeat gives each of its instances are not
     * qualified as `DoenetViewer`'s are (`r:1.x`), so they take the
     * fallback. */
    _htmlId(c: number): string {
        if (!this._nameCounts) {
            this._nameCounts = new Map();
            for (let k = 0; k < this.table.length; k++) {
                const name = this.table.name(k);
                if (name !== null && this.table.referent(k) === null) {
                    this._nameCounts.set(
                        name,
                        (this._nameCounts.get(name) ?? 0) + 1,
                    );
                }
            }
        }
        const name = this.table.name(c);
        return name !== null &&
            this.table.referent(c) === null &&
            this._nameCounts.get(name) === 1
            ? name
            : `_id_${c}`;
    }

    /** One element: its name, props and children, and the cells they read. */
    _compute(c: number, inGraph: boolean): Element {
        const id = this._idByComponent.get(c)!;
        const type = this.table.componentType(c);
        const reads = new Reads(
            this.table,
            (k) => this._idByComponent.get(k)!,
            CellsBridge.strict ? (cell) => this._checkOutput(cell) : null,
            this.words,
        );
        let element: Element;
        if (type === "_error") {
            const node = this.table.node(c);
            const diagnostic = this.diagnostics.find(
                (d) => d.kind === "error" && d.node === node,
            );
            // A box made for a parser error keeps its children and shows
            // them, as the current core's `_error` does (ADR 0096). One
            // with no error of its own shows no message: the error is the
            // parser's, at the error node among its children.
            const children: FlatDastElementContent[] = [];
            this._children(reads, c, children, c);
            element = {
                type: "error",
                message:
                    diagnostic?.message ?? (children.length > 0 ? "" : "error"),
                ...(children.length > 0 ? { children } : {}),
                data: { id },
            } as Element;
        } else {
            const contract = CONTRACTS[type];
            const props = contract?.props?.(reads, c, inGraph) ?? {};
            this._displayProps(type, c, props);
            // A value in a graph is drawn at its anchor, whatever its type.
            if (inGraph) Object.assign(props, anchorProps(reads, c));
            const children: FlatDastElementContent[] = [];
            this._children(reads, c, children, c);
            element = {
                type: "element",
                name:
                    contract?.name?.(this.table, c, inGraph) ??
                    this.table.tag(c),
                attributes: {},
                children,
                data: {
                    id,
                    htmlId: this._htmlId(c),
                    props,
                } as FlatDastElement["data"],
            };
        }
        if (this._before && !this._before.has(id)) {
            this._before.set(id, this._sent.get(id));
        }
        this._setDeps(id, reads.deps);
        this._refs.set(
            id,
            [...reads.refs].map((k) => this._idByComponent.get(k)!),
        );
        this._inGraph.set(id, inGraph);
        this._sent.set(id, element);
        return element;
    }

    /** The children `c` shows, into `out`: text, and an element per child
     * component, with a component that stands as its children spliced in
     * and one with no view (or hidden) left out. `owner` is the element
     * whose contract may exclude a child. */
    _children(
        reads: Reads,
        c: number,
        out: FlatDastElementContent[],
        owner: number,
    ) {
        const contract = CONTRACTS[this.table.componentType(owner)];
        if (contract?.noChildren) return;
        // A step a cascade holds back keeps its heading and shows nothing
        // it holds but a message it is chosen to show (ADR 0062).
        const held = reads.revealed(owner) === 1;
        // A division shown as a list (`asList`, a `<problems>`'s default)
        // shows its items alone: the divisions, cascades and pages it
        // holds, and its introduction and conclusion, as the current core
        // renders one; no text, and nothing else.
        const asList =
            this.table.componentType(owner) === "section" &&
            reads.num(owner, "asList") === 1;
        for (const child of this._inOrder(reads, c)) {
            if (
                held &&
                !(
                    "component" in child &&
                    this.table.componentType(child.component) ===
                        "cascadeMessage"
                )
            ) {
                continue;
            }
            if (
                asList &&
                !(
                    "component" in child &&
                    LIST_ITEM_TYPES.has(
                        this.table.componentType(child.component),
                    )
                )
            ) {
                continue;
            }
            this._child(reads, child, out, owner);
        }
    }

    /** One child of a component into `out` (see `_children`). A
     * component that stands as its children is spliced in; one that
     * repeats, picks or gathers several items shows them as a list, its
     * items separated by commas (LISTS-1.1 of the principles), unless it says
     * `asList="false"`, it is drawn in a graph, or an item is a block. */
    _child(
        reads: Reads,
        child: { component: number } | { text: string },
        out: FlatDastElementContent[],
        owner: number,
    ) {
        if (!("component" in child)) {
            out.push(child.text);
            return;
        }
        this._shownIn[child.component] = owner;
        this._pushRebuildFailure(child.component, "before", out);
        // The boxes of errors placed at this child (DIAGNOSTICS-1.2) go around what
        // it shows, or in its place; the core has placed a box at a child
        // shown nothing (a `<setup>`, a hidden one) before it, and none in
        // a graph.
        const boxes = this._boxes.get(child.component);
        if (!boxes) {
            this._childBody(reads, child.component, out, owner);
            this._pushRebuildFailure(child.component, "after", out);
            return;
        }
        this._pushBoxes(child.component, "before", boxes.before, out);
        if (boxes.instead.length > 0) {
            this._pushBoxes(child.component, "instead", boxes.instead, out);
        } else {
            this._childBody(reads, child.component, out, owner);
        }
        this._pushBoxes(child.component, "after", boxes.after, out);
        this._pushRebuildFailure(child.component, "after", out);
    }

    /** The error box of the last tick's failed rebuild, where the core
     * placed it: a warning when the change asked for more than the core
     * builds, an error otherwise (#3042). */
    _pushRebuildFailure(
        at: number,
        place: "before" | "after",
        out: FlatDastElementContent[],
    ) {
        const failure = this.rebuildFailure;
        if (!failure || failure.at !== at || failure.place !== place) return;
        const d = failure.diagnostic;
        const key = `rebuild:${d.code}:${d.node ?? ""}:${d.message}`;
        let id = this._idByKey.get(key);
        if (id === undefined) {
            id = this._idByKey.size;
            this._idByKey.set(key, id);
        }
        const element = {
            type: "error",
            message: d.message,
            ...(d.kind === "warning" ? { error_type: "warning" } : {}),
            data: { id },
        } as Element;
        if (this._before && !this._before.has(id)) {
            this._before.set(id, this._sent.get(id));
        }
        this._sent.set(id, element);
        out.push({ id, annotation: "original" });
    }

    /** An error element per diagnostic into `out`, by a key that keeps its
     * id across rebuilds; sent once, and again only when it is new. */
    _pushBoxes(
        at: number,
        place: BoxPlace,
        diagnostics: number[],
        out: FlatDastElementContent[],
    ) {
        for (const i of diagnostics) {
            const d = this.diagnostics[i];
            const key = `box:${d.code}:${d.node ?? ""}:${this.table.node(at)}:${this.table.scope(at)}:${place}:${d.message}`;
            let id = this._idByKey.get(key);
            if (id === undefined) {
                id = this._idByKey.size;
                this._idByKey.set(key, id);
            }
            const old = this._sent.get(id);
            if (!(old && old.type === "error" && old.message === d.message)) {
                if (this._before && !this._before.has(id)) {
                    this._before.set(id, old);
                }
                this._sent.set(id, {
                    type: "error",
                    message: d.message,
                    data: { id },
                } as Element);
            }
            out.push({ id, annotation: "original" });
        }
    }

    /** What a child component shows (see `_child`). */
    _childBody(
        reads: Reads,
        k: number,
        out: FlatDastElementContent[],
        owner: number,
    ) {
        const contract = CONTRACTS[this.table.componentType(owner)];
        const type = this.table.componentType(k);
        if (OMITTED.has(type)) return;
        if (contract?.excludeChild?.(this.table, owner, k, reads)) return;
        if (hiddenByHide(this.table, k, (cell) => reads.cell(cell))) return;
        if (this._withholds(k, type)) return;
        // What a solution (or a proof or an aside that postpones rendering)
        // holds is not sent until it is open (PLACEMENT-1.5): the parser
        // wraps it in a `_postponeRenderContainer`, which the core builds
        // with the rest. Reading the owner's `open` makes a reveal
        // recompute the owner, which then sends what it holds.
        if (
            type === "_postponeRenderContainer" &&
            !this._revealed(reads, owner)
        )
            return;
        if (type === "case" && reads.num(k, "active") !== 1) return;
        // A step a cascade does not show, a message it does not choose.
        if (reads.revealed(k) === 2) return;
        if (TRANSPARENT.has(type)) {
            if (this._isList(k, type, owner)) {
                this._listItems(reads, k, out, owner);
            } else {
                this._children(reads, k, out, owner);
            }
            return;
        }
        out.push({
            id: this._idByComponent.get(k)!,
            annotation: "original",
        });
    }

    /** The children of `k` in the order it shows them: a `<sort>` or
     * `<shuffle>` of components (LISTS-2.5, `inOrderOfComponents`) in
     * its `componentOrder`, the cells after its entries, one per child;
     * any other in the table's order. */
    _inOrder(
        reads: Reads,
        k: number,
    ): ({ component: number } | { text: string })[] {
        const children = [...this.table.children(k)];
        // A choice input's choices as shown, not as written (#3307).
        if (this.table.componentType(k) === "choiceInput") {
            const shown = shownItems(this.table, k, (cell) => reads.cell(cell));
            if (shown) {
                const items = new Set(shown);
                return [
                    ...children.filter(
                        (ch) =>
                            !("component" in ch) || !items.has(ch.component),
                    ),
                    ...shown.map((component) => ({ component })),
                ];
            }
        }
        if (
            this.table.cell(k, "inOrderOfComponents") === undefined ||
            reads.num(k, "inOrderOfComponents") !== 1
        ) {
            return children;
        }
        // A copied list of components among them is its items (LISTS-2.5):
        // in this mode no other `group` is an operand.
        const flat = (kids: typeof children): typeof children =>
            kids.flatMap((ch) =>
                "component" in ch &&
                this.table.componentType(ch.component) === "group"
                    ? flat([...this.table.children(ch.component)])
                    : "component" in ch
                      ? [ch]
                      : [],
            );
        const items = flat(children);
        const cells = this.table.listCells(k);
        const n = items.length;
        const order = cells.slice(cells.length - n).map((c) => reads.cell(c));
        const shown = order
            .map((at) => items[at - 1])
            .filter((c) => c !== undefined);
        return shown.length === n ? shown : children;
    }

    /** The length of each iteration's run of children, when every
     * iteration's children (text and components) are one run of the same
     * length, in order: the core's `iteration_chunks`. Null otherwise. */
    _iterationChunks(
        children: ({ component: number } | { text: string })[],
    ): number | null {
        const scopeOf = (ch: { component: number } | { text: string }) =>
            "component" in ch ? this.table.scope(ch.component) : null;
        const scopes: number[] = [];
        for (const ch of children) {
            const s = scopeOf(ch);
            if (s !== null && scopes[scopes.length - 1] !== s) scopes.push(s);
        }
        const n = scopes.length;
        if (n === 0 || children.length % n !== 0) return null;
        const m = children.length / n;
        for (let j = 0; j < n; j++) {
            for (const ch of children.slice(j * m, (j + 1) * m)) {
                const s = scopeOf(ch);
                if (s !== null && s !== scopes[j]) return null;
            }
        }
        return m;
    }

    /** Whether `k`, which stands as its children, shows them as a list:
     * a repeat, a select or a collect unless `asList="false"`, a group
     * only with `asList`, and never inside a graph. */
    _isList(k: number, type: string, owner: number): boolean {
        if (CONTRACTS[this.table.componentType(owner)]?.graph) return false;
        const asList = this.table.attrThrough(k, "asList");
        if (asList !== null) return asList.trim().toLowerCase() !== "false";
        return LIST_LIKE.has(type);
    }

    /** The items of a list-like `k` into `out`, comma-separated: each
     * iteration or pick (the children of one scope) is one item, each
     * gathered or grouped child one. An empty item is skipped; a block
     * item turns the commas off for the whole list. */
    _listItems(
        reads: Reads,
        k: number,
        out: FlatDastElementContent[],
        owner: number,
    ) {
        const items: FlatDastElementContent[][] = [];
        const byScope = PER_SCOPE.has(this.table.componentType(k));
        const children = this._inOrder(reads, k);
        // Where each iteration's children are a run of the same length,
        // text included, each run is one item, as the core's text has it
        // (`iteration_chunks`): text has no scope of its own.
        const chunk = byScope ? this._iterationChunks(children) : null;
        let lastScope: number | null = null;
        for (const [i, child] of children.entries()) {
            const scope =
                chunk !== null
                    ? Math.floor(i / chunk)
                    : byScope && "component" in child
                      ? this.table.scope(child.component)
                      : null;
            const part: FlatDastElementContent[] = [];
            this._child(reads, child, part, owner);
            if (part.length === 0) {
                // An empty part still begins its iteration's item.
                if (chunk !== null && scope !== lastScope) {
                    items.push([]);
                    lastScope = scope;
                }
                continue;
            }
            // The space between two gathered or grouped children (a
            // `<group displayWithCommas>`'s) is no item.
            if (
                !byScope &&
                part.every((e) => typeof e === "string" && !e.trim())
            ) {
                continue;
            }
            if (scope !== null && scope === lastScope && items.length) {
                items[items.length - 1].push(...part);
            } else {
                items.push(part);
            }
            lastScope = scope;
        }
        // Whitespace around an item is layout, not an item (LISTS-1.1): a
        // `<group asList>` written over several lines lists its children.
        const isSpace = (e: FlatDastElementContent) =>
            typeof e === "string" && e.trim() === "";
        // Of gathered or grouped children, only the whitespace a comma
        // takes the place of goes: the whitespace before the first item
        // and after the last stays, as the core's text keeps it.
        items.forEach((item, i) => {
            const first = byScope || i > 0;
            const last = byScope || i < items.length - 1;
            while (first && item.length && isSpace(item[0])) item.shift();
            while (last && item.length && isSpace(item[item.length - 1]))
                item.pop();
        });
        for (let i = items.length - 1; i >= 0; i--) {
            if (items[i].length === 0) items.splice(i, 1);
        }
        const block = items.some((item) =>
            item.some(
                (e) =>
                    typeof e !== "string" &&
                    BLOCKS.has(
                        this.table.componentType(
                            this._componentById.get(e.id)!,
                        ),
                    ),
            ),
        );
        items.forEach((item, i) => {
            if (i > 0 && !block) out.push(", ");
            out.push(...item);
        });
    }

    _setDeps(id: number, deps: Set<number>) {
        const old = this._deps.get(id);
        // A tick that recomputes an element mostly finds it reading what it
        // read before (#2931).
        if (old && old.length === deps.size) {
            let same = true;
            let i = 0;
            for (const cell of deps) {
                if (old[i++] !== cell) {
                    same = false;
                    break;
                }
            }
            if (same) return;
        }
        for (const cell of old ?? []) {
            this._readers.get(cell)?.delete(id);
        }
        const list = [...deps];
        this._deps.set(id, list);
        for (const cell of list) {
            let readers = this._readers.get(cell);
            if (!readers) this._readers.set(cell, (readers = new Set()));
            readers.add(id);
        }
    }

    _checkOutput(cell: number) {
        this._outputs ??= new Set(this.core.output_cells());
        if (this._outputs.has(cell)) return;
        throw Error(
            `the cells bridge read cell ${cell} (${this._describe(cell)}), ` +
                "which no component definition marks rendered, or of a " +
                "component the core does not count as rendered (ADR 0019)",
        );
    }

    _checkInteractive(pairs: [number, number][]) {
        this._interactive ??= new Set(this.core.interactive_cells());
        for (const [cell] of pairs) {
            if (this._interactive.has(cell)) continue;
            throw Error(
                `the cells bridge requested cell ${cell} (${this._describe(cell)}), ` +
                    "which no component definition marks interactive (ADR 0018)",
            );
        }
    }

    /** The props a cell is, as `type.prop` (a list prop's as
     * `type.list[i]`), for an error message. */
    _describe(cell: number): string {
        this.table.sync();
        const names: string[] = [];
        const typeProps: string[][] = JSON.parse(this.core.type_props());
        for (let c = 0; c < this.table.length; c++) {
            const type = this.table.componentType(c);
            for (const prop of typeProps[this.table.cols.componentType[c]]) {
                if (this.table.cell(c, prop) === cell) {
                    names.push(`${type}.${prop}`);
                }
            }
            this.table.listCells(c).forEach((k, i) => {
                if (k === cell) names.push(`${type}.list[${i}]`);
            });
        }
        return names.join(", ") || "no prop";
    }
}
