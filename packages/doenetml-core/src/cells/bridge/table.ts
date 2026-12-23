/**
 * The cells core's component table and cells, read the way the bridge needs
 * them: as typed-array views over the core's wasm memory (ADR 0001), re-viewed
 * whenever memory grows or a rebuild replaces the arrays.
 */
import type { Core } from "@doenet/cells-core/pkg/cells_wasm.js";

/** The `0xffffffff` the core writes for "no component", "no name", "no node". */
export const NONE = 0xffffffff;
/** Set on a child-list entry that is text (a string id), not a component. */
export const TEXT_BIT = 0x80000000;

export type Child = { component: number } | { text: string };

type Columns = {
    componentType: Uint16Array;
    name: Uint32Array;
    parent: Uint32Array;
    propBase: Uint32Array;
    propCells: Uint32Array;
    childStart: Uint32Array;
    childCount: Uint32Array;
    childList: Uint32Array;
    node: Uint32Array;
    scope: Uint32Array;
    referent: Uint32Array;
    stringOffsets: Uint32Array;
    stringBytes: Uint8Array;
    cells: Float64Array;
    /** The cells' bits, two words per cell (little-endian: low, high). */
    cellBits: Uint32Array;
};

/** The missing value's bits (ADR 0046), as the core's `MISSING`: a NaN
 * with a payload of its own. A JavaScript number cannot be relied on to
 * keep a NaN's payload, so it is read from the cell's bits. */
const MISSING_LOW = 0x0000_0d37;
const MISSING_HIGH = 0x7ff8_0000;

/** The first id of a typed text: what a student typed into a text input,
 * which the core holds under an id of its own instead of interning it
 * (`program::texts::TYPED_BASE`, 2^40, past every id of the string table). */
export const TYPED_BASE = 2 ** 40;

export class CellsTable {
    core: Core;
    memory: WebAssembly.Memory;
    typeTags: string[];
    /** Per component type, the index of each prop in its table. */
    _propIndex: Map<string, number>[];
    /** Per component type, the types of child it uses only one of
     * (REFERENCES-1.7), as the core declares them (`type_read_once`). */
    _readOnce: number[][];
    /** Per component type, how many props its table has, echoes included:
     * where its list cells start. */
    _propCount: number[];
    /** Literal attributes per DAST node (attribute names as written). */
    nodeAttrs: Record<string, Record<string, string>>;
    _cols: Columns;
    _decoder = new TextDecoder();
    /** Per math input, the LaTeX a student is typing (MathQuill's, as
     * sent), the expression the core parsed it to, and the input's
     * expression it was typed over (#3359). While the input still holds
     * that expression, its renderer is sent what was typed, so a field
     * being typed into is not rewritten under the cursor. Entering ends
     * it.
     *
     * State outside the core: when the bridge moves into Rust (ADR 0120,
     * step 5), this must move with it, into the Rust view or a core cell,
     * or a field being typed into is rewritten under the cursor again. A
     * reload starts without it, which is right: a reload enters every
     * pending edit (SAVING-2.4), so each input shows its value's LaTeX. */
    _typedLatex = new Map<
        number,
        { latex: string; handle: number; base: number }
    >();
    /** The decoded text of each string of the core's table read so far. The
     * table only grows and an id keeps its text, so an entry stays right;
     * a typed text (`core.is_typed`) is never cached, since the input's next
     * keystroke replaces it. */
    _strings = new Map<number, string>();

    constructor(core: Core, memory: WebAssembly.Memory) {
        this.core = core;
        this.memory = memory;
        this.typeTags = JSON.parse(core.type_tags());
        this._readOnce = JSON.parse(core.type_read_once());
        const typeProps: string[][] = JSON.parse(core.type_props());
        // An echo (ADR 0124) is for references: the renderer reads the
        // attribute as written, so a lookup by name does not see it.
        const typeEchoes: string[][] = JSON.parse(core.type_echoes());
        this._propCount = typeProps.map((names) => names.length);
        this._propIndex = typeProps.map((names, k) => {
            const echoes = new Set(typeEchoes[k]);
            return new Map(
                names
                    .map((n, i) => [n, i] as [string, number])
                    .filter(([n]) => !echoes.has(n)),
            );
        });
        this.nodeAttrs = JSON.parse(core.node_attrs_json());
        this._cols = this._view();
    }

    _view(): Columns {
        const { core, memory } = this;
        const n = core.n_components();
        const u32 = (ptr: number, len: number) =>
            new Uint32Array(memory.buffer, ptr, len);
        return {
            componentType: new Uint16Array(
                memory.buffer,
                core.comp_type_ptr(),
                n,
            ),
            name: u32(core.comp_name_ptr(), n),
            parent: u32(core.comp_parent_ptr(), n),
            propBase: u32(core.comp_prop_base_ptr(), n),
            propCells: u32(core.prop_cells_ptr(), core.prop_cells_len()),
            childStart: u32(core.comp_child_start_ptr(), n),
            childCount: u32(core.comp_child_count_ptr(), n),
            childList: u32(core.child_list_ptr(), core.child_list_len()),
            node: u32(core.comp_node_ptr(), n),
            scope: u32(core.comp_scope_ptr(), n),
            referent: u32(core.comp_referent_ptr(), n),
            stringOffsets: u32(core.string_offsets_ptr(), core.n_strings() + 1),
            stringBytes: new Uint8Array(
                memory.buffer,
                core.string_bytes_ptr(),
                core.string_bytes_len(),
            ),
            cells: new Float64Array(
                memory.buffer,
                core.cells_ptr(),
                core.cells_len(),
            ),
            cellBits: new Uint32Array(
                memory.buffer,
                core.cells_ptr(),
                2 * core.cells_len(),
            ),
        };
    }

    /** The columns, re-viewed when wasm memory grew, which detaches every
     * view (a call that returns a string can grow it). Checked on every
     * read, in JavaScript alone; that the core moved its arrays is checked
     * by `sync`. */
    get cols(): Columns {
        // A grown memory detaches the old buffer, whose length is then 0:
        // cheaper to ask than `memory.buffer`, which a drag of 10,000
        // elements asked a million times a tick (#2931).
        if (this._cols.cells.buffer.byteLength === 0) {
            this._cols = this._view();
        }
        return this._cols;
    }

    /** Re-view the columns if the core moved its cells or interned text grew
     * its strings: only a core call that ticks, loads or interns does, so
     * once before each read of the table after one is enough. */
    sync() {
        const c = this._cols;
        const core = this.core;
        if (
            c.cells.buffer !== this.memory.buffer ||
            c.cells.byteOffset !== core.cells_ptr() ||
            c.cells.length !== core.cells_len() ||
            c.stringOffsets.length !== core.n_strings() + 1 ||
            c.stringBytes.byteOffset !== core.string_bytes_ptr()
        ) {
            this._cols = this._view();
        }
    }

    /** After a rebuild every component and cell index is new. String ids
     * are stable, so the decoded strings stay. */
    reload() {
        this._cols = this._view();
        this.settingsChains.clear();
    }

    /** Each component's display-settings chain (`settingsChain` in
     * `contracts.ts`), which only a rebuild changes. */
    settingsChains = new Map<number, number[]>();

    get length(): number {
        return this.cols.componentType.length;
    }

    root(): number {
        return this.core.root();
    }

    componentType(c: number): string {
        return this.typeTags[this.cols.componentType[c]];
    }

    /** The tag the author wrote (`subsection` for a `section`), or the
     * component type for a component the compile made. */
    tag(c: number): string {
        return this.core.component_tag(c) ?? this.componentType(c);
    }

    /** `c`'s parent, or null for the root, and for an index past the
     * columns (a component of an earlier build), so that a walk up ends. */
    parent(c: number): number | null {
        const p = this.cols.parent[c];
        return p === undefined || p === NONE ? null : p;
    }

    /** The component `c` is a reference to (`$P`, an `extend`, a container
     * copy's clone), or null (ADR 0024). */
    referent(c: number): number | null {
        const r = this.cols.referent[c];
        return r === NONE ? null : r;
    }

    /** The name `c` was given (`name="…"`), or null. */
    name(c: number): string | null {
        const n = this.cols.name[c];
        return n === NONE ? null : this.string(n);
    }

    node(c: number): number {
        return this.cols.node[c];
    }

    scope(c: number): number {
        return this.cols.scope[c];
    }

    /** The text of text cell value `id`: a string of the core's table, or
     * a typed text, read from the core each time (`core.typed_string`). */
    string(id: number): string {
        if (id >= TYPED_BASE) {
            return this.core.typed_string(id) ?? "";
        }
        let s = this._strings.get(id);
        if (s === undefined) {
            const { stringOffsets: o, stringBytes: b } = this.cols;
            s = this._decoder.decode(b.subarray(o[id], o[id + 1]));
            this._strings.set(id, s);
        }
        return s;
    }

    /** The cell of prop `name` on component `c`, or undefined when its
     * type has no such prop. */
    cell(c: number, name: string): number | undefined {
        const { componentType, propBase, propCells } = this.cols;
        const i = this._propIndex[componentType[c]].get(name);
        return i === undefined ? undefined : propCells[propBase[c] + i];
    }

    /** The names of the props of `c`'s type, in its table's order. */
    propNames(c: number): string[] {
        return [...this._propIndex[this.cols.componentType[c]].keys()];
    }

    /** The cells of `c`'s list prop (a polygon's vertices, ADR 0016): two
     * per point, `x` then `y`, stored after its type table's props. */
    listCells(c: number): number[] {
        const { componentType, propBase, propCells } = this.cols;
        const start = propBase[c] + this._propCount[componentType[c]];
        const end =
            c + 1 < propBase.length ? propBase[c + 1] : propCells.length;
        return Array.from(propCells.subarray(start, end));
    }

    value(cell: number): number {
        return this.cols.cells[cell];
    }

    /** Whether `cell` holds the missing value: a reference that names
     * nothing, or a value made from one (ADR 0046). Not every NaN is: a
     * computation with no value is NaN and shows as such. */
    isMissing(cell: number): boolean {
        const bits = this.cols.cellBits;
        return (
            bits[2 * cell] === MISSING_LOW &&
            bits[2 * cell + 1] === MISSING_HIGH
        );
    }

    /** Whether `c` is a child its parent supersedes (REFERENCES-1.7): of a
     * child its parent's type uses only one of, a later one of its type
     * stands after it. The core's rule (`ComponentType::superseded`). */
    superseded(c: number): boolean {
        const p = this.parent(c);
        if (p === null) return false;
        const { componentType, childStart, childCount, childList } = this.cols;
        const ty = componentType[c];
        if (!this._readOnce[componentType[p]]?.includes(ty)) return false;
        let after = false;
        for (let i = 0; i < childCount[p]; i++) {
            const e = childList[childStart[p] + i];
            if (e & TEXT_BIT) continue;
            if (e === c) after = true;
            else if (after && componentType[e] === ty) return true;
        }
        return false;
    }

    children(c: number): Child[] {
        const { childStart, childCount, childList } = this.cols;
        const out: Child[] = [];
        for (let i = 0; i < childCount[c]; i++) {
            const e = childList[childStart[c] + i];
            out.push(
                e & TEXT_BIT
                    ? { text: this.string(e & ~TEXT_BIT) }
                    : { component: e },
            );
        }
        return out;
    }

    /** A presentational attribute of `c`: its own literal attribute, else
     * its referent's, through any chain of references (ADR 0024). A
     * reference is shown as its referent is, unless it says otherwise. */
    attrThrough(c: number, name: string): string | null {
        for (let k: number | null = c; k !== null; k = this.referent(k)) {
            const own = this.attr(k, name);
            if (own !== null) return own;
        }
        return null;
    }

    /** A literal attribute of the element `c` was made from (names ignore
     * case), or null. A copy and a component the compile made have none.
     * A renamed attribute is read by its new name, else its old one, as
     * the core reads it (`RENAMED_ATTRS`, LISTS-1.1). */
    attr(c: number, name: string): string | null {
        const n = this.cols.node[c];
        if (n === NONE) return null;
        const attrs = this.nodeAttrs[n];
        if (!attrs) return null;
        const renamed = RENAMED_ATTRS.find(
            ([to, from]) =>
                to.toLowerCase() === name.toLowerCase() ||
                from.toLowerCase() === name.toLowerCase(),
        );
        for (const spelling of renamed ?? [name]) {
            if (spelling in attrs) return attrs[spelling];
            const lower = spelling.toLowerCase();
            for (const k in attrs)
                if (k.toLowerCase() === lower) return attrs[k];
        }
        return null;
    }
}

/** Attributes the current core renamed, as [new name, old name], as the
 * core's `RENAMED_ATTRS`: `displayWithCommas` was `asList` (LISTS-1.1).
 * The `<asList>` tag is retired (#2957); the `asList` prop changes with
 * #2845. */
const RENAMED_ATTRS: ReadonlyArray<readonly [string, string]> = [
    ["displayWithCommas", "asList"],
];
