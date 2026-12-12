/**
 * The table's cache of decoded strings follows the core when it frees
 * runtime strings (#3151): a freed string keeps its id, which now decodes
 * to the empty string, and the cache lets its old text go.
 */
import { describe, expect, it } from "vitest";
import { CellsTable } from "./table";

/** A core with no components and the strings `strings`, laid out in a
 * memory of its own as the cells core lays out its string table: the
 * offsets, then the UTF-8 bytes. `free(id)` empties a string, as a
 * reclaim does, and moves the later strings' bytes down. */
function fakeCore(strings: string[]) {
    const memory = new WebAssembly.Memory({ initial: 1 });
    const OFFSETS = 1024;
    const BYTES = 4096;
    const CELLS = 8192;
    let texts = [...strings];
    let bytesLen = 0;
    const write = () => {
        const encoder = new TextEncoder();
        const offsets = new Uint32Array(
            memory.buffer,
            OFFSETS,
            texts.length + 1,
        );
        const bytes = new Uint8Array(memory.buffer, BYTES, 2048);
        let at = 0;
        texts.forEach((t, i) => {
            offsets[i] = at;
            const b = encoder.encode(t);
            bytes.set(b, at);
            at += b.length;
        });
        offsets[texts.length] = at;
        bytesLen = at;
    };
    write();
    const core = {
        type_tags: () => "[]",
        type_props: () => "[]",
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
        n_strings: () => texts.length,
        string_bytes_ptr: () => BYTES,
        string_bytes_len: () => bytesLen,
        cells_ptr: () => CELLS,
        cells_len: () => 0,
    };
    return {
        table: new CellsTable(core as any, memory),
        free(id: number) {
            texts[id] = "";
            write();
        },
        add(text: string) {
            texts = [...texts, text];
            write();
        },
    };
}

describe("the table's decoded strings", () => {
    it("forgets the text of a string the core freed, and keeps the rest", () => {
        const core = fakeCore(["typed a", "typed ab", "label"]);
        const t = core.table;
        expect([t.string(0), t.string(1), t.string(2)]).toEqual([
            "typed a",
            "typed ab",
            "label",
        ]);
        expect(t._strings.size).toBe(3);

        core.free(0);
        core.free(1);
        t.sync();
        expect([...t._strings.keys()]).toEqual([2]);
        expect(t.string(2)).toBe("label");
        // A freed id decodes to the empty string, as the core now has it.
        expect(t.string(0)).toBe("");
    });

    it("keeps every decoded string when the core only adds", () => {
        const core = fakeCore(["a", "b"]);
        const t = core.table;
        t.string(0);
        t.string(1);
        core.add("c");
        t.sync();
        expect(t._strings.size).toBe(2);
        expect(t.string(2)).toBe("c");
    });

    it("forgets them across a rebuild too", () => {
        const core = fakeCore(["x", "y"]);
        const t = core.table;
        t.string(0);
        t.string(1);
        core.free(1);
        t.reload();
        expect([...t._strings.keys()]).toEqual([0]);
    });
});
