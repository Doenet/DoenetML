/** What the measurement reads of a wasm file: its sections and functions. */

function reader(bytes, pos = 0) {
    return {
        get pos() {
            return pos;
        },
        set pos(p) {
            pos = p;
        },
        byte: () => bytes[pos++],
        u32() {
            let value = 0;
            let shift = 0;
            for (;;) {
                const b = bytes[pos++];
                value += (b & 127) * 2 ** shift;
                if (b < 128) return value;
                shift += 7;
            }
        },
        name() {
            const n = this.u32();
            pos += n;
            return bytes.toString("utf8", pos - n, pos);
        },
    };
}

/** Each section's id, name (a custom one's), and where its contents are. */
export function sections(bytes) {
    const out = [];
    const r = reader(bytes, 8);
    while (r.pos < bytes.length) {
        const id = r.byte();
        const size = r.u32();
        const start = r.pos;
        const name = id === 0 ? r.name() : undefined;
        out.push({
            id,
            name,
            start: id === 0 ? r.pos : start,
            end: start + size,
        });
        r.pos = start + size;
    }
    return out;
}

/** The code section's contents. */
export function codeOf(bytes) {
    const { start, end } = sections(bytes).find((s) => s.id === 10);
    return bytes.subarray(start, end);
}

/** The functions the file defines, in order: each its index, its name (from
 * the name section) and where its body is, with the length before it. */
export function functions(bytes) {
    const all = sections(bytes);
    let imported = 0;
    const imports = all.find((s) => s.id === 2);
    if (imports) {
        const r = reader(bytes, imports.start);
        for (let n = r.u32(); n > 0; n--) {
            r.name();
            r.name();
            const kind = r.byte();
            if (kind === 0) {
                r.u32();
                imported++;
                continue;
            }
            if (kind === 1) r.byte();
            if (kind === 3) {
                r.byte();
                r.byte();
                continue;
            }
            if (r.byte() & 1) r.u32();
            r.u32();
        }
    }
    const names = new Map();
    const custom = all.find((s) => s.name === "name");
    if (custom) {
        const r = reader(bytes, custom.start);
        while (r.pos < custom.end) {
            const id = r.byte();
            const end = r.u32() + r.pos;
            if (id === 1) {
                for (let n = r.u32(); n > 0; n--) {
                    const index = r.u32();
                    names.set(index, r.name());
                }
            }
            r.pos = end;
        }
    }
    const code = all.find((s) => s.id === 10);
    const r = reader(bytes, code.start);
    const out = [];
    const count = r.u32();
    for (let i = 0; i < count; i++) {
        const start = r.pos;
        const size = r.u32();
        r.pos += size;
        const index = imported + i;
        out.push({ index, name: names.get(index), start, end: r.pos });
    }
    return out;
}
