/// <reference types="vite/client" />
/**
 * The cells bridge (ADR 0020): the cells core's component table, read for
 * the core API's document (`@doenet/doenetml-core`). It numbers the
 * elements, by stable component identity (DAST node and scope) kept for
 * the life of the document, so a rebuild (ADR 0004) keeps the ids a viewer
 * holds; reads the diagnostics, the answers and their credit; and keeps a
 * refused rebuild's diagnostic until the next tick. The flat DAST is the
 * core's own view (ADR 0120, step 5).
 */
import type { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import { shownItems } from "./items";
import { CellsTable, NONE } from "./table";

/** One entry of the core's diagnostics list (ADR 0013). */
type Diagnostic = {
    kind: "error" | "warning" | "info" | "accessibility";
    code: string;
    message: string;
    node?: number;
};

/** Where a tick's time went in the worker, in ms: the core's tick, and the
 * document turning its changed cells into updates. */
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

/**
 * The JavaScript viewer's `force*` props (`forceRendererState`), which it
 * applies to what its renderers are given and never to the core. The cells
 * document applies them the same way, on top of what the core gives
 * (`CellsDocument.setForceFlags`); each is off when left out.
 */
export type ForceFlags = {
    forceDisable?: boolean;
    forceShowCorrectness?: boolean;
    forceShowSolution?: boolean;
    forceUnsuppressCheckWork?: boolean;
};

/** The names of `ForceFlags`. */
/**
 * The components scored as one block (the current core's
 * `_blockScoredComponent`s): each submits and is numbered as an answer
 * is (CORE-REQUESTS row 102).
 */
export const SCORED_BLOCKS = new Set(["matching", "pretzel", "cardSort"]);

export const FORCE_FLAGS = [
    "forceDisable",
    "forceShowCorrectness",
    "forceShowSolution",
    "forceUnsuppressCheckWork",
] as const;

/** The force flags among a host's flags: each only when true. */
export function forceFlags(flags: Record<string, unknown>): ForceFlags {
    return Object.fromEntries(
        FORCE_FLAGS.filter((name) => flags[name] === true).map((name) => [
            name,
            true,
        ]),
    );
}

/** The flags that hide nothing: the JavaScript core's defaults. */
export const SHOW_EVERYTHING: DisplayFlags = {
    showCorrectness: true,
    showFeedback: true,
    showHints: true,
    solutionDisplayMode: "button",
};

export class CellsBridge {
    /** Check every request against the core's interactive cells (ADR
     * 0018), and throw on a renderer action the table does not know. On in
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
    _interactive: Set<number> | null = null;
    /** For the benchmark (ADR 0020's comparison): the load's timing. */
    loadTiming: LoadTiming = { encode: NaN, core: NaN, bridge: 0 };
    /** The host's `readOnly` flag: the core refuses every action. */
    readOnly = false;
    /** The host's display flags, under which the core's view describes a
     * reference site (`./showReference.ts`). */
    display: DisplayFlags = SHOW_EVERYTHING;
    /** The document's words in its language, by tag (`CellsWords.bridge`),
     * which the core's view is given. Empty in English. */
    words: Readonly<Record<string, string>> = {};
    /** The host's `autoSubmit` flag, with which the core submits answers
     * in the tick that changes their responses. */
    autoSubmit = false;

    /** The last tick's failed rebuild (#3042), as a diagnostic, and where
     * the core placed its error box: before or after component `at`, the
     * input whose change was refused (DIAGNOSTICS-1.2). Null when the last
     * tick's rebuild did not fail. */
    rebuildFailure: {
        diagnostic: Diagnostic;
        at: number;
        place: "before" | "after";
    } | null = null;

    constructor(core: Core, memory: WebAssembly.Memory) {
        this.core = core;
        this.table = new CellsTable(core, memory);
        this._readDiagnostics();
        this._assignIds();
    }

    /** Read the diagnostics: they are per build. */
    _readDiagnostics() {
        this.diagnostics = JSON.parse(this.core.diagnostics_json());
    }

    /** Make the document read only, or writable again. */
    setReadOnly(readOnly: boolean) {
        this.readOnly = readOnly;
        this.core.set_read_only(readOnly);
    }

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

    /** What a submitted event and a result name answer `c` by: its
     * element's html id, as the view gives it (`s.P`, `r:2:1`, `_id_<n>`),
     * which every answer has and no two share (#3996). Without a view, its
     * name, else `_id_<n>` with `n` its element id, as the view would. */
    rootName(c: number): string {
        return (
            this.core.view_html_id(c) ??
            (this.table.name(c) || `_id_${this._idByComponent.get(c) ?? c}`)
        );
    }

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
        // The answers are the build's: the tree changes only in a rebuild
        // (`_afterTick`), so they are found once per build.
        if (this._answers) return this._answers;
        this._answers = this._findAnswers();
        return this._answers;
    }

    /** `answers`, found by a walk of the tree; cached until a rebuild. */
    _answers: number[] | null = null;

    /**
     * What submits as an answer does, in document order: the answers and
     * the components scored as one block (`SCORED_BLOCKS`, a `<matching>`),
     * as the current core numbers and submits them (`numberAnswers`,
     * `submitScoredComponentResponses`).
     */
    scored(): number[] {
        if (this._scored) return this._scored;
        this._scored = this._findAnswers(
            (type) => type === "answer" || SCORED_BLOCKS.has(type),
        );
        return this._scored;
    }

    /** `scored`, cached until a rebuild. */
    _scored: number[] | null = null;

    _findAnswers(
        which: (type: string) => boolean = (type) => type === "answer",
    ): number[] {
        const t = this.table;
        t.sync();
        const out: number[] = [];
        const seen = new Set<number>();
        const stack = [t.root()];
        while (stack.length > 0) {
            const c = stack.pop()!;
            if (seen.has(c)) continue;
            seen.add(c);
            const type = t.componentType(c);
            if (which(type)) {
                out.push(c);
                // An answer or a block is a leaf: what is inside it is
                // its own (`numberAnswers`).
                if (type !== "answer") continue;
            }
            const children = t.children(c);
            for (let i = children.length - 1; i >= 0; i--) {
                const child = children[i];
                if ("component" in child) stack.push(child.component);
            }
        }
        for (let c = 0; c < t.length; c++) {
            if (!seen.has(c) && which(t.componentType(c))) out.push(c);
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

    /** After a tick: its failed rebuild, kept until the next tick; after a
     * rebuild, the table read again and the elements renumbered, each
     * keeping its id by its stable key. */
    _afterTick(_changed?: Uint32Array) {
        const failure = this.core.last_rebuild_diagnostic_json();
        const errorBox = this.core.last_rebuild_failure_box_json();
        this.rebuildFailure =
            failure && errorBox
                ? {
                      diagnostic: JSON.parse(failure) as Diagnostic,
                      ...JSON.parse(errorBox),
                  }
                : null;
        if (this.core.last_rebuilt()) {
            this.table.reload();
            this._readDiagnostics();
            this._interactive = null;
            this._answers = null;
            this._scored = null;
            this._componentById.clear();
            this._idByComponent.clear();
            this._assignIds();
        } else {
            this.table.sync();
        }
    }

    /** Give every component reachable from the root an element id, by its
     * stable key: a new key gets a new id, a known one keeps its own. With
     * `from`, the components reachable from it instead, keyed under
     * `fromKey`: a reference site's (`./showReference.ts`), which no
     * component of the document reaches. */
    _assignIds(from?: number, fromKey?: string) {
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
