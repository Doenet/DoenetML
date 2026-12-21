/**
 * What the renderer sees of each cells component type (ADR 0020): the element
 * it stands as, the props its prototype component renderer declares, and its
 * children. A component type with no entry here is sent by its tag with no
 * props, for the renderer to warn about.
 *
 * Every cell a contract reads goes through a `Reads`, which records it (an
 * element is recomputed when one changes) and, in development and tests,
 * checks it is an output (ADR 0019).
 */
import { CellsTable, NONE } from "./table";
import {
    cellLayout,
    rowLayout,
    sideBySideLayout,
    tabularLayout,
} from "./layout";

/** The blank expression the other cores show for an empty math. */
const BLANK = "＿";

/** Cell reads of one element, recorded as it is computed. */
export class Reads {
    table: CellsTable;
    deps = new Set<number>();
    /** Components a prop names as an element (a division's `title`),
     * which the renderer needs whether or not they are children. */
    refs = new Set<number>();
    _idOf: (component: number) => number;
    /** Throws on a cell that is not an output; null when unchecked. */
    check: ((cell: number) => void) | null;
    /** The bridge's words in the document's language, by the tag they
     * name (`CellsWords.bridge`); empty in English. */
    words: Readonly<Record<string, string>>;

    constructor(
        table: CellsTable,
        idOf: (component: number) => number,
        check: ((cell: number) => void) | null,
        words: Readonly<Record<string, string>> = {},
    ) {
        this.table = table;
        this._idOf = idOf;
        this.check = check;
        this.words = words;
    }

    /** The word for `tag` in the document's language, else `english`. */
    word(tag: string, english: string): string {
        return this.words[tag] ?? english;
    }

    /** The element id of a component a prop names. */
    idOf(component: number): number {
        this.refs.add(component);
        return this._idOf(component);
    }

    /** The value of a cell, recorded. */
    cell(cell: number): number {
        this.check?.(cell);
        this.deps.add(cell);
        return this.table.value(cell);
    }

    /** The `n` consecutive cells from the prop `name` of `c` on (a curve's
     * samples), recorded. */
    run(c: number, name: string, n: number): number[] {
        const first = this.table.cell(c, name);
        if (first === undefined) return [];
        return Array.from({ length: n }, (_, i) => this.cell(first + i));
    }

    /** The number prop `name` of `c`; NaN when its type has none. */
    num(c: number, name: string): number {
        const cell = this.table.cell(c, name);
        return cell === undefined ? NaN : this.cell(cell);
    }

    /** Whether `cell` holds the missing value (ADR 0046), recorded. */
    missingCell(cell: number): boolean {
        this.cell(cell);
        return this.table.isMissing(cell);
    }

    /** Whether the prop `name` of `c` is missing. */
    missing(c: number, name: string): boolean {
        const cell = this.table.cell(c, name);
        return cell !== undefined && this.missingCell(cell);
    }

    bool(c: number, name: string): boolean {
        return this.num(c, name) === 1;
    }

    /** A boolean prop as a boolean element's value: the blank when it is
     * missing, which the renderer prints as it prints the value. */
    boolValue(c: number, name: string): boolean | string {
        return this.missing(c, name) ? BLANK : this.bool(c, name);
    }

    /** The text prop `name` of `c` (a string id in its cell); the blank
     * when it is missing. */
    text(c: number, name: string): string {
        if (this.missing(c, name)) return BLANK;
        const id = this.num(c, name);
        return Number.isNaN(id) ? "" : this.table.string(id);
    }

    /** The number in `cell` as text, `decimals` as `formatNumber` takes
     * it; the blank when it is missing. */
    cellText(cell: number, decimals: string | null): string {
        return this.missingCell(cell)
            ? BLANK
            : formatNumber(this.cell(cell), decimals);
    }

    /** The number prop `name` of `c` as text, as `cellText`. */
    numText(c: number, name: string, decimals: string | null): string {
        const cell = this.table.cell(c, name);
        return cell === undefined
            ? formatNumber(NaN, decimals)
            : this.cellText(cell, decimals);
    }

    /** A number's `value` as text, rounded and written by its
     * number-display settings, as the current core writes a number's
     * `text` (ADR 0071); the blank when it is missing. */
    numberText(c: number): string {
        if (this.missing(c, "value")) return BLANK;
        return this.table.core.number_display_text(
            this.num(c, "value"),
            displaySettings(this.table, c, (cell) => this.cell(cell)),
        );
    }

    /** LaTeX of the expression a math cell holds, from the core's own
     * engine; the blank expression when its handle is NaN. */
    exprLatex(c: number, name: string): string {
        const cell = this.table.cell(c, name);
        if (cell === undefined || Number.isNaN(this.cell(cell))) {
            return BLANK;
        }
        return this.table.core.expr_latex(cell);
    }

    /** How the cascade above `c` shows it (ADR 0062): 0 shown, 1 a
     * held-back step that keeps its heading and hides what it holds, 2
     * hidden. The cells the core read are recorded, so a step revealed
     * recomputes the element. Asked only of a component a cascade may
     * govern: a step, a message, a message inside a step. */
    revealed(c: number): number {
        if (!governedByCascade(this.table, c)) return 0;
        for (const cell of this.table.core.reveal_reads(c) as Uint32Array) {
            this.cell(cell);
        }
        return this.table.core.revealed(c);
    }

    /** The number `c` takes from its document-wide counter (a figure's,
     * a table's, a footnote's; ADR 0044), null when it takes none. The
     * core counts it through the active cases; the cells it read are
     * recorded, so a case that switches recomputes it. */
    counter(c: number): number | null {
        for (const cell of this.table.core.counter_reads(c) as Uint32Array) {
            this.cell(cell);
        }
        return this.table.core.counter_number(c) ?? null;
    }

    /** LaTeX of a math component's value: the number its lowered chain
     * computes, or the expression its math cell holds (ADR 0005), rounded
     * and written by its number-display settings, as the current core
     * writes a math's `latex`. */
    mathLatex(c: number): string {
        const display = displaySettings(this.table, c, (cell) =>
            this.cell(cell),
        );
        const missing = this.missing(c, "value");
        const value = this.num(c, "value");
        // The expression as written when its cell holds one (`6/2`, ADR
        // 0043), as the current core shows it.
        const exprCell = this.table.cell(c, "expr");
        if (exprCell !== undefined && !Number.isNaN(this.cell(exprCell))) {
            return this.table.core.display_latex(exprCell, display);
        }
        if (missing) return BLANK;
        if (Number.isNaN(value) && exprCell !== undefined) return BLANK;
        return Number.isFinite(value)
            ? this.table.core.number_display_latex(value, display)
            : numberLatex(value);
    }

    /** LaTeX of a value that is a number or, when the core made it one, an
     * expression in `exprProp` (an operator over math, an angle's measure;
     * ADR 0043): the expression when its cell holds one, else the number
     * `prop`. */
    exprOrNumberLatex(c: number, exprProp: string, prop: string): string {
        const cell = this.table.cell(c, exprProp);
        if (cell !== undefined && !Number.isNaN(this.cell(cell))) {
            return this.table.core.expr_latex(cell);
        }
        return numberLatex(this.num(c, prop));
    }
}

/** The row of the list a copy of a list copies that row `c` of the copy
 * stands at the place of: the referent's component child at `c`'s place
 * among the copy's, when `c`'s parent is a copy of a list of its own type
 * with rows. */
function copiedRow(table: CellsTable, c: number): number | null {
    const p = table.parent(c);
    if (p === null) return null;
    const rp = table.referent(p);
    if (rp === null || table.componentType(rp) !== table.componentType(p)) {
        return null;
    }
    const comps = (x: number) =>
        table
            .children(x)
            .flatMap((ch) => ("component" in ch ? [ch.component] : []));
    const at = comps(p).indexOf(c);
    if (at < 0) return null;
    const source = comps(rp)[at];
    return source === undefined || source === c ? null : source;
}

/** Whether `c` is hidden by its `hide`: the nearest of it and its
 * referents whose `hide` cell is given (not NaN) says, so an extend of a
 * hidden value is hidden unless it says `hide="false"` (ADR 0071). The
 * cells are read through `read`, so a change redraws. */
export function hiddenByHide(
    table: CellsTable,
    c: number,
    read: ReadCell = (cell) => table.value(cell),
): boolean {
    // A collect's copy is hidden when the collect's `hide` is true; its
    // `hide="false"` doesn't reveal a hidden source (INHERITANCE-1.5).
    const p = table.parent(c);
    if (p !== null && table.componentType(p) === "collect") {
        const cell = table.cell(p, "hide");
        const v = cell === undefined ? NaN : read(cell);
        if (!Number.isNaN(v) && v !== 0) return true;
    }
    // A row a copy of a list made, with no `hide` of its own, is hidden as
    // the copied list's row at its place is (LISTS-1.5): a reference to the
    // list keeps a hidden entry hidden.
    if (table.cell(c, "hide") === undefined) {
        const source = copiedRow(table, c);
        if (source !== null) return hiddenByHide(table, source, read);
    }
    for (let k: number | null = c; k !== null; k = table.referent(k)) {
        const cell = table.cell(k, "hide");
        if (cell === undefined) return false;
        const v = read(cell);
        if (!Number.isNaN(v)) return v !== 0;
        // Made from its referent's value or a prop of it (`$mi` of an
        // input), not an extend of it: shown wherever it is
        // (INHERITANCE-1.5), as the core's `hidden_value` has it.
        const r = table.referent(k);
        if (r !== null && table.componentType(r) !== table.componentType(k)) {
            return false;
        }
    }
    return false;
}

/** Whether a cascade may govern how `c` is shown (ADR 0062): it is a
 * message, or a cascade is the nearest ancestor that stands as more than
 * its children, or the one around it. */
export function governedByCascade(table: CellsTable, c: number): boolean {
    if (table.componentType(c) === "cascadeMessage") return true;
    let p = table.parent(c);
    while (p !== null && TRANSPARENT.has(table.componentType(p))) {
        p = table.parent(p);
    }
    return p !== null && table.componentType(p) === "cascade";
}

export type Role =
    /** An element of its own. */
    | "element"
    /** Stands as its children, spliced into its parent's. */
    | "transparent"
    /** Not sent: no view of its own. */
    | "omit";

export type Contract = {
    /** The element's name; the component's tag by default. */
    name?: (table: CellsTable, c: number, inGraph: boolean) => string;
    props?: (r: Reads, c: number, inGraph: boolean) => Record<string, unknown>;
    /** Leave this child component out of the element's children (a title
     * drawn from a prop instead). `r` records the cells it reads, so the
     * element is recomputed when one changes (a paginator's page). */
    excludeChild?: (
        table: CellsTable,
        c: number,
        child: number,
        r: Reads,
    ) => boolean;
    /** Only an element's children are in its graph (a graph's own). */
    graph?: boolean;
    /** No children at all, text included: everything the element shows
     * is in its props. */
    noChildren?: boolean;
};

/** The element a ref's `to` names (`to="$sec"`): the component the core
 * resolved where the ref is written, the one its `linkText` reads (#2947),
 * so a ref in a repeat's iteration links to that iteration's section. The
 * bridge only maps it to an element; null for a web address, or a
 * reference that names nothing. */
function refTarget(r: Reads, c: number): number | null {
    const target = r.table.core.link_target(c);
    if (target === NONE) return null;
    const id = r.idOf(target);
    return id === undefined ? null : id;
}

/** How a number shows as text: `displayDecimals` when the author gave it,
 * else ten significant digits, as the other cores' default. */
export function formatNumber(v: number, decimals: string | null): string {
    if (Number.isNaN(v)) return "NaN";
    if (decimals !== null) {
        const d = Number(decimals);
        if (Number.isInteger(d) && d >= 0) return v.toFixed(d);
    }
    if (Number.isInteger(v)) return String(v);
    return String(Number(v.toPrecision(10)));
}

/** A number as a `Math` prop: the serialized AST the renderers parse with
 * `numberFromSerializedAst` (the JS bridge sends the same). */
function mathObject(v: number) {
    return { math_object: String(v) };
}

/** A number as LaTeX. */
export function numberLatex(v: number): string {
    if (Number.isNaN(v)) return "\\mathrm{NaN}";
    if (v === Infinity) return "\\infty";
    if (v === -Infinity) return "-\\infty";
    return String(v);
}

/** Reads a cell's value, recording the read where the caller records
 * them. */
type ReadCell = (cell: number) => number;

/** Display setting `name` as `k` writes it, a number, or null when `k`
 * writes none or it is no number. When `k`'s type has a cell for it (ADR
 * 0058), that cell: the literal or the value a reference names, which a
 * tick may change, and not given (NaN) where `k` writes none (a reference
 * is no literal attribute, so the cell is what says `k` writes it). Else
 * the literal attribute, a flag reading as `ifTrue` when present and not
 * `false`, as 0 when `false`. */
function ownSetting(
    table: CellsTable,
    k: number,
    name: string,
    read: ReadCell,
    ifTrue = 1,
): number | null {
    const cell = table.cell(k, name);
    if (cell !== undefined) {
        const v = read(cell);
        return Number.isNaN(v) ? null : v;
    }
    const text = table.attr(k, name);
    if (text === null) return null;
    const t = text.trim().toLowerCase();
    if (t === "" || t === "true") return ifTrue;
    if (t === "false") return 0;
    const v = Number(t);
    return Number.isNaN(v) ? null : v;
}

/** Where `c`'s display settings are looked for, nearest first: `c` and
 * its referents, then, for an entry of a list (a row, ADR 0041), the list
 * and its referents, so the list's settings fill in what the entry does
 * not write (ADR 0071); then, for a copy of a prop, the prop's owner and
 * its referents (ADR 0107), as the core's text reads them. */
function settingsChain(table: CellsTable, c: number): number[] {
    const known = table.settingsChains.get(c);
    if (known) return known;
    const chain: number[] = [];
    const from = (start: number | null | undefined) => {
        for (let k = start ?? null; k !== null; k = table.referent(k)) {
            chain.push(k);
        }
    };
    from(c);
    from(table.core.entry_list(c));
    let owner: number | null | undefined = null;
    for (const k of chain) {
        owner = table.core.settings_from(k);
        if (owner !== undefined && owner !== null) break;
    }
    from(owner);
    table.settingsChains.set(c, chain);
    return chain;
}

/** Display setting `name` of the nearest of `c`'s settings chain writing
 * it ([`ownSetting`], [`settingsChain`]); `fallback` when none does. */
function settingThrough(
    table: CellsTable,
    c: number,
    name: string,
    fallback: number,
    read: ReadCell,
    ifTrue = 1,
): number {
    for (const k of settingsChain(table, c)) {
        const v = ownSetting(table, k, name, read, ifTrue);
        if (v !== null) return v;
    }
    return fallback;
}

/** The number-display settings of `c`, as the six numbers the core's
 * `display_latex` takes: `displayDigits`, `displayDecimals`,
 * `displaySmallAsZero`, `padZeros`, `avoidScientificNotation` and
 * `displayBlanks`, resolved as the current core resolves them
 * (`utils/numberDisplay.js`). Digits and decimals come from the nearest of
 * `c`'s settings chain (`settingsChain`) that gives either: there, the one it does not give
 * is off (digits 0, decimals none), so `<math extend="$m"
 * displayDigits="5"/>` rounds by digits alone; with neither anywhere, 3
 * digits and at least 2 decimals. A setting given by a reference
 * (`displayDigits="$n"`) is the value its cell holds (ADR 0058), read
 * through `read`, so a change of it redraws. */
export function displaySettings(
    table: CellsTable,
    c: number,
    read: ReadCell = (cell) => table.value(cell),
): Float64Array {
    let digits = 3;
    let decimals = 2;
    for (const k of settingsChain(table, c)) {
        const ownDigits = ownSetting(table, k, "displayDigits", read);
        const ownDecimals = ownSetting(table, k, "displayDecimals", read);
        if (ownDigits !== null || ownDecimals !== null) {
            digits = ownDigits ?? 0;
            decimals = ownDecimals ?? -Infinity;
            break;
        }
    }
    return Float64Array.from([
        digits,
        decimals,
        settingThrough(table, c, "displaySmallAsZero", 1e-14, read, 1e-14),
        settingThrough(table, c, "padZeros", 0, read),
        settingThrough(table, c, "avoidScientificNotation", 0, read),
        settingThrough(table, c, "displayBlanks", 1, read),
    ]);
}

/** LaTeX of a point's coordinates, rounded and written by its
 * number-display settings as the current core writes a point's `latex`;
 * a missing coordinate is the blank. */
export function pointLatex(r: Reads, c: number): string {
    const cells = ["x", "y"].map((name) => r.table.cell(c, name));
    if (cells.some((cell) => cell === undefined)) return BLANK;
    if (cells.some((cell) => r.missingCell(cell!))) {
        const entry = (cell: number) =>
            r.table.isMissing(cell) ? BLANK : numberLatex(r.cell(cell));
        return `\\left( ${cells.map((cell) => entry(cell!)).join(", ")} \\right)`;
    }
    for (const cell of cells) r.cell(cell!);
    return r.table.core.coords_latex(
        Uint32Array.from(cells as number[]),
        displaySettings(r.table, c, (cell) => r.cell(cell)),
    );
}

/** The `<label>` children of `c`, each a label component standing as its
 * children (ADR 0075). */
function labelChildren(table: CellsTable, c: number): number[] {
    return childrenOfType(table, c, "label");
}

/** A label: the text of the last `<label>` child (of several, the last
 * one written is used, so one added inside an extend replaces the
 * referent's), else the `label` attribute, else the referent's label when
 * `c` is a reference (ADR 0024). */
export function label(table: CellsTable, c: number): string {
    const children = labelChildren(table, c);
    if (children.length) {
        const last = children[children.length - 1];
        return hiddenByHide(table, last) ? "" : labelValue(table, last);
    }
    const attr = table.attr(c, "label");
    if (attr !== null) return attr;
    const isName = table.attr(c, "labelIsName");
    if (isName !== null && isName.trim().toLowerCase() !== "false") {
        return nameAsLabel(table, c);
    }
    const referent = table.referent(c);
    if (referent !== null) return label(table, referent);
    // The input an answer makes (no source of its own) shows the answer's
    // label (ADR 0077).
    const parent = table.parent(c);
    if (
        table.node(c) === NONE &&
        parent !== null &&
        table.componentType(parent) === "answer"
    ) {
        return label(table, parent);
    }
    return "";
}

/** The text of a `<label>` component, as the current core's label's
 * `value` joins its children: text as written, a math or math notation
 * (`<m>`, `<me>`, `<md>`) as its LaTeX between `\\(` and `\\)`, a label
 * inside as its own, anything else as its text; a hidden one as nothing. */
export function labelValue(table: CellsTable, c: number): string {
    const r = new Reads(table, (k) => k, null);
    return table
        .children(c)
        .map((child) => {
            if ("text" in child) return child.text;
            const k = child.component;
            if (hiddenByHide(table, k)) return "";
            const type = table.componentType(k);
            if (type === "label") return labelValue(table, k);
            if (
                type === "m" ||
                type === "me" ||
                type === "md" ||
                type === "men" ||
                type === "mdn"
            ) {
                return `\\(${mdLatex(r, k)}\\)`;
            }
            if (type === "math") return `\\(${r.mathLatex(k)}\\)`;
            // A prop reference's value (`$f.formula`), when it is math.
            if (type === "mathValue") {
                const cell = table.cell(k, "value");
                if (
                    cell !== undefined &&
                    table.core.cell_holds(cell) === "math" &&
                    !Number.isNaN(r.cell(cell))
                ) {
                    return `\\(${heldLatex(r, cell)}\\)`;
                }
            }
            return table.core.component_text(k);
        })
        .join("")
        .trim();
}

/** Whether a label's text holds LaTeX, between `\\(` and `\\)`, as the
 * current core's label's `hasLatex` reads its value. */
export function labelHasLatex(text: string): boolean {
    return /\\\(.*\\\)/.test(text);
}

/** A label made from a name (`labelIsName`), as the current core makes
 * it: its own name, else the name of what it references; words split at
 * `_` and `-`, or at the capitals of a camel-case or Pascal-case name. */
function nameAsLabel(table: CellsTable, c: number): string {
    let name = "";
    for (let k: number | null = c; k !== null; k = table.referent(k)) {
        // The core keeps names apart from the literal attributes.
        const id = table.cols.name[k];
        const own = id === NONE ? table.attr(k, "name") : table.string(id);
        if (own) {
            name = own.trim();
            break;
        }
    }
    if (name === "" || name.startsWith("_")) return "";
    if (/[_-]/.test(name)) return name.replace(/[_-]/g, " ");
    if (/^[a-z]/.test(name) && /[A-Z]/.test(name)) {
        return name.replace(/([A-Z])/g, " $1").toLowerCase();
    }
    if (/^[A-Z]/.test(name) && /[a-z]/.test(name)) {
        return name.replace(/([A-Z])/g, " $1").slice(1);
    }
    return name;
}

/** The fields every input renderer declares from its literal attributes:
 * document text, not state. */
function inputPresentation(r: Reads, c: number) {
    const table = r.table;
    // Where its label sits: its `labelPosition` prop, which the core reads
    // from the attribute as the current core does (ADR 0089).
    const position =
        r.table.cell(c, "labelPosition") === undefined ||
        r.missing(c, "labelPosition")
            ? undefined
            : r.text(c, "labelPosition");
    const text = label(table, c);
    return {
        label: text,
        labelHasLatex: labelHasLatex(text),
        labelPosition: position === "start" ? "start" : "end",
        shortDescription: inputShortDescription(table, c),
    };
}

/** An input's short description: its `shortDescription` attribute, or,
 * for the input an answer makes (no source of its own), the answer's
 * short description, as its label is the answer's (ADR 0077, ADR 0088). */
export function inputShortDescription(table: CellsTable, c: number): string {
    const own = table.attr(c, "shortDescription");
    if (own !== null) return own;
    const parent = table.parent(c);
    if (
        table.node(c) === NONE &&
        parent !== null &&
        table.componentType(parent) === "answer"
    ) {
        return shortDescription(table, parent);
    }
    return "";
}

/** The places chosen of a choice input, as shown and in the order chosen:
 * with `selectMultiple`, the first `numSelectedIndices` of its
 * `selectedIndices` sequence (ADR 0077, amended); else its one
 * `selectedIndex`, when it names a choice. */
function selectedPlaces(r: Reads, c: number, n: number): number[] {
    if (r.num(c, "selectMultiple") === 1) {
        const cells = r.table.listCells(c);
        if (cells.length !== 3 * n) return [];
        const count = r.num(c, "numSelectedIndices");
        const live = Number.isInteger(count) ? Math.min(count, n) : 0;
        return cells.slice(n, n + live).map((cell) => r.cell(cell));
    }
    const selected = r.num(c, "selectedIndex");
    return Number.isInteger(selected) && selected >= 1 ? [selected] : [];
}

/** LaTeX of what a cell of a math list's entry holds: its expression (the
 * blank one for none), or the number an entry aliasing one holds; a
 * sort's text entry (ADR 0053) as text. */
function heldLatex(r: Reads, cell: number): string {
    const v = r.cell(cell);
    if (r.table.core.cell_holds(cell) === "text") {
        if (r.missingCell(cell)) return BLANK;
        return `\\text{${Number.isNaN(v) ? "" : r.table.string(v)}}`;
    }
    if (r.table.core.cell_holds(cell) !== "math") return numberLatex(v);
    return Number.isNaN(v) ? BLANK : r.table.core.expr_latex(cell);
}

function flag(table: CellsTable, c: number, name: string): boolean {
    const text = table.attr(c, name);
    return text !== null && text.trim().toLowerCase() !== "false";
}

/** A section's tag and the word its title shows, by its `label` cell: the
 * core's `SECTION_TAGS`, in order. */
export const SECTION_KINDS: [tag: string, word: string][] = [
    ["section", "Section"],
    ["subsection", "Section"],
    ["subsubsection", "Section"],
    ["problem", "Problem"],
    ["exercise", "Exercise"],
    ["example", "Example"],
    ["question", "Question"],
    ["activity", "Activity"],
    ["definition", "Definition"],
    ["note", "Note"],
    ["theorem", "Theorem"],
    ["paragraphs", "Paragraphs"],
    ["objectives", "Objectives"],
    ["part", "Part"],
    ["task", "Task"],
    ["problems", "Problems"],
    ["exercises", "Exercises"],
];

/** Divisions drawn boxed unless `boxed="false"`, as in the current core. */
const BOXED_BY_DEFAULT = new Set(["objectives"]);

/** Whether a division of tag `tag` is drawn boxed: its own `boxed`, else
 * a cascade's `boxAll` when it is one of the cascade's steps (ADR 0062),
 * else its tag's default, as in the current core. */
export function sectionBoxed(table: CellsTable, c: number, tag: string) {
    if (table.attr(c, "boxed") !== null) return flag(table, c, "boxed");
    let p = table.parent(c);
    while (p !== null && TRANSPARENT.has(table.componentType(p))) {
        p = table.parent(p);
    }
    if (p !== null && table.componentType(p) === "cascade") {
        if (flag(table, p, "boxAll")) return true;
    }
    return BOXED_BY_DEFAULT.has(tag);
}

/** The types numbered among their sibling divisions: the core's types
 * that declare `numbered`. */
const NUMBERED_TYPES = new Set(["section", "aside"]);

/** A section's full number ("2.1"), as the core composes it: its own,
 * after its nearest section ancestor's when it includes it and is no list
 * item (ADR 0054). The `number` cells of it and its numbered ancestors are
 * read, so a count that changes recomputes it. */
function sectionNumber(r: Reads, c: number): string {
    for (let p: number | null = c; p !== null; p = r.table.parent(p)) {
        if (NUMBERED_TYPES.has(r.table.componentType(p))) {
            r.num(p, "number");
        }
    }
    return r.table.core.section_number(c) ?? String(r.num(c, "number"));
}

function sectionDepth(table: CellsTable, c: number): number {
    let depth = 1;
    for (let p = table.parent(c); p !== null; p = table.parent(p)) {
        if (table.componentType(p) === "section") depth++;
    }
    return depth;
}

/** What a figure or a table calls itself: "Figure 2", or the word alone
 * when it takes no number. */
function counterName(word: string, number: number | null): string {
    return number === null ? word : `${word} ${number}`;
}

/** The last `<title>` child: of several, the last one written is used,
 * so one added inside an extend replaces the referent's. */
function titleChild(table: CellsTable, c: number): number | null {
    const titles = childrenOfType(table, c, "title");
    return titles.length ? titles[titles.length - 1] : null;
}

function listDepth(table: CellsTable, c: number, kind: "Ol" | "Ul") {
    let depth = 1;
    for (let p = table.parent(c); p !== null; p = table.parent(p)) {
        const type = table.componentType(p);
        if (type === "ol" || type === "ul") depth++;
    }
    return kind === "Ol" ? { Ol: depth } : { Ul: depth };
}

/** A number in math notation: six significant digits, no trailing zeros. */
function mathNumber(v: number): string {
    return Number.isFinite(v) ? String(Number(v.toPrecision(6))) : String(v);
}

const NUMBER_TYPES = new Set([
    "number",
    "clampNumber",
    "evaluate",
    "numberInput",
    "slider",
    // The numeric operators.
    "abs",
    "sign",
    "floor",
    "ceil",
    "round",
    "setSmallToZero",
    "wrapNumberPeriodic",
    "sum",
    "product",
    "mean",
    "median",
    "variance",
    "standardDeviation",
    "count",
    "min",
    "max",
    "mod",
    "gcd",
    "lcm",
    // A part of a math (ADR 0104).
    "extractMath",
    "integer",
    "argMin",
    "argMax",
    "indexOf",
    "searchSorted",
    // math-operators group
    "substitute",
    "convertSetToList",
]);

/** A component's value as LaTeX, where math notation refers to it. */
function valueLatex(r: Reads, c: number): string {
    const type = r.table.componentType(c);
    if (
        type === "math" ||
        type === "coords" ||
        type === "mathInput" ||
        type === "interval" ||
        type === "subsetOfReals"
    ) {
        return r.mathLatex(c);
    }
    if (NUMBER_TYPES.has(type)) {
        // Rounded and written by its own number-display settings, as the
        // current core's `latex` of it is.
        const display = displaySettings(r.table, c, (cell) => r.cell(cell));
        // An operator over math holds an expression (ADR 0043).
        const expr = r.table.cell(c, "expr");
        if (expr !== undefined && !Number.isNaN(r.cell(expr))) {
            return r.table.core.display_latex(expr, display);
        }
        if (r.missing(c, "value")) return BLANK;
        const value = r.num(c, "value");
        return Number.isFinite(value)
            ? r.table.core.number_display_latex(value, display)
            : numberLatex(value);
    }
    if (type === "intComma") {
        return groupDigits(r.numText(c, "value", null));
    }
    // A function shows its formula, a piecewise function its cases (ADR
    // 0102), rounded and written by its number-display settings.
    if (type === "function" || type === "piecewiseFunction") {
        const expr = r.table.cell(c, "expr");
        if (expr === undefined || Number.isNaN(r.cell(expr))) return BLANK;
        const display = displaySettings(r.table, c, (cell) => r.cell(cell));
        return r.table.core.display_latex(expr, display);
    }
    if (type === "pluralize") return `\\text{${r.text(c, "value")}}`;
    if (type === "text" || type === "textInput") {
        return `\\text{${r.text(c, "value")}}`;
    }
    // A list shows its items separated by commas, as the current core's
    // `createDisplayedMathString` of a list does, unless `asList="false"`.
    const asList = r.table.attrThrough(c, "asList");
    const isList =
        asList !== null
            ? asList.trim().toLowerCase() !== "false"
            : LIST_LIKE.has(type);
    return childrenLatex(r, c, isList ? ", " : " ");
}

/** The LaTeX of math notation's children (`<m>`, `<mrow>`): text as written,
 * and a component it refers to as its value, each trimmed and the
 * nonblank ones joined by spaces, as the current core joins them
 * (`createInputStringFromChildren` with `createDisplayedMathString`). */
export function childrenLatex(r: Reads, c: number, separator = " "): string {
    return r.table
        .children(c)
        .map((child) =>
            ("text" in child
                ? child.text
                : valueLatex(r, child.component)
            ).trim(),
        )
        .filter((piece) => piece !== "")
        .join(separator);
}

/** The LaTeX of an `<md>` or an `<mdn>`: each row's, after `\\tag{n}`
 * when it is numbered (its `equationTag`, ADR 0044, amended) and
 * `\\notag ` when not, joined by `\\\\`, as the current core composes
 * the rows of a display. One with no `<mrow>` (an `<me>`, a `<men>`) is
 * its children's, as an `<m>`'s. */
export function mdLatex(r: Reads, c: number): string {
    const rows = childrenOfType(r.table, c, "mrow");
    if (rows.length === 0) return childrenLatex(r, c);
    return rows
        .map(
            (row) =>
                (r.num(row, "numbered") === 1
                    ? `\\tag{${r.text(row, "equationTag")}}`
                    : "\\notag ") + childrenLatex(r, row),
        )
        .join("\\\\");
}

/** The child components of `c` with this type, in order. */
function childrenOfType(table: CellsTable, c: number, type: string): number[] {
    return table
        .children(c)
        .flatMap((child) =>
            "component" in child &&
            table.componentType(child.component) === type
                ? [child.component]
                : [],
        );
}

/** The points under `c`, through components that stand as their children
 * (a shape's vertices over a repeat's points, ADR 0075). */
function pointsUnder(table: CellsTable, c: number): number[] {
    return table.children(c).flatMap((child) => {
        if (!("component" in child)) return [];
        const type = table.componentType(child.component);
        if (type === "point") return [child.component];
        return TRANSPARENT.has(type) ? pointsUnder(table, child.component) : [];
    });
}

/** The cells of a shape's vertices, `[xCell, yCell]` each: its list's
 * (ADR 0016), or, for one over a repeat's points (ADR 0075), the points
 * of its iterations. */
export function vertexCells(table: CellsTable, c: number): [number, number][] {
    const cells = table.listCells(c);
    if (cells.length > 0) {
        const out: [number, number][] = [];
        for (let i = 0; i + 1 < cells.length; i += 2) {
            out.push([cells[i], cells[i + 1]]);
        }
        return out;
    }
    return pointsUnder(table, c).flatMap((p) => {
        const x = table.cell(p, "x");
        const y = table.cell(p, "y");
        return x === undefined || y === undefined ? [] : [[x, y]];
    }) as [number, number][];
}

/** Pairs of a list of cells (`x1, y1, x2, y2, ...`) as points. */
function pairs(r: Reads, cells: number[]): [number, number][] {
    const out: [number, number][] = [];
    for (let i = 0; i + 1 < cells.length; i += 2) {
        out.push([r.cell(cells[i]), r.cell(cells[i + 1])]);
    }
    return out;
}

/** A formatted number with its integer digits in groups of three,
 * separated by commas, as an `<intComma>` shows it (the core's
 * `TextKind::Grouped`): `25236501.35` is `25,236,501.35`. */
export function groupDigits(number: string): string {
    const match = /^(-?)(\d+)(.*)$/s.exec(number);
    if (!match) return number;
    const [, sign, int, tail] = match;
    return sign + int.replace(/\B(?=(\d{3})+$)/g, ",") + tail;
}

/** The text of a `<latex>`: its text as written and the LaTeX of the
 * values inside it, each trimmed and the empty left out, joined by spaces,
 * as the other cores join its pieces. A text inside shows its text. */
function latexText(r: Reads, c: number): string {
    return r.table
        .children(c)
        .map((child) => {
            if ("text" in child) return child.text.trim();
            const k = child.component;
            const type = r.table.componentType(k);
            if (type === "text" || type === "textInput") {
                return r.text(k, "value").trim();
            }
            return valueLatex(r, k).trim();
        })
        .filter(Boolean)
        .join(" ");
}

/** A number shown as math notation (the renderer draws it with `M`). */
const MATH_VALUE: Contract = {
    props: (r, c) => ({ latex: r.mathLatex(c), renderMode: "inline" }),
};

/** An operator: its value as math notation, the expression an operator over
 * math holds (ADR 0043), else its number. Its children are its operands,
 * never drawn. */
const OPERATOR_VALUE: Contract = {
    props: (r, c) => ({
        latex: r.exprOrNumberLatex(c, "expr", "value"),
        renderMode: "inline",
    }),
    noChildren: true,
};

/** A boolean operator: its value. Its children are its operands, never
 * drawn. */
const BOOLEAN_OPERATOR: Contract = {
    props: (r, c) => ({ value: r.boolValue(c, "value") }),
    noChildren: true,
};

/** A function's or a derivative's curve: in a graph, a polyline through
 * its samples, which the core takes over the graph's x-range. Its `curve`
 * prop says whether it has one: a function of several variables, or one
 * returning a tuple, has `curve` 0, no samples and no curve. Whether the
 * samples are derived or constants (folded, in a graph whose `fixAxes`
 * holds its bounds; ADR 0028) is no concern of the bridge's. In text it
 * has no view yet. */
const CURVE: Contract = {
    name: (table, c, inGraph) => (inGraph ? "polyline" : table.tag(c)),
    props: (r, c, inGraph) => {
        if (!inGraph) return {};
        if (!r.bool(c, "curve")) return { numericalVertices: [] };
        const n = r.table.core.n_samples();
        const xmin = r.num(c, "xmin");
        const step = (r.num(c, "xmax") - xmin) / (n - 1);
        return {
            numericalVertices: r
                .run(c, "samples", n)
                .map((y, i) => [xmin + step * i, y]),
        };
    },
    noChildren: true,
};

/** A Bézier control's direction, by the code the core holds it as (ADR
 * 0091). */
export const CONTROL_DIRECTIONS = [
    "none",
    "both",
    "previous",
    "next",
    "symmetric",
];

/** A `<curve>` (ADR 0049): a polyline through its samples. A function's
 * graph (`parametric` 0) is sampled as a function's curve; a parametric
 * curve or a spline has its points' x-coordinates from `samplesX` and
 * y-coordinates from `samples`. A spline's through points are sent too,
 * for a renderer that drags them. */
const PLANE_CURVE: Contract = {
    name: (table, c, inGraph) => (inGraph ? "polyline" : table.tag(c)),
    props: (r, c, inGraph) => {
        if (!inGraph) return {};
        if (!r.bool(c, "parametric")) return CURVE.props!(r, c, inGraph);
        const n = r.table.core.n_samples();
        const ys = r.run(c, "samples", n);
        const vertices = r
            .run(c, "samplesX", n)
            .map((x, i) => [x, ys[i]] as [number, number]);
        const points = Array.from(r.table.core.prop_cells(c, "throughPoints"));
        const seq = (name: string) =>
            Array.from(r.table.core.prop_cells(c, name));
        // Its Bézier controls (ADR 0091), each point's toward the previous
        // point and the next, each side a list of points, and their
        // directions.
        const previous = pairs(r, seq("previousControlPoints"));
        const next = pairs(r, seq("nextControlPoints"));
        return {
            numericalVertices: vertices,
            numericalThroughPoints: pairs(r, points),
            numericalControlPoints: previous.map((p, k) => [p, next[k]]),
            vectorControlDirections: seq("vectorControlDirections").map(
                (cell) => CONTROL_DIRECTIONS[r.cell(cell)] ?? "none",
            ),
        };
    },
    noChildren: true,
};

/** A contract whose element is drawn only in a graph: outside one it
 * sends no props and reads no cells, since the core counts the component
 * rendered only in a graph (ADR 0019). */
function inGraphOnly(contract: Contract): Contract {
    const props = contract.props;
    return {
        ...contract,
        props:
            props && ((r, c, inGraph) => (inGraph ? props(r, c, inGraph) : {})),
    };
}

/** A point's props: in a graph its coordinates, which the renderer
 * parses, else their LaTeX. */
/** Where a point's label sits: its `labelPosition` prop, which the core
 * reads from the attribute (or what it references) as the current core
 * does, trimmed and lower-cased, its default for a value it does not take
 * (ADR 0089); `upperright` for a point with none (a list's row). */
export function pointLabelPosition(r: Reads, c: number): string {
    if (r.table.cell(c, "labelPosition") === undefined) return "upperright";
    if (r.missing(c, "labelPosition")) return "upperright";
    return r.text(c, "labelPosition");
}

function pointProps(r: Reads, c: number, inGraph: boolean) {
    const x = r.num(c, "x");
    const y = r.num(c, "y");
    // A missing coordinate is NaN in a graph, which the renderer does not
    // draw, and the blank in text (VALUES-1.2, ADR 0046).
    if (!inGraph) return { coordsLatex: pointLatex(r, c) };
    // Whether a drag may move it (ADR 0070), a 0/1 cell: sent when it may
    // not (0), the renderer's default being that it may. A list's row has
    // none of its own (the missing value): it may.
    const fixedInPlace =
        r.table.cell(c, "draggable") !== undefined &&
        r.num(c, "draggable") === 0;
    // Its label, and the style each is drawn in, as the core resolves it
    // (ADR 0084): the point's, and its label's text color, the label's
    // own style's (a label takes its point's unless it writes its own).
    const text = label(r.table, c);
    const labels = labelChildren(r.table, c);
    const styleOf = (k: number) =>
        JSON.parse(r.table.core.selected_style(k) || "{}") as Record<
            string,
            unknown
        >;
    const labelStyle = text
        ? styleOf(labels.length ? labels[labels.length - 1] : c)
        : null;
    return {
        x: mathObject(x),
        y: mathObject(y),
        // A presentation attribute, sent when written (here or on what it
        // references).
        ...(r.table.attrThrough(c, "labelPosition") !== null
            ? { labelPosition: pointLabelPosition(r, c) }
            : {}),
        ...(fixedInPlace ? { draggable: false } : {}),
        // Held still by `fixed` or `fixLocation` too (INHERITANCE-1.1,
        // 1.2), which the core decides.
        ...(r.table.core.movable(c) ? {} : { movable: false }),
        selectedStyle: styleOf(c),
        // A presentation attribute: its label drawn in its marker's color.
        ...(flag(r.table, c, "applyStyleToLabel")
            ? { applyStyleToLabel: true }
            : {}),
        ...(labelStyle
            ? {
                  labelForGraph: text,
                  labelHasLatex: labelHasLatex(text),
                  labelTextStyle: {
                      textColor: labelStyle.textColor,
                      textColorDarkMode: labelStyle.textColorDarkMode,
                  },
              }
            : {}),
    };
}

/** A polygon's, a polyline's, a triangle's, a rectangle's and a regular
 * polygon's props, drawn only in a graph: its vertices (its list's, or
 * the points of the repeat it is over, ADR 0075), and what a drag may
 * move (ADR 0070), which the bridge's actions check. The points of a
 * repeat it is over are its children, which it draws itself. */
const POLYGON: Contract = {
    props: (r, c, inGraph) =>
        inGraph
            ? {
                  numericalVertices: vertexCells(r.table, c).map(([x, y]) => [
                      r.cell(x),
                      r.cell(y),
                  ]),
                  draggable: r.bool(c, "draggable"),
                  verticesDraggable: r.bool(c, "verticesDraggable"),
                  // A presentation attribute, as written, sent when set.
                  ...(flagOr(r.table, c, "filled", false)
                      ? { filled: true }
                      : {}),
              }
            : {},
    noChildren: true,
};

/** A line's props: two points it passes through. */
function lineProps(r: Reads, c: number) {
    return {
        numericalPoints: [
            [r.num(c, "x1"), r.num(c, "y1")],
            [r.num(c, "x2"), r.num(c, "y2")],
        ],
    };
}

/** A line's equation, as the current core writes it from the line's two
 * points: `0 = a x + b y + c`, with `a = y1 - y2`, `b = x2 - x1` and
 * `c = x1 y2 - y1 x2`, a term of coefficient 0 left out and one of 1 or -1
 * written without it. The variables are `variables`' two names, else `x`
 * and `y`. */
export function lineEquationLatex(
    [x1, y1]: [number, number],
    [x2, y2]: [number, number],
    variables: string | null,
): string {
    const names = (variables ?? "").split(/[^A-Za-z0-9]+/).filter(Boolean);
    const [vx, vy] = names.length === 2 ? names : ["x", "y"];
    if (![x1, y1, x2, y2].every(Number.isFinite) || (x1 === x2 && y1 === y2)) {
        return BLANK;
    }
    const terms: [number, string][] = [
        [y1 - y2, vx],
        [x2 - x1, vy],
        [x1 * y2 - y1 * x2, ""],
    ];
    let rhs = "";
    for (const [k, v] of terms) {
        if (k === 0) continue;
        const sign = k < 0 ? "-" : rhs ? "+" : "";
        const size = Math.abs(k);
        const coefficient = v && size === 1 ? "" : mathNumber(size);
        const term = v
            ? coefficient
                ? `${coefficient} ${v}`
                : v
            : coefficient;
        rhs += rhs ? ` ${sign} ${term}` : `${sign}${term}`;
    }
    return `0 = ${rhs || "0"}`;
}

/** A line, a best-fit line or an equilibrium line: in a graph its two
 * points, with `extra`; in text its equation, from the two points. */
function lineContract(
    extra: (r: Reads, c: number) => Record<string, unknown> = () => ({}),
): Contract {
    return {
        name: () => "line",
        props: (r, c, inGraph) => {
            if (inGraph) return { ...lineProps(r, c), ...extra(r, c) };
            const [p1, p2] = lineProps(r, c).numericalPoints as [
                [number, number],
                [number, number],
            ];
            return {
                latex: lineEquationLatex(
                    p1,
                    p2,
                    r.table.attrThrough(c, "variables"),
                ),
                renderMode: "inline",
            };
        },
    };
}

/** Where a value is drawn in a graph: its anchor, as a point, where it
 * sits against it (`positionFromAnchor`, the current core's values), and
 * whether a drag moves it. Only a type with an anchor has these, and only
 * in a graph reads them (the core gives no anchor elsewhere). */
export function anchorProps(r: Reads, c: number): Record<string, unknown> {
    if (r.table.cell(c, "anchorX") === undefined) return {};
    const position = r.table.attrThrough(c, "positionFromAnchor");
    return {
        numericalAnchor: [r.num(c, "anchorX"), r.num(c, "anchorY")],
        positionFromAnchor: position?.trim().toLowerCase() || "center",
        draggable: flagOr(r.table, c, "draggable", true),
    };
}

/** A point drawn with a 0/1 flag (an equilibrium point's `stable`, an
 * endpoint's `open`) as `open`, the current core's renderer prop, drawn
 * hollow, and whether a click switches it. */
function flaggedPoint(open: (r: Reads, c: number) => boolean): Contract {
    return {
        name: () => "point",
        props: (r, c, inGraph) =>
            inGraph
                ? {
                      ...pointProps(r, c, inGraph),
                      open: open(r, c),
                      switchable: flagOr(r.table, c, "switchable", false),
                  }
                : pointProps(r, c, inGraph),
    };
}

// chemistry group
/** A chemistry component drawn as math: the LaTeX its `latex` prop holds,
 * which the core makes (`\text{Fe}^{2+}`). */
const CHEMISTRY_MATH: Contract = {
    name: () => "math",
    props: (r, c) => ({ latex: r.text(c, "latex"), renderMode: "inline" }),
    noChildren: true,
};

/** An orbital diagram's rows, from the JSON the core holds them as; one
 * empty row for none. */
function diagramRows(json: string): unknown {
    try {
        return JSON.parse(json);
    } catch {
        return [{ orbitalText: "", boxes: [] }];
    }
}

// inputs viewer group
/** The number a math tree (as `expr_ast` writes it) stands for: a number,
 * ±∞ (`{"$": "Inf"}`), a negation or a quotient of numbers; NaN for
 * anything else. */
function astNumber(tree: unknown): number {
    if (typeof tree === "number") return tree;
    if (tree !== null && typeof tree === "object" && "$" in tree) {
        const special = (tree as { $: unknown }).$;
        return special === "Inf"
            ? Infinity
            : special === "-Inf"
              ? -Infinity
              : NaN;
    }
    if (typeof tree === "string") {
        const t = tree.trim().toLowerCase();
        if (t === "∞" || t === "infinity") return Infinity;
        return t === "" ? NaN : Number(t);
    }
    if (Array.isArray(tree)) {
        const [op, ...args] = tree;
        if (op === "-" && args.length === 1) return -astNumber(args[0]);
        if (op === "/" && args.length === 2) {
            return astNumber(args[0]) / astNumber(args[1]);
        }
    }
    return NaN;
}

/** The entries of the list a math cell holds (one entry alone, as the
 * core writes a one-entry list), as math trees; none for a blank or a NaN
 * handle. */
function mathEntries(r: Reads, c: number, name: string): unknown[] {
    const cell = r.table.cell(c, name);
    if (cell === undefined || Number.isNaN(r.cell(cell))) return [];
    const json = r.table.core.expr_ast(cell);
    if (!json) return [];
    let tree: unknown;
    try {
        tree = JSON.parse(json);
    } catch {
        return [];
    }
    if (Array.isArray(tree) && tree[0] === "list") return tree.slice(1);
    if (tree === BLANK || tree === "") return [];
    return [tree];
}

/** A number line's points and the intervals between them, as the current
 * core's `pointsDisplayed` and `intervalsDisplayed` (the cells core's
 * `Line::shown`, which its actions index): the subset's points, each in
 * it or not, with the additional points that end nothing, ascending, and
 * the interval left of each and right of the last, each in the subset or
 * not. */
function numberLine(r: Reads, c: number) {
    const values = mathEntries(r, c, "points").map(astNumber);
    const closed = mathEntries(r, c, "pointsClosed");
    const subsetPoints = values
        .map((value, i) => ({ value, inSubset: closed[i] === true }))
        .filter((p) => Number.isFinite(p.value));
    const intervals = mathEntries(r, c, "intervals").flatMap((iv) => {
        if (!Array.isArray(iv) || iv[0] !== "interval") return [];
        const ends = iv[1];
        if (!Array.isArray(ends) || ends.length < 3) return [];
        return [[astNumber(ends[1]), astNumber(ends[2])] as [number, number]];
    });
    const additional = mathEntries(r, c, "additionalPoints")
        .map(astNumber)
        .filter((x) => Number.isFinite(x))
        .sort((a, b) => a - b);

    const pointsDisplayed: { value: number; inSubset: boolean }[] = [];
    const intervalsDisplayed: {
        left: number;
        right: number;
        inSubset: boolean;
    }[] = [];
    let intervalInd = 0;
    let addInd = 0;
    const nextAdd = (i: number) =>
        i < additional.length ? additional[i] : Infinity;
    let lastEnd = -Infinity;
    for (const { value, inSubset: inPoint } of [
        ...subsetPoints,
        { value: Infinity, inSubset: false },
    ]) {
        const inSubset =
            intervalInd < intervals.length && intervals[intervalInd][0] < value;
        while (nextAdd(addInd) < value) {
            const a = nextAdd(addInd);
            if (a !== lastEnd) {
                pointsDisplayed.push({ value: a, inSubset });
                intervalsDisplayed.push({ left: lastEnd, right: a, inSubset });
                lastEnd = a;
            }
            addInd++;
        }
        pointsDisplayed.push({ value, inSubset: inPoint });
        intervalsDisplayed.push({ left: lastEnd, right: value, inSubset });
        lastEnd = value;
        if (inSubset) intervalInd++;
    }
    pointsDisplayed.pop();
    // The line as the core holds it, for a viewer's edits
    // (`numberLineEdit` in `@doenet/doenetml-core`).
    const line = {
        points: subsetPoints,
        intervals,
        additionalPoints: additional,
        dx: r.num(c, "dx"),
        xMin: r.num(c, "xMin"),
        xMax: r.num(c, "xMax"),
    };
    return { pointsDisplayed, intervalsDisplayed, line };
}

/** A size attribute as CSS, as the current core's `sizeToCSS` writes one:
 * a bare number in pixels; null when absent. */
function sizeAttr(table: CellsTable, c: number, name: string): string | null {
    const text = table.attr(c, name)?.trim();
    if (!text) return null;
    return /^\d+(\.\d+)?$/.test(text) ? `${text}px` : text;
}
// graph-regions viewer group
/** The outline of the region between a function's samples `lower` (or
 * the axis, `upper` absent being 0) and `upper` over `[b1, b2]`, as the
 * current core's renderer draws it: forward along the first function,
 * back along the second, closed; each sample `SAMPLES` evenly from the
 * lesser end to the greater (the core's `samples1`, `samples2`). A
 * sample with no value (outside a function's domain) is left out.
 * `flipped` draws `x = f(y)`. Empty when it has no functions or its
 * interval is no interval. */
function regionOutline(
    r: Reads,
    c: number,
    have: boolean,
    twoFunctions: boolean,
    flipped: boolean,
): [number, number][] {
    const b1 = r.num(c, "boundaryValue1");
    const b2 = r.num(c, "boundaryValue2");
    if (!have || !Number.isFinite(b1) || !Number.isFinite(b2)) return [];
    const n = r.table.core.n_samples();
    const lo = Math.min(b1, b2);
    const step = (Math.max(b1, b2) - lo) / (n - 1);
    const along = (i: number) =>
        i === n - 1 ? Math.max(b1, b2) : lo + step * i;
    const first = r.run(c, "samples1", n);
    const second = twoFunctions
        ? r.run(c, "samples2", n)
        : new Array<number>(n).fill(0);
    const side = (values: number[]) =>
        values.flatMap((v, i): [number, number][] =>
            Number.isFinite(v) ? [[along(i), v]] : [],
        );
    const outline = [...side(first), ...side(second).reverse()];
    if (outline.length === 0) return [];
    outline.push(outline[0]);
    return flipped ? outline.map(([a, b]) => [b, a]) : outline;
}

/** A cobweb's vertex cells, `[xCell, yCell]` each, every one it holds
 * (its list's capacity; ADR 0041 decision 2). */
export function cobwebVertexCells(
    table: CellsTable,
    c: number,
): [number, number][] {
    const cells = Array.from(table.core.prop_cells(c, "vertices"));
    const out: [number, number][] = [];
    for (let i = 0; i + 1 < cells.length; i += 2) {
        out.push([cells[i], cells[i + 1]]);
    }
    return out;
}

/** The name a cobweb's vertex `i` is labeled with, after the current
 * core's renderer: `(x_0, 0)` the initial point, then alternately on the
 * graph `(x_k, x_{k+1})` and on the diagonal `(x_k, x_k)`. */
export function cobwebVertexLabel(i: number, variable: string): string {
    if (i === 0) return `(${variable}_0,0)`;
    if (i % 2 === 1) {
        return `(${variable}_{${(i - 1) / 2}}, ${variable}_{${(i + 1) / 2}})`;
    }
    return `(${variable}_{${i / 2}}, ${variable}_{${i / 2}})`;
}
/** Whether a `<substitute>` is a text one (`type="text"`): its value
 * holds text. */
function substitutesText(table: CellsTable, c: number): boolean {
    const cell = table.cell(c, "value");
    return cell !== undefined && table.core.cell_holds(cell) === "text";
}

export const CONTRACTS: Record<string, Contract> = {
    document: {},
    p: {},
    title: {},
    // An element inside a text is a component of it, read by its value
    // alone (ADR 0053): the text draws no children.
    text: {
        props: (r, c) => ({ value: r.text(c, "value") }),
        noChildren: true,
    },
    number: {
        props: (r, c) => ({ text: r.numberText(c) }),
    },
    boolean: {
        props: (r, c) => ({ value: r.boolValue(c, "value") }),
    },
    math: {
        props: (r, c) => ({
            latex: r.mathLatex(c),
            renderMode: "inline",
        }),
    },
    // `<m>` and `<md>` are drawn from the `latex` prop alone: text as
    // written, and a component referred to as its value.
    m: {
        props: (r, c) => ({ latex: childrenLatex(r, c), renderMode: "inline" }),
        noChildren: true,
    },
    md: {
        props: (r, c) => {
            const rows = childrenOfType(r.table, c, "mrow");
            return {
                latex: mdLatex(r, c),
                renderMode: rows.length > 1 ? "align" : "display",
            };
        },
        noChildren: true,
    },
    // A numbered equation (ADR 0044, amended): `<men>` is drawn numbered
    // by its tag; `<mdn>` as an `<md>`, its rows tagged.
    men: {
        props: (r, c) => ({
            latex: childrenLatex(r, c),
            renderMode: "numbered",
            equationTag: r.text(c, "equationTag"),
        }),
        noChildren: true,
    },
    mdn: {
        props: (r, c) => ({ latex: mdLatex(r, c), renderMode: "align" }),
        noChildren: true,
    },
    clampNumber: MATH_VALUE,
    evaluate: MATH_VALUE,
    function: CURVE,
    derivative: CURVE,
    tuple: {
        props: (r, c) => {
            const n = r.num(c, "n");
            const entries = Array.from(
                {
                    length: Number.isInteger(n)
                        ? Math.max(0, Math.min(n, 8))
                        : 0,
                },
                (_, i) =>
                    r.missing(c, `x${i + 1}`)
                        ? BLANK
                        : mathNumber(r.num(c, `x${i + 1}`)),
            );
            return {
                latex: `\\left( ${entries.join(", ")} \\right)`,
                renderMode: "inline",
            };
        },
    },
    point: { props: pointProps },
    graph: {
        graph: true,
        props: (r, c) => ({
            xMin: r.num(c, "xmin"),
            xMax: r.num(c, "xmax"),
            yMin: r.num(c, "ymin"),
            yMax: r.num(c, "ymax"),
            ...graphDisplay(r, c),
        }),
    },
    line: lineContract(),
    lineSegment: inGraphOnly({
        props: (r, c) => ({
            numericalEndpoints: [
                [r.num(c, "x1"), r.num(c, "y1")],
                [r.num(c, "x2"), r.num(c, "y2")],
            ],
            draggable: r.bool(c, "draggable"),
            endpointsDraggable: r.bool(c, "endpointsDraggable"),
        }),
    }),
    circle: inGraphOnly({
        props: (r, c) => ({
            numericalCenter: [r.num(c, "cx"), r.num(c, "cy")],
            numericalRadius: r.num(c, "radius"),
            // A presentation attribute, as written, sent when set.
            ...(flagOr(r.table, c, "filled", false) ? { filled: true } : {}),
        }),
    }),
    polygon: POLYGON,
    // A polygon that is not closed (ADR 0075).
    polyline: POLYGON,
    // Its labels, in order, beside the graph's curves in order. Their
    // colors are the renderer's: Doenet's styles are not ported.
    legend: {
        props: (r, c) => ({
            legendElements: labelChildren(r.table, c).map((l) => ({
                swatchType: "line",
                label: {
                    value: r.table.core.component_text(l),
                    hasLatex: false,
                },
            })),
        }),
        noChildren: true,
    },
    answer: {
        props: (r, c) => ({
            creditAchieved: r.num(c, "credit"),
            numSubmissions: r.num(c, "numSubmissions"),
            // Section-wide check work (ADR 0097).
            justSubmitted: r.bool(c, "justSubmitted"),
            numAttemptsLeft: r.num(c, "numAttemptsLeft"),
            disabled: r.bool(c, "disabled"),
            delegateCheckWork: r.bool(c, "delegateCheckWork"),
            // Its button then sits with its one input, compact unless
            // the input takes a block of its own.
            delegateCheckWorkToInput: r.bool(c, "delegateCheckWorkToInput"),
            // Its button's labels and size, as written.
            submitLabel: r.table.attr(c, "submitLabel") ?? "Check Work",
            submitLabelNoCorrectness:
                r.table.attr(c, "submitLabelNoCorrectness") ??
                "Submit Response",
            forceFullCheckWorkButton: flag(
                r.table,
                c,
                "forceFullCheckWorkButton",
            ),
            forceSmallCheckWorkButton: flag(
                r.table,
                c,
                "forceSmallCheckWorkButton",
            ),
        }),
    },
    slider: {
        props: (r, c) => ({
            from: r.num(c, "from"),
            to: r.num(c, "to"),
            step: r.num(c, "step"),
            value: r.num(c, "value"),
            ...inputPresentation(r, c),
        }),
    },
    numberInput: {
        props: (r, c) => ({
            value: r.num(c, "value"),
            ...inputPresentation(r, c),
        }),
    },
    // What the student typed comes back as the expression the core parsed
    // it to, as text and LaTeX (or the number, for a mathInput bound to
    // one). While LaTeX is being typed (#3359) and the input still holds
    // what it was typed over, that is the expression typed, and the
    // field's own LaTeX (`rawRendererValue`) is what was typed, so
    // MathQuill is not rewritten under the cursor; else its expression's.
    mathInput: {
        props: (r, c) => {
            const expr = r.table.cell(c, "expr");
            const handle = expr === undefined ? NaN : r.cell(expr);
            const value = r.num(c, "value");
            const number = Number.isNaN(value) ? "" : String(value);
            const typed = r.table._typedLatex.get(c);
            const typing = typed !== undefined && Object.is(handle, typed.base);
            const core = r.table.core;
            // As text, and as LaTeX for an editor that draws math (#3391).
            const [text, latex] =
                typing && !Number.isNaN(typed!.handle)
                    ? [
                          core.handle_text(typed!.handle),
                          core.handle_latex(typed!.handle),
                      ]
                    : !Number.isNaN(handle)
                      ? [core.expr_text(expr!), core.expr_latex(expr!)]
                      : [number, number];
            return {
                text,
                latex,
                immediateValueLatex: latex,
                rawRendererValue: typing ? typed!.latex : latex,
                ...inputPresentation(r, c),
            };
        },
    },
    textInput: {
        props: (r, c) => ({
            immediateValue: r.text(c, "immediateValue"),
            ...inputPresentation(r, c),
            expanded: flag(r.table, c, "expanded"),
            validationState: "unvalidated",
        }),
    },
    booleanInput: {
        props: (r, c) => ({
            immediateValue: r.bool(c, "value"),
            asToggleButton: flag(r.table, c, "asToggleButton"),
            ...inputPresentation(r, c),
        }),
    },
    choiceInput: {
        props: (r, c) => {
            const choices = r.table
                .children(c)
                .flatMap((child) =>
                    "component" in child &&
                    r.table.componentType(child.component) === "choice"
                        ? [child.component]
                        : [],
                );
            const n = choices.length;
            return {
                ...inputPresentation(r, c),
                selectedIndices: selectedPlaces(r, c, n),
                selectMultiple: r.num(c, "selectMultiple") === 1,
                inline: flag(r.table, c, "inline"),
                // An inline one is a dropdown: its choices' text names
                // them (a screen reader's announcements, typing to find
                // one), and its placeholder shows while none is chosen.
                // The core's text of each, until it marks a choice's
                // `text` rendered for the bridge to read, in the order
                // shown, as its choices are sent (#3307).
                choiceTexts: (
                    shownItems(r.table, c, (cell) => r.cell(cell)) ?? choices
                ).map((k) => r.table.core.component_text(k).trim()),
                placeHolder: r.table.attr(c, "placeHolder") ?? "",
                // Its choices are sent as shown (`shownItems`, #3307), so
                // the order drawn is theirs; `selectedIndices` are places
                // as shown.
                choiceOrder: Array.from({ length: n }, (_, i) => i + 1),
                choicesDisabled: new Array(n).fill(false),
                choicesHidden: new Array(n).fill(false),
            };
        },
        // Only its choices: the renderer finds them by position.
        excludeChild: (table, _c, child) =>
            table.componentType(child) !== "choice",
    },
    choice: { props: () => ({}) },
    // A button; its `<updateValue>`s are what it does, not what it shows.
    triggerSet: {
        props: (r, c) => ({
            clickAction: "triggerActions",
            label: label(r.table, c),
            labelHasLatex: false,
            disabled: false,
        }),
        noChildren: true,
    },
    section: {
        name: () => "division",
        props: (r, c) => {
            const title = titleChild(r.table, c);
            const number = sectionNumber(r, c);
            const [tag, word] = SECTION_KINDS[r.num(c, "label")] ?? [
                "section",
                "Section",
            ];
            return {
                title: title === null ? null : r.idOf(title),
                titlePrefix: "",
                codeNumber: number,
                divisionDepth: sectionDepth(r.table, c),
                divisionType: tag,
                xrefLabel: {
                    label: r.word(tag, word),
                    global_ident: number,
                    local_ident: number,
                    preferred_form: "Global",
                },
                ...openState(r, c),
                boxed: sectionBoxed(r.table, c, tag),
            };
        },
        excludeChild: (table, _c, child) =>
            table.componentType(child) === "title",
    },
    // An aside: a collapsed division, numbered among the divisions around
    // it as a section is.
    aside: {
        props: (r, c) => {
            const title = titleChild(r.table, c);
            const number = sectionNumber(r, c);
            return {
                title: title === null ? null : r.idOf(title),
                titlePrefix: "",
                codeNumber: number,
                divisionDepth: sectionDepth(r.table, c),
                divisionType: "aside",
                xrefLabel: {
                    label: r.word("aside", "Aside"),
                    global_ident: number,
                    local_ident: number,
                    preferred_form: "Global",
                },
                ...openState(r, c),
                boxed: true,
            };
        },
        excludeChild: (table, _c, child) =>
            table.componentType(child) === "title",
    },
    hint: {
        // Whether it is open, and its title (the last `<title>` child, drawn
        // in its heading), as a section's.
        props: (r, c) => {
            const title = titleChild(r.table, c);
            return {
                open: r.num(c, "open") === 1,
                title: title === null ? null : r.idOf(title),
            };
        },
        // Of several titles, the last one written is drawn (REFERENCES-1.7),
        // as the current core draws a hint.
        excludeChild: (table, c, child) =>
            table.componentType(child) === "title" &&
            titleChild(table, c) !== child,
    },
    // A web address it links to, or the element it names (`to="$sec"`),
    // which the core resolves where the ref is written (#2947).
    ref: {
        props: (r, c) => {
            const to = r.table.attr(c, "to");
            const url = to && /^https?:/.test(to) ? to : null;
            return { url, targetId: refTarget(r, c) };
        },
    },
    // Its panels' widths, margins, gap and alignments, in percent of the
    // row, resolved from the attributes as written, its own or its
    // `<sbsGroup>`'s (ADR 0089).
    sideBySide: {
        props: (r, c) => {
            const { widths, margins, gapWidth, valigns } = sideBySideLayout(
                r.table,
                c,
            );
            return { widths, margins, gapWidth, valigns };
        },
    },
    stack: {},
    // Its size, top border and columns; what its cells inherit of its
    // alignment and borders reaches them (ADR 0089).
    tabular: {
        props: (r, c) => {
            const { width, height, topBorder, numColumns, columnSpecs } =
                tabularLayout(r.table, c);
            return { width, height, topBorder, numColumns, columnSpecs };
        },
    },
    // A spreadsheet shows as a table.
    spreadsheet: { name: () => "tabular" },
    row: {
        props: (r, c) => {
            const { startBorder, valign } = rowLayout(r.table, c);
            // The renderer's names: `vAlign`, and `center` for the middle.
            return {
                startBorder,
                vAlign: valign === "middle" ? "center" : valign,
            };
        },
    },
    cell: {
        props: (r, c) => {
            const { bottomBorder, endBorder, colSpan, halign, inHeader } =
                cellLayout(r.table, c);
            return {
                bottomBorder,
                endBorder,
                colspan: colSpan,
                hAlign: halign,
                header: inHeader,
            };
        },
    },
    ul: {
        props: (r, c) => ({ listDepth: listDepth(r.table, c, "Ul") }),
    },
    ol: {
        props: (r, c) => ({ listDepth: listDepth(r.table, c, "Ol") }),
    },
    li: {
        props: (r, c) => {
            const parent = r.table.parent(c);
            if (parent === null || r.table.componentType(parent) !== "ol") {
                return { label: "•" };
            }
            const items = r.table
                .children(parent)
                .filter(
                    (child) =>
                        "component" in child &&
                        r.table.componentType(child.component) === "li",
                );
            const position = items.findIndex(
                (child) => "component" in child && child.component === c,
            );
            return { label: `${position + 1}.` };
        },
    },
    // Text markup, characters and plain blocks: no props, each drawn by its
    // own tag, except where the other cores draw it as another's.
    em: {},
    alert: {},
    term: { name: () => "alert" },
    q: {},
    sq: {},
    c: {},
    attr: {},
    span: {},
    tag: {},
    tagc: {},
    // The prototype has no self-closing tag of its own: it draws a `<tage>`
    // as the current core sends it, a `<tag>` with `selfClosed`.
    tage: { name: () => "tag", props: () => ({ selfClosed: true }) },
    ndash: { noChildren: true },
    mdash: { noChildren: true },
    nbsp: { noChildren: true },
    ellipsis: { noChildren: true },
    lq: { noChildren: true },
    rq: { noChildren: true },
    lsq: { noChildren: true },
    rsq: { noChildren: true },
    br: { noChildren: true },
    hr: { noChildren: true },
    div: {},
    // A page (ADR 0058): on screen a block around its children, which says it is a page for
    // a printout's layout (PreTeXt export lays pages out as a worksheet's).
    page: { name: () => "div", props: () => ({ page: true }) },
    pre: {},
    blockQuote: {},
    // Document-structure blocks beside the numbered divisions.
    // A proof: an unnumbered division, collapsed until opened.
    proof: {
        props: (r, c) => {
            const title = titleChild(r.table, c);
            return {
                title: title === null ? null : r.idOf(title),
                titlePrefix: "",
                codeNumber: "",
                divisionDepth: sectionDepth(r.table, c),
                divisionType: "proof",
                xrefLabel: {
                    label: title === null ? r.word("proof", "Proof") : "",
                    global_ident: "",
                    local_ident: "",
                    preferred_form: "Global",
                },
                ...openState(r, c),
                boxed: flag(r.table, c, "boxed"),
            };
        },
        excludeChild: (table, _c, child) =>
            table.componentType(child) === "title",
    },
    // Revealed by the reader (`revealSolution`), and closed again.
    solution: {
        props: (r, c) => ({
            open: r.bool(c, "open"),
            canBeClosed: true,
            sectionName: r.word("solution", "Solution"),
            hide: false,
        }),
    },
    introduction: {},
    conclusion: {},
    statement: {},
    // A figure's caption is drawn from `captionChild`, not as a child. Its
    // number runs through the document apart from the sections, shared with
    // the tables (ADR 0044): "Figure 2", or "Figure" with `number="false"`.
    figure: {
        props: (r, c) => {
            const caption = childrenOfType(r.table, c, "caption")[0];
            const name = counterName("Figure", r.counter(c));
            return {
                caption: "",
                captionChild: caption === undefined ? null : r.idOf(caption),
                figureName: name,
                figureNamePrefix: caption === undefined ? name : `${name}: `,
                suppressFigureNameInCaption: flag(
                    r.table,
                    c,
                    "suppressFigureNameInCaption",
                ),
            };
        },
        excludeChild: (table, _c, child) =>
            table.componentType(child) === "caption",
    },
    caption: {},
    // Its text is the marker's tooltip, and the marker its number among
    // the document's footnotes (ADR 0044).
    footnote: {
        props: (r, c) => ({
            footnoteTag: String(r.counter(c) ?? ""),
            text: r.table.core.component_text(c),
        }),
        noChildren: true,
    },
    // The operators (`components/operators` in the core): a number drawn
    // as math notation, a boolean as `true` or `false`.
    abs: OPERATOR_VALUE,
    sign: OPERATOR_VALUE,
    floor: OPERATOR_VALUE,
    ceil: OPERATOR_VALUE,
    round: OPERATOR_VALUE,
    setSmallToZero: OPERATOR_VALUE,
    wrapNumberPeriodic: OPERATOR_VALUE,
    sum: OPERATOR_VALUE,
    product: OPERATOR_VALUE,
    mean: OPERATOR_VALUE,
    median: OPERATOR_VALUE,
    variance: OPERATOR_VALUE,
    standardDeviation: OPERATOR_VALUE,
    count: OPERATOR_VALUE,
    min: OPERATOR_VALUE,
    max: OPERATOR_VALUE,
    mod: OPERATOR_VALUE,
    gcd: OPERATOR_VALUE,
    lcm: OPERATOR_VALUE,
    // A part of a math, and its top operator as text (ADR 0104).
    extractMath: OPERATOR_VALUE,
    extractMathOperator: {
        props: (r, c) => ({ text: r.text(c, "value") }),
        noChildren: true,
    },
    and: BOOLEAN_OPERATOR,
    or: BOOLEAN_OPERATOR,
    xor: BOOLEAN_OPERATOR,
    iff: BOOLEAN_OPERATOR,
    implies: BOOLEAN_OPERATOR,
    not: BOOLEAN_OPERATOR,
    isBlank: BOOLEAN_OPERATOR,
    isInteger: BOOLEAN_OPERATOR,
    isNumber: BOOLEAN_OPERATOR,
    isBetween: BOOLEAN_OPERATOR,
    // math-operators group: a math with a match replaced, a set's
    // distinct entries, and two tests; a text substitute is a text.
    // `<substitute type="text">` is a type of its own whose tag is
    // `substitute` too, so the two are told apart by what the value holds.
    substitute: {
        name: (table, c) => (substitutesText(table, c) ? "text" : "substitute"),
        props: (r, c, inGraph) =>
            substitutesText(r.table, c)
                ? { value: r.text(c, "value") }
                : OPERATOR_VALUE.props!(r, c, inGraph),
        noChildren: true,
    },
    convertSetToList: OPERATOR_VALUE,
    hasSameFactoring: BOOLEAN_OPERATOR,
    matchesPattern: BOOLEAN_OPERATOR,
    // Geometry: rays, vectors, rectangles, regular polygons and angles. A
    // ray and the polygons are drawn only in a graph, and send nothing
    // elsewhere.
    ray: {
        props: (r, c, inGraph) =>
            inGraph
                ? {
                      numericalEndpoint: [
                          r.num(c, "endpointX"),
                          r.num(c, "endpointY"),
                      ],
                      numericalThroughpoint: [
                          r.num(c, "throughX"),
                          r.num(c, "throughY"),
                      ],
                  }
                : {},
    },
    // In a graph an arrow, outside one its displacement, as math.
    vector: {
        props: (r, c, inGraph) => {
            if (!inGraph) {
                const [x, y] = [r.num(c, "x"), r.num(c, "y")];
                return {
                    latex: `\\left( ${mathNumber(x)}, ${mathNumber(y)} \\right)`,
                    renderMode: "inline",
                };
            }
            // What a drag may move (ADR 0070), 0/1 cells.
            return {
                numericalEndpoints: [
                    [r.num(c, "tailX"), r.num(c, "tailY")],
                    [r.num(c, "headX"), r.num(c, "headY")],
                ],
                draggable: r.bool(c, "draggable"),
                headDraggable: r.bool(c, "headDraggable"),
                tailDraggable: r.bool(c, "tailDraggable"),
            };
        },
    },
    rectangle: POLYGON,
    regularPolygon: POLYGON,
    // In a graph an arc at its vertex, from the ray through its first
    // point, turning counterclockwise by its measure. In text its measure,
    // in radians or, with `inDegrees`, in degrees: the expression when the
    // measure is one (ADR 0043), else the number.
    angle: {
        props: (r, c, inGraph) => {
            if (inGraph) {
                // Its arc's radius and whether a right angle shows as a
                // square, as the core holds them (ADR 0107).
                const radius = r.num(c, "radius");
                return {
                    numericalFirstPoint: [r.num(c, "x1"), r.num(c, "y1")],
                    numericalVertex: [r.num(c, "x2"), r.num(c, "y2")],
                    radians: r.num(c, "radians"),
                    radius: Number.isFinite(radius) && radius > 0 ? radius : 1,
                    emphasizeRightAngle: r.bool(c, "emphasizeRightAngle"),
                };
            }
            const decimals = r.table.attrThrough(c, "displayDecimals");
            // Read through a reference, so `$a` shows as its angle does.
            const inDegrees = flagOr(r.table, c, "inDegrees", false);
            const exprProp = inDegrees ? "degreesExpr" : "radiansExpr";
            const expr = r.table.cell(c, exprProp);
            const measure =
                expr !== undefined && !Number.isNaN(r.cell(expr))
                    ? r.exprLatex(c, exprProp)
                    : r.numText(c, inDegrees ? "degrees" : "radians", decimals);
            return { latex: inDegrees ? `${measure}^\\circ` : measure };
        },
        noChildren: true,
    },
    // The formatted values (`components/values/formatted.rs`,
    // `pluralize.rs` in the core), each drawn as its text.
    integer: {
        props: (r, c) => ({
            text: r.numText(
                c,
                "value",
                r.table.attrThrough(c, "displayDecimals"),
            ),
        }),
    },
    intComma: {
        props: (r, c) => ({
            text: groupDigits(r.numText(c, "value", null)),
        }),
    },
    pluralize: {
        props: (r, c) => ({ text: r.text(c, "value") }),
    },
    // The layout containers (`components/containers/layout.rs`).
    // A `<latex>` is drawn as its text, which its children make.
    latex: {
        props: (r, c) => ({ text: latexText(r, c) }),
        noChildren: true,
    },
    // A table: its title after its name, then its content. Its number runs
    // through the document apart from the sections, shared with the figures
    // (ADR 0044): "Table 2", or "Table" with `number="false"`.
    table: {
        props: (r, c) => {
            const title = titleChild(r.table, c);
            const number = r.counter(c);
            const name = counterName("Table", number);
            return {
                title: title === null ? null : r.idOf(title),
                titlePrefix: flag(r.table, c, "suppressTableNameInTitle")
                    ? ""
                    : title === null
                      ? name
                      : `${name}: `,
                codeNumber: number === null ? "" : String(number),
                divisionDepth: sectionDepth(r.table, c),
                divisionType: "table",
                xrefLabel: {
                    label: "Table",
                    global_ident: number === null ? "" : String(number),
                    local_ident: number === null ? "" : String(number),
                    preferred_form: "Global",
                },
            };
        },
        excludeChild: (table, _c, child) =>
            table.componentType(child) === "title",
    },
    // Its side-by-sides one above the other; each takes the group's
    // `widths` when it gives none.
    sbsGroup: { name: () => "stack" },
    // The PreTeXt wrappers, drawn as their children.
    pretext: {},
    article: {},
    book: {},
    // Lists of numbers a component computes or draws (the list and index
    // operators, `<sort>`, `<shuffle>`, `<sequence>` and the samplers):
    // drawn as a number list is, the text of their entries.
    argMin: OPERATOR_VALUE,
    argMax: OPERATOR_VALUE,
    indexOf: OPERATOR_VALUE,
    searchSorted: OPERATOR_VALUE,
    // The function operators, each a function's curve; and a triangle,
    // drawn as a polygon of its three vertices only in a graph.
    clampFunction: CURVE,
    wrapFunctionPeriodic: CURVE,
    triangle: POLYGON,
    // Derived geometry, each drawn by the renderer of the shape it is: a
    // best-fit line as a line; a parabola as a function's curve (an
    // intersection stands as its rows, each a point, ADR 0041). An
    // equilibrium point or line and an endpoint also send their flag as
    // the current core's renderers read it (`open`, `dashed`).
    bestFitLine: lineContract(),
    parabola: CURVE,
    equilibriumPoint: flaggedPoint((r, c) => !r.bool(c, "stable")),
    endpoint: flaggedPoint((r, c) => r.bool(c, "open")),
    equilibriumLine: lineContract((r, c) => ({
        dashed: !r.bool(c, "stable"),
        switchable: flagOr(r.table, c, "switchable", false),
    })),
    // Function machinery (ADR 0049): a piecewise function as a function's
    // curve, its pieces never drawn on their own; a curve as a polyline
    // through its samples, and an equilibrium curve dashed when it is
    // not stable.
    piecewiseFunction: CURVE,
    curve: PLANE_CURVE,
    equilibriumCurve: {
        ...PLANE_CURVE,
        props: (r, c, inGraph) =>
            inGraph
                ? {
                      ...PLANE_CURVE.props!(r, c, inGraph),
                      dashed: !r.bool(c, "stable"),
                      switchable: flagOr(r.table, c, "switchable", false),
                  }
                : {},
    },
    // A fraction input (ADR 0045): its label, and as its children the two
    // math inputs it owns, its numerator's and its denominator's, which
    // the renderer draws one over the other.
    fractionInput: {
        props: (r, c) => inputPresentation(r, c),
        excludeChild: (table, _c, child) =>
            table.componentType(child) !== "_fractionInputComponent",
    },
    // A fraction input's box (ADR 0045): a math input, drawn as one.
    _fractionInputComponent: {
        name: () => "mathInput",
        props: (r, c, inGraph) => CONTRACTS.mathInput.props!(r, c, inGraph),
    },
    // A button calling another component's action (ADR 0040), carried out
    // by the core as the action `trigger`; its `<label>` is its text.
    callAction: {
        props: (r, c) => ({
            clickAction: "callAction",
            label: label(r.table, c),
            labelHasLatex: false,
            disabled: false,
        }),
        noChildren: true,
    },
    // A button setting another component's value, the same way; inside a
    // `<triggerSet>` it is what the set does, not what it shows.
    updateValue: {
        props: (r, c) => ({
            clickAction: "updateValue",
            label: label(r.table, c),
            labelHasLatex: false,
            disabled: false,
        }),
        noChildren: true,
    },
    // A sort's or a shuffle's row holds what its operands do (ADR 0053):
    // a text one is drawn as a text.
    mathValue: {
        name: (table, c) => {
            const cell = table.cell(c, "value");
            return cell !== undefined && table.core.cell_holds(cell) === "text"
                ? "text"
                : "math";
        },
        props: (r, c) => {
            const cell = r.table.cell(c, "value");
            if (
                cell !== undefined &&
                r.table.core.cell_holds(cell) === "text"
            ) {
                return {
                    value: r.missingCell(cell) ? BLANK : r.text(c, "value"),
                };
            }
            return {
                latex: cell === undefined ? BLANK : heldLatex(r, cell),
                renderMode: "inline",
            };
        },
    },
    // Values with entries inside a math (ADR 0041, decision 8): an
    // interval is a math, drawn as one.
    interval: {
        name: () => "math",
        props: (r, c) => ({ latex: r.mathLatex(c), renderMode: "inline" }),
    },
    // A subset of the reals is a math, drawn as one.
    subsetOfReals: {
        name: () => "math",
        props: (r, c) => ({ latex: r.mathLatex(c), renderMode: "inline" }),
    },
    // A matrix (ADR 0041, decision 8) is a math, drawn as one; its rows
    // and columns (ADR 0055) are what it is made of, never drawn.
    matrix: {
        name: () => "math",
        props: (r, c) => ({ latex: r.mathLatex(c), renderMode: "inline" }),
        noChildren: true,
    },
    // A matrix input (ADR 0045): its label and size, and as its children
    // its rows, each a span of its boxes, math inputs, which the renderer
    // lays out as a grid; its size controls when `showSizeControls`.
    matrixInput: {
        props: (r, c) => ({
            ...inputPresentation(r, c),
            numRows: r.num(c, "numRows"),
            numColumns: r.num(c, "numColumns"),
            showSizeControls: flag(r.table, c, "showSizeControls"),
        }),
        excludeChild: (table, _c, child) =>
            table.componentType(child) !== "_matrixInputRow",
    },
    _matrixInputRow: { name: () => "span" },
    // A matrix input's box: a math input, drawn as one.
    _matrixComponentInput: {
        name: () => "mathInput",
        props: (r, c, inGraph) => CONTRACTS.mathInput.props!(r, c, inGraph),
    },
    // A cascade (ADR 0062): on screen a block around the steps it shows,
    // its `<title>` not drawn; a message a block, when shown.
    cascade: {
        name: () => "div",
        excludeChild: (table, _c, child) =>
            table.componentType(child) === "title",
    },
    cascadeMessage: { name: () => "div" },
    // Summary statistics (ADR 0067): the statistics `statisticsShown`
    // masks in, in the core's order, each by its name as the current core
    // keys them, as text rounded by its number-display settings (ADR
    // 0071); its operands are never drawn.
    summaryStatistics: {
        props: (r, c) => {
            const shown = r.num(c, "statisticsShown");
            const settings = displaySettings(r.table, c, (cell) =>
                r.cell(cell),
            );
            const summaryStatistics: Record<string, string> = {};
            STATISTICS.forEach((name, k) => {
                if (!Number.isInteger(shown) || !((shown >> k) & 1)) return;
                summaryStatistics[name] = r.missing(c, name)
                    ? BLANK
                    : r.table.core.number_display_text(
                          r.num(c, name),
                          settings,
                      );
            });
            return { summaryStatistics };
        },
        noChildren: true,
    },
    // An image and a video laid out in the flow (ADR 0078): their width
    // in pixels, from the size the core settled, and their settings.
    image: {
        props: (r, c) => ({
            ...mediaLayout(r, c),
            decorative: r.bool(c, "decorative"),
            rotate: r.num(c, "rotate"),
            source: r.text(c, "source"),
            aspectRatio: Number.isNaN(r.num(c, "aspectRatio"))
                ? null
                : r.num(c, "aspectRatio"),
        }),
    },
    video: {
        props: (r, c) => ({
            ...mediaLayout(r, c),
            youtube: r.text(c, "youtube") || null,
            source: r.text(c, "source") || null,
            aspectRatio: 16 / 9,
            state: "initializing",
            time: 0,
        }),
    },
    // markup-text group
    // Deleted and inserted text: no props, each drawn by its own tag.
    delete: {},
    insert: {},
    // A solution named "Answer" (the current core's `GivenAnswer` extends
    // `Solution`), revealed by the reader (`revealSolution`).
    givenAnswer: {
        name: () => "solution",
        props: (r, c) => ({
            open: r.bool(c, "open"),
            canBeClosed: true,
            sectionName: "Answer",
            hide: false,
        }),
    },
    // Its children's DoenetML, drawn as a text (ADR 0119).
    displayDoenetML: {
        name: () => "text",
        props: (r, c) => ({ value: r.text(c, "value") }),
        noChildren: true,
    },
    // Placeholder text: its items are texts, each a paragraph, a sentence
    // or a word (`unit` 2, 1 or 0; ADR 0119).
    lorem: {
        props: (r, c) => ({ paragraphs: r.num(c, "unit") === 2 }),
    },
    // chemistry group
    // An atom, an ion, an ionic compound and an electron configuration are
    // drawn as math, from the LaTeX the core makes of each.
    atom: CHEMISTRY_MATH,
    ion: CHEMISTRY_MATH,
    ionicCompound: CHEMISTRY_MATH,
    electronConfiguration: CHEMISTRY_MATH,
    // A diagram is held as the JSON of its rows, as the current core's
    // value is.
    orbitalDiagram: {
        props: (r, c) => ({ value: diagramRows(r.text(c, "value")) }),
        noChildren: true,
    },
    orbitalDiagramInput: {
        props: (r, c) => ({
            ...inputPresentation(r, c),
            rows: diagramRows(r.text(c, "rows")),
            selectedRowIndex: r.num(c, "selectedRowIndex"),
            selectedBoxIndex: r.num(c, "selectedBoxIndex"),
        }),
    },
    // inputs viewer group
    // A number line (`SubsetOfRealsInput.js`): the points and intervals it
    // shows, which its actions index, worked out from the subset's parts
    // as the core's actions work them out; its bounds; and whether its
    // controls show (`fixed` or `disabled` as written: the core keeps no
    // flag for either).
    subsetOfRealsInput: {
        props: (r, c) => ({
            ...inputPresentation(r, c),
            ...numberLine(r, c),
            xMin: r.num(c, "xMin"),
            xMax: r.num(c, "xMax"),
            fixed: flag(r.table, c, "fixed") || flag(r.table, c, "disabled"),
        }),
        noChildren: true,
    },
    // A code editor (ADR 0118): the edit in progress, the committed value,
    // and its layout as written. The core runs no DoenetML it holds, so
    // the renderer shows no results of it.
    codeEditor: {
        props: (r, c) => ({
            immediateValue: r.text(c, "immediateValue"),
            value: r.text(c, "value"),
            width: sizeAttr(r.table, c, "width") ?? "100%",
            height: sizeAttr(r.table, c, "height") ?? "400px",
            readOnly: flag(r.table, c, "readOnly"),
            showResults: flag(r.table, c, "showResults"),
            showFormatter: flag(r.table, c, "showFormatter"),
            resultsLocation: r.text(c, "resultsLocation"),
        }),
        noChildren: true,
    },
    // pretzel viewer group
    // A pretzel: its problems' statements, given answers and boxes are not
    // its children but named, place by place, in `places`, which the
    // renderer lays out in a grid of `maxNumColumns` columns; its button
    // submits the responses, as an answer's does.
    pretzel: {
        props: (r, c) => ({
            places: pretzelPlaces(r, c),
            mode: r.text(c, "mode"),
            maxNumColumns: r.num(c, "maxNumColumns"),
            creditAchieved: r.num(c, "credit"),
            numSubmissions: r.num(c, "numSubmissions"),
            justSubmitted: r.bool(c, "justSubmitted"),
            numAttemptsLeft: r.num(c, "numAttemptsLeft"),
            disabled: r.bool(c, "disabled"),
            delegateCheckWork: underCheckWork(r, c),
        }),
        noChildren: true,
    },
    // A pretzel problem's box: the number a student gives the problem, or
    // `x` for a distractor.
    _pretzelResponse: {
        props: (r, c) => ({
            value: r.text(c, "value"),
            disabled: r.bool(c, "disabled"),
        }),
        noChildren: true,
    },
    // parsons viewer group
    // A Parsons problem: its blocks, named by element id in the order the
    // author wrote them (an `<anyOrder>`'s in place), the order the source
    // column shows them in, and the solution column, each row a block's
    // place from 1 or 0 for a row left empty, read off the blocks' own
    // `solutionRow` and `solutionIndent`, as the current core's
    // `allSolutionOrder` and `allSolutionIndents`.
    parsons: {
        props: (r, c) => {
            const blocks = parsonsBlocks(r.table, c);
            const n = blocks.length;
            // The blocks as the source column shows them (`shownItems`,
            // #3307): a block's index from here on is its place there,
            // not where the author wrote it.
            const shown =
                shownItems(r.table, c, (cell) => r.cell(cell)) ?? blocks;
            const place = new Map(shown.map((b, i) => [b, i + 1]));
            const rows = blocks.map((b) => r.num(b, "solutionRow"));
            const numRows = Math.max(
                0,
                ...rows.filter((row) => Number.isInteger(row)),
            );
            const allSolutionOrder: number[] = new Array(numRows).fill(0);
            const allSolutionIndents: number[] = new Array(numRows).fill(0);
            blocks.forEach((b, k) => {
                const row = rows[k];
                if (!Number.isInteger(row) || row < 1) return;
                allSolutionOrder[row - 1] = place.get(blocks[k]) ?? 0;
                const indent = r.num(b, "solutionIndent");
                allSolutionIndents[row - 1] = Number.isFinite(indent)
                    ? indent
                    : 0;
            });
            const maxIndent = r.num(c, "maxIndent");
            return {
                ...inputPresentation(r, c),
                blocks: shown.map((b) => r.idOf(b)),
                initialOrder: Array.from({ length: n }, (_, i) => i + 1),
                allSolutionOrder,
                allSolutionIndents,
                indentationGraded: r.bool(c, "indentationGraded"),
                maxIndent: Number.isFinite(maxIndent) ? maxIndent : 1,
                layout:
                    r.text(c, "layout") === "horizontal"
                        ? "horizontal"
                        : "vertical",
                horizontalAlign: r.text(c, "horizontalAlign") || "left",
                disabled: r.bool(c, "disabled"),
            };
        },
        // Its blocks are named in `blocks`; the renderer draws each in
        // the column it sits in.
        noChildren: true,
    },
    // A block shows what it holds; its problem places it.
    block: {},
    anyOrder: {},
    // structure viewer group
    // A paginator shows its `currentPage`-th child component alone, as the
    // current core's `childIndicesToRender`: the others are left out here,
    // so a page not shown is not sent (its answers still count in the
    // core).
    paginator: {
        props: (r, c) => ({
            currentPage: r.num(c, "currentPage"),
            numPages: r.num(c, "numPages"),
        }),
        excludeChild: (table, c, child, r) => {
            const pages = table
                .children(c)
                .flatMap((k) => ("component" in k ? [k.component] : []));
            return pages.indexOf(child) !== r.num(c, "currentPage") - 1;
        },
    },
    // Its paginator's page and pages, and its labels as written (the
    // renderer's words when absent, as the current core's localized
    // defaults).
    paginatorControls: {
        props: (r, c) => ({
            currentPage: r.num(c, "currentPage"),
            numPages: r.num(c, "numPages"),
            disabled: r.bool(c, "disabled"),
            previousLabel: r.table.attr(c, "previousLabel"),
            nextLabel: r.table.attr(c, "nextLabel"),
            pageLabel: r.table.attr(c, "pageLabel"),
        }),
        noChildren: true,
    },
    // Drawn as nothing: its renderer is the clock that calls
    // `advanceAnimation` every `animationInterval` ms while `animationOn`
    // holds (ADR 0116).
    animateFromSequence: {
        props: (r, c) => ({
            animationOn: r.bool(c, "animationOn"),
            animationInterval: r.num(c, "animationInterval"),
        }),
        noChildren: true,
    },
    // graph-regions viewer group
    // A region is drawn in a graph as its outline, shaded: the bridge
    // walks its functions' samples, which the core takes over its
    // interval.
    regionBetweenCurves: inGraphOnly({
        props: (r, c) => ({
            numericalOutline: regionOutline(
                r,
                c,
                r.bool(c, "haveFunctions"),
                true,
                r.bool(c, "flipFunctions"),
            ),
        }),
        noChildren: true,
    }),
    regionBetweenCurveXAxis: inGraphOnly({
        props: (r, c) => ({
            numericalOutline: regionOutline(
                r,
                c,
                r.bool(c, "haveFunction"),
                false,
                false,
            ),
        }),
        noChildren: true,
    }),
    // Its lattice: the renderer places the pegs over what the graph shows.
    pegboard: inGraphOnly({
        props: (r, c) => ({
            dx: r.num(c, "dx"),
            dy: r.num(c, "dy"),
            xOffset: r.num(c, "xOffset"),
            yOffset: r.num(c, "yOffset"),
        }),
    }),
    // Its shown vertices, whether a drag may move one, its function's
    // curve through its samples (none without a function), and each
    // vertex's label, from its function's variable.
    cobwebPolyline: inGraphOnly({
        props: (r, c) => {
            const n = Math.max(0, r.num(c, "numPoints") || 0);
            const vertices = cobwebVertexCells(r.table, c)
                .slice(0, n)
                .map(([x, y]) => [r.cell(x), r.cell(y)]);
            const variableCell = r.table.cell(c, "variable");
            const variable =
                variableCell !== undefined &&
                !Number.isNaN(r.cell(variableCell))
                    ? r.table.core.expr_text(variableCell)
                    : "x";
            return {
                numericalVertices: vertices,
                draggable: r.bool(c, "draggable"),
                numericalCurve: CURVE.props!(r, c, true).numericalVertices,
                vertexLabels: vertices.map((_, i) =>
                    cobwebVertexLabel(i, variable),
                ),
            };
        },
        noChildren: true,
    }),
    // values viewer group
    // An ODE system is the display math of its `latex`, the system and
    // its initial conditions as aligned rows, as the current viewer draws
    // it (`renderMode` "align"); its right-hand sides and solutions are
    // what it is made of, never drawn.
    odeSystem: {
        name: () => "math",
        props: (r, c) => ({ latex: r.text(c, "latex"), renderMode: "align" }),
        noChildren: true,
    },
    // A chart: the current viewer draws it with PreFigure, which this
    // core cannot drive, so it is a table of its values, its children,
    // named by its type and headed by its `categories` as written. With no
    // type (the core has warned) nothing is drawn, as the current viewer
    // draws nothing.
    chart: {
        props: (r, c) => ({
            chartType: r.missing(c, "type") ? null : r.text(c, "type") || null,
            categories: (r.table.attr(c, "categories") ?? "")
                .split(/\s+/)
                .filter((s) => s !== ""),
            shortDescription: shortDescription(r.table, c),
        }),
    },
};

// pretzel viewer group
/** What a pretzel shows at each place: the statement and the box of the
 * problem shown there (`problemOrder`), and the given answer of the
 * problem whose answer sits beside it (`answerProblems`), each an element
 * id, or null for a problem without one. */
function pretzelPlaces(
    r: Reads,
    c: number,
): {
    statement: number | null;
    answer: number | null;
    response: number | null;
}[] {
    const table = r.table;
    const problems = table
        .children(c)
        .flatMap((child) =>
            "component" in child &&
            table.componentType(child.component) === "_pretzelArranger"
                ? childrenOfType(table, child.component, "pretzelProblem")
                : [],
        );
    // Its named sequences, `problemOrder`, `answerProblems`,
    // `currentResponses` and `submittedResponses`, one cell a problem each.
    const cells = table.listCells(c);
    const n = problems.length;
    if (cells.length !== 4 * n) return [];
    const last = (k: number | undefined, type: string) => {
        if (k === undefined) return null;
        const found = childrenOfType(table, k, type);
        return found.length ? r.idOf(found[found.length - 1]) : null;
    };
    return Array.from({ length: n }, (_, i) => {
        const shown = problems[r.cell(cells[i]) - 1];
        const paired = problems[r.cell(cells[n + i]) - 1];
        return {
            statement: last(shown, "statement"),
            answer: last(paired, "givenAnswer"),
            response: last(shown, "_pretzelResponse"),
        };
    });
}

/** Whether a container above `c` has a section-wide check work whose
 * button submits it (ADR 0097), so it shows none of its own. */
function underCheckWork(r: Reads, c: number): boolean {
    for (let p = r.table.parent(c); p !== null; p = r.table.parent(p)) {
        if (
            r.table.cell(p, "suppressAnswerSubmitButtons") !== undefined &&
            r.bool(p, "suppressAnswerSubmitButtons")
        ) {
            return true;
        }
    }
    return false;
}

/** Whether `c`, a `<givenAnswer>`, is a pretzel problem's: its content is
 * then the answer the student matches, shown with the problem, not an
 * answer revealed on request. */
function inPretzel(table: CellsTable, c: number): boolean {
    const p = table.parent(c);
    return p !== null && table.componentType(p) === "pretzelProblem";
}

/** Whether `c` of type `type` reveals what it holds on request, as a
 * solution does: a `<solution>`, or a `<givenAnswer>` outside a pretzel
 * (#3307). The display flags withhold it (`solutionDisplayMode` `"none"`),
 * and what it holds is sent only once it is open (PLACEMENT-1.5). */
export function revealsOnRequest(
    table: CellsTable,
    c: number,
    type: string,
): boolean {
    return (
        type === "solution" || (type === "givenAnswer" && !inPretzel(table, c))
    );
}

// Inside a pretzel, a problem's given answer is its content alone, drawn
// beside another problem's statement, as the current core's pretzel draws
// it (a `span` of its content); elsewhere, a solution named "Answer".
{
    const givenAnswer = CONTRACTS.givenAnswer;
    CONTRACTS.givenAnswer = {
        ...givenAnswer,
        name: (table, c, inGraph) =>
            inPretzel(table, c)
                ? "span"
                : (givenAnswer.name?.(table, c, inGraph) ?? "givenAnswer"),
        props: (r, c, inGraph) =>
            inPretzel(r.table, c) ? {} : givenAnswer.props!(r, c, inGraph),
    };
}

/** The `<block>`s of a `<parsons>`, in the order the author wrote them: its
 * children's and its `<anyOrder>`s', as the core's `blocks_of`. */
export function parsonsBlocks(table: CellsTable, c: number): number[] {
    return table.children(c).flatMap((child) => {
        if (!("component" in child)) return [];
        const type = table.componentType(child.component);
        if (type === "block") return [child.component];
        if (type === "anyOrder") return parsonsBlocks(table, child.component);
        return [];
    });
}

/**
 * The items of `c` whose order the display shuffles, as they are shown: a
 * choice input's choices by its `choiceOrder`, a Parsons problem's blocks
 * by its `initialOrder` (the first of its named sequences, one cell an
 * item each, the authored position of the item shown at each place). Null
 * for anything else. They are sent in this order, with their ids assigned
 * in it, so what is sent does not tell the order the author wrote them in
 * (#3307). `read` reads a cell.
 */
export function shownItems(
    table: CellsTable,
    c: number,
    read: (cell: number) => number,
): number[] | null {
    const type = table.componentType(c);
    const items =
        type === "choiceInput"
            ? table
                  .children(c)
                  .flatMap((child) =>
                      "component" in child &&
                      table.componentType(child.component) === "choice"
                          ? [child.component]
                          : [],
                  )
            : type === "parsons"
              ? parsonsBlocks(table, c)
              : null;
    if (items === null) return null;
    const n = items.length;
    const cells = table.listCells(c);
    if (n === 0 || cells.length !== 3 * n) return items;
    const shown = cells.slice(0, n).map((cell) => items[read(cell) - 1]);
    return shown.every((item) => item !== undefined) ? shown : items;
}

/** For a Parsons problem `c`, the authored place of the block shown at
 * each place (1-based): what maps a renderer's block index back to the
 * core's. */
export function parsonsAuthoredPlace(
    table: CellsTable,
    c: number,
): (shownPlace: number) => number {
    const blocks = parsonsBlocks(table, c);
    const shown = shownItems(table, c, (cell) => table.value(cell)) ?? blocks;
    const authored = new Map(blocks.map((b, i) => [b, i + 1]));
    return (p) => (p >= 1 ? (authored.get(shown[p - 1]) ?? 0) : 0);
}

// A container's section-wide check work (ADR 0097), when it is under one
// or holds one (its answers' own buttons suppressed): whether it shows the
// button submitting the answers it holds, whether they were just
// submitted, its credit, and its submissions and attempts. Its button's
// labels are its attributes, as written.
for (const type of [
    "document",
    "section",
    "p",
    "div",
    "span",
    "ol",
    "ul",
    "li",
]) {
    const contract = CONTRACTS[type];
    const props = contract.props;
    CONTRACTS[type] = {
        ...contract,
        props: (r, c, inGraph) => ({
            ...(props?.(r, c, inGraph) ?? {}),
            ...(r.bool(c, "suppressAnswerSubmitButtons")
                ? checkWorkProps(r, c)
                : {}),
        }),
    };
}

// A graphical object's label in a graph (#3344): its text (`label`: a
// `<label>` child, its `label` attribute, its name under `labelIsName`,
// what it references), whether it holds LaTeX, where it sits (its rendered
// `labelPosition`, where it has one), and whether it takes its color. A
// point sends its own, with its label's style.
for (const type of [
    "line",
    "lineSegment",
    "ray",
    "vector",
    "circle",
    "polygon",
    "polyline",
    "triangle",
    "rectangle",
    "regularPolygon",
    "angle",
    "curve",
    "function",
    "regionBetweenCurves",
    "regionBetweenCurveXAxis",
]) {
    const contract = CONTRACTS[type];
    if (!contract) continue;
    const props = contract.props;
    CONTRACTS[type] = {
        ...contract,
        props: (r, c, inGraph) => {
            const own = props?.(r, c, inGraph) ?? {};
            return inGraph ? { ...graphLabelProps(r, c), ...own } : own;
        },
    };
}

/** What a graphical object sends of its label (see above). */
function graphLabelProps(r: Reads, c: number): Record<string, unknown> {
    const text = label(r.table, c);
    return {
        labelForGraph: text,
        labelHasLatex: labelHasLatex(text),
        ...(r.table.cell(c, "labelPosition") !== undefined &&
        !r.missing(c, "labelPosition")
            ? { labelPosition: r.text(c, "labelPosition") }
            : {}),
        ...(flag(r.table, c, "applyStyleToLabel")
            ? { applyStyleToLabel: true }
            : {}),
    };
}

/** What a renderer shows of a container's section-wide check work. */
function checkWorkProps(r: Reads, c: number): Record<string, unknown> {
    return {
        createSubmitAllButton: r.bool(c, "createSubmitAllButton"),
        suppressAnswerSubmitButtons: true,
        justSubmitted: r.bool(c, "justSubmitted"),
        creditAchieved: r.num(c, "creditAchieved"),
        numSubmissions: r.num(c, "numSubmissions"),
        numAttemptsLeft: r.num(c, "numAttemptsLeft"),
        submitLabel: r.table.attr(c, "submitLabel") ?? "Check Work",
        submitLabelNoCorrectness:
            r.table.attr(c, "submitLabelNoCorrectness") ?? "Submit Response",
    };
}

// The credit an input shows of the answer that reads it (its own, or one
// its `forAnswer` names, ADR 0094): its own credit when the answer colors
// its inputs separately and an award reading it gives one (ADR 0077), as
// the current core's `creditAchievedPerInput`, else the answer's.
for (const type of [
    "mathInput",
    "textInput",
    "booleanInput",
    "choiceInput",
    "fractionInput",
    "matrixInput",
]) {
    const contract = CONTRACTS[type];
    const props = contract.props;
    CONTRACTS[type] = {
        ...contract,
        props: (r, c, inGraph) => ({
            ...(props?.(r, c, inGraph) ?? {}),
            ...inputCredit(r, c),
        }),
    };
}

/** What an input shows as its credit: none when no answer reads it. */
function inputCredit(r: Reads, c: number): Record<string, unknown> {
    const a = r.table.core.input_answer(c) as number | undefined;
    if (a === undefined) return {};
    const own = r.table.core.answer_input_credit(a, c) as number | undefined;
    const v = own === undefined ? NaN : r.cell(own);
    const credit = Number.isNaN(v) ? r.num(a, "credit") : v;
    return { creditAchieved: Number.isNaN(credit) ? 0 : credit };
}

// Whether a click on a text, a number or an image presses something, as
// the core says (ADR 0092): the renderer then shows it as clickable and
// sends its click. Fixed by the build, so it reads no cell. As in
// `DoenetViewer`, one written `fixed`, and a text that shows nothing, is
// none: there is nothing a reader could press.
for (const type of ["text", "number", "image"]) {
    const contract = CONTRACTS[type];
    const props = contract.props;
    CONTRACTS[type] = {
        ...contract,
        props: (r, c, inGraph) => {
            const own = props ? props(r, c, inGraph) : {};
            const blank =
                type === "text" &&
                typeof own.value === "string" &&
                own.value.trim() === "";
            return {
                ...own,
                clickTarget:
                    (r.table.core.click_target(c) as boolean) &&
                    !flag(r.table, c, "fixed") &&
                    !blank,
            };
        },
    };
}

// values viewer group
// An atom's `orbitalDiagram` and `electronConfiguration` referred to by
// prop (`$o.orbitalDiagram`) are, to the core, a text and a math value;
// the current core makes them an `<orbitalDiagram>` and an
// `<electronConfiguration>` (`Atom.js`), and so are they drawn here: a
// diagram, and math whose products are spaces (the current core's
// `ElectronConfiguration` latex). The reference's value cell is the
// atom's prop cell itself.
function atomProp(table: CellsTable, c: number): string | null {
    const owner = table.core.settings_from(c);
    if (owner === undefined || owner === null) return null;
    if (table.componentType(owner) !== "atom") return null;
    const cell = table.cell(c, "value");
    if (cell === undefined) return null;
    for (const prop of ["orbitalDiagram", "electronConfiguration"]) {
        if (table.cell(owner, prop) === cell) return prop;
    }
    return null;
}
for (const type of ["text", "mathValue"]) {
    const contract = CONTRACTS[type];
    CONTRACTS[type] = {
        ...contract,
        name: (table, c, inGraph) => {
            const prop = atomProp(table, c);
            if (prop === "orbitalDiagram") return "orbitalDiagram";
            if (prop === "electronConfiguration") return "math";
            return contract.name?.(table, c, inGraph) ?? table.tag(c);
        },
        props: (r, c, inGraph) => {
            const prop = atomProp(r.table, c);
            if (prop === "orbitalDiagram") {
                return { value: diagramRows(r.text(c, "value")) };
            }
            if (prop === "electronConfiguration") {
                return {
                    latex: r
                        .exprLatex(c, "value")
                        .replace(/\\,/g, "")
                        .replace(/\\cdot/g, "~"),
                    renderMode: "inline",
                };
            }
            return contract.props?.(r, c, inGraph) ?? {};
        },
    };
}

/** A field's function (ADR 0092), as the current core's `fDefinitions`
 * hand it to the renderer: per output, its formula in its variables, the
 * output it picks of a vector-valued one, and the domain of a function of
 * one input; none while it has no function. */
export function fieldDefinitions(r: Reads, c: number): unknown[] {
    if (!r.bool(c, "haveFunction")) return [];
    const tree = (name: string) => {
        const cell = r.table.cell(c, name);
        if (cell === undefined || Number.isNaN(r.cell(cell))) return null;
        return JSON.parse(r.table.core.expr_ast(cell));
    };
    const formula = tree("expr");
    const vars = tree("variablesExpr");
    if (formula === null || vars === null) return [];
    const variables =
        Array.isArray(vars) && (vars[0] === "tuple" || vars[0] === "vector")
            ? vars.slice(1)
            : [vars];
    const numInputs = r.num(c, "numInputs");
    const numOutputs = r.num(c, "numOutputs");
    const [lo, hi] = [r.num(c, "domainMin"), r.num(c, "domainMax")];
    const domain =
        numInputs === 1 && (Number.isFinite(lo) || Number.isFinite(hi))
            ? [
                  [
                      "interval",
                      ["tuple", lo, hi],
                      [
                          "tuple",
                          r.bool(c, "domainMinClosed"),
                          r.bool(c, "domainMaxClosed"),
                      ],
                  ],
              ]
            : null;
    return Array.from({ length: numOutputs }, (_, component) => ({
        functionType: "formula",
        formula,
        variables,
        numInputs,
        numOutputs,
        domain,
        component,
    }));
}

/** A slope field and a vector field (ADR 0092): their function and their
 * lattice, drawn only in a graph. */
const FIELD: Contract = inGraphOnly({
    props: (r, c) => ({
        haveFunction: r.bool(c, "haveFunction"),
        fDefinitions: fieldDefinitions(r, c),
        dx: r.num(c, "dx"),
        dy: r.num(c, "dy"),
        xoffset: r.num(c, "xoffset"),
        yoffset: r.num(c, "yoffset"),
        markLength: r.num(c, "markLength"),
        maxMarks: r.num(c, "maxMarks"),
        normalize: r.bool(c, "normalize"),
    }),
    noChildren: true,
});
CONTRACTS.slopeField = FIELD;
CONTRACTS.vectorField = FIELD;
// A point's coordinates, a math whose tuples are vectors, drawn as one.
CONTRACTS.coords = { ...CONTRACTS.math, name: () => "math" };

/** What an image and a video draw their box by (ADR 0078). */
function mediaLayout(r: Reads, c: number) {
    return {
        width: { size: r.num(c, "width"), isAbsolute: true },
        horizontalAlign: r.text(c, "horizontalAlign"),
        displayMode: r.text(c, "displayMode"),
        shortDescription: shortDescription(r.table, c),
        hidden: false,
    };
}

/** How a graph is laid out and what it shows (#3345), by the current
 * core's names: its width in pixels, from the size the core settled, and
 * its ratio, as an image's (ADR 0078); which axes, ticks and tick labels
 * it draws; whether it has a border and navigation buttons; whether a pan
 * or a zoom is refused (`fixAxes`); and its grid: `none`, `medium`,
 * `dense`, or its two spacings. */
function graphDisplay(r: Reads, c: number): Record<string, unknown> {
    const xSpacing = r.num(c, "xGridSpacing");
    const ySpacing = r.num(c, "yGridSpacing");
    const spaced = Number.isFinite(xSpacing) && Number.isFinite(ySpacing);
    return {
        width: { size: r.num(c, "width"), isAbsolute: true },
        aspectRatio: r.num(c, "aspectRatio"),
        horizontalAlign: r.text(c, "horizontalAlign"),
        displayMode: r.text(c, "displayMode"),
        showBorder: r.bool(c, "showBorder"),
        showNavigation: r.bool(c, "showNavigation"),
        fixAxes: r.bool(c, "fixAxes"),
        displayXAxis: r.bool(c, "displayXAxis"),
        displayYAxis: r.bool(c, "displayYAxis"),
        displayXAxisTicks: r.bool(c, "displayXAxisTicks"),
        displayYAxisTicks: r.bool(c, "displayYAxisTicks"),
        displayXAxisTickLabels: r.bool(c, "displayXAxisTickLabels"),
        displayYAxisTickLabels: r.bool(c, "displayYAxisTickLabels"),
        grid: spaced ? [xSpacing, ySpacing] : r.text(c, "grid"),
    };
}

/** A short description: the text of the last `<shortDescription>` child,
 * else the `shortDescription` attribute. */
function shortDescription(table: CellsTable, c: number): string {
    const children = childrenOfType(table, c, "shortDescription");
    if (children.length) {
        return table.core.component_text(children[children.length - 1]);
    }
    return table.attr(c, "shortDescription") ?? "";
}

/** A summary statistics' statistics, in the order its `statisticsShown`
 * mask names them (bit `k` the `k`th): its props, by the names the current
 * core keys them by. */
const STATISTICS = [
    "mean",
    "stdev",
    "variance",
    "stderr",
    "count",
    "minimum",
    "quartile1",
    "median",
    "quartile3",
    "maximum",
    "range",
    "sum",
];

/** Whether a division may be collapsed, and whether it is open: its own
 * state, which a reader changes (`revealSection`, `closeSection`), while
 * it is collapsible, else always (ADR 0084). */
function openState(r: Reads, c: number) {
    const collapsible = r.bool(c, "collapsible");
    return { collapsible, open: !collapsible || r.bool(c, "openState") };
}

/** A literal on/off attribute, `fallback` when it is absent. */
function flagOr(
    table: CellsTable,
    c: number,
    name: string,
    fallback: boolean,
): boolean {
    const text = table.attrThrough(c, name);
    return text === null ? fallback : text.trim().toLowerCase() !== "false";
}

/** Component types that stand as their children. */
export const TRANSPARENT = new Set([
    "repeat",
    "repeatForSequence",
    "collect",
    "group",
    // A component's label, drawn as a group's children (ADR 0075).
    "label",
    "pointList",
    "stickyGroup",
    "conditionalContent",
    "select",
    "case",
    "_postponeRenderContainer",
    "asList",
    // A list whose entries are its own (ADR 0041, decision 4) stands as
    // its rows, each drawn by its own type's contract: a number, a text, a
    // boolean, a math value or a point.
    "numberList",
    "textList",
    "booleanList",
    "mathList",
    "cumulativeSum",
    "cumulativeProduct",
    "cumulativeMin",
    "cumulativeMax",
    "differences",
    "sort",
    "shuffle",
    "sequence",
    "selectRandomNumbers",
    "sampleRandomNumbers",
    "selectPrimeNumbers",
    "samplePrimeNumbers",
    "intervalList",
    "selectFromSequence",
    // A capped list (ADR 0041, decision 2): its rows past its live
    // length are hidden.
    "intersection",
    // A multivariate sample, one number per category (ADR 0067).
    "sampleMultivariateRandomNumber",
    // The positions of a sort's operands, and counts (ADR 0078): numbers.
    "sortIndices",
    "tally",
    "binCounts",
    // markup-text group
    // A block of a spreadsheet's rows, drawn as the rows.
    "cellBlock",
    // math-operators group: a text's pieces, each a text.
    "split",
    // structure viewer group
    // A module is a group, looked through as one (ADR 0117).
    "module",
]);

/** Component types that show what they produce as a list, items
 * separated by commas, unless `asList="false"` (LISTS-1.1 of the
 * principles); a `group` is a list only with `asList`. */
export const LIST_LIKE = new Set([
    "repeat",
    "repeatForSequence",
    "collect",
    "select",
    "asList",
    // A list's rows (ADR 0041, decision 4), as the list components of the
    // other cores show their entries.
    "pointList",
    "numberList",
    "textList",
    "booleanList",
    "mathList",
    "cumulativeSum",
    "cumulativeProduct",
    "cumulativeMin",
    "cumulativeMax",
    "differences",
    "sort",
    "shuffle",
    "sequence",
    "selectRandomNumbers",
    "sampleRandomNumbers",
    "selectPrimeNumbers",
    "samplePrimeNumbers",
    "intervalList",
    "selectFromSequence",
    // A capped list (ADR 0041, decision 2): its rows past its live
    // length are hidden.
    "intersection",
    // A multivariate sample, one number per category (ADR 0067).
    "sampleMultivariateRandomNumber",
    // The positions of a sort's operands, and counts (ADR 0078): numbers.
    "sortIndices",
    "tally",
    "binCounts",
    // math-operators group: a text's pieces, each a text.
    "split",
]);

/** List-like types whose items are the children of one scope (an
 * iteration, a pick) rather than single children. */
export const PER_SCOPE = new Set(["repeat", "repeatForSequence", "select"]);

/** Component types that cannot sit in a list: one of them among a list's
 * items turns the commas off (LISTS-1.1). */
export const BLOCKS = new Set([
    "p",
    "section",
    "graph",
    "ul",
    "ol",
    "tabular",
    "spreadsheet",
    "sideBySide",
    "stack",
    "aside",
    "hint",
    "md",
    "men",
    "mdn",
    "div",
    "pre",
    "blockQuote",
    "hr",
    "proof",
    "solution",
    "introduction",
    "conclusion",
    "statement",
    "figure",
    "table",
    "sbsGroup",
    "pretext",
    "article",
    "book",
    "page",
    // markup-text group
    "givenAnswer",
    // inputs viewer group
    "subsetOfRealsInput",
    "codeEditor",
    // values viewer group: display math, as an `<md>` is; a chart.
    "odeSystem",
    "chart",
]);

/** Component types with no view of their own. */
export const OMITTED = new Set([
    "award",
    "when",
    "response",
    "functionIterates",
    "setup",
    "label",
    "shortDescription",
    "mrow",
    // `<xLabel>` and `<yLabel>`: the prototype's graph draws no axis
    // labels.
    "xLabel",
    // The values an answer records as responses (ADR 0098), read at its
    // submit; it draws nothing.
    "considerAsResponses",
    // A tabular's `<column>`: the tabular reads its settings (ADR 0089).
    "column",
    // What style numbers mean, settled at load (ADR 0084).
    "styleDefinition",
    "styleDefinitions",
    "stylePalette",
    // A document's variant settings, read at load (ADR 0085).
    "variantControl",
    // markup-text group
    // A long description, as a short one: the prototype draws neither.
    "description",
    // A graph's accessibility annotations, which the current core draws
    // nothing for either.
    "annotations",
    "annotation",
    // structure viewer group
    // A module's attributes (ADR 0117) and what a feedback code means,
    // both read at load: neither is drawn, as in the current core.
    "moduleAttributes",
    "feedbackDefinition",
    // graph-regions viewer group
    // A half-plane a point may be constrained to, drawn nowhere, as in
    // the current core (no renderer).
    "regionHalfPlane",
    // values viewer group
    // Values the core renders nothing of (`renders: Never`), as the
    // current viewer draws nothing of them: their references (`$s.solutions`,
    // `$e.eigenvalues`, `$sr.median`) are drawn by their own types.
    "solveEquations",
    "eigenDecomposition",
    "series",
    // A periodic set, which the current viewer draws nothing of either
    // (`PeriodicSet.js` has no renderer): it is compared, not shown. The
    // LaTeX the engine writes of it (`\operatorname{discrete_infinite_set}`)
    // is no notation a reader could read.
    "periodicSet",
]);
