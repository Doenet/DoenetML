/**
 * The table's strings: one of the core's string table is decoded once and
 * cached, since an id keeps its text; a typed text (ADR 0121) is read from
 * the core on every use and never cached, since the input's next keystroke
 * replaces it.
 */
import { describe, expect, it } from "vitest";
import { CellsTable, TYPED_BASE } from "./table";

/** A core with no components and the strings `strings`, laid out in a
 * memory of its own as the cells core lays out its string table (the
 * offsets, then the UTF-8 bytes), and typed texts it holds by id. */
function fakeCore(strings: string[]) {
    const memory = new WebAssembly.Memory({ initial: 1 });
    const OFFSETS = 1024;
    const BYTES = 4096;
    const CELLS = 8192;
    const encoder = new TextEncoder();
    const offsets = new Uint32Array(memory.buffer, OFFSETS, strings.length + 1);
    const bytes = new Uint8Array(memory.buffer, BYTES, 2048);
    let at = 0;
    strings.forEach((t, i) => {
        offsets[i] = at;
        const b = encoder.encode(t);
        bytes.set(b, at);
        at += b.length;
    });
    offsets[strings.length] = at;
    const typed = new Map<number, string>();
    let reads = 0;
    const core = {
        type_tags: () => "[]",
        type_props: () => "[]",
        type_read_once: () => "[]",
        type_echoes: () => "[]",
        node_attrs_json: () => "{}",
        n_components: () => 0,
        comp_type_ptr: () => CELLS,
        comp_name_ptr: () => CELLS,
        comp_parent_ptr: () => CELLS,
        comp_prop_base_ptr: () => CELLS,
        prop_cells_ptr: () => CELLS,
        prop_cells_len: () => 0,
        comp_child_start_ptr: () => CELLS,
        comp_child_count_ptr: () => CELLS,
        child_list_ptr: () => CELLS,
        child_list_len: () => 0,
        comp_node_ptr: () => CELLS,
        comp_scope_ptr: () => CELLS,
        comp_referent_ptr: () => CELLS,
        string_offsets_ptr: () => OFFSETS,
        n_strings: () => strings.length,
        string_bytes_ptr: () => BYTES,
        string_bytes_len: () => at,
        cells_ptr: () => CELLS,
        cells_len: () => 0,
        typed_string: (id: number) => {
            reads++;
            return typed.get(id);
        },
    };
    return {
        table: new CellsTable(core as any, memory),
        typed,
        reads: () => reads,
    };
}

describe("the table's strings", () => {
    it("caches the strings of the core's table", () => {
        const core = fakeCore(["label", "hello"]);
        const t = core.table;
        expect([t.string(0), t.string(1), t.string(0)]).toEqual([
            "label",
            "hello",
            "label",
        ]);
        expect([...t._strings.keys()]).toEqual([0, 1]);
    });

    it("reads a typed text from the core each time, and caches none", () => {
        const core = fakeCore(["label"]);
        const t = core.table;
        let id = TYPED_BASE;
        for (const typed of ["h", "hi", "h", "hey"]) {
            core.typed.clear();
            core.typed.set(++id, typed);
            expect(t.string(id)).toBe(typed);
            expect(t.string(id)).toBe(typed);
        }
        expect(core.reads()).toBe(8);
        expect(t._strings.size).toBe(0);
        // A typed text the core no longer holds reads as empty.
        expect(t.string(TYPED_BASE + 1)).toBe("");
    });
});
